---
id: ebnf-self-hosting-what-it-means
topic: grammar-authoring
title: "What EBNF 'self-hosting' means in PGEN — ebnf.ebnf defines the notation, its parser decides which files are grammars, and a gate holds both readers to the same tokens"
answers:
  - "what does EBNF self-hosting mean in PGEN"
  - "does PGEN parse grammars with a PGEN-generated parser"
  - "why does it matter that generated/ebnf.rs can parse the tracked grammars"
  - "what breaks if the ebnf meta-grammar lags behind the frontend"
  - "who consumes the generated ebnf parser's AST"
  - "is ebnf.ebnf allowed to model an annotation payload opaquely"
  - "why is ebnf_frontend_dual_run_gate red and does it affect users"
  - "can the hand-written EBNF frontend be deleted"
tags: [ebnf, self-hosting, meta-grammar, doctrine, gate, spec-drift, architecture]
date: 2026-12-16
status: current
evidence: >-
  "docs/decisions/feedback_ebnf_meta_grammar_lockstep.md (director, 2026-06-10: the meta-grammar moves with the notation).
  LANG-CAPABILITY-AUDIT.6, .10.13 to .10.22 and EBNF-FRONTEND-SILENT-TRUNCATION.7, .8 (PGEN-REGEX-PCRE2-0103): the check on
  every grammar load is an error, the gate compares kind and payload of every token. Run of 2026-12-16 on all 15 grammar
  files under grammars/: 0 divergences, 0 unmapped constructs, 675,809 bytes and 17,846 tokens of systemverilog.ebnf among them."
reverify: "make -C rust ebnf_frontend_dual_run_gate; grep -n 'fn verify_with_meta_grammar' rust/src/ebnf_frontend.rs"
---

**The property:** PGEN generates a parser from `grammars/ebnf.ebnf`, and that parser reads every other `.ebnf` file. Three
things hold it:

| What | Where | When |
|---|---|---|
| A file its parser refuses is **no grammar**: the generator stops with the line | `verify_with_meta_grammar`, `rust/src/ebnf_frontend.rs` | every grammar load |
| Its parser and the hand-written frontend make the **same tokens** of every grammar under `grammars/`, kind and payload | `ebnf_frontend_dual_run_gate` | the gate, in CI |
| The generated parser and the interpreter build the **same tree** | `parse_harness_equivalence` (`ebnf` is certified) | the library suite |

## What it was until 2026-12-16
A drift alarm that nothing had to listen to. The check on a grammar load was a warning, and it was skipped for a grammar with
an inline annotation. The gate allowed a number of differing tokens a grammar (203 for `systemverilog.ebnf`, 1,399 for the
LRM wrapper) and compared a return template by kind alone. Meanwhile the meta-grammar described constructs nobody had ever built (parametric rules, lexer
modes, action blocks) and did not know some that were in daily use. All of that is gone: the notation has one definition, and
it is neither wider nor narrower than what the generator does.

## What is text to the meta-grammar, on purpose
The template behind `->` and the payload behind `@name:`. They are languages of their own, defined by
`grammars/return_annotation.ebnf` and `grammars/semantic_annotation.ebnf`. Written out a second time in `ebnf.ebnf`, the two
copies had drifted apart. A template that `return_annotation.ebnf` refuses stops the generator as well; until 2026-12-16 it
was a warning and the rule lost its shape.

## What it does not mean
- **The hand-written frontend is still the reader whose tokens the pipeline works on.** The generated parser decides and is
  compared; it does not yet feed the pipeline.
- **The frontend cannot be deleted.** `generated/` is not in Git, so in a fresh clone something has to read `ebnf.ebnf`
  before there is a parser for it. What remains possible is a frontend that is used for that one step only. It would also
  have to give up include resolution and the check for a rule defined twice. No task owns that today.
- **The EBNF parser is not published to other projects.** It has no integration contract. A change of its tree moves the
  projection in `rust/src/ebnf_envelope_differential.rs` and nothing outside PGEN.

Related: [[ebnf-frontend-architecture]], [[ebnf-supported-vs-aspirational-constructs]],
[[bootstrap-builtin-annotation-parsers]], [[probe-a-metagrammar-change]].
