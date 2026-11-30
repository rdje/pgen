---
id: a-nesting-bound-is-a-count-of-open-scopes-no-rule-per-depth
topic: grammar-authoring
title: A nesting bound is a count of open scopes — an opener that opens a scope and is gated by `scope_kind_depth_below`, a closer that closes it; no rule per depth, no fact, and what the two forms tried before it cost
answers:
  - "how do I bound how deep a rule may nest"
  - "how do I refuse more than N nested levels of a construct"
  - "does PGEN have a depth or recursion limit a grammar can state"
  - "how do I count the open scopes of one kind"
  - "how do I negate fact_count_at_least"
  - "should I write one rule per nesting depth"
  - "my gate holds on the interpreter and not in the generated parser — where do I look"
  - "does a generated parser evaluate a @predicate_def"
  - "what does a composed predicate cost per parse"
  - "the engine seems to lack a condition I need — what do I read before opening a leaf"
  - "what are the semantic suite cases sem_scope_kind_depth, sem_nesting_bound and sem_composed_predicate"
tags: [semantic-store, scopes, scope-depth, predicate-def, lexical-visibility, nesting, depth, regex, grammar-authoring, generated-parser, interpreter, performance, prior-art]
date: 2026-11-23
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, third slice (`PGEN-REGEX-PCRE2-0059`, regex `1.1.110`) and
  `ENGINE-UNIVERSAL-SERVICES.133`. PCRE2 nests no more than 15 levels inside an extended class `(?[ … ])`. Three forms
  of the bound were built. One pair of rules per depth: exact, every pattern about 1 % slower. A count of lexical facts
  behind a composed predicate: 48 of 48 depth cases on the interpreter and 35 of 48 through the generated parser, which
  had never been given a `@predicate_def`; with that repaired, exact, and `pooled_delta_pct=+23.434` on the PCRE2
  oracle's 2,309 patterns. A count of open scopes with a new built-in: exact in both readers, every tree unchanged,
  and the timing in the release's record.
reverify: "make -C rust SHELL=/bin/bash parse_harness_semantic_gate   # the semantic suite with sem_scope_kind_depth, sem_nesting_bound and sem_composed_predicate: the interpreter and the generated parser held to each other"
---

**The idiom.**

```ebnf
program := item+
item := "a" | opener item+ closer
@predicate: { name: scope_kind_depth_below, args: [group, 3], phase: pre }
@open_scope: { kind: group }
opener := "("
@close_scope: { kind: group }
closer := ")"
```

- The opener and the closer are **marker rules**: a directive's effect fires after its rule, so the scope must open
  on a rule that is only the opening token.
- The gate is asked **before** the opener's text is read (`phase: pre`), so it counts the scopes open around it.
  `(((a)))` is accepted, the fourth `(` of `((((a))))` is refused, and `(a)(a)(a)(a)` is accepted: a closed scope is
  not counted.
- The kind is the construct's own, so nothing outside it enters the count.
- A second rule that takes a level too carries the same gate and opens no scope (the regex grammar: the `[` of a
  nested class).
- The markers return their own text (`-> $1` where the parent builds an array), so no tree moves.
- `scope_kind_depth_at_least(kind, N)` is the other direction ("only inside at least N").

**What the two other forms cost, measured on the regex grammar.**

- *One rule per depth.* Exact. Every rule costs every parse, entered or not: the generated parser builds structures
  sized by the rule count for each parse. Thirty more rules were part of a form that read every pattern about 1 %
  slower.
- *A count of lexical facts behind a composed predicate* (`@emit_fact` of a `visibility: lexical` kind on the
  opener, `@predicate_def … "!fact_count_at_least(level, N)"`). Exact. A grammar that declares a composed predicate
  has its registry copied for each parse: 23 % on every pattern, whatever it held (`ENGINE-UNIVERSAL-SERVICES.134`,
  parked). A gate at `phase: post` sees the rule's own emission, so its bound is one more than at `phase: pre`.

**A generated parser carries a composed predicate since `ENGINE-UNIVERSAL-SERVICES.133`.** Before it the code
generator wrote none: the interpreter refused the fourth level and the generated parser accepted any depth, because
an undefined gate is undetermined and does not block. If a gate holds on the interpreter and not in the generated
parser, look for the directive in the generated file (`grep -n "<name>" generated/<grammar>_parser.rs`) before
looking at the grammar.

**Read three things, not one.** The interpreter against the reference; the generated parser against the reference,
on the same list, with its own count in the summary line; and the timing, on the oracle and on a table of one
construct at several sizes, before the battery. Each of the three refused a form here that the other two had passed.

**Before asking the engine for a condition.** List what it has:
`grep -n '^            "[a-z_]*" => {' rust/src/ast_pipeline/semantic_runtime.rs` prints the predicate names (from
`current_scope_is` to `content_kind_is`, among other match arms); the table `SEMANTIC_CASES` in
`rust/src/parse_harness_semantic_suite.rs` holds one small grammar per construct; the platform book's *The semantic
store* explains each. Then write the smallest grammar that would need the condition and ask the interpreter
(`ast_pipeline G.ebnf --interpret-parse FILE`).
