# Public API Surface

> Since embedding API `2.0.0` (`ENGINE-UNIVERSAL-SERVICES.112`, 2026-09-28) the convenience entry
> points below live under `pgen::families::regex::embed` (`use pgen::families::regex::embed::*;`),
> beside the family that owns them; the generic `parse_grammar_profile*` entry points take resolved
> `GrammarFamily` / `GrammarProfile` values (`GrammarFamily::from_str("regex")?`, `family.profile("…")?`).

The regex parser exposes a small, stable Rust API. This chapter is the canonical reference for what downstream consumers should call.

## Library identity

| Item | Value |
|---|---|
| Crate | `pgen` (path: `rust/`) |
| Required Cargo feature | `generated_parsers` |
| Module path | `pgen::generated_parsers::regex` |
| Parser type | `RegexParser<'input>` (`parse_full_regex()`, `set_grammar_profile(…)`) |
| Entry method (default emit) | `parse_full_regex()` |
| Embedding-API schema version (`EmbeddingApiContract.schema_version`) | `3` (since embedding API `2.0.0`) |
| Regex AST-dump schema version (`family_contracts["regex"].ast_dump_schema_version`) | `1` (the number per-release changelog "Schema version" rows track) |

These are **two different machine fields** that both get called "schema version" in shorthand —
see [Schema Versioning](schema-versioning.md) for the full disambiguation (including the
contract's `0.x` shape-milestone labels, a third axis).

## The parser, called without the embedding API

Most programs call the [embedding API](#embedding-api-surface) below, which gives the parse a stack of its own and returns owned
values. The parser itself borrows: the tree points into the pattern and into an arena that the caller owns. This is the whole of it:

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs direct -->
<!-- END DERIVED -->

`RegexParser::new` takes the pattern, the arena and a logger; `NoOpLogger` writes nothing. `set_grammar_profile` takes `None`, the
default profile `pcre2`, or `Some("relaxed")`. `parse_full_regex` reads the whole pattern or refuses it. `&str` inputs longer than
4 GiB are refused: a span counts in `u32`.

## The node

`ParseNode` has three fields:

| Field | Type | What it is |
|---|---|---|
| `rule_name` | `&'static &'static str` | the grammar rule, `regex` for the node that returns |
| `content` | `ParseContent<'input>` | the tree; see [ParseContent Variants](parse-content-variants.md) |
| `span` | `Span { start: u32, end: u32 }` | the bytes of the pattern that the node covers; `span.range()` is a `Range<usize>` to slice the text with |

## When a pattern is refused

`parse_full_regex` returns `ParseResult<ParseNode>`, and its error is a `ParseError`:

| Variant | Meaning |
|---|---|
| `UnexpectedEof { position }` | the pattern ended where more was needed |
| `UnexpectedToken { expected, found, position }` | another character stands where `expected` had to |
| `InvalidSyntax { message, position }` | the pattern does not go on as the grammar asks |
| `Backtrack { position }` | the last alternative failed here |
| `RecursionDepthExceeded { position, depth }` | the recursion guard stopped the parse |
| `ContextualError { message, position, rule_stack, input_context }` | a reason, with the rules that were open and the text around the place |
| `RecursionCeilingContacted { surface, position, ceiling, events }` | the parse failed, and it had met the recursion guard on the way; `surface` is what it would have said otherwise |

A `match` on it needs a `_` arm: a release may add a variant. Through the embedding API a refusal is a `ParseDiagnostic` with a
stable `code` and a `location`, which is the form to build on.

## Embedding-API surface

For higher-level integration, PGEN exposes a stable embedding API at `pgen::embedding_api`. Downstream consumers should generally prefer this over calling `RegexParser::new` directly because it carries:

- Backend-availability discovery (`parser_embedding_api_contract().generated_backends["regex"]`) and the release that is
  linked (`family_contracts["regex"]`).
- Dedicated worker stack for deep-recursion patterns (see `REGEX-0055`/`0056`).
- Stable error-localization (`location.byte_offset`, `location.line`, `location.column`).
- Profile-selection (`regex_default` is the published profile).

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs identity-and-parse -->
<!-- END DERIVED -->

The tree of a pattern, as JSON:

<!-- BEGIN DERIVED book_snippets.py rust/src/families/regex/book_calls.rs tree-of -->
<!-- END DERIVED -->

The full embedding-API surface is documented separately in `rust/docs/EMBEDDING_API_CONTRACT.md`.

## Getting plain JSON output

`parse_regex_default_ast_dump`, shown above, gives the node as JSON text: `{ "content": { "Json": <the tree> }, "rule_name": "regex",
"span": … }`. Without the embedding API the same tree is `node.content.to_json_value()`, a `serde_json::Value`.

## Stability guarantees

| Item | Guarantee |
|---|---|
| `RegexParser::new` signature | Stable across PGEN 1.1.x. Logger trait may evolve. |
| `parse_full_regex()` signature | Stable across PGEN 1.1.x. |
| `ParseNode` struct shape | Stable across PGEN 1.1.x — `rule_name`, `content`, `span`. |
| `ParseContent` variants | **NOT** stable in the strictest sense — new variants may be added (e.g. `Json` was added in 1.1.x). Consumers should pattern-match exhaustively or with a `_` arm to remain forward-compatible. |
| `rule_name` values | Tied to rule names in `grammars/regex.ebnf`. Renames or rule additions may happen across releases — see the per-release changelog. |
| AST shape per rule | Documented per release in the integration contract; this book is the cumulative-state view. |
| Embedding-API schema version (`1 → 2`: the typed-Json carrier; `2 → 3`: embedding API `2.0.0`) | Published in the contract as `EmbeddingApiContract.schema_version`. The regex AST-dump schema version (`family_contracts["regex"].ast_dump_schema_version`) is a separate field, currently `1`. Consumers should check both when bumping PGEN — see [Schema Versioning](schema-versioning.md). |
