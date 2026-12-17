# The Gate Flow — Reference

PGEN's claims are made by **gates**: deterministic programs that re-derive a fact
from the repository and exit nonzero if it does not hold. There are 123 of them,
they call each other, they hand artifacts to each other, and until recently
nothing wrote down how that machinery is supposed to work.

This chapter is that reference. It describes the anatomy of a gate, the layers
they compose into, what flows in and what flows out, the artifact hand-off
protocol between them, who invokes what — and, because the flow has been the
source of several real defects, a catalogue of the ways it has actually failed
and the contract a new gate must satisfy so it does not fail those ways again.

> **Why it needed writing down.** Over five sessions this surface produced: a
> parity gate that could not complete for 1,371 commits; eight of eleven workflow
> replays dying on one missing artifact; eleven of fifteen hosted workflows unable
> to build at all; a required sub-gate that could only pass when the parser it
> watched *failed*; a flagship aggregate budgeting 60 minutes for a 143-minute job;
> and an aggregate consuming a three-day-old artifact as current proof. None of
> these were parser bugs. All of them were flow bugs.

---

## 1. Anatomy of a gate

Every gate has the same three-part shape.

```
make -C rust SHELL=/bin/bash <gate_name>      ← the entry point
        └── rust/scripts/<gate_name>.sh       ← the implementation
                └── rust/target/<gate_name>/  ← the state directory (its output)
```

**The `make` target** is the only supported entry point. It exists so the gate can
be invoked identically from a shell, a hosted workflow, an aggregate, or the local
parity gate. Targets are `.PHONY` and the recipe is normally one line:
`cd $(RUST_DIR) && ./scripts/<gate_name>.sh`.

**The script** owns everything else. It resolves the repository root from its own
location (`ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"`) so a
relocated checkout keeps working — a hard requirement, since the repository is
expected to move between volumes.

**The state directory** is where a gate puts everything it produces. The layout is
conventional across the surface:

| path | contains | measured usage |
|---|---|---|
| `$STATE_DIR/summary.txt` | human-readable `key: value` lines | 54 of 91 gate scripts |
| `$STATE_DIR/summary.json` | the machine-readable record other gates parse | 38 of 91 |
| `$STATE_DIR/logs/` | one log per stage, named after the stage | 69 of 91 |
| `$STATE_DIR/work/` | intermediate artifacts and sub-gate state dirs | 63 of 91 |

`$STATE_DIR` itself defaults to `rust/target/<gate_name>/` and is overridable by a
`PGEN_<GATE>_STATE_DIR` environment variable. **That override is the hinge the
whole composition model turns on** — see §5.

### Exit codes

| code | meaning |
|---|---|
| `0` | the claim holds |
| `1` | the claim does not hold — a real finding |
| `2` | the gate **refuses**: it cannot run, or cannot see what it is meant to check |

The third is not decoration. A gate that cannot evaluate its subject must refuse
rather than pass, because a skip that reports success is indistinguishable from a
proof. `generated_clippy_correctness_gate` exits 2 when the artifacts it lints are
absent, precisely so that a clean checkout cannot lint an empty room and print
zero findings.

### Environment knobs

Every knob is `PGEN_`-prefixed and named after its gate. Three families recur:

- `PGEN_<GATE>_STATE_DIR` — relocate the output;
- `PGEN_<GATE>_CONTRACT_FILE` — point at a different tracked contract;
- `PGEN_<GATE>_EXISTING_<UPSTREAM>_STATE_DIR` — the artifact hand-off (§5).

### The summary contract

`summary.json` is the interface between gates. Its shape is stable:

```json
{
  "gate": "sv_parser_aggregate_contract_gate",
  "version": "...",
  "generated_at_utc": "2026-07-28T20:11:02Z",
  "state_dir": "...",
  "proof_surfaces": { "generation_report_json": "...", "...": "..." },
  "metrics": { "generation_parser_rejections_total": 0, "...": 0 }
}
```

- **`proof_surfaces`** are absolute paths to the artifacts this gate *consumed or
  produced*. A downstream gate should read paths from here rather than
  reconstructing them, so it can never judge a different run than the one whose
  numbers it is reading.
- **`metrics`** are the derived numbers. A downstream gate should read these
  rather than re-deriving them from raw artifacts, for the same reason.

---

## 2. The layers

Gates compose into four layers. Each has a different job and different rules.

### Layer 1 — leaf gates

A leaf gate proves one thing about one surface: `fixed_point_gate` (bootstrap
determinism), `performance_gate` (benchmark thresholds), `mdbook_docs_gate` (the
book builds), `regex_pcre2_compile_oracle_gate` (regex matches PCRE2's
verdicts, on the 2,309 patterns of its main test file and on all 9,310 of its thirty).
It has no sub-gates and produces one state directory.

### Layer 2 — family aggregates

A family aggregate runs several leaves and reasons over their combined output:
`sv_parser_aggregate_contract_gate`, `annotation_contract_gate` (which composes
twenty sub-gates), `regex_parser_family_contract_gate`,
`vhdl_parser_family_status_gate`. These both *run* sub-gates and *consume* their
summaries — which is where hand-offs (§5) appear.

### Layer 3 — the flagship aggregate

```bash
make -C rust SHELL=/bin/bash sota_exit_gate
```

The release gate. It runs ~40 stages, each declared **required** or
**informational**, driven by the tracked policy `rust/config/sota_exit_policy.env`:

```
PGEN_SOTA_POLICY_REQUIRED_CHECKS="differential_baseline_contract cold_clone_build_gate
  lib_unit_test_gate fixed_point_gate annotation_contract_gate annotation_100_gate
  annotation_nonbootstrap_e2e_gate ebnf_stimuli_quality_gate stimuli_module_parity_gate
  differential_regression_gate performance_gate embedding_api_gate"
```

⛔⛔ **`cold_clone_build_gate` is there because this aggregate certifies a WARM tree and a fresh
clone builds in the opposite configuration.** PGEN gates code on two independent axes: cargo
**features**, chosen by the caller, and `has_generated_*` **artifact cfgs**, set by `build.rs` from
what is present on disk. An item gated on artifact presence, referenced from feature-gated code,
compiles on every developer tree — which is by definition the population where the artifacts
exist — and cannot compile on a fresh clone. That is not hypothetical: from 2026-08-11 to
2026-08-25 the repository could not bootstrap itself, dying on a single `error[E0425]` in the
command [Getting Started](getting-started.md) says a clean checkout must run *first*. It went
undetected for ten of those fourteen days. Nothing automatic
noticed, because at the time every hosted workflow that regenerates parsers was
`workflow_dispatch`-only under a deliberate Actions-minutes policy — twelve of twelve — and the one
local instrument that replays a tracked-files-only tree is operator-invoked. (That policy has since
been superseded: the repository is public, standard-runner minutes are free, and
`lib-unit-test-gate.yml` now regenerates on `push:`. It would catch this class today.)

The gate runs `rust/scripts/cold_clone_build_probe.sh`, which reaches the cold configuration
**without touching `generated/`**: `build.rs` already resolves every family artifact from a
`PGEN_*_PARSER_PATH` environment variable, so pointing all eight at a path that does not exist
reproduces the cold cfg state exactly, through the same `build.rs` code path, with the working tree
and warm build cache untouched. It checks the library and the `ast_pipeline` binary — the build the
regeneration recipe itself runs — in **6.4 s** warm. Two opt-in modes extend it: `--census` widens
the same cold check across every feature set `Cargo.toml` declares, and `--self-test` re-injects the
founding defect into an isolated copy and requires the probe to go **red** with the identical
`E0425`, then requires the same copy to go green once the injection is removed. A check never
observed failing is not known to work.

⛔⛔ **`lib_unit_test_gate` is there because until `ENGINE-UNIVERSAL-SERVICES.46` (d) no CI
workflow, no doctrine enforcer and no gate — this aggregate included — ran the crate's own unit
tests.** Four of the ~1 130 were red on HEAD when that was first measured; three had shipped one
commit earlier from the very leaf that changed their subject, **including the green control of
the arm it changed**, and a fourth had been red for 403 commits and 25 days. The target skips the
three `parse_harness_*::gate` suites, each of which is already its own gate and one of which
costs ~665 s on its own.

⚠️ **Honest bound, and it is a correction.** The first statement of this finding said *"every
`cargo test` in `rust/Makefile` is filtered to a named module"*. A closed census over every
tracked file says otherwise twice: `rust/Makefile`'s `test-parser` target runs a bare, unfiltered
`cargo test`, and 14 `docs/tasks/artifacts/*/battery.sh` experiment batteries run the exact full
featured suite as a `libsuite` step. Neither is a gate and nothing invokes either — and
`test-parser` runs on *default* features, where the suite has 12 failures of which 9 are
feature-gating refusals, so it could never have been a clean signal. **The claim is about gates,
not about the command being absent from the tree.**

⭐ **Where the unit suite runs, and why not at every commit** (`ENGINE-UNIVERSAL-SERVICES.80`,
2026-09-30). The ordinary-commit tier — the pre-commit hook — runs the enforced doctrines and **no
`cargo test`**; that is the director's cadence ruling (ordinary commits run a selected fast set,
full CI before a push), and the hook's whole doctrine run measures about a minute. The suite runs at
three cadences instead: **every SystemVerilog release**, as ceremony item 13 on the final bytes
(`SV-CORPUS-GRAD.34`); **every push**, through `lib-unit-test-gate.yml` (automatic on `push:`,
regenerating, 22 to 27 minutes at the three pushes of 2026-10; it reports and never gates a merge) and its local replay in
`ci_workflow_local_gate`; and **the flagship**, where `lib_unit_test_gate` and `embedding_api_gate`
are policy-required. ⛔ The gap this closes was a *cadence* gap, measured: three SystemVerilog
embedding-ceiling locks went red on 2026-08-28 and stayed red for two days with every gate green,
because the push lane had fired exactly once — on the push that wired it, 2026-08-25 — and no push
has happened since (288 commits at the time of writing), while the release-cadence tier did not yet
exist. A staged-diff-scoped pre-commit arm running just the embedding module was priced and
declined: it needs the test binary built (a `--features generated_parsers` build of two engine
binaries measured 1 m 44 s) plus the module's 320 s, on the 20 of the last 300 commits that touch
the embedding surface — against a hook that otherwise finishes in about a minute — and there is no
cheap structural proxy for a test that pins a constant the engine no longer has. The release
cadence, days, is now the bound on how long such a red can live; the push cadence, 400 commits,
no longer is.

> **The push of 2026-12-08: the hosted job judged nothing (`CI-PARITY-GATE-ROT.130`, open).** GitHub
> lost the job's runner while it regenerated the parsers, during the build that compiles every
> family's generated parser into one binary, and the test step never started. The same build
> completed in 8 min 37 s in the sibling job of that push, and the local replay had run the suite
> green on the commit before it was pushed, so no test verdict is missing. A second attempt, started by
> hand the same day, was shut down in the same build, 7 min 46 s into it: two of two, so this job does
> not currently reach its tests on GitHub. **Measured on 2026-12-15, on the development machine:** built
> as a runner builds it, that build's compiler holds 20,361 MB, and a standard runner has 16 GB. Since
> `PGEN-CI-PARITY-GATE-ROT-0139` the job builds without debug information (15,652 MB on the same
> machine, a third less time) and prints the runner's memory every 30 seconds in its two heavy steps.
> Nothing was measured on a runner: the first push after that commit is the reading, and the leaf stays
> open for it. Until it is closed, read a hosted result of this job as *ran* or *did not run* before
> reading it as green or red.

plus per-family switches (`PGEN_SOTA_POLICY_RUN_SV_STIMULI_QUALITY=1`,
`..._REQUIRE_SV_STIMULI_QUALITY_STRICT=1`, …) that promote individual stages
between informational and required. Each stage runs through a `run_check` helper
that logs to `$STATE_DIR/logs/<stage>.log` and records a row in `summary.csv`.

**Measured cost: 4,249 s (71 min) locally** for a run that reached stage 21 of the
SV block. It is not a per-commit gate and is not meant to be.

### Layer 4 — the meta-gates

Two gates check the *proof surface itself* rather than the product:

- **`ci_workflow_local_gate`** — the local stand-in for the paused hosted CI. It
  exports a tracked-files-only worktree (`git ls-files`, the same shape
  `actions/checkout` produces), runs **33 surface audits** over the real
  repository, then **replays the command each tracked workflow runs** inside the
  export. See §3 for why the export is the interesting part.
- **`scripts/check_doctrines.sh`** — the doctrine enforcer, <!-- DOCTRINE-COUNT -->**51**<!-- /DOCTRINE-COUNT --> registered
  checks, run by `.githooks/pre-commit` on **every commit**. This is the only layer
  that runs without a human deciding to (§6). The registry inside it is the single
  source of the roster; `DOCTRINE_ENFORCEMENT.md` §10 is its reviewed mirror and a
  meta-check fails if the two ID sets disagree.

---

## 3. Inputs

A gate's inputs come from four places, and only three of them are in git.

### Tracked inputs

| input | where | notes |
|---|---|---|
| grammars | `grammars/*.ebnf` | the single source of truth for every parser |
| contracts | `rust/test_data/grammar_quality/*.json` | 38 tracked contracts pinning expected values |
| policy | `rust/config/*.env`, `rust/config/*.json` | which stages are required, branch-protection minimums |
| corpora | `stimuli/`, `regex_corpus_bundle/`, `json_corpus_bundle/` | external test corpora |

### The untracked input, and why it matters more than the others

```
generated/   ← pipeline output: parsers, AST JSON, annotation inventories
             ← NOT tracked in git (.gitignore:24)
```

`generated/` holds the compiled parsers. It is deliberately untracked — it is
build output, regenerated from the grammars. **Every consequence below follows
from that one fact.**

`rust/src/lib.rs` includes generated parsers **two different ways**:

```rust
#[cfg(feature = "generated_parsers")]
pub mod generated_parsers {
    pub mod return_annotation {
        include!("../../generated/return_annotation_parser.rs");   // ← literal path, NO cfg
    }
    #[cfg(has_generated_systemverilog_parser)]
    pub mod systemverilog {
        include!(env!("PGEN_SYSTEMVERILOG_PARSER_PATH_RESOLVED")); // ← cfg-guarded
    }
    // …
}
```

Nine sites are behind a `has_generated_*` cfg that `rust/build.rs` sets only when
the artifact `is_file()` — their absence merely **disables** a parser. **Two are
included by literal path with no such cfg**, so under `--features
generated_parsers` their absence is a hard `error: couldn't read …` that takes the
whole crate down.

⇒ **any command that compiles the crate with that feature requires `generated/` to
exist first.** Measured: **11 of the 15** tracked workflows, and 8 of the 11
workflow replays.

### Regenerating it — the single recipe

```bash
make -C rust SHELL=/bin/bash regenerate_generated_parsers
```

Seeds `generated/ebnf.rs` via the cold-clone bootstrap, emits the annotation pair,
then the seven grammar families. **Measured 236 s from a bare tracked tree.**

This recipe has exactly one definition. Everything that needs it calls that
target: hosted workflows through the composite action
`.github/actions/regenerate-parsers`, and the local parity gate through its
preparation step (`PGEN_CI_WORKFLOW_LOCAL_PREPARE`, default `true`). Copies of a
recipe drift; one definition cannot.

### Does the contract describe the grammar we ship? — `SV-CONTRACT-CURRENCY`

`GENERATED-REPRODUCIBILITY` asks whether the artifact matches its source. One level up sits the
question nothing was asking: **does the document downstream consumers read match the grammar those
artifacts are generated from?**

Measured 2026-08-19: it did not, and had not for seven days. The SystemVerilog contract published
release `1.0.183` while **seven** semantically-distinct grammar revisions had shipped past it. Four
of the seven replaced an AST shape a consumer was already reading, and one of those four moved
**zero** verdicts — so an accept-set-only watch would not have caught it either.

The identity that makes this checkable is deliberately not the grammar's bytes. It is the sha-256 of
the EBNF frontend's own `raw_ast` envelope — *what the code generator consumes* — derived from the
producer rather than from a description of it. Comments never reach it, so the two comment-only
revisions in that week are provably neutral instead of merely asserted to be.

Four tiers, each catching what the others structurally cannot:

| tier | asks | catches what the others miss |
|---|---|---|
| **history** | is every grammar revision since the register's genesis recorded, **by digest**? | drift that already landed — and a `(pending)` placeholder whose commit now exists |
| **staged** | does a staged grammar edit also stage the register? | the commit being made — which `git log` cannot see yet |
| **neutrality** | does a `NEUTRAL` row's digest equal its predecessor's? | a false neutrality claim, from the register alone, with no binary |
| **identity** | does the working tree's re-derived digest match the newest row and the contract? | an edit that is in neither git nor the index |

All eight arms of its adversarial probe fire, including the one that matters most for trusting the
identity: **a comment-only edit must stay green.** Without that arm, "comment-insensitive" would be
a claim rather than a result.

⛔ The key is the **digest**, not the commit sha, and that is not a cosmetic choice. The first design
keyed rows on the sha and had a chicken-and-egg the very next grammar change exposed: the row for the
commit being made cannot carry that commit's own sha, so the working-tree tier forced the row to exist
and the history tier would have rejected it on the *next* commit. The digest is known before the
commit is — and it is the identity the contract actually describes. ⭐ The probe caught the re-keying
too: its history arm had been deleting a comment-only row whose digest a sibling row still records, so
it went silently green while the doctrine itself was unchanged. **A control can stop controlling
without ever going red.**

### Is what's on disk what the source produces? — `GENERATED-REPRODUCIBILITY`

Being untracked has a second consequence, and it went unguarded far longer than
the first: **nothing in git can report on `generated/`, so nothing noticed when an
artifact stopped matching the source that is supposed to produce it.**

Measured 2026-08-16: both annotation parsers — the two included by literal path
above, i.e. the pair the annotation backend links to generate *every other parser*
— carried a line the code generator **cannot emit**:

```rust
self.coverage_deltas.clear();
```

`grep -c` over the generator → **0**. `git log -S` → **no commit, ever**. The
emitter's own source comment at that site defends the omission deliberately. The
artifacts had been written from an uncommitted editor state about eighty minutes
before the commit that finalised the emission, and the project's resume pointer
recorded *"`generated/` FRESH"* the whole time.

Each existing candidate was measured, and none could see it:

| candidate | what it actually proves | why it misses this |
|---|---|---|
| a recorded hash | the artifact has not moved since someone recorded the hash | detects **movement**, never **staleness** |
| `fixed_point_gate` | regeneration converges across its own cycles | it **overwrites** the on-disk artifact in cycle 1 — the stale copy is invisible *by construction* |
| `PARSE-COST-RATCHET` tier 1 | the SV parser's cost inputs are unmoved | same movement-vs-staleness gap |
| a green build | the artifact **compiles** | compiling is not being current |

**Re-derive and diff is the only thing that answers the question.** The doctrine
does exactly that, in two tiers:

```bash
bash scripts/check_doctrines.sh                                  # tier 1, ~1.0 s, every commit
make -C rust SHELL=/bin/bash generated_reproducibility_gate      # tier 2, ~57 s, on demand
make -C rust SHELL=/bin/bash generated_reproducibility_rebaseline
```

Since `ENGINE-UNIVERSAL-SERVICES.112` (slice 1, 2026-09-28) `regenerate_generated_parsers` also
re-seeds `generated/ebnf.rs` (`make -C rust reseed_ebnf`, the seed's own two steps with the
built `ast_pipeline`) and rebuilds the scratch slot (`focus_scratch`), so a **generator** change
reaches every artifact tier 2 re-derives — before that the seed was produced only when the file
was missing, and a regenerated tree read as a seed that did not re-derive.

**Tier 1** re-hashes the three things each artifact is a function of — the
artifact, its input JSON, and a digest over the tracked emission sources *plus the
recipe that invokes them*. If none moved, the artifacts cannot have become stale;
if one moved, the gate demands a re-verify rather than guessing which way. The
emission source set is **derived** (`git ls-files rust/src/ast_pipeline` +
`rust/Makefile`), so a generator file added tomorrow joins by construction, and it
is deliberately over-inclusive: its failure direction is a spurious re-verify, not
silent staleness.

**Tier 2** re-derives all **eleven** artifacts through the tracked recipe and
demands byte-identity.

⭐⭐ **The eleventh joined on 2026-08-17, and it was the one nothing could see rot.**
`generated/ebnf.rs` is the meta-parser — arm 2 of the frontend differential, and the
artifact `--features ebnf_dual_run` compiles in. The Makefile seeds it under
`if [ ! -f … ]` and never regenerates it, so its only staleness check was that
branch's `else`: *does it still compile* — the weakest of the four candidates in the
table above. Measured with one comment line appended to it, the two checks disagree
exactly where it matters: `cargo build` returns **rc 0 with 0 rustc errors**, while
the gate reports `ebnf DOES NOT re-derive from HEAD` and fails. It is deliberately
*not* added to `GENERATED_PARSER_FAMILIES` — its recipe takes the bootstrap flags
with the ordinary binary, and the frontend that produces every other family's JSON
is compiled from it, so that roster would need a target inside the cycle.

⛔ **Tier 2 proves its own generator is current, and until 2026-08-17 it did
not.** The two annotation parsers were always re-derived by a generator the gate
builds from HEAD in its own scratch directory; the eight family parsers were
re-derived by whatever `ast_pipeline` happened to be on disk — checked for its
features and its presence, never for whether it matched the current sources. A
stale generator therefore produced *both* sides of the comparison, and two
outputs of one stale tool are byte-identical by construction. Measured: the gate
printed *"TIER 2 OK — every checked artifact is what HEAD produces"* at exit 0
over eight artifacts that HEAD's emitter does not produce. It now asks cargo
whether the binary is current — 0.8 s when it is, a rebuild when it is not — and
when a cohort cannot be checked the headline reads **TIER 2 PARTIAL** and names
it, instead of claiming coverage it does not have.

⛔ Both tiers **assert the embedded `-o` path site count before trusting a hash**,
and refuse rather than compare when the two sides disagree. A generated parser
used to write its own output path into the emitted source — 36 346 times in the
SystemVerilog parser — so re-deriving to a different filename changed the
artifact's size for reasons unrelated to the source. It no longer writes it at
all: the path was serving a diagnostic label that named the generated parser
beside an *input* byte offset, and correcting that label removed the path's last
consumer on 2026-08-17. The assertion stays as a **tripwire** — the count must be
zero, and any non-zero is an emitter regression. That trap has inverted three published readings; see
[Diagnosing Unknowns → Comparing two generated parsers](diagnosing-unknowns.md#comparing-two-generated-parsers).

⭐⭐ **Tier 2 READS the generation recipe out of `rust/Makefile`; it used to keep
its own copy, and the copy did real damage in a way tier 1 could not stop.** Cargo
answers *"is this binary current with these sources"*, but it sees the crate and
not the recipe — so the flags themselves had to be derived rather than mirrored.
Measured on 2026-08-17, before the fix, with a flag added to `RUST_GENERATOR` and
the artifacts left alone (the ordinary state during a recipe change):

| step | what happened |
|---|---|
| tier 1 | ✅ breached — the emission sources moved, exit 1 |
| the operator does what the breach message instructs: rebaseline | ⛔ tier 2 re-derives with its **stale** flags, matches, and **records** the baseline, exit 0 |
| tier 1 again | ⛔ *"OK … tier 2 last proved them byte-identical to HEAD"*, exit 0 |

`make` would have emitted a **130 878 616 B** SystemVerilog parser against the
**143 072 420 B** on disk, with a different left-recursion admission policy. So
tier 1 does not protect the oracle from a stale mirror — **it routes the operator
into the false pass, and the recording step makes it permanent.** The lesson
generalises past this gate — KM card
`a-cheap-tier-that-prescribes-a-remedy-inherits-the-remedys-blind-spot`
(`docs/knowledge/`).

The recipe is now read from the Makefile's two generator variables, printed on
every tier-2 run, and the check **refuses (exit 2)** on any recipe shape it cannot
resolve — a missing or duplicated definition, an unexpected leading binary, an
empty or non-flag argument list, or a flag carrying an unresolved `$(…)`
expansion, because resolving one would be a second implementation of make's own
expansion. All 21 `$(RUST_GENERATOR…)` call sites are held free of extra generator
flags too, since reading the variable is only half the recipe.

⚠️ Honest bounds, and the first is the same one `PARSE-COST-RATCHET` states about
itself: tier 1 proves *"nothing that could have changed the artifacts has
changed"*, not *"the artifacts are correct"* — it inherits whatever tier 2 last
established. On a fresh clone `generated/` is absent and the check reports **NOT
EVALUATED**, loudly, never as a pass. And the derivation understands a composed
recipe variable of exactly the shape `<binary> $(<flag-variable>)`; anything else —
a wrapper, an `env` prefix, a computed value — is a **refusal**, not a silent
mis-read, because resolving it would mean reimplementing make's own expansion.

### Is this *baseline* still describing this tree? — `BASELINE-IDENTITY`

The two doctrines above ask whether the **grammar contract** and the **generated
artifacts** are current. A third population sits between them and had no such check at
all: the **tracked baselines** under `rust/test_data/grammar_quality/` that pin numbers
*derived from the tree* — certificate totals, rule counts, corpus pass tallies.

The founding measurement is blunt. `rust/test_data/grammar_quality/systemverilog_recognized_cert_union_contract.json`
was last touched **2026-08-12**; `grammars/systemverilog.ebnf` moved **eleven times**
after that. Every `expected_*` field in the contract is a function of that grammar *and of
the engine that compiles it*, and the file contained **no grammar sha, no parser sha and no
`verified_at_commit`** — so when the gate finally ran and reported `total 1362` against a
measured `1433`, it could say *"something is wrong"* and never *"your baseline is eleven
revisions old"*. Those are different findings with different repairs, and nothing in the
repository could tell them apart.

⛔ **And "the grammar moved" turned out to be the *smaller* half, which is exactly why an
identity block declares more than one input.** When the drift was finally adjudicated
(`SV-CORPUS-GRAD.13c.2x`(a)), the dominant mover was an **engine** change:
`rust/src/ast_pipeline/indirect_lr_elimination.rs` **did not exist** at the commit the
baseline was derived on, and the admission flip that first absorbed SystemVerilog's
`casting_type` and `property_expr` left-recursion knots landed two days later. The shipped
SystemVerilog parser now declares 127 left-recursion-family rule names, 123 of them under a base
that pass absorbed.

The split was then **measured** rather than argued, by re-running the same binary on the same
grammar with the indirect pass held off (`--no-eliminate-indirect-left-recursion`, an A/B lever that
exists precisely so a before/after is not taken from two different binaries):

| | baseline, 2026-08-12 | grammar changes only | as shipped | grammar Δ | **engine Δ** |
|---|---:|---:|---:|---:|---:|
| accounted rules | 1362 | 1365 | 1434 | **+3** | **+69** |
| residual `UNKNOWN` on the union | 0 | 2 | 53 | **+2** | **+51** |

Eleven revisions of the grammar — the cause everyone had written down — account for three of the
seventy-two added rules. The contract's identity block had listed the eliminator as one of its five
inputs all along: the *machinery* named the right cause while the *prose* named only the grammar.
**Declare every input the numbers depend on, then let the re-hash decide which one moved** — and when
you can, hold one input still and re-measure rather than reasoning about which mattered most.

**The block, and why it is generic.** Each adopted baseline declares the inputs it depends
on, as data:

```json
"identity": {
  "_verifier": "bash scripts/check_baseline_identity.sh --verify <this file> …",
  "expectations": "confirmed",
  "confirmed_by": "re-derived by `make -C rust <gate>` at seeds 0/7/42",
  "verified_at_commit": "6d6edf94c9e7947fe175d0936c83deaca982df47",
  "inputs": {
    "grammars/systemverilog.ebnf": "b0395cc8…",
    "generated/systemverilog_parser.rs": "936294a4…",
    "rust/src/ast_pipeline/grammar_wellformedness.rs": "b6ed770f…"
  }
}
```

**⛔ The block answers two questions, and the first version of it answered only one.** Input digests
tell you whether the inputs *moved* since the checkpoint. They say nothing about whether the numbers
stored beside them were ever *correct* about that checkpoint — and a block carrying only the first
silently implies the second. Stamping the certificate-union contract that way asserted a derivation
that had never happened: the gate then printed `identity fresh` and proceeded to a drift report,
which reads as *"your baseline is current, therefore the tree regressed"*. **That is a worse outcome
than the vague RED it replaced** — an honest "something is wrong" became a confident wrong answer
that would send a reader hunting a parser regression that does not exist. It was retracted the same
day.

So `expectations` is required, with **no default**:

| value | means | what a consuming gate does |
|---|---|---|
| `confirmed` + `confirmed_by` | the numbers were re-derived against these digests, by the named run | measures |
| `unconfirmed` + `unconfirmed_reason` + `owner_leaf` | the numbers are known **not** to describe these digests | **refuses** |

⭐ **You may therefore adopt provenance on an artifact you cannot re-derive today — and that is
usually the most valuable case, because an artifact nobody can re-derive is the one that has been
rotting.** `unconfirmed` is not a waiver: input drift is still detected, the owing leaf is named in
the artifact, and the only route to green is an actual re-derivation. What adoption may never do is
imply a confirmation nobody performed.

The population does **not** share a dependency set — one baseline derives from a grammar,
another from generated Rust, another from tracked prose, another from a vendored corpus —
so a fixed `(grammar, parser)` pair would not have fit. Declaring the set *in the artifact*
is also strictly stronger than `PARSE-COST-RATCHET`, whose four inputs are hard-coded in its
gate: there, adding an input means remembering to edit a script, and
`ENGINE-UNIVERSAL-SERVICES.21` is the record of exactly that being forgotten. Here a
forgotten input is a missing key in the file itself.

**Declare the producers, not the consumers.** The first adoption declared the gate that
*asserts* its numbers alongside the engine that *produces* them, and that was corrected
before it landed. `ast_pipeline` emits the certificate lines; the gate only checks them —
and declaring the checker would have staled the baseline on every cosmetic edit to a
400-line shell script. A gate that cries wolf is a gate people learn to bypass.

**⛔ A block nobody reads is the defect, not the fix.** This is the constraint the whole
design turns on, because the repository has already run the experiment: `SV-CORPUS-GRAD.13i`
found **six** oracles carrying a self-describing identity block, exactly **one** of them
gate-checked, and **four measurably stale**. A block that exists and is unread passes every
check that only asks whether it exists. So:

- one **shared verifier** — `scripts/check_baseline_identity.sh` (TOOLBOX 5.9) — re-hashes
  every declared input on every run, and produces the refusal wording in exactly one place
  so every gate in the repository refuses in identical words;
- every adoption ships **block *and* reader *and* an observed refusal** in the same commit —
  `sv_cert_recognized_union_gate` now refuses to measure at all (exit `2`, the published
  "cannot see what it is meant to check" code) until the identity verifies, and it does so
  *before* the two-minutes-per-seed measurement rather than after it;
- a baseline registered as anything but `adopted` that **carries** a block is a hard
  failure, which is the `.13i` shape made unreachable rather than merely discouraged.

**The population is closed and two-sided.** A register on the same model as
`gate_reachability_register_v0.json` holds one verdict per entry of the baseline directory.
The entry set is re-derived on every run, so an entry with no verdict fails **and** a verdict
naming no entry fails — the list can neither be bypassed nor accumulate dead exemptions. The
current adjudication of its 53 rows:

| disposition | rows | meaning |
|---|---:|---|
| `adopted` | 1 | carries a **confirmed** block; every declared input re-hashed each run |
| `adopted-unconfirmed` | 1 | carries a block that declares its own numbers unconfirmed; consumers refuse |
| `deferred` | 12 | holds tree-derived expectations, no block yet, `owner_leaf` named |
| `identity-native` | 1 | *is* an identity record, already re-derived by its own doctrine |
| `corpus-directory` | 4 | a corpus tree, not a baseline |
| `not-a-derived-baseline` | 34 | holds no value that is a function of the tree |

⭐ **The distinction that decides every row is not "is it a number".** A certificate total is
a function of the grammar and goes stale when the grammar moves. A performance budget, a
random seed, a sample count or an IEEE-derived legality verdict is not: it is what the run is
*told*, or what the *standard* says. Freshness-checking the second kind would be noise —
worse, it would invite re-deriving an expectation whose job is to hold the tree to account
rather than follow it.

**The first confirmed adoption is worth reading as a case, because confirming it is what found the
defect.** `systemverilog_syntax_closure_contract.json` could not be stamped without running its
gate, and the gate was **RED** — `unreachable_rules=3` against a ceiling of `0` that had been
authored **2026-06-17**, sixty-nine grammar revisions earlier and *two months before the
left-recursion-elimination pass whose residue breaks it first existed*. The repair was to NAME the
three rules rather than raise the ceiling, and then to declare that pass as one of the baseline's
inputs — so the next time it changes, the contract goes **stale** instead of quietly **wrong**.

⚠️ **Neither `deferred` nor `adopted-unconfirmed` is a clean bill of health.** Twelve baselines
still hold derived expectations with nothing watching their inputs; the thirteenth watches its
inputs and says outright that its numbers are not confirmed. What the register buys is that the
debt is visible, owned and bounded — and publishing the count honestly is part of that, because a
doctrine that reported its own adoption as finished would be the first thing in this chapter to
rot.

### The adoption cost, and why it is not a cost any more

The first version of this doctrine charged for itself in a way that turned out to be indefensible.
Because the enforcer runs from `.githooks/pre-commit`, treating a moved input as a *failure* meant
that **one comment line added to `grammars/systemverilog.ebnf` blocked every commit in the
repository** — for an edit the EBNF frontend strips, leaving the generated parser byte-identical.

That is worth stating as a design error rather than a tuning problem: **provenance had been made a
gate on all work, when its job is to disambiguate one gate's verdict.** Four corrections, each
adopting a mechanism this repository had already built:

**1. Inputs may be digested semantically.** An entry declares a kind — `bytes`, or `ebnf_raw_ast`,
which digests the frontend's own `raw_ast` envelope: *what the code generator consumes*, comment-
and layout-insensitive by construction. `SV-CONTRACT-CURRENCY` has been keyed on exactly that
digest for months, so this adopts an answer rather than inventing a second one. A comment-only edit
now stales nothing at all.

**2. Staleness is a budgeted state, not a failure.** A stale baseline is a printed note while it
stays within a budget derived on every run —
`git rev-list --count <verified_at_commit>..HEAD -- <declared inputs>` — and a hard failure past
it. The budget is what stops this being a relaxation: the founding defect was **sixty-nine**
input-touching revisions of silence, and sixty-nine is now unreachable.

**3. A gate resolves staleness instead of refusing on it.** Only one cell of the matrix needs a
person:

| identity | constraints | verdict |
|---|---|---|
| fresh | green | pass |
| fresh | **red** | **a real regression** — the sharp verdict the doctrine exists to produce |
| **stale** | green | the baseline was stale and still correct — **the gate re-stamps itself** |
| **stale** | **red** | ambiguous — refuse, naming both halves |
| unconfirmed | — | refuse before spending the measurement |

Because a green run re-stamps itself from its own summary, **the gate *is* the confirming run**.
The env-gated escape the first design needed was deleted: the redesign removes a bypass surface
rather than adding one.

**4. The register says who re-derives what.** Every adopted row names the `make` target that
resolves it, and `--stale` / `--resolve-stale` list and run exactly the stale ones, cheapest first.

**5. And the class was closed, not just the instance.** The same byte-keying defect turned out to
live in `PARSE-COST-RATCHET` too — in *two* places, one of them since that doctrine's founding
commit, built by two different functions from the same copied line. Both were re-keyed through a
single helper. More importantly, a guard now runs on every commit that scans every tracked JSON and
every `cost.md` — its population derived from `git ls-files` rather than listed — and refuses any
provenance row pairing a `.ebnf` path with a byte digest. Re-keying rows fixes a day; the guard is
what stops the next one.

The property is asserted end-to-end, in both directions: a comment-only grammar edit must leave
every registered doctrine green, **and** a real semantic edit must still be seen. The second
assertion is the load-bearing one — without it, deleting the freshness check entirely would satisfy
the first.

⚠️ **What remains, honestly.** `GENERATED-REPRODUCIBILITY` still needs a human to run
`--rebaseline` after a green tier 2 — the same *stale + green ⇒ re-stamp* cell automated above, in
a doctrine that has not adopted it yet.

⚠️ **And the honest bound on the census itself.** The population was first sized by a
key-name classifier, which the adjudication corrected **in both directions**: five contracts
whose "derived" fields turned out to be run configuration and performance budgets, and one
`.env` baseline holding seven derived expectations that a `*.json`-only sweep could not see
at all. A key-name classifier is the wrong basis for the closed side of a ratchet, because
its blind spot is silent and in the passing direction — so the register closes over the
**directory**, where membership is a filesystem fact.

---

---

## 4. Outputs

A gate produces four kinds of output, with different audiences and lifetimes.

| output | audience | lifetime |
|---|---|---|
| **exit code** | the caller | immediate |
| **`summary.txt`** | a human triaging a failure | until the next run |
| **`summary.json`** | downstream gates | until the next run |
| **`logs/<stage>.log`** | a human root-causing a failure | retained on failure, often pruned on success |
| **`work/`** | downstream gates, and the gate's own later stages | until the next run |

Two conventions are load-bearing:

**Successful runs may prune, failed runs must retain.** `ci_workflow_local_gate`
deletes its export directory on success and keeps it on failure — the evidence is
only interesting when something broke. `PGEN_CI_WORKFLOW_LOCAL_KEEP_RUNS=1`
overrides.

**Logs are bounded where the producer is verbose — and the loudest producer was
silenced rather than merely bounded.** The regeneration recipe used to run the
generator with `--debug --trace`, so one preparation captured in full measured
**7.1 GB**: harmless on a 3.6 TB volume, fatal on a hosted runner with ~14 GB
free, and streamed into the Actions log of every workflow that regenerates. A
step whose output is truncated is a step whose failure evidence may not survive,
which is the opposite of what a gate flow is for.

Those flags left the shipping path in `CI-PARITY-GATE-ROT.31`. The same sequence
now emits **14.19 MB**, and all but 4 838 B of that is one `ast_pipeline` cargo
rebuild — a **485.7×** reduction end to end, with every generated artifact
byte-identical across the change (33 of 33, against a same-session determinism
control). `FLOW-INTEGRITY` invariant (10) fails any tracked Makefile line that
invokes `--generate-parser` while carrying `--debug` or `--trace`, so they cannot
drift back.

The trace was moved off the default path, not deleted. Any generation target
takes the engine's existing verbosity knob:

```bash
PGEN_TRACE_VERBOSITY=debug make -C rust SHELL=/bin/bash focus_systemverilog
PGEN_TRACE_VERBOSITY=high  make -C rust SHELL=/bin/bash regenerate_generated_parsers
```

`debug` reproduces exactly what `--debug --trace` used to force (21 955 687 B on
`focus_json`, against 21 955 519 B measured direct from the old flags); `high`
reproduces the old bootstrap level. The parity gate still bounds its capture to
the last 4 MiB — now cheap insurance rather than the thing standing between a
hosted runner and its disk.

---

## 5. The artifact hand-off protocol

This is the intricate part, and the part that has produced the subtlest defects.

An aggregate often already has an artifact a sub-gate would otherwise spend
minutes reproducing. The protocol for saying so:

```bash
PGEN_SV_FAMILY_STATUS_EXISTING_SV_PARSER_AGGREGATE_STATE_DIR="$SV_STIMULI_AGGREGATE_CONTRACT_STAGE_STATE_DIR" \
  make -C rust SHELL=/bin/bash sv_parser_family_status_gate
```

The consumer branches on it:

```bash
if [[ -n "$EXISTING_SV_PARSER_AGGREGATE_STATE_DIR" ]]; then
    sv_parser_gate_state_dir="$EXISTING_SV_PARSER_AGGREGATE_STATE_DIR"   # reuse
else
    run_logged "sv_parser_aggregate_contract_gate" …                     # produce it
fi
```

**23 of the 91 gate scripts accept hand-offs.** The semantics are exactly:

> **An empty value means "not supplied — produce it yourself".
> A non-empty value means "this artifact exists; do not produce it".**

### The three legitimate shapes

1. **Empty** — `"${PGEN_SOTA_EXISTING_VHDL_STIMULI_QUALITY_STATE_DIR:-}"`. The
   sub-gate produces its own artifact. This is the default and the correct shape
   when the caller has nothing to offer.
2. **An in-run stage directory** — `"$SV_STIMULI_QUALITY_STAGE_STATE_DIR"`, a
   directory this same run produced a few stages earlier. This is the reuse the
   protocol exists for.
3. **An operator-supplied directory** — passed explicitly by someone who knows the
   artifact is current.

### ⛔ The shape that is always wrong

```bash
# NEVER do this:
PGEN_..._EXISTING_SV_SYNTAX_CLOSURE_STATE_DIR="$RUST_DIR/target/sv_syntax_closure_gate"
```

That is a gate's **standalone default** directory. It exists only if somebody once
ran that gate by hand. Pointing a hand-off at it asserts *"this artifact exists"*
on the strength of a hope, and it fails two ways:

- **On a clean tree the directory is absent.** The value is non-empty, so the
  consumer skips the branch that would have *produced* the artifact, and then dies
  asserting on a file nothing wrote. A default that turns "not supplied" into
  "supplied but nonexistent" **disables the machinery that would have made it
  real**.
- **On a developer machine the directory often exists, and is old.** Measured
  2026-07-28: a `sota_exit_gate` run consumed
  `rust/target/sv_syntax_closure_gate/summary.txt` dated **three days earlier**.
  Had the sibling directories also been present, the run would have gone **fully
  green on evidence of unknown vintage** — the release gate certifying today's tree
  with last week's proof, leaving no red to notice.

### The provenance rule

A hand-off is now **verified, not trusted**:

1. the directory and its `summary.txt` must exist and be non-empty — refused up
   front, naming the caller's variable, rather than dying later on a confusing
   downstream assertion;
2. when the caller declares a run epoch via `PGEN_GATE_ARTIFACT_MIN_EPOCH`, the
   artifact must be **at least that new**. Artifacts produced earlier in the same
   run pass; a pre-run leftover is refused.

The aggregate exports that epoch once, at the top of the run:

```bash
export PGEN_GATE_ARTIFACT_MIN_EPOCH="$(date +%s)"
```

Exported rather than passed per call, so a hand-off added later inherits the
guarantee without anyone remembering to wire it. Standalone operator runs set no
epoch and keep today's behaviour — inventing a reference point there would refuse
legitimate reuse.

> **Portability note, learned the hard way.** Reading an artifact's mtime is not
> portable: BSD `stat` spells it `-f %m`, GNU coreutils spells it `-c %Y` and reads
> `-f` as *file system information*, which **succeeds** at printing six lines of
> block counts. A BSD-first chain on a GNU host does not fall through — it captures
> that block as the "timestamp". Try both and **validate the result is a bare
> integer**; a reordered guess is still a guess.

### The measurement-parameter rule — for an artifact that is *tracked*, not handed off

The rule above governs an artifact passed **between gates inside one run**. A different
rule governs the artifacts a run **publishes into the repository** — the external-corpus
characterizations under `stimuli/<family>/characterization/`, which are graduation
oracles: the adjudication manifest and the whole rejects-valid burn-down are computed
from them.

For those, recording the provenance is only half the job. Writing down *how* a number
was measured buys nothing if the next run never reads it back — and for a while, nothing
did:

```bash
stimuli/run_external_corpus.sh sv          # the documented invocation
```

All three tracked artifacts record `60 8 0` against
`rust/target/release/parseability_probe`. The script's own defaults were **20 s** against
`rust/target/debug/parseability_probe`, and one corpus file parses in **12 s release vs
127 s debug**. So the documented command re-measured the corpus under a ~10× slower binary
at a 3× tighter deadline and published the result over the tracked oracle without a word.

⛔ **The direction of the error is what makes it a bar defect, not a nuisance.** A file
that times out is later adjudicated `divergence:explained_timeout` and *leaves*
`unexplained_rejects_valid`. So a slow machine **improves the burn-down number** — the
parser looks better because the hardware was busier. Nothing guarded that direction.

Since `SV-CORPUS-GRAD.3.27` the recorded parameters **bind**:

| the caller… | the runner… |
|---|---|
| omits an argument | **adopts** the value from the artifact's provenance block |
| supplies a *matching* value | proceeds |
| supplies a *differing* value | **refuses, exit 5**, printing both sets, before parsing anything |
| has no tracked artifact yet | uses the script defaults, and says so |

Two explicit escape hatches, both loud:

```bash
PGEN_CORPUS_OUT_DIR=rust/target/scratch stimuli/run_external_corpus.sh sv   # measure, then DIFF
PGEN_CORPUS_REBASELINE=1              stimuli/run_external_corpus.sh sv 30  # new baseline, on purpose
```

A third variable serves a caller that measures both SystemVerilog lanes into scratch (the corpus conformance
check does). The `sv2005` lane does not search for its files: it reads a list that the adjudicator derives from the
`sv` lane's results, by default the list the last release left on the machine. `PGEN_CORPUS_LANE_LIST=<path>` hands
it another list. It is refused (exit 6) without `PGEN_CORPUS_OUT_DIR`, because the canonical report is measured
from the canonical list, and for any other lane, which would ignore it without a word.

Two supporting properties make the comparison the refusal protects actually practical:

- **Every timeout is re-run alone** at the same deadline before it is recorded, because a
  timeout under `-P 8` is a claim about the machine as much as about the parser. Per-file
  durations land in a `durations.tsv` sidecar — never as a fourth column of `results.tsv`,
  whose three-field shape three consumers unpack positionally and a fourth silently skips.
- **Both artifacts are sorted** by `(sub-corpus, path)`. `xargs -P` appends in completion
  order, so the tracked file's row order used to be nondeterministic: a re-run with
  identical verdicts still produced thousands of moved lines. An oracle you cannot diff
  against its own replacement is one nobody diffs.

### The identity block — a corpus artifact dates itself, and says when not to trust it

The parameters answer *how* the number was measured. A second block answers the
question that decides whether the number still means anything: **which parser produced
it**. Every characterization report carries one.

```
| input           | repo-root-relative path                    | sha256      |
| parse binary    | rust/target/release/parseability_probe     | 7a9aac1d…   |
| grammar         | grammars/systemverilog.ebnf                | 037a9553…   |
| generated parser| generated/systemverilog_parser.rs          | ad13eb08…   |

Measured at `HEAD` = `2f330461` (2026-08-31).
```

Re-hash those three files. If any digest differs, the report no longer describes your
tree, and the honest act is to re-measure rather than to quote — which is precisely what
`CORPUS-CENSUS-CURRENCY` mechanises for the families wired to it. The
`Measured at HEAD` line adds a second axis: a commit id, plus a `+dirty` suffix when the
measurement was taken over uncommitted work.

⛔ **`+dirty` is a claim about this run's *inputs*, never about its own output — and that
distinction is not pedantic.** SystemVerilog publishes **two** lanes into one directory,
`sv` and `sv2005`, and the order between them is forced: the `sv2005` lane parses only
the files listed in `v2005_lane_files.tsv`, which the adjudicator derives from the `sv`
lane's `results.tsv`. Lane 2 therefore always runs after lane 1 and always finds lane 1's
freshly-written report uncommitted. While the dirty test was a bare repo-wide
`git status --porcelain`, that made a clean two-lane promotion **impossible**: measured on
a tree clean at `2f330461`, the `sv` lane stamped `2f330461` and the `sv2005` lane —
15 seconds of parsing later, against a byte-identical parse binary, grammar and generated
parser — stamped `2f330461+dirty`, on the strength of one status line naming the sibling
lane's report.

The test is now scoped: the family's own characterization reports are excluded, because
they are this runner's output and no parse reads them. Everything else still stamps
`+dirty` — a modified grammar, a modified corpus submodule, a modified copy of the runner,
an untracked file anywhere.

⭐ **The exclusion is by exact path and never by directory.** `v2005_lane_files.tsv` is
tracked, lives in that same directory, and *is* an input to the `sv2005` lane; a
directory-scoped exclusion would have silenced the one row that must stay loud. The
regression control that pins this drives a modified `v2005_lane_files.tsv` through the
predicate and requires `+dirty`.

### Keying the grammar arm on meaning, not bytes

Arm (3) of `CORPUS-CENSUS-CURRENCY` re-hashes the grammar the report was measured against. Until
`SV-CORPUS-GRAD.13r` it hashed **bytes**, so one `#` comment in `grammars/systemverilog.ebnf`
blocked a commit until both SV lanes had been re-measured and re-stamped — four corpus runs and two
commits for zero moved artifacts. Over the whole SV history, 4 of the 11 revisions at which the
report was stale by bytes were exactly this class.

The report may now carry a second grammar row, the **semantic** digest — sha256 of the EBNF
frontend's own `raw_ast` envelope, the definition `check_baseline_identity.sh --digest ebnf_raw_ast`
owns and two other doctrines already key on:

```text
| grammar         | grammars/systemverilog.ebnf | b2ca001f…   |   <- bytes
| grammar raw ast | grammars/systemverilog.ebnf | 891b02cb…   |   <- what the code generator consumes
```

When the schema declares that row (`grammar_semantic_identity_row`) and the digester can run, the
verdict is the semantic comparison: a moved envelope is the same hard failure as before; bytes moved
with the envelope unchanged is a **note** — the language in the tree is the language the report
describes, and no re-measure is owed. This is not a loosening: any production, terminal or
annotation change moves the envelope. A report without the row, or a tree without the debug
`ast_pipeline`, is judged on bytes exactly as before and says so.

The bank (`docs/tasks/artifacts/sv_corpus_grad/semantic_grammar_identity/probe.sh`) drives the
founding pair on report fixtures with every digest derived from the git blobs at run time — `.13p`'s
real grammar fix must fail, `.13q`'s comment must be a note — and includes the arm that **removes**
the semantic row and requires the note to become a breach again, so the relief is earned by the row.

### The dump the report describes — output identity for an untracked artifact

An identity block answers *"was this report measured against today's tree?"*. It cannot answer
*"is the raw dump I am about to adjudicate the one this report describes?"* — and for the
SystemVerilog lanes that second question is the load-bearing one.

`results.tsv` and `positions.tsv` are `.gitignore`d, deliberately: 1.4 MB and 560 KB of regenerable
intermediate whose durable claims are the tracked report and the tracked manifest. The consequence
nobody had drawn is that they therefore carry **neither an identity block nor a history**. Nothing
on disk can say when a copy was produced, against which parser, or that it has drifted — and they
are the input to every number the SystemVerilog campaign publishes. Measured: one row sat `fail` for
three days after the construct was fixed, so the published defect bar counted a defect that no
longer existed.

The fix is that the report and the dump are **two outputs of one run**, so the run digests the dump
into the report:

```text
| input              | repo-root-relative path                        | sha256    |
| parse binary       | rust/target/release/parseability_probe         | a4de90fd… |
| grammar            | grammars/systemverilog.ebnf                    | b2ca001f… |
| generated parser   | generated/systemverilog_parser.rs              | c09b4eda… |
| results (output)   | stimuli/sv/characterization/results.tsv        | ed240b8f… |
| positions (output) | stimuli/sv/characterization/positions.tsv      | 02f49b65… |
```

The three INPUT rows say the report still describes your tree; the two OUTPUT rows say the dump on
your disk is the one these numbers describe. `stimuli/sv/adjudicate_external_corpus.py` re-hashes
them once per lane, before either lane reads a row, and **refuses** on a mismatch — naming the exact
re-run. A report with no output row is reported `NOT EVALUATED`, loudly: an older tree adjudicates
exactly as it did before, and says so.

⛔ **Why a digest and not a reconciliation.** Holding the report's per-sub-corpus verdict *counts*
equal to the dump looks equivalent and is not: two files swapping verdicts inside one sub-corpus
**cancel**, and the counts are identical either way. That is a trap this repository has already paid
for once, in a corpus diff that compared `(sub-corpus, verdict)` multisets and had to be re-keyed
onto the path. A digest has no such hole.

The two mechanisms compose and neither replaces the other: `CORPUS-CENSUS-CURRENCY` holds the
**report** to the tree, and this holds the **dump** to the report. Bank:
`docs/tasks/artifacts/sv_corpus_grad/outcome_identity/probe.sh` (8 arms — six driving the predicate
directly, two driving the real adjudicator end-to-end, because a correct function nothing calls is
the reachability defect wearing a check).

### Wiring a family to the census gate — and why a denominator must be counted the producer's way

`CORPUS-CENSUS-CURRENCY` reads every entry in `corpus_census`
(`rust/test_data/grammar_quality/family_status_block_v0.json`) whose `checked_by` names
`scripts/check_corpus_census.sh`, so adding a family is a schema edit, not a code
edit. SystemVerilog carries **two** entries: a `verdict_coverage` one, checked by
`check_sv_corpus_denominator.sh`, which publishes the adjudicated tuple the family
status block renders; and a `raw_parse` one, `systemverilog_raw_parse`, which is what
gives it the identity and staleness arms. They coexist because
`scripts/report_family_status.sh` looks the schema up by exact family **name**, so the
second key is invisible to the status producer by construction.

Wiring SystemVerilog in for the first time made the gate fail, and both failures were
the gate's:

- **The denominator arm counted files the parser is never handed.** The producer
  collects with `find … -type f`, meaning *regular* files; the arm walked the tree and
  tested only the suffix, so it also counted **symlinks** — 37 of them, in `friscv` (5)
  and `opentitan` (32), confirmed independently by `find -type l` and by git's own mode
  bits (`git ls-files -s`, mode `120000`) inside each submodule. ⭐ The same census over
  the VHDL corpora reads **zero**, which is exactly why the arm had been green since it
  shipped: it agreed with the producer by accident of what those corpora contain, not by
  construction. The count is now `stat.S_ISREG(os.lstat(...))` — `os.path.isfile`
  *follows* symlinks and would not have fixed it.
- **A sub-corpus is not always `<corpus_root>/<name>`.** SystemVerilog folds a
  pre-submodule vendoring of `uvm-core` — 174 sources at `stimuli/sv/uvm` — into the
  bulk universe, so composing the path from the name alone pointed at a directory that
  does not exist and the arm reported the member *not evaluated*, silently narrowing the
  denominator it exists to guard. A declared `sub_corpus_dirs` map now overrides the
  composed path.

> ⛔ **The transferable rule: a gate that re-implements its producer's population will
> agree with it until a corpus contains the thing they disagree about.** Both arms are
> now pinned by self-test controls that build a real probe tree — a regular source, a
> symlinked source, a symlinked directory, an unrelated extension — and hold
> `find -type f` and the gate equal on it. The old suffix-only reading is kept as the
> RED control, so a change that stops the arm discriminating fails the gate's own
> self-test rather than passing quietly.

#### `denominator_source` — some producers do not walk a directory at all

That transferable rule has a sharper form, and SystemVerilog's **second** lane is where
it bites. `stimuli/run_external_corpus.sh` collects with `find` for the `sv` and `vhdl`
lanes — and for `sv2005` it reads a **list**, `v2005_lane_files.tsv`, which
`stimuli/sv/adjudicate_external_corpus.py` derives from the `sv` lane's own results (a local
output of that run, not in Git since 2026-11-19: a checkout that has none says so by name). A
denominator arm that walks `stimuli/sv/subs` for that lane is not re-deriving the
producer's population; it is computing a different one and comparing it to a report that
never claimed it.

So the source is **declared**, exactly as `sub_corpus_dirs` is:

| `denominator_source` | the population is… | who uses it |
|---|---|---|
| `filesystem` *(default)* | every regular file under each declared sub-corpus matching `file_extensions` | `vhdl`, `systemverilog_raw_parse` |
| `lane_list` | every row of the list the producer reads (a local output of the lane's run) | `systemverilog_v2005_raw_parse` |

Omitting the field keeps the walk, so every entry written before it exists behaves
byte-for-byte as it did.

⛔ **How wrong the walk is, measured rather than asserted.** Under the `sv2005` lane's
*own* `-name '*.v'` extension set — the reading most favourable to the walk — it reads
**360 / 3 799 / 341** where the report publishes **356 / 1 909 / 341**:

| suite | published (lane rows) | `find -type f -name '*.v'` | `find` over `.sv`/`.svh`/`.v` |
|---|---|---|---|
| `ispras-sv-tests` | 356 | 360 | 1 266 |
| `iverilog` | 1 909 | 3 799 | 3 799 |
| `sv2v` | 341 | **341** | 953 |

Two of three suites breach on the narrow reading and all three on the wide one — and
`sv2v`'s agreement is an **accident**: the two sets there are byte-for-byte identical
because every `.v` file in that suite happens to be in the lane, which is a fact about
that corpus and not about the rule. A gate that took the green row as confirmation would
have been reading a coincidence.

⭐ **`lane_list` is a re-derivation, never a skip** — an arm that opts out is
`GATE-REACHABILITY` wearing a census. It counts the list per suite and holds the
published rows equal to it in **both** directions, holds the total equal to the totals
row, and then confirms every listed path is a regular file the producer could have been
handed. An unimplemented source **refuses** rather than falling back to the walk, and a
declared list that is missing is a **breach**: a census whose population cannot be
re-derived is not current.

The bank is
`docs/tasks/artifacts/sv_corpus_grad/v2005_lane_denominator/probe.sh` (9 arms, ~2 s).
Every arm drives the gate through its `PGEN_FAMILY_STATUS_SCHEMA` seam against **copies**
of the lane list, so no tracked file is mutated at any point — and **arm 0 is the
founding measurement re-derived**: the same report under the `filesystem` source goes
RED, which is what makes the green arms evidence rather than silence.


---

## 6. Invocation — who actually runs what

A gate that nothing invokes is indistinguishable from a gate that does not exist.
This repository found three such gates by accident, one per session, before it
started measuring. The inventory:

```bash
bash scripts/check_gate_reachability.sh --report
```

It derives the whole picture on every run — the universe of targets from
`rust/Makefile`, the edges from the Makefile, the gate scripts, the tracked
workflows, the git hooks and `COMMIT.md` — and sorts targets into three tiers.

| tier | invoked by | count today |
|---|---|---|
| **AUTOMATIC** | a git hook, or a workflow on `push`/`pull_request` | 14 |
| **OPERATOR** | an aggregate, or a `workflow_dispatch`-only workflow | 79 |
| **ORPHAN** | nothing at all | 31 (+1 policy-only) |

> ⚠️ **The automatic tier is thin, and that is the single most important fact about
> this flow.** It was **zero** until 2026-07-30, when `DONE-BAR.4` enabled `push:`
> on the three lanes that need no `generated/` regeneration and so run on a bare
> checkout — `branch-protection-contract-gate`, `fixed-point-gate` and
> `mdbook-docs-gate`. Those three, plus `parser_books_gate` and the ten per-parser
> book gates `mdbook_docs_gate` pulls in, are the whole automatic tier.
> The other 11 tracked workflows stay `workflow_dispatch`-only, and
> `memory-architecture-gate.yml` — the only one also on `pull_request` — runs the
> doctrine driver and no `make` target at all.
>
> ⭐⭐ **That boundary was once exact, and it has been deliberately broken — the
> history is the useful part.** Re-derived over all 16 tracked workflows in
> 2026-08-25, the automatic tier was EXACTLY the subset needing no regeneration:
> 12 `workflow_dispatch`-only, all 12 carrying the regeneration step; 4
> auto-triggered, none of them doing so — coinciding with no exceptions. That
> looked like a design rule. It was a **consequence of a cost constraint**, and the
> constraint expired: this repository was made public, and
> `gh api …/actions/runs/<id>/timing` reports `billable.UBUNTU.total_ms = 0` for a
> 103-second run, so standard-runner minutes are free.
>
> `lib-unit-test-gate.yml` is therefore the first regeneration-carrying lane on the
> automatic tier, and the partition no longer coincides — 5 auto-triggered, one of
> which regenerates. (A sixth joined on 2026-11-19: `books-site`, which builds the
> eleven books and publishes them as the repository's Pages site; it regenerates the
> parsers first, for the debug `ast_pipeline` that renders each parser book's Grammar
> Reference. It runs no gate target, so it moves none of the counts below.) **Trigger choice is now an engineering question, not a billing
> one:** does this lane run correctly on a bare checkout, and will its red be read?
> The second half is not rhetorical — the tier's only doctrine lane had been red on
> `main` for 11 days when that promotion was proposed
> (`CI-PARITY-GATE-ROT.47`), and it was fixed *first*, because adding a lane to a
> tier nobody reads is how a red becomes furniture. **The
> automatic layer covers the <!-- DOCTRINE-COUNT -->51<!-- /DOCTRINE-COUNT --> enforced doctrines and 14 of the 118 gate
> targets.** Every other proof lane in this chapter runs only when a human asks —
> the 79 operator-reachable ones exactly as much as the 31 orphans.
>
> ⛔ **Read those counts from the instrument, not from here.** Four prose copies of
> this table's figures went stale the day `DONE-BAR.4` landed and still asserted a
> zero automatic tier two weeks later, while `--report` had been deriving 14 on
> every run — tracked as `CI-PARITY-GATE-ROT.36`.
>
> ⭐ Even that doctrine coverage was partial until 2026-07-29: the workflow named
> five enforcers **individually**, so 8 of the then-13 registered doctrines had no
> automatic lane, and a doctrine added afterwards silently got none. It now invokes
> `scripts/check_doctrines.sh`, so the roster is *inherited* from the registry
> rather than re-typed — and invariant 8 below fails the build if that regresses.
> ⚠️ Five of the eighteen judge a **staged diff** and a hosted push has none, so
> they exit 0 having evaluated nothing; the driver prints a `scope:` note naming
> them, because a green tick must not imply they were satisfied.
>
> A direct consequence: **wiring an orphan into an aggregate or a paused workflow
> moves it from ORPHAN to OPERATOR and makes nothing run.** It is worth doing when
> a lane is cheap enough to ride along with something people already run; it is not
> a substitute for the automatic tier.

Every orphan and policy-only target — the check prints the count on each run, `27 orphan + 1
policy-only` since `DONE-BAR.3e` wired the SystemVerilog preprocessor's two differential gates into
the family's own umbrella (2026-10-08, the same day `.3d` wired the three combined-telemetry contract
gates) —
carries a recorded disposition in
`rust/test_data/grammar_quality/gate_reachability_register_v0.json`. This is a
ratchet, not a report: the orphan set is re-derived every run, an untriaged orphan
fails the check, and a register entry that no longer names an orphan fails too, so
the exemption list can neither be bypassed nor quietly accumulate.

⛔ **A target named inside a check script's error MESSAGE is not invoked by it, and
reading it as an invocation is worse than cosmetic.** `check_generated_reproducibility.sh`
prints an actionable refusal ending `make -C rust SHELL=/bin/bash
generated_reproducibility_gate`; because that message spans lines, the line-by-line
reader took its third line for a command and certified the target reachable in the
strongest class. The ratchet is two-sided, so the false badge then *blocked* the
honest `accepted-operator-invoked` disposition — a mis-classification that keeps the
truth out of the register. `CI-PARITY-GATE-ROT.34` fixed the **reader**, never the
message: a refusal that does not say how to fix itself is a worse refusal. The
reader now models the four contexts a shell body has — `NORMAL`, `'…'`, `"…"` (with
`$(` and backticks re-entering `NORMAL`) and heredoc bodies — and suppresses only
lines that *begin* inside a quoted string or heredoc payload, so a quoted command
word such as `bash "$ROOT/scripts/x.sh"` keeps its edge. Six synthetic ground-truth
arms replay the defect and the three live corpus shapes a naive quote-parity fix
breaks; each was watched failing against a mutated reader before being trusted.

---

## 7. How this flow has actually failed

Thirteen distinct shapes, all measured, all from real incidents. A new gate should be
read against this list.

### 1. A check that *cannot run* and returns green

`ci_workflow_local_gate` accepted any string as a workflow filter. A mistyped name
skipped all eleven replays and printed `✅ … parity gate passed` with exit 0 — and
because the 33 audits *had* run, the green looked earned.

**Rule:** an unknown selector, or a run that ends up doing zero work, must refuse
and print the roster.

### 2. A check that *cannot see* and returns green

`generated_clippy_correctness_gate` lints the generated parsers. In a clean
checkout `generated/` is absent, so `--features generated_parsers` compiles zero
parsers and a naive lint reports zero findings.

**Rule:** verify the subject was actually examined — that gate reads cargo's own
build-script cfg census — and **exit 2 rather than 0** when it was not.

### 3. A check that *nothing invokes*

`ast_dump_contract_gate` was red for four sessions. No aggregate, no workflow and
no hook referenced it, so nobody found out.

⛔⛔ **And the same failure had a much larger sibling nobody had looked for: the crate's own
unit-test suite.** `ENGINE-UNIVERSAL-SERVICES.46` (d) ran
`grep -rn 'cargo test' .github/workflows/ rust/scripts/sota_exit_gate.sh scripts/check_doctrines.sh`
and got **nothing** — so ~1 130 tests were run by no gate, no doctrine and no workflow, and four
were red on HEAD, one of them for 403 commits. The lesson generalises past gates: **anything that
can go red is a check, and a test suite is the one everybody assumes someone else is running.**
Closed by `lib_unit_test_gate` (§Layer 3), and `GATE-REACHABILITY` refused the new target as
*"invoked by NOTHING"* until it was wired, which is this rule catching its own repair.

⭐ **The finding's own first statement was over-broad, and the correction belongs here because it
is the same failure a third time.** It said the command appeared *nowhere* unfiltered. A closed
census over every tracked file found two unfiltered invocations — `test-parser` and 14 experiment
batteries — neither of them a gate, neither invoked by anything. ⇒ **"nothing runs X" is a census
claim about a population you must first close**, and three-paths-and-a-Makefile is not a
population.

**Rule:** §6. Be reachable, or carry a recorded disposition.

### 4. A check that *requires a defect in order to pass*

`sv_failure_context_contract_gate` asserted *"at least one generation
failure-context excerpt"* against a surface whose contract is documented
one-profile, one-sample and whose parser accepts its own generated sample. It
could only pass **if the parser rejected its own output**: it passed when the
system was broken and failed when it worked.

**Rule:** a zero must be **earned**, not forbidden — require that the surface was
exercised (`attempts_total >= 1`), that the zero is consistent (no rejections and
no errors), and that a present excerpt is well-formed. That is strictly stronger:
it fails on a vacuous run and on a broken capture path, neither of which the
"at least one" form could distinguish from a healthy one.

### 5. A check that *reuses evidence it did not produce*

§5. The aggregate consumed a three-day-old artifact as current proof.

**Rule:** a hand-off proves its provenance or refuses.

### 6. A metric that stopped meaning its own name

The closed-loop stimuli gates report `resolved_targets` by grepping the pipeline's
`Target-driven generation: resolved N/M targets` line. Correct when written — but
`SV-EXH-PROOF.7.4.3` later appended a **second pass** to the same invocation, the
minimal-witness pass, which resolves more of the same targets and reports them on
its own line. Nothing updated the reader.

So `resolved_targets` became a snapshot taken *before* the last pass, while
`final_targets` stayed the residual measured *after* it. The downstream assertion
`resolved + final == initial` — a true statement about the pipeline — went
permanently false: `723 + 31 != 1033`, when the loop had in fact resolved 1,002.

⭐ **The gate went red because the pipeline got better**, and stayed red invisibly
for two months because it is reachable only from `sota_exit_gate`, which had never
got that far.

**Rule:** a metric read out of a log is a **coupling to a pass structure**, and the
coupling must be checked, not assumed. The reader now requires the final pass's
line to be present (absent ⇒ refuse — reporting an intermediate figure is worse
than refusing), and cross-checks that its baseline and total agree with the earlier
pass, so appending a stage tears the check instead of silently shifting a number.
And an accounting invariant belongs at the **producer**, where it covers every
grammar, rather than in one family gate that covers one.

### 7. A value read from prose when a structured artifact was sitting next to it

Every stimuli gate ends by `cat`-ing its own `summary.txt`, so its **stage log**
contains that block *plus every other line the gate printed*. The flagship aggregate
read the SystemVerilog and VHDL closed-loop telemetry — 52 values — out of that log
with `sed -nE "s/^${key}: (.*)$/\1/p" | tail -n 1`.

Two things were wrong with that, and only the second one had already broken something:

1. **The log is ambiguous.** Measured on a real run's artifacts, **20 of 155** SV keys
   and **20 of 74** VHDL keys match more than one line — the gate's own banner echoes
   the same keys before the summary. `tail -n 1` is right only for as long as the
   summary stays the last thing printed, which is failure 6 waiting to happen again.
2. **The log is not always there.** When the aggregate is pointed at an existing stage
   state dir (`PGEN_SOTA_EXISTING_*_STATE_DIR`) it does not re-run the stage — it runs a
   `test -s .../summary.txt` probe, and `run_check` redirects that probe's output *over
   the stage log*. The haystack became a 33-byte `Bash profile loaded successfully`, so
   **22 SV telemetry values were published as `unknown`** while the aggregate printed
   `✅ SOTA exit gate passed.` — with every one of those values present in the
   `summary.txt` right beside it.

⭐ The VHDL reader escaped **by luck**: it tried the log first but had the artifact as a
fallback, so an empty log fell through to the right answer. Two stages of the same
aggregate, the same shape of data, one silently wrong — *a family whose telemetry is
correct by accident is not evidence that the reader is correct.*

**Rule:** **a gate reads the structured artifact its producer wrote, and falls back to
prose only when that artifact does not exist.** The log is a human surface; the
`summary.txt`/`summary.json` is the interface (§1, *The summary contract*). And when the
two disagree, that is a **finding to report**, not something a selector should quietly
resolve — the aggregate now asserts every key in a stage's artifact against the log and
fails naming each divergence, so drift becomes visible instead of merely harmless.

### 8. A consumer that outlived its producer's schema

`LANG-CAPABILITY-AUDIT.10.6` retired the Perl arm of the EBNF frontend dual-run gate.
The producer stopped emitting four keys. **Five** gate scripts kept reading them, and
`jq -r '… | .absent_key'` does not fail — it prints the bare word `null`.

The damage was not uniform, and that is the whole lesson. The same missing value
reached three different consumption shapes in one script:

| site | shape | outcome |
|---|---|---|
| `assert_equal "pass" "$…"` | string compare | **fails loudly** — `"pass"` ≠ `"null"` |
| `--argjson … "$…"` into the summary | publish | **publishes `null`** — a reported value for a measurement that no longer exists |
| `(( rust_rule_count < perl_rule_count ))` | bash arithmetic | **passes vacuously** — `(( ))` reads `null` as an unset name, i.e. **0**, so `276 < 0` is false |

⭐ **The third is the dangerous one.** It is a *regression floor* — "the Rust frontend
must not report fewer rules than Perl did" — and it silently became a comparison against
a constant zero. It could never fire again. Fixing the loud two without noticing it would
have restored a green gate with a dead assertion inside it, which is failure 2 all over
again.

Measured directly: `bash -c 'a=276; b=""; (( a < b )) && echo LT || echo GE'` → `GE`,
`rc=0`.

**Rule:** **an extraction must distinguish "the producer measured null" from "the producer
no longer emits this key".** The reader now goes through a helper that refuses an absent
key, a null value, or anything but exactly one matching entry, naming the key — so the
next schema change is loud in *every* consumer rather than loud in some and silent in
others. And when a comparison loses its second operand for good, **delete it and say so**
(`dual_run_regex_cross_frontend_floor: retired` is published in the summary) rather than
leaving arithmetic that implies a floor nobody is computing. A one-sided ratchet against a
pinned baseline is an honest replacement — a constant right-hand side cannot go null —
but it must not be described as the cross-implementation check it replaced.

### 9. A check that compares a *verdict* where the claim is about *output*

For most of its life the EBNF frontend dual-run gate asserted that the parser generated
from `grammars/ebnf.ebnf` **accepted** each tracked grammar — `12/12`, and green. The claim
the project actually needs is stronger: that generated parser is meant to *replace* the
hand-written frontend, and a replacement must produce the **same output**, not merely
agree that the input is well-formed.

The distinction is not academic. `LANG-CAPABILITY-AUDIT.10.6` part 2 built the missing
output-level differential (`pgen::ebnf_envelope_differential`, §*Where the pieces live*) and
it found two live `grammars/ebnf.ebnf` defects **on its first run** — both of which parse
`Ok`, which is exactly why years of verdict-level green never saw them (both are repaired, and the differential allows
no difference at all now):

| defect | what a verdict-level gate saw | what the envelope differential saw |
|---|---|---|
| `regex_flags := /([gimsuyx]*)/` matches across trivia | `Ok` | `a := /x/ members /y/` resolves the reference to **`embers`**; `xylophone` loses **two** characters |
| a leading `@annotation` binds to the previous rule | `Ok` | **47** annotations across the tracked grammars steer the WRONG rule |

⭐ **The rule:** when a gate's *purpose* is a claim about equivalence, an accept/reject
comparison is not a weak version of that claim — it is a **different claim**, and passing it
says nothing about the one you meant. Ask what a green run would let you *do*: if the answer
is "replace one implementation with the other", the gate has to compare what they produce.

⚠️ The corollary is that the new instrument's own first RED is as likely to be the
instrument as the subject — which is why it carries a **positive and a negative control**
and refuses to publish if either misses (§*The contract for a new gate*). Two of the first
sweep's ~100 divergences were the projection's own bugs, and the positive control is
precisely what distinguishes those from findings.

### 10. A measurement that cannot say what produced it

The tracked SystemVerilog external-corpus report published a headline — `16 336 files,
59.3 % pass` — and named its instrument as *"generated by … against `parseability_probe`"*.
That basename is not an identity. It does not say which build, which grammar, or which
commit, so **the only way to challenge the number was to compare the git commit dates of
two unrelated files**: the report was committed 2026-07-25, `grammars/systemverilog.ebnf`
last changed 2026-07-26, therefore the report provably could not describe `HEAD`
(`SV-CORPUS-GRAD` § *axis-2 freshness audit*).

That reconstruction is expensive, easy to skip, and it only ever yields a *suspicion*. When
`SV-CORPUS-GRAD.10` actually re-ran the corpus, the verdict set turned out to be
**identical** — zero pass→fail, zero fail→pass across all 16 336 files. The report was stale
by provenance and correct by content, and **nothing short of re-measuring could tell those
two apart**.

⭐ **The rule:** a published measurement must carry the identity of what produced it, as
content hashes rather than a name — for this runner, the sha256 of the parse binary, the
grammar and the generated parser, plus the measuring `HEAD`. Then "is this number still
mine?" is one command instead of an archaeology, and a reader who re-hashes three files
knows immediately whether to quote it or re-run it.

⚠️ **The same leaf showed why the instrument's own settings belong in that identity.** The
`timeout` column — and only that column — moved with the per-file budget (9 timeouts at 20 s,
6 at 60 s) and with the build (4 on a release binary, whose extra speed lets two more files
finish). The pass/fail sets never moved. So a timeout is a statement about the instrument,
never about the parser, and a report that hides which instrument ran invites a budget effect
to be read as a corpus regression.

### 11. A recorded parameter that nothing ever read back

Failure 10's fix worked: the corpus reports began carrying content hashes and the
invocation they were produced with. And then that record sat there, **write-only**, for
every run that followed — because recording provenance and *checking* provenance are two
different pieces of work, and only the first one had been done.

The consequence is in the previous section: the documented bare invocation ran at the
script's defaults (20 s, debug binary) while all three tracked artifacts recorded 60 s and
the release binary, and re-published over them silently. `SV-CORPUS-GRAD.3.25` measured
the damage on one such accident — **6 rows moved into `divergence:explained_timeout`,
timeouts `4 → 10`, on a parser change that provably could not touch them.** They landed on
already-deferred rows that run, so the burn-down number happened to survive; landing on
`must_accept` rows, the identical drift would have *removed* files from
`unexplained_rejects_valid` and improved the headline.

The root cause is one line of shell. `TIMEOUT_S="${2:-20}"` collapses *"the caller asked
for 20"* and *"nobody said, so the default is 20"* into one value — so the information a
drift check would need is destroyed before any check could run. Capturing `"${2-}"` first
and defaulting afterwards is the whole fix; the refusal is what that distinction makes
possible.

⭐ **The rule:** provenance is not a record, it is a **precondition**. If an artifact
states the conditions it was measured under, the run that would replace it must be held to
them — adopt when the caller is silent, refuse when the caller disagrees. A provenance
block nobody reads back is a comment.

### 12. A check that compares across iterations without pinning what it re-read

`sv_cert_recognized_union_gate` runs the certificate pass once per seed and asserts that
every seed agrees with the first. That is a claim about the *tool* — and it only means
that if the *input* was the same each time. The gate re-reads `grammars/systemverilog.ebnf`
inside the loop and its determinism signature is ten **output** fields with no input
identity at all; its one identity call is hoisted out of the loop and checks the
*contract*, not the grammar.

So when it fired — `canonical total` 1434 at seed 0, 1433 at seeds 7 and 42 — the message
it could print was `seed=7 signature drift vs seed 0`, and every reader, including the task
leaf, reasoned about seeds. Two hypotheses were written down and both were about the tool:
per-process nondeterminism, and a seeded append site. **Measured, both are false.** The
count is `grammar.rule_order.len()`, a pure function of the loaded grammar, and a probe
that de-confounded the axes — three processes at one fixed seed, then one process per seed
— read **1434 six times out of six** on the very arm that had exhibited the variance, and
1433 three times out of three on the unmodified grammar.

What actually differed was the file. A multi-seed run takes minutes; an ordinary
apply-and-revert of an experimental grammar arm lands inside that window. The gate's own
arithmetic said so from the start and nobody performed the subtraction: it recorded
`unmet=29` on the arm against `27` unmodified, where 27 is *nine criteria on each of three
seeds* — so the extra **+2** is exactly the two drift entries the loop appends, one for
seed 7 and one for seed 42.

⚠️ The honest bound is part of the shape: **nothing can prove after the fact which bytes
were on disk during a run that recorded no input identity.** That is the defect, not a gap
in the investigation. What is provable is that the tool is deterministic on both axes and
that the gate cannot distinguish the two causes.

A census over the repository found the shape is not unique to that gate: **five gates
assert determinism across re-reads of a mutable input, and five of five record no input
identity inside the comparison loop** — three of them sharing the identical
`first_seed_signature` idiom.

✅ **Fixed for the gate that surfaced it.** It now digests the grammar per seed, records it in the
per-seed JSON, and on drift prints one of two mutually exclusive verdicts — *the input CHANGED under
this run*, naming both digests and the file, or *the input was HELD BYTE-IDENTICAL, so this IS a
tool-side finding*, pointing at the probe that separates iteration from process. ⛔ The digest is
**evidence, never a standalone failure condition**: one that failed on its own would fire on a
comment-only edit the frontend strips — a defect this repository has already had, where a single
comment line blocked every commit. Twenty adversarial arms hold both verdicts, including the one
that makes the digest load-bearing rather than decorative: the same inputs with only the digest
equalised must flip the verdict. ⚠️ Four gates remain blind, and the census that measures them is
re-runnable rather than a claim.

⭐ **The rule:** an equality assertion across iterations must pin every mutable input *per
iteration*, and name the input when they diverge. The difference is not rigour, it is
attribution: `the GRAMMAR CHANGED between iteration 1 and 2` sends a reader somewhere
useful in one line, where `signature drift` sends them to hypotheses about a tool that was
never at fault. An unattributable RED costs exactly as much investigation as a real one and
spends it on a hypothesis space that does not contain the answer.

> The unifying principle behind all twelve: **a gate must report on its subject, and
> only its subject** — and it must report on *the claim being made*, not a cheaper claim
> nearby. It must not report on its own documentation, its own absence, somebody else's
> stale output, a quantity that has quietly stopped being the one its name promises, a
> number scraped out of prose while the producer's own artifact sits unread, or a value its
> producer stopped measuring — and when it cannot report at all, it must say so rather than
> return green. Nor may it report a number while withholding what produced it: an
> unattributable measurement can only be trusted by re-running it — and a gate that
> compares its own runs must hold the *input* still, or its disagreement names no cause.

---

### 13. A change that is provably correct on every tree you own — and broken on the one you never build

`generated/` is not tracked, so PGEN gates code on **two independent axes**: cargo
**features**, chosen by the caller, and `has_generated_*` **artifact cfgs**, set by
`build.rs` from what is present on disk. Nothing forces the two to agree, and they do not
have to: feature-gated code is routinely compiled on a tree where an artifact cfg is unset.

Which means an item gated on *artifact presence*, referenced from code gated only on
*features*, is a compile error on exactly one population — trees without the artifact — and
correct everywhere else. Every developer tree, every agent session and every warm CI job is
in the other population. On 2026-08-11 a one-line build-flow fix added `ebnf_dual_run` to
the canonical `ast_pipeline` recipe, which pulled `parse_harness_equivalence` into the
**bootstrap** build, which references `parser_registry::active_grammar_profile` — then gated
on the SystemVerilog or regex artifact existing. The repository could not bootstrap itself
for **fourteen days** — undetected for the first ten of them — dying on a single
`error[E0425]` in the command that [Getting Started](getting-started.md) says a clean
checkout must run *first*.

⭐ **The commit that caused it was not careless, and its evidence was not wrong.** Its
subject reads *"ops/build-flow, ONE recipe line; ZERO shipped bytes, generated parsers
byte-identical"* — and both halves are true. Neither is a statement about the cold path.
Evidence can be accurate, verified, and blind to the axis the change moved. That leaf had
even *named* the missing test one paragraph earlier, deferring "a cold-clone test this slice
did not take" to a later slice; the break then arrived through the recipe it had changed
rather than the ones it had not. **The missing instrument, not the missing caution, is what
let two weeks pass.**

**Rule:** when a repository has more than one gating axis, at least one gate must build in
the configuration nobody develops in. And make that reproduction *non-destructive*, or it
will never be automated: the obvious repros — wipe `generated/`, move the artifacts aside —
mutate the tree they measure, which is why the finding sat in a task file instead of in a
gate. `build.rs` already resolved every artifact through a `PGEN_*_PARSER_PATH` variable, so
redirecting all eight at a path that does not exist reaches the identical cold state with
nothing moved and nothing to restore — 6.4 s, and therefore gateable
(`cold_clone_build_gate`, §Layer 3).

⚠️ The honest bound: that gate proves the cold **compile**, not a full cold regeneration.
The end-to-end cold path is exercised by the hosted regeneration workflows, which are
`workflow_dispatch`-only by deliberate Actions-minutes policy — which is precisely why the
compile-level proof had to become automatic.

### 14. A check that measures the right population and asks the wrong question

`TABLE-ARITY-RATCHET` was founded on a real, measured defect: GFM silently **discards** the
surplus cells of an over-wide table row and silently **pads** a short one, and a shipped
contract had 26 of 197 rows losing their rightmost column. The gate compares each row's cell
**count** against its own header, over exactly the right population, and it works.

⛔ **But a count says nothing about *where* the boundaries fell.** Two distinct defect shapes
land on the declared count and are still wrong, and both were sitting in the gate's own
founding population:

1. **A cancelling pair.** In `docs/TASK_TREE.md`, `GENERATED-LINT-CORRECTNESS` had a `|`
   inside a regex code span splitting its `Status` cell in two **and** was missing
   `Current frontier` entirely — one OVER and one UNDER, netting to exactly the declared 5.
   Replayed from `9dc3289d`, the file reads **0 OVER / 0 UNDER** while three of its rows
   carry a boundary inside a code span.
2. **A boundary in the wrong place at the right count.** Four `File` cells held the tree's
   markdown link followed by an essay of frontier narration — 1 424, 435, 1 247 and
   **56 717** authored characters in a column whose header says `File`. The table *did* have
   a registered semantic predicate; it was a **substring** test (`\]\(tasks/`), and a link
   sitting anywhere in the cell satisfies it.

Both shapes were found by **semantic** signals — a column predicate and a rendered-backtick
arm — never by an arity number, and the file passed every arm that had shipped.

**Rule:** a check earns the right to be quiet only about the question it actually asks. State
the question, then ask whether the *defect class* is larger than it. Here the answer added two
arms: a **structural** one that asks where the boundaries fell (does a separator land inside a
code span?), which needs no per-table knowledge; and a **semantic** one that reads a registered
column against a **whole-cell** match plus its link target. A table with no registered predicate
is reported `NOT EVALUATED` and **counted in the summary line** — never scored as a pass.

⚠️ **Two bounds worth copying, both measured rather than reasoned.** First, scope the semantic
arm to the columns that have a predicate: swept over every cell instead, it reports 192 of 236
relative links in the shipped bug ledger as broken — and all 192 are deliberate pointers into a
sibling consumer repository that `docs/tasks/DOCPATH.md` had already
adjudicated as having no repo-relative equivalent. Second, a predicate failing on a **majority**
of its own table is an instrument defect, not a document one: it is refused as `NOT CREDIBLE`
and cannot block a commit, because predicates are *derived from healthy rows* and a majority
failure means the derivation is wrong.

## 8. What stops it drifting back

Fixing the flow is not the same as keeping it fixed, and the difference turned out
to be measurable. After every repair above had been mechanized, a census of *where
those mechanisms lived* found:

| invariant | lived in | tier |
|---|---|---|
| regeneration coverage | `ci_workflow_local_gate` | **OPERATOR** |
| workflow timeout floor | `ci_workflow_local_gate` | **OPERATOR** |
| one home for the recipe | `ci_workflow_local_gate` | **OPERATOR** |
| preparation stays on | `ci_workflow_local_gate` | **OPERATOR** |
| gate reachability | `scripts/check_gate_reachability.sh` | AUTOMATIC |

**Four of the five sat in the operator tier** — inside a gate that, per §6, nothing
runs automatically. The flow had been repaired with checks that could themselves
rot, which is the exact failure the repairs existed to end.

So they moved:

```bash
bash scripts/check_flow_integrity.sh --report
```

`FLOW-INTEGRITY` is an enforced doctrine, run by `.githooks/pre-commit` on **every
commit**. It is deliberately cheap — file reads and greps, no cargo, no build, no
network — because a check nobody minds running is a check that keeps running. It
enforces twelve invariants, each traced to something that actually happened:

| # | invariant | the incident |
|---|---|---|
| 1 | a workflow running a `make -C rust` gate declares the regeneration step — and a measured-exempt one does **not** | 14 of 15 workflows could not build |
| 2 | any job carrying that step budgets ≥ 30 minutes | the flagship budgeted 60 min for a 143-min job |
| 3 | the recipe keeps one home; no workflow re-inlines it | it was about to be copy-pasted into ten more files |
| 4 | the parity gate's preparation stays on by default | the identical default eroded once before, unguarded |
| 5 | no hand-off points at a gate's standalone default dir | a run consumed a three-day-old artifact as current proof |
| 6 | no assertion requires a defect in order to pass | a required sub-gate passed only when the parser failed |
| 7 | hand-off provenance coverage only improves | 1 of 23 consumers verify; the list may only shrink |
| 8 | the doctrine roster keeps an automatic lane **through the driver**; no auto-triggered workflow re-types enforcer names | the one auto-running workflow named 5 of 13, so 8 doctrines had no automatic lane and every one added later inherited none |
| 9 | a guard tests the artifact it actually **reads** | 6 blocks guarded on `summary.txt` then read `summary.json`; a sub-gate dying mid-run left a 0-byte `summary.txt`, so the guard read false and a 5-hour run ended on a missing-file error four lines below the real cause |
| 10 | no tracked Makefile line invokes `--generate-parser` carrying `--debug` or `--trace` | the shipping recipe asked the generator to narrate itself: **6.89 GB** per regeneration, local and streamed into the Actions log of the 11 workflows that reach it, for artifacts the flags cannot change |
| 11 | every `$(<FAM>_JSON): $(<FAM>_EBNF)` rule is guarded against GNU Make 3.81's **whole-second** mtime comparison | a grammar rewritten in the same second as the previous build's output was invisible to make: the rule was skipped at exit 0 and a probe judged the *previous* grammar. Measured across the ten families: 5 exposed on the `json ← grammar` edge, **10 of 10** on `parser ← json` |
| 12 | `rust/target/debug/ast_pipeline` is written only at its owning rule's FULL feature set (`generated_parsers ebnf_dual_run`); any narrower build in a tracked Makefile names its own `--target-dir` | the bootstrap rebuilt that path with `ebnf_dual_run` alone, so the under-featured binary was the newest file in sight, make skipped the owning rule, and on every WARM tree `regenerate_generated_parsers` — the quick-start recipe — refused in 15 s (`CI-PARITY-GATE-ROT.30`); a cold clone, which is all CI ever runs, escaped because the owning rule's prerequisites did not exist yet |

### Invariant 11 in detail — and the premise it refuted

Make 3.81 skips a rule iff `floor(mtime(target)) >= floor(mtime(prereq))`, so its
decision is *wrong* exactly when the two share a whole second and the prerequisite
is genuinely newer. The acute fix (`CI-PARITY-GATE-ROT.32`) repaired the scratch
probe path and reasoned that the minute-long families were unlikely to be hit. The
sweep measured that reasoning and found it names the wrong duration.

A sequential driver cannot touch a grammar before `make` returns, so **the gap it
must beat is the work after the target is written**, not the whole build:

| edge | the gap | measured |
|---|---|---|
| `json ← grammar` | the generator step | 0.06-28.5 s ⇒ **5 of 10 exposed** |
| `parser ← json` | the frontend step, on the *next* build | 0.006-0.111 s ⇒ **10 of 10 exposed** |

The second edge produces a *fresh* json beside a *stale* parser — the artifact the
gates inspect is current while the artifact that actually parses is not. It reaches
SystemVerilog, whose regeneration takes 28.5 s but whose frontend step takes 0.054 s.

The fix is an exact-window guard rather than an unconditional `rm`:
`scripts/make_freshness_guard.sh` removes an artifact only when make would be
provably wrong, so an up-to-date tree pays nothing. That matters because three
tracked gates call `focus_*` purely to *ensure* an artifact exists
(`sv_cert_recognized_union_gate.sh`, `verilog_2005_conformance_gate.sh`,
`rtl_const_expr_cert_gate.sh`) and would otherwise pay a full regeneration every
run. `focus_scratch` keeps the stronger unconditional `rm`, because its caller has
just edited the slot by construction — and the invariant accepts either shape.

Requiring `make >= 4.0` would fix all 65 file rules at once; it is **priced, not
adopted** — it costs every contributor an install plus a `gmake`-vs-`make` rename
through the docs, and hosted Linux runners ship make 4.x while hosted macOS runners
ship 3.81, so it buys a CI-parity split as well.

Two design choices make it hard to defeat:

**Derived, not hand-listed.** The workflow roster, the hand-off consumer set and
both forbidden shapes are re-read from the repository every run. Only two inputs
are written down — the measured-exempt workflows and the not-yet-verifying
consumers — because those are human decisions nothing can re-derive.

**One source for the rules.** Both readers — the doctrine check and the parity
gate's audit — read the exemption set from the same
`flow_integrity_register_v0.json`. Two lists that must agree are two lists that can
disagree; twelve assertions once rotted on exactly that shape.

> ⚠️ **Honest limits.** Invariant 12 reads tracked Makefiles only. Four gate scripts still build
> `ast_pipeline` at a narrower feature set onto the same path for their own immediate use (one
> `ebnf_dual_run` alone, three `generated_parsers` alone — `CI-PARITY-GATE-ROT.124`); the regeneration recipe is protected from
> them at its entry point instead, where the bootstrap removes an under-featured binary at the path
> before the chain runs, so the owning rule rebuilds it (`scripts/require_ast_pipeline_features.sh`
> reads the binary's own feature surface). Invariant 7 is a ratchet over an accepted risk: 22 of 23
> hand-off consumers still do not verify what they are handed. The ratchet stops
> that number growing and forces it down one gate at a time; it does not pretend
> the gap is closed. And a pre-commit hook is bypassable (`--no-verify`) — CI is
> the un-bypassable layer, and while hosted Actions are paused (§6) the honest
> statement is that this holds at every commit made through the hook, not "no
> matter what".

## 9. The contract for a new gate

A checklist, derived from the failures above.

**Structure**
- [ ] a `.PHONY` `make` target in `rust/Makefile` whose recipe runs
      `./scripts/<name>.sh` — the only supported entry point;
- [ ] the script resolves `ROOT_DIR` from its own location, never from `$PWD`;
- [ ] `$STATE_DIR` defaults to `rust/target/<name>/` and honours
      `PGEN_<NAME>_STATE_DIR`;
- [ ] it emits `summary.txt` and, if anything downstream will read it,
      `summary.json` carrying `proof_surfaces` and `metrics`.

**Behaviour**
- [ ] exit `0` / `1` / `2` per §1 — and **refuse (2) rather than pass** when it
      cannot evaluate its subject;
- [ ] every value it pins comes from a tracked contract, not from a literal in the
      script — a value designed to move must not be duplicated into an assertion;
- [ ] any zero it accepts is *earned* (§7.4);
- [ ] any artifact it is handed is *verified* (§5), never trusted.

**Wiring**
- [ ] it is reachable from an aggregate, a workflow or a hook — or has a recorded
      disposition in the reachability register (§6);
- [ ] if the workflow that runs it compiles the crate, that workflow declares
      `uses: ./.github/actions/regenerate-parsers` (§3) and budgets at least 30
      minutes;
- [ ] it satisfies `bash scripts/check_flow_integrity.sh` (§8);
- [ ] it is exercised by RED / GREEN / CONTROL probe arms, where the RED arms
      break the invariant and the CONTROL arms prove it does not misfire on
      unrelated changes.

**The probe requirement is not optional.** Every defect in §7 was found by a probe arm or a
control, and several were found in the *fixing* leaf's own work — an audit tripping
over its own source, a driver measuring a stale copy of the rule it verified, an
instrument that reported eight RED arms green over a check that evaluated none of
them. A gate without adversarial arms is a claim, not a proof.

---

## Where the pieces live

| thing | path |
|---|---|
| gate scripts | `rust/scripts/*.sh` |
| entry points | `rust/Makefile` |
| tracked contracts | `rust/test_data/grammar_quality/*.json` |
| release policy | `rust/config/sota_exit_policy.env` |
| hosted workflows | `.github/workflows/*.yml` |
| the regeneration action | `.github/actions/regenerate-parsers/action.yml` |
| doctrine enforcer | `scripts/check_doctrines.sh` + `scripts/check_*.sh` |
| reachability register | `rust/test_data/grammar_quality/gate_reachability_register_v0.json` |
| the incident record | `docs/tasks/CI-PARITY-GATE-ROT.md` |
| the frontend⟷meta-parser envelope differential (§7.9) | `rust/src/ebnf_envelope_differential.rs`, driven by `ebnf_dual_run_diff --envelope-differential` |
