# Public API Surface

The stable downstream contract is the `pgen::embedding_api` host surface, **not** internal generated-parser types. This chapter enumerates the entry points downstream sv_preprocessor consumers should call.

All entry points return `Outcome` types (`NamedGrammarParseOutcome`, `NamedGrammarAstDumpOutcome`, etc.) that carry an `api_version`, `grammar`, `profile`, `status`, and `diagnostic`/`ast_dump` payload. The `Outcome` types are stable and source-compatible across patch / minor releases.

## Entry points for the sv_preprocessor family

The sv_preprocessor family does not yet expose per-grammar convenience entry points (e.g. there is no `parse_systemverilog_preprocessor` function). The stable host surface during this release is the generic-by-grammar entry points.

### Generic entry points

```rust
pub fn parse_grammar_profile(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
) -> GrammarParseOutcome;

pub fn parse_grammar_profile_result(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
) -> Result<(), ParseDiagnostic>;

pub fn parse_grammar_profile_ast_dump(
    grammar: GrammarFamily,
    profile: GrammarProfile,
    input: &str,
    options: &AstDumpOptions,
) -> GrammarAstDumpOutcome;
```

Resolve the family with `GrammarFamily::from_str("systemverilog_preprocessor")` and a profile within it with `family.profile("sv_2017")`, or `family.default_profile()`. (Until `1.0.16` this page named `GrammarFamily::SystemverilogPreprocessor` and `GrammarProfile::Default`; the API has neither. The rest of this page is not yet read against the API: `SV-CORPUS-GRAD.13c.2v.37`.)

### String-name overloads

For embedders that select grammar / profile by string name (e.g. plugin systems, cross-language bindings):

```rust
pub fn parse_grammar_profile_named(
    grammar: &str,        // "systemverilog_preprocessor"
    profile: &str,        // "sv_2017" (the default), "sv_2023", "sv_2023_tolerant", "verilog_2005", or an alias
    input: &str,
) -> NamedGrammarParseOutcome;

pub fn parse_grammar_profile_named_with_limits(
    grammar: &str,
    profile: &str,
    input: &str,
    limits: &ParseLimits,
) -> NamedGrammarParseOutcome;
```

## AstDumpOptions

```rust
pub struct AstDumpOptions {
    pub pretty: bool,                 // pretty-print the JSON
    pub max_ast_bytes: Option<usize>, // truncation cap (bytes); None = no cap
}
```

## ParseLimits

```rust
pub struct ParseLimits {
    pub max_input_bytes: Option<usize>,  // input-size cap; None = no cap
    // (other fields may be added in minor releases)
}

impl Default for ParseLimits {
    fn default() -> Self;
}
```

## Outcome types

```rust
pub struct GrammarParseOutcome {
    pub api_version: String,
    pub grammar: GrammarFamily,
    pub profile: GrammarProfile,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
}

pub struct GrammarAstDumpOutcome {
    pub api_version: String,
    pub grammar: GrammarFamily,
    pub profile: GrammarProfile,
    pub status: ParseStatus,
    pub diagnostic: Option<ParseDiagnostic>,
    pub ast_dump: Option<AstDumpPayload>,
}

pub enum ParseStatus { Success, Failure }

pub struct ParseDiagnostic {
    pub code: String,        // e.g. "E_PARSE_FAILURE"
    pub message: String,
    // (other fields)
}
```

## Stable diagnostics

These diagnostic codes are stable across patch / minor releases:

- `E_BACKEND_UNAVAILABLE` — the generated parser backend is not present in this build.
- `E_PARSE_FAILURE` — the input failed to parse.
- `E_INPUT_TOO_LARGE` — the input exceeds the configured `max_input_bytes` limit.
- `E_INVALID_LIMITS` — the supplied `ParseLimits` are not valid.
- `E_INVALID_ARGUMENT` — the supplied grammar / profile / input is not valid.
- `E_UNSUPPORTED_PROFILE` — the supplied profile is not supported by the selected grammar family.

## Backend availability and the linked parser's identity

`parser_embedding_api_contract()` returns what this build serves. Two of its maps are keyed by the family's name:

- `generated_backends["systemverilog_preprocessor"]` is present and `true` when the build holds this family's parser. An embedder checks it at start-up.
- `family_contracts["systemverilog_preprocessor"]` (embedding API `2.4.0`) holds `integration_contract_version`, `parser_release_version` and `ast_dump_schema_version`: the contract's Contract Identity, as constants of the linked library. Compare `ast_dump_schema_version` with the schema your walker was written for; [Single `define`](examples-single-define.md) does.

Until 2026-11-11 this section showed a field `supports_systemverilog_preprocessor_generated_backend`. The API has no such field.

## Reading the clause of a refusal

`read_grammar_refusal_named` (embedding API `2.3.0`) takes the grammar's name, a profile and the input, and returns the clause the grammar names for an input it refused.

```rust
use pgen::embedding_api::read_grammar_refusal_named;

let refusal = read_grammar_refusal_named("systemverilog_preprocessor", "sv_2017", "`timescale frump\n")?;
if let Some(refusal) = refusal {
    println!("{}: {} (bytes {}..{})", refusal.code, refusal.clause, refusal.start, refusal.end);
}
```

An unknown grammar or profile is the same `ParseDiagnostic` a parse returns. `Ok(None)` means no rule matched. Ask after a parse reports failure: it costs one more parse of the input and never changes the verdict. Inside the crate, `parser_registry::read_grammar_refusal` is the same reading. The codes are [the refusals](rules-top-level.md#family-refusals-release-1012-citations-1013).

## Preprocessing (expansion) is a separate service

The entry points above return the **directive AST**. A consumer that wants the **preprocessed text** — directives
executed, macros substituted, includes resolved, with a source map, an event stream and coded diagnostics — uses the
expander: in-process through its typed API (`pgen::families::systemverilog::preprocessing_service::{preprocess,
preprocess_str}` over a `PreprocessContext` whose `FileProvider` is the disk or the host's own memory; `Err` is a typed
`PreprocessRefusal`) or through the engine's neutral stage socket (`pgen::preprocessing_stage::stage_for("systemverilog")`
→ `execute(&StageRequest)` → `Vec<StageOutput>`), and as a tool (`ast_pipeline INPUT --preprocess systemverilog --output
OUT …`, or `parseability_probe … --preprocess --emit-preprocessed OUT --emit-source-map MAP`). The expander over this
family's AST itself is `SVPP-EXPANSION.9.3`. The chapter [Preprocessing as a Service](preprocessing-service.md) shows the
three consumption modes; the contract (`1.0`, held to the code by `scripts/check_svpp_expansion_contract_currency.sh`) is
`docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md`.

## Source pointer

The authoritative source for the public API is `rust/src/embedding_api.rs`. The contract document `rust/docs/EMBEDDING_API_CONTRACT.md` describes the stability policy in full.
