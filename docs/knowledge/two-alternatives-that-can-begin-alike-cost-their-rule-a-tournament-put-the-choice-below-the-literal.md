---
id: two-alternatives-that-can-begin-alike-cost-their-rule-a-tournament-put-the-choice-below-the-literal
topic: performance
title: Two alternatives that can begin alike cost their rule a tournament — the generated parser chooses on the first byte only when every alternative begins differently, so a new form goes into a rule below the letter or the literal that tells its case
answers:
  - "I added an alternative to a rule and every text the rule reads got slower — why"
  - "when does a generated parser choose between alternatives on the first byte"
  - "how do I add a profile-specific form without slowing the common path"
  - "a strict rule and its relaxed twin both accept one letter — what does that cost"
  - "how do I read what a grammar edit costs before building a release probe"
  - "can I generate a candidate grammar's parser without touching the tree or running cargo"
  - "a literal guard before a new alternative did not make it free — why"
  - "why is a rule no longer inlined into its caller after I added a small rule below it"
  - "a profile-tagged rule references a hot rule — what does that do to the generated parser"
  - "can a negative lookahead over a profile-tagged rule switch a guard off under one profile"
  - "how do I read the generator's plan for a grammar without generating a parser"
tags: [performance, grammar, generated-parser, dispatch, first-byte, tournament, profiles, regex, twins, inline, census]
date: 2026-12-01
status: current
evidence: >-
  `PGEN-REGEX-PCRE2-0063` (regex `1.1.112`). With `N` in both lists of letters (the fifth candidate), `parse_simple_escape_letter` is 713 lines with no choice on the first byte, a tournament of the two lists for every shorthand (8 checkpoints); in this release it chooses on the first byte again and the arm of `N` alone holds a tournament. With a third alternative in `modifier_spec` (the fourth candidate), `parse_modifier_spec` is 1,456 lines with no choice on the first byte; in this release it is the function of `1.1.111` (376 lines, no checkpoint), and its arm of `^` calls the reset's rule.
  Measured on release probes: forty `(?i)` 9.5 µs to 12.4 with the third alternative in `modifier_spec`, forty
  conditionals 20.8 µs to 25.7 with `conditional` as a choice of three.
reverify: "grep -c 'match parser.input.as_bytes()\\[parse_start\\]' generated/regex_parser.rs   # the rules that choose on the first byte; read `parse_modifier_spec` and `parse_simple_escape_letter` for the arms"
---

**The generated parser has two ways to read a rule with alternatives.** When every alternative begins with a
different byte it reads the next byte and enters the one alternative that can begin with it. When two alternatives
can begin alike, it runs them all as a tournament: a checkpoint, each alternative tried, its effects taken out as
a delta, the longest kept and replayed. The second way costs every text the rule reads, also the texts only one
alternative could ever match.

**One shared first byte anywhere is enough.** A rule of two alternatives that began differently lost its choice
when a third began like the first. A literal guard (`&"…"`) in front of the new alternative does not give it
back: the choice is made on what the alternatives CAN begin with, and the guard begins with the same byte.

**A strict rule and its relaxed twin must not share a letter.** Two lists of letters tagged for two profiles are
chosen between on the first byte. One letter that stands in both, with a different form in each, makes every
letter go through the tournament.

**Put the choice below the byte that tells the case.** The letter that has two forms gets a rule of its own, a
third alternative that begins with that letter alone, with its two forms inside. The form that follows a literal
goes into a rule entered after the literal. The common path stays the path it was, and only the text that holds
the letter or the literal pays for the choice.

**Read the cost in the emitted code before building anything.** The generator can be run on a candidate grammar
into a scratch directory, with binaries already built, in half a minute and one core:
`rust/target/ebnf_frontend_build/debug/ast_pipeline G.ebnf --emit-raw-ast-json OUT/g.json`, then
`rust/target/debug/ast_pipeline --generate-parser --eliminate-left-recursion OUT/g.json -o OUT/parser.rs`. In the
function of the rule, look for `match parser.input.as_bytes()[parse_start]` and for where the first checkpoint
stands: under one arm, or around everything.

**Three more ways a small form changes the whole parser, each read in the census.**
`ast_pipeline G.ebnf --report-fusibility-census --fusibility-census-json OUT.json` prints the generator's plan.

1. *A rule read inline counts in its caller's weight.* `INLINE-DECISIONS` inlines a rule whose weight, with the
   rules read inline in it, is at most 12 nodes. A new rule of three nodes read inline two levels down took
   `inline_modifiers` from 11 to 14, and `atom` called it where it had read it inline. A rule that carries a
   `@profiles` tag stays a call and weighs nothing in its caller.
2. *A tagged rule that names a rule makes it an entry point.* A rule with a `@profiles` tag is outside the fused
   region. Each rule it names is entered from outside, and is built as a node wherever it is read
   (`DIRECT-VALUE-PLAN: … node_locked`). Let a tagged form read ONE rule with no tag, written for it, and let that
   rule name the hot ones.
3. *A negative lookahead over a tagged rule does not follow the profile.* The engine reads it with the gate open
   (`ENGINE-UNIVERSAL-SERVICES.46`), and a grammar that has one pays a test in `memoized_call`. A profile is told
   by which tagged ALTERNATIVE is read, never by a lookahead.

**The check that holds it all:** diff the functions of the candidate's parser against the release's, name by
name. The functions that differ should be the rules one meant to change.

**What the engine could do** is `ENGINE-UNIVERSAL-SERVICES.136`, its third need: choose on the first byte among
the alternatives that can begin with it, and run a tournament only among those that share it.
