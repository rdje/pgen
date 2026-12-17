# MEMO-STORE-SOUNDNESS — close the memoization × semantic-store composition gap on the FAILURE side (F1)

- Tree ID: `MEMO-STORE-SOUNDNESS`
- Status: `active` (created 2026-07-06, session #47, spawned by `SEM-FINDINGS` — director directive
  2026-07-06; this tree owns finding **F1**). **F1 soundness CLOSED** (`.1` evidence + `.2` fix,
  session #49); the optional `.3` perf-headroom leaf remains.
  ⚠️ **REOPENED 2026-12-08 by `.4`**: a result that depends on the store and is reached through a
  memo hit is cached without its stamp. Three forms on the interpreter (a wrong value, an invalid
  text accepted, a valid text refused), the two verdicts on a generated parser too (2026-12-16);
  no file of the VHDL and preprocessor corpora meets one, nor a sample of SystemVerilog. `.5` and `.6`, opened 2026-12-16, are two more defects of the same memo.

## 1. The finding (tool-established, PARSE-HARNESS.6.2 session #47)

The split packrat memo's **failure cache is store-blind**: `memo_fail` is keyed `(rule_id, position)`
only (`memoized_call`, codegen template @`ast_based_generator.rs:6440`, PARSE-TERMINATION.6). A rule
whose body failure was CAUSED by the semantic-store state gets that failure cached; a retry at the
same position after the store changed replays the stale failure:

- MEASURED (`sem_memo_wrapper`, the differential pin): `program := wrap "?" | en wrap "!"`,
  `wrap := gated` (wrap UNANNOTATED), `gated` post-gated on `has_fact(g, "on")`, `en := "on"?`
  (zero-width emitter). On `"go!"`: branch 1 — `gated`'s gate rejects → `wrap`'s BODY fails →
  `memo_fail[(wrap, 0)]`; branch 2 — `en` emits the fact zero-width, `wrap` retries at position 0 →
  **stale failure replayed → REJECT**, where fresh evaluation would ACCEPT. Valid input rejected =
  a soundness defect.
- The design is otherwise CORRECT where it was aimed: the rule transaction WRAPS the memo, so an
  ANNOTATED rule's own gates/effects are never cached (`sem_memo_gate_retry` pins the sound side —
  a memo hit re-evaluates the rule's own gates fresh; the success side replays semantic deltas,
  `.b.6.2.36.4`). The gap is the COMPOSED failure cached one level up, in an unannotated ancestor.
- ✅ SIBLING GAP **CONFIRMED** (success side, `.1` 2026-07-06 session #49 — probe
  `measure_memo_success_side_staleness`, `parse_harness_semantic_suite.rs::measurement`): a memo-HIT
  replays the cached BODY, whose **nested tournament choices were made under the OLD store** — gates
  re-evaluate fresh, but body CONTENT is store-frozen. Measured on BOTH observables, BOTH
  implementations (interpreter = oracle, i.e. the mirror is faithful to the defect):
  - **verdict-observable** (`probe_memo_success_verdict`: gated `wide:="gox"` vs `narrow:="go"` under
    unannotated `pick`): `"gox!"` → `accepted=false` on oracle AND interpreter — the stale narrow win
    (end 2) misaligns `"!"`, where fresh evaluation picks `wide` (gate passes post-emission) and
    ACCEPTs. Controls: `"go?"` accepts store-free; `"ongo!"` accepts at a fresh position; `"gox?"`
    both-rejects.
  - **AST-observable** (`probe_memo_success_ast`: equal-length `special/normal` with shaped `kind`
    markers): `"go!"` → ACCEPT with stale `normal_pick` on both sides, where fresh evaluation shapes
    `special_pick`; control `"ongo!"` (fresh position) correctly shapes `special_pick`, proving the
    gate steers the tournament when no stale entry interferes.
  - **`.1` ADJUDICATION: tainted SUCCESSES must be excluded from the memo too** — the success-side
    delta-replay + fresh-gates design provably does NOT cover nested tournament content (it can flip
    the verdict via a stale end-position AND the tree at equal length).

## 2. The elegant fix (design; confirm scope in `.1`, implement in `.2`)

**Taint-gated memo participation** (engine tier — the defect lives in the `memoized_call` template;
no lower tier can see it):

- Track "this body consulted the store": a monotonically-increasing **predicate-evaluation counter**
  on `SemanticRuntimeState` (bumped in `evaluate_predicate`/`evaluate_content_aware_predicate`);
  `memoized_call` snapshots it before the body and compares after. If the body (transitively)
  evaluated ≥1 predicate, the attempt is **store-tainted**.
- ⚠️ **DESIGN PIVOT (`.2` implementation, tool-forced): tainted outcomes are NOT excluded — they are
  EPOCH-STAMPED and VALIDATED.** The original exclusion thesis ("failures are the ~81-85%
  pure-structural majority, so excluding the tainted minority is cheap") was REFUTED by measurement:
  entry counts ≠ attempt counts. With exclusion implemented, SV `scr1_core_top` went **1484 ms →
  173 580 ms (117×)** (`/usr/bin/time`, debug probe, same preprocessed input) and the shape-contract
  gate crawled to ~2.9 h — SV evaluates predicates on virtually every identifier path, so exclusion
  guts packrat protection exactly where it tames PEG backtracking. Refined design (implemented):
  - `SemanticRuntimeState` gains a **store write epoch** (`write_epoch: u64`) bumped by every
    observable MUTATION — `emit_fact`, `push_fact_record`, `open_scope`, `close_scope` (real pops),
    non-empty `apply_delta`, and `rollback_to_named` only when it actually discards facts/arena
    nodes or restores a different active chain. Pure queries never bump it, so write-stable regions
    (where backtracking storms live) keep a constant epoch.
  - tainted FAILURE → cached in a separate `memo_fail_tainted: FxHashMap<key, epoch>` (the lean
    pure set stays payload-free); replayable only while the epoch is unchanged; EVICTED + honestly
    re-parsed once the store moves.
  - tainted SUCCESS → cached in `MemoEntry` with `tainted_at_epoch: Option<u64>`; same
    validate-on-hit / evict-when-stale rule.
  - SOUNDNESS: predicates are pure functions of (position-determined args, store); an unchanged
    write epoch means every predicate the cached body evaluated would answer identically today —
    replay is sound. Every `sem_memo_*` staleness shape involves a store WRITE between the attempts
    (the zero-width emitter, or an enclosing rollback that discards facts), which bumps the epoch
    and evicts — so staleness remains impossible while the memo keeps protecting.
  - Why not "epoch in the memo KEY" (the §2-rejected alternative — still rejected): a keyed epoch
    strands every entry on each write for retrieval forever; validation instead keeps pure entries
    valid across writes and tainted entries valid within write-stable regions, self-healing by
    eviction.
- **`.1` hook-point + mechanics audit (tool-established, session #49):**
  - ALL predicate evaluation funnels through `evaluate_predicate` (`semantic_runtime.rs:2032`):
    PRE via `evaluate_directive_predicate` (`:2379` → `:2387`; codegen `:1768`/interp `:618`);
    POST + BRANCH via `evaluate_content_aware_predicate` (`:2356`, delegating at `:2377`; codegen
    `:1890`+`:3328`/interp `:661`+`:1858`); composed `@predicate_def`s via the default arm
    (`:2227` → `evaluate_composed_predicate` → `eval_primitive_call_as_bool` `:2337` → back into
    `evaluate_predicate` `:2353` — within the outer call's dynamic extent either way).
  - `content_kind_is` is the ONE content-only arm that short-circuits in
    `evaluate_content_aware_predicate` without reaching `evaluate_predicate` — it reads parse
    content, not the store, and content is memo-key-covered ⇒ **exempting it from taint is sound**
    (decide in `.2`: single hook in `evaluate_predicate` + documented exemption, vs conservative
    dual-hook).
  - Both evaluators take **`&self`** ⇒ the counter must be interior-mutable (`Cell<u64>` beside
    `counters: SemanticStoreCounters`, `semantic_runtime.rs:1232` — `Cell<u64>` keeps the state's
    `Clone`/`PartialEq`/`Debug` derives).
  - **Monotonicity across speculation holds by construction**: `rollback_to_named` (`:1721`) is
    TRUNCATION-based (facts/scope-arena lengths) and never touches `counters`; the rule
    transaction's `mem::take` window MOVES the state (no clone — PARSE-TERMINATION.3.1 removed the
    clone-restore; pinned by the `:9072` no-`original_semantic_runtime_state.clone()` codegen test)
    and only starts AFTER the body returns, so `memoized_call`'s before/after counter reads always
    see the live state.
  - A rule's OWN gates evaluate OUTSIDE its `memoized_call` (pre before `f`, post/branch in the
    take-window after `f`) ⇒ they never taint the rule's own memo entry — exactly right, since the
    transaction re-evaluates them fresh on every hit. Nested rules' whole transactions run inside
    the outer body ⇒ they taint the outer entry — exactly the `sem_memo_wrapper` shape.
  - `stimuli_generator.rs:11536` also calls `evaluate_predicate` (generation side) — bumps are
    harmless there (no memo participates).
- WHY this tier/shape: PARSE-TERMINATION.6's own numbers say failures are the ~81% majority and
  overwhelmingly pure-structural — excluding the store-tainted minority restores soundness at
  negligible perf cost. **REJECTED alternative:** a store-epoch in the memo key — SV emits facts
  constantly, so the epoch churns and the memo collapses on the biggest grammar (a perf regression
  where the memo matters most).
- **The interpreter's mirrored `memoized_call` gets the IDENTICAL fix in the same commit** (this is
  the one SEM-FINDINGS fix where parity is NOT automatic — the memo is a mirrored template, not a
  shared function); `parse_harness_semantic_gate` re-run proves the two stay byte-identical.
- Suite re-anchor (deliberate, documented): `sem_memo_wrapper`'s stale-REJECT pin (`"go!"` false)
  flips to the sound ACCEPT; `sem_memo_gate_retry` must stay CLEAN unchanged. Additionally (per
  `.1`): promote the two success-side probe grammars (`probe_memo_success_verdict` /
  `probe_memo_success_ast`) into `SEMANTIC_CASES` with SOUND anchors (`"gox!"` ACCEPT;
  `"go!"` → `special_pick`) — the success-side staleness gets a permanent differential pin, not
  just a scouting probe.

## 3. Verification battery (leaf `.2`)

Full engine-change battery: `parse_harness_semantic_gate` (re-anchored) + `parse_harness_equivalence_gate`
(11 CERTIFIED byte-identical — expected UNCHANGED: no shipped grammar exhibits the wrapper-staleness
shape on the gate corpus; any change is investigated, not waved through) + `parse_harness_combinator_gate`
+ SV cert union gate seeds 0/7/42 + external corpus 14/14 + `ast_shape_contract` + clippy +
`mdbook_docs_gate`. **Perf evidence required:** `PGEN_REPORT_MEMO_STATS=1` before/after on the SV
external corpus (hit-rate + wall-clock) — the fix must NOT materially regress SV parse performance
(the taint-exclusion thesis, measured). SV release bump only if SV-observable behavior changes
(expected NO — verify).

## 4. Leaves

- `.1` — **EVIDENCE: success-side staleness probe + taint-counter design check — `done`
  (2026-07-06, session #49, `PGEN-MEMO-STORE-SOUNDNESS-0001`).** (a) Author the success-side isolating grammar (nested tournament choice depends on
  the store; same-position re-parse after a zero-width store change; does the oracle replay a stale
  AST?) and measure via the `.6.2` suite driver (`--ignored` probe). (b) Confirm the
  predicate-counter hook points (`evaluate_predicate` / `evaluate_content_aware_predicate` — both
  sides of the dispatch incl. composed `@predicate_def`s). (c) `PGEN_REPORT_MEMO_STATS` BASELINE on
  the SV external corpus (the before-number `.2` must match against). NO code (the probe is
  test-only scouting, allowed as measurement).

  **Outcome (session #49, 2026-07-06):** (a) DONE — success-side staleness CONFIRMED on both
  observables × both implementations (§1); adjudication: tainted successes excluded too. (b) DONE —
  full hook-point + monotonicity audit recorded in §2. (c) DONE — baseline below.

  ### (c) `PGEN_REPORT_MEMO_STATS=1` SV external-corpus BASELINE (the before-numbers `.2` must match)
  Protocol (re-runnable oracle): `PGEN_REPORT_MEMO_STATS=1 make -C rust SHELL=/bin/bash
  sv_external_corpus_triage_gate` — 14/14 parse-pass; aggregates `parse_total_ms=398455`,
  `parse_max_ms=190958` (same-day plain run: `388418`/`186825` ⇒ stats overhead ≈2.6%, so `.2`
  before/after comparisons should use stats-on runs on both sides). Main-parse per case
  (`parse_full_ms`; memo `ok+fail` end-state entry counts from the `=== MEMO STATS` block —
  NOTE: the stats surface reports END-STATE entry counts, not hit rates; wall-clock is the perf
  signal, entry counts measure memo participation):

  | case (profile) | parse_full_ms | memo ok | memo fail | fail share |
  |---|---|---|---|---|
  | uvm_pkg (2017) | 190958 | 4,376,930 | 21,836,980 | 83.3% |
  | uvm_pkg (2023) | 190723 | 4,389,865 | 21,905,854 | 83.3% |
  | uvm_compat_pkg (2017) | 3307 | 78,032 | 400,384 | 83.7% |
  | uvm_compat_pkg (2023) | 3293 | 78,094 | 401,169 | 83.7% |
  | scr1_core_top (2017) | 1484 | 47,376 | 274,594 | 85.3% |
  | scr1_core_top (2023) | 1502 | 47,417 | 276,372 | 85.4% |
  | scr1_top_ahb (2017) | 735 | 24,509 | 124,009 | 83.5% |
  | scr1_top_ahb (2023) | 742 | 24,517 | 124,398 | 83.5% |
  | friscv_rv32i_core (2017) | 1770 | 54,633 | 281,050 | 83.7% |
  | friscv_rv32i_core (2023) | 1761 | 54,633 | 281,563 | 83.8% |
  | friscv_pipeline (2017) | 235 | 4,868 | 26,090 | 84.3% |
  | friscv_pipeline (2023) | 235 | 4,870 | 26,191 | 84.3% |
  | veer_el2_lsu (2017) | 847 | 25,405 | 138,263 | 84.5% |
  | veer_el2_lsu (2023) | 863 | 25,405 | 138,373 | 84.5% |

  (uvm_compat's bootstrap parse re-parses uvm_pkg — its stats block matches the uvm_pkg row.)
  Failures are 83–85% of memo entries on EVERY case — the PARSE-TERMINATION.6 "failures are the
  ~81% majority" thesis re-measured at corpus scale, which is the perf premise of the `.2`
  taint-exclusion design (excluding the store-tainted minority must not materially move these
  wall-clocks).

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — probe `measure_memo_success_side_staleness` (`cargo test --features
    "generated_parsers ebnf_dual_run" --lib
    parse_harness_semantic_suite::measurement::measure_memo_success_side_staleness -- --ignored
    --nocapture`): `verdict-observable staleness: oracle=CONFIRMED (stale REJECT of "gox!")
    interp=CONFIRMED` + `AST-observable staleness: oracle=CONFIRMED (stale normal_pick on "go!")
    interp=CONFIRMED` — the §1 suspected success-side gap is real.
  - [x] **ROOT CAUSE (WHY + WHERE)** — the memo success map is keyed `(rule_id, position)` only and
    a hit replays the cached node + delta (`ast_based_generator.rs:6462-6499` codegen template;
    interpreter mirror `parse_harness_interpreter.rs:716-726`): body content frozen under the
    first-evaluation store. Verbatim probe output (the WHY+WHERE lines):
    `"gox!" interp[accepted=false furthest_position=0 kind=-] oracle[accepted=false
    furthest_position=0 kind=-]` (the stale narrow replay — `furthest_position=0` because the memo
    backtrack reports the stale key position, another staleness tell) and `"go!"
    interp[accepted=true furthest_position=0 kind=normal_pick] oracle[accepted=true
    furthest_position=0 kind=normal_pick]` (stale tree). Probe controls isolate the mechanism:
    fresh-position `"ongo!"` (`accepted=true furthest_position=2 kind=special_pick`) and store-free
    `"go?"` behave correctly; ONLY the same-position post-store-change retry replays stale content.
  - [x] **FIX** — evidence-only leaf: the minimal change is the `--ignored` scouting probe itself
    (tooling/measurement tier — no parser behavior touched). The engine fix is `.2` (design §2,
    now scope-complete: tainted failures AND successes excluded).
  - [x] **ADDRESSED (verified)** — the §1 SUSPECTED sibling gap is now MEASURED: before = suspected
    / unpinned; after = CONFIRMED on 2 observables × 2 implementations with fresh-position +
    store-free controls green (probe output above, deterministic curated inputs).
  - [x] **NO REGRESSION** — probe is `#[ignore]` test-only; `make -C rust SHELL=/bin/bash
    parse_harness_semantic_gate` re-run GREEN (20/20 CLEAN, byte-identical) after the edit; the SV
    external-corpus triage gate re-run 14/14 parse-pass (the (c) baseline run below IS the oracle
    re-run).
  - [x] **LOCKSTEP** — parser behavior unchanged (measurement only) ⇒ book/contract/ledger N/A this
    leaf; the memo × store contract documentation lands with the `.2` fix. Tree §1/§2 updated
    same-commit (this file).
- `.2` — **FIX: taint-gated memo participation (codegen template + interpreter mirror, same commit)
  — `done` (session #49, `PGEN-MEMO-STORE-SOUNDNESS-0002`).** The §2 fix (as PIVOTED: epoch-stamped VALIDATION, not exclusion)
  + regen + the §3 battery + perf before/after + the enforced acceptance checklist + book/spec
  lockstep (the memo × store contract becomes documented behavior).

  **Implementation record (session #49):**
  - Shared runtime (`semantic_runtime.rs`): `SemanticStoreCounters.predicate_evaluations`
    (`Cell<u64>`, bumped at `evaluate_predicate` entry — the single choke point; `content_kind_is`
    deliberately exempt, documented) + `SemanticRuntimeState.write_epoch` (bumped by real mutations
    only: `emit_fact`, `push_fact_record`, `open_scope`, `close_scope` pops, non-empty
    `apply_delta`, discarding `rollback_to_named`) + accessors.
  - Codegen template (`ast_based_generator.rs::memoized_call`): taint snapshot/compare around the
    body; tainted successes stamped `MemoEntry.tainted_at_epoch`; tainted failures in the new
    `memo_fail_tainted: FxHashMap<key, epoch>`; validate-on-hit + evict-when-stale on BOTH sides;
    `report_memo_stats` reports the taint split. Shared `MemoEntry` (mod.rs) gained
    `tainted_at_epoch: Option<u64>`. Rendered-template pin test extended (6 taint assertions).
  - Interpreter mirror (`parse_harness_interpreter.rs::memoized_call` + `InterpMemoEntry` +
    `memo_fail_tainted`): the IDENTICAL logic, same commit.
  - Suite: `sem_memo_wrapper` re-anchored to the sound ACCEPT (`"go!"` false→true, both pins
    recorded); NEW construct `MemoSuccessStaleness` + promoted cases `sem_memo_success_verdict`
    (sound `("gox!", true)`) and `sem_memo_success_ast` — 22 cases total.
  - Full-parser regen via the cold-start bootstrap path (stale `generated/*` construct the old
    `MemoEntry`; `generated/ebnf.rs` re-seeded, annotation parsers via bootstrap mode, then the
    focus chain; all 11 generated artifacts carry the taint template).

  ### Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `.1`'s probe (CONFIRMED×4: stale verdict-flip `"gox!"`
    `accepted=false furthest_position=0` + stale `normal_pick` tree, oracle AND interpreter) + the
    `sem_memo_wrapper` stale-REJECT pin from session #47.
  - [x] **ROOT CAUSE (WHY + WHERE)** — the store-blind `(rule, position)` memo key replays
    store-dependent outcomes across store changes: `memoized_call` codegen template
    (`ast_based_generator.rs`, pre-fix :6437-6550) + interpreter mirror (`:707-749`); `.1`'s
    hook-point audit (§2) names every predicate path that composes the staleness.
  - [x] **FIX** — engine tier (the defect lives in the `memoized_call` template; no lower tier can
    see it — fix-hierarchy justification in `SEM-FINDINGS` §1 F1): taint-tracked, EPOCH-VALIDATED
    memo participation on both implementations, as recorded above. The first-cut taint-EXCLUSION
    design was implemented, MEASURED at 117× slower on SV (`scr1_core_top` 1484 ms → 173 580 ms),
    and replaced by the validation design in the same leaf — the perf gate did its job (§2 pivot).
  - [x] **ADDRESSED (verified)** — probe re-run post-fix: **ABSENT×4** (was CONFIRMED×4) on oracle
    AND interpreter; `sem_memo_wrapper` `"go!"` REJECT→ACCEPT differentially CLEAN; the two new
    success-side cases CLEAN — `parse_harness_semantic_gate` **22/22 CLEAN, 2/2 tests**.
  - [x] **NO REGRESSION** — `parse_harness_semantic_gate` 22/22 CLEAN 2/2; `parse_harness_combinator_gate`
    16/16 2/2; `parse_harness_equivalence_gate` 4/4 — all **11 CERTIFIED grammars byte-identical**;
    `ast_shape_contract_gate` 18/18; `sv_cert_recognized_union_gate` GREEN seeds 0/7/42
    (`recognized_basis_green: true`, canonical UNKNOWN=12, union UNKNOWN=1 residual
    `context_member_method_call`, `unmet_criteria_json: []` — byte-identical pins);
    `verilog_2005_conformance_gate` GREEN (cert `1115/328/773/14` byte-identical, matrix 240/0,
    orphans 0); SV external corpus **14/14**; codegen units 67/67 (incl. 6 new taint template pins);
    semantic_runtime 98/98; interpreter 7/7; `clippy_on_rust_change` strict-source GREEN (generated
    stage: the pre-existing 178 `eq_op`, non-strict by design); `mdbook_docs_gate` GREEN.
  - [x] **PERF (the §3 required before→after, stats-on both sides)** — corpus totals
    `parse_total_ms` 398 455 → **459 851 (+15.4%)**, max (uvm) 190 958 → **219 277 (+14.8%)**;
    per-case: uvm +14.8%, uvm_compat +11-13%, scr1 +26-30%, friscv_rv32i +27%, veer +15-19%,
    friscv_pipeline 235 → 955 ms (**4.1×** — the outlier: a small declaration-dense file where
    global-epoch eviction thrashes). END-STATE memo entry counts are IDENTICAL to baseline on every
    case (uvm: 4 376 930 ok + 21 836 980 fail — of which 884 785 / 919 419 now carry taint stamps);
    the cost is validated-eviction re-parsing + 1-2 extra hash probes per memoized_call.
    ADJUDICATION (correctness-before-speed, [[feedback_correctness_before_speed]]): the price of
    soundness, accepted; the documented optimization headroom (single-probe hit path; finer-grained
    epoch scoping to stop cross-region eviction) is leaf `.3`.
  - [x] **LOCKSTEP** — book *Parse Harness* chapter (suite table 22 rows + the taint-validation
    grammar-author fact + mirror description + 117× exclusion history), `TOOLBOX.md` §1.8,
    `PARSE-HARNESS.md` §21 live-spec note, this tree (§1/§2 pivot/§4), SV integration contract
    current-state note; MEMORY/CHANGES/DEVELOPMENT_NOTES/TASK_TREE.md same-commit.
  - **RELEASE/LEDGER ADJUDICATION: NO SV release bump (stays `1.0.167`/schema `16`), NO ledger
    row** — every locked SV surface is byte-identical (cert all profiles at seeds 0/7/42, matrix
    240/0, shapes 18/18, corpus verdicts 14/14) and no SV-level staleness flip is demonstrated (the
    class was proven on isolating grammars; no SV reproducer exists). Per the
    `BRANCH-PREDICATE-LOCALITY.2` / SV-0026/SV-0028 precedent the version tracks the OBSERVABLE
    contract; the engine-level soundness record lives here + CHANGES + the book, and the contract
    carries a current-state marker (incl. the wall-clock note for big-file consumers).

- `.3` — **OPTIONAL PERF: memo taint-validation headroom — `not-started`.** The `.2` after-table
  accepts +15% (uvm) / 4.1× (friscv_pipeline outlier) as the price of soundness under
  correctness-before-speed. This leaf owns the measured optimization pass: (a) single-probe
  success-hit path (fold the staleness check into one `memo.get`); (b) finer-grained epoch scoping
  so an unrelated store write does not evict every tainted entry (candidates: per-fact-kind epochs,
  or an eviction-on-next-hit generation scheme); (c) re-run the stats-on corpus and re-lock the
  table. Perf-gated like `.2`; soundness pins (probe ABSENT×4 + the 22-case suite) must stay green.
  Since 2026-12-08 it comes after `.4`, whose repair changes which entries carry a stamp.

- `.4` — **DEFECT: a result that depends on the store, reached through a memo hit, is cached
  without its stamp — `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`, regex `1.1.121`) (found 2026-12-08, recorded by `PGEN-REGEX-PCRE2-0082`; evidence
  `docs/tasks/artifacts/memo_store_soundness/hit_taint/`).** It reopens the soundness that `.2`
  closed. Owner: the PGEN agent.
  - **WHAT.** `.2` learns that a rule's body asked the store from one counter: the number of
    predicates evaluated while the body ran. A body that reaches a store-dependent rule through a
    memo HIT evaluates no predicate, because the hit answers before any predicate runs. The counter
    does not move, and the caller's own result is cached as if it did not depend on the store: a
    success without `tainted_at_epoch`, a failure in the plain `memo_fail`, which is asked first
    and never evicted. §2 above says "if the body (transitively) evaluated ≥1 predicate": a hit
    cuts that chain, the predicates were evaluated when the entry was made. The book's *Parse
    Harness* chapter says "predicate evaluation is the store's ONLY read path into parsing, so the
    counter is a complete store-dependence signal": a hit of a stamped entry is a second read path.
  - **THE SHAPE THAT SHOWS IT.** A rule `mid` whose result depends on the store is read at a
    position (say inside a lookahead); a rule `mid2 = mid` is read at the same position while the
    store has not moved; then the store changes (an alternative is taken back, or a fact is
    recorded) and `mid2` is asked again at that position. `mid` is read again, correctly. `mid2`
    answers from its entry without a stamp.
  - **MEASURED, three forms, each beside a control that differs in one rule** (six grammars of
    about twenty rules, in the evidence directory with the commands):

    | Grammar | Text | Right answer | Returned |
    | --- | --- | --- | --- |
    | `value.ebnf` | `a` | the second alternative, value `OFF` | the second alternative, value `ON`: a wrong tree |
    | `verdict.ebnf` | `ab` | refused (the language is `a` and `ab!`) | accepted |
    | `failure.ebnf` | `a` | accepted | refused |

    Each control (`value_control.ebnf`, `verdict_control.ebnf`, `failure_control.ebnf`), where no
    rule stands between, returns the right answer.
  - **WHERE.** `rust/src/parse_harness_interpreter.rs`, `memoized_call`: the hit branch returns the
    entry and leaves `predicate_evaluations()` as it was; the caller then computes
    `memo_store_tainted` from that counter alone. The code generator's template
    (`rust/src/ast_pipeline/ast_based_generator.rs`, the generated `memoized_call`) holds the same
    logic. **That second place is read in the source, not measured.** ➕ Measured 2026-12-16: `value.ebnf`,
    `verdict.ebnf` and `failure.ebnf` answer right on a generated parser, which gives no memo to a rule that is neither recursive
    nor carries a directive; with `mid` and `mid2` recursive (`verdict_recursive.ebnf`,
    `failure_recursive.ebnf`) the generated parser answers wrong as the interpreter does. Step 1 is done.
  - **ON WHAT IT WAS MEASURED.** The interpreter only, on two builds with the same answers:
    `rust/target/routed_in_5/g5/bin/ast_pipeline_r116` (built 2026-12-07 16:09 UTC, after the last
    change to `rust/src`) and the pinned build of 2026-11-22. **No generated parser was run**: that
    needs a compile, and the host was not mine on that day.
  - **WHY `.2`'S BATTERY DID NOT SEE IT.** Its 22 cases reach the store-gated rule by a fresh
    evaluation each time. None reads it through a hit of a stamped entry and asks the caller again
    after the store moved.
  - **EXPOSURE OF THE RELEASED PARSERS: NOT MEASURED.** Every released grammar that uses facts or
    scopes may hold the shape. No released parser has been shown to return a wrong result. It was
    met on a regex CANDIDATE grammar (`REGEX-PCRE2-FIDELITY`, `ROUTED-IN-5`), which read a nested
    class twice at one position under two facts; that candidate was replaced by one that reads no
    fact there, so the regex release does not wait for this leaf.
  - **STEPS.**
    1. Run the six grammars on a GENERATED parser (the parse-harness differential driver), to turn
       the reading of the template into a measurement.
    2. Count the exposure with an instrumented build: per parse, the entries inserted without a
       stamp whose body received a valid hit of a stamped entry, and the later hits of those
       entries at another write epoch. Over the SystemVerilog external corpus, the preprocessor
       bank, the VHDL corpus and the regex oracle. A count above zero on a released grammar opens
       a ledger entry for that family the same day: an unstamped entry was answered under another
       store, whether or not the answer happens to be the right one, and the entry says which.
    3. Repair, both implementations in one commit: a valid hit of a stamped entry (success or
       failure) counts as store-dependence for the rule whose body received it, by a counter of
       its own beside `predicate_evaluations` so that the statistics that read that counter keep
       their meaning. About two lines per implementation.
    4. The three forms and their controls join the semantic suite as pins (interpreter and
       generated parser, byte for byte).
    5. The repair moves the text of every generated parser, so it owes each family's
       re-derivation chain and the cost in instructions retired, before and after, on the
       reference files: the stamp reaches more entries than it does today.
  - **SCHEDULE (set again on 2026-12-16).** The first schedule, the host slot of the regex eleventh
    slice and the days after it, was missed: five regex releases went out since and no step was
    done. The leaf now has the slot of regex release `1.1.121`, with `.5`: that release changes the
    code generator for other leaves, so every generated parser moves once and the re-derivation
    chain is paid once. Steps 1 and 2 come before the repair in that slot. No ledger entry before
    step 2's count: until then no released parser is known to be exposed.
  - **NOT DONE.** Everything but the finding, its three reproducers and this record.

- `.5` — **DEFECT: a remembered reading that wrote facts or scopes is replayed with the scopes of
  the place where it was first read — `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`, regex `1.1.121`) (found 2026-12-16, recorded by
  `PGEN-REGEX-PCRE2-0100`; evidence `docs/tasks/artifacts/memo_store_soundness/scope_chain/`).**
  Owner: the PGEN agent.
  - **WHAT.** A memo entry keeps what its reading did to the store (`SemanticRuntimeDelta`) and a
    hit replays it with `apply_delta`. That delta holds absolute state: the whole chain of open
    scopes at the end of the reading (`final_active_chain`, `final_scopes`), and for each fact the
    number and the depth of the scope it was filed in. The function's own contract says that it
    "must be called when the state is at the checkpoint that was passed to `extract_delta_since`".
    A choice between alternatives keeps that contract. A memo hit does not: the key is the rule and
    the position, and the same rule can be read at the same position with other scopes open.
  - **WHAT GOES WRONG.** The scopes opened since the first reading are dropped from the chain, and
    the facts are filed in a scope that is not the innermost one. So a fact outlives the scope it
    was written in, a question about the current scope is answered for another scope, and a count
    of open scopes starts again. The stamp of `.2` hides it wherever the reading also asks the
    store a question: such an entry is not replayed once the store has moved. The defect needs a
    reading that writes and asks nothing.
  - **MEASURED**, on two grammars that differ in one rule (table in the evidence directory): the
    text `(n:a)?` and four nested groups, both refused by the control, are accepted.
  - **WHERE.** `rust/src/ast_pipeline/semantic_runtime.rs`, `apply_delta`; the calls on a hit are in
    `memoized_call` of `rust/src/parse_harness_interpreter.rs` and of the generated parser's
    template in `rust/src/ast_pipeline/ast_based_generator.rs`. Measured on both: a generated parser
    answers `shared.ebnf` right (no memo for a rule that is neither recursive nor carries a directive)
    and `shared_directive.ebnf` wrong, as the interpreter does.
  - **EXPOSURE OF THE RELEASED PARSERS: NOT MEASURED.** None is known to answer wrongly. The regex
    parser's options `x`, `n` and `J` have the shape (`(?n)` and `(?n:` both read `modifier_spec`),
    and are protected since they ask whether their scope is the current one.
  - **STEPS.**
    1. The two grammars on a generated parser: done 2026-12-16, above.
    2. Count the exposure with `.4`'s instrumented build: the hits whose delta is not empty and
       whose chain of open scopes is not the one the entry began with, over the same four
       populations. A count above zero on a released grammar opens a ledger entry that day.
    3. Repair in `apply_delta`, so that both parsers get it from one place: the delta also keeps the
       write epoch, the number of open scopes and the number of scopes ever opened at its start.
       Where the state is the one it began with (one comparison of the epoch, which names a
       content), nothing changes. Elsewhere the delta is applied relative to the scopes open now:
       new scopes and facts take their place above the current innermost scope. A reading that
       closed a scope opened before it, or whose `@close_scope` found no scope of its kind, depends
       on the scopes that were open: it counts as store-dependent and gets the stamp (`.6`), so it
       is never replayed elsewhere.
    4. Pins: both grammars in the semantic suite, interpreter and generated parser; unit tests of
       `apply_delta` for a fact, a scope opened and closed, a scope left open, and a scope closed
       that was open before.
    5. Cost in instructions retired beside `.4`'s, on the reference files.
  - **WHY NOT "READ AGAIN" FOR EVERY SUCH HIT.** It is simpler, and it gives up the sharing that
    keeps nested constructs linear: ledger `REGEX-0171` is what that looks like, the time doubles
    with each level.
  - **SCHEDULE.** With `.4`, in the slot of regex release `1.1.121`. The new count of open groups in
    that release (`REGEX-0170`) depends on it.
  - **NOT DONE.** Everything but the finding, its reproducer and this record.

- `.6` — **DEFECT: the stamp of a store-dependent success is the write epoch after the reading, not
  the one it was read under — `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`, regex `1.1.121`) (found 2026-12-16, recorded by `PGEN-REGEX-PCRE2-0100`;
  evidence `docs/tasks/artifacts/memo_store_soundness/entry_stamp/`).** Owner: the PGEN agent.
  - **WHAT.** `.2` stamps an entry with `write_epoch()` when it is inserted, which is after the body
    ran. For a body that only asks, the two are the same. For a body that asks and also writes, the
    stamp names the store the body left behind. Two consequences:
    1. *A wrong answer.* Asked again at the same position with the store as the first reading left
       it, the entry is valid by its stamp, though the questions were answered before the writing.
       Measured: `shared.ebnf` accepts a text that its control refuses.
    2. *A lost answer.* When the first reading is taken back and the rule is asked again in the very
       state it was read in, the stamp does not match and the entry is thrown away. Two alternatives
       that begin with the same nested group then read it twice at every level. Measured on
       `lost_answer.ebnf`, 18 levels: 13.4 seconds, and 0.03 with the repair tried in a scratch copy.
       *Not the cause of ledger `REGEX-0171`*, which I first took it for: there the two alternatives
       open different scopes before the group, the two readings are different, and the same scratch
       build takes as long as before. That one is the grammar's.
  - **WHERE.** The insertion in `memoized_call`, interpreter and generated template, for the success
    and for `memo_fail_tainted`. A rollback restores the epoch of its checkpoint
    (`ENGINE-UNIVERSAL-SERVICES.111`), so the epoch at entry is the right name of the state.
  - **ON A GENERATED PARSER, measured the same day:** `shared_recursive.ebnf` accepts `a`, and
    `lost_answer_recursive.ebnf` takes 22 seconds at 18 levels (debug build), 0.03 with the repair.
  - **STEPS.** 1. Both grammars on a generated parser: done. 2. Repair: the stamp is the epoch of
     `memo_entry_checkpoint`, for both kinds of entry. 3. Both grammars join the semantic suite; `lost_answer.ebnf`
     is timed at 18 levels. 4. Instructions retired, with `.4` and `.5`: this repair gives back hits, `.4` takes some away.
  - **SCHEDULE.** With `.4` and `.5`, in the slot of regex release `1.1.121`.
  - **THE REPAIR OF `.4`, `.5` AND `.6` TRIED (2026-12-16, scratch copy).** Every text of the three
    evidence directories comes out right on the interpreter and on a generated parser, with the same
    tree; the semantic suite with the new pins and the combinator suite pass (`every_semantic_construct_is_byte_identical`,
    `every_structural_combinator_is_byte_identical`). Not in the tree: it moves every generated parser.
  - **EXPOSURE, read another way than step 2 planned (2026-12-16).** Two interpreters that differ in the three repairs alone read the same files with the
    released grammars, and verdict, furthest position and tree are compared (`rust/target/routed_in_5/g24/expo.py`, ignored storage). The question it answers is the
    consumer's, does any text of the corpus change, and not how many entries went without a stamp.

    | Grammar | Files | Profiles | Readings that differ |
    | --- | --- | --- | --- |
    | `vhdl.ebnf` | 13,720 | the one it has | 0 (4,370 accepted, 9,350 refused, as the released parser) |
    | `systemverilog_preprocessor.ebnf` | 17,020 | `sv_2017`, `sv_2023`, `verilog_2005` | 0 of 51,060 |
    | `systemverilog.ebnf` | a sample, every 60th file, 283 | `sv_2017`, `sv_2023` | 0 of 566 (158 accepted, 125 refused under each) |

    The regex grammar was read with the whole candidate of `1.1.121`: no tree of an accepted text moved. No ledger entry is opened for a family:
    the defects are real in the engine and no file read here meets one. For SystemVerilog that is a sample and not the corpus; the chain of the release reads the
    whole corpus with the repaired parser, and its verdicts and trees are compared with those of `1.0.254` there.
  - **LANDED 2026-12-17 (`PGEN-REGEX-PCRE2-0103`), `.4`, `.5` AND `.6`.** Both implementations. The whole corpora were read with the repaired parsers: Over the SystemVerilog corpus (16,336 files under `sv_2017` and `sv_2023`, 2,943 under `verilog_2005`) no verdict moves and no tree: 10,022, 10,048 and 2,548 trees are the same. Over the VHDL corpus (13,720 files) 23 files move, all from refused to accepted, and each ends in a `--` comment: 4,393 are accepted and 9,327 refused (4,370 and 9,350 before).
    *The cost*, instructions retired per parse on the regex reference patterns, with everything else of that release: A parse costs more: +28.1 % instructions on the oracle's patterns without a backslash and +19.1 % on those with one, against `1.1.120` (+62.3 % and +61.1 % against `1.1.116`). The bound of the speed gate, +1.0 %, stays unmet (`REGEX-0160`): functionality comes first, speed is a later step. The checklist
    of this emission change stands in `ENGINE-UNIVERSAL-SERVICES.md` under `.154`.

## 5. Current Frontier

| # | Leaf | Status | Notes |
| --- | --- | --- | --- |
| 1 | `.1` (success-side probe + design check + perf baseline) | `done` | Success-side staleness CONFIRMED (both observables × both implementations); hook points + monotonicity audited; corpus baseline locked. |
| 2 | `.2` (taint-gated memo fix, both implementations) | `done` | Epoch-stamped VALIDATION (pivoted from exclusion — 117× measured). Probe ABSENT×4; suite 22/22; full battery GREEN; perf +15% uvm accepted (correctness-before-speed), headroom → `.3`. |
| 3 | `.3` (memo taint-validation perf headroom) | `not-started` | OPTIONAL follow-up, after `.4`: single-probe hit path; finer-grained epoch scoping (stop cross-region eviction — the friscv_pipeline 4× outlier); re-measure vs the `.2` after-table. |
| 4 | `.4` (a store-dependent result reached through a memo hit is cached without its stamp) | `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`) | Found 2026-12-08. Three forms reproduced on the interpreter beside controls, two of them on a generated parser too (2026-12-16); no file of the VHDL and preprocessor corpora meets it (with `.5` and `.6`), nor one of 283 SystemVerilog files. Its first schedule was missed; with `.5` in the slot of regex release `1.1.121`. |
| 5 | `.5` (a remembered reading replays the scopes of the place where it was first read) | `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`) | Found 2026-12-16. A fact outlives its scope and a count of open scopes starts again; reproduced on the interpreter and on a generated parser. One emission batch with `.4`. |
| 6 | `.6` (the stamp names the store after the reading, not the one it was read under) | `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`) | Found 2026-12-16. A wrong verdict on the interpreter and on a generated parser; and a reading taken back is not found again, so nested alternatives can double the time with each level. |

## 6. Relationships

- Spawned by [`SEM-FINDINGS`](SEM-FINDINGS.md) (F1). Evidence base: `PARSE-HARNESS.6.2` —
  `sem_memo_wrapper` / `sem_memo_gate_retry` pins; the `.b.6.2.36.4` success-side delta-replay work
  (this tree is its failure-side completion).
- The interpreter mirror (`parse_harness_interpreter.rs::memoized_call`) co-changes with the codegen
  template — the `.6.2` differential suite is the mechanical guard that they stay byte-identical.
