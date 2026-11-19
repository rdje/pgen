---
id: a-rule-method-that-fails-is-put-back-by-its-caller
topic: engine
title: A rule method that fails is put back by its caller — a consumer outside the grammar has none and calls speculate; and one parser runs one whole parse
answers:
  - "why is the parser's cursor wrong after a rule method failed"
  - "does parse_<rule> restore the position when it fails"
  - "how do I try one rule of a generated parser and go on if it does not match"
  - "why does a semantic fact survive a rule that failed"
  - "why does coverage count a rule that nothing accepted"
  - "what is speculate, what is position() on a generated parser"
  - "should a rule method restore itself on failure"
  - "can I call parse() twice on the same parser"
  - "why did the second parse return Backtrack at position N"
tags: [engine, generated-parser, consumer, rollback, semantic-store, coverage]
date: 2026-11-12
provenance: ENGINE-UNIVERSAL-SERVICES.121 L5 and .126 (PGEN-ENGINE-UNIVERSAL-SERVICES-0213); found by SVPP-EXPANSION.9.3(d) part 3 slice B (PGEN-SVPP-EXPANSION-0073)
reverify: "scripts/engine_mini_tree.sh build && scripts/engine_mini_tree.sh test parse_harness_driven_entry_suite -- --nocapture   # nine DRIVEN-ENTRY: lines, each speculative half reads cursor=0 facts=0 covered=[]; 54 PARSER-REUSE: lines, each second= reads the named refusal"
---

# A rule method that fails is put back by its caller

**The fact.** A generated parser's rule method, `parse_<rule>()`, does not restore anything when it fails. Inside a
grammar every alternative, option, repetition and lookahead runs its attempt under the emitted `try_parse`, which
restores the cursor, the recursion guard's stacks, the coverage stack and the semantic checkpoint. So the caller
undoes a failed rule. A consumer that calls a rule method from outside the grammar is not such a caller.

**What a failed direct call leaves** (measured, three grammars, three set-ups of the parser): the cursor past what
the rule read (3, 12 and 7 bytes in), any fact a sub-rule emitted before the failure (1 in the grammar that emits
one), and the failed rules on the coverage stack. The rule method called next then reads from the wrong byte.

**What to call.** `parser.speculate(|p| p.parse_<rule>())` runs the rule under the same `try_parse`. On `Err` the
parser stands as it stood, and the error is the rule's own. `parser.position()` returns the cursor. What a failed
alternative keeps, a failed speculative entry keeps: `furthest_position`, the call counters, the memo.

**Why the rule methods were not made to restore themselves.** The cursor alone would leave the fact and the coverage
entries. All of it needs a semantic checkpoint at every rule entry of every parse, for a caller the grammar's own
callers already are. That is a cost on a path that does not ask for the capability, and it was refused.

**How the symptom looked before the cause was known.** The SystemVerilog expander called optional rules to find out
whether they matched. 3,112 of 35,299 conditionals were still re-read and 814 texts given up, with every output
identical. The rows were directives followed by white space: the optional rule read the space, failed, and left the
cursor past it.

**The instrument.** `pgen::parse_harness::compile_and_drive` drives rule methods on one parser of any grammar and
reads the parser after each call (`TOOLBOX.md` §1.4b).

**A neighbour, closed in the same commit.** A second whole parse (`parse`, `parse_from`, `parse_full`,
`parse_full_from`) on one parser used to start where the first left the cursor, and refused a text the first had
accepted (`Ok((0, 2))`, then `Backtrack at position 2`). It is now refused by name, before anything is reset
(`ENGINE-UNIVERSAL-SERVICES.126`). One parser, one whole parse: build a new parser to parse again.
