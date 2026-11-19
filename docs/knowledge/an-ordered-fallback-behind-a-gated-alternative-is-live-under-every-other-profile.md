---
id: an-ordered-fallback-behind-a-gated-alternative-is-live-under-every-other-profile
topic: grammar-authoring
title: A rule that holds one form per edition as an ordered choice keeps the later form live under the earlier editions — it is reached exactly when their own form fails, and it then reads with another edition's rules
answers:
  - "is the second alternative of an ordered rule ever reached under this profile"
  - "a rule's alternative returns text and leaves no shape — how do I tell whether the parser took it"
  - "why does the tree report a list for a text whose list never closes"
  - "how do I give each edition its own form of a rule"
  - "how do I prove which alternative of an ordered choice produced a reading"
tags: [grammar, profiles, ordered-choice, peg, svpp]
date: 2026-11-12
provenance: SV-CORPUS-GRAD.13c.2v.45 (PGEN-SV-CORPUS-GRAD-0509), ledger SVPP-0035
reverify: "bash docs/tasks/artifacts/sv_corpus_grad/param_usage_one_line_fallback/run.sh | grep -E 'INTERPRETED: profile=sv_2017 text=param_bracket_unclosed'   # released=\"([)\" without_second=[]"
---

# An ordered fallback behind a gated alternative is live under every other profile

**What happened.** The preprocessor grammar reads a macro usage's argument list in two forms. One may cross lines and
is gated to the 2005 and 2017 editions. The other is one line and is the only form the 2023 editions have. They were
written as one rule, an ordered choice: the gated form first, the one-line form second. Under 2023 the first is not
live and the second reads. Under 2005 and 2017 both are live, and the second is tried whenever the first fails.

Nobody chose that. It was reached by one shape: a bracket opened on the usage's line and closed on a later one, with
no `)` after it. The edition's own form matched the bracket pair across the lines and then failed for want of a `)`.
The one-line form read the same text, found no closer for the bracket on its line, took it as a character, and closed
the list at a `)` that the edition's own reading had inside a matched pair. The tree reported a list the edition does
not close. It stood from release `1.0.12`, which introduced the two forms, to `1.0.18`.

**The rule.**

- When one rule holds a form per edition, give each form its own profile gate, so every profile has exactly one live
  alternative. A choice in which a later alternative is live beside an earlier one is a fallback, and a fallback
  needs a reason written next to it.
- "When is the later alternative reached?" has one answer for an ordered choice: when the earlier one fails. Build
  that text from the earlier form's own rules: let it match something the later form reads differently, then starve
  it of what it needs to finish.
- When an alternative returns text and leaves no shape, no count over trees shows that it was taken. Take it out of
  a copy of the grammar and read the same text on the interpreter (`ast_pipeline <copy> --grammar-profile P
  --interpret-parse F --interpret-parse-ast-json OUT`). One run per profile, no build.
- A comparison of two trees prints a verdict only when both trees exist. Two refusals compare as "different files".

**Why it matters.** The generation stress could not see it: generation takes an ordered rule's first alternative
wherever it completes. The corpus could not see it: no file holds the shape. The question had been written down as
"not measured" for two commits; measuring it took four small files.
