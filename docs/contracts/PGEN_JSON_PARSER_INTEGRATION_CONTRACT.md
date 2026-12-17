# docs/contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md

## Purpose
The downstream integration contract of PGEN's `json` parser: what a project that embeds it may rely on. Read it first; the per-parser
book explains and gives the examples.

## Contract Identity
- Contract version:
  - `1.0.0`
- Parser release version:
  - `1.0.0` (`JSON-RFC8259.3`: the whole of RFC 8259 and ECMA-404, and RFC 4627 as a profile; the family's first release)
- Embedding API contract baseline:
  - tracked under `rust/docs/EMBEDDING_API_CONTRACT.md`
- json AST-dump schema version:
  - `1`
- Grammar family and profiles:
  - `json`: `rfc_8259` (default), `rfc_4627`
- Per-parser mdBook:
  - `docs/json_parser_book/`
- AST-shape manifest:
  - `rust/test_data/ast_shape_contract/json_v1.json`

## Source Of Truth
- Grammar: `grammars/json.ebnf`
- Public host API: `rust/src/embedding_api.rs`, its contract `rust/docs/EMBEDDING_API_CONTRACT.md`
- Build-time discovery: `rust/build.rs`, `PGEN_JSON_PARSER_PATH`

## What is promised
1. **The language.** `rfc_8259` accepts the JSON texts of RFC 8259 and ECMA-404, 2nd edition, and refuses every other text. `rfc_4627`
   does the same for RFC 4627. There is no extension and no option that widens either.
2. **The tree.** The nodes of [AST Envelope Structure](../json_parser_book/src/ast-envelope.md): flat `members` and `elements` in the order of the
   text; keys, strings and numbers as they are spelled. A change of it moves the schema version.
3. **Files.** A reader of files takes the encodings from `@source_encoding`, here UTF-8 alone. A caller of the embedding API hands over a
   Rust string, which is UTF-8 already; a byte order mark in it is a character, and the grammar refuses it.
4. **A text too large or too deep** gives a diagnostic, not the end of the process.

## Stable Integration Surface
- Family entry points: `pgen::families::json::embed::{parse_json_rfc_8259, parse_json_rfc_8259_ast_dump, parse_json_rfc_4627, parse_json_rfc_4627_ast_dump}`
- Generic entry points: `parse_grammar_profile*` with family `json` and one of the two profiles
- Stable diagnostics: `E_BACKEND_UNAVAILABLE`, `E_PARSE_FAILURE`, `E_INPUT_TOO_LARGE`, `E_INVALID_LIMITS`, `E_INVALID_ARGUMENT`, `E_UNSUPPORTED_PROFILE`

## Validation / Release Gates
- `make -C rust SHELL=/opt/homebrew/bin/bash json_conformance_gate`: the rows written from the standards, under both profiles, and JSONTestSuite
- `make -C rust SHELL=/opt/homebrew/bin/bash json_parser_book_gate`
- certificate coverage, seeds 0, 7 and 42; interpreter and generated parser equal

## Schema Versioning

| Schema version | First parser release | Change |
|---|---|---|
| `1` | `1.0.0` | The first published schema. Before it, unpublished: `members` and `elements` were nested pairs, and a key, a string or a number carried the white space around it. |

## Reporting
Follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`; an accepted report gets a row `JSON-NNNN` in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.
