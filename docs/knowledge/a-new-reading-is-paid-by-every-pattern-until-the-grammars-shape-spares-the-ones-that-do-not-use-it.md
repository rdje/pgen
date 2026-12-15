---
id: a-new-reading-is-paid-by-every-pattern-until-the-grammars-shape-spares-the-ones-that-do-not-use-it
topic: performance
title: A new reading is paid by every text until the grammar's shape spares the texts that do not use it — six forms that cost regex release 1.1.117 twice the work of a parse, what each was rewritten to, and where the grammar's part ends and the engine's begins
answers:
  - "a release added checks to the grammar and every parse got slower, also the texts the checks do not concern — where do I look"
  - "does a negative lookahead narrow the first bytes a rule can open with"
  - "a rule excludes characters with negative lookaheads and its callers lost their first-byte dispatch — what do I write instead"
  - "what does a helper rule between a group and the recursive pattern rule cost"
  - "why is a rule no longer built as a direct value after I returned a spread over an optional"
  - "X? with [$N*] or X{0,1} with $N — which return keeps the direct-value build"
  - "a rule with a predicate is entered at every item though most items cannot use it — how do I spare them"
  - "how do I try a grammar candidate's speed without the whole crate's optimized build"
  - "what is left when the grammar's shape has spared what it can — who owns the rest"
  - "in which order do I read a grammar candidate: verdicts or speed first"
  - "I added value forms to a grammar and an unrelated rule is no longer inlined — why"
  - "how many references may a small rule have before the generator stops inlining it"
  - "which generated functions does my grammar edit change — how do I list them without a build"
  - "I added an optional element near the entry rule and the entry functions tripled in size"
tags: [performance, grammar, generated-parser, dispatch, first-byte, lookahead, fused-cycle, memo, direct-value, spread, predicate, transaction, regex, candidate, instructions]
date: 2026-12-15
status: current (EXTENDED 2026-12-15, PGEN-REGEX-PCRE2-0092: a seventh form, found by comparing two scratch generations function by function, before any build)
evidence: >-
  `PGEN-REGEX-PCRE2-0085` (regex `1.1.117`, its second maintenance update). Instructions retired per parse against
  the kept probe of `1.1.116`, the PCRE2 oracle's patterns without a backslash and with one, each candidate on its
  own optimized cut-down probe: the release +104.5 % and +89.3 %; `raw_control_char` listed +80.9 % and +56.2 %;
  the alternative as a sequence +34.0 % and +38.9 %; `{0,1}` with `$2` +28.1 % and +33.7 %; the class judged once
  +22.9 % and +27.4 %; a group's body in the group's rule and a lookahead before the option question +17.4 % and
  +23.9 %; the form released +16.2 % and +21.3 %. Read again on the whole crate's optimized probe: +16.2 % and
  +21.3 %, and +22.9 % on the timed geomean of a parse, where the release read +81.2 %. No verdict and no tree moved
  (6,638 texts, the oracle's 2,309 cells, both profiles). The record is `docs/tasks/REGEX-PCRE2-FIDELITY.md`, `ROUTED-IN-5`, part 3, thirteenth slice.
reverify: "python3 docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py OUT preserved_probes/regex_perf_probe_r1116_07c20d0b preserved_probes/regex_perf_probe_r1117_2f559156 preserved_probes/regex_perf_probe_r1117s_752e3dbd   # the release as it stood, then as repaired; add a candidate's probe as a further argument"
---

**The situation.** A release moves checks into the grammar (an option that changes what a blank means, the order
of a class range, what may stand in a lookbehind). Each check is right. The parse of a pattern that holds none of
those things gets twice as long, because the grammar asks at every letter, every class member and every group.
The repair is not to ask less of the texts that need the answer. It is to give every other text a way past the
question that costs nothing, by the shape of the rules.

**1. A negative lookahead does not narrow a rule's first bytes.** `r = !letter !digit !blank any_ascii` reads 28
characters and can OPEN with any ASCII byte as far as the generator's first-byte analysis is concerned. Every
rule that reaches `r` at its first position then shares a first byte among its alternatives and is read as a
tournament. List the characters the rule reads (`'\u{0}' | '\u{1}' | …`). One such rule was a quarter of the
release's cost. The dispatch census names the rules that lost their choice:
`ast_pipeline G.ebnf --report-fusibility-census --fusibility-census-json OUT.json`, compared with the release
before.

**2. A choice guarded by a lookahead to the end of the thing is paid by everything.** The release chose between
"a concatenation, if this is not an empty alternative" and "ignored text alone", with a lookahead that ran to the
alternative's end. Written as a sequence, `ignored_run? concatenation{0,1}`, there is no choice and no lookahead.
For the sequence to be unambiguous the optional prefix must have ONE reader: the concatenation opens with a twin
of `piece` that lacks the ignored-text alternative. A twin drifts, so a test reads both rules from the grammar
file and holds the twin to "the other rule minus that alternative".

**3. A spread over an optional costs the direct-value build.** `X? -> [$1*]` and `X{0,1} -> $1` give the same
value (a list of none or one). With the spread, the rule and the rules it names are built as nodes; with the
counted form they keep their direct-value builders (six rules in this grammar). Read it in the emitted parser
before a build: count the direct-value builders of the two variants.

**4. A rule between a recursive rule and its callers changes what is memoized.** Three small rules stood between
the groups and `pattern` to share the body's form. `pattern` became an inner rule of the fused cycle and got a
memo row that copies its part of the derivation at every completion. Written out in each group's own rule, which
the fusion does not hold because it opens a scope, `pattern` is an entry of the cycle again and has no such row.
Sharing a form through a rule is not free on a recursive path.

**5. A rule with a directive is entered through the semantic runtime's wrapper, so put its own opening in front
of it.** The wrapper pushes the rule's context and takes a checkpoint of the store before the body is tried. The
order check of a class range carries a predicate. Every class member paid that entry to learn that no hyphen follows.
`&range_start_ahead checked_range`, where the lookahead is the rule's opening without the predicate, refuses
exactly what the rule would refuse at the hyphen and costs a member one failed literal. The same form spares
every group that opens with `(?` a question about the option letters (`&first_option_letter`).

**6. An effect written "wherever it could matter" is paid wherever it does not.** A lookahead reset a fact at
every use so that a lookbehind around it would be left correctly. It resets it only where the fact says a
lookbehind is open. A question at the pattern's end closed a scope nothing reads afterwards; it is gone.

**7. A form that names a small shared rule many times takes that rule's inlining away from everyone.** The
generator inlines a rule at its call sites while its weight times its references is at most 192
(`INLINE_DUPLICATION_CAP`, `fusibility_census.rs`; the weight itself at most 12). A candidate wrote two value
forms digit by digit with `octal_digit`: 8 references became 56, the rule was inlined nowhere, and the short
octal escape, which every `\101` reads, called it three times where it had read three bytes inline. The same
candidate added one optional element to a sequence two levels under the entry rule: the inliner moved those
rules into the entry functions, which every text enters (16,791 bytes to 50,155). Neither was near the edit. The
rewrite gave the new forms digit rules of their own and put the mark in an existing choice: 21 functions change,
all of the rules edited, where 34 did. Found by splitting two scratch generations into functions and comparing
them (`rust/target/routed_in_5/g20/fn_diff.py`, ignored storage; a regular expression over `fn NAME` and a
comparison of the texts is the whole tool). It was read, not timed: `PGEN-REGEX-PCRE2-0092`, the regex tree's
fifth note of the read ahead.

**How to iterate.** An optimized build of the whole crate was 28 minutes and 14 GB; of the crate cut down to the
one family, 7 minutes and 6.4 GB (the other families' parser paths pointed at a file that does not exist, a
target directory of its own). That is what makes one cause per candidate affordable. On each candidate, in this
order: generate (half a minute, no cargo), list the functions that differ from the release's and read them (a
function you did not mean to change is a finding before any build, form 7); build; compare its VERDICTS with the
release's on a built probe; only then count instructions. The interpreter is not a substitute for the built
probe: it has no first-byte guard (`BOUNDED-QUANT.2` was found by timing four candidates that refused patterns).

**Where the grammar's part ends.** When the texts that use nothing new are back near the release before (a
letter +2.4 %), what is left is paid where the release must ask: here, two questions per group and one per
quantifier and per range. That cost is the engine's, the same for every grammar that asks: a question is decoded
from its directive's text at every evaluation, and a rule that its question refuses has paid its entry and a
checkpoint of the store (`ENGINE-UNIVERSAL-SERVICES.136`). It is measured and routed there. It is not taken out
by a path for one grammar. Read the emitted wrapper before saying what a refused question costs: it asks the
pre-phase question before the rule's body, so a refusal makes no transaction.
