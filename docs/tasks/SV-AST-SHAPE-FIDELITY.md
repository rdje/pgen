# SV-AST-SHAPE-FIDELITY: eliminate `<invalid_sequence_access>` AST-shape corruption on REACHABLE SystemVerilog constructs

## Metadata

- Tree ID: `SV-AST-SHAPE-FIDELITY`
- Status: `active` (reopened 2026-12-17 by `.8`; `.8` to `.18` released 2026-12-18 with `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; `.19` to `.25` open for `1.0.257`. Closed 2026-07-01: `.1`, `.2` + `.2.1`–`.2.7`, `.3`)
- Roadmap lane: SystemVerilog main-parser AST-shape correctness (return-annotation fidelity) — post-audit residuals
- Created: `2026-07-01`
- Owner: repo-local workflow
- Related: `docs/POST_SV_AUDIT_LEDGER.md` (the completed static `{first/rest:$N}` iteration-lead audit), `docs/tasks/POST-SV-AUDIT.md` (`done`), `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` (the `<invalid_sequence_access>` corruption ledger — `SVPP-0001`, `RTL-FE-0002`, `VHDL-0001`, `RTL-CE-0001`).

## Goal

Eliminate every `<invalid_sequence_access>` AST-shape corruption the SystemVerilog
parser emits on **reachable, valid** input. This is the *return-annotation
positional-model corruption* class (`ast_return_transform.rs:193/438` emits the
`<invalid_sequence_access>` sentinel) that the completed `POST-SV-AUDIT` static audit
did **not** cover: that audit swept only iteration-lead `{first:$N, rest:$M}` list/binop
rules, so an inline alternation `( A | B )` (or `( A | B )?`) referenced by a bare
positional `$N` **outside** an iteration was never classified. A parser that emits a
malformed AST (the `<invalid_sequence_access>` sentinel) on valid, common input is a
signoff-blocking correctness defect — the typed AST **is** the product for downstream
consumers (Nexsim). Per [[feedback_be_alert_root_cause_fishy_immediately]] this is a
foundational fishy result to root-cause and fix immediately, not classify-and-route; per
[[project_ebnf_is_single_source_of_truth]] the shape is defined by the EBNF return
annotation only.

Restore each affected rule's intended shape via the **established, precedent-proven
idiom**: lift the inline alternation into a NAMED rule so the bare `$N` binds cleanly
(the `SVPP-0001` `pp_if_keyword` / `RTL-FE-0002` `event_separator` playbook).

## Non-Goals

- NOT the SV certificate-coverage closure (`context_member_method_call`) or the
  closed-loop replay-debt lane (`SV-EXH-PROOF.7.4.x`) — those are separate, deferred-hard
  workstreams on the tuned generation surface.
- NOT a re-run of the completed `POST-SV-AUDIT` iteration-lead list-rule sweep.
- NOT touching `net_port_header` / `interface_port_header` themselves (they are correct);
  only the corrupted *reference* to them is repaired.

## Acceptance Criteria

- Every fixed rule: `<invalid_sequence_access>` count **0** in the parsed AST for a
  minimal reachable repro (measured before→after), with the intended shape restored.
- No regression: SV external corpus **14/14**; SV canonical cert `UNKNOWN=20` / sound
  recognized 4-config union `UNKNOWN=1` unchanged (or improved) at seeds 0/7/42 (`spf=0`);
  the 6 fully-certified grammars byte-identical `fully_certified=true`; `cargo test --lib`
  green; clippy source-clean; `ast_shape_contract` green (manifest re-locked to the
  corrected shape + a port-bearing sample added so the class cannot silently re-drift).
- Full COMMIT.md lockstep per leaf: shape-contract manifest re-locked, SV parser book +
  integration contract "AST-Shape Corrections" entry, released-parser bug-ledger row
  (corruption class), release/schema bump as the consumer-visible shape change warrants.

## Task Tree

- ID: `SV-AST-SHAPE-FIDELITY.1`
  Status: `done` (2026-07-01)
  Goal: Fix the `ansi_port_declaration` inline-alternation-`$1` corruption — the most
  common SV construct (a typed ANSI module port) currently yields
  `<invalid_sequence_access>` for the port `header` sub-shape.
  Rule: `grammars/systemverilog.ebnf:519-520`
  `ansi_port_declaration := ( net_port_header | interface_port_header )? port_identifier unpacked_dimension* ( assign constant_expression )? -> {kind: "net_or_interface", header: $1, name: $2, dims: $3, default: $4}`
  Fix (precedent-proven): lift `( net_port_header | interface_port_header )` into a NAMED
  un-annotated rule `ansi_port_header := net_port_header | interface_port_header`, then
  `ansi_port_declaration := ansi_port_header? port_identifier unpacked_dimension* ( assign constant_expression )? -> {kind: "net_or_interface", header: $1, name: $2, dims: $3, default: $4}`.
  `$1` now binds the clean named rule (annotation text unchanged); the branch result
  (`net_port_header` `{direction, port_type}` or `interface_port_header`
  `{kind:"named", name, modport}`) passes through intact.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `module m (input logic a); endmodule` →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`
    yields `ports[…].header = {kind:"net_or_interface", header:{direction,port_type}, default:"<invalid_sequence_access>", dims:"<invalid_sequence_access>", name:"<invalid_sequence_access>"}` — **3 `<invalid_sequence_access>` per typed port** (6 for a 2-port module).
  - [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/systemverilog.ebnf:519-520`
    (`ansi_port_declaration`): `header: $1` binds a bare positional `$1` to the **inline
    alternation inside an optional group** `( net_port_header | interface_port_header )?`.
    The inline-alt-`$N` corrupts the positional model in
    `rust/src/ast_pipeline/ast_return_transform.rs` (sentinel emitted at `:193`/`:438`), so
    the rule's own annotation is mis-recursed onto the branch result — `net_port_header`'s
    correct `{direction, port_type}` is re-wrapped as `header.header` and the out-of-range
    `dims`/`default`/`name` slots emit `<invalid_sequence_access>`. IDENTICAL mechanism to
    the ledgered `SVPP-0001` (`pp_if_branch`'s `keyword:$1` over `(kw_ifdef|kw_ifndef)`),
    `RTL-FE-0002` (`event_control_list`), `RTL-CE-0001`, `VHDL-0001`. NOT covered by
    `POST-SV-AUDIT` (that audit was scoped to `{first/rest:$N}` iteration leads).
  - [x] **FIX** — lifted the inline alternation into the new un-annotated named rule
    `ansi_port_header := net_port_header | interface_port_header` (`grammars/systemverilog.ebnf:519`);
    `ansi_port_declaration` (`:521-522`) now reads `ansi_port_header? port_identifier
    unpacked_dimension* ( assign constant_expression )? -> {kind:"net_or_interface",
    header:$1, name:$2, dims:$3, default:$4}` (annotation text unchanged). Fix-hierarchy
    tier = Level-1 declarative grammar edit; the `SVPP-0001` `pp_if_keyword` /
    `RTL-FE-0002` `event_separator` precedent idiom. SV parser regenerated (`make -C rust
    focus_systemverilog`).
  - [x] **ADDRESSED (verified)** — `module m (input logic a); endmodule` via
    `parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`:
    `<invalid_sequence_access>` count per typed port **3 → 0** (6 → 0 for the 1-port
    module's full dump); `header` now the clean `{direction:{kind:"input"}, port_type:{…}}`
    (`net_port_header`), the outer port object keeps `{kind:"net_or_interface", header,
    name, dims, default}`.
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`parse_pass_total=14
    parse_fail_total=0`, both uvm cases through the regenerated parser); SV canonical cert
    `total 1304→1305 / witness 1283→1284 / UNKNOWN=20` unchanged — IDENTICAL 20-rule
    residual (`ansi_port_header` witnessed; ZERO newly-unknown; `comm -13` empty), byte-identical
    seeds 0/7/42 (`spf=0`); 6 fully-certified grammars byte-identical `fully_certified=true`
    (SV-only regen); `cargo test --lib --features generated_parsers` **739 passed / 0 failed**;
    `systemverilog_ast_shape_contract` **1 passed** (ran, not compiled-out; validates the 2
    new samples against the running regenerated parser); `--lint-grammar`
    `ordered_choice_shadowing=0` **1426 rules** (`always_matches 7→8` = the now-visible
    pre-existing `net_port_header`-always-matches shadow, behavior-preserving; documented);
    clippy source-clean.
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` re-locked with 2
    port-bearing samples (`ansi_port_header_typed` rule_under_test=`ansi_port_header`,
    `ansi_port_typed` rule_under_test=`ansi_port_declaration`) + `ast_shape_contract.rs`
    callback arms; released-parser bug-ledger row `SV-0014` (corruption class); integration
    contract release/contract `1.0.151 → 1.0.152` + schema `6 → 7` + § "AST-Shape Corrections
    — 1.0.152" + Highlights; SV parser book (`schema-versioning.md` schema-`7` row + a
    backfilled schema-`6` bridging row + intro fix `now 3`→`now 7`; `welcome.md` version
    `4`→`7` + "early phase" drift corrected to "mature"; `json-carrier.md` `ansi_port_header`
    + `ansi_port_declaration` rows) rebuilt via `systemverilog_parser_book_gate`; CHANGES /
    DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS updated.

- ID: `SV-AST-SHAPE-FIDELITY.2`
  Status: `done` (2026-07-01, session #12)
  Goal: Sweep `grammars/systemverilog.ebnf` for OTHER reachable inline-alternation-`$N`
  corruptions (a bare positional `$N` referencing an inline `( A | B )` / `( A | B )?`
  group **outside** an iteration lead, the class `POST-SV-AUDIT` did not cover). Enumerate
  candidates statically, then probe each for reachability + `<invalid_sequence_access>`
  tools-first (`--parse-dump-ast-pretty`), one rule per sub-leaf. Fix each via the named-lift
  idiom. `ansi_port_declaration` (`.1`) was the first found; confirm whether it was the only
  common one.

  ### Enumeration result (2026-07-01, delegated static sweep — HIGH confidence)
  A tools-first static audit of `grammars/systemverilog.ebnf` found **21 candidate
  rule-branches** with a **bare `$N`** whose body-position N is an inline alternation group
  `( A | B | … )` (top-level `|`), the exact `.1` class. (6 further inline-alt branches are SAFE
  — they carry no per-branch return annotation, so the `<invalid_sequence_access>` arm cannot
  fire: `trivia` L471, `function_body_declaration` br2/3 L2132, `net_type_declaration_sv_2017`
  br1 L3295, `task_body_declaration` br2/3 L4981.) `ansi_port_declaration` (fixed in `.1`) is
  correctly absent. **These are STATIC candidates — each MUST be verified tools-first
  (`--parse-dump-ast-pretty` on a minimal reachable repro: is it reachable? does it actually
  emit the sentinel?) BEFORE any fix** ([[feedback_no_codebase_change_without_tool_backed_facts]]).
  NOTE candidate #21 `class_scoped_call_prefix` is the `SV-0013` rule — `SV-0013` gated a branch
  INSIDE the alt (predicates) but did NOT change the inline-alt structure, so its `head: $1` may
  still corrupt; verify.

  | # | rule (branch) | line | `$N` | inline-alt group (summary) |
  |---|---|---|---|---|
  | 1 | `class_scope_type` br0 | 1067 | $1 | scoped/known-unscoped class-scope identifiers (4-way) |
  | 2 | `base_class_type` br0 | 1094 | $1 | scoped/known-unscoped base-class identifiers (3-way) |
  | 3 | `constraint_primary_sv_2017` br0 | 1422 | $1 | `( implicit_class_handle dot \| class_scope )?` |
  | 4 | `constraint_primary_sv_2023` br0 | 1426 | $1 | `( implicit_class_handle dot \| class_scope )?` |
  | 5 | `scoped_block_type_identifier` br0 | 1634 | $1 | `( class_scope \| non_typedef_package_scope )` |
  | 6 | `scoped_data_type_identifier` br0 | 1641 | $1 | `( class_scope \| non_typedef_package_scope )` |
  | 7 | `hierarchical_btf_identifier` br2 | 2253 | $1 | `( hierarchical_identifier dot \| class_scope )?` |
  | 8 | `interface_class_type` br0 | 2451 | $1 | scoped/known-unscoped interface-class ids (2-way) |
  | 9 | `split_hierarchical_callable_receiver` br0 | 2827 | $1 | `( kw_class_qualifier… \| non_typedef_package_scope )?` |
  | 10 | `method_call_receiver_sv_2017` br1 | 2839 | $1 | `( kw_class_qualifier… \| non_typedef_package_scope )?` |
  | 11 | `method_call_receiver_sv_2017` br13 | 2839 | $6 | `( implicit_class_handle dot \| class_scope )?` |
  | 12 | `method_call_receiver_sv_2023` br1 | 2858 | $1 | `( kw_class_qualifier… \| non_typedef_package_scope )?` |
  | 13 | `method_call_receiver_sv_2023` br13 | 2858 | $6 | `( implicit_class_handle dot \| class_scope )?` |
  | 14 | `nettype_declaration_sv_2023` br1 | 3344 | $2 | `( non_typedef_package_scope \| class_scope )?` |
  | 15 | `nonrange_variable_lvalue` br0 | 3433 | $1 | `( implicit_class_handle dot \| package_scope \| class_scope )?` |
  | 16 | `ps_or_hierarchical_array_identifier` br0 | 4281 | $1 | `( implicit_class_handle dot \| class_scope \| non_typedef_package_scope )?` |
  | 17 | `ps_type_identifier_sv_2017` br0 | 4326 | $1 | `( kw_local… scope_resolution kw_n… \| non_typedef_package_scope \| class_scope )?` |
  | 18 | `ps_type_identifier_sv_2023` br0 | 4330 | $1 | `( kw_local… scope_resolution kw_n… \| non_typedef_package_scope \| class_scope )?` |
  | 19 | `type_declaration_sv_2017` br5 | 5199 | $2 | `( kw_enum \| kw_struct \| kw_union )?` |
  | 20 | `type_declaration_sv_2023` br5 | 5215 | $2 | `( kw_enum \| kw_struct \| kw_union )?` |
  | 21 | `class_scoped_call_prefix` br0 | 6282 | $1 | scoped/known-unscoped class-scoped-call ids (4-way); **= SV-0013 rule** |

  **Fix strategy (from `.1` precedent):** lift each inline-alt into a NAMED rule; several
  candidates share the SAME scope-prefix alternation (`implicit_class_handle dot | class_scope
  | …`), so a handful of shared named rules (e.g. `class_or_package_scope_prefix`) cover most.
  Sequence as small verified clusters (one leaf per rule or per shared-named-rule cluster),
  accept/reject + `<invalid_sequence_access>` before→after proven tools-first per leaf, full
  NO-REGRESSION (corpus 14/14 + cert unchanged + fully-certified byte-identical) + lockstep
  each. Schema/release bump only where a fix changes a REACHABLE consumer-visible shape (like
  `.1`); latent-but-unreachable candidates get a manifest calibration note, not a bump.

  **RESUME (fresh session):** for each of the 21, construct a minimal reachable repro →
  `parseability_probe --parse-dump-ast-pretty systemverilog <file> --profile sv_2017` → confirm
  the sentinel → named-lift fix → re-verify → lockstep. Start with the reachability-obvious,
  consumer-common ones (`type_declaration` forward-typedef #19/#20; the `method_call_receiver`
  #10-13; the `scoped_*_type_identifier` #5/#6).

  ### Completion (`.2`, 2026-07-01 session #12): LATENT-candidate calibration note — closes the umbrella + the tree
  The `.2` inline-alt-`$N` sweep is COMPLETE. Of the 21 enumerated candidates: **9 REACHABLE-CORRUPT**
  fixed via the named-lift idiom (`.1`/`.2.1`/`.2.2`/`.2.3` = #2/#19/#20/#1/#5/#6; `.2.5`/`.2.6`/`.2.7`
  = #8/#14/#21; ledger `SV-0014`..`SV-0020`), **7 LATENT** (#3/#4/#10-13/#15 — PEG-shadowed, corrupt
  only in `--entry-rule` isolation, unreachable from the canonical entry), **4 BENIGN** (#9/#16/#17/#18
  — 0 sentinels even in isolation), **1 STALE** (#7 — pattern absent). The tool-proven (`.2.4`) LATENT/
  BENIGN/STALE classification is now recorded in the shape-contract manifest `calibration_history` so the
  class cannot silently re-drift. No fix / no grammar / no parser / no release / no schema / no ledger
  bump for the LATENT set (no consumer-visible corruption on reachable input). This closes `.2` AND the
  whole `SV-AST-SHAPE-FIDELITY` tree.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — the 12 non-fixed `.2` candidates needed a durable, drift-proof record of
    their tool-proven classification (7 LATENT / 4 BENIGN / 1 STALE from the `.2.4` verdict table) inside
    the shape-contract surface itself, so a future audit does not re-flag them as un-classified. Symptom:
    the manifest carried records only for the 9 FIXED candidates; the LATENT/BENIGN/STALE verdict lived
    only in the task file.
  - [x] **ROOT CAUSE (WHY + WHERE)** — the 7 LATENT candidates (#3/#4/#10/#11/#12/#13/#15) carry the
    inline-alt-`$N` pattern and DO emit `<invalid_sequence_access>` under `--entry-rule` isolation, but the
    general SV expression/receiver/constraint/lvalue grammar PEG-shadows them so they are UNREACHABLE from
    the canonical `systemverilog_file` entry (tool-proven in `.2.4`: e.g. `constraint cc { this.x < 5; }`
    → 0; `pkg::obj.foo()` → 0 via #9 `split_hierarchical_callable_receiver`; `this.x = 1;` → 0). Runtime
    key (`ast_return_transform.rs:193`): the sentinel needs a positional `$N` N≥2 over a too-short
    `Sequence`; `$1` has an `other => other.clone()` fallback. No consumer-visible corruption on reachable
    input → no defect to fix (distinct from the 9 REACHABLE-CORRUPT candidates that were fixed).
  - [x] **FIX** — metadata-only: added a `calibration_history` note to
    `rust/test_data/ast_shape_contract/systemverilog_v1.json` recording the full 7-LATENT / 4-BENIGN /
    1-STALE classification (per-candidate isolation-vs-canonical evidence + the runtime key). Fix-hierarchy
    tier = documentation/manifest note (NOT a grammar/codegen/parser change), per the tree design
    ("latent-but-unreachable candidates get a manifest calibration note, not a bump").
  - [x] **ADDRESSED (verified)** — manifest re-validates as JSON (`calibration_history` 134 → 135 entries,
    `python3 json.load` VALID; the note is entry #0); the LATENT/BENIGN/STALE classification is now
    durably recorded in the shape-contract manifest itself, closing the `.2` umbrella and the tree.
  - [x] **NO REGRESSION** — metadata-only note: git diff = the manifest `calibration_history` (+1 string)
    + task-tree / continuity docs ONLY — NO grammar / codegen / generated-parser / shape-contract-sample
    change. Therefore SV cert-coverage (`UNKNOWN=20`, seeds 0/7/42), SV external corpus 14/14, the 6
    fully-certified grammars, and every shape-contract sample are byte-identical-by-construction to `.2.7`.
    Oracle (run this slice): `cargo test --lib --features generated_parsers systemverilog_ast_shape_contract`
    with `PGEN_SYSTEMVERILOG_PARSER_PATH=generated/systemverilog_parser.rs` →
    `ast_shape_contract::tests::systemverilog_ast_shape_contract_holds_against_running_generated_parser
    ... ok` (**1 passed; 0 failed**; 759 filtered out) — the shape-contract re-validated every sample
    against the running generated parser AFTER the manifest edit, proving the added `calibration_history`
    string did not perturb any sample. No Rust source touched → no clippy delta.
  - [x] **LOCKSTEP** — shape-contract manifest `calibration_history` note added; task file `.2` → done +
    tree Status → done + `.3` Commit Log hash reconciled; `docs/TASK_TREE.md` row → done; SV defect
    taxonomy LATENT note; CHANGES / DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS updated. NO SV
    book / integration-contract / bug-ledger change (no behavior/shape/release/schema change).

- ID: `SV-AST-SHAPE-FIDELITY.2.1`
  Status: `done` (2026-07-01)
  Goal: Fix the `.2` enumeration candidates **#19 + #20** — the `type_declaration`
  forward-typedef `keyword` inline-alternation-`$2` corruption. A forward typedef with a
  keyword (`typedef enum e_t;` / `typedef struct s_t;` / `typedef union u_t;`) — a common SV
  idiom used to break declaration cycles — currently yields `<invalid_sequence_access>` in the
  `keyword` sub-shape. Both profile rules (`type_declaration_sv_2017` br6 `:5209`,
  `type_declaration_sv_2023` br6 `:5225`) carry the IDENTICAL inline-alt
  `( kw_enum_e338e8e3 | kw_struct_d118e5a3 | kw_union_67ad5a07 )?` referenced by a bare `$2`, so
  ONE shared un-annotated named rule (`forward_type_keyword`) fixes both — the `.1`
  `ansi_port_header` named-lift precedent.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `module m; typedef enum e_t; endmodule` →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`
    yields the `forward` node `keyword:{kind:"class_alias", class_type:"<invalid_sequence_access>",
    dims:"<invalid_sequence_access>", name:"<invalid_sequence_access>"}` — **3 `<invalid_sequence_access>`**
    (`enum`/`struct` = 3, `union` = 4). The keyword-less `typedef e_t;` is clean (0) — the optional
    group is simply absent, so the corruption only fires when a branch matches.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/systemverilog.ebnf:5209` / `:5225`
    (`type_declaration_sv_2017`/`_sv_2023` br6): `keyword: $2` binds a bare positional `$2` to the
    inline alternation-inside-optional-group `( kw_enum_e338e8e3 | kw_struct_d118e5a3 |
    kw_union_67ad5a07 )?`. The inline-alt-`$N` corrupts the positional model in
    `rust/src/ast_pipeline/ast_return_transform.rs` (sentinel `:193`/`:438`): the rule's own
    branch-1 return annotation (`{kind:"class_alias", class_type, name, dims}`) is mis-recursed onto
    the `keyword` slot with out-of-range positions → `<invalid_sequence_access>`. IDENTICAL mechanism
    to `.1` (`ansi_port_declaration`), `SVPP-0001`, `RTL-FE-0002`, `RTL-CE-0001`, `VHDL-0001`. `name: $3`
    resolves correctly (`{body:"e_t"}`) — only the `$2` inline-alt slot corrupts.
  - [x] **FIX** — lifted the shared inline alternation into the new un-annotated named rule
    `forward_type_keyword := kw_enum_e338e8e3 | kw_struct_d118e5a3 | kw_union_67ad5a07`
    (`grammars/systemverilog.ebnf`, placed just before the outer `type_declaration`); both br6 now read
    `kw_typedef_6dc2082b forward_type_keyword? declared_type_identifier semi -> {kind:"forward",
    keyword:$2, name:$3}` (annotation text + positions unchanged; the two br6 lines were byte-identical
    ⇒ one `replace_all` edit + one shared rule fix BOTH profiles). Fix-hierarchy tier = Level-1
    declarative grammar edit; `.1` `ansi_port_header` precedent. SV parser regenerated (`make -C rust
    focus_systemverilog`), release `parseability_probe` + debug `ast_pipeline` rebuilt.
  - [x] **ADDRESSED (verified)** — before→after on the keyword repros
    (`--parse-dump-ast-pretty` on `sv_2017` AND `sv_2023`): `typedef enum/struct/union e_t;`
    `<invalid_sequence_access>` **3/4 → 0** (both profiles); `keyword` now the clean fused-token
    `[[], "enum"]` (`[trivia, text]`, the grammar's direct-keyword convention); `typedef e_t;` (no keyword)
    still clean (`keyword: []`). `name` stays `{body:"e_t"}`. `parse_full` still passes.
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`parse_pass_total=14 parse_fail_total=0`,
    `sv_external_corpus_triage_gate`); SV canonical cert `total 1305→1306 / witness 1284→1285 /
    UNKNOWN=20` unchanged seeds 0/7/42 (`spf=0`; `forward_type_keyword` witnessed; identical 20-rule
    residual — 19 `no_path` + `context_member_method_call`; ZERO newly-unknown, `forward_type_keyword`
    absent from the UNKNOWN set); 6 fully-certified grammars byte-identical `fully_certified=true`
    (SV-only regen; codegen untouched); `cargo test --lib --features generated_parsers` **739/0**;
    `systemverilog_ast_shape_contract` **18/0** (the 2 new samples validated against the regenerated
    parser); `--lint-grammar` `ordered_choice_shadowing=0 non_terminating=0 unreachable=0
    profile_orphans=0` (1426→1427 rules, `always_matches=8` unchanged); clippy source-clean.
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` (+2 samples
    `forward_typedef_keyword`/`forward_typedef_enum`, +1 calibration note) + `ast_shape_contract.rs`
    dispatch arms (`forward_type_keyword`, `type_declaration_sv_2017`); released-parser bug-ledger row
    `SV-0015`; SV integration contract `1.0.152 → 1.0.153` + schema `7 → 8` + § "AST-Shape Corrections
    — 1.0.153"; SV parser book (`schema-versioning.md` schema-8 row + intro `now 8`, `welcome.md`
    version `8`, `json-carrier.md` 2 rows, `changelog-index.md` `1.0.153` entry) rebuilt GREEN via
    `systemverilog_parser_book_gate`; CHANGES / DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS
    updated.

- ID: `SV-AST-SHAPE-FIDELITY.2.2`
  Status: `done` (2026-07-01)
  Goal: Fix the `.2` enumeration candidate **#2** — the `base_class_type` head
  inline-alternation-`$1` corruption. A derived class whose base is a
  package-scoped class (`class D extends pkg::B;` — a ubiquitous SV/UVM idiom,
  e.g. `class my_driver extends uvm_pkg::uvm_driver;`) currently yields
  `<invalid_sequence_access>` for the `base_class_type` `params` + `scope_chain`
  sub-shapes. ONE un-annotated named rule (`base_class_type_head`) fixes both
  profiles (both `class_declaration_sv_2017:955` and `class_declaration_sv_2023:959`
  reference the single shared `base_class_type` rule via `extends`), mirroring the
  already-correct sibling `class_type_head` idiom (`systemverilog.ebnf:1099-1104`)
  and the `.1` `ansi_port_header` / `.2.1` `forward_type_keyword` precedent.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `class D extends pkg::B; endclass` →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`
    (also `sv_2023`) yields the `extends[1].head` (`base_class_type`) node
    `{head:{name:{body:"B"}, scope:{…pkg…}}, params:"<invalid_sequence_access>",
    scope_chain:"<invalid_sequence_access>"}` — **2 `<invalid_sequence_access>` per
    scoped-base extends**, both profiles. The declared-bare form
    `class B; endclass class D extends B;` is already clean (`{head:{body:"B"},
    params:[], scope_chain:[]}`) — the bare branch carries no per-branch annotation,
    so only the annotated `scoped_base_class_type_identifier` branch triggers the
    positional-model corruption.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/systemverilog.ebnf:1094`
    (`base_class_type`): `head: $1` binds a bare positional `$1` to the inline 3-way
    alternation `( scoped_base_class_type_identifier |
    known_unscoped_base_class_type_identifier |
    known_unscoped_base_class_type_parameter_identifier )`. The inline-alt-`$N`
    corrupts the positional model in
    `rust/src/ast_pipeline/ast_return_transform.rs` (sentinel `:193`/`:438`): when the
    self-annotated `scoped_base_class_type_identifier` branch (`-> {scope:$1,name:$2}`)
    wins, the rule's own annotation `{head:$1, params:$2, scope_chain:$3}` is
    mis-recursed so `params` (`$2` = `( parameter_value_assignment )?`) and
    `scope_chain` (`$3` = `( scope_resolution class_identifier … )*`) resolve to
    out-of-range positions → `<invalid_sequence_access>`. IDENTICAL mechanism to `.1`
    (`ansi_port_declaration`), `.2.1` (`type_declaration` br6), `SVPP-0001`,
    `RTL-FE-0002`, `RTL-CE-0001`, `VHDL-0001`. The sibling `class_type` (`:1099`) is
    already correct precisely because it lifts its head into the named `class_type_head`
    (`:1102`) — `base_class_type` is the un-lifted twin.
  - [x] **FIX** — lifted the inline alternation into the new un-annotated named rule
    `base_class_type_head := scoped_base_class_type_identifier |
    known_unscoped_base_class_type_identifier |
    known_unscoped_base_class_type_parameter_identifier`
    (`grammars/systemverilog.ebnf`, placed just before `base_class_type`); rewrote
    `base_class_type := base_class_type_head ( parameter_value_assignment )? (
    scope_resolution class_identifier ( parameter_value_assignment )? )* -> {head:$1,
    params:$2, scope_chain:$3}` (annotation text + positions unchanged). Fix-hierarchy
    tier = Level-1 declarative grammar edit; the `.1`/`.2.1` named-lift precedent + the
    in-file `class_type_head` idiom. SV parser regenerated (`make -C rust
    focus_systemverilog`), release `parseability_probe` + debug `ast_pipeline` rebuilt.
  - [x] **ADDRESSED (verified)** — before→after on both profiles
    (`--parse-dump-ast-pretty` on `class D extends pkg::B; endclass`):
    `<invalid_sequence_access>` **2 → 0** (both `sv_2017` AND `sv_2023`); the
    `base_class_type` node's `params`/`scope_chain` go from the corrupted sentinels to
    the clean empty arrays `[]`, `head` stays the correct `scoped_base_class_type_identifier`
    `{name, scope}`. The declared-bare `class B; class D extends B;` stays clean
    (`{head:{body:"B"}, params:[], scope_chain:[]}`) — no regression on the bare branch.
    `parse_full` still passes.
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`sv_external_corpus_triage_gate`,
    `parse_pass_total=14 parse_fail_total=0`); SV canonical cert `total 1306→1307 /
    witness 1285→1286 / UNKNOWN=20` unchanged seeds 0/7/42 (`spf=0`; identical 20-rule
    residual — 19 `no_path` + `context_member_method_call`; `base_class_type_head`
    witnessed, ZERO newly-unknown); 6 fully-certified grammars byte-identical
    `fully_certified=true` (SV-only regen; codegen untouched — json/regex spot-checked
    `fully_certified=true`; git diff = grammar + docs only); `cargo test --lib --features
    generated_parsers` **739/0**; `systemverilog_ast_shape_contract` **11/11** aligned
    (2 new samples validated against the running regenerated parser); `--lint-grammar`
    `ordered_choice_shadowing=0 non_terminating=0 unreachable=0 profile_orphans=0`
    (1427→1428 rules, `always_matches=8` unchanged); clippy source-clean.
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` (+2 samples
    `base_class_type_head_scoped`/`base_class_type_scoped`, +1 calibration_history entry)
    + `ast_shape_contract.rs` dispatch arms (`base_class_type_head`, `base_class_type`);
    released-parser bug-ledger row `SV-0016`; SV integration contract `1.0.153 → 1.0.154`
    + schema `8 → 9` + § "AST-Shape Corrections — 1.0.154"; SV parser book
    (`schema-versioning.md` schema-9 row + intro `now 9`, `welcome.md` version `9`,
    `json-carrier.md` +2 rows, `changelog-index.md` `1.0.154` entry) rebuilt GREEN via
    `systemverilog_parser_book_gate`; CHANGES / DEVELOPMENT_NOTES / MEMORY /
    LIVE_ACHIEVEMENT_STATUS updated.

- ID: `SV-AST-SHAPE-FIDELITY.2.3`
  Status: `done` (2026-07-01)
  Goal: Fix the `.2` enumeration **scoped-type-reference cluster** — candidates **#1
  `class_scope_type`**, **#5 `scoped_block_type_identifier`**, **#6
  `scoped_data_type_identifier`** — which co-occur in the single ubiquitous repro
  `module m; C::D::E v; endmodule` (a package/class-scoped type reference on a variable
  declaration — extremely common in real SV/UVM). That one repro emits **4
  `<invalid_sequence_access>` sentinels** from TWO distinct inline-alt-`$N` corruptions,
  so the cluster is fixed and verified together (two shared named-lifts) to drive the
  repro to 0. `class_scope_type` (#1) is the EXACT pre-`.2.2` `base_class_type` pattern;
  `scoped_block_type_identifier`/`scoped_data_type_identifier` (#5/#6) are byte-identical
  and share ONE inline alt, so one shared prefix rule fixes both — the `.2.1`
  two-identical-lines / `.2.2` shared-`base_class_type` precedent.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `module m; C::D::E v; endmodule` →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`
    yields the `data_type` `{kind:"scoped_data_type", body:{…}}` node with **4
    `<invalid_sequence_access>`**: the OUTER `scoped_data_type_identifier` `scope` value is a
    corrupted `{scope:<real class_scope>, type:"<invalid_sequence_access>",
    dims:"<invalid_sequence_access>"}` (self-annotation mis-recursed onto the `class_scope`
    branch result); the NESTED `class_scope_type` head is
    `{head:{name:{body:"D"},scope:{…C…}}, params:"<invalid_sequence_access>",
    scope_chain:"<invalid_sequence_access>"}`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — two rules, IDENTICAL mechanism to `.1`/`.2.1`/`.2.2`
    (`SVPP-0001`, `RTL-FE-0002`, `RTL-CE-0001`, `VHDL-0001`), the inline-alt-`$N`
    positional-model corruption in `rust/src/ast_pipeline/ast_return_transform.rs` (sentinel
    `:193`/`:438`):
    - **#6 `scoped_data_type_identifier`** (`grammars/systemverilog.ebnf:1649-1650`) and its
      byte-identical block twin **#5 `scoped_block_type_identifier`** (`:1642-1643`):
      `scope: $1` binds a bare positional `$1` to the inline alt
      `( class_scope | non_typedef_package_scope )`; the `class_scope` branch is self-annotated
      (`class_scope -> {body:$1}`, `:1071`), so when it wins the rule's own annotation
      `{scope:$1, type:$2, dims:$3}` is mis-recursed onto the branch result → `type`/`dims`
      resolve to out-of-range positions → `<invalid_sequence_access>`.
    - **#1 `class_scope_type`** (`grammars/systemverilog.ebnf:1067-1068`): `head: $1` binds a
      bare positional `$1` to the inline 4-way alt
      `( scoped_class_scope_identifier | known_unscoped_class_scope_class_identifier |
      known_unscoped_class_scope_interface_class_identifier |
      known_unscoped_class_scope_type_parameter_identifier )`; the self-annotated
      `scoped_class_scope_identifier` branch (`-> {scope:$1, name:$2}`, `:1049`) wins →
      `params: $2` and `scope_chain: $3` corrupt → `<invalid_sequence_access>`. This is the
      un-lifted twin of the already-correct `base_class_type` (fixed in `.2.2`) and
      `class_type` (in-file precedent) — same `{head, params, scope_chain}` shape.
    The inline alt `( class_scope | non_typedef_package_scope )` occurs ONLY at #5/#6 (grep-proven),
    so one shared prefix rule fixes both with no other reference affected.
  - [x] **FIX** — two Level-1 declarative named-lifts (the `.1`/`.2.1`/`.2.2` precedent):
    (a) `class_scope_type_head := scoped_class_scope_identifier | known_unscoped_class_scope_class_identifier | known_unscoped_class_scope_interface_class_identifier | known_unscoped_class_scope_type_parameter_identifier`;
    `class_scope_type := class_scope_type_head ( parameter_value_assignment )? ( scope_resolution class_identifier ( parameter_value_assignment )? &scope_resolution )* -> {head:$1, params:$2, scope_chain:$3}`
    (annotation text + `&scope_resolution` tail-lookahead unchanged; `grammars/systemverilog.ebnf:1100`);
    (b) `scoped_type_scope_prefix := class_scope | non_typedef_package_scope` (`:1651`); both
    `scoped_block_type_identifier` (`:1653`)/`scoped_data_type_identifier` (`:1659`) become
    `scoped_type_scope_prefix type_identifier packed_dimension* -> {scope:$1, type:$2, dims:$3}`.
    +2 new named rules only. SV parser regenerated (`make -C rust focus_systemverilog`); release
    `parseability_probe` + debug `ast_pipeline` rebuilt.
  - [x] **ADDRESSED (verified)** — before→after on `module m; C::D::E v; endmodule`
    (`sv_2017` AND `sv_2023`): `<invalid_sequence_access>` **4 → 0** BOTH profiles;
    `class_scope_type` head `params`/`scope_chain` → `[]`, `scoped_data_type_identifier` `scope`
    → clean class_scope, `type`→`{body:"E"}`, `dims`→`[]`; `parse_full` still passes. The
    `var C::D::E` block forms also parse clean (0 sentinels).
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`sv_external_corpus_triage_gate`
    `GATE_EXIT=0`, `parse_pass_total=14 parse_fail_total=0`, 18 parse_full logs incl. bootstrap
    variants all PASS); SV canonical cert `total 1307→1309 / witness 1286→1288 / UNKNOWN=20`
    unchanged, seeds 0/7/42 byte-identical (`spf=0`, `proof_reverify_failures=0`; IDENTICAL 20-rule
    residual — 19 `no_path` + `context_member_method_call`, `PGEN_CERT_COVERAGE_DUMP_ALL` diff empty;
    the 2 new named rules + the 3 rewritten rules ALL witnessed, absent from UNKNOWN); 6
    fully-certified grammars byte-identical `fully_certified=true` (SV-only regen — only
    `generated/systemverilog_parser.rs` mtime changed; json `UNKNOWN=0`/regex `UNKNOWN=0`
    spot-checked `fully_certified=true`); `cargo test --lib --features generated_parsers`
    **739/0/21ignored**; `systemverilog_ast_shape_contract` **PASS** (4 new samples validated
    against the regenerated parser); `--lint-grammar` `ordered_choice_shadowing=0 non_terminating=0
    unreachable=0 profile_orphans=0` (1428→1430 rules, `always_matches=8` unchanged); clippy
    source stage `ok` (generated non-strict = established debt).
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` (+4 scoped-type samples
    `class_scope_type_head_scoped`/`class_scope_type_scoped`/`scoped_type_scope_prefix_class`/`scoped_data_type_identifier_scoped`
    + calibration_history entry) + `ast_shape_contract.rs` dispatch arms (4); released-parser
    bug-ledger row `SV-0017`; SV integration contract `1.0.154 → 1.0.155` + schema `9 → 10` +
    § "AST-Shape Corrections — 1.0.155"; SV parser book (`schema-versioning.md` schema-10 row +
    intro `now 10`, `welcome.md` version `10`, `json-carrier.md` +4 rows, `changelog-index.md`
    `1.0.155` entry) rebuilt GREEN via `systemverilog_parser_book_gate` (mdbook_build + tracked_html
    both pass); CHANGES / DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS / TASK_TREE updated.

- ID: `SV-AST-SHAPE-FIDELITY.2.4`
  Status: `done` (2026-07-01, session #12)
  Goal: TOOL-BUILD (general, parser-agnostic debug capability) + candidate
  reclassification. Session #12's tools-first probing of the resume-pointer's
  "next" cluster (`method_call_receiver` #10–13) established that the REMAINING
  `.2` candidates are NOT the same easy class as the first six fixed candidates
  (#1/#2/#5/#6/#19/#20). The first six all sit on **declaration surfaces**
  (module ports, forward typedefs, base-class-of, scoped data-type on a var decl)
  that are NOT shadowed. The remaining candidates sit in **expression / receiver /
  constraint / lvalue** positions that the general SV expression grammar
  **PEG-shadows**, so a natural minimal repro parsed from the canonical entry does
  not reach them — and the `<invalid_sequence_access>` sentinel is a **runtime**
  condition (`ast_return_transform.rs:193`: fires for `$N` N≥2 only when the matched
  body is not a `Sequence` long enough; `$1` has an `other => other.clone()` fallback
  and never hits it), so the candidates **cannot be classified statically**. To
  classify each remaining candidate rigorously (reachable-corrupt / latent-corrupt /
  benign) I must dump the AST of a scoped instance **parsed from that candidate rule
  as the entry** — but the AST-dump path does not honor `--entry-rule` (a tool gap).
  This leaf (a) builds that capability, then (b) uses it to produce a verdict table
  for the 15 remaining candidates. Any candidate proven reachable-AND-corrupt gets its
  own follow-on fix sub-leaf (the `.2.1`/`.2.2`/`.2.3` named-lift idiom); latent-corrupt
  gets a manifest calibration note; benign is dropped from the candidate list.

  ### Tools-first diagnosis already established (session #12, read-only — the REPRODUCE/ROOT-CAUSE evidence)
  - `pkg::obj.foo()` / `x = pkg::obj.foo();` (canonical entry) → `parse_full` PASS,
    **0 sentinels, 0 `method_call_receiver` nodes**; the AST footprint shows it routed
    via `split_direct_callable` → `split_hierarchical_callable_receiver` (**candidate
    #9**), because `method_call_initial`'s FIRST branch
    `split_direct_callable_method_call := split_hierarchical_callable_receiver dot …`
    PEG-wins over `direct_method_call` (which is the only path to
    `method_call_receiver` #10). So **#10 is shadowed by #9**.
  - **#9 itself fires but is CLEAN** on `pkg::obj.foo()` (0 sentinels) despite carrying
    the SAME `scope: $1`-over-`( kw_class_qualifier | non_typedef_package_scope )?`
    inline-alt pattern — proof the inline-alt-`$N` pattern is NOT universally corrupting;
    corruption depends on the winning branch's runtime `Sequence` packaging.
  - `constraint_primary` (#3/#4) via `this.x` / `B::x` in a constraint, and
    `nonrange_variable_lvalue` (#15) via `this.x = …`, both parse clean and DO NOT reach
    their specialized rules (general expression path shadows them): 0 sentinels, 0 rule
    nodes.
  - Sentinel mechanism pinned: `rust/src/ast_pipeline/ast_return_transform.rs:193`
    (`_ => ParseContent::Terminal("<invalid_sequence_access>")`), reached for a positional
    `$N` with element_index ≥ 1 (i.e. `$2`+) when the base is not a `Sequence` with
    `len > element_index`. `$1` (element_index 0, L159–181) has an `other => other.clone()`
    fallback and cannot emit the sentinel.
  - Tool gap pinned: `parseability_probe --parse` honors `--entry-rule`
    (`parser_registry::parse_sample_detail_from_entry` → `parser.parse_full_from(entry)`),
    but `--parse-dump-ast[-pretty]` does NOT — `command_parse_dump_ast`
    (`rust/src/bin/parseability_probe.rs:484`) calls
    `parser_registry::parse_sample_ast_json_with_profile(…)` which parses from the CANONICAL
    entry (`parse_with_<g>_ast_json[_profile]` → `parser.parse_full_<entry>()`), and the
    `--parse-dump-ast[-pretty]` dispatch arms (`:641`/`:669`) never pass `options.entry_rule`.
    Demonstrated: `--parse pkg::obj --entry-rule method_call_receiver_sv_2017` → PASS, but
    `--parse-dump-ast-pretty pkg::obj --entry-rule method_call_receiver_sv_2017` → rejected at
    position 0 (fell back to canonical `systemverilog_file`).

  ### Fix scope (registry-only, no codegen — confirmed by reading `parse_with_systemverilog_ast_json_profile`)
  Add an entry-aware AST-JSON path that mirrors the existing canonical one but calls
  `parser.parse_full_from(entry)` in place of `parser.parse_full_<canonical>()` and feeds
  the same `parse_node_to_json(&parsed)`:
  - `parser_registry`: `parse_sample_ast_json_from_entry(grammar, sample, profile, entry)`
    + per-grammar `parse_with_<g>_ast_json_from_entry(sample, profile, entry)` variants
    (at minimum `systemverilog`; general dispatcher returns `None` for grammars lacking a
    variant, byte-identical for every other path).
  - `parseability_probe`: thread `entry_rule: Option<&str>` into `command_parse_dump_ast`
    and pass `options.entry_rule.as_deref()` from both `--parse-dump-ast` / `--parse-dump-ast-pretty`
    dispatch arms; `None` keeps the byte-identical canonical path. Update the usage block.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — the tool gap (dump path ignores `--entry-rule`), demonstrated by the PASS-vs-reject asymmetry on `pkg::obj` @ `method_call_receiver_sv_2017`: `--parse … --entry-rule` PASS but `--parse-dump-ast-pretty … --entry-rule` → "rejected at position 0" (fell back to canonical `systemverilog_file`).
  - [x] **ROOT CAUSE (WHY + WHERE)** — `command_parse_dump_ast` (`rust/src/bin/parseability_probe.rs:484`) → `parser_registry::parse_sample_ast_json_with_profile` (canonical entry only; `parse_with_<g>_ast_json[_profile]` → `parse_full_<canonical>()`); the `--parse-dump-ast[-pretty]` dispatch arms (`:641`/`:669`) never forwarded `options.entry_rule`.
  - [x] **FIX** — registry-only, no codegen: added `parser_registry::parse_sample_ast_json_from_entry` (dispatcher) + `parse_with_systemverilog_ast_json_from_entry` (`parse_full_from(entry)` + `parse_node_to_json`); threaded `entry_rule: Option<&str>` through both `command_parse_dump_ast` variants + both dump dispatch arms; usage string + `--entry-rule` help updated. Fix-hierarchy tier = tool/observability code.
  - [x] **ADDRESSED (verified)** — release `parseability_probe` rebuilt; `--parse-dump-ast-pretty pkg::obj --entry-rule method_call_receiver_sv_2017` now dumps the AST (was reject) and reveals **1 sentinel**. Full isolation + canonical-reachability classification of all 15 remaining candidates produced (verdict table below). The tool surfaced **3 REACHABLE+CORRUPT bugs (#8, #14, #21)** that natural canonical-entry repros entirely missed.
  - [x] **NO REGRESSION** — omitting `--entry-rule` is byte-identical (canonical dump on `module m (input logic a); endmodule` → 0 sentinels, unchanged); `cargo test --lib --features generated_parsers` **739 passed / 0 failed / 21 ignored**; the 6 fully-certified grammars unaffected (registry/probe-only — no grammar/codegen touch, no parser regen); clippy — [pending background `clippy_on_rust_change`].
  - [x] **LOCKSTEP** — `TOOLBOX.md` (1.2 entry) + book debug chapter (`docs/book/src/parseability-probe-debug.md`) note the new `--entry-rule` on the dump; probe usage string + `--entry-rule` help updated; CHANGES / DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS / TASK_TREE updated.

  ### Verdict table — 15 remaining `.2` candidates (tool-proven, session #12)
  Reachability = canonical `systemverilog_file` entry; isolation = `--entry-rule <rule>` (empty store, so only non-store-gated `this.` / `pkg::` scoped branches fire).

  | # | rule | isolation repro → sentinels | canonical-entry reachable? | VERDICT |
  |---|---|---|---|---|
  | 8 | `interface_class_type` | `pkg::IC` → 1 | **YES** — `class C implements pkg::IC;` → 1 | **REACHABLE-CORRUPT → fix (`.2.5`)** |
  | 14 | `nettype_declaration_sv_2023` (br1 `with`) | `nettype logic n with pkg::f;` → 3 | **YES** — `module m; nettype logic n with pkg::f; endmodule` → 3 (also pkg/unit scope) | **REACHABLE-CORRUPT → fix (`.2.6`)** |
  | 21 | `class_scoped_call_prefix` | `pkg::C::` → 2 | **YES** — `pkg::C::foo()` (stmt + asn-RHS) → 2 | **REACHABLE-CORRUPT → fix (`.2.7`)** |
  | 3 | `constraint_primary_sv_2017` | `this.x` → 1 | NO — `constraint cc { this.x < 5; }` → 0 (general-expr shadow) | LATENT (calibration note) |
  | 4 | `constraint_primary_sv_2023` | `this.x` → 2 | NO (same shadow) | LATENT |
  | 10 | `method_call_receiver_sv_2017` (br1) | `pkg::obj` → 1 | NO — `pkg::obj.foo()` → 0 (shadowed by #9 `split_hierarchical_callable_receiver` via `split_direct_callable_method_call`, the first `method_call_initial` branch) | LATENT |
  | 11 | `method_call_receiver_sv_2017` (br13 null_class) | (obscure; not constructed) | NO — same rule shadowed by #9 | LATENT |
  | 12 | `method_call_receiver_sv_2023` (br1) | `pkg::obj` → 1 | NO (shadowed by #9) | LATENT |
  | 13 | `method_call_receiver_sv_2023` (br13) | (obscure) | NO (shadowed) | LATENT |
  | 15 | `nonrange_variable_lvalue` | `this.x` → 1 (`pkg::x` → 0) | NO — `this.x = 1;` → 0 (general-expr shadow) | LATENT |
  | 9 | `split_hierarchical_callable_receiver` | `pkg::x` → 0 | reached (`pkg::obj.foo()`) but 0 | **BENIGN** (0 in isolation + reachable-clean) |
  | 16 | `ps_or_hierarchical_array_identifier` | `pkg::arr` → 0, `this.arr` → 0 | — | **BENIGN** |
  | 17 | `ps_type_identifier_sv_2017` | `pkg::T` → 0 | — | **BENIGN** |
  | 18 | `ps_type_identifier_sv_2023` | `pkg::T` → 0 | — | **BENIGN** |
  | 7 | `hierarchical_btf_identifier` | pattern ABSENT (now `tf|block`, `body:$1` only) | — | **STALE** (static enumeration drifted) |

  Key runtime insight (from `ast_return_transform.rs:193`): the sentinel is branch-sensitive — a self-annotated *single-rule* alt branch (`non_typedef_package_scope`) and a *sequence* alt branch (`implicit_class_handle dot`) package differently at runtime, so e.g. `nonrange_variable_lvalue` corrupts on `this.x` but not `pkg::x`. Only `$N` N≥2 can hit the sentinel; `$1` has the `other => other.clone()` fallback.

- ID: `SV-AST-SHAPE-FIDELITY.2.5`
  Status: `done` (2026-07-01, session #12)
  Goal: Fix candidate **#8 `interface_class_type`** — `class C implements pkg::IC; endclass`
  (a class implementing a package-scoped interface class — a real, reachable SV/UVM idiom)
  emits **1 `<invalid_sequence_access>`** (proven reachable in `.2.4`). Rule
  `grammars/systemverilog.ebnf:2478` `interface_class_type := ( scoped_interface_class_type_identifier
  | known_unscoped_interface_class_type_identifier ) ( parameter_value_assignment )? -> {name:$1, params:$2}`
  — IDENTICAL `{name/head:$1, params:$2}` shape to `base_class_type` (`.2.2`). Fix: named-lift
  `interface_class_type_head := scoped_interface_class_type_identifier | known_unscoped_interface_class_type_identifier`,
  then `interface_class_type := interface_class_type_head ( parameter_value_assignment )? -> {name:$1, params:$2}`.
  Full acceptance checklist + release/schema bump + lockstep per the `.2.1`/`.2.2`/`.2.3` precedent.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `class C implements pkg::IC; endclass` →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`
    (also `sv_2023`) yields the class's `implements` interface-class-type node
    `{name:{name:{body:"IC"}, scope:{…pkg…}, params:"<invalid_sequence_access>"}, params:[]}` — **1
    `<invalid_sequence_access>`** per scoped-`implements`, both profiles; also reproduced in isolation
    (`--entry-rule interface_class_type` on `pkg::IC` → 1, per the `.2.4` classification).
  - [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/systemverilog.ebnf:2478` (`interface_class_type`):
    `name: $1` binds a bare positional `$1` to the inline 2-way alternation
    `( scoped_interface_class_type_identifier | known_unscoped_interface_class_type_identifier )`. The
    inline-alt-`$N` corrupts the positional model in `rust/src/ast_pipeline/ast_return_transform.rs`
    (sentinel `:193`/`:438`): when the self-annotated `scoped_interface_class_type_identifier` branch
    (`-> {scope:$1,name:$2}`) wins, the rule's own `{name:$1, params:$2}` annotation mis-recurses onto
    the branch result, gluing a corrupt `params` slot onto the inner `name`. IDENTICAL mechanism to `.1`,
    `.2.1`, `.2.2` (the `{name/head:$1, params:$2}` twin of `base_class_type`), `.2.3`, `SVPP-0001`,
    `RTL-FE-0002`, `RTL-CE-0001`, `VHDL-0001`.
  - [x] **FIX** — lifted the inline alternation into the new un-annotated named rule
    `interface_class_type_head := scoped_interface_class_type_identifier |
    known_unscoped_interface_class_type_identifier` (`grammars/systemverilog.ebnf`, placed just before
    `interface_class_type`); `interface_class_type` now reads `interface_class_type_head (
    parameter_value_assignment )? -> {name:$1, params:$2}` (annotation text + positions unchanged).
    Fix-hierarchy tier = Level-1 declarative grammar edit; the `.2.2` `base_class_type_head` precedent.
    SV parser regenerated (`make -C rust focus_systemverilog`), release `parseability_probe` + debug
    `ast_pipeline` rebuilt.
  - [x] **ADDRESSED (verified)** — before→after on `class C implements pkg::IC; endclass`
    (`--parse-dump-ast-pretty` on `sv_2017` AND `sv_2023`): `<invalid_sequence_access>` **1 → 0** both
    profiles; the interface-class-type node's inner `name` loses the corrupt `params` sibling → clean
    `{name:{body:"IC"}, scope:{…pkg…}}`, outer `{name, params:[]}`; `parse_full` still passes. Isolation
    (`--entry-rule interface_class_type` on `pkg::IC`) also **1 → 0**.
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`sv_external_corpus_triage_gate`
    `parse_pass_total=14 parse_fail_total=0`); SV canonical cert `total 1309→1310 / witness 1288→1289 /
    UNKNOWN=20` unchanged, seeds 0/7/42 byte-identical (`spf=0`, `proof_reverify_failures=0`; IDENTICAL
    20-rule residual — 19 `no_path` + `context_member_method_call`; `interface_class_type_head` witnessed,
    ZERO newly-unknown, `DUMP_ALL` diff empty); 6 fully-certified grammars byte-identical
    `fully_certified=true` (SV-only regen — only `generated/systemverilog_parser.rs` regenerated; json cert
    `fully_certified=true` spot-checked; tracked diff = grammar + manifest + test + docs only, NO codegen);
    `cargo test --lib --features generated_parsers` **739/0/21ignored** (`systemverilog_ast_shape_contract`
    PASS — the 2 new samples validated against the regenerated parser via `PGEN_SYSTEMVERILOG_PARSER_PATH`);
    `--lint-grammar` `ordered_choice_shadowing=0 non_terminating=0 unreachable=0 profile_orphans=0`
    (1430→1431 rules, `always_matches=8` unchanged); clippy source-clean (`clippy_on_rust_change` exit 0;
    generated non-strict = established debt).
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` (+2 samples
    `interface_class_type_head_scoped`/`interface_class_type_scoped`, +1 calibration_history entry) +
    `ast_shape_contract.rs` dispatch arms (`interface_class_type_head`, `interface_class_type`);
    released-parser bug-ledger row `SV-0018`; SV integration contract `1.0.155 → 1.0.156` + schema
    `10 → 11` + § "AST-Shape Corrections — 1.0.156"; SV parser book (`schema-versioning.md` schema-11 row
    + intro, `welcome.md` version `11`, `json-carrier.md` +2 rows, `changelog-index.md` `1.0.156` entry)
    rebuilt GREEN via `systemverilog_parser_book_gate` (mdbook_build + tracked_html); CHANGES /
    DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS / TASK_TREE updated.

- ID: `SV-AST-SHAPE-FIDELITY.2.6`
  Status: `done` (2026-07-01, session #12)
  Goal: Fix candidate **#14 `nettype_declaration_sv_2023`** br1 `with`-clause — `nettype logic n
  with pkg::f;` (a nettype with a package-scoped resolution function — reachable at module/package/
  compilation-unit scope, proven in `.2.4`) emits **3 `<invalid_sequence_access>`**. The inline alt
  `( non_typedef_package_scope | class_scope )?` sits inside `( kw_with ( … )? tf_identifier )?` bound
  by `with_clause:$4`. Fix: named-lift the scope alt (shared `nettype_with_scope_prefix` or reuse
  `scoped_type_scope_prefix` if the alt is byte-identical — grep-verify first) so the `$4` positional
  model is restored. Full checklist + lockstep. (`sv_2023`-gated — verify the `sv_2017` nettype rule
  for a twin.)

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `module m; nettype logic n with pkg::f; endmodule` →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2023`
    (AND `sv_2017`) yields the nettype's `with_clause` inner scope element as
    `{data_type:"<invalid_sequence_access>", kind:"data_type", name:"<invalid_sequence_access>",
    with_clause:"<invalid_sequence_access>"}` glued in place of the scope — **3
    `<invalid_sequence_access>`** per scoped-`with`, BOTH profiles. The scoped-base br1 form
    (`nettype pkg::base_t my_nt;`) was already clean (0). Also isolated via the `.2.4` entry-aware dump.
  - [x] **ROOT CAUSE (WHY + WHERE)** — TWO rules (a proven sv_2017 twin): both
    `net_type_declaration_sv_2017` (`grammars/systemverilog.ebnf:3341`, `-> {data_type:$2, name:$3,
    with_clause:$4}`) and its sv_2023 twin `nettype_declaration_sv_2023` (`:3390`, `-> {kind:"data_type",
    data_type:$2, name:$3, with_clause:$4}`) br0 bound a **double-nested** inline alt
    `( non_typedef_package_scope | class_scope )?` inside the `with`-clause group `( kw_with ( … )?
    tf_identifier )?`. When the self-annotated `non_typedef_package_scope` branch won, the rule's own
    annotation mis-recursed onto the scope element (`rust/src/ast_pipeline/ast_return_transform.rs:193`/
    `:438`). IDENTICAL class to `.1`–`.2.3`, `.2.5`, `SVPP-0001`, `RTL-FE-0002`, `RTL-CE-0001`,
    `VHDL-0001`. The br1 forms (scope alt a DIRECT element, single-nested) → already clean.
  - [x] **FIX** — lifted the shared inline alternation into ONE new un-annotated named rule
    `nettype_scope_prefix := non_typedef_package_scope | class_scope` (`grammars/systemverilog.ebnf`,
    placed just before `net_type_declaration_sv_2017`), referenced at all 4 nettype occurrences (both
    profiles, both branches) via `nettype_scope_prefix?` (annotation text + positions unchanged). Order
    `non_typedef_package_scope | class_scope` PRESERVED — distinct from the reversed
    `scoped_type_scope_prefix` (`.2.3`), so NOT reused. Fix-hierarchy tier = Level-1 declarative grammar
    edit; the `.2.3` `scoped_type_scope_prefix` shared-named-lift precedent. SV parser regenerated;
    release `parseability_probe` + debug `ast_pipeline` rebuilt.
  - [x] **ADDRESSED (verified)** — before→after on `nettype logic n with pkg::f;`
    (`--parse-dump-ast-pretty` sv_2017 AND sv_2023): `<invalid_sequence_access>` **3 → 0** both profiles;
    the `with_clause` inner scope → clean `{body:{kind:"package", name:{body:"pkg"}}}`; the scoped-base
    br1 form (`nettype pkg::base_t my_nt;`) stays **0**; `parse_full` still passes.
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`sv_external_corpus_triage_gate`
    `parse_pass_total=14 parse_fail_total=0`); SV canonical cert `total 1310→1311 / witness 1289→1290 /
    UNKNOWN=20` unchanged, seeds 0/7/42 byte-identical (`spf=0`, `proof_reverify_failures=0`; IDENTICAL
    20-rule residual — 19 `no_path` + `context_member_method_call`; `nettype_scope_prefix` witnessed,
    ZERO newly-unknown); 6 fully-certified grammars byte-identical `fully_certified=true` (SV-only regen
    — only `generated/systemverilog_parser.rs` regenerated; json `fully_certified=true` spot-checked;
    tracked diff = grammar + manifest + test + docs, NO codegen); `cargo test --lib --features
    generated_parsers` **739/0/21ignored** (`systemverilog_ast_shape_contract` PASS — the 2 new samples
    validated against the regenerated parser via `PGEN_SYSTEMVERILOG_PARSER_PATH`); `--lint-grammar`
    `ordered_choice_shadowing=0 non_terminating=0 unreachable=0 profile_orphans=0` (1431→1432 rules,
    `always_matches=8` unchanged); clippy source-clean (`clippy_on_rust_change` exit 0).
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` (+2 samples
    `nettype_scope_prefix_pkg`/`net_type_declaration_with_clause`, +1 calibration_history entry) +
    `ast_shape_contract.rs` dispatch arms (`nettype_scope_prefix`, `net_type_declaration_sv_2017`);
    released-parser bug-ledger row `SV-0019`; SV integration contract `1.0.156 → 1.0.157` + schema
    `11 → 12` + § "AST-Shape Corrections — 1.0.157"; SV parser book (`schema-versioning.md` schema-12 row
    + intro, `welcome.md` version `12`, `json-carrier.md` +2 rows, `changelog-index.md` `1.0.157` entry)
    rebuilt GREEN via `systemverilog_parser_book_gate` (mdbook_build + tracked_html); CHANGES /
    DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS / TASK_TREE updated.

- ID: `SV-AST-SHAPE-FIDELITY.2.7`
  Status: `done` (2026-07-01, session #12)
  Goal: Fix candidate **#21 `class_scoped_call_prefix`** (the `SV-0013` rule) — `pkg::C::foo()`
  (a package-class-scoped static method call — reachable in statement + assignment-RHS context,
  proven in `.2.4`) emits **2 `<invalid_sequence_access>`**. Rule `grammars/systemverilog.ebnf:6317`
  `class_scoped_call_prefix := ( scoped_class_scoped_call_prefix_identifier | known_unscoped_class_scoped_call_class_identifier
  | known_unscoped_class_scoped_call_interface_class_identifier | known_unscoped_class_scoped_call_type_parameter_identifier )
  ( parameter_value_assignment )? scope_resolution ( … )* -> {head:$1, params:$2, scope_chain:$4}` —
  IDENTICAL 4-way `{head:$1, params:$2, scope_chain:$N}` shape to `class_scope_type` (`.2.3`). Fix:
  named-lift `class_scoped_call_prefix_head := <4 alts>`. NOTE: `SV-0013` gated branches INSIDE the alt
  but did not lift it — this completes that rule. Full checklist + release/schema bump + lockstep.

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `module m; initial pkg::C::foo(); endmodule` (AND the
    assignment-RHS `initial x = pkg::C::foo();`) →
    `./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog … --profile sv_2017`
    (also `sv_2023`) yields the `class_scoped_call_prefix` node
    `{head:{name:{body:"C"}, scope:{…pkg…}}, params:"<invalid_sequence_access>",
    scope_chain:"<invalid_sequence_access>"}` — **2 `<invalid_sequence_access>`** per scoped
    static call, all 4 cases (stmt/asn × sv_2017/sv_2023). Also isolated via the `.2.4`
    entry-aware dump (`--entry-rule class_scoped_call_prefix` on `pkg::C::` → 2).
  - [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/systemverilog.ebnf` `class_scoped_call_prefix`
    (the `SV-0013` rule, ~`:6336`): `head: $1` binds a bare positional `$1` to the inline 4-way
    alternation `( scoped_class_scoped_call_prefix_identifier |
    known_unscoped_class_scoped_call_class_identifier |
    known_unscoped_class_scoped_call_interface_class_identifier |
    known_unscoped_class_scoped_call_type_parameter_identifier )`. The inline-alt-`$N` corrupts
    the positional model in `rust/src/ast_pipeline/ast_return_transform.rs` (sentinel `:193`/`:438`):
    when the self-annotated `scoped_class_scoped_call_prefix_identifier` branch
    (`-> {scope:$1, name:$2}`) wins, the rule's own `{head:$1, params:$2, scope_chain:$4}`
    mis-recurses onto the branch result so `params` (`$2`) and `scope_chain` (`$4`) resolve
    out-of-range → `<invalid_sequence_access>`. IDENTICAL mechanism + the same 4-way
    `{head:$1, params:$2, scope_chain:$N}` shape as `class_scope_type` (`.2.3`); the un-lifted
    twin. `SV-0013` gated the branches INSIDE the alt (predicates) but did NOT lift the inline
    structure — so `head:$1` still corrupted. Same ledgered class as `SVPP-0001`, `RTL-FE-0002`,
    `RTL-CE-0001`, `VHDL-0001`, `SV-0014`..`SV-0019`.
  - [x] **FIX** — lifted the inline 4-way alternation into the new un-annotated named rule
    `class_scoped_call_prefix_head := scoped_class_scoped_call_prefix_identifier |
    known_unscoped_class_scoped_call_class_identifier |
    known_unscoped_class_scoped_call_interface_class_identifier |
    known_unscoped_class_scoped_call_type_parameter_identifier`
    (`grammars/systemverilog.ebnf`, placed just before `class_scoped_call_prefix`);
    `class_scoped_call_prefix` now reads `class_scoped_call_prefix_head ( parameter_value_assignment
    )? scope_resolution ( class_identifier ( parameter_value_assignment )? scope_resolution )* ->
    {head:$1, params:$2, scope_chain:$4}` (annotation text + positions `$1`..`$4` unchanged; the
    `.2.3` `class_scope_type_head` precedent). Fix-hierarchy tier = Level-1 declarative grammar edit.
    SV parser regenerated (`make -C rust focus_systemverilog`), release `parseability_probe` + debug
    `ast_pipeline` rebuilt.
  - [x] **ADDRESSED (verified)** — before→after on `pkg::C::foo()` (`--parse-dump-ast-pretty` sv_2017
    AND sv_2023, statement + assignment-RHS forms): `<invalid_sequence_access>` **2 → 0** all four
    cases; `params`/`scope_chain` go from the corrupted sentinels to the clean empty arrays `[]`,
    `head` stays the correct `scoped_class_scoped_call_prefix_identifier` `{scope, name}`; isolation
    (`--entry-rule class_scoped_call_prefix` on `pkg::C::`) also clean; `parse_full` still passes.
  - [x] **NO REGRESSION** — SV external corpus **14/14** (`sv_external_corpus_triage_gate`
    `parse_pass_total=14 parse_fail_total=0`); SV canonical cert `total 1311→1312 / witness
    1290→1291 / UNKNOWN=20` unchanged, seeds 0/7/42 byte-identical (`spf=0`,
    `proof_reverify_failures=0`; IDENTICAL 20-rule residual — 19 `no_path` +
    `context_member_method_call`; `class_scoped_call_prefix_head` witnessed, ZERO newly-unknown,
    `DUMP_ALL` residual list identical); 6 fully-certified grammars byte-identical
    `fully_certified=true` (SV-only regen — git diff = grammar + manifest + test only, NO codegen;
    json `fully_certified=true` spot-checked); `cargo test --lib --features generated_parsers`
    **739/0/21ignored** (`systemverilog_ast_shape_contract` PASS — the 2 new samples validated
    against the regenerated parser via `PGEN_SYSTEMVERILOG_PARSER_PATH`); `--lint-grammar`
    `ordered_choice_shadowing=0 non_terminating=0 unreachable=0 profile_orphans=0` (1432→1433 rules,
    `always_matches=8` unchanged); clippy source-clean (`clippy_on_rust_change` exit 0; generated
    non-strict = established debt).
  - [x] **LOCKSTEP** — shape-contract manifest `systemverilog_v1.json` (+2 samples
    `class_scoped_call_prefix_head_scoped`/`class_scoped_call_prefix_scoped`, +1 calibration_history
    entry) + `ast_shape_contract.rs` dispatch arms (`class_scoped_call_prefix_head`,
    `class_scoped_call_prefix`); released-parser bug-ledger row `SV-0020`; SV integration contract
    `1.0.157 → 1.0.158` + schema `12 → 13` + § "AST-Shape Corrections — 1.0.158"; SV parser book
    (`schema-versioning.md` schema-13 row + intro stale "now `10`" → "now `13`" **pre-existing
    partial-lockstep drift corrected** — `.2.5`/`.2.6` updated the enumeration + table but not the
    leading number, flagged per [[feedback_be_alert_root_cause_fishy_immediately]]; `welcome.md`
    version `13`; `json-carrier.md` +2 rows; `changelog-index.md` `1.0.158` entry) rebuilt GREEN via
    `systemverilog_parser_book_gate`; CHANGES / DEVELOPMENT_NOTES / MEMORY / LIVE_ACHIEVEMENT_STATUS /
    TASK_TREE updated.

- ID: `SV-AST-SHAPE-FIDELITY.3`
  Status: `done` (2026-07-01, session #12)
  Completion (`.3`, PURE-DOCS): SV parser book timeline backfilled — `schema-versioning.md`
  gained four `6 (unchanged)` per-release rows for `1.0.148`/`1.0.149`/`1.0.150`/`1.0.151`
  (ledger `SV-0010`/`SV-0011`/`SV-0012`/`SV-0013`, all schema-neutral: SVA sequence & property
  precedence-cascade grammar fixes, the library-cohort `file_path_spec` LRM path fix, and the
  class-scoped-call reach-gap closure), and its schema-6 row's book-timeline note was updated
  from "pending backfill" to "now backfilled above". `changelog-index.md` gained the missing
  `### 1.0.152` (SV-AST-SHAPE-FIDELITY.1 / `SV-0014` / schema 6→7 ANSI-port fix) and `### 1.0.151`
  (`SV-0013` reach-gap) entries, and the three stale "`1.0.151`–`1.0.152` not yet indexed" notes
  (on the `1.0.153`/`1.0.154`/`1.0.155` entries) were removed. Historical details sourced from the
  released-parser bug ledger + integration contract (tools-verified mapping: `1.0.148`→`SV-0010`,
  `1.0.149`→`SV-0011`, `1.0.150`→`SV-0012`, `1.0.151`→`SV-0013`, `1.0.152`→`SV-0014`). No code /
  grammar / manifest change — book source only; `systemverilog_parser_book_gate` GREEN (mdbook_build
  + tracked_html rebuilt). Closes the pre-existing SV-book timeline drift discovered during `.1`.
  Goal: Backfill the SV parser book `schema-versioning.md` per-release timeline rows for
  releases `1.0.148`–`1.0.151` (the schema-`6` era: ledger `SV-0010`/`SV-0011`/`SV-0012`/
  `SV-0013`), which were never added to the book timeline (pre-existing lockstep drift
  discovered during `.1`). `.1` added the schema-`7` row, a bridging schema-`6` row (the
  `1.0.147` 5→6 bump, `SV-0009`), and corrected the stale intro (`now 3` → `now 7`) +
  `welcome.md` (`version 4` → `7`, "early phase" → "mature"); this leaf completes the
  per-release backfill so the book timeline is row-complete against the contract Contract
  Identity schema note. **Scope extended (`.2.1`, 2026-07-01):** the SV book
  `changelog-index.md` was also found to be missing per-release entries for `1.0.151`–`1.0.152`
  (its newest entry was `1.0.150`; `.2.1` added its own `1.0.153` entry above the gap) — backfill
  the `1.0.151`/`1.0.152` `changelog-index.md` entries here too, alongside the
  `schema-versioning.md` `1.0.148`–`1.0.151` rows, so both SV-book timelines are row-complete.

### `.4` — ⭐ the AST-shape contract locks **2.09 %** (22 / 1 055) of the annotated surface, so 98 % of the parser is checked for *parseability* and never for *correctness* (routed in by `SV-CORPUS-GRAD.3.18`, 2026-08-09)

- **Status: `todo`** (routed, not worked — the SV release lane is locked to
  `SV-CORPUS-GRAD`; this does not block it, but it prices what "verified" means for Nexsim).
- **The motivating defect, measured.** `SV-CORPUS-GRAD.3.18` found that
  `soft x dist {5, 8};` had **parsed with the wrong tree for the entire life of the parser** —
  the LRM's two distribution items collapsed into one whose value was the concatenation
  `{5, 8}`. Every oracle this repo runs said green, because every one of them asks *did it
  parse*: the corpus pass count, the adjudication manifest, the triage gate, the syntax-closure
  gate. The only surface that could have caught it is this contract, and `dist` was in none of
  its samples.
- ⭐ **The answer to "what asks whether the tree is right", found 2026-12-17: a table of readings, and pairs of texts that mean the same.** Two instruments, each of a few seconds on the built parser:
  1. *A table of readings:* one line per text, with the reading that the standard gives it (`variable`, `net`, `interface port`, `name`, `call`, `type`, `value`, the style of a port list). 125 lines; release `1.0.255` gives 73 of them.
  2. *Pairs:* a change that cannot change the meaning is made in a real file, and the two trees are compared. An unrelated `import pkg::*;` in front moves 80 of 1,424 files (`SV-PARSE-STRICT.6`). Unrelated declarations in front (a typedef, a class, an interface, a package, a module) move none of 478. A comment in every space is `.8`.
  Both found in one evening what no verdict can show. They become a gate with the release that repairs what they found.
- **THE NUMBER (measured at HEAD, 2026-08-09):**

  | quantity | value |
  |---|---|
  | return-annotation entries in `generated/systemverilog_return_annotations.json` | **2 284** |
  | distinct SV rules carrying a return annotation | **1 055** |
  | distinct rules named by an `ast_shape_contract` sample | **30** (32 samples) |
  | …of those, rules that carry a return annotation | **22** (the other 8 are un-annotated named lifts) |
  | **shape-locked share of the annotated surface (22 / 1 055)** | **2.09 %** |

  ⛔ **This is deliberately NOT stated as "97.9 % of the contract is missing".** The contract was
  built as a *regression lock for known corruption sites* (`SV-0014`…`SV-0020`), and for that
  purpose 30 targeted samples are the right design, not a shortfall. The honest finding is
  narrower and worse: **there is no instrument anywhere in the repo that asks "is the emitted
  tree RIGHT?" for the other 1 033 rules** — only whether they parse. `dist` is the existence
  proof that the difference is not theoretical.
- **Owed:** decide what the correctness surface for AST shape should be — candidates include
  (a) a generated sample per annotated rule seeded from each rule's `@probe_sample`, checked
  for *structure* rather than pinned bytes, (b) a coverage ratchet that refuses to fall, (c) a
  rule that any burn-down leaf touching an unsampled rule must add a sample (the cheap,
  immediately-adoptable half — `.3.18` did exactly this by hand). ⚠️ Cost and value both need
  measuring before choosing; a 1 055-sample manifest that nobody can review would be its own
  defect.

### `.5` — the SV book's schema timeline has now rotted TWICE, so the fix is a currency GATE, not a third manual backfill (routed in by `SV-CORPUS-GRAD.3.18`, 2026-08-09)

- **Status: `todo`** (routed).
- **What happened, twice.** `.3` above backfilled `schema-versioning.md` rows
  `1.0.148`–`1.0.151` and corrected a stale intro (`now 3` → `now 7`) because the book timeline
  had fallen behind the contract. On 2026-08-09 `SV-CORPUS-GRAD.3.18` found the *same file* in
  the *same state* again: the prose read *"is now `16`"* while the contract carried `19`, and
  the table skipped schemas **17, 18 and 19** — three releases, roughly three weeks. Rows
  reconstructed there from the contract + ledger, and the prose now names the contract as the
  tie-breaker.
- ⭐ **The transferable point: a surface that has been manually backfilled twice will be
  backfilled a third time.** `PUBLISHED-VERSION-CURRENCY` already holds the DONE-BAR register
  equal to its book view in both directions and fails the commit on drift — it passed green
  throughout this rot because it does not read this file. The mechanism exists; only its
  coverage is missing.
- **Owed:** extend the currency check (or add a sibling) so the SV book's
  `schema-versioning.md` newest row and its prose value must equal
  `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` § "SystemVerilog AST-dump
  schema version", and the `changelog-index.md` newest release must equal the contract version.
  ⚠️ Check the other eight per-parser books for the same gap before assuming it is SV's — the
  drift is a property of the *pattern*, not of this family.

### `.6` — `s.a` is a name, and the tree calls it a method call (`todo`, opened 2026-12-17; the grammar is written and checked through the interpreter)

- **What.** Every read of a struct member or of a hierarchical name, `assign y = s.a;`, `top.u.x`, `this.x`, is returned as `call` / `split_direct_callable_method` / `built_in` / `array_manipulation`, a call of the built-in array method `a`. With a select behind it, `s.a[3]`, the same name is `hierarchical` under `sv_2017`, and under `sv_2023` it is a call again.
- **WHY + WHERE.** `primary_sv_2017` and `primary_sv_2023` list `call_primary` before `hierarchical_identifier select`. Both match `s.a` to the same end, since a method may be called without its parentheses, and a tie goes to the first. A.8.4 lists the name first. Only the declaration of `s` tells whether `a` is a method, and a consumer looks that up.
- **Repair.** The name first, in both editions. `s.a()`, `s.a with ( … )` and `s.unique` are longer as calls, or calls alone, and stay calls. 26 rows of the table of readings, all right on the candidate; the release has 16 under `sv_2017` and 13 under `sv_2023`.
- **This moves the tree of most designs.** The contract gets a table of what moves. Nexsim was asked on 2026-12-17 and agrees, with three conditions, each read on the candidate: the path keeps its order and each segment its own select (`s[1].a[3].b` is one name; the select of the last segment stands in `select`); `s.a()` stays different from `s.a`; `q.sum with ( … )`, `o.randomize with { … }`, `obj.start;` and `f;` stay calls.
- **Checked on real files:** 600 files of at most 4,000 bytes, released grammar against the candidate without this step: 420 read by one of the two, none lost, one won, 13 moved, each a variable that was a net or an interface port.
- **`o.g(1).h` stays a call.** Neither edition has a member select on the result of a call, so a method call is the only reading of `.h` there (A.8.2).

### `.7` — A declared name is read as what its declaration says, where a type or a value may stand (`todo`, opened 2026-12-17; written and checked the same way)

- **What.** `typedef int T;` and then `n #(T) u();`, `int x[T];`, `$bits(T)`, `type(T)`: the tree has a value with the name `T`, where `int` in its place gives a type. `int x[T];` is an associative array and is returned as `unpacked` / `expression`. The other way round, `parameter W = 4;` and then `W'(x)` is returned as a cast to a type `W`.
- **WHY + WHERE.** In `param_expression`, `unpacked_dimension_size_sv_only`, `system_tf_call` and `type_reference` the value stands first, in `simple_type` the type. A bare name matches both, and nobody asks the facts `type_name` and `parameter_name`, which the grammar has.
- **Repair.** Each first alternative refuses a bare name that the text declares as the other thing. A name that the text does not declare, or declares as both, is read as before. 32 rows of the table, all right on the candidate; the release has 16.
- **Not changed:** the key of an assignment pattern, `'{hdr: 1}`. A member of a struct may have the name of a type, and the key then means the member.

### `.8` — A comment stands in the tree (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17; written and checked through the interpreter)

- **What.** `initial /* c */ $display("x");` gives `"name": [["/* c */"], "$display"]`, and without the comment `[[], "$display"]`. A rule whose body is `trivia /token/`, with no return annotation, returns both parts. Measured by writing a comment into every space of 60 real files: 12 places, first the name of a system task (1,953 of 2,150), then `packed`, `extends`, `implements`, `with`, `dist`, `soft`, `tagged`, `disable iff`.
- A number with a comment between its parts, `4 /* c */ 'b01`, keeps the comment in its text.
- **Owed:** the token alone at each of them (`-> $2`). That is a new shape for a consumer who reads `name[1]`, so it belongs in the same release as `.6` and `.7`, with one step of the schema.
- **Written 2026-12-17,** with `.9`: 342 token rules return the token alone. Five rules without a template get one, and the expression chain step gets `{op, attributes, operand}`.

### `.9` — Optional parts come with their punctuation (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17; Nexsim wants it, in the same release; written and checked through the interpreter)

- **What.** An optional group without a template of its own is returned as it stands in the text: the arguments of a call are `[{"kind": "lparen"}, …, {"kind": "rparen"}]`, an initial value `[{"kind": "assign"}, …]`, a label `[{"kind": "colon"}, …]`. At least 98 places in 1,300 real files, 7,624 times; the call's arguments (2,261), a named connection's value (1,296) and the bits of a select (1,087) lead.
- **The choice.** Named fields at all of them move many shapes, and the contract documents the present ones. Nexsim, the consumer, has no reader of our trees yet (its answer of 2026-12-17), so the cheapest moment is now.
- **Decided 2026-12-17:** named fields, in the release of `.6` to `.8`. Nexsim asked for it, since nothing of its own reads our trees in any version. Its condition: absent and present but empty stay different, `.port` from `.port()` and `f` from `f()`. Both pairs differ today.
- **The size, counted in the grammar:** 327 groups of several parts are returned as they stand, in 201 rules; 278 of them hold punctuation. Five forms make up 169: `: x` (59), `( x )` (45), `[ x ]` (27), `= x` (20), `, x` (18).
- **The form.** One value behind its punctuation: the field holds the value, or `[]` where the group is absent. Several values: one field for each. A group that may be empty itself gets a rule of its own with a named field, so absent and empty stay apart.
- **It waits for `ENGINE-UNIVERSAL-SERVICES.167`,** which lets a template take one part of an optional group. With that, most of the 278 are an edit of the template and no new rule.
- **Written 2026-12-17.** 340 groups and templates, and 101 rules of their own with named fields: an argument list is `{items}`, a path segment `{name, select}`, a chain step `{op, attributes, operand}`. A group with a lookahead in it holds a place too, so `{<<4{x}}` gave the slice size as `[size, []]`; it is the size now. A rule of the expression that is left-recursive by way of other rules keeps the form the rewriting reads: there `$N::K` is a rule of its own, and the rewriting still removes all four cycles. Until `.167` is compiled, `$N::K` on a group that is not repeated is written as a rule for the interpreter (`emulate`); the grammar that ships has the short form.
- **Checked 2026-12-17 on the interpreter,** 125 rows of the table and real files of at most 4,000 bytes: under `sv_2017` 285 texts (231 read by both, 45 refused by both), under `sv_2023` 245 (196 and 40), under `verilog_2005` 245 (79 and 165). The candidate reads 2 more under each SystemVerilog edition. It refuses 7 that the release reads: the rows of the table that must be refused (`SV-PARSE-STRICT.6`, `.7`, `.8`). In none of the trees stands a punctuation node, a pair of comment and token, or a marker text. Lists inside lists are left at two places, each the standard's own: an argument left out, `f(a,,b)`, is `[]` in its place; and several attribute instances, `(* a *) (* b *)`, are a list of instances, each a list of specifications.

- **Found 2026-12-18, at the first generation with the engine change compiled.** The generator refused the grammar: `select_expression` alternative 2 is left-recursive, and its template took `$6::2`, which the fold of a left-recursive chain cannot express (`ENGINE-UNIVERSAL-SERVICES.8`'s refusal, at generation). The interpreter never meets it, so no reading had shown it. The rule was missing from `fields.py`'s list of rules on a left-recursive route. It is on it now: the group is the rule `select_matches := kw_matches integer_covergroup_expression -> $2`, and both alternatives take `matches: $N`, `[]` when absent, as before. A scan of the candidate finds no other left-recursive alternative whose template extracts. The grammar moves by 12 lines (`rust/target/routed_in_5/g24/sv/chain.sh`, `SV-CHAIN: OK abfe1cf7…`).
- **Found 2026-12-18, when the syntax closure gate was first run on the release's grammar: an instrument that reads the grammar's text did not know the lifted rule.** The gate begins with the scope-prefix rendering sweep (`SV-CORPUS-GRAD.40`), and that sweep finds the renderings of A.8.4's `[ class_qualifier | package_scope ]` by what follows them: `hierarchical_identifier`, or the callable receiver's inline loop `( non_keyword_identifier hierarchical_bit_select dot …`. This leaf made that loop `callable_receiver_segment*`, so the sweep found no rendering in `split_callable_receiver_scope`, and its red control refused: *"not a found rendering carrying `class_scope` — nothing to strip"*. The same drift as `.3.42`'s, which went unseen for four weeks. Repaired in the sweep (`docs/tasks/artifacts/sv_corpus_grad/scope_prefix_rendering_drift/sweep_scope_prefix_renderings.py`): `callable_receiver_segment*` is a third follower, and the inline loop stays one. Measured: `SCOPE-PREFIX-RENDERING-DRIFT-RED-CONTROL: stripped=class_scope@split_callable_receiver_scope rc=1 drift_reported=yes`; `SCOPE-PREFIX-RENDERING-DRIFT: sites=4 drift=0 pinned=2 members=2 attribution_broken=0 attribution_rederived=yes` (117 s). The attribution of `.13c.2j` holds on the release: `class_scope` and `local` flip the reproducers at the callable receiver alone.
- **Found 2026-12-18, when the Verilog-2005 conformance gate was first run on the release's grammar: a lifted group that one profile cannot reach.** This leaf lifted `system_tf_call`'s `( comma ( clocking_event )? )?` into `trailing_clocking_event`. `clocking_event` is a SystemVerilog rule, so under `verilog_2005` the new rule is the comma alone, and the loop before it, `( comma !at_sign ( expression )? )*`, always takes a comma first: the rule adds to no text that profile accepts. As an inline group nobody counted it; as a rule the certificate does, and read it UNKNOWN under `verilog_2005` at seeds 0, 7 and 42, in the canonical basis and in the union (HEAD, measured the same morning with HEAD's binary: `1249/397/838/14`, union UNKNOWN 1, `member_identifier`). IEEE 1800-2017 A.8.2 writes the tail, `system_tf_identifier ( expression { , [ expression ] } [ , [ clocking_event ] ] )` (`docs/systemverilog/2017/md/section-41-data-read-api.md:2922`); IEEE 1364-2005 A.8.2 has no clocking event in a system call. *Repair:* the rule is given the SystemVerilog profiles, as its twin `trailing_notifier_2` has `verilog_2005` (`tce.py`, `q` → `r`). *Checked:* the lint's counters are the same; through the interpreter, `$display(a, )`, `$display(a, , b)`, `$f(a, b)`, `$f(a, )`, `$f(a, @(posedge c))`, `$rose(a, @(posedge clk))` and `$past(a, 1, , @(posedge c))` give the same tree and verdict before and after under all three profiles (`CMP: readings=21 differing=0`); the repro bank on the build, `checked=2079 … failures=0`.

### `.10` — No item, statement or expression says where it stands in the source (`todo` — ⛔ REOPENED 2026-12-29: marked done in error by `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17 from Nexsim's first slice; planned: release `1.0.258`)

> ⛔ **CORRECTION, 2026-12-29: this leaf was never built, and its heading said done in a published commit.** The
> commit of release `1.0.256` (`96cbf3b4e`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`) marked `.8` to `.18` done together. Read
> again on 2026-12-29, after Nexsim (now reading the tree to simulate designs) asked again for source ranges: the tree of
> a two-module file from the `1.0.257` candidate's release probe (SHA-256 `302a0206…`), `--parse-dump-ast … --profile
> sv_2017 --preprocess`, holds one `span`, the entry node's, and no `_meta`. Nothing in the release's record, its book
> or its contract says a range was added; only this heading did. The same file read for its neighbours: `.11` holds
> (`binary` nodes, no `operand_chain`), `.13` holds (`left`/`right`, no `lo`/`hi`). **Owned here, with the engine's
> part in `PARSE-SOTA.11.2`; planned for release `1.0.258`**, after `1.0.257`'s commit. Nexsim was told the same day.

- **What.** Only the node of the whole file has a `span`. In the tree of a small testbench, none of the objects below it has one. A front end needs the place of each item for its messages and for a debugger. Nexsim's list calls it blocking (`PGD-06`).
- **What exists.** The way back through the preprocessor: `origin_of_position` takes a byte of the expanded text and names the file and the line. And a design: `PARSE-SOTA.11`, the additive key `_meta` on every typed object, approved by the director and not built.
- **Owed.** The smallest form that serves: a range, start and end byte, on the nodes that a consumer asks for. **Agreed with Nexsim on 2026-12-17:** every module item, declaration, statement, expression, name, literal and instance connection; each port, parameter and declared variable for itself; data types and dimensions; delay and event controls, and each event of a list; each `case` item and generate branch. White space and comments at the ends do not count. If all of it costs too much: items and declarations first, then statements, names, connections, the other expressions. The operator token only if it costs nothing noticeable. The engine's part is neutral, so it belongs to `PARSE-SOTA.11`, and a grammar that does not ask for it keeps its tree and its speed. Size of the tree and time are measured before it is decided.

### `.11` — An expression comes as a flat chain, and the consumer has to know the precedence (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17 from Nexsim's first slice)

- **What.** `errors + q * 2 - 1 << 1` is `first` and four pairs of operator and operand. The contract says so and leaves the grouping to the consumer.
- **Why it should change.** The order is the standard's (1800 Table 11-2), the same for every consumer, so each would write the same table again. `LANG-CAPABILITY-AUDIT` lists a declared table of precedence as a capability that the engine lacks (P2-6, without an owner until now).
- **A wrong grouping that exists today.** `?:` is a node of its own around whole chains, and Table 11-2 puts it above `->` and `<->`. So `a -> b ? c : d` has the condition `a -> b`, and by the table it is `a -> (b ? c : d)`. `a ? b : c -> d` is wrong the same way.
- **Nexsim prefers the parser to do it** (2026-12-17), and does it itself if the measurement says no.
- **Written 2026-12-17** (`rust/target/routed_in_5/g24/sv/ops.py`; `i.ebnf` becomes `j.ebnf`). `expression`, `constant_expression` and the condition of a constraint are left-recursive rules with the levels of Table 11-2. `?:` is a step at its own level, `inside` a step of the relational level. The tree is `{kind: "binary", op, attributes, left, right}`, `{kind: "conditional", predicate: [clauses], attributes, then_expr, else_expr}` and `{kind: "inside", expression, ranges}`. Gone: `expression_base`, `expression_chain_step`, `expression_chain_operand`, `conditional_expression`, `constant_expression_chain_step`, `constant_conditional_tail` and `constraint_condition_step`. Through today's interpreter the steps fold from the left; the levels need the compiled `.168`, and the lint needs `.170`.
- **Owed.** First the cost: a chain is fast because one rule reads it, and 16 nested rules for each operand would not be. The candidate is a chain as it is read today, folded by a table that the grammar declares. **The engine's part is `ENGINE-UNIVERSAL-SERVICES.168`** (opened 2026-12-17): the rule is written as the standard writes it, `e := e op e | e ? e : e | operand`, with its levels declared once, and the engine's chain fold groups the steps. Treating `? x :` as one operator of its own level, right-associative, repairs `a -> b ? c : d` on the way. If the cost is low, it goes into the same release, so the tree of an expression moves once. Until it is there, the contract shows a function that groups a chain (*Grouping a chain*). It was run on 13 expressions, and every operator of the grammar has a rank in it.

- **Two chains left, found 2026-12-18 before the chain** (`rust/target/routed_in_5/g24/sv/exprtail.py`; `m.ebnf` becomes `n.ebnf`). The adjudication runner read 24 failures on the release's first build; among them three arms naming `operand_chain`. A search of the grammar for `first: $`, `rest: $` and `kind: "operand_chain"` then found two rules the step had left: the index of an element whose member follows (`hierarchical_index_expression`, `a[i+1*2].b`), `{first, rest, ternary}` in the order of the text, where `e[k+1]` was already a tree; and the left of a timing-check comparison (`scalar_timing_check_compare_chain`), `{kind: "base", body: {kind: "operand_chain", first, rest}}`, the shape of every expression through `1.0.255`. Both are now left-recursive rules under `@operator_levels: expression`, as the condition of a constraint is, over the same operands and operators, so no text changes verdict. Read on the compiled parser: `i + (1 * 2)`, `p ? 1 : 2`, `(a + (b * c)) == 1'b0`, and no `first`/`rest` or `operand_chain` left in the tree. Held by the shape-contract samples `hierarchical_index_is_a_tree` and `scalar_timing_check_compare_lhs_base` (its name kept; ledger `SV-0030` cites it). The names in that index still read as constant primaries: `.21`.

### `.12` — An implication in a constraint is returned as an expression with the operator `->` (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17; written and checked through the interpreter)

- **What.** `constraint c { mode == little -> len < 10; }` is the standard's example of an implication (18.5.6, Syntax 18-5). The tree has `expression` with the operator `implies`. With braces, `a -> { b; }`, the same constraint is `implies` with `condition` and `body`. Found by a remark of Nexsim.
- **WHY + WHERE.** In `constraint_expression` the expression stands first, its chain takes the `->` and what follows, and both readings end at the same `;`.
- **Repair.** The implication first, with a condition that ends at the first `->` or `<->`. The old alternative stays behind it, for a condition with `?:` or `<->` before braces. `(a -> b);` and `a <-> b;` stay expressions. 26 rows of constraints: the candidate gives 26 right, the release 12.

### `.13` — Three fields have the wrong name (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17 by reading the tree of Nexsim's first slice; written and checked through the interpreter)

- **What.** `logic [WIDTH-1:0] q;` has `{lo: WIDTH-1, hi: 0}` (read again on release `1.0.255` on 2026-12-18; this sentence first had the two values the other way round). The bounds are in their places: `lo` is the bound on the left and `hi` the one on the right. But the names say low and high, and in `[7:0]`, the usual order, `lo` holds 7. A consumer who trusts the names swaps every vector. The same names stand in part selects (`x[7:0]`), the range of `with [ … ]`, and the slices of a queue, whose kinds are `dollar_hi` and `dollar_lo` for `[a:$]` and `[$:b]`.
- **And two more.** `$fullskew(ref, data, 4, 6)` has `limit_setup: 4, limit_hold: 6`; 31.4.3 names them limit 1, the time the data event may follow the reference, and limit 2, the other way round (Table 31-9). The two tolerance forms of a value range in 2023 have `tol`, and the covergroup ranges `tolerance`.
- **WHY + WHERE.** The templates of `constant_range`, `array_range_expression`, `queue_slice_range_sv_only`, `sv_dollar_fullskew_timing_check` and `value_range_sv_2023`. The standard calls the bounds of a dimension the left and the right bound (20.7, `$left` and `$right`).
- **Repair.** `{left, right}` in all three; the queue's kinds `dollar_right`, `dollar_left`, `dollar_both`; `{limit1, limit2}`; `tolerance` in both places. The ranges of values, `inside {[lo:hi]}`, the cycle delays `##[1:3]` and the bins of a covergroup keep `lo` and `hi`: there the standard says low and high bound (11.4.13).
- **Found by** a census of every template of the candidate whose fields read two parts of the same rule (52 alternatives), each read against the standard.

### `.15` — One text gives two trees under `sv_2017` and `sv_2023` where it means the same (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17; written and checked through the interpreter)

- **Found by a metamorphic check:** the same text under both editions, the two trees compared. Of 157 texts that both read (60 real files and the table of readings), 63 came back as different trees, at 19 places. Under `sv_2023` the type of `typedef int T; T x;` stood two levels deeper; `x++;` was a statement of its own under 2017 and a blocking assignment under 2023; `parameter type T` was `{kind: "type", items}` under one and `{kind: "type_parameter", body: {forward_type, items}}` under the other.
- **WHY.** 90 rules have a form for each edition, and each form wrote its own template. 73 pairs differ in the grammar; read as shapes, kind and field names, 24 differ for one and the same construct (`shapes2.py`, a census over the pairs).
- **Repair, the form of 2023 where both say the same:** a field that one edition does not have is `[]` in the other (`dynamic_override`, `final_specifier` and `lifetime` of a class, `select` of a call and of an event trigger, `call` of a constraint primary); a kind that one edition did not write is written (`single`, `value`, `expression`, `with_data_source`, `data`); one construct gets one name (`nettype`, `nettype_id`, `interface` for the instance or port of an interface type, `elaboration_severity`, a type parameter `{kind: "type", forward_type, items}`, `const ref` `{kind: "ref", const_keyword, static_keyword}`, `union tagged` `{kind: "union", modifier}`); `x++;` is a blocking assignment in both; a type where 2023 also allows an incomplete class type is the type itself; `@x` is `{kind: "event", body}` in both. 2023's `dynamic_override_specifiers` read nothing as an object with two empty fields; it needs one of its parts now, so an absent one is `[]`.
- **What stays different is a construct of one edition:** a triple-quoted string, `$` in a range of values, `@*` read through `clocking_event`, `covergroup extends`. Under `verilog_2005` the trees differ where the language differs: `this.x` is a hierarchical name there, since `this` is no keyword.
- **To be a gate:** the comparison runs over the table of readings and real files for each release (`.4`).

### `.14` — Nodes that say nothing: the edition in which a rule was written, and a `body` around a node of its own (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17; written and checked through the interpreter)

- **What.** 78 rules choose between a form of 2017 and a form of 2023 and return `{kind: "sv_2017", body: …}`. In the tree of a counter, one object in eight is such a node; a consumer steps through it at every primary. The same text gives `sv_2017` under one edition and `sv_2023` under the other, and the tree of a Verilog file says `sv_2017` too.
- **Why it goes.** The caller chose the edition, so the node tells nothing. It makes the trees of one text differ between editions where the text means the same.
- **Repair.** These rules return what they read (`-> $1`), 159 templates, and the two places where a `net_declaration` held the tag inside.
- **The same kind of node, without a name:** 91 rules of one alternative wrap one reference as `{body: $1}`, an object with no `kind` and no other field: `limit: {body: <expression>}`, `attr_name`, which wraps an identifier twice, and 23 rules that only choose the form of one edition (`range_list := range_list_sv_2023 -> {body: $1}`). They return what they read now. A name keeps its object, `{body: "clk"}`, since a name needs a place for its source range (`.10`).

- **The member path of a select, found 2026-12-18 by the certificate** (`rust/target/routed_in_5/g24/sv/memberpath.py`; `o.ebnf` becomes `p.ebnf`). A.8.4 writes a member path before the index of a select (`{ . member_identifier bit_select } . member_identifier`), and `select`, `nonrange_select` and `constant_select` carried it, as `member_chain`. `fields.py` lifted the inline groups into six rules, and the certificate counted them for the first time: UNKNOWN on seeds 0 and 7, and the reach passes' samples parse without entering them (`assign foo.foo = 3.6;`, `rust/target/eng171/probes/o_seed0.log`). The name before the select reads every `.member[index]`: `hierarchical_identifier`, the generate scope of `ps_parameter_identifier`, the clockvar. Fourteen texts on both probes fill no member path, `a.b[i++].c` among them (an index that no constant expression reads, the one case A.8.4 leaves to the select). The corpus on release `1.0.255`: `MEMBER-CHAIN-CENSUS: probe=rust/target/rel121r/bin/release/parseability_probe profile=sv_2017 files=16336 accepted=10022 member_chain_fields=232278 filled=0 files_with_filled=0` (`rust/target/eng171/mp/member_chain_census.py`). The field said nothing, and the contract described it as "the optional `.foo.bar.baz` member dereference chain".
  - **Written.** The three selects lose the path and the field: `select := select_tail -> {tail: $1}`, `constant_select := constant_select_tail -> {tail: $1}`, `nonrange_select := bit_select -> {bits: $1}`; the six rules go; the three trees that `twin.py` aligned write `{tail}` or `{bits}` as well. The tail keeps its value: it always matched (its index list may be empty), so the `( … )?` around it is dropped rather than kept, where a lone optional group would give a list. No verdict moves: every text the path could read, the name reads.
  - **Checked through the interpreter**, `o.ebnf` against `p.ebnf`, every reading under `sv_2017`, `sv_2023` and `verilog_2005` of 46 texts (the select and member rows of the bank and the texts of this finding): the tree of `p` is the tree of `o` without `member_chain`, and every verdict is the same (`rust/target/eng171/mp/cmp.sh`).

### `.16` — Around `?:`, `matches` and `&&&`: three texts of the standard refused, one read wrong, one accepted that the standard refuses (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17 while writing the expression rules of `.11`)

- **Reproduced 2026-12-17** on release `1.0.255` (`rust/target/routed_in_5/g24/rgx/probe_1806`), in `sv_2017` and `sv_2023` alike, each text inside `module m; initial … endmodule`:

  | Text | Standard | `1.0.255` |
  | --- | --- | --- |
  | `if (a ? b : c) x = 1;` | valid: `cond_predicate` holds `expression_or_cond_pattern`, which is any `expression` (A.6.6, A.8.3) | **refused** |
  | `if (a ? b : c &&& d) x = 1;` | valid, the same way | **refused** |
  | `y = e matches 3 ? 1 : 0;` | valid: `cond_pattern ::= expression matches pattern`, and `pattern` may be a `constant_expression` (12.6) | **refused** |
  | `if (e matches 1 &&& b) x = 1;` | valid: the pattern is `1`, then the clause `b` | accepted, **read as the pattern `1 && &b`** |
  | `assign y = a &&& b;` | invalid: `&&&` is no operator of an expression | **accepted**, read as `a && &b` |

  The standard's own examples of 12.6.2 read right, because their patterns are in parentheses.
- **Root cause, read in the grammar.**
  1. `cond_predicate` is built on `expression_base`, the chain without `?:`, so a conditional cannot be a predicate. `if ((a ? b : c))` is accepted.
  2. A `pattern` that is a `constant_expression` reads as far as it can. It takes `3 ? 1 : 0`, so the `?` that the conditional needs is gone. The parser does not go back to try the shorter pattern.
  3. Three `&` are read as `&&` and a unary `&` wherever that fits. The standard writes `&&&` as one terminal (A.6.6, A.6.7, A.7.5.1), and every reading of its examples treats it as one token.
- **Repair, with the expression rules of `.11`.**
  - `logical_and` does not read `&&` in front of a third `&`. Then `a && &b` still needs its space, as in every tool that cuts tokens.
  - The predicate is read from the new `expression`, which knows `?:`. A pattern stops in front of `?` and `&&&` that belong to the conditional around it.
  - Each text of the table becomes a row of the shape table, with its tree.
- **Also under `verilog_2005`:** `y = a &&& b ? 1 : 0;` and `if (a &&& b) x = 1;` are accepted. 1364-2005 has `&&&` in timing checks only (A.7.5.1); its `if` takes an `expression` (A.6.6).
- **Written 2026-12-17** (`rust/target/routed_in_5/g24/sv/ops.py`, with `.11`; `i.ebnf` becomes `j.ebnf`):
  - `logical_and := trivia "&&" !( ampersand_glued )`, with `@glued: true` on `ampersand_glued := /&/`. The third `&` is looked for at the very next byte. A plain `!( "&" )` skips layout first and refused `a && &b`, measured.
  - The predicate of `if` reads whole expressions.
  - The clauses of the predicate of `?:` read `expression_before_question` and `pattern_before_question`, which stop in front of `?`.
  - `&&&` and `matches` are SystemVerilog only.
  - Through the interpreter, the three texts are read, `assign y = a &&& b;` is refused, and `a && &b`, `a && /* c */ &b` and the `&&&` of a timing check are read.
- **Ledger:** seven rows `SV-0142` onward, written after mirror run 21 (no new open row beside a mirror).

### `.17` — A port written as a bare name in an ANSI list is called a variable or a net; it takes all from the port before it (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17; written and checked through the interpreter)

- **What.** `module test(input wire load, in, output reg out1, out2);`: `in` and `out2` are returned as `{kind: "variable", header: []}` under `sv_2017` and `sv_2023`. Under `verilog_2005` they are `{kind: "net_or_interface"}` with an empty header. 23.2.2.3: "If the direction, port kind and data type are all omitted, then they shall be inherited from the previous port"; unpacked dimensions are not inherited. In Verilog-2005 the name is one more name of the declaration before it.
- **And the `=` of a default in Verilog-2005.** `module m(output reg a = 1, b = 0);` gives `a` the default `<expression>` and `b` the default `[{kind: "assign"}, <expression>]` (`ansi_port_default_governed_v2005 -> [$1, $2]`, also in the released grammar).
- **Repair, written** (`rust/target/routed_in_5/g24/sv/inherit.py`, after `twin.py`: `h.ebnf` becomes `i.ebnf`): such a port is `{kind: "inherited", name, dims, default}` in every edition, and it is tried first, so it wins the tie with a header that reads nothing. The two header forms then need their header. The default of Verilog-2005 is the value.
- **And five texts that 1364-2005 forbids, accepted under `verilog_2005`** (release `1.0.255` and candidate alike, found 2026-12-17 by the three-edition comparison): `module m(wire x, y);`, `module m([3:0] x, y);`, `module m(signed x, y);`, `module m(input a, wire b);` and `module m(input a, signed [3:0] b);` (the second and third found 2026-12-18 by the verdicts on the candidate). Each port declaration of 1364-2005 opens with its direction (A.1.3, `input_declaration ::= input [ net_type ] [ signed ] [ range ] list_of_port_identifiers`), and a name after it belongs to its list without a type of its own. The form `ansi_net_port_header_none_v2005` let such a name carry a net type, signing and range. `inherit.py` removes it, so the name stands alone, and the five are refused. `input a, b`, `output reg a, b = 1` and `input wire load, in, …` are read as before; `output a, b = 1` stays refused, since an output net takes no initial value. SystemVerilog allows all three (23.2.2.3, `module mh0 (wire x);`) and keeps reading them.
- **Checked:** the three editions give the same tree for `not_a_latch1.v`. The 15 examples of 23.2.2.3 and two more (`input a, b = 1, output reg c, d [3:0]`, `ref int q[$], r[$]`) get the same verdicts as `1.0.255`. Lint is clean, and the left-recursion pass eliminates the same 4 rules.

### `.18` — The kind of an ANSI port names the form of the grammar that read it, not what the port is (✅ DONE 2026-12-18, release `1.0.256`, `PGEN-SV-AST-SHAPE-FIDELITY-0017`; opened 2026-12-17)

- **What.** `output reg out1` is returned as `{kind: "net_or_interface"}`, and so is every port with an explicit data type and no `var`. By 23.2.2.3 an output with an explicit data type is a variable, and an input or inout is a net. The two forms of the grammar, `net_port_header` and `variable_port_header`, both read `output reg out1` to the same length, and the first wins.
- **Why it misleads.** A consumer that trusts the kind treats every `output logic q` as a net. Which it is depends on the direction, `var`, the data type and, for a bare name, the port before it. The parser can answer the first three from the text; the fourth needs `.17`.
- **Decision.** The kind says what is written, not what the port is: one form for a header, with `direction`, `net_type`, `var_keyword` and `data_type` as written, `interface` for an interface port, `inherited` (`.17`) and `named_dot`. The contract gives the rules of 23.2.2.3 that turn a header into net or variable, with the examples of 23.2.2.3 as rows. It goes into the same release as `.11`, so the tree of a port moves once.
- **Written 2026-12-18** (`rust/target/routed_in_5/g24/sv/header.py`; `j.ebnf` becomes `k.ebnf`). The return language has no object spread, so the header keeps its two fields, and the port type is the one form:
  - A port type is `{net_type, var_keyword, data_type}`, each as written, `[]` where nothing is written. That holds in every edition, in both forms of the grammar, and in the non-ANSI declarations, which share the port type rules. A user nettype is `net_type: {kind: "nettype", name}`, and `interconnect` is `net_type: {kind: "interconnect"}`.
  - An ANSI port is `{kind: "declared", header: {direction, port_type}, name, dims, default}`, `{kind: "interface", header: {kind: "named" | "interface", …}, …}`, `inherited` (`.17`) or `named_dot`.
  - `input_declaration` and `output_declaration` lose their `kind: "net"` or `"variable"`, which named the form that won the tie, as `inout_declaration` and `ref_declaration` have none.
  - **A wrong reading found on the way, release `1.0.255` and before:** with `nettype logic mynet;` declared, `input mynet x` (ANSI or not) is returned as a port whose data type is the type name `mynet`. Both readings of `net_port_type` take the one name, and the tie went to the data type; the comment above the rule called the nettype reading "tie-dominated". The nettype reading, gated on the declaration, is now first: `net_type: {kind: "nettype", name}`. A typedef `T` in `input T x` still reads as a data type. Ledger row with the others after mirror run 21.
  - Read through the interpreter: in `module m(input wire load, in, output reg out1, out2, …)`, `out1` is `declared`, with `net_type: []` and `var_keyword: []` and the data type `reg`, in all three editions. `output var v` has `var_keyword: {kind: "var"}`. `output int o[$]`, read by the variable form, has the same fields. `output reg b;` outside the list has the same port type.

- **Nexsim agreed on 2026-12-18** and asked for three things:
  - **The rows of 23.2.2.3 as a file:** `mh_nonansi` and `mh0` to `mh20` with, per port, the direction, net or variable, and the port type that the standard writes in its comment. This is a hand-written fixture of the release, `rust/test_data/sv_port_kinds/lrm_23_2_2_3.json`, with a test. The test reads each text, checks the fields of the tree, applies the contract's rules of 23.2.2.3 to them and must reach the standard's answer for every port. `mh4` is refused once `SV-PARSE-STRICT.10` is done. Nexsim runs its own derivation on the same file.
  - **The fixture in the inventory of tracked files** (found 2026-12-19, before the commit): `python3 scripts/tracked_inventory.py` read `unclassified=2`, this fixture and `rust/test_data/json_conformance/standard_rows.tsv` (in since `8c430387e`, JSON-RFC8259.1); no rule named either folder. Both are cases with the verdict a hand wrote, read by a test and written by no script, so both join the class `test-cases` (`input`). After: `unclassified=0`, and `--self-test` `pass=105 fail=0`.
  - **The signing and the packed dimensions of an implicit type**, and **the modport of an interface header** (`bus.master m`): both are in the tree already (`{kind: "implicit", body: {signing, dims}}`, `modport`). Their source ranges are `.10`, which is not in this release.

### `.19` — An empty port list of a function gives one port, and a port without a name is accepted outside a prototype (`todo`, opened 2026-12-18; ledger `SV-0157`; planned: release `1.0.257`)

- **Found 2026-12-18** while the release's examples were read. `module m; function void f(); endfunction endmodule` gives `ports: [{attributes: [], direction: [], var_keyword: [], data_type: {kind: "implicit", …}, port_spec: []}]`, one port, and a constructor `function new();` the same. `function void f(int); endfunction` and `task t(input); endtask` are accepted. Measured on `1.0.255` and `1.0.256` alike.
- **What the standard says.** IEEE 1800-2017 A.2.7 writes `( [ tf_port_list ] )`, so `()` has no port. Footnote 23 (`docs/systemverilog/2017/md/section-41-data-read-api.md:3527`): "In a tf_port_item, it shall be illegal to omit the explicit port_identifier except within a function_prototype or task_prototype".
- **Root cause.** Every part of `tf_port_item_sv_only` is optional (`data_type_or_implicit` may be empty, `tf_port_name_2?`), so an item matches empty text, and nothing asks for the name outside a prototype.
- **Repair, planned.** An item needs at least one written part; a declaration's item needs its name, a prototype's does not (`extern function void f(int);` stays legal). The corpus is read for unnamed ports in declarations first.

- **Candidate, read 2026-12-23** (ast_pipeline `9a9fe8f7e137`, the `-0253` tree's first build; `--interpret-parse` with `--interpret-parse-ast-json`, on candidate grammars under `rust/target/eng171/sv257/` (ignored); `g19.ebnf`). IEEE 1800-2023 footnote 28 (Annex A `:3493`) reads as 2017's
  footnote 23. `class_constructor_prototype ::= function new [ ( [ tf_port_list ] ) ] ;` (`:580`) is not a
  function_prototype, so its ports are named; `dpi_function_proto` and `method_prototype` are prototypes.
  - A declaration's item requires its name. A prototype's item, `tf_port_item_prototype_sv_only`, keeps the name optional
    behind a `!( rparen | comma )` guard; the function, task and DPI prototypes and the tolerated method prototype with a
    lifetime read it.
  - Turned to refusals: `function void f(int); endfunction`, `task t(input); endtask`, `extern function new(int);`,
    `covergroup cg(int); endgroup`. `f()` and `new()` give no port where they gave one empty port. `extern function void
    f(int);`, `extern task t(input int, output logic);`, a DPI import with unnamed ports, and every named list read as
    before. Verilog-2005 already refuses `function f(input);`.
  - Owed: the corpus read for unnamed ports in declarations.
- ⛔ **The candidate refuses a legal file, found 2026-12-24 by the release chain's pipeline lanes** (run 2, scratch
  `rust/target/rel257`). Against `1.0.256`'s dumps, `pipeline_lane_sv_2017` and `pipeline_lane_sv_2023` each move ONE
  verdict, pass to fail: iverilog `ivtest/ivltests/sv_type_identifier_task_function_argument_name.v` at byte 160
  (16:30), the `)` of `function int f_name(input T);` under `typedef int T;`. `1.0.256`'s release probe accepts it and
  the candidate's refuses it (`furthest_position=160`).
  - **Reduced** to six lines (`typedef int T; module test; function int f_name(input T); return 0; endfunction
    endmodule`) and read with `--interpret-parse` under `sv_2017`: HEAD's grammar gives `accepted=true
    furthest_position=97` and the candidate's `accepted=false furthest_position=57`, the same on the engines of
    `1.0.256` and `1.0.257`. The grammar moved it, not the engine. `input T value`, and `input T` with no typedef, are
    accepted by both.
  - **Root cause: this leaf's required name.** `data_type_or_implicit` is a choice, and the longest alternative wins at
    the choice itself: with `T` a visible typedef it takes the data type `T`. The name the item now requires then fails
    at `)`, and the engine does not re-open the choice. Through `1.0.256` the name was optional: the file was accepted
    with `T` read as a type and the port without a name, which is footnote 23's illegal reading.
  - **Why nothing before the lanes saw it.** The raw lane does not preprocess. It fails this file before and after (the
    file defines a macro), so the raw AST sweep and the family sweep could not see the move. The pin
    `fixed_tf_port_name_shadows_unit_typedef.sv` holds only the non-ANSI form (`input T;`, the file's line 33). The
    ANSI item of line 16 had no pin, because it was accepted with the wrong tree.
  - **Repair.** The declaration's item reads its type through `data_type_or_implicit_declared` (SV-CORPUS-GRAD.3.60):
    `data_type &( declaration_identifier | hash ) | implicit_data_type`, the same node shapes. A typedef name that no
    declarator follows is then the port's name under an implicit type. The prototype's item keeps
    `data_type_or_implicit` and its optional name. Read on the interpreter (`rust/target/rel257/bin/debug/ast_pipeline`,
    `--interpret-parse` with `--interpret-parse-ast-json`, candidate `g_final8.ebnf` under `rust/target/eng171/sv257/`):
    - the whole file, its macro expanded by hand: `accepted=true furthest_position=2448` of 2,449 bytes under
      `sv_2017` and `sv_2023`. The candidate stops at 160, and HEAD reads to 2448.
    - its 14 ANSI port items: the four that shadow the typedef (`f_name`'s, `f_type_list`'s second, `t_name`'s,
      `t_type_list`'s second) give `data_type: {kind: "implicit", …}` and `port_spec: {name: {body: "T"}, …}`, where
      HEAD gave the type `T` and `port_spec: []`. The other ten are byte-identical.
    - this leaf's refusals stay refusals at the same byte (`function void f(int); endfunction` 29, `task t(input);
      endtask` 22, `extern function new(int);` 32, `covergroup cg(int); endgroup` 27). `extern function void f(int);`,
      `extern task t(input int, output logic);`, a DPI import with unnamed ports, `function void f();`, `input T [3:0] x`,
      the prototype `extern function void f(input T);` and the wildcard-escape control `import q::*; … f(input a,
      output b)` give byte-identical trees.
    - newly accepted, as the standard reads: `f(input T = 5)`, `f(T)` and `f(input T [3:0])` under `typedef int T`,
      each with `T` the port's name.
  - **Its reach.** On a text the candidate accepts, the repair cannot move the tree: a type that a name follows reads as
    before, and the lookahead covers the lone-name escape guard of `data_type_or_implicit`. Only an item the candidate
    refuses can change, and it can only become accepted.
  - **New pin** `fixed_ansi_tf_port_item_name_shadows_unit_typedef.sv` (`ACCEPT`, `sv_2017,sv_2023`): `f(input T)`,
    `g(input T value, T)` and `t(input T, output int r)`. The candidate refuses it at byte 636 under both profiles,
    and the repair accepts it.
  - **Cost.** Run 2 of the chain is void. A grammar edit moves `generated/systemverilog_parser.rs`, so the chain runs
    again whole on the repaired grammar.
- ⛔ **The syntax closure gate's lookahead pin moved, found 2026-12-23 22:16 by the release chain** (step
  `fam_sv_syntax_closure_gate`, rc 2, 581 s): `unreachable_branches_inside_lookahead=47 !=
  expected_inside_lookahead_branches=45`, with the contract stale: `indirect_lr_elimination.rs` moved since its stamp.
  - **Root cause: this leaf's guard, on purpose.** `tf_port_item_prototype_sv_only` opens with `!( rparen | comma )`,
    two alternatives inside a lookahead. A text diff of every `&( … | … )` and `!( … | … )` group between HEAD's
    grammar and the release's finds this group and no other. The gate's 21 lookahead-only rules are unchanged.
  - **Repair.** `rust/test_data/grammar_quality/systemverilog_syntax_closure_contract.json`:
    `expected_inside_lookahead_branches` 45 -> 47, and its note names the rule and the clause, as the gate asks. The
    identity block is the gate's to re-stamp on a green run.
- **The certificate's universe, re-pinned 2026-12-23** (`fam_sv_cert_recognized_union_gate`, rc 2 at 23:45, 3,126 s):
  every seed's total and witness +6, unknown 15 and union 0 unchanged. `--dump-rule-profiles` on HEAD's grammar and the
  release's reads the `sv_2017` universe 1654 and 1660. Joining: this leaf's `tf_port_item_prototype_sv_only`,
  `tf_port_list_prototype_sv_only` and `parenthesized_tf_port_list_prototype`, plus nine scope rules of `.24` and `.25`.
  Leaving: `.21`'s `hierarchical_index_expression` (with its two left-recursion helpers) and `hierarchical_index_operand`,
  and `.25`'s `mixed_parameter_port_list` and `mixed_string_parameter_port_list`. The 15 unknown rules hash the same as two
  runs of `1.0.256`'s grammar. `systemverilog_recognized_cert_union_contract.json`: 1654 / 1615 / 1630 -> 1660 / 1621 /
  1636, with a note naming every rule.

### `.20` — A bare name as an index is read as a method call (`todo`, opened 2026-12-18; ledger `SV-0158`; planned: release `1.0.257`)

- **Found 2026-12-18.** `a[i] = 0` gives the index `{kind: "method", body: {initial: {kind: "tf", … tf_identifier_bare i}, chain: []}}`. Over 120 corpus files (seed 7), 65 read, 262 index items: 14 are `method`, all bare names, in 4 files.
- **Root cause.** `bit_select_expression := method_call | $ | expression`: a bare name is a whole `method_call` and a whole `expression`, the two tie, and the tie goes to the first. IEEE 1800-2017 A.8.4 `bit_select ::= { [ expression ] }` (`section-41-data-read-api.md:3157`).
- **Repair, planned.** The index is an `expression`; a call with arguments or a method chain stays a call inside it. With `.21`.

- **Candidate, read 2026-12-23** (ast_pipeline `9a9fe8f7e137`, the `-0253` tree's first build; `--interpret-parse` with `--interpret-parse-ast-json`, on candidate grammars under `rust/target/eng171/sv257/` (ignored); `g20.ebnf`): the `method_call` alternative removed. It came from `cb1c1ab15`
  (2026-03-18), for an unparenthesized method call in an index; `expression` reads those as primaries. Of 12 indices
  (`a[i]`, `b[f(x)]`, `c[q.size()]`, `e[obj.get_n()]`, `g[m.n.size()]`, `p[cfg.get_index]`, `r[this.idx]`, `k[q[$]]`,
  `t[$]`, …), each that read `method` reads `expression` holding the name, the call or the chain; `$` stays `dollar`; the
  verdict and the furthest position are unchanged.
### `.21` — A name in the index of an element whose member follows reads as a constant primary (`todo`, opened 2026-12-18; ledger `SV-0159`; planned: release `1.0.257`)

- **Found 2026-12-18** reading the tree `.11`'s two chains give. In `a[i+1].b` the name `i` is `{kind: "ps_parameter", name: {kind: "generate_scoped", …}}`; in `e[k+1]` the name `k` is `{kind: "hierarchical", …}`. One name, two readings by what follows the bracket.
- **Root cause.** `hierarchical_index_operand` reads a name as a `constant_primary`, kept so for the byte identity of `SV-CORPUS-GRAD.3.31`; every other index is an `expression`.
- **Repair, planned.** The index before a member is an `expression`, as A.8.4 writes it, with `.20`: one release for how a name in an index is read.

- **Candidate, read 2026-12-23** (ast_pipeline `9a9fe8f7e137`, the `-0253` tree's first build; `--interpret-parse` with `--interpret-parse-ast-json`, on candidate grammars under `rust/target/eng171/sv257/` (ignored); `g21.ebnf`): `hierarchical_bit_select` reads `bit_select_expression`, the rule
  of every other index, and `hierarchical_index_expression` and `hierarchical_index_operand` go. `a[i+1].b`'s `i` and
  `s[-j].v`'s `j` read `hierarchical`, as `e[k+1]`'s `k` does. `clist[b[0]++].m`, `q[$-1].delete()`, `t[(p = 2)].w` and
  `clist[f()].m` are accepted as before.
### `.22` — A call of a user's method reads as a built-in array method (`todo`, opened 2026-12-18; ledger `SV-0160`; planned: release `1.0.257`)

- **Found 2026-12-18** reading a tree of the certificate's member-path probes. `class c; function int get(int i); … endclass … x = obj.get(1);` gives `{kind: "built_in", body: {kind: "array_manipulation", body: {method: {kind: "method_identifier", body: {body: "get"}}, …}}}`, the node `q.sum() with (item * 2)` gives. Measured on `1.0.255` and `1.0.256` alike (`rust/target/eng171/mp/f5.sv`).
- **Root cause.** `method_call_body := built_in_method_call | method_identifier attribute_instance* lparen list_of_arguments rparen | method_identifier attribute_instance*`, and IEEE 1800-2017 A.8.2 (`docs/systemverilog/2017/md/section-41-data-read-api.md:2969`; cited as `:2938` until 2026-12-23, a line of `list_of_arguments`) writes `array_method_name ::= method_identifier | unique | and | or | xor`. A call with arguments matches the first two to the same end, and the tie goes to the first. The kind names the tie, not the text.
- **Repair, planned.** A built-in node where the text says what only the built-in form has: `with ( … )`, the names `unique`, `and`, `or`, `xor`, `randomize`. Everything else is a call: `call_with_args` or `method_bare`. Which names a consumer treats as array methods (`sum`, `find`, …) is the declaration's to say, as the standard leaves it. The corpus is read for the calls that move first.

- **Candidate, read 2026-12-23** (ast_pipeline `9a9fe8f7e137`, the `-0253` tree's first build; `--interpret-parse` with `--interpret-parse-ast-json`, on candidate grammars under `rust/target/eng171/sv257/` (ignored); `g22.ebnf`): `array_manipulation_call` has two arms, one of the names `unique`,
  `and`, `or`, `xor` (the `with` clause optional), or a method name with a `with ( … )` clause. `obj.get(1)`, `q.sum()`
  and `q.size()` read `call_with_args`. The forms with `with` and the keyword names give byte-identical nodes.
  `obj.randomize()`, which read as an array method named `randomize`, reads as the `randomize` built-in.
- ⛔ **Regression found 2026-12-23 by the pins pre-screen** of the stacked candidate (`g_final3`, 2,079 arms, 12:50).
  Six pins that must be accepted were refused, 13 arms: `fixed_hier_index_task_enable.sv` (also `verilog_2005`),
  `control_method_call_on_concatenation.sv`, `fixed_local_scope_subroutine_call.sv`,
  `fixed_queue_element_method_dollar_index.sv`, `control_queue_element_method_constant_index.sv` and
  `control_local_scope_type_pattern.sv`. A bisect over the stacked candidates (the interpreter, `sv_2017`) puts every one
  at `g22`. Each stops right after a method name written without parentheses in a call position: `top.u1[0].t;`,
  `{foo_s, foo_s}.f1`, `(get_c).c1_f`, `q[$-1].delete;`, `q[0].delete;`, `local::T'{1, 2}.a`.
  - **Root cause.** `callable_method_call_body` had two arms, the built-in and `call_with_args`, and no bare arm.
    Through `g21` the built-in arm took any method name, with optional arguments, so it read the bare form.
    `method_call_body` has the third arm, `method_bare`.
  - **Repair** (`g_final4`): `| method_identifier attribute_instance* -> {kind: "method_bare", name: $1, attributes: $2}`
    in `callable_method_call_body`, the form A.8.2 writes (`method_call_body ::= method_identifier { attribute_instance }
    [ ( list_of_arguments ) ] | built_in_method_call`). The arms' union is `g21`'s language again. The six pins read
    HEAD's verdict and furthest position.
- ⛔ **The rule of the four names lost the standard's name, found 2026-12-23 by the release prep.** `g22` named it
  `array_method_keyword`, so A.8.2's production `array_method_name` matched no rule of the grammar: the keyword census
  (`stimuli/sv/lrm_keyword_enumeration_census.py`, the `SV-CEREMONY-INSTRUMENTS` doctrine) read its four keywords
  `present` under `1.0.256` and `unmatched_production` on `g_final5`.
  - **Repair** (`g_final6`): the rule is `array_method_name` again; A.8.2's `method_identifier` alternative is the second
    arm of `array_manipulation_call`, which a `with` clause selects. The census on `g_final6` is `1.0.256`'s byte for
    byte (`census.tsv`; `census.md` differs only in the grammar's digest), and its self-test passes, 17 of 17.
  - **No tree moves**: the 14 pin rows that call an array method (`sv_2017`, `sv_2023`) give the same verdict, position
    and tree on `g_final5` and `g_final6` (`ast_pipeline_189c`, `--interpret-parse-ast-json`, byte-identical).
- ⛔ **Verilog 2005 lost its full certificate, found 2026-12-23 by the release chain's re-pin work** (before the
  step `fam_verilog_2005_conformance_gate`; its pin read on the release grammar first). The certificate under
  `verilog_2005` read total 1297, proof 417, witness 864, unknown 16, where HEAD reads 1301 / 417 / 870 / 14, and its union
  went from UNKNOWN 0 (`fully_certified=true`) to UNKNOWN 2: `context_member_method_call` and
  `identifier_rooted_method_chain`.
  - **Diagnosis** (`PGEN_CERT_COVERAGE_DEBUG_PROBES=1 PGEN_REACH_PATH_DUMP=1`, seed 0). Not the engine: HEAD's grammar on
    a build of the `.189` engine with HEAD's parser reads 1301 / 417 / 870 / 14 exactly. Not the parser: the release
    grammar reads HEAD's witness, `reg \foo; specify if(\foo .\foo_0 .\foo_0 .\foo_0 ) …`, through
    `context_member_method`, ending `method_bare` (`--interpret-parse`). The generator: on the release grammar, the
    plannable probes of the whole method-call family (14 rules) write `\foo (<real>)`, with no member chain.
  - **Root cause: this leaf.** HEAD's `array_method_name` began with `method_identifier`, so under `verilog_2005` the
    built-in (the first alternative of `callable_method_call_body`) was the cheap way to end a member chain with a bare
    name. That was this leaf's misreading. The repair took the bare name out, and no probe wrote a member chain.
    Three variants, each restoring one changed rule set to HEAD's text, measured it: the index (`.21`) unknown 20,
    `callable_method_call_body` without `method_bare` unknown 16, and `array_manipulation_call` plus
    `array_method_name` unknown 14.
  - **Repair** (`g_final7`): `built_in_method_call` carries `@profiles: ["sv_2017", "sv_2023", "sv_2023_tolerant"]`.
    A built-in method exists in SystemVerilog only. IEEE 1364-2005 A.8.2 has `function_call ::=
    hierarchical_function_identifier { attribute_instance } ( expression { , expression } )` and no method call
    (`docs/verilog/2005/txt/section-Annex_A-normative-formal-syntax-definition.txt:852`). `randomize` occurs nowhere in
    that standard, and Annex B reserves `and`, `or` and `xor`.
  - **Measured 2026-12-24.**
    - The `verilog_2005` certificate reads 1296 / 420 / 862 / 14 at seeds 0, 7 and 42. The 14 are HEAD's set (the
      list hashes `fae403c2` at HEAD and on the repair), and the union is UNKNOWN 0 with `fully_certified=true`.
    - Leaving the universe: `built_in_method_call`. Newly proved unreachable: `array_manipulation_call`,
      `array_method_name` and `kw_unique_58037c00`. The SystemVerilog universes are unchanged.
    - Trees under `sv_2017`, `sv_2023` and `sv_2023_tolerant`, on a file holding `obj.get(1)`, `q.sum() with (…)`,
      `obj.randomize()`, `q.unique`, `q.and`, `q.size()` and `a.b.c.d`: byte-identical to the release candidate's.
    - Under `verilog_2005`, one reading moves: `o.randomize()` is `call_with_args`, a call of a user's function, as 1364
      reads it. `a.b.f(1)`, `a.b.c.d`, `q.unique` and `t.u.go;` are unchanged.
    - The two `verilog_2005` refusal pins (`accepts_invalid_v2005_array_method_with.sv`,
      `invalid_v2005_scope_randomize.sv`) and the conformance corpus's `reject/v2005_array_method_with.sv` keep their
      verdict and byte. The dual-run differential holds no divergence.
  - The conformance contract is re-pinned by name: 1301 / 417 / 870 -> 1296 / 420 / 862, unknown 14.

### `.23` — The variables of a `randomize` with a `with` clause, and the `default` of a base-class constructor, are lost (`todo`, opened 2026-12-18; ledger `SV-0162`; planned: release `1.0.257`)

- **Found 2026-12-18** reading the trees Nexsim asked about (its `PGEN_NEXSIM_FRONTEND_DELIVERABLES.md`, "Classes, Scopes And
  Processes"). On the debug probe of this tree (generated parser `b8a2e24d432a172b`): `obj.randomize(v, w) with (v) { v < w; }`
  and `std::randomize(y) with { y > 0; }` give `args: {items: {items: "<invalid_sequence_access>"}}`; under `sv_2023`,
  `class c11 extends b11(default);` gives `extends: {args: {items: {items: "<invalid_sequence_access>"}}, base: {head: b11}}`.
  Release `1.0.255` gives 3 and 7 such strings in the two test files, this tree 1 and 1.
- **Root cause, read with the inline-alternation census** (`TOOLBOX.md` §1.5d): `INLINE-ALT-CENSUS: … exposed(…)=2`, the two
  sites `parenthesized_variable_identifier_list_kw_null_2be88ca4` (`( variable_identifier_list | kw_null )?`) and
  `parenthesized_kw_default_7505d64a_list_of_arguments` (`( kw_default | list_of_arguments )?`), each `-> {items: $2}`,
  `shadowed=[0]`: branch 0 wears the rule's own template and names a `$2` it does not have (`ENGINE-UNIVERSAL-SERVICES.96`).
- **What the standard says.** IEEE 1800-2017 A.8.2 `randomize_call ::= randomize { attribute_instance } [ ( [
  variable_identifier_list | null ] ) ] [ with [ ( [ identifier_list ] ) ] constraint_block ]`
  (`docs/systemverilog/2017/md/section-41-data-read-api.md:2961`); §18.11 makes the list the variables that are random in
  that call. IEEE 1800-2023 A.1.2 `[ extends class_type [ ( [ list_of_arguments | default ] ) ] ]`
  (`docs/systemverilog/2023/md/section-Annex_A-normative-formal-syntax.md:179`).
- **Repair, planned.** The toolbox's one: each group lifted into a named rule without a template, so `args` is the list of
  names, `null`, or `default` as written. With `.22`, so that `obj.randomize(v)` without `with` gives the same node as with it.
- **Re-planned 2026-12-23.** The defect is the engine's, `ENGINE-UNIVERSAL-SERVICES.189` (the census of all ten
  grammars is there). Its repair gives the group's alternatives their default, `-> $1`, in every family at once, so the
  grammar needs no lift. This leaf waits for it and checks the four forms on the release. The same census found
  `class_property`'s initializer wrong in the same way (`SV-0164`).
- **Done when** the census reads `exposed=0`, the four forms above give their names, and a release note says so.

### `.24` — A class named before `::` is called a package (`todo`, opened 2026-12-18; ledger `SV-0163`; planned: release `1.0.257`)

- **Found 2026-12-18**, same reading. `class p10; static int cnt; endclass` and `package pk; int pkv = 5; endpackage`, then
  `y = p10::cnt + pk::pkv;`: both give `scope: {kind: "package_scope", body: {kind: "package", name: …}}`, in `1.0.255` and in
  this tree. The out-of-block definition `function int p9::get(int i);` gives `scope: {body: {head: p9}}`, without the word.
- **What the standard says.** `class_scope ::= class_type ::` and `package_scope ::= package_identifier ::` (IEEE 1800-2017
  A.8.4 and A.9.3, `docs/systemverilog/2017/md/section-41-data-read-api.md:880` and `:3390`). They are written alike; which
  one a name is depends on its declaration, and that is the consumer's to resolve.
- **Repair, planned.** A scope written `name ::` says only that, `{kind: "scope", name}`, unless the parser's own record of
  declared class names tells them apart; which of the two is chosen is read on the corpus first.

- **Candidate, read 2026-12-23** (ast_pipeline `9a9fe8f7e137`, the `-0253` tree's first build; `--interpret-parse` with `--interpret-parse-ast-json`, on candidate grammars under `rust/target/eng171/sv257/` (ignored); `g24.ebnf`): `class_scope` first in `primary_hier_scope_prefix`. Both arms
  match a declared class's `p10::` to the same end, and the tie went to the package arm. `p10::cnt` reads `class_scope`;
  `pk::pkv` (a declared package) and `c2#(bit)::k` read as before. A name the file does not declare reads `package_scope`
  as before; whether it should read a neutral scope is read on the corpus first, and so are the other rules that build a
  package scope.
- **Corpus read 2026-12-23** (a text count over the 8,115 files of `stimuli/sv/subs` and UVM, a scratch script under
  `rust/target/eng171/sv257/`): `NAME::` where the file declares `NAME` as a class, 8,480 uses in 301 files; as a package,
  8,438 in 169 (`uvm_pkg` 7,904); not declared in the file, parameterized (a class by its syntax), 1,215 in 296; not
  declared, plain, 31,477 in 1,893 (names ending in `pkg` 28,025, `type_id` 1,018, `process` 248, other `uvm_*` 502,
  other 1,932). Most names before `::` are declared in another file.
- **Decided with Nexsim 2026-12-23** (its message: "take the reading the leaf planned"; it reads none of these shapes
  yet): a name the file declares as a package reads `{kind: "package", name}` (and `$unit` as before); a name declared as
  a class reads `class_scope` wherever a scope is read, each site listing its class arm first; any other name reads
  `{kind: "scope", name}`, for the consumer to resolve at elaboration.
- **Candidate `g24n`** (the interpreter, `ast_pipeline` `9a9fe8f7e137`): the rules `declared_package_scope` (the
  `package_name` fact) and `undeclared_scope`, with typedef-guarded wrappers where HEAD read `non_typedef_package_scope`;
  the class arm first at `enum_id_scope_prefix`, `variable_lvalue_scope`, `nonrange_lvalue_scope`,
  `ps_type_identifier_scope` (both editions), `nettype_scope_prefix` and `split_callable_receiver_scope`. Eight sites
  of a test file moved as intended (seven undeclared names to `scope`, the lvalue `p10::cnt` to `class_scope`); of the 17
  test files read under both editions, 32 of 34 trees are byte-identical and the other two move only `undeclared::v` to
  `scope`; a declared package's node is byte-identical wherever it was read.
- ⛔ **Regression found 2026-12-23 by the pins pre-screen** (`g_final3`, 2,079 arms, 12:50). Two pins that must be
  refused were accepted, 4 arms: `invalid_typedef_name_as_package_scope.sv` (`typedef int T; … T::VALUE`) and
  `invalid_block_typedef_scope_chain.sv` (`T::P x;`). A bisect over the stacked candidates puts both at `g24n`.
  - **Root cause.** `non_typedef_undeclared_scope` carried the typedef guard inline after `:=`, with `phase: branch`, on
    a rule with one alternative. The engine drops such a guard without a word (`ENGINE-UNIVERSAL-SERVICES.202`,
    reproduced on a grammar of ten lines). HEAD's `non_typedef_package_scope` had the guard on the first of two
    alternatives, where it is applied.
  - **Repair** (`g_final4`): the guard stands on the line above the rule with `phase: post`, the form the engine
    applies. Both pins are refused at HEAD's positions, 45 and 674.
- ⛔ **`std` found 2026-12-23** by grouping the pins' tree moves on `g_final4` (`classify_pins.py`, 238 arms, 34
  groups): `std::randomize(a, b)` (`control_scope_randomize_no_constraint.sv`, both editions) read `std` as
  `{kind: "scope"}`, where HEAD read `{kind: "package"}`. The file does not declare `std`; the standard does. IEEE
  1800-2017 26.7: "The package name std followed by the package scope resolution operator :: can be used to
  unambiguously access names in the built-in package" (`docs/systemverilog/2017/md/section-26-packages.md:697`).
  - **Repair** (`g_final5`): a third arm in `declared_package_scope`, `&kw_std_55ec981f package_identifier
    scope_resolution -> {kind: "package", name: $2}`. The arm needs the word `std`, so only a text holding it can
    move. Of the 2,079 pin rows, the 15 whose file holds the word (8 files) were read again on `g_final5`: no verdict
    moved; the two `std::randomize` arms moved, each to HEAD's tree exactly; the 13 others are byte-identical to
    `g_final4`'s.
  - The other 10 arms that move to `scope` (`pkg::`, `q::`, `p::`, `P::`) name nothing their file declares, as the
    decision reads them.
- ⛔ **The scope-prefix sweep read a drift, found 2026-12-23 21:30 by the release chain** (step
  `fam_sv_preprocessor_zero_plausible_gap_proof_gate`, its stage `sv_preprocessor_syntax_closure_gate`, rc 2):
  `DRIFT split_callable_receiver_scope:5227 … missing=[] extra=['package_scope']`. This leaf's repair spells the
  canonical rule's package arm `non_typedef_scope_node`, which tags `package_scope` or `scope` by what the file
  declares. The callable receiver keeps `non_typedef_package_scope`. The sweep
  (`docs/tasks/artifacts/sv_corpus_grad/scope_prefix_rendering_drift/sweep_scope_prefix_renderings.py`,
  `SV-CORPUS-GRAD.40`) knew one spelling per member, so the canonical set lost `package_scope` and the receiver's
  read as extra.
  - **Root cause: the instrument, not the grammar.** The two rules are the same language: the ordered choice of
    `non_typedef_declared_package_scope | non_typedef_undeclared_scope` under the same `@branch_policy` and
    `@profiles`. Only their templates differ, so no accept set diverges.
  - **Repair.** `SPELLING_ALIASES = {"non_typedef_scope_node": "package_scope"}` as a second spelling, and a
    control 0 that refuses the run when an alias rule's alternatives (templates stripped) or its directive lines
    differ from the spelling it stands for. A grammar without the alias rule (`1.0.256`'s) uses none.
  - **Measured 2026-12-23:** the release grammar reads `primary_hier_scope_prefix = {class_scope, local,
    package_scope}`, `sites=4 drift=0 pinned=2 members=2 attribution_broken=0 attribution_rederived=yes`, rc 0.
    HEAD's grammar reads the same, rc 0. The red control still reads `drift_reported=yes`. Two mutants of the release
    grammar are refused with `CONTROL FAILED`, rc 2: one where `non_typedef_scope_node` gains a `class_scope`
    alternative, one where it loses `@branch_policy: ordered`.
### `.25` — A list is given as a head and a tail, or in two shapes by what comes first (`todo`, opened 2026-12-18; planned: release `1.0.257`)

- **Found 2026-12-18**, same reading. The order is kept in each case, but a consumer has to put the list back together:
  - `for (int j = 0, k = 1; …)` gives `{data_type, name: j, value, tail: [{name: k, value}]}` (`for_variable_declaration`,
    `-> {…, name: $3, value: $5, tail: $6}`);
  - `randsequence` gives `productions: {first, rest}`, and a production's items `{first, rest}`
    (`randsequence_statement_sv_2017` / `_sv_2023`, `-> {start: $3, productions: {first: $5, rest: $6}}`);
  - `class o1 #(type T = int, int N = 2)` gives `{kind: "mixed", body: {types, first_decl, decl_tail}}`, while
    `#(int N = 2, type T = int)` gives `{kind: "declarations", items: […]}` (`mixed_parameter_port_list`, and
    `mixed_string_parameter_port_list` with `first_type`, `type_tail`, `string_list`, `decl_tail`).
- **Repair, planned.** Each is one ordered list: the variables of a `for` declaration, the productions and their items, the
  parameters of a port list, whatever kind comes first. A positional parameter value (`p9 #(int, 3)`) binds by that order.
- **Widened 2026-12-23, with Nexsim's agreement** (its message of 05:42). The grammar has 20 `{first, rest}` templates;
  4 are this leaf's randsequence ones, and 12 more are lists of the same kind, which become ordered lists in `1.0.257`
  too: case items (plain, `matches`, `inside`), case-generate, randcase and `rs_case` items, struct/union members
  (`data_type`, `block_data_type`), UDP table entries (combinational, sequential) and non-ANSI UDP port declarations
  (the `sv_2017` and `sv_2023` twins). Four stay: the delay triple (`#(rise, fall, turn-off)`, named positions) and the
  module-path condition chain (an operand and operator steps). The release note lists every moved field.
- **Candidate, read 2026-12-23** (ast_pipeline `9a9fe8f7e137`, the `-0253` tree's first build; `--interpret-parse` with `--interpret-parse-ast-json`, on candidate grammars under `rust/target/eng171/sv257/` (ignored); `g25d.ebnf`), under `sv_2017` and `sv_2023`:
  - `for (int j = 0, k = 1, l = 2; …)` gives `{var_keyword, data_type, variables: [{name, value}, …]}` with j, k, l in
    order: IEEE 1800-2017 A.6.8 gives the variables one data type (`section-41-data-read-api.md:2342`; 2023 Annex A
    `:2327`).
  - A randsequence's productions, a production's items and a `rand join`'s items are lists; so is each of the 12.
  - A parameter port list is one `declarations` list of `parameter_port_declaration` nodes, whatever comes first:
    `mixed`, `mixed_string` and `type_only` go, since that rule's own `type` arm reads them (`#(type T = int, U = bit,
    int N = 2)` gives a `type` item holding T and U, then the `int` item). A list that begins with bare assignments
    gives `{kind: "implicit_parameter", items}` first: "The parameter keyword can be omitted in a parameter port list"
    (IEEE 1800-2017 6.20.1, `section-65536-216-bits.md:1003`).
- **Told Nexsim 2026-12-18** (its review of "Classes, Scopes And Processes", answered by message with `.23` to `.25` and the
  forms the tree already gives). Offered with `1.0.257`: a page of the SystemVerilog book, "Where names are declared", one row
  per declaring construct with its kind and the fields that hold its declarations, in place of a generic scope marker; and
  the `this`/`super` handle kept as a field beside the name's segments. **Nexsim agreed the same day** (its commit `7d10edf8`,
  section "Classes, Scopes And Processes"): the page serves, versioned with the release (`1.0.257`) so that a renamed field is a
  change of the page it can diff; the handle stays a field. It folds `.23` to `.25` and `SV-0157` to `SV-0163` into its table.
- ⛔ **A pin's arm claim named the removed kind, found 2026-12-23 19:23 by the release chain's `pins_first` step**
  (`stimuli/sv/run_adjudication_repros.py` on the release probe `b8f7d58139a6`, parser `d639085a5a8b`): `checked=2079
  … failures=2`. The two failures are one row, `control_mixed_string_parameter_port_list.sv` under `sv_2017` and
  `sv_2023`. The verdict held (ACCEPT), but the claim `mixed_string>non_integer` names the kind this leaf removes.
  - **Root cause.** A manifest arm claim is a chain of `kind` values read off the tree. `.25` writes the list as
    `{kind: "declarations", items}`, so `mixed_string` is gone. The pins pre-screen (`prescreen_pins.py`, 2,079 jobs,
    `verdict_moved=0 ast_moved=238`) compares verdicts and tree digests and never evaluates the arm column, so it
    did not see the claim fail (`.32`).
  - **Repair.** The claim reads `declarations>type>non_integer`, the same route on the new tree: the second type
    assignment's default (`U = real`) sits in the list's `type` item. On the release probe's tree the new claim holds,
    and two controls fail: the old claim, and `declarations>data_type_assignments>non_integer`, the wrong item.
  - **Census.** Of the manifest's arm claims, this was the only one naming a kind the grammar no longer writes. The
    grammar's `kind:` values went from HEAD to the candidate as `list_then_decls`, `mixed_string` and `type_only`
    (removed) and `implicit_parameter` and `scope` (added). The whole check then passed: `checked=2079 armed=260 …
    failures=0` (19:24), and again inside the chain (19:25:58, 65 s).

### `.26` — One construct, three rules and two keys: the list of a bit select is `body` or `bits` by where it stands (`todo`, opened 2026-12-23; planned: release `1.0.258`)

- **Found 2026-12-23**, checking `.21`'s candidate against the AST-shape contract's sample `hierarchical_index_is_a_tree`
  (interpreter, `--interpret-entry-rule`, on the candidate grammar of `1.0.257`). The index of `a[i+1*2].b` and of `e[i+1*2]`
  is now the same node, `{kind: "expression", body: <the tree>}`. The list that holds it is not:
  - a select of a primary: `select.tail.bits.body[0]`. `bit_select := ( lbrack bit_select_expression rbrack )* -> {body:
    $1::2}`, and `select_tail` names that node `bits`;
  - the select of an element whose member follows: `select.bits[0]`. `hierarchical_bit_select` gives `{bits: $1::2}`;
  - `constant_bit_select` gives `{bits: $1::2}` too.
- **The standard writes one form.** IEEE 1800-2017 A.8.4: `bit_select ::= { [ expression ] }` and `constant_bit_select ::= {
  [ constant_expression ] }`; A.9.3 writes `constant_bit_select` in `hierarchical_identifier`.
- **Not in `1.0.257`.** The key of every select in the corpus would move.
- **Decided with Nexsim, 2026-12-23:** every bit select is `{bits: [...]}`, and `select_tail` takes that list directly, so
  `e[i+1]` reads `select.tail.bits[0]` with no `body` level. Nexsim's answer: no code of its reads either path today (no
  parser is connected yet, `D-PARSER-INTEGRATION`), and it prefers one shape everywhere.

### `.27` — The ports of a subroutine are a list, or an object holding the list, by the construct (`todo`, opened 2026-12-23; planned: release `1.0.258`)

- **Found 2026-12-23**, writing the page "Where names are declared" (interpreter, `sv_2017`, the candidate grammar of
  `1.0.257`; two files declaring each construct, `t.sv` and `t2.sv` under `rust/target/eng171/sv257/names/`):
  - a list, with or without parentheses: a function or task declaration (in a package or a class), and the header of a
    module, interface or program;
  - `{items: [...]}` whenever there are parentheses: a `let` declaration, a class constructor, an `extern` prototype, a
    sequence, a property and a covergroup. Without parentheses the optional gives `[]`, so `sequence s;` has `ports: []`
    and `sequence s(a);` has `ports: {items: [a]}`: two shapes in one construct.
  - So `function void f(int x);` gives `ports: [x]`, and its `extern` prototype `{items: [x]}`.
- **Cause, read in the grammar.** The helpers `parenthesized_tf_port_list`, `parenthesized_let_port_list`,
  `parenthesized_property_port_list`, `parenthesized_sequence_port_list`, `parenthesized_checker_port_list` and their
  profile variants give `-> {items: $2}`. A rule that writes `lparen ( tf_port_list )? rparen` in its own body gives the
  list itself. The helpers came with `1.0.256` (`96cbf3b4e`); `1.0.257` adds two more, for prototypes.
- **Repair, decided** by the principle Nexsim gave for `.26`, one shape everywhere: each helper gives `-> $2`, so every
  `ports` is a list, `[]` when the parentheses are empty or absent. To read before the edit: whether a construct needs to
  tell `s()` from `s` (IEEE 1800-2017 A.2.10, `docs/systemverilog/2017/md/section-41-data-read-api.md:1369`: `sequence_declaration
  ::= sequence sequence_identifier [ ( [ sequence_port_list ] ) ] ;`); if one does, it gets a field of its own beside the list.

### `.28` — A block's declarations are `items`, `decls` or `declarations`, and a named generate block is `anonymous` (`todo`, opened 2026-12-23; planned: release `1.0.258`)

- **Found 2026-12-23** with `.27` (`t.sv`, `t3.sv`, interpreter, `sv_2017`, the candidate of `1.0.257`). The
  declarations at the head of a block, IEEE `{ block_item_declaration }`, come under three keys:
  - `items`: a function or task, in a package or a class (`function_declaration.body.body.items`);
  - `decls`: a class constructor (`constructor.body.decls`);
  - `declarations`: a `begin`/`fork` block (`seq_block.body.declarations`, `par_block.body.declarations`), and a
    sequence's local variables (`sequence.body.declarations`).
- **A generate block's name** is in one of two fields, and the kind says `anonymous` for a named block:
  - `begin : g … end` gives `{kind: "anonymous", label: "g", items, end_label}`;
  - `g : begin … end` gives `{kind: "labeled", name: "g", label, items, end_label}`.
  - IEEE 1800-2017 A.4.2 writes one production for both, `[ generate_block_identifier : ] begin [ :
    generate_block_identifier ]` (`docs/systemverilog/2017/md/section-41-data-read-api.md:1903`), and 27.4 calls such a
    block named: "Generate blocks in loop generate constructs can be named or unnamed"
    (`section-27-generate-constructs.md:222`).
- **Repair, decided** by Nexsim's principle of `.26` (one shape everywhere): one key for a block's declarations, and one
  name field for a generate block, empty when it has none, with a kind that does not say `anonymous` of a named block.
  The key's spelling is chosen with the edit; the page "Where names are declared" changes with it.

### `.29` — `std::randomize(a, b)` in an expression reads as a call of a function named `randomize` in a package `std` (`todo`, opened 2026-12-23; planned: release `1.0.258`)

- **Found 2026-12-23** reading the `std` arms of `.24` (`control_scope_randomize_no_constraint.sv`, `if
  (std::randomize(a, b))`, interpreter, `sv_2017` and `sv_2023`, HEAD and the candidates alike). The tree is
  `{name: {kind: "package_scope", name: "randomize", scope: {kind: "package", name: "std"}}, args, attributes}`: a call
  of a subroutine, with nothing that says a randomize call.
- **What the standard writes.** A.8.2: `subroutine_call ::= tf_call | system_tf_call | method_call | [ std :: ]
  randomize_call`; 18.12 calls `std::randomize()` the scope randomize function. The grammar has that arm in
  `subroutine_call` and in `scope_randomize_sv_only`.
- **Likely cause, read in the grammar, not yet traced.** `subroutine_call` is `@branch_policy: priority_first`, with
  `tf_call` ahead of the `randomize_call` arm; `std::randomize` is also a well-formed package-scoped `tf_call`. To
  confirm with `--trace-rules` on the pin, and in the expression paths that list `scope_randomize_sv_only`, before the
  edit.
- **Done when** `std::randomize(…)`, with and without `with`, reads as the randomize call in a statement and in an
  expression on both editions, and the pins read the same verdicts.

### `.30` — Event variables in the shape contract (`todo`, opened 2026-12-23, Nexsim's request; after release `1.0.257`)

- **Asked 2026-12-23 by Nexsim**, before it lowers event variables into its IR (IEEE 1800-2017 15.5.5: `ev2 = ev1`
  merges two events, `ev = null` detaches one, and events compare). PGEN's contract stops at the tree, and no sample
  of `rust/test_data/ast_shape_contract/systemverilog_v1.json` holds `event` or `null`.
- **What the parser gives, measured** (interpreter, `sv_2017`; released `1.0.256` and the candidate of `1.0.257`
  byte-identical on the file):
  - `event ev1, ev2;`: a `data_declaration` whose `variable_decl` has `data_type: {kind: "data_type", body: {kind:
    "event"}}`;
  - `ev2 = ev1;`: the `blocking_assignment` of any variable; `ev1 = null;`: `value: {kind: "primary", body: {kind:
    "null"}}`;
  - `==`, `!=`, `===`, `!==`: `{kind: "binary", op: {kind: "equal" | "not_equal" | "case_equal" | "case_not_equal"}}`;
  - `if (ev1)`: a `conditional` whose condition is the `primary` name;
  - `->ev1`: `{kind: "event_trigger", body: {kind: "blocking", name, select}}`; `->>ev1`: `body: {kind:
    "non_blocking", control, name, select}`.
- **Nexsim's lowering**: its decision 0042 (2026-12-23, "an event is a variable that refers to a queue"): an
  assignment to a variable declared `event` lowers to an event assignment with an optional value, none for `null`.
  It reads the event-ness from the declaration, as the tree gives it; the samples pin exactly those nodes.
- **Done when** the shape contract holds one sample per form Nexsim named (the declaration, `ev2 = ev1`, `= null`,
  the four comparisons, `if (ev)`, `->` and `->>`), each with its JSON pointers, and the shape gate passes on them.

### `.31` — One `delay_or_event_control`, two keys: `delay` in a blocking assignment, `control` in a non-blocking one (`todo`, opened 2026-12-23; planned: release `1.0.258`)

- **Found 2026-12-23** answering Nexsim, which lowers the intra-assignment timing controls of IEEE 1800-2017 9.4.5
  next. A.6.2 writes one nonterminal for both (`blocking_assignment ::= variable_lvalue = delay_or_event_control
  expression | …`, `nonblocking_assignment ::= variable_lvalue <= [ delay_or_event_control ] expression`,
  `section-41-data-read-api.md:2023` and `:2038`).
- **What the parser gives, measured** (interpreter, `--interpret-parse-ast-json`, `sv_2017`; HEAD's grammar and the
  candidate of `1.0.257` byte-identical on the file):
  - `a = #5 b;`: `{kind: "blocking_assignment", body: {kind: "delay_assign", lvalue, delay: {kind: "delay", body: …},
    value}}`;
  - `a = @(posedge clk) b;`: the same node, `delay: {kind: "event", body: …}`;
  - `a = repeat (3) @(posedge clk) b;`: the same node, `delay: {kind: "repeat", count, control}`;
  - `q <= #1 d;`: `{kind: "nonblocking_assignment", body: {lvalue, control: {kind: "delay", body: …}, value}}`, and
    `q <= d;` gives `control: []`.
- **The defect**: one nonterminal comes under two keys, and the key `delay` holds an event control too. The
  templates are `blocking_assignment_sv_2017` and `blocking_assignment_sv_2023` (`delay: $3`) against
  `nonblocking_assignment` (`control: $3`).
- **Repair, planned**: `control` in both, as the non-blocking form and the `repeat` arm already write it. A consumer
  reads the key; a schema bump and a ledger row go with it. Agreed with Nexsim 2026-12-23: its IR lowers both forms
  to one timed assignment, so the key's name changes nothing there (recorded in its `LRM-CH09-PROCESSES.16`).
- **Done when** both templates write `control`, the shape contract pins the four forms above, and the pins and
  corpus pre-screens move only these nodes.

### `.32` — The pins pre-screen carries a row's arm claims and does not evaluate them (`todo`, opened 2026-12-23; before the pre-screens of `1.0.258`)

- **Found 2026-12-23** when the release chain of `1.0.257` stopped on a pin's arm claim (`.25`, 19:23) that the
  candidate's pre-screen had passed. `docs/tasks/artifacts/sv_corpus_grad/prescreen/prescreen_pins.py` copies the
  `arm` column into its table, then compares only the verdict and the tree's digest. A candidate that keeps the
  verdict and changes the route therefore passes the pre-screen and fails the chain's `pins_first`, an hour later.
- **Repair, planned**: the pre-screen evaluates each row's arm claims on the candidate's tree, with the reader the
  chain uses (`run_adjudication_repros._kind_chain_present`, one function for both). It also prints
  `arm_failed=N` in its headline and one line per failing claim.
- **Done when** a red control proves it: the pre-screen, run on this candidate with the old claim
  `mixed_string>non_integer` planted back, reports that row `arm_failed`, and the repaired manifest gives
  `arm_failed=0`.

### `.33` — A class scope is written without its kind at ten rules where a package scope carries one (`todo`, opened 2026-12-24; planned: release `1.0.258`)

- **Found 2026-12-24** by the `1.0.257` chain's AST sweeps. Every moved tree was classified by the place where it
  differs from `1.0.256`'s, named by the nearest `kind` and the field path below it
  (`rust/target/eng171/sv257/sweep_kinds/classify.py`, ignored). Every signature is a move of `.19` to `.25`. One of
  them is `split_hierarchical receiver/scope/body kind package->None`, in one file of the corpus
  (`stimuli/sv/subs/Surelog/tests/SplitFile/amiq_eth_ve_top.v`, 36 uses of `uvmc_base::x_ports.size()`;
  `virtual class uvmc_base;` at its line 8759). The cap of 400 differences per file had hidden it at first; the run
  without the cap found it.
- **Reproduced** on both release probes (`class C; static int q[$]; endclass`, `class P #(type T = int); …`, then
  `C::q.size()` and `P#(int)::q.size()`, `--parse-dump-ast` under `sv_2017`). The receiver's scope is:
  - in `1.0.256`: `C` gives `{body: {kind: "package", name: C}}` and `P#(int)` gives `{body: {head: P, params, scope_chain}}`;
  - in `1.0.257`: both give `{body: {head, params, scope_chain}}`.
  The class reading is the one `.24` decided: a name the file declares as a class reads `class_scope`. The node does not
  say so, though. A package there reads `{kind: "package", name}` and an undeclared name reads `{kind: "scope", name}`,
  while a class gives its `class_type` with no `kind`. At `primary_hier_scope_prefix` the same arm is written
  `class_scope -> {kind: "class_scope", body: $1}`.
- **Root cause.** The rule `class_scope` writes `{body: $1}` and leaves the word to the site that uses it. Ten rules use
  it as an arm that gives the node as it is: eight with no template (`constructor_scope`, `implicit_handle_or_class_scope`,
  `scoped_type_scope_prefix`, `out_of_block_tf_scope`, `split_callable_receiver_scope`, `nettype_scope_prefix`,
  `nonrange_lvalue_scope`, `ps_or_hierarchical_array_scope`) and two with `-> $1` (`ps_type_identifier_scope_sv_2017` and
  `_sv_2023`). A scan of `grammars/systemverilog.ebnf` for `class_scope` arms whose template has no `kind: "class_scope"`
  found them; five arms carry the word (`class_or_package_scope`, `enum_id_scope_prefix`, `primary_hier_scope_prefix`,
  `instance_or_class_scope`, `variable_lvalue_scope`). A first scan, for arms without `->`, had counted eight. Through
  `1.0.256` only a parameterized class reached those arms. `.24` puts the class arm first, so a declared class now reaches
  them too.
- **Repair, planned.** Each of the ten arms writes `{kind: "class_scope", body: $1}`, as `primary_hier_scope_prefix` does.
  The `1.0.257` contract's table states the receiver's shape as it is, and the release note names this leaf.
- **Done when** each of the ten rules, read on the candidate's tree, gives `kind: "class_scope"` for a declared class and
  for a parameterized one, and the AST sweep of `1.0.258` moves only those nodes for this leaf.

### `.34` — An instance of a module with its ports by place reads as an instance of a primitive (`todo`, opened 2026-12-29 from Nexsim; planned: release `1.0.258`)

- **What.** `inverter u1 (y, a, b);` is `{kind: "udp_instantiation", body: {name: {body: "inverter"}, instances: [{name,
  output, inputs}]}}`, also when the same file declares `module inverter(output y, input a, input b);`. Read
  2026-12-29 on the `1.0.257` candidate's release probe (`302a0206…`), `sv_2017`. With named ports (`.y(y)`) the same
  line is `module_instantiation`. The primitive's shape names the first terminal the output, which is a meaning a
  module's ports do not have. Nexsim accepts the shape as a module instance today, so nothing is wrong in its designs.
- **WHERE (to confirm with `--trace-rules` when the leaf starts).** `module_or_generate_item` lists `udp_instantiation`
  before `module_instantiation`, and both derive this text to the same `;`. Annex A cannot tell them apart: whether
  `inverter` names a module or a primitive is resolution. The grammar already settles the same tie between a checker
  and a module in favour of the module, by order (the comment above `checker_instantiation`'s alternative).
- **Planned repair.** A tie reads as a module instance. The primitive's reading stays where the text admits only a
  primitive (an instance without a name, a drive strength, a delay without parentheses), and where the file declares
  the name as a `primitive` before the use (the declared names of [Where Names Are
  Declared](../systemverilog_parser_book/src/where-names-are-declared.md)). A primitive declared after its use, or in
  another file, reads as a module instance, for the consumer to resolve, as a checker does.
- **Owed with it.** The corpus count of trees that move (cell libraries instantiate primitives by place), the parse
  cost (the order can move a first-byte dispatch), the book's changelog row, and Nexsim told the moved shape.
- **Tier.** GRAMMAR; owes the re-derivation chain with the release.

### `.35` — A name declared escaped is another name than its plain spelling, against 5.6.1 (`todo`, opened 2026-12-29 from Nexsim; planned: release `1.0.258`)

- **What.** IEEE 1800-2017 5.6.1 (`docs/systemverilog/2017/txt/section-1024-…-shall-be-reported.txt`, line 25; 1800-2023
  `docs/systemverilog/2023/md/section-5-lexical-conventions.md`, line 97; 1364-2005 3.7.1,
  `docs/verilog/2005/txt/section-3-lexical-conventions.txt`, line 316): *"Neither the leading backslash character nor
  the terminating white space is considered to be part of the identifier. Therefore, an escaped identifier \cpu3 is
  treated the same as a nonescaped identifier cpu3."* Read 2026-12-29 on the `1.0.257` candidate's release probe
  (`302a0206…`), `--parse-dump-ast … --preprocess`, under `sv_2017` and `sv_2023` alike:

  | Declared as | Used as | Verdict |
  |---|---|---|
  | `typedef logic \word_t ;` | `word_t v;` | refused, `furthest_position=46` (the name after the type) |
  | `typedef logic word_t ;` | `\word_t v;` | refused, `furthest_position=46` |
  | `\word_t` | `\word_t` | accepted |
  | `word_t` | `word_t` | accepted |

  And a shape: `package \p ; typedef int t; endpackage` with `p::t v;` is accepted, but `p` reads `{kind: "scope",
  name}`, not `package_scope`, so the package was not found by its name.
- **WHERE (to confirm with `--trace-rules` when the leaf starts).** The facts of declared names key on the name's text:
  `@emit_fact: { kind: type_name, name: $body, … }` and `has_fact` / `fact_attribute_equals` on `$body`. For an
  escaped name `body` is the token `escaped_identifier := trivia /\\[!-~]+/` (`grammars/systemverilog.ebnf`, line 842,
  wrapped by `identifier` at line 761), backslash included, so `\word_t` and `word_t` are two keys. The grammar holds
  41 `@emit_fact` sites (`type_name` 10, `package_name`, `parameter_name`, `port_name` and others) and 54 fact
  predicates; each that keys on a name has the same defect.
- **Keep.** The tree's `body` keeps the name as written, backslash included and without the ending white space
  (`{"body": "\\word_t"}`): Nexsim reads it so and asked that it stay.
- **Planned repair, by the neutrality ladder.** A fact's key is the identifier without its backslash, at every site
  that keys on a name, while the tree keeps the spelling. First what the grammar can already say (a key read from a
  part of the token that leaves the backslash out); an engine service for a key that differs from the tree's text only
  if that cannot be written, with the measured reason. Read with it: the corpus, every population whose trees name an
  escaped identifier, and the standard's examples of 5.6.1.
- **Tier.** GRAMMAR, or ENGINE if the ladder ends there; owes the re-derivation chain with the release.

### `.36` — The receiver of a method call loses its select: `cs[1].name()` reads as `cs.name()` (`todo`, opened 2026-12-29 from Nexsim; planned: release `1.0.258`)

- **What.** Read 2026-12-29 on the `1.0.257` candidate's release probe (`302a0206…`), `sv_2017`: in `x = cs[1].name();`,
  `y = cs[1][2].next(2);` and `w = u.cs[1].name();` the call is `{kind: "split_hierarchical", receiver: {name: {body:
  "cs"}, path: […], scope: []}, body}`, the same receiver as `q = cs.name();`. The selects are not elsewhere in the
  tree either: in a file of these five statements the literal `1` occurs once, from `z = cs[1].next;`, whose `scope`
  keeps `{name: cs, select: {bits: [1]}}`, and `2` once, the call's argument. The standard calls methods on elements
  (1800-2017 7.12, the array manipulation methods; 6.19.5, the enumeration methods; 8.6, a class's methods through a
  handle), so the element is part of the call. Nexsim refuses such calls until the index is in the tree.
- **WHERE (to confirm with `--trace-rules` when the leaf starts).** `split_hierarchical_callable_receiver :=
  split_callable_receiver_scope? callable_receiver_segment* non_keyword_identifier hierarchical_bit_select -> {scope:
  $1, path: $2, name: $3}` (`grammars/systemverilog.ebnf`, line 5198): the template names no `$4`, the select of the
  last name. The segments before it keep theirs (`callable_receiver_segment -> {name: $1, select: $2}`, line 10414),
  so `u.cs[1]` keeps the select of `u` and loses that of `cs`.
- **Planned repair.** `select: $4` in the template, the same field as a segment's, so each part of a path has its
  selects; then a census of the templates that drop a position their sequence matches (the receiver rules of
  `method_call_receiver_sv_2017` and `_sv_2023` first), the changelog's row, and Nexsim told the new field.
- **Tier.** GRAMMAR; owes the re-derivation chain with the release.

### `.37` — An empty place just before a named argument is refused: `f(1, , .c(3))` (`todo`, opened 2026-12-29 from Nexsim; planned: release `1.0.258`)

- **What.** Read 2026-12-29 on the `1.0.257` candidate's release probe (`rust/target/rel257/bin/release/parseability_probe`,
  `--parse systemverilog`), in `module t; function void f(int a = 1, b = 2, c = 3); endfunction initial CALL; endmodule`,
  under `sv_2017` and `sv_2023` alike:

  | Call | Verdict |
  | --- | --- |
  | `f(1, , .c(3))` | refused, `furthest_position=85` |
  | `f(, .c(3))` | refused |
  | `f(, , .c(3))` | refused |
  | `f(1, , 3)` | accepted |
  | `f(1, 2, .c(3))` | accepted |
  | `f(1, .c(3))` | accepted |
  | `f(.c(3))` | accepted |
  | `f(1, .b(), .c(3))` | accepted |

  The standard allows each of them. `list_of_arguments ::= [ expression ] { , [ expression ] } { , . identifier ( [
  expression ] ) } | . identifier ( [ expression ] ) { , . identifier ( [ expression ] ) }` (1800-2017 Syntax 13-3,
  `docs/systemverilog/2017/txt/section-13-tasks-and-functions-subroutines.txt`, line 591; 1800-2023 the same, its
  Annex A text `docs/systemverilog/2023/txt/section-Annex_A-normative-formal-syntax.txt`, line 1864),
  so any ordered place may be empty, the one before the named arguments too. 1800-2017 13.5.3: "Unspecified (or
  empty) arguments can be used as placeholders for default arguments" (its example `read( , 5, );`), and 13.5.4 asks
  only that the positional arguments come before the named ones. Nexsim reads Icarus Verilog 13.0 and Verilator 5.054
  accepting all four of its forms. 1364-2005 has no named argument in a call, so `verilog_2005` is not concerned.
- **WHERE (to confirm with `--trace-rules` when the leaf starts).** `list_of_arguments_mixed := list_of_arguments_mixed_head
  comma named_argument ( comma named_argument )*`, and `list_of_arguments_mixed_head := expression | ( expression )? comma
  list_of_arguments_mixed_head` (`grammars/systemverilog.ebnf`, lines 4836 and 4839). Every way through the head ends in
  an `expression`, so the place before the first named argument cannot be empty. The ordered form
  (`( expression )? ( comma ( expression )? )*`, line 4844) allows empty places, which is why `f(1, , 3)` passes.
- **Planned repair, to read on the interpreter first.** A head whose places may all be empty, for instance `( ( expression )?
  comma )+` before the first named argument. Its repetition stops at the named argument, because a `.` begins no
  expression and no comma. The head's tree changes (today `{kind: "single" | "chain", …}`), so the release states the
  new shape in the changelog's table, and Nexsim is told: it reads `mixed` today as a head that is a chain of `{expr,
  rest}` ending in `single`, then `named` (its message of 2026-12-29), and adapts when the changelog names the new shape. Then a ledger row for the refusal, and a census of the other
  lists where the standard writes `[ … ]` before a named tail: ports by order, parameters by order, `randomize` and
  `let` arguments.
- **Tier.** GRAMMAR; owes the re-derivation chain with the release.

## Decisions

- 2026-07-01: The corruption class is the same one the released-parser bug ledger reserves
  a row for (unlike the clean Category-A list-shape improvements). `ansi_port_declaration`
  is REACHABLE and consumer-visible (every typed module port), so this is a genuine
  released-parser bug → a bug-ledger row + a release bump, mirroring `SVPP-0001`.
- 2026-07-01: Schema bumped `6 → 7` (not "no bump"): unlike the strictly-more-permissive
  `SV-0010`..`SV-0013`, this fix CHANGES the emitted AST for a common construct (a typed
  ANSI port's `header`) — a consumer-visible structural change warrants a schema bump per the
  contract's schema-versioning policy, exactly as the `SV-0002` / `SV-0007` shape bumps.
- 2026-07-01: Pre-existing SV-book drift discovered during `.1` lockstep (per
  [[feedback_be_alert_root_cause_fishy_immediately]] — flagged + partially corrected, not
  routed away). `schema-versioning.md` intro said the schema "is now `3`" and the timeline
  topped out at schema `5`/`1.0.146`; `welcome.md` said schema `4` and called the campaign
  "early phase / mostly un-annotated". `.1` corrected the intro (`now 7`), `welcome.md`
  (`version 7`, "mature"), and added the schema-`7` + bridging schema-`6` rows; the full
  per-release backfill of `1.0.148`–`1.0.151` is scoped to `.3` to keep `.1` focused on the
  port fix.
- 2026-07-01 (`.2` closure): the 7 LATENT candidates (#3/#4/#10-13/#15) get a manifest calibration note,
  NOT a fix and NOT a release/schema/ledger bump. Rationale: they are tool-proven (`.2.4`) corrupt only
  under `--entry-rule` isolation and UNREACHABLE from the canonical `systemverilog_file` entry
  (PEG-shadowed by the general expression/receiver/constraint/lvalue grammar), so there is no
  consumer-visible defect on reachable input — unlike the 9 REACHABLE-CORRUPT candidates that earned
  bug-ledger rows + bumps (`SV-0014`..`SV-0020`). Recording the classification in the shape-contract
  `calibration_history` makes the audit durable and drift-proof without asserting a runnable sample for
  an unreachable construct.

## Open Questions

- (during `.1`) Are there OTHER reachable inline-alt-`$N` corruptions on common SV
  constructs beyond `ansi_port_declaration`? A follow-up leaf `.2` will sweep the grammar
  for the pattern and probe each for reachability (tools-first, one rule per leaf).

## Blockers

- none.

## Verification Log

- 2026-07-01 (`.1`): tools-first before→after on `module m (input logic a); endmodule`
  (`--parse-dump-ast-pretty systemverilog --profile sv_2017`): `<invalid_sequence_access>`
  **6 → 0**; `port.header` corrupted `{header:{direction,port_type}, default/dims/name:
  "<invalid_sequence_access>"}` → clean `{direction:{kind:"input"}, port_type:{…}}`.
- 2026-07-01 (`.1`) NO-REGRESSION: SV external corpus triage gate
  `parse_pass_total=14 parse_fail_total=0` (**14/14**); SV canonical cert `total 1304→1305
  witness 1283→1284 UNKNOWN=20 spf=0` seeds 0/7/42 byte-identical (identical 20-rule
  residual, `comm -13` empty, `ansi_port_header` witnessed); 6 fully-certified grammars
  byte-identical; `cargo test --lib --features generated_parsers` 739/0;
  `systemverilog_ast_shape_contract` 1/0 (ran; 2 new samples validated); `--lint-grammar`
  `ordered_choice_shadowing=0` 1426 rules (`always_matches 7→8` pre-existing shadow, documented);
  clippy source-clean.
- 2026-07-01 (`.2.1`): tools-first before→after on `module m; typedef enum e_t; endmodule` (also
  `struct`/`union`), `--parse-dump-ast-pretty` on `sv_2017` AND `sv_2023`: forward node `keyword`
  `<invalid_sequence_access>` **3/4 → 0** both profiles; corrupted `{kind:"class_alias",
  class_type/dims/name:"<invalid_sequence_access>"}` → clean fused-token `[[], "enum"]`; keyword-less
  `typedef e_t;` still clean (`keyword: []`); `name` stays `{body:"e_t"}`; `parse_full` passes.
- 2026-07-01 (`.2.1`) NO-REGRESSION: SV external corpus triage gate `parse_pass_total=14
  parse_fail_total=0` (**14/14**, regenerated parser, no timeouts); SV canonical cert `total 1305→1306
  witness 1284→1285 UNKNOWN=20 spf=0` seeds 0/7/42 byte-identical (identical 20-rule residual — 19
  `no_path` + `context_member_method_call`; `comm -13` empty; `forward_type_keyword` witnessed, absent
  from the UNKNOWN set); 6 fully-certified grammars byte-identical (codegen untouched, SV-only regen);
  `cargo test --lib --features generated_parsers` 739/0; `systemverilog_ast_shape_contract` 18/0 (2 new
  forward-typedef samples validated against the regenerated parser); `--lint-grammar`
  `ordered_choice_shadowing=0 non_terminating=0 unreachable=0 profile_orphans=0` 1426→1427 rules
  (`always_matches=8` unchanged); `systemverilog_parser_book_gate` GREEN (mdbook_build + tracked_html);
  clippy source-clean.
- 2026-07-01 (`.2.2`): tools-first before→after on `class D extends pkg::B; endclass`,
  `--parse-dump-ast-pretty` on `sv_2017` AND `sv_2023`: `base_class_type` node
  `<invalid_sequence_access>` **2 → 0** both profiles; corrupted `{head:{name,scope},
  params/scope_chain:"<invalid_sequence_access>"}` → clean `{head:{name,scope}, params:[],
  scope_chain:[]}`; declared-bare `class B; class D extends B;` still clean
  (`{head:{body:"B"}, params:[], scope_chain:[]}`); `parse_full` passes.
- 2026-07-01 (`.2.2`) NO-REGRESSION: SV external corpus triage gate `parse_pass_total=14
  parse_fail_total=0` (**14/14**); SV canonical cert `total 1306→1307 witness 1285→1286 UNKNOWN=20
  spf=0` seeds 0/7/42 byte-identical (identical 20-rule residual — 19 `no_path` +
  `context_member_method_call`; `comm -13` empty; `base_class_type_head` witnessed, absent from the
  UNKNOWN set); 6 fully-certified grammars byte-identical (json/regex spot-checked `fully_certified=true`;
  codegen untouched, SV-only regen; git diff = grammar + docs only); `cargo test --lib --features
  generated_parsers` 739/0; `systemverilog_ast_shape_contract` 11/11 aligned (2 new base_class_type
  samples validated against the regenerated parser); `--lint-grammar` `ordered_choice_shadowing=0
  non_terminating=0 unreachable=0 profile_orphans=0` 1427→1428 rules (`always_matches=8` unchanged);
  `systemverilog_parser_book_gate` GREEN (mdbook_build + tracked_html); clippy source-clean.
- 2026-07-01 (`.2.3`): tools-first before→after on `module m; C::D::E v; endmodule`,
  `--parse-dump-ast-pretty` on `sv_2017` AND `sv_2023`: the `scoped_data_type` node
  `<invalid_sequence_access>` **4 → 0** both profiles — the outer `scoped_data_type_identifier`
  `scope` is now the clean `class_scope`, `type`→`{body:"E"}`, `dims`→`[]`, and the nested
  `class_scope_type` head `params`/`scope_chain`→`[]`; `parse_full` passes. The `var C::D::E`
  block forms also parse clean (0 sentinels).
- 2026-07-01 (`.2.3`) NO-REGRESSION: SV external corpus triage gate `GATE_EXIT=0`
  `parse_pass_total=14 parse_fail_total=0` (**14/14**, 18 parse_full logs incl. bootstrap variants);
  SV canonical cert `total 1307→1309 witness 1286→1288 UNKNOWN=20 spf=0 proof_reverify_failures=0`
  seeds 0/7/42 byte-identical (IDENTICAL 20-rule residual — 19 `no_path` + `context_member_method_call`;
  `PGEN_CERT_COVERAGE_DUMP_ALL` diff empty; `class_scope_type_head` + `scoped_type_scope_prefix`
  witnessed, absent from the UNKNOWN set); 6 fully-certified grammars byte-identical (json/regex
  spot-checked `fully_certified=true`; codegen untouched, SV-only regen — only
  `generated/systemverilog_parser.rs` mtime changed); `cargo test --lib --features generated_parsers`
  739/0/21ignored; `systemverilog_ast_shape_contract` PASS (4 new scoped-type samples validated
  against the running regenerated parser); `--lint-grammar` `ordered_choice_shadowing=0
  non_terminating=0 unreachable=0 profile_orphans=0` 1428→1430 rules (`always_matches=8` unchanged);
  `systemverilog_parser_book_gate` GREEN (mdbook_build + tracked_html); clippy source stage `ok`.

- 2026-07-01 (`.2.4`, session #12): TOOL-BUILD verified — release `parseability_probe` rebuilt;
  `--parse-dump-ast-pretty pkg::obj --entry-rule method_call_receiver_sv_2017` now dumps the AST (was
  "reject at position 0") revealing 1 sentinel; canonical dump (no `--entry-rule`) byte-identical
  (0 sentinels on `module m (input logic a); endmodule`); `cargo test --lib --features
  generated_parsers` **739/0/21ignored**; `clippy_on_rust_change` exit 0 (source-clean);
  registry/probe-only (no grammar/codegen regen). Classification of all 15 remaining candidates
  (isolation `--entry-rule` + canonical-entry reachability): **3 REACHABLE-CORRUPT** (#8
  `interface_class_type` `implements pkg::IC` → 1; #14 `nettype…with pkg::f` → 3; #21
  `class_scoped_call_prefix` `pkg::C::foo()` → 2), **7 LATENT** (#3/#4/#10-13/#15 — PEG-shadowed),
  **4 BENIGN** (#9/#16/#17/#18), **1 STALE** (#7). Fix leaves `.2.5`/`.2.6`/`.2.7` opened.

- 2026-07-01 (`.2.5`, session #12): tools-first before→after on `class C implements pkg::IC; endclass`,
  `--parse-dump-ast-pretty` on `sv_2017` AND `sv_2023`: the interface-class-type node
  `<invalid_sequence_access>` **1 → 0** both profiles — the inner `name` loses its corrupt `params`
  sibling → clean `{name:{body:"IC"}, scope:{…pkg…}}`, outer `{name, params:[]}`; isolation
  (`--entry-rule interface_class_type` on `pkg::IC`) also 1 → 0; `parse_full` still passes.
- 2026-07-01 (`.2.5`) NO-REGRESSION: SV external corpus triage gate `parse_pass_total=14
  parse_fail_total=0` (**14/14**); SV canonical cert `total 1309→1310 witness 1288→1289 UNKNOWN=20 spf=0
  proof_reverify_failures=0` seeds 0/7/42 byte-identical (IDENTICAL 20-rule residual — 19 `no_path` +
  `context_member_method_call`; `DUMP_ALL` diff empty; `interface_class_type_head` witnessed, absent from
  the UNKNOWN set); 6 fully-certified grammars byte-identical (SV-only regen — only
  `generated/systemverilog_parser.rs` regenerated; json `fully_certified=true` spot-checked; tracked diff
  = grammar + manifest + test + docs, NO codegen); `cargo test --lib --features generated_parsers`
  739/0/21ignored; `systemverilog_ast_shape_contract` PASS (2 new interface-class-type samples validated
  against the regenerated parser via `PGEN_SYSTEMVERILOG_PARSER_PATH`); `--lint-grammar`
  `ordered_choice_shadowing=0 non_terminating=0 unreachable=0 profile_orphans=0` 1430→1431 rules
  (`always_matches=8` unchanged); `systemverilog_parser_book_gate` GREEN (mdbook_build + tracked_html);
  clippy source-clean.

- 2026-07-01 (`.2.6`, session #12): tools-first before→after on `nettype logic n with pkg::f;`
  (`--parse-dump-ast-pretty` sv_2017 AND sv_2023): the nettype `with_clause` inner scope
  `<invalid_sequence_access>` **3 → 0** both profiles — the corrupted `{data_type/name/with_clause:
  <invalid_sequence_access>}` scope element → clean `{body:{kind:"package", name:{body:"pkg"}}}`; the
  scoped-base br1 form (`nettype pkg::base_t my_nt;`) stays 0; `parse_full` passes.
- 2026-07-01 (`.2.6`) NO-REGRESSION: SV external corpus triage gate `parse_pass_total=14
  parse_fail_total=0` (**14/14**); SV canonical cert `total 1310→1311 witness 1289→1290 UNKNOWN=20 spf=0
  proof_reverify_failures=0` seeds 0/7/42 byte-identical (IDENTICAL 20-rule residual — 19 `no_path` +
  `context_member_method_call`; `nettype_scope_prefix` witnessed, absent from the UNKNOWN set); 6
  fully-certified grammars byte-identical (SV-only regen — only `generated/systemverilog_parser.rs`
  regenerated; json `fully_certified=true` spot-checked; tracked diff = grammar + manifest + test +
  docs, NO codegen); `cargo test --lib --features generated_parsers` 739/0/21ignored;
  `systemverilog_ast_shape_contract` PASS (2 new nettype samples validated against the regenerated
  parser via `PGEN_SYSTEMVERILOG_PARSER_PATH`); `--lint-grammar` `ordered_choice_shadowing=0
  non_terminating=0 unreachable=0 profile_orphans=0` 1431→1432 rules (`always_matches=8` unchanged);
  `systemverilog_parser_book_gate` GREEN (mdbook_build + tracked_html); clippy source-clean.

- 2026-07-01 (`.2.7`, session #12): tools-first before→after on `pkg::C::foo()` (statement
  `module m; initial pkg::C::foo(); endmodule` AND assignment-RHS `initial x = pkg::C::foo();`),
  `--parse-dump-ast-pretty` sv_2017 AND sv_2023: the `class_scoped_call_prefix` node
  `<invalid_sequence_access>` **2 → 0** all four cases — the corrupted `{head:{name,scope},
  params:<invalid_sequence_access>, scope_chain:<invalid_sequence_access>}` → clean
  `{head:{name:{body:"C"}, scope:{…pkg…}}, params:[], scope_chain:[]}`; isolation (`--entry-rule
  class_scoped_call_prefix` on `pkg::C::`) also 2 → 0; `parse_full` passes.
- 2026-07-01 (`.2.7`) NO-REGRESSION: SV external corpus triage gate `parse_pass_total=14
  parse_fail_total=0` (**14/14**); SV canonical cert `total 1311→1312 witness 1290→1291 UNKNOWN=20 spf=0
  proof_reverify_failures=0` seeds 0/7/42 byte-identical (IDENTICAL 20-rule residual — 19 `no_path` +
  `context_member_method_call`; `class_scoped_call_prefix_head` witnessed, absent from the UNKNOWN set;
  `DUMP_ALL` list identical); 6 fully-certified grammars byte-identical (SV-only regen — git diff =
  grammar + manifest + test only, NO codegen; json `fully_certified=true` spot-checked); `cargo test
  --lib --features generated_parsers` 739/0/21ignored; `systemverilog_ast_shape_contract` PASS (2 new
  `class_scoped_call_prefix*` samples validated against the regenerated parser via
  `PGEN_SYSTEMVERILOG_PARSER_PATH`); `--lint-grammar` `ordered_choice_shadowing=0 non_terminating=0
  unreachable=0 profile_orphans=0` 1432→1433 rules (`always_matches=8` unchanged);
  `systemverilog_parser_book_gate` GREEN (mdbook_build + tracked_html); clippy source-clean.

- 2026-07-01 (`.2`, session #12) CLOSURE: metadata-only LATENT-candidate manifest calibration note added to
  `rust/test_data/ast_shape_contract/systemverilog_v1.json` `calibration_history` (134 → 135 entries,
  `python3 json.load` VALID). NO grammar / codegen / generated-parser / shape-contract-sample change →
  SV cert-coverage (`UNKNOWN=20`, seeds 0/7/42), SV external corpus 14/14, and the 6 fully-certified
  grammars are byte-identical-by-construction to `.2.7`. Oracle re-run in-slice: `cargo test --lib
  --features generated_parsers systemverilog_ast_shape_contract` with
  `PGEN_SYSTEMVERILOG_PARSER_PATH=generated/systemverilog_parser.rs` →
  `systemverilog_ast_shape_contract_holds_against_running_generated_parser ... ok` (1 passed / 0 failed).
  No Rust source touched → no clippy delta. Closes `.2` + the `SV-AST-SHAPE-FIDELITY` tree.

- 2026-12-18 (`.8` to `.18`, `SV-PARSE-STRICT.5` to `.8` and `.10`, release `1.0.256`, before the emission chain): the
  final grammar `s` (semantic digest `d13f1fbc…`) and the generated parser `b8a2e24d…` it gives with the engine of
  `ENGINE-UNIVERSAL-SERVICES.163` to `.180`, on the debug build; where a reading was taken on the grammar before it, `r`
  (`d2d6a0af…`, parser `3da9cd4c…`), the line says so.
  - **The select without its member path** (`.14`, ledger `SV-0161`): the grammar before and after, through the
    interpreter, on 46 texts under `sv_2017`, `sv_2023` and `verilog_2005`, grammar `r`: `CMP: readings=138 differing=0` (each tree
    equal once `member_chain` is taken out, each verdict equal). On the corpus with `1.0.255`:
    `MEMBER-CHAIN-CENSUS: files=16336 accepted=10022 member_chain_fields=232278 filled=0`.
  - **The repro bank**, grammar `s`: `ADJUDICATION-REPROS: checked=2079 armed=260 listed=1014 … failures=0`.
  - **The shape contract** has 63 samples; the new one, `select_holds_no_member_path` (`a[3][1:0]`), read on the
    compiled parser of grammar `r`: `/select/tail/kind` `bit_select`, `/select/member_chain` absent.
  - **The certificate union** (`sv_cert_recognized_union_gate` on parser `b8a2e24d…`, seeds 0, 7, 42, 1,993 s; the same
    figures on grammar `r` and on the first build): canonical
    `total=1654 proof=24 witness=1615 UNKNOWN=15`, union `witness=1630 UNKNOWN=0`, residual `[]`, every seed alike;
    `CERTIFICATE-DECLARED-WITNESS: declared=3 held=3 refused=0 only_declared=6`. The contract is re-derived (it was
    `1533/13/1506/14`, union `1520/0`) and its identity re-stamped by the green run. **How it was found:** no mirror
    job and no step of the ceremony ran this gate (`CI-PARITY-GATE-ROT.4(c)`); HEAD still met its contract, and the
    release's first build read 12 rules UNKNOWN in the union. Six were the member path of a select, which no text
    commits (removed, `SV-0161`). Six are read by the parser on a one-line text that the sample generator does not
    write (`ENGINE-UNIVERSAL-SERVICES.141`): `interface_port_declaration` with `port_interface_identifier`,
    `interface_identifier_decl` and `list_of_interface_identifiers` (the producer of the port's name is in the header,
    off the generator's reach path), `nettype_scope_prefix` (the generator declares a class where the scope of a
    nettype must be a package), and `ansi_port_default_inherited_sv` (no header the generator writes allows the
    default). Each carries a declared witness (`@witness`, `ENGINE-UNIVERSAL-SERVICES.148`). The gate is now a family
    gate of the ceremony (`ENGINE-UNIVERSAL-SERVICES.173`).
  - **The syntax closure:** `✅ systemverilog syntax closure gate passed.` on grammar `s` (298 s): 1875 rules reachable; 22 not, 21 of them inside a lookahead, now pinned by name, each with the leaf that wrote it, and 1 from the entry, as the contract allows; 45 branches inside a lookahead, pinned two-sided (it was 28), 0 from the entry; the contract re-stamped by the green run. The first build of the release failed it twice, both times on what the release changed: the lookahead pins (17 new branches, every one written by a leaf of this release), and the red control of the scope-prefix sweep, whose `FOLLOWERS` did not know the receiver loop that `.9` lifted into `callable_receiver_segment*` (added; red control `rc=1 drift_reported=yes`, sweep `sites=4 drift=0 pinned=2 members=2 attribution_broken=0`).
  - **The Verilog-2005 conformance:** `✅ verilog_2005 conformance gate passed (lint orphans=0, corpus 369 checks/0 mismatches, aliases 2, cert deterministic across seeds [0,7,42]).` on parser `b8a2e24d…` (39 min): the certificate under `verilog_2005` reads `total=1301 proof=417 witness=870 UNKNOWN=14` (`1249/397/838/14` at `1.0.255`), and the contract is re-stamped by the green run. On the first build it failed on the certificate alone, `1302/417/870/15`: the new `trailing_clocking_event` (the clocking event of a system call, IEEE 1800-2017 A.8.2) was dead under `verilog_2005`, where IEEE 1364-2005 A.8.2 has no such part, because there it is the comma alone and the loop before it always takes the comma first. The rule is now under `@profiles` of the three SystemVerilog profiles; the interpreter reads 7 system calls under 3 profiles alike before and after (`CMP: readings=21 differing=0`), and the union under `verilog_2005` is `UNKNOWN=0`.
  - **The rule-fire partition** (`SV-RULE-FIRE-PARTITION`, parser `b8a2e24d…`): `RULE-FIRE-PARTITION: profile=sv_2017
    gap_rules=125 (cert total=1654 witness=1615 proof=36 UNKNOWN=3)` and `sv-rule-fire-partition: OK (coverage_gap=67,
    lr_eliminated_original=4, lr_synthetic=19, unreachable_from_entry=35; 125 never-fired rules, 0 unadjudicated…)`. The four
    rules the certificate proves no parse commits (`ansi_header_takes_default_sv`, `ansi_inherits_input_sv`,
    `ansi_inherits_output_sv`, `ansi_variable_type_sv`) read 0 fires once what a lookahead reads is no longer counted as
    committed (`ENGINE-UNIVERSAL-SERVICES.180`).
  - **Acceptance checklist (`TASK-ACCEPTANCE`)** for `.8` to `.18` and `SV-PARSE-STRICT.5` to `.8` and `.10`, one grammar and one
    release.
    - [x] **REPRODUCE / ISSUE** — each leaf's reading on release `1.0.255` (`parseability_probe --parse-dump-ast`): a token as a
      pair with its layout, the edition wrappers, the operand chain, misnamed fields, the port kinds, the select's empty member
      path, the six port forms footnote 2 of Syntax 23-4 forbids accepted.
    - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the templates of `grammars/systemverilog.ebnf` returned the form of the grammar
      that read a text (its edition, its tie-breaks, its inline groups) and not what the standard writes; the port rules
      admitted forms the footnote forbids. WHERE: each leaf names its rules; every new shape was read through the interpreter
      (`ast_pipeline --interpret-parse`) under `sv_2017`, `sv_2023` and `verilog_2005` before the build.
    - [x] **FIX** — GRAMMAR (`grammars/systemverilog.ebnf`, grammar `s`) on the ENGINE of `ENGINE-UNIVERSAL-SERVICES.163` to
      `.180` (`.167` and `.168` were needed by the grammar: `$N::K` on an optional group, the table of levels).
    - [x] **ADDRESSED (verified)** — the shape contract's 63 samples on the compiled parser; the bank
      (`ADJUDICATION-REPROS: … failures=0`); the readings of each leaf on the candidate; `SV-0161`'s census
      (`member_chain_fields=232278 filled=0`).
    - [x] **NO REGRESSION** — the emission chain (`rust/target/rel256`, `EMISSION-CHAIN: DONE`, 2026-12-19 06:42): the re-key
      under the three profiles, every mover read row by row and named (82 raw keys, 35 pipeline rows, 48 table rows; each a
      form the standard forbids, now refused, or a text it allows, now accepted: footnote 2 of Syntax 23-4, 23.2.2.3, 26.3,
      `SV-0142`, `SV-0144`, `SV-0145`, `SV-0153`), the AST sweeps accepted as the moves of schema 35, every other verdict the
      same. The adjudicator `match=6315 unexplained=0` twice, `PASS2: unchanged`; the library suite `1623 passed; 0 failed`;
      clippy on the changed lines; the certificate union (seeds 0/7/42, canonical `UNKNOWN=15`, union `UNKNOWN=0`), the
      Verilog-2005 conformance, the shape contract and the syntax closure gates green in the chain. Readings:
      `rust/target/eng171/movers_read.md`; `ENGINE-UNIVERSAL-SERVICES.163`'s box holds the rest.
    - [x] **LOCKSTEP** — the contract's section of `1.0.256`, the book's changelog, schema versioning and JSON carrier, the
      ledger (`SV-0142` to `SV-0145`, `SV-0147` to `SV-0156`, `SV-0161` released), `CHANGES.md`, `docs/TASK_TREE.md`.

- 2026-12-29 (`.19` to `.25`, release `1.0.257`, the emission chain `rust/target/rel257`, run 3 from 2026-12-25 00:29:04 to
  2026-12-29 13:25:21; run 2 is void, its candidate refused a legal file, see `.19`): the final grammar `g_final8`
  (raw-AST digest `179f4da457e0…`), with the engine of `ENGINE-UNIVERSAL-SERVICES.189`.
  - **The repro bank**, before and after the re-key: `ADJUDICATION-REPROS: checked=2081 armed=260 listed=1015 … failures=0`
    (2026-12-26 14:44 and 2026-12-29 10:13), with `.19`'s new pin.
  - **The family's tests** on the final bytes: `test result: ok. 282 passed; 0 failed; 10 ignored` (2026-12-26 14:37, 374 s);
    the library suite `1654 passed; 0 failed; 38 ignored` (2026-12-28 19:16, 4,258 s); `clippy_on_rust_change` ✅.
  - **The raw verdicts:** `REKEY-MOVERS: IDENTICAL files=6 rows=48602`: no raw verdict moved under any profile.
  - **The trees** (`ast_sweep_*`, the release probe of `1.0.256` against `1.0.257`'s): `sv_2017` 16,336 files, 2,931 trees
    moved, verdicts 0; `sv_2023` 2,945 moved, verdicts 0; `verilog_2005` 2,943 files, 355 moved, verdicts 0. The three sweep
    tables are byte-identical to run 2's, so the same files moved. Every minimal
    place where a tree differs was named by its nearest kind and field path (81, 84 and 13 signatures). Each maps to one of
    `.19` to `.25`, files per leaf under `sv_2017`: `.19` 517, `.20` 795, `.21` 217, `.22` 587, `.23` 74, `.24` 334, `.25`
    1,421. A reading without the classifier's cap of 400 differences per file found one more signature, the class scope
    of a receiver without its kind: that is `.33`, opened for `1.0.258`.
  - **The adjudicator:** `match=6315 unexplained=0 explained=1419 deferred=8602`, twice; `PASS2: unchanged`. The `sv_2023`
    census `rows=16336 … 2023_only_pass=26 2017_only_pass=0 population_breaches=0`.
  - **The gates the grammar moved, re-pinned with their reason:** the syntax closure's lookahead branches 45 → 47 (`.19`'s
    guard); the certificate union's universe 1654 → 1660 (`.19`, `.21`, `.24`, `.25`); the Verilog-2005 conformance
    1296 / 420 / 862 / 14 (`built_in_method_call` gated to the IEEE 1800 profiles, `.22`).
  - **The pipeline lanes** (preprocessed, then parsed): `sv_2017` `pass=12706 fail=3098 pp_fail=532`, `sv_2023`
    `pass=12741 fail=3055 pp_fail=540`, `sv_2023_tolerant` `pass=12763 fail=3041 pp_fail=532`, each `timeout=0 crash=0`;
    the movers of the pipeline (9 files, 56,826 rows) and of the tables (5 files, 42,448 rows) `REKEY-MOVERS: IDENTICAL`
    against `1.0.256`'s record: no verdict moved under the pipeline either. The censuses `population_breaches=0`; the
    verdict coverage under the pipeline `11588/2943/1805/1097/0`, unchanged. The identity carriers `OK` once the VHDL
    corpus page was measured again (results and positions byte-identical). The final phase: the certificate table
    spliced and restamped, `report_family_status: OK`, `grammar-certification: OK`, both books' gates and the mdBook docs
    gate ✅.
  - **Acceptance checklist (`TASK-ACCEPTANCE`)** for `.19` to `.25`, one grammar and one release.
    - [x] **REPRODUCE / ISSUE** — each leaf's reading on release `1.0.256` (`parseability_probe --parse-dump-ast`): one empty
      port for `f()`, a bare index as a method call, an index name as a constant primary, a user's call as a built-in array
      method, `<invalid_sequence_access>` for the variables of `randomize … with`, a class named a package before `::`,
      head-and-tail lists.
    - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the templates returned the form of the grammar that read a text, not what
      the standard writes: an item that matches empty text, alternatives that name a construct by the rule that won, a
      scope rule that could not tell a package from a class, a template written on the first alternative of an inline
      group. WHERE: each leaf names its rules; every new shape was read through the interpreter (`ast_pipeline
      --interpret-parse` with `--interpret-parse-ast-json`) under `sv_2017`, `sv_2023` and `verilog_2005` on candidate
      grammars before the build.
    - [x] **FIX** — GRAMMAR (`grammars/systemverilog.ebnf`, `g_final7`) on the ENGINE of `ENGINE-UNIVERSAL-SERVICES.189`.
    - [x] **ADDRESSED (verified)** — the rows of each leaf re-read on the release probe; the bank (`failures=0`); the tree
      sweeps' moved places, every one a leaf's.
    - [x] **NO REGRESSION** — the raw verdicts byte-identical (`REKEY-MOVERS: IDENTICAL`), no verdict moved in any sweep,
      the adjudicator `unexplained=0` twice, the family's tests green, clippy on the generated parsers (`GENERATED-CLIPPY-
      CORRECTNESS POLICY-ONLY PASS`); the pipeline's movers `IDENTICAL` on all 14 tables, `timeout=0 crash=0` in all three
      lanes, `population_breaches=0`.
    - [x] **LOCKSTEP** — the contract's section of `1.0.257`, the book's changelog, schema versioning, JSON carrier and
      the page *Where Names Are Declared*, the ledger (`SV-0157` to `SV-0160`, `SV-0162` to `SV-0164` released),
      `CHANGES.md`, `docs/TASK_TREE.md`.

## Commit Log

- 2026-07-01 (`.1`): `PGEN-SV-AST-SHAPE-FIDELITY-0001 (SV-AST-SHAPE-FIDELITY.1)` — committed `e0a672f4`.
- 2026-07-01 (`.2.1`): `PGEN-SV-AST-SHAPE-FIDELITY-0002 (SV-AST-SHAPE-FIDELITY.2.1)` — committed `88ffe2b3`.
- 2026-07-01 (`.2.2`): `PGEN-SV-AST-SHAPE-FIDELITY-0003 (SV-AST-SHAPE-FIDELITY.2.2)` — committed `5854cbad`.
- 2026-07-01 (`.2.3`): `PGEN-SV-AST-SHAPE-FIDELITY-0004 (SV-AST-SHAPE-FIDELITY.2.3)` — committed `12e8905c`.
- 2026-07-01 (`.2.4`): `PGEN-SV-AST-SHAPE-FIDELITY-0005 (SV-AST-SHAPE-FIDELITY.2.4)` — committed `6e916260`.
- 2026-07-01 (`.2.5`): `PGEN-SV-AST-SHAPE-FIDELITY-0006 (SV-AST-SHAPE-FIDELITY.2.5)` — committed `1c7e5b83`.
- 2026-07-01 (`.2.6`): `PGEN-SV-AST-SHAPE-FIDELITY-0007 (SV-AST-SHAPE-FIDELITY.2.6)` — committed `5fd85d60`.
- 2026-07-01 (`.2.7`): `PGEN-SV-AST-SHAPE-FIDELITY-0008 (SV-AST-SHAPE-FIDELITY.2.7)` — committed `f7456293`.
- 2026-07-01 (`.3`, PURE-DOCS): `PGEN-SV-AST-SHAPE-FIDELITY-0009 (SV-AST-SHAPE-FIDELITY.3)` — committed `f5a2f875`.
- 2026-07-01 (`.2`, closure): `PGEN-SV-AST-SHAPE-FIDELITY-0010 (SV-AST-SHAPE-FIDELITY.2)` — LATENT-candidate manifest calibration note; closes `.2` + the whole tree — [pending commit].

## Changelog

- 2026-07-01: Tree created; `.1` root-cause established tools-first (`ansi_port_declaration`
  inline-alt-`$1` corruption on typed ANSI ports).
- 2026-07-01: `.2` enumeration DONE (delegated static sweep) — **21 HIGH-confidence candidate
  rule-branches** recorded in the `.2` leaf (bare `$N` over an inline-alt group), + 6 safe
  no-annotation branches. Per-candidate tools-first verify + named-lift fix PENDING (fresh
  session); `.2` stays `in_progress`.
- 2026-07-01: `.1` FIXED + fully verified + lockstepped (named-lift `ansi_port_header`;
  release/schema `1.0.152`/schema `7`; ledger `SV-0014`). During `.1` lockstep discovered
  pre-existing SV-book `schema-versioning.md` drift (intro said "now 3"; timeline missing the
  `1.0.147` 5→6 bump + releases `1.0.148`–`1.0.151`) and `welcome.md` drift (schema "4";
  "early phase" claim) — corrected the intro/version/status + added the schema-`7` & bridging
  schema-`6` rows; opened `.3` to complete the `1.0.148`–`1.0.151` per-release backfill and
  `.2` for the grammar-wide inline-alt-`$N` sweep.
- 2026-07-01: `.2.1` FIXED + fully verified + lockstepped (candidates #19+#20 — the
  `type_declaration_{sv_2017,sv_2023}` br6 forward-typedef `keyword` corruption). Shared named-lift
  `forward_type_keyword` fixes both profiles; release/schema `1.0.153`/schema `8`; ledger `SV-0015`.
  `<invalid_sequence_access>` 3/4→0; corpus 14/14; cert `UNKNOWN=20` unchanged; `ast_shape_contract`
  18/0 (2 new samples); book gate GREEN. `.2` stays `in_progress` — 19 of 21 candidates remain; the
  SV-book `changelog-index.md` `1.0.151`/`1.0.152` gap discovered during `.2.1` lockstep was folded
  into `.3`'s scope.
- 2026-07-01: `.2.2` FIXED + fully verified + lockstepped (candidate #2 — the `base_class_type` head
  inline-alternation-`$1` corruption on a package-scoped base class, `class D extends pkg::B;`). Shared
  named-lift `base_class_type_head` fixes both profiles (both `class_declaration` rules reference the one
  `base_class_type` via `extends`), mirroring the already-correct in-file sibling `class_type_head`;
  release/schema `1.0.154`/schema `9`; ledger `SV-0016`. `<invalid_sequence_access>` 2→0 both profiles
  (`params`/`scope_chain` → `[]`); declared-bare `extends B;` stays clean; corpus 14/14; cert
  `UNKNOWN=20` unchanged (`base_class_type_head` witnessed); `ast_shape_contract` 11/11 (2 new samples);
  book gate GREEN. `.2` stays `in_progress` — **18 of 21 candidates remain** (tools-first probing this
  session also found #5/#6 `scoped_block/data_type_identifier` REACHABLE + corrupt via `C::D::E v;` — a
  shared-named-lift cluster queued next; #1 `class_scope_type` did NOT reproduce a sentinel with common
  repros this session — its head-alt is clean when the winning branch is an un-annotated bare identifier,
  as in `C::D::E`; remains a candidate pending a reachable annotated-branch repro).
- 2026-07-01: `.2.3` FIXED + fully verified + lockstepped (scoped-type-reference **cluster** —
  candidates **#1 `class_scope_type`**, **#5 `scoped_block_type_identifier`**, **#6
  `scoped_data_type_identifier`**). Session #11 tools-first `--parse-dump-ast-pretty` on the single
  ubiquitous repro `module m; C::D::E v; endmodule` surfaced **4** `<invalid_sequence_access>` sentinels
  from TWO nested inline-alt-`$N` corruptions — CORRECTING the `.2.2`-era tentative note above: candidate
  **#1 `class_scope_type` DOES reproduce** (its `head:$1` over a 4-way alt corrupts `params`/`scope_chain`
  when the self-annotated `scoped_class_scope_identifier` branch wins, nested inside the `class_scope` of
  `C::D::E`), alongside #6 `scoped_data_type_identifier` (`scope:$1` over the shared alt
  `( class_scope | non_typedef_package_scope )` corrupts `type`/`dims`). Fixed together via TWO shared
  named-lifts — `class_scope_type_head` (#1) + `scoped_type_scope_prefix` (#5/#6, the shared alt
  grep-proven to occur ONLY at those two byte-identical rules) — the `.1`/`.2.1`/`.2.2` idiom mirroring
  the in-file `class_type_head`. `<invalid_sequence_access>` **4 → 0** both profiles; release/schema
  `1.0.155`/schema `10`; ledger `SV-0017`. Corpus 14/14; cert `total 1307→1309 witness 1286→1288 UNKNOWN=20`
  unchanged (both new rules witnessed; zero newly-unknown); `ast_shape_contract` PASS (4 new samples);
  book gate GREEN; `cargo test --lib` 739/0; clippy source-clean. `.2` stays `in_progress` — **15 of 21
  candidates remain** (fixed: #2, #19, #20, #1, #5, #6); next = `method_call_receiver` #10-13.
- 2026-07-01: `.2.4` (session #12) TOOL-BUILD + classification DONE. Tools-first probing of the
  resume-pointer's "next" cluster (`method_call_receiver` #10-13) revealed the remaining candidates are
  NOT the easy declaration-surface class — they sit in expression/receiver/constraint/lvalue positions
  the general SV grammar PEG-shadows, and the `<invalid_sequence_access>` sentinel is a RUNTIME
  condition (`ast_return_transform.rs:193`, `$N` N≥2 vs a too-short Sequence), so candidates cannot be
  classified statically. Built a GENERAL entry-aware AST-dump capability
  (`parseability_probe --parse-dump-ast[-pretty] --entry-rule RULE`, registry-only via
  `parse_full_from` — no grammar/codegen change) to isolate each rule, then classified all 15 by
  isolation-corruption × canonical-entry reachability. RESULT: **3 REACHABLE-CORRUPT bugs** the natural
  repros entirely missed — **#8 `interface_class_type`** (`class C implements pkg::IC;` → 1), **#14
  `nettype_declaration_sv_2023` `with`-clause** (`nettype logic n with pkg::f;` → 3), **#21
  `class_scoped_call_prefix`** (`pkg::C::foo()` → 2), all the `base_class_type`/`class_scope_type`
  `.2.2`/`.2.3` shape → named-lift fixes queued as `.2.5`/`.2.6`/`.2.7`; **7 LATENT** (calibration
  note); **4 BENIGN**; **1 STALE** (#7, pattern removed). `cargo test --lib` 739/0; clippy exit 0;
  canonical dump byte-identical. `.2` stays `in_progress` — the remaining sweep is now proof-driven:
  3 real fixes + latent calibration, not 15 unknowns.
- 2026-07-01: `.2.5` FIXED + fully verified + lockstepped (candidate #8 — the `interface_class_type`
  head inline-alternation-`$1` corruption on a class implementing a package-scoped interface class,
  `class C implements pkg::IC;`, common in UVM). ONE new un-annotated named rule `interface_class_type_head`
  (the same `{name/head:$1, params:$2}` shape as `base_class_type`/`.2.2`); release/schema `1.0.156`/schema
  `11`; ledger `SV-0018`. `<invalid_sequence_access>` **1 → 0** both profiles (`params` corrupted → clean
  `[]`); corpus 14/14; cert `total 1309→1310 witness 1288→1289 UNKNOWN=20` unchanged
  (`interface_class_type_head` witnessed, ZERO newly-unknown); `ast_shape_contract` PASS (2 new samples);
  book gate GREEN; `cargo test --lib` 739/0; clippy source-clean. `.2` stays `in_progress` — **2 of 3
  REACHABLE-CORRUPT fixes remain** (`.2.6` #14 `nettype_declaration_sv_2023` `with`; `.2.7` #21
  `class_scoped_call_prefix`); 6 candidates now fixed (#2, #19, #20, #1, #5, #6, #8).
- 2026-07-01: `.2.6` FIXED + fully verified + lockstepped (candidate #14 — the nettype `with`-clause
  double-nested inline-alternation-`$N` corruption on `nettype logic n with pkg::f;`, a nettype with a
  package-scoped resolution function). Tools-first found a proven **sv_2017 twin**: BOTH
  `net_type_declaration_sv_2017` (`:3341`) and `nettype_declaration_sv_2023` (`:3390`) br0 corrupt the
  `with_clause` inner scope element (3 `<invalid_sequence_access>` each, both profiles); the br1
  scoped-base forms were already clean. ONE shared un-annotated named rule `nettype_scope_prefix`
  (order `non_typedef_package_scope | class_scope` preserved, distinct from the reversed
  `scoped_type_scope_prefix`) fixes all 4 occurrences; release/schema `1.0.157`/schema `12`; ledger
  `SV-0019`. `<invalid_sequence_access>` **3 → 0** both profiles (br1 stays 0); corpus 14/14; cert
  `total 1310→1311 witness 1289→1290 UNKNOWN=20` unchanged (`nettype_scope_prefix` witnessed, ZERO
  newly-unknown); `ast_shape_contract` PASS (2 new samples); book gate GREEN; `cargo test --lib` 739/0;
  clippy source-clean. `.2` stays `in_progress` — **1 of 3 REACHABLE-CORRUPT fix remains** (`.2.7` #21
  `class_scoped_call_prefix`); 8 candidates now fixed (#2, #19, #20, #1, #5, #6, #8, #14).
- 2026-07-01: `.2.7` FIXED + fully verified + lockstepped (candidate #21 — the `class_scoped_call_prefix`
  head inline-alternation-`$1` corruption on a package-class-scoped static method call, `pkg::C::foo()`,
  the `SV-0013` rule). ONE new un-annotated named rule `class_scoped_call_prefix_head` (the same 4-way
  `{head:$1, params:$2, scope_chain:$4}` shape as `class_scope_type`/`.2.3`); `SV-0013` gated the alt's
  branches but did not lift it — `.2.7` completes that rule. Release/schema `1.0.158`/schema `13`; ledger
  `SV-0020`. `<invalid_sequence_access>` **2 → 0** both profiles (`params`/`scope_chain` corrupted → clean
  `[]`); corpus 14/14; cert `total 1311→1312 witness 1290→1291 UNKNOWN=20` unchanged
  (`class_scoped_call_prefix_head` witnessed, ZERO newly-unknown); `ast_shape_contract` PASS (2 new
  samples); book gate GREEN; `cargo test --lib` 739/0; clippy source-clean. During lockstep also corrected
  a pre-existing SV-book `schema-versioning.md` intro drift (leading "is now `10`" → `13`; `.2.5`/`.2.6`
  updated the enumeration + table rows but not the leading number). **This is the LAST of the three
  `.2.4`-classified REACHABLE-CORRUPT candidates (#8/#14/#21) — the reachable-corrupt sweep is now
  COMPLETE**; 9 of 21 candidates fixed (#2, #19, #20, #1, #5, #6, #8, #14, #21); the remaining 12 are the
  tool-proven LATENT (7, PEG-shadowed) / BENIGN (4) / STALE (1) set from the `.2.4` verdict table. `.2`
  frontier → a latent-calibration manifest note (no bump) + `.3` book-timeline backfill.
- 2026-07-01: `.3` DONE (PURE-DOCS) — SV parser book timeline backfilled, closing the pre-existing drift
  discovered during `.1`. `schema-versioning.md` gained four `6 (unchanged)` per-release rows
  (`1.0.148`–`1.0.151`, ledger `SV-0010`..`SV-0013` — all schema-neutral) + the schema-6 row's
  "pending backfill" note updated to "now backfilled"; `changelog-index.md` gained the missing
  `### 1.0.152` (`SV-0014`, schema 6→7) and `### 1.0.151` (`SV-0013`) entries + the three stale
  "`1.0.151`–`1.0.152` not yet indexed" notes removed. Historical mapping tools-verified from the
  ledger + contract. Book source only (no code/grammar/manifest); `systemverilog_parser_book_gate`
  GREEN (mdbook_build + tracked_html). **The `SV-AST-SHAPE-FIDELITY` tree is now materially complete:**
  `.1` + all `.2.4`-classified reachable-corrupt fixes (`.2.1`/`.2.2`/`.2.3`/`.2.5`/`.2.6`/`.2.7`) + the
  `.2.4` tool-build + `.3` book backfill are DONE; `.2` remains `in_progress` only for the optional
  LATENT-candidate manifest calibration note (no behavior/shape change).
- 2026-07-01: `.2` CLOSED (LATENT-candidate calibration note; `PGEN-SV-AST-SHAPE-FIDELITY-0010`) — the
  inline-alt-`$N` sweep is COMPLETE. Recorded the tool-proven (`.2.4`) 7-LATENT / 4-BENIGN / 1-STALE
  classification of the non-fixed candidates in the shape-contract manifest `calibration_history` so the
  class cannot silently re-drift. Metadata-only (no grammar/codegen/parser/sample change; no release/
  schema/ledger bump); manifest re-validates + `systemverilog_ast_shape_contract` re-run green (1 passed
  / 0 failed) against the generated parser. 9 of 21 candidates fixed (#2/#19/#20/#1/#5/#6/#8/#14/#21);
  the remaining 12 are the LATENT/BENIGN/STALE set. **This CLOSES `.2` AND the entire
  `SV-AST-SHAPE-FIDELITY` tree** — all leaves (`.1`, `.2` + `.2.1`–`.2.7`, `.3`) are now `done`.
