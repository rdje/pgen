<!-- Decision record (layer C) — migrated 2026-06-02 from harness-home memory
     (~/.claude/projects/.../memory/feedback_correctness_before_speed.md) by MEMORY-ARCH.2 (PGEN-MEMORY-ARCH-0003).
     Now the tracked system of record; the ~/.claude copy is a cache. Content preserved verbatim below. -->

---
name: feedback_correctness_before_speed
description: STANDING POLICY — correctness comes BEFORE speed; only after a parser fully and accurately parses its corpus without errors do we optimize; applies to every parser the pgen engine builds
metadata: 
  node_type: memory
  type: feedback
  originSessionId: 8c2d85c8-f843-4500-981d-c2bbf763bdc7
---

**RESTATED 2026-12-16 (director, verbatim, about the JSON parser and every other):** *"For all PGEN parsers, it is functionality first, and speed second with functionality locked."* The word added is *locked*. Read here as: a
parser's speed work starts when its functionality is held by its conformance gates in both directions, and it lands only with every verdict and every tree unchanged.

**RESTATED 2026-12-15, for every parser (director, verbatim):** *"About parsers' speed. You already know that the number 1 priority is to get functionality right. speed optimization commes as another step. The idea is to keep speed reasonably fast but do not obsess about it now. There will be other task-trees just for that. We already did a similar activity for the regex parser already. As the regex parser evolves we will have to do it again, but not now. Again, functionality first, speed second."* **And, a few minutes later, verbatim:** *"if the speed repair is quick and resolve the speed degradation fine, otherwise do not stress about it, postpone it for later as long as the functionality is ok."* (It confirms point (3) below, which was written before it arrived.) **And on the consumer, verbatim:** *"Just keep RGX aware of your choices and results that may affect it directly or indirectly, that's all."* Said on the day regex release `1.1.117` was pushed with its speed gate refused (ledger `REGEX-0160`), and an hour after a read-ahead (`PGEN-REGEX-PCRE2-0092`) had made a functional repair's place in the next release depend on what it would cost a parse. **What it settles, so that a later session does not derive it again (the agent's reading of the instruction, recorded by `PGEN-REGEX-PCRE2-0094`; the director can correct it):** (1) A functional repair is not kept out of a release, and not moved to a later one, for its cost; the condition written in `-0092` is withdrawn. (2) A release's speed gate is still run, and its verdict is written in the release's record; while this phase lasts a refusal does not stop the release. `REGEX-0160` stays open, belongs to the speed task-tree to come, and no functional slice works on it. (3) "Reasonably fast" is kept by one reading per release, the instructions per parse beside the release before it. A jump of another order than the releases before it, as the first build of `1.1.117` read about twice, is told to the director with its cause; a repair of it that changes no reading may be taken when it costs no functional slice, as `PGEN-REGEX-PCRE2-0085` did. Anything more waits for the speed tree. (4) No read-ahead shapes a grammar for speed. What a candidate changes in the generated parser is still read before a build, because a function that changes without being named is a finding about the edit; its cost is noted and decides nothing.

**RESTATED for the regex parser, with the gap measured (director 2026-12-01):** *"As you can see PGEN regex parser is at least 5+ times slower then PCRE2 compile. That's clear and objective and undeniable. […] at some point in the future we might need to find sota, signoff, production-grade ways to speed up PGEN regex parser in a parser (EBNF) way that benefit any PGEN parser. But not now, as PGEN regex parser functionality is still being debugged, improved."* Measured that day on the eight bench patterns of `PGEN-RGX-0078`, on release probes (parser construction and parse, p50, against `rust/perf/pcre2_compile_baseline.c` on PCRE2 10.48): 5.46 times PCRE2's compile without JIT at release `1.1.106`, 5.15 times for release `1.1.112`'s first build; RGX's own instrument read 8.64 times at `1.1.106`. What follows: no speed campaign while `REGEX-PCRE2-FIDELITY` has functional rows open; when it comes, it is the ENGINE's, a service every grammar gains from, never a fast path for one grammar; until then the timing guardrail of each release and the instruction count beside it (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py`) hold what there is. The agent's reading, told to the director that day and not a ruling of his: `ENGINE-UNIVERSAL-SERVICES.136` stays next all the same, because 38 functional rows of the regex oracle have their grammar written and wait only on what a directive and a choice cost, which is functionality reached through the engine.

**User-set policy (2026-05-24, emphatic + repeated):** correctness first, speed second. Universal. Applies to every parser pgen generates.

**⛔ HARDENED for the SPEED PHASE (director 2026-07-09, session #73, emphatic):** *"The speed effort shall
not compromise the feature accuracy and parity. Any speed optimization that creates regressions or breaks
parity shall be rejected without any second thought."* This is the non-negotiable operating rule for the
speed phase itself: correctness/parity is a FLOOR, never a variable to trade for latency. A candidate that
is faster but flips ANY correctness/parity oracle — one new PCRE2 false-accept/false-reject, a cert
`fully_certified` loss, an equivalence/duality/ast_shape/conformance break — does NOT land; revert it
immediately and find another lever, no deliberation and no "net win" rationalization. Enforced concretely
as the RGX-0078 tree's ⛔ HARD CONSTRAINT (every correctness oracle green at its pre-optimization value).

**REINFORCED + BROADENED (user 2026-06-03):** *"It is always functionality & accuracy then speed, in that order."* The user SUSPECTS pgen parsers may not run as fast as they possibly can — but speed work waits until a parser is accurate and does its job (parses its target language source). Implication: there is a **deliberate SPEED PHASE, across ALL parser families, that begins once each is accurate.** First instances now entering that phase: **regex** (conformant → `RGX-0078`, [[project_rgx_0078_regex_slowness_followup]], geomean PGEN/PCRE2 < 5×) and **SV's super-linearity** (the parser is accurate — corpus 14/14 — so its O(N²) `with_semantic_runtime_rule_transaction` clone is fair game: `PARSE-TERMINATION.3`, [[stateful-packrat-not-linear]]). Both are SPEED-on-an-already-ACCURATE-parser → in-scope; both must be PROFILED first (tools, not guessing) and must not regress accuracy/conformance.

**⭐ ELEVATED — SPEED is a FIRST-CLASS, CONTINUOUSLY-TRACKED deliverable (director 2026-07-11):**
*"PGEN needs to account speed as a first-class deliverable. Accuracy AND speed are as important, so both
need to be tracked, monitored — like milk on the fire. But there is an order: accuracy comes first, then
speed. Accuracy without speed is a toy, not usable in real life; speed without accuracy is nonsensical.
Accuracy must be achieved first AND MAINTAINED — not regressed through speed optimization."* Two shifts
from the prior framing: (1) speed is no longer a one-off "phase" bolted after accuracy — it is a
**standing, co-equal, continuously-monitored deliverable** (track a speed metric alongside the accuracy
oracles, watched constantly, so a regression is caught the moment it appears); (2) the ORDER is a strict
precedence, not a weighting — **accuracy is the immovable FLOOR** (achieved first, then never traded), and
speed is maximized ONLY on top of a maintained-accurate parser. A usable real-world parser needs BOTH:
accuracy-without-speed = a toy; speed-without-accuracy = nonsense. **Observed at SCALE:** RGX surfaced the
slowness by running the PCRE2 conformance suite over the **FULL PCRE2 test data** (not just the 8-pattern
bench) — so the speed metric should be measured/tracked over the full conformance corpus, and the
slowness is hypothesized SYSTEMIC across ALL PGEN-generated parsers (see
[[project_rgx_0078_regex_slowness_followup]] reframing). Toward the [[project_horizon_universal_parser]]
north star, a universal parser platform must be respected on BOTH axes.

**Frame of reference:**
- Commercial SV compilers parse `uvm_pkg.sv` (3MB, ~90K preprocessed lines) in **<1 second**.
- A chip design contains **hundreds to thousands** of SV/VHDL/Verilog files; full compilation must still be fast (commercial tools do whole-design elaboration in seconds-to-minutes).
- Our current state: uvm_pkg takes 99s and rejects with a real grammar error. That is **NOT "fast"** — it's "not catastrophic-backtracking anymore."

**The discipline:**
1. **Get to fully-clean parse FIRST.** Every file in the corpus (uvm, uvm_compat, veer, friscv, scr1, …) accepted without errors. Surface-position triage at PASS=14/14, not 10/14.
2. **Only THEN look at speed.** Profile, identify hot paths, optimize.
3. **Don't conflate "no longer hanging" with "fast".** A 99s parse that completes is a correctness step (no more catastrophic backtracking), NOT a speed achievement.

**Why this order:**
- Optimizing a buggy parser bakes in the bugs.
- A wrong-fast parser is worse than a slow-correct one (users get wrong AST silently).
- Speed-first work on grammars/engines that aren't yet correct introduces premature couplings that block later correctness fixes.

**How to apply:**
- When reporting progress, distinguish "advanced N more lines" (correctness progress) from "got faster" (speed progress).
- When proposing engine fixes, document whether they target CORRECTNESS (e.g. fixing a parse failure) or PERFORMANCE (e.g. better caching). Correctness fixes are always-on; perf fixes wait until the campaign clears.
- Universal Packrat memoization (`.b.6.2.15`) is unusual — it was BOTH a correctness fix (eliminated catastrophic backtracking that masquerades as failure) AND a perf fix (true O(N)). Both motivations justified.
- Future tooling proposals (`--trace-rules`, AST-aware bisection, etc.) are CORRECTNESS-enabling — they help find the next bug. They're in-scope during the correctness phase.

**Cross-references:** strengthens [[feedback_no_workarounds_fix_hierarchy]] (no quick-and-dirty fixes that trade correctness for any reason); pairs with [[feedback_post_campaign_audit.md]] (defer shape-correctness audits until the campaign closes; same shape — defer perf until correctness closes).

**Concrete current state (as of 2026-05-24):**
- SV corpus: 10/14 pass; uvm_pkg ×{2017,2023} + uvm_compat_pkg ×{2017,2023} fail.
- Cumulative uvm_pkg deep parse advance this session: 5521 → 19378 (~15% of 90K).
- Speed is NOT YET a concern. Get the remaining ~85% of uvm_pkg parsed correctly first.

---

**⭐ UNIVERSALIZED — "MILK ON FIRE" PER-PARSER SPEED MONITORING (director 2026-07-18,
session #150, verbatim):** *"Parsing time will be a thing to monitor like milk on fire for
every PGEN generated parser, meaning they shall run as fast as possibly can, no compromise,
no exception. Meaning once they reach 100% accuracy with their EBNF as the sole source of
truth, then we should ensure the run lighting fast. With both accuracy and speed requirement
achieved PGEN will be taken very seriously."*

Consequences (standing, all parser families):
1. **The two-phase order is now the universal per-parser lifecycle:** (a) 100% accuracy with
   the EBNF as the sole source of truth (the immovable floor, unchanged), then (b) a SPEED
   campaign driving the generated parser as fast as it can go — no compromise, no exception.
2. **Continuous monitoring is part of the deliverable:** every generated parser family gets
   parse-time tracking as a first-class, continuously-watched metric ("like milk on fire"),
   not a one-off benchmark — the RGX-0078 apparatus (bench corpus + geomean steering +
   land-iff-faster gates + the corpus max-time closure/hold gate from the same-day bar
   redefinition) is the TEMPLATE to replicate per family.
3. **PGEN's credibility claim = accuracy AND speed together** — consistent with the
   2026-07-11 co-equal north star and the 2026-07-18 existential ≤1µs bar; this record
   extends both from "regex campaign" to "every PGEN generated parser".
4. Practical sequencing stays the locked program: the RGX-0078 closure first; the per-family
   speed campaigns follow their accuracy closures (SV reaching `Done` remains the gating
   accuracy debt for its family).

**Addendum (director 2026-07-18, session #150, verbatim):** *"Right now, the only thing that
matters for any PGEN parser is accuracy and speed, size is irrelevant for now."* — artifact
and binary SIZE is explicitly a NON-goal: never trade accuracy or speed for smaller generated
sources/binaries; size-motivated optimizations are out of scope until the director says
otherwise.

**⛔⛔ REAFFIRMED A THIRD TIME (director 2026-08-28), and this time it RE-ORDERED an active lane
rather than merely constraining one.** Told that VHDL takes **18.6 s to successfully parse a 1.4 KB
file**, the director's answer was: *"18.6s is slow to parse a 1.4KB file, but right now we need to
focus on accuracy and precision, speed will come next."*

⭐ **The transferable part is what that ordering EXPOSED, not what it deferred.** The
`ENGINE-UNIVERSAL-SERVICES.44`/`.56` lane had spent nine slices measuring how EXPENSIVE an
over-ceiling rejection is. Re-read under accuracy-first, the same measurements say something the
speed framing had walked past for the whole lane: **both released parsers REJECT syntactically
well-formed input** (SystemVerilog accepts nesting depth 322 and rejects 323; VHDL accepts 681 —
confirmed by a 224 913-byte AST dump — and rejects 682), and **the shipped diagnostic names the wrong
cause**: grepping it for `depth|ceiling|limit|nest|recursion` returns **0 of 5 terms on both
families**, so a consumer is told *"did not consume full input at position 0"* about a file that is
syntactically correct. Neither half had an owning leaf; both now do
(`ENGINE-UNIVERSAL-SERVICES.61`).

⇒ **When a lane has been optimising something, ask what the accuracy reading of the same measurements
would be before continuing.** A speed framing does not merely deprioritise correctness questions — it
can make them invisible, because a wrong answer delivered quickly still looks like progress on the
axis you are watching. The banked speed work is not lost (retention measured 87–91×, layout-aware
dispatch ≈1.8–3.5×); it is parked behind the correctness half, which is what this policy has said
since 2026-05-24.

---

**⛔⛔ REAFFIRMED A THIRD TIME, WITH THE RATIONALE STATED AS A QUESTION (director 2026-08-29, in the
same message that switched the lane to `ENGINE-UNIVERSAL-SERVICES.69`):**

> *"Switch to `.69` as we need to functionality, accuracy first, speed work should always come after.
> What is speed if the parser doesn't parse properly? So functionality first, speed second."*

**What this settles operationally, so a future session does not re-derive it:** when the frontier
offers a SPEED leaf and a FUNCTIONALITY leaf, the functionality leaf is taken **even when the speed
leaf is the numerically larger finding**. The concrete case: `ENGINE-UNIVERSAL-SERVICES.68` (the
cycle guard scans the whole live stack on every rule entry, so a depth-`D` parse is Θ(D²) — measured
250→0.13 s … 4 000→22.24 s, converging on 4× per doubling) had been recorded as the next frontier and
was **explicitly kept parked** in favour of `.69` (the parse-stack reservation's default is still a
compiled-in `256 MiB`, which the capability mandate calls a defect because a bound must be derived
from data or host, never typed).

⭐ **`.68`'s own leaf had already recorded its own sequencing** (*"this is SPEED, and speed is blocked
behind accuracy by standing director ordering… recorded here so the ordering is a decision rather
than an omission"*), and reading that note is what surfaced the conflict with layer A's stored
`next_action`. ⇒ **a leaf that records why it is parked is what makes an ordering ruling checkable
instead of remembered**, and the resume pointer is the copy that goes stale, not the leaf.
