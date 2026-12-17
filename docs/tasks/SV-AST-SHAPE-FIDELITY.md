# SV-AST-SHAPE-FIDELITY: eliminate `<invalid_sequence_access>` AST-shape corruption on REACHABLE SystemVerilog constructs

## Metadata

- Tree ID: `SV-AST-SHAPE-FIDELITY`
- Status: `done` (2026-07-01 session #12 — all leaves closed: `.1`, `.2` + `.2.1`–`.2.7`, `.3`)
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

### `.8` — A comment stands in the tree (`todo`, opened 2026-12-17; written and checked through the interpreter)

- **What.** `initial /* c */ $display("x");` gives `"name": [["/* c */"], "$display"]`, and without the comment `[[], "$display"]`. A rule whose body is `trivia /token/`, with no return annotation, returns both parts. Measured by writing a comment into every space of 60 real files: 12 places, first the name of a system task (1,953 of 2,150), then `packed`, `extends`, `implements`, `with`, `dist`, `soft`, `tagged`, `disable iff`.
- A number with a comment between its parts, `4 /* c */ 'b01`, keeps the comment in its text.
- **Owed:** the token alone at each of them (`-> $2`). That is a new shape for a consumer who reads `name[1]`, so it belongs in the same release as `.6` and `.7`, with one step of the schema.
- **Written 2026-12-17,** with `.9`: 342 token rules return the token alone. Five rules without a template get one, and the expression chain step gets `{op, attributes, operand}`.

### `.9` — Optional parts come with their punctuation (`todo`, opened 2026-12-17; Nexsim wants it, in the same release; written and checked through the interpreter)

- **What.** An optional group without a template of its own is returned as it stands in the text: the arguments of a call are `[{"kind": "lparen"}, …, {"kind": "rparen"}]`, an initial value `[{"kind": "assign"}, …]`, a label `[{"kind": "colon"}, …]`. At least 98 places in 1,300 real files, 7,624 times; the call's arguments (2,261), a named connection's value (1,296) and the bits of a select (1,087) lead.
- **The choice.** Named fields at all of them move many shapes, and the contract documents the present ones. Nexsim, the consumer, has no reader of our trees yet (its answer of 2026-12-17), so the cheapest moment is now.
- **Decided 2026-12-17:** named fields, in the release of `.6` to `.8`. Nexsim asked for it, since nothing of its own reads our trees in any version. Its condition: absent and present but empty stay different, `.port` from `.port()` and `f` from `f()`. Both pairs differ today.
- **The size, counted in the grammar:** 327 groups of several parts are returned as they stand, in 201 rules; 278 of them hold punctuation. Five forms make up 169: `: x` (59), `( x )` (45), `[ x ]` (27), `= x` (20), `, x` (18).
- **The form.** One value behind its punctuation: the field holds the value, or `[]` where the group is absent. Several values: one field for each. A group that may be empty itself gets a rule of its own with a named field, so absent and empty stay apart.
- **It waits for `ENGINE-UNIVERSAL-SERVICES.167`,** which lets a template take one part of an optional group. With that, most of the 278 are an edit of the template and no new rule.
- **Written 2026-12-17.** 340 groups and templates, and 101 rules of their own with named fields: an argument list is `{items}`, a path segment `{name, select}`, a chain step `{op, attributes, operand}`. A group with a lookahead in it holds a place too, so `{<<4{x}}` gave the slice size as `[size, []]`; it is the size now. A rule of the expression that is left-recursive by way of other rules keeps the form the rewriting reads: there `$N::K` is a rule of its own, and the rewriting still removes all four cycles. Until `.167` is compiled, `$N::K` on a group that is not repeated is written as a rule for the interpreter (`emulate`); the grammar that ships has the short form.
- **Checked 2026-12-17 on the interpreter,** 125 rows of the table and real files of at most 4,000 bytes: under `sv_2017` 285 texts (231 read by both, 45 refused by both), under `sv_2023` 245 (196 and 40), under `verilog_2005` 245 (79 and 165). The candidate reads 2 more under each SystemVerilog edition. It refuses 7 that the release reads: the rows of the table that must be refused (`SV-PARSE-STRICT.6`, `.7`, `.8`). In none of the trees stands a punctuation node, a pair of comment and token, or a marker text. Lists inside lists are left at two places, each the standard's own: an argument left out, `f(a,,b)`, is `[]` in its place; and several attribute instances, `(* a *) (* b *)`, are a list of instances, each a list of specifications.

### `.10` — No item, statement or expression says where it stands in the source (`todo`, opened 2026-12-17 from Nexsim's first slice)

- **What.** Only the node of the whole file has a `span`. In the tree of a small testbench, none of the objects below it has one. A front end needs the place of each item for its messages and for a debugger. Nexsim's list calls it blocking (`PGD-06`).
- **What exists.** The way back through the preprocessor: `origin_of_position` takes a byte of the expanded text and names the file and the line. And a design: `PARSE-SOTA.11`, the additive key `_meta` on every typed object, approved by the director and not built.
- **Owed.** The smallest form that serves: a range, start and end byte, on the nodes that a consumer asks for. **Agreed with Nexsim on 2026-12-17:** every module item, declaration, statement, expression, name, literal and instance connection; each port, parameter and declared variable for itself; data types and dimensions; delay and event controls, and each event of a list; each `case` item and generate branch. White space and comments at the ends do not count. If all of it costs too much: items and declarations first, then statements, names, connections, the other expressions. The operator token only if it costs nothing noticeable. The engine's part is neutral, so it belongs to `PARSE-SOTA.11`, and a grammar that does not ask for it keeps its tree and its speed. Size of the tree and time are measured before it is decided.

### `.11` — An expression comes as a flat chain, and the consumer has to know the precedence (`todo`, opened 2026-12-17 from Nexsim's first slice)

- **What.** `errors + q * 2 - 1 << 1` is `first` and four pairs of operator and operand. The contract says so and leaves the grouping to the consumer.
- **Why it should change.** The order is the standard's (1800 Table 11-2), the same for every consumer, so each would write the same table again. `LANG-CAPABILITY-AUDIT` lists a declared table of precedence as a capability that the engine lacks (P2-6, without an owner until now).
- **A wrong grouping that exists today.** `?:` is a node of its own around whole chains, and Table 11-2 puts it above `->` and `<->`. So `a -> b ? c : d` has the condition `a -> b`, and by the table it is `a -> (b ? c : d)`. `a ? b : c -> d` is wrong the same way.
- **Nexsim prefers the parser to do it** (2026-12-17), and does it itself if the measurement says no.
- **Written 2026-12-17** (`rust/target/routed_in_5/g24/sv/ops.py`; `i.ebnf` becomes `j.ebnf`). `expression`, `constant_expression` and the condition of a constraint are left-recursive rules with the levels of Table 11-2. `?:` is a step at its own level, `inside` a step of the relational level. The tree is `{kind: "binary", op, attributes, left, right}`, `{kind: "conditional", predicate: [clauses], attributes, then_expr, else_expr}` and `{kind: "inside", expression, ranges}`. Gone: `expression_base`, `expression_chain_step`, `expression_chain_operand`, `conditional_expression`, `constant_expression_chain_step`, `constant_conditional_tail` and `constraint_condition_step`. Through today's interpreter the steps fold from the left; the levels need the compiled `.168`, and the lint needs `.170`.
- **Owed.** First the cost: a chain is fast because one rule reads it, and 16 nested rules for each operand would not be. The candidate is a chain as it is read today, folded by a table that the grammar declares. **The engine's part is `ENGINE-UNIVERSAL-SERVICES.168`** (opened 2026-12-17): the rule is written as the standard writes it, `e := e op e | e ? e : e | operand`, with its levels declared once, and the engine's chain fold groups the steps. Treating `? x :` as one operator of its own level, right-associative, repairs `a -> b ? c : d` on the way. If the cost is low, it goes into the same release, so the tree of an expression moves once. Until it is there, the contract shows a function that groups a chain (*Grouping a chain*). It was run on 13 expressions, and every operator of the grammar has a rank in it.

### `.12` — An implication in a constraint is returned as an expression with the operator `->` (`todo`, opened 2026-12-17; written and checked through the interpreter)

- **What.** `constraint c { mode == little -> len < 10; }` is the standard's example of an implication (18.5.6, Syntax 18-5). The tree has `expression` with the operator `implies`. With braces, `a -> { b; }`, the same constraint is `implies` with `condition` and `body`. Found by a remark of Nexsim.
- **WHY + WHERE.** In `constraint_expression` the expression stands first, its chain takes the `->` and what follows, and both readings end at the same `;`.
- **Repair.** The implication first, with a condition that ends at the first `->` or `<->`. The old alternative stays behind it, for a condition with `?:` or `<->` before braces. `(a -> b);` and `a <-> b;` stay expressions. 26 rows of constraints: the candidate gives 26 right, the release 12.

### `.13` — Three fields have the wrong name (`todo`, opened 2026-12-17 by reading the tree of Nexsim's first slice; written and checked through the interpreter)

- **What.** `logic [WIDTH-1:0] q;` has `{lo: WIDTH-1, hi: 0}` (read again on release `1.0.255` on 2026-12-18; this sentence first had the two values the other way round). The bounds are in their places: `lo` is the bound on the left and `hi` the one on the right. But the names say low and high, and in `[7:0]`, the usual order, `lo` holds 7. A consumer who trusts the names swaps every vector. The same names stand in part selects (`x[7:0]`), the range of `with [ … ]`, and the slices of a queue, whose kinds are `dollar_hi` and `dollar_lo` for `[a:$]` and `[$:b]`.
- **And two more.** `$fullskew(ref, data, 4, 6)` has `limit_setup: 4, limit_hold: 6`; 31.4.3 names them limit 1, the time the data event may follow the reference, and limit 2, the other way round (Table 31-9). The two tolerance forms of a value range in 2023 have `tol`, and the covergroup ranges `tolerance`.
- **WHY + WHERE.** The templates of `constant_range`, `array_range_expression`, `queue_slice_range_sv_only`, `sv_dollar_fullskew_timing_check` and `value_range_sv_2023`. The standard calls the bounds of a dimension the left and the right bound (20.7, `$left` and `$right`).
- **Repair.** `{left, right}` in all three; the queue's kinds `dollar_right`, `dollar_left`, `dollar_both`; `{limit1, limit2}`; `tolerance` in both places. The ranges of values, `inside {[lo:hi]}`, the cycle delays `##[1:3]` and the bins of a covergroup keep `lo` and `hi`: there the standard says low and high bound (11.4.13).
- **Found by** a census of every template of the candidate whose fields read two parts of the same rule (52 alternatives), each read against the standard.

### `.15` — One text gives two trees under `sv_2017` and `sv_2023` where it means the same (`todo`, opened 2026-12-17; written and checked through the interpreter)

- **Found by a metamorphic check:** the same text under both editions, the two trees compared. Of 157 texts that both read (60 real files and the table of readings), 63 came back as different trees, at 19 places. Under `sv_2023` the type of `typedef int T; T x;` stood two levels deeper; `x++;` was a statement of its own under 2017 and a blocking assignment under 2023; `parameter type T` was `{kind: "type", items}` under one and `{kind: "type_parameter", body: {forward_type, items}}` under the other.
- **WHY.** 90 rules have a form for each edition, and each form wrote its own template. 73 pairs differ in the grammar; read as shapes, kind and field names, 24 differ for one and the same construct (`shapes2.py`, a census over the pairs).
- **Repair, the form of 2023 where both say the same:** a field that one edition does not have is `[]` in the other (`dynamic_override`, `final_specifier` and `lifetime` of a class, `select` of a call and of an event trigger, `call` of a constraint primary); a kind that one edition did not write is written (`single`, `value`, `expression`, `with_data_source`, `data`); one construct gets one name (`nettype`, `nettype_id`, `interface` for the instance or port of an interface type, `elaboration_severity`, a type parameter `{kind: "type", forward_type, items}`, `const ref` `{kind: "ref", const_keyword, static_keyword}`, `union tagged` `{kind: "union", modifier}`); `x++;` is a blocking assignment in both; a type where 2023 also allows an incomplete class type is the type itself; `@x` is `{kind: "event", body}` in both. 2023's `dynamic_override_specifiers` read nothing as an object with two empty fields; it needs one of its parts now, so an absent one is `[]`.
- **What stays different is a construct of one edition:** a triple-quoted string, `$` in a range of values, `@*` read through `clocking_event`, `covergroup extends`. Under `verilog_2005` the trees differ where the language differs: `this.x` is a hierarchical name there, since `this` is no keyword.
- **To be a gate:** the comparison runs over the table of readings and real files for each release (`.4`).

### `.14` — Nodes that say nothing: the edition in which a rule was written, and a `body` around a node of its own (`todo`, opened 2026-12-17; written and checked through the interpreter)

- **What.** 78 rules choose between a form of 2017 and a form of 2023 and return `{kind: "sv_2017", body: …}`. In the tree of a counter, one object in eight is such a node; a consumer steps through it at every primary. The same text gives `sv_2017` under one edition and `sv_2023` under the other, and the tree of a Verilog file says `sv_2017` too.
- **Why it goes.** The caller chose the edition, so the node tells nothing. It makes the trees of one text differ between editions where the text means the same.
- **Repair.** These rules return what they read (`-> $1`), 159 templates, and the two places where a `net_declaration` held the tag inside.
- **The same kind of node, without a name:** 91 rules of one alternative wrap one reference as `{body: $1}`, an object with no `kind` and no other field: `limit: {body: <expression>}`, `attr_name`, which wraps an identifier twice, and 23 rules that only choose the form of one edition (`range_list := range_list_sv_2023 -> {body: $1}`). They return what they read now. A name keeps its object, `{body: "clk"}`, since a name needs a place for its source range (`.10`).

### `.16` — Around `?:`, `matches` and `&&&`: three texts of the standard refused, one read wrong, one accepted that the standard refuses (`todo`, opened 2026-12-17 while writing the expression rules of `.11`)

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

### `.17` — A port written as a bare name in an ANSI list is called a variable or a net; it takes all from the port before it (`todo`, opened 2026-12-17; written and checked through the interpreter)

- **What.** `module test(input wire load, in, output reg out1, out2);`: `in` and `out2` are returned as `{kind: "variable", header: []}` under `sv_2017` and `sv_2023`. Under `verilog_2005` they are `{kind: "net_or_interface"}` with an empty header. 23.2.2.3: "If the direction, port kind and data type are all omitted, then they shall be inherited from the previous port"; unpacked dimensions are not inherited. In Verilog-2005 the name is one more name of the declaration before it.
- **And the `=` of a default in Verilog-2005.** `module m(output reg a = 1, b = 0);` gives `a` the default `<expression>` and `b` the default `[{kind: "assign"}, <expression>]` (`ansi_port_default_governed_v2005 -> [$1, $2]`, also in the released grammar).
- **Repair, written** (`rust/target/routed_in_5/g24/sv/inherit.py`, after `twin.py`: `h.ebnf` becomes `i.ebnf`): such a port is `{kind: "inherited", name, dims, default}` in every edition, and it is tried first, so it wins the tie with a header that reads nothing. The two header forms then need their header. The default of Verilog-2005 is the value.
- **And five texts that 1364-2005 forbids, accepted under `verilog_2005`** (release `1.0.255` and candidate alike, found 2026-12-17 by the three-edition comparison): `module m(wire x, y);`, `module m([3:0] x, y);`, `module m(signed x, y);`, `module m(input a, wire b);` and `module m(input a, signed [3:0] b);` (the second and third found 2026-12-18 by the verdicts on the candidate). Each port declaration of 1364-2005 opens with its direction (A.1.3, `input_declaration ::= input [ net_type ] [ signed ] [ range ] list_of_port_identifiers`), and a name after it belongs to its list without a type of its own. The form `ansi_net_port_header_none_v2005` let such a name carry a net type, signing and range. `inherit.py` removes it, so the name stands alone, and the five are refused. `input a, b`, `output reg a, b = 1` and `input wire load, in, …` are read as before; `output a, b = 1` stays refused, since an output net takes no initial value. SystemVerilog allows all three (23.2.2.3, `module mh0 (wire x);`) and keeps reading them.
- **Checked:** the three editions give the same tree for `not_a_latch1.v`. The 15 examples of 23.2.2.3 and two more (`input a, b = 1, output reg c, d [3:0]`, `ref int q[$], r[$]`) get the same verdicts as `1.0.255`. Lint is clean, and the left-recursion pass eliminates the same 4 rules.

### `.18` — The kind of an ANSI port names the form of the grammar that read it, not what the port is (`todo`, opened 2026-12-17)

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
  - **The signing and the packed dimensions of an implicit type**, and **the modport of an interface header** (`bus.master m`): both are in the tree already (`{kind: "implicit", body: {signing, dims}}`, `modport`). Their source ranges are `.10`, which is not in this release.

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
