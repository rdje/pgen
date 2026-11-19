# Public API Surface

The stable downstream contract is the `pgen::embedding_api` host surface, **not** internal generated-parser types. This chapter enumerates the entry points downstream consumers should call.

All entry points return `Outcome` types (`NamedGrammarParseOutcome`, `GrammarAstDumpOutcome`, etc.) that carry an `api_version`, `grammar`, `profile`, `status`, and `diagnostic`/`ast_dump` payload. The `Outcome` types are stable and source-compatible across patch / minor releases.

## Convenience entry points

Since embedding API `2.0.0` (`ENGINE-UNIVERSAL-SERVICES.112`) these live beside the family that owns them,
`pgen::families::systemverilog::embed`, because the neutral API names no language. Each is one line over the generic
entry points below, and each returns the typed outcome. For each edition there are six: the parse, the parse with an AST
dump, and their `_with_limits`, `_result` and `_with_limits_result` forms.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: convenience -->
<!-- END DERIVED svpp_contract_reference.py -->

## Generic entry points

For tools that select the grammar family at run time. `GrammarFamily` and `GrammarProfile` are resolved values since
`2.0.0`: every spelling comes from the grammar's own `@profiles` and `@profile_alias` declarations.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: generic -->
<!-- END DERIVED svpp_contract_reference.py -->

The signatures, copied from `rust/src/embedding_api.rs`:

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api parse_grammar_profile parse_grammar_profile_with_limits parse_grammar_profile_result parse_grammar_profile_ast_dump parse_grammar_profile_ast_dump_with_limits -->
<!-- END DERIVED svpp_contract_reference.py -->

## String-name overloads

For embedders that select the grammar and the profile by name (plugin systems, bindings from another language). The
grammar is `"systemverilog"`; the profile is `"sv_2017"`, `"sv_2023"`, `"verilog_2005"`, the opt-in `"sv_2023_tolerant"`
(since `1.0.249`), or an alias the grammar declares.

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api parse_grammar_profile_named parse_grammar_profile_named_with_limits parse_grammar_profile_ast_dump_named parse_grammar_profile_ast_dump_named_with_limits -->
<!-- END DERIVED svpp_contract_reference.py -->

## Options, limits and outcomes

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api AstDumpOptions ParseLimits EMBEDDING_API_DEFAULT_MAX_INPUT_BYTES -->
<!-- END DERIVED svpp_contract_reference.py -->

`AstDumpOptions::default()` is compact JSON with no cap. `ParseLimits::default()` holds the constant above.

<!-- BEGIN DERIVED svpp_contract_reference.py item: embedding_api GrammarParseOutcome GrammarAstDumpOutcome NamedGrammarParseOutcome NamedGrammarAstDumpOutcome ParseStatus ParseDiagnostic ParseDiagnosticLocation AstDumpPayload -->
<!-- END DERIVED svpp_contract_reference.py -->

## Stable diagnostics, and whether the build holds the parser

`parser_embedding_api_contract()` returns what this build serves. An embedder checks it at start-up:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: availability -->
<!-- END DERIVED svpp_contract_reference.py -->

The six codes: `E_BACKEND_UNAVAILABLE` (the build does not hold the generated parser), `E_INPUT_TOO_LARGE` (the input
exceeds `max_input_bytes`), `E_INVALID_ARGUMENT` (a grammar, profile or input that is not valid), `E_INVALID_LIMITS`,
`E_PARSE_FAILURE` (the input did not parse) and `E_UNSUPPORTED_PROFILE` (a profile the family does not declare).

The same value publishes the linked parser's identity since `2.4.0`: `family_contracts["systemverilog"]` holds the
contract version, the parser release and the AST-dump schema ([Walking the AST](walking-the-ast.md#schema-version-aware-walking)
compares the schema).

> Until 2026-11-11 this page gave the convenience entry points a return type they do not have
> (`NamedGrammarParseOutcome`; they return the typed `GrammarParseOutcome`), typed `ParseLimits::max_input_bytes` as
> `Option<usize>` (it is `usize`), and showed a field `supports_systemverilog_generated_backend` the API does not have.
> The blocks above are copied from the source or from a test the family's tests run (`SV-CORPUS-GRAD.13c.2v.38`).

## Stack robustness (embedding API `1.3.1`)

Every SystemVerilog parse through the API runs on a dedicated thread, one short-lived thread per call, so concurrent host
threads never wait on a shared worker. The thread's stack is reserved from the host's memory: the larger of 96 MiB and
1/64 of physical memory (`rust/src/dedicated_parse_stack.rs`); `PGEN_PARSE_STACK_BYTES` names another size. With that
room the engine's 4096-frame recursion ceiling is reached as a clean `E_PARSE_FAILURE` before the OS guard page can abort
the host process. Measured before the fix (`SV-CORPUS-GRAD.8c.3`, 2026-07-22): a parenthesized expression about 400 deep,
4 KB of text, aborted a release embedder on the default 8 MB main stack. A panic in the parse thread also surfaces as
`E_PARSE_FAILURE`. Host code needs no change, and the guarantee holds on any caller thread. (This section said "a 256 MiB
stack" until 2026-11-11; the reservation has been derived from the host since `ENGINE-UNIVERSAL-SERVICES.87`.)

## Standard-library bundle (embedding API `2.1.0`)

Every SystemVerilog parse begins by preloading the IEEE 1800 §G.2 predefined classes (`process`,
`semaphore`, `mailbox`) as `type_name` facts, so `mailbox m;` resolves without user code declaring
the class. Since `2.1.0` (`ENGINE-UNIVERSAL-SERVICES.73`) the bundle is embedded in the binary from
the tracked `parser_libs/sv_{2017,2023}_std/package/std.facts.json`; no run-time path is involved.
`PGEN_PARSER_LIBS_DIR=<dir>` substitutes `<dir>/sv_<profile>_std/package/std.facts.json`, and a
directory named there that lacks the bundle makes the parse fail with a `ParseDiagnostic` whose
message names the knob, the bundle and the expected path — it never falls back to an empty stdlib.
Before `2.1.0` the bundle was resolved from a compile-time absolute path and its absence was silent:
`15.4--mailbox-{blocking,non-blocking}.sv` (both `must_accept`) were rejected on a moved tree.

## Source pointer

The authoritative source for the public API is `rust/src/embedding_api.rs`. The contract document `rust/docs/EMBEDDING_API_CONTRACT.md` describes the stability policy in full.
