# PARSE-DIAGNOSTICS: a refused input gets a message that says what is wrong, where, and how to fix it, for every grammar

## Metadata

- Tree ID: `PARSE-DIAGNOSTICS`
- Status: `active` (opened 2026-11-20 from a director's idea; the decision was delegated and taken: build it, measurement first)
- Family / slice-id prefix: `PGEN-PARSE-DIAGNOSTICS-<NNNN>`
- Created: `2026-11-20`
- Owner: the engine (the mechanisms) and each grammar (its language's knowledge)
- **Frontier: `.1`** (measure the messages every parser gives today)

## The director's words (2026-11-20, verbatim, in discussion)

> *"I'm really not sure that's even possible, but do you think PGEN can make sure its parser can be as precise as possible when
> it comes to describing parsing errors and providing users with messages to help them, when possible, to fix those same errors.
> Just asking."*

> *"What I had in mind was the Rust compiler. People usually praise how strict, precise and thorough the Rust compiler is. So, I
> thought to myself why not having PGEN parsers be as good with error reporting."*

> *"also the rust compiler and parser are meant for only 1 language while PGEN works with countless number of languages
> (EBNF/PEG). But you get the idea. Have better diagnostic knowing that the sole sure of truth is the input EBNF."*

> *"If you think part of my idea with your comments can be implemented and can be beneficial to users, fine. Otherwise, just
> ditch it, I am cool with that ! :-)"*

Decided: yes. A user of a PGEN parser meets its refusals first, and today most of them read "did not consume full input at
position N". The work is split so that nothing about one language is written in the engine.

## The principle: the input EBNF is the only source of truth

PGEN serves any EBNF / PEG grammar, so the work divides three ways (`ENGINE-NEUTRALITY` holds the line between the first two):

- **The engine gives mechanisms that need no annotation**, so every grammar gets them: the furthest failure position, the set of
  terminals and named rules tried there ("expected `;` or `endmodule`"), spans, and the rendering of a message.
- **The grammar gives its language's knowledge, as annotations in the EBNF**: refusal rules (they exist: `@refusal`, code and
  clause), and on them, once the engine reads them, a fix hint with how sure it is, labelled secondary spans, an explanation with a
  wrong and a right example; human labels for rules whose names read badly after "expected"; the recovery landmarks (they exist,
  `.7`).
- **Everything else is derived from the grammar, never kept by hand**: each parser book's chapter of refusal codes (as the Grammar
  Reference is derived today) and `parseability_probe --explain CODE`.

A grammar with no annotation at all still gets the engine's part, which already says more than "did not consume full input".

## The model: rustc

What makes rustc's messages good, and where each lands here:

| rustc | here |
|---|---|
| a stable code with a long explanation (`rustc --explain E0308`) | refusal codes exist (`@refusal`); the explanation and `--explain` are `.6` |
| one primary span and labelled secondary spans ("string opened here") | `.5` |
| "expected X, found Y" | `.3` |
| suggestions with an applicability level (machine-applicable, maybe-incorrect, has-placeholders) | `.6` takes the same scale: a hint is machine-applicable only when the fix is certain |
| UI tests that pin the whole rendered message (`.stderr` files) | `.2`, before any message changes |
| several errors per run, cascades suppressed | `.7`, on the recovery PGEN already has |

What PGEN has that rustc mostly does not: the governing sentence of the standard, quoted per edition in the message (the
preprocessor parser does it today).

## What exists (read 2026-11-20, before opening)

The trees were searched first for an owner (`grep -rln -i 'expected set\|error message\|fix hint' docs/tasks/ | grep -v
artifacts/`: 13 files besides this one). No leaf owns the precision of a parser's refusal message. Two trees researched or built a part of it, and
this tree builds on both; the other hits use the words about something else (a gate's own message, a self-test, a severity level).

- **The research, ranked and never scheduled** (`PARSE-SOTA.5` and `.6`, 2026-06-02;
  `docs/tasks/PARSE-SOTA-research-synthesis.md`): item **A3**, labelled failures and rustc-style structured diagnostics (Maidl,
  Mascarenhas and Ierusalimschy, 2016), named "our biggest diagnostic pain — deep, contextless `furthest_position` byte offsets";
  item **C2**, recovery to several errors and a partial tree (Medeiros and Mascarenhas, 2018; tree-sitter's ERROR / MISSING nodes;
  CPCT+), "after A3". The director's review greenlit Tier A, and four of its five items became leaves (A1, A2, A4, A5:
  `PARSE-SOTA.8` to `.11`); A3, and C2 behind it, never got one (the review's row in `docs/tasks/PARSE-SOTA.md`'s frontier table
  names the four and gives no reason for the fifth). **This tree owns A3 and C2 from 2026-11-20**, and `PARSE-SOTA` records it.
- **The refusal pass and its prior art** (`ENGINE-UNIVERSAL-SERVICES.123`, 2026-11-05): CPython's `invalid_` rules (PEP 617),
  read in a second pass so a valid input pays nothing, were adopted; labelled failures were not adopted *for naming a refusal*,
  since a label sits on every failing site, costs there and changes the expression's meaning. `.3` and `.5` start from that
  reading: the expected set below is the furthest-failure report (Ford), recorded where the furthest position already is, and
  changes no expression.
- **The furthest position, in every family** (`CORPUS-GRAD-ALL.2.0`, done 2026-08-08): every detail-parse path appends
  `[furthest_position=M, +K bytes deeper than surface position]` to a refusal (`augment_error_with_furthest_position` in
  `rust/src/parser_registry.rs`). No set of what was expected at that position is recorded:
  `git grep -n -i 'expected_set\|expected_terminals' -- rust/src | wc -l` reads 0.
- **Refusal rules** (`@refusal: { code, clause }`; the main book's annotation chapter, "Naming a refusal"): rules that accept
  nothing, read by a second pass on request (`read_refusal()`, `--read-refusal`). Used by 1 grammar of 17:
  `systemverilog_preprocessor`, 30 rules (`grep -c '^@refusal:' grammars/systemverilog_preprocessor.ebnf`). The SystemVerilog
  parser has none. Only `code` and `clause` exist: no hint, no secondary span, no explanation.
- **Recovery** (the main book's `error-recovery.md`; `LANG-CAPABILITY-AUDIT.8` made it usable): `@recover`, `@sync`,
  `@panic_until` and three budgets; a recovered rule yields an empty node and records a `RecoveryEvent`. Used by 0 grammars of 17
  (`grep -l -- '@recover' grammars/*.ebnf | wc -l` reads 0). Two limits the page states: it applies to a rule of two or more
  alternatives only, and it skips text without repairing it.
- **A clusterer of refusals by stuck point** (`stimuli/sv/cluster_rejects_valid.py`), keyed on the furthest position: a triage
  tool for the developer, not a message for the user.

## Leaves

### `.1` `todo` — MEASURE the messages each parser gives today (frontier; no release)

- **What.** A census per grammar over the refusals its own populations already produce (its bank's reject cases, its corpora's
  refused files, its stimuli's negative samples, where each exists): each refusal sorted into **named** (a refusal code and its clause), **located**
  (the generic message with a furthest position) and **bare** (neither); per grammar the most frequent stuck points of the
  located class (the rules and terminals at the furthest position, the clusterer's key). Where a case's cause is known (a bank
  case that says what breaks the rule), the distance from the reported position to the cause.
- **Why first.** It gives the tree its target and its order: the grammars and the classes that most users meet first.
- **Deliverable.** A tracked tool under `scripts/` that prints one line per grammar (`DIAG-CENSUS: grammar=… refused=… named=…
  located=… bare=…`), its readings recorded in this leaf, and a book page that defines the three classes. Its output stays out of
  Git.
- **Tier.** OPS (an instrument). No parser byte.

### `.2` `todo` — THE PIN: a message bank that pins the whole rendered message

- A bank case pins the rendered message (code, span, clause, the expected set, the hint), run by a gate, so a message cannot get
  worse unseen and every later leaf shows its change as a diff. Seeded from `.1`'s most frequent classes.
- **Tier.** OPS / ENGINE (the gate and the bank format serve every grammar).

### `.3` `todo` — EXPECTED HERE: an engine service for every grammar

- At the furthest failure, the terminals and named rules the grammar would have accepted, printed with the position and the text
  found there. Filtered: a negative lookahead's failure is not an expectation; alternatives are grouped under their rule's name; a
  rule may carry a human label. The classic report for a packrat parser, recorded where the furthest position is already kept.
- **Neutrality ladder**: an engine service (step 2), since every grammar needs it and none needs a different one.
- **Tier.** ENGINE. A generator change: it moves every generated parser, so it is batched with the next emission chain.

### `.4` `todo` — NAME THE COMMON REFUSALS, per grammar

- From `.1`'s ranking, refusal rules for the classes users meet most, in each grammar's EBNF, quoting its standard where it has
  one. The SystemVerilog parser first (0 rules today), where a grammar change costs the release chain.
- **Tier.** FAMILY, per grammar.

### `.5` `todo` — POINT AT THE CAUSE

- Each refusal's span starts where the mistake starts (an unclosed string at its opening quote, not where the line ends), and a
  refusal may carry labelled secondary spans. An audit of the refusal rules, rule by rule, against `.2`'s bank.
- **Tier.** ENGINE (labelled spans on a refusal) and FAMILY (each rule).

### `.6` `todo` — HINTS AND EXPLANATIONS

- An optional hint on an `@refusal` annotation, with rustc's applicability scale; a hint is written only where the cause is
  certain, since a wrong hint is worse than none. An explanation per code (the standard's sentence, a wrong text and its right
  form), derived into each parser's book and printed by `parseability_probe --explain CODE`.
- **Tier.** ENGINE (the annotation's fields, once for every grammar) and FAMILY (the hints).

### `.7` `todo` — SEVERAL ERRORS PER FILE, on the recovery PGEN has

- Only after `.2`–`.6` hold for the first error. Grammar-declared landmarks (`@sync`, `@panic_until`), never guessed: guessed
  recovery in a PEG parser cascades into false errors. First a measurement: on `.2`'s bank with two mistakes per file, how many
  reported errors are real. The page's two limits (single-alternative rules, the empty node) are read again then.
- **Tier.** ENGINE and FAMILY.

## Schedule

`.1` now, right after `PGEN-SV-CORPUS-GRAD-0529`. `.2` to `.7` come after `SV-CORPUS-GRAD.13c.2v.68`, in the order `.1` measures:
a correctness question goes before a message.
