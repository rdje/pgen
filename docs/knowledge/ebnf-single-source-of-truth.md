---
id: ebnf-single-source-of-truth
topic: grammar-authoring
title: The EBNF is the single source of truth for the accepted language — out-of-band post-parse validators break the generator⟷parser duality
answers:
  - "how can the stimuli generator produce strings the parser rejects"
  - "why does a grammar-driven generator emit parser-rejected output"
  - "what makes generation and parsing inconsistent in PGEN"
  - "what is an out-of-band acceptance validator and why is it a defect"
  - "why do regex \\u{...} and (*verb) generate but fail to re-parse"
  - "where did regex_compile_validation.rs go"
  - "may a family refuse a text after the parse in Rust"
  - "how do I debug what the stimuli generator is deriving"
tags: [ebnf, generator, parser, duality, certifying-linter, regex, validation, source-of-truth, defect-class]
date: 2026-12-16
status: current
evidence: "scripts/check_ebnf_source_of_truth.sh (nine self-test arms on every call, then the tree). Founding case 2026-06-07 (PGEN-EBNF-SOT-0001): rust/src/regex_compile_validation.rs refused patterns that grammars/regex.ebnf accepts; deleted 2026-12-16 (PGEN-REGEX-PCRE2-0103). Compared on 7,626 distinct texts (the 1,938 patterns of the PCRE2 oracle among them): default profile, no verdict and no tree differs; relaxed accepts 31 more."
reverify: "bash scripts/check_ebnf_source_of_truth.sh | tail -3; ls rust/src/*validation*.rs (expect none)"
---

## THE RULE (binding)

**The EBNF — together with its `@predicate` / `@generate` / `@semantic` annotations — is the SINGLE
SOURCE OF TRUTH for what a PGEN parser accepts.** The stimuli generator derives samples from the EBNF
(structure + semantic annotations) and **nothing else**. So **any acceptance constraint that lives
OUTSIDE the EBNF — in a hand-written post-parse validation layer — is invisible to the generator, and the
generator WILL emit structurally-valid strings the parser rejects**, silently breaking the
generator⟷parser duality (and the certifying-linter's "generation constructively corroborates the
grammar" guarantee). Such an out-of-band acceptance gate is a **DEFECT**: encode the constraint IN the
EBNF (a semantic annotation, shared by generation and parsing), or remove/relax it.

## Why a grammar-driven generator can emit parser-rejected output (the mechanism)

It can only happen when the parser's accepted language is **narrower** than the EBNF describes. PGEN's
generator generates *by construction* from the EBNF, so by construction it produces EBNF-valid strings.
If the parser ALSO runs a separate validator the EBNF doesn't encode, then
`accepted = EBNF ∩ validator`, the generator targets only `EBNF`, and `EBNF \ validator` is exactly the
generated-but-rejected set. It is **not** the generator violating the grammar — it is the grammar not
being the whole spec.

## The one instance, and its end

`rust/src/regex_compile_validation.rs` judged every regex pattern after the parse. The grammar accepted `\u{…}` and any
`(*name)`, so the generator wrote them, and the checker refused them. Between June and December 2026 its rules moved into
`grammars/regex.ebnf` one by one; on 2026-12-16 the module was deleted, and with it the hook that let a family refuse a text
in Rust. In the `relaxed` profile it had still refused 31 of 7,626 stored texts, 30 with a group reference by number in
`(*scs:…)` and one with a character above `U+FFFFFFFF` in a class; `relaxed` accepts them now, as it accepts a wrong number in every other
reference.

`scripts/check_ebnf_source_of_truth.sh` (doctrine `EBNF-SOURCE-OF-TRUTH`) refuses its return: a module named `…_validation`, a
family hook that takes the text and can answer no, a hook of an unknown name.

⚠️ A refusal is not proof of such a checker. Certificate coverage and the consumer path used to run different code, and a
reader once blamed the checker for samples that the generator had spaced wrongly
([[cert-coverage-measures-structural-not-validator]]). Find out which path a number was computed on before you explain it.

## How to act on a generated sample that fails to re-parse

1. Do NOT classify-and-route it as "structural, follow-up". Root-cause the **mechanism**.
2. Get the exact error: `parseability_probe --parse <grammar> <file>`. "did not consume input" ⇒
   structural / PEG-ordering (e.g. SV `use_clause`, fixed by reordering, G.4.8). Any other message names a
   directive of the grammar (`@predicate`, `@tree_measure`, …), which the generator can read too.
3. See what the **generator** derived: run the generator with `--trace high` (or `--trace debug`).
4. Resolve: encode the constraint as an EBNF semantic annotation (so generation honors it), OR
   relax/remove the validator.

Owned by the `EBNF-SOURCE-OF-TRUTH` task tree (decision: `project_ebnf_is_single_source_of_truth`).
Protects the duality in `grammar-linter-trustworthiness`. Related: `grammar-coverage-and-directed-generation`,
`ast-pipeline-cli-reference`.
