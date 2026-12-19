# docs/contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md

## Purpose
The downstream integration contract of PGEN's `json` parser: what a project that embeds it may rely on. Read it first; the per-parser
book explains and gives the examples.

## Contract Identity
- Contract version:
  - `1.0.1`
- Parser release version:
  - `1.0.1` (`ENGINE-UNIVERSAL-SERVICES.163`, `.164`, `.178` and `.179`, 2026-12-18: **a nested text costs memory in line with its
    depth**, no longer with its square; a text too deep for the parse stack is refused at once, by `--parse` and by
    `--parse-dump-ast` with the same diagnostic. No verdict and no tree moves; AST-dump schema `1`)
  - previously `1.0.0` (`JSON-RFC8259.3`: the whole of RFC 8259 and ECMA-404, and RFC 4627 as a profile; the family's first release)
- Embedding API contract baseline:
  - tracked under `rust/docs/EMBEDDING_API_CONTRACT.md`
- json AST-dump schema version:
  - `1`
- Family status:
  - `Done` in the done-bar register since 2026-12-17, computed by `json_parser_family_status_gate` at every push
- Grammar family and profiles:
  - `json`: `rfc_8259` (default), `rfc_4627`
- Per-parser mdBook:
  - `docs/json_parser_book/`
- AST-shape manifest:
  - `rust/test_data/ast_shape_contract/json_v1.json`

## Release 1.0.1 / Contract 1.0.1 — ENGINE-UNIVERSAL-SERVICES.163, .164, .178 and .179 (2026-12-18): memory in line with the depth

- **Memory.** Peak footprint of `[[…[]…]]`, one parse at a time:

  | Levels | 50 | 100 | 200 | 400 | 1,000 | 2,000 | 4,000 |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | `1.0.0` | 7.5 MB | 9.2 MB | 12.7 MB | 19.4 MB | 115 MB | 400 MB | 1,480 MB |
  | `1.0.1` | 3.8 MB | 4.1 MB | 4.9 MB | 6.2 MB | 11.8 MB | 21.1 MB | 38.8 MB |

- **Depth.** With the parse stack of a 24 GiB host (384 MiB, `parseability_probe --stack-reservation`), the release build reads
  66,820 arrays inside each other in 0.08 s and 64,446 objects; a deeper text is refused in 0.05 to 0.08 s with
  `The text nests deeper than this parse can follow at position …`, through `--parse` and `--parse-dump-ast` alike.
- **The dump entry's diagnostic** (`.179`). For `{"a": [1, 2,]}`, `1.0.0` said `… at position 0 [furthest_position=12, +12 bytes
  deeper than surface position]` through `--parse` and only `… at position 0` through `--parse-dump-ast`; both now say the first.
- **What did not change.** JSONTestSuite and the shape contract, 321 texts, 119 accepted under `rfc_8259` and 110 under
  `rfc_4627`: no verdict and no tree moves. AST-dump schema `1`.
- **For a consumer:** nothing to do.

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

## Acceptance Boundary
What the parser accepts is what the standard accepts, no more and no less. Each text below is put to the built parser by `json_parser_family_status_gate`, under both profiles, so this
table cannot differ from the parser.

| Text | `rfc_8259` | `rfc_4627` | Why |
| --- | --- | --- | --- |
| `{"a": [1, 2.5e-3, "A"]}`, `{}`, `[]`, `[true, false, null]` | accepted | accepted | |
| `42`, `"text"`, `null` | accepted | refused | RFC 4627, clause 2: a text is an object or an array |
| `[1,]`, `{"a": 1,}`, `[,1]`, `[1 2]` | refused | refused | one comma between two values, none elsewhere |
| `[01]`, `[+1]`, `[.5]`, `[1.]`, `[0x10]`, `[NaN]`, `[Infinity]`, `[-]` | refused | refused | clause 6 |
| `[-0]`, `[1E400]`, `[123456789012345678901234567890]` | accepted | accepted | the size and the precision of a number have no limit; the tree keeps its spelling |
| `["A\n\/"]`, `["\uDEAD"]` | accepted | accepted | clause 7; a lone surrogate is a text of the grammar, clause 8.2 |
| `["\x41"]`, `["\u12"]`, `['a']`, `["a]` | refused | refused | clause 7 |
| `{"a": 1, "a": 2}` | accepted | accepted | clause 4 asks unique names of the writer; the tree holds both members, in order |
| `{a: 1}`, `{"a"}`, `{1: 2}` | refused | refused | clause 4 |
| `[1] // note`, `/* note */ []`, `# note` | refused | refused | JSON has no comment |
| `[1] [2]`, `{} x` | refused | refused | one text, then the end |
| `[TRUE]`, `[nul]`, `[undefined]` | refused | refused | clause 3: three names, in lower case |

**Known deviations**: none. An open entry of the bug ledger about a verdict of this parser would stand here, and the gate refuses a section that does not name it.

## Stable Integration Surface
- Family entry points: `pgen::families::json::embed::{parse_json_rfc_8259, parse_json_rfc_8259_ast_dump, parse_json_rfc_4627, parse_json_rfc_4627_ast_dump}`
- Generic entry points: `parse_grammar_profile*` with family `json` and one of the two profiles
- Stable diagnostics: `E_BACKEND_UNAVAILABLE`, `E_PARSE_FAILURE`, `E_INPUT_TOO_LARGE`, `E_INVALID_LIMITS`, `E_INVALID_ARGUMENT`, `E_UNSUPPORTED_PROFILE`

## Validation / Release Gates
- `make -C rust SHELL=/opt/homebrew/bin/bash json_conformance_gate`: the rows written from the standards, under both profiles, and JSONTestSuite
- `make -C rust SHELL=/opt/homebrew/bin/bash json_parser_family_status_gate`: the three legs of the done bar, beside the claimed status
- `make -C rust SHELL=/opt/homebrew/bin/bash json_parser_book_gate`
- certificate coverage, seeds 0, 7 and 42; interpreter and generated parser equal

## Schema Versioning

| Schema version | First parser release | Change |
|---|---|---|
| `1` | `1.0.0` | The first published schema. Before it, unpublished: `members` and `elements` were nested pairs, and a key, a string or a number carried the white space around it. |

## Reporting
Follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`; an accepted report gets a row `JSON-NNNN` in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`.
