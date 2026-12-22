

use crate::ast_pipeline::{ParseError, UnifiedReturnAST, UnifiedSemanticAST, runtime_logger};

use serde::{Deserialize, Serialize};

use serde_json::Value as JsonValue;

use std::fmt;

use std::str::FromStr;

/// Stable embedding API contract version.
///
/// Compatibility policy:
/// - major version changes signal breaking API/behavioral contract changes
/// - minor/patch changes are backward compatible for existing callers
///
/// `1.3.1` (`SV-CORPUS-GRAD.8c.3`): SystemVerilog/VHDL grammar-family parses
/// run on a dedicated 256 MiB-stack thread so over-deep recursion surfaces as
/// a clean `E_PARSE_FAILURE` diagnostic (the engine's 4096-frame ceiling)
/// instead of a host-process stack-overflow SIGABRT. Backward compatible; the
/// regex path is unchanged (it keeps its own RGX-0085 worker + nesting
/// pre-check).
///
/// `1.3.4` (`ENGINE-UNIVERSAL-SERVICES.79`): backward-compatible fix RESTORING
/// `1.3.1`'s own guarantee at every reservation. *"The host process is never
/// aborted by a parser stack overflow, in either build mode"* held at the 256 MiB
/// default and stopped holding as soon as a host used the documented
/// `PGEN_PARSE_STACK_BYTES` knob: the guard's first stack sample was a compiled-in
/// 4 096 frames whatever the reservation, and at the module's own documented floor
/// reaching it costs more stack than the floor makes spendable. Measured, debug: a
/// 642-byte SystemVerilog file aborted at `rc 134` in 0.5 s. The first sample is now
/// DERIVED from the reservation
/// (`dedicated_parse_stack::first_stack_sample_depth`), which makes the safety
/// margin invariant in it. ⛔ No API surface, code set or accept-set change, and the
/// generated artifacts are byte-identical — the scaling lives in the engine's
/// `RecursionGuard`, not in codegen.
///
/// `1.3.5` (`ENGINE-UNIVERSAL-SERVICES.69`(a)): the dedicated parse thread's stack
/// reservation DEFAULT is derived from the host's physical memory rather than
/// compiled in — `min(256 MiB, max(96 MiB, physical_memory / 64))`. ⭐ The share is
/// chosen so `256 MiB × 64 = 16 GiB`, i.e. the law returns the historic literal
/// EXACTLY on a 16 GiB host: **no host at or above 16 GiB sees any change to its
/// accept set**, and a smaller host is simply no longer handed a per-parse stack it
/// may not be able to afford. `PGEN_PARSE_STACK_BYTES` still overrides, and
/// `parseability_probe --stack-reservation` reports the resolved value with its
/// provenance. ⚠️ The derivation is PER-PARSE: this API spawns one dedicated thread
/// per call, so `N` concurrent maximally-deep parses can commit up to `N/64` of host
/// memory. ⚠️ Only the DOWNWARD half of *"the limit is the host's RAM"* landed in this
/// version — a host above 16 GiB was capped at the reference; `1.3.6` lifts it. ⛔ No API
/// surface or schema change, and the generated artifacts are byte-identical.
///
/// `1.3.6` (`ENGINE-UNIVERSAL-SERVICES.87`(d)): the UPWARD half. The reservation default
/// loses its cap and becomes `max(96 MiB, physical_memory / 64)`, so **a host larger than
/// 16 GiB now accepts proportionally deeper input instead of being held at the reference**
/// — the other half of the capability mandate *"the only obvious limit shall be the host
/// RAM and disk allowance"*. Measured on a 24 GiB host: the reservation goes 256 → 384 MiB
/// and a 4 814-level nested-cast file that this parser REJECTED now parses, with no
/// configuration.
/// ⛔⛔ **THIS IS AN ACCEPT-SET CHANGE AND IT IS TWO-SIDED, SO BOTH SIDES ARE STATED
/// HERE.** The accept boundary is linear in the reservation (18.82 nesting levels per MiB),
/// hence linear in host memory above the floor. A host over 16 GiB accepts MORE than it did
/// in `1.3.5`; nothing accepts less. But it means **an accept-set claim is now a claim
/// about a host** — the same file can parse on one machine and be refused on a smaller one,
/// in either direction from wherever you measured. Pin `PGEN_PARSE_STACK_BYTES` across a
/// fleet, and in CI, if you need one answer everywhere.
/// ⚠️ **The cost of a refusal rises with the host too**: parse cost is quadratic in depth
/// (`.68`), so a bigger machine spends proportionally longer before rejecting an
/// over-deep input. The safety margin moves the other way — above the reference the guard's
/// first sample stays at 4 096 frames while the budget grows, so the margin on the binding
/// measured cell goes 2.12× → 3.17×.
/// ⚠️ The reservation is still per-parse and this API still spawns one thread per call;
/// `N` concurrent maximally-deep parses commit up to `N/64` of host memory. Measured: 128
/// concurrent live parse threads at 16 GiB each spawn without refusal, so the ceiling is
/// address space, not a practical limit.
/// ⛔ No API surface or schema change, and the generated artifacts are byte-identical — the
/// change is one clamp in `dedicated_parse_stack::derive_parse_stack_reservation`.
///
/// `2.2.0` (`SV-CORPUS-GRAD.13c.2v.16`, with `systemverilog_preprocessor` release `1.0.9`): two
/// registered families now declare the same profile spellings — the preprocessor reads the
/// SystemVerilog family's editions (`sv_2017`, `sv_2023`, `sv_2023_tolerant`, `verilog_2005`, and
/// their aliases). (1) `GrammarParseOutcome` / `GrammarAstDumpOutcome` read their `profile` back
/// WITHIN their own `grammar`; the wire shape is unchanged, and an unprofiled family's outcome now
/// round-trips (it did not: its `null` profile had no family to resolve in). Without this an SV
/// outcome naming `"sv_2023"` would not read back at all. (2) The family-less
/// `GrammarProfile::from_str` keeps its rule — a spelling must resolve in exactly one family — so a
/// SystemVerilog edition's spelling is now AMBIGUOUS there and the diagnostic names both families;
/// resolve within the family (`GrammarFamily::from_str("systemverilog")?.profile("sv_2023")?`), the
/// form every parser book has documented since `2.0.0`. ⚠️ That is a behaviour change for a caller
/// of the family-less form with one of those spellings. No parse, verdict or AST changes.
///
/// `2.3.0` (`SV-CORPUS-GRAD.13c.2v.23`, with `systemverilog_preprocessor` release `1.0.12`): additive,
/// [`read_grammar_refusal_named`], the clause a grammar's `@refusal` rules name for an input it refused.
/// No parse, verdict or AST changes.
///
/// `2.4.0` (`SV-CORPUS-GRAD.13c.2v.39`): additive, two more families publish their contract identity in
/// [`ParserEmbeddingApiContract::family_contracts`] (through `2.3.0` one family did), so a consumer can
/// compare the AST-dump schema its walker was written for with the one the linked parser writes.
/// No parse, verdict or AST changes.
///
/// `2.4.1` (`ENGINE-UNIVERSAL-SERVICES.152`): an AST dump is encoded on the stack its parse ran on, so a deep input no longer
/// ends the host process on the way out (ledger `SV-0141`, `SVPP-0076`, `VHDL-0009`, `REGEX-0169`). No signature, verdict or
/// dump byte changes.
///
/// `2.4.2` (`ANNOTATION-CONTRACT.15`): a defect fix, the same on both backends. [`parse_annotation`] on
/// [`AnnotationFamily::Return`] refuses (`E_PARSE_FAILURE`) a template whose number literal or index does not fit
/// (`{n: 9223372036854775808}`, `{n: 1.0e400}`, `$99999999999999999999`, `$1::99999999999999999999*`): the generated
/// backend now reads the tree it parsed, as the pipeline's template loader does, and the bootstrap backend reads the
/// template grammar's two number shapes only (`1e3` refused, `inf` an identifier). Until `2.4.1` such a template was
/// accepted by the generated backend, and its value became `0`, `"inf"`, `$0` or `::1` where it was used. Every
/// template whose numbers fit keeps its verdict; no signature, tree or dump byte changes.
///
/// `2.4.3` (`ANNOTATION-CONTRACT.16`): a defect fix of the bootstrap backend, which now gives the generated backend's
/// verdict on every return template. [`parse_annotation`] on [`AnnotationFamily::Return`] with
/// [`ParserBackend::Bootstrap`] refuses what `grammars/return_annotation.ebnf` refuses: a key that is neither an
/// identifier nor a string (`{a-b: 1}`), an accessor after an extraction or a spread (`$2::first.x`, `$1**.a`), an
/// extraction after an accessor or a parenthesis (`$1.a::2`, `($1)::2`), a `\` before a quote (`"a\"b"`), a spread of a
/// literal (`[1*]`); it accepts what the grammar accepts: white space and comments between the tokens of a reference
/// (`$1 . a`, `$ text`, `$1 /* c */`), `$1::2***`. The generated backend is unchanged; no signature or dump byte changes.
pub const EMBEDDING_API_VERSION: &str = "2.4.3";

/// Stable schema version for serialized embedding API metadata.
pub const EMBEDDING_API_SCHEMA_VERSION: u32 = 3;

// PGEN-RGX-0086: these two constants are the canonical downstream
// handoff surface (`parser_embedding_api_contract()`), which the
// reporting protocol tells consumers to copy verbatim. They MUST equal
// the latest regex "Fixed in" labels in
// `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` for the built
// tree. Enforced by the drift gate
// `regex_parser_pgen_rgx_0086_embedding_version_consts_match_ledger`
// (parses the ledger; fails if a future ledger row's Fixed-in is not
// reflected here). Last synced 2026-05-18 to ledger row `REGEX-0084`
// (downstream `PGEN-RGX-0085`): regex parser release 1.1.77; regex
// integration contract 1.1.79.

/// Default hard limit for embedding API input payload size (in bytes).
///
/// This bound is intentionally conservative enough for typical annotation payloads
/// while protecting embedders from accidental unbounded input growth.
pub const EMBEDDING_API_DEFAULT_MAX_INPUT_BYTES: usize = 1_048_576; // 1 MiB

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationFamily {
    Return,
    Semantic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParserBackend {
    Bootstrap,
    Generated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParseStatus {
    Success,
    Failure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputOwnershipModel {
    BorrowedStr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParseSessionModel {
    StatelessPerCall,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseDiagnosticLocation {
    pub byte_offset: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseDiagnostic {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<ParseDiagnosticLocation>,
}

impl ParseDiagnostic {
    fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            location: None,
        }
    }

    fn with_location(
        code: impl Into<String>,
        message: impl Into<String>,
        location: ParseDiagnosticLocation,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            location: Some(location),
        }
    }
}

impl fmt::Display for ParseDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ParseDiagnostic {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseLimits {
    pub max_input_bytes: usize,
}

impl Default for ParseLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: EMBEDDING_API_DEFAULT_MAX_INPUT_BYTES,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstDumpOptions {
    pub pretty: bool,
    pub max_ast_bytes: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstDumpPayload {
    pub dump_json: String,
    pub truncated: bool,
    pub full_bytes: usize,
    pub emitted_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseOutcome {
    pub api_version: String,
    pub family: AnnotationFamily,
    pub backend: ParserBackend,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
}

impl AnnotationFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            AnnotationFamily::Return => "return",
            AnnotationFamily::Semantic => "semantic",
        }
    }
}

impl ParserBackend {
    pub fn as_str(self) -> &'static str {
        match self {
            ParserBackend::Bootstrap => "bootstrap",
            ParserBackend::Generated => "generated",
        }
    }
}

impl FromStr for AnnotationFamily {
    type Err = ParseDiagnostic;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.trim().to_ascii_lowercase().as_str() {
            "return" | "return_annotation" => Ok(Self::Return),
            "semantic" | "semantic_annotation" => Ok(Self::Semantic),
            other => Err(invalid_argument_diagnostic(format!(
                "unsupported annotation family '{}'",
                other
            ))),
        }
    }
}

impl FromStr for ParserBackend {
    type Err = ParseDiagnostic;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.trim().to_ascii_lowercase().as_str() {
            "bootstrap" => Ok(Self::Bootstrap),
            "generated" => Ok(Self::Generated),
            other => Err(invalid_argument_diagnostic(format!(
                "unsupported parser backend '{}'",
                other
            ))),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────────────────────
// `ENGINE-UNIVERSAL-SERVICES.112` slice 3 — the family and profile types are RESOLVED, not typed.
//
// A `GrammarFamily` is a parser the build registered (`registry::registered_grammars()`,
// minus the engine's own meta languages); a `GrammarProfile` is a spelling a family's grammar
// declares (`@profiles`), reached through its own alias map (`@profile_alias`) and default
// (`@default_profile`). Nothing here names a language: the engine derives every value from the
// artifacts the grammars produced (the `ENGINE-NEUTRALITY` doctrine). On the wire both are the same
// plain strings they always were (`"systemverilog"`, `"sv_2017"`), so a JSON consumer sees no change;
// the Rust surface moved from enum variants to resolved values, which is why this is 2.0.0.
// ─────────────────────────────────────────────────────────────────────────────────────────────

/// One family's downstream contract identity — published by the family's own module and reached
/// through the registry, so the API derives it and types none of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyContract {
    pub integration_contract_version: String,
    pub parser_release_version: String,
    pub ast_dump_schema_version: u32,
    pub generated_backend_required_feature: String,
    pub generated_backend_required_artifact: String,
    pub generated_backend_env_override: String,
    pub frontend_json_artifact: String,
    pub frontend_json_role: String,
}

/// The registry this API resolves through — the real one when generated parsers are compiled in,
/// an empty one otherwise (every family unregistered: `E_BACKEND_UNAVAILABLE`, as before).
#[cfg(feature = "generated_parsers")]
use crate::parser_registry as registry;
#[cfg(not(feature = "generated_parsers"))]
mod registry {
    pub fn registered_grammars() -> Vec<&'static str> { Vec::new() }
    pub fn registered_profiles(_: &str) -> Option<&'static [&'static str]> { None }
    pub fn active_grammar_profile(_: &str, _: Option<&str>) -> Option<String> { None }
    pub fn family_contract(_: &str) -> Option<super::FamilyContract> { None }
    pub fn read_grammar_refusal(_: &str, _: Option<&str>, _: &str) -> Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal> { None }
    pub fn parse_sample_detail_with_profile(_: &str, _: &str, _: Option<&str>) -> Option<Result<(), String>> { None }
    pub fn read_sample_ast_json<T, R: FnOnce(serde_json::Value) -> T>(_: &str, _: &str, _: Option<&str>, _: R) -> Option<Result<T, String>> { None }
}

/// The engine's own languages: registered like any artifact, but not a downstream parser family.
const META_GRAMMARS: &[&str] = &[
    "return_annotation",
    "semantic_annotation",
    "builtin_return_annotation",
    "builtin_semantic_annotation",
    "ebnf",
];

/// A registered downstream grammar family. Obtain one with [`GrammarFamily::from_str`] /
/// [`GrammarFamily::registered`]; the value carries the family's registered spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GrammarFamily(&'static str);

impl GrammarFamily {
    /// The family's registered spelling (`--parse <grammar>` takes it; the wire carries it).
    pub fn as_str(self) -> &'static str {
        self.0
    }

    /// Every downstream family the build registered, in registry order.
    pub fn registered() -> Vec<GrammarFamily> {
        registry::registered_grammars()
            .into_iter()
            .filter(|name| !META_GRAMMARS.contains(name))
            .map(GrammarFamily)
            .collect()
    }

    /// The family's declared profile universe (empty for a grammar that declares none).
    pub fn profiles(self) -> Vec<GrammarProfile> {
        registry::registered_profiles(self.0)
            .unwrap_or(&[])
            .iter()
            .map(|name| GrammarProfile { family: self, name: Some(name) })
            .collect()
    }

    /// The profile an unspecified request resolves to: the grammar's declared default, else the
    /// family's unprofiled parse.
    pub fn default_profile(self) -> GrammarProfile {
        let name = registry::active_grammar_profile(self.0, None)
            .and_then(|resolved| registry::registered_profiles(self.0).and_then(|declared| declared.iter().copied().find(|p| *p == resolved)));
        GrammarProfile { family: self, name }
    }

    /// Resolve a requested spelling within this family — through the grammar's own alias map, or the
    /// declared default for an empty request. A spelling the grammar does not declare is
    /// `E_UNSUPPORTED_PROFILE`.
    pub fn profile(self, requested: &str) -> Result<GrammarProfile, ParseDiagnostic> {
        let requested = requested.trim();
        if requested.is_empty() {
            return Ok(self.default_profile());
        }
        let declared = registry::registered_profiles(self.0).unwrap_or(&[]);
        let resolved = registry::active_grammar_profile(self.0, Some(requested));
        match resolved.and_then(|r| declared.iter().copied().find(|p| p.eq_ignore_ascii_case(&r))) {
            Some(name) => Ok(GrammarProfile { family: self, name: Some(name) }),
            None => Err(unsupported_profile_diagnostic(self.0, requested)),
        }
    }
}

impl std::fmt::Display for GrammarFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl FromStr for GrammarFamily {
    type Err = ParseDiagnostic;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let wanted = input.trim().to_ascii_lowercase();
        GrammarFamily::registered()
            .into_iter()
            .find(|family| family.0 == wanted)
            .ok_or_else(|| invalid_argument_diagnostic(format!("unsupported grammar family '{}'", input.trim())))
    }
}

impl Serialize for GrammarFamily {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0)
    }
}

impl<'de> Deserialize<'de> for GrammarFamily {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        GrammarFamily::from_str(&raw).map_err(|err| serde::de::Error::custom(err.message))
    }
}

/// A profile of a registered family: the canonical spelling the grammar declares (`None` for a
/// family whose grammar declares no profiles — its single, unprofiled dialect).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GrammarProfile {
    family: GrammarFamily,
    name: Option<&'static str>,
}

impl GrammarProfile {
    /// The family this profile belongs to.
    pub fn family(self) -> GrammarFamily {
        self.family
    }

    /// The canonical spelling (`""` for an unprofiled family).
    pub fn as_str(self) -> &'static str {
        self.name.unwrap_or("")
    }

    /// Resolve `requested` within `family` (alias map, default for an empty request).
    pub fn of(family: GrammarFamily, requested: &str) -> Result<GrammarProfile, ParseDiagnostic> {
        family.profile(requested)
    }
}

impl std::fmt::Display for GrammarProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for GrammarProfile {
    type Err = ParseDiagnostic;

    /// A family-less resolution: the spelling is looked up in every registered family's declared
    /// profiles and aliases; it must resolve in exactly one family. Since `2.2.0` a spelling two
    /// families declare — the SystemVerilog editions, which `systemverilog_preprocessor` reads too —
    /// is ambiguous here: resolve it within its family (`family.profile(spelling)`), as the public API
    /// has documented since `2.0.0`.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut hits: Vec<GrammarProfile> = Vec::new();
        for family in GrammarFamily::registered() {
            if let Ok(profile) = family.profile(input) {
                if profile.name.is_some() && !hits.contains(&profile) {
                    hits.push(profile);
                }
            }
        }
        match hits.as_slice() {
            [one] => Ok(*one),
            [] => Err(invalid_argument_diagnostic(format!("unsupported grammar profile '{}'", input.trim()))),
            many => Err(invalid_argument_diagnostic(format!(
                "ambiguous grammar profile '{}': declared by {}",
                input.trim(),
                many.iter().map(|p| p.family.as_str()).collect::<Vec<_>>().join(", ")
            ))),
        }
    }
}

impl Serialize for GrammarProfile {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.name {
            Some(name) => serializer.serialize_str(name),
            None => serializer.serialize_none(),
        }
    }
}

impl<'de> Deserialize<'de> for GrammarProfile {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Option::<String>::deserialize(deserializer)?;
        match raw {
            Some(spelling) => GrammarProfile::from_str(&spelling).map_err(|err| serde::de::Error::custom(err.message)),
            None => Err(serde::de::Error::custom("an unprofiled GrammarProfile cannot be deserialized without its family")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GrammarParseOutcomeWire")]
pub struct GrammarParseOutcome {
    pub api_version: String,
    pub grammar: GrammarFamily,
    pub profile: GrammarProfile,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GrammarAstDumpOutcomeWire")]
pub struct GrammarAstDumpOutcome {
    pub api_version: String,
    pub grammar: GrammarFamily,
    pub profile: GrammarProfile,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
    pub ast_dump: Option<AstDumpPayload>,
}

// `2.2.0` (SV-CORPUS-GRAD.13c.2v.16): a typed outcome reads its `profile` back WITHIN its own `grammar` — a
// profile spelling names an edition of one family, and two families may declare the same spelling (the
// SystemVerilog preprocessor reads the SystemVerilog family's editions). The wire shape is unchanged.
#[derive(Deserialize)]
struct GrammarParseOutcomeWire {
    api_version: String,
    grammar: GrammarFamily,
    profile: Option<String>,
    status: ParseStatus,
    diagnostic: Option<ParseDiagnostic>,
}

#[derive(Deserialize)]
struct GrammarAstDumpOutcomeWire {
    api_version: String,
    grammar: GrammarFamily,
    profile: Option<String>,
    status: ParseStatus,
    diagnostic: Option<ParseDiagnostic>,
    ast_dump: Option<AstDumpPayload>,
}

/// An outcome's profile spelling resolved within its family; `None` is the family's unprofiled
/// dialect, and is refused for a family that declares profiles (its outcomes always name one).
fn outcome_profile(grammar: GrammarFamily, spelling: Option<String>) -> Result<GrammarProfile, String> {
    match spelling {
        Some(spelling) => grammar.profile(&spelling).map_err(|err| err.message),
        None if grammar.profiles().is_empty() => Ok(GrammarProfile { family: grammar, name: None }),
        None => Err(format!("an outcome of the profiled family '{grammar}' names no profile")),
    }
}

impl TryFrom<GrammarParseOutcomeWire> for GrammarParseOutcome {
    type Error = String;
    fn try_from(wire: GrammarParseOutcomeWire) -> Result<Self, String> {
        Ok(Self {
            profile: outcome_profile(wire.grammar, wire.profile)?,
            api_version: wire.api_version,
            grammar: wire.grammar,
            status: wire.status,
            diagnostic: wire.diagnostic,
        })
    }
}

impl TryFrom<GrammarAstDumpOutcomeWire> for GrammarAstDumpOutcome {
    type Error = String;
    fn try_from(wire: GrammarAstDumpOutcomeWire) -> Result<Self, String> {
        Ok(Self {
            profile: outcome_profile(wire.grammar, wire.profile)?,
            api_version: wire.api_version,
            grammar: wire.grammar,
            status: wire.status,
            diagnostic: wire.diagnostic,
            ast_dump: wire.ast_dump,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedAnnotationParseOutcome {
    pub api_version: String,
    pub family: String,
    pub backend: String,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedGrammarParseOutcome {
    pub api_version: String,
    pub grammar: String,
    pub profile: String,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedGrammarAstDumpOutcome {
    pub api_version: String,
    pub grammar: String,
    pub profile: String,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
    pub ast_dump: Option<AstDumpPayload>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingApiContract {
    pub api_version: String,
    pub schema_version: u32,
    pub supports_generated_backend: bool,
    pub deterministic_by_default: bool,
    pub supported_families: Vec<AnnotationFamily>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParserEmbeddingApiContract {
    pub api_version: String,
    pub schema_version: u32,
    pub deterministic_by_default: bool,
    pub input_ownership_model: InputOwnershipModel,
    pub parse_session_model: ParseSessionModel,
    pub zero_copy_input_boundary: bool,
    pub stable_diagnostic_codes: Vec<String>,
    pub stable_diagnostic_location_fields: Vec<String>,
    pub supported_grammars: Vec<GrammarFamily>,
    pub supported_profiles: Vec<GrammarProfile>,
    pub profile_matrix: Vec<GrammarProfileBinding>,
    /// Every registered downstream family → `true` (registration IS the generated backend).
    pub generated_backends: std::collections::BTreeMap<String, bool>,
    /// The families that publish a downstream contract identity, keyed by family name.
    pub family_contracts: std::collections::BTreeMap<String, FamilyContract>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrammarProfileBinding {
    pub grammar: GrammarFamily,
    pub profiles: Vec<GrammarProfile>,
}

/// Returns stable contract metadata for embedding users.
pub fn embedding_api_contract() -> EmbeddingApiContract {
    EmbeddingApiContract {
        api_version: EMBEDDING_API_VERSION.to_string(),
        schema_version: EMBEDDING_API_SCHEMA_VERSION,
        supports_generated_backend: generated_backend_enabled(),
        deterministic_by_default: true,
        supported_families: vec![AnnotationFamily::Return, AnnotationFamily::Semantic],
    }
}

fn invalid_argument_diagnostic(message: String) -> ParseDiagnostic {
    ParseDiagnostic::new("E_INVALID_ARGUMENT", message)
}

fn invalid_limits_diagnostic(message: impl Into<String>) -> ParseDiagnostic {
    ParseDiagnostic::new("E_INVALID_LIMITS", message)
}

fn input_too_large_diagnostic(message: impl Into<String>) -> ParseDiagnostic {
    ParseDiagnostic::new("E_INPUT_TOO_LARGE", message)
}

fn backend_unavailable_diagnostic(message: impl Into<String>) -> ParseDiagnostic {
    ParseDiagnostic::new("E_BACKEND_UNAVAILABLE", message)
}

fn parse_failure_diagnostic(message: impl Into<String>) -> ParseDiagnostic {
    ParseDiagnostic::new("E_PARSE_FAILURE", message)
}

fn parse_error_position(error: &ParseError) -> usize {
    match error {
        ParseError::UnexpectedEof { position }
        | ParseError::UnexpectedToken { position, .. }
        | ParseError::InvalidSyntax { position, .. }
        | ParseError::Backtrack { position }
        | ParseError::RecursionDepthExceeded { position, .. }
        | ParseError::ContextualError { position, .. }
        // `ENGINE-UNIVERSAL-SERVICES.61`(a): the ceiling label carries the SURFACE
        // position of the error it wraps, so an embedder's reported location is
        // byte-identical to the unlabelled one.
        | ParseError::RecursionCeilingContacted { position, .. } => *position,
    }
}

fn clamp_to_char_boundary(input: &str, byte_offset: usize) -> usize {
    let mut clamped = byte_offset.min(input.len());
    while clamped > 0 && !input.is_char_boundary(clamped) {
        clamped -= 1;
    }
    clamped
}

fn parse_diagnostic_location(input: &str, byte_offset: usize) -> ParseDiagnosticLocation {
    let byte_offset = clamp_to_char_boundary(input, byte_offset);
    let mut line = 1usize;
    let mut column = 1usize;
    for ch in input[..byte_offset].chars() {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    ParseDiagnosticLocation {
        byte_offset,
        line,
        column,
    }
}

fn generated_parse_failure_diagnostic(
    parser_label: &str,
    input: &str,
    error: ParseError,
) -> ParseDiagnostic {
    ParseDiagnostic::with_location(
        "E_PARSE_FAILURE",
        format!("generated {} parse failed: {}", parser_label, error),
        parse_diagnostic_location(input, parse_error_position(&error)),
    )
}


/// Parses a single annotation payload using the selected parser family/backend.
///
/// This API intentionally returns a structured outcome instead of exposing
/// internal AST/parser types, so embedders are insulated from internal refactors.
pub fn parse_annotation(
    family: AnnotationFamily,
    backend: ParserBackend,
    input: &str,
) -> ParseOutcome {
    parse_annotation_with_limits(family, backend, input, &ParseLimits::default())
}

/// Parses a single annotation payload using explicit parse limits.
///
/// This allows embedders to tighten bounds per call site while preserving
/// deterministic and structured outcomes.
pub fn parse_annotation_with_limits(
    family: AnnotationFamily,
    backend: ParserBackend,
    input: &str,
    limits: &ParseLimits,
) -> ParseOutcome {
    match run_parse(family, backend, input, limits) {
        Ok(()) => ParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            family,
            backend,
            status: ParseStatus::Success,
            diagnostic: None,
        },
        Err(diagnostic) => ParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            family,
            backend,
            status: ParseStatus::Failure,
            diagnostic: Some(diagnostic),
        },
    }
}

/// Idiomatic Rust Result-based annotation parse API.
///
/// This wrapper is intended for Rust projects that prefer `Result` error flow.
pub fn parse_annotation_result(
    family: AnnotationFamily,
    backend: ParserBackend,
    input: &str,
) -> Result<(), ParseDiagnostic> {
    parse_annotation_with_limits_result(family, backend, input, &ParseLimits::default())
}

/// Result-based annotation parse API with explicit input limits.
pub fn parse_annotation_with_limits_result(
    family: AnnotationFamily,
    backend: ParserBackend,
    input: &str,
    limits: &ParseLimits,
) -> Result<(), ParseDiagnostic> {
    run_parse(family, backend, input, limits)
}

/// Language-neutral annotation parse API using string names.
///
/// This entry point is useful for FFI/binding layers that pass string identifiers.
pub fn parse_annotation_named(
    family: &str,
    backend: &str,
    input: &str,
) -> NamedAnnotationParseOutcome {
    parse_annotation_named_with_limits(family, backend, input, &ParseLimits::default())
}

/// Language-neutral annotation parse API using string names and explicit limits.
pub fn parse_annotation_named_with_limits(
    family: &str,
    backend: &str,
    input: &str,
    limits: &ParseLimits,
) -> NamedAnnotationParseOutcome {
    match parse_annotation_named_with_limits_result(family, backend, input, limits) {
        Ok(()) => NamedAnnotationParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            family: family.to_string(),
            backend: backend.to_string(),
            status: ParseStatus::Success,
            diagnostic: None,
        },
        Err(diagnostic) => NamedAnnotationParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            family: family.to_string(),
            backend: backend.to_string(),
            status: ParseStatus::Failure,
            diagnostic: Some(diagnostic),
        },
    }
}

/// Result-based language-neutral annotation parse API using string names.
pub fn parse_annotation_named_with_limits_result(
    family: &str,
    backend: &str,
    input: &str,
    limits: &ParseLimits,
) -> Result<(), ParseDiagnostic> {
    let family = AnnotationFamily::from_str(family)?;
    let backend = ParserBackend::from_str(backend)?;
    run_parse(family, backend, input, limits)
}

/// Parses a full grammar input using a stable profile-aware parser entry point.
pub fn parse_grammar_profile(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
) -> GrammarParseOutcome {
    parse_grammar_profile_with_limits(grammar, profile, input, &ParseLimits::default())
}

/// Parses a full grammar input using explicit input limits.
pub fn parse_grammar_profile_with_limits(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    limits: &ParseLimits,
) -> GrammarParseOutcome {
    match run_grammar_parse(grammar, profile, input, limits) {
        Ok(()) => GrammarParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar,
            profile,
            status: ParseStatus::Success,
            diagnostic: None,
        },
        Err(diagnostic) => GrammarParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar,
            profile,
            status: ParseStatus::Failure,
            diagnostic: Some(diagnostic),
        },
    }
}

/// Idiomatic Rust Result-based grammar parse API.
pub fn parse_grammar_profile_result(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
) -> Result<(), ParseDiagnostic> {
    parse_grammar_profile_with_limits_result(grammar, profile, input, &ParseLimits::default())
}

/// Result-based grammar parse API with explicit input limits.
pub fn parse_grammar_profile_with_limits_result(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    limits: &ParseLimits,
) -> Result<(), ParseDiagnostic> {
    run_grammar_parse(grammar, profile, input, limits)
}

/// Language-neutral grammar parse API using string names.
pub fn parse_grammar_profile_named(
    grammar: &str,
    profile: &str,
    input: &str,
) -> NamedGrammarParseOutcome {
    parse_grammar_profile_named_with_limits(grammar, profile, input, &ParseLimits::default())
}

/// The clause a grammar names for an input it refused: its `@refusal` rules, live in a second pass over
/// the same bytes (`ENGINE-UNIVERSAL-SERVICES.123`). `Ok(None)` when no rule matches, or when the grammar
/// declares none, which today is every family but `systemverilog_preprocessor`. Ask after a parse reports
/// failure: it costs one more parse of the input, and it never changes that verdict.
pub fn read_grammar_refusal_named(
    grammar: &str,
    profile: &str,
    input: &str,
) -> Result<Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal>, ParseDiagnostic> {
    let family = GrammarFamily::from_str(grammar)?;
    family.profile(profile)?;
    Ok(registry::read_grammar_refusal(grammar, Some(profile), input))
}

/// Language-neutral grammar parse API using string names with explicit limits.
pub fn parse_grammar_profile_named_with_limits(
    grammar: &str,
    profile: &str,
    input: &str,
    limits: &ParseLimits,
) -> NamedGrammarParseOutcome {
    match parse_grammar_profile_named_with_limits_result(grammar, profile, input, limits) {
        Ok(()) => NamedGrammarParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar: grammar.to_string(),
            profile: profile.to_string(),
            status: ParseStatus::Success,
            diagnostic: None,
        },
        Err(diagnostic) => NamedGrammarParseOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar: grammar.to_string(),
            profile: profile.to_string(),
            status: ParseStatus::Failure,
            diagnostic: Some(diagnostic),
        },
    }
}

/// Result-based language-neutral grammar parse API using string names.
pub fn parse_grammar_profile_named_with_limits_result(
    grammar: &str,
    profile: &str,
    input: &str,
    limits: &ParseLimits,
) -> Result<(), ParseDiagnostic> {
    let grammar = GrammarFamily::from_str(grammar)?;
    let profile = grammar.profile(profile)?;
    run_grammar_parse(grammar, profile, input, limits)
}

/// Parses a full grammar input and returns deterministic parser-returned AST dump payload.
pub fn parse_grammar_profile_ast_dump(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    options: &AstDumpOptions,
) -> GrammarAstDumpOutcome {
    parse_grammar_profile_ast_dump_with_limits(
        grammar,
        profile,
        input,
        &ParseLimits::default(),
        options,
    )
}

/// Parses a full grammar input with explicit limits and returns parser-returned AST dump payload.
pub fn parse_grammar_profile_ast_dump_with_limits(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    limits: &ParseLimits,
    options: &AstDumpOptions,
) -> GrammarAstDumpOutcome {
    match parse_grammar_profile_ast_dump_with_limits_result(
        grammar, profile, input, limits, options,
    ) {
        Ok(ast_dump) => GrammarAstDumpOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar,
            profile,
            status: ParseStatus::Success,
            diagnostic: None,
            ast_dump: Some(ast_dump),
        },
        Err(diagnostic) => GrammarAstDumpOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar,
            profile,
            status: ParseStatus::Failure,
            diagnostic: Some(diagnostic),
            ast_dump: None,
        },
    }
}

/// Idiomatic Rust Result-based grammar AST dump API.
pub fn parse_grammar_profile_ast_dump_result(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    options: &AstDumpOptions,
) -> Result<AstDumpPayload, ParseDiagnostic> {
    parse_grammar_profile_ast_dump_with_limits_result(
        grammar,
        profile,
        input,
        &ParseLimits::default(),
        options,
    )
}

/// Result-based grammar AST dump API with explicit input limits.
pub fn parse_grammar_profile_ast_dump_with_limits_result(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    limits: &ParseLimits,
    options: &AstDumpOptions,
) -> Result<AstDumpPayload, ParseDiagnostic> {
    run_grammar_parse_ast_dump(grammar, profile, input, limits, options)
}

/// Language-neutral grammar AST dump API using string names.
pub fn parse_grammar_profile_ast_dump_named(
    grammar: &str,
    profile: &str,
    input: &str,
    options: &AstDumpOptions,
) -> NamedGrammarAstDumpOutcome {
    parse_grammar_profile_ast_dump_named_with_limits(
        grammar,
        profile,
        input,
        &ParseLimits::default(),
        options,
    )
}

/// Language-neutral grammar AST dump API with explicit limits.
pub fn parse_grammar_profile_ast_dump_named_with_limits(
    grammar: &str,
    profile: &str,
    input: &str,
    limits: &ParseLimits,
    options: &AstDumpOptions,
) -> NamedGrammarAstDumpOutcome {
    match parse_grammar_profile_ast_dump_named_with_limits_result(
        grammar, profile, input, limits, options,
    ) {
        Ok(ast_dump) => NamedGrammarAstDumpOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar: grammar.to_string(),
            profile: profile.to_string(),
            status: ParseStatus::Success,
            diagnostic: None,
            ast_dump: Some(ast_dump),
        },
        Err(diagnostic) => NamedGrammarAstDumpOutcome {
            api_version: EMBEDDING_API_VERSION.to_string(),
            grammar: grammar.to_string(),
            profile: profile.to_string(),
            status: ParseStatus::Failure,
            diagnostic: Some(diagnostic),
            ast_dump: None,
        },
    }
}

/// Result-based language-neutral grammar AST dump API using string names.
pub fn parse_grammar_profile_ast_dump_named_with_limits_result(
    grammar: &str,
    profile: &str,
    input: &str,
    limits: &ParseLimits,
    options: &AstDumpOptions,
) -> Result<AstDumpPayload, ParseDiagnostic> {
    let grammar = GrammarFamily::from_str(grammar)?;
    let profile = grammar.profile(profile)?;
    run_grammar_parse_ast_dump(grammar, profile, input, limits, options)
}

fn run_parse(
    family: AnnotationFamily,
    backend: ParserBackend,
    input: &str,
    limits: &ParseLimits,
) -> Result<(), ParseDiagnostic> {
    validate_input_limits(input, limits)?;
    match (family, backend) {
        (AnnotationFamily::Return, ParserBackend::Bootstrap) => parse_bootstrap_return(input),
        (AnnotationFamily::Return, ParserBackend::Generated) => parse_generated_return(input),
        (AnnotationFamily::Semantic, ParserBackend::Bootstrap) => parse_bootstrap_semantic(input),
        (AnnotationFamily::Semantic, ParserBackend::Generated) => parse_generated_semantic(input),
    }
}

#[derive(Debug, Serialize)]
struct AstDumpTruncationDiagnostic {
    pgen_dump_contract_version: u32,
    kind: &'static str,
    truncated: bool,
    dump_kind: &'static str,
    max_bytes: usize,
    full_bytes: usize,
    reason: &'static str,
}

fn validate_ast_dump_options(options: &AstDumpOptions) -> Result<(), ParseDiagnostic> {
    if matches!(options.max_ast_bytes, Some(0)) {
        return Err(invalid_limits_diagnostic(
            "max_ast_bytes must be greater than 0",
        ));
    }
    Ok(())
}

fn canonicalize_json_value(value: JsonValue) -> JsonValue {
    match value {
        JsonValue::Array(values) => {
            JsonValue::Array(values.into_iter().map(canonicalize_json_value).collect())
        }
        JsonValue::Object(map) => {
            let mut entries = map.into_iter().collect::<Vec<_>>();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            let mut normalized = serde_json::Map::new();
            for (key, value) in entries {
                normalized.insert(key, canonicalize_json_value(value));
            }
            JsonValue::Object(normalized)
        }
        other => other,
    }
}

fn serialize_canonical_json<T: Serialize>(
    value: &T,
    pretty: bool,
) -> Result<String, ParseDiagnostic> {
    let value = serde_json::to_value(value).map_err(|err| {
        parse_failure_diagnostic(format!("failed to serialize parser AST payload: {}", err))
    })?;
    encode_canonical_json(value, pretty)
}

fn encode_canonical_json(value: JsonValue, pretty: bool) -> Result<String, ParseDiagnostic> {
    let normalized = canonicalize_json_value(value);
    if pretty {
        serde_json::to_string_pretty(&normalized).map_err(|err| {
            parse_failure_diagnostic(format!("failed to encode parser AST payload: {}", err))
        })
    } else {
        serde_json::to_string(&normalized).map_err(|err| {
            parse_failure_diagnostic(format!("failed to encode parser AST payload: {}", err))
        })
    }
}

/// Takes the tree, so that it is freed where it is encoded: on the stack it was parsed on.
fn encode_ast_dump_payload(
    ast_json: JsonValue,
    options: &AstDumpOptions,
) -> Result<AstDumpPayload, ParseDiagnostic> {
    let encoded = encode_canonical_json(ast_json, options.pretty)?;
    let full_bytes = encoded.len();
    let max_ast_bytes = options.max_ast_bytes;
    if let Some(max_bytes) = max_ast_bytes
        && full_bytes > max_bytes
    {
        let diagnostic = AstDumpTruncationDiagnostic {
            pgen_dump_contract_version: 1,
            kind: "pgen_ast_dump_truncation",
            truncated: true,
            dump_kind: "parser_return_ast",
            max_bytes,
            full_bytes,
            reason: "encoded parser AST JSON exceeded configured max bytes; payload omitted",
        };
        let encoded_diagnostic = serialize_canonical_json(&diagnostic, options.pretty)?;
        let emitted_bytes = encoded_diagnostic.len();
        if emitted_bytes > max_bytes {
            return Err(invalid_limits_diagnostic(format!(
                "max_ast_bytes {} is too small to fit truncation diagnostics (requires at least {} bytes)",
                max_bytes, emitted_bytes
            )));
        }
        return Ok(AstDumpPayload {
            dump_json: encoded_diagnostic,
            truncated: true,
            full_bytes,
            emitted_bytes,
        });
    }

    Ok(AstDumpPayload {
        dump_json: encoded,
        truncated: false,
        full_bytes,
        emitted_bytes: full_bytes,
    })
}

fn validate_input_limits(input: &str, limits: &ParseLimits) -> Result<(), ParseDiagnostic> {
    if limits.max_input_bytes == 0 {
        return Err(invalid_limits_diagnostic(
            "max_input_bytes must be greater than 0",
        ));
    }

    let input_len = input.len();
    if input_len > limits.max_input_bytes {
        return Err(input_too_large_diagnostic(format!(
            "input size {} bytes exceeds max_input_bytes {}",
            input_len, limits.max_input_bytes
        )));
    }

    Ok(())
}

fn parse_bootstrap_return(input: &str) -> Result<(), ParseDiagnostic> {
    let logger = runtime_logger("embedding.bootstrap.return_annotation");
    UnifiedReturnAST::parse_bootstrap(input, &logger)
        .map(|_| ())
        .map_err(|err| parse_failure_diagnostic(format!("bootstrap return parse failed: {}", err)))
}

fn parse_bootstrap_semantic(input: &str) -> Result<(), ParseDiagnostic> {
    let logger = runtime_logger("embedding.bootstrap.semantic_annotation");
    UnifiedSemanticAST::parse_bootstrap(input, &logger)
        .map(|_| ())
        .map_err(|err| {
            parse_failure_diagnostic(format!("bootstrap semantic parse failed: {}", err))
        })
}

fn parse_generated_return(input: &str) -> Result<(), ParseDiagnostic> {
    #[cfg(feature = "generated_parsers")]
    {
        use crate::generated_parsers::return_annotation::Return_annotationParser;
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut parser = Return_annotationParser::new(
            input,
            &node_arena,
            crate::ast_pipeline::runtime_logger_box("embedding.generated.return_annotation"),
        );
        // The generated backend reads the tree it parsed, as the pipeline's template loader does
        // (`AstPipeline`'s generated return-template load): a template the grammar accepts and the loader refuses,
        // a number literal or an index that does not fit (`ANNOTATION-CONTRACT.15`), is refused here too, as the
        // bootstrap backend refuses it.
        let tree = parser
            .parse_full_return_annotation()
            .map_err(|err| generated_parse_failure_diagnostic("return", input, err))?;
        let logger = runtime_logger("embedding.generated.return_annotation.load");
        UnifiedReturnAST::parse_generated_return_annotation(input, &tree, &logger)
            .map(|_| ())
            .map_err(|err| parse_failure_diagnostic(format!("generated return template could not be read: {}", err)))
    }
    #[cfg(not(feature = "generated_parsers"))]
    {
        let _ = input;
        Err(backend_unavailable_diagnostic(
            "generated parser backend requires feature `generated_parsers`",
        ))
    }
}

fn parse_generated_semantic(input: &str) -> Result<(), ParseDiagnostic> {
    #[cfg(feature = "generated_parsers")]
    {
        use crate::generated_parsers::semantic_annotation::Semantic_annotationParser;
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut parser = Semantic_annotationParser::new(
            input,
            &node_arena,
            crate::ast_pipeline::runtime_logger_box("embedding.generated.semantic_annotation"),
        );
        parser
            .parse_full_semantic_annotation()
            .map(|_| ())
            .map_err(|err| generated_parse_failure_diagnostic("semantic", input, err))
    }
    #[cfg(not(feature = "generated_parsers"))]
    {
        let _ = input;
        Err(backend_unavailable_diagnostic(
            "generated parser backend requires feature `generated_parsers`",
        ))
    }
}

// `SV-CORPUS-GRAD.8c.3` — every SystemVerilog/VHDL embedding entry runs its
// generated-parser work on a dedicated 256 MiB-stack thread
// (`crate::dedicated_parse_stack`), so the engine's 4096-frame recursion
// ceiling fires as a clean `E_PARSE_FAILURE` diagnostic before the OS guard
// page can SIGABRT the HOST process (measured: a ~400-deep parenthesized SV
// expression — ≈4 KB of text — hard-aborted a release embedder at the default
// 8 MB main stack; the ceiling needs ≈8 MB release / ≈70 MB debug of real
// stack). Spawn-per-call (~50–100 µs) is noise against ms-scale HDL file
// parses and preserves host-side parallelism. A worker panic maps to a
// structured diagnostic — an embedding boundary must never abort the host
// (the same contract the regex RGX-0085 worker established; the regex path
// keeps its own worker + nesting pre-check, untouched).
// `ENGINE-UNIVERSAL-SERVICES.117` (2026-09-30): the two arms below are keyed on the feature ALONE,
// as they have been since 2026-02-18. Until this commit a stray per-family attribute
// (`#[cfg(all(feature = "generated_parsers", any(has_generated_systemverilog_parser,
// has_generated_vhdl_parser)))]`, `a49061655`) sat above the first arm, separated from it by a
// blank line: the item it had belonged to was deleted and the attribute left behind, and a Rust
// attribute binds to the NEXT item across any number of blank lines. So the first arm existed
// only when an SV or VHDL parser was registered and the second only without the feature — and
// under the full feature set with only the two meta parsers present (every cold clone's bootstrap
// state) NEITHER existed and the crate did not compile (`error[E0425]: cannot find function
// generated_backend_enabled`, measured in the CI mirror's export). A warm tree, whose `generated/`
// carries every family, could not see it. The control that goes RED on the parent commit:
// `docs/tasks/artifacts/engine_universal_services/eus117_bare_clone/orphan_cfg_scan.py`.
#[cfg(feature = "generated_parsers")]
fn generated_backend_enabled() -> bool {
    true
}

#[cfg(not(feature = "generated_parsers"))]
fn generated_backend_enabled() -> bool {
    false
}

/// Returns stable grammar-parser contract metadata for embedding users: every field DERIVED from
/// the registry the build wrote and from the families' own declarations.
pub fn parser_embedding_api_contract() -> ParserEmbeddingApiContract {
    let families = GrammarFamily::registered();
    let profile_matrix: Vec<GrammarProfileBinding> = families
        .iter()
        .map(|family| GrammarProfileBinding { grammar: *family, profiles: family.profiles() })
        .collect();
    let supported_profiles: Vec<GrammarProfile> = profile_matrix.iter().flat_map(|b| b.profiles.iter().copied()).collect();
    let generated_backends: std::collections::BTreeMap<String, bool> =
        families.iter().map(|family| (family.as_str().to_string(), true)).collect();
    let family_contracts: std::collections::BTreeMap<String, FamilyContract> = families
        .iter()
        .filter_map(|family| registry::family_contract(family.as_str()).map(|c| (family.as_str().to_string(), c.clone())))
        .collect();
    ParserEmbeddingApiContract {
        api_version: EMBEDDING_API_VERSION.to_string(),
        schema_version: EMBEDDING_API_SCHEMA_VERSION,
        deterministic_by_default: true,
        input_ownership_model: InputOwnershipModel::BorrowedStr,
        parse_session_model: ParseSessionModel::StatelessPerCall,
        zero_copy_input_boundary: true,
        stable_diagnostic_codes: vec![
            "E_BACKEND_UNAVAILABLE".to_string(),
            "E_INPUT_TOO_LARGE".to_string(),
            "E_INVALID_ARGUMENT".to_string(),
            "E_INVALID_LIMITS".to_string(),
            "E_PARSE_FAILURE".to_string(),
            "E_UNSUPPORTED_PROFILE".to_string(),
        ],
        stable_diagnostic_location_fields: vec![
            "byte_offset".to_string(),
            "line".to_string(),
            "column".to_string(),
        ],
        supported_grammars: families,
        supported_profiles,
        profile_matrix,
        generated_backends,
        family_contracts,
    }
}

/// The surface position a registry error string names (`… at position N …`), for the diagnostic's
/// location; `0` when the message carries none.
fn registry_error_position(message: &str) -> usize {
    message
        .rsplit_once("at position ")
        .and_then(|(_, tail)| tail.split(|c: char| !c.is_ascii_digit()).next().and_then(|s| s.parse::<usize>().ok()))
        .unwrap_or(0)
}

fn registry_parse_failure_diagnostic(family: GrammarFamily, input: &str, message: String) -> ParseDiagnostic {
    ParseDiagnostic::with_location(
        "E_PARSE_FAILURE",
        format!("generated {} parse failed: {}", family, message),
        parse_diagnostic_location(input, registry_error_position(&message)),
    )
}

fn run_grammar_parse(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    limits: &ParseLimits,
) -> Result<(), ParseDiagnostic> {
    validate_input_limits(input, limits)?;
    if profile.family() != grammar {
        return Err(unsupported_profile_diagnostic(grammar.as_str(), profile.as_str()));
    }
    // The registry's ONE template runs the family's own stack policy (the neutral default is a
    // dedicated parse thread sized by the host — the Stack-Robustness Contract — a family may
    // narrow it); the profile was resolved through the family's own alias map when it was built.
    match registry::parse_sample_detail_with_profile(grammar.as_str(), input, profile.name) {
        Some(Ok(())) => Ok(()),
        Some(Err(message)) => Err(registry_parse_failure_diagnostic(grammar, input, message)),
        None => Err(backend_unavailable_diagnostic(format!(
            "{} parser backend is not registered in this build (the `generated_parsers` feature and the family's generated artifact are required)",
            grammar
        ))),
    }
}

fn run_grammar_parse_ast_dump(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    limits: &ParseLimits,
    options: &AstDumpOptions,
) -> Result<AstDumpPayload, ParseDiagnostic> {
    validate_input_limits(input, limits)?;
    if profile.family() != grammar {
        return Err(unsupported_profile_diagnostic(grammar.as_str(), profile.as_str()));
    }
    validate_ast_dump_options(options)?;
    // `ENGINE-UNIVERSAL-SERVICES.152`: the dump is encoded where the parse ran. A tree is as deep as its input, and the
    // caller's stack is the caller's (the Stack-Robustness Contract): only text crosses to it.
    let encoding = options.clone();
    match registry::read_sample_ast_json(grammar.as_str(), input, profile.name, move |tree| encode_ast_dump_payload(tree, &encoding)) {
        Some(Ok(payload)) => payload,
        Some(Err(message)) => Err(registry_parse_failure_diagnostic(grammar, input, message)),
        None => Err(backend_unavailable_diagnostic(format!(
            "{} parser backend is not registered in this build (the `generated_parsers` feature and the family's generated artifact are required)",
            grammar
        ))),
    }
}

fn unsupported_profile_diagnostic(grammar: &str, profile: &str) -> ParseDiagnostic {
    ParseDiagnostic::new(
        "E_UNSUPPORTED_PROFILE",
        format!("profile '{}' is not supported for grammar '{}'", profile, grammar),
    )
}

/// The typed outcome for a family-module shim: the family and profile are the module's own, so
/// resolution cannot fail on a build that compiled the module in.
#[doc(hidden)]
pub fn parse_grammar_profile_named_typed(grammar: &str, profile: &str, input: &str, limits: &ParseLimits) -> GrammarParseOutcome {
    let family = GrammarFamily::from_str(grammar).expect("a family module's own family is registered");
    let profile = family.profile(profile).expect("a family module's own profile is declared by its grammar");
    parse_grammar_profile_with_limits(family, profile, input, limits)
}

#[doc(hidden)]
pub fn parse_grammar_profile_ast_dump_named_typed(grammar: &str, profile: &str, input: &str, limits: &ParseLimits, options: &AstDumpOptions) -> GrammarAstDumpOutcome {
    let family = GrammarFamily::from_str(grammar).expect("a family module's own family is registered");
    let profile = family.profile(profile).expect("a family module's own profile is declared by its grammar");
    parse_grammar_profile_ast_dump_with_limits(family, profile, input, limits, options)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ENGINE-UNIVERSAL-SERVICES.112` slice 3: the tests resolve families and profiles the way a
    /// host does — through the registry — instead of naming enum variants the API no longer has.
    ///
    /// `.112` CORRECTED (`PGEN-ENGINE-UNIVERSAL-SERVICES-0194`, 2026-09-30): a family is registered
    /// only when its generated parser is compiled in, so every test that resolves one is gated on
    /// `generated_parsers` — `embedding_api_gate` runs this module WITHOUT the feature first (the
    /// stability posture the cold bootstrap builds in), and slice 3 left fifteen registry-resolving
    /// tests in that run: `sota-exit-gate` on `50a97d00c` read `22 passed; 15 failed` there while
    /// the featured run read 37/0. The feature-independent surface (annotation families, backends,
    /// limits, error codes) stays under test in both runs.
    #[cfg(feature = "generated_parsers")]
    fn fam(name: &str) -> GrammarFamily {
        GrammarFamily::from_str(name).unwrap_or_else(|err| panic!("family {name}: {}", err.message))
    }
    #[cfg(feature = "generated_parsers")]
    fn prof(family: &str, spelling: &str) -> GrammarProfile {
        fam(family).profile(spelling).unwrap_or_else(|err| panic!("profile {family}/{spelling}: {}", err.message))
    }

    #[derive(Debug, Deserialize)]
    struct RegexParserIntegrationContractCase {
        name: String,
        input: String,
        #[serde(default)]
        required_rule_names: Vec<String>,
        #[serde(default)]
        forbidden_rule_names: Vec<String>,
        #[serde(default)]
        expected_rule_texts: std::collections::BTreeMap<String, Vec<String>>,
    }

    #[derive(Debug, Deserialize)]
    struct RegexParserIntegrationContractManifest {
        version: u32,
        integration_contract_version: String,
        parser_release_version: String,
        grammar: String,
        profile: String,
        required_generated_backend_flag: String,
        required_generated_backend_feature: String,
        required_generated_backend_artifact: String,
        generated_backend_env_override: String,
        ast_dump_schema_version: u32,
        frontend_json_artifact: String,
        frontend_json_role: String,
        stable_diagnostic_location_fields: Vec<String>,
        success_samples: Vec<RegexParserIntegrationContractCase>,
        failure_samples: Vec<RegexParserIntegrationContractCase>,
    }

    fn regex_parser_integration_contract_manifest() -> RegexParserIntegrationContractManifest {
        serde_json::from_str(include_str!(
            "../test_data/grammar_quality/regex_parser_integration_contract_v1.json"
        ))
        .expect("valid regex parser integration contract manifest")
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    fn regex_ast_dump_json(input: &str) -> serde_json::Value {
        crate::parser_registry::parse_sample_ast_json_with_profile("regex", input, None)
            .expect("the regex parser is registered")
            .expect("generated regex ast json")
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    fn collect_rule_spans(node: &serde_json::Value, rule_name: &str, spans: &mut Vec<(u64, u64)>) {
        let mut work: Vec<&serde_json::Value> = vec![node];
        while let Some(current) = work.pop() {
            match current {
                serde_json::Value::Array(values) => {
                    for value in values.iter().rev() {
                        work.push(value);
                    }
                }
                serde_json::Value::Object(object) => {
                    if object.get("rule_name").and_then(serde_json::Value::as_str)
                        == Some(rule_name)
                    {
                        let span = object
                            .get("span")
                            .and_then(serde_json::Value::as_object)
                            .expect("regex AST dump node must have span");
                        let start = span
                            .get("start")
                            .and_then(serde_json::Value::as_u64)
                            .expect("regex AST dump node span.start must be numeric");
                        let end = span
                            .get("end")
                            .and_then(serde_json::Value::as_u64)
                            .expect("regex AST dump node span.end must be numeric");
                        spans.push((start, end));
                    }

                    if let Some(content) =
                        object.get("content").and_then(serde_json::Value::as_object)
                    {
                        for payload in content.values().rev() {
                            work.push(payload);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    fn regex_rule_spans(node: &serde_json::Value, rule_name: &str) -> Vec<(u64, u64)> {
        let mut spans = Vec::new();
        collect_rule_spans(node, rule_name, &mut spans);
        spans
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    fn regex_rule_texts(input: &str, node: &serde_json::Value, rule_name: &str) -> Vec<String> {
        regex_rule_spans(node, rule_name)
            .into_iter()
            .map(|(start, end)| {
                input
                    .get(start as usize..end as usize)
                    .expect("regex AST dump span must map back to original input")
                    .to_string()
            })
            .collect()
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    fn assert_regex_ast_dump_node_schema(node: &serde_json::Value) {
        let object = node
            .as_object()
            .expect("regex AST dump node must be a JSON object");
        let rule_name = object
            .get("rule_name")
            .and_then(serde_json::Value::as_str)
            .expect("regex AST dump node must have rule_name");
        assert!(
            !rule_name.is_empty(),
            "regex AST dump node rule_name must be non-empty"
        );
        let span = object
            .get("span")
            .and_then(serde_json::Value::as_object)
            .expect("regex AST dump node must have span");
        let start = span
            .get("start")
            .and_then(serde_json::Value::as_u64)
            .expect("regex AST dump node span.start must be numeric");
        let end = span
            .get("end")
            .and_then(serde_json::Value::as_u64)
            .expect("regex AST dump node span.end must be numeric");
        assert!(end >= start, "regex AST dump node span must be ordered");

        let content = object
            .get("content")
            .and_then(serde_json::Value::as_object)
            .expect("regex AST dump node must have externally tagged content");
        assert_eq!(
            content.len(),
            1,
            "regex AST dump node content must have exactly one active variant"
        );
        let (variant, payload) = content.iter().next().expect("content variant");
        match variant.as_str() {
            "Terminal" | "TransformedTerminal" => {
                payload
                    .as_str()
                    .expect("terminal payload must be encoded as a string");
            }
            "Sequence" => {
                for child in payload
                    .as_array()
                    .expect("sequence payload must be an array")
                {
                    assert_regex_ast_dump_node_schema(child);
                }
            }
            "Alternative" => assert_regex_ast_dump_node_schema(payload),
            "Quantified" => {
                let quantified = payload
                    .as_array()
                    .expect("quantified payload must be an array");
                assert_eq!(
                    quantified.len(),
                    2,
                    "quantified payload must contain node array and quantifier marker"
                );
                for child in quantified[0]
                    .as_array()
                    .expect("quantified payload first element must be an array")
                {
                    assert_regex_ast_dump_node_schema(child);
                }
                quantified[1]
                    .as_str()
                    .expect("quantified payload second element must be a quantifier string");
            }
            "Json" => {
                // Strategy 3a / codegen-fix path: when a rule applies its
                // declared return annotation, its ParseContent becomes
                // `Json(value)` carrying the typed shape directly. The
                // payload is a free-form `serde_json::Value` (not a
                // ParseNode subtree), so structural recursion stops here.
                let _ = payload;
            }
            other => panic!("unexpected regex AST dump content variant {}", other),
        }
    }

    #[test]
    fn embedding_api_contract_versions_are_stable() {
        let contract = embedding_api_contract();
        assert_eq!(contract.api_version, EMBEDDING_API_VERSION);
        assert_eq!(contract.schema_version, EMBEDDING_API_SCHEMA_VERSION);
        assert!(
            contract
                .supported_families
                .contains(&AnnotationFamily::Return)
        );
        assert!(
            contract
                .supported_families
                .contains(&AnnotationFamily::Semantic)
        );
    }

    #[test]
    fn bootstrap_return_smoke_parse_succeeds() {
        let outcome = parse_annotation(
            AnnotationFamily::Return,
            ParserBackend::Bootstrap,
            "$1.property",
        );
        assert_eq!(outcome.status, ParseStatus::Success);
        assert!(outcome.diagnostic.is_none());
    }

    #[test]
    fn bootstrap_semantic_smoke_parse_succeeds() {
        let outcome = parse_annotation(
            AnnotationFamily::Semantic,
            ParserBackend::Bootstrap,
            "@type: \"Expression\"",
        );
        assert_eq!(outcome.status, ParseStatus::Success);
        assert!(outcome.diagnostic.is_none());
    }

    #[test]
    fn parse_with_limits_rejects_input_that_exceeds_bound() {
        let limits = ParseLimits { max_input_bytes: 4 };
        let outcome = parse_annotation_with_limits(
            AnnotationFamily::Return,
            ParserBackend::Bootstrap,
            "$12345",
            &limits,
        );
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected size limit diagnostic");
        assert_eq!(diagnostic.code, "E_INPUT_TOO_LARGE");
    }

    #[test]
    fn parse_with_limits_rejects_invalid_zero_max_input_bytes() {
        let limits = ParseLimits { max_input_bytes: 0 };
        let outcome = parse_annotation_with_limits(
            AnnotationFamily::Semantic,
            ParserBackend::Bootstrap,
            "@type: \"Expression\"",
            &limits,
        );
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected invalid limits diagnostic");
        assert_eq!(diagnostic.code, "E_INVALID_LIMITS");
    }

    #[test]
    fn parse_diagnostic_location_is_one_based_and_clamped_to_utf8_boundaries() {
        let location = parse_diagnostic_location("a\néz", 4);
        assert_eq!(location.byte_offset, 4);
        assert_eq!(location.line, 2);
        assert_eq!(location.column, 2);

        let clamped = parse_diagnostic_location("a\néz", 3);
        assert_eq!(clamped.byte_offset, 2);
        assert_eq!(clamped.line, 2);
        assert_eq!(clamped.column, 1);
    }

    #[test]
    fn generated_parse_failure_diagnostic_builds_machine_localizable_payload() {
        let diagnostic = generated_parse_failure_diagnostic(
            "regex",
            "a\n(",
            ParseError::Backtrack { position: 2 },
        );
        assert_eq!(diagnostic.code, "E_PARSE_FAILURE");
        let location = diagnostic
            .location
            .as_ref()
            .expect("generated parse failure should carry location");
        assert_eq!(location.byte_offset, 2);
        assert_eq!(location.line, 2);
        assert_eq!(location.column, 1);
    }

    #[test]
    fn parse_annotation_default_limits_allow_normal_input() {
        let outcome = parse_annotation(
            AnnotationFamily::Semantic,
            ParserBackend::Bootstrap,
            "@type: \"Expression\"",
        );
        assert_eq!(outcome.status, ParseStatus::Success);
        assert!(outcome.diagnostic.is_none());
    }

    #[test]
    fn result_wrapper_succeeds_for_bootstrap_return() {
        let result = parse_annotation_result(
            AnnotationFamily::Return,
            ParserBackend::Bootstrap,
            "$1.property",
        );
        assert!(result.is_ok());
    }

    #[test]
    fn named_annotation_entry_rejects_unknown_family() {
        let outcome = parse_annotation_named("unknown_family", "bootstrap", "$1");
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected invalid-argument diagnostic");
        assert_eq!(diagnostic.code, "E_INVALID_ARGUMENT");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn named_grammar_entry_rejects_unknown_profile() {
        let outcome =
            parse_grammar_profile_named("systemverilog", "unknown_profile", "module m; endmodule");
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected unsupported-profile diagnostic");
        // 2.0.0: a spelling the family's grammar does not declare is an unsupported PROFILE of a
        // known family (1.x said "invalid argument" because its typed enum had no such variant).
        assert_eq!(diagnostic.code, "E_UNSUPPORTED_PROFILE");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn from_str_and_as_str_aliases_are_stable() {
        assert_eq!(
            AnnotationFamily::from_str("return_annotation")
                .expect("family alias")
                .as_str(),
            "return"
        );
        assert_eq!(
            ParserBackend::from_str("generated")
                .expect("backend alias")
                .as_str(),
            "generated"
        );
        assert!(
            GrammarFamily::from_str("sv").is_err(),
            "2.0.0: a family is its registered spelling; the undocumented `sv` alias is gone"
        );
        assert_eq!(
            GrammarFamily::from_str("regex")
                .expect("grammar alias")
                .as_str(),
            "regex"
        );
        // 2.2.0: the SystemVerilog editions' spellings are declared by two families
        // (`systemverilog_preprocessor` reads the same editions), so they resolve within a family, and a
        // family-less read names both instead of choosing one.
        assert_eq!(
            GrammarFamily::from_str("systemverilog")
                .expect("family")
                .profile("ieee1800-2023")
                .expect("profile alias")
                .as_str(),
            "sv_2023"
        );
        let ambiguous = GrammarProfile::from_str("ieee1800-2023").expect_err("a spelling two families declare");
        assert!(
            ambiguous.message.contains("systemverilog") && ambiguous.message.contains("systemverilog_preprocessor"),
            "the family-less read names both families: {}",
            ambiguous.message
        );
        // 2.0.0: `regex` and `regex_default` are grammar-declared aliases of the regex grammar's
        // own default profile, so a resolved value carries the CANONICAL spelling `pcre2`.
        assert_eq!(
            GrammarProfile::from_str("regex")
                .expect("profile alias")
                .as_str(),
            "pcre2"
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_contract_exposes_profile_matrix() {
        let contract = parser_embedding_api_contract();
        assert_eq!(contract.api_version, EMBEDDING_API_VERSION);
        assert_eq!(contract.schema_version, EMBEDDING_API_SCHEMA_VERSION);
        assert_eq!(
            contract.input_ownership_model,
            InputOwnershipModel::BorrowedStr
        );
        assert_eq!(
            contract.parse_session_model,
            ParseSessionModel::StatelessPerCall
        );
        assert!(contract.zero_copy_input_boundary);
        assert_eq!(
            contract.stable_diagnostic_codes,
            vec![
                "E_BACKEND_UNAVAILABLE".to_string(),
                "E_INPUT_TOO_LARGE".to_string(),
                "E_INVALID_ARGUMENT".to_string(),
                "E_INVALID_LIMITS".to_string(),
                "E_PARSE_FAILURE".to_string(),
                "E_UNSUPPORTED_PROFILE".to_string(),
            ]
        );
        assert_eq!(
            contract.stable_diagnostic_location_fields,
            vec![
                "byte_offset".to_string(),
                "line".to_string(),
                "column".to_string(),
            ]
        );
        assert!(
            contract
                .supported_grammars
                .contains(&fam("systemverilog"))
        );
        assert!(contract.supported_grammars.contains(&fam("vhdl")));
        assert!(
            contract
                .supported_profiles
                .contains(&prof("systemverilog", "sv_2017"))
        );
        assert!(
            contract
                .supported_profiles
                .contains(&prof("systemverilog", "sv_2023"))
        );
        assert!(
            contract
                .supported_profiles
                .contains(&prof("vhdl", "vhdl_1076_2019"))
        );
        assert!(contract.supported_grammars.contains(&fam("regex")));
        assert!(
            contract
                .supported_profiles
                .contains(&prof("regex", "regex_default"))
        );
        assert_eq!(contract.generated_backends.get("regex"), Some(&true));
        let regex_contract = contract.family_contracts.get("regex").expect("the regex family publishes a contract identity");
        assert_eq!(regex_contract.integration_contract_version, crate::families::regex::INTEGRATION_CONTRACT_VERSION);
        assert_eq!(regex_contract.parser_release_version, crate::families::regex::PARSER_RELEASE_VERSION);
        assert_eq!(regex_contract.ast_dump_schema_version, crate::families::regex::AST_DUMP_SCHEMA_VERSION);
        assert_eq!(regex_contract.generated_backend_required_feature, "generated_parsers");
        assert_eq!(regex_contract.generated_backend_required_artifact, "generated/regex_parser.rs");
        assert_eq!(regex_contract.generated_backend_env_override, "PGEN_REGEX_PARSER_PATH");
        assert_eq!(regex_contract.frontend_json_artifact, "generated/regex.json");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn regex_parser_integration_contract_metadata_is_stable() {
        let manifest = regex_parser_integration_contract_manifest();
        let contract = parser_embedding_api_contract();

        assert_eq!(manifest.version, 1);
        assert_eq!(
            manifest.integration_contract_version,
            crate::families::regex::INTEGRATION_CONTRACT_VERSION
        );
        assert_eq!(
            manifest.parser_release_version,
            crate::families::regex::PARSER_RELEASE_VERSION
        );
        assert_eq!(manifest.grammar, "regex");
        assert_eq!(manifest.profile, "regex_default");
        assert_eq!(
            manifest.required_generated_backend_flag,
            "generated_backends[\"regex\"]"
        );
        assert_eq!(
            manifest.required_generated_backend_feature,
            "generated_parsers"
        );
        assert_eq!(
            manifest.required_generated_backend_artifact,
            "generated/regex_parser.rs"
        );
        assert_eq!(
            manifest.generated_backend_env_override,
            "PGEN_REGEX_PARSER_PATH"
        );
        assert_eq!(
            manifest.ast_dump_schema_version,
            crate::families::regex::AST_DUMP_SCHEMA_VERSION
        );
        assert_eq!(manifest.frontend_json_artifact, "generated/regex.json");
        assert!(
            manifest
                .frontend_json_role
                .contains("not a stable downstream runtime input"),
            "frontend JSON role should explain non-contractual downstream status"
        );
        assert_eq!(
            manifest.stable_diagnostic_location_fields,
            vec![
                "byte_offset".to_string(),
                "line".to_string(),
                "column".to_string(),
            ]
        );
        assert_eq!(manifest.success_samples.len(), 92);
        assert_eq!(manifest.failure_samples.len(), 26);
        assert_eq!(manifest.success_samples[0].name, "empty_regex");
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "named_recursion_conditional")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "bare_recursion_conditional")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "numeric_recursion_conditional")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "version_conditional")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "version_conditional_equals_missing_minor")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "version_conditional_whitespace_not_pcre2")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "version_conditional_less_than_not_pcre2")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "suffixed_whole_pattern_recursion_not_pcre2")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "returned_capture_numeric_subroutine")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "returned_capture_named_subroutine")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "braced_octal_escape")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "braced_octal_escape_with_whitespace")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "braced_hex_escape_with_whitespace")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "wide_braced_hex_class_range_endpoint")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "one_digit_hex_escape")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "keep_out_escape_anchor")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "double_quoted_string_callout")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "brace_string_callout")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "numeric_angle_subroutine_ref")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "unicode_emoji_literal")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "malformed_posix_open_bracket_literal_fallback")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "posix_space_class_item_ast")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "posix_blank_class_item_ast")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "mixed_literal_and_posix_digit_class_item_ast")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "mixed_literal_posix_digit_literal_class_item_ast")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "posix_digit_then_literal_dash_class_item_ast")
        );
        // REGEX-PCRE2-FIDELITY.4.5.d (REGEX-0109): `[[:digit:]-   ]` — a POSIX class as a range
        // LEFT endpoint with the dash followed only by whitespace before `]` — is PCRE2 err 150
        // "invalid range in character class" (`pcre2test` 10.47), NOT a literal trailing dash. It
        // was previously an accepts-invalid success sample (the validator's `dash_is_trailing_literal`
        // whitespace-skip wrongly accepted a NonLiteral left endpoint); the `.4.5.d` grammar migration
        // rejects it PCRE2-faithfully, so it moved to the failure samples.
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name
                    == "posix_class_range_left_endpoint_dash_whitespace_rejects_pcre2_faithfully")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "pcre2_posix_word_boundary_aliases")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "quoted_literal_metacharacters")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "quoted_literal_body_keeps_literal_backslash")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "short_form_unicode_property_escape")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "short_form_unicode_property_escape_in_class")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "single_byte_escape_code_unit")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "quoted_class_literal_embedded_close_bracket")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "quoted_class_literal_metacharacters")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "quoted_class_literal_single_char_range_endpoints")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "zero_width_quoted_class_literal_after_class_atom")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "orphan_class_quote_end_is_zero_width")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "orphan_class_quote_end_skips_before_range_rhs")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "bounded_variable_length_lookbehind_quantifier")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "variable_length_lookbehind_control_verb_accept")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name
                    == "define_conditional_is_zero_width_for_lookbehind_length")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "unicode_named_group_identifier")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "mark_shorthand_payload_with_open_paren")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "prune_directive_payload_with_open_paren")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "directive_payload_general_mark_prune_skip")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "then_directive_payload_with_open_paren")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "alpha_lookahead_condition_short")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "conditional_numeric_callout_assertion")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "conditional_string_callout_assertion")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "non_atomic_alpha_lookahead")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "atomic_alpha_group_alias")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "script_run_group_short_alias")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "scan_substring_group_short_alias")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "pcre2_utf8_start_option_alias")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "scan_substring_forward_numeric_capture_ref")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "scan_substring_forward_named_capture_ref")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "ascii_restrict_modifier_aD")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "extended_mode_xx_modifier")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "comma_only_braces_are_literals")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "unicode_accented_literal")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "nested_capturing_groups_50")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "lua_embedded_code_block")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "rhai_embedded_code_block")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "native_embedded_code_block")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "wasm_embedded_code_block")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "deep_nested_backreference_80")
        );
        assert!(
            manifest
                .success_samples
                .iter()
                .any(|sample| sample.name == "recursive_named_group_interpolation")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "unbounded_variable_length_lookbehind")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "malformed_named_backreference_escape")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "empty_braced_named_backreference_escape")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "overlong_capture_group_name")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "invalid_short_unicode_property_escape")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "mixed_posix_word_boundary_alias_is_not_pcre2")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "not_newline_escape_forbidden_in_class")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "shorthand_escape_forbidden_as_class_range_endpoint")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "property_escape_forbidden_as_class_range_endpoint")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "descending_wide_braced_hex_class_range")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name == "empty_quoted_class_literal_is_not_a_class_atom")
        );
        assert!(
            manifest
                .failure_samples
                .iter()
                .any(|sample| sample.name
                    == "empty_quoted_negated_class_literal_is_not_a_class_atom")
        );
        assert!(manifest.failure_samples.iter().any(
            |sample| sample.name == "empty_quoted_class_literal_then_caret_is_not_a_class_atom"
        ));
        assert!(
            manifest.failure_samples.iter().any(|sample| sample.name
                == "empty_quoted_class_literal_does_not_form_posix_range")
        );
        assert_eq!(manifest.failure_samples[0].name, "unbalanced_group");
        assert!(contract.supported_grammars.contains(&fam("regex")));
        assert!(
            contract
                .supported_profiles
                .contains(&prof("regex", "regex_default"))
        );
        let regex_contract = contract.family_contracts.get("regex").expect("the regex family publishes a contract identity");
        assert_eq!(regex_contract.integration_contract_version, manifest.integration_contract_version);
        assert_eq!(regex_contract.parser_release_version, manifest.parser_release_version);
        assert_eq!(regex_contract.generated_backend_required_feature, manifest.required_generated_backend_feature);
        assert_eq!(regex_contract.generated_backend_required_artifact, manifest.required_generated_backend_artifact);
        assert_eq!(regex_contract.generated_backend_env_override, manifest.generated_backend_env_override);
        assert_eq!(regex_contract.ast_dump_schema_version, manifest.ast_dump_schema_version);
        assert_eq!(regex_contract.frontend_json_artifact, manifest.frontend_json_artifact);
        assert_eq!(regex_contract.frontend_json_role, manifest.frontend_json_role);
        assert_eq!(
            contract.stable_diagnostic_location_fields,
            manifest.stable_diagnostic_location_fields
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn regex_parser_integration_contract_named_surface_accepts_regex_aliases() {
        let outcome = parse_grammar_profile_named("regex", "regex", "a|b");
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());

        assert_eq!(outcome.grammar, "regex");
        assert_eq!(outcome.profile, "regex");
        assert_ne!(maybe_code, Some("E_INVALID_ARGUMENT"));
        assert_ne!(maybe_code, Some("E_UNSUPPORTED_PROFILE"));
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn regex_parser_integration_contract_enforces_limits_before_backend_availability() {
        let result =
            crate::families::regex::embed::parse_regex_default_with_limits_result("a|b", &ParseLimits { max_input_bytes: 1 });
        let diagnostic = result.expect_err("expected input limit failure");
        assert_eq!(diagnostic.code, "E_INPUT_TOO_LARGE");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_convenience_sv2017_matches_profile_entry_point() {
        let input = "module m; endmodule";
        let convenience = crate::families::systemverilog::embed::parse_systemverilog_2017(input);
        let profile =
            parse_grammar_profile(fam("systemverilog"), prof("systemverilog", "sv_2017"), input);

        assert_eq!(convenience.status, profile.status);
        assert_eq!(
            convenience
                .diagnostic
                .as_ref()
                .map(|diag| diag.code.as_str()),
            profile.diagnostic.as_ref().map(|diag| diag.code.as_str())
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_convenience_sv2023_matches_profile_entry_point() {
        let input = "module m; endmodule";
        let convenience = crate::families::systemverilog::embed::parse_systemverilog_2023(input);
        let profile =
            parse_grammar_profile(fam("systemverilog"), prof("systemverilog", "sv_2023"), input);

        assert_eq!(convenience.status, profile.status);
        assert_eq!(
            convenience
                .diagnostic
                .as_ref()
                .map(|diag| diag.code.as_str()),
            profile.diagnostic.as_ref().map(|diag| diag.code.as_str())
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_convenience_vhdl_matches_profile_entry_point() {
        let input = "entity e is end entity;";
        let convenience = crate::families::vhdl::embed::parse_vhdl_1076_2019(input);
        let profile =
            parse_grammar_profile(fam("vhdl"), prof("vhdl", "vhdl_1076_2019"), input);

        assert_eq!(convenience.status, profile.status);
        assert_eq!(
            convenience
                .diagnostic
                .as_ref()
                .map(|diag| diag.code.as_str()),
            profile.diagnostic.as_ref().map(|diag| diag.code.as_str())
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_convenience_regex_matches_profile_entry_point() {
        let input = "a|b";
        let convenience = crate::families::regex::embed::parse_regex_default(input);
        let profile =
            parse_grammar_profile(fam("regex"), prof("regex", "regex_default"), input);

        assert_eq!(convenience.status, profile.status);
        assert_eq!(
            convenience
                .diagnostic
                .as_ref()
                .map(|diag| diag.code.as_str()),
            profile.diagnostic.as_ref().map(|diag| diag.code.as_str())
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_rejects_profile_grammar_mismatch() {
        let outcome = parse_grammar_profile(
            fam("systemverilog"),
            prof("vhdl", "vhdl_1076_2019"),
            "module m; endmodule",
        );
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected unsupported-profile diagnostic");
        assert_eq!(diagnostic.code, "E_UNSUPPORTED_PROFILE");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_rejects_regex_profile_grammar_mismatch() {
        let outcome = parse_grammar_profile(fam("regex"), prof("systemverilog", "sv_2017"), "a|b");
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected unsupported-profile diagnostic");
        assert_eq!(diagnostic.code, "E_UNSUPPORTED_PROFILE");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_enforces_input_limits() {
        let limits = ParseLimits { max_input_bytes: 4 };
        let outcome = parse_grammar_profile_with_limits(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            "module m; endmodule",
            &limits,
        );
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected size-limit diagnostic");
        assert_eq!(diagnostic.code, "E_INPUT_TOO_LARGE");
    }

    #[test]
    fn ast_dump_options_default_is_compact_unbounded() {
        let options = AstDumpOptions::default();
        assert!(!options.pretty);
        assert!(options.max_ast_bytes.is_none());
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_ast_dump_rejects_zero_max_ast_bytes() {
        let outcome = parse_grammar_profile_ast_dump(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            "module m; endmodule",
            &AstDumpOptions {
                pretty: false,
                max_ast_bytes: Some(0),
            },
        );
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected invalid limits diagnostic");
        assert_eq!(diagnostic.code, "E_INVALID_LIMITS");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_embedding_ast_dump_named_rejects_unknown_profile() {
        let outcome = parse_grammar_profile_ast_dump_named(
            "systemverilog",
            "unknown_profile",
            "module m; endmodule",
            &AstDumpOptions::default(),
        );
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected unsupported-profile diagnostic");
        // 2.0.0: an undeclared spelling is an unsupported profile of a known family.
        assert_eq!(diagnostic.code, "E_UNSUPPORTED_PROFILE");
    }

    /// PARSE-SOTA.10 / adoption A4: PARSE-DETERMINISM — parsing the same input repeatedly
    /// must yield a byte-identical AST dump. Guards against non-deterministic parsing (e.g.
    /// HashMap-iteration order in the semantic store leaking into the typed AST), a class
    /// the parse→unparse round-trip framework (test_runner/round_trip_tests.rs) and the
    /// structural ast_shape_contract do NOT directly assert. (A4's other facets —
    /// round-trip, generation-determinism, structural shape — are already covered by
    /// existing infra; this fills the remaining gap. See PARSE-SOTA-research-synthesis §1.)
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parse_ast_dump_is_deterministic_regex() {
        let inputs = ["a|bc", "(ab)*c+", "[A-Za-z0-9_]+", "foo(bar|baz)?d", "x{2,4}y"];
        let opts = AstDumpOptions::default();
        for input in inputs {
            let first = crate::families::regex::embed::parse_regex_default_ast_dump(input, &opts);
            assert_eq!(
                first.status,
                ParseStatus::Success,
                "regex parse of {input:?} should succeed (diagnostic: {:?})",
                first.diagnostic
            );
            assert!(first.ast_dump.is_some(), "success must carry an AST dump for {input:?}");
            for run in 1..=3 {
                let again = crate::families::regex::embed::parse_regex_default_ast_dump(input, &opts);
                assert_eq!(
                    again.ast_dump, first.ast_dump,
                    "parse of {input:?} must be deterministic (run {run} produced a different AST dump)"
                );
            }
        }
    }

    #[test]
    fn ast_dump_payload_truncates_with_diagnostics_envelope() {
        let payload = serde_json::json!({
            "payload": "x".repeat(4096),
        });
        let ast_dump = encode_ast_dump_payload(
            payload,
            &AstDumpOptions {
                pretty: false,
                max_ast_bytes: Some(256),
            },
        )
        .expect("ast dump encoding");
        assert!(ast_dump.truncated);
        assert!(ast_dump.full_bytes > 256);
        let envelope: serde_json::Value =
            serde_json::from_str(&ast_dump.dump_json).expect("truncation envelope json");
        assert_eq!(envelope["kind"], "pgen_ast_dump_truncation");
        assert_eq!(envelope["dump_kind"], "parser_return_ast");
        assert_eq!(envelope["max_bytes"], 256);
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_systemverilog_parser)))]
    #[test]
    fn parser_embedding_reports_missing_systemverilog_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("systemverilog").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("systemverilog", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_vhdl_parser)))]
    #[test]
    fn parser_embedding_reports_missing_vhdl_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("vhdl").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("vhdl", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_regex_parser)))]
    #[test]
    fn parser_embedding_reports_missing_regex_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("regex").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("regex", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_regex_parser)))]
    #[test]
    fn regex_parser_integration_contract_reports_backend_unavailable_without_generated_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("regex").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("regex", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_uses_systemverilog_generated_backend_when_available() {
        let outcome = parse_grammar_profile(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            "module m; endmodule",
        );
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());
        assert_ne!(maybe_code, Some("E_BACKEND_UNAVAILABLE"));
    }

    #[cfg(all(feature = "generated_parsers", has_generated_vhdl_parser))]
    #[test]
    fn parser_embedding_uses_vhdl_generated_backend_when_available() {
        let outcome = parse_grammar_profile(
            fam("vhdl"),
            prof("vhdl", "vhdl_1076_2019"),
            "entity e is end entity;",
        );
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());
        assert_ne!(maybe_code, Some("E_BACKEND_UNAVAILABLE"));
    }

    // `SV-CORPUS-GRAD.8c.3` regression locks — the recursion ceiling must
    // bound the REAL stack. These run on a libtest worker thread (2 MiB
    // stack, far below the ≈70 MB the debug-mode ceiling needs), so they
    // pass ONLY if the embedding entry really routes the parse to the
    // dedicated 256 MiB-stack thread: over-deep input must come back as a
    // clean E_PARSE_FAILURE diagnostic — never a stack-overflow SIGABRT of
    // the host process. Pre-fix, the measured synthetic below hard-aborted
    // even a RELEASE process at the default 8 MB main stack.
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_systemverilog_deep_nesting_yields_clean_diagnostic_not_process_abort() {
        // ⛔ `ENGINE-UNIVERSAL-SERVICES.78` — THE DEPTH IS MEASURED, NOT PINNED. `.8c.3` picked
        // N=2000 to cross the then-compiled-in 4096-frame ceiling "with certainty in both build
        // modes"; `.65` removed that ceiling, so 2000 stopped being a statement about crossing
        // anything and became only a statement about cost — measured 2 920.7 s against an
        // 1 800 s budget. The INTENT ("deep enough to cross, for certain") is preserved exactly
        // by climbing until the probe says the stack ran out, per profile.
        //
        // ⭐⭐ ENGINE-UNIVERSAL-SERVICES.43 — THE CLOCK IS THE RE-ARM. This lock was the ONLY
        // instrument aimed at the ceiling-taint defect, and the defect DISABLED it: with failure
        // memoisation switched off by one ceiling trip, this parse never returned, so the test
        // could not terminate and the suite it sits in was twice recorded as "abandoned after
        // ~50 min" with exactly this test still running. A lock that hangs reports nothing. Now it
        // FAILS instead, which is a report.
        for profile in [prof("systemverilog", "sv_2017"), prof("systemverilog", "verilog_2005")] {
            let crossing = ceiling_crossing(
                fam("systemverilog"),
                profile,
                systemverilog_nested_paren_source,
                ceiling_hang_detector_budget(),
                CEILING_LADDER_PINNED_RESERVATION,
            );
            crossing.require_crossing();
            assert_eq!(
                crossing.outcome.status,
                ParseStatus::Failure,
                "the rung the depth probe refused on stack grounds must be REJECTED ({:?}). \
                 Ladder:\n  {}",
                profile,
                crossing.rungs.join("\n  ")
            );
            let diagnostic = crossing
                .outcome
                .diagnostic
                .as_ref()
                .expect("over-deep nesting must carry a diagnostic");
            assert_eq!(
                diagnostic.code, "E_PARSE_FAILURE",
                "over-deep nesting must surface as a clean parse failure ({:?}): {}",
                profile, diagnostic.message
            );
            let budget = ceiling_hang_detector_budget();
            assert!(
                crossing.ladder_elapsed < budget,
                "over-deep nesting must reach its diagnostic in bounded time, not search \
                 ({:?}). Took {:?}, budget {:?} DERIVED from a {} B reservation — see \
                 ENGINE-UNIVERSAL-SERVICES.43 and .78",
                profile,
                crossing.ladder_elapsed,
                budget,
                CEILING_LADDER_PINNED_RESERVATION
            );
        }
        // Reaching here at all is the real lock: the parse ran to a structured verdict on a
        // 2 MiB libtest thread instead of aborting the process with a stack-overflow SIGABRT.
    }

    #[cfg(all(feature = "generated_parsers", has_generated_vhdl_parser))]
    #[test]
    fn parser_embedding_vhdl_deep_nesting_yields_clean_diagnostic_not_process_abort() {
        // `ENGINE-UNIVERSAL-SERVICES.78` — measured, not pinned; see the SystemVerilog twin.
        // ⚠️ VHDL's per-frame cost is one of the eight families `.79`(a) records as UNMEASURED,
        // which is precisely why this arm must climb rather than assume: the depth that crosses
        // in SystemVerilog is not the depth that crosses here.
        //
        // ENGINE-UNIVERSAL-SERVICES.43 — see the SystemVerilog twin: the clock is the re-arm.
        let crossing = ceiling_crossing(
            fam("vhdl"),
            prof("vhdl", "vhdl_1076_2019"),
            vhdl_nested_paren_source,
            // ⛔ THE CAP, NOT THE HANG DETECTOR — this arm does not require a crossing.
            ceiling_climb_cost_cap(),
            CEILING_LADDER_PINNED_RESERVATION,
        );
        if let Some(diagnostic) = crossing.outcome.diagnostic.as_ref() {
            assert_eq!(
                diagnostic.code, "E_PARSE_FAILURE",
                "over-deep nesting must surface as a clean parse failure: {}",
                diagnostic.message
            );
        }
        // ⛔ NO `require_crossing()` HERE, DELIBERATELY. VHDL's per-frame cost is one of the
        // eight `.79`(a) records as UNMEASURED, so whether its ceiling is reachable inside this
        // budget is not a thing this repository knows — and a lock must not assert a quantity
        // nobody measured. `1.3.1`'s contract is what is checked instead, and the ladder answers
        // it on every rung it climbed: a structured verdict, never a stack-overflow SIGABRT of
        // the host process, on a 2 MiB libtest thread.
        assert!(
            !crossing.rungs.is_empty(),
            "the ladder must have climbed at least one rung to lock anything"
        );
        // Reaching here at all is the real lock: every rung ran to a structured verdict on a
        // 2 MiB test thread instead of aborting the process with a stack-overflow SIGABRT.
        // ⚠️ An over-budget ladder is NOT a failure on this arm — see `observation`'s comment —
        // so the climb is REPORTED rather than asserted on, and a future reader gets the shape
        // of this family's capacity instead of a bare green tick.
        eprintln!(
            "`.78` VHDL ceiling climb: crossed={} deepest_accepting={} elapsed={:?} \
             budget={:?}\n  {}",
            crossing.observation.is_some(),
            crossing.deepest_accepting_depth,
            crossing.ladder_elapsed,
            ceiling_climb_cost_cap(),
            crossing.rungs.join("\n  ")
        );
    }

    // ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.43` — the RE-ARMED ceiling lock, and the
    // reason it exists is that the two `.8c.3` locks above were the ONLY
    // instruments aimed at this defect and the defect DISABLED them. They pick
    // depth 2000 to cross the 4096-frame ceiling "with certainty in both build
    // modes"; that is far past the cliff, and while the ceiling was tainting the
    // memo floor to 0 the parse never returned, so those tests could not
    // terminate. A regression lock that cannot terminate is not a lock — it is a
    // hang wearing a lock's name, and the suite it sits in was twice recorded as
    // "abandoned after ~50 min" with exactly these two tests still running.
    //
    // The missing half is TIME. These locks assert the ceiling fires as a clean
    // diagnostic *within a wall-clock budget*, and they are deliberately a PAIR
    // so the bar can go RED in both directions:
    //
    //   * OVER the cliff must be a clean `E_PARSE_FAILURE` inside the budget —
    //     RED if failure memoisation is ever disabled by a ceiling trip again;
    //   * UNDER the cliff must still be ACCEPTED — RED if a future "fix" buys
    //     bounded time by lowering the ceiling, or by making one ceiling trip
    //     terminate the whole parse instead of just its own branch.
    //
    // ⛔ The budget is a HANG DETECTOR, not a performance ratchet. The measured
    // gap it separates is ~3 orders of magnitude (sub-cliff parses land in
    // milliseconds; the defect ran >150 s with no result at all), so a budget
    // this loose still fires on the defect while never flaking on a loaded or
    // debug-built machine. Parse-cost ratcheting is `PARSE-COST-RATCHET`'s job.
    // Sizing, MEASURED rather than guessed (2026-08-21, this machine, debug build — the mode these
    // tests actually run in). The first cut used 90 s and the VHDL arm FAILED at 222.06 s, which is
    // the instrument working correctly and the sizing being wrong:
    //
    //   | arm                          | release | debug   | ratio |
    //   |------------------------------|--------:|--------:|------:|
    //   | SV   over-ceiling, 400 parens |  0.76 s | 13.6 s  | 17.9x |
    //   | SV   under-ceiling, 250       |  ~0.1 s |  1.1 s  |       |
    //   | VHDL over-ceiling, 800        | 18.06 s | 222.1 s | 12.3x |
    //
    // 300 s is ~22x the measured SV over-ceiling cost. It is deliberately loose: this separates
    // "finite" from "never", and the gap it must span is unbounded.
    //
    // ── `ENGINE-UNIVERSAL-SERVICES.78` — THE CEILING IS DERIVED, SO ITS LOCKS DERIVE TOO ──────
    //
    // ⛔⛔ **EVERYTHING ABOVE THIS LINE IS THE HISTORY OF A NUMBER THAT NO LONGER EXISTS.** The
    // `.43` sizing table, the 300 s and 1 800 s budgets and the 400 / 2 000 / 250-paren depths
    // were all calibrated against a COMPILED-IN 4 096-frame ceiling. `.65` (`-0117`) replaced it
    // with a ceiling derived from the stack the parse thread actually owns, and did not move the
    // tests with it. Measured 2026-08-30 (`-0138`'s own no-regression run, this host, debug):
    //
    //   * 400 nested parens now **ACCEPTS** in 2.60 s (`stack_probe: no_refusal`), so the two
    //     locks asserting it is REJECTED had been RED since `-0117`;
    //   * the 2 000-paren pair costs **2 920.7 s** against the 1 800 s budget;
    //   * the ceiling fires between **600** (accept, 5.7 s) and **800** (reject at 9 726 frames,
    //     21.8 s) parens in debug at the default reservation.
    //
    // ⭐ **A test that pins a number the engine derives is the defect class `.65` itself was
    // opened for**, so the fix is the same move `.65` made for the engine: derive. Nothing below
    // encodes where the ceiling is. The crossing depth is MEASURED on this host, in this build
    // mode, by an escalating ladder that stops at the first parse the depth probe refuses for a
    // reason that is a fact about the STACK — read from `.69`(d)'s instrument, not guessed from
    // the verdict.
    //
    // ⚠️ **WHY THE VERDICT ALONE IS NOT THE STOP CONDITION.** `.69`(d) measured that a parse can
    // CONTACT the ceiling, back off and still ACCEPT, at 16.9× the cost and with the same AST —
    // so "rejected" does not imply "the stack ran out", and "accepted" does not imply "the
    // ceiling was never reached". The ladder therefore reads `cause`, and only
    // `BudgetExhausted` / `NoFrameAffordable` — the two refusals that are facts about the stack
    // rather than about what this process could not learn — end the search.

    /// `.78` — the ladder's first rung, in source nesting levels.
    ///
    /// ⛔ A SEARCH SEED, NOT A CLAIM ABOUT THE CEILING. The ladder doubles until the ceiling
    /// refuses, so a seed that is too small costs one extra rung (measured: every rung below 256
    /// parens is under 0.5 s in debug) and cannot make a lock pass or fail. 32 is chosen to be
    /// unambiguously under the guard's own first sample — 32 levels is ≈430 parser frames at the
    /// measured 12.91…13.45 frames per level, against a 4 096-frame first sample at the default
    /// reservation — so the ladder always records at least one ACCEPTING rung for the
    /// under-ceiling control to use. ⚠️ `ENGINE-UNIVERSAL-SERVICES.79` made that first sample a
    /// FUNCTION of the reservation (`dedicated_parse_stack::first_stack_sample_depth`), so the
    /// margin quoted here is the one at the default; at a reservation small enough to scale the
    /// first sample under ≈430 frames — below 3 MiB, which the module's own floor forbids — the
    /// seed would stop being under-ceiling. Recorded rather than made conditional: the floor is
    /// 96 MiB and the scaled sample there is 1 536 frames, 3.6× the seed.
    #[cfg(feature = "generated_parsers")]
    const CEILING_LADDER_SEED_DEPTH: usize = 32;

    /// `.78` — the ladder's growth factor. Doubling reaches any plausible crossing in a
    /// logarithmic number of rungs and keeps the ACCEPTING rung it reports for the under-ceiling
    /// control within a factor of two of the real cliff.
    #[cfg(feature = "generated_parsers")]
    const CEILING_LADDER_GROWTH: usize = 2;

    /// `ENGINE-UNIVERSAL-SERVICES.87`(b) — the reservation every ceiling ladder PINS.
    ///
    /// The module's own documented floor: the worst supported case, the reservation at which
    /// `.79` measured the `rc 134` abort and `.85` the guard-page overrun, and — because depth is
    /// linear in the reservation while crossing cost is Θ(depth²) — the cheapest place to prove
    /// the ceiling still fires cleanly. Naming it here rather than reading
    /// `dedicated_parse_stack_bytes()` is the whole point: a ceiling test whose reservation comes
    /// from the host has the host in both its coverage and its runtime.
    #[cfg(feature = "generated_parsers")]
    const CEILING_LADDER_PINNED_RESERVATION: usize =
        crate::dedicated_parse_stack::MIN_DEDICATED_PARSE_STACK_BYTES;

    /// `.78` — the HANG DETECTOR's wall-clock budget, per MiB of RESERVATION, for an arm that
    /// REQUIRES the ladder to reach the ceiling.
    ///
    /// ⛔ **WHY THIS CANNOT BE A FIXED NUMBER OF SECONDS ANY MORE.** Since `.65` the ceiling is
    /// `budget_bytes / bytes_per_frame` frames, and `budget_bytes` is a share of
    /// `dedicated_parse_stack_bytes()` — which the operator sets with `PGEN_PARSE_STACK_BYTES`.
    /// Doubling the reservation doubles the depth the ladder must climb before anything refuses.
    /// A budget in fixed seconds is a budget against ONE reservation, which is exactly how
    /// `DEEP_NESTING_WALL_CLOCK_BUDGET` came to sit 62 % under the cost it was guarding.
    ///
    /// **MEASURED SEED** (this host, debug, the 256 MiB default, SystemVerilog/`Sv2017`): the
    /// whole ladder costs **213.7 s** ⇒ **0.835 s per reserved MiB**. 8 s/MiB is **~10×** that.
    ///
    /// ⭐ **THE COST IS ALL IN ONE RUNG, AND NOT THE RUNG A DOUBLING LAW PREDICTS.** Measured
    /// rung by rung — 32:0.082 s · 64:0.122 s · 128:0.344 s · 256:1.162 s · 512:4.512 s ·
    /// **1024:207.524 s** — the ACCEPTING rungs grow ≈3.3–3.9× per doubling, and the REJECTING
    /// one costs **46×** its predecessor rather than ≈4×. Crossing the ceiling makes the
    /// enclosing alternatives re-explore, which is `.68`'s Θ(depth²) scan and the "cost is
    /// quadratic in depth" bound the SV contract already publishes. ⇒ **a budget sized from the
    /// accepting rungs would be sized from the wrong distribution.**
    ///
    /// ⚠️ **HONEST BOUND, stated rather than implied.** The scaling is ASSUMED LINEAR in the
    /// reservation and is not measured to be. The slack absorbs that for reservations near the
    /// default; a reservation orders of magnitude larger would need re-measuring. This stays
    /// `.43`'s HANG DETECTOR — separating "finite" from "never" — and not a performance ratchet,
    /// which is `PARSE-COST-RATCHET`'s job. ⚠️ And like `.43`'s, it is checked BETWEEN rungs: a
    /// parse that truly never returns still hangs the rung it is in, because nothing here can
    /// interrupt a running parse.
    #[cfg(feature = "generated_parsers")]
    const CEILING_HANG_DETECTOR_SECONDS_PER_RESERVED_MIB: u64 = 8;

    /// `.78` — the climb COST CAP, per MiB of RESERVATION, for an arm that does NOT require the
    /// ladder to reach the ceiling.
    ///
    /// ⛔ **THE CAP IS ONLY AS GOOD AS THE PREDICTION THAT STOPS BEFORE IT** (`.121`, 2026-10-27): a cap
    /// checked between rungs cannot interrupt a rung, so the climb must never START a rung it cannot
    /// afford. The prediction assumes [`CEILING_LADDER_WORST_MEASURED_GROWTH`] (46x) for the next rung
    /// rather than the ratio of the last two: when the parser got ~18x cheaper per rung (`.121` L1 + L2)
    /// the old ratio let this arm climb from 2048 to a rung beyond 8192 — another regime (the guard's
    /// linear cycle scan gone quadratic, the ceiling contacted on the fused graph for the first time) that
    /// ran past 900 s and held the whole suite. VHDL's evidence depth is what the law allows, and the
    /// paragraph below still holds: shrinking it cannot make this arm wrongly pass.
    ///
    /// ⛔ **WHY A SECOND, SMALLER NUMBER IS THE HONEST DESIGN AND NOT A FUDGE.** The two arms
    /// lock different properties and are entitled to different things. SystemVerilog's arm
    /// asserts the ceiling is REACHED, so its budget must be far above the measured cost of
    /// reaching it. VHDL's arm asserts `1.3.1`'s contract — *a structured verdict on every rung,
    /// never a SIGABRT* — which is checked PER RUNG and therefore holds however far the ladder
    /// got. ⇒ **shrinking this cap cannot make that arm wrongly pass**; it only reduces how deep
    /// the evidence goes, which is why it is allowed to be sized for cost.
    ///
    /// **MEASURED, and this is why the cap exists** (debug probe, 2026-08-30, default
    /// reservation): VHDL accepts **2 000** nested parens in **17.4 s** and **4 000** in
    /// **72.4 s**, both with `stack_probe: no_refusal` — its ceiling is not contacted at either.
    /// So VHDL's per-level stack cost is at least **5.4×** cheaper than SystemVerilog's
    /// (13.2 frames/level × 25 335 B/frame), its ceiling lies far deeper than the shipped SV
    /// one, and at ≈4× per doubling a ladder chasing it would spend **~1 645 s** to give up —
    /// more than half the 2 920.7 s this leaf exists to remove.
    #[cfg(feature = "generated_parsers")]
    const CEILING_CLIMB_CAP_SECONDS_PER_RESERVED_MIB: u64 = 1;

    /// `ENGINE-UNIVERSAL-SERVICES.121` (2026-10-27) — the WORST law this module ever measured for one rung
    /// against its predecessor: the REJECTING rung, 512: 4.512 s -> 1024: 207.524 s (`.78`, this host, debug,
    /// SystemVerilog). The ladder's prediction assumes it for every next rung, because the ratio of the last two
    /// rungs says nothing about a rung that enters another regime — the ceiling contacted for the first time, or
    /// the recursion guard's linear cycle scan gone quadratic at ~100k frames — and a rung that has started cannot
    /// be interrupted. `.121` L1 + L2 made the fused VHDL parse ~18x cheaper per rung; the unchanged climb then ran
    /// two to three doublings deeper than it ever had, into exactly such a rung, and the suite held for 3.6 h with
    /// three ladder tests alive. Under this law a rung costing more than budget/46 is the last one climbed.
    #[cfg(feature = "generated_parsers")]
    const CEILING_LADDER_WORST_MEASURED_GROWTH: f64 = 46.0;

    /// `.78` / `.121` — the next rung's predicted cost from the rung just climbed and its predecessor: the measured
    /// ratio of the two, never below [`CEILING_LADDER_WORST_MEASURED_GROWTH`] (a steeper ratio the host already
    /// shows is believed; a flatter one is not, see the constant); no predecessor predicts nothing — one rung of
    /// the seed's size cannot be the expensive one.
    #[cfg(feature = "generated_parsers")]
    fn predict_next_rung(
        rung_elapsed: std::time::Duration,
        previous_rung: Option<std::time::Duration>,
    ) -> std::time::Duration {
        match previous_rung {
            Some(previous) if previous > std::time::Duration::ZERO => {
                let growth = (rung_elapsed.as_secs_f64() / previous.as_secs_f64())
                    .max(CEILING_LADDER_WORST_MEASURED_GROWTH);
                rung_elapsed.mul_f64(growth)
            }
            _ => std::time::Duration::ZERO,
        }
    }

    /// `.78` — a wall-clock budget DERIVED from the reservation in force.
    #[cfg(feature = "generated_parsers")]
    fn ceiling_budget_from_reservation(seconds_per_reserved_mib: u64) -> std::time::Duration {
        // ⭐ `.87`(b) — derived from the reservation the ladder PINS, not from the one this
        // process resolved. Deriving it from the host would leave the budget scaling with a
        // machine the ladder no longer climbs, which is a budget for a different experiment.
        let reserved_mib = (CEILING_LADDER_PINNED_RESERVATION / (1024 * 1024)).max(1);
        std::time::Duration::from_secs(reserved_mib as u64 * seconds_per_reserved_mib)
    }

    /// `.78` — the budget for an arm that requires a crossing.
    #[cfg(feature = "generated_parsers")]
    fn ceiling_hang_detector_budget() -> std::time::Duration {
        ceiling_budget_from_reservation(CEILING_HANG_DETECTOR_SECONDS_PER_RESERVED_MIB)
    }

    /// `.78` — the budget for an arm that does not.
    #[cfg(feature = "generated_parsers")]
    fn ceiling_climb_cost_cap() -> std::time::Duration {
        ceiling_budget_from_reservation(CEILING_CLIMB_CAP_SECONDS_PER_RESERVED_MIB)
    }

    /// `.78` — one MEASURED crossing of the recursion ceiling: the shallowest source nesting
    /// this ladder found that the depth probe refuses on stack grounds, together with the
    /// probe's own reading at that refusal.
    ///
    /// ⭐ The rejecting parse's verdict and diagnostic are carried here rather than re-derived,
    /// so every lock below reads ONE measured crossing instead of each paying for its own
    /// ladder.
    #[cfg(feature = "generated_parsers")]
    #[derive(Clone)]
    #[allow(dead_code)]
    struct MeasuredCeilingCrossing {
        /// Source nesting levels at the rung that crossed — or, when the ladder spent its budget
        /// without crossing, at the deepest rung it attempted.
        source_depth: usize,
        /// The deepest rung the ladder saw ACCEPTED. The under-ceiling control's input, so that
        /// control is a measurement of this host too and not a second pinned literal.
        deepest_accepting_depth: usize,
        /// The last rung's parse outcome — the crossing rung when the ladder crossed.
        outcome: GrammarParseOutcome,
        /// `.69`(d)'s reading at the refusal that ended the ladder, or `None` when the ladder
        /// spent its whole budget without the probe refusing on stack grounds.
        ///
        /// ⛔ **`None` IS A RESULT, NOT A FAILURE, AND THAT IS A DELIBERATE ASYMMETRY.** Whether
        /// a family's ceiling is reachable inside a wall-clock budget is a function of its
        /// per-frame cost, and `.79`(a) records that cost as MEASURED for exactly one family —
        /// SystemVerilog — and UNMEASURED for the other eight. A lock that demanded a crossing
        /// from every family would be asserting a quantity nobody has measured, which is the
        /// same move that put the stale literals here in the first place. So the SystemVerilog
        /// locks REQUIRE a crossing (it is measured to exist, at ~1 024 nesting levels in debug
        /// at the default reservation) and the VHDL lock does not — its contract is `1.3.1`'s
        /// *"a structured verdict, never a SIGABRT"*, which every rung answers either way.
        observation: Option<crate::dedicated_parse_stack::StackProbeObservation>,
        /// Wall clock for the LAST rung alone — the crossing rung when the ladder crossed — and
        /// for every rung together.
        crossing_elapsed: std::time::Duration,
        ladder_elapsed: std::time::Duration,
        /// Every rung, rendered — printed by any lock that fails, so a future reader gets the
        /// measurement and not just the verdict.
        rungs: Vec<String>,
    }

    #[cfg(feature = "generated_parsers")]
    impl MeasuredCeilingCrossing {
        /// `.78` — the depth probe's reading at the refusal, for a caller entitled to expect
        /// the ladder to have crossed at all.
        ///
        /// SystemVerilog is entitled: `-0138` measured the crossing between 600 (accept) and
        /// 800 (reject at 9 726 frames) nesting levels in debug at the default reservation, so a
        /// ladder that fails to find it there is a real regression and not an unmeasured family.
        fn require_crossing(&self) -> crate::dedicated_parse_stack::StackProbeObservation {
            self.observation.unwrap_or_else(|| {
                panic!(
                    "the recursion ceiling was never reached on stack grounds within the \
                     {:?} budget DERIVED from this host's {} B reservation. This is `.43`'s \
                     hang detector firing. Ladder:\n  {}",
                    ceiling_hang_detector_budget(),
                    CEILING_LADDER_PINNED_RESERVATION,
                    self.rungs.join("\n  ")
                )
            })
        }
    }

    /// `.78` — climb until the recursion ceiling refuses on stack grounds, and report the climb.
    ///
    /// ⛔ The only bound on the search is the DERIVED wall-clock budget. Bounding it by a depth
    /// literal would put the pinned number straight back.
    /// ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.87`(b) — THE RESERVATION IS PINNED, so this ladder
    /// measures a ceiling it CONTROLS instead of one the host chose.
    ///
    /// ⛔ Before this, every rung parsed through `parse_grammar_profile`, which spawns a
    /// dedicated parse thread at `dedicated_parse_stack_bytes()`. Since `.65` the ceiling is
    /// `budget ÷ bytes_per_frame` frames and since `.69`(a) that reservation is a function of
    /// the host's physical memory — so the depth this ladder had to climb, and therefore its
    /// COST, were both functions of the CI runner. Crossing cost is Θ(depth²) (`.68`) while
    /// crossing depth is LINEAR in the reservation, so a larger host did not merely run this
    /// ladder, it ran a quadratically dearer one.
    ///
    /// ⭐ The mechanism costs nothing and adds no API: a caller already on a dedicated parse
    /// stack runs INLINE and the inline path does not touch the recorded extent, so wrapping the
    /// whole climb in ONE pinned call makes every nested `parse_grammar_profile` inherit the
    /// pinned reservation. No parse entry point changes and no generated byte moves.
    ///
    /// ⭐⭐ **PINNED AT THE FLOOR, DELIBERATELY, AND IT IS BOTH THE CHEAPEST AND THE MOST
    /// VALUABLE PLACE.** `MIN_DEDICATED_PARSE_STACK_BYTES` is the worst supported case and it is
    /// where the historical defect actually lived — `.79` measured the `rc 134` SIGABRT at
    /// exactly this reservation, and `.85` measured the guard-page overrun there too. It is also
    /// ≈(96/256)² ≈ **0.14×** the cost of the same climb at the reference, because depth is
    /// linear in the reservation and crossing is quadratic in depth. Controlling the variable
    /// makes this test host-independent AND faster; rigour is not being paid for with runtime.
    ///
    /// ⚠️ The crossing DEPTHS this ladder reports therefore move with the pin, by design — they
    /// are ≈0.375× the figures `-0138` recorded at the 256 MiB default (SV crossed between 600
    /// and 800 levels there). What the locks assert is unchanged and is not a depth: that the
    /// ceiling is REACHED on stack grounds, in bounded time, as a structured verdict.
    #[cfg(feature = "generated_parsers")]
    fn measure_ceiling_crossing(
        family: GrammarFamily,
        profile: GrammarProfile,
        render: fn(usize) -> String,
        budget: std::time::Duration,
        reservation: usize,
    ) -> MeasuredCeilingCrossing {
        match crate::dedicated_parse_stack::run_on_dedicated_parse_stack_with_reservation(
            "pgen-test-ceiling-ladder",
            reservation,
            move || {
                measure_ceiling_crossing_on_this_stack(family, profile, render, budget, reservation)
            },
        ) {
            Ok(measured) => measured,
            // `DedicatedParseStackError` carries a panic payload and is deliberately not
            // `Debug`, so this crate's idiom is a match rather than `.expect`.
            Err(crate::dedicated_parse_stack::DedicatedParseStackError::Panic(payload)) => {
                std::panic::resume_unwind(payload)
            }
            Err(_) => panic!("ceiling-ladder parse-stack spawn failed"),
        }
    }

    /// The climb itself, running on a stack whose reservation the caller has already pinned.
    #[cfg(feature = "generated_parsers")]
    fn measure_ceiling_crossing_on_this_stack(
        family: GrammarFamily,
        profile: GrammarProfile,
        render: fn(usize) -> String,
        budget: std::time::Duration,
        reservation: usize,
    ) -> MeasuredCeilingCrossing {
        use crate::dedicated_parse_stack::StackProbeRefusal;

        // ⛔ The pin must be OBSERVED, never assumed: if the wrapper above stopped applying,
        // every rung would quietly climb the host's reservation again and this ladder would go
        // back to measuring the machine. `.87`(c)'s burn test learned the same lesson.
        assert_eq!(
            crate::dedicated_parse_stack::current_parse_stack_extent().map(|(_, r)| r),
            Some(reservation),
            "the ceiling ladder must climb the reservation it PINNED, not the process one"
        );

        let ladder_started = std::time::Instant::now();
        let mut rungs: Vec<String> = Vec::new();
        let mut deepest_accepting_depth = 0usize;
        let mut source_depth = CEILING_LADDER_SEED_DEPTH;
        let mut previous_rung: Option<std::time::Duration> = None;

        loop {
            let source = render(source_depth);
            let rung_started = std::time::Instant::now();
            // ⚠️ No `clear_last_stack_probe_refusal()` is needed: the dedicated-stack join
            // REPLACES the caller's reading with the child's, including with `None`, so this is
            // already a per-parse reading and not a latch.
            let outcome = parse_grammar_profile(family, profile, &source);
            let rung_elapsed = rung_started.elapsed();
            let observation = crate::dedicated_parse_stack::last_stack_probe_refusal();
            rungs.push(format!(
                "depth={source_depth} status={:?} probe={:?} in {:?}",
                outcome.status, observation, rung_elapsed
            ));

            // ⭐ `.69`(d) — the stop condition reads the probe's own CAUSE, never the verdict
            // alone. `BudgetExhausted` and `NoFrameAffordable` are the two refusals that are
            // facts about the STACK; the other three are statements about what the process could
            // not learn, and stopping on one of those would report a missing measurement as a
            // ceiling.
            let stack_really_ran_out = matches!(
                observation.map(|observed| observed.cause),
                Some(StackProbeRefusal::BudgetExhausted | StackProbeRefusal::NoFrameAffordable)
            );
            if outcome.status == ParseStatus::Failure && stack_really_ran_out {
                return MeasuredCeilingCrossing {
                    source_depth,
                    deepest_accepting_depth,
                    outcome,
                    observation,
                    crossing_elapsed: rung_elapsed,
                    ladder_elapsed: ladder_started.elapsed(),
                    rungs,
                };
            }
            if outcome.status == ParseStatus::Success {
                deepest_accepting_depth = source_depth;
            }
            // ⭐⭐ STOP BEFORE PAYING FOR A RUNG THE LADDER CANNOT AFFORD, USING THE GROWTH THIS
            // LADDER HAS ACTUALLY OBSERVED — not a doubling law read out of a book.
            //
            // ⛔ **WHY A PLAIN `elapsed >= budget` CAP IS THE WRONG SHAPE.** It is checked only
            // BETWEEN rungs, and each rung costs ≈4× the one before, so a cap of `B` really
            // authorises a spend of ≈`4B` — the ladder discovers it is over budget only after
            // buying the rung that put it there. Predicting the next rung from the last observed
            // ratio makes the cap mean what it says.
            //
            // ⚠️ **AND IT DELIBERATELY CANNOT PREDICT THE CROSSING RUNG**, which is the point:
            // the rejecting rung costs 46× its predecessor, not ≈4×, so the prediction
            // UNDER-estimates it and the ladder pays for it anyway. That is the rung the whole
            // measurement is for. What the rule prevents is spending minutes on ever-deeper
            // ACCEPTING rungs in a family whose ceiling is out of reach.
            let elapsed = ladder_started.elapsed();
            let predicted_next = predict_next_rung(rung_elapsed, previous_rung);
            // ⛔ Reaching the cap WITHOUT crossing is reported, never asserted on — see the
            // `observation` field. A caller that needs the crossing says so at its own site,
            // where it can also say why it is entitled to expect one.
            if elapsed + predicted_next >= budget {
                rungs.push(format!(
                    "STOPPED before depth={}: spent {:?} + predicted next {:?} >= budget {:?}",
                    source_depth * CEILING_LADDER_GROWTH,
                    elapsed,
                    predicted_next,
                    budget
                ));
                return MeasuredCeilingCrossing {
                    source_depth,
                    deepest_accepting_depth,
                    outcome,
                    observation: None,
                    crossing_elapsed: rung_elapsed,
                    ladder_elapsed: elapsed,
                    rungs,
                };
            }
            previous_rung = Some(rung_elapsed);
            source_depth *= CEILING_LADDER_GROWTH;
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.121` surfaced it (2026-10-27): the ladder predicts the next rung at the ratio of
    /// the last two, and a slice that made every rung cheaper let the climb run into a rung of ANOTHER regime that
    /// no ratio of cheap rungs foresees and nothing can interrupt. The prediction must assume the worst law this
    /// module measured for a rung — the rejecting rung's 46x (`.78`).
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn the_ladder_predicts_the_next_rung_by_the_worst_measured_law_not_the_last_ratio() {
        use std::time::Duration;
        let previous = Duration::from_millis(1000);
        let rung = Duration::from_millis(4000);
        let predicted = predict_next_rung(rung, Some(previous));
        assert!(
            predicted >= rung.mul_f64(CEILING_LADDER_WORST_MEASURED_GROWTH),
            "a 4x ratio must not predict a 4x next rung: predicted {predicted:?} for rung {rung:?}"
        );
        // a ratio ABOVE the measured worst is kept — a host that already shows a steeper law is believed
        let steep = predict_next_rung(Duration::from_millis(100_000), Some(Duration::from_millis(1000)));
        assert_eq!(steep, Duration::from_millis(100_000).mul_f64(100.0));
        // no predecessor: climb (one rung of the seed's size cannot be the expensive one)
        assert_eq!(predict_next_rung(rung, None), Duration::ZERO);
    }

    /// `.78` — the measured crossing for one family/profile, computed at most once per process.
    ///
    /// The ladder is the expensive thing here, so the cache is what keeps the whole ceiling
    /// family affordable: measured, it replaces 2 920.7 s of pinned-depth parsing with one climb
    /// per profile.
    #[cfg(feature = "generated_parsers")]
    fn ceiling_crossing(
        family: GrammarFamily,
        profile: GrammarProfile,
        render: fn(usize) -> String,
        budget: std::time::Duration,
        reservation: usize,
    ) -> MeasuredCeilingCrossing {
        static CACHE: std::sync::OnceLock<
            std::sync::Mutex<std::collections::HashMap<String, MeasuredCeilingCrossing>>,
        > = std::sync::OnceLock::new();
        // ⛔ The budget is part of the key: two arms asking about the same family under
        // different budgets are asking different questions, and serving one the other's cached
        // answer would silently give an arm a climb it never authorised.
        // ⭐ `.87`(b) — the RESERVATION is part of the key too. It is the quantity the ceiling
        // is derived from, so two arms asking about the same family at different reservations
        // are asking about different ceilings; serving one the other's cached answer would make
        // the proportionality control below compare a measurement with itself.
        let key = format!("{:?}/{:?}/{:?}/{}", family, profile, budget, reservation);
        // ⛔ The lock is deliberately held ACROSS the measurement: two locks racing on the same
        // key would otherwise each pay for a ladder. Poisoning is recovered from rather than
        // propagated, so a lock that fails reports ITS OWN failure instead of a poisoned mutex
        // from whichever lock happened to run first.
        let mut cache = CACHE
            .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(measured) = cache.get(&key) {
            return measured.clone();
        }
        let measured = measure_ceiling_crossing(family, profile, render, budget, reservation);
        // ⭐ REPORTED ON EVERY RUN, NOT ONLY ON FAILURE. This ladder IS the measurement these
        // locks are built on, and a lock that prints its evidence only when it goes RED leaves a
        // green run saying nothing about where the ceiling actually is — which is how the pinned
        // literals survived `.65` unnoticed for two days. Visible under `--nocapture`.
        eprintln!(
            "`.78` ceiling ladder {:?}/{:?}: crossed_at={} crossed={} deepest_accepting={} \
             ladder={:?} last_rung={:?} budget={:?} reservation={} B\n  {}",
            family,
            profile,
            measured.source_depth,
            measured.observation.is_some(),
            measured.deepest_accepting_depth,
            measured.ladder_elapsed,
            measured.crossing_elapsed,
            budget,
            CEILING_LADDER_PINNED_RESERVATION,
            measured.rungs.join("\n  ")
        );
        cache.insert(key, measured.clone());
        measured
    }

    /// `.78` — the SystemVerilog nesting shape every ceiling lock below is measured on.
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    fn systemverilog_nested_paren_source(depth: usize) -> String {
        format!(
            "module m; assign x = {}1{}; endmodule",
            "(".repeat(depth),
            ")".repeat(depth)
        )
    }

    /// `.78` — the VHDL twin of the shape above.
    #[cfg(all(feature = "generated_parsers", has_generated_vhdl_parser))]
    fn vhdl_nested_paren_source(depth: usize) -> String {
        format!(
            "entity e is end entity; architecture a of e is begin s <= {}1{}; end architecture;",
            "(".repeat(depth),
            ")".repeat(depth)
        )
    }

    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_systemverilog_over_ceiling_nesting_fails_in_bounded_time() {
        // ⛔ `ENGINE-UNIVERSAL-SERVICES.78` — this lock used to say "400 parens is over-ceiling",
        // which was true against a compiled-in 4096-frame ceiling and false the moment `.65`
        // derived the ceiling from the host's stack. Measured: 400 parens ACCEPTS in 2.60 s. The
        // over-ceiling input is now found, not asserted.
        let crossing = ceiling_crossing(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            systemverilog_nested_paren_source,
            ceiling_hang_detector_budget(),
            CEILING_LADDER_PINNED_RESERVATION,
        );
        crossing.require_crossing();
        assert_eq!(
            crossing.outcome.status,
            ParseStatus::Failure,
            "over-ceiling nesting must be rejected, not accepted. Ladder:\n  {}",
            crossing.rungs.join("\n  ")
        );
        assert_eq!(
            crossing
                .outcome
                .diagnostic
                .as_ref()
                .expect("over-ceiling nesting must carry a diagnostic")
                .code,
            "E_PARSE_FAILURE",
            "over-ceiling nesting must surface as a clean parse failure"
        );
        let budget = ceiling_hang_detector_budget();
        assert!(
            crossing.ladder_elapsed < budget,
            "the recursion ceiling is a BOUND: crossing it must fail fast, not search. The \
             whole ladder took {:?} (crossing rung {:?} at depth {}), budget {:?} DERIVED from \
             a {} B reservation — see ENGINE-UNIVERSAL-SERVICES.43 and .78. Ladder:\n  {}",
            crossing.ladder_elapsed,
            crossing.crossing_elapsed,
            crossing.source_depth,
            budget,
            CEILING_LADDER_PINNED_RESERVATION,
            crossing.rungs.join("\n  ")
        );
    }

    /// ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.78` — THE LOCK THAT WOULD HAVE CAUGHT THIS LEAF.
    ///
    /// Every ceiling lock in this file asserted a CONSEQUENCE of the ceiling's position (this
    /// depth is rejected, that one is not) and none asserted the PROPERTY `.65` actually
    /// established: that the ceiling is anchored to the reservation. So when `.65` moved the
    /// ceiling, the consequences went stale silently and the property was never checked at all.
    ///
    /// This reads `.69`(d)'s instrument at the refusal that ended the ladder and pins the
    /// ANCHORING, not a number: the reservation the probe measured is the reservation this
    /// process resolved, the spendable budget is a proper share of it, and the parse really did
    /// run out of that budget rather than being stopped by something the process could not
    /// learn.
    ///
    /// ⛔ `STACK_HEADROOM_RESERVE_DIVISOR` is deliberately NOT re-typed here. Asserting
    /// `budget == reservation - reservation / 16` would put a second copy of the engine's
    /// private constant in the tests — the same defect this leaf closes, wearing a different
    /// number. The relationship is what is checked.
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_recursion_ceiling_is_anchored_to_the_reservation() {
        let crossing = ceiling_crossing(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            systemverilog_nested_paren_source,
            ceiling_hang_detector_budget(),
            CEILING_LADDER_PINNED_RESERVATION,
        );
        let observed = crossing.require_crossing();
        // ⭐⭐ `.87`(b) — THE TEST NAMES THE RESERVATION, so this assertion is a real control
        // rather than a near-tautology. Before the pin both sides of it traced to the same
        // `dedicated_parse_stack_bytes()` call — the test read the value the engine had just
        // read — so it could only fail if the RECORDING were broken. Now the value flows
        // test -> runner -> thread -> guard -> observation, and the test's copy is independent
        // of the engine's.
        let reservation = CEILING_LADDER_PINNED_RESERVATION;
        assert!(
            observed.spend_is_measured(),
            "the refusal that ends the ladder must carry a real spend measurement, not a \
             not-measured zero: {:?}",
            observed
        );
        assert_eq!(
            observed.reservation_bytes, reservation,
            "the ceiling must be derived from the reservation the ladder PINNED"
        );
        assert!(
            observed.budget_bytes < observed.reservation_bytes
                && observed.budget_bytes > observed.reservation_bytes / 2,
            "the spendable budget must be a proper share of the reservation — a headroom \
             reserve, not the whole stack and not most of it: {:?}",
            observed
        );
        assert!(
            observed.bytes_per_frame > 0,
            "the per-frame cost must be MEASURED for this parse, not assumed: {:?}",
            observed
        );
        // The two stack-grounds refusals differ only in whether the last whole frame still
        // fitted, so this one inequality covers both without branching on the cause.
        assert!(
            observed.used_bytes + observed.bytes_per_frame > observed.budget_bytes,
            "the ceiling must fire because the RESERVATION ran out, not because the parse was \
             stopped by something else: {:?}. Ladder:\n  {}",
            observed,
            crossing.rungs.join("\n  ")
        );
    }

    /// ⭐⭐⭐ `ENGINE-UNIVERSAL-SERVICES.87`(b) — THE PROPORTIONALITY CONTROL, WHICH THE SV
    /// CONTRACT'S CENTRAL CLAIM RESTS ON AND WHICH NO TEST PERFORMED UNTIL NOW.
    ///
    /// The published claim is *"how you can tell it is really host-derived and not just a bigger
    /// number: vary the reservation and the boundary moves with it, linearly"* — 18.82 levels per
    /// MiB, flat to 0.14 %. That was measured BY HAND in `.65` and re-measured by hand in
    /// `.69`(d); nothing re-derived it, so the property the whole derived-ceiling design is sold
    /// on was a number in a document. `.69`(a) then MOVED the default reservation, making this
    /// exactly the claim a consumer would check first.
    ///
    /// ⛔⛔ **IT IS ASSERTED ON THE FRAME DEPTH, NEVER ON THE LADDER RUNG, AND THAT DISTINCTION IS
    /// PAID FOR.** `.69`(a) slice 1 compared reservations using a doubling ladder's stopping rung
    /// and got non-monotone nonsense — *"a ladder that chooses its own stopping point is not a
    /// controlled variable"*, because each reservation was measured on a DIFFERENT INPUT. The
    /// rung is quantised by `CEILING_LADDER_GROWTH`; the FRAME DEPTH at refusal is not, and
    /// `.69`(d) established it is a property of the STACK rather than of the input (two different
    /// inputs refused at the identical depth 31 568). So two ladders may legitimately stop at
    /// different rungs and still be compared here.
    ///
    /// ⚠️ TOLERANCE, and why it is not a fudge. `.69`(d) measured this ratio agreeing to
    /// **0.40 %** on one shape, and `.79`(a) measured per-frame cost stable to ~2 % within a
    /// profile. 10 % is far outside both and far inside the ≈33 % error a NON-scaling ceiling
    /// would show at these two reservations, so the control separates the hypotheses it exists to
    /// separate without pinning a number that has to be re-measured.
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_ceiling_depth_scales_with_the_reservation() {
        // ⭐⭐ THE PAIR IS (HALF THE PIN, THE PIN) AND NOT (THE PIN, DOUBLE IT), FOR A MEASURED
        // REASON. Crossing cost is Θ(depth²) (`.68`) and depth is LINEAR in the reservation, so
        // the two choices are not symmetric in price: the larger arm of a pair costs 4× the
        // smaller. Measured on this suite — pinned ladders only, 109 s; adding a DOUBLE-the-pin
        // arm, 454 s, i.e. +345 s for one control and a suite SLOWER than the host-dependent one
        // it replaced. Taking the pair DOWNWARD instead makes the expensive arm the one the other
        // ceiling locks already run and cache, so the marginal cost is the CHEAP ladder alone —
        // ≈¼ of the base — and the ratio under test is identical.
        //
        // ⚠️ The smaller arm sits BELOW `MIN_DEDICATED_PARSE_STACK_BYTES`, deliberately and
        // safely: that floor is *"an ordinary usability floor … a policy, not a proof"* (`.79`),
        // the explicit-reservation runner applies no floor by design, and `.79`(b)(c) makes the
        // guard's first sample reachable at EVERY reservation by construction. Testing further
        // from the design point is the stronger control, not the riskier one.
        const SMALLER: usize = CEILING_LADDER_PINNED_RESERVATION / 2;
        const LARGER: usize = CEILING_LADDER_PINNED_RESERVATION;

        let at = |reservation: usize| {
            ceiling_crossing(
                fam("systemverilog"),
                prof("systemverilog", "sv_2017"),
                systemverilog_nested_paren_source,
                ceiling_hang_detector_budget(),
                reservation,
            )
            .require_crossing()
        };
        let small = at(SMALLER);
        let large = at(LARGER);

        // Both readings must be real spends, or the ratio below is a ratio of two zeroes.
        assert!(
            small.spend_is_measured() && large.spend_is_measured(),
            "both refusals must carry a measured spend: {small:?} / {large:?}"
        );
        assert_eq!(small.reservation_bytes, SMALLER);
        assert_eq!(large.reservation_bytes, LARGER);

        // Parts-per-thousand integer arithmetic — no floats in a lock.
        let reservation_ratio = (LARGER as u128 * 1000) / SMALLER as u128;
        let depth_ratio = (large.depth as u128 * 1000) / small.depth as u128;
        let tolerance = reservation_ratio / 10;
        assert!(
            depth_ratio.abs_diff(reservation_ratio) <= tolerance,
            "the ceiling DEPTH must scale with the reservation — that proportionality is what \
             makes the ceiling host-derived rather than merely large, and it is the claim the \
             SystemVerilog integration contract publishes. reservation ratio {reservation_ratio}‰ \
             vs depth ratio {depth_ratio}‰ (tolerance {tolerance}‰). \
             small={small:?} large={large:?}"
        );

        // ⛔ RED CONTROL, run as part of the test: a ceiling that did NOT scale would leave the
        // two depths equal, and that really is outside the tolerance above — so this lock cannot
        // be satisfied by a constant ceiling.
        let unscaled_ratio = 1000u128;
        assert!(
            unscaled_ratio.abs_diff(reservation_ratio) > tolerance,
            "the control must be able to fail: a FIXED ceiling (depth ratio 1000‰) has to fall \
             outside the tolerance, or this test would pass on a ceiling that ignores the \
             reservation entirely"
        );
    }


    // ── `ENGINE-UNIVERSAL-SERVICES.61`(a) — THE PRECISION LOCKS ────────────────────
    //
    // The pair above proves the over-ceiling rejection is CLEAN and BOUNDED. It says
    // nothing about whether the rejection is COMPREHENSIBLE, and for the whole life of
    // that pair it was not: the ceiling refusal is backtracked away like any other
    // failing alternative, so what an embedder received was
    // `Parser did not consume full input at position 0` — a syntax-error message,
    // pointing at the START of the construct, about input that is syntactically
    // well-formed (neither IEEE 1800 nor IEEE 1076 bounds expression nesting depth).
    // Censused on both released families, that message contained **0 of the 5** terms a
    // consumer would search for.
    //
    // These two are a PAIR for the same reason the ones above are, and the second is
    // the one that matters most: a label that fires on every rejection would score 5 of
    // 5 on the census and be worthless — it would trade a diagnostic that names the
    // wrong cause for one that names a wrong cause more often. The control pins the
    // label to inputs that actually reached the ceiling.
    const CEILING_DIAGNOSTIC_TERMS: [&str; 5] =
        ["depth", "ceiling", "limit", "nest", "recursion"];

    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_over_ceiling_diagnostic_names_the_recursion_ceiling() {
        // `ENGINE-UNIVERSAL-SERVICES.78` — the same measured crossing the lock above uses. At
        // the old pinned 400 parens this test did not fail on the LABEL at all: the parse
        // succeeded, so there was no diagnostic to inspect and the failure text was
        // "over-ceiling nesting must carry a diagnostic" — a stale input reported as a missing
        // label.
        let crossing = ceiling_crossing(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            systemverilog_nested_paren_source,
            ceiling_hang_detector_budget(),
            CEILING_LADDER_PINNED_RESERVATION,
        );
        crossing.require_crossing();
        let diagnostic = crossing
            .outcome
            .diagnostic
            .as_ref()
            .expect("over-ceiling nesting must carry a diagnostic");
        // ⛔ The published code set stays STABLE: an embedder branching on
        // `E_PARSE_FAILURE` must keep matching this. The machine-readable distinction
        // is carried by the typed `ParseError::RecursionCeilingContacted` variant, not
        // by a new code string that would silently stop matching their existing arm.
        assert_eq!(
            diagnostic.code, "E_PARSE_FAILURE",
            "the ceiling label must not change the published diagnostic code"
        );
        let message = diagnostic.message.to_lowercase();
        let missing: Vec<&str> = CEILING_DIAGNOSTIC_TERMS
            .iter()
            .copied()
            .filter(|term| !message.contains(term))
            .collect();
        assert!(
            missing.is_empty(),
            "an over-ceiling rejection must NAME the ceiling. Missing {:?} from: {}",
            missing,
            diagnostic.message
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_ordinary_syntax_error_diagnostic_does_not_name_the_ceiling() {
        // The CONTROL half. This input is a genuine syntax error nowhere near the
        // ceiling, so the label must be ABSENT — mislabelling an ordinary syntax error
        // as a capacity failure sends the embedder hunting a nesting problem that does
        // not exist, which is the same defect class as the one `.61`(a) closes, pointed
        // the other way.
        let broken = "module m; assign x = ; endmodule";
        let outcome =
            parse_grammar_profile(fam("systemverilog"), prof("systemverilog", "sv_2017"), broken);
        assert_eq!(
            outcome.status,
            ParseStatus::Failure,
            "the control input must actually be rejected, or this lock proves nothing"
        );
        let message = outcome
            .diagnostic
            .expect("a rejection must carry a diagnostic")
            .message;
        assert!(
            !message.contains("recursion ceiling CONTACTED"),
            "an ordinary syntax error must NOT be labelled a capacity failure: {}",
            message
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_systemverilog_under_ceiling_nesting_still_parses() {
        // The CONTROL half: proves the bounded-time lock above is not being met by simply
        // refusing deep input.
        //
        // ⛔ `ENGINE-UNIVERSAL-SERVICES.78` — THE CONTROL HAD TO MOVE WITH THE THING IT
        // CONTROLS. It used to pin 250 parens as "~3 200 frames, under the 4096-frame ceiling".
        // That number is doubly stale: the 4096 is now only where the guard takes its FIRST
        // SAMPLE, and the ceiling itself is derived from the reservation — so on a host with a
        // smaller reservation 250 parens could sit ABOVE the cliff and this control would go RED
        // for the opposite of its own reason. The deepest rung the ladder actually SAW ACCEPTED
        // is a measurement of this host, and it is within a factor of two of the real cliff, so
        // the control is also tighter than the literal it replaces.
        let crossing = ceiling_crossing(
            fam("systemverilog"),
            prof("systemverilog", "sv_2017"),
            systemverilog_nested_paren_source,
            ceiling_hang_detector_budget(),
            CEILING_LADDER_PINNED_RESERVATION,
        );
        assert!(
            crossing.deepest_accepting_depth > 0,
            "the ladder must record an ACCEPTING rung for this control to stand on — its seed \
             is chosen to be far under the guard's own first sample. Ladder:\n  {}",
            crossing.rungs.join("\n  ")
        );
        let under = systemverilog_nested_paren_source(crossing.deepest_accepting_depth);
        let started = std::time::Instant::now();
        let outcome =
            parse_grammar_profile(fam("systemverilog"), prof("systemverilog", "sv_2017"), &under);
        let elapsed = started.elapsed();
        assert_eq!(
            outcome.status,
            ParseStatus::Success,
            "sub-ceiling nesting ({} levels) must still be accepted — a bounded-time ceiling \
             must not be bought by lowering it ({:?})",
            crossing.deepest_accepting_depth,
            outcome.diagnostic
        );
        let budget = ceiling_hang_detector_budget();
        assert!(
            elapsed < budget,
            "sub-ceiling nesting ({} levels) took {:?}, budget {:?} DERIVED from a {} B \
             reservation",
            crossing.deepest_accepting_depth,
            elapsed,
            budget,
            CEILING_LADDER_PINNED_RESERVATION
        );
    }

    // ⛔ THERE IS DELIBERATELY NO VHDL TWIN OF THE FAST PAIR ABOVE, and the reason is measured.
    // VHDL has no CHEAP over-ceiling depth: its plateau is already saturated at its own cliff
    // (700 parens 18.56 s, 800/1000/2000 all ~18 s in release — 222 s in debug), because the
    // residual cost there is error construction, not search (`ENGINE-UNIVERSAL-SERVICES.44`). A
    // second VHDL arm would therefore cost ~4 minutes per run to re-derive exactly what
    // `parser_embedding_vhdl_deep_nesting_yields_clean_diagnostic_not_process_abort` already
    // proves now that it carries a clock. One arm per family, and the family with a cheap
    // over-ceiling depth gets the precise one.

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn parser_embedding_uses_regex_generated_backend_when_available() {
        let outcome =
            parse_grammar_profile(fam("regex"), prof("regex", "regex_default"), "a|b");
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());
        assert_ne!(maybe_code, Some("E_BACKEND_UNAVAILABLE"));
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_integration_contract_accepts_declared_success_samples() {
        let manifest = regex_parser_integration_contract_manifest();

        for sample in &manifest.success_samples {
            if let Err(diagnostic) = crate::families::regex::embed::parse_regex_default_result(&sample.input) {
                panic!(
                    "expected regex success sample '{}' to parse, got {}: {}",
                    sample.name, diagnostic.code, diagnostic.message
                );
            }
        }
    }

    /// PGEN-RGX-0077 regression — `\Q...\E quantifier?` matched runs must
    /// surface their pieces FLAT in `pattern[0][0]`, not wrapped in an extra
    /// array. The `concatenation = piece+ -> [$1**]` flatten-spread codegen
    /// has to peel the `Alternative` wrapping that the codegen places around
    /// each piece-rule branch result, then unwrap the inner `Sequence`/
    /// `Quantified`/`Json(Array)` array shape that
    /// `piece_quoted_run_quantified` produced via `[$2**, ...]`. Pre-fix the
    /// peel-Alternative step was missing, so every multi-char `\Q...\E
    /// quantifier?` AST carried one extra wrap layer; degenerate single-char
    /// and empty `\Q...\E` cases were unaffected (atom-fallback path). RGX
    /// caught this immediately after the slice-6 quantifier-subtree closure
    /// changed surrounding shape; the PGEN-RGX-0075 regression-lock test only
    /// covered plain literal multi-piece (`"a"`/`"ab"`/`"abc"`/`"hello"`).
    ///
    /// This test pins the family-table coverage from the bug report so the
    /// bug cannot regress on either the simple or the `\Q...\E` route.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0077_quoted_run_quantified_pieces_flat_in_concatenation() {
        // (input, expected_atoms_in_order). Atom values match the PGEN-RGX-0074
        // family-table: `\Qab*\E{2,}` → 3 pieces `a`, `b`, `*` (with `{2,}`
        // attached to the trailing `*`); `\Qab\E{3}` → 2 pieces `a`, `b`
        // (with `{3}` on `b`); etc. The test asserts on `atom` only here —
        // the full quantifier object is checked structurally below.
        let cases = [
            (r"\Qab*\E{2,}",   &["a", "b", "*"][..]),
            (r"\Qabc\E?",      &["a", "b", "c"][..]),
            (r"\Qab\E{3}",     &["a", "b"][..]),
            (r"\Qabc\E{2}",    &["a", "b", "c"][..]),
            (r"\Qabcdef\E+",   &["a", "b", "c", "d", "e", "f"][..]),
            (r"\Qab\E{1,3}",   &["a", "b"][..]),
            (r"\Qab*\E{2}",    &["a", "b", "*"][..]),
            (r"\Qab*\E*",      &["a", "b", "*"][..]),
            (r"\Qab*\E*?",     &["a", "b", "*"][..]),
        ];

        for (input, expected_atoms) in cases {
            let dump = regex_ast_dump_json(input);
            let pieces = dump
                .pointer("/content/Json/pattern/0/0")
                .and_then(|v| v.as_array())
                .unwrap_or_else(|| {
                    panic!(
                        "input {:?}: pattern[0][0] is not an array — typed-shape regression?\n\
                         full dump: {}",
                        input,
                        serde_json::to_string_pretty(&dump).unwrap_or_default()
                    )
                });
            assert_eq!(
                pieces.len(),
                expected_atoms.len(),
                "input {:?}: expected {} pieces flat, got {} — \
                 PGEN-RGX-0077 regressed (extra wrap)?\n\
                 pattern[0][0]: {}",
                input,
                expected_atoms.len(),
                pieces.len(),
                serde_json::to_string_pretty(&dump["content"]["Json"]["pattern"][0][0])
                    .unwrap_or_default()
            );
            for (idx, expected_atom) in expected_atoms.iter().enumerate() {
                let actual_atom = pieces[idx]
                    .pointer("/atom")
                    .and_then(|v| v.as_str())
                    .unwrap_or_else(|| {
                        panic!(
                            "input {:?}: piece[{}] does not have a string `atom` field; \
                             pieces are not typed objects? piece[{idx}]: {}",
                            input,
                            idx,
                            serde_json::to_string_pretty(&pieces[idx]).unwrap_or_default(),
                        )
                    });
                assert_eq!(
                    actual_atom, *expected_atom,
                    "input {:?}: piece[{}].atom expected {:?}, got {:?}",
                    input, idx, expected_atom, actual_atom
                );
            }
            // The quantifier (when present in the source) must attach to the
            // LAST piece only. Verifies the slice-6 typed-quantifier shape
            // alongside PGEN-RGX-0074's "quantifier-binds-to-last-char".
            let last_piece = pieces.last().expect("non-empty pieces above");
            let last_quantifier = last_piece
                .get("quantifier")
                .expect("piece carries quantifier slot");
            // `last_quantifier` is either an empty array (if the source's
            // `\Q...\E` had no trailing quantifier — none of the test cases
            // here do) or a typed `{type:"quantifier",min,max,greediness}`
            // object. All the cases above DO have a trailing quantifier so
            // the object form is expected.
            let quant_obj = last_quantifier
                .as_object()
                .unwrap_or_else(|| panic!(
                    "input {:?}: last piece's quantifier should be a typed object \
                     (slice-6 shape), got {}",
                    input,
                    serde_json::to_string_pretty(last_quantifier).unwrap_or_default(),
                ));
            assert_eq!(
                quant_obj.get("type").and_then(|v| v.as_str()),
                Some("quantifier"),
                "input {:?}: last piece's quantifier.type expected \"quantifier\"",
                input
            );

            // For pieces 0..N-1, quantifier should be the empty array (no
            // suffix matched at that piece's position) — proves the
            // quantifier didn't accidentally spread to inner pieces.
            for inner_idx in 0..pieces.len().saturating_sub(1) {
                let inner_quant = pieces[inner_idx]
                    .get("quantifier")
                    .expect("piece carries quantifier slot");
                assert!(
                    matches!(inner_quant, serde_json::Value::Array(arr) if arr.is_empty()),
                    "input {:?}: piece[{}].quantifier should be empty array (no suffix), \
                     got {} — quantifier wrongly attached to non-trailing piece?",
                    input,
                    inner_idx,
                    serde_json::to_string_pretty(inner_quant).unwrap_or_default(),
                );
            }
        }
    }

    /// PGEN-RGX-0075 regression — multi-piece concatenation must surface
    /// every piece in the typed `regex.pattern` field. Pre-fix, the
    /// `concatenation = piece+ -> [$1**]` annotation silently dropped
    /// every piece past the first because the `$N` codegen incorrectly
    /// peeled `elements[0]` from a Quantified base. RGX caught this when
    /// `Regex::compile("abc")` matched only `"a"` instead of `"abc"`.
    /// Pinning the empirical shape so the bug cannot regress silently.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0075_multi_piece_concatenation_surfaces_all_pieces() {
        let cases = [
            ("a", 1usize, &["a"][..]),
            ("ab", 2, &["a", "b"][..]),
            ("abc", 3, &["a", "b", "c"][..]),
            ("hello", 5, &["h", "e", "l", "l", "o"][..]),
        ];

        for (input, expected_count, expected_atoms) in cases {
            let dump = regex_ast_dump_json(input);
            let pieces = dump
                .pointer("/content/Json/pattern/0/0")
                .and_then(|v| v.as_array())
                .unwrap_or_else(|| {
                    panic!(
                        "input {:?}: pattern[0][0] is not an array — typed-shape regression?\n\
                         full dump: {}",
                        input,
                        serde_json::to_string_pretty(&dump).unwrap_or_default()
                    )
                });
            assert_eq!(
                pieces.len(),
                expected_count,
                "input {:?}: expected {} pieces, got {} — PGEN-RGX-0075 regressed?\n\
                 pattern: {}",
                input,
                expected_count,
                pieces.len(),
                serde_json::to_string_pretty(&dump["content"]["Json"]["pattern"])
                    .unwrap_or_default()
            );
            for (idx, expected_atom) in expected_atoms.iter().enumerate() {
                let actual_atom = pieces[idx]
                    .pointer("/atom")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                assert_eq!(
                    actual_atom, *expected_atom,
                    "input {:?}: piece[{}].atom expected {:?}, got {:?}",
                    input, idx, expected_atom, actual_atom
                );
            }
        }
    }

    /// PGEN-RGX-0080 regression — counted quantifier `{m,n}` must accept
    /// whitespace at every position between `{` and `}`, not just at the
    /// outer boundaries. PCRE2 default-mode rule per
    /// `pcre2pattern(3) §"Repetition"`: "spaces and tabs may appear at
    /// any point inside the curly brackets". Pre-fix, only outer-boundary
    /// whitespace worked (`a{ 1,2 }`); whitespace abutting the comma
    /// (`a{ 1 , 2 }`, `a{1 ,2}`, `a{1, 2}`) failed and the parser fell
    /// back to per-character literal pieces (a structurally-wrong
    /// successful parse).
    ///
    /// Fix: `counted_quantifier_body` rule rewritten to allow `ws?` at
    /// every position between digits, comma, and digits.
    ///
    /// Pinning the typed-shape so the bug cannot regress.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0080_counted_quantifier_accepts_inner_whitespace() {
        // Each pattern should produce a single piece with quantifier
        // {min:1, max:2}, regardless of whitespace placement inside `{...}`.
        let cases = [
            "a{1,2}",
            "a{ 1,2 }",
            "a{ 1 , 2 }",
            "a{1 ,2}",
            "a{1, 2}",
            "a{ 1 ,2 }",
        ];

        for input in cases {
            let dump = regex_ast_dump_json(input);
            let pieces = dump
                .pointer("/content/Json/pattern/0/0")
                .and_then(|v| v.as_array())
                .unwrap_or_else(|| {
                    panic!(
                        "input {:?}: pattern[0][0] is not an array — typed-shape regression?\n\
                         full dump: {}",
                        input,
                        serde_json::to_string_pretty(&dump).unwrap_or_default()
                    )
                });
            assert_eq!(
                pieces.len(),
                1,
                "input {:?}: expected 1 quantified piece, got {} — \
                 PGEN-RGX-0080 regressed (parser fell back to literal pieces)?\n\
                 pattern: {}",
                input,
                pieces.len(),
                serde_json::to_string_pretty(&dump["content"]["Json"]["pattern"])
                    .unwrap_or_default()
            );
            let quantifier = pieces[0].pointer("/quantifier").unwrap_or_else(|| {
                panic!(
                    "input {:?}: piece has no quantifier field\nfull dump: {}",
                    input,
                    serde_json::to_string_pretty(&dump).unwrap_or_default()
                )
            });
            let min = quantifier.pointer("/min").and_then(|v| v.as_u64());
            let max = quantifier.pointer("/max").and_then(|v| v.as_u64());
            assert_eq!(
                min,
                Some(1),
                "input {:?}: expected quantifier.min = 1, got {:?} — \
                 PGEN-RGX-0080 regressed?\n\
                 quantifier: {}",
                input,
                min,
                serde_json::to_string_pretty(quantifier).unwrap_or_default()
            );
            assert_eq!(
                max,
                Some(2),
                "input {:?}: expected quantifier.max = 2, got {:?} — \
                 PGEN-RGX-0080 regressed?\n\
                 quantifier: {}",
                input,
                max,
                serde_json::to_string_pretty(quantifier).unwrap_or_default()
            );
        }
    }

    /// PGEN-RGX-0079 regression — invalid braced escapes (`\o{1239}` etc.)
    /// must be REJECTED at parse time, not silently misparsed as
    /// `simple_escape("o")` + `counted_quantifier{1239,1239}` (which is
    /// what happened pre-fix and is what the bug report calls out as
    /// the "parses but returns the wrong AST" class).
    ///
    /// The fix adds negative-lookahead guards to `simple_escape` blocking
    /// `\o{`, `\x{`, `\p{`, `\P{` from falling through to the catch-all
    /// shorthand match. (`\u{...}` is already rejected by the host-side
    /// compile validator.)
    ///
    /// Pinning all 5 reproducer-matrix patterns from the bug report,
    /// plus the audit-recommended `\x{12g}` and `\p{!}` cases.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0079_invalid_braced_escapes_rejected_not_misparsed() {
        let must_reject = [
            "\\o{1239}",  // non-octal digit `9`
            "\\o{8}",     // smallest reproducer; `8` not octal
            "\\o{}",      // empty braces
            "\\o{12abc}", // letters mixed in
            "\\o{12 34}", // whitespace inside
            "\\x{12g}",   // audit-recommended: hex form should also reject
            "\\p{!}",     // audit-recommended: property form should reject
        ];

        for input in must_reject {
            let outcome =
                parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                outcome.status,
                ParseStatus::Failure,
                "input {:?} expected to be REJECTED — PGEN-RGX-0079 regressed?\n\
                 outcome: {:#?}",
                input,
                outcome
            );
        }

        // Sanity check: valid forms must still PASS.
        let must_accept = [
            "\\o{777}", "\\o{0}", "\\o{12}", "\\xFF", "\\x{1F}",
            "\\pL", "\\p{Lu}", "\\P{Nd}",
            "\\d", "\\w", "\\s", "\\.",
        ];

        for input in must_accept {
            let outcome =
                parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                outcome.status,
                ParseStatus::Success,
                "input {:?} expected to PARSE successfully — PGEN-RGX-0079 fix \
                 caused a false-negative regression on a valid escape?\n\
                 outcome: {:#?}",
                input,
                outcome
            );
        }
    }

    /// PGEN-RGX-0081: typed `\g`-prefixed backref/subroutine shape lost
    /// the bracket-form distinction. Pre-fix: all 5 forms (`\g<n>`,
    /// `\g{n}`, `\g<1>`, `\g{1}`, `\gN`) collapsed to
    /// `kind:"subroutine"`. PCRE2 distinguishes angle/apostrophe
    /// (subroutine call) from brace/bare (back-reference) — the
    /// bracket form determines the semantic. Fix split the `\\g`
    /// branch in `backreference` into 7 sub-branches with 4
    /// kinds: `subroutine_named`, `subroutine_numeric`,
    /// `named_braced` (shared with `\k{...}`), `numeric_backreference`.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0081_g_prefixed_backref_preserves_bracket_form() {
        // REGEX-PCRE2-FIDELITY.4.11 made unknown-name references a GRAMMAR-owned
        // reject (phase:final `regex_defined_capture_name` obligation), so every
        // referenced group must be defined in the pattern — exactly PCRE2's rule
        // (pcre2test 10.47: bare `\g<n>` = error 115 "reference to non-existent
        // subpattern"; each pattern below verified accepted). RGX-0078.5.i.4.t1.
        let cases: &[(&str, &str)] = &[
            // angle/apostrophe forms = subroutine call
            ("(?<n>x)\\g<n>", "subroutine_named"),
            ("(?<n>x)\\g'n'", "subroutine_named"),
            ("(x)\\g<1>", "subroutine_numeric"),
            ("(x)\\g'1'", "subroutine_numeric"),
            // brace form = back-reference (named or numeric depending
            // on inner content)
            ("(?<n>x)\\g{n}", "named_braced"),
            ("(x)\\g{1}", "numeric_backreference"),
            // bare digit form = numeric back-reference
            ("(x)\\g1", "numeric_backreference"),
            // existing kinds still produced for the \k family
            ("(?<n>x)\\k<n>", "named"),
            ("(?<n>x)\\k{n}", "named_braced"),
            ("(x)\\1", "numeric"),
        ];

        for (pattern, expected_kind) in cases {
            let outcome = parse_grammar_profile_ast_dump_named(
                "regex",
                "regex_default",
                pattern,
                &AstDumpOptions::default(),
            );
            assert!(
                matches!(outcome.status, ParseStatus::Success),
                "pattern {:?} did not parse: {:?}",
                pattern,
                outcome.diagnostic
            );
            let dump = outcome
                .ast_dump
                .as_ref()
                .expect("ast_dump on Success outcome");
            let dump_text = dump.dump_json.clone();
            // The kind discriminator should appear in the dump JSON.
            assert!(
                dump_text.contains(&format!("\"kind\":\"{}\"", expected_kind)),
                "pattern {:?} expected kind {:?} in dump but got: {}",
                pattern,
                expected_kind,
                dump_text
            );
        }
    }

    /// PGEN-RGX-0082: `code_block_lang` annotation referenced `$4`
    /// (the optional `ws?` slot) instead of `$5` (the actual
    /// `code_content`). Pre-fix: `(?{native:NAME})` produced
    /// `{kind:"code_block", lang:"native", content:[]}` — the
    /// callback name was silently dropped. Fix: bumped the positional
    /// ref to `$5` so content carries the actual code body.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0082_code_block_lang_preserves_content() {
        let cases: &[(&str, &str)] = &[
            ("(?{native:check_env})", "check_env"),
            ("(?{native:my_callback_42})", "my_callback_42"),
            ("(?{native:})", ""),
            ("(?{lua:print('x')})", "print"),
        ];

        for (pattern, expected_substr) in cases {
            let outcome = parse_grammar_profile_ast_dump_named(
                "regex",
                "regex_default",
                pattern,
                &AstDumpOptions::default(),
            );
            assert!(
                matches!(outcome.status, ParseStatus::Success),
                "pattern {:?} did not parse: {:?}",
                pattern,
                outcome.diagnostic
            );
            let dump = outcome
                .ast_dump
                .as_ref()
                .expect("ast_dump on Success outcome");
            let dump_text = dump.dump_json.clone();
            // Empty-body case: just confirm the kind is present and a
            // content field exists. Non-empty: confirm the body chars
            // appear in the dump.
            assert!(
                dump_text.contains("\"kind\":\"code_block\""),
                "pattern {:?} expected code_block in dump: {}",
                pattern,
                dump_text
            );
            if !expected_substr.is_empty() {
                // The body chars should appear in the content array.
                // The content is per-char strings — check each char of
                // the expected substring appears.
                for ch in expected_substr.chars() {
                    let needle = format!("\"{}\"", ch);
                    assert!(
                        dump_text.contains(&needle),
                        "pattern {:?} expected char {:?} in code_block content but dump = {}",
                        pattern,
                        ch,
                        dump_text
                    );
                }
            }
        }
    }

    /// Ledger REGEX-0128 (release 1.1.113): `\N{U+hex}` is ONE node, `{type: "escape", kind: "codepoint", digits}`,
    /// where every release before gave the shorthand `\N` followed by the braces' text as literal characters. `digits`
    /// is the hex text as written, without the blanks PCRE2 allows inside the braces' edges.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_code_point_escape_is_one_node() {
        let cases: &[(&str, &str)] = &[
            (r"\N{U+41}", r#"{"digits":"41","kind":"codepoint","type":"escape"}"#),
            (r"\N{ U+0041 }", r#"{"digits":"0041","kind":"codepoint","type":"escape"}"#),
            (r"[\N{U+41}]", r#"{"digits":"41","kind":"codepoint","type":"escape"}"#),
            (r"[\N{U+41}-\N{U+5A}]", r#"{"digits":"5A","kind":"codepoint","type":"escape"}"#),
            (r"(?[\N{U+41}])", r#"{"digits":"41","kind":"codepoint","type":"escape"}"#),
            (r"\N{U+10FFFF}+", r#"{"digits":"10FFFF","kind":"codepoint","type":"escape"}"#),
        ];
        for (pattern, expected_node) in cases {
            let outcome = parse_grammar_profile_ast_dump_named("regex", "regex_default", pattern, &AstDumpOptions::default());
            assert!(matches!(outcome.status, ParseStatus::Success), "REGEX-0128: {pattern:?} must be read: {:?}", outcome.diagnostic);
            let dump = outcome.ast_dump.as_ref().expect("ast_dump on Success outcome");
            assert!(dump.dump_json.contains(expected_node), "REGEX-0128: {pattern:?} expected {expected_node} in: {}", dump.dump_json);
            assert!(!dump.dump_json.contains(r#""char":"N""#), "REGEX-0128: {pattern:?} still holds a shorthand N: {}", dump.dump_json);
        }
    }

    /// PGEN-RGX-0089 (ledger REGEX-0115): the backspace escape `\b` inside the
    /// Perl extended class `(?[...])` lost its derivation at release 1.1.82 —
    /// `.3.13` dropped `b` from `simple_escape_letter_strict` (sound at body
    /// level where `anchor` owns `\b`), but `extended_class_element` routes
    /// escapes through the generic `escape` rule, where `\b` then had NO
    /// derivation. Fix: the dedicated `extended_class_backspace_escape`
    /// grammar branch restores the PCRE2 class-context meaning (backspace,
    /// U+0008) for extended classes only. Oracle: pcre2test 10.47.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0089_extended_class_backspace_escape_accepts() {
        const BACKSPACE_ESCAPE_NODE: &str = r#"{"char":"b","kind":"shorthand","type":"escape"}"#;
        // (pattern, expected node substring) — all PCRE2-ACCEPT.
        let accept_cases: &[(&str, &str)] = &[
            ("(?[\\b])", BACKSPACE_ESCAPE_NODE),
            ("(?[[\\b]])", BACKSPACE_ESCAPE_NODE),
            // The shipped RGX control-literal fixture body (green on 1.1.81).
            ("(?[\\a | \\b | \\e | \\f])+", BACKSPACE_ESCAPE_NODE),
            ("(?[\\b])*", BACKSPACE_ESCAPE_NODE),
            // Ordinary class + body anchor: unaffected surfaces stay accepted.
            ("[\\b]", BACKSPACE_ESCAPE_NODE),
            ("x\\b", r#""kind":"word_boundary""#),
        ];
        for (pattern, expected_substr) in accept_cases {
            let outcome = parse_grammar_profile_ast_dump_named(
                "regex",
                "regex_default",
                pattern,
                &AstDumpOptions::default(),
            );
            assert!(
                matches!(outcome.status, ParseStatus::Success),
                "PGEN-RGX-0089: pattern {:?} must ACCEPT (PCRE2 10.47 accepts) but failed: {:?}",
                pattern,
                outcome.diagnostic
            );
            let dump = outcome
                .ast_dump
                .as_ref()
                .expect("ast_dump on Success outcome");
            assert!(
                dump.dump_json.contains(expected_substr),
                "PGEN-RGX-0089: pattern {:?} expected {:?} in dump but got: {}",
                pattern,
                expected_substr,
                dump.dump_json
            );
        }
        // PCRE2-REJECT invariants: the fix must NOT widen beyond `\b`.
        // `(?[\B])` / `(?[\A])` = pcre2 err 107 (escape invalid in class);
        // `\b*` = err 109 (quantifier on a non-repeatable item — the `.3.13`
        // body-level fix this slice must not regress).
        let reject_cases: &[&str] = &["(?[\\B])", "(?[\\A])", "\\b*"];
        for pattern in reject_cases {
            let outcome = parse_grammar_profile_ast_dump_named(
                "regex",
                "regex_default",
                pattern,
                &AstDumpOptions::default(),
            );
            assert!(
                matches!(outcome.status, ParseStatus::Failure),
                "PGEN-RGX-0089: pattern {:?} must stay REJECTED (PCRE2 10.47 rejects) but parsed",
                pattern
            );
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    fn run_with_regex_worker_stack<F: FnOnce() + Send + 'static>(f: F) {
        std::thread::Builder::new()
            .name("pgen-regex-test-worker".to_string())
            .stack_size(crate::families::regex::STACK_BYTES)
            .spawn(f)
            .expect("spawn regex test worker thread")
            .join()
            .expect("regex test worker thread panicked");
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_enforces_declared_ast_shape_for_success_samples() {
        run_with_regex_worker_stack(|| {
        let manifest = regex_parser_integration_contract_manifest();

        for sample in &manifest.success_samples {
            if sample.required_rule_names.is_empty()
                && sample.forbidden_rule_names.is_empty()
                && sample.expected_rule_texts.is_empty()
            {
                continue;
            }

            let parsed = regex_ast_dump_json(&sample.input);
            for rule_name in &sample.required_rule_names {
                assert!(
                    !regex_rule_spans(&parsed, rule_name).is_empty(),
                    "expected regex success sample '{}' to contain AST rule '{}'",
                    sample.name,
                    rule_name
                );
            }
            for rule_name in &sample.forbidden_rule_names {
                assert!(
                    regex_rule_spans(&parsed, rule_name).is_empty(),
                    "expected regex success sample '{}' to forbid AST rule '{}'",
                    sample.name,
                    rule_name
                );
            }
            for (rule_name, expected_texts) in &sample.expected_rule_texts {
                assert_eq!(
                    regex_rule_texts(&sample.input, &parsed, rule_name),
                    *expected_texts,
                    "expected regex success sample '{}' to preserve exact text for AST rule '{}'",
                    sample.name,
                    rule_name
                );
            }
        }
        });
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_integration_contract_rejects_declared_failure_samples() {
        let manifest = regex_parser_integration_contract_manifest();

        for sample in &manifest.failure_samples {
            let diagnostic = crate::families::regex::embed::parse_regex_default_result(&sample.input)
                .expect_err("expected regex failure sample to fail");
            assert_eq!(
                diagnostic.code, "E_PARSE_FAILURE",
                "expected failure sample '{}' to produce parse failure",
                sample.name
            );
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_integration_contract_failures_are_machine_localizable() {
        let manifest = regex_parser_integration_contract_manifest();

        for sample in &manifest.failure_samples {
            let diagnostic = crate::families::regex::embed::parse_regex_default_result(&sample.input)
                .expect_err("expected regex failure sample to fail");
            let location = diagnostic
                .location
                .as_ref()
                .expect("generated regex failures should expose structured location");
            assert!(location.line >= 1, "line must be one-based");
            assert!(location.column >= 1, "column must be one-based");
            assert!(
                location.byte_offset <= sample.input.len(),
                "byte_offset must not point past the original input"
            );
        }
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_systemverilog_parser)))]
    #[test]
    fn parser_embedding_ast_dump_reports_missing_systemverilog_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("systemverilog").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("systemverilog", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn parser_embedding_ast_dump_uses_systemverilog_generated_backend_when_available() {
        let outcome =
            crate::families::systemverilog::embed::parse_systemverilog_2017_ast_dump("module m; endmodule", &AstDumpOptions::default());
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());
        assert_ne!(maybe_code, Some("E_BACKEND_UNAVAILABLE"));
        if outcome.status == ParseStatus::Success {
            let ast_dump = outcome.ast_dump.expect("ast dump payload");
            let parsed: serde_json::Value =
                serde_json::from_str(&ast_dump.dump_json).expect("dump json");
            assert!(parsed.is_object());
        }
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_vhdl_parser)))]
    #[test]
    fn parser_embedding_ast_dump_reports_missing_vhdl_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("vhdl").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("vhdl", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(not(all(feature = "generated_parsers", has_generated_regex_parser)))]
    #[test]
    fn parser_embedding_ast_dump_reports_missing_regex_backend() {
        // Without the artifact the family is not registered at all, so it cannot be resolved —
        // the derived API has no "known family whose backend is missing".
        let err = GrammarFamily::from_str("regex").expect_err("an unregistered family does not resolve");
        assert_eq!(err.code, "E_INVALID_ARGUMENT");
        let outcome = parse_grammar_profile_named("regex", "", "");
        assert_eq!(outcome.status, ParseStatus::Failure);
        assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_INVALID_ARGUMENT"));
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_integration_contract_ast_dump_succeeds_for_contract_sample() {
        let manifest = regex_parser_integration_contract_manifest();
        let outcome = crate::families::regex::embed::parse_regex_default_ast_dump(
            &manifest.success_samples[1].input,
            &AstDumpOptions::default(),
        );

        assert_eq!(outcome.status, ParseStatus::Success);
        let ast_dump = outcome.ast_dump.expect("ast dump payload");
        let parsed: serde_json::Value =
            serde_json::from_str(&ast_dump.dump_json).expect("dump json");
        assert!(parsed.is_object());
        assert_regex_ast_dump_node_schema(&parsed);
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_whole_pattern_recursion_as_subroutine_call() {
        let parsed = regex_ast_dump_json("(?R)");

        assert_eq!(regex_rule_spans(&parsed, "subroutine_call"), vec![(0, 4)]);
        assert_eq!(regex_rule_spans(&parsed, "subroutine_target"), vec![(2, 3)]);
        assert!(
            regex_rule_spans(&parsed, "inline_modifiers").is_empty(),
            "whole-pattern recursion must not be misclassified as inline modifiers"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_returned_capture_subroutine() {
        // Since regex release 1.1.118 the group a number names must exist (PCRE2's error 115): the text was `(?1(1))`.
        let input = "()(?1(1))";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(regex_rule_spans(&parsed, "subroutine_call"), vec![(2, 9)]);
        assert_eq!(
            regex_rule_spans(&parsed, "returned_capture_subroutine"),
            vec![(4, 8)]
        );
        assert_eq!(regex_rule_spans(&parsed, "subroutine_target"), vec![(4, 5)]);
        assert_eq!(
            regex_rule_spans(&parsed, "returned_capture_group_list"),
            vec![(5, 8)]
        );
        assert_eq!(
            regex_rule_texts(input, &parsed, "returned_capture_group"),
            vec!["1"]
        );
        assert_eq!(
            regex_rule_texts(input, &parsed, "signed_digits"),
            vec!["1", "1"]
        );
        assert!(
            regex_rule_spans(&parsed, "inline_modifiers").is_empty(),
            "returned-capture subroutine must not be misclassified as inline modifiers"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_numeric_backreferences() {
        let parsed = regex_ast_dump_json("(a)\\1");

        assert_eq!(regex_rule_spans(&parsed, "backreference"), vec![(3, 5)]);
        assert!(
            regex_rule_spans(&parsed, "escape").is_empty(),
            "numeric backreference must not be reported as a generic escape"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_braced_octal_escape() {
        let parsed = regex_ast_dump_json("\\o{101}");

        assert_eq!(regex_rule_spans(&parsed, "escape"), vec![(0, 7)]);
        assert_eq!(regex_rule_spans(&parsed, "octal_escape"), vec![(1, 7)]);
        assert_eq!(regex_rule_spans(&parsed, "octal_digits"), vec![(3, 6)]);
        assert!(
            regex_rule_spans(&parsed, "simple_escape").is_empty(),
            "braced octal escape must not degrade into a simple escape"
        );
        assert!(
            regex_rule_spans(&parsed, "quantifier").is_empty(),
            "braced octal escape must not spill into a counted quantifier"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_single_byte_escape() {
        let input = "ab\\Cde";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(regex_rule_spans(&parsed, "escape"), vec![(2, 4)]);
        assert_eq!(regex_rule_spans(&parsed, "escape_unit"), vec![(3, 4)]);
        assert_eq!(
            regex_rule_spans(&parsed, "single_byte_escape"),
            vec![(3, 4)]
        );
        assert!(
            regex_rule_spans(&parsed, "simple_escape").is_empty(),
            "\\C must transport as PCRE2's dedicated single-code-unit escape"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_numeric_angle_subroutine_ref() {
        // Since regex release 1.1.118 the group a number names must exist (PCRE2's error 115): the text was `\g<1>`.
        let parsed = regex_ast_dump_json("()\\g<1>");

        assert_eq!(regex_rule_spans(&parsed, "backreference"), vec![(2, 7)]);
        assert_eq!(regex_rule_spans(&parsed, "subroutine_ref"), vec![(4, 7)]);
        assert_eq!(regex_rule_spans(&parsed, "signed_digits"), vec![(5, 6)]);
        assert!(
            regex_rule_spans(&parsed, "escape").is_empty(),
            "numeric angle subroutine ref must not degrade into a generic escape"
        );
        assert!(
            regex_rule_spans(&parsed, "literal").is_empty(),
            "numeric angle subroutine ref must not spill into literal atoms"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_classifies_language_tagged_code_blocks() {
        for (tag, body, input) in [
            ("lua", "return true", "(?{lua:return true})"),
            ("js", "return true;", "(?{js:return true;})"),
            ("javascript", "return true;", "(?{javascript:return true;})"),
            ("rhai", "let x = 1;", "(?{rhai:let x = 1;})"),
            ("native", "callback_name", "(?{native:callback_name})"),
            ("wasm", "module:function", "(?{wasm:module:function})"),
        ] {
            let parsed = regex_ast_dump_json(input);

            assert_eq!(
                regex_rule_spans(&parsed, "code_block_lang"),
                vec![(0, input.len() as u64)],
                "tagged code block '{}' must classify as code_block_lang",
                input
            );
            assert_eq!(
                regex_rule_spans(&parsed, "code_lang"),
                vec![(3, (3 + tag.len()) as u64)],
                "tagged code block '{}' must preserve the language tag span",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "code_lang"),
                vec![tag.to_string()],
                "tagged code block '{}' must preserve the language tag text",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "code_content"),
                vec![body.to_string()],
                "tagged code block '{}' must preserve the full code body text",
                input
            );
            assert!(
                regex_rule_spans(&parsed, "code_block_plain").is_empty(),
                "tagged code block '{}' must not degrade into code_block_plain",
                input
            );
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_preserves_plain_code_blocks_as_plain() {
        let input = "(?{payload})";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(
            regex_rule_spans(&parsed, "code_block_plain"),
            vec![(0, input.len() as u64)]
        );
        assert!(
            regex_rule_spans(&parsed, "code_block_lang").is_empty(),
            "plain code blocks must not be misclassified as code_block_lang"
        );
        assert!(
            regex_rule_spans(&parsed, "code_lang").is_empty(),
            "plain code blocks must not synthesize a language tag"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_preserves_conditional_false_branch() {
        // Since regex release 1.1.118 the group a number names must exist (PCRE2's error 115): the text was `(?(1)a|b)`.
        let parsed = regex_ast_dump_json("()(?(1)a|b)");

        assert_eq!(regex_rule_spans(&parsed, "conditional"), vec![(2, 11)]);
        assert_eq!(regex_rule_spans(&parsed, "yes_branch"), vec![(7, 8)]);
        assert_eq!(regex_rule_spans(&parsed, "no_branch"), vec![(9, 10)]);
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_named_recursion_conditionals() {
        // Since regex release 1.1.111 the group the condition names must exist (PCRE2's error 115): the text was
        // `(?(R&word)a|b)` until then. The spans below are counted on the new text; the test is ignored (see above).
        let input = "(?<word>a)(?(R&word)b|c)";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(regex_rule_spans(&parsed, "conditional"), vec![(10, 24)]);
        assert_eq!(
            regex_rule_spans(&parsed, "recursion_condition"),
            vec![(13, 19)]
        );
        assert_eq!(
            regex_rule_texts(input, &parsed, "recursion_condition"),
            vec!["R&word"]
        );
        assert_eq!(regex_rule_texts(input, &parsed, "name"), vec!["word", "word"]);
        assert_eq!(regex_rule_spans(&parsed, "yes_branch"), vec![(20, 21)]);
        assert_eq!(regex_rule_spans(&parsed, "no_branch"), vec![(22, 23)]);
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_bare_recursion_conditionals() {
        let input = "(?(R)a|b)";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(regex_rule_spans(&parsed, "conditional"), vec![(0, 9)]);
        assert_eq!(
            regex_rule_spans(&parsed, "recursion_condition"),
            vec![(3, 4)]
        );
        assert_eq!(
            regex_rule_texts(input, &parsed, "recursion_condition"),
            vec!["R"]
        );
        assert!(
            regex_rule_spans(&parsed, "name").is_empty(),
            "bare recursion conditionals must not fall back to name"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_numeric_recursion_conditionals() {
        let input = "(a)(?(R1)b|c)";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(regex_rule_spans(&parsed, "conditional"), vec![(3, 13)]);
        assert_eq!(
            regex_rule_spans(&parsed, "recursion_condition"),
            vec![(6, 8)]
        );
        assert_eq!(
            regex_rule_texts(input, &parsed, "recursion_condition"),
            vec!["R1"]
        );
        assert_eq!(regex_rule_texts(input, &parsed, "digits"), vec!["1"]);
        assert!(
            regex_rule_spans(&parsed, "name").is_empty(),
            "numeric recursion conditionals must not fall back to name"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_version_conditionals() {
        for (input, condition_text, operator, version) in [
            ("(?(VERSION>=10.0)cat|dog)", "VERSION>=10.0", ">=", "10.0"),
            ("(?(VERSION=10)cat|dog)", "VERSION=10", "=", "10"),
        ] {
            let parsed = regex_ast_dump_json(input);

            assert_eq!(
                regex_rule_spans(&parsed, "conditional"),
                vec![(0, input.len() as u64)],
                "VERSION conditional must classify as a conditional for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "version_condition"),
                vec![condition_text],
                "VERSION conditional must preserve the full condition body for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "version_operator"),
                vec![operator],
                "VERSION conditional must preserve the comparison operator for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "version_number"),
                vec![version],
                "VERSION conditional must preserve the target version for '{}'",
                input
            );
            assert!(
                regex_rule_spans(&parsed, "name").is_empty(),
                "VERSION conditionals must not fall back to bare name parsing for '{}'",
                input
            );
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_callout_assertion_conditionals() {
        for (input, callout_text, callout_arg_text, condition_text) in [
            ("^(?(?C25)(?=abc)abcd|xyz)", "?C25)", "25", "?C25)(?=abc"),
            (
                "^(?(?C$abc$)(?=abc)abcd|xyz)",
                "?C$abc$)",
                "$abc$",
                "?C$abc$)(?=abc",
            ),
        ] {
            let parsed = regex_ast_dump_json(input);

            assert_eq!(
                regex_rule_spans(&parsed, "conditional"),
                vec![(1, input.len() as u64)],
                "conditional with leading callout must classify for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "condition_callout_assertion"),
                vec![condition_text],
                "condition must retain callout plus following assertion for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "condition_callout"),
                vec![callout_text],
                "condition callout payload must retain its prefixless callout body for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "callout_arg"),
                vec![callout_arg_text],
                "condition callout argument must be visible for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "condition_assertion"),
                vec!["?=abc"],
                "condition callout must be followed by a real assertion for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "yes_branch"),
                vec!["abcd"],
                "conditional yes branch must be preserved for '{}'",
                input
            );
            assert_eq!(
                regex_rule_texts(input, &parsed, "no_branch"),
                vec!["xyz"],
                "conditional no branch must be preserved for '{}'",
                input
            );
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_binds_quantifier_to_final_literal_atom() {
        let parsed = regex_ast_dump_json("ab+");

        assert_eq!(regex_rule_spans(&parsed, "piece"), vec![(0, 1), (1, 3)]);
        assert_eq!(regex_rule_spans(&parsed, "literal"), vec![(0, 1), (1, 2)]);
        assert!(
            !regex_rule_spans(&parsed, "literal").contains(&(0, 2)),
            "multi-character literal runs must not absorb the quantified suffix"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_unicode_emoji_literal() {
        let input = "🎉";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(
            regex_rule_spans(&parsed, "literal"),
            vec![(0, input.len() as u64)]
        );
        assert_eq!(regex_rule_texts(input, &parsed, "literal"), vec!["🎉"]);
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_mixed_ascii_unicode_literal_run() {
        let input = "café";
        let parsed = regex_ast_dump_json(input);

        assert_eq!(
            regex_rule_spans(&parsed, "literal"),
            vec![(0, 1), (1, 2), (2, 3), (3, 5)]
        );
        assert_eq!(
            regex_rule_texts(input, &parsed, "literal"),
            vec!["c", "a", "f", "é"]
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn regex_parser_integration_contract_accepts_50_nested_capturing_groups() {
        let input = format!("{}a{}", "(".repeat(50), ")".repeat(50));
        let parsed = regex_ast_dump_json(&input);

        assert_eq!(
            regex_rule_spans(&parsed, "capturing_group").len(),
            50,
            "expected 50 nested capturing_group nodes"
        );
        assert_eq!(regex_rule_texts(&input, &parsed, "literal"), vec!["a"]);
        assert_eq!(
            regex_rule_spans(&parsed, "capturing_group")[0],
            (0, input.len() as u64),
            "outermost capturing group should span the full input"
        );
    }

    #[cfg(all(feature = "generated_parsers", has_generated_vhdl_parser))]
    #[test]
    fn parser_embedding_ast_dump_uses_vhdl_generated_backend_when_available() {
        let outcome =
            crate::families::vhdl::embed::parse_vhdl_1076_2019_ast_dump("entity e is end entity;", &AstDumpOptions::default());
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());
        assert_ne!(maybe_code, Some("E_BACKEND_UNAVAILABLE"));
        if outcome.status == ParseStatus::Success {
            let ast_dump = outcome.ast_dump.expect("ast dump payload");
            let parsed: serde_json::Value =
                serde_json::from_str(&ast_dump.dump_json).expect("dump json");
            assert!(parsed.is_object());
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn parser_embedding_ast_dump_uses_regex_generated_backend_when_available() {
        let outcome = crate::families::regex::embed::parse_regex_default_ast_dump("a|b", &AstDumpOptions::default());
        let maybe_code = outcome.diagnostic.as_ref().map(|diag| diag.code.as_str());
        assert_ne!(maybe_code, Some("E_BACKEND_UNAVAILABLE"));
        if outcome.status == ParseStatus::Success {
            let ast_dump = outcome.ast_dump.expect("ast dump payload");
            let parsed: serde_json::Value =
                serde_json::from_str(&ast_dump.dump_json).expect("dump json");
            assert!(parsed.is_object());
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.179` (ledger `REGEX-0189`): the AST-dump entry refuses with the verdict entry's words and
    /// place. Through regex `1.1.121` its message stopped at "position 0" and its location was byte 0.
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn the_dump_entry_refuses_as_the_verdict_entry_does() {
        let pattern = format!("{}a{}", "(".repeat(251), ")".repeat(251));
        let verdict = crate::families::regex::embed::parse_regex_default(&pattern);
        let dump = crate::families::regex::embed::parse_regex_default_ast_dump(&pattern, &AstDumpOptions::default());
        let (verdict, dump) = (verdict.diagnostic.expect("refused"), dump.diagnostic.expect("refused"));
        assert!(dump.message.contains("the limit of 250 open `regex_group` was met at position 251"), "{}", dump.message);
        assert_eq!(dump.message, verdict.message);
        assert_eq!(dump.location.as_ref().map(|at| at.byte_offset), Some(251));
        assert_eq!(dump.location, verdict.location);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.152`: a tree is as deep as its input, and encoding and freeing one recurse to that depth,
    /// so the dump is made where the parse ran and only its text crosses to the host's thread. RED on `4a8d68c2a`: each of
    /// the three texts ended the process on a thread of 2 MiB (SIGABRT, read 2026-12-16 in child processes).
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser, has_generated_systemverilog_preprocessor_parser, has_generated_vhdl_parser))]
    #[test]
    fn a_deep_ast_dump_does_not_end_the_host_process() {
        let deep = |levels: usize| format!("{}1{}", "(".repeat(levels), ")".repeat(levels));
        let texts = [
            ("systemverilog", "sv_2017", format!("module m; assign x = {}; endmodule\n", deep(400))),
            ("vhdl", "vhdl_1076_2019", format!("entity e is end e;\narchitecture a of e is constant c : integer := {}; begin end a;\n", deep(1600))),
            ("systemverilog_preprocessor", "sv_2017", format!("{}x\n{}", "`ifdef A\n".repeat(1600), "`endif\n".repeat(1600))),
        ];
        for (grammar, profile, text) in texts {
            let host = std::thread::Builder::new().stack_size(2 * 1024 * 1024);
            let outcome = host
                .spawn(move || parse_grammar_profile_ast_dump_named(grammar, profile, &text, &AstDumpOptions::default()))
                .expect("a host thread")
                .join()
                .expect("the call returns");
            assert_eq!(outcome.status, ParseStatus::Success, "{grammar}: {:?}", outcome.diagnostic);
            assert!(outcome.ast_dump.is_some_and(|dump| dump.full_bytes > 1000 && !dump.truncated), "{grammar}: the dump is whole");
        }
    }

    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0085_deep_nesting_clean_error_not_abort() {
        // PGEN-RGX-0085: a deeply nested regex must yield a clean, located
        // ParseDiagnostic — it must NEVER overflow the stack and SIGABRT the
        // host. Expectations are derived from the SPEC (PCRE2
        // PCRE2_CONFIG_PARENSLIMIT / Rust `regex` `nest_limit` default =
        // 250: nesting <= 250 parses, > 250 is a clean compile error), NOT
        // from the fix. The whole matrix runs on a 2 MiB-stack thread so a
        // guardless/regressed build deterministically ABORTS the test
        // process (cannot falsely pass on a large main stack).
        std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(|| {
                // Faithful report shape: a group AND a quantifier per level
                // (`compile_patterns_of_increasing_complexity`).
                let faithful = |d: usize| {
                    let mut p = String::from("a");
                    for _ in 0..d {
                        p = format!("({p})*");
                    }
                    p
                };
                // Plain nested-group shape (host_call_site.md repro).
                let plain = |n: usize| format!("{}a{}", "(".repeat(n), ")".repeat(n));

                assert_eq!(
                    crate::families::regex::MAX_NESTING_DEPTH, 250,
                    "ceiling must be the PCRE2 / Rust-`regex` ecosystem default"
                );

                // Manifestation B (parse path) — the exact entry RGX's
                // adapter calls. Over-ceiling => clean Failure with a located
                // diagnostic. Since regex release 1.1.121 the grammar counts the
                // open groups (ledger REGEX-0170): nothing scans the text before.
                for pat in [
                    plain(200_000),
                    plain(2_000),
                    faithful(2_000),
                    faithful(251),
                    plain(251),
                ] {
                    let o = parse_grammar_profile_named("regex", "regex_default", &pat);
                    assert_eq!(
                        o.status,
                        ParseStatus::Failure,
                        "deep nesting must be a clean parse FAILURE (not abort, not success)"
                    );
                    let d = o
                        .diagnostic
                        .expect("over-ceiling input must carry a ParseDiagnostic");
                    assert_eq!(d.code, "E_PARSE_FAILURE");
                    // PCRE2 gives the same offset for its error 119: right behind the group's opening.
                    let opened = pat.match_indices('(').nth(250).expect("251 openings").0 + 1;
                    assert!(
                        d.location.as_ref().is_some_and(|at| at.byte_offset.abs_diff(opened) <= 3),
                        "diagnostic must locate the 251st group, at {opened}: {d:?}"
                    );
                    assert!(d.message.contains("the limit of 250 open"), "the limit is named: {d:?}");
                }

                // Within-ceiling still parses (depth 250 == limit is allowed
                // per PCRE2 semantics; the exact RGX cargo-test depths
                // 1..=30; depth 64; the boundary 250) — was SIGABRT pre-fix.
                for d in [1usize, 2, 4, 5, 16, 30, 64, 250] {
                    let o =
                        parse_grammar_profile_named("regex", "regex_default", &faithful(d));
                    assert_eq!(
                        o.status,
                        ParseStatus::Success,
                        "within-ceiling depth {d} must parse cleanly (pre-fix: SIGABRT)"
                    );
                }
                assert_eq!(
                    parse_grammar_profile_named("regex", "regex_default", &plain(64))
                        .status,
                    ParseStatus::Success
                );

                // Manifestation A (AST-dump serialize path) — the deep
                // serde_json serialization must not overflow either.
                let over = crate::families::regex::embed::parse_regex_default_ast_dump(
                    &faithful(2_000),
                    &AstDumpOptions {
                        pretty: false,
                        max_ast_bytes: None,
                    },
                );
                assert_eq!(
                    over.status,
                    ParseStatus::Failure,
                    "deep AST-dump must be a clean failure, not a serialize-overflow abort"
                );
                let ok = crate::families::regex::embed::parse_regex_default_ast_dump(
                    &faithful(64),
                    &AstDumpOptions {
                        pretty: false,
                        max_ast_bytes: None,
                    },
                );
                assert_eq!(ok.status, ParseStatus::Success);
                assert!(ok.ast_dump.is_some());
            })
            .expect("spawn 2 MiB PGEN-RGX-0085 verification thread")
            .join()
            .expect("PGEN-RGX-0085 verification must NOT abort the host process");
    }

    /// PGEN-RGX-0087: the `[89]`-leading multi-digit escape sub-family
    /// (`\8N`/`\9N`, N≥10, not a valid full backreference) must be a
    /// clean PCRE2-faithful parse REJECT, not a degrade-resplit. This
    /// is a family-linked residual the PGEN-RGX-0084 fix did not cover.
    ///
    /// Pre-fix: the GATED multi-digit `numeric_backreference` failed
    /// its `fact_count_at_least` predicate (e.g. `\81` with 8 groups)
    /// and the PEG backtracked to the UNGATED
    /// `numeric_backreference_single`, matching the lone `8` as a valid
    /// single backref + leaving `1` literal — PGEN ACCEPTed a pattern
    /// PCRE2 rejects. Fix: two negative-lookahead guards (proven
    /// RGX-0079 idiom) — `numeric_backreference_single` only matches a
    /// COMPLETE one-digit run, and `simple_escape` never matches
    /// `\<digit>` (PCRE2: a `\`+digit is always backref/octal/error,
    /// never a shorthand). `[1-7]`-led runs still degrade to
    /// `octal_escape` (RGX-0084 byte-identical); `[89]`-led runs can't
    /// octal (`[89]∉[0-7]`) ⇒ hard reject.
    ///
    /// **Expecteds are derived from the authoritative PCRE2 oracle**
    /// (`pcre2test` 10.47, the version family RGX vendors), NOT from
    /// the fix and NOT from the RGX report's stale literal — the
    /// report's `\89`@0grp→"literal 89" claim is itself wrong vs PCRE2
    /// 10.47 (which errors 115). (feedback_corpus_expected_from_spec
    /// _not_fix.) This is the report's verification step 2 surface
    /// (`parse_grammar_profile_named`).
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0087_eighty_nine_leading_multidigit_rejected() {
        // N nested capturing groups around an `x`.
        let g = |n: usize| format!("{}x{}", "(".repeat(n), ")".repeat(n));

        // `[89]`-leading multi-digit run, not a valid full backref:
        // PCRE2 10.47 → compile error 115 (reference to non-existent
        // subpattern). PGEN must hard-REJECT at parse (no degrade).
        let must_reject: &[String] = &[
            format!("{}\\81", g(8)), // testinput2:4671 — THE primary bug
            format!("{}\\82", g(8)),
            format!("{}\\91", g(8)), // \9 = missing group 9 (already)
            "\\89".to_string(),      // 0 groups (RGX unit-test case;
            // PCRE2 10.47 = REJECT, NOT "literal 89")
            "\\80".to_string(),      // 0 groups
            "(x)\\81".to_string(),   // 1 group
            "\\8".to_string(),       // 0 groups: one digit, refused since release 1.1.118
        ];
        for input in must_reject {
            let outcome =
                parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                outcome.status,
                ParseStatus::Failure,
                "input {:?} expected REJECT (PCRE2 10.47 oracle: \
                 [89]-leading multi-digit non-backref = compile error) \
                 — PGEN-RGX-0087 regressed?\noutcome: {:#?}",
                input,
                outcome
            );
        }

        // Regression guards — must stay byte-identical / accepted
        // (RGX-0084 octal path + `[1-7]`-led octal degrade).
        // PCRE2 10.47: all ACCEPT.
        //   \10@9g  -> octal 0o10 (RGX-0084, byte-identical)
        //   \199@0g -> octal 0o1 + literal "99" (PCRE2-faithful;
        //              the RGX unit test's spec-correct 2nd assertion)
        //   \8@8g   -> backref grp8 ; (x)\1@1g -> backref grp1
        //   \12@15g -> valid multi-digit backref
        //   \012/\07 -> octal (\0-led, untouched)
        //   \8@0g   -> was accepted here up to release 1.1.117 as a
        //              Non-Goal (the missing group was the consumer's
        //              check); refused since 1.1.118, as PCRE2 does.
        let must_accept: &[String] = &[
            format!("{}\\10", g(9)),
            "\\199".to_string(),
            format!("{}\\8", g(8)),
            "(x)\\1".to_string(),
            format!("{}\\12", g(15)),
            "\\012".to_string(),
            "\\07".to_string(),
        ];
        for input in must_accept {
            let outcome =
                parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                outcome.status,
                ParseStatus::Success,
                "input {:?} expected PARSE-SUCCESS (RGX-0084 / \
                 [1-7]-led octal degrade must stay \
                 byte-identical) — PGEN-RGX-0087 fix over-rejected?\n\
                 outcome: {:#?}",
                input,
                outcome
            );
        }
    }

    /// PGEN-RGX-0087-FIX2: the rel-1.1.78 `[89]`-leading multi-digit
    /// hard-reject (`PGEN-RGX-0087-0001`) was OVER-BROAD — its
    /// `simple_escape` digit-guard also fired inside `[...]` character
    /// classes (reached via `class_escape = escape`), where there are
    /// no back-references so `\8`/`\9`/`\<digit>` are octal/literal and
    /// PCRE2 (oracle: `pcre2test` 10.47) ACCEPTs them. Scoped fix:
    /// `class_escape` gets its own `class_escape_unit` with an
    /// UNGUARDED `class_simple_escape` (the pre-RGX-0087 form),
    /// mirroring the `class_range_escape_unit` precedent. Expecteds
    /// from the PCRE2 10.47 oracle (feedback_corpus_expected_from_spec
    /// _not_fix / feedback_report_expected_verify_against_oracle).
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0087_fix2_class_context_digit_escapes_accepted() {
        // Inside `[...]`: `\8`/`\9` (single, multi-digit, mixed,
        // range) are octal/literal — PCRE2 10.47 ACCEPTs. rel-1.1.78
        // wrongly E_PARSE_FAILUREd the non-range forms.
        let class_accept = [
            r"[\8]", r"[\9]", r"^[A\8B\9C]+$", r"[\8-\9]", r"[\88]",
            r"[\89]", r"[\377]", r"[\8\9]", r"[0-9\8]",
        ];
        for input in class_accept {
            let o = parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                o.status,
                ParseStatus::Success,
                "class-context {:?} must ACCEPT (no backrefs in `[...]`; \
                 PCRE2 10.47 accepts) — PGEN-RGX-0087-FIX2 regressed / \
                 rel-1.1.78 over-broad guard not scoped?\n{:#?}",
                input, o
            );
        }
        // REGRESSION GUARD — the correct part of PGEN-RGX-0087-0001
        // (non-class `[89]`-leading multi-digit hard-reject) MUST stay.
        let g = |n: usize| format!("{}x{}", "(".repeat(n), ")".repeat(n));
        let nonclass_reject: &[String] = &[
            format!("{}\\81", g(8)),
            format!("{}\\82", g(8)),
            format!("{}\\91", g(8)),
            "\\89".to_string(),
            "\\80".to_string(),
            "(x)\\81".to_string(),
        ];
        for input in nonclass_reject {
            let o = parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                o.status,
                ParseStatus::Failure,
                "non-class {:?} must still REJECT (PGEN-RGX-0087 core \
                 fix must survive the FIX2 scoping)\n{:#?}",
                input, o
            );
        }
    }

    /// PGEN-RGX-0088: `PGEN-RGX-0087-FIX2.3`'s grammar-level
    /// octal-`>0o377` hard-reject was REVERTED. It was PCRE2-faithful
    /// only for 8-bit non-UTF (error 151); under UTF / 16-/32-bit a
    /// bare octal escape is valid up to the Unicode codepoint max —
    /// `pcre2test` 10.47 ACCEPTs `\777`(U+01FF)/`\400`/`\6666666666`/
    /// `[\666]`/`[\777]` under `,utf`. PGEN parses **mode-agnostically**
    /// (no `utf`/8-bit/width at parse time), so it must emit the octal
    /// atom for ANY `\ddd` run; the 8-bit `>0o377` rejection is the
    /// mode-aware consumer's range check by width (report-prescribed;
    /// `feedback_ast_pipeline_parser_agnostic`). Expecteds from the
    /// PCRE2 10.47 oracle (both 8-bit and `,utf`).
    #[cfg(all(feature = "generated_parsers", has_generated_regex_parser))]
    #[test]
    fn regex_parser_pgen_rgx_0088_octal_overflow_mode_agnostic_accept() {
        // Octal `>0o377` is REJECT in 8-bit (err 151) but ACCEPT under
        // UTF; a mode-agnostic parser MUST emit the octal atom (accept
        // at parse) for all of these — range is the consumer's call.
        // (rel-1.1.80 wrongly hard-rejected them at parse time.)
        let must_accept = [
            // octal > 0o377 — mode-agnostic emit (was REJECT @1.1.80)
            r"\400", r"\666", r"\777", r"\7777",
            r"[\666]", r"[\400]", r"[\777]", r"(?i:A{1,}\6666666666)",
            // in-range octal + RGX-0084/0087 + FIX2.1 — byte-identical
            r"\377", r"\3777", r"\10", r"\012", r"\07", r"\0",
            r"\00", r"\000", r"\77", r"\199", r"[\377]", r"[\012]",
            r"[\0]", r"[\8]", r"[\9]", r"[\88]",
        ];
        for input in must_accept {
            let o = parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                o.status,
                ParseStatus::Success,
                "{:?} must ACCEPT — PGEN parses mode-agnostically so \
                 octal `>0o377` is emitted as an octal atom (range is \
                 the mode-aware consumer's call); in-range / RGX-0084 / \
                 RGX-0087 / FIX2.1 stay byte-identical. PGEN-RGX-0088 \
                 regressed (FIX2.3 mode-blind reject not reverted)?\n{:#?}",
                input, o
            );
        }
        // REGRESSION GUARD — the non-class `[89]`-leading backref
        // hard-reject (PGEN-RGX-0087, FIX2.3-INDEPENDENT) must survive.
        for input in [
            "((((((((x))))))))\\81",
            "((((((((x))))))))\\82",
            "\\89",
        ] {
            let o = parse_grammar_profile_named("regex", "regex_default", input);
            assert_eq!(
                o.status,
                ParseStatus::Failure,
                "non-class [89]-leading {:?} must still REJECT \
                 (PGEN-RGX-0087 backref reject is FIX2.3-independent; \
                 the RGX-0088 revert must not touch it)\n{:#?}",
                input, o
            );
        }
    }

    /// Shared version-tuple ordering for the RGX-0086/RGX-0091 drift gates.
    fn version_tuple(s: &str) -> (u32, u32, u32) {
        let mut it = s.split('.').map(|x| x.trim().parse::<u32>().unwrap_or(0));
        (
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
        )
    }

    /// PGEN-RGX-0091: parse the Contract Identity block of the regex
    /// integration contract document — the AUTHORITATIVE declaration of the
    /// (release, contract) versions downstream reads first. Spec-derived
    /// oracle shared by the two drift gates below; no hardcoded literals.
    /// Returns `(release_version, contract_version)`.
    fn regex_contract_identity_versions() -> (String, String) {
        let doc = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md"
        ));
        fn backticked_after<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Option<String> {
            let value_line = lines.next()?;
            let start = value_line.find('`')? + 1;
            let end = start + value_line[start..].find('`')?;
            Some(value_line[start..end].trim().to_string())
        }
        let mut release: Option<String> = None;
        let mut contract: Option<String> = None;
        let mut lines = doc.lines();
        while let Some(line) = lines.next() {
            match line.trim() {
                "- Contract version:" => contract = backticked_after(&mut lines),
                "- Parser release version:" => release = backticked_after(&mut lines),
                _ => {}
            }
            if release.is_some() && contract.is_some() {
                break;
            }
        }
        (
            release.expect(
                "PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md must declare `- Parser release \
                 version:` followed by a backticked version in its Contract Identity block",
            ),
            contract.expect(
                "PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md must declare `- Contract version:` \
                 followed by a backticked version in its Contract Identity block",
            ),
        )
    }

    /// `dump_json` is the parser's node for the entry rule, for every family: `{content: {<variant>: …}, rule_name, span}`.
    /// A consumer finds the tree inside `content` (at `content.Json` when the entry rule carries a return annotation),
    /// never at the top level, where five parser books said it was (`SV-CORPUS-GRAD.13c.2v.38`,
    /// `DOCTRINE-GAP-OWNERSHIP.24`). A family the build registers and this table does not sample fails the test.
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn dump_json_is_the_entry_rules_node_for_every_registered_family() {
        let samples = [
            ("json", "{}"),
            ("regex", "a"),
            ("rtl_const_expr", "a + b"),
            ("rtl_frontend", "module m;\nassign y = a + b;\nendmodule\n"),
            ("systemverilog", "module m; endmodule\n"),
            ("systemverilog_preprocessor", "`define FOO 1\n"),
            ("vhdl", "entity e is end;\narchitecture a of e is begin x <= b + c * d; end;\n"),
        ];
        let registered: Vec<&str> = GrammarFamily::registered().iter().map(|family| family.as_str()).collect();
        let unsampled: Vec<&&str> = registered
            .iter()
            .filter(|family| **family != "scratch" && !samples.iter().any(|(sampled, _)| sampled == *family))
            .collect();
        assert!(unsampled.is_empty(), "a registered family has no sample in this test: {unsampled:?}");
        let mut read = Vec::new();
        for (family, sample) in samples {
            if !registered.contains(&family) {
                continue;
            }
            let outcome = parse_grammar_profile_ast_dump_named(family, "", sample, &AstDumpOptions::default());
            assert_eq!(outcome.status, ParseStatus::Success, "{family}: {:?}", outcome.diagnostic);
            let dump = outcome.ast_dump.expect("Success carries an AST dump");
            let node: serde_json::Value = serde_json::from_str(&dump.dump_json).expect("dump_json is valid JSON");
            let mut keys: Vec<&str> = node.as_object().expect("the node is an object").keys().map(String::as_str).collect();
            keys.sort_unstable();
            assert_eq!(keys, ["content", "rule_name", "span"], "{family}: the node's three keys");
            assert_eq!(node["content"].as_object().map(|content| content.len()), Some(1), "{family}: content is one variant");
            read.push(family);
        }
        assert!(!read.is_empty(), "no sampled family is registered in this build");
        println!("DUMP-ENVELOPE: families={} {}", read.len(), read.join(" "));
    }

    #[test]
    fn regex_parser_pgen_rgx_0091_embedding_version_consts_match_contract_identity() {
        // PGEN-RGX-0091 drift gate: the embedding-API regex version constants
        // (the canonical downstream handoff `parser_embedding_api_contract()`
        // reports and the reporting protocol says to copy verbatim) MUST equal
        // the contract document's Contract Identity block at the same commit.
        // This binds the constants to EVERY bump class (bug-fix, feature,
        // maintenance) — the RGX-0086 ledger-max oracle was blind to
        // feature/maintenance bumps that carry no bug-ledger row (the two
        // 2026-07-20/21 bumps PGEN-RGX-0091 reported).
        let (identity_release, identity_contract) = regex_contract_identity_versions();
        assert_eq!(
            crate::families::regex::PARSER_RELEASE_VERSION, identity_release,
            "PGEN-RGX-0091 drift gate: crate::families::regex::PARSER_RELEASE_VERSION (`{}`) must equal the \
             contract document's Contract Identity `Parser release version` (`{}`). Bump the \
             const in lockstep with every identity-block change.",
            crate::families::regex::PARSER_RELEASE_VERSION, identity_release
        );
        assert_eq!(
            crate::families::regex::INTEGRATION_CONTRACT_VERSION, identity_contract,
            "PGEN-RGX-0091 drift gate: crate::families::regex::INTEGRATION_CONTRACT_VERSION (`{}`) must \
             equal the contract document's Contract Identity `Contract version` (`{}`).",
            crate::families::regex::INTEGRATION_CONTRACT_VERSION, identity_contract
        );
    }

    #[test]
    fn regex_parser_pgen_rgx_0086_ledger_fixed_in_never_ahead_of_contract_identity() {
        // PGEN-RGX-0086 drift gate, RE-SPECIFIED by PGEN-RGX-0091: the original
        // assertion (constants == max ledger "Fixed in") was a mis-specified
        // oracle — feature/maintenance bumps legitimately advance the contract
        // identity WITHOUT a bug-ledger row, so equality goes stale-green (the
        // exact PGEN-RGX-0091 incident). The relation that IS ledger-invariant:
        // the ledger's max regex "Fixed in" release/contract may never run
        // AHEAD of the contract identity (a bug row's fix release must already
        // be declared). Constants ↔ identity equality is owned by the RGX-0091
        // gate above.
        let ledger = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md"
        ));
        fn leading_version(s: &str) -> String {
            s.chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect()
        }
        const REL: &str = "regex parser release ";
        const CON: &str = "regex integration contract ";
        let mut best: Option<((u32, u32, u32), String, String)> = None;
        // Restrict to ledger TABLE ROWS (lines beginning with `|`) so
        // prose paragraphs cannot inject a phantom version.
        for line in ledger.lines().filter(|l| l.trim_start().starts_with('|')) {
            for (idx, _) in line.match_indices(REL) {
                let rest = &line[idx + REL.len()..];
                let rel = leading_version(rest);
                if rel.is_empty() {
                    continue;
                }
                let Some(mpos) = rest.find(CON) else {
                    continue;
                };
                let con = leading_version(&rest[mpos + CON.len()..]);
                if con.is_empty() {
                    continue;
                }
                let v = version_tuple(&rel);
                if best.as_ref().map_or(true, |(bv, _, _)| v > *bv) {
                    best = Some((v, rel, con));
                }
            }
        }
        let (_, latest_rel, latest_con) = best.expect(
            "ledger must contain at least one `regex parser release X; regex integration contract Y` Fixed-in cell",
        );
        let (identity_release, identity_contract) = regex_contract_identity_versions();
        assert!(
            version_tuple(&latest_rel) <= version_tuple(&identity_release),
            "PGEN-RGX-0086 drift gate (re-specified by PGEN-RGX-0091): the ledger's latest \
             regex 'Fixed in' release (`{}`) must not run AHEAD of the contract identity's \
             Parser release version (`{}`). A new ledger row must bump the contract identity \
             (and the constants, per the RGX-0091 gate) in the same commit.",
            latest_rel, identity_release
        );
        assert!(
            version_tuple(&latest_con) <= version_tuple(&identity_contract),
            "PGEN-RGX-0086 drift gate (re-specified by PGEN-RGX-0091): the ledger's latest \
             regex 'Fixed in' contract (`{}`) must not run AHEAD of the contract identity's \
             Contract version (`{}`).",
            latest_con, identity_contract
        );
    }

    #[cfg(not(feature = "generated_parsers"))]
    #[test]
    fn generated_backend_reports_feature_requirement_without_generated_feature() {
        let outcome = parse_annotation(AnnotationFamily::Return, ParserBackend::Generated, "$1");
        assert_eq!(outcome.status, ParseStatus::Failure);
        let diagnostic = outcome
            .diagnostic
            .as_ref()
            .expect("expected backend-availability diagnostic");
        assert_eq!(diagnostic.code, "E_BACKEND_UNAVAILABLE");
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_return_smoke_parse_succeeds() {
        let outcome = parse_annotation(AnnotationFamily::Return, ParserBackend::Generated, "$1");
        assert_eq!(outcome.status, ParseStatus::Success);
        assert!(outcome.diagnostic.is_none());
    }

    /// `ANNOTATION-CONTRACT.15`: both backends give one verdict on a template's numbers. A literal or an index
    /// that fits is accepted, one that does not is refused, a text the grammar does not read as a number is
    /// not one (`inf` is an identifier, `1e3` is refused).
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn both_return_backends_give_one_verdict_on_a_number() {
        let accepted = [
            "{n: 9223372036854775807}",
            "{n: -9223372036854775808}",
            "{n: 9007199254740993}",
            "{n: 1.5}",
            "{n: 1.0e3}",
            "{n: inf}",
            "$2",
            "$1::2*",
        ];
        let refused = [
            "{n: 9223372036854775808}",
            "{n: -9223372036854775809}",
            "{n: 1.0e400}",
            "{n: 1e3}",
            "$99999999999999999999",
            "$1::99999999999999999999*",
        ];
        for backend in [ParserBackend::Bootstrap, ParserBackend::Generated] {
            for text in accepted {
                let outcome = parse_annotation(AnnotationFamily::Return, backend, text);
                assert_eq!(
                    outcome.status,
                    ParseStatus::Success,
                    "{:?} refused `{}`: {:?}",
                    backend,
                    text,
                    outcome.diagnostic
                );
            }
            for text in refused {
                let outcome = parse_annotation(AnnotationFamily::Return, backend, text);
                assert_eq!(outcome.status, ParseStatus::Failure, "{:?} accepted `{}`", backend, text);
                assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_PARSE_FAILURE"));
            }
        }
    }

    /// `ANNOTATION-CONTRACT.16` (API `2.4.3`): both backends give one verdict on the template language. The bootstrap
    /// backend refuses what `grammars/return_annotation.ebnf` refuses and accepts what it accepts; until `2.4.2` it
    /// took the first list and refused the second.
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn both_return_backends_give_one_verdict_on_the_template_language() {
        let accepted = [
            "$1 . a",
            "$ 1",
            "$1 :: 2 *",
            "$1 [ 0 ]",
            "$ text",
            "$1::2***",
            "$1 /* a comment */",
            "[\"a\\\", $1]",
            "{'a b': 'c,d'}",
        ];
        let refused = [
            "{a-b: 1}",
            "{1: 2}",
            "{a b: 1}",
            "$2::first.x",
            "$1**.a",
            "$1.a::2",
            "($1)::2",
            "\"a\\\"b\"",
            "[1*]",
            "[{a: 1}*]",
            "$1::01",
        ];
        for backend in [ParserBackend::Bootstrap, ParserBackend::Generated] {
            for text in accepted {
                let outcome = parse_annotation(AnnotationFamily::Return, backend, text);
                assert_eq!(
                    outcome.status,
                    ParseStatus::Success,
                    "{:?} refused `{}`: {:?}",
                    backend,
                    text,
                    outcome.diagnostic
                );
            }
            for text in refused {
                let outcome = parse_annotation(AnnotationFamily::Return, backend, text);
                assert_eq!(outcome.status, ParseStatus::Failure, "{:?} accepted `{}`", backend, text);
                assert_eq!(outcome.diagnostic.as_ref().map(|d| d.code.as_str()), Some("E_PARSE_FAILURE"));
            }
        }
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_semantic_smoke_parse_succeeds() {
        let outcome = parse_annotation(
            AnnotationFamily::Semantic,
            ParserBackend::Generated,
            "@deprecated: true",
        );
        assert_eq!(outcome.status, ParseStatus::Success);
        assert!(outcome.diagnostic.is_none());
    }

    /// SV-CORPUS-GRAD.13c.2v.16: a typed outcome reads its `profile` back WITHIN its own `grammar`.
    /// Since `systemverilog_preprocessor` 1.0.9 two families declare the SystemVerilog editions'
    /// spellings (the preprocessor reads the same editions), so a family-less read of `"sv_2023"` is
    /// ambiguous — and an outcome that carries its family must not depend on that read.
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn a_typed_outcome_round_trips_its_profile_within_its_grammar() {
        for family_name in ["systemverilog", "systemverilog_preprocessor"] {
            let family = GrammarFamily::from_str(family_name).expect("registered family");
            let profile = family.profile("ieee1800-2023").expect("the family declares the alias");
            let outcome = GrammarParseOutcome {
                api_version: EMBEDDING_API_VERSION.to_string(),
                grammar: family,
                profile,
                status: ParseStatus::Success,
                diagnostic: None,
            };
            let wire = serde_json::to_string(&outcome).expect("serialize");
            let back: GrammarParseOutcome = serde_json::from_str(&wire)
                .unwrap_or_else(|err| panic!("{family_name}: the outcome must read back: {err} ({wire})"));
            assert_eq!(back, outcome, "{family_name}: the round trip keeps family and profile");
            let dump = GrammarAstDumpOutcome {
                api_version: EMBEDDING_API_VERSION.to_string(),
                grammar: family,
                profile,
                status: ParseStatus::Success,
                diagnostic: None,
                ast_dump: None,
            };
            let wire = serde_json::to_string(&dump).expect("serialize");
            let back: GrammarAstDumpOutcome = serde_json::from_str(&wire)
                .unwrap_or_else(|err| panic!("{family_name}: the dump outcome must read back: {err} ({wire})"));
            assert_eq!(back, dump);
        }
    }

    /// `PROFILE-ALIAS.2` (D6 drift gate): the `GrammarProfile::FromStr` alias
    /// spellings are a hand-copy of the grammar-declared `@profile_alias` map
    /// (the typed embedding enum must parse without the generated artifact, so
    /// it cannot source the const directly). Per the duplicated-metadata
    /// doctrine, this gate PARSES the authoritative source — the generated
    /// parser's `GRAMMAR_PROFILE_ALIASES` const — and asserts the embedding
    /// copy resolves every declared spelling to the declared canonical
    /// profile. An artifact alias the embedding enum rejects (or maps to a
    /// different canonical name) fails here. (Embedding-only spellings are
    /// additive typed-API convenience, deliberately not gated.)
    #[cfg(all(feature = "generated_parsers", has_generated_systemverilog_parser))]
    #[test]
    fn grammar_profile_from_str_matches_the_artifact_declared_alias_map() {
        use crate::generated_parsers::systemverilog::SystemverilogParser;
        assert!(
            !SystemverilogParser::GRAMMAR_PROFILE_ALIASES.is_empty(),
            "systemverilog.ebnf should declare @profile_alias spellings"
        );
        // 2.2.0: resolved within the family — `systemverilog_preprocessor` declares the same
        // spellings, so a family-less read of them is ambiguous by design.
        let family = GrammarFamily::from_str("systemverilog").expect("family");
        for (alias, canonical) in SystemverilogParser::GRAMMAR_PROFILE_ALIASES {
            let parsed: GrammarProfile = family.profile(alias).unwrap_or_else(|err| {
                panic!(
                    "embedding GrammarProfile must accept the grammar-declared alias '{alias}': {err:?}"
                )
            });
            assert_eq!(
                parsed.as_str(),
                *canonical,
                "embedding GrammarProfile maps alias '{alias}' to '{}' but the grammar declares '{canonical}'",
                parsed.as_str()
            );
        }
    }
}
