# Build Recipe

The PGEN sv_preprocessor parser is generated from `grammars/systemverilog_preprocessor.ebnf` into `generated/systemverilog_preprocessor_parser.rs`. `generated/` is not
tracked: a clone holds the grammar, and one make target writes the parser.

## Cold-clone build

```bash
git clone https://github.com/rdje/pgen.git
cd pgen
make -C rust SHELL=/bin/bash regenerate_generated_parsers
cd rust && cargo build --release --features "generated_parsers ebnf_dual_run" --bin parseability_probe
```

`regenerate_generated_parsers` writes every family's parser into `generated/`, this one among them. It is the step the
project's own CI runs on a cold clone (12 workflows under `.github/workflows/` name it), so it is the recipe that is
exercised. To write this family's parser alone, once the tree has been built: `make -C rust SHELL=/bin/bash focus_systemverilog_preprocessor`.

## Using the parser from your crate

Depend on the `pgen` crate with the feature `generated_parsers`. A build with that feature compiles in every
`generated/<family>_parser.rs` it finds and registers the family with the embedding API; a build without the file does
not register it, and every call then returns a diagnostic ([Public API](public-api.md)).

`PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH` names another file for the build to compile in place of
`generated/systemverilog_preprocessor_parser.rs`. Give it an absolute path.

There is no feature per profile. The profile (`sv_2017`, the default; `sv_2023`; `sv_2023_tolerant`; `verilog_2005`) is an argument of the call ([Profiles](profiles.md)).

## Verifying the build

```bash
printf '`define WIDTH 8\n' > rust/target/width.sv
./rust/target/release/parseability_probe --parse systemverilog_preprocessor rust/target/width.sv --profile sv_2017
```

The probe prints `parse_full passed for grammar 'systemverilog_preprocessor' on 'rust/target/width.sv'`.

At run time, `parser_embedding_api_contract().generated_backends["systemverilog_preprocessor"]` says whether the build holds the parser,
and `family_contracts["systemverilog_preprocessor"]` names its release and schema ([Public API](public-api.md)).

## Gates

```bash
make -C rust SHELL=/opt/homebrew/bin/bash systemverilog_preprocessor_parser_book_gate
cargo test --lib --features generated_parsers systemverilog_preprocessor_ast_shape_contract
```

The book gate checks that this book's Grammar Reference is the grammar's, builds the book and checks the tracked HTML.
The test compares the shapes the running parser builds with the tracked manifest
(`rust/test_data/ast_shape_contract/systemverilog_preprocessor_v1.json`). The release gates are listed in the
integration contract, section *Validation / Release Gates*.

> Until 2026-11-11 this page said the parser was "on-demand-only" and absent from the default build, and that "the
> `default` profile is the only target". The parser is one of the families `regenerate_generated_parsers` writes, and it
> has had four profiles since release `1.0.9`. (`SV-CORPUS-GRAD.13c.2v.37`)
