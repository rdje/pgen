# Changelog Index

This chapter is an index — pointers into the documents that carry the full changelog detail, plus the short list of releases relevant to this book. Use it to find what changed in a given release.

## Where the canonical changelogs live

| Source | Granularity | Purpose |
|---|---|---|
| `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md` | Per-release shape change | **The authoritative contract.** Its "Schema Versioning" table and per-release Highlights sections list the AST shape changes consumers care about. Where this book and the contract disagree, the contract wins. |
| `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` | Per-bug | When a downstream bug is accepted and fixed in a release, the ledger row records the input/output shape change and the fix proof. |
| `CHANGES.md` (root) | Per-release | Human-readable summary of all repository changes, rtl_frontend among them. |
| Git tags + commit log | Commit-by-commit | The most granular source — use for diffs once you know which release to inspect. |

When investigating "what changed and why," start with the contract document, drop down to the bug ledger for specific accepted bugs, and fall back to git for diffs.

## Why this index is short by design

The SystemVerilog parser's changelog index is long because its return-annotation campaign landed rule-by-rule across 115 slices, each bumping the schema version and getting its own row. **The rtl_frontend grammar is different: it was typed across a small number of grouped slices — RTL-FE-Slice-1..7, all landed together on 2026-05-14 — plus the `RTL-FE-0001` follow-up correctness fix (schema `2`, 2026-05-16), the `1.0.3` POST-SV-AUDIT batch (15 Category-A list-shape corrections + the `RTL-FE-0002` `event_control_list` fix, schema `3`, 2026-05-17), and the `1.0.4` `RTL-FE-CLOSURE.9` bare-ANSI-port acceptance fix (schema stays `3`, additive, 2026-06-13), so the rtl_frontend schema timeline has just six entries.** This is also unlike the VHDL grammar, which was typed in a single comprehensive batch (`VHDL-Slice-1`); rtl_frontend used seven grouped slices rather than one batch or a long campaign. Either way, the result is the same: this is the intended state, not an incomplete index. Subsequent shape-affecting slices, if any, will each add a contract Highlights section, a [Schema Versioning](schema-versioning.md) row, and an entry below.

## Releases relevant to this book

This book is **live** and tracks current main HEAD. The six entries below mirror the "Schema Versioning" table in `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md`; the contract is authoritative for the live state.

### 1.0.7 / Contract 1.0.7 — ENGINE-UNIVERSAL-SERVICES.189 (`PGEN-SV-AST-SHAPE-FIDELITY-0019`, 2026-12-29), ledger `RTL-FE-0003`: `import p::*;` gives its member, **schema 3 → 4**

Read on the release's compiled parser against `1.0.6`'s on the same text (2026-12-24).

| Text | Through `1.0.6` | Since `1.0.7` |
| --- | --- | --- |
| `import p::*;` | `member: {member: "<invalid_sequence_access>", package: "<invalid_sequence_access>"}` | `member: [[], "*"]` |
| `import p::x;` | `member` is the token list that ends `[[], "x"]`, as `package` ends `[[], "p"]` | unchanged |

- **Cause.** The engine: an inline group's first alternative took its rule's template. The repair gives it its default.
- **Schema 3 → 4.** A field that held `<invalid_sequence_access>` now holds its value, and this family steps the
  schema for that: the `1.0.2` repair of `RTL-FE-0001` did (1 → 2), because the shape a consumer reads changed. No
  field is renamed.
- A token is the raw pair `[layout, text]` here, as everywhere in this family (`RTL-FE-REQUIREMENTS.5`, open).

### 1.0.6 / Contract 1.0.6 — ENGINE-UNIVERSAL-SERVICES.163, .164, .178 and .179 (`PGEN-SV-AST-SHAPE-FIDELITY-0017`, 2026-12-18): memory in line with the depth, a deep text refused (schema stays 3)

A nested expression costs memory in line with its depth: 400 nested parentheses in an `assign` take 9.9 MB, 200.9 MB before.
With the parse stack of a 24 GiB host, 62,236 levels parse in 0.28 s; a deeper text is refused with
`The text nests deeper than this parse can follow at position …` and never ends the process. `1.0.6` is also the first number after
the comments of 2026-12-17 (`ENGINE-UNIVERSAL-SERVICES.161`): the grammar declares `//` and `/* */`, and `module m; endmodule /*`
is refused. No verdict and no tree of the parity and shape contracts moves.

| Text | before | `1.0.6` |
|---|---:|---:|
| `assign y = (…(a)…);`, 400 levels | 200.9 MB | 9.9 MB |
| the same, 62,236 levels | not read | 0.28 s, accepted |

### 1.0.5 / Contract 1.0.5 — `RTL-FE-CLOSURE.10` keyword word-boundary fix (schema stays 3, additive)

- **What changed:** identifiers that start with a reserved-keyword spelling (`input_data`, `reg_file`, `format`, `orange`, `iffy`) are now **accepted**; they were wrongly rejected because keyword rules `kw_X := trivia "literal"` had no word boundary, so `non_keyword_identifier`'s `!kw_X` negative lookaheads failed on a keyword *prefix*.
- **Fix:** each keyword regex embeds a `\b` word boundary (`kw_if := trivia /if\b/`), the proven systemverilog_preprocessor idiom; a keyword matches only as a whole word.
- **Schema-version milestone:** `1.0.5` (parser release `1.0.5`). **AST-dump schema stays `3`** — additive; every `1.0.4`-accepted input produces a byte-identical dump; inventory unchanged at 157 / 74 (keyword rules carry no return annotation).
- **Accept set:** expanded — keyword-prefixed identifiers accepted; exact whole-word keywords still rejected as identifiers; positive keyword parsing unchanged (byte-identical AST). Curated generated-contract manifest gains 2 keyword-prefixed-identifier ACCEPT samples (130 samples / 98 accepts / 32 rejects).
- **Known residual:** regex `\b`'s `\w` excludes `$`, which `simple_identifier` allows, so `keyword$…` identifiers (e.g. `if$x`) are still rejected; a precise no-layout boundary is future work.

### 1.0.4 / Contract 1.0.4 — `RTL-FE-CLOSURE.9` bare-ANSI-port acceptance fix (schema stays 3, additive)

The `RTL-FE-CLOSURE.9` leaf closed a real generated-parser acceptance gap surfaced by the certificate-coverage reach probes: bare ANSI ports — `input R` / `output R` / `inout R` (direction + name, no data type, no packed range) — were **rejected** at `1.0.3` though the handwritten baseline (intent oracle) accepted them. Landed 2026-06-13.

- **Schema-version milestone:** `1.0.4` (first parser release: `1.0.4`). **AST-dump schema stays `3`** — the change is **additive** (a previously-unparseable construct now parses) and every `1.0.3`-accepted input produces a **byte-identical** dump.
- **Root cause:** in `port_group := port_direction data_type? packed_range? port_item …` the greedy PEG `data_type?` — whose `named_data_type := identifier` alternative matches **any** bare identifier — absorbed the port *name*, leaving nothing for `port_item` ("did not consume full input at position 0"). With an explicit type or packed range, `data_type?`/`packed_range?` consumed *that* and the name survived, so only the bare form failed.
- **Fix:** `port_group` now has **two branches** (mirroring the existing `parameter_declaration_head` `&( data_type identifier )` lookahead idiom already in the grammar) — a typed branch `port_direction &( data_type packed_range? port_item ) data_type packed_range? port_item …` that only takes a leading `data_type` when a positive lookahead confirms a port name still follows it (allowing an optional `packed_range` between the type and the name), and a no-type branch `port_direction packed_range? port_item …` for the bare form. Engine untouched (parser-agnostic, grammar-level); no new EBNF construct.
- **Annotation count:** **156 → 157** on the same **74 distinct rules.** The new no-type branch carries its own `return_object` annotation `{direction: $1, data_type: [], packed_range: $2, ports: [$3, $4::3*]}`; the typed branch's annotation re-indexes around the lookahead (`data_type: $3`, etc.). The AST shape both branches emit is the unchanged `{direction, data_type, packed_range, ports}` object (bare ports carry `data_type: []`).
- **Accept set:** **expanded** — bare ANSI ports now accepted; typed/ranged/named-type ports unchanged (byte-identical AST). The curated generated-contract manifest gains 3 bare-ANSI-port ACCEPT samples (128 samples / 96 accepts / 32 rejects).
- **Certificate coverage:** `port_list` / `port_group` / `port_item` / `port_direction` / `kw_input` / `kw_output` / `kw_inout` now **witnessed** (were UNKNOWN); rtl_frontend `UNKNOWN` 71 → 66 (deterministic at seeds 0/7, `spf=0`).
- **Bug ledger:** **none** — rtl_frontend is `In Progress`, not a released parser (per `docs/book/src/roadmap-and-live-status.md`).
- **Machine-checkable inventory:** `generated/rtl_frontend_return_annotations.json` (157 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/rtl_frontend_v1.json` (157 entries, `port_group` now has branch 0 + branch 1).
- **Per-rule shapes:** [Top-Level Rules](rules-top-level.md) → port family.

### 1.0.3 / Contract 1.0.3 — POST-SV-AUDIT Category-A batch + `RTL-FE-0002` `event_control_list` fix (schema 2 → 3)

The POST-SV-AUDIT.2.2 static classification pass (`docs/POST_SV_AUDIT_LEDGER.md`, tracked `PGEN-POST-SV-AUDIT-0003`) found **15 static-conclusive Category-A raw-envelope list rules** plus one inline-alternation-`$N` corruption (`RTL-FE-0002`, `event_control_list`) in `grammars/rtl_frontend.ebnf`. Landed 2026-05-17. Follows POST-SV-AUDIT.2.1 (`systemverilog_preprocessor` `macro_formals`, `PGEN-POST-SV-AUDIT-0002`, sv_preprocessor 1.0.3 / schema 3).

- **Schema-version milestone:** `1.0.3` (first parser release: `1.0.3`).
- **AST-dump schema version:** `3` — the integer consumers **pin** from the contract (it is **not** a field of `AstDumpPayload`, whose real fields are `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`).
- **What changed (1) — 15 Category-A list-shape corrections (NOT parser bugs):** `parameter_declaration_sequence`, `port_list`, `port_group`, `genvar_declaration`, `module_instantiation`, `parameter_override_list` (named+positional), `port_connection_list` (named+positional), `net_declaration`, `assignment_target` (concat), `repetition_expr`, `concatenation_expr`, `scoped_identifier`, `enum_type`, `struct_union_field` no longer expose the raw `{first, rest}` (resp. `{…, first, rest}`) iteration envelope (`rest` was the raw `[[sep, item], …]` separator envelope). Each is corrected to the canonical extraction-spread `[$N, $M::K*]`: the five bare-list rules emit a clean **top-level array**; the others keep their leading typed fields and carry the element list in a single named field (`ports` / `instances` / `items` / `names`). No `<invalid_sequence_access>` — a clean shape improvement, **not** logged in the bug ledger.
- **What changed (2) — `RTL-FE-0002` correctness fix:** `event_control_list` bound a bare positional `$4` to an **inline alternation** `( comma | kw_or )` iteration lead (same emit-time corruption class as `RTL-FE-0001`, but **not** a `binop_chain` level), so `procedural_block.event_control` surfaced `"<invalid_sequence_access>"` for multi-entry sensitivity input. The inline alternation was lifted into a new **un-annotated** named rule `event_separator := comma | kw_or` and the separator dropped → `event_control_list := at lparen event_control_item ( event_separator event_control_item )* rparen -> [$3, $4::2*]`. `event_control` is now a clean `[{edge, expr}, …]` list.
- **Annotation count:** **156 / 74 — UNCHANGED.** The bare-list Category-A rules flip `return_object` → `return_array`; the `{…, items/ports/names: […]}` ones stay `return_object` with a new `normalized_text`; the new `event_separator` is an un-annotated alternation, not in the inventory. No count delta.
- **Accept set:** unchanged — no grammar acceptance change, purely the annotation form + the `event_separator` separator lift.
- **Contract section:** `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md` → "AST-Shape Corrections — 1.0.3 (POST-SV-AUDIT) — 15 Category-A raw-envelope list rules → clean lists; `RTL-FE-0002` `event_control_list` inline-alternation fix; schema 2 → 3".
- **Bug ledger:** `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` → `RTL-FE-0002` (status `Released`, fixed in parser release `1.0.3` / schema `3`). The 15 Category-A corrections are **not** bug-ledger rows (clean shape improvement) — tracked via `docs/POST_SV_AUDIT_LEDGER.md` and the contract.
- **Machine-checkable inventory:** `generated/rtl_frontend_return_annotations.json` (156 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/rtl_frontend_v1.json` (re-locked with a new `cat_a_shapes` sample).
- **Per-rule shapes:** [Top-Level Rules](rules-top-level.md).

### 1.0.2 / Contract 1.0.2 — RTL-FE-0001 correctness fix: `binop_chain.rest` (schema 1 → 2)

A worked-example pass surfaced that the `1.0.1` baseline shipped one shape defect — the same systemic inline-operator-alternation-`$N` class fixed for `rtl_const_expr` (RTL-CE-Slice-2 / `RTL-CE-0001`) and `systemverilog_preprocessor` (`SVPP-0001`). Landed 2026-05-16.

- **Schema-version milestone:** `1.0.2` (first parser release: `1.0.2`).
- **AST-dump schema version:** `2` — the integer consumers **pin** from the contract (it is **not** a field of `AstDumpPayload`, whose real fields are `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`).
- **What changed:** the ten `binop_chain` levels' `rest` no longer emits `"<invalid_sequence_access>"` (plus a malformed nested `{level, lhs:["","<op>"], rest:<invalid>}` object) for multi-operand input. The five inline operator alternations were lifted into five **named, un-annotated** rules — `equality_op := eqeq | ne`, `relational_op := less_equal | lt | ge | gt`, `shift_op := shl | shr`, `additive_op := plus | minus`, `multiplicative_op := star | slash | percent` (the proven RTL-CE-Slice-2 / `systemverilog.ebnf` `binary_operator` idiom). Each level's `rest: $2` now captures the clean `[ [op-envelope], operand ]` iteration array (operator token text at `entry[0][1]`, `[]` when no operator). The five `binop_chain` level annotations are **unchanged** — only the inline `( a | b )` became a named rule.
- **Annotation count:** **156 / 74 — UNCHANGED.** The five `*_op` rules are un-annotated alternations and are not in the inventory; only the `binop_chain.rest` shape changed and the schema/release version bumped.
- **Accept set:** unchanged — no grammar acceptance change, purely the alternation lift.
- **Contract section:** `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md` → "Release 1.0.2 / Contract 1.0.2 Highlights — RTL-FE-0001 correctness fix (binop_chain.rest); schema 1 → 2" and "Resolved Defects — `RTL-FE-0001`".
- **Bug ledger:** `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` → `RTL-FE-0001` (status `Released`, fixed in parser release `1.0.2` / schema `2`).
- **Worked example:** [Worked Example: Binary Addition](examples-binary-addition.md) — the schema-`2` corrected shape with the pre-fix history kept.
- **Machine-checkable inventory:** `generated/rtl_frontend_return_annotations.json` (156 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/rtl_frontend_v1.json` (new `assignment_expr` regression sample).

### 1.0.0 / Contract 1.0.1 — RTL-FE-Slice-1..7: full grammar typed (156 annotations / 74 rules)

The initial typing campaign, covering the entire `grammars/rtl_frontend.ebnf` surface across **seven grouped slices** that landed together on 2026-05-14.

- **Schema-version milestone:** `1.0.0` (first parser release: `1.0.1`).
- **AST-dump schema version:** `1` — the integer consumers **pin** from the contract (it is **not** a field of `AstDumpPayload`, whose real fields are `dump_json`/`truncated`/`full_bytes`/`emitted_bytes`).
- **Annotation count:** **156** (was `1` / pre-typing baseline) on **74 distinct rules**. The campaign was structured as: dispatch wrappers (slice 1 — `design_item` / `package_item` / `module_item` / `generate_item`); keyword/operator leaves (slice 2); expression dispatch + procedural blocks (slice 3); the ten-rule `binop_chain` hierarchy (slice 4 — `logical_or_expr` → `logical_and_expr` → `bit_or_expr` → `bit_xor_expr` → `bit_and_expr` → `equality_expr` → `relational_expr` → `shift_expr` → `additive_expr` → `multiplicative_expr`); declarations + module structure (slice 5); parameter/port rules (slice 6); and the module-instantiation / ports / statements / signals / datatypes mass batch (slice 7).
- **Accept set:** unchanged — same accepted inputs as the pre-typing baseline; only the AST shape became typed.
- **Contract section:** `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md` → "Release 1.0.1 / Contract 1.0.1 Highlights — RTL-FE-Slice-1..7". That section's header reads "164 rules / 156 annotations": `164` is the total number of grammar rules in `grammars/rtl_frontend.ebnf`, while the typed surface is **156 annotations on 74 of those rules**. The inventory-accurate figure used throughout this book is **156 annotations / 74 distinct rules**; this is a reconciled wording difference between the contract header and the inventory, not a contradiction (the same way the VHDL contract's analogous header is reconciled in the VHDL book).
- **Machine-checkable inventory:** `generated/rtl_frontend_return_annotations.json` (156 entries) and its content-identical embedded mirror `rust/test_data/ast_shape_contract/rtl_frontend_v1.json`.
- **Per-rule shapes:** [Top-Level Rules](rules-top-level.md).

### 0.1.0 / release 1.0.0 — foundation baseline

The pre-typing baseline.

- **Schema-version milestone:** `0.1.0` (first parser release: `1.0.0`).
- **State:** `grammars/rtl_frontend.ebnf` un-annotated except for the `rtl_frontend_file -> {type, items}` root. The AST dump was the recursive-envelope shape across all other rules (see [AST Envelope Structure](ast-envelope.md)).
- **Contract section:** the `0.1.0` row of the "Schema Versioning" table in `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md`.

## Bug ledger status

`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` is the canonical per-bug tracker. As of this writing it carries three accepted rtl_frontend rows (the third, **`RTL-FE-0003`**, the member of `import p::*;`, status `Released`, fixed in parser release `1.0.7` / schema `4`; see the `1.0.7 / Contract 1.0.7` entry above): **`RTL-FE-0001`** (the `binop_chain.rest` `<invalid_sequence_access>` defect, status `Released`, fixed in parser release `1.0.2` / schema `2` — see the `1.0.2 / Contract 1.0.2` entry above) and **`RTL-FE-0002`** (the `event_control_list` inline-alternation-`$N` `<invalid_sequence_access>` defect, status `Released`, fixed in parser release `1.0.3` / schema `3` — see the `1.0.3 / Contract 1.0.3` entry above). The 15 POST-SV-AUDIT Category-A list-shape corrections that landed in the same `1.0.3` release are a clean shape improvement and are deliberately **not** bug-ledger rows (tracked via `docs/POST_SV_AUDIT_LEDGER.md` and the contract's "AST-Shape Corrections — 1.0.3" section). When a further downstream rtl_frontend bug is accepted, it gets its own ledger row recording the reproducer bundle, root cause, fix proof, and the parser release it was fixed in; this index will then point at the relevant contract Highlights section for any accompanying shape change. Reports follow `docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md`.

## How to follow per-slice changes

Each shape-affecting slice after RTL-FE-Slice-7 gets:

1. A grammar change in `grammars/rtl_frontend.ebnf` (the `-> ...` annotation or restructure).
2. A manifest update in `rust/test_data/ast_shape_contract/rtl_frontend_v1.json` (and the regenerated `generated/rtl_frontend_return_annotations.json`).
3. A parser-release / contract-version bump and a Highlights section in `docs/contracts/PGEN_RTL_FRONTEND_PARSER_INTEGRATION_CONTRACT.md`.
4. A row in [Schema Versioning](schema-versioning.md) tagging the milestone.
5. An entry in this changelog index summarizing the slice.
6. A regression-lock test pinning the new typed shape.

The live-book policy bundles all six in the same commit. Because RTL-FE-Slice-1..7 already typed the full grammar, the realistic future driver of new entries here is bug-ledger-driven shape fixes, annotating the remaining un-annotated rules (terminal/regex leaves like `identifier`, `named_data_type`, and the passthrough forms of `conditional_expr` / `unary_expr`), and any targeted restructure (for example, a `{first, rest}` list-flattening slice), not a long rule-by-rule campaign. rtl_frontend's live-tracker row is now `Done` (`docs/book/src/roadmap-and-live-status.md`) — its PGEN per-family closure bar (certificate-coverage `fully_certified=true`, `UNKNOWN=0` deterministic at seeds 0/7/42, plus the green generated-contract/elaboration gate) is met as of leaf `RTL-FE-CLOSURE.8` (2026-06-15); this is a closure-proof / live-status milestone, not a release or schema change. The current grammar covers the synthesizable RTL subset, and the full IEEE 1800 SystemVerilog surface is out of scope — see the `systemverilog` family for that.
