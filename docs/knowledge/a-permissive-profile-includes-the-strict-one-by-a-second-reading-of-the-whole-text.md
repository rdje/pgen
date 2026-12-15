---
id: a-permissive-profile-includes-the-strict-one-by-a-second-reading-of-the-whole-text
topic: grammar-authoring
title: A permissive profile refuses a text that the strict profile accepts — the relation between two profiles is stated in the grammar (`@profile_includes`) and kept by a second reading of the whole text, not construct by construct
answers:
  - "the permissive profile refuses a text that the default profile accepts — why, and what do I write"
  - "how do I state that one grammar profile accepts everything another one accepts"
  - "what does @profile_includes do"
  - "where does the second reading of a text happen — in the generated parser or around it"
  - "both profiles refuse a text — whose diagnostic is returned"
  - "I build a generated parser type myself and relaxed does not read the text twice"
  - "what does profile inclusion cost a text that is accepted"
tags: [profiles, relaxed, pcre2, regex, directive, profile_includes, generated-parser, interpreter, registry, opt-out]
date: 2026-12-15
status: current
evidence: >-
  `PGEN-REGEX-PCRE2-0096` (regex `1.1.118`, `ENGINE-UNIVERSAL-SERVICES.149`, ledger `REGEX-0157`). 18 texts that PCRE2
  compiles and the default profile accepted were refused under `relaxed` by release `1.1.117`; with the directive all 18
  are accepted with the default profile's tree. Over 6,638 texts, the PCRE2 oracle's 2,309 cells and the release's 787
  texts, none is accepted by the default profile and refused by `relaxed`, and no tree that `relaxed` returned moved.
reverify: "printf '%s' '[\\N{U+41}-Z]' > F && rust/target/debug/parseability_probe --parse regex F --profile relaxed   # rc 0; remove the directive from a copy of the grammar and `ast_pipeline COPY.ebnf --interpret-parse F --grammar-profile relaxed` refuses it"
---

**The situation.** A grammar has a strict profile and a permissive one. The permissive one is an opt-out: it keeps
what earlier releases accepted. Both are selections of rules (`@profiles`). Each time the strict profile gets a better
reading of some text, the permissive one keeps the older reading of the same text, and where the older reading fails
the permissive profile refuses a text that the strict one accepts. Nothing in the grammar says that it must not.

**What to write.** One line at the head of the grammar: `@profile_includes: { relaxed: pcre2 }`. A text is read under
`relaxed`. If that reading refuses it, the whole text is read once more under `pcre2`, and an accepting second reading
is the answer, with that profile's tree.

**Why the whole text and not the construct.** Read construct by construct, the permissive profile accepts a text of
which each profile refuses another part (`[\N{U+41}-A][\N{U+7F}-~]`), which neither PCRE2 nor either profile compiles.
And a construct needs its own repair each time; the whole text needs none.

**What follows from it.**

- A text the first reading accepts costs nothing more and keeps its tree. A refused text costs two parses.
- When both readings refuse, the diagnostic is the first one, of the profile that was asked for.
- The relation has a direction. The included profile is read alone. It does not chain: an included profile that itself
  includes one is an error of the grammar.
- The second reading is made where a parser is BUILT (the parser registry, the interpreter, the harness's probe),
  because one parser object reads one text once. Code that builds a generated parser type itself gets one reading; it
  calls `pgen::ast_pipeline::read_with_profile_inclusion`.

See [[a-profile-gate-inverts-every-negative-lookahead-on-the-gated-rule]] for the trap in writing the opt-out itself.
