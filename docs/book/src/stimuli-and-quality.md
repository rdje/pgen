# Stimuli and Quality

The stimuli system is one of PGEN's defining features.

## Why It Matters

PGEN is not satisfied with "the parser compiles." It aims for:

- grammar-aware stimuli generation,
- parseability-aware generation,
- target-driven replay,
- coverage and gap analysis,
- promotion and counterexample retention,
- cross-family quality proof.

## Current Stimuli Doctrine

The live direction for stimuli work now includes the first five planned upgrades in bounded initial form:

1. grammar-aware mutation
2. constrained-random steering
3. stronger near-valid negative generation
4. corpus export / promotion groundwork
5. smarter shrinkers, starting with delimiter-aware structural minimization

The shrinker work is deliberately not complete yet. The first landed slice teaches the existing counterexample minimizer to try balanced `()`, `[]`, and `{}` reductions before and after generic chunk minimization. Future work should push deeper into grammar-tree-aware shrinkers that can drop optional nodes, collapse alternations, reduce repetitions, and prune subtrees while preserving the failing property.

## Cross-Family Rule

Major stimuli-generator upgrades should prove themselves on at least:

- `regex`
- `vhdl`
- `systemverilog`

That rule keeps stimuli work platform-grade instead of grammar-specific.

## Key Quality Lanes

- `stimuli_cross_family_platform_gate`
- family-specific quality gates
- parseability reports and target-driven replay
- bounded contract files and summary artifacts

## Promotion Gates: Ratcheting a No-Regression Floor

Once a parser family is closed, PGEN protects its demonstrated quality with a
*promotion gate* — a deterministic, multi-trial acceptance checkpoint that
re-earns a "this family is ready to run in a stricter mode" recommendation on
every run. The reference instance is the VHDL strict-promotion gate:

```bash
make -C rust SHELL=/bin/bash vhdl_strict_promotion_gate
```

It runs a fixed number of deterministic trials (default `3`) at fixed seeds.
Each trial generates a small closed-loop stimuli batch and measures two things:

- **parse-full ratio** — of the `N` generated samples, how many parse *fully*
  with the real generated parser (not just the bootstrap path),
- **realistic-corpus parity** — the curated realistic corpus produces exactly
  the expected pass/fail split.

When every trial passes, the gate emits
`recommendation: enable_required_strict_mode` with `primary_blocker: none`. The
report and `summary.txt` record the per-trial telemetry (`observed_ratio_min` /
`_max` / `_avg`) so a later session can see the sustained quality, not just a
single lucky run.

The parse-full ratio is checked against a floor, `TARGET_MIN_RATIO`. A trial
fails if its ratio drops below the floor. This is where the *ratchet* lives:

- a floor of `0` is a **no-op** — any ratio is accepted, so the gate proves the
  trials complete but never guards the ratio itself;
- raising the floor to a value the family *sustains* turns the gate into a real
  no-regression net — a future change that degrades closed-loop parse-full
  quality below the demonstrated level now trips the gate instead of passing
  silently.

VHDL's floor is ratcheted to `75`. The evidence: an eight-seed sweep plus the
canonical three-seed run — **eleven distinct seeds, all at `100%` parse-full
(8/8 samples each)**. `75` sits two sample-steps (`25%`) below that demonstrated
minimum: a strong floor (far above the no-op `0`, and far above the family's
own `2026-03-17` historical low of `12%` when the VHDL generator was weaker),
while still tolerating a benign RNG-stream perturbation of one or two samples on
the fixed gate seeds without a false failure. The floor stays overridable for
deliberate experiments:

```bash
# restore the legacy no-op posture for a one-off investigation
PGEN_VHDL_STRICT_PROMOTION_TARGET_MIN_RATIO=0 \
  make -C rust SHELL=/bin/bash vhdl_strict_promotion_gate
```

The same floor default is mirrored in the aggregate `sota_exit_gate` policy, so
every path that runs the promotion gate enforces the identical ratchet. The
doctrine generalizes: when a family is a closed no-regression baseline, prefer
ratcheting its promotion floor up to the *measured, sustained* minimum (with a
small margin) over leaving a permissive `0` that proves nothing about the ratio.

## All Four Closed-Loop Artifacts Are Byte-Reproducible

The replay stage writes four artifacts — `stimuli.sv`, `gap.json`, `gap.txt` and
`coverage.json`. Three of them were byte-reproducible from the start; the coverage
artifact was not, and the reason is worth writing down because it is a general trap.

Its content was always deterministic. What varied was the **writer**: three of its
fields are std `HashMap`s (`rule_success_hits`, `branch_groups`, and each branch's
`failure_reasons`), and a std `HashMap` iterates in a per-instance order, so every
process serialized the same data in a different key order. Two runs produced files of
identical size whose bytes differed a few lines in — content-equal under a canonical
load, unequal under `cmp`. The practical cost was that the cheapest determinism check
the project has could not be used on it: every A/B had to canonicalize first and reason
around the difference.

The fix is a `#[serde(serialize_with = …)]` on each of the three fields that collects
into a `BTreeMap` of references before emitting — the same idiom already used for the
typed-AST `wrapper_specs` blob, deliberately reused rather than reinvented.

⛔ **The field types stay `HashMap`.** `rule_success_hits` and `branch_groups` are read
on the hot generation path, once per OR decision; making them `BTreeMap`s would buy a
serialization property with log-n lookups on every generated sample. A capability must
cost its non-users nothing, and a serialize-side sort costs one collect per artifact
*write* — a handful per run — and nothing at all during generation.

Deserialization is unchanged: a JSON object read back into a `HashMap` is
order-insensitive, so every reader — the gates' `jq` queries, the census scripts — sees
exactly what it saw before.

## The Closed-Loop Residual Ratchet

The promotion floor above guards a *ratio*. The **closed-loop residual** —
`closed_loop_replay_targets_total`, the coverage targets the loop aimed the replay
stage at and the replay still cannot witness (see *What the residual counts* below) — is guarded by its own two-sided ratchet in the SystemVerilog
stimuli quality gate.

It exists because of a measured failure. The residual was *echoed* into
`summary.txt` and never compared, so the gate passed at **any** residual. Over
roughly seven weeks it drifted from `84` to `127` with every gate run green, and
nobody was told. A number that is reported but never compared is not a gate.

The ratchet is declared in the contract, per profile:

```json
"closed_loop": {
  "replay_target_ceilings": {
    "enforce": true,
    "measured_configuration": "stimuli_mode=sv_file sample_count=8 seed_base=12001 …",
    "profiles": { "2017": 0, "2023": 0 }
  }
}
```

Those pins are **literal zero** on both profiles — every coverage target the replay
stage is aimed at is witnessed. Getting there took the whole `SV-EXH-PROOF.7.4.6.x`
campaign (`127 → 83 → 4 → 0`), and because the ratchet is two-sided, zero is now the
*only* passing value: a single target that stops being witnessed fails the gate, and
there is no room left below to bank.

and it has **four** outcomes, not two:

| residual vs. pin | outcome | why |
|---|---|---|
| above the pin | **FAIL** — regression | targets that were witnessed no longer are |
| below the pin | **FAIL** — "lower the ceiling" | the win must be *banked*, not silently lost |
| equal to the pin | pass | the only quiet outcome |
| profile not pinned | **FAIL** | an unpinned profile is a blind spot, not a pass |

The "below the pin also fails" side is the point. A ceiling that can only be met
and never tightened lets a hard-won improvement evaporate on the next change
without anyone noticing — the same class of silence the ratchet was built to
end. ⛔ **A ceiling is *lowered* as a coverage leaf lands. It is never raised to
land a change.**

### Why it is scoped to a configuration

A residual is only meaningful at the configuration it was measured at: the
sample count, the seeds, the profile list, the entry rule and depth/repeat caps,
and the target-attempt budget all feed the two generation passes that produce
the replay gap report. Other gates drive this same gate at their own counts and
seeds (`sv_parse_full_ratio_promotion_gate`,
`sv_declared_shadow_promotion_gate`), so the ratchet distinguishes two kinds of
divergence rather than treating them alike:

- **an environment override** moved the run off the pinned configuration → the
  ratchet **skips**, and says so in `summary.txt`
  (`closed_loop_replay_target_ceiling_status: skip` plus the reason). Those
  gates keep measuring what they measure.
- **the contract's own configuration** no longer matches the pinned one → the
  gate **refuses** (exit 2) in about a second, before any generation. Skipping
  here would let a one-line contract edit disarm the ratchet — exactly the
  silence that produced the `84 → 127` drift.

The grammar is deliberately *not* part of that configuration: a grammar change
moving the residual is precisely what the ratchet exists to catch.

### What the residual counts: what the loop left unwitnessed

The closed loop has two generation passes. The **initial** stage draws a few samples (eight at
the pinned configuration) and writes a gap report: every reachable rule and branch those samples
did not witness. The **replay** stage reads that report (`--target-report-input`) and aims its
attempts at those targets. Then it writes its own gap report.

The residual counts a target only when **both** gap reports list it: the loop aimed at it and did
not close it. A target the initial stage already witnessed is not in the initial gap, so the
replay is never aimed at it. Whether the replay's own draws happen to hit it again is chance, not
a measure of the generator. Since `ENGINE-UNIVERSAL-SERVICES.204` (2026-12-24) such a target is
listed in the manifest under `witnessed_by_initial_only` and is not counted.

Until then the gate counted the replay's whole gap, and the chance showed. On SystemVerilog
`1.0.257` one of the eight initial `sv_2023` samples held this config declaration, verbatim (the
generator writes `//x` comments as trivia):

```systemverilog
config WsY;//x
//x
design\foo //x
;cell\foo use\foo ;//x
endconfig//x
```

That sample witnessed `config_rule_statement`'s fifth alternative (`cell_clause use_clause semi`)
and `use_clause`'s second. The replay, not aimed at either, picked `config_rule_statement` 13
times and never its fifth alternative, so the gate read `2 > pinned ceiling 0` and stopped the
release. No generator or grammar change caused it: generating from either rule directly writes
every alternative. Over the 24 stored replay runs, the two counts differed on 3, each only by
targets the initial stage witnessed.

Two figures are reported:

| summary key | what it counts | read by |
|---|---|---|
| `closed_loop_replay_targets_total` | the residual: replay-gap targets that were also initial-gap targets | the ratchet |
| `closed_loop_replay_debt_total` | the replay's whole gap, raw | the non-increasing check (the replay may not leave more debt than the initial stage) |

A self-check of the count runs at every gate start, beside the ratchet's own. It uses six
fixture pairs: a target the loop aimed at counts, a target only the initial stage witnessed does
not, and a gap with no targets counts 0. It refuses (exit 2) on a miss.

### Where it is enforced

The skip above has a cost: a run that only reaches this gate through another gate never reads the ratchet.
The SystemVerilog release ceremony reached it only through `sv_parser_family_status_gate`, which drives the
gate with one sample and one profile. So on release `1.0.256` all four of its reports read
`closed_loop_replay_target_ceiling_status: skip`. The residual had risen to `9` and `8` against pins of `0`,
because the sample generator could not write what the release added (`ENGINE-UNIVERSAL-SERVICES.184`). The
first run to read it was the full CI mirror's `sota-exit-gate`, after the release was committed and before
the push. Since then the ceremony runs `sv_stimuli_quality_gate` itself, at the pinned configuration, among
its mirror gates, so a rise stops the release.

### The preprocess stages replay generated text, and say so

The closed loop's two preprocess stages (`profile_<p>_closed_loop_initial_preprocess`,
`…_replay_preprocess`) and the per-sample preprocess stage feed **generated** text to the
SystemVerilog preprocessing stage and read its `--diagnostics-json`: the error and warning
counts are the *preprocess debt* the replay may not increase. Generated text is derived from
the grammar's raw lane, whose `compiler_directive` residue derives an opaque backtick line on
purpose (so an unexpanded file parses around its macro uses); the stage's default
`undefined_macro_policy=error` — right for a corpus file, where an unresolved usage means a
missing definition — refuses exactly that residue, and a generator cannot define what the
residue rule leaves undefined. So the contract's `preprocess` block declares the stage
policies for generated text, beside its other closed-loop settings:
`conditional_symbol_policy: assume_false_warn` turns a generated `` `ifdef `` of an undefined
symbol into a warning, and since `SVPP-EXPANSION.6g` (2026-10-08)
`generated_text_undefined_macro_policy: keep` runs the stage in its consumer-resolves mode
(the raw-lane parser is that consumer). The gate passes it at those three stages only; the
hand-written realistic cases keep the stage default, and no corpus lane reads the key.
Measured before it landed: both SystemVerilog umbrellas were RED at
`profile_2017_closed_loop_replay_preprocess` on a generated `` `\ `` line, and 2 of 16
per-sample files were refused; after, the closed-loop totals read what they read on the last
green run.

### The residual manifest

Alongside `summary.txt` the gate now writes
`closed_loop_replay_targets.json` — the per-profile target *list* behind the
aggregate count, with each target's `id`, `reason`, `rule_name`, `node_path` and
`depends_on`. Each profile also carries `replay_debt_count` (the raw replay debt) and
`witnessed_by_initial_only` (the ids the replay missed but the initial stage witnessed). Saving that file before a change makes the next delta a list diff
instead of an inference: an earlier slice had to *infer* the identity of one
moved target from an aggregate count and a 2017/2023 asymmetry, because only the
summary had been kept.

### The ratchet proves itself

Every gate run first drives the ratchet's comparison through eight pinned
controls — the positive control and all three negatives — and **refuses (exit 2)
on a miss**, before any expensive work starts. An instrument with no ground
truth is a confident guess, and this one guards a ~29-minute measurement.

End-to-end ground truth, driving the real gate with only the pinned number
planted, is re-runnable:

```bash
bash docs/tasks/artifacts/sv_exh_proof/run_replay_target_ratchet_probes.sh
```

It pins six cases — contract drift refuses, an unpinned profile fails, the
residual *at* the pin passes quietly, a residual above the pin fails as a
regression, a residual below it fails until banked, and an environment override
skips rather than fails.

### Reading WHY a residual target survived — `failure_reasons`

The residual manifest and the summary tell you *which* targets survived and *how
many*. Neither tells you **why**, and the pass-level summary line can be actively
misleading about it:

```
Witness pass: resolved 872 -> 2651 of 2693 reachable targets (+1779 via 924 witnesses;
  failures depth_exceeded=0, rule_visit_limit=0, target_timeout=0, helper_timeout=0,
  other=1, no_entry=0; construct_fell_back_to_search=12; store_entry_raises=0)
```

Every counter on that line is **target-scoped**: it moves only when a whole
target's generation returns an error. A target whose *forced branch* fails is not
an error at that scope — the reach plan puts the forced branch first but keeps
its siblings as fallbacks, so a sibling succeeds, the rule returns `Ok`, and the
target is quietly left uncredited. Hence the shape above: **42 targets
unresolved against exactly one recorded failure.**

The per-branch record is where the answer lives, and every gate run already
writes it in two places:

| surface | field | note |
|---|---|---|
| gap report (`--gap-report-json` / `-text`) | `top_failure_reasons`, printed as `failure_reasons=[reason (count), …]` | **truncated to the top 3** |
| coverage artifact (`--coverage-output`) | `branch_groups["<rule>::<path>"].failure_reasons` | untruncated, one map per branch index |

```bash
python3 - <<'EOF'
import json
report = json.load(open('rust/target/sv_stimuli_quality_gate/work/profile_2017_replay_gap.json'))
for debt in report['reachable_branch_debt']:
    print(debt['branch_id'], debt['selected_hits'], debt['success_hits'])
    for reason in debt['top_failure_reasons']:
        print('   %6d  %s' % (reason['count'], reason['reason']))
EOF
```

Compare each row's reason counts against its `selected_hits`: when they sum to
the same number, the top-3 cut is hiding nothing. The reasons also identify
*which pass* failed, because each pass carries its own budget in the message —
the target-drive helper probe prints its `budget=…ms`, and the witness pass runs
at **at least** twice the configured `--max-depth`. Its budget is *per target*:
twice `--max-depth` as the reach-prefix allowance, plus that target's own minimal
derivation depth (see [The closed-loop witness pass's per-target depth
budget](grammar-wellformedness.md#the-closed-loop-witness-passs-per-target-depth-budget)).
So under a `--max-depth 20` run a witness-pass attempt records `max_depth=40` when
the target's addend is zero and `max_depth=40+k` otherwise; what identifies the
pass is a value at or above twice `--max-depth` that is *not* on the `+4`
slack ladder (`20, 24, 28, …`) the diverse and target-drive passes climb.

This is the surface that diagnosed the whole SystemVerilog class-A residual
without a single new gate run; the method and the trap are in the KM card
`branch-failure-reasons-are-the-witness-why` (`docs/knowledge/`).

### `--max-depth` is not the depth the generator runs at

A reader who sets `--max-depth 20` and then finds `max_depth=420` in a failure reason has not
found a bug in the report. `generate_or` gives a *targeted, never-covered, depth-blocked* branch
one more attempt with a little extra slack, and it computes that slack from the **live**
`config.max_depth` rather than from the configured one. So a retry entered inside another retry's
subtree inflates an already inflated budget, and the escalation is cumulative: `20, 24, 28, …`.
`ebnf` and `semantic_annotation` climb the same ladder, three rungs deep; this is shared
generator behaviour, not a SystemVerilog quirk.

Unbounded, it climbed to `448` (`sv_2017`) and `676` (`sv_2023`) — 22x and 34x the configured depth.
It is now bounded by a **declared ceiling** at 21x, so both profiles stop at `420`; how that number
was arrived at, and why it is a ceiling rather than a better slack formula, is
[below](#the-declared-ceiling).

The ladder's *failures* are visible in `failure_reasons` above. Whether its rungs ever **pay** is a
different question, and every closed-loop replay run now answers it on one line:

```bash
grep "Depth-slack retry census:" rust/target/sv_stimuli_quality_gate/logs/profile_2017_closed_loop_replay.log
# Depth-slack retry census: nesting_levels=100 attempts=318117 successes=390
#   deepest_paying_level=89 branches_retried=578 branch_retry_max=4096
#   success_ordinal_max=3886 [successes/attempts@max_budget] L1:33/602@24 …
#   [success_ordinal:count] 1:145 2:22 3:7 …
#   | explicit-grant: max_explicit_budget=463 vs max_granted_budget=444 …
#   | declared-ceiling: ceiling_budget=420 refusals=2429
```

Read it in five places — the last two are the bounds this line's own history produced, and the
figures quoted against each are the *pre-bound* measurements that motivated them:

- **`deepest_paying_level` against `nesting_levels`** — where the successes stop, versus how far the
  ladder climbed. Before either bound, `sv_2023` measured `24` against `164`: **99.5 % of its retry
  work returned zero successes.**
- **`branch_retry_max` against `success_ordinal_max`** — the runaway signature. Unbounded, one single
  `sv_2017` branch spent `726 836` retries, 37 % of the whole run's, while the deepest *paying*
  retry of any branch was its `103 829`th. It reads `4096` above because that runaway is now capped.
- **the `success_ordinal` histogram** — what a per-branch cap would actually cost, read off the
  distribution instead of guessed. `144` of `255` successes landed on a branch's *first* retry.
- **`explicit-grant: max_explicit_budget` against `max_granted_budget`** — what a
  derivation-justified budget would have granted at each rung. ⛔ Do not assume it is the tighter
  one; measured on SV it is the **looser** one (`463 > 444`, `695 > 672`), for the reason below.
- **`declared-ceiling: ceiling_budget` and `refusals`** — the bound this artifact was produced
  under, and how often it actually fired. `refusals=0` means a ceiling in force that never bound;
  `ceiling_budget=disabled` means none was in force at all.

The line is printed only when the retry fired, so a grammar that never escalates keeps a
byte-identical log — which also means a census line is evidence the retry ran, not evidence the
instrument is compiled in.

#### The per-branch runaway backstop

That distribution is what the retry's bound is read off. The retry's sibling in the very same
error arm has been capped since it was written; this one was capped by nothing, which is how a
single branch reached `726 836` attempts. It now carries a **per-branch** cap of `4096` —
per branch, never global, so a productive branch is never starved by a runaway sibling — counted on
the same tally the census reports, so the bound and the measurement that priced it cannot describe
different populations. `4096` retains `252/255` (`sv_2017`) and `147/147` (`sv_2023`) of the
measured successes, and equals the sibling's bound deliberately: two retries in one arm should not
carry bounds that disagree.

Measured on SystemVerilog's closed-loop replay stage, both LRM profiles:

| | `sv_2017` | `sv_2023` |
|---|---|---|
| retry attempts | 1 964 056 → **302 526** | 2 959 658 → **408 247** |
| retry successes | 255 → 252 | 147 → **398** |
| `branch_retry_max` | 726 836 → **4 096** | 280 916 → **4 096** |
| target-drive resolved | 872 → 880 | 568 → **1 673** |
| stage elapsed | 458 s → **267 s** | 569 s → **437 s** |
| closed-loop residual | 0 → 0 | 0 → 0 |

`sv_2023` resolves nearly **three times** as many targets in its target-drive pass, because the
budget stops being spent on branches that cannot succeed. And note the residual row: this bound
could not land until the closed-loop witness pass could close a store-gated *branch* target on its
own, because a strictly better target-drive pass was what stopped the older rule-only raise from
firing.

⛔ **What the backstop does *not* fix:** the escalation described above. Under the cap the ladder is
essentially unchanged — `448 → 444` and `676 → 672` — because bounding *how many* retries a branch
gets says nothing about *how deep* each one goes. `--max-depth` still does not bound the descent.

And the obvious remedy is measured and refuted. Computing the slack from the **configured** depth
rather than the live one collapses the ladder exactly as designed (`106 → 8` nesting levels, a flat
`configured + 4`) — and takes coverage with it: `covered_rules` `1337 → 1327`, `covered_branches`
`1451 → 1444`, closed-loop residual `0 → 17` on `sv_2017` and `0 → 10` on `sv_2023`. Roughly ten
rules and seven branches per profile are covered *only* because a retry nested inside another
retry inherits the inflated budget. A "nesting cap" is not a second option: the ladder rung *is* the
nesting level, so a cap `N` and a ceiling `configured + 4N` are the same knob.

⇒ the escalation is **load-bearing**.

The obvious replacement was an *explicit* per-target grant — `depth + the targeted alternative's own
minimal derivation depth`, the budget the closed-loop witness pass already computes for a witness
target — and it has now been censused at every rung the ladder climbs rather than reasoned about:

| | `sv_2017` | `sv_2023` |
|---|---|---|
| max **explicit** budget | **463** | **695** |
| max **granted** (ladder) budget | 444 | 672 |
| retries where explicit ≥ granted | 99.994 % | 99.994 % |
| successes it provably still buys | 233/252 | 374/398 |
| largest shortfall on a success | 1 | 1 |

It is **safe** — essentially never less generous, at most one level short on a success — and it is
**not a bound**: its ceiling is *higher* than the ladder's on both profiles. The reason generalises
well past this retry: the grant is `depth + need`, and `depth` is the **live descent position**,
bounded only by the already-escalated budget, so **a budget computed from where the descent currently
is inherits the very ladder it was meant to bound.**

⇒ the two candidates **bracket** the problem — configured-relative bounds the descent and costs
coverage; live-relative costs nothing and bounds nothing — so no slack *formula* can be both.

#### The declared ceiling

What remains is not a formula at all. A formula computes a budget; the fix **refuses a rung**. The
escalated budget may never exceed a stated multiple of the **configured** `--max-depth`:

```rust
const DEPTH_SLACK_RETRY_CEILING_MULTIPLE: usize = 21;   // × the configured --max-depth
```

The multiple is read off the census rather than chosen. At nesting level `L` the rung's budget is
exactly `configured + 4L` — verified at every one of the 269 measured levels — so **a budget ceiling
and a nesting cap are the same knob**, and the per-level table already prices every candidate.
`21` is the *tightest* multiple that refuses zero measured successes on both profiles (`20` already
costs 9 of `sv_2023`'s 398), while the deepest rung that ever *pays* is `18.8x` / `20.8x`. Price a
multiple for your own grammar with
`docs/tasks/artifacts/sv_exh_proof/depth_slack_ceiling_pricing.py`, and override the shipped one per
run with `PGEN_DEPTH_SLACK_CEILING_MULTIPLE` — that override is what makes the bound *declared*
rather than merely present. `0` disables it.

The base is the **configured** depth, never the live one. That single choice is the whole fix: the
live field already carries every rung the ladder has climbed, which is exactly how the
explicit-grant candidate ended up with a ceiling *above* the ladder it was meant to bound.

Measured on the closed-loop replay stage, two arms from one binary:

| | `sv_2017` | `sv_2023` |
|---|---|---|
| nesting levels | 106 → **100** | 163 → **100** |
| max ladder budget | 444 → **420** | 672 → **420** |
| …as a multiple of `--max-depth 20` | 22.2x → **21.0x** | 33.6x → **21.0x** |
| ceiling refusals | 0 → 2 429 | 0 → 1 116 |
| retry attempts | 302 526 → 318 117 | 408 247 → **324 673** |
| retry successes | 252 → **390** | 398 → **426** |
| target-drive resolved | 880 → **1 529** | 1 673 → **1 692** |
| `covered_rules` | 1337/1352 → 1337/1352 | 1356/1371 → 1356/1371 |
| `covered_branches` | 1451/1540 → 1451/1540 | 1490/1575 → 1490/1575 |
| stage elapsed | 252 s → 251 s | 428 s → **253 s** |
| closed-loop residual | 0 → **0** | 0 → **0** |

Both profiles land on exactly `100` levels, and `20 + 4 × 100 = 420` is the declared ceiling to the
unit. Coverage does not move — neither `covered_rules` nor `covered_branches`, on either profile —
so the bound is **free**, which is precisely what the bracket said no *formula* could be.

⭐ **And the successes went up, which is the part worth understanding.** A static reading of the
census predicted the ceiling would refuse `3 814` / `33 424` retries and cost nothing; it refused
`2 429` / `1 116` and *gained* successes (`252 → 390`, `398 → 426`). A rung refused is budget not
spent on a branch that cannot succeed — it is returned to the passes that can, which is why
`sv_2017`'s target-drive pass resolves **74 % more targets** and `sv_2023`'s 40 target-drive
`depth_exceeded_errors` fall to zero. Honest cost, in the other direction: `sv_2017`'s retry
*attempts* rise 5.2 %, at flat wall-clock. This is the third time on this defect that a static
pricing disagreed with the measured arm in **both** directions; treat the curve as a candidate
generator and the A/B as the verdict.

⚠️ **What is now true, stated precisely.** `--max-depth` still does not *literally* bound the
descent, and making it literal was measured and rejected — it costs residual `0 → 17` / `0 → 10`,
because the cumulative escalation is load-bearing for roughly ten rules and seven branches per
profile. What holds instead is the weaker, declared statement: the descent is bounded at 21× the
configured depth, that factor is a named constant rather than an emergent property of how deeply the
retry happens to nest, and it is overridable per run.

Not every reason is a budget. A row reading
`STORE-AWARE-GEN: rule '…' fact_count_at_least predicate unsatisfiable (zero
source facts)` is the *other* class: the witness could not be built at all,
because the rule's positive store gate needs a fact that only a rule **above** it
emits — so no depth would have helped. That is the store-entry-blocked shape, and
the pass now answers it by raising the witness entry (see [The closed-loop witness
pass's raised entry for store-gated
targets](grammar-wellformedness.md#the-closed-loop-witness-passs-raised-entry-for-store-gated-targets));
`store_entry_raises=` on the summary line counts how many targets took it — rule and branch targets
alike, since [the branch half](grammar-wellformedness.md#raising-the-entry-for-a-store-gated-branch-target)
made the two one policy.

⭐ Read that counter with [the attempt
order](grammar-wellformedness.md#the-attempt-order-is-the-guarantee) in mind, because it changed
meaning. It no longer counts *targets the verdict called blocked*; it counts targets that were
**attempted from their own rule first and still came back uncovered** — the genuinely blocked ones.
That is why the number fell from `16` to `1` on `sv_2017` and from `11` to `1` on `sv_2023` with no
coverage change at all: the difference is the raises that were never needed.

Which raises those were is no longer a matter of inference. Setting
`PGEN_WITNESS_BLOCKED_VERDICT_CENSUS=1` on any closed-loop replay run emits one line per
store-entry-blocked target, classified **SPURIOUS** (the verdict called it structurally
unwitnessable from its own rule, and its own rule witnessed it) or **GENUINE**. The census
reconciles against two numbers measured independently of it — its GENUINE count equals the pass
summary's own `store_entry_raises`, and its total equals the pre-ordering raise count — and both
reconcile exactly, `16 = 15 + 1` and `11 = 10 + 1`.

Its first result narrowed the remaining work sharply: **every** blocked target on both profiles is a
*branch* target, not one rule target, so the over-approximation lives entirely in the branch arm of
the blocked verdict. One rule even supplies a controlled pair — `net_declaration_sv_2017` branch `#1`
is spurious while branch `#2` is genuine — so the mechanism can be interrogated without a
whole-grammar sweep.

⚠️ Read `own_rule_attempt=ok` carefully: it does *not* mean the target was covered. A forced branch
whose gated content prunes lets a sibling rescue the rule, so the attempt returns `Ok` with the
branch uncredited. The discriminator is coverage, which is exactly why the attempt-ordered raise
keys on coverage too.

⭐ **And the census then closed the question it opened.** Classifying its rows by the *class* of gate
the targeted alternative reaches splits the population perfectly: the one genuine target per profile
is a `fact_count_at_least` **count** gate, and every spurious one is a `has_fact` /
`fact_attribute_equals` **name** gate — 16 of 16 and 11 of 11. The reason is a checkable property of
the generator rather than a plausible story: **the only generation-side store prune there is reads
the count gates**, so a name-gated rule renders a fresh identifier against an empty store and is
credited. Scoping the blocked verdict to exactly that map takes the census to **1 and 1**, spurious
to **zero**, with `store_entry_raises`, the residual and all eight stage artifacts unchanged
byte-for-byte. Full account: [What the verdict must actually ask
about](grammar-wellformedness.md#what-the-verdict-must-actually-ask-about-pruning-not-polarity).

## Probe-Only Steering

When a family is down to a stubborn replay frontier, PGEN now distinguishes between two kinds of literal steering:

- `@sample` for ordinary always-on literalish steering
- `@probe_sample` for active-entry-only target-drive replay

That split matters because a hint that is useful when probing a single dependency rule can be harmful if it fires everywhere during normal top-level generation. The current maintained rule is:

- use `@sample` when the grammar really should always short-circuit to that literal shape
- use `@probe_sample` when the literal is meant to accelerate targeted replay of a specific rule without flattening ordinary coverage

The next SystemVerilog lesson made that rule more precise. If the retained replay debt is actually carried by a recursive parent branch, probing the child rule can be the wrong seam. A kept example is the 2023 assertion/sequence lane:

- probing `clocking_event_sv_2023` directly made the local surface look simpler but regressed the bounded replay frontier
- probing the recursive parent branch on `sequence_expr` (`clocking_event sequence_expr`) with `@probe_sample: "@clk 1"` improved the retained replay frontier and retired the separate `clocking_event_sv_2023` debt

So the maintained doctrine is:

- use replay-gap evidence to locate the rule or branch that truly owns the debt
- prefer branch-local `@probe_sample` on that owning seam over broad child-rule canonicalization
- keep the recursive branch visible if it still remains open after the local debt around it has been reduced

## ⛔ A `@sample` Is One String, But A Rule Can Be Live In Several Profiles

This is the sharpest edge on the whole annotation, and it is invisible until a grammar gains a
second profile.

`@sample` holds **one literal string**. `@profiles` narrows which profiles a rule is live in. Those
two features do not talk to each other. So a rule that carries **no** `@profiles` — live everywhere
— can carry a sample written in the vocabulary of exactly **one** profile, and every witness probe
that short-circuits through it will emit a file the *other* profiles must reject. The parser is
untouched; the certificate is not.

**Measured on SystemVerilog** (`SV-CORPUS-GRAD.13e.9`, 2026-08-25). `module_ansi_header` carried
`@sample: "module m(input logic a);"`. `logic` is IEEE-1800-only, so under the `verilog_2005`
profile that string is not a sample of anything:

```bash
./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --interpret-parse carrier.sv --grammar-profile verilog_2005
# INTERPRET-PARSE: … accepted=false furthest_position=20   ← the byte after `logic`
```

Over one certificate-coverage run at seed 0, **5 608** of the **5 776** rejected probe samples
carried that carrier, and **not one of the 5 608 ever parsed**. Four such samples cost ten rules
their certificate. The repair was four tokens — `logic → wire`, `int → integer` — each spelling
legal in *all three* profiles, and the generated parser came out **byte-identical**.

⭐⭐⭐ **The timeline is the lesson, and it generalises past SystemVerilog.** The sample was written
on 2026-04-22, when only the SV profiles existed — it was **correct**. The `verilog_2005` profile
was registered on 2026-07-02, and *that* is when the sample became wrong: retroactively, for a
profile that did not exist when anyone wrote it. Nothing re-checked it for 54 days.

> **Adding a profile retroactively invalidates every profile-blind annotation already in the
> grammar.** A profile NARROWS the accepted language, so every literal already written against the
> wider language becomes a candidate defect the moment the narrower profile exists.

**What to do when you add a profile to an existing grammar.** Re-check every literal-bearing
annotation against it. This is one command, over every grammar in the tree:

```bash
python3 docs/tasks/artifacts/sv_corpus_grad/sample_profile_parity/sample_profile_parity.py \
    --grammar grammars/<g>.ebnf          # 0 defects = every sample parses where its branch is live
python3 docs/tasks/artifacts/sv_corpus_grad/sample_profile_parity/sample_profile_parity.py \
    --self-test                          # prove the refusals fire before trusting a green run
```

It reads the sample population from the gen-AST, joins it against per-branch profile satisfiability,
and drives `--interpret-parse` once per `(sample × live profile)` — SystemVerilog's 52 samples come
to 101 checks in about two and a half minutes. A grammar that declares no `@profiles` reports **NOT
EVALUATED, loudly** — never a pass.

### ⛔ Join on the BRANCH, never on the rule

`@profiles` is a **rule**-level annotation, but most `@sample`s are **branch**-level. The profile
filter removes rules, so a rule survives under a profile as long as *some* alternative survives —
while its other alternatives are dead there, and their samples are then honestly unparseable. Join a
per-branch fact against the rule's `satisfiable_under` and you inherit that gap as false positives.

This is not a small effect. Measured over the SystemVerilog grammar:

| join | checks | reported | true defects | false positives |
|---|---|---|---|---|
| rule-level (`satisfiable_under`) | 115 | 8 | **0** | **8 — every row it produced** |
| branch-level (`branch_satisfiable_under`) | **101** | **0** | **0** | **0** |

So `--dump-rule-profiles` gives you both, and the branch field is the one a per-branch question
wants. Each rule carries `branch_count` and `branch_satisfiable_under` — **one profile set per
top-level alternative, in body order**, the same index space `branch_semantic_annotations` uses:

```text
module_declaration_sv_2017
  satisfiable_under         ["sv_2017", "verilog_2005"]      <- the rule-level view
  branch_satisfiable_under  [["sv_2017","verilog_2005"],     <- 0  module m; endmodule
                             ["sv_2017","verilog_2005"],     <- 1  module m(a); endmodule
                             ["sv_2017"],                    <- 2  module m(.*); endmodule
                             ["sv_2017"],                    <- 3  extern module m(a);
                             ["sv_2017"]]                    <- 4  extern module m;
```

Branches 2, 3 and 4 each carry a sample spelling SystemVerilog that IEEE 1364-2005 cannot parse, and
none of the three is a defect: those alternatives are not live under `verilog_2005`.

Both fields come from the same fixpoint the profile-orphan lint gates on, so there is no second model
of the grammar to drift — and the **union** of a rule's per-branch sets always **equals** its
`satisfiable_under` (measured: 0 violations over all 1 537 SystemVerilog rules). That invariant is the
cheapest way to check the field is being read correctly.

⛔ Two things to keep in mind. Read the samples out of the **gen-AST**, never by grepping the `.ebnf`:
an annotation binds to the *next* rule, so a regex census miscounts exactly where it matters —
SystemVerilog greps 54 and has 52, the preprocessor greps 6 and has 2. And `branch_satisfiable_under`
is bottom-up **satisfiability**, not reachability: right for a sample (which is parsed *at* its owning
rule as the entry), wrong for any entry-relative claim.

## Replay Progress Tracing

The heavy replay gates are quiet by default, and the retained SystemVerilog replay lane has an
**opt-in** progress surface for when a closed-loop stage is CPU-hot and you need to see it move.

- `rust/scripts/sv_stimuli_quality_gate.sh` accepts `PGEN_SV_STIMULI_QUALITY_REPLAY_TRACE_VERBOSITY`
- the maintained shell-gate default is **`none`** (since `DONE-BAR.5f`, 2026-07-30 — it was `low`
  from 2026-04-21; see the measurement below for why it moved)
- set it to `low` when triaging a slow or stuck replay: that is the 🧭 errors/backtracks level, so
  the stage log becomes a live feed of the parser's backtracking
- `run_logged` captures replay-stage output into stage log files either way, so the terminal stays
  quiet regardless of the level
- direct `ast_pipeline` invocations keep their own ordinary default trace posture
- at `low` the trace also surfaces:
  - immediate helper-probe activation lines when replay switches away from the primary entry rule
  - helper-probe result lines showing pending-target payoff after each helper attempt

### ⚠️ Why the default is `none` — the cost of a liveness signal, measured

The `low` default was adopted for a real reason: a long replay stage otherwise writes **nothing** to
its log until it finishes, so an operator cannot tell a working stage from a hung one. But `low` is
the highest-frequency event class a PEG engine has, and it over-serves that need by about five
orders of magnitude. Measured A/B on one shadow replay — re-derive it with
`bash docs/tasks/artifacts/done_bar/run_replay_trace_cost_ab.sh`:

| arm | wall time | stage log | of which backtrack lines |
|---|---|---|---|
| `low` (the retired default) | 31–35 s | 1.8–1.9 GB | **99.97%** (9,331,148 of 9,333,543 lines) |
| `none` (the current default) | **5 s** | ~1.1 kB | 0 |

Both arms produce **byte-identical** stimuli and an **identical** parseability report, so the trace
is pure overhead: **84–86% of the stage's wall time**, written at ~50–60 MB/s into a log that
**nothing reads** — the stage's consumed artifact is its `--parseability-report-json`. At full
aggregate scale that default had accumulated **228 GB** of unread trace output.

The liveness need is not dismissed, only re-priced: it is now an opt-in one env var away, and the
gate prints that opt-in in its own startup banner and final summary
(`closed_loop_replay_trace_verbosity_note:`) so a triager meets it at the point of need rather than
in a changelog. A bounded always-on progress signal that does not cost a firehose is tracked
separately as `DONE-BAR.5g`.

That trace is meant for honest progress visibility during stubborn replay work, not as a replacement for the gate's final summary artifacts. The practical payoff is simple: if a long `profile_2017_closed_loop_replay` run is still active, the stage log is now tail-able by default instead of staying empty unless someone remembered an extra env override first.

## Tracing Doctrine

PGEN now treats tracing as a first-class tool-design requirement, not as optional afterthought logging.

- every new tool or operational binary should implement the same trace levels:
  - `none`
  - `low`
  - `medium`
  - `high`
  - `debug`
- use one shared tracing model instead of bespoke per-tool debug switches
- prefer shared trace helpers/macros over scattered ad hoc prints
- instrument real execution seams:
  - function entry and exit
  - meaningful branch choices
  - fallbacks and retries
  - timeout paths
  - error boundaries

The current Rust reference surface already follows this shape through `TraceVerbosity`, `PGEN_TRACE_VERBOSITY`, and the `pgen_trace*` macros. The maintained direction for future tools is to align with that contract rather than inventing incompatible local tracing schemes.

PGEN now also lets the replay selector learn a little within a single target-drive run. If a helper rule has already retired meaningful target debt earlier in that same run, later probe selection can treat that observed payoff as part of the ranking signal instead of relying only on static dependency heuristics. This is intentionally bounded to the current replay session; it is replay-local guidance, not a persisted cross-run learning system.

Low replay trace now also exposes the helper competition directly. At each helper activation, PGEN can show the selected helper pool plus the top dependency and pending candidates. That makes replay tuning less mystical: you can see whether a stubborn lane is dominated by one stable pending frontier or by rapidly changing dependency probes.

That same comparison now influences selection in one bounded way. PGEN no longer treats the mere existence of a dependency candidate as an absolute trump card. If the top dependency is only a fresh marginal probe while the top pending rule still carries a much broader untouched frontier, the pending helper can be selected instead. This is deliberate replay steering, not a claim that pending rules are always better; the tradeoff is that these broader pending probes can be much slower once they begin running.

PGEN now stages that broader pending-frontier escape hatch too. In the maintained cheap replay lane, the pending frontier is only allowed to outrank dependency churn after replay has already stayed stagnant beyond the ordinary helper threshold for a little longer. Low trace exposes that state explicitly as `pending_frontier_unlocked=true|false`, and now also reports the effective unlock threshold plus the configured extra stagnation budget, so users can tell whether a replay stayed in its cheap dependency-first budget or crossed into a heavier pending-frontier regime.

That heavier regime is now a deliberate control surface instead of a hidden constant. `ast_pipeline` exposes `--target-pending-frontier-extra-stagnation`, the maintained default stays at `8`, and the SystemVerilog quality gate can override the same behavior with `PGEN_SV_STIMULI_QUALITY_PENDING_FRONTIER_EXTRA_STAGNATION` for focused proof runs. Stimuli corpus bundle metadata records the configured value too, so replay posture stays auditable after the fact.

The first focused main-SystemVerilog measurement also clarified how that control should be used. Setting the extra stagnation budget to `0` does unlock the heavy lane immediately and can flip the second helper from dependency churn to the broad pending frontier `property_expr_sv_2017`, but the same run became dramatically slower and was still active after more than three minutes of wall clock without finishing the retained 128-attempt probe. So the maintained documentation stance is simple: keep `8` as the default proof posture and treat `0` as an experiment knob, not the ordinary lane.

PGEN now pairs that heavier knob with an explicit safety rail too. `ast_pipeline` exposes `--target-helper-generation-timeout-ms`, the maintained default is `1000`, `0` disables the helper timeout, and the SystemVerilog quality gate can override the same behavior with `PGEN_SV_STIMULI_QUALITY_TARGET_HELPER_TIMEOUT_MS`. That timeout applies only to alternate helper-entry probes, not to ordinary primary-entry generation.

That follow-up changed the heavy-lane story in an important way. Reusing the same focused `sv_2017` immediate-unlock repro, the run that previously stalled now completes the full retained 128-attempt probe at `970/2593` resolved with `7` bounded helper timeouts on `property_expr_sv_2017`. So the doctrine remains: `8` is still the maintained default posture, but immediate unlock is no longer operationally hostile in the same way because broad helper probes are now effort-bounded.

PGEN now also surfaces those bounded failures directly in the replay-facing artifacts. Target-driven summaries report `helper_timeout_errors`, validator-backed parseability reports preserve the same counter inside `target_drive_validation`, and stimuli corpus bundles retain it too. That means a future replay investigation can distinguish "generic generation error" from "helper budget fired" without scraping low trace by hand.

That distinction now survives the shell gate layer as well. The maintained annotation, SystemVerilog preprocessor, SystemVerilog replay-shadow, and VHDL replay-shadow quality surfaces now preserve `helper_timeout_errors_total` anywhere they already republish target-drive validation, so the operator-facing summaries do not collapse helper-budget expirations back into anonymous generation churn.

PGEN now makes the same kind of containment available for primary target-drive attempts too, but in a deliberately stricter form. The new `--target-generation-timeout-ms` budget applies to canonical-entry target-drive attempts, defaults to `0`, and is therefore opt-in rather than silently changing the maintained proof posture. The design intent is not "make replay faster at all costs." It is "give investigators a clean way to bound pathological canonical attempts when a local proof run is clearly spending minutes inside one attempt."

The maintained main-SystemVerilog shell workflow now adds one narrow practical layer on top of that runtime rule. `sv_stimuli_quality_gate.sh` defaults its gate-local primary budget to `5ms`, while the underlying CLI/runtime default still remains `0`. That change was made after a real contract-default rerun got past the old `epsilon` and `simple_identifier_no_scope` seams but could still sit indefinitely inside one canonical replay attempt. So the doctrine is:

- runtime/API default: `0`
- main-SV shell-gate default: `5`
- explicit shell override back to legacy unbounded mode: `PGEN_SV_STIMULI_QUALITY_TARGET_GENERATION_TIMEOUT_MS=0`

That primary budget is also surfaced honestly in the replay-facing artifacts. Target-driven summaries now report `target_timeout_errors` separately from `helper_timeout_errors`, validator-backed target-drive telemetry preserves the same counter, stimuli corpus bundle metadata records the configured `target_generation_timeout_ms`, and the main SystemVerilog shell gate now accepts `PGEN_SV_STIMULI_QUALITY_TARGET_GENERATION_TIMEOUT_MS` while republishing `target_timeout_errors_total` in replay-shadow aggregate output. So a future session can distinguish:

- generic generation churn
- helper-probe budget expiry
- primary target-drive budget expiry

without reconstructing that story from low trace alone.

That distinction now survives much more of the shell stack too. The maintained annotation and SystemVerilog preprocessor direct gates, the VHDL replay-shadow summary surface, the SystemVerilog/VHDL promotion reports, and the aggregate `sota_exit_gate` summary layer now all preserve `target_timeout_errors_total` wherever they already repackage target-drive validation. That matters for continuity: once the runtime tells the truth about primary timeout pressure, the higher-level reports should not erase that distinction on the way up to the user-facing summary.

PGEN now uses the same "smallest honest fix" doctrine for stubborn helper-entry grammar seams too. The kept main-SystemVerilog example is `property_case_item`: once primary attempts were bounded, the next retained 2017 replay log showed the helper repeatedly timing out while trying to rediscover the simplest legal property-case forms. The fix was not a broad generation rewrite. It was two helper-only branch seeds in the grammar:

- `@probe_sample: "1: 1;"`
- `@probe_sample: "default: 1;"`

That distinction matters. `@probe_sample` gives the alternate-entry helper a deterministic foothold without flattening ordinary generation the way a blanket `@sample` would. After that repair, the retained bounded `PGEN_SV_STIMULI_QUALITY_TARGET_MAX_ATTEMPTS=128` main-SV gate now completes both profiles, and the old `property_case_item` wedge disappears from `profile_2017_closed_loop_replay.log`; the first visible helper pivot moves on to `expression` and retires `91` targets in one probe. The doctrinal lesson is simple: if a helper-entry rule has an obvious canonical fragment shape, prefer a probe-only seed before reaching for heavier runtime changes.

## Rule-Level Vs Branch-Level Annotation Placement

One practical lesson from the same SystemVerilog closure lane is that annotation placement is not cosmetic.

- a standalone annotation line above a rule definition is rule-level
- a same-line inline annotation inside the rule body is branch-level

That distinction is easy to miss on single-alternative rules, because there is only one branch. But the semantics still differ. In the retained main-SV header slice, the first attempt used inline same-line `@sample` on:

- `module_ansi_header`
- `module_nonansi_header`
- `program_ansi_header`
- `program_nonansi_header`

The generation dump showed those hints landing in `branch_semantic_annotations`, not rule-level `semantic_annotations`, so ordinary direct generation still emitted noisy organic headers. After moving those same samples into standalone annotation lines, direct entry probes returned the intended canonical headers immediately:

- `module m(input logic a);`
- `module m(a,b);`
- `program p(input logic a);`
- `program p(a,b);`

The bounded retained `128`-attempt main-SV gate then improved from:

- parseability-shadow acceptance `68/73`
- replay targets `4608`
- helper timeout totals `31`

to:

- parseability-shadow acceptance `73/73`
- replay targets `4217`
- helper timeout totals `24`

The maintained rule is therefore simple:

- use standalone annotations when the steering is meant to apply to the rule as a whole
- use inline annotations when the steering is deliberately branch-local
- do not assume a single-alternative rule makes inline placement “close enough”

## Profile Symmetry Matters

Another practical lesson from the active main-SystemVerilog replay lane is that stubborn debt is sometimes just profile asymmetry in disguise.

The retained `net_declaration` seam looked at first like a runtime bug: a `debug` direct-entry probe on `net_declaration_sv_2023` generated a huge organic sample instead of short-circuiting. Max-trace inspection showed the real story. The runtime was not ignoring a branch literal hint; `net_declaration_sv_2023` simply had no helper-only branch probes, while the sibling `net_declaration_sv_2017` rule already had:

- `@probe_sample: "wire a;"`
- `@probe_sample: "nt a;"`
- `@probe_sample: "interconnect logic a;"`

Mirroring those same three branch-local `@probe_sample` footholds onto `net_declaration_sv_2023` restored the intended direct replay behavior. The direct `debug` probe now reports `Selected OR branch literal hint` and emits `interconnect logic a;`, and the retained bounded main-SV shell proof improved its replay frontier from `3870` targets to `3860`.

The honest lesson is simple:

- use max-trace evidence when a seam feels mysterious
- compare sibling profiles before assuming the runtime is wrong
- keep the real metric in view after the fix

That last point matters. This slice was worth keeping because replay debt improved, but some secondary telemetry moved sideways, so the right takeaway is “real frontier reduction,” not “everything got uniformly better.”

## Main-SV Runtime Reuse

One practical lesson from the active main-SystemVerilog closure lane is that "slow proof" is not always "hard grammar." Sometimes it is just repeated front-end work.

PGEN now keeps a normalized generation-input bundle around for the active main-SV quality gate:

- `ast_pipeline --dump-gen-ast` writes a directly reloadable transformed-style bundle
- older metadata-free generation-AST dumps still load for continuity
- `rust/scripts/sv_stimuli_quality_gate.sh` now emits that bundle once during parser generation and reuses it for the later closed-loop and per-sample `ast_pipeline` invocations

That change matters because a bounded retained rerun had been failing its performance budget on a tiny already-accepted sample at about `17061ms`. After switching the gate to reuse the normalized bundle, the same bounded proof slice (`PGEN_SV_STIMULI_QUALITY_TARGET_MAX_ATTEMPTS=128`, `PGEN_SV_STIMULI_REALISTIC_CORPUS_MODE=0`) now passes with:

- `closed_loop_profiles_passed=2/2`
- `parseability_generation_parser_rejections_total=0`
- `parse_full_passes=16/16`
- `perf_observed_generate_avg_ms=173`
- `perf_observed_generate_max_ms=624`

The doctrinal point is simple: keep the cheaper runtime path, but do not overclaim from it. This is a real proof-lane improvement for main SystemVerilog, not a declaration that the full family is closed.

## Primary Source Docs

- `docs/reference/PGEN_STIMULI_MODULE_NORMATIVE_SPEC.md`
- `docs/reference/STRESS_TEST_STANDARDIZATION.md`
- `docs/reference/PGEN_SEMANTIC_STEERING_CONTROL_MATRIX.md`
- `regex_corpus_bundle/README.md`

## Alternation Steering Boundary

One practical lesson from the active main-SystemVerilog closure lane is that not every annotation placement can steer every runtime node shape.

- ordinary rule-level literal overrides still do not fire on `ASTNode::Or`
- so a standalone rule-level `@sample` above an alternation-heavy declaration rule can look correct in the grammar and still be operationally dead

That mattered directly on the retained declaration-family replay frontier. After the header-seeding slice, the next bounded main-SV proof debt clustered around declaration forms such as:

- `module_declaration*`
- `program_declaration*`
- `udp_declaration_port_list`

The first repair attempt used standalone rule-level `@sample` on the declaration rules themselves. Direct probes showed those hints were not taking effect. The kept fix in [systemverilog.ebnf](../../../grammars/systemverilog.ebnf) therefore moved to supported inline branch-local `@sample` placement on the declaration alternatives, plus branch-local canonical samples on the `module_declaration` / `program_declaration` profile wrapper branches.

The direct entry probes now return the intended canonical declaration footholds:

- `module_declaration` -> `module m; endmodule`
- `program_declaration` -> `program p; endprogram`
- `module_declaration_sv_2017` -> `module m(a); endmodule`
- `program_declaration_sv_2017` -> `program p(a); endprogram`

Matching `sv_2023` probes return the same canonical declaration shapes.

The retained bounded proof:

- `PGEN_SV_STIMULI_QUALITY_STATE_DIR=/tmp/pgen-sv-decl-samples-r1 PGEN_SV_STIMULI_QUALITY_TARGET_MAX_ATTEMPTS=128 PGEN_SV_STIMULI_REALISTIC_CORPUS_MODE=0 make -C rust SHELL=/bin/bash sv_stimuli_quality_gate`

records:

- `closed_loop_profiles_passed=2/2`
- `closed_loop_replay_targets_total=4423`
- `closed_loop_parseability_shadow_accepted_total=90`
- `closed_loop_parseability_shadow_parser_rejections_total=0`
- `closed_loop_parseability_shadow_target_timeout_errors_total=145`
- `closed_loop_parseability_shadow_helper_timeout_errors_total=7`
- `parse_full_passes=16/16`
- `perf_observed_generate_avg_ms=154`
- `perf_observed_generate_max_ms=243`

The right interpretation is deliberately narrow.

- wrapper-level replay debt for `module_declaration` and `program_declaration` disappeared in the bounded replay-gap sidecars
- the declaration-family frontier did not fully close
- the remaining declaration-adjacent bounded replay debt is still:
  - `module_declaration_sv_2017`
  - `module_declaration_sv_2023`
  - `program_declaration_sv_2017`
  - `program_declaration_sv_2023`
  - `udp_declaration_port_list`

So the maintained rule is simple:

- use standalone annotations when the steering is meant for a non-`Or` rule as a whole
- use inline branch-local annotations when the rule is an alternation-heavy `Or` surface and the runtime needs deterministic footholds today
- do not overclaim a frontier move as closure just because wrapper-level replay debt disappeared

## Child Footholds

The next retained main-SystemVerilog slice showed the complementary rule.

If a family is already being entered, prefer a child-rule foothold that preserves real descent instead of adding another parent or wrapper short-circuit.

That was the right move for the ANSI UDP seam. After the declaration-wrapper slice, the bounded replay-gap sidecars still carried:

- `udp_ansi_declaration`
- `udp_declaration_port_list`

This was different from the wrapper-level declaration seam:

- the UDP family was already being entered
- the missing debt was inside the ANSI child path
- so another wrapper literal override would have risked retiring only parent debt again

The kept repair in [systemverilog.ebnf](../../../grammars/systemverilog.ebnf) is intentionally small:

- `udp_declaration_port_list` now carries `@sample: "output o, input i"`

That placement matters. It makes the ANSI UDP path cheap through real descent:

- `udp_declaration_sv_*`
- `udp_ansi_declaration`
- `udp_declaration_port_list`

The retained bounded proof:

- `PGEN_SV_STIMULI_QUALITY_STATE_DIR=/tmp/pgen-sv-udp-ansi-r1 PGEN_SV_STIMULI_QUALITY_TARGET_MAX_ATTEMPTS=128 PGEN_SV_STIMULI_REALISTIC_CORPUS_MODE=0 make -C rust SHELL=/bin/bash sv_stimuli_quality_gate`

records:

- `closed_loop_profiles_passed=2/2`
- `closed_loop_replay_targets_total=4158`
- `closed_loop_parseability_shadow_accepted_total=98`
- `closed_loop_parseability_shadow_parser_rejections_total=0`
- `closed_loop_parseability_shadow_target_timeout_errors_total=136`
- `closed_loop_parseability_shadow_helper_timeout_errors_total=7`
- `parse_full_passes=16/16`
- `perf_observed_generate_avg_ms=145`
- `perf_observed_generate_max_ms=233`

The replay-gap sidecars now no longer carry:

- `udp_ansi_declaration`
- `udp_declaration_port_list`

and the remaining declaration-adjacent bounded frontier is down to:

- `module_declaration_sv_2017`
- `module_declaration_sv_2023`
- `program_declaration_sv_2017`
- `program_declaration_sv_2023`

So the practical rule is:

- use wrapper or branch short-circuits when the real problem is selecting a family at all
- use child-rule footholds when the family is already being entered and you want honest descent through the missing inner path

## Active-Profile Truth

One more practical lesson from the same main-SystemVerilog lane is that the runtime and the proof surface have to agree about what the active grammar actually is.

That mattered after the declaration and UDP foothold slices. A focused wrapper-descent experiment showed something subtle:

- active-profile generation was no longer selecting opposite-profile wrapper branches such as `module_declaration -> module_declaration_sv_2023` while running under `sv_2017`
- but the replay-gap sidecars were still reporting those branches as reachable `never_selected` debt

That is not just noisy reporting. It misstates the real closure frontier. Once `@profiles` removes a referenced rule from the active grammar tree, that branch is not an actionable replay target anymore.

The kept fix lives in [stimuli_generator.rs](../../../rust/src/ast_pipeline/stimuli_generator.rs):

- `ASTNode::Or` generation now prunes alternatives whose referenced rules are missing from the active grammar tree
- `generate_gap_report()` now mirrors that same rule and classifies those branches as `unreachable_branch_debt`
- the explicit recorded reason is `references_rule_missing_from_active_grammar`

The retained bounded proof:

- `PGEN_SV_STIMULI_QUALITY_STATE_DIR=/tmp/pgen-sv-profile-prune-r2 PGEN_SV_STIMULI_QUALITY_TARGET_MAX_ATTEMPTS=128 PGEN_SV_STIMULI_REALISTIC_CORPUS_MODE=0 make -C rust SHELL=/bin/bash sv_stimuli_quality_gate`

records:

- `closed_loop_profiles_passed=2/2`
- `closed_loop_replay_targets_total=3878`
- `closed_loop_parseability_shadow_accepted_total=118`
- `closed_loop_parseability_shadow_parser_rejections_total=0`
- `closed_loop_parseability_shadow_target_timeout_errors_total=119`
- `closed_loop_parseability_shadow_helper_timeout_errors_total=0`
- `parse_full_passes=16/16`

The important interpretation is again narrow and honest:

- this does not close the remaining declaration or UDP frontier
- it does remove bogus opposite-profile wrapper debt from the reachable/actionable lane
- the remaining reachable debt is now the real active-profile frontier, not proof-surface churn caused by branches that cannot exist in the active grammar tree

So the maintained rule is:

- if a rule reference is pruned out by profile selection, generation and replay-gap accounting must both treat that branch as outside the active grammar
- proof surfaces should report impossible branches as unreachable, not as reachable work we merely failed to hit

## Lookahead-Interior Truth

The same rule has a second instance, found on 2026-09-29 (`SV-CORPUS-GRAD.35`) when the reach-path
dump gained the branch-target plans (`SV-CORPUS-GRAD.34`): an alternation spelled **inside a
lookahead** — `&( a | b )` or `!( a | b )` — is a parser *assertion*. The generator materialises
nothing for a lookahead (`generate_node` returns the empty string for it), so `generate_or` never
runs on the interior OR, its `selected` counter can never move, and no reach plan can steer into
it (the path walker has no `l` arm, and the reach BFS deliberately does not follow references
inside a lookahead — the `RTL-FE-CLOSURE.5.4` rule). Yet `generate_gap_report()` registered the
interior's alternatives as *reachable* branch targets, so they read `never_selected` forever.

Measured on the 1.0.246 SystemVerilog grammar: **16 of the 20** targets the closed-loop residual
ratchet in `sv_stimuli_quality_gate` had read as regressed were exactly this class
(`data_type_or_implicit_declared`'s `&( declaration_identifier | hash )`, the two
`list_of_type_assignments*` separators' `&( comma non_keyword_identifier ( comma | rparen | semi |
assign ) )`, `param_assignment_sv_2017` / `_sv_2023`, `wildcard_escape_lone_name_shape`), 22
alternatives in 7 rules over the whole grammar; regex carries 2 (`literal_open_brace`'s negative
guard); the other eight grammars none. With the branch-plan dump on, every one of them printed
`[reach-path] target='…/l…#k' … REFUSED: no node at '…/l…'`.

The kept fix mirrors the profile-pruning rule above, in the same function:

- a branch group whose node path crosses an `l` segment is classed `unreachable_branch_debt` with the
  explicit reason `inside_lookahead`; it is never a target and never counted as actionable debt
- the group stays in `total_branches` (it exists in the grammar), and its alternatives are counted
  separately in `summary.unreachable_branches_inside_lookahead` (`default`-deserialised, so a gap
  report written before the field still loads as a `--target-report-input`)
- the syntax-closure gate subtracts that count before comparing `unreachable_branches` with the
  contract's `max_unreachable_branches` — which the contract has always said means the ENTRY-scoped
  predicate — and pins the count itself **two-sided** through a new required contract field,
  `expected_inside_lookahead_branches` (22 for SystemVerilog, 0 for the preprocessor grammar), so a
  grammar edit that adds or removes an alternation inside a lookahead is seen in either direction, and
  a report from an `ast_pipeline` older than the field is refused rather than read as zero

The same class has a **rule** form. A guard rule referenced only inside lookaheads — the
wildcard-escape shapes `wildcard_escape_lone_name_shape`, `wildcard_escape_interface_port_shape` and
`nettype_alias_shape_ahead`, spelled `!( shape )` at every use-site, and `wildcard_import_open_gate`,
the zero-width fact gate they alone reference — is reachable for the static walk (which descends into
lookaheads) and unreachable for the planner's walk (which does not, so every raised-entry plan read
`REFUSED: … is not graph-reachable … (lookahead-only references are not edges)`), and its own-rule
witness dies on `STORE-AWARE-GEN: rule 'wildcard_import_open_gate' fact_count_at_least predicate
unsatisfiable (zero source facts)` because nothing on a path that starts at the guard can plant the
`import pkg::*` fact. Those were the other four of the twenty. The gap report now derives generation
reachability from the planner's graph, classes such a rule `reachable_only_inside_lookahead` (counted in
`summary.unreachable_rules_inside_lookahead`, its own branch groups `inside_lookahead`), and the
syntax-closure contract pins the set by name, two-sided, in `expected_lookahead_only_rules`, apart from
`allowed_unreachable_rules` so neither list can absorb the other's members.

Measured across every grammar the engine loads (the gap report at count 1 / seed 0, before the change
none of these were classed): SystemVerilog **10** lookahead-only rules (the four above plus the keyword
and directive guards `reserved_non_keyword_identifier` / `_sv` / `_v2005` and `lrm_directive_name` /
`_shared` / `_sv_only`, every one spelled `!( guard )` inside the identifier rules) and **28**
lookahead-interior alternatives (the 22 inline ones plus the ORs those guard rules own); regex **9**
rules and **37** alternatives (the character-class range guards around `class_bracket_token` and
`descending_class_range` / `invalid_class_range`); `rtl_frontend` **1** rule (`port_direction_token`,
the very rule `RTL-FE-CLOSURE.5.4` named as having no reach path) and **3** alternatives; the other
seven grammars none. The keyword guards had been "covered" only by own-rule witnesses — a rendered
`reserved_non_keyword_identifier` is a keyword, text the parser rejects in every context the guard
protects — which is the second reason a guard is not a generation target.

The narrow interpretation, as before: this closes no frontier. A branch inside a lookahead is
credited, if at all, only at parse time by whatever the *following* sibling happens to render, and that
is not a generation-coverage question. What the change removes is a permanent, unwinnable residual
so that the closed-loop residual ratchet reads the grammar's real generation frontier — which, on
the 1.0.246 grammar, is empty.

### The zero-plausible-gap proof reads the same classes (svpp contract v4, 2026-10-19)

The SystemVerilog preprocessor's *zero-plausible-gap proof* (`sv_preprocessor_zero_plausible_gap_proof_gate`,
the last stage of its formal-closure umbrella) used to assert the whole unreachable surface EMPTY — true from
the day the dead `trivia` rule left the grammar (2026-06-09) until release `1.0.9` (2026-10-18) added the guard
rules above. Nobody re-pinned it in that slice, the umbrella kept printing `passed` (it computes the surface;
its exit code says its stages ran), and the push mirror's family-status gate was the first reader to turn the
false surface into a tier mismatch (`SV-CORPUS-GRAD.13c.2v.21`). Contract v4 partitions the surface by the gap
report's own reason and judges each class against its oracle:

| class | gap-report reason | what the gate requires |
|---|---|---|
| dead | `unreachable_from_entry` | the allow-lists, still EMPTY — a dead rule or branch is removed at source, never absorbed |
| guard | `reachable_only_inside_lookahead` | `expected_lookahead_only_rules`, two-sided, AND equal to the syntax-closure contract's pin — a one-sided re-pin is refused by name |
| interior | `inside_lookahead` | every alternative inside a pinned guard; the count pinned two-sided in both contracts |
| edition-gated | `references_rule_missing_from_active_grammar` | pinned by id with the gated rule and its `@profiles`; the gap entry must reference that rule, and the grammar's raw AST must carry exactly those profiles on it with `@default_profile` not among them |
| anything else | a reason the proof has no class for | unclassified: the proof refuses until it learns the class |

An **edition-gated alternative** is a branch whose only referenced rule the grammar withholds from the default
profile with an `@profiles` line (the 1800-2023 parenthesized `ifdef` condition, the triple-quoted string, the
1364-2005 version list, …): unreachable in the default-profile grammar graph by construction, reachable under
its own edition. The honest limit: the gap report runs the default profile only, so this proof establishes
*unreachable by gating*; reachability under each edition is the release ceremony's per-profile census and the
three-profile certificate union.

## Per-Target Reach Classification

Each residual target in the coverage gap report carries a **read-only** `reach_classification` field, computed by `generate_gap_report()` (in `../../rust/src/ast_pipeline/stimuli_generator.rs`) purely as analysis over the already-computed targets — it never changes generation, so it cannot affect coverage counts.

It turns the bare residual count into an evidence-backed partition: for each target you can see *why* it is still open, not just *that* it is open. The values are:

- `reachable_by_plan` — a deterministic reach plan exists to steer generation to this branch (it is in principle coverable; remaining miss is a steering gap, not a structural impossibility).
- `no_reach_path` — no reach plan exists to this specific branch from the entry rule as encoded (the reach-path search returned nothing).
- `reachable_rule_not_generated` — a rule-level target that is graph-reachable from the entry but was never successfully generated.

The classification is additive (older report JSON without the field still parses) and is intended as signoff evidence: it answers, per target, whether closing the residual to zero is attainable by steering or whether some targets are structurally out of reach.

### A reach directive fires ONCE — the shallowest entry of its rule

A reach plan is a path, and a BFS path visits each rule exactly once. So every directive it installs —
an OR branch choice or a forced quantifier minimum — describes **one** decision, at the shallowest
entry of the rule that owns it. Any deeper re-entry of that same rule is recursion *below* the
directive, and must take its minimal terminating form instead of re-applying it.

`generate_or` has enforced that since `RTL-FE-CLOSURE.5.6`. `generate_quantified` did not, and the
consequence was that **left-recursion elimination was unwitnessable by construction, in every
grammar** (`ENGINE-UNIVERSAL-SERVICES.10`). The eliminator rewrites a left-recursive rule to

```
X := X_lr_base ( X_lr_suffix )*        X_lr_suffix := op X
```

so the forced quantifier's own body re-enters the rule that owns the quantifier. Each re-entry
re-forced the `*`; the derivation never terminated; the forced descent died on depth; and the
enclosing choice — which falls back by design so generation still terminates — quietly rendered a
sibling. The census then read `parsed=true witnessed_target=false`, which is *indistinguishable from
an engine-shadowed dead rule* for a rule that is live and exercised.

Both paths now enforce the same invariant, scoped identically: the guard fires only on a genuine
re-entry **and** only when the quantified element can reach back into its owning rule, so every
non-recursive forced quantifier renders byte-identically.

⛔ Fixing this took SystemVerilog's union residual from 2 to 1, not to 0. The remainder is a
**different** mechanism worth knowing when you author a grammar: `select_expression`'s catch-all
alternative reaches the general expression hierarchy, which parses `&&` and `||` itself, so under
longest-match a bare-identifier seed absorbs the whole operand and the suffix never commits — no
amount of path forcing can witness a suffix whose *seed* the grammar lets a sibling swallow. Choosing
a seed that terminates is the witness planner's remaining job there.

Another useful boundary in the same main-SystemVerilog lane was the old runtime restriction on rule-level steering.

Until this slice, rule-level `@sample` and active-entry `@probe_sample` could not fire when the target rule root was an `Or`. That meant top-level wrapper rules with plain alternation could only be steered with branch-local annotations, even when the cleaner design would have been a rule-level helper foothold.

That runtime restriction is now gone in [stimuli_generator.rs](../../../rust/src/ast_pipeline/stimuli_generator.rs). Rule-level literal and probe overrides now work on `Or` roots too, with focused regression tests covering:

- rule-level `@sample` on an `Or`-root entry rule
- rule-level `@probe_sample` on an `Or`-root helper rule that must stay inactive during non-entry expansion

The important practical lesson is that a newly-valid capability is not automatically a good idea everywhere.

The first broad use, a standalone `@probe_sample: ";"` on `statement_or_null`, was intentionally rejected because the bounded maintained gate regressed to:

- `closed_loop_replay_targets_total=4070`

The kept use was narrower:

- [systemverilog.ebnf](../../../grammars/systemverilog.ebnf)
- standalone `@probe_sample: "1"` on `sequence_expr`

Direct probes now emit only `1` for both profiles:

- `sv_2017`
- `sv_2023`

The retained bounded proof:

- `PGEN_SV_STIMULI_QUALITY_STATE_DIR=/tmp/pgen-sv-or-probe-sequence-r1 PGEN_SV_STIMULI_QUALITY_TARGET_MAX_ATTEMPTS=128 PGEN_SV_STIMULI_REALISTIC_CORPUS_MODE=0 make -C rust SHELL=/bin/bash sv_stimuli_quality_gate`

records:

- `closed_loop_profiles_passed=2/2`
- `closed_loop_replay_targets_total=3870`
- `closed_loop_parseability_shadow_accepted_total=102`
- `closed_loop_parseability_shadow_parser_rejections_total=0`
- `closed_loop_parseability_shadow_target_timeout_errors_total=124`
- `closed_loop_parseability_shadow_helper_timeout_errors_total=27`
- `parse_full_passes=16/16`
- `perf_observed_generate_avg_ms=151`
- `perf_observed_generate_max_ms=230`

That is a small but real replay improvement over the retained `3878` baseline, and it gives us a sharper rule for future work:

- `Or`-root rule-level probes are now a valid runtime tool
- still spend them on the narrowest helper seam that actually lowers replay debt
- do not keep a broader probe just because the runtime now supports it

## Round-Trip Stability: The Closed Loop Must Not Out-Generate Its Own Parser

The closed-loop generator's most important contract is the one that is
easiest to violate silently: **every sample it emits must parse back.**
A grammar-driven generator can produce a token sequence that is locally
valid at every production step yet, when the parser re-lexes the whole
string left-to-right, re-associates tokens differently than the
generator intended — yielding a structurally-invalid file the parser
*correctly* rejects. That is **generator over-generation**, not a
parser or grammar bug. The fix is always to constrain the generator (we
never loosen the `parser_rejections == 0` precondition, and we never
file a parser bug for output the parser is right to reject).

This section documents the parser/EBNF-agnostic round-trip-stability
hardening landed for the SystemVerilog preprocessor closed loop
(`SV-EXH-PROOF.2.3.2`). Every mechanism below is a **general property
of grammar structure or regex shape** — there is not one grammar rule
name, sigil, or parser identifier in the production logic. They benefit
*any* grammar with the same shape.

### The failure shape, by example

The preprocessor closed loop was emitting files like (minimised):

```text
`ifdef X
`define Y `endif
```

Each line is locally valid: `` `ifdef X `` opens a conditional,
`` `define Y … `` defines a macro whose body is the rest of the line.
But a macro body is line-greedy text, so on re-parse the only
`` `endif `` is **swallowed into `Y`'s macro body** — the conditional
is never closed, the file is invalid SV, the parser rejects it. A
seven-sample matrix pinned the mechanism precisely:

| Sample | Parses? | Why |
| --- | --- | --- |
| `` `ifdef X⏎`define Y `endif `` | **reject** | only `` `endif `` absorbed by the macro body ⇒ unclosed |
| `` `ifdef X⏎`define Y z⏎`endif `` | pass | a real newline ends the macro body; `` `endif `` is its own line |
| `` `define Y `endif `` (no open conditional) | pass | the lexeme is valid *in isolation* — the defect is **contextual** |
| `` `ifdef X⏎`endif `` | pass | plain balanced |
| `` `ifdef X⏎`define Y `endif⏎`endif `` | pass | the *second* `` `endif `` closes it — proving first-match closer-stealing |
| `` `ifdef X⏎`define Y `notakw⏎`endif `` | pass | a non-closer macro-ref is harmless |
| `` `ifdef X⏎`define Y `notakw `` | reject | genuinely unclosed (control) |

The decisive lesson from the matrix: the same lexeme is fine standalone
and fatal inside an open construct, so the constraint must be
**contextual**, never a blanket ban (a blanket ban would also delete
legitimate language coverage).

### Mechanism 1 — scoped structural-closer guard

When a rule has the shape `R := … item* CLOSE` (a quantified/optional
body followed by a *required fixed-literal closer*), the generator now
pushes `CLOSE`'s literal onto a dynamically-scoped forbidden set while
it generates the body, and pops it before generating `CLOSE` itself.
Any **free** terminal (a regex whose HIR has a class / repetition /
alternation — e.g. an identifier-like macro reference) materialised
anywhere in that open body is re-rolled, then cleanly discarded, if its
text contains an active closer lexeme.

- Fixed-literal terminals are *exempt* — a legitimately-nested
  same-construct's own closer still generates ⇒ **nesting-safe**.
- The set is empty when no closer-bearing construct is open ⇒ the
  lexeme is still freely generatable standalone ⇒
  **coverage-preserving** (this is what the `` `define Y `endif ``
  standalone case above requires).

The closer literal is resolved purely structurally (rule reference →
sequence → regex HIR), so a rule like
`pp_endif := kw_endif directive_tail? newline?` correctly resolves to
`` `endif `` (the optional trailing parts are nullable-skipped).

### Mechanism 2 — the structural-sigil hazard gate (the subtle one)

The first cut of Mechanism 1 over-fired. Consider a macro-parameter
list `macro_formals := lparen … rparen`: its closer lexeme is `)`. A
substring guard would then forbid *any* free terminal containing `)` —
including a block comment `/*N)*/` — even though a `)` inside a
`/*…*/` comment is **never re-lexed as the closer** (the comment is one
token). Forbidding it is pure, harmful over-restriction.

The agnostic fix: a closer is a genuine round-trip hazard for free
content **only when its lexeme begins with a grammar-declared
structural sigil** — a character some content rule's author
*leading-negated* (the same `grammar_content_sigils` set used by the
permissive-content rule). `` `endif `` begins with `` ` ``, and
`` non_directive_text := /[^`\r\n]…/ `` leading-negates `` ` ``, so it *is*
a sigil; `)` is ordinary punctuation no content rule negates, so it is
*not*. The guard engages for `` `endif ``, stays inert for `)`. This is
derived entirely from the grammar the author wrote.

> Discipline note: this bug was found by **tracing the actual
> generator decisions on a faithful reproduction**, not by reasoning.
> The first four root-cause theories were each falsified by the gate or
> by a decisive experiment. The rule we keep relearning: *verify the
> mechanism on the failing artifact; the gate is the arbiter, not the
> argument.*

### Mechanism 3 — literal/probe-hint route also guarded

`@sample` / `@probe_sample` literal hints return their string directly
from `generate_rule` / `generate_or`, bypassing the terminal
materialisation path. Under target-drive those routes are active, so
the same closer-collision check is applied there too (skip the hint,
fall through to normal guarded generation). Same principle, every
generation route.

### Mechanism 4 — line-terminator completeness

The deepest case: `pp_define := … macro_body? newline?`. The trailing
newline is *optional* in the grammar, but `macro_body` is line-greedy,
so when the generator skips the newline and another directive follows,
the macro body absorbs it (the failure shape above). The agnostic rule:
a sequence of the form `… <line-greedy content terminal> … <optional
newline terminator>` must **force-emit** that trailing newline
(generate the quantified inner exactly once). "Line-greedy" and
"newline terminator" are both decided from regex HIR
(`regex_is_line_greedy` = an unbounded repetition over a class that
excludes `\n`; `regex_is_newline_only` = language ⊆ `{\r,\n}`,
non-nullable). A trailing newline is universally benign, and the
detector fires *only* on that shape, so grammars without it are
untouched.

This one has a real trade-off, documented here because the trade-off
is the interesting part: forcing the newline removes the
`newline?` = 0 (no-trailing-newline, EOF) variant from the *single
deterministic syntax-probe sample*. That is **not** new dead grammar —
every branch stays statically reachable from entry; the genuine
unreachable surface (gap-report `reason=unreachable_from_entry`) stayed
exactly the benign `trivia` pocket, *and shrank* (`line_comment` became
reachable). The count=1 burn-down arithmetic shifted, so the two
downstream proof contracts were re-baselined **in the same slice**
(syntax-closure `max_unreachable_branches` 13→24 with the arithmetic
spelled out; zero-plausible-gap `allowed_unreachable_rules`
`[line_comment,trivia]→[trivia]`, a *stricter* invariant). A generator
change owns all its downstream proof contracts in-slice — re-baselining
honestly with the genuine surface verified is the doctrine, not
masking.

### Results

- Closed-loop `parser_rejections` for the SV preprocessor:
  `5 / 3 → 0` on both the aggregate and reachability sidecars
  (gate-verified, fresh build).
- `zero_plausible_grammar_level_gap_proof_surface: true`,
  `unmet_proof_criteria: []` — the zero-plausible-gap proof surface is
  established.
- Cross-parser closed loop: full engine test suite green
  (`448` + `468` lib, integration suite green) — the shared
  `generate_sequence` / regex-materialisation path is all-lanes-safe.

### The portable rule

> A closed-loop generator must be **round-trip self-consistent**: a
> generated artifact has to re-parse to the structure the generator
> intended. The hazards are general and recur across grammars — a free
> terminal spelling a structural closer; a line-greedy content terminal
> not newline-terminated before following structure; a free *identifier*
> terminal spelling a reserved keyword that a sibling negative lookahead
> excludes. Detect them from grammar/HIR shape, constrain generation
> contextually (never a blanket ban, never loosen `== 0`), and when a
> correctness fix legitimately shifts a downstream burn-down metric,
> re-baseline that contract honestly in the same slice after proving the
> genuine reachable surface is intact.

### Mechanism 5 — keyword-as-identifier (negative-lookahead) round-trip guard

A fifth instance landed for `rtl_frontend` (`RTL-FE-CLOSURE.6`). Its
`non_keyword_identifier := !kw_always … !kw_wire simple_identifier` rule
excludes every reserved keyword from an identifier position, but the closed
loop could still synthesise an identifier terminal spelling one — e.g. an
enum item `if` — which the parser's `!kw_if` guard then rejects (a
`sample_parse_failure`), or, subtler, re-parses as the *keyword* inside a
different construct (it happens to parse, but to a structure the generator
did not intend). The generator now detects the `!kw … TERM` shape from
grammar/HIR alone — a leading run of negative lookaheads over fixed
keyword-literal rules followed by a terminal — and, on a collision, repairs
the identifier with a **deterministic, RNG-neutral `_` prefix**. `_` is a
valid identifier start and no keyword begins with `_`, so `_`+keyword can
neither *equal* nor `\b`-prefix-match any excluded keyword — covering both
the exact spelling and the `keyword$…` edge that a `\b` word boundary leaves
open. The `_` prefix is chosen over *re-rolling* the terminal precisely
because it consumes no RNG: every other sample in the seed's stream stays
byte-identical, so the certificate-coverage landscape is not perturbed
(re-rolling advances the RNG and silently shifts unrelated samples'
witnesses).

`SV-KEYWORD-PRIMARY-FIDELITY.3.2` (2026-07-04) extended the guard from the
`!kw_A … !kw_Z` **fixed-literal** shape to the `!reserved-regex` shape that
SystemVerilog actually uses — `non_keyword_identifier :=
!reserved_non_keyword_identifier identifier`, whose lookahead target is a
regex **whole-word list** `trivia? /(?:parameter|localparam|…|wire|xor)\b/`
(reached via an `Or` of the profile-gated `reserved_non_keyword_identifier_sv
| reserved_non_keyword_identifier_v2005` sub-rules). Before the extension the
detector only recognised fixed-literal keyword rules, so SystemVerilog's
identifier exclusion was **not** actually enforced on the generation side — a
latent gap: the closed loop could emit a reserved word (e.g. `import or::…`,
where `or` is a reserved net/gate keyword) that the parser then rejects. The
detector now resolves the reserved word list from the regex (all branches must
be identifier-shaped whole words, so no other rule shape is ever misread; the
words are precomputed once per generator from the already-profile-filtered
tree), and the same RNG-neutral `_` repair applies (`or → _or`). The
**safety invariant** is unchanged: the generator excludes a word in an
identifier position only where a `!<rule-matching-word> identifier` sequence
exists — exactly where the parser rejects it — so generator and parser agree
by construction. The change is provably inert for every grammar without such a
shape: the six fully-certified grammars (`json`, `regex`, `rtl_const_expr`,
`systemverilog_preprocessor`, `vhdl`, `rtl_frontend`) are measured
byte-identical (they carry no `!reserved-regex` identifier rule, and
`rtl_frontend`'s `!kw` shape is handled by the original fixed-literal path).
Result: `rtl_frontend` certificate-coverage `sample_parse_failures` `1 → 0`
(the original `RTL-FE-CLOSURE.6` case) and SystemVerilog `sample_parse_failures`
`1 → 0` at the affected seed after the `.3.2` reserved-list extension, with the
witness landscape byte-identical at every seed — generator-only, no parser/grammar
change to those grammars, no schema bump.

## Semantic Round-Trip: Context-Valid Generation

Round-trip self-consistency has a **semantic** dimension as well as a structural one. A grammar can
gate a rule with a **semantic predicate** — a `@predicate` annotation the parser evaluates against its
semantic store — and the generator must honour that same predicate, or it emits a structurally-valid
string the parser *semantically* rejects.

The motivating case is a numeric backreference. The regex grammar gates it with

```ebnf
@emit_fact: { kind: regex_capture_group, name: capture }
capture_open = "("                       # each capture group emits a fact at group-open

@predicate: { name: fact_count_at_least, args: [regex_capture_group, $index], phase: post }
numeric_backreference = "\" backreference_digits   # \NN is valid only if ≥ NN capture groups exist
```

(The grammar of regex release `1.1.119` asks `fact_number_at_least` here, the number the last group has, because the
alternatives of a branch reset share their numbers: [the semantic store](semantic-store.md), *The number a thing has*. What
follows holds for both questions: the generator draws from the number in force, and prunes on it.)

The parser accepts `\3` only when group 3 exists. A predicate-**blind** generator would happily emit
`\98495` in a pattern with no groups — which the parser correctly rejects (PCRE2: error 115, reference
to a non-existent subpattern).

PGEN's generator is **semantic-store-aware**: it maintains a generation-time semantic store, **emits the
same facts the parser would** as it generates (a generated capture group emits `regex_capture_group`),
and **consults the same predicate** before committing a gated rule. A `fact_count_at_least(K, …)` rule is
unsatisfiable when zero `K` facts exist (no positive reference can match an empty set), so the generator
*backtracks* to a satisfiable alternative (a single-digit `\1`, or it generates a capture group first)
instead of emitting an invalid backreference. The store snapshots/rolls back in lockstep with the
generator's own backtracking, exactly like the parser's speculation, so a discarded alternative leaves no
phantom facts behind.

This needs **no new annotation** — the generator becomes a second consumer of the existing
`@emit_fact` / `@predicate` vocabulary, so the *same* grammar steers both parsing and generation. It is
**on only for grammars that declare such a predicate**, so every grammar without one generates
byte-identically (the capability is gated on the grammar's own facts/predicates, never on a grammar
name). The capability is tracked by the `STORE-AWARE-GEN` task tree, which has grown the first
`fact_count_at_least` cut (regex) into the full composable set exercised by **SystemVerilog** — the
name-coordinated *declare-then-use prelude* family (`has_fact` / `fact_attribute_equals` over
`type_name` / `variable_binding` / class-scope facts: the generator emits the prior declaration a gated
use needs, diversifies a free name that would otherwise collide with a consumed fact, and arms preludes
even for gates carried by a mandatory *off-path sibling* along the reach path) plus a literal-threshold
*count-prelude* (`fact_count_at_least` with a constant bound — e.g. a required wildcard import), and —
since `ENGINE-UNIVERSAL-SERVICES.109` (2026-09-29) — an *ordering prelude* for a gate that binds no
name: `latest_fact_attribute_equals(K, key, V)` asks whether the LATEST `K` fact carries `key: V`
(SystemVerilog's header-less ANSI port default under `verilog_2005`, governed by the nearest `output
reg` header), so the generator injects one producer iteration — the alternative whose branch-start
`@emit_fact` carries the value, hosted even in a separator-led sequence body — immediately before the
consumer and lets the consumer render normally, while a generation-side prune on the same predicate
refuses the gated shape wherever no such header precedes it (a plan's directives are keyed on rule and
path, so the mandatory first list item would otherwise be forced into the gated shape too). Any
attribute key is producer-matchable now; it used to be `declaration_family` alone.

**Since `ENGINE-UNIVERSAL-SERVICES.184` (2026-12-21)** the generator reads four more things the parser
already did. Each was found because SystemVerilog `1.0.256` added rules the generator could not write.
That moved no parser verdict; it was the stimuli gate's closed-loop residual ratchet that refused it.

- *A fact belongs to the alternative that was written.* An `@emit_fact` placed inside one alternative
  (*Semantic Store*, "Rule-level vs branch-local placement") is emitted, at generation time too, only
  when that alternative is the one rendered. Before, the generator emitted the facts of every
  alternative of the rule. In SystemVerilog's port list the last of them says `defaults: no`, so the
  default of a bare port (`b` in `module m(input int a, b = 2);`) was never written.
- *A choice of two guarded names is not an escape.* SystemVerilog reads a type name that the text does
  not declare through this rule:

  ```ebnf
  unresolved_type_identifier := wildcard_escape_type_identifier | imported_type_identifier
  ```

  The first alternative needs an open `import p::*;` (a count gate), the second an `import p::T;` naming
  it (a name gate). Neither can be written first, so a target behind the
  choice gets the plan that writes the import before it: `import p::*;` and then the use.
- *A forced alternative's own lookahead holds.* When the producer the plan forces opens with a lookahead,
  `&( ansi_header_takes_default_sv ) net_port_header …`, the plan also forces what follows to start with
  a text the lookahead accepts (`input`). The generator still writes nothing for a lookahead in
  general; this covers the alternative a plan forces.
- *The planned entry for such targets.* A branch target whose alternative crosses that choice is planned
  from the file's entry rule, where the import has room to come first, instead of from its own rule. That
  holds even when another alternative of the same rule could write an import: inside the forced
  alternative, nothing comes before the name. The plan writes the import that this alternative needs.
  Before, it could write a declaration for a sibling alternative. Under `net_type_identifier`, whose
  alternatives are `checked_nettype_identifier` and `unresolved_nettype_identifier`, it declared a net type
  for the first while the plan forced the second.
⚠️ **Honest bound** (`ENGINE-UNIVERSAL-SERVICES.115`, 2026-09-29): every prelude is hosted at a
*quantifier* site on the reach path, so a name-gated consumer reached by a linear, unquantified path
(`program := opener decl use closer`) gets no prelude and renders an unbound name — measured as
`{let d;use hye;}` on both a `visibility: lexical` kind and its store-wide control. The generation-time
store also opens no scopes: every generation-time fact lives at the root, which every query can see,
so a kind declared `visibility: lexical` (the *Semantic Store* chapter §4, `ENGINE-UNIVERSAL-SERVICES.89`)
is honoured by the parser's state — the generator receives the same seed and is, today, unchanged by it.

The result is verified per grammar with certificate-coverage, where `sample_parse_failures` is the
**semantic round-trip metric**: zero means every generated sample re-parses through the real parser's
predicates. At the current baseline (deterministic at seeds 0/7/42) the six fully-certified grammars
report `UNKNOWN=0`, `fully_certified=true`, `sample_parse_failures=0` (json, regex, vhdl,
systemverilog_preprocessor, rtl_frontend, rtl_const_expr), and SystemVerilog — the predicate-heaviest
grammar — reports `sample_parse_failures=0` with a canonical (`sv_2017`) residual of `UNKNOWN=11` (down
from 20 since `VERILOG-2005-PROFILE.6.7` promoted the 8 `sv_2017`-profile-unreachable SystemVerilog-only
rules to per-profile `proof`) that the sound multi-config recognized union collapses to **`UNKNOWN=0`**
— so SystemVerilog too is recognized `fully_certified` on the union basis as of 2026-08-22.

⚠️ **The residual's NAME was stale here and was corrected on 2026-08-22**
(`SV-CORPUS-GRAD.13c.2x.9`): the count `1` was right, but this sentence named
`context_member_method_call`, which `SV-CORPUS-GRAD.13c.2y` retired. The live residual is
**`known_unscoped_property_identifier`**.

⛔ **The same correction also published a mechanism for it, and that mechanism was wrong. It is
retracted here, deliberately in place, because a book that quietly reworded itself would leave a
reader who read it yesterday believing something the repository has since measured to be false.**
This paragraph said the rule was *shadowed* — that `prop_primary_sv_2017`'s first alternative
`sequence_expr` claims every bare identifier, so `property_instance` is never reached and the
`has_fact(property_name, …)` predicate never fires — and that seven carriers had been tested with
none committing the rule.

**Both halves were artefacts of a broken instrument.** The seven-carrier table scored each carrier by
grepping the AST dump for the rule's *name*; PGEN's AST is annotation-shaped and carries only the
`kind:`/field names a `->` return annotation writes, and this rule has no return annotation, so that
column could never have reported a commit for any input whatsoever. Re-measured with the rule-outcome
counter that reports entered-versus-committed by rule name
([The Gate Flow](gate-flow.md) · `--dump-rule-outcome-counts-json`), the plainest two-line carrier —
`property myprop; 1; endproperty  property q; myprop; endproperty` — records
`rule_committed_counts["known_unscoped_property_identifier"] = 1`.

**What actually happens is a tie, and it is a tie the certificate already tolerates.** PGEN compiles
alternatives to a longest-match *tournament*, not to a PEG first-match commit, so both
`sequence_expr` and `property_instance` succeed at a bare property name and end on the same byte;
the strict `>` in the winner test keeps the earlier branch, so the *tree* carries the sequence shape
while the *coverage counter* — whose committed semantics keep successful-but-losing branches — still
counts the rule. Give the instance an argument only the property family can parse, such as
`pr(not x)`, and the property branch reaches one byte further, wins outright, and the rule lands in
the winning tree as well.

⇒ **the residual was a planner-carrier gap and nothing else**, and on 2026-08-22 it was closed as
one. Every forced probe the reach planner emitted for this target routed through a `bind`/checker
port connection whose *first element* — `ps_checker_identifier`, a mandatory sibling of the plan's
path rather than a hop on it — was rendered in its `has_fact(checker_name, …)`-gated form. The parser
rejected that, the enclosing choice committed a textually identical `program_instantiation`, and the
property-expression subtree the plan was aiming at was never entered.

✅ The fix is engine-universal: **the reach planner now steers the mandatory siblings of a plan's
path, not only the path**, forcing a sibling's ungated alternative where its choice splits into gated
and ungated. SystemVerilog's canonical `UNKNOWN` went `12 → 11` and its union residual `1 → 0`, with
**zero grammar bytes, zero codegen bytes and zero generated-parser bytes** — the shipped parser is
unchanged — and the certificate tuples of every other family are identical to the digit. No grammar
emits a sample its own parser semantically rejects.

## Directed (Learned) Generation — the FdLoop Loop

Beyond the diverse pass (coverage-guided random sampling) and the witness pass (deterministic
single-target construction), the generator has a third, opt-in mode: **directed generation with a
learned distribution**, adopted from *FdLoop* (Kirschner & Soremekun, "Directed Grammar-Based Test
Generation", arXiv 2508.01472). Where the witness pass forces one named target, the directed loop
steers the **whole distribution** of generated samples toward a measurable goal.

Each round it:

1. **generates** a batch of samples and **scores** each one against the goal (the *fitness*);
2. **selects** the round's best sample and keeps its *derivation log* — the exact ordered-choice
   branches its generation resolved (recorded per sample, at zero cost when the mode is off);
3. **re-learns** a per-choice-point branch distribution from all selected logs so far (counting
   which alternative won at each `rule::path` choice point — a *probabilistic grammar* learned
   from the best inputs), and **resets one randomly-chosen learned group back to uniform** so the
   loop keeps exploring (FdLoop's exploration mutation, drawn from the run's seeded RNG);
4. **installs** the learned distribution: the next round's weighted branch tournament multiplies
   each alternative's weight by its learned count (composed with — never replacing — the
   grammar's declared probabilities and the coverage-deficit guidance).

The first supported goal is **`k_path`**: fitness = how many *new* k-paths (a rule in the context
of its depth-k ancestor chain — the coverage-universe metric) the sample's generation covered.
Run it with:

```bash
./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
  --grammar-profile sv_2017 --entry-rule systemverilog_file \
  --directed-generation-goal k_path \
  --directed-rounds 10 --directed-samples-per-round 5 --directed-k 2 \
  --seed 0 [--directed-report-json report.json]
```

The headline always includes the honest comparator — a **same-seed, same-budget diverse baseline**
(a fresh generator generating `rounds × samples_per_round` samples with no learning):

```text
DIRECTED-GENERATION: goal=k_path grammar='systemverilog' entry='systemverilog_file' k=2
  rounds=10 samples_per_round=5 seed=0
  -> directed covered 723/4111 (17.6%) vs diverse baseline 680/4111 (16.5%) [delta +43]
  learned_groups=56
```

Measured on SystemVerilog (`sv_2017`, k=2, 50-sample budget) the directed loop beats the diverse
baseline at every canonical seed — `+43` k-paths at seed 0, `+104` at seed 7, `+13` at seed 42 —
and the run is **deterministic**: the same seed reproduces the identical report byte-for-byte. On
a small saturating grammar (json: 13/13 k-paths for both) directed and diverse honestly tie —
there is nothing left to steer toward.

The related read-only report `--report-k-path-coverage K` prints the plain diverse-pass coverage
(`covered/universe` at depth K) without the loop, using `--count` samples.

### Goal `corpus_mimicry` — learn from a REAL corpus, generate realistic stimuli

The second goal turns the loop into a **corpus mimic**: give it real-world inputs (real regexes,
real RTL, real JSON documents) and it learns *their* per-choice-point distribution, then generates
fresh stimuli that are **statistically like the corpus** rather than uniform-grammar soup — realistic
workloads for downstream consumers, not just coverage pushers.

The corpus inputs were **not generated by PGEN**, so their derivations must be *attributed*: each
input is parsed by the **grammar-AST interpreter** (the parse-harness engine that walks the same
normalized grammar IR the generator consumes — see *The Parse Harness* chapter), which records
exactly which alternative won at each `rule::path` choice point of the **final accepted
derivation**. That log is *winner-only exact*: tournament losers, backtracked speculation, and
lookahead probes contribute nothing, and memoized subtrees replay their stored choices — so the
learned distribution reflects the derivations themselves, not the parser's search. Inputs the
grammar rejects contribute nothing and are counted honestly in the report. The accepted logs fold
into the corpus distribution, which seeds the loop; per-sample fitness is then **L1 proximity** —
how close the sample's own choice distribution is to the corpus's (1.0 = identical, 0.0 =
disjoint), averaged per choice point.

```bash
# one input per LINE (e.g. a regex pattern corpus):
./rust/target/debug/ast_pipeline grammars/regex.ebnf \
  --directed-generation-goal corpus_mimicry \
  --mimicry-corpus-lines patterns.txt \
  --directed-rounds 10 --directed-samples-per-round 5 --seed 0

# whole file = one input (e.g. source files), repeatable:
./rust/target/debug/ast_pipeline grammars/json.ebnf \
  --directed-generation-goal corpus_mimicry \
  --mimicry-corpus-file a.json --mimicry-corpus-file b.json ...
```

The headline scores the whole generated **population** against the corpus, again with the honest
same-seed same-budget diverse baseline scored identically:

```text
DIRECTED-GENERATION: goal=corpus_mimicry grammar='regex' entry='regex'
  rounds=10 samples_per_round=5 seed=0
  corpus_inputs=2187 accepted=1981 rejected=206 corpus_groups=80
  -> directed population proximity 0.5830 (shared 39/80, 50 samples)
     vs diverse baseline 0.4311 (shared 38/80, 50 samples) [delta +0.1519]
  learned_groups=80
```

Measured on two real external corpora, the mimic beats the plain diverse pass at every canonical
seed:

- **regex ← the PCRE2 upstream test corpus** (2 187 patterns from `regex_corpus_bundle/`, 1 981
  accepted): proximity `0.58 vs 0.43` (+0.15) at seed 0, `+0.17` at seed 7, `+0.21` at seed 42;
- **json ← the JSONTestSuite `y_` corpus** (95 files from `json_corpus_bundle/`; the figures are of the grammar before release `1.0.0`,
  which accepted 81 of them): `0.73 vs 0.56` (+0.17) at seed 0,
  `+0.17` at seed 7, `+0.11` at seed 42.

Both runs are **deterministic** — repeating a seed reproduces the JSON report byte-for-byte.

### Goal `duality_break` — hunt inputs the generator emits but the parser rejects

The third goal turns the loop into an **active bug hunter**. A sample the generator emitted that
the shipped parser then *rejects* is a **generator⟷parser duality break** — by PGEN doctrine a
defect to surface, never to shrug off. Where the certificate-coverage round-trip *checks* for
such breaks passively (`sample_parse_failures`), this mode *chases* them: per-sample fitness
rewards rejections, graded by **novelty** (a rejection whose *signature* — the parser's error
message with digit runs normalized away — was never seen before scores highest), so the learned
distribution steers toward rejection-prone derivation regions and fresh failure classes. Every
unique signature is then **shrunk** to a minimal reproducer that still fails with the *same*
signature.

```bash
./rust/target/debug/ast_pipeline grammars/regex.ebnf \
  --directed-generation-goal duality_break \
  --directed-rounds 10 --directed-samples-per-round 10 --seed 0 [--directed-report-json r.json]
```

```text
DIRECTED-GENERATION: goal=duality_break grammar='regex' entry='regex' rounds=10
  samples_per_round=10 seed=0
  -> directed rejected 8/100 unique_breaks=5 vs diverse baseline rejected 7/100 learned_groups=31
  DUALITY-BREAK: signature="MARK shorthand verb requires a non-empty argument"
                 occurrences=3 shrunk_reproducer="(*:)"
  DUALITY-BREAK: signature="quantifier cannot be applied directly to an anchor"
                 occurrences=1 shrunk_reproducer="$*"
  ...
```

The oracle is the **real registered generated parser** (so this goal needs a registered grammar
and a `generated_parsers` build); a self-contained end-to-end proof runs the hunter over the
scratch slot carrying a deliberately generation-blind `!"x"` lookahead — it finds the break and
shrinks the reproducer to exactly `x`.

**What the first real hunts found.** The SystemVerilog preprocessor gets a clean bill (0
rejections in 100 samples at each canonical seed). The regex family does **not**: at every seed
the hunter surfaces real breaks (~8 % of samples, 5–7 unique signatures per 100-sample run) —
generated patterns that parse *structurally* but violate the parser's PCRE2-faithful post-parse
contract, e.g. an empty MARK verb argument `(*:)`, a quantified anchor `$*`, a callout number
over PCRE2's 255 limit `(?C262)`, `\Q`/`\E` forms the class analyzer calls unterminated `[\Q]`,
and a scan-substring verb referencing an unknown capture `(*scs:('_'))`. These are honest,
previously-unmeasured generator debt — the generator does not consult the post-parse contract
layer when it renders those constructs — and closing that class is tracked as its own
`STIMULI-SIGNOFF` leaf. (Certificate coverage reports `sample_parse_failures=0` for regex even
at 100/200 samples because the cert pass generates under its own budgeted, coverage-steered
configuration whose distribution avoids these rare forms — the hunter's plain-configuration pass
is exactly what exposes them.)

**Closure progress.** Root-causing these classes (the `STIMULI-SIGNOFF.13` design record) showed
each one is a PCRE2 rule living in the out-of-band post-parse validator instead of the EBNF —
and the fix program encodes them into the grammar one class at a time. The quantified-anchor
class (`$*`) is CLOSED: regex release `1.1.82` makes anchors their own non-quantifiable `piece`
branch, so the generator can no longer render the form at all — the hunter re-run at seeds
0/7/42 shows that signature gone (and the same slice fixed a real released-parser divergence:
PGEN had wrongly ACCEPTED quantified *escape* anchors like `\b*` that PCRE2 rejects). The
verb argument-shape classes (`(*:)` empty MARK argument and `(*SKIP=)`-style malformed verbs)
are CLOSED the same way: regex release `1.1.83` encodes PCRE2's per-name-class argument shapes
(MARK requires a non-empty `:`-argument; verbs take `:` only; `LIMIT_*` options require
`=digits`; other options are bare-only) as name-class-conditional grammar branches — the MARK
payload is now structurally non-empty, so the generator can no longer render `(*:)` at all (and
this slice too fixed real released-parser divergences: PGEN wrongly accepted `(*UTF=5)`-class
`=`-forms, bare `(*LIMIT_HEAP)`, and mid-pattern `=`-form options). Landing it also surfaced a
NEW tracked generator gap (`STIMULI-SIGNOFF.14`): the stimuli generator has no generation arm
for the codegen-native builtins (`builtin_any_char`) — forcing a required payload made that
visible ("Missing rule"), and the grammar pairs the superset payload with a positively-enumerated
generatable core as the generation-faithful encode. The class-member VISIBILITY class (`[\E]` —
the generator emitted invisible-only classes the parser rejected) is CLOSED the same way: regex
release `1.1.84` encodes PCRE2's full class-open model (non-emptiness counts only VISIBLE
members; the negation caret is recognized through invisibles; an initial `]` after invisibles is
a literal member; in-class `\Q` is always the quote-opener), so invisible-only class bodies are
no longer grammar-derivable and the hunter re-run at seeds 0/7/42 shows that signature gone
(directed rejections 1/1/2 → 1/0/0 per 100; this slice too fixed real released-parser
divergences — 17 rejects-valid flips like `[\E]x]`/`[^^]` plus 3 accepted-but-mis-parsed
negation ASTs, ledger `REGEX-0091`). The numeric-callout range class (`(?C4135)` — the
generator emitted out-of-range callout numbers the validator rejected, 5 per 60 generated
callouts) is CLOSED the same way (`REGEX-PCRE2-FIDELITY.3.16`, surface-neutral — no version
bump): the PCRE2 value bound (≤ 255, arbitrary leading zeros, err 138) is encoded
STRUCTURALLY as `callout_number` (leading zeros + an optional nonzero-led core ≤ 255), so an
out-of-range callout is no longer grammar-derivable (duality probe 5/60 → 0/60) — notably,
the leaf's originally-declared `@range: [0, 255]` value-constraint design was adjudicated OUT
tools-first: the SC-08 guard and its generation sampling are ATOM-scoped, so on the
self-hosted grammar's native `digits` body `@range` is inert on BOTH sides (generation-probed:
`7562`, `3245`, `0935`… emitted). The scan-substring capture-list class (`(*scs:('_'))` /
`(*scs:(4135))` — the generator invented capture names and out-of-range indices that the
full-pattern inventory check rejected; a focused probe measured **54 of 57** generated scs
groups contract-rejected) is CLOSED differently (`STIMULI-SIGNOFF.13.4` +
`REGEX-PCRE2-FIDELITY.3.17`, surface-neutral — no version bump), because this class CANNOT
be grammar-encoded at parse time: PCRE2 validates the list against the **full-pattern**
inventory and forward references are legal (`(*scs:('a'))(?<a>x)` compiles), so a parse-time
store gate would wrongly reject valid patterns. It is instead the first consumer of the new
**generation-side store gates** (`@gen_emit_fact` / `@gen_predicate`, the annotation-system
chapter): each rendered capture name registers a generation-time fact, and the scs list items
draw a live name / an in-range index from that store — references to already-generated
targets, the sound subset — with zero prior captures making the whole scs branch cleanly
ungeneratable. The hunter re-run at seeds 0/7/42 shows the scs signature GONE (directed
rejections 2/0/0 breaks → the sole residual is the start-option-position class below), the
parse surface is byte-identical (21/21 AST byte-compares), and regex certificate coverage
holds at `224/224` `UNKNOWN=0` across seeds 0/7/42. The remaining classes are owned by
further `REGEX-PCRE2-FIDELITY.3.x` leaves — the hunter-visible residuals are now exactly
two classes, both pinned with named owners in the duality-hunt gate below (the `.13.3`
enumeration outcome): the START-OPTION POSITION class (`E(*UTF16)`, first observed at
seed 0 during the `.3.17` re-run) and the QUANTIFIED-VERB class (`(*FAIL)+`,
`REGEX-PCRE2-FIDELITY.3.20`).

### The duality-hunt gate — the honest plain-config coverage, pinned

The hunter lane is a repo-standard deterministic gate:

```bash
make -C rust SHELL=/bin/bash duality_hunt_gate
```

It runs every lane pinned in the tracked contract
(`rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json`) — regex and the
SystemVerilog preprocessor at the canonical 100-sample discovery budget (seeds 0/7/42),
plus regex at a 2000-sample scaled budget (seeds 0/7/42) — and asserts the observed
break-signature set equals the pinned set per lane, with a determinism tripwire (the
first lane runs twice; the two JSON reports must be byte-identical). A **novel**
signature fails the gate: a new break class must be routed to a task-tree leaf, never
shrugged off. A **vanished** pinned signature also fails it: the contract is stale, and
the slice that closed the class re-baselines the contract same-commit — so closure
progress is recorded in the pinned sets, exactly like the cert baselines. This is the
honest plain-configuration duality coverage the cert-spf adjudication mandated:
certificate coverage's `sample_parse_failures=0` claim is config-scoped, and this gate is
what re-earns the duality picture outside that config.

**The enumerated residual universe.** A scaled enumeration (16,000 directed samples
across 8 seeds, plus a 6,000-sample plain diverse corpus replayed sample-by-sample
through the real released parser) found exactly **two** residual classes: the
quantified-verb class (`(*FAIL)+` / `(*:_)*` / `(*COMMIT)*` — only `(*ACCEPT)` may be
quantified) and the start-option-position class (`E(*UTF16)` /
`E(*CASELESS_RESTRICT)` — a start option not at the pattern prefix). The
quantified-verb class was **closed** by `REGEX-PCRE2-FIDELITY.3.20` (release `1.1.87`,
ledger `REGEX-0096`; grammar-encoded — non-ACCEPT directives are a non-quantifiable
`piece` branch, so the generator no longer emits a quantified verb), leaving the
start-option-position class as the sole remaining plain-config duality class
(a rule of the grammar since, like every regex verdict). The counted-quantifier
latent class (`a{5,2}`) did not surface even at this budget. Honest bound: the gate sees only
generator-emitted-but-parser-**rejected** samples — accepts-invalid divergences where
generator and parser agree (the oracle-differential classes) are invisible to it by
construction. Those are closed instead by the `pcre2test` oracle-differential lane: the
stray-`\E`-quantified class (`\E*` / `a^\E*` / `(\E*)`) was closed by
`REGEX-PCRE2-FIDELITY.3.19` (release `1.1.86`, ledger `REGEX-0095`), and the LIMIT
value-range class (`(*LIMIT_HEAP=4294967290)` and larger — PGEN latently accepted any
digit run; the PCRE2 max is `4294967289`) by `REGEX-PCRE2-FIDELITY.3.21` (release `1.1.88`,
ledger `REGEX-0097`; grammar-encoded structurally on `directive_payload_digits`, so the
generator now emits only in-range values — this was the last `@range`-class honest bound).
The residual oracle-differential classes are the named-reference unknown-name family
(`\k<zzz>`, `REGEX-PCRE2-FIDELITY.3.22`) and empty-`\Q\E`-quantified (`\Q\E*`,
`REGEX-PCRE2-FIDELITY.3.23`, spun out of `.3.19`).

Honest bounds: the goal vocabulary is `k_path`, `corpus_mimicry`, and `duality_break` today
(parser code-coverage feedback remains designed-only, tracked in the `STIMULI-SIGNOFF` tree,
leaf `.3`); learning covers ordered-choice branch selection, not repetition counts, so mimicry is
distributional per choice point (branch frequencies), not sequence-level (it will not reproduce
idioms longer than the grammar's choice structure); duality hunting finds only what its parse
oracle rejects, and signature normalization is digit-blind (two defects sharing an error shape
dedup together); and the loops are generation-side and opt-in only — the diverse pass, the
witness pass, and certificate coverage stay byte-identical with the modes off (proven by
pre/post byte-compares at seeds 0/7/42).
