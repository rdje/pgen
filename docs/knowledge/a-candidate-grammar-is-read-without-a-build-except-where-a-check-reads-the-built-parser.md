---
id: a-candidate-grammar-is-read-without-a-build-except-where-a-check-reads-the-built-parser
topic: grammar-authoring
title: A candidate grammar's verdicts and trees are read without a build, through the interpreter of a kept generator; the certificate and the stimuli validator read the built parser, so a new rule reads UNKNOWN until the build
answers:
  - "how do I test a grammar change without compiling the crate"
  - "can I read a candidate grammar while a long chain or the CI mirror holds the host"
  - "why does the certificate say a declared witness does not commit its rule on my candidate grammar"
  - "why is a new rule UNKNOWN in the certificate although the interpreter reads its witness"
  - "how do I count the samples the generator writes that the grammar refuses, for one rule"
  - "what can be verified on a grammar candidate before the build, and what cannot"
tags: [candidate, grammar, interpreter, certificate, witness, generator, entry-rule, build, regex]
date: 2026-12-15
status: current
evidence: >-
  "REGEX-PCRE2-FIDELITY ROUTED-IN-5, read ahead of the fourteenth slice (PGEN-REGEX-PCRE2-0088), beside CI mirror
  run 18. The candidate of ledger REGEX-0143 (three rules new, three rewritten) was read with the kept generator
  rust/target/routed_in_5/g5/bin/ast_pipeline_r117s: 93 forms under two profiles and two grammars through
  --interpret-parse, each beside pcre2test 10.47's answer; the trees compared (tree_differs=0); the emitted parser
  written in 23 s on one core (77,984,997 bytes against 77,457,517). The certificate on the same candidate read
  UNKNOWN for every new rule and DECLARED-WITNESS-RULE-NOT-COMMITTED for each declaration, while the interpreter
  accepted each text through the new rule: read_declared_witnesses (rust/src/ast_pipeline/grammar_wellformedness.rs)
  asks parser_registry::parse_and_cover, the parser built into the binary, which is the tree's."
reverify: "grep -n 'parse_and_cover' rust/src/ast_pipeline/grammar_wellformedness.rs | head -n 3   # the declared witness is read by the built parser"
---

# A candidate grammar is read without a build, except where a check reads the built parser

**What needs no build.** A generator binary that is already built reads any grammar file:

- a verdict and a tree, per profile: `ast_pipeline GRAMMAR.ebnf --interpret-parse FILE --interpret-parse-ast-json OUT
  --grammar-profile P` (add `--interpret-entry-rule RULE` to read from one rule);
- the emitted parser's source, to read a function or to compare sizes: the front end's raw tree
  (`--emit-raw-ast-json`), then `--generate-parser --eliminate-left-recursion`, about 23 s and 1.1 GB on one core
  for the regex grammar;
- what the generator writes for one rule: `--generate-stimuli --entry-rule RULE --count N --seed S
  --stimuli-corpus-json OUT`. Take the samples from the JSON: a sample may hold a newline, so the text output's
  lines are not samples. Read each with the interpreter from the same rule to count the ones the grammar refuses.

This is light work: it can run beside a chain or the CI mirror, where a compile and an edit of a tracked source
may not.

**What needs the build.** The certificate reads a declared witness, and counts a rule as witnessed, with the
grammar's built parser (`parser_registry::parse_and_cover`), not with the interpreter. A kept binary holds the
tree's parser. So on a candidate that adds a rule, the certificate reports that rule UNKNOWN and its declaration
"not committed", whatever the grammar says; on a candidate whose emitted parser is byte-identical to the tree's,
the certificate reads true. The stimuli gate's parseability check is the same parser. The speed is the built
parser's too.

**How to apply.**

1. Read verdicts and trees first, against the oracle's answer and against the tree's grammar, under every
   profile. Check the direction of every moved row.
2. Emit the candidate's parser and compare it with the tree's. Byte-identical: the certificate and the stimuli
   stages can be read at once. Different: they wait for the build, and the record says so.
3. Ask the generator for each changed rule itself. Run the same count on the tree's grammar as the control: some
   refused samples are the generator's own gaps and were there before.
4. A rule tagged for one profile that reads nothing is not credited by the certificate; give such a rule a
   character to read (the regex grammar's `class_open_posix_kept` and `alpha_lookbehind_colon_kept` read a `:`).
