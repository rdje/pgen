---
id: a-registry-that-is-constant-for-a-grammar-is-shared-by-pointer-not-copied-per-parse
topic: performance
title: A registry that is constant for a grammar is shared by pointer — a generated parser is constructed for each parse, so whatever its constructor and its reset copy is paid by every parse
answers:
  - "does declaring a @predicate_def cost every parse"
  - "does a visibility lexical fact kind cost a grammar that never queries it"
  - "why did every regex pattern read 23 percent slower with one composed predicate declared"
  - "how do I change what a generated parser's call does without moving the generated parser"
  - "a struct holds a cache derived from its own fields — how do I keep equality honest"
  - "the compiler says a test function is never used — what happened"
  - "how do I price a per-parse path whose registry is empty for every shipped grammar"
tags: [performance, semantic-runtime, predicate_def, lexical, per-parse, registry, generated-parser, tests]
date: 2026-12-01
status: current
evidence: >-
  `ENGINE-UNIVERSAL-SERVICES.134` (`PGEN-ENGINE-UNIVERSAL-SERVICES-0215`). The regex grammar of release `1.1.111` with one unused
  `@predicate_def:` and one unused lexical kind: +25.9 % on the PCRE2 oracle's 2,309 patterns before the repair,
  -0.45 % after, each against the released probe. The repair is in `rust/src/ast_pipeline/semantic_runtime.rs` alone.
reverify: "cd rust && cargo test --offline --features generated_parsers --lib the_predicate_registry_and_the_lexical_kinds_are_shared_between_parses   # the pointer is kept through a construction and a reset"
---

**A generated parser is constructed for each parse.** Its constructor and its per-parse reset run once per input,
so anything they copy is a fixed price on every parse, whatever the input holds.

**What is constant for a grammar is built once.** A grammar's composed predicates and its lexical kinds do not change
between parses. The compiled annotations hold each behind one pointer, built on first use; a state stores the
pointer; the reset keeps it when it is the same one.

**Price a per-parse path with its registry not empty.** The copies cost nothing while every shipped grammar declared
no composed predicate, and so no timing saw them. The first candidate that declared one read 23 % slower on every
pattern. A unit test now holds the pointer through a construction and a reset.

**Keep the emitted call, change what it returns.** The three calls keep their names and their text in every
generated parser; only the types behind them changed. No generated file moved, and no family owed a new reading.

**A derived cache stays out of equality.** The shared copy sits beside the map it is built from, in a wrapper whose
comparison is always true: two equal sets of annotations stay equal whether or not one has built its copy.

**A test without its attribute is a function nobody calls.** The compiler reports it as "never used". Read those
warnings in a test module: one of them was a test of the function this leaf repaired.
