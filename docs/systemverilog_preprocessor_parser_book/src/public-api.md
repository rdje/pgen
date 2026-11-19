# Public API Surface

The stable downstream contract is the `pgen::embedding_api` host surface, **not** internal generated-parser types. This chapter enumerates the entry points downstream sv_preprocessor consumers should call.

All entry points return `Outcome` types (`NamedGrammarParseOutcome`, `NamedGrammarAstDumpOutcome`, etc.) that carry an `api_version`, `grammar`, `profile`, `status`, and `diagnostic`/`ast_dump` payload. The `Outcome` types are stable and source-compatible across patch / minor releases.

## Entry points for the sv_preprocessor family

The family has no convenience entry points of its own (there is no `parse_systemverilog_preprocessor` function). Its
host surface is the generic entry points, typed or by name.

### Typed entry points

Resolve the family, then a profile within it:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: typed -->
<!-- END DERIVED svpp_contract_reference.py -->

The signatures, copied from `rust/src/embedding_api.rs`:

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api parse_grammar_profile parse_grammar_profile_with_limits parse_grammar_profile_result parse_grammar_profile_ast_dump parse_grammar_profile_ast_dump_with_limits -->
<!-- END DERIVED svpp_contract_reference.py -->

### String-name overloads

For embedders that select the grammar and the profile by name (plugin systems, bindings from another language). The
grammar is `"systemverilog_preprocessor"`; the profile is `"sv_2017"` (the default), `"sv_2023"`, `"sv_2023_tolerant"`,
`"verilog_2005"`, or an alias ([Profiles](profiles.md)).

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api parse_grammar_profile_named parse_grammar_profile_named_with_limits parse_grammar_profile_ast_dump_named parse_grammar_profile_ast_dump_named_with_limits -->
<!-- END DERIVED svpp_contract_reference.py -->

## Options, limits and outcomes

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api AstDumpOptions ParseLimits EMBEDDING_API_DEFAULT_MAX_INPUT_BYTES -->
<!-- END DERIVED svpp_contract_reference.py -->

`AstDumpOptions::default()` is compact JSON with no cap. `ParseLimits::default()` holds the constant above.

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api GrammarParseOutcome GrammarAstDumpOutcome NamedGrammarParseOutcome NamedGrammarAstDumpOutcome ParseStatus ParseDiagnostic ParseDiagnosticLocation AstDumpPayload -->
<!-- END DERIVED svpp_contract_reference.py -->

## Stable diagnostics

These diagnostic codes are stable across patch and minor releases (`parser_embedding_api_contract().stable_diagnostic_codes`):

- `E_BACKEND_UNAVAILABLE` — the build does not hold the generated parser.
- `E_PARSE_FAILURE` — the input did not parse.
- `E_INPUT_TOO_LARGE` — the input exceeds `max_input_bytes`.
- `E_INVALID_LIMITS` — the supplied limits are not valid.
- `E_INVALID_ARGUMENT` — a grammar, profile or input that is not valid.
- `E_UNSUPPORTED_PROFILE` — a profile the family does not declare.

## Backend availability and the linked parser's identity

`parser_embedding_api_contract()` returns what this build serves. An embedder reads it at start-up:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: availability -->
<!-- END DERIVED svpp_contract_reference.py -->

`family_contracts["systemverilog_preprocessor"]` (embedding API `2.4.0`) holds `integration_contract_version`,
`parser_release_version` and `ast_dump_schema_version`: the contract's Contract Identity, as constants of the linked
library. Compare `ast_dump_schema_version` with the schema your walker was written for; [Single `define`](examples-single-define.md) does.

## Reading the clause of a refusal

`read_grammar_refusal_named` (embedding API `2.3.0`) takes the grammar's name, a profile and the input, and returns the
clause the grammar names for an input it refused.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: refusal-clause -->
<!-- END DERIVED svpp_contract_reference.py -->

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api read_grammar_refusal_named -->
<!-- END DERIVED svpp_contract_reference.py -->

An unknown grammar or profile is the same `ParseDiagnostic` a parse returns. `Ok(None)` means no rule matched. Ask after a parse reports failure: it costs one more parse of the input and never changes the verdict. Inside the crate, `parser_registry::read_grammar_refusal` is the same reading. The codes are [the refusals](rules-top-level.md#family-refusals-release-1012-citations-1013).

> Until 2026-11-11 this page typed `ParseLimits::max_input_bytes` as `Option<usize>` (it is `usize`), showed a field
> `supports_systemverilog_preprocessor_generated_backend` the API does not have, and its signatures were typed by hand.
> Every block above is copied from the source or from a test the family's tests run (`SV-CORPUS-GRAD.13c.2v.37`).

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
