---
id: a-narrowing-with-an-opt-out-profile-gate-a-positive-alternative-and-give-the-gate-the-other-profile
topic: grammar-authoring
title: Narrowing a default profile while another profile keeps the old reading — the profile choice is a positive lookahead of a gated rule that references nothing, timed before the long gates, and a gate runs under the other profile
answers:
  - "how do I make the default profile stricter and keep the old reading under another profile"
  - "why is my negative lookahead still enforced under the profile that should not have it"
  - "does @profiles work on a rule that is used inside a negative lookahead"
  - "a relaxed-only rule shows UNKNOWN in the certificate — how do I get it certified"
  - "why does @sample on a rule not make the certificate witness it"
  - "my grammar change made the parser slower and every gate is green — where do I look"
  - "what does a profile-gated rule cost the rules it references"
  - "why is a rule entered through its parse_ method from inside the fused graph"
  - "which gate runs the regex grammar under the relaxed profile"
  - "my new rule added rows to the dual-run envelope differential — do I raise the ceiling"
tags: [profiles, relaxed, negative-lookahead, positive-lookahead, certificate, proof, fused-graph, sub-root, performance, opt-out, regex, pcre2, dual-run, narrowing]
date: 2026-11-23
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3 (`PGEN-REGEX-PCRE2-0055`, regex release `1.1.108`). PCRE2 refuses
  `[:x:]` where a class would open (error 112); the default profile had to refuse it and `relaxed` had to keep it.
  Form 1 gated the guard's rule to `pcre2`: `[:x:]` stayed refused under `relaxed`. Form 2 added a `relaxed`-only
  rule that parsed the class body: every gate green, +12.76 % on the 506 oracle patterns that hold a class; thirteen
  `cascade_build_value_class_*` functions had become node-building ones. Form 3, a guard rule with a `relaxed`-only
  alternative that consumes nothing: certificate under `relaxed` `UNKNOWN=1`. Form 4, the gated rule read in a
  positive lookahead and referencing the token scan: certified, every gate green, +6.55 % on the same patterns; the
  scan was entered through its full-frame method at every class open. Form 5, a gated rule that references nothing:
  `total=278 proof=11 witness=267 UNKNOWN=0 fully_certified=true` under `relaxed`, no generated function of the previous release gone, +0.28 % pooled and +0.74 % on the patterns that hold a class.
reverify: "rust/target/debug/ast_pipeline grammars/regex.ebnf --report-certificate-coverage --count 40 --seed 0 --grammar-profile relaxed   # UNKNOWN=0 fully_certified=true; and the oracle gate prints REGEX-ORACLE-RELAXED: OK … refused_by_relaxed_alone=0"
---

**The task.** A release makes the default profile refuse what the reference refuses. Consumers that held such
patterns need time, so another profile keeps the old reading, with the old tree. The form that held:

```ebnf
char_class = …
           | "[" !class_bracket_token_tail !class_posix_token_tail class_body_nonempty_nocaret "]"  -> {… body: $4}
           | "[" &class_posix_token_tail &class_open_posix_kept class_body_nonempty_nocaret "]"    -> {… body: $4}

@profiles: ["relaxed"]
class_open_posix_kept = ":" -> true
```

The third alternative refuses where the scan finds a token. The fourth reads the class exactly there, and passes
under `relaxed` alone.

**Six rules, each learned by a failure.**

1. **The profile choice cannot sit inside a negative lookahead.** The engine evaluates `!rule` with profile gates
   off, on purpose: otherwise a gated-away rule would make `!rule` succeed and the narrower profile would accept
   more (`ENGINE-UNIVERSAL-SERVICES.46` (c)). A positive lookahead keeps the gate: `&rule` fails where `rule` is
   gated away.
2. **A gated rule references nothing it does not own.** A rule gated to a profile is outside the generator's fused
   graph. Each rule it references becomes an entry point of the graph: it is entered through its full-frame
   `parse_<rule>()` method even from inside the graph, and it loses its value-only build (the direct-value partition
   in `rust/src/ast_pipeline/ast_based_generator/cascade.rs`). That cost falls on EVERY profile. Let the gated rule
   read a literal that a lookahead before it has already proved.
3. **A rule read in lookaheads only is proved, not witnessed.** The generator does not steer text towards a
   lookahead, so a profile-only rule on the parsing path stays unknown to the certificate, and a `@sample` on a
   rule is set aside when the plan descends through that rule. Read the gated rule inside `&` only.
4. **Order the lookaheads by cost.** Put the lookahead that fails for nearly every input, inside the fused graph,
   before the gated rule: the gated rule's method is then entered only where the profile matters.
5. **Mind where the rule stands.** The meta-parser generated from `ebnf.ebnf` binds a leading `@` line to the rule
   before it when that rule's last alternative has no `->` (`LANG-CAPABILITY-AUDIT.10.14`); each such line is a
   pair of rows in the dual-run envelope differential. Put the gated rule after a rule that ends in a return
   annotation. Attribute a moved count by content (`ebnf_dual_run_diff --envelope-differential` under
   `PGEN_ENVELOPE_DUMP_ALL=1`, before and after, one tool build) before touching a ceiling.
6. **Give a gate the other profile.** The regex oracle gate runs every cell under `relaxed` as well and holds two
   things: `relaxed` refuses nothing the default profile accepts, and it accepts every cell listed in
   `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv`, one row per narrowing.

**Time the form before the long gates.** Two forms passed every correctness gate and failed the performance
reading at the end of a 45-minute battery. The reading itself takes a release build and one minute
(`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`), and its adjudicator refuses a geomean move over a declared
ceiling. Run it first.

**Two instruments that need no build.** `ast_pipeline <grammar> --interpret-parse <file> [--grammar-profile P]`
runs the grammar alone under either profile. And the generator's choices show in the generated file: generate
the parser for the candidate grammar into a scratch directory, compare the set of `cascade_build_value_*`
function names with the released parser's (a name that left the set is a rule that lost its fast build), and
search the `cascade_*` functions for calls of `parse_<rule>()` (a full-frame entry on the fused path). Those two
readings, not a profiler, found the 13 % and the 6.5 %.
