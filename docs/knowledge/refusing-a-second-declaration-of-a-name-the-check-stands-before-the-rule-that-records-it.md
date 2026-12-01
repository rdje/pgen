---
id: refusing-a-second-declaration-of-a-name-the-check-stands-before-the-rule-that-records-it
topic: grammar-authoring
title: Refusing a second declaration of a name — the check stands on a rule read before the one that records the name, the name is recorded where the construct opens, the exemptions are facts, and the check has a price per declaration
answers:
  - "how do I refuse a duplicate name in a grammar"
  - "my duplicate check refuses the first declaration too — why"
  - "a nested construct with its parent's name passes the duplicate check — why"
  - "which predicates may a @predicate_def body hold"
  - "how do I say a construct is open around this point inside a composed predicate"
  - "my predicate blocks everything and prints nothing — what do I check first"
  - "dollar text does not resolve in a predicate argument — what does"
  - "may a release refuse only part of what the reference tool refuses"
  - "what does a check on every named group cost the regex parser"
tags: [grammar-authoring, predicates, predicate_def, lexical, emit_fact, duplicates, regex, pcre2, performance]
date: 2026-12-01
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, fifth slice (`PGEN-REGEX-PCRE2-0062`): two groups of one name (PCRE2's error 143). The
  sixth candidate closes 37 of the oracle's 42 rows with no tree moved and nothing valid refused, and costs a named
  group 333 ns more (+26 %); it was set aside on its timing.
reverify: "printf '/(?<a>x)(?<a>y)/\n' | pcre2test   # PCRE2 prints 'Failed: error 143'; regex release 1.1.111 accepts the same text"
---

**The check stands before the record.** A rule that emits a fact for its name and also asks whether the name exists
sees its own fact. Put the question on a rule read just before and the record on the construct's open marker.

**Record the name where the construct opens.** Recorded when the construct is complete, the name is unknown to
everything inside it: a group nested in a group of its own name passed.

**Exemptions are facts.** A composed body may hold `has_fact`, `fact_attribute_equals`, `fact_count_at_least` and
`resolve_path`. "The name is free" is `!has_fact(kind, $n)`; "a construct is open around this point" is a lexical
fact the construct emits into a scope of its own; "an option was written" is a fact the option's rule leaves.

**An argument that does not resolve blocks, silently.** On a rule that passes another rule's value on, `$text` did
not resolve at `phase: post`; `$1` did. When a gate refuses everything, vary one thing at a time on the smallest
texts: each term of the body alone, another spelling of the argument, a built-in in the gate's place.

**A subset of the reference's refusals refuses nothing valid.** The rows left stay in the table with their reason.

**The check has a price per declaration.** A rule that carries a directive is entered through the semantic
transaction. One such rule per named group cost 333 ns where the group cost 1,292 (measured on a release probe).
Price the form on tiny patterns before the build cycle; the engine leaf that owns the price is
`ENGINE-UNIVERSAL-SERVICES.136`.
