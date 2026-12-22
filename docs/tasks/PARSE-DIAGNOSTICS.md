# PARSE-DIAGNOSTICS: a refused input gets a message that says what is wrong, where, and how to fix it, for every grammar

## Metadata

- Tree ID: `PARSE-DIAGNOSTICS`
- Status: `active` (opened 2026-11-20 from a director's idea; the decision was delegated and taken: build it, measurement first)
- Family / slice-id prefix: `PGEN-PARSE-DIAGNOSTICS-<NNNN>`
- Created: `2026-11-20`
- Owner: the engine (the mechanisms) and each grammar (its language's knowledge)
- **Frontier: `.2`** (`.1` done 2026-11-20, `-0002`: the census; next the message bank, then `.8`). `.9` opened 2026-12-22
  (`-0003`, RGX's request: the furthest place as a field), waiting for RGX's measurement.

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

### ✅ `.1` DONE 2026-11-20 (`PGEN-PARSE-DIAGNOSTICS-0002`) — MEASURE the messages each parser gives today (no release)

- **What was built.** `scripts/parse_diagnostics_census.py` (`all`, `self-test`): every refused input already on disk is run
  through `parseability_probe` and its message sorted on two axes. WHAT: `specific` (it says what is wrong, in the language's
  terms), `mechanism` (it says what failed in an engine mechanism's words), `generic` (an engine text that says only where the
  parse stopped), `limit` (a resource bound), `other` (timeout, crash). WHERE: `line_col`, `line`, `byte_offset`, `none`. Then
  `named_on_request` (a grammar with `@refusal` rules is asked again with `--read-refusal`), the stuck point of a generic
  refusal (the text at the reported position; a word the grammar quotes is shown as itself), and, where the population
  records one, the distance to a reference position (for the PCRE2 oracle, where PCRE2 reports the error, which is PCRE2's
  own choice and not a proof of where the mistake is). The SystemVerilog rows are run as the pipeline lane runs them (the
  lane's own `stimuli/sv/pipeline_context_args.sh`, its library, its prefix fallback), and every verdict is compared with the
  lane's row. The plan's three classes (named / located / bare) became these two axes once real messages were read: a
  message can name the problem and give no position, or give a line and no column. The book page that defines them:
  `docs/book/src/refusal-messages.md`. Outputs: `rust/target/parse_diagnostics_census/`, never committed.
- **The reading** (release probe `bcc36ba11892`, the chain's of `PGEN-SV-CORPUS-GRAD-0529`; tool `b27d74a41e61`; 550 s under
  the memory guard at three jobs; a second full run printed the same lines, field names aside):

  | parser | population | refused | specific (citing a clause) | mechanism | generic | named on request | where |
  |---|---|---|---|---|---|---|---|
  | `systemverilog` | pipeline lane, `sv_2017` | 3,630 | 533 (313) | 0 | 3,097 | — | generic: line and column, all 3,097 (the source map's origin); specific: a line 524, none 9 |
  | `systemverilog` | pipeline lane, `sv_2023` | 3,596 | 541 (321) | 0 | 3,055 | — | as above: 3,055; 532; 9 |
  | `systemverilog` | pipeline lane, `sv_2023_tolerant` | 3,574 | 533 (313) | 0 | 3,041 | — | as above: 3,041; 524; 9 |
  | `systemverilog_preprocessor` | bank rejects | 93 | 0 | 0 | 93 | 93 | byte offset |
  | `systemverilog_preprocessor` | corpus, default / `sv_2023` / `verilog_2005` | 90 / 96 / 56 | 0 | 0 | all | all | byte offset |
  | `vhdl` | corpus | 9,350 | 0 | 0 | 9,350 | — | byte offset |
  | `regex` | PCRE2 oracle (2,189 patterns) | 366 | 7 (0) | 15 | 344 | — | byte offset 355, none 11 |

  Every SystemVerilog verdict equals its lane row (`lane_rows_agreeing=3630 of 3630`, 3,596, 3,574). The other eight parsers
  (`builtin_return_annotation`, `builtin_semantic_annotation`, `ebnf`, `json`, `return_annotation`, `rtl_const_expr`,
  `rtl_frontend`, `semantic_annotation`) have no refused input on disk: their messages cannot be measured yet. The five
  grammars extracted from the standards have no parser.
  The `regex` row since the oracle's reader and its question were corrected (2026-11-22, `REGEX-PCRE2-FIDELITY`
  `ROUTED-IN-5` parts 1 and 2, release probe `da7cac08a643`, `python3 scripts/parse_diagnostics_census.py all --only
  regex`): 2,309 patterns, 383 refused, specific 7 (0), mechanism 15, generic 361, byte offset 372, none 11.
- **What it says, and what each finding gets** (closed here, or owned by a named leaf):
  1. **The preprocessor grammar names every refusal it is asked about, and its plain message names none**: 93 of 93 bank
     rejects and 90 / 96 / 56 of the corpus refusals are named by a `@refusal` rule on request, and `--parse` prints "Parser
     did not consume full input" for all of them. The name, the clause and the span exist and are not shown. **New leaf `.8`**
     (below): the plain message carries the refusal pass's reading, for every grammar that declares refusal rules. The
     largest gain for the least change, so it comes right after `.2`.
  2. **The reported position falls on white space** for 6,571 of the 9,350 VHDL refusals and 972 of the 3,097 SystemVerilog
     ones (`sv_2017`): the mark sits in the gap before the token the parse could not take. **Owned by `.5`**, added there.
  3. **The SystemVerilog parser stops at a `;`** for 1,482 of its 3,097 generic refusals (`sv_2017`): the statement was read to
     its end and nothing in the message says what it lacked. That is what `.3`'s expected set answers; the SystemVerilog
     parser is `.3`'s first reader.
  4. **The regex messages in a mechanism's words** (15): eleven `whole-input predicate 'has_fact' not satisfied … args
     [Identifier("regex_defined_capture_name"), Identifier("N")]` (with a byte offset) and four `scan_substring capture list
     references an unavailable capture` (with none). They mean "no capture group named N is defined". Seven specific
     messages ("unbounded variable-length lookbehind is not accepted by the regex compile contract") give no position either.
     **Owned by `.6`** (a label the grammar gives a store fact) **and `.5`** (the span of the reference or the lookbehind),
     added there.
  5. **The regex positions against PCRE2's**: of the 305 refusals both make where PCRE2 reports an offset, ours is the same
     byte for 132, within three bytes for 122 and further for 51. A baseline for `.3` and `.5`, not a verdict.
  6. **Eight parsers have no refused input on disk.** **Owned by `.2`**: its bank seeds a refused population for each.
  7. **Found on the way, routed out** (the evidence is in the next section): (a) the PCRE2 oracle labels 110 failures as
     compile failures that are not (40 substitution errors, 70 negative codes from later stages), and PGEN accepts 108 of
     them, so the regex contract's 262 "false accepts" counts them as debt; the director's remark the same day, that some of
     PCRE2's verdicts on pathological patterns are PCRE2's own choices, asks for a per-case disposition: **routed to
     `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`**. (b) Four `target` directories outside `rust/target`, written through a wrong base
     path, one of them by the release ceremony given an absolute `--scratch`: **routed to `DATA-LOCALITY.6`**.
- **ROUTING EVIDENCE** (both routes, measured before deciding where each belongs):
  - (a) Does the oracle's labelling reproduce outside the regex family? The rule that marks a case failed is one line,
    `regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py:150` (`if stripped.startswith("Failed:")`), and
    `git grep -n -F 'startswith("Failed:")'` finds it nowhere else; every reader of `pcre2test` output is under
    `regex_corpus_bundle/` or the regex gate. Reproduced with the local `pcre2test` 10.48: the oracle's case `abc`, recorded
    as "Failed: error -49 at offset 3 in replacement: unknown substring", compiles (`/abc/`). In PCRE2 a compile error has a
    positive number and the later stages' errors are negative. So the defect is the regex family's instrument, not a shared one.
  - (b) The four directories come from three writers in different trees (the release ceremony; evidence probes of
    `ENGINE-UNIVERSAL-SERVICES`), so no one family owns them; `DATA-LOCALITY` owns where every output lands, and `.5`, its
    open leaf, is the same kind of leak (scratch nobody removes).
- **The self-test** (26 checks, one arm that turns a right expectation wrong and must count exactly one mismatch) caught two
  defects of the tool while it was written: a `limit` message lost its position, and "nesting levels" (the engine's ceiling
  text) also matched the service's correct refusal of an include loop. Nothing runs it on every commit yet: `.2`'s gate does.
- **Acceptance Checklist (enforced)**
  - [x] **REPRODUCE / ISSUE** — `python3 scripts/parse_diagnostics_census.py all` on the release probe `bcc36ba11892`: the
    lines above; the director's question (2026-11-20) was whether a refused input gets a message that helps fix it, and no
    instrument answered it.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHY no message says more: the engine's refusal is `ParseError`'s display
    (`rust/src/ast_pipeline/mod.rs`, `impl std::fmt::Display for ParseError`) plus the furthest position
    (`augment_error_with_furthest_position`, `rust/src/parser_registry.rs`); the refusal pass is a separate call
    (`read_refusal`) that `--parse` never makes; no expected set is recorded (`git grep -n -i 'expected_set\|expected_terminals' -- rust/src | wc -l` reads 0).
  - [x] **ADDRESSED (verified)** — the census exists and reads every refused input on disk of the four parsers that have one;
    each SystemVerilog verdict reproduces its lane row (10,800 of 10,800).
  - [x] **NO REGRESSION** — no parser byte, no grammar byte, no engine byte; the two full runs' `census.txt` are byte-identical
    but for the renamed fields; `self-test` 26 of 26.
  - [x] **LOCKSTEP** — the book page (`refusal-messages.md`, in `SUMMARY.md`), `TOOLBOX.md` §1.5q, this tree, `DATA-LOCALITY.6`,
    `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5`, `docs/TASK_TREE.md`, `CHANGES.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — OPS (an instrument). Its populations are the repository's, listed in the tool; its classifier
    reads engine texts and no language's words (a stuck point's words come from each grammar's own terminals).
- **Tier.** OPS (an instrument). No parser byte.

### `.2` `todo` — THE PIN: a message bank that pins the whole rendered message

- A bank case pins the rendered message (code, span, clause, the expected set, the hint), run by a gate, so a message cannot get
  worse unseen and every later leaf shows its change as a diff. Seeded from `.1`'s most frequent classes.
- From `.1`: the gate also runs `scripts/parse_diagnostics_census.py self-test`, and the bank gives a refused population to each
  of the eight parsers that have none on disk (`builtin_return_annotation`, `builtin_semantic_annotation`, `ebnf`, `json`,
  `return_annotation`, `rtl_const_expr`, `rtl_frontend`, `semantic_annotation`).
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
- **RGX asked on 2026-12-18** (after it built on `1.1.121`): when do the regex grammar's clauses come, and can a clause name PCRE2's
  error number (115, 125, 154, …) and PCRE2's offset? *What I decided.* The regex clauses ride the regex release after the engine
  change `ENGINE-UNIVERSAL-SERVICES.163` to `.170` and SystemVerilog `1.0.256`, with `REGEX-0188`; no date is promised. A clause
  has a stable `code`, its sentence, the rule and the byte span it matched (`GrammarRefusal`). Where one PCRE2 error answers one
  clause, the code names PCRE2's number. The span is the clause's own: for each code the contract says whether it is PCRE2's offset,
  as measured against `pcre2test` 10.47, never assumed. A refusal that only a fact explains (a condition on a group that no group
  has) needs a clause that can read the facts; whether `@refusal` can is measured first. RGX explains its refusals itself until
  then, by a second parse under `relaxed` on the error path only.

### `.5` `todo` — POINT AT THE CAUSE

- Each refusal's span starts where the mistake starts (an unclosed string at its opening quote, not where the line ends), and a
  refusal may carry labelled secondary spans. An audit of the refusal rules, rule by rule, against `.2`'s bank.
- From `.1`: the reported position falls on white space for 6,571 of 9,350 VHDL refusals and 972 of 3,097 SystemVerilog ones;
  the position a user is shown is the start of the token the parse could not take, not the gap before it. Eleven regex
  messages give no position (four `scan_substring`, seven on an unbounded lookbehind): the reference, or the lookbehind, is
  the span. The preprocessing
  service's "unterminated conditional block in FILE" names no line: the span is the directive left open.
- **Tier.** ENGINE (labelled spans on a refusal) and FAMILY (each rule).

### `.6` `todo` — HINTS AND EXPLANATIONS

- From `.1`: a message in a mechanism's words (`whole-input predicate 'has_fact' not satisfied … regex_defined_capture_name`)
  becomes the language's words through a label the grammar gives the fact ("no capture group named N is defined").
- RGX asked for this on 2026-12-16: since release `1.1.117` these texts reach its users (`(?(missing)a|b)`). Until then it words
  the common cases itself and was told not to read our message text (`REGEX-PCRE2-FIDELITY` `ROUTED-IN-7`).
- An optional hint on an `@refusal` annotation, with rustc's applicability scale; a hint is written only where the cause is
  certain, since a wrong hint is worse than none. An explanation per code (the standard's sentence, a wrong text and its right
  form), derived into each parser's book and printed by `parseability_probe --explain CODE`.
- **Tier.** ENGINE (the annotation's fields, once for every grammar) and FAMILY (the hints).

### `.7` `todo` — SEVERAL ERRORS PER FILE, on the recovery PGEN has

- Only after `.2`–`.6` hold for the first error. Grammar-declared landmarks (`@sync`, `@panic_until`), never guessed: guessed
  recovery in a PEG parser cascades into false errors. First a measurement: on `.2`'s bank with two mistakes per file, how many
  reported errors are real. The page's two limits (single-alternative rules, the empty node) are read again then.
- **Tier.** ENGINE and FAMILY.

### `.8` `todo` — SAY THE NAME THE GRAMMAR KNOWS (opened by `.1`)

- When a parse of a grammar that declares `@refusal` rules is refused, the plain message carries the refusal pass's reading:
  the code, the clause and the span as a line and a column, beside the furthest position it gives today. Measured by `.1`:
  the preprocessor grammar names 93 of 93 bank rejects and every corpus refusal on request, and its plain message names
  none. A valid input pays nothing (the pass runs only after a refusal); a grammar without refusal rules is unchanged.
- **Neutrality ladder**: an engine service (every grammar that declares the directive gets it). Where the message is built
  (the registry's detail paths, beside `augment_error_with_furthest_position`) and what a second parse costs on a large refused
  input are read first.
- **Tier.** ENGINE. No grammar byte.

### `.9` `waiting` — THE FURTHEST PLACE AS A FIELD (RGX asked 2026-12-22)

- **The request.** RGX sent it on 2026-12-22, after it verified `REGEX-0189` / `PGEN-RGX-0100` on `0d9a3753`. It called it "a
  request for later, not a defect". For a refusal, `ParseDiagnostic.location.byte_offset` (`rust/src/embedding_api.rs`) is the
  surface position. The furthest place the parse reached is only in the message text, as `[furthest_position=N, +M bytes deeper
  than surface position]`, which `augment_error_with_furthest_position` (`rust/src/parser_registry.rs`) appends (read in the code,
  not run). RGX's caret uses the location. RGX will not parse the furthest place out of the message text, as it was asked not to
  read our message text (`.6`; `REGEX-PCRE2-FIDELITY` `ROUTED-IN-7`).
- **RGX's reading, as it gave it.** This is RGX's measurement, not measured here.

  | pattern | PCRE2 10.48's error offset | the furthest place | `location.byte_offset` |
  | --- | --- | --- | --- |
  | `cat[]` | 5 | 5 | 3 |
  | `(?=ab\K)` | 8 | 6 | 0 |
  | `^\u{7a}` | 3 | 2 | 1 |
  | `\N{\c` | 3 | 3 | 0 |

- **What waits.**
  1. RGX measures this over its corpus first (RGX's leaf `.9.29`).
  2. If it holds, RGX asks whether the contract can give the furthest place as a field.
  3. Then I decide three things: an optional field beside `location`, which breaks no consumer since it only adds; its name;
     and whether it is a `ParseDiagnosticLocation`.
- **Neutrality ladder.** An engine service, since every grammar's detail path already keeps the furthest position
  (`CORPUS-GRAD-ALL.2.0`). It sits beside `.5`: `.5` moves where the reported span starts, and this leaf exposes a second position
  that already exists.
- **Tier.** ENGINE (the embedding contract). No parser byte. Nothing is done here until RGX's measurement arrives.

## Schedule

`.1` done (`-0002`). Next, after `SV-CORPUS-GRAD.13c.2v.68` and `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5` (a correctness question and a
published number go before a message): `.2`, then `.8` (the largest gain `.1` measured, for the least change), then `.3`, `.5`, `.4`,
`.6`, `.7`. `.9` waits for RGX's corpus measurement (its leaf `.9.29`, asked 2026-12-22) and is decided when it arrives.
