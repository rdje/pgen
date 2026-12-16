# Quickstart for Downstream Consumers

A minimal "compile this, walk that" recipe for embedding the PGEN SystemVerilog parser. Read [Build Recipe](build-recipe.md) and [Public API Surface](public-api.md) for the long-form versions of each step.

> See also: [`parseability_probe` CLI Reference](../../reference/PARSEABILITY_PROBE.md) — canonical reference for the verification tool used in CI / bug-repro flows.

## 1. Cold-clone build

```bash
git clone https://github.com/rdje/pgen.git
cd pgen
make -C rust SHELL=/bin/bash regenerate_generated_parsers
```

This writes every family's parser into `generated/`, `generated/systemverilog_parser.rs` among them. It is
the step the project's CI runs on a cold clone.

## 2. Build with the generated parser

```bash
cd rust && cargo build --release --features generated_parsers
```

Your own program needs `lto = "fat"` and `codegen-units = 1` under `[profile.release]` in its root `Cargo.toml`: Cargo does not take them
from PGEN, and with its defaults a release build has ended the compiler. The platform book's *Building your program in release*
(`docs/book/src/embedding-and-downstream-integration.md`) has the reading.

A build with that feature compiles in the parsers under `generated/`. The profile is an argument of the call, not a
feature. `PGEN_SYSTEMVERILOG_PARSER_PATH` names another file for the build to compile in place of
`generated/systemverilog_parser.rs` ([Build Recipe](build-recipe.md)).

## 3. Parse and walk

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: quickstart-parse -->
<!-- END DERIVED svpp_contract_reference.py -->

For typed AST output, use `parse_grammar_profile_ast_dump_named` instead. The AST dump is the JSON shape this book documents per-rule.

## 4. Write the AST walker

See [Walking the AST](walking-the-ast.md) for a walker that reads each design unit's kind and name. The generic walk it starts from visits every typed shape:

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: walk-generic -->
<!-- END DERIVED svpp_contract_reference.py -->

## 5. Track the contract version

Pin your downstream code to the parser-release version recorded in `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity". When you bump to a new PGEN version, scan the [Changelog Index](changelog-index.md) for shape-change rows that affect the rules you consume.
