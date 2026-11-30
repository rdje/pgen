---
id: a-flat-array-from-structured-rules-what-the-spread-operators-splice
topic: grammar-authoring
title: A flat array from structured rules — what the return annotation's `*` and `**` splice, what they nest, and why the stimuli generator needs the structure on the parsing path
answers:
  - "how do I return a flat array from a rule that calls other rules"
  - "why does my return annotation nest a child rule's array instead of splicing it"
  - "what does the flatten-spread ** unwrap and what does it leave nested"
  - "can a return annotation hold two ** spreads"
  - "how do I join two parts of variable length into one flat array"
  - "why is my flat-array grammar quadratic in the length of its input"
  - "a comment in the grammar says a form does not compile — do I design around it"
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
  `(?[i\b[]])`. The splicing rules below were read on the interpreter and then built: regex release `1.1.109`
  (`PGEN-REGEX-PCRE2-0058`) is written with them, its generated parser gives the trees of `1.1.108` on all 1,906
  oracle patterns accepted before and after, and its certificate is full with `sample_parse_failures=0`. A form
  with one `**` per array and a chain of continuations was built first and read 800 operands in 5.4 ms; with two
  `**` in one array (`ENGINE-UNIVERSAL-SERVICES.130`) the same class reads in 0.10 ms.
reverify: "python3 docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/shape_harness.py OLD.ebnf NEW.ebnf docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/edge_cases.txt   # trees_moved=0 is the reading that matters"
---

**The task.** A consumer reads a flat array (the body of the regex extended class: strings, escape objects and
bracket pairs in source order). The language behind it is structured: operands, operators, parentheses. The rules
must be structured, and the array must stay flat.

**What splices, measured on the interpreter.** `X` is a child rule; "array" is what its `->` returns.

| form in the parent | result |
|---|---|
| `X* … -> [.., $n**, ..]`, `X` returns a flat array | spliced: the elements of every iteration, flat |
| `X{1,1} … -> [.., $n**, ..]`, the same with exactly one iteration | spliced; an iteration that consumes nothing fails |
| `( A B C )* … -> [$n**]` | each iteration's sequence inlined one level; a repetition inside it stays an array |
| `Y* … -> [.., $n*, ..]`, `Y` returns one value | spread: one element per iteration |
| `X … -> [.., $n*, ..]` or `$n**`, a direct reference | not spliced: the child's array is one nested element |
| `( X )` or `X?` with `$n**` | not spliced |
| two or more `**` in one array | each spliced, in order (since `ENGINE-UNIVERSAL-SERVICES.130`, 2026-11-23; until then the generated parser did not compile: two helper items of one name in one block, E0428) |

**So the recipe is:** every rule returns a flat array; a parent holds its own tokens inline and splices each child
position that is a repetition (`X*`, `X+`, `X{1,1}`) of an array-returning rule. A value that must stay one
element (a bracket pair) is returned as a single value, not as an array to splice. An iteration that matches the
empty string is refused, so a rule spliced with `{1,1}` must consume something.

**Join two parts of variable length in one rule, with two `**`.** The regex extended class:

```ebnf
ecx_body = ecx_pre* ecx_simple ecx_tail* ecx_skip*                       -> [$1*, $2, $3**, $4*]
         | ecx_pre* &"(" ecx_open ecx_body{1,1} ecx_close ecx_tail* ecx_skip*   -> [$1*, $3, $4**, $5, $6**, $7*]
```

**Do not join them with a chain.** With one `**` per array the second part can only be reached by passing "the
rest" to a next rule that returns it flat, `rest{1,1}`, and so on down the input. Every step of such a chain
copies everything after it: the time grows with the square of the length. Measured on the regex grammar: 800
operands in 5.4 ms with the chain, 0.10 ms with the rule above.

**A rule that splices itself copies once per level.** `ecx_body{1,1}` inside parentheses copies the inner array
into the outer one, so n nested levels cost n copies of what they hold. Where the language bounds the depth
(PCRE2: 15 levels) that is a constant; where it does not, it is the square again. State the language's bound in
the grammar: `docs/knowledge/a-nesting-bound-is-a-count-of-open-scopes-no-rule-per-depth.md`.

**Why not refuse with a lookahead and keep the old rules.** That form keeps every tree by construction, and it was
exact against PCRE2. It fails on the generator. The stimuli generator writes a sample from the rules on the parsing
path; it does not read lookaheads. With the free run still on the path, it drew `(?[])`, and the lookahead refused
the draw: a sample the real parser rejects. A grammar is certified with `UNKNOWN=0` and `sample_parse_failures=0`.
No annotation makes a free run's draws valid: `@branch_policy` orders alternatives, `@gen_predicate` is a store gate,
and a rule's `@sample` stands down when a probe descends through that rule.

**A gated alternative must be a gated rule.** An alternative whose only gate is a lookahead of a rule gated to
another profile is still drawn by the generator under this profile, for the same reason. Put the alternative's whole
text in a rule that carries `@profiles`.

**Four things the build added** (regex `1.1.109`):

- **Write exactly-one as `{1,1}`, not `{1}`.** The dual-run envelope projects the range form of a bounded
  quantifier alone; each rule that used `{1}` cost one row of that gate's ceiling.
- **No spread on an optional.** `"^"? … -> [.., $2*, ..]` demotes the rule from the value-only build, and a
  demoted rule node-locks every rule it references: a hot rule elsewhere lost its fast build. Split the
  alternatives by the optional's presence. `ast_pipeline <raw.json> --report-fusibility-census
  --fusibility-census-json F` prints the partition; F names each demoted rule with its reason.
- **No nested array that holds a spread.** The generated meta-parser refuses it; return the inner array from a
  helper rule.
- **A limit recorded in a comment is a claim to measure again.** The grammar's own comment said two `**` in one
  array do not compile. That was true and it was three lines of the code generator, not a property of the
  annotation language: the interpreter read the form. Ask the interpreter, then read the emitter, before
  designing a grammar around an error message.

**The instrument.** `ast_pipeline GRAMMAR --interpret-parse FILE --interpret-parse-ast-json OUT` writes the typed
tree the grammar's annotations build, with no generation and no build. Compare it under the released grammar and
under the candidate, pattern by pattern, before anything is compiled; `shape_harness.py` does that and asks
`pcre2test` for the verdict beside it.
