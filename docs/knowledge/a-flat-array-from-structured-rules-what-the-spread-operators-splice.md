---
id: a-flat-array-from-structured-rules-what-the-spread-operators-splice
topic: grammar-authoring
title: A flat array from structured rules — what the return annotation's `*` and `**` splice, what they nest, and why the stimuli generator needs the structure on the parsing path
answers:
  - "how do I return a flat array from a rule that calls other rules"
  - "why does my return annotation nest a child rule's array instead of splicing it"
  - "what does the flatten-spread ** unwrap and what does it leave nested"
  - "can a return annotation hold two ** spreads"
  - "how do I splice exactly one child rule's array into the parent's array"
  - "does PGEN's grammar language have an exact-count repetition like X{1}"
  - "my grammar refuses with a lookahead and the certificate shows sample_parse_failures — why"
  - "does the stimuli generator read lookaheads"
  - "why does the generator draw an alternative whose lookahead is gated to another profile"
  - "how do I compare the trees of two grammars without building a parser"
tags: [return-annotation, spread, flatten-spread, splice, exact-count, generator, lookahead, certificate, sample-parse-failures, tree-shape, interpreter, regex]
date: 2026-11-23
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, second slice (the extended class), 2026-11-23, before any release.
  Ten scratch variants of `grammars/regex.ebnf` were read with
  `docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/shape_harness.py` (the grammar interpreter, typed trees
  compared with the released grammar's). A candidate that refused by lookahead was built: `UNKNOWN=0` and
  `sample_parse_failures=1` at seeds 0 and 7 under the default profile; the refused samples held `(?[])` and
  `(?[i\b[]])`. The splicing rules below are the interpreter's; the code generator accepted the forms that worked and
  the stimuli generator drew from them, but no generated parser has been built on them yet.
reverify: "python3 docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/shape_harness.py OLD.ebnf NEW.ebnf docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/edge_cases.txt   # trees_moved=0 is the reading that matters"
---

**The task.** A consumer reads a flat array (the body of the regex extended class: strings, escape objects and
bracket pairs in source order). The language behind it is structured: operands, operators, parentheses. The rules
must be structured, and the array must stay flat.

**What splices, measured on the interpreter.** `X` is a child rule; "array" is what its `->` returns.

| form in the parent | result |
|---|---|
| `X* … -> [.., $n**, ..]`, `X` returns a flat array | spliced: the elements of every iteration, flat |
| `X{1} … -> [.., $n**, ..]`, the same with exactly one iteration | spliced; an iteration that consumes nothing fails |
| `( A B C )* … -> [$n**]` | each iteration's sequence inlined one level; a repetition inside it stays an array |
| `Y* … -> [.., $n*, ..]`, `Y` returns one value | spread: one element per iteration |
| `X … -> [.., $n*, ..]` or `$n**`, a direct reference | not spliced: the child's array is one nested element |
| `( X )` or `X?` with `$n**` | not spliced |
| two `**` in one array | refused by the code generator (two helpers of one name; the grammar's comment at `entry_concatenation`) |

**So the recipe is:** every rule returns a flat array; a parent holds its own tokens inline and splices at most one
child position, which is a repetition (`X*`, `X+`, `X{1}`) of an array-returning rule. A value that must stay one
element (a bracket pair) is returned as a single value, not as an array to splice. Where a rule must continue with
exactly one more rule (a right-recursive chain, a closing parenthesis and what follows it), write the continuation
`X{1}` and give the parent a second alternative without it for the case where nothing follows: an iteration that
matches the empty string is refused.

**Why not refuse with a lookahead and keep the old rules.** That form keeps every tree by construction, and it was
exact against PCRE2. It fails on the generator. The stimuli generator writes a sample from the rules on the parsing
path; it does not read lookaheads. With the free run still on the path, it drew `(?[])`, and the lookahead refused
the draw: a sample the real parser rejects. A grammar is certified with `UNKNOWN=0` and `sample_parse_failures=0`.
No annotation makes a free run's draws valid: `@branch_policy` orders alternatives, `@gen_predicate` is a store gate,
and a rule's `@sample` stands down when a probe descends through that rule.

**A gated alternative must be a gated rule.** An alternative whose only gate is a lookahead of a rule gated to
another profile is still drawn by the generator under this profile, for the same reason. Put the alternative's whole
text in a rule that carries `@profiles`.

**The instrument.** `ast_pipeline GRAMMAR --interpret-parse FILE --interpret-parse-ast-json OUT` writes the typed
tree the grammar's annotations build, with no generation and no build. Compare it under the released grammar and
under the candidate, pattern by pattern, before anything is compiled; `shape_harness.py` does that and asks
`pcre2test` for the verdict beside it.
