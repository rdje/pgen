# Quickstart for Downstream Consumers

A minimal "compile this, walk that" recipe for embedding the PGEN sv_preprocessor parser. This parser models the SystemVerilog preprocessor directive surface — every IEEE 1800 clause-22 directive (`` `define `` / `` `include `` / conditional compilation / `` `timescale `` / `` `pragma `` / `` `line `` / `` `begin_keywords `` / …) plus the source lines between them. Read [Build Recipe](build-recipe.md) and [Public API Surface](public-api.md) for the long-form versions of each step.

## 1. Cold-clone build

```bash
git clone https://github.com/rdje/pgen.git
cd pgen
# Regenerate the sv_preprocessor parser from the EBNF source:
cd rust && cargo build --release --features ebnf_dual_run --bin ast_pipeline
./target/release/ast_pipeline ../grammars/systemverilog_preprocessor.ebnf \
    --generate-parser --output ../generated/systemverilog_preprocessor_parser.rs
```

The generated parser lands at `generated/systemverilog_preprocessor_parser.rs`.

## 2. Wire the generated parser into your downstream Cargo build

```bash
export PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_PATH=/absolute/path/to/pgen/generated/systemverilog_preprocessor_parser.rs

cargo build --release --features generated_parsers
```

`rust/build.rs` discovers the parser via that environment variable. Absolute paths are safest.

## 3. Parse via the parser registry

The sv_preprocessor family does not yet expose a per-grammar convenience entry point in `pgen::embedding_api`. The stable host surface during this release is the generic-by-grammar `parse_grammar_profile_named` path.

<!-- BEGIN DERIVED svpp_contract_reference.py snippet: quickstart-parse -->
```rust
use pgen::embedding_api::{parse_grammar_profile_named, ParseStatus};

let outcome = parse_grammar_profile_named(
    "systemverilog_preprocessor",
    "sv_2017",
    "`define WIDTH 8\n`define DEPTH 16\n",
);

match outcome.status {
    ParseStatus::Success => {
        // For the AST dump, call parse_grammar_profile_ast_dump_named
        // (see Public API Surface).
    }
    ParseStatus::Failure => {
        eprintln!("parse failed: {:?}", outcome.diagnostic);
    }
}
```
<!-- END DERIVED svpp_contract_reference.py -->

## 4. Walk the pp_item dispatch

The sv_preprocessor AST root is `systemverilog_preprocessor_file`, which produces a JSON array of zero or more typed `pp_item` objects. Each `pp_item` is a `kind`-tagged variant for one of 18 line forms (release `1.0.8`; 10 through `1.0.7`):

```json
{"kind": "define", "body": {...}}
{"kind": "undef", "body": {...}}
{"kind": "include", "body": {...}}
{"kind": "timescale", "body": {...}}
{"kind": "default_nettype", "body": {...}}
{"kind": "celldefine"}
{"kind": "endcelldefine"}
{"kind": "resetall", "body": {...}}
{"kind": "undefineall", "body": {...}}
{"kind": "unconnected_drive", "body": {...}}
{"kind": "nounconnected_drive", "body": {...}}
{"kind": "pragma", "body": {...}}
{"kind": "line", "body": {...}}
{"kind": "begin_keywords", "body": {...}}
{"kind": "end_keywords", "body": {...}}
{"kind": "conditional", "body": {...}}
{"kind": "non_directive_line", "body": {...}}
{"kind": "blank_line"}
```

See [Walking the AST](walking-the-ast.md) for the full walker pattern.

## 4b. Choose the edition (release `1.0.9`)

The parser reads directives the way a named IEEE edition does; without a profile it reads IEEE 1800-2017.

```bash
rust/target/release/parseability_probe --parse systemverilog_preprocessor top.sv                       # IEEE 1800-2017 (the default)
rust/target/release/parseability_probe --parse systemverilog_preprocessor top.sv --profile sv_2023     # IEEE 1800-2023
rust/target/release/parseability_probe --parse systemverilog_preprocessor top.sv --profile verilog_2005 # IEEE 1364-2005
rust/target/release/parseability_probe --parse systemverilog_preprocessor top.sv --profile sv_2023_tolerant # 1800-2023 + the tolerated spellings (1.0.10)
```

On the generated parser, `set_grammar_profile(Some("sv_2023"))`; `None` restores the default. Hand this parser the
profile you hand the SystemVerilog parser. See [Editions and Profiles](profiles.md).

## 4c. Get preprocessed text instead of (or as well as) the directive AST

If your project needs clause 22 **applied** — the text a SystemVerilog parser reads — do not expand the AST yourself
unless you want to: the expander is PGEN's, the same one its SystemVerilog parser's front end uses. As a tool:

```bash
ast_pipeline INPUT.sv --preprocess systemverilog --profile sv_2017 \
  --include-dir include --symbol SYNTHESIS --symbol WIDTH=8 \
  --output OUT.sv --source-map-json MAP.json --event-log-json EVENTS.json --diagnostics-json DIAG.json
```

In-process, through `pgen::preprocessing_stage::stage_for("systemverilog")` (one `StageOutput` per unit file). The
chapter [Preprocessing as a Service](preprocessing-service.md) defines the context, the five outputs and the three
consumption modes, and says which parts are live today and which land under `SVPP-EXPANSION.9.2` – `.9.4`.

## 5. Track the contract version

Pin your downstream code to the parser-release version recorded in `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` § "Contract Identity" (currently `1.0.16`, AST-dump schema `8`). When you bump to a new PGEN version, scan the [Changelog Index](changelog-index.md) for shape-change rows that affect the directives you consume (e.g. the `1.0.2` `SVPP-0001` fix changed `pp_if_branch.keyword` to `{kind: "ifdef"|"ifndef"}`; the `1.0.3` POST-SV-AUDIT fix changed `pp_define.formals` from the raw `{first, rest}` envelope to a clean `macro_formal[]` list; the `1.0.5` schema-`4` fix made a `condition_atom` "text" `body` a flat string; the `1.0.7` `SVPP-0004` schema-`5` fix restructured macro-default shapes; the `1.0.8` schema-`6` release added eight `pp_item` kinds and corrected the continued-define, object-like-macro and string-in-macro-text trees; the `1.0.9` schema-`7` release added the edition profiles and lexed passthrough text; `1.0.10` changes no shape and adds one tolerated spelling under `sv_2023_tolerant`).
