---
id: ebnf-frontend-architecture
topic: grammar-authoring
title: How PGEN parses .ebnf — the hand-written Rust frontend reads it, the parser generated from ebnf.ebnf has the last word
answers:
  - "how does PGEN parse a .ebnf grammar file"
  - "is the EBNF parser hand-written or generated"
  - "what is src/ebnf_frontend.rs vs generated/ebnf.rs vs grammars/ebnf.ebnf"
  - "how do I extend the EBNF meta-grammar syntax (add a new annotation or construct)"
  - "do I need a bootstrap regen to change the EBNF grammar syntax"
  - "how does a .ebnf file flow into the AST pipeline"
  - "where is the EBNF tokenizer and how are optional [ ] / @ annotations tokenized"
  - "why does PGEN refuse my grammar with: grammars/ebnf.ebnf, the definition of the notation, does not accept"
  - "what is PGEN_EBNF_FRONTEND_REQUIRE_GENERATED_VERIFY"
tags: [ebnf, frontend, bootstrap, meta-grammar, architecture, reference]
date: 2026-12-16
status: current
evidence: src/ebnf_frontend.rs (hand-written parser); src/ast_pipeline/mod.rs:1355 transform_from_raw_ast; src/main.rs (load_grammar_bundle / emit_rust_frontend_raw_ast_json call sites); grammars/ebnf.ebnf (documented meta-grammar + seed); rust/Makefile (regex_parser_bootstrap, reseed_ebnf)
reverify: `grep -nE "fn parse_ebnf|fn tokenize_rule_expression|fn verify_with_meta_grammar|fn generated_verify_required" rust/src/ebnf_frontend.rs`; `grep -n "fn transform_from_raw_ast" rust/src/ast_pipeline/mod.rs`
---

**A `.ebnf` file is read twice.** The hand-written `rust/src/ebnf_frontend.rs` reads it and writes the tokens the
pipeline works on. Then the parser generated from `grammars/ebnf.ebnf` reads the same text, and **a file it refuses is
refused**: `ebnf.ebnf` defines the notation.

## The flow
```
.ebnf  ──ebnf_frontend.rs──▶  raw_ast token envelope  ──transform_from_raw_ast──▶  grammar IR  ──▶ generator/codegen
        (hand-written)         (JSON tokens)            (ast_pipeline/mod.rs:1355)   (ASTNode + Annotations)
```
- Entry: `parse_ebnf_file_to_raw_ast_envelope` / `parse_ebnf_text_to_raw_ast_envelope` (ebnf_frontend.rs:14/25).
  `scan_top_level_rules` collects each rule's before-rule annotations + body; `convert_scanned_rule`
  emits `["rule", name]` and `["semantic_annotation", [name, payload]]`; `tokenize_rule_expression`
  (ebnf_frontend.rs:490) tokenizes the body into `["group_open","("]`, `["group_close",")"]`,
  `["operator","?"]`, `["rule_reference", id]`, `["regex", …]`, `["quoted_string", …]`,
  `["quantifier", …]`, inline annotations (`semantic_annotation_inline` /
  `semantic_annotation_mid_sequence`), and inline `->` return-annotation tokens.
- Consumed by `ast_pipeline/mod.rs::transform_from_raw_ast` (the envelope's `next_step`) → the grammar IR.
- Call sites: `src/main.rs` (`load_grammar_bundle`, `emit_rust_frontend_raw_ast_json` ≈ :989/:1744/:1949)
  and `src/ast_pipeline/stimuli_generator.rs:11000`.

## `generated/ebnf.rs` has the last word on every grammar load
`verify_with_meta_grammar` (`ebnf_frontend.rs`) runs the generated parser on the text and on each included file. A refusal
is an error that names the line:

```text
grammars/ebnf.ebnf, the definition of the notation, does not accept 'my.ebnf': … (line 12: `a := b ~ c`)
```

- **Until 2026-12-16 it was a warning no gate read**, and it was not asked at all for a grammar with an annotation inside a
  rule or a `[> … ]` line, because the meta-grammar did not know them.
- `PGEN_EBNF_FRONTEND_REQUIRE_GENERATED_VERIFY=0` makes it a warning again. One use is meant: the build of a new
  `generated/ebnf.rs` when `ebnf.ebnf` itself writes a construct the version before does not know. The Makefile recipes
  `regex_parser_bootstrap` and `reseed_ebnf` set it for that one step.
- A build without `generated/ebnf.rs` (the first step of a fresh clone) cannot ask.

That the two readers also make the same THING of a file is held by `ebnf_frontend_dual_run_gate`: every grammar under
`grammars/`, token by token, kind and payload, no difference allowed. See [[ebnf-self-hosting-what-it-means]].

## Consequence — a new construct of the notation
Three places, in one change: `grammars/ebnf.ebnf` (or the generator refuses your grammar), the tokenizer in
`rust/src/ebnf_frontend.rs`, and the projection in `rust/src/ebnf_envelope_differential.rs` (or the gate reports an unmapped
construct). Then `transform_from_raw_ast` carries the token to the rule, and the generator acts on it. A new annotation
`@name: …` needs none of this: the notation knows every `@name:` line, and the name is looked up in the directive registry.
What stands behind `->` and behind `@name:` is text to `ebnf.ebnf`; `return_annotation.ebnf` and `semantic_annotation.ebnf`
define it.

Note: in `tokenize_rule_expression`, a `[` in a rule body is tokenized as an **optional group**
(`[X]` → `"(" … ")" "?"`). A new `[`-prefixed construct must branch in that `'['` case (peek the next
char) — and is unambiguous against optional because no rule-expression atom begins with that char.
