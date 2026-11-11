# Build Recipe

The PGEN SystemVerilog parser is generated from `grammars/systemverilog.ebnf` into `generated/systemverilog_parser.rs`. `generated/` is not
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
exercised. To write this family's parser alone, once the tree has been built: `make -C rust SHELL=/bin/bash focus_systemverilog`.

## Using the parser from your crate

Depend on the `pgen` crate with the feature `generated_parsers`. A build with that feature compiles in every
`generated/<family>_parser.rs` it finds and registers the family with the embedding API; a build without the file does
not register it, and every call then returns a diagnostic ([Public API](public-api.md)).

`PGEN_SYSTEMVERILOG_PARSER_PATH` names another file for the build to compile in place of
`generated/systemverilog_parser.rs`. Give it an absolute path.

There is no feature per profile. The profile (`sv_2017`, `sv_2023`, `verilog_2005`, the opt-in `sv_2023_tolerant`) is an argument of the call, and one parser serves them all: a rule the editions define differently carries one alternative per edition.

## Verifying the build

```bash
printf 'module m; endmodule\n' > rust/target/minimal.sv
./rust/target/release/parseability_probe --parse systemverilog rust/target/minimal.sv --profile sv_2017
```

The probe prints `parse_full passed for grammar 'systemverilog' on 'rust/target/minimal.sv'`.

At run time, `parser_embedding_api_contract().generated_backends["systemverilog"]` says whether the build holds the parser,
and `family_contracts["systemverilog"]` names its release and schema ([Public API](public-api.md)).

## Gates

```bash
make -C rust SHELL=/opt/homebrew/bin/bash systemverilog_parser_book_gate
```

The book gate checks that this book's Grammar Reference is the grammar's, builds the book, checks the rule names of the
Json Carrier page against the grammar, and checks the tracked HTML. The release gates are listed in
`docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md`.

> Until 2026-11-11 this page said the parser was "not in the default build" and was written by `sv_stimuli_quality_gate`
> into `rust/target/`, and it told the reader to build with `--features generated_parsers,sv_2017`. The crate has no
> feature named `sv_2017` or `sv_2023`, so that command failed. (`SV-CORPUS-GRAD.13c.2v.38`)
