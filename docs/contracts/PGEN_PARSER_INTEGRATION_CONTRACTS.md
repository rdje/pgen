# docs/contracts/PGEN_PARSER_INTEGRATION_CONTRACTS.md

## Purpose
Define the version-controlled downstream integration-contract surface for parser families published by PGEN.

These documents exist so a downstream project can be pointed at one stable `.md` file for the parser family it wants to consume, instead of reverse-engineering readiness from chat history, scattered gate names, or internal Rust modules.

Issue-reporting protocol for any integrated parser:
- `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`
- `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`

## Rule
- Every current and future parser family that PGEN publishes for downstream consumption must have a tracked integration-contract document.
- If a parser family does not yet have a stable downstream host API, its family document must say that explicitly instead of implying readiness.
- A parser family should not claim painless downstream integration unless its family document, its stable API surface, and at least one executable gate agree.
- If a parser family is actively published for downstream consumption, its family document must publish:
  - a contract version
  - a parser release version
  - a last-updated stamp
- Parser release versions are not just git provenance aliases:
  - downstream bug reports should cite them
  - fixes should land in them
  - contract-changing or capability-widening releases should bump them intentionally

## Current Family Documents

| Family | Integration Contract | Primary Stable Surface | Notes |
|---|---|---|---|
| `systemverilog` | `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` | `pgen::embedding_api` | Nexsim-facing host profile contract. |
| `systemverilog_preprocessor` (the preprocessing SERVICE — the expander over the svpp AST) | `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md` | today: `pgen::preprocessing_stage::stage_for("systemverilog")` in-process and `ast_pipeline --preprocess systemverilog` as a tool; the typed API (`pgen::families::systemverilog::preprocessing_service::{preprocess, preprocess_str}` over a `FileProvider`), `parseability_probe … --preprocess --emit-preprocessed [--emit-source-map]` and the typed refusal since `SVPP-EXPANSION.9.2` | `1.0` (2026-10-20; held to the code by `SVPP-EXPANSION-CONTRACT-CURRENCY`); the expander over the svpp AST itself is `.9.3` |
| `systemverilog_preprocessor` | `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` | `rust/src/families/systemverilog/preprocessor.rs` runtime stage (the SystemVerilog family's component since `ENGINE-UNIVERSAL-SERVICES.113`) | Explicitly documents that a generic public embedding API is not published yet. |
| `vhdl` | `docs/contracts/PGEN_VHDL_PARSER_INTEGRATION_CONTRACT.md` | `pgen::embedding_api` | Nexsim-facing host profile contract. |
| `json` | `docs/contracts/PGEN_JSON_PARSER_INTEGRATION_CONTRACT.md` | `pgen::embedding_api` | RFC 8259 and ECMA-404 as the default profile `rfc_8259`, RFC 4627 as `rfc_4627`. First release `1.0.0`, 2026-12-17. |
| `regex` | `docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md` | `pgen::embedding_api` | Downstream-ready regex contract for RGX and other regex consumers; the current release/contract versions are declared AUTHORITATIVELY in that document's Contract Identity block (kept in machine lockstep with `parser_embedding_api_contract()` by the `PGEN-RGX-0091` drift gate) — as of 2026-07-21: release `1.1.106`, integration contract `1.1.109`. |
| `return_annotation` | `docs/contracts/PGEN_RETURN_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md` | `pgen::embedding_api` annotation parse API | Family-specific contract layered on top of the aggregate annotation proof spine. |
| `semantic_annotation` | `docs/contracts/PGEN_SEMANTIC_ANNOTATION_PARSER_INTEGRATION_CONTRACT.md` | `pgen::embedding_api` annotation parse API | Family-specific contract layered on top of the aggregate annotation proof spine. |

## Downstream Project Contract Documents

| Downstream | Contract | Status | Notes |
|---|---|---|---|
| `PNR` | `docs/contracts/PGEN_PNR_PARSER_INTEGRATION_CONTRACT.md` | Demand captured; parser-family releases pending | Captures PNR's 2026-04-10 inbound request for LEF, DEF, Liberty, SDC, Verilog structural netlist, and SPEF parser crates plus API/release expectations. |

## Required Shape For Each Family Document
- `Purpose`
- `Contract Identity`
- `Source Of Truth`
- `Stable Integration Surface`
- `Build / Availability Requirements`
- `Validation / Release Gates`
- `Scope / Non-Goals`

Recommended additions when a family is actively consumed by another project:
- a downstream-specific checklist
- representative pass/fail examples
- explicit startup checks
- a short “what this does not promise” section
- a pointer to `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`

## Engine-Wide Behaviour Changes

Some behaviour a consumer sees belongs to the ENGINE, not to any one grammar: the generated parsers
share a built-in layout skipper, so a change there moves the accept set of every family whose grammar
does not claim the introducer as a token of its own. Such a change has no grammar revision and no
per-family release to hang itself on, so it is recorded here once, per-family ledger rows link to it,
and each family's own contract keeps its own version.

### 2026-12-29 — an inline group's first alternative keeps its own tree (`ENGINE-UNIVERSAL-SERVICES.189`)

One engine change, one emission chain (`PGEN-SV-AST-SHAPE-FIDELITY-0019`). In a rule written `( a | b ) …` with a template,
the engine gave the group's first alternative the rule's own template, so the field holding the group got a whole object,
with `<invalid_sequence_access>` where the template's places had no element. Now each alternative of the group gives its
own default. Read on every family's corpus, `1.0.256`'s release probe against `1.0.257`'s:

| Family | Release | Verdicts moved | Trees moved | What moved |
|---|---|---|---|---|
| `systemverilog` | `1.0.257` | 0 of 16,336 | 2,931 (`sv_2017`) | the changes of `SV-AST-SHAPE-FIDELITY.19` to `.25`, made on this engine; every moved place is one of them |
| `vhdl` | `1.0.12` | 0 of 13,723 | 39 | `+v`'s `sign` (`VHDL-0014`); `exit`, rewritten in the grammar as two fields (`VHDL-0015`) |
| `rtl_frontend` | `1.0.7` | 0 of 133 | 4 | the member of `import p::*;` (`RTL-FE-0003`) |
| `systemverilog_preprocessor` | `1.0.30`, unchanged | 0 of 16,251 | 0 | nothing (its code changes, 2,304 bytes) |
| `regex` | `1.1.122`, unchanged | 0 of 4,682 × 2 profiles | 0 | nothing (its code changes) |
| `json`, `rtl_const_expr`, `ebnf` | unchanged | 0 | 0 | nothing (`json` and `rtl_const_expr` are byte-identical) |

### 2026-12-18 — memory in line with the depth, a deep text refused and never fatal, a comment in front of a token that begins like it (`ENGINE-UNIVERSAL-SERVICES.163`, `.164`, `.165`, `.174`, `.175`, `.178`, `.179`)

Seven engine changes, one emission chain (`PGEN-SV-AST-SHAPE-FIDELITY-0017`), every family re-emitted and given a release number:

- **`.163`** — a parse's memory grows in line with the depth of the text, no longer with its square.
- **`.164`** — a rule refused for lack of stack ends the parse with `The text nests deeper than this parse can follow at position …`;
  it is no longer taken as a mismatch, so the refusal does not grow with the depth past the boundary.
- **`.178`** — the build of the tree is bounded by the stack the parse was given: a text the parse accepted can no longer end the
  process (exit code `134`) while its tree is built. Readings past each family's boundary: 230 texts, none ended the process.
- **`.179`** — a refusal through the AST-dump entries carries what the verdict entries say (`REGEX-0189`).
- **`.165`** — a token takes the bytes where a comment opens only if it reads the comment's whole opening: `/` no longer stops a
  `/* … */` or `//` comment in front of it from being skipped.
- **`.174`, `.175`** — for a consumer of the library itself: `parse_harness_interpreter::interpret_parse` starts at the rule
  the grammar declares `@entry: true`, as the command line does (it started at a helper of the left-recursion pass, so `8-3-1`
  was refused), and refuses a grammar that declares none with `InterpretError::Load`; a grammar file whose name is no Rust
  identifier (`repair-base.ebnf`) generates a parser whose type name is one (`RepairBaseParser`), where generation panicked.

Measured on the release candidate, one parse at a time, a 24 GiB host (a parse stack of 384 MiB):

| Family | Release | Peak memory at 400 levels, before → after | Deepest text accepted | Verdicts moved by `.165` |
|---|---|---|---|---|
| `systemverilog` | `1.0.256` | 107.9 → 43.3 MB (nested casts) | 7,126 casts | none (`trivia` reads comments itself) |
| `systemverilog_preprocessor` | `1.0.30` | 101.6 → 15.9 MB (nested `` `ifdef ``) | 105,301 | none |
| `vhdl` | `1.0.11` | 73.6 → 7.3 MB | 142,094 parentheses | `4 /* x */ / 2` refused → accepted (`VHDL-0013`) |
| `json` | `1.0.1` | 19.4 → 6.2 MB | 66,820 arrays, 64,446 objects | none (no comments) |
| `regex` | `1.1.122` | 26.6 → 13.1 MB at 200 (250 is PCRE2's limit) | 250 groups | none (no layout skipper) |
| `rtl_frontend` | `1.0.6` | 200.9 → 9.9 MB | 62,236 parentheses | none |
| `rtl_const_expr` | `1.0.4` | 204.7 → 8.1 MB | 79,689 parentheses | `1 /* c */ / 2` refused → accepted (`RTL-CE-0003`) |

Otherwise no verdict and no tree of the families' corpora moves (`ENGINE-UNIVERSAL-SERVICES.165`'s sweep). One cost remains:
for VHDL, `rtl_frontend` and `rtl_const_expr`, a text just past the boundary, which the parse accepts and the build cannot follow,
is refused rightly but in about 1.8 s (`ENGINE-UNIVERSAL-SERVICES.181`, after this release).

### 2026-12-17 — a parser skips the comments its grammar declares, and no other (`ENGINE-UNIVERSAL-SERVICES.161`)

Through the artifacts shipped before this date the engine skipped three comment marks in every language: `#` and `//` to the end
of the line, and `/* … */`. A grammar lost one of them only when it used the mark as a token of its own. So JSON had comments,
VHDL had `//`, and a constant expression had `#`, and no line of those grammars said so. The engine knows no comment now. A
grammar declares the comments of its language in one line, and the generated parser skips those:

```ebnf
@comments: [ { open: "--" }, { open: "/*", close: "*/" } ]
```

A grammar without the line has no comments. A declared comment is skipped behind the last token too.

**What a consumer sees**, measured on ten parsers before and after with each mark between two tokens and behind the last one:

| Family | Refused now | Accepted now | Ledger |
|---|---|---|---|
| `json` | `#`, `//`, `/* */` | nothing new | `JSON-0001` |
| `vhdl` | `//` | a `--` comment behind the last token | `VHDL-0010` |
| `rtl_const_expr` | `#` | nothing new | `RTL-CE-0002` |
| `systemverilog`, `systemverilog_preprocessor`, `rtl_frontend`, `regex`, `return_annotation`, `semantic_annotation` | nothing | nothing new | none |

(`ebnf`, not a published family, refuses a block comment between the tokens of a rule, where its notation never allowed one.) No tree
of a text that was accepted before and is accepted now moves by this change.

### 2026-09-15 — an unterminated block comment is no longer layout (`ENGINE-UNIVERSAL-SERVICES.107`)

Through the artifacts shipped before this date, the built-in comment arm advanced past a `/*`, scanned
for `*/`, and — on reaching the end of input without one — KEPT the bytes consumed. An unterminated
block comment was therefore layout: a file whose entire text is `/*` parsed, and so did any file that
ended inside a comment. IEEE 1800-2017 §5.4 states the rule in one sentence (*"A block comment shall
start with /\* and end with \*/"*), and every grammar in the tree that spells its own comment token
agrees by requiring the closer; the bytes simply never reached it. The arm now REWINDS to the opener
and stops skipping, so the grammar's own terminal refuses the text where it stands.

**What a consumer sees.** Input that ends inside a block comment is now REJECTED, at the `/*` rather
than at end of input. Nothing else moves: the skipper consumes strictly less, so the accept set can
only narrow, and every input whose verdict is unchanged takes the identical path. Measured on the
SystemVerilog corpus (16 336 files, three profiles) against a parser built from the previous commit:
`ast_moved=0` on all three profiles and exactly three files' verdicts moved, each one a file ending
inside a comment.

**Which families moved, measured per family rather than assumed** (a file ending in `/*` versus the
same file with the comment closed, on the previous artifact and on this one):

| Family | Artifact re-emitted | Accept set moved | Evidence |
|---|---|---|---|
| `systemverilog` | yes | yes | corpus lanes `sv_2017` 9 847 → 9 844, `sv_2023` 9 872 → 9 869, `verilog_2005` unchanged; ledger `SV-0107` |
| `vhdl` | yes | yes | `entity e is end entity; /*` PASS → REJECT, the closed form unchanged; ledger `VHDL-0007` |
| `return_annotation` | yes | yes | `{kind: "x"} /*` PASS → REJECT, the closed form unchanged; ledger `RETANN-0002` |
| `rtl_frontend` | yes | yes | `module m; endmodule /*` PASS → REJECT, the closed form unchanged |
| `rtl_const_expr` | yes | yes | `1 + 2 /*` PASS → REJECT, the closed form unchanged |
| `json` | yes | yes | `{"a": 1} /*` PASS → REJECT, the closed form unchanged |
| `systemverilog_preprocessor` | yes | **not observed** | its own `inline_trivia` claims the bytes before the engine's skipper is reached; four shapes tried (`` `define A 1 /* ``, `` `timescale 1 ns / 1 ps /* ``, `` `include "x.svh" /* ``, a bare `/*` line) and all four parse before and after |
| `regex` | no | no | `@whitespace_sensitive`: it emits no layout skipper at all |
| `semantic_annotation` | no | no | declares `"/*"` as its own literal token, which suppresses the engine's arm |

(`ebnf` and `scratch` are not published families; both declare `"/*"` themselves and re-derive
byte-identically.)

## Operational Rule
- When a downstream project asks “how do I integrate parser X?”, point it first to the family document listed here.
- When a downstream project reports a released-parser bug, require the repro bundle from `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md` and log the accepted report in `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` under the matching parser family/profile.
- GitHub is not required for that loop; local git-tracked records in PGEN plus zero-or-more downstream consumer repos are sufficient.
- When the family document and the code disagree, fix the upstream source of truth first, then bring the family document back into parity.
- When a new parser family becomes a real downstream target, add its family document here in the same change that exposes or stabilizes the host surface.
