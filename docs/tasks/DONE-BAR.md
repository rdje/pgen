# DONE-BAR: `Done` means SOTA / SIGNOFF-LEVEL done — a user can blindly trust the parser: stimuli-generator proof AND all gates AND all external corpus, and the trust that establishes

## Metadata

- Tree ID: `DONE-BAR`
- Status: `active` (opened 2026-07-29, session #221)
- Family / slice-id prefix: `PGEN-DONE-BAR-<NNNN>`
- Created: `2026-07-29`
- Owner: repo-local workflow
- Director directive: [[feedback_done_bar_is_first_tier_only]]
- Frontier: **`.5c`** (the silent-success sentinel gate — the last unbuilt `.5` gate before `.5d`/`.6`) — `.5b` DONE 2026-07-29 (`PGEN-DONE-BAR-0013`, the ledger criterion in the status gates); `.5a` DONE 2026-07-29 (`PGEN-DONE-BAR-0012`, the 14th enforced doctrine); `.2a`+`.2b` DONE 2026-07-29 (`PGEN-DONE-BAR-0010`/`-0011`); `.1` DONE 2026-07-29 (`PGEN-DONE-BAR-0002`); `.3a` (ANVIL) remains `in progress`

## Goal

Every parser family that claims `Done` in `LIVE_ACHIEVEMENT_STATUS.md` meets **all three legs**,
currently and simultaneously:

1. **stimuli-generator proof** — the family's own generated samples close the loop, zero residual
   actionable-target debt;
2. **all our gates** — every gate covering the family is green *now*, and is actually invoked by
   something;
3. **all the external test corpus** — an officially-recognized third-party corpus, **passing** —
   not triaged, not characterized.

**The purpose those three serve** — *"sota, signoff level … user can now blindly trust the parser"*
(director, verbatim) — is not a fourth leg. It is what leg 2 must GROW to cover: the consumer-facing
checks that no gate performs today (silent-success paths, published-version currency, open ledger
entries, documented boundaries). See "LEG 4 REFRAMED" below; they are owned by `.5`.

Rows that do not meet all three are **demoted**, visibly, with the unmet leg named — to `Provisional` when legs 1-2 hold, otherwise lower.

## ⭐⭐⭐ THE FLOW SHALL GUARANTEE THIS 100% (director 2026-07-29, verbatim) — this is the tree's GOVERNING requirement

> *"So the flow shall guarantee this 100%"*

⇒ **the bar shall not be a checklist someone remembers to apply; it SHALL BECOME an invariant the flow enforces.** ⚠️ **It is NOT enforced today** — the measured blocker is the next paragraph. A
`Done` row that does not meet all three legs must be **impossible to hold**, because a gate fails
while it is held. This reorders the tree: `.4` (enforcement) is not the tidy-up at the end, it is the
point, and `.1`-`.3` are what make enforcement possible.

⛔ **AND THE FLOW CANNOT DELIVER THAT GUARANTEE TODAY — measured, not asserted.** Three findings from
`CI-PARITY-GATE-ROT`, all already in the record, compose into a hard blocker:

| # | measured fact | consequence for the guarantee |
|---|---|---|
| 1 | `sota_exit_gate` — the aggregate that would prove the families — **has never completed green**; best run 2026-07-29 is 32 gates entered / 30 ok / 1 fail at 5 h 05 m | there is no single green proof surface to enforce against |
| 2 | **the AUTOMATIC tier over all 123 gate targets is ZERO** (`.6`): 14 of 15 workflows are `workflow_dispatch`-only, and the one that auto-runs invokes no `make` target | nothing re-proves a `Done` row unless a human asks |
| 3 | the family status gates are reachable **only** through that aggregate | a row can rot for months undetected — exactly how `regex` held `Done` against a gate that disagreed |

⇒ ⭐ **"the flow guarantees the Done bar" is BLOCKED ON `CI-PARITY-GATE-ROT.7` (aggregate green) AND
on the escalated director call about resuming hosted auto-triggers** (`.6`, which spends Actions
minutes and was deliberately not taken unilaterally). Those are not separate projects from this one —
they are this one's prerequisites, and that is now written down rather than discovered later.

⚠️ **HONEST BOUND ON THE WORD "100%", stated up front rather than discovered in an audit.** A
pre-commit hook is bypassable (`--no-verify`), and a locally-run gate proves only the machine that
ran it. The strongest honest guarantee available is: **enforced on every commit through the hook AND
re-proved by an automatic CI lane that no contributor controls.** Leg 2 of the bar already says a
gate nothing invokes does not count as green — the same standard applied to the enforcement of the
bar itself. Anything less gets *stated*, never quietly claimed as 100%.

## ⭐⭐ LEG 4 REFRAMED (2026-07-29, on the director's challenge *"I don't really understand (4). Why do we need it?"*)

**The challenge was right and the original framing was wrong.** Leg 4 was written as *"a downstream
team could build on it without re-verifying"* — a **goal statement, not a criterion**. It is
unmeasurable as phrased, and the director had just required that **the flow guarantee the bar 100%**.
⛔ An unmeasurable leg cannot be guaranteed by a flow. Those two statements were in conflict, and the
conflict was mine.

**But the thing it was pointing at is real, and it is MEASURED in this repo.** Legs 1-3 all ask *does
the parser behave correctly*. They cannot see failures that are invisible to the producer's own tests
and land on the consumer:

| measured failure class | why legs 1-3 cannot see it | evidence |
|---|---|---|
| **silent success** — codegen paths that return `Ok` with **zero diagnostics**, emitting `<property_access>` / `<array_access>` sentinels | the parse SUCCEEDS, so every "did it parse" gate is green while the consumer receives a placeholder node | **6 sentinel emission sites** measured; `DOCTRINE-GAP-OWNERSHIP.3` |
| **stale published contract** | no gate reads the user-facing docs | `PGEN_USER_GUIDE.md:3808,3810` publishes regex `1.1.29`/`1.1.31` as CURRENT; the contract says `1.1.104`/`1.1.106` — **~75 releases stale**; `DOCTRINE-GAP-OWNERSHIP.4` |
| **known open defect found downstream** | by definition our gates missed it, which is why it reached the ledger | released-parser bug ledger |

⇒ **measured: NO gate references the released-parser bug ledger or the user guide.** Zero coverage.

### ⭐⭐⭐ THE RESOLUTION — leg 4 is not a fourth kind of proof; it is a LIST OF GATES WE HAVE NOT WRITTEN

Every item above is a concrete, checkable fact about a *consumer-facing* artifact:

1. zero sentinel/silent-success paths reachable for the family;
2. the published version pair matches the released parser (⇒ a gate that reads the user guide);
3. zero open ledger entries naming the family;
4. the family's acceptance boundary is documented where a consumer looks.

**Written as gates, they collapse into leg 2** (*all gates covering the family are green now and
actually invoked*). ⇒ **the bar is THREE legs, all measurable, all gateable** — which is exactly what
*"the flow shall guarantee this 100%"* requires, and which the four-leg form could not deliver.

⇒ leg 4 is **retired as a leg** and re-entered as `.5`: *the missing consumer-facing gates*.

### ✅ AND IT IS NOT ON THE CRITICAL PATH — measured, which is why deferring it is safe

| family claiming `Done` | leg 1 | leg 3 (external corpus) |
|---|---|---|
| `systemverilog_preprocessor` | — | ⛔ **none** |
| `return_annotation` | — | ⛔ **none** |
| `rtl_frontend` | — | ⛔ **none** |
| `vhdl` | — | ⚠️ triage only |
| `regex` | ⛔ `final_targets=31` | ✅ 3 gates |

**Every one of the five fails legs 1-3 already.** Nothing reaches the consumer-facing checks. ⇒ they
can be built **after** legs 1-3 without ever minting a 2nd-tier `Done`, because no row can be
promoted on legs 1-3 alone while `.5` is open — a row that clears 1-3 is marked
**`PROVISIONAL — consumer-facing gates unbuilt`**, never `Done`.

## ⭐⭐⭐ `Provisional` IS A SHIPPING TIER, AND DISCLOSURE IS LOAD-BEARING (director 2026-07-29)

> *"It means we need to push all the parsers forwards to reach Provisional Done. If we can't find an
> external corpus for some parsers, they will stay as provisional but this should not prevent them
> from being used by downstream customers. The customers should know the state of what they are
> getting, then based on that information, it is up to them to use them or not."*

**This changes the campaign's shape and one of its conclusions.**

- ⭐ **The near-term goal is not `Done` for everything — it is `Provisional` for EVERYTHING.** Legs 1
  and 2 (stimuli-generator loop closed with zero residual debt; every covering gate green *now* and
  actually invoked) are the achievable bar for every family. Leg 3 promotes `Provisional` → `Done`.
- ⭐ **`Provisional` ships.** It does not block downstream use. The consumer is told exactly what is
  proven and what is not, and decides.
- ⛔⛔ **AND THAT MAKES DISCLOSURE LOAD-BEARING, WHICH REVERSES THIS TREE'S EARLIER CONCLUSION.**
  `.5` (the consumer-facing gates) was recorded as *"safely deferred, not on the critical path"*
  because no family reached it. **That reasoning does not survive this directive.** If a `Provisional`
  parser ships and the customer decides from its published state, then the published state being
  TRUE is the thing the whole arrangement rests on — and it is **measurably not true today**:
  `PGEN_USER_GUIDE.md:3808,3810` publishes regex `1.1.29`/`1.1.31` against the contract's
  `1.1.104`/`1.1.106`, ~75 releases stale, with **no gate reading either document**.
  ⇒ **`.5` is promoted from deferred to a PREREQUISITE for shipping `Provisional` honestly.**
  *A disclosure nobody checks is a claim, not a disclosure.*

### ⭐⭐ A DISTINCTION THAT MAKES THE MODEL COHERENT: which families CAN reach `Done` at all

Leg 3 requires an *officially-recognized third-party* corpus. That is available only where the
language is externally standardized:

| family | language owned by | leg 3 reachable? | attainable tier |
|---|---|---|---|
| `systemverilog`, `systemverilog_preprocessor`, `vhdl`, `regex`, `json`, `verilog_2005` | **IEEE / PCRE2 / ECMA / JSONTestSuite** — external standards | ✅ yes, a corpus exists in the world | `Done` (today: `Provisional (corpus pending)`) |
| `return_annotation`, `semantic_annotation`, `ebnf` | ⭐ **PGEN itself** | ⛔ **no — by construction** | ⭐ **`Provisional (ceiling)` — a FINISHED row** |
| `rtl_frontend`, `rtl_const_expr` | a *subset* PGEN defines of SystemVerilog | ⚠️ partially — SV corpora exist but exercise far more than the subset | to be adjudicated in `.3` |

### ⛔⛔ `ceiling` IS DELIBERATELY HARD TO CLAIM — the gradient runs the wrong way

`(ceiling)` says *finished*; `(corpus pending)` says *you still owe work*. **The comfortable label is
the one that closes the row**, so without a rule every awkward family drifts into `ceiling`. The rule:

- `ceiling` requires the language be **defined by PGEN itself** — no external standards body, no
  widely-recognized reference implementation defines it.
- ⛔ ***"We could not find a corpus" is NEVER a ceiling.*** Absence of search is not absence of
  existence. If an external standard defines the language, the row is `(corpus pending)` — however
  long it stays there, and however unlikely the corpus looks.
- ⇒ **exactly three families are expected to qualify**, all three because PGEN authored their
  language. A fourth claim should be treated as suspicious until it names the standard that does not
  exist.
- ⭐ **Mechanizable, and it should be** (`.4`): a `(ceiling)` row must name a `grammars/*.ebnf` PGEN
  authored and carry a justification entry in a tracked register — the `gate_reachability_register_v0.json`
  shape, where an untriaged claim FAILS rather than being reported.

⇒ **three families are permanently `Provisional` and that is CORRECT, not a failure.** Recording this
stops them being re-litigated every audit, and stops the tracker looking like it carries three
never-closing rows. ⚠️ It is a first-pass classification from language ownership, to be confirmed in
`.3` — not a finding.

## Non-Goals

- Lowering the bar to fit the current state. The directive is explicit: *"no 2nd or 3rd tier Done."*
- Silently rewriting history. Dated tracker notes that were correct when written stay; the **current**
  row is what moves.
- Deciding regex's specific residual debt here — that is `REGEX-PCRE2-FIDELITY.ROUTED-IN-2`. This
  tree owns the **bar**, not each family's remediation.

## Acceptance Criteria

- A re-runnable audit reports, per family, the state of each of the three legs, with its own ground
  truth so it says `MISCALIBRATED` rather than reporting a comfortable number.
- Every `Done` row either survives the audit with evidence, or is demoted with the unmet leg named.
- The bar is **enforced**, not just documented, so a row cannot drift back to `Done` without the
  three legs — mechanized once the audit's shape is known (⛔ price before mechanizing:
  `GENERATED-LINT-CORRECTNESS.4`'s rule).

## ⭐ THE MEASURED STARTING POINT (2026-07-29, before any remediation)

Taken at directive time. **Leg 3 is the one the repo is furthest from.**

**Corpus-facing gate targets, all 6 of them:**

| gate | family | kind |
|---|---|---|
| `regex_broader_corpus_proof_gate` | regex | proof |
| `regex_pcre2_textsafe_corpus_gate` | regex | proof |
| `regex_corpus_bundle_contract_gate` | regex | contract |
| `verilog_2005_conformance_gate` | verilog_2005 profile | conformance |
| `sv_external_corpus_triage_gate` | systemverilog | ⚠️ **triage** |
| `vhdl_external_corpus_triage_gate` | vhdl | ⚠️ **triage** |

**External corpus bundles that exist:** `regex_corpus_bundle/`, `json_corpus_bundle/` — and the
JSON one is self-described as *"a characterization, not a conformance gate"*.

⇒ **first-pass reading, to be confirmed by `.1`:** of the families currently claiming `Done`
(`systemverilog_preprocessor`, `vhdl`, `regex`, `return_annotation`, `rtl_frontend`), **only `regex`
has a genuine external-corpus lane — and `regex` is the family currently FAILING its own status
gate.** `systemverilog_preprocessor`, `return_annotation` and `rtl_frontend` appear to have **no
external corpus at all**; `vhdl`'s is triage.

⚠️ **That is a first-pass reading from gate names and directory listings, not a per-family audit.**
It is recorded as the hypothesis `.1` must confirm or refute — ⛔ **not** as a finding. This session
has already produced three instrument defects from exactly this kind of shortcut (a redirect counted
as a read, `systemveriLOG` matching `log`, and a family grep that assumed the `systemverilog_` prefix
when the gate is named `sv_`).

### ⛔⛔ ADJUDICATED BY `.1` (2026-07-29) — the hypothesis above was RIGHT about four families and **WRONG about `regex`, in `regex`'s favour**

Left above verbatim; corrected here rather than back-dated.

| hypothesis | `.1`'s measurement | verdict |
|---|---|---|
| *"only `regex` has a genuine external-corpus lane"* | its two genuine lanes (`regex_pcre2_textsafe_corpus_gate`, `regex_corpus_bundle_contract_gate`) are invoked by **NOTHING**; the lane that runs, `regex_broader_corpus_proof_gate`, reads `rust/test_data/regex/stress_tests.json` — **44 repo-authored cases** | ⛔ **REFUTED** |
| *"`vhdl`'s is triage"* | confirmed **and priced**: 8 declared cases against **13,720** vendored files = **0.058%** | ✅ confirmed, now quantified |
| *"`systemverilog_preprocessor` / `return_annotation` / `rtl_frontend` appear to have no external corpus at all"* | confirmed — zero corpus roots, zero corpus-facing gates for all three | ✅ confirmed |
| *"the 24 `open` tokens may be open defects"* | **168 ledger rows, 0 open** against the ledger's own state vocabulary | ⛔ REFUTED (as suspected) |

⭐ **THE SHAPE OF THE ERROR IS THE LESSON**: the first-pass reading counted **gate NAMES** — three
gates with `corpus` in the name, therefore a corpus lane. Leg 3 asks three further questions no name
answers: *does anything RUN it, does it read the EXTERNAL corpus, and is it a conformance gate or a
triage sample?* All three regex gates fail at least one. **A gate roster is not a proof surface.**

### ⚠️ A LEG-4 SIGNAL, RECORDED AS A HYPOTHESIS

`docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md` contains **24 occurrences of the token `open`**
(against 102 `fixed`, 72 `closed`, 18 `resolved`). ⛔ **That is a token tally, not a count of open
defects** — `open` occurs in prose too. It is recorded because a released-parser ledger with genuinely
open entries is a direct leg-4 blocker for whichever families they name, and `.1` must resolve it to
actual per-family open-defect counts rather than leaving it as an impression.

## Leaves

### `.1` — audit every `Done` claim against the three legs (`done`, 2026-07-29 session #223)

- **Status: `done`** — `PGEN-DONE-BAR-0002`. Instrument `scripts/audit_done_bar.sh` + register
  `rust/test_data/grammar_quality/done_bar_family_register_v0.json` + 3 tracked drivers and their
  captures under `docs/tasks/artifacts/done_bar/`.
  ⛔ **No grammar, no `rust/src/*`, no `generated/*`, no `rust/scripts/*` ⇒ all 11 generated parsers
  BYTE-IDENTICAL BY CONSTRUCTION**; no release / schema / ledger / contract movement.

#### ⭐⭐⭐ THE HEADLINE: **5 of 5 `Done` rows DO NOT MEET THE BAR** — and every one fails all three legs

Derived, not hand-listed: **7** parser families are on the tracker (`LIVE_ACHIEVEMENT_STATUS.md`
table rows joined against `grammars/*.ebnf`), **5** claim `Done`.

| family | tracker | leg 1 | leg 2 | leg 3 | verdict |
|---|---|---|---|---|---|
| `regex` | `Done` | ⛔ UNMET | ⛔ UNMET | ⛔ UNMET | DOES NOT MEET BAR |
| `vhdl` | `Done` | ⚠️ UNPROVEN | ⚠️ UNPROVEN | ⛔ UNMET | DOES NOT MEET BAR |
| `systemverilog_preprocessor` | `Done` | ⚠️ UNPROVEN | ⚠️ UNPROVEN | ⛔ UNMET | DOES NOT MEET BAR |
| `return_annotation` | `Done` | ⚠️ UNPROVEN | ⛔ UNMET | ⛔ UNMET | DOES NOT MEET BAR |
| `rtl_frontend` | `Done` | ⚠️ UNPROVEN | ⛔ UNMET | ⛔ UNMET | DOES NOT MEET BAR |
| `systemverilog` | `Mostly Done` | ⚠️ UNPROVEN | ⚠️ UNPROVEN | ⛔ UNMET | *(context — not a `Done` claim)* |
| `rtl_const_expr` | `Mostly Done` | ⚠️ UNPROVEN | ⛔ UNMET | ⛔ UNMET | *(context — not a `Done` claim)* |

⚠️ **`UNPROVEN` is not a softer `UNMET`; it is the audit refusing to score a leg it cannot see.** It
does not satisfy the bar. The charter said *"expect the audit to fail several rows — that is the
directive working"*; it failed all of them, and the reasons are specific, not systemic pessimism.

#### ⭐⭐⭐ FINDING 1 — the tree's own first-pass reading was WRONG **in `regex`'s favour**

The starting-point table recorded `regex` leg 3 as **"✅ 3 gates"**, the one family with a genuine
external-corpus lane. **Measured, that is refuted:**

- `regex_pcre2_textsafe_corpus_gate` and `regex_corpus_bundle_contract_gate` **read the real PCRE2
  corpus and are invoked by NOTHING** — orphan `make` targets whose scripts no gate calls. (Their
  only references are `ci_workflow_local_gate.sh`'s `assert_tracked` lines: a **mention**, not an
  invocation — the exact defect `CI-PARITY-GATE-ROT.2` had to fix, replayed here as probe RED-5.)
- The one regex corpus lane that **does** run, `regex_broader_corpus_proof_gate`
  (`… <- regex_formal_exhaustive_closure_gate <- regex_parser_family_status_gate`), reads
  **`rust/test_data/regex/stress_tests.json` — 44 repo-authored cases.** It is not an external
  corpus at all.

⇒ **`regex` has NO external-corpus proof in any lane anything runs**, while the 2,189-case PCRE2
oracle corpus sits vendored and unwired. The tracker's *"Broader-corpus proof remains green at
44/44"* reads like external evidence and is not.

#### ⭐⭐⭐ FINDING 2 — `vhdl`'s `Done` rests on a criterion named `external_corpus_backed_proof_surface` that a gate named `_triage_` satisfies, over **0.058%** of the corpus

`vhdl_formal_exhaustive_closure_gate.sh:187-211` sets `external_corpus_backed_proof_surface_present`
from `vhdl_external_corpus_triage_gate`, and asserts the producing gate's identity is *literally*
`vhdl_external_corpus_triage_gate`. Priced (`run_corpus_scale_census.sh`):

| family | declared cases | vendored source files | corpora referenced | coverage |
|---|---|---|---|---|
| `vhdl` | **8** | **13,720** `.vhd`/`.vhdl` | 5 of 10 | **0.058%** |
| `systemverilog` | **7** | **16,388** `.sv`/`.svh`/`.v`/`.vh` | 4 of 14 | **0.043%** |

The bar says *ALL the external test corpus, **passing***, and *"a TRIAGE gate is not a conformance
gate."* `parse_pass_total == cases_declared` is a curated sample reporting itself green.

#### ⭐⭐ FINDING 3 — **2 of the 5 `Done` families have no family-status gate at all**

`return_annotation` and `rtl_frontend` are computed by nothing: no `*_parser_family_status_gate`
emits a status for them, so **no instrument can ever disagree with their tracker row.** The three
that do have one (`sv_` covering two families, `vhdl_`, `regex_`) are exactly the three whose rows
have ever been contested. ⭐ And `README.md` names `return_annotation_support_gate` *"the formal
`Done` gate for the tracked return-annotation claim"* — **it is an ORPHAN**, invoked by nothing.

#### ⭐⭐ FINDING 4 — the `Done` rows rest on artifacts that PREDATE the tracker they assert alignment with

`sv_parser_family_status_gate` and `vhdl_parser_family_status_gate` both assert
`tracker_alignment_ok`. Their newest artifacts are from aggregate run 3 at **09:55** and **13:46**;
`LIVE_ACHIEVEMENT_STATUS.md` was last written at **14:49** the same day. ⇒ the alignment they
recorded is **no longer proven**, so the audit reports green-NOW as `UNPROVEN`, not `MET`. This is
`CI-PARITY-GATE-ROT.5`'s stale-artifact class (*a check that reuses evidence it did not produce,
without checking whether it still applies*) — now measured on the `Done` bar's own inputs, and the
reason the audit compares every artifact against the newest mtime among the inputs it judged.

#### ✅ FINDING 5 — the ledger hypothesis is RESOLVED and REFUTED: **zero** open entries

The tree recorded *"24 occurrences of the token `open`"* as a hypothesis and required `.1` to resolve
it to real per-family counts. Read against the ledger's **own** state vocabulary (derived from its
"State Meanings" section, not a list in the script): **168 rows, 0 open**, across all 7 families.
The 24 was prose, exactly as suspected. ⛔ **But nothing reads that file**, so the fact is *true and
unguarded* — it is `.5`'s third gate, not a leg that passes.

#### ⚠️ TWO DEFECTS IN THIS INSTRUMENT'S OWN FIRST CUT — caught by controls, recorded not hidden

1. **Family-status gates were attributed by NAME prefix**, so `sv_parser_family_status_gate` (prefix
   `sv_`) went to `systemverilog` and **`systemverilog_preprocessor` was reported as having no status
   gate at all** — worse than it measures, when the run-3 artifact plainly records
   `systemverilog_preprocessor_status: Done`, 12/12 criteria satisfied, `final_targets: 0`.
   Attribution is now derived from what each gate **EMITS**; control **C9** pins it and probe
   **RED-4** proves C9 fires.
2. **A gate that RAN AND DIED was reported as merely `UNPROVEN`.** `regex_parser_family_status_gate`
   left a **0-byte** `summary.txt` (the `CI-PARITY-GATE-ROT.14` shape) beside a log naming the real
   cause. The audit now recovers it — *`error: regex tracker alignment mismatch: computed 'In
   Progress' but tracker says 'Done'`* — and reports `UNMET` with the cause, not `UNPROVEN`.
   Control **C10** holds it, conditionally so a clean `rust/target` cannot fail it.

⭐ Both defects moved a verdict in the **flattering** direction for one family and the **harsh**
direction for another. That is why the controls are the deliverable, not the number.

#### ⛔ WHAT THIS LEAF DELIBERATELY DID NOT DO

- **No row is demoted.** `.2` owns that, with this evidence attached — audit first, adjudicate
  second, as the charter requires.
- **No gate was run.** The audit is read-only and cheap (no cargo, no make, no network); it can
  never manufacture the green it is auditing. Everything it could not see it reports `UNPROVEN`.

- **Scope (as chartered):**
  1. Enumerate every row claiming `Done` in the parser-family tables of
     `LIVE_ACHIEVEMENT_STATUS.md` — **derived from the file**, not hand-listed (a hand-list cannot
     see a row nobody added to it).
  2. For each, establish per leg:
     - **leg 1**: the family's residual actionable-target debt and certificate-coverage state, from
       the gates' own artifacts — not from prose;
     - **leg 2**: which gates cover it, whether each is currently green, and whether anything
       actually invokes it (reuse `check_gate_reachability.sh`'s tier model);
     - **leg 3**: whether an officially-recognized external corpus exists, whether it is asserted as
       a **pass** rather than triaged/characterized, and what it currently reports.
  3. Ship it as a **re-runnable, self-calibrating** instrument, with pinned ground-truth facts that
     make it print `MISCALIBRATED` and exit nonzero rather than report a number it cannot back.
  4. Report, per family, `MEETS BAR` / `DOES NOT MEET BAR (leg N unmet: …)`; a row clearing legs 1-3 while `.5` is open is `PROVISIONAL`, never `Done`.
- ⛔ **Do NOT demote rows inside `.1`.** Audit first, adjudicate second — this session has twice paid
  for the opposite order. Demotions land in `.2` with the evidence attached.
- ⚠️ **Expect the audit to fail several rows.** That is the directive working. The instrument must
  not be tuned until the answer is comfortable.

#### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — no instrument existed that could answer *"does this `Done` row meet the
  bar?"*; the tree's own starting point was recorded as a hypothesis from gate names and directory
  listings. `bash scripts/audit_done_bar.sh` now answers it: `audit-done-bar: 5 of 5 `Done` rows DO
  NOT meet the bar` (capture `docs/tasks/artifacts/done_bar/audit_report.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — each unmet leg is located, not asserted. `git ls-files`-derived
  gate universe via `scripts/check_gate_reachability.sh --json`; `vhdl_formal_exhaustive_closure_gate.sh:187-211`
  sets `external_corpus_backed_proof_surface_present` from a gate whose identity it asserts is
  `vhdl_external_corpus_triage_gate`; `rust/test_data/grammar_quality/regex_broader_corpus_v0.json`
  names `source_file: rust/test_data/regex/stress_tests.json`, `expected_case_count: 44`;
  `rust/target/sota_exit_gate/logs/regex_parser_family_status_gate.log` carries
  `error: regex tracker alignment mismatch: computed 'In Progress' but tracker says 'Done'` beside a
  **0-byte** `summary.txt`.
- [x] **FIX** — declarative-tier: a read-only audit + a tracked register, no engine or grammar
  change. The roster is DERIVED (tracker × `grammars/*.ebnf`); the register supplies only what a
  name cannot (gate prefixes, corpus roots) and an unregistered family REFUSES rather than being
  skipped.
- [x] **ADDRESSED (verified)** — before: no instrument, and a first-pass reading that credited
  `regex` with a working external-corpus lane. After, measured: **7 families derived, 5 `Done`, 5/5
  do not meet the bar**; `regex` leg 3 refuted (its two external lanes run by nothing, its running
  lane reads a 44-case repo fixture); `vhdl` corpus coverage **8 cases / 13,720 files = 0.058%**, SV
  **7 / 16,388 = 0.043%**; ledger open entries **24 (token tally) → 0 (real, over 168 rows)**.
  Re-runnable oracles: `bash scripts/audit_done_bar.sh` (exit 1),
  `bash docs/tasks/artifacts/done_bar/run_corpus_scale_census.sh`,
  `bash docs/tasks/artifacts/done_bar/run_ledger_open_census.sh`.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*`, no
  `rust/scripts/*` ⇒ **all 11 generated parsers byte-identical BY CONSTRUCTION** (the emitting
  inputs are untouched, so cert seeds 0/7/42, the fully-certified grammars' byte-identity, the
  external corpus and `ast_shape_contract` cannot move); `bash scripts/check_doctrines.sh` →
  **ALL 13 enforced doctrines PASS**; probe arms **11/11** with every RED arm flipping and every
  CTRL arm holding (`docs/tasks/artifacts/done_bar/probe_arms.txt`).
- [x] **LOCKSTEP** — `README.md` (Standard Commands), `docs/book/src/quality-and-closure-model.md`,
  `LIVE_ACHIEVEMENT_STATUS.md` (tracker note; ⛔ **no row moves — `.2` owns demotion**), `CHANGES.md`,
  `DEVELOPMENT_NOTES.md`, `MEMORY.md`. No release / schema / ledger / contract movement: nothing
  executable changed.

### `.1a` — the audit reported a SUPERSEDED gate failure as a current verdict (`done`, 2026-07-30 session #227, `PGEN-DONE-BAR-0022`)

- **Found by USING the instrument, not by being told**: while pulling the live-status snapshot for the
  `.5d` commit report, `bash scripts/audit_done_bar.sh` printed, three lines apart:

```
regex   tracker: In Progress   (not a `Done` claim — reported for context)
  ⛔ regex_parser_family_status_gate RAN AND FAILED (log …): error: regex tracker alignment
     mismatch: computed 'In Progress' but tracker says 'Done'
```

  ⇒ the audit contradicted itself: it read the tracker as `In Progress` and, immediately below, quoted
  a gate error complaining the tracker says `Done`.

##### ROOT CAUSE — an asymmetry, not an omission, and the audit's own comment describes it

- `scripts/audit_done_bar.sh` has **two** ways to learn a family-status gate's verdict:
  - the **artifact** path (`find_artifact` → a `summary.*`), which at `:427` applies
    `mtime < newest_input_mtime(family)` and reports `⚠️ STALE — older than its own inputs`, with the
    rationale *"a verdict resting on an artifact older than the inputs it judged is not proof"*;
  - the **failed-gate** path (`gate_ran_and_failed`, `:275-289`), which read the log's first `error:`
    line and returned **no vintage at all**.
- ⭐⭐ **The unguarded branch is the one MOST exposed to staleness**: a gate that failed wrote no
  summary, so the only evidence left is a log of arbitrary age. And the leg-2 site's own comment
  already states the governing rule — *"The status gates assert tracker alignment, so a tracker edit
  after the run leaves that alignment unproven even when the recorded answer was `true`"* — which is
  **exactly as true of a recorded FAILURE as of a recorded pass**, and was applied to only one of them.
- **MEASURED instance:** the quoted log's mtime is **2026-07-29 13:49** (epoch `1785325790`);
  `DONE-BAR.2b` (`b704e1ab`, 2026-07-29 **18:37:42**) moved that tracker row to `In Progress`
  **4 h 48 m later**. The complaint was TRUE when written and FALSE when read.

##### FIX

`gate_ran_and_failed` now returns `(rel, error, mtime)` and **both** call sites apply the artifact
path's staleness rule: a failure older than its own inputs is reported WITH its vintage, the recorded
error is still quoted (it is evidence, just not current), and the verdict becomes **UNPROVEN, not
UNMET** — *"the failure may already be fixed; re-run the gate"*. ⭐ Downgrading rather than dropping
keeps the refusal polarity the audit is built on: `UNPROVEN` does not satisfy the bar either, so no row
can be promoted by this change.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — `bash scripts/audit_done_bar.sh` printed `regex   tracker: In Progress`
      and, 3 lines below, `⛔ … error: regex tracker alignment mismatch: computed 'In Progress' but
      tracker says 'Done'` — a self-contradiction in one report.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: `grep -n 'gate_ran_and_failed'
      scripts/audit_done_bar.sh` → definition `:275` returning a 2-tuple with no mtime, consumed at
      `:417` (leg 1) and `:467` (leg 2), while the sibling artifact path at `:427` computes
      `mtime < newest_input_mtime(family)` and reports staleness. Vintage measured with
      `os.path.getmtime` = `1785325790` (2026-07-29 13:49) against `git log --format=%ad` for
      `b704e1ab` = 2026-07-29 18:37:42 ⇒ the artifact predates its own input by 4 h 48 m.
- [x] **FIX** — declarative tier: return the mtime and apply the rule the file already contains at
      both call sites. No new mechanism, no new dependency.
- [x] **ADDRESSED (verified)** — before→after **REPLAYED from `git show HEAD:`**, not described.
      AFTER: leg 1 reads `RAN AND FAILED (log …, mtime 1785325790, ⚠️ STALE — older than its own
      inputs)` + `that failure PREDATES its own inputs ⇒ UNPROVEN, not UNMET — re-run the gate`; leg 2
      reads `⚠️ … but that run PREDATES its own inputs` ⇒ `green-NOW is UNPROVEN, not UNMET`.
      `bash docs/tasks/artifacts/done_bar/run_audit_stale_failure_probes.sh` → **16 passed, 0 failed**
      after the `-0023` probe rebuild (it read 9/0/3-UNJUDGEABLE at `-0022`, on a driver with two
      defects of its own — see the correction below).
- [x] **NO REGRESSION** — ⭐ **CTRL-1 is the arm that matters**: the fix must not make the audit blind
      to REAL current failures. With the same log touched NEWER than every input, the verdict flips
      back to `⛔ … RAN AND FAILED` with **no** staleness claim on either leg — so a fresh failure is
      still UNMET. The audit still exits **0** on the live tree, control calibration still reproduces
      (no `MISCALIBRATED`), and `:371`'s `gate_ran_and_failed(_g)[1]` index-1 use is unaffected by the
      3-tuple. No `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` ⇒ all 11 generated parsers
      byte-identical BY CONSTRUCTION. `bash scripts/check_doctrines.sh` → ALL 14 PASS.
- [x] **LOCKSTEP** — `README.md` (the audit's advertised properties — corrected, see below), this
      tree, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`. No release / schema / ledger / contract
      movement.

##### ⛔⛔ CORRECTION (2026-07-30, `PGEN-DONE-BAR-0023`) — MY OWN FIRST WRITE-UP OF THIS LEAF'S PROBE WAS WRONG

**What I first recorded here, and what is actually true:**

| first recorded | MEASURED |
|---|---|
| the `BEFORE-1` arms were `UNJUDGEABLE` because the retired script *"REFUSED … while `sota_exit_gate` run 4 was executing"* ⇒ **transient contention with a concurrent `make -C rust`** | ⛔ **WRONG.** `audit_done_bar.sh:44` derives `ROOT="$(dirname "${BASH_SOURCE[0]}")/.."` **from its own location**, and the probe ran a COPY from `rust/target/done_bar_audit/stale_failure_probe/` ⇒ `ROOT` resolved to `rust/target/done_bar_audit`, so the reachability precondition could not be found. **Decisive control: the byte-identical retired content run from `scripts/` exits 0, with no aggregate running.** |

⭐ **A DETERMINISTIC PATH BUG WAS MISDIAGNOSED AS FLAKINESS, AND THE "FIX" WAS A 3-RETRY LOOP** — i.e. I
papered over a reproducible defect by retrying it. The retry loop is **removed**; the retired script is
now staged inside `scripts/` so its `ROOT` resolves correctly. ⛔ The concurrency claim is **withdrawn**,
not softened: nothing measured supports it.

⭐ **SECOND PROBE DEFECT, exposed by run 4 itself:** the driver depended on a **REAL** failed-gate log as
its fixture. Run 4 made that gate PASS, overwriting the log, so the RED arms silently lost the failure
they existed to detect (4 passed / 5 failed on the next run). ⇒ **a probe whose fixture is a transient
artifact of the last run is not a probe** — the `.5f` custody lesson, now paid twice. The fixture is
**SYNTHETIC** and built by the driver (it also moves the real summary aside so the failed-gate branch is
reachable at all, restoring both from a trap), so the driver is reproducible on any tree.

⛔⛔ **AND THE ORIGINAL DEFECT IN THAT BLOCK STANDS AS RECORDED:** its first cut asserted an ABSENT string
and therefore **PASSED VACUOUSLY over a 171-byte refusal message** — an arm reaching the right verdict
for the wrong reason (`CI-PARITY-GATE-ROT.4`). Every arm now requires a real verdict before asserting.

**Probes after the rebuild: 16 passed, 0 failed, 0 unjudgeable** — and `BEFORE-1` now genuinely replays
the retired form, reproducing the self-contradiction verbatim (`tracker: In Progress` above an error
claiming the tracker says `Done`), which the earlier vacuous arms never demonstrated.

##### ⛔⛔ TWO FURTHER FINDINGS, ROUTED TO `.1b` RATHER THAN FIXED HERE

1. **The audit's advertised "no make" property is FALSE.** `README.md` described `audit_done_bar.sh` as
   *"read-only and cheap (no cargo, no make, no network)"*. But its hard precondition
   `scripts/check_gate_reachability.sh` executes
   `subprocess.run(["make","-C","rust","--no-print-directory","-s",f"print-{name}"], timeout=30)` at
   `:222-225` — so the audit **does** invoke `make -C rust`. Verified at the source, independently of
   anything else in this leaf; README corrected. ⛔⛔ **CORRECTED 2026-07-30 (`-0023`): the claim first
   written here — that this is *"why it is flaky"* and that the audit *"cannot be relied on while a
   `make -C rust` gate is running"* — is WITHDRAWN.** The refusal that motivated it was a path-depth bug
   in this leaf's own probe (see the correction above), and **no measurement supports a concurrency
   problem.** What remains is a documentation/behaviour drift, now fixed, plus finding (2).
2. ⭐⭐ **A LATENT SILENT-DEGRADATION worse than the flakiness**: that call is wrapped in
   `except Exception: _var_cache[name] = []` (`:227-228`) — a timeout or any failure yields an **EMPTY
   make-variable expansion, silently**. An empty prereq expansion **drops edges**, which is exactly
   calibration defect **(6)** from `CI-PARITY-GATE-ROT.2`'s six-wrong-answers list (*"a prereq list in
   a make variable"*), the one fixed by *"ASK MAKE, DO NOT RE-IMPLEMENT MAKE"*. ⇒ **the fix's failure
   path degrades back into the blindness it was written to cure.** Today that surfaced as a loud
   refusal (the ratchet noticed untriaged orphans), but if the lost edges touch only
   already-dispositioned orphans the census would come out **quietly different and still exit 0** —
   the reachability instrument's 8 ground-truth controls are the only thing standing between that and
   a wrong number.
   ⚠️ **NOT PROVEN, STATED AS AN INFERENCE:** the failing invocation's own log was overwritten by my
   later standalone re-runs before I read it, so *"the 30 s timeout fired"* is the strong reading, not
   a measurement. `.1b` must capture the failing invocation before diagnosing.

### `.1b` — the audit's reachability precondition swallowed its own make failures (`done`, 2026-07-30 session #227, `PGEN-DONE-BAR-0024`)

- **Status: `done`** (2026-07-30, `PGEN-DONE-BAR-0024`) — routed from `.1a` with the evidence above,
  and closed in the same session because it is the one item on that findings list that was a genuine
  open flow defect (`docs/decisions/feedback_flow_findings_are_routed_not_worked.md`).

##### THE FIX — refuse instead of degrading, and the measurement that made it safe

`scripts/check_gate_reachability.sh`'s `expand_make_var` was:

```python
_var_cache[name] = out.stdout.split() if out.returncode == 0 else []
except Exception: _var_cache[name] = []
```

⇒ a timeout, a missing `make`, or a real make error all yielded an **empty expansion**, dropping the
prerequisite edges the function exists to supply and turning reachable targets into "orphans".

⭐ **MEASURED BEFORE CHANGING THE BEHAVIOUR — this is what made refusal safe rather than a source of
false positives:** `make -C rust print-<not-a-variable>` exits **0** with empty stdout. So the
legitimate *"this token is not a make variable"* case **never raises and never returns nonzero** ⇒ an
exception or a nonzero exit can only mean a real failure, and there is **no legitimate empty expansion
to preserve.** Both paths now print what failed and `sys.exit(2)`.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — `sed -n '215,230p' scripts/check_gate_reachability.sh` at the pre-fix
      revision shows `except Exception: _var_cache[name] = []` plus the `else []` on a nonzero exit.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: `scripts/check_gate_reachability.sh:222-229`,
      `expand_make_var`, reached from `:238` for every make-variable prerequisite. `make -C rust
      --no-print-directory -s print-NOT_A_VARIABLE_XYZ` → **exit 0, empty output** (so the swallow has no
      legitimate job); `make -C rust print-RUST_DIR` → `.` (so the success path is real).
- [x] **FIX** — declarative tier, reusing the script's OWN refusal idiom (`print(...) ; sys.exit(2)`,
      as at `:414-420`) rather than inventing one.
- [x] **ADDRESSED (verified)** — before→after **REPLAYED under an induced failure** (a stub `make` on
      `PATH` that exits 127), not described:
      **AFTER** → `gate-reachability: cannot expand make variable 'PARSER_BOOK_GATES' (… exited 127 …)
      Refusing rather than deriving edges from an empty expansion`, **exit 2**, no inventory offered.
      **BEFORE** (retired form from `git show HEAD:`, same induced failure) → **exit 1** reporting
      `json_parser_book_gate: expected reachable, got ORPHAN` — ⭐⭐ **a WRONG orphan census blaming the
      repository for a defect that was actually "make could not run"**. ⭐ And it was caught only because
      a ground-truth control happened to cover that variable — the control's own text predicted this
      exact failure (*"if this regresses, the make-variable expansion of PARSER_BOOK_GATES has
      broken"*), so the old behaviour depended on luck.
- [x] **NO REGRESSION** — GREEN run byte-unchanged: `gate-reachability: OK (124 targets; 93 reachable,
      30 orphan + 1 policy-only, all dispositioned; 8 ground-truth controls reproduced)`, exit 0.
      `bash scripts/check_doctrines.sh` → ALL 14 PASS (this script IS one of the 14). No
      `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` ⇒ all 11 parsers byte-identical BY
      CONSTRUCTION.
- [x] **LOCKSTEP** — this tree, `docs/decisions/feedback_flow_findings_are_routed_not_worked.md` (new),
      `docs/decisions/INDEX.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`. `README.md` needed no
      further change — `.1a`/`-0023` already corrected the audit's advertised properties.
- **Scope (narrowed 2026-07-30 by `-0023`, after the concurrency premise was refuted):** decide whether
  the `except Exception: _var_cache[name] = []` swallow should **REFUSE** instead of degrading to an
  empty expansion, per this repo's own rule that *a check that cannot see must say so*. ⛔ Two items
  from the original scope are **retired, not deferred**: *"capture the failing invocation"* (the cause
  is known — it was a probe path bug, not the make call) and *"consider whether the audit should refuse
  while an aggregate runs"* (no concurrency problem was ever measured). `README.md`'s *"no make"* claim
  was corrected in `-0022`/`-0023`.
- ⭐ **The remaining item is the real one and it is latent, not observed:** no run has yet been seen to
  hit the timeout. Its danger is that if it ever fires, the census comes out **quietly different** and
  still exits 0 unless one of the 8 ground-truth controls happens to cover the lost edge.
- ⭐ **Why this matters more than a flaky script:** every `Done`/`Provisional` adjudication in this
  tree rests on this audit, and `GATE-REACHABILITY` is one of the 14 enforced doctrines. A silent
  empty expansion in its edge derivation is a defect in the instrument that decides whether other
  instruments exist.

### `.2` — demote what does not meet the bar, with the unmet leg named (`todo`, **SPLIT into `.2a` → `.2b`**)

- **Status: `todo`** — ✅ **UNBLOCKED: `.1` is done and every row it must act on is measured**
  (`docs/tasks/artifacts/done_bar/audit_report.txt`). `.2` now has five rows to adjudicate, not one.

#### ⛔⛔ `.2` CANNOT BE A TRACKER EDIT — MEASURED, AND IT REVERSES THE OBVIOUS ORDER (2026-07-29, `PGEN-DONE-BAR-0005`)

`.2` was chartered as *"demote what does not meet the bar"*. Executed literally — as a tracker edit —
**it turns three family-status gates RED, two of which pass today.** Measured by replaying the LIVE
alignment logic, not by reading it
(`docs/tasks/artifacts/done_bar/run_demotion_impact_probe.sh`, capture `demotion_impact_probe.txt`):

| family | the gate COMPUTES | tracker AFTER an honest demotion | alignment |
|---|---|---|---|
| `regex` | `In Progress` | `Provisional (corpus pending)` | ⛔ MISMATCH ⇒ `exit 1` |
| `vhdl` | `Done` | `Provisional (corpus pending)` | ⛔ MISMATCH ⇒ `exit 1` (**passes today**) |
| `systemverilog_preprocessor` | `Done` | `Provisional (corpus pending)` | ⛔ MISMATCH ⇒ `exit 1` (**passes today**) |

**WHY (root cause, located):** the family-status gates implement the **OLD** bar. Their entire
computable vocabulary is `Done` / `Mostly Done` / `In Progress` / `Not Started` — derived from the
live scripts — with **`Provisional` appearing in ZERO gate scripts repo-wide**; they carry no leg-3
criterion at all; and each compares tracker-vs-computed by **exact string equality** then `exit 1`
(`regex_parser_family_status_gate.sh:391-399` and its two siblings).

⇒ **The status an honest demotion must write is a status no gate can COMPUTE.** Demoting first does
not record the truth — it manufactures a disagreement, and blocks `CI-PARITY-GATE-ROT.7` *harder*
than the blocker `.2` was sequenced to clear.

⭐ **THE INVERSION IS THE FINDING: the tracker is not the thing that is wrong.** `regex`'s row was
contested because a gate disagreed with it; here **the gates would disagree with a CORRECT row**.
The bar moved; the instruments that compute against it did not. Fixing the tracker without fixing
the instruments just relocates the lie.

⚠️ **THE PROBE'S OWN FIRST CUT REPORTED `✅ aligns` FOR ALL THREE ROWS — FROM EMPTY STRINGS.** A
broken field split left both sides of the comparison empty, and `"" == ""` is `true`, so the probe
printed the comfortable answer having compared **no data at all**. It was caught because the output
table rendered three blank columns, not because the logic was re-read. ⇒ the probe now **REFUSES**
(`MISCALIBRATED`, exit 3) if either side of a comparison is empty or if it parses other than 3 rows.
**Two empty strings are never evidence of agreement** — the same vacuous-green class as
`CI-PARITY-GATE-ROT.3`'s mistyped filter that replayed zero workflows and printed ✅.

#### `.2a` — teach the family-status gates the new bar (`done`, 2026-07-29 session #224, `PGEN-DONE-BAR-0010`)

- **Status: `done`.** Delivered exactly as chartered, via ONE shared helper
  (`rust/scripts/lib/parser_family_status_bar.sh`, sourced by all three status gates — the `.10`
  duplication lesson applied: `markdown_table_status_for_row` now has a single home):
  1. **`Provisional` is computable**, always qualified, with the qualifier derived from the
     register's `language_owner` exactly as `.1` derives it (`pgen` ⇒ `(ceiling)`,
     `external-standard` ⇒ `(corpus pending)`); an `unadjudicated` owner (rtl_frontend,
     rtl_const_expr) makes the helper **REFUSE (exit 2)** rather than guess — probed (RED-2).
  2. **The leg-3 criterion exists**: `external_corpus_conformance_pass`, added to every family's
     criteria set (regex 8→9, sv 7→8, svpp 12→13, vhdl 10→11). It is met only by a
     register-declared `leg3_surface` `{gate, summary_json, pass_query}` passing the three tests
     `.1` measured every corpus-named gate failing: **conformance not triage** (a `*triage*` name
     REFUSES — RED-3), **external-backed** (the gate script must read a declared corpus root, else
     REFUSE — RED-4), **actually invoked** (reachable per `scripts/check_gate_reachability.sh`; an
     orphan surface leaves leg 3 UNMET with the cause named — CTRL-5). The artifact must satisfy
     the declared pass assertion (CTRL-7). ⛔ NOT a hard-coded false: a fully valid surface scores
     `met=true` (CTRL-6), so `Done` stays honestly reachable the moment `.3` wires a lane.
  3. **`Done` is unreachable while leg 3 is unmet** — the ladder cap (`family_apply_done_bar_status`)
     turns a would-be `Done` into the qualified `Provisional`; statuses below `Done` pass through.
  4. **A misaligned gate now STATES its verdict before failing**: the full summary pair
     (computed status, leg-3 verdict, qualifier, detail) is emitted, THEN `exit 1` — closing this
     family's own instance of the 0-byte-summary shape (`CI-PARITY-GATE-ROT.14`; the `.1` audit had
     to recover this very gate's verdict from its log).
- **Register extension** (`done_bar_family_register_v0.json`): per-family `leg3_surface` (null for
  all 7 today) + a `policy.leg3_surface` entry documenting the declared shape and the three tests.
  The `.1` audit is UNAFFECTED — re-run byte-identical vs the tracked capture, probe arms 11/11.
- **Measured AFTER (replays against the aggregate run-3 artifacts, the same set `.1` audited):**

  | family | run 3 computed (old bar) | now computes | alignment vs tracker |
  |---|---|---|---|
  | `vhdl` | `Done` | **`Provisional (corpus pending)`** | ⛔ exit 1 vs `Done` — correct until `.2b` |
  | `systemverilog_preprocessor` | `Done` | **`Provisional (corpus pending)`** | ⛔ exit 1 vs `Done` — correct until `.2b` |
  | `systemverilog` | `Mostly Done` | `Mostly Done` (cap only affects `Done`) | ✅ aligned |
  | `regex` | `In Progress` | `In Progress` (legs 1-2 unmet ⇒ below the cap) | ⛔ exit 1 vs `Done` — the known `.2b` row |

  ⇒ exactly the chartered outcome: *the gate states the truth, then the tracker agrees with it.*
  ⚠️ The three status gates (and their contract gates) are deliberately RED against today's tracker
  until `.2b` moves the rows — same-session work, not a parked breakage.
- **Consumer surface priced before mechanizing:** the status CONTRACT gates assert criteria-count /
  unmet-array / detail-mapping consistency, not pinned totals — all invariants verified holding on
  every replay summary (jq consistency probe in the verification log). The combined-telemetry gates
  and `sota_exit_gate` copy values (same-run parity), so the new status strings propagate. The
  audit's `STATUS_KEY_RE` derivation and controls C9/C10 verified unaffected.
- `run_demotion_impact_probe.sh` is marked **superseded as a live instrument** (its step-2 column is
  the run-3 snapshot under the OLD logic; its own "Provisional anywhere" count moved 0 → 4). The
  live AFTER instrument is `run_family_status_bar_probes.sh`.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — the demotion-impact probe's measurement (capture
  `docs/tasks/artifacts/done_bar/demotion_impact_probe.txt`): status vocabulary derived from the
  live scripts = `Done/In Progress/Mostly Done/Not Started` only, `Provisional` in **zero** gate
  scripts, and an honest demotion ⇒ `⛔ MISMATCH ⇒ gate exit 1` for 3 of 3 rows.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: the gates compare tracker-vs-computed by
  exact string equality then exit (`regex_parser_family_status_gate.sh:391-399` pre-change, and the
  sv/vhdl siblings), with no leg-3 criterion in any gate; verified against the live scripts by the
  probe's own extraction (`sed -n '/^markdown_table_status_for_row/…'` from the gate, `bash -n`
  clean on all five edited scripts; `git ls-files`-tracked inputs only).
- [x] **FIX** — declarative-tier: one shared shell helper + a tracked-register field + three gate
  rewires; no grammar, no `rust/src/*`, no `generated/*`, no Rust build.
- [x] **ADDRESSED (verified)** — before: `Provisional` computable by 0 gates, leg-3 criterion in 0
  gates, misalignment ⇒ 0-byte summary. After, measured by the re-runnable oracle
  `bash docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh` → **23/23 arms pass**
  (capture `family_status_bar_probes.txt`): vhdl replay `computed 'Provisional (corpus pending)'
  but tracker says 'Done'` with `vhdl_status: Provisional (corpus pending)` IN the emitted
  summary; svpp likewise; sv `Mostly Done` aligned; regex reproduces run-3's `computed 'In
  Progress'` failure now WITH a non-empty summary pair; CTRL-6 proves `met=true` on a valid
  declared surface.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ all 11
  generated parsers byte-identical BY CONSTRUCTION; `bash scripts/audit_done_bar.sh` re-run
  **byte-identical** to the tracked capture (`diff` = 0 lines) over the extended register;
  `.1` probe arms `bash docs/tasks/artifacts/done_bar/run_done_bar_probes.sh` → **11/11**;
  `bash -n` clean on every edited script; `bash scripts/check_doctrines.sh` → ALL PASS.
- [x] **LOCKSTEP** — book (`docs/book/src/quality-and-closure-model.md` — "The family-status gates
  compute the bar"), tracker note (⛔ no row moves — `.2b` owns that), `CHANGES.md`,
  `DEVELOPMENT_NOTES.md`, `MEMORY.md`, this tree. No release / schema / ledger / contract movement:
  no parser behavior changed.

#### `.2b` — move the rows (`done`, 2026-07-29 session #224, `PGEN-DONE-BAR-0011`)

- **Status: `done`.** All five contested rows moved, and the instruments agree with every one of
  them — the order `.2a` established (*the gate states the truth, then the tracker agrees*) held:

  | row | was | now | agreed by |
  |---|---|---|---|
  | `vhdl` | `Done` | **`Provisional (corpus pending)`** | `vhdl_parser_family_status_gate` ✅ aligned (replay green) |
  | `systemverilog_preprocessor` | `Done` | **`Provisional (corpus pending)`** | `sv_parser_family_status_gate` ✅ aligned (replay green) |
  | `regex` | `Done` | **`In Progress`** | `regex_parser_family_status_gate` ✅ aligned (replay green) — BELOW `Provisional` because legs 1-2 are unmet (`final_targets=31`; debt owned by `REGEX-PCRE2-FIDELITY.ROUTED-IN-2`) |
  | `return_annotation` | `Done` | **`Mostly Done`** | no instrument computes it (that IS its leg-2 failure) — see the adjudication below |
  | `rtl_frontend` | `Mostly Done` (was `Done`) | **`Mostly Done`** | no instrument computes it; qualifier WITHHELD as owed (`.3`), per the tree's own no-defaulting rule |

- ⭐⭐ **ADJUDICATION RECORDED — the `.2b` charter table's `Provisional (ceiling)` column entry for
  `return_annotation` is NOT taken, and the reason is the tracker's own vocabulary**: the Status
  Rules define `Provisional` as *legs 1 and 2 MET*; the audit scored return_annotation's leg 2
  **UNMET** (nothing computes its status; its README-named formal gate is an ORPHAN). Writing
  `Provisional (ceiling)` — *a FINISHED row* — over a red leg 2 would be taking exactly "the
  comfortable label that closes the row". ⇒ `Mostly Done`, with the row stating that once leg 2
  closes (the gate wired into an invoked lane + a computed status), `Provisional (ceiling)` is its
  finished state. The charter table's column header says "qualifier the audit derives" — ownership
  taxonomy, which stands — not "the status `.2b` writes".
- **Consumer surfaces corrected forward in lockstep** (a stale claim is the exact disclosure rot
  `.5` exists to gate): `README.md` (return_annotation "formal `Done` gate" prose + the
  rtl_frontend "LIVE row is `Done`" bullet), `docs/book/src/parser-families.md` (regex "still
  computes `Done`" bullet + the rtl_frontend closure paragraph).
- **Instrument updates owned by this leaf, each adjudicated not papered over:**
  - `scripts/audit_done_bar.sh` **C8** pinned a ground truth this demotion legitimately moved ("at
    least one `Done` row"). Replaced by C8′ — *every register family derives from the tracker* (the
    converse of the existing roster⊆register refusal; catches a status-vocabulary change silently
    dropping rows) — and the zero-`Done` case is now stated EXPLICITLY in the verdict ("VACUOUSLY
    green … NOT evidence of parser quality"), never a silent pass.
  - `.1` probe arms: CTRL-1 re-pinned to the vacuous zero-`Done` statement (exit 0); **new CTRL-1b**
    keeps the old arm's essence — a re-promoted unproven `Done` row still FAILS (`1 of 1`); CTRL-2/3/4
    exit expectations updated (the substance they pin is unchanged). **12/12 pass.**
  - `run_demotion_impact_probe.sh` gains a HISTORICAL guard: with the `| Done |` rows gone its
    mutation targets no longer exist, so it states that the demotion landed and exits 0 instead of
    MISCALIBRATING for a reason that is the fix working.
  - `run_family_status_bar_probes.sh` replay arms re-pinned to the ALIGNED steady state (**24/24**);
    the `.2a`-era transitional capture is preserved at commit `09634838`.
  - `sv_parser_family_status_gate`'s leg-3 unmet arm now keeps `details[].detail == unmet[]` —
    its contract sibling asserts that element-wise parity, which regex/vhdl's contracts do not
    (caught by running all three status-contract gates against the aligned replay summaries).

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — with `.2a` landed and the tracker unmoved, the replays showed the
  measured misalignment: `computed 'Provisional (corpus pending)' but tracker says 'Done'` (vhdl),
  the sv sibling for svpp, and regex's standing `computed 'In Progress' but tracker says 'Done'`
  (`.2a`-era capture, commit `09634838`).
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: the five tracker rows asserted statuses
  their own instruments compute differently (`DONE-BAR.1` audit, exit 1, all five rows) — inputs
  all `git ls-files`-tracked; `bash -n` clean across every edited script; the sv contract-gate
  failure was traced with `bash -x` to its `details[].detail == unmet[]` jq assertion, the one
  consumer invariant the three contracts do not share.
- [x] **FIX** — declarative-tier: five tracker-row moves with dated demotion statements, two
  consumer-doc corrections, and the instrument adjudications above. No grammar, no `rust/src/*`,
  no `generated/*`.
- [x] **ADDRESSED (verified)** — before: 5 rows contested by their instruments (audit exit 1,
  5/5). After, measured by re-runnable oracles: `bash docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh`
  → **24/24** with all three status gates ✅ GREEN AND ALIGNED on the moved rows;
  `bash scripts/audit_done_bar.sh` → exit **0**, `0 \`Done\` rows are claimed — nothing to judge,
  VACUOUSLY green` (stated, not silent); all three `*_parser_family_status_contract_gate.sh`
  replayed against the aligned summaries → ✅ pass.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ all 11
  generated parsers byte-identical BY CONSTRUCTION; `.1` probe arms → **12/12** (incl. the new
  CTRL-1b proving an unproven `Done` claim still fails); demotion probe → HISTORICAL exit 0;
  `bash scripts/check_doctrines.sh` → ALL 13 PASS; `mdbook_docs_gate` → green.
- [x] **LOCKSTEP** — tracker rows + tracker note (the snapshot CHANGED — five rows moved),
  `README.md`, `docs/book/src/parser-families.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`,
  `MEMORY.md`, this tree, `docs/TASK_TREE.md`. No release / schema / ledger / contract movement:
  no parser behavior changed.

##### Original charter (kept for the record)

- Only after `.2a` can a demotion be *recorded* rather than *asserted against the instruments*.
- ⭐⭐ **THE AUDIT CHANGED `.2`'s SHAPE. It was written expecting to move `regex`; it must move all
  five, and three of them for reasons that were not on the table when this leaf was written:**

  | row | unmet legs | qualifier the audit derives | what `.2` must state |
  |---|---|---|---|
  | `regex` | 1, 2, 3 | `Provisional (corpus pending)` | residual target debt 31 ≠ 0 (already adjudicated); **and** no external-corpus lane that anything runs |
  | `vhdl` | 3 (1-2 UNPROVEN) | `Provisional (corpus pending)` | its corpus proof is a TRIAGE gate over **0.058%** of the vendored corpus |
  | `systemverilog_preprocessor` | 3 (1-2 UNPROVEN) | `Provisional (corpus pending)` | **no external corpus at all**, though IEEE 1800 cl. 22 defines the language |
  | `return_annotation` | 2, 3 (1 UNPROVEN) | `Provisional (ceiling)` | leg 3 unreachable by construction — but its named `Done` gate is an **ORPHAN** and nothing computes its status |
  | `rtl_frontend` | 2, 3 (1 UNPROVEN) | ⛔ **cannot be issued yet** | language ownership is UNADJUDICATED (`.3` owes it); ⛔ `ceiling` may **not** be taken by default |

- ⛔⛔ **`rtl_frontend` BLOCKS ON `.3`, AND THAT IS THE RULE WORKING.** It is a subset PGEN delimits
  of an IEEE-standardized language. `(ceiling)` would close the row; `(corpus pending)` would keep it
  open. The tree's own rule — *"the comfortable label is the one that closes the row"*, *"absence of
  search is not absence of existence"* — forbids defaulting. ⇒ `.2` demotes it off `Done` with the
  qualifier **withheld and named as owed**, rather than picking the convenient one. Same for
  `rtl_const_expr` when its row next moves.
- ⭐ **A SECOND, CHEAPER LEVER FALLS OUT, AND IT IS NOT LEG 3.** `return_annotation` and
  `rtl_frontend` fail leg 2 because **nothing computes their status** — no `*_parser_family_status_gate`
  exists for either. That is a missing gate, not a missing corpus: strictly less work than `.3`, and
  it is what makes their rows *checkable at all*. Recommend `.2` route it to a new leaf rather than
  leaving it inside the demotion note.
- Each demoted row states which leg is unmet and what would close it. The dated historical notes are
  left intact; the **current** row is what moves ([[feedback_done_bar_is_first_tier_only]]).
- Each demoted row states which leg is unmet and what would close it. The dated historical notes are
  left intact; the **current** row is what moves ([[feedback_done_bar_is_first_tier_only]]).
- ⭐⭐⭐ **ONE ROW IS ALREADY ADJUDICATED AND WAITING — `regex`** (2026-07-29 session #222,
  `PGEN-REGEX-PCRE2-0051`; full evidence in `docs/tasks/REGEX-PCRE2-FIDELITY.md` `ROUTED-IN-2`).
  `regex_parser_family_status_gate` computes `In Progress` against a `Done` tracker row
  (`final_targets == 0` required, **31** measured). The pending adjudication — genuine coverage debt
  vs scope drift — is **settled: scope drift, measured**. `grammars/regex.ebnf` went **88 → 276
  productions (+214%)** since the claim; **9 of the 10** named residual rules did not exist then; and
  the one that did, `backreference`, went from **2 branches to 7+**, so *no* residual corresponds to
  a target that was in scope. ⛔⛔ **That does NOT defend the row — it is the definition of a stale
  claim**, and this tree's own rule decides it: *`Done` is not a snapshot; a grown universe must be
  re-earned.* The two readings were filed as having *opposite* fixes; they **converge**. ⇒ `regex`
  moves off `Done` when `.2` runs, unmet **leg 1** (residual target debt 31 ≠ 0), and the row's
  qualifier is **`Provisional (corpus pending)` at best** — it cannot be `(ceiling)`, since PCRE2 is
  precisely an external standard with a recognized reference implementation, and
  `regex_corpus_bundle/` already vendors it.
- ⭐ **Sequencing consequence, measured:** `CI-PARITY-GATE-ROT.7`'s next `sota_exit_gate` acceptance
  run would burn **5 hours** to re-confirm this same blocker. The gate is right and the tracker is
  stale ⇒ **`.2` should land before that run**, or the run is waste.

### `.3` — close the external-corpus gap (`todo`; ⭐ `.3b` DONE 2026-09-03 — the SV conformance SURFACE exists and is honest; leg 3 stays UNMET by that surface's own number; ⭐ `.3f` DONE 2026-10-08 — that number was UNREACHABLE BY CONSTRUCTION until `.3f` made the assertion read each row under its declared reading and bound what it excludes; ⭐ `.3g` DONE 2026-10-08 — every family's derived status block now carries the counts under that reading)

#### ✅✅ `.3b` — the SystemVerilog external-corpus CONFORMANCE gate + the register's `leg3_surface`, and the audit no longer reads an artifact's PRESENCE as a pass (`done` 2026-09-03, `PGEN-DONE-BAR-0022`)

- **What leg 3 lacked, measured by `.1` and still true this morning**: the only gate reading this family's
  corpus was `sv_external_corpus_triage_gate` — a TRIAGE gate ("characterize, don't game") that asserts nothing —
  and every corpus-named gate in the repository was an `ORPHAN` (`sv_external_corpus_triage_gate`,
  `verilog_2005_conformance_gate`, `sv_combined_telemetry_contract_gate`: invokers `[]`). The register's
  `leg3_surface` was `null` for every family; nobody had ever exercised `family_done_bar_leg3`'s surface path.
- **What landed.** `rust/scripts/sv_external_corpus_conformance_gate.sh` (+ `make sv_external_corpus_conformance_gate`):
  re-measures **both** lanes of the vendored third-party corpus under the declared roots (`stimuli/sv/subs`,
  `stimuli/sv/uvm`) into a scratch state dir through the tracked runner, adjudicates the fresh outcomes against
  the answer keys, and compares them with the TRACKED adjudication via `stimuli/sv/corpus_conformance_compare.py`
  (pure, self-tested on literals): **the exit code is the regression bit** — a tracked `match` that stops
  matching, or an explained divergence turned unexplained, fails the gate — and **`full_pass` is leg 3's bit**
  (every row adjudicated, zero unexplained), recorded in `summary.json` and read by the register's
  `pass_query: ".full_pass == true"`. The two bits are deliberately different questions: "did the parser regress
  against what we recorded?" and "does the corpus PASS?". The family-status battery now PRODUCES the surface in
  the same run before evaluating it (no standalone-default hand-off, FLOW-INTEGRITY item 5), so the gate is
  `reachable` (invokers: aggregate, ci-workflow-manual, sota-policy) — the first corpus-named gate in this
  repository that is.
- ⛔ **The audit had the hole the surface would have fallen through.** `scripts/audit_done_bar.sh`'s leg-3 loop set
  `met_any = True` on ANY artifact of a non-triage, external-backed, invoked corpus gate — it never evaluated the
  pass assertion. The first honest artifact ever produced (`full_pass: false`) would have made the local audit
  read leg 3 MET while the family-status gate read UNMET. Fixed: `leg3_pass_from_artifact` evaluates the
  register's `pass_query` over the gate's `summary.json`; no declared surface / no query / a false query = not a
  pass, each named; controls C7 pin the three cells on literals.
- ⭐ **What this does and does not do for the bar.** It does not move leg 3 to MET — and must not: the bar reads
  *"the external corpus, PASSING"*, and 268 known defects plus 6 174 no-verdict rows stand. It converts leg 3's
  distance from *"no conformance gate exists"* into **a number the surface itself publishes on every run**, holds
  the recorded answer-key agreement as a ratchet (a regression fails the family-status run outright), and makes
  the bar's remaining distance the same object `SV-CORPUS-GRAD.13` burns down. The audit's local view now reads
  the surface's own verdict; the book's tracked view stays UNPROVEN by policy (artifacts under `rust/target/` are
  never tracked), which is a separate, deliberate limit of the publishing model.

**ACCEPTANCE CHECKLIST (TOOLBOX 3.5)**
- [x] **ROOT CAUSE (WHY + WHERE)** — `git ls-files 'rust/scripts/*.sh' | grep -c 'corpus\|conformance'` named three
  corpus-facing SV gates and the reachability derivation read every one `ORPHAN` (invokers `[]`); the audit's leg-3
  line for `systemverilog` read *"the only gate reading the external corpus is a TRIAGE gate"*; the register's
  `leg3_surface` was `null` for all ten families; and `scripts/audit_done_bar.sh` set `met_any = True` on any
  artifact (WHERE: the `leg3()` loop after `find_artifact`). WHY: no conformance gate had ever been written, and the
  audit had never had a surface to evaluate.
- [x] **ADDRESSED (verified)** — bank `docs/tasks/artifacts/done_bar/sv_external_corpus_conformance/probe.sh` **8/8**:
  the compare module's literal ground truth (11 arms), RED through the real CLI (a match that stops matching → exit 1
  naming the regression), the identical-manifest GREEN (exit 0, `full_pass=False` named as leg 3's bit), the
  register + external-backed script, the REAL artifact equal to the published tuple (`5851/268/2606/6174/16336`,
  `no_regression=true`, `full_pass=false`), the family-status evaluator reading UNMET with *"does NOT satisfy its
  declared pass assertion"*, a triage surface REFUSED (rc 2), and the audit — no traceback — printing *"pass_query
  `.full_pass == true` is FALSE over the artifact"*. Reachability: the gate is `reachable` (aggregate,
  ci-workflow-manual, sota-policy); flow-integrity OK.
- [x] **NO REGRESSION** — the gate's own verdict on the tree: **0 regressions, 0 improvements, 0 observed flips** on
  both lanes; fresh and tracked manifests byte-identical (`cdbcdc25…` both); every published family-status block
  equals a fresh derivation after the republish (`check_family_status.sh` OK); ZERO Rust / grammar / generated bytes.
  `GENERATED-REPRODUCIBILITY` re-keyed by the Makefile edit (its emission digest covers the recipe file): tier 2
  re-derived all eleven artifacts byte-identically and the baseline was rewritten with every `parser_sha` unchanged.

`promotion:` knowledge card `docs/knowledge/presence-is-not-a-pass-a-conformance-surface-records-its-own-verdict.md`.

#### ✅ `.3c` — leg 3's TRACKED-ONLY reading published the wrong reason for 35 days, and the assertion it should have published was derivable from the tracked tree (`done`, 2026-10-08, `PGEN-DONE-BAR-0028`; INSTRUMENT tier — `scripts/audit_done_bar.sh`, `scripts/report_family_status.sh`, `stimuli/sv/corpus_conformance_compare.py`, the register; ZERO Rust / grammar / generated bytes)

- **Found, 2026-10-08, by reading the SV book's status block against the audit's own lines.** The block (`docs/systemverilog_parser_book/src/status-and-distance.md`, derived by `report_family_status.sh systemverilog --markdown`, held current by `FAMILY-STATUS-CURRENCY`) read *"the only gate reading the external corpus is a TRIAGE gate, and a triage gate is not a conformance gate"* — false since `.3b` landed `sv_external_corpus_conformance_gate` on 2026-09-03 and the register's `leg3_surface` named it. The audit's LOCAL reading printed the truth above it: `⛔ pass_query `.full_pass == true` is FALSE over the artifact — leg 3 UNMET by the surface's own assertion` (the 02:17 artifact of this morning's formal umbrella: `full_pass=false`, `no_regression=true`, `adjudicated=7485`, `no_verdict=6245`, `unexplained=0`), then `⛔ a TRIAGE gate is not a conformance gate` for the triage sibling.
- **WHY + WHERE, three mechanisms in two scripts.** (1) `report_family_status.sh` derives the BOOK half TRACKED-ONLY (`PGEN_DONE_BAR_TARGET_DIR` → an empty directory; its own header says why: a block that reads green on the machine that ran the gate and stale elsewhere is a sentence about a disk), so the conformance gate's line was `⚠️ no artifact on this machine — result UNPROVEN`; `reason_for()` scans `LEG_REASONS` in table order and returns the first sentence whose token appears in any line — the TRIAGE entry sat before the no-artifact entry, so the sibling's ⛔ became the published reason. (2) `audit_done_bar.sh::leg3()` printed the `⛔ a TRIAGE gate is not a conformance gate` line for every triage gate whether or not a conformance gate stood beside it. (3) `find_artifact()` searched two roots — the gate's own state dir and `sota_exit_gate/work/` — so leg 1 read `rust/target/sota_exit_gate/work/sv_parser_family_status_gate/summary.txt` (mtime 1785376151, 2026-07-29, STALE) while `sv_formal_exhaustive_closure_gate/work/sv_parser_family_status_gate/summary.txt` (02:30 today) was invisible.
- **What landed.** `stimuli/sv/corpus_conformance_compare.py --assert-tracked <manifest> [--lane]` — `compare(m, m)` restricted to the assertion's fields, printed as JSON (`{"rows": 16336, "match": 6069, "explained": 1416, "unexplained": 0, "routed": 2606, "no_verdict": 6245, "adjudicated": 7485, "adjudicated_pass_share": 0.810822, "full_pass": false, "lane": "sv_2017", "source": "tracked manifest"}` on the tracked manifest; two self-test arms, `self-test OK`). The register's SV `leg3_surface` gains `tracked_assertion_command` (the schema sentence on line 8 extended). The audit: `leg3_pass_from_tracked()` evaluates the SAME `pass_query` over that JSON when no artifact exists (a runner seam for the controls), `triage_line(has_conformance_sibling)` prints `ℹ️ a TRIAGE gate characterizes; the family's CONFORMANCE gate carries the assertion` beside a conformance gate and the ⛔ line alone, conformance gates lead the listing, and `artifact_candidates()` adds every invoker chain's nested `work/` path (`nested_artifact_paths`, pure) from the caller graph — not `run_path`'s shortest proof, which stops at a gate that is a make target of its own. Controls C8 (×4: false / true / refused / undeclared → None), C9 (×2), C10 (×2): **16 → 24**. The status script: two reason entries BEFORE the triage one (`UNMET by the surface's own assertion` → *"the external-corpus CONFORMANCE gate's own assertion is false — `full_pass` needs every row adjudicated and zero unexplained divergences, and the tracked manifests still carry no-verdict rows (the corpus table below)"*; `MET by …` and `holds over rust/target/` for the day it holds), and `self_check()` pins the discrimination with the lines in BOTH orders and the informational line alone matching nothing. The eleven published blocks re-rendered: exactly ONE line moved (the SV leg-3 row); VHDL keeps the triage sentence, which is true there.
- **Measured after.** `bash scripts/audit_done_bar.sh` rc 0, `ground-truth controls reproduced: 24`; the SV legs: leg 1 `artifact rust/target/sv_formal_exhaustive_closure_gate/work/sv_parser_family_status_gate/summary.txt (mtime 1791418649, ⚠️ STALE — older than its own inputs)` — the umbrella's 02:30 copy, correctly STALE against this morning's `.6h` engine edit; leg 3 `⛔ pass_query … is FALSE over the artifact — leg 3 UNMET by the surface's own assertion` then `ℹ️ a TRIAGE gate characterizes …`; `report_family_status.sh systemverilog --markdown` → `| 3 — external corpus passing | ⛔ **UNMET** | the external-corpus CONFORMANCE gate's own assertion is false — …`; `vhdl` unchanged; `bash scripts/check_family_status.sh` → `report_family_status: OK (11 published blocks — the family pages and the cross-family view — equal a fresh derivation)` / `family-status: OK`; `bash -n` clean on both scripts.
- ✅ **`.3d` — opened here, closed by `PGEN-DONE-BAR-0029` (the section below): leg 2 read `17 covering gate targets; 16 run, 1 run by nothing` — `sv_combined_telemetry_contract_gate` — while `rust/test_data/grammar_quality/gate_reachability_register_v0.json` records it `accepted-operator-invoked` (*"run per SV campaign rather than on every commit"*).** The audit's leg-2 rule (*invoked by something that RUNS*) and the reachability register's disposition disagree about what *invoked* means, and the family's leg 2 is UNMET on that one row. The gate wraps `sota_exit_gate` (hours) unless pointed at an existing SOTA state dir (`PGEN_SV_COMBINED_TELEMETRY_EXISTING_SOTA_EXIT_STATE_DIR`). Owed: decide whether an operator-invoked campaign gate is a COVERING gate for leg 2 (then the audit reads the register's disposition and says so in its line) or must be run by the family-status gate against the existing SOTA state (then wire it); measure the leg-2 count both ways before choosing. Not folded in here: `.3c` moved no leg-2 byte.

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — `bash scripts/report_family_status.sh systemverilog --markdown | grep '3 — external'` on `48ec8854a` → *"the only gate reading the external corpus is a TRIAGE gate, and a triage gate is not a conformance gate"* while `python3 stimuli/sv/corpus_conformance_compare.py --assert-tracked stimuli/sv/characterization/adjudication_manifest.tsv` (this leaf's mode) derives `full_pass=false` from the tracked manifest and the audit's local reading prints `pass_query … is FALSE over the artifact`; leg 1 `artifact rust/target/sota_exit_gate/work/sv_parser_family_status_gate/summary.txt (mtime 1785376151, ⚠️ STALE …)` with the 02:30 copy on disk.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `scripts/report_family_status.sh` `LEG_REASONS` order + `reason_for()` (first recognised token over all lines); `scripts/audit_done_bar.sh::leg3()` (the ⛔ triage line printed beside a conformance gate) and `find_artifact()` / `ARTIFACT_ROOTS` (two roots, no invoker nesting). WHY: the book half is derived tracked-only, the assertion was derivable from the tracked manifest and nothing declared that derivation, so the leg fell through to the next ⛔ line. Signature (ops / build-flow family): `bash -n scripts/audit_done_bar.sh scripts/report_family_status.sh` clean before and after; `git log -S'TRIAGE gate is not a conformance gate' --oneline -- scripts/report_family_status.sh` names the sentence's commit; the audit's own `ground-truth controls reproduced: 16 → 24` lines.
- [x] **FIX** — INSTRUMENT tier, declarative where it could be: the derivation is a register field (`tracked_assertion_command`) the audit evaluates with the existing `pass_query`; two pure helpers pinned by controls; no Rust, no grammar, no generated byte.
- [x] **ADDRESSED (verified)** — `report_family_status.sh systemverilog --markdown` → *"the external-corpus CONFORMANCE gate's own assertion is false — `full_pass` needs every row adjudicated and zero unexplained divergences, and the tracked manifests still carry no-verdict rows (the corpus table below)"*; the audit's SV leg 1 now names `sv_formal_exhaustive_closure_gate/work/sv_parser_family_status_gate/summary.txt (mtime 1791418649)`; `ground-truth controls reproduced: 24`.
- [x] **NO REGRESSION** — `bash scripts/check_family_status.sh` → `family-status: OK (all published family status blocks equal a fresh derivation)` with ONE line moved across eleven blocks (VHDL's triage sentence, the ebnf / annotation ceilings, the unadjudicated-owner sentences all unchanged); `python3 stimuli/sv/corpus_conformance_compare.py --self-test` → `self-test OK` (every earlier arm + two); `bash scripts/audit_done_bar.sh` rc 0, no `MISCALIBRATED`; `bash scripts/check_doctrines.sh` on the staged set (its last line recorded in the commit message); ZERO Rust / grammar / generated bytes.
- [x] **LOCKSTEP** — this leaf (+ `.3d` opened), the Verification Log and Commit Log, the SV book's status page (re-rendered block + tracked HTML), the platform book's closure-model page (the `leg3_surface` bullet), one knowledge card + `KNOWLEDGE_MAP.md`, `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`.
- [x] **NEUTRALITY TIER** — N/A: a cross-family audit and its register; no language named in engine code.

`promotion:` knowledge card `docs/knowledge/a-derived-block-publishes-the-first-reason-it-recognises-so-the-assertion-must-be-derivable-from-the-tracked-tree.md`.

#### ✅ `.3d` — leg 2's one *run by nothing* row was an accepted risk, not an invocation: the three combined-telemetry contract gates are wired as the aggregate workflow's own last steps (`done`, 2026-10-08, `PGEN-DONE-BAR-0029`, its end-to-end leg measured and recorded by `PGEN-DONE-BAR-0030`; OPS / build-flow tier — `.github/workflows/sota-exit-gate.yml`, `rust/scripts/ci_workflow_local_gate.sh`, the reachability register; ZERO Rust / grammar / generated bytes)

- **The ruling.** `GATE-REACHABILITY`'s `accepted-operator-invoked` is, in the register's own words, *"a real proof lane that no aggregate, workflow or hook reaches"* — an ACCEPTED RISK (`CI-PARITY-GATE-ROT.6`: *"not a clean bill of health … shrinking the 28 by wiring lanes into aggregates as their cost allows is real remaining work"*). The done-bar audit's leg 2 asks whether a covering gate is *invoked by something that RUNS*; a disposition is a decision about a gap, not a run. So the audit was right to count the row, and the remedy is the wiring, never a reading of the register that would make the count green by definition.
- **Why these three cost seconds, not hours.** Each `<family>_combined_telemetry_contract_gate` asserts that the SOTA aggregate's OWN state agrees with its family contract — the proof-surface paths its summary.json records, its counts, its status — and re-runs the whole aggregate (hours) unless `PGEN_<FAMILY>_COMBINED_TELEMETRY_EXISTING_SOTA_EXIT_STATE_DIR` names a state it may read. Nothing could invoke them per commit at the hours price, so nothing did; after the aggregate's own run the state exists and the price is `jq`. Measured before the wiring on the only state this host held — the 2026-09-30 push-lane run, `status: failed_required_checks` (6 required checks: `embedding_api_gate`, `sv_parser_aggregate_contract_gate`, `sv_failure_context_contract_gate`, `sv_roundtrip_contract_gate`, `sv_parser_family_status_gate`, `regex_parser_family_status_gate` — the run `CI-PARITY-GATE-ROT.67`/`.68` and `ENGINE-UNIVERSAL-SERVICES.112`/`.117` then repaired) — the SV gate refuses in 1 s: `error: SOTA exit status mismatch (expected 'passed', observed 'failed_required_checks')`, which is the assertion working. A status-patched COPY of that state refuses on the next assertion (`SOTA exit summary txt path from JSON mismatch`): the gate pins its state to the paths the aggregate recorded, so a moved copy is not that state — the remaining assertions could only be measured on a FRESH run.
- **What landed.** `sota-exit-gate.yml`: three steps after `Run SOTA exit aggregate gate`, each `make -C rust SHELL=/bin/bash <family>_combined_telemetry_contract_gate` with the existing-state variable pointing at `${{ github.workspace }}/rust/target/sota_exit_gate`; the mirror's `run_workflow "sota-exit-gate"` command replays the same three after its aggregate (`$EXPORT_DIR/rust/target/sota_exit_gate`), the marker command unchanged so `assert_workflow_command` still finds it; the register's three `accepted-operator-invoked` entries removed (the check refuses an entry naming a target that is no longer orphaned). `bash -n` clean.
- **Measured after, structurally.** `bash scripts/check_gate_reachability.sh` → `gate-reachability: OK (129 targets; 99 reachable, 29 orphan + 1 policy-only, all dispositioned; 14 ground-truth controls reproduced)` (was 96 / 32); `bash scripts/audit_done_bar.sh` rc 0, 24 controls: SystemVerilog `17 covering gate targets; 17 run, 0 run by nothing` (was 16 / 1), VHDL `9 run, 0 run by nothing` (was 8 / 1), regex `8 run, 6 run by nothing` (was 7 / 7); the published blocks re-rendered — SV leg 2 `⛔ UNMET` → `⚠️ UNPROVEN | 17 covering gate targets, 17 invoked, 0 invoked by nothing; rests on a gate artifact …`, four pages moved (SV, VHDL, regex, the cross-family view); `check_family_status.sh` OK.
- **Measured after, end to end — the aggregate re-run on this tree, MEASURED (`PGEN-DONE-BAR-0030`).** `make -C rust SHELL=/bin/bash sota_exit_gate` under the guard with the workflow's own policy environment, 06:17 → 11:41 CEST (19 458 s; peak tree RSS 10 662 MB under the 16 384 MB budget): `status: passed`, 34 of 34 checks `pass` (28 required + 6 informational), `required_failures: 0`, `informational_failures: 0`, `✅ SOTA exit aggregate gate passed` — the first green run of the flagship since the 2026-09-30 push-lane run failed six required checks. Its SV family-status stage reads `systemverilog_status: Provisional (corpus pending)` aligned (`systemverilog_tracker_alignment_ok: true`, `closure_criteria_satisfied_count: 9` of 10, the tenth `external_corpus_conformance_pass=false (leg3_surface=sv_external_corpus_conformance_gate)`), the preprocessor, VHDL and regex rows aligned. The three telemetry gates over that fresh state, the way the workflow and the mirror now run them (`PGEN_<FAM>_COMBINED_TELEMETRY_EXISTING_SOTA_EXIT_STATE_DIR=$PWD/rust/target/sota_exit_gate`): `✅ SystemVerilog combined telemetry contract gate passed`, `✅ Regex …`, `✅ VHDL …`, 5 s each, every summary recording `sota_exit_status: passed` and `sota_exit_all_failures: 0` — the assertions a status-patched COPY could not reach (the recorded-path pins) hold on the real state. The audit over those artifacts (`bash scripts/audit_done_bar.sh`, rc 0, 24 controls): SystemVerilog leg 2 `MET` — `17 covering gate targets; 17 run, 0 run by nothing`, the status gate computing the tracker's own value — and VHDL leg 2 `MET` (`9 run, 0 run by nothing`), the first artifact-backed reading with either leg 2 met; legs 1 and 3 UNMET by the surfaces' own numbers (leg 1's one unmet criterion IS leg 3; leg 3 `pass_query .full_pass == true is FALSE over the artifact`). The published blocks are derived tracked-only and do not move (`check_family_status.sh` OK over all eleven). Riding, named: `stimuli/sv/characterization/store_gate_cache.tsv` re-keyed by the aggregate's adjudication stage to the `.6h` release probe on disk — 54 rows, the `binary_sha256` column only, `662be8fb…` → `270e50f5…`.
- ⛔→✅ **`.3e` — OPENED here, CLOSED by `PGEN-DONE-BAR-0031` (the section below).** As opened: the SystemVerilog PREPROCESSOR family read `9 covering gate targets; 7 run, 2 run by nothing` — `sv_preprocessor_curated_differential_gate` and `sv_preprocessor_template_differential_gate`, both `accepted-operator-invoked` — and this bullet said they were *differential gates against the reference tools' own expansions (`verilator -E`, `iverilog -E`), present on this host and absent on a hosted runner, which is why they are campaign instruments*. ⛔ **THAT PREMISE WAS WRONG** — written from the gates' NAMES, corrected by reading their scripts (`.3e` below): the curated gate compares the stage's output with CHECKED-IN expected artifacts (`rust/test_data/grammar_quality/systemverilog_preprocessor_curated_differential_corpus.json`, 9 cases) and the template gate with a deterministic template predictor of its own (32 generated cases); each requires `jq` and the debug `ast_pipeline` and nothing else, and each runs in seconds. The regex family's six (`regex_ast_shape_contract_gate` + five hardening / PCRE2-oracle lanes) are the regex lane's, outside the SV lock.

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — `bash scripts/audit_done_bar.sh` on `ce18d6d79`: SystemVerilog `17 covering gate targets; 16 run, 1 run by nothing` / `⛔ invoked by nothing: sv_combined_telemetry_contract_gate`; `bash scripts/check_gate_reachability.sh` → `96 reachable, 32 orphan + 1 policy-only`, the three telemetry gates among the orphans with `accepted-operator-invoked`; `PGEN_SV_COMBINED_TELEMETRY_EXISTING_SOTA_EXIT_STATE_DIR=rust/target/sota_exit_gate bash rust/scripts/sv_combined_telemetry_contract_gate.sh` on the 2026-09-30 state → `error: SOTA exit status mismatch (expected 'passed', observed 'failed_required_checks')`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `rust/scripts/{sv,regex,vhdl}_combined_telemetry_contract_gate.sh` re-run `sota_exit_gate.sh` unless an existing state dir is named (`EXISTING_SOTA_EXIT_STATE_DIR`, lines 15-16 / 118-126 of the SV script); no workflow, aggregate or hook named one, so the only invocation was an operator's. WHY: the per-commit price was the whole aggregate, so the gates were dispositioned instead of wired, and the done-bar audit counts a dispositioned orphan as *run by nothing* by design. Signature (ops / build-flow family): `bash -n` on the mirror and `git ls-files .github/workflows/sota-exit-gate.yml rust/scripts/ci_workflow_local_gate.sh` (both tracked; the mirror's `assert_workflow_command` reads the yml's marker); the reachability check's own `129 targets; 99 reachable, 29 orphan` line against the earlier `96 / 32`.
- [x] **FIX** — ops / build-flow tier: three workflow steps, one mirror command, three register entries removed; no gate script changed, no Rust, no grammar.
- [x] **ADDRESSED (verified)** — `17 run, 0 run by nothing` for SystemVerilog and `9 / 0` for VHDL in the audit; `99 reachable, 29 orphan + 1 policy-only, all dispositioned` in the reachability check; the SV block's leg 2 `UNMET → UNPROVEN`; end to end on the fresh aggregate state (`PGEN-DONE-BAR-0030`): the aggregate `status: passed` (34 of 34 checks, 0 failures, the first green flagship run since 2026-09-30), the three telemetry gates over it `passed` in 5 s each, the audit over its artifacts reads SystemVerilog leg 2 `MET` (`17 run, 0 run by nothing`) and VHDL leg 2 `MET`.
- [x] **NO REGRESSION** — the aggregate itself untouched (the marker command and its policy environment unchanged in both the yml and the mirror); `check_family_status.sh` OK over all eleven blocks; `audit_done_bar.sh` 24 controls reproduced; `GATE-REACHABILITY` and `FLOW-INTEGRITY` green in `bash scripts/check_doctrines.sh` on the staged set (its last line recorded in the commit message); ZERO Rust / grammar / generated bytes.
- [x] **LOCKSTEP** — this leaf (+ `.3e` opened), the Verification Log and Commit Log, the four re-rendered status blocks + the SV book's tracked HTML, the platform book's gate-flow page (the orphan count sentence), `CI-PARITY-GATE-ROT.md`'s commit log (a routed row), `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`.
- [x] **NEUTRALITY TIER** — N/A: workflow and mirror wiring; no language named in engine code.

promotion: declined (the lesson — a dispositioned orphan is an accepted risk, and the wiring is the remedy — is `GATE-REACHABILITY`'s founding record and `CI-PARITY-GATE-ROT.6`'s own sentence; this slice applies it to three gates at the price that makes it free).

#### ✅ `.3e` — the SV preprocessor's two differential gates were *run by nothing* on a premise that measured false: they need no reference tool and cost seconds, so the family's own formal umbrella runs them (`done`, 2026-10-08, `PGEN-DONE-BAR-0031`; OPS / build-flow tier — `rust/scripts/sv_preprocessor_formal_exhaustive_closure_gate.sh`, the two differential gates' `cargo build` lines (the Makefile's feature set), the reachability register; ZERO Rust / grammar / generated bytes)

- **The premise, measured (TOOLBOX-FIRST: the scripts, not their names).** `.3d` opened this leaf saying the two gates were differential against `verilator -E` / `iverilog -E`. `rust/scripts/sv_preprocessor_curated_differential_gate.sh`: `require_tool jq`, `cargo build --features generated_parsers --bin ast_pipeline`, then each case of the checked-in corpus (9 cases) is preprocessed by `ast_pipeline --preprocess systemverilog` and compared with the case's checked-in `expected_output` / `expected_diagnostics` (`diff_mode auto` ⇒ *"curated differential classification enabled using checked-in expected artifacts"*). `rust/scripts/sv_preprocessor_template_differential_gate.sh`: the same two requirements; 32 generated cases from six templates (`define_width`, `ifdef_branch`, `token_paste`, `define_undef_ifdef`, `nested_ifdef`, `macro_function_args`) compared with *"a deterministic template predictor"*. Neither script names verilator or iverilog. Measured under the guard on this tree: curated `✅ SystemVerilog preprocessor curated differential gate passed` in 10 s (`diff_cases_checked 9`, `classification_bug_mismatch 0`; its two `rust_failed_expected_passed` rows are EXPECTED mismatches by the corpus's own `expected_categories`), template `✅ … passed` in 5 s (`cases_checked 32`, `classification_bug_mismatch 0`, `diagnostics_invariant_fail_count 0`). The `accepted-operator-invoked` reason — *"run per SV campaign rather than on every commit"* — priced a cost that does not exist.
- **What landed.** The umbrella runs both as stages after its reachability stage and before the zero-gap proof, in its existing stage pattern (a script path, `require_file`, `run_logged`, a per-stage `PGEN_SV_PREPROCESSOR_FORMAL_EXHAUSTIVE_CLOSURE_EXISTING_{CURATED,TEMPLATE}_DIFFERENTIAL_STATE_DIR` passthrough); it pins each stage's recorded `state_dir`, lifts `diff_mode_effective`, the cases checked and the bug mismatches (and the template gate's diagnostics-invariant failures) from the stage summaries through one `table_value_from_txt` helper, REFUSES a stage that evaluated nothing (`diff_mode_effective` not `enabled`, or zero cases — a disabled mode is not a covering gate's green; the `.13c` principle), and publishes `curated_differential_surface_green` / `template_differential_surface_green`, the two stages' paths under `proof_surfaces` and their counts under `metrics`. Additive keys only: the family-status gate and its contract gate read the umbrella by named keys (`svpp_expected_proof_surfaces` is a has-every-key check), so no reader pins the key set and `version` stays `1`. The closure verdict is unchanged — `systemverilog_preprocessor_formal_exhaustive_closure_surface_green` remains the zero-gap proof surface the contract names; a failing differential stage fails the umbrella through `run_logged`. The register's two entries removed (30 → 28).
- **Measured after, structurally.** `bash scripts/check_gate_reachability.sh` → `gate-reachability: OK (129 targets; 101 reachable, 27 orphan + 1 policy-only, all dispositioned; 14 ground-truth controls reproduced)` (was 99 / 29); `bash scripts/audit_done_bar.sh` rc 0, 24 controls: `systemverilog_preprocessor` `9 covering gate targets; 9 run, 0 run by nothing` (was 7 / 2) — and, read over the morning aggregate's artifacts, its legs 1 and 2 moved `UNMET → UNPROVEN` with `⚠️ STALE — older than its own inputs`, the honest reading, since the umbrella script is one of those inputs and moved after that run; `report_family_status.sh --check-all`: two blocks moved and were re-rendered — the preprocessor book's status page (leg 2 `⛔ UNMET` → `⚠️ UNPROVEN | 9 covering gate targets, 9 invoked, 0 invoked by nothing; rests on a gate artifact …`) and the platform book's cross-family view; `check_family_status.sh` OK over all eleven; `bash -n` clean.
- **Measured after, end to end.** `make -C rust SHELL=/bin/bash sv_preprocessor_formal_exhaustive_closure_gate` under the guard on this tree, 12:02 → 12:07 CEST (307 s, peak tree RSS 7 910 MB): six stages `ok` — syntax closure, aggregate contract, reachability closure, **curated differential (2 s)**, **template differential (3 s)**, the zero-gap proof — and `✅ SV preprocessor formal exhaustive closure gate passed`; the summary now carries `curated_differential_surface_green: true` (`cases_checked 9`, `bug_mismatch_count 0`), `template_differential_surface_green: true` (`cases_checked 32`, `bug_mismatch_count 0`, `diagnostics_invariant_fail_count 0`), nineteen `proof_surfaces` keys (was thirteen), and the closure verdict exactly as before — `zero_plausible_grammar_level_gap_proof_surface: true`, `systemverilog_preprocessor_formal_exhaustive_closure_surface_green: true`, `unmet_closure_criteria_count: 0`, `version: 1`. The two stages cost 5 s of a 307 s umbrella.
- ⛔ **What the wiring exposed, measured and fixed in the same slice.** The first doctrine run after the standalone measurements failed three ways — `KNOWLEDGE-MAP` (the new card; the map regenerated), `SV-RULE-FIRE-PARTITION` tier 1b (*`ast_pipeline --dump-rule-profiles` failed*) and `PIPELINE-LANE-CURRENCY` arm (2) (the pipeline-vs-raw render's `grammar raw ast` row `NOT EVALUATED (CalledProcessError)`), with `SV-CONTRACT-CURRENCY` tier A printing *could not derive the semantic digest* beside them. Run by hand (TOOLBOX-FIRST): `rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --dump-rule-profiles …` → `Error: EBNF input 'grammars/systemverilog.ebnf' requires building with --features ebnf_dual_run`; the binary's mtime, `11:56:16`, is the curated gate's own `cargo build` during the standalone measurement. WHERE: both differential gates built `--features generated_parsers --bin ast_pipeline`, while `rust/Makefile`'s `$(RUST_AST_PIPELINE)` rule builds `--features "generated_parsers ebnf_dual_run"` — the gate RELINKED the shared debug binary without the `.ebnf` frontend (4.5 s), and every reader of the binary ON DISK that does not rebuild it first — three doctrine tiers — refused, each in the honest direction (*a tier that cannot inspect its subject must say so, not pass*). Wired into the umbrella as first cut, the clobber would have run inside every family-status and aggregate run: `ENGINE-UNIVERSAL-SERVICES.95`'s ping-pong, in the breaking direction. FIX: both gates build with the Makefile's feature set (one line and a comment each — the only edit to those scripts); the binary rebuilt with that recipe (50.6 s; `--dump-rule-profiles` → 38 439 rows), after which `check_pipeline_lane_currency.sh` → `PIPELINE-LANE-CURRENCY: OK` and `check_sv_rule_fire_partition.sh` → `sv-rule-fire-partition: OK` again. ⛔ ROUTED with its census (`ROUTING-EVIDENCE` — the class reproduces OUTSIDE this family): `grep -rn -- '--bin ast_pipeline' rust/scripts scripts rust/Makefile` reads five more tracked gate scripts building the shared binary with `generated_parsers` alone (`annotation_robustness_gate.sh` ×2 via `cargo run`, `ast_dump_contract_gate.sh`, `annotation_stimuli_quality_gate.sh`, `return_annotation_exhaustiveness_gate.sh`) and three sites with `ebnf_dual_run` alone (`fixed_point_bootstrap_gate.sh`, `rust/Makefile:999-1013`), beside the twenty-odd that use the full set; and `scripts/require_ast_pipeline_features.sh` — `CI-PARITY-GATE-ROT.24`'s guard for exactly this class (*"written by THREE different recipes with three different feature sets … Nothing declares what it is SUPPOSED to be"*) — has ZERO callers. Recorded under `.24` (director-parked behind the SV lane lock; not SV-blocking now that the SV preprocessor's two sites are fixed); nothing outside the two SV-lane sites is changed here.
- **Measured again after the build-line fix.** re-run under the guard with the corrected build lines, 12:14 → 12:19 CEST (287 s, peak tree RSS 7 557 MB): six stages `ok` — the curated stage 46 s this time (its `cargo build` with the Makefile's feature set relinked the binary once), the template stage 3 s — `✅ SV preprocessor formal exhaustive closure gate passed`; `curated_differential_surface_green: true` (9 cases, 0 bug mismatches), `template_differential_surface_green: true` (32 cases, 0 bug mismatches, 0 invariant failures), the closure verdict unchanged (`systemverilog_preprocessor_formal_exhaustive_closure_surface_green: true`, `unmet_closure_criteria_count: 0`); and AFTER the run the shared debug binary still answers `ast_pipeline grammars/systemverilog.ebnf --dump-rule-profiles` (rc 0, 38 439 rows) — the clobber is gone.
- **Not done, stated.** The regex family's six orphans (`regex_ast_shape_contract_gate` + five hardening / PCRE2-oracle lanes; the audit's `14 covering gate targets; 8 run, 6 run by nothing`) are the regex lane's and stay outside the SV lock; `return_annotation`'s `7 covering gate targets; 5 run, 2 run by nothing` is that family's. No umbrella of another family was touched.

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — `bash scripts/audit_done_bar.sh` on `32e7df21d`: `systemverilog_preprocessor … 9 covering gate targets; 7 run, 2 run by nothing`, `⛔ invoked by nothing: sv_preprocessor_curated_differential_gate`, `⛔ invoked by nothing: sv_preprocessor_template_differential_gate`; `grep -n -e verilator -e iverilog -e require_tool rust/scripts/sv_preprocessor_curated_differential_gate.sh rust/scripts/sv_preprocessor_template_differential_gate.sh` → `require_tool jq` and no reference tool; both gates green in 10 s / 5 s under the guard.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `rust/test_data/grammar_quality/gate_reachability_register_v0.json`, two `accepted-operator-invoked` entries whose reason prices a per-campaign cost; `rust/scripts/sv_preprocessor_formal_exhaustive_closure_gate.sh`, which ran four of the family's six proof gates. WHY: the disposition was written when the gates were new and never re-priced, and `.3d`'s opening note repeated a dependency inferred from the gates' names. ⛔ A second WHERE, found by the first doctrine run: the two gates' `cargo build --features generated_parsers --bin ast_pipeline` against the Makefile's `"generated_parsers ebnf_dual_run"` — WHY: `CI-PARITY-GATE-ROT.24`'s finding, three recipes for one path and a guard nothing calls. Signature (ops / build-flow family): `bash -n` clean before and after; the reachability check's `99 reachable, 29 orphan` → `101 / 27`; the audit's `7 run, 2 run by nothing` → `9 / 0`; the binary's `--dump-rule-profiles` refusing, then answering 38 439 rows.
- [x] **FIX** — ops / build-flow tier: two umbrella stages with their pins and a refusal arm, two register entries removed; the two differential gates' build lines moved to the Makefile's feature set (their only edit); no Rust, no grammar, no generated byte.
- [x] **ADDRESSED (verified)** — `9 run, 0 run by nothing`; `101 reachable, 27 orphan + 1 policy-only, all dispositioned`; the umbrella `✅ passed` end to end in 307 s under the guard, six stages `ok`, the two new stages 5 s of it, the closure verdict unchanged (`systemverilog_preprocessor_formal_exhaustive_closure_surface_green: true`, `unmet_closure_criteria_count: 0`).
- [x] **NO REGRESSION** — the closure verdict's inputs unchanged (the zero-gap proof reads the same three sidecars); the umbrella's existing summary keys unchanged, additive keys only; `check_family_status.sh` OK over all eleven blocks; `audit_done_bar.sh` 24 controls reproduced; `GATE-REACHABILITY` and `FLOW-INTEGRITY` green in `bash scripts/check_doctrines.sh` on the staged set (its last line recorded in the commit message); after the umbrella's re-run the shared debug binary still answers `--dump-rule-profiles` (rc 0, 38 439 rows after the 12:19 re-run) — the clobber is gone — and `check_pipeline_lane_currency.sh` / `check_sv_rule_fire_partition.sh` read OK; ZERO Rust / grammar / generated bytes.
- [x] **LOCKSTEP** — this section + the `.3d` section's `.3e` bullet corrected in place, the Verification Log and Commit Log, the preprocessor book's status page (re-rendered block + tracked HTML), the platform book's cross-family view and gate-flow page (the orphan count sentence), `CI-PARITY-GATE-ROT.md`'s commit log (a routed row), one knowledge card + `KNOWLEDGE_MAP.md`, `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`.
- [x] **NEUTRALITY TIER** — N/A: a family's own umbrella and the reachability register; no language named in engine code.

`promotion:` knowledge card `docs/knowledge/a-gates-dependencies-are-read-from-its-script-not-from-its-name.md`.

#### ✅ `.3f` — leg 3's assertion was UNREACHABLE BY CONSTRUCTION: `full_pass` demanded zero no-verdict rows on the raw lane, and 5 649 of its 6 245 no-verdict rows were ones the project had already ruled unadjudicable (`.13f`) or deferred to the pipeline by design (`.6c.1`) — the assertion now reads each row under its DECLARED reading and bounds what it excludes (`done`, 2026-10-08, `PGEN-DONE-BAR-0032`; INSTRUMENT tier — `stimuli/sv/corpus_conformance_compare.py`, `stimuli/sv/corpus_verdict_coverage.py` (`PERMANENT_V2005`, data only), the ceilings register (a second lane), `rust/scripts/sv_external_corpus_conformance_gate.sh` (additive artifact keys), `scripts/audit_done_bar.sh` (the counts line), `scripts/report_family_status.sh` (the two leg-3 sentences), the done-bar register; ZERO Rust / grammar / generated bytes)

- **Found, 2026-10-08, by asking of the leg the distance instrument counts what work would make it true (TOOLBOX-FIRST: the comparator's own source and the coverage instrument's class map, not the sentence in the book).** `corpus_conformance_compare.py:110` read `"full_pass": (unexplained == 0 and no_verdict == 0 and n > 0)` over the RAW `sv_2017` manifest, and the register's `pass_query` (`.full_pass == true`) read that bit — through the artifact when the gate had run, through `--assert-tracked` otherwise (`.3c`). Decomposing the raw lane's `no_verdict` bucket with `corpus_verdict_coverage.CLASSES` on the tracked manifest: **6 245** no-verdict rows = **716** in the five PERMANENT classes of `SV-CORPUS-GRAD.13f` (`deferred:svpp_owned` 245, `impl_varying` 90, `verilog_ams_lane` 25, `ni_unimplemented` 6, `not_source_text` 350 — each EXACTLY at its recorded ceiling, i.e. rows the project has stated no parser, key or corpus work can ever give a verdict) + **4 933** `deferred:chained_only` (multi-file designs the raw lane defers to the preprocess→parse pipeline BY DESIGN — `SVPP-EXPANSION.6c.1` publishes their reading *beside* the raw tuple, and the raw class never moves) + **596** `deferred:no_sv_key`. ⇒ **5 649 of the 6 245 rows the bit demanded a verdict for could not be adjudicated on that lane by any work on the parser.** The `verilog_2005` lane (the same corpus's 2 606 routed rows under 1364-2005) carried **71** no-verdict rows of which **29** (`impl_varying_v2005` 27, `ni_unimplemented` 2) are permanent under the identical arguments and bounded by nothing. The register's own `declared` field had written the bit as burnable (*"268 known defects and 6 174 no-verdict rows stand between this family and Done"*); `.3c` republished its counts without asking whether the zero was reachable; and `SV-RELEASE-DISTANCE` has counted `legs_unmet=3` since 2026-09-17 against a leg with no reachable zero.
- **WHY + WHERE.** WHERE: `stimuli/sv/corpus_conformance_compare.py:110` (the bit), `:32-41` (`_bucket_of` — the raw bucket map imported from the coverage instrument, so `no_verdict` was exactly the raw lane's NO VERDICT bucket), and nothing in the comparator reading `pipeline_readjudication.tsv` or `permanent_deferral_ceilings.json`, both tracked and both older than the comparator. WHY: `.3b` wrote the assertion as *"every row adjudicated"* on 2026-09-03 — the same day `.13f` stated the permanent classes and six days before `.6c.1` published the reading under the pipeline — and no later leaf reconciled the three; the comparator's docstring even quoted the bit as *"it stays false until they are burnt down"*, a sentence true of 596 rows and false of 5 649. Signature (ops / build-flow family): `git log -S'no_verdict == 0' --oneline -- stimuli/sv/corpus_conformance_compare.py` → the one commit that wrote it (`.3b`, `PGEN-DONE-BAR-0022`) and none that read `pipeline_readjudication` since; `bash -n` on the two gate scripts clean before and after.
- **What landed — the declared reading, with one definition.** `compare()` (sv_2017 lane) reads every fresh row through `corpus_verdict_coverage.pipeline_reading` — IMPORTED, the same function the denominator doctrine's *tuple under the pipeline* comes from, never restated — overlaying the tracked re-adjudication table (`--readjudication`, default the tracked `pipeline_readjudication.tsv`, held current by `PIPELINE-LANE-CURRENCY`): a row the pipeline re-read takes its verdict there, every other row keeps its raw class. A table row whose recorded `raw_class` differs from the fresh adjudication is **stale** — counted (`readjudication_stale`), never scored, and it fails the pass. The PERMANENT classes are the coverage instrument's own `PERMANENT` (sv_2017) and a new `PERMANENT_V2005` beside it (verilog_2005: the same two arguments on the 1364-2005 keys), each held under the ceilings register (`--ceilings`; a new `ceilings_verilog_2005` section at the measured counts 27 / 2 — per lane, because `deferred:ni_unimplemented` is one class name with two populations); a class above its ceiling, a missing ceiling or a missing register **REFUSES** (exit 2), never scores. `full_pass` = raw `unexplained == 0` ∧ `declared_bar == 0` (a pipeline `refuted:parser_question` / `accepts_invalid` row counts) ∧ `burnable_no_verdict == 0` (declared no-verdict minus permanent) ∧ `readjudication_stale == 0` ∧ the verilog_2005 lane's `unexplained == 0` ∧ its `no_verdict − permanent == 0`; the retired bit survives by name as `full_pass_raw_lane`. `--assert-tracked MANIFEST --assert-tracked-v2005 MANIFEST5` prints the artifact's top-level shape (`rows` = the corpus, 16 336; the v2005 rows are its routed subset; `declared_adjudicated + permanent_no_verdict + burnable_no_verdict == rows`), and the register's `tracked_assertion_command` names it. The gate's `summary.json` / `.txt` carry `full_pass_raw_lane`, `permanent_no_verdict`, `burnable_no_verdict`, `full_pass_requires` and the sv_2017 declared counts (additive keys; `version` unchanged; the family-status gate reads `.full_pass` by name as before). The audit's tracked-derivation line prints the declared counts; `report_family_status.sh`'s two leg-3 sentences (and their self-check pins) say what the assertion now needs. ⛔ Nothing is relabelled: no published table moved (`check_sv_corpus_denominator.sh` reads the same two tuples; `coverage.md` is byte-identical), a permanent row stays NO VERDICT everywhere, and the raw tuple is still the corpus table the SV book publishes.
- **Measured after, on the tracked tree.** `python3 stimuli/sv/corpus_conformance_compare.py --self-test` → **26 arms, `self-test OK`** — 13 new, among them RED-first: a permanent row alone reads `full_pass_raw_lane=False` / `full_pass=True`; a design-suite chained row the pipeline accepts is adjudicated, the same verdict outside `DESIGN_SUITES` is burnable; a row the pipeline never re-read is burnable; a stale table row is counted and fails; a pipeline bar row fails with raw `unexplained=0`; a class over its ceiling, a missing register and a missing lane ceiling REFUSE; no table → `NOT EVALUATED`, never a pass; the verilog_2005 lane's two permanent classes pass alone and a triage row fails it; the combined shape sums permanent / burnable and takes `rows` from the corpus. `--assert-tracked` over both manifests → `rows=16336 declared_adjudicated=13794 permanent_no_verdict=500 burnable_no_verdict=2042 unexplained=0 declared_bar=0 readjudication_stale=0 full_pass=false full_pass_raw_lane=false` (sv_2017: declared `11259 / 2606 / 2471`, bar 0, permanent 471, burnable 2 000; verilog_2005: permanent 29, burnable 42) — and `13794 + 500 + 2042 = 16336`. ⭐ **Falsified against an oracle this leaf did not write**: `bash scripts/check_sv_corpus_denominator.sh` → `under the pipeline 11259/2606/2471/1295/0` — the comparator's sv_2017 declared reading reproduces it EXACTLY, as it must (one function). `bash scripts/audit_done_bar.sh` rc 0, `ground-truth controls reproduced: 24`; its tracked-only reading (the book's) now prints `⛔ pass_query … is FALSE over the TRACKED manifests (rows=16336, declared_adjudicated=13794, routed=2606, burnable_no_verdict=2042, permanent_no_verdict=500, unexplained=0, declared_bar=0, readjudication_stale=0)`; the artifact-backed reading of legs 1–2 moved `MET → UNPROVEN (STALE)` on the morning aggregate's artifacts, correctly — the register and the comparator are their inputs and moved after that run. `report_family_status.sh --check-all` → exactly one block moved (the SV page's leg-3 row), re-rendered; `check_family_status.sh` → `OK (11 published blocks …)`; `report_sv_release_distance.sh` unchanged at `items=10` (`legs_unmet=3` — the leg is still unmet, now by a reachable number).
- **What the number says now.** The SV release's leg 3 is **2 042 rows**, every one with an owner class: 596 `no_sv_key` (iverilog files no SV list keys — `SV-CORPUS-GRAD.13e.1` owes the row move; 15 of them are the honest permanent residue, the rest are named by non-SV lists), 416 `refused_context` (the parked `SVPP-EXPANSION.6d.5` per-IP defines, the 168 black-parrot rows behind BaseJump STL — whose pin black-parrot's OWN `.gitmodules` already carries, uninitialised on disk — top-specific files, build outputs, error tests), 337 `unreached_in_unit` (members behind the packages that still reject), 304 `rejects_own_file` (222 class headers whose base is declared in a package that still rejects, 39 fragments, 11 undeclared types, 25 ruled), 263 pipeline-accepted rows of non-design suites with no per-file expectation, 47 svpp-owned rows with no suite convention, the rest refusals and hollows named per class — and 42 on the verilog_2005 lane (30 `negative_stage_triage_v2005`, 8 `descriptor_conflict`, 2 `chained_only`, 2 `svpp_owned_v2005`). ⛔ `.3g` OPENED (`todo`, DONE-BAR, book tier): publish these declared-reading counts — adjudicated / permanent / burnable per lane — in the derived family-status block itself, so the director's window carries the distance leg 3 actually measures instead of pointing at a command; the field registry (`family_status_block_v0.json`) and the producer's self-check gain the rows.
- **Not done, stated.** The 500 permanent rows stay in the denominator and in every published table (the `.13f` ruling: a statement about the corpus's composition, neither testimony nor dark). No row's class moved; no ceiling was raised; the two `verilog_2005` ceilings were set AT the measured counts, as the register's `how_to_raise` demands. The distance instrument's own definition (`legs_unmet + bar_rows + open_leaves`) is unchanged — it never counted the no-verdict rows and says so.

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — on `909a4c6d6`: `python3 stimuli/sv/corpus_conformance_compare.py --assert-tracked stimuli/sv/characterization/adjudication_manifest.tsv` → `rows=16336 adjudicated=7485 no_verdict=6245 unexplained=0 full_pass=false`; decomposing `no_verdict` with the coverage instrument's own `CLASSES` / `PERMANENT` maps and the ceilings register: `PERMANENT 716 (every class at its ceiling) + deferred:chained_only 4933 + deferred:no_sv_key 596 = 6245` ⇒ 5 649 rows no parser work could adjudicate on the lane the bit read; the verilog_2005 manifest `no_verdict=71`, 29 of them permanent by the same arguments with no ceiling.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `stimuli/sv/corpus_conformance_compare.py:110` `full_pass = (unexplained == 0 and no_verdict == 0 and n > 0)` over the raw bucket map (`:32-41`), reading neither `pipeline_readjudication.tsv` nor `permanent_deferral_ceilings.json`. WHY: the assertion was written as *every row adjudicated* (`.3b`, 2026-09-03) the day `.13f` stated the permanent classes and before `.6c.1` published the reading under the pipeline, and no leaf reconciled the three — the comparator's docstring restated the bit as burnable. Signature (ops / build-flow family): `git log -S'no_verdict == 0' --oneline -- stimuli/sv/corpus_conformance_compare.py` → exactly the `.3b` commit; `bash -n rust/scripts/sv_external_corpus_conformance_gate.sh scripts/audit_done_bar.sh scripts/report_family_status.sh` clean before and after.
- [x] **FIX** — INSTRUMENT tier, one definition: the comparator reads each row through the coverage instrument's own `pipeline_reading` (imported) and bounds the permanent classes of both lanes by the `.13f` register (a second, per-lane section at the measured counts); refusals for an unbounded exclusion; the retired bit kept by name; additive artifact keys; no Rust, no grammar, no generated byte.
- [x] **ADDRESSED (verified)** — `python3 stimuli/sv/corpus_conformance_compare.py --self-test` → `self-test OK` (26 arms; the 13 `3f` arms RED-first as listed above); `--assert-tracked … --assert-tracked-v2005 …` → `full_pass=false full_pass_raw_lane=false declared_adjudicated=13794 permanent_no_verdict=500 burnable_no_verdict=2042 unexplained=0 declared_bar=0 readjudication_stale=0` with `13794 + 500 + 2042 = 16336 = rows` — the assertion is reachable: 2 042 burnable rows, each in a named class with an owning leaf; the sv_2017 declared reading equals `check_sv_corpus_denominator.sh`'s `under the pipeline 11259/2606/2471/…/0`; the audit's tracked-derivation line prints those counts; END TO END: `make -C rust SHELL=/bin/bash sv_external_corpus_conformance_gate` under the guard (131 s, peak 4 088 MB) → `✅ … no regression against the recorded adjudication`, the fresh manifest byte-identical to the tracked one, and its `summary.txt` carrying `full_pass: false`, `full_pass_raw_lane: false`, `permanent_no_verdict: 500`, `burnable_no_verdict: 2042`, `sv_2017_declared_adjudicated: 11259`, `sv_2017_declared_bar: 0`, `sv_2017_readjudication_stale: 0` — the artifact's reading equals the tracked derivation.
- [x] **NO REGRESSION** — `bash scripts/check_sv_corpus_denominator.sh` → `OK (tuple 7485/2606/6245/3864/0 …; under the pipeline 11259/2606/2471/1295/0 …)` unchanged and `coverage.md` byte-identical (no row's class moved, no ceiling raised); `bash scripts/audit_done_bar.sh` rc 0, `ground-truth controls reproduced: 24` (C8's stub still reads False); `bash scripts/check_family_status.sh` → `OK (11 published blocks …)` with exactly one row moved; `report_sv_release_distance.sh --check` unchanged at `items=10`; the family-status gate reads `.full_pass` by the same name (false today, as before); `bash scripts/check_doctrines.sh` on the staged set (its last line recorded in the commit message); ZERO Rust / grammar / generated bytes.
- [x] **LOCKSTEP** — this leaf (+ `.3g` opened; the `.3` heading), the Verification Log and Commit Log, the SV book's status page (the re-rendered block + a *What leg 3 actually demands* section + tracked HTML), the platform book's closure-model page (the leg-3 definition + a `.3f` bullet), the done-bar register (`tracked_assertion_command` over both manifests; `declared`; the policy sentence), the ceilings register, one knowledge card + `KNOWLEDGE_MAP.md`, `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`.
- [x] **NEUTRALITY TIER** — N/A: a family's corpus comparator and the cross-family audit; no language named in engine code.

`promotion:` knowledge card `docs/knowledge/an-assertion-whose-zero-no-work-can-reach-is-not-a-bar-it-is-a-label.md`.

#### ✅ `.3g` — the derived family-status block carries the counts under the reading leg 3 asserts — adjudicated + permanently unadjudicable + **still awaiting a verdict** = the denominator, per lane — so the director's window shows the distance leg 3 measures instead of pointing at a command (`done`, 2026-10-08, `PGEN-DONE-BAR-0033`; book / INSTRUMENT tier — `scripts/report_family_status.sh`, `rust/test_data/grammar_quality/family_status_block_v0.json`, the ten family pages + their tracked HTML; ZERO Rust / grammar / generated bytes)

- **Why.** `.3f` made leg 3's assertion reachable and left the book saying *"`corpus_conformance_compare.py --assert-tracked` prints the count"*. The director reads the book, not a command (`docs/decisions/feedback_book_is_the_users_only_window_keep_lockstep` — *"my only window into the project"*), and `DONE-BAR-VISIBILITY`'s founding remark was exactly *"no clue about the amount of test corpus that are passing … what's left"*: the raw corpus table answers the first; the burnable count under the declared reading is the second, and it was nowhere on the page.
- **What landed — one field, one producer, two refusals.** The schema declares `leg3_declared_reading` (surfaces `chat` + `book`; the cross-family view deliberately not — its distance table is per-leg and this is one leg's interior) with its question and producer: the register's `leg3_surface.tracked_assertion_command`, the SAME command the done-bar audit evaluates `pass_query` over, so the book and the audit read one derivation. `derive()` runs it, refuses on no JSON / a `refused` / a missing field / `rows ≠ adjudicated + permanent + burnable`, and CROSS-CHECKS the sv_2017 lane's declared `adjudicated/routed/no-verdict/bar` against the tuple *under the pipeline* the family's census gate prints (the schema's new `corpus_census.systemverilog.pipeline_tuple_marker`; a missing or unparsable tuple refuses) — two instruments, one reading, equal or refuse, the `.3b`/`.3c` shape one row down. A family whose surface declares no tracked assertion renders `⛔ NOT MEASURED … owed by DONE-BAR.3` (the schema's `owed_by_when_absent`), never a blank. The book form is the table (per lane + both lanes, `full_pass` per row, the stale count, the retired raw-lane bit by name); the chat form is four lines.
- **Measured.** `report_family_status.sh systemverilog --markdown`: `sv_2017` 16 336 = 11 259 + 471 + **2 000**, `verilog_2005` 2 606 = 2 535 + 29 + **42**, both lanes 16 336 = 13 794 + 500 + **2 042**, unexplained 0, bar 0, stale 0, `full_pass` false; `vhdl --markdown` → `⛔ NOT MEASURED … owed by DONE-BAR.3`. RED, through the schema seam (`PGEN_FAMILY_STATUS_SCHEMA`, a copy whose `freshness_gate` is a stub printing the real gate's line edited; no tracked file mutated): a pipeline tuple off by one row → `REFUSED (2) - the tracked leg-3 assertion reads the sv_2017 lane under the pipeline as 11259/2606/2471/0 … while … derives 11258/2606/2472/0`; an unparsable tuple → `REFUSED (2) - … printed a tuple under the pipeline this reader cannot parse: 'eleven/x'`; no tuple → `REFUSED (2) - … printed no `under the pipeline ` tuple …`; the GREEN control through the same seam renders the table (rc 0). ⛔ The first render refused on the real gate's own line — the tuple is followed by `;` and the tokenizer read `0;` — caught by running it, fixed with a trim and a parse refusal. All ten family pages moved (nine gain the NOT MEASURED line, SV the table) and were republished; `report_family_status.sh --check-all` → `OK (11 published blocks …)`; `check_family_status.sh` 6.19 s before → 5.70 s after on this host (within noise; the tracked assertion alone runs in 0.11 s); `audit_done_bar.sh` 24 controls; `report_sv_release_distance.sh --check` OK at `items=10`; the ten books' tracked HTML rebuilt.
- **Not done, stated.** The cross-family view does not carry the field (declared `chat` + `book` only); a roster-level "rows awaiting a verdict" column is a `DONE-BAR-VISIBILITY` question for the day a second family declares a tracked leg-3 assertion. No family other than SystemVerilog has one (`vhdl`, `regex`, the preprocessor: `leg3_surface` null — `DONE-BAR.3` owes them).

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — on `fe14f1ae5`: `bash scripts/report_family_status.sh systemverilog --markdown | grep -c 'awaiting a verdict'` → `0`; the leg-3 row's sentence ends *"(`corpus_conformance_compare.py --assert-tracked` prints the count)"* — the distance leg 3 measures was a pointer, not a number, on the director's window.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `scripts/report_family_status.sh` `derive()` (no reader of the register's `tracked_assertion_command`; the corpus section read the raw census only) and `family_status_block_v0.json` (no field for the declared reading). WHY: `.3f` changed what leg 3 asserts after the block's field set was fixed on 2026-08-30, and the sentence it added pointed at the producer instead of rendering it. Signature (ops / build-flow family): `bash -n scripts/report_family_status.sh` clean before and after; `git log -S'tracked_assertion_command' --oneline -- scripts/report_family_status.sh` → no commit before this one; the three RED seam arms above (`REFUSED (2)` each) and the green control (rc 0).
- [x] **FIX** — book / INSTRUMENT tier: one declared field with its producer, one derivation reading the register's own command, two refusals (the partition identity; the cross-check against the census gate's pipeline tuple), two renderings; no Rust, no grammar, no generated byte.
- [x] **ADDRESSED (verified)** — `bash scripts/report_family_status.sh systemverilog --markdown` renders the table (`16 336 = 13 794 + 500 + 2 042`, `full_pass` `false`), `vhdl --markdown` renders `NOT MEASURED … owed by DONE-BAR.3`; `bash scripts/report_family_status.sh --check-all` → `OK (11 published blocks …)` after the ten pages were republished.
- [x] **NO REGRESSION** — `bash scripts/check_family_status.sh` → `family-status: OK` (5.70 s; 6.19 s before on this host); `bash scripts/audit_done_bar.sh` rc 0, `ground-truth controls reproduced: 24`; `bash scripts/report_sv_release_distance.sh --check …` → `OK (items=10 …)`; the raw corpus table and every leg sentence byte-identical across all eleven blocks (only the new paragraph differs); `bash scripts/check_doctrines.sh` on the staged set (its last line recorded in the commit message); ZERO Rust / grammar / generated bytes.
- [x] **LOCKSTEP** — this leaf, the `.3` heading, the Verification Log and Commit Log, the ten family pages (blocks republished + tracked HTML rebuilt), the SV page's *What leg 3 actually demands* paragraph (now pointing at the block), `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`.
- [x] **NEUTRALITY TIER** — N/A: a documentation producer and its schema; no language named in engine code.

`promotion: declined (the lesson — a derived block must carry the number the leg measures, not a pointer to the command that prints it — is the last bullet of .3f's card and DONE-BAR-VISIBILITY's founding record; this slice applies it)`.

#### `.3a` — wire ANVIL as the independent generator for `rtl_frontend` / `rtl_const_expr` (`in progress`)

- **Director instruction (2026-07-29):** *"we can use ANVIL"* + *"you will need to create a git
  submodule for it. Here is the github link https://github.com/rdje/anvil"*.
- **Why it qualifies** (full assessment: [[feedback_no_corpus_means_raise_coverage]]): ANVIL is a
  random by-construction generator of **synthesizable** SystemVerilog whose validity model is
  **architecturally independent of any grammar** — its book chapter *"Why Not a Grammar?"* records
  that an annotated-EBNF walk was considered and **rejected** for circuit-cone recursion ⇒ it cannot
  inherit `grammars/rtl_frontend.ebnf`'s blind spots. It is anchored to Yosys/Verilator/Icarus/slang,
  ships **expected-facts answer-key manifests**, and is **byte-reproducible per `(seed, knobs)`** so a
  vendored snapshot is re-derivable rather than an opaque blob. Its own `CODEBASE_ANALYSIS.md:243`
  states Phases 7-9 were delivered for *"the user's `rtl_const_expr` / `rtl_frontend` style request"*
  (`anvil --artifact <dut|microdesign|frontend>`).
- **Placement decision:** `stimuli/generators/anvil`. ⛔ **NOT** `stimuli/sv/subs/` — all 23 existing
  submodules there are **vendored corpora**, and ANVIL is a **generator**. Filing a generator among
  the corpora would invite exactly the category error this tree keeps finding (a triage sample read as
  a corpus proof). A separate `generators/` bucket makes the distinction self-documenting, and it is
  language-agnostic because ANVIL's lanes serve two PGEN families.
- ⛔ **SEQUENCED BEHIND A CALIBRATION CONTROL, NOT AHEAD OF IT.** Before ANVIL backs any leg-3 claim
  it must **reproduce the `**` gap already measured** (0 occurrences in the grammar;
  `logic [7:0] ram [2**8-1:0];` rejected here, accepted by the full-LRM parser). *A corpus that cannot
  find a bug we know is there cannot certify the absence of bugs* —
  [[feedback_instrument_needs_ground_truth]] applied to a corpus instead of an instrument.
- ⛔ **AND IT DOES NOT SATISFY LEG 3 AS THE BAR IS WORDED** (*"officially-recognized third-party
  corpus"*): ANVIL is not third-party. Either the bar is amended deliberately by the director, or what
  ANVIL closes is named as something else. **It must not be quietly reinterpreted** — silent
  relabelling is the failure this tree exists to stop.
#### `.3a` FIRST-CONTACT RESULTS (2026-07-29, `PGEN-DONE-BAR-0008`)

Submodule added at **`stimuli/generators/anvil`**, pinned **`ecda0e78`**. ⛔ **Placed in a new
`generators/` bucket, NOT `stimuli/*/subs/`** — all 23 existing submodules there are *vendored
corpora*; ANVIL is a *generator*, and filing it among the corpora would invite the exact category
error this tree keeps finding (a triage sample read as a corpus proof).

| lane | rtl_frontend result | structural diversity |
|---|---|---|
| `--artifact frontend` (built FOR this) | **10 / 10 parse** | **10 distinct shapes / 10 seeds** |
| `--artifact dut` (the rich lane), default knobs | **0 / 5** | 5 / 5 |
| `--artifact dut`, case-family knobs at 0 | **2 / 5** | — |

⭐⭐ **ANVIL FOUND A REAL GAP ON FIRST CONTACT — and it is the second confirmed `rtl_frontend` gap.**
`case`/`endcase` have **0 occurrences** in `grammars/rtl_frontend.ebnf`; a `case` inside
`always_comb` is REJECTED by `rtl_frontend` and **ACCEPTED by the full-LRM `systemverilog` parser`**
⇒ valid, unambiguously synthesizable SV the parser cannot read. One DUT artifact uses `case` **25
times**. ⭐ This is **stronger than the calibration control demanded**: the bar was *"reproduce the
known `**` gap"*, and ANVIL instead surfaced one that was **not already known**. A corpus that only
reproduces known bugs adds nothing.

⛔⛔ **AND THE FIRST KNOB TURN IS THE CIRCULARITY TRAP, LIVE.** Zeroing `case_mux_prob` /
`casez_mux_prob` / `priority_encoder_prob` moves the DUT lane 0/5 → 2/5. **That must NOT be how the
corpus is configured.** `case` is core synthesizable RTL; silencing the generator to raise the pass
rate would hide a real gap behind a green number. ⇒ **the rule for knob selection: a knob may be
zeroed only where the construct is outside `rtl_frontend`'s DECLARED subset — never because zeroing
it makes the parser pass.** That distinction is the whole of ANVIL's value and it needs a mechanical
guard, not a promise.

#### ⛔ CORRECTION (2026-07-29, `PGEN-DONE-BAR-0009`) — ANVIL DID NOT MISBEHAVE; I DISCARDED ITS DIAGNOSTIC

The note below says a partial `--config` made ANVIL emit **0 bytes**. That is true and **materially
incomplete**, and as written it could be read as an ANVIL defect. **Re-measured with stderr kept:**

```
$ anvil --artifact dut --seed 0 --config partial.json
exit=1
Error: missing field `seed` at line 1 column 42
```

⇒ **ANVIL exited 1 and named the exact problem, at the exact column.** My invocation used
`2>/dev/null` and never checked the exit code, so I threw the diagnostic away and then scored the
empty output. ⭐ **The fault was 100% mine, and the tool's error handling was exemplary.** The
documented contract is unambiguous too (`knobs.md` "Knob serialization": `--dump-config > knobs.json`
then `--config knobs.json`) — a full config, not a partial one.

⭐ **THE REAL LESSON IS ONE LEVEL UP FROM "READ THE DOCS": I SUPPRESSED THE CHANNEL THE ANSWER CAME
ON.** A probe that redirects stderr to `/dev/null` and ignores `$?` has blinded itself to every
diagnostic the tool offers, and will then attribute its own mistake to the tool. ⇒ **a probe must
capture stderr and check the exit code before scoring anything** — and it must never report a defect
against another project without re-running with diagnostics kept.

✅ **VERIFIED POSITIVE, so the record is even-handed:** ANVIL's non-negotiable reproducibility
guarantee holds — byte-identical output for the same `(seed, knobs)` across **all three lanes**
(`dut` 108,771 B, `frontend` 1,148 B, `microdesign` 682 B), with a control confirming different seeds
genuinely differ. **No ANVIL defect was found in this slice.**

⚠️⚠️ **THREE PROCESS FAILURES IN THIS SLICE, RECORDED BECAUSE THEY ARE THE LESSON.** (1) I ran ANVIL
with default knobs and drew a conclusion about the DUT lane **before reading its documentation** —
the director had to say so twice. (2) I hand-wrote a partial `--config` JSON instead of the
documented *dump → edit → replay* flow; ANVIL emitted **0 bytes**, and my checker scored **five empty
files as PASS**. ⭐ **A vacuous green, in my own probe, in the very session whose subject is vacuous
greens** — caught only because the loop printed byte counts. The probe now refuses to score a file
under 100 bytes. (3) I suspected the frontend lane was one template with randomised constants; the
digit-stripped shape hash **refuted** it (10/10 distinct). ⇒ **read the tool's docs before measuring
it, and never let a checker score an artifact it has not confirmed is non-empty.**

⭐ **WHAT READING THE DOCS CHANGED.** ANVIL exposes **91 knobs**, and its capability gating is
rules-first by architecture: `--sv-version <2012|2017|2023>` is a *valid-by-construction capability
gate* that **down-gates** (targeting a lower standard, the emitter never emits a newer construct),
and every block knob is gated at construction time rather than generate-then-filter. ⇒ **scoping
ANVIL's output to a declared subset is a first-class supported operation, not a hack** — which is
what makes the case-(b) "partition" idea unnecessary here: ANVIL can be *told* to stay in the subset
at generation time. The book also ships a recipe for exactly this use — *"I want to test my parser
only, not synthesis"* (crank structural diversity: `--max-depth 8 --max-width 64 --count 1000`).

- **Steps:** (1) add the submodule ← *this slice*; (2) run the calibration control; (3) measure which
  `rtl_frontend` constructs ANVIL actually emits (currently **unmeasured**); (4) build the guarded
  consumption lane — with circularity as a **mechanically guarded** non-goal, since tuning ANVIL to
  emit only what PGEN accepts would destroy the independence silently.

#### ⭐⭐⭐ `rtl_frontend` MEASURED AGAINST REAL RTL FOR THE FIRST TIME (2026-07-29, director question, `PGEN-DONE-BAR-0006`)

The director asked the right question, and it is not the one this leaf was framed around:
*"is `rtl_frontend` sufficiently tested? Is it ok to release it as is?"* — **not** which
`Provisional` qualifier the taxonomy assigns. Measured
(`docs/tasks/artifacts/done_bar/run_rtl_frontend_real_world_probe.sh`):

| what | measured |
|---|---|
| the proof surface `Done` currently rests on | **130 curated samples, 35,123 bytes total**, mean **270 B**, largest **687 B** — 98 accepts / 32 rejects, **every one authored by this project** |
| real vendored design files parsed | **2 of 20** (`dmi_mux.v`, `dmi_wrapper.v` — the two smallest, simplest muxes in VeeR-EL2) |
| a genuine subset gap, with a cross-parser control | **`**` (power operator) has 0 occurrences in `grammars/rtl_frontend.ebnf`**; `logic [7:0] ram [2**8-1:0];` is REJECTED by `rtl_frontend` and **ACCEPTED by the full-LRM `systemverilog` parser** ⇒ valid SV, not invalid input |
| a CORRECT rejection, not a gap | **`initial` has 0 occurrences** — deliberately out of a *synthesizable* subset ⇒ part of the 18 rejections is legitimate |

⭐⭐ **THE ANSWER TO THE DIRECTOR'S QUESTION: not "it is bad" — "the question had never been asked."**
No gate points `rtl_frontend` at real RTL; this probe is the first time it met a design file. It
holds `Done` on 35 KB of examples this project wrote itself, and on first contact with real
hardware source it parsed the 2 simplest files of 20. ⛔ **Recommendation: it is NOT `Done`, and it
should NOT be released as `Done`.** It is usable — `Provisional` — provided the published boundary
says what is actually proven: *validated against 130 curated samples totalling 35 KB; never
validated against any third-party RTL.*

⭐ **AND THIS SETTLES THE QUALIFIER BY MEASUREMENT, NOT TAXONOMY: `(corpus pending)`, never
`(ceiling)`.** `ceiling` requires that no corpus exist. **16,388 real SV/V files are already
vendored in this repository** under `stimuli/sv/subs/` — the corpus was never absent, it was never
pointed at this parser. *"We could not find a corpus"* was never true here.

⛔⛔ **WHAT IS NOT ESTABLISHED, STATED SO IT IS NOT INFERRED:** the **split** between deliberate
subset boundaries (`initial`, testbench constructs) and genuine gaps (`**`). A rejection rate cannot
be read as a defect count. Attributing per-file causes is `.3`'s work and cannot be guessed.

⚠️ **THREE FALSE FINDINGS WERE PRODUCED AND WITHDRAWN WHILE MEASURING THIS — recorded because the
withdrawals are the method working.** (1) *"0 of 20 parse"* — an unsorted `find` sampled a different
file set; sorted, it is **2 of 20**. (2) *"a module with no port list is rejected"* — the input
`module top` + `endmodule` is **invalid SV** (no semicolon); the parser was right. (3) *"unpacked
memory arrays are rejected"* — `logic [7:0] ram [255:0];` **parses**; the rejection was the `**`
inside the bound. ⭐ Each was killed by a **cross-parser control** — *does the full-LRM parser accept
this same input?* — which is now built into the probe. **Without that control a rejection cannot be
told apart from invalid input**, and all three would have shipped as defects.


- **Status: `todo`** — blocked on `.1`'s per-family leg-3 result.
- Likely the largest body of work in this tree: acquiring/vendoring an officially-recognized corpus
  for families that have none, and promoting `triage`/`characterization` surfaces into asserted
  conformance where the parser can actually meet them.
- ⚠️ Where a family genuinely cannot have an external corpus, that needs a **recorded,
  director-visible justification** — absence is an unmet leg, not an inapplicable one.

### `.4` — THE GUARANTEE: the flow enforces the bar, so a false `Done` cannot be held (`todo`)

- **Status: `todo`** — the tree's **highest-value leaf** per the director's *"the flow shall guarantee
  this 100%"*; sequenced after `.1`/`.2` only because enforcement needs the audit's shape first.
- **Requirement:** a `Done` row that does not meet all three legs makes a gate FAIL. Not a report, not
  a warning — the `GATE-REACHABILITY` / `FLOW-INTEGRITY` ratchet shape, which this repo has now
  shipped twice and which is the worked template.
- ⛔ **Prerequisites, measured and named above, not discovered later:** `CI-PARITY-GATE-ROT.7` (the
  aggregate must be able to go green) and the escalated hosted-auto-trigger call (`.6`) — without an
  automatic lane, the enforcement is itself in the OPERATOR tier, which is the exact rot `.8` was
  opened to end (*the flow had been fixed with checks that could themselves rot*).
- ⚠️ State the residual honestly: hook-bypassable + machine-local unless a CI lane re-proves it.
  ⛔ Price before mechanizing (`GENERATED-LINT-CORRECTNESS.4`'s rule).

#### ✅ `.4a` — BOTH PREREQUISITES ARE NOW DISCHARGED (`done`, 2026-07-30 session #227, `PGEN-DONE-BAR-0025`)

`.4` named two prerequisites and both are closed, so the leaf is unblocked for the first time:

1. ✅ **`CI-PARITY-GATE-ROT.7`** — the aggregate went green end-to-end (`PGEN-CI-PARITY-GATE-ROT-0024`).
2. ✅ **the escalated hosted-auto-trigger call** — **the director ruled on 2026-07-30: enable the three
   regeneration-free gates.** Executed here.

##### ⛔⛔ TWO OF MY OWN NUMBERS WERE WRONG AND WERE CORRECTED *BEFORE* SPENDING THE DIRECTOR'S MONEY

- **"the automatic tier is ZERO"** — imprecise as stated. `memory-architecture-gate.yml` already runs on
  `push`/`pull_request` **and** invokes the doctrine driver since `CI-PARITY-GATE-ROT.15`, so **all 14
  doctrines already had an automatic lane** (measured: driver runs in **2 s**, no cargo/build/network).
  What was at zero is the automatic lane over the **123 `make` gate targets** — a narrower and truer
  claim than the one the tree carried.
- **"cost is seconds of Actions per push"** — ⛔ **WRONG, and caught before enabling.** That was a LOCAL
  measurement with a warm cargo cache and `mdbook` already installed. On a bare hosted runner
  `mdbook-docs-gate` runs `cargo install mdbook --version 0.5.2 --locked` (a compile) and
  `fixed-point-gate` builds Rust. The repo's own budgets say so: **10 / 30 / 15** `timeout-minutes`.
  ⇒ the honest per-run cost is **minutes, not seconds**.
- ⭐ **What makes it cheap anyway is FREQUENCY, not per-run cost, and that had to be measured too:**
  this repository has **0 merge commits** in its entire history and **7** pushes total, against a
  director push cadence of **300 commits**. ⇒ the lane fires a handful of times a year, so worst-case
  ~55 Actions-minutes per push event. *The right denominator was the push rate, not the commit rate.*

##### WHAT SHIPPED

`push:` added to `branch-protection-contract-gate.yml`, `fixed-point-gate.yml`, `mdbook-docs-gate.yml`
— the three documented as needing **no** `generated/` regeneration, so they run on a bare checkout.
⛔ **`pull_request:` deliberately OMITTED**: 0 merge commits ever ⇒ it would fire never, and wiring that
makes nothing run is precisely the theatre `.6` rejected. The reason is written at each site so a future
session adds it deliberately rather than wondering.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — derived census over `.github/workflows/*.yml` (`awk` on each `on:` block):
      **1 of 15** workflows auto-ran, and `.6` measured the AUTOMATIC tier over the 123 `make` gate
      targets at **ZERO** ⇒ every proof lane ran only when a human asked.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: `grep`/`awk` over the 15 tracked
      `.github/workflows/*.yml` `on:` blocks shows `workflow_dispatch:`-only on 14 of them, the hosted
      pause recorded in `README.md`. The blocker was never technical — it was a **billed-action decision
      reserved to the director** (`.6` escalated it; `MEMORY.md` records *"real-world side effects
      (push/external/billed) stay director-owned"*).
- [x] **FIX** — declarative tier: one `push:` trigger on each of the 3 regeneration-free workflows. No
      script, no Makefile, no new mechanism.
- [x] **ADDRESSED (verified)** — before→after on the derived census: auto-running workflows
      **1 → 4** (`memory-architecture-gate` + the 3). ⭐ **Viability checked BEFORE enabling, because a
      RED automatic lane is worse than none**: all three carry `gh api=0 secrets=0 curl/wget=0` and
      `branch_protection_contract_gate.sh` reaches no network, so they work on a bare runner; and both
      locally-runnable ones **PASS right now** (`make -C rust branch_protection_contract_gate` → PASS,
      `make -C rust fixed_point_gate` → PASS; `mdbook_docs_gate` ran GREEN earlier this session).
- [x] **NO REGRESSION** — `bash scripts/check_flow_integrity.sh --report` → `flow-integrity: OK (11
      workflow(s) regenerate, 3 measured-exempt, recipe has one home, PREPARE on, 0 standalone-default
      hand-offs, 0 requires-a-defect assertions, provenance ratchet 1/23, all 14 doctrines on the
      automatic lane via the driver, 0 guards testing an artifact they do not read)` — ⭐ invariant **(8)**
      still passes with **4** auto-triggered workflows instead of 1, and CTRL-3 of its own probe set
      (*a `workflow_dispatch`-only workflow naming an enforcer must still PASS*) is unaffected.
      `GATE-REACHABILITY` PASS. No `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` ⇒ all 11
      generated parsers byte-identical BY CONSTRUCTION.
- [x] **LOCKSTEP** — `README.md` (the hosted-pause paragraph), this tree, `CHANGES.md`,
      `DEVELOPMENT_NOTES.md`, `MEMORY.md`. No release / schema / ledger / contract movement.

##### ⚠️ THE HONEST BOUND ON THE GUARANTEE, SHARPENED RATHER THAN CLAIMED AWAY

`.4`'s standard is *"enforced at every commit AND re-proved by an automatic lane no contributor
controls."* What now holds: the doctrines are re-proved server-side **on every push** (2 s), and three
gate targets join them. ⛔ What still does not: **a push happens roughly every 300 commits here**, so
the automatic re-proof is *per push*, not *per commit* — and the other **120** gate targets, including
the 4 h 39 m aggregate, remain operator-invoked. ⇒ the defensible claim is **"enforced at every commit
by the hook, and re-proved server-side at every push over the doctrines + 3 cheap gate targets"** — not
*"the flow guarantees the bar 100%"*. Closing that gap means pricing a periodic (e.g. `schedule:`) lane
for the heavy aggregate, which is a fresh billed-action decision and stays the director's.

### `.5` — the missing CONSUMER-FACING gates: disclosure integrity (`todo`) ⭐ PREREQUISITE FOR SHIPPING `Provisional`

- **Status: `todo`** — ⛔ **PROMOTED 2026-07-29.** It was recorded as *"safely deferred, not on the
  critical path"* because no family reached it. **That reasoning does not survive the `Provisional`-ships
  directive**: if customers decide from published state, the published state must be true, and it is
  measurably not (guide `1.1.29`/`1.1.31` vs contract `1.1.104`/`1.1.106`, no gate reading either).
  *A disclosure nobody checks is a claim, not a disclosure.*
- **Four gates that did not exist** (measured: no gate referenced the ledger or the user guide),
  now SPLIT into sub-leaves:
  1. `.5c` — **no reachable silent-success path** for the family — ✅ **DONE** (see below).
     ⛔ **The inventory recorded here was wrong in TWO ways and the leaf corrects both**: it is
     **5** codegen sites, not 6; and those three literals
     (`<property_access>`/`<array_access>`/`<last_extraction>`) occur **0 times in every shipped
     artifact**, so a gate built to this bullet would have been **VACUOUSLY GREEN**. The shipped
     surface is the RUNTIME half — **3,702 arms in 10 of 11 artifacts**, with a ledgered
     consumer-visible corruption history;
  2. `.5a` — **published version currency** — ✅ **DONE** (see below);
  3. `.5b` — **zero open ledger entries** naming the family — ✅ **DONE** (see below);
  4. `.5d` — **documented acceptance boundary** where a consumer looks (✅ **DONE** 2026-12-17, see below; ⭐ the
     `.5d`-vs-`.6` overlap is **ADJUDICATED — the split STANDS**: `.5d` is *"what will it parse and
     where does it get that wrong?"* (a leg-2 gate criterion, moves with the GRAMMAR) while `.6` is
     *"how well is that proven?"* (a disclosure task, moves with the EVIDENCE), and they are
     empirically independent — the census finds the boundary documented by **1 of 9** contracts and
     that one documents no bar state. MEASURED: 8 of 9 carry `## Scope / Non-Goals`, **1 of 9**
     documents an acceptance boundary, **0 of 9** have it read by any gate. ⛔ `regex` — the most
     mature family — is the ONE with no scope section at all. The gate is deliberately deferred
     behind the in-flight `sota_exit_gate` run — see below).
  6. `.5f` — **158 GB of unread backtrack-trace logs, plus a 1.4 MB evidence-custody gap**: the
     aggregate's scratch tree is 198 GB, ~158 GB of it trace logs nothing reads, written because a
     promotion gate leaves tracing ON by default (`in-progress`; scope items 1+2 ✅ **DONE** —
     the default is now `none` and the cost is MEASURED at **84–86% of the stage's wall time**, so
     this turned out to be a SPEED finding and not only a hygiene one; item 3, the custody fallback,
     stays open — see below).
  7. `.5g` — **a bounded always-on liveness signal for long gate stages** (`todo`; split out of `.5f`
     because it is a new mechanism, not a re-pricing). Today the only liveness channel a long stage
     has is the trace level itself, and prior art was measured ABSENT — no progress flag, no
     `PGEN_*PROGRESS*` env var, no periodic generator trace line.
  5. `.5e` — **`.5c`'s BINDING half**: the sentinel gate must bind a family's TIER, not merely exist
     — ✅ **DONE** (see below). A gate whose verdict enters no status computation is a gate that can
     go red while every tracker row stays green.
- ⭐ Once these exist they are ordinary leg-2 gates. That is the point: **the bar stays three legs and
  stays fully mechanizable**, which is what *"the flow shall guarantee this 100%"* demands.

#### `.5e` — the sentinel gate BINDS a tier (`done`, 2026-07-30 session #226, `PGEN-DONE-BAR-0016`)

- **Charter (written by `.5c`'s own frontier note):** *"wire a `no_reachable_silent_success` criterion
  into the four family-status computations (the `.5b` shape), so the gate does not merely exist but
  BINDS a family's tier."*
- ⛔⛔ **THE MEASURED GAP — `.5c` SHIPPED AN INSTRUMENT NOTHING CONSULTS WHEN DECIDING A TIER.** The
  gate is green, reachable, and wired as a `sota_exit_gate` prerequisite, yet **all four family
  computations carry 0 references to it** (`rust/scripts/{regex,sv,vhdl}_parser_family_status_gate.sh`
  and `rust/scripts/lib/parser_family_status_bar.sh` → `grep -c silent_success` = **0/0/0/0**), and its
  only consumers repo-wide are **a `make` target and one aggregate prerequisite edge**
  (`rust/Makefile:1042,1043,1045,1055`). ⇒ if a sentinel became reachable in `vhdl` tomorrow, the
  aggregate would fail — and the `vhdl` row would still read `Provisional (corpus pending)` with
  **every one of its 12 criteria green**, because none of them can see a placeholder inside a
  successful parse. **This is exactly `.5b`'s shape**: *the fact is true and unguarded at the tier
  level.*
- **DESIGN — four decisions, each one recorded because the obvious alternative has already failed
  here:**
  1. ⭐ **PRODUCE the evidence, never consume an ambient artifact.** `CI-PARITY-GATE-ROT.7` measured
     the alternative end to end: a consumer was pointed at a sub-gate's STANDALONE default state dir
     and a **three-day-old** `summary.txt` was consumed as CURRENT proof by a "fresh" run. So the
     helper RUNS `silent_success_sentinel_gate.sh` into `STATE_DIR/silent_success_sentinel_gate` —
     the identical shape `family_done_bar_leg3` already uses for `check_gate_reachability.sh`. ⛔ **No
     `EXISTING_*_STATE_DIR` seam is added and the aggregate is deliberately NOT rewired**: an unused
     hand-off seam is an invitation to the `FLOW-INTEGRITY` (5) violation.
  2. ⭐ **Cache PER PROCESS, never per directory.** The sv gate computes TWO families, so the sweep
     must not run twice — but a cache keyed on *"the file is already there"* is precisely how stale
     evidence gets reused. The cache is a shell global, so it cannot outlive the run that produced it.
  3. ⭐ **The gate's exit 1 is a VERDICT, not a refusal.** Exit 1 means a sentinel was reached
     *somewhere*; the artifact is valid and its per-family rows are exactly what this criterion needs
     (so a defect in `regex` must not make `vhdl` unjudgeable). Only exit 2 — REFUSE / MISCALIBRATED —
     is unjudgeable, and then the status gate REFUSES too.
  4. ⭐ **Attribute the STATIC arm per family, not repo-wide.** A codegen placeholder is reported as
     `{literal: {artifact: count}}`, so the criterion reads `generated/<family>_parser.rs` by **exact
     filename** — `systemverilog` must not inherit `systemverilog_preprocessor`'s violations, which a
     substring match would hand it.
- ⛔ **REFUSAL POLARITY (exit 2), and the arm that matters:** a family **absent from the swept
  roster** REFUSES. Removing `vhdl` from the sentinel contract must never make its criterion read
  *"0 sentinels reached"* — that is the vacuity trap this very instrument was built to escape, one
  level up.
- **SCOPE NOTE (deliberate, recorded):** the gates' prose `DONE_RULE` strings are **not** extended to
  narrate this criterion or `.5b`'s. Per-family prose disclosure is `.6`'s work; the machine-readable
  `criteria` map plus the `unmet_closure_criteria_details[]` entry are this leaf's disclosure surface.

##### MEASURED RESULT

- **All four families bind clean and NO tracker row moved**, which is the expected outcome and was
  stated as a prediction before it was run: each status gate produced its own sweep — **9 families,
  225 samples, calibration 3/3, 0 sentinels reached** — and the criterion reads `true` for regex, sv,
  svpp and vhdl. Criteria totals moved **regex 10→11, sv 9→10, svpp 14→15, vhdl 12→13**; all three
  replays stay **green and tracker-aligned** (`regex` `In Progress`, `vhdl` + `svpp`
  `Provisional (corpus pending)`, `systemverilog` `Mostly Done`).
- **COST, MEASURED — and it CORRECTS `.5c`'s published figure**: one full sweep is **26.0 s**
  (`time bash rust/scripts/silent_success_sentinel_gate.sh`), not the *"~40 s"* `.5c` recorded ⇒ the
  delta is **+26 s per status gate, ≈ +78 s across the three**, against a ~5 h aggregate. ⭐ **The
  number was cross-checked rather than taken on trust**: the probe driver's total wall clock was
  **1 m 20.9 s** while three 40 s sweeps alone would have been ~120 s — a discrepancy worth stopping
  on. It reconciles exactly: the three sweep dirs were created **27 s and 26 s apart**, 3 × 26 = 78 s,
  and the 32 helper arms are milliseconds. Nothing was skipped (each artifact independently reports
  its own 9 families / 225 samples / 3-of-3 calibration).
- ⚠️ **MY OWN PREDICTED ARM COUNT WAS WRONG AND IS CORRECTED FORWARD, NOT BACK-DATED**: this leaf's
  first draft said *"+13 arms … expect 29 + 13 = 42"*. The real total is **52** — the new arms are
  **23** (15 helper + 8 replay), not 13; I under-counted my own additions. 6th instance in this tree's
  history of a plausible figure surviving until someone re-ran it, this time my own.

##### ⛔ A DEFECT FOUND BY THIS LEAF'S OWN RED ARM, ROUTED NOT FIXED — `CI-PARITY-GATE-ROT.17`

Proving the new pin is load-bearing meant making a contract gate's schema assertion FAIL — which
nobody had ever done. It fails with **`exit=1` and a `0`-byte log**: `…:184`/`:191`/`:239` end a
~60-line monolithic `jq -e '<conjunction>' … >/dev/null` under `set -euo pipefail` with no `||` guard
and no message, so the gate reports *that* the schema is wrong and never *which* of ~20 conjuncts.
⭐ Same family as `.14` (a consumer burying the real cause) and `.2a` (emit the summary BEFORE
exiting), one layer further in: **a check that fails must say what failed.** Class priced at **4
sites** (`regex_broader_corpus_proof_gate.sh` is the fourth — the first count of 3 was the gates in
hand, before the sweep was run). ⛔ Deliberately NOT fixed here: the honest fix is a decomposition in
one shared helper across 4 sites, and this leaf's scope was one criterion.

##### ROUTING EVIDENCE (for the `CI-PARITY-GATE-ROT.17` routing above)

1. **Does the finding reproduce OUTSIDE the family it is being routed to?** ⭐ **YES — and that is the
   whole basis of the routing.** The silent-assertion shape was found in the **vhdl** contract gate, so
   the tempting (and wrong) reading is *"a vhdl-family defect"*. Swept:
   `grep -rlE "^\s+' \".*\" >/dev/null\s*$" rust/scripts/*.sh` → **4 files across three families plus a
   non-family gate** — `vhdl_…`, `regex_…`, `sv_parser_family_status_contract_gate.sh` **and
   `regex_broader_corpus_proof_gate.sh`**. A defect present in every family's gate is nobody's family
   defect; it is a shared shell idiom on the PROOF SURFACE, which is precisely what
   `CI-PARITY-GATE-ROT` owns.
2. **What was MEASURED to place it there, not what makes it plausible?** The reproduction, not the
   reading: a green artifact with ONE pinned criterion deleted (and both count fields decremented so
   every arithmetic invariant stays satisfiable) drives the gate to **`exit=1` with `wc -c` = `0`** on
   its combined stdout+stderr. The mechanism was then read at the named lines
   (`…:184`/`:191`/`:239` — `jq -e '<conjunction>' … >/dev/null` under `set -euo pipefail`, no `||`,
   no message), so the WHY and the WHERE are both from tools rather than inference.
3. **What would have to be true for the routing to be WRONG, and was it checked?** It would have to be
   **specific to one family's gate** (⇒ a family tree owns it) or **caused by this leaf's own edit**
   (⇒ mine to fix here). Both checked and both false: the class is 4 sites, and `git diff` shows this
   leaf touched only the `expected_criteria` literal in those files — the unguarded `jq -e … >/dev/null`
   line is untouched and pre-dates it. ⚠️ **Honest limit:** the sweep matched one *specific* textual
   shape (a heredoc-style assertion closing with `' "$file" >/dev/null`). A gate expressing the same
   silent-assertion idiom differently would not have been counted, so **4 is a floor, not a census** —
   `.17` should re-derive it rather than inherit the number.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — measured before any code: `grep -c silent_success` over the three
  `*_parser_family_status_gate.sh` **and** the shared helper → **0 / 0 / 0 / 0**; the sentinel gate's
  only consumers repo-wide are `rust/Makefile:1042,1043,1045` (the target) and `:1055` (the
  `sota_exit_gate` prerequisite edge). ⇒ the instrument ran and bound nothing.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family. WHY: a silent success returns `Ok` with
  zero diagnostics, so every "did it parse?" criterion in a family computation is green on it BY
  CONSTRUCTION; `.5c` built the detector but its verdict entered no tier, so a reachable sentinel
  would fail the aggregate while the family's row kept every criterion green. WHERE: the four criteria
  sets in `rust/scripts/{regex,sv,vhdl}_parser_family_status_gate.sh` and the shared home
  `rust/scripts/lib/parser_family_status_bar.sh`. Tool-backed: `bash -n ` clean on all 8 edited shell
  surfaces; `git ls-files`-derived consumer census as above; `jq` over the gate's own
  `summary.json` confirms the per-family rows the criterion reads.
- [x] **FIX** — declarative-tier: one shared-helper function + criterion wiring + summary/JSON metrics
  + three pinned contract-gate rosters. **No `grammars/*.ebnf`, no `rust/src/*`, no `generated/*`.**
- [x] **ADDRESSED (verified)** — before: no family computation could disagree with its row over a
  placeholder handed back inside a successful parse. After, by re-runnable oracle
  `bash docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh` → **52/52** (was 29/29):
  `CTRL-S1` reproduces the shipped artifact's own vhdl numbers; **`RED-S1`** proves a reached sentinel
  is counted AND named (`reached=2 sentinels=3`); **`CTRL-S2a/b`** prove exact-filename attribution
  (svpp charged 4, `systemverilog` charged 0 for the same violation — a substring match would have
  demoted both); `RED-S2`..`RED-S6` all REFUSE (absent from roster / no report / unmeasured row / zero
  samples / missing artifact); **`CTRL-S4b`** is the cache arm — a stub gate counting invocations reads
  exactly **1** across two families; `RED-S7`/`RED-S8` separate REFUSE (exit 2) from VERDICT (exit 1).
  Plus a RED arm for the pinning itself: deleting one pinned criterion with every arithmetic invariant
  kept satisfiable makes the contract gate **exit 1** — the pin binds, it is not decorative.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ **all 11
  generated parsers byte-identical BY CONSTRUCTION**; all three
  `*_parser_family_status_contract_gate` pass against the fresh artifacts (exit 0/0/0) on the extended
  roster; `bash scripts/check_gate_reachability.sh --report` → **OK (124 targets; 93 reachable,
  30 orphan + 1 policy-only, all dispositioned; 8 ground-truth controls reproduced)** — unchanged;
  `bash scripts/audit_done_bar.sh` exit 0, unchanged; `bash scripts/check_doctrines.sh` ALL 14 PASS.
  No release / schema / ledger / contract movement, and **no tracker row moved**.
- [x] **LOCKSTEP** — this tree, `docs/tasks/CI-PARITY-GATE-ROT.md` (the routed silent-assertion
  defect, new `.17`), book `quality-and-closure-model.md` (status-gate + sentinel sections),
  `README.md` standard commands, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`,
  `docs/TASK_TREE.md`.

- ✅ **THE TIER MOVED — regex `In Progress` → `Provisional (corpus pending)` (2026-09-30, `PGEN-DONE-BAR-0027`).** With the sentinel gate calibrated (`.5c` correction) and green (`ENGINE-UNIVERSAL-SERVICES.118`), `no_reachable_silent_success` holds for every family, and the regex family's computed status rose: `regex_parser_family_status_gate` read `regex_status: Provisional (corpus pending)` against the register's claim `In Progress` — `error: regex tracker alignment mismatch` (the local `sota-exit-gate` on `50a97d00c`). The gate audits and never demotes or promotes; moving the claim is this deliberate act: `rust/test_data/grammar_quality/done_bar_family_register_v0.json` `regex.claimed_status` → `Provisional (corpus pending)` (its `leg3_surface` stays `null`: the external-corpus conformance leg is unmet, which is exactly what *Provisional* means). The published family-status blocks re-derived (`scripts/report_family_status.sh … --markdown`, FAMILY-STATUS-CURRENCY). MEASURED: `make -C rust SHELL=/bin/bash regex_parser_family_status_gate` → `regex_status: Provisional (corpus pending)`, `regex_tracker_status: Provisional (corpus pending)`, `regex_tracker_alignment_ok: true`, `✅ Regex parser-family status gate passed` (24 min under the guard, the formal-exhaustive-closure stage re-run inside it). The SV family's claim (`Mostly Done`) `sv_parser_family_status_gate` (over the aggregate's retained artifacts, the aggregate gate green) refused one stage deeper, `sv_formal_exhaustive_closure_gate`: `external_corpus_backed_proof_totals_drift=count=2` — the external-corpus triage reads `parse_pass_total 10 / parse_fail_total 4` against the tracked `14 / 0`: the two UVM cases (`uvm_pkg`, `uvm_compat_pkg`, both profiles) are rejected at `package uvm_pkg;` with `furthest_position=1016474` = `const local uvm_event_pool events = new("events");` — a REAL parser regression (the pre-`.116` probe rejects the same file; a class property of a class type with a `new(…)` initializer fails on a one-line repro), opened as its own SV-lane leaf, NOT re-recorded; the SV claim (`Mostly Done`) is untouched until that leaf lands.

##### Acceptance Checklist (enforced) — `.5e` tier move (`PGEN-DONE-BAR-0027`)
- [x] **REPRODUCE / ISSUE** — `make -C rust SHELL=/bin/bash sota_exit_gate` on `50a97d00c` → `regex_parser_family_status_gate`: `regex_status: Provisional (corpus pending)`, `regex_tracker_status: In Progress`, `regex_tracker_alignment_ok: false`, `error: regex tracker alignment mismatch: computed 'Provisional (corpus pending)' but tracker says 'In Progress'`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `rust/test_data/grammar_quality/done_bar_family_register_v0.json`, `regex.claimed_status` (hand-authored, `git ls-files` → tracked since `ce1df2b00`, 2026-07-31, when the computed status was `In Progress`). WHY: the status ladder's `no_reachable_silent_success` criterion is fed by the sentinel gate, which sat `MISCALIBRATED` from 2026-09-06 (`.5c` correction) and reads green since `ENGINE-UNIVERSAL-SERVICES.118`; every other closure criterion for regex already held, so the computed status rose to the ladder's *Provisional* rung (leg 3 unmet: `leg3_surface=<none>`) and the claim stayed behind — the ops / build-flow signature is the gate's own `regex_tracker_alignment_ok: false`.
- [x] **FIX** — data tier: the claim moved to the computed status; no lower tier (the gate audits and never moves a claim; the ladder is unchanged).
- [x] **ADDRESSED (verified)** — `make -C rust SHELL=/bin/bash regex_parser_family_status_gate` → `regex_status: Provisional (corpus pending)`, `regex_tracker_status: Provisional (corpus pending)`, `regex_tracker_alignment_ok: true`, `✅ Regex parser-family status gate passed` (24 min under the guard, the formal-exhaustive-closure stage re-run inside it); `bash scripts/report_family_status.sh regex --check docs/regex_parser_book/src/status-and-distance.md` → `OK (published block equals a fresh derivation)`; `bash scripts/check_family_status.sh` → `family-status: OK (all published family status blocks equal a fresh derivation)` after the regex page and the platform book's cross-family view were republished.
- [x] **NO REGRESSION** — the other nine claims untouched and every other published block already in sync (the producer's `--check-all`); `regex_parser_book_gate` + `mdbook_docs_gate` rc 0; ZERO Rust / grammar / generated bytes in this commit (`GENERATED-REPRODUCIBILITY` tier 1 reads every artifact byte-identical); `bash scripts/check_doctrines.sh` → ALL 45 enforced doctrines PASS.
- [x] **LOCKSTEP** — this note, the register, the regex book's derived block + tracked HTML, the platform book's cross-family block, `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`; the director callout record and the shared-binary knowledge card ride this commit (docs).
- [x] **NEUTRALITY TIER** — N/A: a family's own status claim.

- ✅ **THE SYSTEMVERILOG ROW MOVED — `Mostly Done` → `Provisional (corpus pending)` (2026-10-02, `PGEN-ENGINE-UNIVERSAL-SERVICES-0196`, beside `ENGINE-UNIVERSAL-SERVICES.119`; opened 2026-10-01 by `SV-CORPUS-GRAD.37`, `PGEN-SV-CORPUS-GRAD-0423`).** Release `1.0.247`'s ceremony item 11 ran `sv_formal_exhaustive_closure_gate`, whose `sv_parser_family_status_gate` stage read `systemverilog_status: Provisional (corpus pending)` over `systemverilog_tracker_status: Mostly Done` and refused: `error: live tracker systemverilog status mismatch: tracker='Mostly Done' computed='Provisional (corpus pending)'`. Nine of the family's ten criteria hold in that run (`systemverilog_closure_criteria_satisfied_count: 9`; `systemverilog_generation_parser_rejections_total: 0`, `systemverilog_replay_shadow_parser_rejections_total: 0`, `systemverilog_focused_replay_target_count: 0`, `systemverilog_formal_exhaustive_closure_surface_green: true` with the external-corpus triage at `parse_pass_total: 14` / `parse_fail_total: 0`, `systemverilog_ledger_open_entries_zero: true`, `systemverilog_no_reachable_silent_success: true`); the unmet one is leg 3 itself (`external_corpus_conformance_pass=false (leg3_surface=sv_external_corpus_conformance_gate)`), which is what `Provisional (corpus pending)` means. The move is the regex move's twin (`-0027`) and is NOT made in the release commit: the same gate's preprocessor row is RED on `ENGINE-UNIVERSAL-SERVICES.119`, and a claim is raised on a run that ends green, not on a failing run's partial output. Done in that order: with `.119` fixed, the register's `systemverilog.claimed_status` moved to the computed value, and `make -C rust SHELL=/bin/bash sv_formal_exhaustive_closure_gate` on that tree → `✅ SV formal exhaustive closure gate passed` with `systemverilog_status: Provisional (corpus pending)`, `systemverilog_tracker_status: Provisional (corpus pending)`, `systemverilog_tracker_alignment_ok: true`, `systemverilog_closure_criteria_satisfied_count: 9` of 10, `systemverilog_primary_unmet_closure_criterion: external_corpus_conformance_pass=false (leg3_surface=sv_external_corpus_conformance_gate)`; the preprocessor row aligned in the same run. The move needed one more edit than the regex move: `scripts/audit_done_bar.sh`'s calibration control `C1 systemverilog claimed status` pinned the literal `Mostly Done` as its ground truth (the audit refused `MISCALIBRATED` the moment the register moved — the correct behaviour of a control whose ground truth moved from under it), so the control now pins `Provisional (corpus pending)`, still a not-`Done` family, which is what C1 exists to read. Published with it: the SV book's status page (derived block), the platform book's cross-family block and its published register view (`roadmap-and-live-status.md`; `check_published_version_currency.sh` OK), `report_family_status.sh --check-all` → `OK (11 published blocks … equal a fresh derivation)`, `audit_done_bar.sh` rc 0 with `ground-truth controls reproduced: 16`. ⚠️ What the label does and does not say: `Provisional` asserts the family's own closure criteria hold and leg 3 is the only unmet leg; the derived legs table on the status page still reads legs 1–2 as UNPROVEN / UNMET from the tracked tree alone (it rests on gate artifacts the repository never tracks, and one covering gate is invoked by nothing) — exactly as the regex family's page reads after its move. The distance's `legs_unmet=3` is unchanged by the move.

##### Acceptance Checklist (enforced) — `.5e` SV row (`PGEN-ENGINE-UNIVERSAL-SERVICES-0196`)
- [x] **REPRODUCE / ISSUE** — release `1.0.247`'s item 11, `make -C rust SHELL=/bin/bash sv_formal_exhaustive_closure_gate` → `error: live tracker systemverilog status mismatch: tracker='Mostly Done' computed='Provisional (corpus pending)'`, rc 2.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `rust/test_data/grammar_quality/done_bar_family_register_v0.json`, `systemverilog.claimed_status` (hand-authored, `git ls-files` → tracked), and `scripts/audit_done_bar.sh:389` (control C1 pinning the same literal). WHY: the computed status rose — `systemverilog_closure_criteria_satisfied_count: 9` of 10 with the external-corpus triage at `parse_pass_total: 14` / `parse_fail_total: 0` (release `1.0.247`) and the replay targets at 0 (`closed_loop_replay_targets_total: 0`) — and the gate audits the claim against the computation and never moves it (`*_tracker_alignment_ok`); the signature is the gate's own `error:` line above and `audit-done-bar: MISCALIBRATED` on the moved register before C1 moved.
- [x] **FIX** — data tier: the claim moved to the computed status; the audit's ground-truth control moved with it (an ops edit of one literal plus its comment); no lower tier (the ladder and the gate are unchanged).
- [x] **ADDRESSED (verified)** — `✅ SV formal exhaustive closure gate passed`, `systemverilog_tracker_alignment_ok: true`, `systemverilog_preprocessor_tracker_alignment_ok: true`; `audit_done_bar.sh` rc 0, `ground-truth controls reproduced: 16`; `report_family_status.sh --check-all` OK; `check_published_version_currency.sh` → `published-version-currency: OK`.
- [x] **NO REGRESSION** — the other nine claims untouched; every other published block already in sync (`--check-all`); ZERO grammar / generated bytes (`GENERATED-REPRODUCIBILITY` reads every artifact byte-identical after `.119`'s rebaseline); the control still fails on a wrong claim reader by construction (it pins a literal the reader must reproduce); `bash scripts/check_doctrines.sh` → `doctrines: ALL 45 enforced doctrines PASS.`.
- [x] **LOCKSTEP** — this note, the register, `scripts/audit_done_bar.sh`, the SV book's `status-and-distance.md` + tracked HTML, `docs/book/src/roadmap-and-live-status.md` (cross-family block + published register view), `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`.
- [x] **NEUTRALITY TIER** — N/A: a family's own status claim.

#### `.5f` — the probe driver's replay arms are anchored to a 198 GB untracked scratch dir (`in-progress`)

- **Status: `in-progress`** — opened 2026-07-30 session #226 while pre-flighting
  `CI-PARITY-GATE-ROT.7`'s acceptance run, and recorded rather than mentioned in passing.
  **Scope items 1 and 2 are DISCHARGED (2026-07-30 session #227, `PGEN-DONE-BAR-0020`)**; item 3
  (the 1.4 MB custody fallback for the `.5e` replay driver) remains open, and the bounded
  always-on liveness signal is split out as **`.5g`**.
- **MEASURED:** `du -sh rust/target/sota_exit_gate/work` → **198 G**, holding **40** `summary.*` pairs
  (91 files, **1.4 M** of actual evidence). The tracked driver
  `docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh` reads **14** of those sub-dirs by
  literal path for its replay arms.
- ⛔⛔ **ROOT-CAUSED 2026-07-30 ON THE DIRECTOR'S QUESTION (*"Why so big?"* / *"what's in those log
  files?"*) — AND IT CORRECTS THIS LEAF'S OWN FIRST FRAMING.** The size is **not** evidence. It is
  **8 trace logs of ~20 G each ≈ 158 G** (`du` per sub-dir: `sv_parse_full_ratio_promotion_gate`
  **154 G**, `sv_stimuli_quality_gate` **35 G**, `sv_declared_shadow_promotion_gate` **8.9 G**; every
  other sub-dir ≤ 494 M), named
  `work/trial_{0..3}/logs/profile_{2017,2023}_closed_loop_replay_parseability_shadow.log`.
- **WHAT IS IN THEM — one line shape, ~50 million times per log** (20 G ÷ 398 B/line; a
  prefix-normalised census over the first 200 M shows **577,974 of 582,168 lines** are this shape):
  ```
  [PGEN][LOW] 🧭 [/Volumes/SSD/…/trial_0/work/systemverilog_parser.rs:7] [<pgen::ast_pipeline::VerbosityLogger as pgen::ast_pipeline::Logger>::log_error]   📍 /Volumes/SSD/…/trial_0/work/systemverilog_parser.rs:7
  ```
  i.e. **398 bytes to record "the parser backtracked at generated-parser line 7"**.
- **WHY (two compounding causes, both measured):**
  1. **Tracing is ON BY DEFAULT for a production gate stage.**
     `rust/scripts/sv_stimuli_quality_gate.sh:49` —
     `REPLAY_TRACE_VERBOSITY="${PGEN_SV_STIMULI_QUALITY_REPLAY_TRACE_VERBOSITY:-low}"`. Per
     `TOOLBOX.md` §2.1, `low` is the 🧭 **errors/backtracks** level — the highest-frequency event class
     that exists in a PEG engine. The toolbox's own warning (*"full trace on a real input is hundreds
     of MB — almost always scope it with `--trace-rules`"*) is aimed at interactive debugging; here it
     is the unscoped default of an 8-replay promotion gate.
  2. ⭐ **73% of every line is ONE repeated absolute path.** The 145-byte build path appears **twice**
     per line (290 of 398 bytes) ⇒ roughly **115 G of the 158 G is the same path string written ~400
     million times.** Note the generator's own trace line uses a RELATIVE path
     (`src/ast_pipeline/stimuli_generator.rs:5962`) while the GENERATED parser's lines carry the
     absolute one — so this also brushes the repo-root-relative-path policy, not just disk.
- ✅ **NOTHING READS THEM — verified, which is what makes the disposition safe:**
  `grep -rn 'closed_loop_replay_parseability_shadow' rust/scripts/*.sh scripts/*.sh | grep -iE '\.log|logs/'`
  → **zero hits**. The stage's CONSUMED artifact is the structured
  `--parseability-report-json` report, and `sv_stimuli_quality_gate.sh:2226` `require_nonempty_file`s
  the **JSON**, not the log. The `.5e` probe driver references `sv_parse_full_ratio_promotion_gate`
  **0** times. ⛔ Checked deliberately because `CI-PARITY-GATE-ROT.11` warns that 14 gates scrape prose
  log lines for values — this log is not one of them.
- ⛔ **THE CUSTODY PROBLEM IS REAL BUT MUCH SMALLER THAN FIRST STATED.** This leaf originally recorded
  *"198 G pinned by 1.4 M of evidence … cannot be reclaimed safely"*. **Corrected:** ~158 G is
  unread trace output and IS safely reclaimable; only the **1.4 M** of `summary.*` pairs is evidence a
  tracked oracle depends on, and only THAT carries the `OPS-MEMSAFE.3` custody lesson (*durable
  evidence does not live under `rust/target/`*) — a `cargo clean`, a sweep, or the next aggregate run
  removes it and the `.5e` replay arms then SKIP.
- **SCOPE, in the order that pays:**
  1. ✅ **DONE (`PGEN-DONE-BAR-0020`) — the replay trace now defaults to `none`, with the env override
     kept for triage.** ⛔ **The design tension was SETTLED BY EVIDENCE, not by fiat, and the evidence
     changed the shape of the fix:** the trace's purpose is recorded in
     `LIVE_ACHIEVEMENT_STATUS.md`'s own 2026-04-21 note, verbatim — *"long
     `profile_2017_closed_loop_replay` runs are now **tail-able by default** instead of leaving empty
     stage logs unless a developer remembered to opt in manually"* ⇒ the purpose is **LIVENESS**
     (*is this stage still working or is it hung?*), **not failure triage**. That reframes the call:
     switching it off wholesale would have silently dropped a real, documented, still-valid operator
     capability — the exact pattern this repo keeps punishing — so the fix keeps it as an **opt-in
     the gate itself advertises** rather than a fact buried in a 2026-04 changelog entry.
  2. ✅ **DONE — MEASURED, and the leaf's own "do not quote a number until it is measured" is honored
     by a tracked re-runnable driver** (`docs/tasks/artifacts/done_bar/run_replay_trace_cost_ab.sh`,
     capture `replay_trace_cost_ab.txt`). Per shadow replay (count=8, sv_2017, seed 700000; two runs):

     | arm | wall time | stage log bytes | log lines | backtrack-noise lines |
     |---|---|---|---|---|
     | `low` (retired default) | **31–35 s** | 1,892,694,365 (**1.76–1.89 GB**) | 9,333,543 | **9,331,148 = 99.97%** |
     | `none` (shipped default) | **5 s** | 1,082 | 6 | 0 |

     ⇒ **trace share of wall time 84–86%**, **7.0× slowdown**, **~1.75 million×** the log bytes,
     written at **~50–60 MB/s / ~270–300k lines/s**. ⭐ **The arms produce BYTE-IDENTICAL stimuli and
     an IDENTICAL parseability report** — asserted by the driver, which is what upgrades "the trace is
     expensive" to "the trace is pure overhead". ⇒ **this IS the SPEED doctrine, not only hygiene.**
     ⚠️ **HONEST BOUND, STATED NOT IMPLIED: the effect on the aggregate's ~5 h is NOT measured here.**
     What is measured is one invocation; `sv_parse_full_ratio_promotion_gate` and
     `sv_declared_shadow_promotion_gate` run the stage across trials × 2 profiles at full
     5,000-attempt scale, so the aggregate effect is plausibly large and deliberately unquoted.
     `CI-PARITY-GATE-ROT.7`'s next end-to-end run is what prices it in situ.
  3. 🔜 **STILL OPEN** — the 1.4 MB custody fallback for the `.5e` replay driver (below).
- ✅ **RECLAIM AUTHORIZED AND EXECUTED (2026-07-30) — 228 G, more than the 158 G first estimated.**
  The director's ruling was a STANDING one (*"delete reclaimable files on a regular basis"*, recorded as
  [[feedback_delete_reclaimable_artifacts_regularly]]), so the sweep is now routine rather than
  per-request. ⭐ **The census widened the class before acting**: the same log name also exists OUTSIDE
  the aggregate tree (the standalone `rust/target/sv_stimuli_quality_gate/logs/` and the
  `sv_declared_shadow_promotion_gate` trials) ⇒ **18 files, 228 G**, not the 8 files / 158 G the
  aggregate-only view showed. *The first number was scoped to where the question was asked, not to
  where the class lives.*

  | | before | after |
  |---|---|---|
  | `/Volumes/SSD` used | 383 G | **156 G** |
  | `rust/target/sota_exit_gate/work` | 198 G | **2.8 G** |
  | `summary.*` pairs / shadow JSON reports | 91 / 33 | **91 / 33** (verified intact) |

- ⛔ **DELIBERATELY NOT SWEPT, and that is the discipline the standing authorization does NOT relax:**
  ~40 G of `regen_*.log` (`generated_lint_correctness/`, `generated_logs/sentinel_probe/`) turned up in
  the same census and their readers were **never checked** ⇒ left in place. *An unverified file is not
  a reclaimable file.* Likewise `rust/target/debug/{deps,incremental}` (**64 G** measured) is
  reclaimable in the safety sense but forces a rebuild, and the debug binaries are hard preconditions
  of the toolbox and of `silent_success_sentinel_gate` — sweeping them before a 5 h acceptance run
  trades hours for disk that is no longer scarce.
- **Scope when taken up:** teach the driver a snapshot fallback (prefer the live run dir, else a
  small committed-or-cached snapshot of just the `summary.*` pairs), then the bulk becomes safely
  disposable. A 1.4 M snapshot already exists at `rust/target/done_bar_5e/run3_snapshot/` (taken this
  session as insurance before run 4 would have overwritten the originals) and is the shape to
  generalize. ⚠️ Do NOT simply commit the snapshot without pricing it — 1.4 M of gate output in git is
  a decision, not a detail.
- ⭐ **Consequence for `CI-PARITY-GATE-ROT.7`:** whoever launches acceptance run 4 should snapshot the
  summary pairs FIRST (one command, 1.4 M), because run 4 overwrites the run-3 artifacts the `.5e`
  replays depend on.

##### What shipped for items 1 + 2 (`PGEN-DONE-BAR-0020`, 2026-07-30 session #227)

- **`rust/scripts/sv_stimuli_quality_gate.sh:49`** — the default moves `low` → `none`, with the
  measured A/B and the *"do not flip this back without re-running that A/B"* prohibition written at
  the site, so the next author meets the evidence instead of the bare value.
- ⭐ **ONE HOME, and it was verified to be one:** six wrapper gates plus the aggregate invoke this
  script (`sv_parser_aggregate_contract_gate`, `sv_roundtrip_contract_gate`,
  `sv_failure_context_contract_gate`, `sv_declared_shadow_promotion_gate`,
  `sv_parse_full_ratio_promotion_gate`, `stimuli_cross_family_platform_gate`, `sota_exit_gate`), and
  **none of them sets the variable** — so a single-line default change covers the whole class rather
  than needing seven edits.
- **The opt-in is now printed where a triager looks**, not only in a code comment: a derived
  `REPLAY_TRACE_VERBOSITY_NOTE` (ONE home, consumed by both the startup banner and the final
  summary) emits `closed_loop_replay_trace_verbosity_note:` — naming the env var and its ~50–60 MB/s
  cost when quiet, and naming how to restore the default when an override is active. ⭐ This is the
  *"a check that cannot run must SAY SO"* discipline applied to a **capability**: the liveness signal
  is opt-in rather than silently dropped.
- ⚠️ **THE RISK THIS CHANGE ITSELF CREATED, CHECKED BEFORE SHIPPING — a new summary key can shadow a
  scraped one.** `sota_exit_gate.sh:792` scrapes the SV summary by key
  (`sed -nE "s/^KEY: (.*)$/\1/p" | tail -n 1`) and `regex_parser_family_contract_gate.sh:51` uses an
  **unanchored** `grep -F "KEY: "`; a key that is a prefix-extension of a scraped key would win the
  `tail -n 1`. Both real matchers are replayed against a two-line fixture in the probe driver
  (RED-1 / RED-1b) and both correctly read the value line, because `_note` precedes the colon.
  Verified separately that **no gate asserts an exact key set or line count** over that summary, and
  that the note lands only in `summary.txt` (inside the `} >"$SUMMARY_TXT"` block), never in the JSON.
- ⛔ **A BOUNDED ALWAYS-ON PROGRESS SIGNAL WAS DELIBERATELY *NOT* BUILT HERE — routed to `.5g`.** The
  obvious candidates (a background heartbeat loop in the gate; a periodic progress line from
  `ast_pipeline`) are **new mechanisms**: a stray background process inside a 5 h aggregate is an ops
  hazard this repo has already paid for, and an engine-side progress facility must pass the
  zero-cost/neutrality acceptance test. Per `DESIGN-PRIOR-ART` a search was run first and found **no
  existing bounded progress facility** (`--help` carries no `--progress`/`--interval`/heartbeat flag;
  zero `PGEN_*PROGRESS*` env vars in `rust/src/`; the stimuli generator emits **no** periodic
  `pgen_trace_*` line at any level) ⇒ the gap is real, and it deserves its own leaf with its own
  design review, not a drive-by in a hygiene slice.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — `du -sh rust/target/sota_exit_gate/work` → **198 G** with **1.4 M** of
      actual evidence; a surviving log measured at this leaf's own reduced scale
      (`rust/target/sv_failure_context_contract_gate/.../profile_2017_closed_loop_replay_parseability_shadow.log`)
      is **59,434,221 bytes / 164,942 lines, of which 163,395 (99.06%) are one repeated 🧭 backtrack
      line**, and `awk` per 20k-line block shows the noise share uniform (19,506–19,949 per 20,000)
      rather than confined to a warm-up phase.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family:
      `grep -n 'REPLAY_TRACE_VERBOSITY' rust/scripts/*.sh` names the single site
      `rust/scripts/sv_stimuli_quality_gate.sh:49` resolving
      `PGEN_SV_STIMULI_QUALITY_REPLAY_TRACE_VERBOSITY` to `low` — the 🧭 errors/backtracks level per
      `TOOLBOX.md` §2.1 — forwarded into the two `run_logged` replay stages at `:2124`/`:2207`, whose
      only consumer is `run_logged`'s `tail -n 80` on failure (`:699-711`). The same `grep` proves
      VHDL's gates carry no such default, which is why their surviving shadow logs are **1,101 B** and
      **1,129 B** against SV's 59 MB — the class is one site, measured, not assumed.
      `git log -S`-equivalent provenance is the tracked 2026-04-21 note quoted above, which states the
      liveness intent verbatim. `bash -n` clean on the edited gate.
- [x] **FIX** — declarative tier: one default value + a derived note string with ONE home; no
      `rust/src/*`, no grammar, no codegen, no new mechanism.
- [x] **ADDRESSED (verified)** — before→after **REPLAYED, not described**:
      `bash docs/tasks/artifacts/done_bar/run_replay_trace_cost_ab.sh` → `low` **35 s /
      1,892,694,365 B / 9,333,543 lines (9,331,148 noise)** vs `none` **5 s / 1,082 B / 6 lines (0
      noise)**; *trace share of wall time 85.7%*, *7.0x slowdown*, *1749255x log-byte ratio*, and
      **`✅ stimuli BYTE-IDENTICAL` + `✅ parseability report IDENTICAL`** across the arms.
      `bash docs/tasks/artifacts/done_bar/run_replay_trace_default_probes.sh` → **13/13**, including
      **BEFORE-1**, which extracts the default-resolution block out of `git show HEAD:` and confirms
      the retired form resolved to `low` with **no** discoverable note.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ **all 11
      generated parsers byte-identical BY CONSTRUCTION**; the A/B driver additionally proves the
      judged artifacts (stimuli + parseability report) are byte-identical across the two trace
      levels, so no gate's verdict can move; `bash scripts/check_doctrines.sh` → **ALL 14 enforced
      doctrines PASS**; the two summary-scraper matchers replayed against a fixture (RED-1/1b) prove
      the new key cannot shadow the scraped one; probe arm **RED-2 re-derives** that **0** consumers
      read the replay stage logs rather than trusting the earlier census.
- [x] **LOCKSTEP** — `docs/book/src/stimuli-and-quality.md` (the *Replay Progress Tracing* section
      rewritten with the measured table and the reason the default moved),
      `LIVE_ACHIEVEMENT_STATUS.md` (new 2026-07-30 note + the 2026-04-21 note marked **SUPERSEDED in
      place**, its historical text kept), this tree, `CHANGES.md`, `DEVELOPMENT_NOTES.md`,
      `MEMORY.md`. No release / schema / ledger / contract movement: no published parser identity,
      AST shape or support boundary changed.

#### `.5g` — a bounded always-on liveness signal for long gate stages (`todo`)

- **Status: `todo`** — split out of `.5f` on 2026-07-30 (`PGEN-DONE-BAR-0020`) rather than absorbed,
  because it is a **new mechanism** and `.5f` was a hygiene/re-pricing slice.
- **The need is real and documented, not hypothetical.** `LIVE_ACHIEVEMENT_STATUS.md`'s 2026-04-21
  note records the operator complaint verbatim: a long replay stage leaves an **empty stage log**, so
  nothing distinguishes a working stage from a hung one. `.5f` re-priced the answer (the trace costs
  84–86% of the stage's wall time to serve it) but did not replace it: with the default now `none`,
  first-run liveness is served only by opting back into the firehose.
- ⭐ **PRIOR ART SEARCHED AND ABSENT** (`.5f`, measured): `ast_pipeline --help` exposes no
  `--progress` / `--interval` / heartbeat flag; there are **zero** `PGEN_*PROGRESS*` env vars in
  `rust/src/`; and `rust/src/ast_pipeline/stimuli_generator.rs` emits **no** periodic `pgen_trace_*`
  line at any verbosity. So today the ONLY liveness channel any long stage has is the trace level.
- **Scope when taken up — settle the tier first, then build:**
  1. adjudicate **where** it belongs: a gate-script heartbeat (cheap, but a background process inside
     a 5 h aggregate is an ops hazard — `OPS-MEMSAFE` territory) versus an engine-side bounded
     progress line (general, reusable by every family's gates, but must pass the
     zero-cost/neutrality acceptance test: **non-users pay ZERO**);
  2. the signal must be **bounded by time, not by event count** — the defect in `low` is that it is
     event-driven in a PEG engine, where the event rate is ~270–300k/s;
  3. ⛔ do **not** re-solve it with a log cap: a `head`-style cap loses the tail where a failure lives,
     and a tail ring buffer still pays the full per-event formatting cost `.5f` measured.
- ⚠️ **Cross-family, not SV-only:** the VHDL replay gates have the same empty-log-until-done shape
  (their surviving shadow logs are ~1.1 kB), they simply never turned the firehose on to compensate.
  Whatever lands here should serve any long gate stage, not just `sv_stimuli_quality_gate`.

#### `.5d` — the documented acceptance boundary where a consumer looks (`done` 2026-12-17, `PGEN-JSON-RFC8259-0007`)

- **Outcome.** The gate is a criterion of the family's own status gate, `acceptance_boundary_held`, read by `scripts/acceptance_boundary.py`, which names no grammar. It takes this leaf's candidate (the section names the family's open ledger
  entries, and says the empty case in words) and adds what makes the section more than prose: its texts are put to the parser. Adopted by JSON: `ACCEPTANCE-BOUNDARY: OK family=json texts=40 verdicts=80 wrong=0`; the release before is convicted by 13 verdicts.
- `scripts/audit_done_bar.sh` asks it of each family that claims `Done` and fails without it. Until now the audit read the word `todo` in the heading of `.5`, printed `PROVISIONAL`, and still passed the row.
- The census `run_acceptance_boundary_census.sh` is the measurement of 2026-07-30 and stays as it was read; its claim that no script names a boundary heading ended here.

##### Acceptance Checklist (enforced) — `.5d`
- [x] **REPRODUCE / ISSUE** — nine contracts, one with a boundary section, none read by a gate (the census below); and the audit passed a `Done` row whose verdict read `PROVISIONAL`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE `scripts/audit_done_bar.sh`, the report loop: `failures` took a judged row only when one of the three legs was unmet. WHY: no family had reached the three legs, so the arm had never run. `git ls-files 'scripts/*boundary*'` was empty.
- [x] **FIX** — GATE tier: one reader, one criterion, the audit's per-family question.
- [x] **ADDRESSED (verified)** — the self-test passes 18 arms; with the criterion turned to `met=false` in the gate's summary the audit ends with 1 and names json; restored, `MEETS BAR`.
- [x] **NO REGRESSION** — no family claimed `Done` before, so no other verdict moves; every generated parser stays byte-identical, no emission source is touched.

#### `.5l` — the acceptance boundary of the other contracts (`todo`)

- Opened 2026-12-17 by `.5d`. Nine contracts have no table yet. Each family writes its own with its next release, regex first: it is the one contract without a scope section at all. The status gates of regex, SystemVerilog and VHDL then carry the criterion.

#### `.5d`, as it was opened

- Opened 2026-07-30 session #227 (`PGEN-DONE-BAR-0021`). **The
  adjudication `.5` asked for is DONE and the surface is MEASURED**; the gate itself is scoped below
  and deliberately not built in this slice (reason stated).
- **Charter, verbatim from this tree's own leg-4 resolution:** *"the family's acceptance boundary is
  documented where a consumer looks."*

##### ⭐⭐ THE `.5d` vs `.6` ADJUDICATION — they are two DIFFERENT facts that happen to live in one document

`.5` recorded the two leaves as overlapping and told whoever opened `.5d` to settle the split. They do
not overlap; they answer different consumer questions, and only one of them is a *gate*:

| | `.5d` — acceptance boundary | `.6` — bar state |
|---|---|---|
| the consumer's question | **"what will it parse, and where does it get that wrong?"** | **"how well is that proven?"** |
| the fact | the language surface: supported constructs, over-acceptance, over-rejection | the tier + which of the three legs are met + what is therefore unproven + the `Provisional` qualifier |
| changes when | the **grammar** changes | the **evidence** changes |
| kind of work | a **leg-2 GATE criterion** (mechanically checkable per family) | a **disclosure/publishing** task, gated by `.5` |

⭐ They are also **empirically independent, not two names for one thing**: the census below finds the
boundary documented by **1 of 9** contracts, and that one (`systemverilog`) documents **no** bar state
— so shipping either leaf would leave the other's fact missing. ⇒ **the split STANDS; `.5d` is not
absorbed into `.6`, and `.6` is not a superset of `.5d`.**

##### ⭐ THE MEASURED STARTING POINT (2026-07-30) — census `docs/tasks/artifacts/done_bar/run_acceptance_boundary_census.sh`

| family contract | `## Scope / Non-Goals` | boundary disclosure |
|---|---|---|
| PNR | 1 | 0 |
| **REGEX** | **0** | 0 |
| RETURN_ANNOTATION | 1 | 0 |
| RTL_CONST_EXPR | 1 | 0 |
| RTL_FRONTEND | 1 | 0 |
| SEMANTIC_ANNOTATION | 1 | 0 |
| **SYSTEMVERILOG** | 1 | **1** |
| SYSTEMVERILOG_PREPROCESSOR | 1 | 0 |
| VHDL | 1 | 0 |

- **8 of 9** carry the repo's standard `## Scope / Non-Goals` section; **1 of 9** documents an
  acceptance boundary (SV's `### Honest boundary (ledgered, each with its own fix leaf)`); **0 of 9**
  have any of it read by a gate — measured soundly as *zero scripts repo-wide name any
  boundary/scope heading*. The only contract CONTENT any gate reads is the regex Contract Identity
  pair (`PUBLISHED-VERSION-CURRENCY`) and the regex oracle-tuple anchors
  (`REGEX-ORACLE-ANCHOR-SYNC`) — neither is a boundary. ⇒ **`.5d`'s gap is real.**
- ⛔⛔ **THE FINDING THAT WAS NOT IN THE CHARTER: `regex` — the most mature family in the repo, ~100
  releases and a 2,189-case corpus — is the ONE contract with NO scope section at all.** Its headings
  are Purpose / Contract Identity / Current Trust Statement / Companion Documentation / a long
  chronology of Maintenance Updates and Release Highlights / Supporting Documents / Stable Integration
  Surface / Build requirements. ⚠️ Its `## Current Trust Statement` is the closest thing and is
  **deliberately NOT counted as a boundary**: it says the flavor is *"closure-grade and fit for
  downstream parser consumption"* and that this *"does not automatically cover every regex dialect or
  every future contract widening"* — that is a **disclaimer about extent**, not a statement of what is
  accepted or of where acceptance is wrong. ⭐ Note the direction: **the family with the most evidence
  discloses the least boundary**, which is the opposite of what a reader would assume.
- ⚠️ **AND SV's ONE DISCLOSURE IS MOSTLY HISTORY, NOT CURRENT STATE:** its `### Honest boundary` list
  is per-ledger-entry and nearly every entry reads **FIXED** (`SV-0021`..`SV-0034` …). It is an
  excellent audit trail and it is *not* a current answer to *"what does this parser get wrong today?"*.
  Its sibling `### Support boundary` is about the **bug-reporting protocol**, not acceptance.
  ⇒ whoever builds the gate must not treat "SV already has one" as a template without deciding whether
  the template should be current-state or historical.

##### ⛔⛔ THE TRAP THIS GATE MUST NOT FALL INTO — it is `.5c`'s vacuity trap, one document over

The naive gate is *"assert every family contract has a section named `Scope / Non-Goals`"*. That gate
would **pass today for 8 of 9 families** and could only ever fail on regex ⇒ it measures **heading
presence, not disclosure**. A section can exist and say nothing, exactly as `.5c`'s chartered
literals existed 0 times and would have made its gate vacuously green. ⭐ **A heading is not a
boundary**, and this census already demonstrated the failure mode twice in one sitting:

1. the first cut counted `^#+ .*(support|boundary|scope|…)` headings and reported **regex 12 /
   systemverilog 68** — almost all of them `## Release … Highlights` rows;
2. the second cut split gate references into "existence-only vs content-reading" per line and reported
   **16/32** — wrong, because `check_published_version_currency.sh` reads the contract through a
   VARIABLE on a later line, so a per-line "is there an extractor here" test is structurally blind.
   The split was **dropped, not re-baselined**, and CAL-6 replaced it with a claim that can be
   defended directly.

⇒ **both crude instruments were caught by cross-checking against a fact already known**, and the
census now pins **6 calibration facts** and REFUSES (exit 2) rather than reporting numbers if any
fails to reproduce.

##### Scope when the gate is built (NOT in this slice — reason stated, not implied)

- ⛔ **Why not now:** `sota_exit_gate` acceptance run 4 (`CI-PARITY-GATE-ROT.7`) is IN FLIGHT and reads
  `rust/scripts/*` and `rust/Makefile` continuously across its ~5 h. A new gate needs a script **and**
  Makefile wiring (`GATE-REACHABILITY` refuses an unwired target), and editing the Makefile mid-run is
  the **mixed-vintage hazard** this repo has already paid for — it makes every number the run produces
  unattributable. The measurement and adjudication are therefore landed now; the gate lands after the
  run reaches its verdict.
- The gate must assert something **substantive**, not a heading. Candidate shape, to be adjudicated:
  the boundary section must NAME the family's open ledger entries (a set the repo already derives, per
  `.5b`'s `family_open_ledger_entries`) and must not name a **closed** one as open ⇒ the disclosure is
  then joined to a machine-derived fact and cannot be satisfied by prose alone.
- ⭐ That candidate has a property worth keeping: today every family has **0 open ledger entries**
  (`.1`'s census, 168 rows), so a naive "names its open entries" assertion is **vacuously satisfiable**
  — which is precisely the trap above. The gate must therefore also make the **empty case explicit**
  (an affirmative *"no open defects known"* disclosure), so a consumer can tell *"nothing is wrong"*
  from *"nobody wrote anything down"*.
- The regex scope gap is a **content** fix owed by the regex family, and is routed as such rather than
  fixed here: adding a section to satisfy a gate that does not exist yet is backwards.

#### `.5c` — the silent-success sentinel gate (`done`, 2026-07-29 session #225, `PGEN-DONE-BAR-0014`)

- ⛔⛔ **THE CHARTER'S OWN INVENTORY WOULD HAVE SHIPPED A VACUOUSLY GREEN GATE — MEASURED FIRST,
  WHICH IS THE ONLY REASON IT WAS CAUGHT.** `.5` chartered this leaf against the CODEGEN half of the
  sentinel family (`<property_access>` / `<array_access>` / `<last_extraction>`). Those literals occur
  **0 times across all 11 shipped `generated/*.rs` artifacts** (`grep -coF`, re-measured 2026-07-29).
  ⇒ a gate asserting only their absence **passes today over an untouched tree and can never fail** —
  the exact trap `GENERATED-LINT-CORRECTNESS.3` named (*"a generated-code gate that lints nothing and
  exits 0"*). The charter's PURPOSE (*"no reachable silent-success path for the family"*) governs; its
  inventory does not.
- ⭐⭐ **THE SHIPPED SENTINEL SURFACE IS A DIFFERENT, LARGER FAMILY — the RUNTIME half:**
  **3,702 fallback arms across 10 of the 11 shipped artifacts** (`<invalid_sequence_access>` **3,016**
  in 10, `<invalid_extraction_base>` **343** in 5, `<not_quantified>` **343** in 5; only
  `scratch_parser.rs` is clean). This class is **not hypothetical**: it has a proven consumer-visible
  corruption history — 9 reachable-corrupt SV sites fixed by `SV-AST-SHAPE-FIDELITY`, ledgered
  `SV-0014`..`SV-0020`, `SVPP-0001`, `RTL-FE-0002`, `VHDL-0001`, `RTL-CE-0001`.
- ⭐ **SITE COUNT CORRECTED: 5, not 6.** `.5`'s bullet and `MEMORY.md` both said *"6 sentinel emission
  sites"*; `DOCTRINE-GAP-OWNERSHIP.3`'s table lists **5**, and re-measurement confirms 5
  (`unified_return_ast.rs:1872/1883/1903`, `return_annotation_handler.rs:370`,
  `unified_semantic_ast.rs:301`). Corrected forward, not back-dated.
- ⛔ **A NEW DEFECT FOUND WHILE READING THE SITES, ROUTED NOT FIXED** — see `DOCTRINE-GAP-OWNERSHIP.3`:
  `unified_return_ast.rs:1883` emits `ParseContent::Terminal("<array_access>"` — **an unclosed call**,
  while its two siblings at `:1872`/`:1903` are balanced. That path returns `Ok(...)` carrying
  **syntactically invalid Rust**, which is strictly worse than the silent placeholder `.3` catalogued
  (a placeholder at least compiles). ⛔ Deliberately NOT fixed here: it is a `rust/src/*` change owned
  by another tree's leaf, and the code-change doctrine requires the owning leaf first.
- **SHIPPED — `rust/scripts/silent_success_sentinel_gate.sh`** + helper
  `rust/scripts/lib/silent_success_sentinel_sweep.py` + contract
  `rust/test_data/grammar_quality/silent_success_sentinel_contract_v0.json`, **two arms**:
  - **STATIC** — the codegen placeholders must stay ABSENT from every shipped artifact (locks a
    currently-true fact so it cannot drift in);
  - **DYNAMIC** — each family's own stimuli proof surface is generated under
    `--validate-parseability`, parsed and AST-dumped; **any sentinel actually REACHED fails**, naming
    the family, the sample index and the input.
- ⭐⭐ **CALIBRATION IS PART OF THE CHECK, because a detector with no POSITIVE control cannot tell a
  clean sweep from a blind one — a zero reads as a pass either way.** Three pinned ground-truth facts
  must reproduce or the gate prints `MISCALIBRATED` and exits 2 **without offering a sweep verdict**:
  `CAL-1` the fixed `SVPP-0001` ledger repro reads **0**; ⭐ `CAL-2` **the arm that matters** — the
  `SV-AST-SHAPE-FIDELITY.2.4` LATENT site reads **1** under `--entry-rule constraint_primary_sv_2017`
  isolation; `CAL-3` that same site reads **0** from the canonical entry (pinning the LATENT
  classification itself — a nonzero there means a latent site became reachable).
- ⚠️ **HONEST BOUND, printed in the gate's own output rather than implied away:** the dynamic arm
  proves *"NOT REACHED by 25 validated samples at the pinned seed"*, which is **NOT a proof of
  unreachability**. Reachability is entry-relative — that is precisely what `CAL-2` demonstrates.
- ⚠️ **THE INSTRUMENT'S OWN FIRST CUT WAS WRONG TWICE, both caught by requiring it to reproduce known
  facts** (recorded, not hidden): (1) the artifact roster globbed `*_parser.rs` and therefore **silently
  skipped `generated/ebnf.rs`** — a shipped parser without that suffix — under-reporting
  `<invalid_sequence_access>` as **2,893 vs the ground-truth 3,016** (exactly its 123 arms); the roster
  is now DERIVED from every `generated/*.rs`. (2) A faithfulness oracle read the generator's
  `sample_successes` as a PARSE count and raised a **false** `EXTRACTOR_SUSPECT` on
  `semantic_annotation`; measurement showed that field counts **GENERATION attempts** (27/27 generated
  vs `--validate-parseability`'s *"accepted 25/25 … 2 rejected over 27 attempts"*). ⇒ generation now
  runs under `--validate-parseability`, which makes *"every emitted sample must parse here"* SOUND.
- ⚠️ **A THIRD near-miss worth recording: `rtl_const_expr` generated ZERO samples** at the default
  window on seeds 0/7/42 via BOTH the `.ebnf` and raw-AST-JSON paths. That is **not a new defect** —
  `PARSE-HARNESS.5.5` already characterised its ~16-level precedence cascade (fails ≤28, hangs ≥40)
  and recorded the tuned window **`--max-depth 32`**, which reproduces 25/25 at 95.8% rule coverage.
  The window is now contract-declared and load-bearing: without it that family **REFUSES** rather than
  reporting a green zero.
- **MEASURED RESULT TODAY:** all **9** families sweep clean — 25 samples each, all validated-accepted,
  all parsed, **0 sentinels reached**; static arm **0** codegen-placeholder violations over **11**
  artifacts. Gate ~**40 s**, peak **870 MB**.

- ⚠️ **FOLLOW-UP FIX SAME SESSION (`PGEN-DONE-BAR-0015`) — the gate had an AMBIENT-BUILD dependency
  and a regeneration exposed it.** The sweep fed `grammars/<g>.ebnf` to `ast_pipeline`, which requires
  `--features ebnf_dual_run`; the STANDARD build — including the one
  `make -C rust regenerate_generated_parsers` leaves behind — does **not** enable it, so minutes after
  the gate shipped green it began **REFUSING** for `semantic_annotation` and `systemverilog`
  (*"requires building with --features ebnf_dual_run"*). ⭐ **The gate behaved correctly** — it refused
  rather than reporting a green it could not justify, which is exactly what it was built to do — but a
  gate wired as a `sota_exit_gate` prerequisite that goes red depending on **which make target ran
  last** is not usable. ⇒ generation now reads **`generated/<g>.json`** (the raw-AST JSON), which is
  already a hard precondition of this gate and carries no feature dependency; `--grammar-profile`
  still applies (measured: sv_2017 1352 rules vs 1475 unprofiled). New **CTRL-3** fails any family
  whose generation input is not under `generated/`, so the dependency cannot come back. Probes **9/9**.
  ⭐ Worth stating plainly: **the gate's first real-world failure was caused by another gate's side
  effect on a shared binary** — the artifact hand-off hazard `CI-PARITY-GATE-ROT` catalogues, reached
  through the build tree instead of a state dir.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — measured before any code: the three charter sentinels occur **0** times
  in `generated/` (so the chartered gate is vacuous), while the runtime half ships **3,702** arms; and
  **no gate anywhere read a parse dump for a sentinel** (`grep -rln` over `rust/scripts/`, `scripts/`,
  `.github/workflows/`, both Makefiles → the sole hit is a comment in
  `sv_failure_context_contract_gate.sh:265`).
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family. WHY: a silent success returns `Ok` with
  zero diagnostics, so **every "did it parse?" gate is green by construction** and no acceptance test
  can see it; WHERE: the class is emitted at `ast_return_transform.rs:193/438` (the positional-model
  fallthrough — sentinel requires a positional `$N`, N≥2, over a too-short `Sequence`) and reaches
  consumers through `generated/*.rs`. Tool-backed: `parseability_probe --parse-dump-ast-pretty`
  reproduces the LATENT site at **1** sentinel under `--entry-rule` isolation and **0** canonically —
  the discrimination that proves the detector works. `bash -n` clean on both new shell surfaces;
  `python3 -c ast.parse` clean on the helper.
- [x] **FIX** — declarative-tier: one gate script + one Python sweep helper + one tracked contract +
  one Makefile target/edge. **No `grammars/*.ebnf`, no `rust/src/*`, no `generated/*`.**
- [x] **ADDRESSED (verified)** — before: no instrument could distinguish a clean parse from one
  handing back a placeholder. After, by re-runnable oracle
  `bash docs/tasks/artifacts/done_bar/run_silent_success_sentinel_probes.sh` → **8/8**:
  **CTRL-1** proves the positive control reads 1 (a 0 there means the detector is BLIND and every
  clean sweep is worthless); **CTRL-2** proves the artifact roster is DERIVED (11 scanned == 11 on
  disk — the arm that would have caught the `ebnf.rs` miss); **RED-1** a codegen placeholder in an
  artifact ⇒ FAIL(1); **RED-2** a REACHED sentinel ⇒ FAIL(1) naming family + sample; **RED-3**
  calibration drift ⇒ `MISCALIBRATED`(2) with no verdict; **RED-4** absent artifacts ⇒ REFUSE(2), never
  a green over an empty room; **RED-5** a family yielding no samples ⇒ REFUSE(2), never a green zero.
  ⚠️ **Two arms failed on their first run and BOTH were the PROBE's fault, not the gate's** — RED-2 left
  calibration facts in (calibration fires first, by design) and RED-4 assumed `cd` moves the gate's
  root (it derives it from `BASH_SOURCE`, correctly, per the repo-root relative-path policy); a
  `make_fake_root` helper fixes the latter properly.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ **all 11
  generated parsers byte-identical BY CONSTRUCTION**; `bash scripts/check_doctrines.sh` → **ALL 14
  PASS**; `bash scripts/check_gate_reachability.sh --report` → **OK (124 targets; 93 reachable,
  30 orphan + 1 policy-only, all dispositioned; 8 ground-truth controls reproduced)** — the new gate is
  reachable, not an orphan; `bash scripts/audit_done_bar.sh` unchanged. No release / schema / ledger /
  contract movement.
- [x] **LOCKSTEP** — this tree, `docs/tasks/DOCTRINE-GAP-OWNERSHIP.md` (the routed `<array_access>`
  defect), book `quality-and-closure-model.md`, `README.md` standard commands, `CHANGES.md`,
  `DEVELOPMENT_NOTES.md`, `MEMORY.md`, `docs/TASK_TREE.md`.

##### `.5c` correction (2026-09-30, `PGEN-DONE-BAR-0026`) — the positive control was a live defect, and the defect got fixed: the gate sat `MISCALIBRATED` for 24 days
- ⭐ **HOW IT WAS FOUND.** The push lane's CI mirror (`ci_workflow_local_gate` on `58accbc30`, run dir `run.ehxwr3`) cleared every other replay and refused at `sota-exit-gate`'s first step: `silent_success_sentinel_gate: MISCALIBRATED — CAL-2-latent-is-visible: observed 0 sentinels, expected 1 (parsed=true)`. Reproduced on the warm tree in 30 s (`make -C rust SHELL=/bin/bash silent_success_sentinel_gate`, guard exit 2). Nothing between pushes replays `sota-exit-gate`, so the first run since the site was fixed was this one.
- ⛔⛔ **WHY + WHERE.** `rust/test_data/grammar_quality/silent_success_sentinel_contract_v0.json`, fact `CAL-2-latent-is-visible`: `this.x` parsed at `--entry-rule constraint_primary_sv_2017` (profile `sv_2017`) was expected to render ONE `<invalid_sequence_access>` — the site `SV-AST-SHAPE-FIDELITY.2.4` classified LATENT. `SV-CORPUS-GRAD.3.42` (`8e8435db9`, 2026-09-06) fixed the `this .` prefix at exactly that site (`.97` pins the correct pair `[{kind: "this"}, {kind: "dot"}]` there today). Measured with the current probe AND the pre-`.116` probe (`rust/target/eus116/parseability_probe.before`): both dump the correct pair, 0 sentinels — so the engine did not move; the ground truth did. Every other LATENT candidate of the `.2.4` table (#4 `constraint_primary_sv_2023`, #10/#12 `method_call_receiver_sv_2017/_2023` on `pkg::obj`, #15 `nonrange_variable_lvalue` on `this.x` / `pkg::x`) reads 0 under isolation and 0 from the canonical entry today: the SV grammar has NO latent site left to re-point the arm to. A positive control built on a live defect vanishes when the defect is fixed — at exactly the moment the sweep matters most.
- ✅ **FIX — ENGINE (instrument) + OPS (gate) tier.** `parseability_probe --sentinel-calibration-dump <output_file> <sentinel_literal>...` writes, through the very serializer `--parse-dump-ast` uses (`serde_json::to_value` on the parse node, the canonicalizer, the size-limited writer), one ROOT node per literal whose content is the `ParseContent::Terminal(<literal>)` variant every runtime fallback arm emits — no grammar, no parse, no defect. `CAL-2-every-sentinel-renders` (`mode: sentinel_calibration_dump`, expected 10 = the roster) requires EACH literal rendered exactly once (`silent_success_sentinel_sweep.py` names any miss); `CAL-3-fixed-site-is-clean` keeps the founding site as the negative control on a real grammar, its `why` saying it is FIXED, not shadowed. MEASURED: `make -C rust SHELL=/bin/bash silent_success_sentinel_gate` on the rebuilt probe: `CAL-1-fixed-is-clean: observed 0 == expected 0 ✅`, `CAL-2-every-sentinel-renders: observed 10 == expected 10 ✅`, `CAL-3-fixed-site-is-clean: observed 0 == expected 0 ✅` — the calibration passes and the gate proceeds to its dynamic arm for the first time since 2026-09-06; the probe's dump for two literals reads `[{"content":{"Terminal":"<invalid_sequence_access>"},"rule_name":"sentinel_calibration","span":{"end":25,"start":0}}, …]` — the exact variant tag the runtime arms produce.
- ⛔ **WHAT THE MISCALIBRATION HID.** With a calibrated detector the gate's dynamic arm reports a SECOND, real finding: `semantic_annotation` reaches `<invalid_sequence_access>` 46 times in 11 of 25 samples (seed 0) — five return objects reading a `$N` beyond their body (`power_expr`, `comparison_expression`, `lambda_expression`, `function_type`, the unreachable `semantic_version`), since 2025-09-01; the same 46 with the pre-`.98` generator and the same 9 on one sample with the pre-`.116` probe. Owned and fixed as `ENGINE-UNIVERSAL-SERVICES.118` (the engine's own language). A miscalibrated gate offers no sweep verdict at all, so the reachable defect had no reader.
- **NOT changed:** the gate script (its calibration loop is generic over the report); the roster; the dynamic arm; `CAL-1`.

###### Acceptance Checklist (enforced) — `.5c` correction (`PGEN-DONE-BAR-0026`)
- [x] **REPRODUCE / ISSUE** — `make -C rust SHELL=/bin/bash silent_success_sentinel_gate` on `58accbc30` → `silent_success_sentinel_gate: MISCALIBRATED`, `CAL-2-latent-is-visible: observed 0 sentinels, expected 1 (parsed=true)`, `make: *** [silent_success_sentinel_gate] Error 2` (the mirror's `run.ehxwr3/logs/sota-exit-gate.log`, and the warm tree, guard exit 2 in 30 s).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: the contract's `CAL-2` fact (a pinned live defect). WHY: `git ls-files rust/test_data/grammar_quality/silent_success_sentinel_contract_v0.json` → tracked, last touched `3f943cc25` (2026-07-29); `git log -S'invalid_sequence_access' -- grammars/systemverilog.ebnf` → `8e8435db9` (2026-09-06, `SV-CORPUS-GRAD.3.42`) fixed the site; the probe's own dump of `this.x` at `constraint_primary_sv_2017` reads `scope: [{kind: "this"}, {kind: "dot"}]` with 0 sentinels on the current AND the pre-`.116` binary — the ops / build-flow signature `git ls-files` + the correctness signature `witnessed_target=` are not what moved: the ground truth is.
- [x] **FIX** — ENGINE (instrument) tier: the probe's calibration dump command; OPS (gate) tier: the sweep's `sentinel_calibration_dump` mode, the contract's re-founded `CAL-2` and reworded `CAL-3`; no lower tier (the gate's doctrine — no positive control, no verdict — stands; the control's SUBJECT moved from a defect to the serializer).
- [x] **ADDRESSED (verified)** — `make -C rust SHELL=/bin/bash silent_success_sentinel_gate` on the rebuilt probe: `CAL-1-fixed-is-clean: observed 0 == expected 0 ✅`, `CAL-2-every-sentinel-renders: observed 10 == expected 10 ✅`, `CAL-3-fixed-site-is-clean: observed 0 == expected 0 ✅` — the calibration passes and the gate proceeds to its dynamic arm for the first time since 2026-09-06; the probe's dump for two literals reads `[{"content":{"Terminal":"<invalid_sequence_access>"},"rule_name":"sentinel_calibration","span":{"end":25,"start":0}}, …]` — the exact variant tag the runtime arms produce.
- [x] **NO REGRESSION** — `CAL-1` and `CAL-3` read 0 as before; the dynamic arm unchanged (it reports `.118`'s reachable site until that leaf's fix lands, then reads 0 — measured on this commit's own files (the meta-grammar unchanged): `semantic_annotation: samples=25 parsed=25 reached=11 sentinels=46`, every other family `reached=0`, the gate exits 1 on the reached sentinels as designed; with `ENGINE-UNIVERSAL-SERVICES.118` applied in the next commit it reads `semantic_annotation: samples=25 parsed=25 reached=0 sentinels=0`, `families with a reached sentinel: 0`, `✅ silent_success_sentinel_gate passed — no reachable silent-success path on any family's proof surface` (rc 0) — the green exit is that leaf's to claim); `bash -n rust/scripts/silent_success_sentinel_gate.sh` clean, `python3 -m py_compile` on the sweep clean; every generated artifact byte-identical (`GENERATED-REPRODUCIBILITY` tier 1 on the staged set); clippy on the probe (`clippy_on_rust_change`) rc 0 (`✅ clippy_on_rust_change completed`); `bash scripts/check_doctrines.sh` → ALL 45 enforced doctrines PASS.
- [x] **LOCKSTEP** — this correction, `docs/TASK_TREE.md`, `MEMORY.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, the knowledge card `a-positive-control-built-on-a-live-defect-rots-when-the-defect-is-fixed` (new; the map regenerated), `docs/book/src/quality-and-closure-model.md` (the *Silent success* section's calibration paragraph rewritten around the serializer-level control, a new paragraph on the founding control that rotted, and the entry-relative paragraph re-tensed; `mdbook_docs_gate` rc 0).
- [x] **NEUTRALITY TIER** — N/A: a gate instrument; the calibration names no language.

##### `.5h` — the sentinel gate found its binaries instead of building them: red in the push mirror since the day it became `sota_exit_gate`'s prerequisite (✅ done 2026-10-19, `PGEN-SV-CORPUS-GRAD-0467`; GATE tier)

- **Found** by the push mirror's third run of 2026-10-19 (`make -C rust ci_workflow_local_gate`, `rust/target/svpp9/ci_gate3.log`):
  `error: workflow local parity failed: sota-exit-gate` — `silent_success_sentinel_gate: REFUSE`, every family
  `REFUSE_GENERATION_FAILED`, while the same gate passes in the main repo.

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — the export's `rust/target/debug/ast_pipeline`, run by hand with the sweep helper's own command
  (`--generate-stimuli-module … --validate-parseability` on `generated/json.json`): `REFUSED: … this binary was built WITHOUT
  --features generated_parsers and is not running in --bootstrap-mode`. RED control in the main repo: `cargo build --bin
  ast_pipeline` (no feature), then `make -C rust silent_success_sentinel_gate` → rc 2, the mirror's refusal verbatim
  (`rust/target/svpp9/sentinel_red.log`).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `rust/scripts/silent_success_sentinel_gate.sh` took `$RUST_DIR/target/debug/ast_pipeline`
  and `parseability_probe` as found, checking `-x` only. WHY: that path holds whatever the LAST build left, and the mirror's
  `performance-gate`, `fixed-point-gate` and `lib-unit-test-gate` build it with no feature flag right before
  `sota-exit-gate`, whose first prerequisite is this gate (`.5c`, 2026-07-29; wired as the prerequisite in its 2026-09-30
  correction — after the 2026-08-25 push, so the mirror had never run it). The helper's `detail` is the binary's own
  stderr tail, which is how the cause was readable at all.
- [x] **FIX** — the gate BUILDS both binaries with the ceremony's feature set (`generated_parsers ebnf_dual_run`) before use
  and refuses, naming the build log, if the build fails; the `-x` checks stay behind it.
- [x] **ADDRESSED (verified)** — on the RED control's feature-less binary, the fixed gate rebuilds and passes: `CAL-1 … CAL-3 ✅`,
  `✅ silent_success_sentinel_gate passed` (`rust/target/svpp9/sentinel_green.log`); the ceremony binaries restored after.
- [x] **NO REGRESSION** — a feature-built pair is what every later gate in a chain expects, so cargo rebuilds nothing there; the
  sweep, the contract and the calibration arms are untouched; the push mirror re-run on the committed branch before the push.
- **Routed**: the third push-only-gate instance of one push (`SV-CORPUS-GRAD.13c.2v.20`, `SVPP-EXPANSION.6i`, this) —
  deriving the mirror-only gate set and running it per release is `CI-PARITY-GATE-ROT.119`.

##### `.5k` — the audit's control on the SystemVerilog claim held its ground truth as a literal, so no label of that family could move without an edit of the audit (✅ done 2026-11-21, `PGEN-SV-CORPUS-GRAD-0535`; TOOLING tier)

- **How it was met.** Ledger `SV-0139` was opened (a form feed between tokens, `ENGINE-UNIVERSAL-SERVICES.129`), and the register's claim for `systemverilog` went one step down, as the bar's `.5b` computes it. Every status block of the eleven books then failed to render: `⛔ C1 systemverilog claimed status: derived 'Mostly Done', ground truth 'Provisional (corpus pending)'` (`scripts/audit_done_bar.sh`, control C1).
- **Root cause.** C1 proves that the claim reader reads the register's field, by comparing it with a value known another way. That value was the literal `Provisional (corpus pending)`, moved by hand once before (2026-10-01, `.5e`). A literal is a second place to forget, and the next forgetting would have been at the last steps of the release that closes `SV-0139`.
- **Fix.** The ground truth is read from the ledger, which the claim reader does not read: `Mostly Done` while a row of the family is open, `Provisional (corpus pending)` when none is. An open row is defined as in `family_open_ledger_entries` (`rust/scripts/lib/parser_family_status_bar.sh`): the states of the ledger's own *State Meanings*, closed at `Released` and `Rejected`, the family being the first code span of the family cell.
- **Its limit, said in the script.** Should another of the family's criteria fail, the claim reads `Mostly Done` with no row open and the control goes red: that is a moment to read it again, not a defect of the control.

###### Acceptance Checklist (enforced) — `.5k`

- [x] **REPRODUCE / ISSUE** — with `SV-0139` in the ledger and the register's claim lowered: `python3 scripts/mdbook_derived_blocks.py check --render` reads `rendered=79 not_rendered=3 failures=8`, each line `C1 systemverilog claimed status: derived 'Mostly Done', ground truth 'Provisional (corpus pending)'`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `control("C1 systemverilog claimed status", …, "Provisional (corpus pending)")` in `scripts/audit_done_bar.sh` (`git ls-files scripts/audit_done_bar.sh`; `git grep -n 'C1 systemverilog claimed status' -- scripts` names the one line). WHY: the ground truth of a control was typed where it could be read.
- [x] **ADDRESSED (verified)** — the same command reads `rendered=90 not_rendered=0 failures=0`; `check_family_status.sh` and `check_published_version_currency.sh` read OK. The new reader and the gates' own function agree on two ledgers: with the three rows of this commit `systemverilog=1 systemverilog_preprocessor=1 vhdl=1 regex=0` (ids `SV-0139`, `SVPP-0072`, `VHDL-0008`), and on the ledger of the commit before `0 0 0 0`.
- [x] **NO REGRESSION** — on the commit before (no open row) the derived ground truth is the literal it replaces, so every block renders byte-identical there; the doctrines pass at the commit.
- [x] **NEUTRALITY TIER** — N/A: the done-bar audit, tooling. No engine byte, no grammar byte.

##### `.5j` — the open-entries criterion could not see a ledger row whose family cell names a component of the family: one was open while the criterion read zero (✅ done 2026-11-13 with svpp release `1.0.19`, `PGEN-SV-CORPUS-GRAD-0512`; opened the same night by that release's chain)

- **How it was met.** The svpp `1.0.19` chain stopped at `mirror_sv_parser_family_status_gate`, 61 min into that step: `error: live tracker systemverilog_preprocessor status mismatch: tracker='Mostly Done' computed='Provisional (corpus pending)'`, with `systemverilog_preprocessor_ledger_open_entries_zero: true` and `…_open_entry_count: 0` (`rust/target/svpp_1019/step_mirror_sv_parser_family_status_gate.log`). The ledger held one open row for the family, `SVPP-0038` (`Root Caused`), opened by that release.
- **Root cause, read in the library.** `family_open_ledger_entries` (`rust/scripts/lib/parser_family_status_bar.sh`) took a row's family as the text before the first `/` of its family cell. `SVPP-0038`'s cell is `` `systemverilog_preprocessor` expansion stage (`expander=stage`) / every profile ``: a component of the family named between the name and the slash. The text before the slash is then not the family's name, and the row belonged to no family.
- **Census of the ledger** (300 rows, each read both ways): the library attributed 2 rows to no registered family, `SVPP-0026` (`Released`) and `SVPP-0038` (open), both with that cell form. Reading the family as the cell's first code span differs from the library's reading on those two rows and on no other. Per family, before → after: `systemverilog_preprocessor` 36 → 38 rows; `systemverilog` 136, `regex` 114, `vhdl` 6, three others 2 each, unchanged.
- **What it could have cost.** The criterion is leg 2's `.5b`: zero open entries. A family with an open defect on a named component computed the higher label, and the register's honest lower claim was the one the gate called wrong. Had I "aligned the tracker" to the gate, the family would have published `Provisional (corpus pending)` over an open ledger entry. The other reader of open rows, `scripts/svpp_contract_reference.py` (it reads the `SVPP-` id), counted 1 the whole time: two readers of one table, never compared.
- **Fix.** The family is the first code span of the family cell; a cell that opens with no code span keeps the old reading.
- **The probe driver had rotted, and is true again.** `docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh` is run by nothing. Its last record is 52 of 52; today, before any change, one helper arm was false (`CTRL-9`, "vhdl 2 rows": the ledger holds 6) and two replay arms pinned statuses that releases have since moved (`regex` `In Progress`, `systemverilog` `Mostly Done`). Three arms added (a qualified cell counted and named; a family whose name starts with another's keeps its own rows; the real ledger's svpp count), `CTRL-9` re-pinned, and four replay arms now hold that the computed status equals the register's claim instead of naming a status. `VERDICT: 55 arm(s) passed, 0 failed` (`rust/target/svpp_1019/status_bar_probes2.log`).
- **Not done.** Nothing runs that driver. Census: `git grep -n 'run_family_status_bar_probes' -- scripts rust/scripts rust/Makefile .github .githooks | wc -l` → 1, and that line is a comment (`rust/scripts/lib/parser_family_status_bar.sh:36`, naming the driver). It is owned as `DOCTRINE-GAP-OWNERSHIP.25`(d), added by this leaf: the helper arms wired into the status check with a floor. The library does not refuse a row that no registered family owns; with the first-code-span reading the ledger has none today.

###### Acceptance Checklist (enforced) — `.5j`

- [x] **REPRODUCE / ISSUE** — the chain's stop above; and in isolation, on a four-row fixture: `PGEN_FAMILY_STATUS_LEDGER=…/ledger_qualified.md` with the released library reads `rows=2 open=1 ids=FAKE-0001` for `fakefam`, the open `FAKE-0003` unseen; on the real ledger `systemverilog_preprocessor: rows=36 open=0 ids=-`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `row_family = cells[2].split("/")[0].strip().strip("`")` in `family_open_ledger_entries`. WHY: the cell form `` `family` <component> / <profiles> `` puts text between the name and the slash. Read by running the library through its seam on the fixture and by a census of all 300 rows under both readings.
- [x] **FIX** — the first code span of the cell is the family (`rust/scripts/lib/parser_family_status_bar.sh`, six lines).
- [x] **ADDRESSED (verified)** — before → after: the fixture `rows=2 open=1 ids=FAKE-0001` → `rows=3 open=2 ids=FAKE-0001,FAKE-0003`; the real ledger `rows=36 open=0` → `rows=38 open=1 ids=SVPP-0038`; the replayed SV status gate `systemverilog_preprocessor_status: Mostly Done`, `…_tracker_alignment_ok: true`, `…_ledger_open_entry_ids: SVPP-0038`, `✅ SV parser-family status gate passed.`; and the release chain's own step on resume (the release block of `SV-CORPUS-GRAD.13c.2v.45`).
- [x] **NO REGRESSION** — `fakefam_pre` keeps its one row (`rows=1 open=1 ids=FAKE-0004`); the other six families' row counts are unchanged; the probe driver 55 of 55; the three status gates' replays aligned.
- [x] **LOCKSTEP** — this leaf, the probe driver, `docs/TASK_TREE.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md`, the svpp book's status page (the label's section names the entry the bar now counts).
- [x] **NEUTRALITY TIER** — the done-bar library every family's status gate sources: family-neutral, one reading of one table. No engine byte, no grammar byte.

##### `.5i` — the leg-3 conformance gate found the release probe instead of proving it: red in the push mirror since the day it joined the SV family-status stage (✅ done 2026-10-19, `PGEN-SV-CORPUS-GRAD-0469`; GATE tier)

- **Found** by the push mirror's fourth run of 2026-10-19 (`rust/target/svpp9/ci_gate4.log`, run `run.AzKXa6`), the first
  run to reach the aggregate's SV stages — every job before `sota-exit-gate` green, including the three gates `.5h`,
  `SVPP-EXPANSION.6i` and `SV-CORPUS-GRAD.13c.2v.20` had just fixed. The aggregate's `summary.csv`:
  `sv_parser_family_status_gate,required,fail` and `sv_parser_family_status_contract_gate,required,fail` (the contract
  sibling only misses the `summary.json` the first never wrote); inside the first, `==> sv_external_corpus_conformance_gate`
  → `error: …/export/rust/target/release/parseability_probe is not built`.

**Acceptance checklist (`TASK-ACCEPTANCE`):**

- [x] **REPRODUCE / ISSUE** — the export (`run.AzKXa6/export/rust/target/`) holds `debug/` only: the mirror's jobs build debug
  binaries on demand, as CI's checkout would, and nothing builds a release one; `rust/scripts/sv_external_corpus_conformance_gate.sh`
  checked `-x "$PROBE"` and exited 2 with a build hint. The RED is the mirror's own stage log
  (`…/sota_exit_gate/logs/sv_parser_family_status_gate.log`, 03:30).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: the gate took `rust/target/release/parseability_probe` as found. WHY: in the main
  repo that path always holds the ceremony's probe, so the gate never met an empty one; the mirror met it on the first run
  that reached this stage — the gate joined the stage on 2026-09-03 (`.3b`, `3422a9bbb`), after the 2026-08-25 push.
  ⛔ The `.5h` lesson applies HALF here, and the half matters: this gate must NOT rebuild a present probe. The published
  release probe is the ceremony's lowmem copy (`cce7d537…`); cargo's own `deps/parseability_probe-b75de81d…` is
  `4609910a…`, a different build of the same tree (not byte-reproducible on this host — `SV-CORPUS-GRAD.53`); and cargo
  RE-UPLIFTS on every build of a unit, fresh or not (`scripts/sv_ceremony_binaries.sh` measured it on the `pipeline` role).
  An unconditional `cargo build` would have swapped the identity every tracked lane report names (`characterization*.md`
  "parse binary") — the `1.0.252` defect, re-introduced by its own fix.
- [x] **FIX** — the gate KEEPS a present probe that carries the generated SystemVerilog parser (`--parser-fingerprint`
  `.parsers.systemverilog`, the proof a feature-less build lacks) and BUILDS one otherwise, in the ceremony's lowmem release
  configuration (LTO off, 64 codegen units — the published probe's own build; ≈8 GB peak instead of 12, what a 7 GB CI
  runner and the 14 GB guard budget carry), refusing with the build log's path if the build fails or the built probe still
  lacks the parser; the `.53` comment names the rule. CI parity, same slice: `.github/workflows/sota-exit-gate.yml` checks
  out the 13 `stimuli/sv/subs/*` submodules shallow (≈460 MB) before the aggregate, because this stage re-measures them and
  `actions/checkout` checks out none — a CI red by construction the mirror cannot show (its export carries the
  submodules); `CI-PARITY-GATE-ROT.120` owns reading the first CI run.
- [x] **ADDRESSED (verified)** — the predicate on the three shapes (`bash -c` over the sourced function): the published probe →
  KEEP; `/bin/ls` (no fingerprint) → BUILD; a missing path → BUILD. The gate in the main repo under the guard
  (`rust/target/svpp9/conformance_kept.log`): `==> release probe kept: … cce7d537f2d365ca…`, rc 0, and the summary's
  `probe_sha256` is the ceremony's — ZERO re-derivation, the tree clean after. The BUILD branch is the mirror's re-run on the
  committed branch (`rust/target/svpp9/ci_gate5.log`): the export has no release probe, so the stage builds one and the SV
  family-status stage passes — the push waits on it.
- [x] **NO REGRESSION** — the KEEP branch runs the gate exactly as before on the same bytes (`summary.json` schema untouched,
  `probe_sha256` / `systemverilog_parser_fingerprint` already identify the probe used); the regex and VHDL family-status
  stages take no release binary (their scripts name none); `verilog_2005_conformance_gate` builds the release probe
  unconditionally at the published path (its own `build_release_parseability_probe` stage; the chain restores after it) and
  the aggregate does not reach it — the keep-if-verified rule is owed there, noted, not done.
- **BUILD branch measured 2026-10-19, run 7** (`rust/target/svpp9/ci_gate7.log`, `run.5tEW2W`): the export held no release
  probe → `release probe absent or feature-less … building it (lowmem release profile, --features generated_parsers)` →
  `built: …/export/rust/target/release/parseability_probe (f567afd5e4c12fe7…)` → `corpus_sv ok`, `corpus_sv2005 ok`. The
  identity built is the export's own; the main tree's `cce7d537…` was not touched (the KEEP branch, same day). The stage
  then failed in `adjudicate` on the NEXT fresh-checkout assumption — `CI-PARITY-GATE-ROT.119`(f), the seventh red.
- **BUILD branch measured END TO END 2026-10-19, run 8** (`rust/target/svpp9/ci_gate8.log`, `run.D9jLgP`): `built:
  …/export/rust/target/release/parseability_probe (a40d391af5cbddcf…)` → `corpus_sv ok`, `corpus_sv2005 ok`, `adjudicate
  ok` (the `.119`(f) fix measured by the mirror) → `corpus-conformance: OK — 0 regressions; full_pass=False` (leg 3 reads
  that bit: 1 138 rows still await a verdict under their declared reading — the tracker's `Provisional (corpus pending)`,
  aligned). The stage's one red that day was the OTHER family's proof surface — `SV-CORPUS-GRAD.13c.2v.21`.
- **Routed**: the fourth mirror-only red of one push — `CI-PARITY-GATE-ROT.119` (now four instances) and `.120` (the CI
  checkout without submodules; the CI runner's 6 h budget against the aggregate's ≈5 h here).

#### `.5b` — zero open ledger entries, as a status-gate criterion (`done`, 2026-07-29 session #224, `PGEN-DONE-BAR-0013`)

- ⭐ **DESIGN DECISION, recorded:** this is NOT a pre-commit doctrine. A genuinely open ledger entry
  is a legitimate repository state (a downstream found a defect; it stays open until released) — a
  doctrine failing every commit while a real bug is open would block unrelated work. What an open
  entry must block is the FAMILY'S TIER: it is a leg-2-class fact (*a known, still-open downstream
  defect means the family's proof surface missed something a consumer hit*). ⇒ implemented as
  criterion **`ledger_open_entries_zero`** in the family-status gates, via the shared helper.
- **Helper:** `family_open_ledger_entries` in `rust/scripts/lib/parser_family_status_bar.sh` —
  derives the state vocabulary from the ledger's OWN "State Meanings" section (`Released`/`Rejected`
  closed, exactly as `.1`'s census established), counts open rows per family, REFUSES (exit 2) when
  the ledger or its vocabulary cannot be read. Seam: `PGEN_FAMILY_STATUS_LEDGER`.
- **Wiring:** criterion + count/ids metrics in all four family computations (regex 9→10, sv 8→9,
  svpp 13→14, vhdl 11→12), joined to each ladder's core (`Mostly Done`/`Done`) conjunction — an
  open entry demotes below `Provisional`, which is leg 2 reading honestly. Measured TODAY: regex
  114 rows / vhdl 2 / systemverilog 44 / svpp 4 attributed, **0 open each** ⇒ every computed status
  UNCHANGED and all replays stay green-aligned (verified — no tracker movement in this slice).

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — `.1`'s census (`run_ledger_open_census.sh`): 168 rows, 0 open — *"the
  fact is true and unguarded — nothing reads that file"*; measured: no gate referenced the ledger.
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: `docs/contracts/PGEN_RELEASED_PARSER_BUG_LEDGER.md`
  was read by ZERO gate scripts (`git ls-files` + the `.1` audit's derived gate universe); the
  status gates' criteria sets simply had no ledger fact. `bash -n` clean on all edited scripts.
- [x] **FIX** — declarative-tier: one helper function + criterion wiring; no grammar, no
  `rust/src/*`, no `generated/*`.
- [x] **ADDRESSED (verified)** — before: no instrument could ever disagree with a family's row over
  an open ledger entry. After, by re-runnable oracle `bash docs/tasks/artifacts/done_bar/run_family_status_bar_probes.sh`
  → **29/29**: CTRL-9 pins the real ledger derivation (`vhdl rows=2 open=0`); **RED-L1** proves an
  injected OPEN row is counted AND NAMED (`open=1 ids=FAKE-0001`); **RED-L2** proves a ledger
  without a State Meanings section REFUSES rather than classifying against a guessed vocabulary;
  the replay arms prove the criterion is recorded in every family's summary with statuses
  UNCHANGED and gates still ✅ green-aligned.
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ all 11
  generated parsers byte-identical BY CONSTRUCTION; all three `*_parser_family_status_contract_gate.sh`
  ✅ pass the extended schema; `bash scripts/audit_done_bar.sh` exit 0 unchanged; `.1` arms 12/12;
  `bash scripts/check_doctrines.sh` ALL 14 PASS.
- [x] **LOCKSTEP** — book (`quality-and-closure-model.md` status-gates section), this tree, tracker
  note (no row moves), `CHANGES.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`. No release / schema /
  ledger / contract movement: the ledger is READ, not changed.

#### `.5a` — published version currency (`done`, 2026-07-29 session #224, `PGEN-DONE-BAR-0012`)

- **The disclosure fix AND the gate that makes the fix un-losable, in one slice** (fixing the drift
  without gating it would just restart the ~77-release clock):
  - `PGEN_USER_GUIDE.md`'s regex **Public contract identity** block updated `1.1.29`/`1.1.31` →
    **`1.1.106`/`1.1.109`** (the contract's Contract Identity block, the authoritative declaration —
    the same source the `PGEN-RGX-0091` embedding-constants gate is specified against); its
    published **`family status:`** updated `Done` → **`In Progress`** (the `.2b` row) with the
    demotion dated and explained; the 2026-04-era operational numbers are now MARKED as the dated
    historical baseline; the second stale mention (the "hardening slice" alignment) is DATED as
    historical with a pointer to the gated identity block.
  - NEW doctrine **`PUBLISHED-VERSION-CURRENCY`** (`scripts/check_published_version_currency.sh`,
    registered in `scripts/check_doctrines.sh` + the `DOCTRINE_ENFORCEMENT.md` §10 mirror ⇒
    **enforced at EVERY COMMIT via the pre-commit driver — the AUTOMATIC lane leg 2 demands**):
    guide identity pair == contract Contract Identity, guide published status == live tracker row.
    An empty extraction FAILS loudly rather than comparing empty strings. Reuses the `.2a` shared
    tracker-row reader (single home).
- ⚠️ **Honest scope bound:** this gates the ONE per-family public-identity block the guide carries
  (regex — measured: the only `Parser Flavor` identity block in the file). If another family gains
  a published identity block, the check must grow with it; `.6`'s machine-readable per-contract
  disclosure is the general surface.

##### Acceptance Checklist (enforced)

- [x] **REPRODUCE / ISSUE** — the check run BEFORE the fix named all three live drift instances:
  `publishes parser release '1.1.29' but the contract's Contract Identity declares '1.1.106'`,
  the `1.1.31` vs `1.1.109` sibling, and `publishes regex family status 'Done' but
  LIVE_ACHIEVEMENT_STATUS.md says 'In Progress'` (exit 1).
- [x] **ROOT CAUSE (WHY + WHERE)** — ops/build-flow family: `PGEN_USER_GUIDE.md:3808,3810` (the
  identity block) and the `family status:` line published state NO gate read (`git ls-files`
  confirms both documents tracked; `bash -n` clean on the new check + driver); the drift mechanism
  is the one `DOCTRINE-GAP-OWNERSHIP.4` measured — every release bumped the contract identity and
  nothing compared the guide against it.
- [x] **FIX** — declarative-tier: guide content fix + one structural doctrine check + registry row.
- [x] **ADDRESSED (verified)** — before: check exit 1 naming three drifts. After: `bash
  scripts/check_published_version_currency.sh` → `OK (guide 1.1.106/1.1.109 == contract identity;
  published status 'In Progress' == tracker)` exit 0; probe arms `bash
  docs/tasks/artifacts/done_bar/run_published_version_currency_probes.sh` → **5/5** (RED-1 replays
  the historical stale pair verbatim; RED-3 proves empty extraction never compares empty strings;
  RED-4 proves the contract advancing alone re-fails).
- [x] **NO REGRESSION** — no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ all 11
  generated parsers byte-identical BY CONSTRUCTION; `bash scripts/check_doctrines.sh` → **ALL 14
  enforced doctrines PASS** (meta-mirror green with the new §10 row).
- [x] **LOCKSTEP** — `PGEN_USER_GUIDE.md`, `DOCTRINE_ENFORCEMENT.md` §10, this tree, `CHANGES.md`,
  `DEVELOPMENT_NOTES.md`, `MEMORY.md`. No release / schema / ledger / contract movement: the
  contract documents are untouched — the GUIDE moved to match them.

### `.6` — publish each family's bar state where a consumer looks (`todo`)

- **Status: `todo`** — the disclosure surface the `Provisional`-ships model requires.
- **Requirement:** every family's downstream integration contract (`docs/contracts/PGEN_*_PARSER_INTEGRATION_CONTRACT.md`,
  9 of them) and its per-parser mdBook state, in a fixed place: the family's tier (`Done` /
  `Provisional` / lower), which legs are met, **what is therefore unproven**, and — for `Provisional` —
  **which qualifier applies** — `(ceiling)` = finished, leg 3 unreachable by construction; `(corpus pending)` =
  a recognized corpus exists and wiring it is outstanding. ⭐ A consumer reading a contract must be able to
  tell *"this is as good as it gets"* from *"this is not finished yet"* — that distinction is the single
  most decision-relevant fact on the page, and an unqualified `Provisional` withholds it.
- ⭐ Machine-readable too, not only prose: the family status gates already compute a status string, so
  the tier and its evidence should be emitted in their `summary.json` for a downstream to check
  mechanically rather than parse marketing text.
- ⛔ Gated by `.5`, or the disclosure can go stale exactly like the version pair did.

## Current Frontier

**`.5l`** — the acceptance boundary of the nine other contracts, each with its family's next release; `.5d` is done (2026-12-17, `PGEN-JSON-RFC8259-0007`): the gate exists, and JSON carries it.

The frontier before that: **`.5d`'s GATE** — the adjudication and the census are DONE (`PGEN-DONE-BAR-0021`, session #227): the
`.5d`-vs-`.6` split **STANDS** (boundary = *what will it parse*, moves with the grammar; bar state =
*how well is that proven*, moves with the evidence), and the surface is measured — **8 of 9** contracts
carry `## Scope / Non-Goals`, **1 of 9** documents an acceptance boundary, **0 of 9** have it read by
any gate, and ⛔ **`regex`, the most mature family, is the one with no scope section at all**. The gate
itself is deliberately deferred behind the in-flight `sota_exit_gate` run (it needs `rust/Makefile`
wiring, and editing that mid-run is the mixed-vintage hazard), and its central design constraint is
already named: **a heading is not a boundary** — the naive "assert the section exists" form would pass
8 of 9 today and is `.5c`'s vacuity trap one document over. ⭐ **`.5f` scope items 1+2 DONE** (`PGEN-DONE-BAR-0020`, session #227): the SV
replay trace now defaults to **`none`**, and the cost it was paying is MEASURED rather than suspected
— **84–86% of the stage's wall time and 1.8–1.9 GB of log per invocation, 99.97% of it one repeated
backtrack line, for a log nothing reads**, with byte-identical stimuli and an identical parseability
report across the two arms. ⛔ **The design tension was settled by finding the ORIGINAL INTENT
(liveness, not triage — the 2026-04-21 tracker note says so verbatim), so the capability is now an
opt-in the gate itself advertises rather than a silent drop**; the bounded always-on replacement is
split out as **`.5g`** with prior art measured absent. ⚠️ The aggregate-level saving is deliberately
UNQUOTED — `CI-PARITY-GATE-ROT.7`'s next end-to-end run prices it in situ, and it should now be run
AFTER this change, not before. `.5f` item 3 (the 1.4 MB custody fallback for the `.5e` replay driver)
remains open. ✅ **`.5e` DONE** (`PGEN-DONE-BAR-0016`): `.5c`'s sentinel gate now **BINDS a
tier** — `no_reachable_silent_success` is a criterion in all four family computations (totals regex
10→11, sv 9→10, svpp 14→15, vhdl 12→13), each status gate PRODUCES its own sweep rather than reading
an ambient artifact (the `.7` stale-evidence lesson), the sweep is cached per PROCESS not per
directory, and the three DONE-BAR criteria are now PINNED in the contract gates — they were computed
by the producer and required by nothing. Probes **52/52**; measured **+26 s** per status gate; **no
tracker row moved** (all four families sweep clean). ⛔ Its RED arm exposed a contract-gate schema
assertion that fails with **exit 1 and a 0-byte log**, priced at 4 sites and routed to
`CI-PARITY-GATE-ROT.17`. ✅ **`.5c` DONE** (`PGEN-DONE-BAR-0014`): the silent-success sentinel gate ships
with a STATIC arm (codegen placeholders absent from all 11 artifacts) and a DYNAMIC arm (no sentinel
REACHED on any family's own stimuli surface), calibrated against three pinned ground-truth facts so a
clean sweep cannot be confused with a blind detector. ⛔ Its charter's own inventory would have
produced a **vacuously green** gate — the three chartered literals occur 0 times in every shipped
artifact, while the RUNTIME half ships **3,702** arms; both corrections are recorded in the leaf, and
a newly-found unbalanced-emission defect is routed to `DOCTRINE-GAP-OWNERSHIP.3`. 🔜 Next in this
tree: wire a `no_reachable_silent_success` criterion into the four family-status computations (the
`.5b` shape), so the gate does not merely exist but BINDS a family's tier.
✅ `.5a` DONE (`PGEN-DONE-BAR-0012`): the guide's published identity/status drift
FIXED and GATED by the 14th doctrine `PUBLISHED-VERSION-CURRENCY`. ✅ `.5b` DONE
(`PGEN-DONE-BAR-0013`): `ledger_open_entries_zero` is now a criterion in all four family-status
computations (an open downstream defect demotes the family's tier; deliberately NOT a pre-commit
doctrine, since a genuinely open entry must block the TIER, not unrelated commits). Remaining:
**`.5d`** — the documented acceptance boundary (adjudicate its overlap with `.6` when opened). `.3a` (ANVIL for `rtl_frontend`)
continues in parallel; `.4` (the enforcement ratchet) stays blocked on `CI-PARITY-GATE-ROT.7` +
the hosted auto-trigger call. ⭐ Near-term GOAL unchanged: **every family to at least
`Provisional`** — `regex` needs its leg-1 debt re-closed — ⛔ **and that debt is LARGER than this tree recorded**: run 4
published `8 of 11` criteria satisfied with **3** unmet, whose PRIMARY is
`stimuli_regex_parseability_parser_rejections_total=40 > 0`, a figure appearing nowhere in the tracked
record (which documents only `final_targets=31`) ⇒ closing the 31 alone would NOT close leg 1
(`REGEX-PCRE2-FIDELITY.ROUTED-IN-2` + the new `ROUTED-IN-4`),
`return_annotation` / `rtl_frontend` need a computed status (the missing-status-gate lever) before
they can hold `Provisional` honestly.

⭐ **Sequencing note, now discharged:** `.2` landed before `CI-PARITY-GATE-ROT.7`'s next
`sota_exit_gate` acceptance run — that run will no longer burn ~5 h re-confirming the known regex
tracker-alignment blocker, because the tracker now states what the gate computes.

## Blockers

✅ **`.4`'s FIRST blocker is CLEARED (2026-07-30): `CI-PARITY-GATE-ROT.7` is DONE — `sota_exit_gate` is
green end-to-end for the first time** (`exit=0`, 32 of 32 stages, 4 h 39 m, nothing reused or skipped;
`PGEN-CI-PARITY-GATE-ROT-0024`). ⛔ **`.4` remains BLOCKED on the escalated director call about resuming
hosted auto-triggers** — and that blocker is now the *only* one, which sharpens rather than weakens it:
`.6` measured the AUTOMATIC tier over the 123 `make` gate targets at **ZERO**, so a green aggregate on
one machine at one commit is exactly the *"enforced at every commit AND re-proved by an automatic lane
no contributor controls"* gap the tree's own honest bound names. ⇒ **the guarantee is no longer waiting
on a broken flow; it is waiting on a cost decision that is the director's to make.**
✅ `.2` is fully discharged (`.2a` `PGEN-DONE-BAR-0010`, `.2b` `PGEN-DONE-BAR-0011`); the
`rtl_frontend` / `rtl_const_expr` **qualifier ruling** remains owed by `.3` (their rows hold
`Mostly Done` with the qualifier withheld, per the no-defaulting rule).

## Verification Log

### `.3g` — the declared-reading counts in the derived block (2026-10-08, `PGEN-DONE-BAR-0033`)

| instrument | command | result |
|---|---|---|
| the gap, before | `bash scripts/report_family_status.sh systemverilog --markdown \| grep -c 'awaiting a verdict'` on `fe14f1ae5` | `0` |
| the render, after | `bash scripts/report_family_status.sh systemverilog --markdown` | the table: `sv_2017` 16 336 = 11 259 + 471 + **2 000**; `verilog_2005` 2 606 = 2 535 + 29 + **42**; both 16 336 = 13 794 + 500 + **2 042**; unexplained 0, bar 0, stale 0, `full_pass` `false`, raw-lane bit `false` |
| a family with no tracked assertion | `bash scripts/report_family_status.sh vhdl --markdown` | `⛔ NOT MEASURED — … no tracked leg-3 assertion … owed by DONE-BAR.3` |
| RED: a disagreeing pipeline tuple | the schema seam `PGEN_FAMILY_STATUS_SCHEMA` → a copy whose SV `freshness_gate` is a stub printing the real line with `11258/2606/2472/1295/0` | `REFUSED (2) - the tracked leg-3 assertion reads the sv_2017 lane under the pipeline as 11259/2606/2471/0 … while … derives 11258/2606/2472/0` |
| RED: an unparsable tuple | the same seam, `under the pipeline eleven/x` | `REFUSED (2) - … printed a tuple under the pipeline this reader cannot parse: 'eleven/x'` |
| RED: no tuple | the same seam, the clause removed | `REFUSED (2) - … printed no `under the pipeline ` tuple …` |
| GREEN control | the same seam, the real gate | rc 0, the table rendered |
| the blocks | the ten pages republished; `bash scripts/report_family_status.sh --check-all`; `bash scripts/check_family_status.sh` | `OK (11 published blocks …)`; `family-status: OK`, 5.70 s (6.19 s before, this host) |
| the audit / the distance | `bash scripts/audit_done_bar.sh`; `bash scripts/report_sv_release_distance.sh --check docs/systemverilog_parser_book/src/status-and-distance.md` | 24 controls, rc 0; `OK (items=10 …)` |
| syntax | `bash -n scripts/report_family_status.sh` | clean |

### `.3f` — leg 3's assertion made reachable (2026-10-08, `PGEN-DONE-BAR-0032`)

| instrument | command | result |
|---|---|---|
| the bit, before | `python3 stimuli/sv/corpus_conformance_compare.py --assert-tracked stimuli/sv/characterization/adjudication_manifest.tsv` on `909a4c6d6` | `rows=16336 adjudicated=7485 no_verdict=6245 unexplained=0 full_pass=false` |
| the decomposition | the coverage instrument's `CLASSES` / `PERMANENT` maps + the ceilings register over the tracked manifest | `no_verdict 6245 = PERMANENT 716 (svpp_owned 245, impl_varying 90, verilog_ams_lane 25, ni_unimplemented 6, not_source_text 350 — each at its ceiling) + chained_only 4933 + no_sv_key 596`; verilog_2005: `no_verdict 71`, permanent 29 (`impl_varying_v2005` 27, `ni_unimplemented` 2), unbounded |
| the comparator | `python3 stimuli/sv/corpus_conformance_compare.py --self-test` | `self-test OK`, 26 arms (13 new `3f` arms, every refusal driven RED) |
| the assertion, after | `… --assert-tracked stimuli/sv/characterization/adjudication_manifest.tsv --assert-tracked-v2005 stimuli/sv/characterization/adjudication_manifest_v2005.tsv` | `full_pass=false full_pass_raw_lane=false rows=16336 declared_adjudicated=13794 permanent_no_verdict=500 burnable_no_verdict=2042 unexplained=0 declared_bar=0 readjudication_stale=0` (sv_2017 declared `11259/2606/2471` bar 0, permanent 471, burnable 2000; verilog_2005 permanent 29, burnable 42); `13794 + 500 + 2042 = 16336` |
| the oracle | `bash scripts/check_sv_corpus_denominator.sh` | `OK (tuple 7485/2606/6245/3864/0 …; under the pipeline 11259/2606/2471/1295/0 …)` — the sv_2017 declared reading equals it exactly; `coverage.md` byte-identical |
| the audit | `bash scripts/audit_done_bar.sh` (artifact-backed and `PGEN_DONE_BAR_TARGET_DIR=<empty>`) | rc 0, 24 controls; tracked-only: `⛔ pass_query … is FALSE over the TRACKED manifests (rows=16336, declared_adjudicated=13794, routed=2606, burnable_no_verdict=2042, permanent_no_verdict=500, unexplained=0, declared_bar=0, readjudication_stale=0)`; artifact-backed legs 1–2 `UNPROVEN (STALE)` on the morning aggregate, correctly |
| the blocks | `bash scripts/report_family_status.sh --check-all`; `bash scripts/check_family_status.sh` | one block moved (the SV page's leg-3 row), republished; `OK (11 published blocks …)` |
| the distance | `bash scripts/report_sv_release_distance.sh --check docs/systemverilog_parser_book/src/status-and-distance.md` | unchanged, `items=10` (`legs_unmet=3 bar_rows=0 open_leaves=7`) |
| syntax | `bash -n rust/scripts/sv_external_corpus_conformance_gate.sh scripts/audit_done_bar.sh scripts/report_family_status.sh` | clean |
| the gate, end to end | `scripts/run_with_memory_guard.sh --budget-mb 12288 --timeout-s 3600 -- make -C rust SHELL=/bin/bash sv_external_corpus_conformance_gate` | 15:34:23 → 15:36:34 CEST, 131 s, peak tree RSS 4 088 MB; `✅ SystemVerilog external corpus conformance gate: no regression against the recorded adjudication` (exit 0); fresh manifest sha256 `e0034b25…` == the tracked one (a byte-identical re-adjudication); `summary.txt`: `full_pass: false`, `full_pass_raw_lane: false`, `permanent_no_verdict: 500`, `burnable_no_verdict: 2042`, `sv_2017_declared_adjudicated: 11259`, `sv_2017_declared_no_verdict: 2471`, `sv_2017_declared_bar: 0`, `sv_2017_readjudication_stale: 0`, `verilog_2005_permanent_no_verdict: 29`, `verilog_2005_burnable_no_verdict: 42`, `regressions_total: 0` — the artifact says what the tracked assertion says |

### `.3e` — the two differential gates wired into the preprocessor umbrella (2026-10-08, `PGEN-DONE-BAR-0031`)

| instrument | command | result |
|---|---|---|
| the two gates' scripts | `grep -n -e verilator -e iverilog -e require_tool rust/scripts/sv_preprocessor_curated_differential_gate.sh rust/scripts/sv_preprocessor_template_differential_gate.sh` | `require_tool jq` only; no reference tool named |
| the two gates | `make -C rust SHELL=/bin/bash sv_preprocessor_curated_differential_gate` and `…_template_differential_gate` under the guard | curated `✅ passed` in 10 s (9 cases, 0 bug mismatches); template `✅ passed` in 5 s (32 cases, 0 bug mismatches, 0 invariant failures) |
| reachability | `bash scripts/check_gate_reachability.sh` | `129 targets; 101 reachable, 27 orphan + 1 policy-only, all dispositioned` (was 99 / 29) |
| the audit | `bash scripts/audit_done_bar.sh` | rc 0, 24 controls; `systemverilog_preprocessor` `9 run, 0 run by nothing` (was 7 / 2); its legs 1–2 `UNPROVEN` over the morning artifacts (`STALE — older than its own inputs`) |
| the blocks | `bash scripts/check_family_status.sh` | OK; the preprocessor page's leg 2 `UNMET → UNPROVEN`, two pages moved and re-rendered |
| the umbrella | `make -C rust SHELL=/bin/bash sv_preprocessor_formal_exhaustive_closure_gate` under the guard | `✅ SV preprocessor formal exhaustive closure gate passed`; 12:02 → 12:07 CEST, 307 s, peak 7 910 MB; six stages `ok`, the curated stage 2 s and the template stage 3 s; `curated_differential_surface_green: true`, `template_differential_surface_green: true`; the closure verdict unchanged (`unmet_closure_criteria_count: 0`) |
| the clobber, reproduced | `rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --dump-rule-profiles <tmp>` after the standalone curated run | `Error: EBNF input 'grammars/systemverilog.ebnf' requires building with --features ebnf_dual_run` (binary mtime 11:56:16 — the gate's own `cargo build --features generated_parsers`) |
| the restore | `cd rust && cargo build --features "generated_parsers ebnf_dual_run" --bin ast_pipeline` | 50.6 s; `--dump-rule-profiles` → 38 439 rows; `check_pipeline_lane_currency.sh` → OK; `check_sv_rule_fire_partition.sh` → OK |
| the umbrella, re-run after the build-line fix | the same command under the guard | `✅ SV preprocessor formal exhaustive closure gate passed`; 12:14 → 12:19 CEST, 287 s, peak 7 557 MB; six stages `ok` (curated 46 s with its one relink, template 3 s); both differential surfaces `true`; the closure verdict unchanged; the binary answers `--dump-rule-profiles` afterwards (38 439 rows) |
| the build-line census | `grep -rn -- '--bin ast_pipeline' rust/scripts scripts rust/Makefile` | five more scripts with `generated_parsers` alone, three sites with `ebnf_dual_run` alone; `scripts/require_ast_pipeline_features.sh` has 0 callers → routed to `CI-PARITY-GATE-ROT.24` |
| syntax | `bash -n rust/scripts/sv_preprocessor_formal_exhaustive_closure_gate.sh` | clean |

### `.3d` — the three telemetry gates wired (2026-10-08, `PGEN-DONE-BAR-0029`; the end-to-end rows measured by `PGEN-DONE-BAR-0030`)

| instrument | command | result |
|---|---|---|
| reachability | `bash scripts/check_gate_reachability.sh` | `129 targets; 99 reachable, 29 orphan + 1 policy-only, all dispositioned` (was 96 / 32) |
| the audit | `bash scripts/audit_done_bar.sh` | rc 0, 24 controls; SV `17 run, 0 run by nothing`, VHDL `9 / 0`, regex `8 / 6` |
| the blocks | `bash scripts/check_family_status.sh` | OK; SV leg 2 `UNMET → UNPROVEN`, four pages moved |
| the aggregate | `make -C rust SHELL=/bin/bash sota_exit_gate` under the guard, the workflow's policy env | `status: passed`; 34 of 34 checks `pass` (28 required + 6 informational), `required_failures: 0`; 06:17 → 11:41 CEST, 19 458 s, peak tree RSS 10 662 MB; `✅ SOTA exit aggregate gate passed` — the first green run since the 2026-09-30 failures (`PGEN-DONE-BAR-0030`) |
| the three gates on its state | `PGEN_<FAM>_COMBINED_TELEMETRY_EXISTING_SOTA_EXIT_STATE_DIR=rust/target/sota_exit_gate make -C rust SHELL=/bin/bash <fam>_combined_telemetry_contract_gate` | SV, regex, VHDL each `✅ … combined telemetry contract gate passed`, 5 s each; each summary `sota_exit_status: passed`, `sota_exit_all_failures: 0` (`PGEN-DONE-BAR-0030`) |
| the audit over the fresh artifacts | `bash scripts/audit_done_bar.sh` | rc 0, 24 controls; SystemVerilog leg 2 `MET` (`17 run, 0 run by nothing`, `systemverilog_status = Provisional (corpus pending)`, aligned), VHDL leg 2 `MET` (`9 / 0`); legs 1 and 3 UNMET by their own numbers; the published tracked-only blocks unchanged (`check_family_status.sh` OK) (`PGEN-DONE-BAR-0030`) |
| the memo riding | `git diff --stat stimuli/sv/characterization/store_gate_cache.tsv` | 54 rows, the `binary_sha256` column only, re-keyed to the `.6h` release probe (`662be8fb…` → `270e50f5…`) (`PGEN-DONE-BAR-0030`) |
| syntax | `bash -n rust/scripts/ci_workflow_local_gate.sh` | clean |

### `.3c` — leg 3's tracked-only reading (2026-10-08, `PGEN-DONE-BAR-0028`)

| instrument | command | result |
|---|---|---|
| the tracked assertion | `python3 stimuli/sv/corpus_conformance_compare.py --assert-tracked stimuli/sv/characterization/adjudication_manifest.tsv` | `full_pass=false`, `rows=16336 adjudicated=7485 no_verdict=6245 routed=2606 unexplained=0` |
| the comparator's self-test | `python3 stimuli/sv/corpus_conformance_compare.py --self-test` | `self-test OK` (two new arms) |
| the audit | `bash scripts/audit_done_bar.sh` | rc 0; `ground-truth controls reproduced: 24` (was 16); SV leg 3 reads the conformance gate's assertion first, the triage line ℹ️; SV leg 1 reads the formal umbrella's artifact |
| the producer | `bash scripts/report_family_status.sh systemverilog --markdown` / `vhdl --markdown` | SV: the CONFORMANCE gate's own assertion; VHDL: the triage sentence, unchanged |
| the currency doctrine | `bash scripts/check_family_status.sh` | `family-status: OK` after the re-render; one line moved across eleven blocks |
| syntax | `bash -n` on both scripts | clean |

### `.5d` — the adjudication + the acceptance-boundary census (2026-07-30, session #227, `PGEN-DONE-BAR-0021`)

| instrument | command | result |
|---|---|---|
| the census | `bash docs/tasks/artifacts/done_bar/run_acceptance_boundary_census.sh` | exit **0** — 9 contracts DERIVED from a glob; **8** carry `## Scope / Non-Goals`, **1** documents an acceptance boundary, **0** scripts name any boundary/scope heading; **calibration 6/6** |
| the missing-scope family | same run, `NO scope section:` line | **REGEX** — asserted as calibration fact CAL-3, so it cannot silently become a different family |
| the boundary-owning family | same run, CAL-4 + CAL-5 | **SYSTEMVERILOG** only (`### Honest boundary (ledgered, …)`) |
| gate readers of a boundary | `grep -rlE 'Honest boundary\|Scope / Non-Goals\|Unsupported\|Known limitation' rust/scripts/ scripts/` | **0** — the sound form of the claim, after a per-line "existence vs content" split was measured WRONG and dropped |
| doctrines | `bash scripts/check_doctrines.sh` | **ALL 14 PASS** |
| byte-identity | *(by construction)* | docs + one `docs/tasks/artifacts/*.sh` census driver only — no `grammars/*.ebnf`, no `rust/src/*`, no `rust/scripts/*`, no `generated/*` ⇒ all 11 generated parsers unchanged |

⚠️ **TWO OF THIS LEAF'S OWN INSTRUMENTS WERE WRONG BEFORE THEY WERE RIGHT, and both are recorded in
the leaf rather than quietly fixed** — a heading-regex census that counted `## Release … Highlights`
rows (regex 12 / sv 68) and a per-line reference-mode split (16/32) that could not see an extraction
performed through a variable. Each was caught by cross-checking against a fact already measured, which
is why the census now pins 6 calibration facts and REFUSES rather than reporting numbers.

⚠️ **What this leaf does NOT claim:** the gate. Nothing is enforced yet — this is a measured
adjudication, and `.5d` stays `in-progress` until the gate lands.

### `.5f` items 1+2 — the replay-trace default (2026-07-30, session #227, `PGEN-DONE-BAR-0020`)

| instrument | command | result |
|---|---|---|
| the A/B cost driver | `bash docs/tasks/artifacts/done_bar/run_replay_trace_cost_ab.sh` | `low` **35 s / 1,892,694,365 B / 9,333,543 lines (9,331,148 noise)** vs `none` **5 s / 1,082 B / 6 lines**; trace share of wall time **85.7%**, slowdown **7.0x**, byte ratio **1,749,255x**, rate **51.6 MB/s / 266,604 lines/s**; ✅ stimuli BYTE-IDENTICAL, ✅ parseability report IDENTICAL |
| the A/B, first run (same driver shape) | as above | `low` **31 s / 1,892,694,367 B**, `none` **5 s** ⇒ the reported figure is a **range (31–35 s, 84–86%)**, not a single point |
| probe arms | `bash docs/tasks/artifacts/done_bar/run_replay_trace_default_probes.sh` | **13/13** — GREEN-1 default→`none` + note names the opt-in and its cost; CTRL-1/2 the override still resolves (`low`, `debug`) and the note flips to "ENABLED by override"; **BEFORE-1** replays `git show HEAD:`'s retired block → `low`, note `<none>`; RED-1/1b both real summary matchers read the value not the note; RED-2 re-derives **0** log consumers; CTRL-3 `bash -n` |
| class scope | `grep -n 'REPLAY_TRACE_VERBOSITY' rust/scripts/*.sh rust/scripts/lib/*.sh` | **1 site** (`sv_stimuli_quality_gate.sh:49`); VHDL gates carry none, and their surviving shadow logs measure **1,101 B** / **1,129 B** against SV's **59,434,221 B** |
| callers | `grep -rn 'sv_stimuli_quality_gate' rust/Makefile rust/scripts/*.sh .github/workflows/*.yml` | 6 wrapper gates + `sota_exit_gate`; **none sets the variable** ⇒ one default change covers the class |
| summary-schema safety | `grep -rn 'wc -l.*summary\|expected_keys\|key_count' rust/scripts/sv_*.sh rust/scripts/sota_exit_gate.sh` | **0 hits** — no gate asserts an exact key set or line count over the SV summary |
| doctrines | `bash scripts/check_doctrines.sh` | **ALL 14 PASS** |
| byte-identity | *(by construction)* | no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*` staged ⇒ all 11 generated parsers unchanged |

⚠️ **What this log does NOT claim:** the aggregate's ~5 h cost. One invocation was measured; the
promotion gates run this stage across trials × 2 profiles at 5,000-attempt scale, so the aggregate
effect is plausibly much larger and is left for `CI-PARITY-GATE-ROT.7`'s next end-to-end run to price.

### `.1` — the audit (2026-07-29, session #223, `PGEN-DONE-BAR-0002`)

| instrument | command | result |
|---|---|---|
| the audit | `bash scripts/audit_done_bar.sh` | exit **1** — 7 families derived, 5 `Done`, **5/5 do not meet the bar**; 10 ground-truth controls reproduced |
| probe arms | `bash docs/tasks/artifacts/done_bar/run_done_bar_probes.sh` | **11/11** — 6 RED arms all flip (refuse / MISCALIBRATED), 5 CTRL arms all hold |
| corpus scale | `bash docs/tasks/artifacts/done_bar/run_corpus_scale_census.sh` | `vhdl` 8 cases / 13,720 files = **0.058%**; `systemverilog` 7 / 16,388 = **0.043%**; regex PCRE2 **2,189** cases wired to nothing |
| ledger | `bash docs/tasks/artifacts/done_bar/run_ledger_open_census.sh` | 168 rows, **0 open** (the `24` was a prose token tally — hypothesis REFUTED) |
| doctrines | `bash scripts/check_doctrines.sh` | **ALL 13 PASS** |
| byte-identity | *(by construction)* | no `grammars/*.ebnf`, no `rust/src/*`, no `generated/*`, no `rust/scripts/*` staged ⇒ all 11 generated parsers unchanged |

**Probe arms, each asserting an exit code AND a substring of the message it expects** (comparing only
pass/fail was measured to hide arms reaching the right verdict for the wrong reason,
`CI-PARITY-GATE-ROT.4`):

| arm | injected defect / healthy state | must produce |
|---|---|---|
| CTRL-1 | untouched tree | a VERDICT (exit 1), never a refusal |
| CTRL-2 | a `Mostly Done` row | reported as context, **not** counted as a failing `Done` row |
| CTRL-3 | a tracker row with a backticked NON-grammar token | roster stays 7 — the `gate-level` trap replayed |
| CTRL-4a/b | ground truth for the instrument | `regex`'s failure recovered verbatim; `vhdl`'s lane reported TRIAGE |
| RED-1 | a family on the tracker, absent from the register | **REFUSE** (exit 2) — a skip would let a new `Done` row hide |
| RED-2 | an empty derived roster | **REFUSE** — not exit 0 (the vacuous-green class) |
| RED-3 | longest-prefix attribution broken | **MISCALIBRATED** via C4 |
| RED-4 | status-gate coverage lost (this instrument's own defect) | **MISCALIBRATED** via C9 |
| RED-5 | a MENTION counted as an INVOCATION | **MISCALIBRATED** via C7 |
| RED-6 | the register contradicted by the derived gate set | **MISCALIBRATED** — the register is checkable, not trusted |

⚠️ **HONEST LIMITS, stated in the audit's own output rather than discovered later.**
(1) The audit **never runs a gate**, so leg 1 and "green NOW" rest on whatever artifacts exist on the
machine; where none exist it prints `UNPROVEN` and the command that would produce one. (2) Its
"actually invoked" ceiling is **OPERATOR** for every family, because the AUTOMATIC tier over all 123
`make` gate targets is **zero** — so leg 2 can never read better than *runs when a human asks*.
(3) `scripts/audit_done_bar.sh` is a proof-surface script that the `TASK-ACCEPTANCE` code-change glob
(`scripts/check_*.sh`) does **not** cover; the checklist above is carried **voluntarily**. That gap
closes when `.4` registers the enforcement check as `scripts/check_done_bar.sh`.

## Commit Log

- `PGEN-DONE-BAR-0033` (2026-10-08, leaf `.3g` closed; book / INSTRUMENT tier, ZERO Rust / grammar / generated bytes) — every family's derived status block carries the counts under the reading leg 3 asserts (adjudicated + permanently unadjudicable + still awaiting a verdict = the denominator, per lane), derived from the register's own tracked assertion and cross-checked against the census gate's tuple under the pipeline (three RED seam arms, one green control); SV reads `16 336 = 13 794 + 500 + 2 042`, the other nine `NOT MEASURED … owed by DONE-BAR.3`; ten pages republished, ten books' HTML rebuilt.
- `PGEN-DONE-BAR-0032` (2026-10-08, leaf `.3f` opened + closed, `.3g` opened; INSTRUMENT tier, ZERO Rust / grammar / generated bytes) — leg 3's assertion was unreachable by construction (`no_verdict == 0` on the raw lane demanded a verdict for 716 permanently unadjudicable rows and 4 933 pipeline-only rows); the comparator now reads each row under its declared reading through the coverage instrument's own `pipeline_reading`, bounds the permanent classes of both lanes by the `.13f` register (a second lane section at the measured counts) and refuses an unbounded exclusion; `full_pass` false and reachable: `declared_adjudicated 13 794 + permanent 500 + burnable 2 042 = 16 336`, the sv_2017 reading equal to the denominator gate's tuple under the pipeline; the retired bit kept as `full_pass_raw_lane`; 26 self-test arms; no published table moved.
- `PGEN-DONE-BAR-0031` (2026-10-08, leaf `.3e` closed; OPS / build-flow tier, ZERO Rust / grammar / generated bytes) — the SV preprocessor's two differential gates, `run by nothing` on a premise that measured false (no reference tool; `jq` + the debug `ast_pipeline`; 10 s + 5 s), are stages of the family's own formal umbrella with a refusal of a stage that evaluated nothing; the register's two dispositions removed; reachability 99 → 101, orphans 29 → 27; the preprocessor family's leg 2 `7 run, 2 by nothing` → `9 / 0` (UNMET → UNPROVEN); the `.3d` bullet that opened `.3e` corrected in place; the wiring exposed both gates relinking the shared debug `ast_pipeline` without the `.ebnf` frontend (three doctrine tiers refused) — their build lines moved to the Makefile's feature set, the wider census routed to `CI-PARITY-GATE-ROT.24`.
- `PGEN-DONE-BAR-0030` (2026-10-08, leaf `.3d`'s end-to-end leg MEASURED; docs only, the store-gate memo riding; ZERO Rust / grammar / generated bytes) — the aggregate re-run on this tree `status: passed` (34 of 34 checks, 0 failures, 19 458 s under the guard, peak 10 662 MB), the first green flagship run since the 2026-09-30 push-lane failures; the three combined-telemetry contract gates over its fresh state `passed` in 5 s each; the audit over those artifacts reads SystemVerilog leg 2 `MET` and VHDL leg 2 `MET` for the first time; the published tracked-only blocks unchanged.
- `PGEN-DONE-BAR-0029` (2026-10-08, leaf `.3d` opened + closed, `.3e` opened; OPS / build-flow tier, ZERO Rust / grammar / generated bytes) — the three combined-telemetry contract gates wired as the `sota-exit-gate` workflow's last steps and the mirror's replay, in their existing-state mode (seconds over the aggregate's own state); their three `accepted-operator-invoked` dispositions removed; reachability 96 → 99, orphans 32 → 29; SV leg 2 `16 run, 1 by nothing` → `17 / 0` (UNMET → UNPROVEN), VHDL `9 / 0`, regex `8 / 6`; the aggregate re-run on this tree for the end-to-end proof.
- `PGEN-DONE-BAR-0028` (2026-10-08, leaf `.3c` opened + closed, `.3d` opened; INSTRUMENT tier, ZERO Rust / grammar / generated bytes) — the SV book's leg-3 sentence had been the triage sibling's for 35 days while a conformance gate existed; the register now declares the assertion's TRACKED derivation (`tracked_assertion_command`), the audit evaluates the same `pass_query` over it, demotes a triage gate beside a conformance gate to information, and finds an invoked gate's artifact under its invokers' work dirs; the status script's reason table lists the assertion before the triage sentence; controls 16 → 24; the SV block re-rendered, VHDL's unchanged.
- `PGEN-DONE-BAR-0021` (2026-07-30, session #227, leaf `.5d` opened + adjudicated; docs + 1 census
  driver only) — the `.5d`-vs-`.6` overlap `.5` left open is **SETTLED: the split STANDS.** `.5d` is
  *"what will it parse, and where does it get that wrong?"* — a leg-2 gate criterion that moves with the
  GRAMMAR; `.6` is *"how well is that proven?"* — a disclosure task that moves with the EVIDENCE. They
  are empirically independent: the boundary is documented by **1 of 9** contracts and that one documents
  no bar state, so shipping either would leave the other's fact missing. MEASURED (calibrated census,
  6/6): **8 of 9** contracts carry `## Scope / Non-Goals`, **1 of 9** (systemverilog) documents an
  acceptance boundary, **0 of 9** have it read by any gate. ⛔⛔ **NOT IN THE CHARTER: `regex` — the most
  mature family, ~100 releases and a 2,189-case corpus — is the ONE contract with no scope section at
  all**, and its `## Current Trust Statement` is a disclaimer about extent, not a boundary ⇒ the family
  with the most evidence discloses the least boundary. ⚠️ SV's one disclosure is also **mostly history**
  (nearly every `### Honest boundary` entry reads FIXED), so it is an audit trail rather than a current
  answer. ⛔ **The gate is deliberately NOT built here**: `sota_exit_gate` run 4 is in flight and reads
  `rust/scripts/*` + `rust/Makefile` continuously, and a new gate needs Makefile wiring —
  the mixed-vintage hazard. Its design constraint is named up front: **a heading is not a boundary**;
  the naive form passes 8 of 9 today and is `.5c`'s vacuity trap one document over. ⚠️ Two of this
  leaf's own instruments were wrong before they were right (a heading regex that counted release-
  highlight rows; a per-line reference-mode split blind to extraction via a variable) — both left
  visible, both caught by cross-checking a known fact.
- `PGEN-DONE-BAR-0020` (2026-07-30, session #227, leaf `.5f` items 1+2 done; `.5g` opened) — the SV
  closed-loop replay trace defaulted to `low` since 2026-04-21 and was costing **84–86% of the
  stage's wall time** plus **1.8–1.9 GB of log per invocation, 99.97% of it one repeated backtrack
  line**, for output **nothing reads** — with **byte-identical stimuli and an identical parseability
  report** at `none`, so it was pure overhead. Default moved to `none` at the one site that all 6
  wrapper gates and `sota_exit_gate` inherit. ⭐ **The design tension `.5f` flagged was settled by
  finding the original intent rather than by fiat**: the 2026-04-21 tracker note states the purpose
  was **liveness** (*"tail-able by default instead of leaving empty stage logs"*), not failure triage
  ⇒ the capability is kept as an opt-in the gate **advertises in its own banner and summary**, and the
  bounded always-on replacement is split out as `.5g` with prior art measured **absent** (no progress
  flag, no `PGEN_*PROGRESS*` env var, no periodic generator trace line). ⚠️ **A risk this change
  itself created was checked before shipping**: the new summary key could have shadowed a scraped one
  under `sota_exit_gate`'s `sed`-anchored reader or `regex_parser_family_contract_gate`'s
  **unanchored** `grep -F`; both real matchers are replayed against a fixture. Probes **13/13** with
  BEFORE-1 replaying the retired default out of `git show HEAD:`; A/B is a tracked re-runnable driver;
  **ALL 14 doctrines PASS**; **no tracker row moved**. ⛔ Aggregate-level saving deliberately
  UNQUOTED — `CI-PARITY-GATE-ROT.7`'s next run prices it, and should now run AFTER this change.
- `PGEN-DONE-BAR-0016` (2026-07-30, session #226, leaf `.5e` done) — `.5c`'s silent-success sentinel
  gate now **BINDS a family's tier** instead of merely existing. Measured first: the gate's verdict
  entered **0 of 4** family computations (`grep -c silent_success` → 0/0/0/0) and its only consumers
  were a make target and one aggregate prerequisite edge ⇒ a reachable placeholder would fail the
  aggregate while the family's row stayed green on every criterion. New shared-helper criterion
  `no_reachable_silent_success` (totals regex 10→11, sv 9→10, svpp 14→15, vhdl 12→13); each status
  gate **produces its own sweep** (the `.7` stale-evidence lesson) cached per PROCESS not per
  directory; codegen violations attributed by **exact filename** so one family is never demoted for
  another's; REFUSES when the sweep cannot be judged, while the gate's own exit 1 stays a VERDICT.
  Also **pinned the three DONE-BAR criteria** in the contract gates — they were computed by the
  producer and required by nothing. Probes **52/52**, contract gates 0/0/0, reachability + audit
  unchanged, **+26 s** per status gate (correcting `.5c`'s ~40 s), **no tracker row moved**.
  ⛔ Routed out: the contract gates' schema assertion fails with **exit 1 and a 0-byte log**
  (4 sites) → `CI-PARITY-GATE-ROT.17`. ⚠️ Two of my own numbers corrected forward: the arm count
  (13 → **23** new, 52 total) and the sweep cost.
- `PGEN-DONE-BAR-0013` (2026-07-29, session #224, leaf `.5b` done) — `ledger_open_entries_zero` is
  now a criterion in all four family-status computations (regex 10, sv 9, svpp 14, vhdl 12
  criteria), derived from the ledger's OWN State Meanings vocabulary via the shared helper
  (`family_open_ledger_entries`; REFUSES without a vocabulary). Deliberately a TIER gate, not a
  pre-commit doctrine. Measured today: 0 open for every family ⇒ statuses unchanged, replays stay
  green-aligned. Probes 29/29 (RED-L1: an injected open row is counted and NAMED; RED-L2: a
  vocabulary-less ledger refuses); all three contract gates pass the extended schema. Frontier →
  `.5c`.
- `PGEN-DONE-BAR-0012` (2026-07-29, session #224, leaf `.5a` done) — the published-state drift is
  FIXED and GATED in one slice: the guide's regex Public contract identity moved `1.1.29`/`1.1.31`
  → `1.1.106`/`1.1.109` and its published family status moved `Done` → `In Progress` (the `.2b`
  row), and the NEW 14th doctrine `PUBLISHED-VERSION-CURRENCY`
  (`scripts/check_published_version_currency.sh`, pre-commit AUTOMATIC lane) holds both equal to
  their authoritative sources forever — an empty extraction fails loudly. Probes 5/5 (RED-1 replays
  the historical stale pair verbatim). `.5` SPLIT into `.5a`-`.5d`; frontier `.5b`.
- `PGEN-DONE-BAR-0011` (2026-07-29, session #224, leaf `.2b` done) — the five contested rows MOVED,
  and every instrument agrees: `vhdl` + `systemverilog_preprocessor` → `Provisional (corpus
  pending)` (their status gates replay GREEN AND ALIGNED), `regex` → `In Progress` (below
  `Provisional`: legs 1-2 unmet), `return_annotation` → `Mostly Done` (NOT `Provisional (ceiling)`
  — the Status Rules define `Provisional` as legs 1-2 MET and its leg 2 is red; the ceiling is its
  finished state once a computed, invoked status lane exists), `rtl_frontend` → `Mostly Done`
  (qualifier withheld as owed, `.3`). Audit C8 adjudicated (ground truth legitimately moved) →
  C8′ register⊆roster + an EXPLICIT vacuous zero-`Done` verdict; probes 12/12 (new CTRL-1b: a
  re-promoted unproven `Done` still fails) + 24/24; all three status-contract gates green on the
  new schema; README + book corrected forward. Frontier → `.5`.
- `PGEN-DONE-BAR-0010` (2026-07-29, session #224, leaf `.2a` done) — the three family-status gates
  now compute the NEW bar through one shared helper (`rust/scripts/lib/parser_family_status_bar.sh`):
  qualified `Provisional` in the computable vocabulary (qualifier derived from register language
  ownership, `unadjudicated` REFUSES), the leg-3 criterion `external_corpus_conformance_pass`
  (conformance-not-triage / external-backed / actually-invoked, met only by a register-declared
  surface whose artifact passes), `Done` unreachable while leg 3 is unmet, and misaligned gates now
  emit their full summary pair BEFORE exiting 1 (the 0-byte-summary fix). Probes 23/23
  (`run_family_status_bar_probes.sh`); replays: vhdl + svpp now compute `Provisional (corpus
  pending)` against run-3 artifacts. Audit re-run byte-identical; `.1` arms 11/11. No row moved —
  `.2b` next.
- `PGEN-DONE-BAR-0001` (2026-07-29, session #221) — tree opened on the director's standing
  directive; decision record `feedback_done_bar_is_first_tier_only.md`; measured starting point
  recorded as a hypothesis, not a finding.
- ⚠️ **SLICE-ID COLLISION, CORRECTED FORWARD AND LEFT VISIBLE.** Commit **`94454e30`** (leaf `.1`
  done, this session) was labelled `PGEN-DONE-BAR-0002` — an id already consumed by **`598038a8`**
  (session #221, *"leaf DONE-BAR.5 opened"*). History is deliberately **not** rewritten (COMMIT.md
  forbids destructive git operations without an explicit request, and the correction belongs in the
  record rather than behind it): **refer to the `.1` slice by its SHA `94454e30`.** This session's
  subsequent slices resume at `0005`, since `0003`/`0004` were also consumed in session #221.
  ⇒ **ROUTED: nothing checks slice-id uniqueness.** `.githooks/commit-msg` requires an
  identifier-shaped work-unit id in the subject and never asks whether that id is already taken —
  a one-line structural check over `git log` would have blocked this. Recorded as a candidate
  doctrine; ⛔ price it against the whole corpus before mechanizing
  (`GENERATED-LINT-CORRECTNESS.4`'s rule — this is the first known occurrence, which is below that
  bar today).
- `PGEN-DONE-BAR-0006` (2026-07-29, session #223, `.3` seeded with measurement) — on the director's
  question *"is `rtl_frontend` sufficiently tested? Is it ok to release it as is?"*: pointed it at
  real vendored RTL for the first time. **2 of 20** real design files parse; its `Done` rests on
  **130 curated samples totalling 35 KB** that this project authored. `**` is a genuine gap (0
  occurrences in the grammar, rejected here, accepted by the full-LRM parser); `initial` is absent
  BY DESIGN. ⇒ recommend NOT `Done`; `Provisional (corpus pending)` — settled by measurement, since
  **16,388 real SV/V files are already vendored in this repo**, so `(ceiling)` was never available.
  Three false findings produced and withdrawn en route; the cross-parser control that killed all
  three is now built into the probe. Also records the append-only git-history directive
  ([[feedback_git_history_is_append_only]]).
- `PGEN-DONE-BAR-0005` (2026-07-29, session #223, `.2` SPLIT into `.2a` → `.2b`) — measured, by
  replaying the LIVE alignment logic, that an honest demotion would turn **3 of 3** family-status
  gates RED, two of which pass today: `Provisional` appears in **zero** gate scripts, the gates carry
  no leg-3 criterion, and each compares tracker-vs-computed by exact string equality then `exit 1`.
  ⇒ the instruments must learn the new bar BEFORE the tracker states it, or the demotion
  manufactures a disagreement instead of recording the truth. The probe's own first cut reported
  `✅ aligns` from empty strings and now refuses on an empty side.
- `PGEN-DONE-BAR-0002` (2026-07-29, session #223, leaf `.1` done) — the audit exists and **5 of 5
  `Done` rows fail it**. The tree's own first-pass reading is corrected in `regex`'s disfavour (its
  external-corpus lanes run by nothing; the lane that runs reads a 44-case repo fixture);
  `vhdl`'s corpus proof priced at **0.058%** of its vendored corpus; two `Done` families found to
  have **no family-status gate at all**; the ledger hypothesis resolved to **0** open entries.
  Two defects in the instrument's own first cut caught by controls and left visible.
