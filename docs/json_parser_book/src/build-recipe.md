# Build Recipe

The `json` parser is generated from `grammars/json.ebnf` like any other PGEN parser, via the EBNF →
raw-AST-JSON → generated-parser pipeline.

## Generate the parser

```bash
# regenerate generated/json_parser.rs from grammars/json.ebnf
make -C rust SHELL=/bin/bash focus_json
```

This runs the two canonical steps (mirrored from the regex flow):

1. `grammars/json.ebnf → generated/json.json` (the EBNF frontend, `--emit-raw-ast-json`).
2. `generated/json.json → generated/json_parser.rs` (the generator,
   `ast_pipeline --generate-parser`).

The generated parser carries the standard transactional coverage instrumentation
(`enable_coverage` / `exercised_rule_names`), so it participates in the certificate-coverage gate.

> `generated/` is regenerated locally and is not committed in this clone; `make -C rust focus_json`
> reproduces `generated/json_parser.rs` deterministically.

## Parse a file

Build `parseability_probe` with the json parser compiled in (the heavy parsers can be skipped for a fast
build), then parse:

```bash
cd rust && PGEN_SYSTEMVERILOG_PARSER_PATH=/nonexistent PGEN_VHDL_PARSER_PATH=/nonexistent \
  PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH=/nonexistent PGEN_RTL_CONST_EXPR_PARSER_PATH=/nonexistent \
  PGEN_RTL_FRONTEND_PARSER_PATH=/nonexistent PGEN_REGEX_PARSER_PATH=/nonexistent \
  cargo build --features generated_parsers,ebnf_dual_run --bin parseability_probe && cd ..

# accept/reject (exit 0 = accepted, nonzero = rejected); the default profile is rfc_8259
./rust/target/debug/parseability_probe --parse json path/to/input.json
./rust/target/debug/parseability_probe --parse json path/to/input.json --profile rfc_4627

# dump the typed AST envelope
./rust/target/debug/parseability_probe --parse-dump-ast-pretty json path/to/input.json out.json
```

## Certificate-coverage (EBNF-internal quality)

```bash
./rust/target/debug/ast_pipeline grammars/json.ebnf --report-certificate-coverage --entry-rule json
# => total=15 proof=0 witness=15 UNKNOWN=0 fully_certified=true (sample_parse_failures=0)
```

## Conformance

```bash
make -C rust SHELL=/bin/bash json_conformance_gate
```

It reads both banks, the rows written from the standards under both profiles and JSONTestSuite under `rfc_8259`:
[Conformance](external-corpus-characterization.md).

## Status gate

```bash
make -C rust SHELL=/bin/bash json_parser_family_status_gate
```

It computes the family's status from its proofs and compares it with the claim in the done-bar register. The last lines of a green run:

```text
json_status: Done
json_unmet_closure_criteria_count: 0
JSON-FAMILY-STATUS: OK status='Done' unmet=0
```

## Book gate

```bash
make -C rust SHELL=/bin/bash json_parser_book_gate
```
