# Public API and Tooling

This chapter collects the entry points a grammar author uses to turn a `.ebnf` into a working parser and to
embed it. It complements [The Build Recipe](build-recipe.md), which has the copy-paste commands.

## The EBNF frontend CLI (`ast_pipeline`)

`ast_pipeline` is the EBNF frontend and code generator. Reading a `.ebnf` directly requires the
`ebnf_dual_run` feature; certificate-coverage additionally needs `generated_parsers`. The flags a grammar
author reaches for:

| Flag | Purpose |
| --- | --- |
| `--emit-raw-ast-json RAW.json` | EBNF text → raw AST JSON (the grammar IR) |
| `--generate-parser` | raw AST JSON → generated recursive-descent parser |
| `--output PATH` / `-o PATH` | where to write the generated parser |
| `--entry-rule NAME` | the grammar's entry/start rule (for cert-coverage and stimuli) |
| `--grammar-profile NAME` | select a profile (e.g. `sv_2017`, `sv_2023`, `relaxed`); a name the grammar does not declare, after its `@profile_alias` map, is refused before any reading with exit code 2 |
| `--lint-grammar` | static well-formedness report, then exit |
| `--report-certificate-coverage` | per-rule proof/witness/UNKNOWN trustworthiness report |
| `--dump-gen-ast FILE` (+ `--dump-gen-ast-pretty`) | the normalized generation-input IR |
| `--eliminate-left-recursion` | accepted, and changes nothing: the elimination runs without it on every path, and the parser written with it is byte-identical to the one written without (measured 2026-12-22, `ANNOTATION-CONTRACT.10`); no switch turns it off |
| `--generate-stimuli` | in-memory stimuli generation |
| `--generate-stimuli-module` | emit a generated stimuli module (`generated/<g>_stimuli.rs`) |
| `--bootstrap-mode` | force the [bootstrap](bootstrap.md) annotation path |

```bash
# the canonical two-step generation
./rust/target/debug/ast_pipeline grammars/foolang.ebnf --emit-raw-ast-json generated/foolang.json
./rust/target/debug/ast_pipeline --generate-parser generated/foolang.json -o generated/foolang_parser.rs
```

For a tracked grammar, the per-grammar `make -C rust focus_<grammar>` target wires both steps for you.

`ast_pipeline` exits 0 when it succeeds and 1 on an error. Since 2026-12-21 (`ENGINE-UNIVERSAL-SERVICES.176`) a
`--grammar-profile` the grammar does not declare exits **2**, before any reading, so a caller can tell a request the
grammar cannot answer from a rejected text (`--interpret-parse` exits 1 on a rejection). A grammar that declares no
profile takes any name. For a grammar that declares `stable` and `extended`:

```text
$ ast_pipeline profiles.ebnf --interpret-parse input.txt --grammar-profile unknown; echo "exit=$?"
Error: Grammar 'profiles': profile 'unknown' is not declared by this grammar, which declares extended, stable
exit=2
```

Since 2026-12-22 (`ENGINE-UNIVERSAL-SERVICES.177`) `--interpret-parse` exits **3** when the reading met the
interpreter's depth limit of 2000 nested rule entries. The text was neither accepted nor rejected, so no `accepted=`
line is printed: a deeper bound, or the generated parser on a larger stack, may read it. Standard output stays empty,
and one line goes to standard error, in the form `depth limit of LIMIT nested rule entries met at byte POSITION: no
verdict on the text`, where POSITION is the byte where the limit was first met. A tool may match that form: a change to
it is a change of this contract and is named in the changelog. A library caller gets the same reading typed, as
`InterpretError::Resource { kind: ResourceKind::Depth, position, limit }`. For `nested := "(" nested ")" | "x"` and
2200 nested parentheses (stdout 0 bytes, stderr 133, measured 2026-12-22):

```text
$ ast_pipeline nested.ebnf --interpret-parse deep.txt; echo "exit=$?"
Error: Grammar 'nested': parse-harness interpreter: depth limit of 2000 nested rule entries met at byte 2000: no verdict on the text
exit=3
```

| exit | meaning |
|---|---|
| 0 | success (with `--interpret-parse`: the text is accepted) |
| 1 | an error, or with `--interpret-parse` a rejected text |
| 2 | a request the grammar cannot answer, refused before any reading (an undeclared `--grammar-profile`) |
| 3 | `--interpret-parse` reached no verdict: the depth limit was met |

## The parser registry

A generated parser is registered under its grammar name so the tooling and the embedding API can find it.
`parseability_probe --supports <grammar>` checks a grammar is registered; `--parse <grammar> file` parses
with it. Registration is what makes `parseability_probe --parse foolang …` resolve to your generated
parser.

## The embedding API

To call a generated parser from Rust, use the stable embedding API (`rust/src/embedding_api.rs`; contract
in `rust/docs/EMBEDDING_API_CONTRACT.md`). It exposes parse entry points, the typed-AST result, and
diagnostics, and — for the annotation grammars — a family selector routing to the Bootstrap or Generated
backend. The annotation-family entry points (`parse_annotation` / `parse_annotation_result` /
`parse_annotation_named`) are documented in the
[return_annotation](../../return_annotation_parser_book/src/public-api.md) and
[semantic_annotation](../../semantic_annotation_parser_book/src/public-api.md) books.

## Debugging tooling

When a grammar misbehaves, `TOOLBOX.md` is the authoritative catalog. The grammar author's most-used
surfaces:

- `parseability_probe --parse … 2>&1 | tail -1` — the `furthest_position` of a rejection;
- `parseability_probe --parse-dump-ast-pretty …` — confirm the produced shape;
- `PGEN_TRACE_VERBOSITY=high … --trace-rules <rule>` — watch a specific rule, including `@predicate`
  verdicts;
- `--lint-grammar` and `--report-certificate-coverage` — the two proofs (see
  [Codegen Mental Model](codegen-model.md)).

## Where to go next

- [The Build Recipe](build-recipe.md) — the full author loop and the gates.
- The platform book's [Parser Families](../../book/src/parser-families.md) chapter — every shipped
  grammar and its per-parser book.
