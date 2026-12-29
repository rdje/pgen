# PARSER-BOOK-LOCKSTEP: every per-parser book in lockstep with its EBNF

## Metadata

- Tree ID: `PARSER-BOOK-LOCKSTEP`
- Status: `active` (`.1` to `.4` done 2026-11-04; `.5` opened 2026-12-24)
- Roadmap lane: documentation, every per-parser mdBook; a DIRECT DIRECTOR ORDER (2026-11-04)
- Created: `2026-11-04`
- Owner: repo-local workflow

## Goal

The director, 2026-11-04, during the svpp `1.0.10` release: *"make sure sv pp specific mdbook is synced, in lockstep
with svpp parser's EBNF to help any downstream consumer fully understand all the capabilities svpp has to offer. This is
true for all PGEN parsers."*

Every per-parser book must document everything its grammar offers: every rule, every profile gate and every AST shape
the parser emits. A grammar change must not be committable without its book. This must be enforced mechanically, not
left to discipline: the svpp book's own history shows a hand-written count rotting within one release, twice.

## Non-Goals

- Rewriting append-only history (`CHANGES.md`, `DEVELOPMENT_NOTES.md`) or a worked example pinned to a named release:
  a sentence that says what release `1.0.3` emitted stays true.
- Moving the grammar files' comments into the books. The derived page renders the code generator's view; the rationale
  stays in the grammar, and the page links it.

## Acceptance Criteria

- Each of the ten per-parser books carries a `grammar-reference.md` chapter DERIVED from its grammar's raw AST by
  `scripts/report_grammar_reference.sh` (every rule; its profiles, reverse references, typed or default shape; the
  profile-gated rules; every `type` / `kind` value and the rules that emit it).
- Each book gate checks it in two tiers: the grammar bytes' sha256 the page names equals the file's (no binary needed),
  and a fresh derivation equals what is published when the debug `ast_pipeline` exists.
- A pre-commit doctrine runs the same check over the CLOSED population, so a grammar edit without its book is refused
  at commit time on every harness.
- Each book's hand-written present-tense facts (release, schema, counts, profile tables) agree with its grammar, and the
  hand pages point at the derived counts rather than restating numbers that rot.
- Every worked example's JSON reproduces on the current probe (or is labelled with the release it was taken from).

## Task Tree

- ID: `PARSER-BOOK-LOCKSTEP`
  Status: `done`
  Children:
  - `.1` ✅ `done` (2026-11-04, `PGEN-SV-CORPUS-GRAD-0476`, the svpp `1.0.10` release commit) — the instrument, and the
    `systemverilog_preprocessor` book in lockstep with its EBNF.
  - `.2` ✅ `done` (2026-11-04, `PGEN-PARSER-BOOK-LOCKSTEP-0001`) — the other nine books: each derived chapter, its
    book-gate wiring, a glossary term, and the present-tense facts audit.
  - `.3` ✅ `done` (2026-11-04, `PGEN-PARSER-BOOK-LOCKSTEP-0001`) — the pre-commit doctrine `PARSER-BOOK-LOCKSTEP` over the
    closed population, registered in `scripts/check_doctrines.sh`, `DOCTRINE_ENFORCEMENT.md` §10 and the platform book.
  - `.4` ✅ `done` (2026-11-04, `PGEN-PARSER-BOOK-LOCKSTEP-0002`) — worked-example replay: every worked example's JSON
    in every book re-derived on the current release probe, the three stale ones re-taken, and the replay is the
    doctrine's tier 3.

### `.1` — the instrument, and the svpp book in lockstep (✅ `done` 2026-11-04)

- **Measured before anything was written** (a scratch census of rule and AST-kind names over each book's `src/`, against
  each grammar's raw AST; rust/target/book_lockstep/drift.py):

  | book | rules never named | emitted AST kinds never named |
  |---|---|---|
  | `systemverilog` | 708 of 1,721 | 165 of 801 |
  | `ebnf` | 121 of 138 | 74 of 88 |
  | `semantic_annotation` | 93 of 124 | 34 of 63 |
  | `vhdl` | 87 of 225 | 2 of 106 |
  | `systemverilog_preprocessor` | 86 of 224 | 0 of 53 |
  | `rtl_frontend` | 53 of 169 | 0 of 70 |
  | `return_annotation` | 1 of 33 | 0 of 13 |
  | `regex` | (the text scan read 0 of the raw AST's 276 rules) | 6 of 82 |
  | `json` | 0 of 19 | 0 of 8 |
  | `rtl_const_expr` | 0 of 56 | 0 of 8 |

  Among svpp's 86 were every edition-gated form (`version_specifier_2023` / `_2017` / `_2005`, `macro_body_text_2023`,
  `pp_define_escaped_formals`, …) and this release's own `tolerated_formal_newline`. The `regex` row's zero is the
  measurement's own defect, kept: a text scan of `name := …` does not see `name = …`, which is why the instrument reads
  the raw AST and never the grammar text.
- **No gate tied a book to its grammar.** Each `rust/scripts/<family>_parser_book_gate.sh` checks that named pages exist
  and that mdBook builds; `PARSER-BOOK-CURRENCY` (`scripts/check_parser_book_currency.sh`) pins only the newest
  changelog release against the contract.
- **The instrument** — `scripts/report_grammar_reference.sh FAMILY [--markdown | --write | --check]`, `--list`,
  `--self-test`. The page is rendered from `ast_pipeline GRAMMAR --emit-raw-ast-json` (0.11 s for the SystemVerilog
  grammar, 0.01 s for svpp), which is what the code generator reads. Tier 1 compares the grammar bytes' sha256 that the block
  names with the file's; tier 2 re-derives and diffs when `rust/target/debug/ast_pipeline` exists, and says NOT
  EVALUATED when it does not. The population is closed: the self-test refuses a `docs/*_parser_book` that is not listed.
- **The svpp book**: `docs/systemverilog_preprocessor_parser_book/src/grammar-reference.md` (224 rules, 85 KB; listed in
  `SUMMARY.md` under *Per-Rule Shape Reference*); the book gate requires it and runs `--check`; a glossary term defines it.
  Twenty-four present-tense facts the 1.0.10 grammar contradicts were corrected in `rules-top-level.md`,
  `ast-envelope.md`, `json-carrier.md`, `glossary.md`, `quickstart.md`, `schema-versioning.md` and
  `examples-single-define.md`.

#### Acceptance Checklist (`.1`)

- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: the hand-written svpp pages, which no instrument compares with the grammar.
  WHY: each count and table was written by hand once and never derived. `git log -S'The only sv_preprocessor profile' --
  docs/systemverilog_preprocessor_parser_book/src` names one commit, `207523626` (2026-05-16, `SVPP-MDBOOK.3`); the
  release that gave the grammar its four profiles (`893cbc937`, 2026-10-18, `-0464`) did not touch the page.
  `git log -S'The AST-dump schema version is currently `5`'` names `2a88447b6` (2026-06-11), `PGEN-BOOK-DRIFT-0001`, an
  earlier HAND remediation of the same drift: it held for one cycle. `git log -S"…currently `1.0.8`"` names the `1.0.8`
  commit `6d440293a`, which `1.0.9` did not move.
- [x] **REPRODUCE** — the drift table above; the svpp page's `> **Status:** release 1.0.8 (AST-dump schema 6)` and the
  `| default | … | The only sv_preprocessor profile. |` row, read at HEAD `c36c792e8`, when the grammar's
  `@default_profile` was `sv_2017` and four profiles were gated.
- [x] **FIX** — the derived chapter, the two-tier check in the book gate, and the 24 corrections, each to the measured
  value: 112 annotations across 60 rules (95 / 3 / 14), the three `return_array`s, `macro_body_fragment`'s 12 kinds,
  `macro_default_atom`'s 7 alternatives, the four profiles, release `1.0.10`, schema `7`.
- [x] **ADDRESSED (verified)** — `--check` on the svpp page: `OK tiers 1+2 — … equals a fresh derivation of
  grammars/systemverilog_preprocessor.ebnf (224 rules)`. Each refusal arm was driven on the real page and restored:
  a tampered rule → `BREACHED (1)` with the diff; a grammar-bytes sha moved → `STALE (1)`; two `BEGIN` markers →
  `REFUSED (2)`; no binary (`PGEN_GRAMMAR_REFERENCE_AST_PIPELINE=rust/target/no_such_binary`) → `OK tier 1 … tier 2 NOT
  EVALUATED`. `--self-test`: 10 arms pass, including the closed population (10 books) and every grammar file present.
  `make -C rust systemverilog_preprocessor_parser_book_gate`: `pass: grammar_reference_lockstep`, `pass: mdbook_build`.
- [x] **NO REGRESSION** — the single-define worked example, replayed on the `1.0.10` release probe with
  `--parse-dump-ast-pretty`, is byte-identical to the JSON the page publishes; the release's own chain ran the
  `ast_shape_contract_gate` (rc 0) and the svpp parser book gate on these pages.
- [x] **LOCKSTEP** — this tree, `docs/TASK_TREE.md`, the svpp book (`grammar-reference.md`, `SUMMARY.md`, `glossary.md`
  and the six corrected pages) with its HTML render, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`.

### `.2` — the other nine books (✅ `done` 2026-11-04)

- **Each book**: `grammar-reference.md` (hand introduction + the derived block; listed in `SUMMARY.md` after the last
  `rules-*.md` chapter, else before the glossary), a glossary term in the book's own format, and the book gate wired
  as svpp's (the page required, `--check` before the mdBook build). Rules per page: ebnf 138, json 9, regex 276,
  return_annotation 33, rtl_const_expr 48, rtl_frontend 169, semantic_annotation 124, systemverilog 1,721, vhdl 225.
- **Three defects of the producer, found by its first derivation of these grammars and fixed before anything was
  committed:**
  1. **A rule written as several statements.** grammars/json.ebnf defines `value` in 7 `name := …` statements and
     grammars/rtl_const_expr.ebnf defines `unary_expr` in 5, read as alternatives. The first rendering gave each
     statement its own heading, so anchors collided, and counted statements as rules (json "19", rtl_const_expr "56").
     Rules are now grouped by name, every statement shown in order: 9 and 48 rules, and 18 annotated rules for
     rtl_const_expr, which is the generator's own inventory count.
  2. **A raw control character.** grammars/regex.ebnf's `whitespace` holds `'\r'`, `'\f'`, `'\v'`. Written raw, the
     carriage return became a newline on the page's read-back, and tier 2 reported a difference on no visible line. Every
     character a page cannot carry literally is now escaped as the grammars write it.
  3. **What an annotation count counts.** The page counted `->` annotations as written (regex 223), the generator's
     per-branch inventory (`generated/regex_return_annotations.json`) 240. The 17 extra are `short_prop_letter`'s one
     annotation over 14 alternatives and `ascii_restrict_modifier`'s over 5. The row now says it counts one per `->`.
- **The present-tense audit.** Release and schema claims were checked against each family's contract, annotation
  counts against the derived numbers and the generator's inventory, and profile names against `@profiles`. The vhdl book
  was four releases behind and is corrected: `currently 1.0.4` (glossary, schema-versioning) is now `1.0.8`, the identity
  block's contract `1.0.4` is now `1.0.6`, the "256-annotation surface" is now 263 (the `wait` clauses and the waveform of
  `CORPUS-GRAD-ALL.2.2` / `.2.3`), and "all annotations are object literals" is now 249 objects and 14 arrays.
  rtl_frontend's "156 annotations" and rtl_const_expr's "26 annotations / 18 rules" were measured correct and left alone.

#### Acceptance Checklist (`.2`)

- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: the nine books' hand pages, and the producer's first rendering. WHY (books): no
  instrument compared a book with its grammar; `git log -S'currently `1.0.4`' -- docs/vhdl_parser_book/src` names the
  `1.0.4` commit, and four releases since did not touch the line. WHY (producer): the raw AST repeats a rule's name once per
  statement, and carries literals unescaped.
- [x] **FIX** — the nine chapters and gate wirings; the producer groups statements, escapes control characters and labels
  its count; the vhdl corrections.
- [x] **ADDRESSED (verified)** — `--check` OK tiers 1+2 for all ten books; `make -C rust mdbook_docs_gate`: all 10 book gates
  pass the new `grammar_reference_lockstep` step; the self-test 12 arms, including the two-statement rule and the control
  characters.
- [x] **NO REGRESSION** — the svpp page re-derived byte-identical apart from its re-labelled count rows (one row split in two) and the one sentence on rules written as several statements (`git diff` of the page: two lines out, three in); the generated
  inventories agree with the grouped counts (rtl_const_expr 26 / 18, vhdl 263 / 117, rtl_frontend 157 / 74, svpp 112 / 60);
  `report_family_status.sh --check-all` and `check_parser_book_currency.sh` OK.
- [x] **LOCKSTEP** — nine books (chapter, `SUMMARY.md`, glossary, HTML), nine book gates, the vhdl pages, the platform book.

### `.3` — the doctrine (✅ `done` 2026-11-04)

- `scripts/check_parser_book_lockstep.sh`: it first asks the producer to refuse an unknown family (rc 2) before trusting any
  verdict, then runs `--check` for every listed family. A missing page fails, and there is no pending class. ~1.1 s for the
  ten books. Registered as `PARSER-BOOK-LOCKSTEP` (registry, `DOCTRINE_ENFORCEMENT.md` §10, the doctrine chapter
  re-derived, *Gate Flow*'s count 47 → 48).

#### Acceptance Checklist (`.3`)

- [x] **ROOT CAUSE (WHY + WHERE)** — the book gates run in `mdbook_docs_gate` only, not at commit: a grammar edit committed
  without its book would be caught by CI, not refused. `make -n -C rust mdbook_docs_gate` names the book gates, and
  `.githooks/pre-commit` runs `scripts/check_doctrines.sh` alone.
- [x] **FIX** — the enforcer and its registration.
- [x] **ADDRESSED (verified)** — GREEN on the tree (`OK — all 10 per-parser books …`); RED: the json page's grammar sha
  altered → rc 1; the json page removed → `REFUSED (2)` from the producer, the doctrine `FAILED (2 → 1)`, rc 1; restored →
  rc 0.
- [x] **NO REGRESSION** — `report_doctrines.sh --check` equals a fresh derivation; the 48 doctrines PASS at the commit
  (the pre-commit hook); the svpp release's gates were not re-run, as nothing they read moved: their inputs are byte-identical
  apart from these docs.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md`, `docs/book/src/the-enforced-doctrines.md`, `docs/book/src/gate-flow.md`,
  `docs/book/src/parser-families.md`, this tree, `docs/TASK_TREE.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`.

### `.4` — worked-example replay (✅ `done` 2026-11-04)

- **The tool** `scripts/replay_book_examples.py` parses each example page's input (a `## Input` block, with the page's own
  `--profile`, with and without a trailing newline; the regex book's code spans in the heading and the prose above the
  block) with `rust/target/release/parseability_probe --parse-dump-ast`. It then looks for each published JSON block in the
  dump: as the envelope, as the typed tree, as any subtree, or, for a `"key": value` fragment, as an object carrying those
  pairs. A block that elides part of the tree (`...`, a `"..."` key, `<target>`) is counted as abbreviated and never passed.
  `--require-current-probe` replays a family only when the probe's `--parser-fingerprint` equals the sha256 of
  `generated/<family>_parser.rs`. The 1.0.9 probe reads all six families NOT EVALUATED, by name.
- **Measured first, on the `1.0.10` probe** (18 example pages in six books): 107 JSON blocks, 49 elided, 58 checkable. Of
  those, 55 reproduce and 3 show a tree the parser does not emit:
  1. regex *Empty regex*: published `"pattern": []`; the parser emits `"pattern": [[], []]`, the `[first, rest]` shape every
     pattern has.
  2. regex `\Qa\E{3}`: published a `quoted_literal` atom; the parser emits the plain atom `"a"` with its `{3}`. The page's
     own derivation reached that shape, then concluded *"the book entry above is correct"*. It is rewritten without the
     contradiction or the thinking aloud (*"Let me re-check. Actually…"*).
  3. vhdl *binary addition*: `name` published as `{"first": [[], "b"], "rest": []}`; the parser emits `[[[], "b"]]` (the
     list-shape corrections). The node is re-taken, and the page's walker, which read `node["name"]["first"][1]`, now reads
     `node["name"][0][1]`.
- **The replay is the doctrine's tier 3** (`scripts/check_parser_book_lockstep.sh`): an example that DIFFERS breaches; a
  stale probe or no probe is NOT EVALUATED, by name. RED: the vhdl node's old `{first, rest}` restored → `REPLAY-EXAMPLES:
  DIFFERS=1`, the doctrine rc 1 with the examples message alone; restored → rc 0.

#### Acceptance Checklist (`.4`)

- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: three example pages. WHY: a worked example is captured once by hand, and no
  instrument replays it; each of the three was captured before a shape change (the vhdl one before the `1.0.3` list-shape
  corrections) and never re-taken. Diagnosed by `--parse-dump-ast` on each page's input, the subtree diff naming the field
  (`.lhs.lhs.lhs.name`: published `{"first": …}`, parsed `[[…]]`).
- [x] **FIX** — the three blocks re-taken from the probe, their prose and the vhdl walker corrected; the replay tool; tier 3.
- [x] **ADDRESSED (verified)** — `REPLAY-EXAMPLES: abbreviated=49 reproduces=58`, 0 DIFFERS; the RED arm above.
- [x] **NO REGRESSION** — the 55 blocks that reproduced before the fixes still reproduce (the svpp single-define example
  byte-identical as in `.1`); every grammar-reference page OK tiers 1+2; the doctrine chapter equals a fresh derivation.
- [x] **LOCKSTEP** — the regex and vhdl pages and HTML, `DOCTRINE_ENFORCEMENT.md`, the registry row, the doctrine chapter,
  this tree, `docs/TASK_TREE.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`.

### `.5` — the template column of a JSON-carrier table, read against the grammar (`todo`, opened 2026-12-24)

- **Found 2026-12-24** while writing the SystemVerilog book for `1.0.257` (`SV-AST-SHAPE-FIDELITY.19` to `.25`). Six rows
  of `docs/systemverilog_parser_book/src/json-carrier.md` gave a template the grammar no longer writes, and no gate had
  seen it. Four of them came from no change of this release:
  - `udp_input_declaration`'s `identifiers` and `list_of_cross_items` said `{first, rest}` and `{first, second, rest}`, which
    the grammar has not written since 2026-05-08 (`SV-Slice-58`);
  - `modport_simple_ports_declaration` said `{direction, port}` (since 2026-07-23 `ports: [$2, $3::2*]`);
  - `non_keyword_identifier` said `-> $2`, a bare string (since 2026-08-19 `{body: …}`).
  A text check cannot see this: tier 1 derives the Grammar Reference pages, and tier 3 replays only JSON blocks.
- **The census** (a scratch script, `rust/target/eng171/sv257/carrier_census.txt`, ignored): each row
  `` | `rule` | `-> TEMPLATE` `` has its field names compared with the grammar's alternatives for that rule. It ran after
  the two list rows above had been corrected by reading. Of 142 rows, 4 disagreed: `non_keyword_identifier` and
  `modport_simple_ports_declaration`, stale; `seq_block` and `par_block`, which describe the twin their dispatcher passes
  through, right. Ten rows name rules with no template (pass-through rules). The census reads field names only, so a
  stale description beside the right fields (`udp_input_declaration`) is beyond it.
- **Repair, planned.** The census becomes tier 4 of `scripts/check_parser_book_lockstep.sh` for every book with a
  JSON-carrier page. A row's field names must be those of one of its rule's alternatives, or the row must say which
  twin or alternative it describes. A row that names a rule the grammar has deleted must say so (`retired in`, as the
  pages already write).
- **Done when** a red control proves it: a row's field renamed back (`ports` → `port`) breaches tier 4, and the six
  books' pages give 0 disagreements.

## Current Frontier

`.5` (`todo`). Also a follow-up worth its own leaf: the 49 elided example blocks are not machine-checkable; writing them in full, or as checkable fragments, would bring them under tier 3.

## Decisions

- 2026-11-04 — derive from the raw AST, not the grammar text: one reader of the language (the frontend), never two.
- 2026-11-04 — tier 1 keys on the grammar's BYTES, not its raw AST: a comment edit then also re-derives the page. That is
  one command, and it is what makes "a grammar change carries its book" true without a binary.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| date | leaf | evidence |
|---|---|---|
| `2026-11-04` | `.1` | `--check` OK tiers 1+2 (224 rules); RED arms BREACHED / STALE / REFUSED / tier-2 NOT EVALUATED; self-test 10/10; the svpp book gate passes with the new step; the single-define example byte-identical on the 1.0.10 probe |
| `2026-11-04` | `.2` | ten pages OK tiers 1+2; three producer defects found by the first derivation, fixed; self-test 12/12; the vhdl book four releases behind, corrected |
| `2026-11-04` | `.3` | the doctrine GREEN (1.06 s), RED on a stale page and on a missing page, restored GREEN |
| `2026-11-04` | `.4` | 58 checkable example blocks: 55 reproduced, 3 re-taken, then 58 / 58; 49 elided counted; tier 3 RED on a restored stale node |

## Commit Log

| date | slice | leaf | summary |
|---|---|---|---|
| `2026-11-04` | `PGEN-SV-CORPUS-GRAD-0476` | `.1` | the instrument + the svpp book in lockstep, in the svpp `1.0.10` release commit |
| `2026-11-04` | `PGEN-PARSER-BOOK-LOCKSTEP-0001` | `.2` `.3` | the nine other books, the producer's three fixes, the vhdl audit, the doctrine |
| `2026-11-04` | `PGEN-PARSER-BOOK-LOCKSTEP-0002` | `.4` | worked-example replay; three stale examples re-taken; the doctrine's tier 3 |

## Changelog

- `2026-11-04`: tree created on the director's order; `.1` done in the svpp `1.0.10` release commit; `.2` – `.4` opened.
- `2026-11-04`: `.2` and `.3` done (`PGEN-PARSER-BOOK-LOCKSTEP-0001`); `.4` the frontier.
- `2026-11-04`: `.4` done (`PGEN-PARSER-BOOK-LOCKSTEP-0002`); the tree's leaves are all done.
- `2026-11-19`: the mechanism changed, under `REPO-HYGIENE.3` item 9 (`PGEN-REPO-HYGIENE-0071`, which owns it): the
  Grammar Reference block is no longer kept in each page and held in two tiers; the book renders it from the raw AST
  each time it is built (`scripts/mdbook_derived_blocks.py`, class `build`), and `--check` holds the block empty in the
  page, the book running the preprocessor, and the render where the debug `ast_pipeline` exists. `--write` is retired.
  This tree's leaves stand as written for what they built; the leaf of `REPO-HYGIENE.3` holds the change and its proof.
