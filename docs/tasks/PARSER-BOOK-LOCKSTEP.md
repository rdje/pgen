# PARSER-BOOK-LOCKSTEP: every per-parser book in lockstep with its EBNF

## Metadata

- Tree ID: `PARSER-BOOK-LOCKSTEP`
- Status: `active`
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
  Status: `active`
  Children:
  - `.1` ✅ `done` (2026-11-04, `PGEN-SV-CORPUS-GRAD-0476`, the svpp `1.0.10` release commit) — the instrument, and the
    `systemverilog_preprocessor` book in lockstep with its EBNF.
  - `.2` `todo` — the other nine books: each gets its derived chapter, its book-gate wiring and a present-tense facts
    audit (the drift table in `.1` is the starting measurement).
  - `.3` `todo` — the pre-commit doctrine `PARSER-BOOK-LOCKSTEP` over the closed population (tier 1 always, tier 2 when
    the binary is present), registered in `scripts/check_doctrines.sh`, `DOCTRINE_ENFORCEMENT.md` and the platform
    book's doctrine chapter.
  - `.4` `todo` — worked-example replay: every worked example's JSON in every book re-derived on the current release
    probe; a mismatch is either re-taken or labelled with the release it shows.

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

## Current Frontier

`.2` (the other nine books) and `.3` (the doctrine), then `.4`.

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

## Commit Log

| date | slice | leaf | summary |
|---|---|---|---|
| `2026-11-04` | `PGEN-SV-CORPUS-GRAD-0476` | `.1` | the instrument + the svpp book in lockstep, in the svpp `1.0.10` release commit |

## Changelog

- `2026-11-04`: tree created on the director's order; `.1` done in the svpp `1.0.10` release commit; `.2` – `.4` opened.
