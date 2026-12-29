# SV-SPEED: SystemVerilog preprocess → parse at or beyond slang and Verilator speed

## Metadata

- Tree ID: `SV-SPEED`
- Status: `proposed` — SEQUENCED by director directive (created 2026-10-18; **precondition: the SystemVerilog parser is released to Nexsim** — the SV
  lane lock, [[project_nexsim_sv_signoff_delivery_focus]]). Not `active` until that release lands.
- Roadmap lane: SystemVerilog released-parser performance (the `systemverilog` + `systemverilog_preprocessor`
  families and the handwritten expansion stage between them)
- Created: `2026-10-18`
- Owner: repo-local workflow
- Priority: **DIRECTOR DIRECTIVE (2026-10-18)** — [[project_sv_speed_on_par_with_slang_and_verilator]]:
  *"After the SV parser is released to NEXSIM we will focus on speed and the SystemVerilog run as fast as it possibly
  can, as we need to be on par with commercial parsers and be lighting fast."* · *"I can't access commercial tool, so
  we will have to be on par or even beat slang and Verilator and go beyond."*

## Goal

PGEN's SystemVerilog pipeline (preprocess → parse, as Nexsim runs it) is at or below the time of the faster of slang
and Verilator for the same work on the same host — per file and in aggregate over the SV corpus — and then goes
beyond that bar.

## ⛔ HARD CONSTRAINT — the correctness floor

A lever that moves ANY verdict, tree, certificate, manifest or pin does not land — no net-win argument
([[feedback_correctness_before_speed]]). Before and after every lever, on the same binaries the ceremony publishes:
`REKEY-MOVERS: IDENTICAL` over the raw and pipeline lane tables, `AST-IDENTITY-SWEEP … ast_moved=0 verdict_moved=0` on
`sv_2017` / `sv_2023` / `verilog_2005`, the three adjudication manifests byte-identical, the certificate sweep
`fully_certified=true`, the svpp census and bank unchanged.

## Non-Goals

- Changing what any parser accepts or the AST it builds (that is correctness work, owned by the SV trees).
- Elaboration or type checking — Nexsim's front end ends at the AST; a reference tool's elaboration time is never
  compared against a parse.

## Acceptance Criteria

- A reproducible benchmark (`.1`) whose every number names the tool, its revision, its mode, the host and the binary
  sha.
- The ratio PGEN ÷ (faster reference) ≤ 1 per corpus suite and in aggregate, measured by that benchmark; then the next
  bar, opened by the leaf that reaches parity.
- The correctness floor green at its pre-lever value after every landed lever.
- The SV book carries the benchmark, its protocol and the current ratios, with the commands to reproduce them.

## Task Tree

- ID: `SV-SPEED`
  Status: `proposed` (sequenced: activates at the Nexsim release)
  Goal: the Goal above
  Children: `SV-SPEED.1` … `SV-SPEED.6`

- ID: `SV-SPEED.1`
  Status: `pending`
  Goal: **BENCHMARK PROTOCOL + REFERENCE BUILDS.** slang exported read-only from `stimuli/sv/subs/slang` @ `4106501b`
  (`git archive`, lazy fetch disabled; the submodule is a sparse `tests/`-only checkout and stays untouched) and built
  Release under `rust/target/`; its `FetchContent` dependencies land in that build directory. Verilator: the host's
  5.050, or a build of the vendored `stimuli/sv/subs/verilator` @ `a534a1d1` (its store is complete too —
  `docs/knowledge/a-vendored-corpus-checkout-is-not-its-object-store.md`); the leaf picks one and records why.
  Fix: the population (the SV corpus rows the pipeline runs, with the include directories and defines the pipeline
  gives each file — the same ones handed to each reference tool); each tool's mode (slang `-E` and `--parse-only`;
  Verilator `-E` and `--lint-only`, recorded per mode since Verilator has no parse-only mode); the allocator question
  (slang links `mimalloc` by default — measured both ways or matched); warm-cache protocol, repeat count and the
  statistic (median of N); jobs = 1 per measurement; the memory guard around every run.
  Acceptance: one instrument with a tracked headline (`SV-SPEED-BENCH:`) and identity rows, its self-test, its TOOLBOX
  entry and evidence-vocabulary row.
  Verification: `pending`
  Commit: `pending`

- ID: `SV-SPEED.2`
  Status: `pending`
  Goal: **BASELINE.** The first reading on the released binaries: per-file ratios, the geometric mean per suite and
  overall, the worst 40 files, peak RSS, and `uvm_pkg.sv` on its own (the largest single preprocess in the corpus
  population).
  Acceptance: the census committed with its identity rows; the SV book's speed chapter with the numbers and the
  commands.
  Verification: `pending`
  Commit: `pending`

- ID: `SV-SPEED.3`
  Status: `pending`
  Goal: **ATTRIBUTION.** Profiler self-time / call-graph attribution of PGEN's time on the worst-ratio files, split
  by stage (preprocessor parse, expansion, SV parse, AST build, I/O), each lever candidate costed against its share
  ([[project-speed-phase-profiler-root-cause-signature]]; `RGX-0078` is the template campaign).
  Acceptance: a ranked lever list, each with its measured share and the stage it lives in.
  Verification: `pending`
  Commit: `pending`

- ID: `SV-SPEED.4`
  Status: `pending`
  Goal: **LEVERS** — one child leaf per lever from `.3`, each landing only with the correctness floor green and its
  before → after ratio measured by `.1`'s instrument.
  Verification: `pending`
  Commit: `pending`

- ID: `SV-SPEED.5`
  Status: `pending`
  Goal: **THE PARSE-COST RISE OF RELEASE `1.0.256`, DEFERRED BY THE DIRECTOR'S RULING.** On the pinned sample of
  `PARSE-COST-RATCHET` (192 files), SystemVerilog `1.0.256` moved the binding counters:
  - `entries` 407,894,592 → 417,806,747 (+2.43 %);
  - `memo_hits` 174,739,392 → 175,248,748 (+0.29 %);
  - `committed` 7,129,342 → 6,904,353 (−3.16 %), a fall.

  No sampled file changed its verdict; 188 cost more, 4 cost less. The release does not wait on the cost
  (`docs/decisions/feedback_correctness_before_speed.md`, 2026-12-15 and 2026-12-16): `accepted_rises.tsv` accepts the
  two rises under `deferred_by_functionality_first` (`ENGINE-UNIVERSAL-SERVICES.182`). That invariant holds only while
  this leaf is open and records both numbers. This leaf owns the cost.
  - **The reading** (2026-12-19, the chain's release probe against the `1.0.255` baseline; the gate prints it again on
    every run):

    | Metric | 90 rules new to the measurement | 6 rules retired | the other rules, up | the other rules, down |
    | --- | --- | --- | --- | --- |
    | `entries` | +9,520,101 | −2,102,572 | +6,685,637 | −4,191,011 |
    | `memo_hits` | +1,260,726 | −829,027 | +2,689,160 | −2,611,503 |
    | `committed` | +423,900 | −288,688 | +50 | −360,251 |

  - Of the `entries` rise on rules that were already there, all but +2,313 (22 rules) is inside the sub-graph that the
    new rules reach. The 22 are fifteen rules of `casting_type`'s left-recursion family (+73 to +300 each) and seven
    at +11 each: the module, interface and program declarations, `specify_block`, `specparam_declaration` and their
    two keywords.
  - The largest moves:
    - up: `unresolved_class_type_identifier` (new) +1,537,182, `non_keyword_identifier` +1,532,643, `trivia`
      +1,040,980, `declaration_identifier` +992,270, `std_scope_prefix` (new) +869,766;
    - down: `dot` −1,252,934, `expression_base` (retired) −1,230,542, `wildcard_escape_class_type_identifier`
      −776,070, `conditional_expression` (retired) −409,018, `expression_chain_step` (retired) −406,549.
  - The instructions of the same release (`ENGINE-UNIVERSAL-SERVICES.168`'s table): +1.07 % geometric mean over 80
    corpus files, a control without chains +2.88 %. That is of the same order as the releases before it, so it is not
    the jump the ruling asks to report at once.

  Acceptance: the rise attributed by rule to the leaves of the release (`SV-AST-SHAPE-FIDELITY.8` to `.18`,
  `SV-PARSE-STRICT.10`, `ENGINE-UNIVERSAL-SERVICES.163` to `.180`), by building the release's parser without each leaf.
  Then, for each part, one of three outcomes:
  - a lever under `.4` that lowers the counters with the correctness floor green;
  - the part recorded as irreducible under a coded invariant of the ratchet;
  - the part left as the price of the language, with the measurement that shows it.

  Verification: `pending`
  Commit: `pending`

- ID: `SV-SPEED.6`
  Status: `pending`
  Goal: **THE PARSE-COST RISE OF RELEASE `1.0.257`, DEFERRED BY THE DIRECTOR'S RULING.** On the pinned sample of
  `PARSE-COST-RATCHET` (192 files), measured 2026-12-24 by the emission chain on the release probe of SystemVerilog
  `1.0.257` (`rust/target/rel257/step_parse_cost.log`), against the `1.0.256` baseline:
  - `entries` 417,806,747 → 426,290,493 (+2.03 %);
  - `memo_hits` 175,248,748 → 177,343,760 (+1.20 %);
  - `committed` 6,904,353 → 6,812,582 (−1.33 %), a fall.

  The release does not wait on the cost (`docs/decisions/feedback_correctness_before_speed.md`, 2026-12-15 and
  2026-12-16): `accepted_rises.tsv` accepts the two rises under `deferred_by_functionality_first`
  (`ENGINE-UNIVERSAL-SERVICES.182`). That invariant holds only while this leaf is open and records both numbers. This
  leaf owns the cost.
  - **The changes of the release** that the attribution separates: the engine's `ENGINE-UNIVERSAL-SERVICES.189` (an
    inline group's alternatives no longer take the rule's template) and the grammar's `SV-AST-SHAPE-FIDELITY.19` to
    `.25` (where names are declared, the scope prefixes, the hierarchical index, `built_in_method_call` under the
    SystemVerilog profiles only).
  - **The reading** (2026-12-24, the chain's rebaseline against the `1.0.256` baseline,
    `rust/target/rel257/parse_cost_rebaseline.log`; the gate prints it again on every run):

    | Metric | 12 rules new to the measurement | 6 rules retired | the other rules, up | the other rules, down |
    | --- | --- | --- | --- | --- |
    | `entries` | +10,427,869 | −366,587 | +4,669,543 | −6,247,079 |
    | `memo_hits` | +4,965,610 | −732 | +2,010,260 | −4,880,126 |

  - Of the `entries` rise on rules that were already there, all but +28,565 (2 rules) is inside the sub-graph that the
    new rules reach; of the `memo_hits` rise, all but +15 (1 rule).
  - **Run 3's increment** (2026-12-28, the chain's rebaseline on the release probe of grammar `g_final8` against run
    2's baseline of `g_final7`, `rust/target/rel257/parse_cost_rebaseline.log`): `entries` 426,290,493 → 426,290,600
    (+107) and `memo_hits` 177,343,760 → 177,343,824 (+64); `committed`, the left-recursion counts and `furthest` do not
    move. 22 of the 192 files move, and no file's verdict does. The one grammar change between the runs is
    `SV-CORPUS-GRAD.3.60`: `tf_port_item_sv_only` reads its type through `data_type_or_implicit_declared`, so that
    `typedef int T; function int f(input T);` reads `T` as the port's name (a refusal run 2's pipeline lanes found).
    The per-rule reading sums to both totals:

    | Rule | `entries` | `memo_hits` |
    | --- | --- | --- |
    | `data_type_or_implicit` | −113 | 0 |
    | `data_type_or_implicit_declared` | +113 | 0 |
    | `hash` | +95 | 0 |
    | `trivia` | +95 | +95 |
    | `declaration_identifier` | +85 | 0 |
    | `non_keyword_identifier` | +85 | +85 |
    | `unresolved_type_identifier` | −114 | −109 |
    | `wildcard_escape_lone_name_shape` | −113 | −1 |
    | `type_identifier` | −10 | 0 |
    | `imported_type_identifier`, `wildcard_escape_type_identifier` | −5 each | 0 |
    | `checked_type_identifier`, `packed_dimension`, `scope_resolution` | −2 each | −2 each |

    The 113 entries move from `data_type_or_implicit` to its `_declared` twin with their 99 commits. The rise is the
    declared reading's own work (it tries a declarator name and a `#` after the type), less the unresolved-name work it
    replaces. `accepted_rises.tsv` defers it with the release's other two rows.

  Acceptance: as `.5`, on this release's leaves: the rise attributed by rule to each leaf, by building the release's
  parser without it; then for each part a lever under `.4`, an invariant of the ratchet, or the price of the language
  with the measurement that shows it.

  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `SV-SPEED.1` | `pending` (the tree is sequenced) | the protocol every later number depends on; starts at the Nexsim release |
| with `.3` | `SV-SPEED.5` | `pending` | owns the parse-cost rise of release `1.0.256`, deferred by the director's ruling; its attribution is `.3`'s method on one release |
| with `.5` | `SV-SPEED.6` | `pending` | owns the parse-cost rise of release `1.0.257`, deferred by the same ruling; attributed with `.5`, by the same method |

## Decisions

- `2026-10-18` (`PGEN-SV-SPEED-0001`): tree created from the director's directive
  ([[project_sv_speed_on_par_with_slang_and_verilator]]); sequenced after the Nexsim release; slang and Verilator are
  the reference because no commercial tool is accessible.
- `2026-12-19` (`PGEN-SV-AST-SHAPE-FIDELITY-0017`): `.5` opened. The parse-cost rise of release `1.0.256` is deferred,
  not refused, by the director's ruling ("functionality first, and speed second with functionality locked"). The
  ratchet accepts it under `deferred_by_functionality_first` (`ENGINE-UNIVERSAL-SERVICES.182`) only while `.5` is open
  and records the two rises.

## Open Questions

- None blocking: the tree is sequenced, and `.1` fixes the protocol.

## Blockers

- The Nexsim release (sequencing, not a defect).

## Verification Log

- `2026-10-18` (`PGEN-SV-SPEED-0001`): verified for this tree's text — slang's driver at `4106501b` declares
  `-E,--preprocess` and `--parse-only` (`tools/driver/slang_main.cpp`) and `-I,--include-directory,+incdir` /
  `-D,--define-macro,+define` (`source/driver/Driver.cpp`), both read from the submodule's object store with
  `GIT_NO_LAZY_FETCH=1`; that store holds the WHOLE tree at `HEAD` — `git rev-list --objects --missing=print HEAD`
  733 objects, **0 missing** (a shallow clone, not a blob-filtered one, whatever `stimuli/sv/subs/PROVENANCE.md`'s
  acquisition recipe says), so the export needs no network; `external/CMakeLists.txt` fetches `fmt` (and optional
  deps) through `FetchContent` — the build does; `verilator --help` lists `-E`, `--lint-only`, `-I<dir>` and
  `+incdir+<dir>`; `cmake --version` 4.4.3 (slang declares `cmake_minimum_required(VERSION 3.28...4.3)`).

- `2026-10-18` (`PGEN-SV-SPEED-0001`): the status word is `proposed` — the producer of the per-family status blocks reads a
  row's first status word against a closed vocabulary (`scripts/report_family_status.sh` `OPEN_WORDS`), and `sequenced` is
  not in it (it would have published the row as UNREADABLE); attributed to `systemverilog` in
  `rust/test_data/grammar_quality/family_status_block_v0.json`, as `RGX-0078` is to `regex`.

## Related apparatus (already in the tree)

- `PARSE-COST-RATCHET` (a registered doctrine): the SV parser's rule-entry / committed / memo-hit counters on a sampled
  corpus cannot RISE unwatched. A speed lever is expected to LOWER them; a lever that lowers time while raising them
  is read twice.
- `ENGINE-UNIVERSAL-SERVICES.44`(d) (a rejection may cost no more than 2× the deepest accepted parse) and `.84`(e) (the
  deep-nesting peak-RSS term) — engine-tier cost findings parked behind the SV lane lock; `.3`'s attribution says
  whether either is on the corpus's path.
- `RGX-0078` — the regex speed campaign: its baseline / attribution / lever discipline and its ⛔ correctness
  constraint are this tree's template.
