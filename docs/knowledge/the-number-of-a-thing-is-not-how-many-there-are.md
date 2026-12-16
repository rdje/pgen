---
id: the-number-of-a-thing-is-not-how-many-there-are
topic: engine
title: The number of a thing is not how many there are — a grammar whose alternatives number alike emits markers of a numbering region, and asks the number in force
answers:
  - "how does a PGEN grammar ask for the number of the last capturing group when a branch reset shares numbers between its alternatives"
  - "what is the difference between fact_count_at_least and fact_number_at_least"
  - "how does a grammar check a forward relative reference such as (?+1) or \\g{+2}, N more than here"
  - "what is a numbering region, and what do the facts named open, next and close do"
  - "why is a two-digit \\10 after a branch reset an octal escape and not a back reference"
  - "why must a question that reads the store when its obligation is registered count as a store read"
tags: [semantic-store, predicates, regex, pcre2, memo, engine-universal-services]
date: 2026-12-15
status: current
evidence: "ENGINE-UNIVERSAL-SERVICES.135, parts 2 and 3 (PGEN-REGEX-PCRE2-0098, regex release 1.1.119, ledger REGEX-0125, REGEX-0163, REGEX-0164). On the kept probe of release 1.1.118 the default profile accepts (?|(a)|(b))\\2, (?n)(a)\\1 and (a)(?+1), where pcre2test 10.47 answers error 115; release 1.1.119 refuses them, and reads 88 texts around a branch reset and 104 around +N as PCRE2 does. No text of 6,882 that PCRE2 compiles is newly refused."
reverify: "grep -q 'fn fact_number' rust/src/ast_pipeline/semantic_runtime.rs && grep -q 'sem_fact_number_from_here' rust/src/parse_harness_semantic_suite.rs && grep -q 'kind: regex_group_numbering, name: next' grammars/regex.ebnf"
---

**The fact.** `fact_count_at_least(kind, N)` says how many facts of a kind stand in the store. A reference by number asks another
thing: the number the last one has. The two part where a language lets alternatives share their numbers. PCRE2 does, in a
branch reset: in `(?|(a)|(b))(c)` the groups are 1, 1 and 2.

**How a grammar says it.** It emits a fact of a kind of its own when the region opens (`open`), at each further alternative
(`next`) and when it closes (`close`), and asks `fact_number_at_least(kind, N, region_kind)`. "N more than here, by the end of the
text" is `fact_number_from_here_at_least(kind, N, region_kind)` at `phase: final`. The platform book, *The semantic store*, works
through a small grammar; the specification is `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md`, *The Number of a Fact*.

**Why it is derived and not stored.** The number is read from the order of the facts. They already roll back with an abandoned
reading and come back with a replayed one, so the number does too. A counter in the state would need a place in every
checkpoint and every delta.

**The trap in "from here".** The number at the rule is read when the obligation is registered, and not when it is judged. A
memoized success that held an obligation used to be safe to replay anywhere, because registering one read nothing. This one
reads the store, so it counts as a predicate evaluation and stamps every memo entry around it. Without that, a reference
read once and replayed where another number is in force would carry the old sum.

**The trap in the markers.** They are read by name. A misspelt one would move no number, and the question would silently be a
plain count. The compiler refuses any name but the three, and the well-formedness pass refuses a region kind nothing emits.
