---
id: what-a-directive-costs-a-parse-any-directive-wraps-its-rule-an-effect-is-replayed-by-every-choice-around-it
topic: performance
title: What a directive costs a parse — a rule with any directive is entered through the semantic transaction, a question asked at the end of the parse is an effect that every choice around it replays; where to put a profile tag, and what the sample generator does with a draw, a gate and a lookahead
answers:
  - "why did a check at phase final make every reference four times slower to parse"
  - "what does a @profiles tag cost a rule at parse time"
  - "which rules of a generated parser are entered through the semantic transaction"
  - "how do I narrow the default profile without slowing it down"
  - "two alternatives match the same text under one profile — which one is witnessed"
  - "the certificate says UNKNOWN for a rule I just gated with a count — why"
  - "what does @gen_predicate do to the text a rule renders"
  - "does the stimuli generator solve a lookahead"
  - "a generated sample is refused by a phase final predicate — where do I look"
  - "how do I read the generator's trace for one sample"
  - "in which order do I ask the sweep, the certificate and the timing of a candidate grammar"
tags: [performance, directives, profiles, final-phase, effects, tournament, regex, stimuli, certificate, gen_predicate, lookahead]
date: 2026-11-30
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, fourth slice (`PGEN-REGEX-PCRE2-0060`, regex release `1.1.111`). A
  candidate asked, at `phase: final`, that every numbered reference names a group that exists. It closed 52 oracle
  cells with no tree moved and certified; `regex_perf_probe` read it +8.4 % on the geomean of the oracle's 2,309
  patterns against the preserved probe of `1.1.110` (one `\1`: 158 ns before, 849 ns after), and it was not released.
  `sample` on the release probe parsing `(a)` and forty `\1`: 51 % in `with_semantic_runtime_rule_transaction`, 37 %
  in the gated rule, 10 % in `extract_delta_since_slow`. The released grammar holds the 23 cells that are forms, with
  no gate on a number. Owners of the price: `ENGINE-UNIVERSAL-SERVICES.135` and `.136`.
reverify: "grep -c 'with_semantic_runtime_rule_transaction(' generated/regex_parser.rs   # the rule functions that enter through the transaction"
---

**Ask a candidate grammar three questions, cheapest first, and write nothing until the third has answered.** The
oracle sweep (verdicts and trees) proves the parser. The certificate proves that the grammar can be written as well
as read. The timing proves the price. The candidate of this slice passed the first at once, the second on its third
build, and failed the third; its documents had been written between the second and the third.

**What a directive costs at parse time** (read in a generated parser and in a profile):

- A rule that carries a directive of any kind is entered through the semantic transaction and `memoized_call` while
  it is active: `@predicate`, `@emit_fact`, `@open_scope`, and also `@transform`, `@profiles`, `@description`,
  `@sample`. A rule whose only directive is `@gen_predicate` is not. Count them with the `reverify` command.
- A rule tagged `@profiles` for a profile that is NOT active returns at its first line: it costs nothing. A rule
  tagged for the active profile pays the transaction for the tag alone.
- A question at `phase: final` enqueues an obligation. An obligation is an effect, as a fact is: every choice
  (tournament) around the rule captures the alternatives' effects and replays the winner's. One reference under
  three choices cost 400 to 750 ns.
- A question at `phase: post` that passes leaves no effect, and a wrapped rule that fails on its first byte is cheap.

**Narrowing the default profile without slowing it down.** Write the strict form as plain rules: no gate, no tag.
Tag the `relaxed` twin. Then both are active under `relaxed`, so make them read DISJOINT texts: the twin reads
exactly what the strict form refuses. If both matched one text the first alternative would win the tie and the other
would never be witnessed by the certificate. Put a literal lookahead before a rule that has to carry a directive, so
that it is entered only where it can match.

**What the sample generator does** (`rust/src/ast_pipeline/stimuli_generator.rs`; measured on the candidate that was
not released):

- `@gen_predicate: { name: fact_count_at_least, args: [K, $ref] }` (and `has_fact(K, $ref)`) replaces the WHOLE
  render of its rule by a drawn value: an integer in 1..count(K), or the name of a live fact. It belongs on a rule
  whose whole text is that value; on a rule with a backslash or a sign in front, the prefix is lost.
- A parse-side `fact_count_at_least(K, $ref)` of any phase makes the generator prune the rule while count(K) is 0,
  and draws nothing: a number above the count is still written. To witness such a rule the certificate writes it
  once to capture the value, then again after that many producers; a drawn child has an empty pool in the first
  writing, and the rule stays `UNKNOWN`. `@gen_predicate: { …, args: [K, 1] }`, a literal threshold, plans one
  producer and draws nothing.
- A lookahead renders as nothing. `&"-" sign? digits` cannot be written by the generator: write the sign as a
  literal. An optional element behind `!digit` will be written with digits.
- A check on one reading can refuse what another rule writes. The check on `\N` refused `\5` where no group 5
  stood; the rule that wrote it was the short octal escape, which the parser reads as a backreference when the
  digit stands alone. Read the generator's trace for the refused sample:
  `ast_pipeline G --generate-stimuli --count 40 --seed 0 --verbosity debug 2>&1 | grep -a "🎲"`, cut at
  `Generating sample`, keep the block whose last line has the sample's length. Filter in the pipe: a trace file of
  the same run holds the grammar's own parse and was 1.8 GB.
