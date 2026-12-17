# Grammar Certification Status

**One question, answered for every shipped grammar: is it certified, and if not, why.**

> This page is **DERIVED BY MEASUREMENT**. The table is produced by
> [`scripts/report_grammar_certification.sh`](../../../scripts/report_grammar_certification.sh),
> which **runs the certificate-coverage oracle** against the generated parsers in the tree. Do not
> hand-edit it — re-run with `--markdown` and republish;
> `--check docs/book/src/grammar-certification-status.md` refuses when the two disagree.
> ⭐ **Since 2026-08-23 this is ENFORCED, not merely available**: `GRAMMAR-CERT-CURRENCY` is a
> registered doctrine and runs on every commit. See *Kept in sync, mechanically* below.

## The definition

PGEN's own, from `GRAMMAR-WELLFORMED.G.4` — the linter⟷generator duality capstone — quoted from the
oracle's own help text:

> For every rule, is it covered by a verified unreachability **PROOF** or a verified reachability
> **WITNESS** (a clean diverse `--count` sample that parses through the real parser and exercises
> it)? `UNKNOWN`=0 with no failures = the objective *"trustworthy on this grammar"* number.

So a grammar is **certified** iff, for every rule, either a verified proof says no input can reach
it, or a generated sample witnesses it **through the real generated parser** — with `UNKNOWN=0`,
`sample_parse_failures=0` and `proof_reverify_failures=0`.

⛔ **It is not a correctness claim about the language.** A certified grammar can still accept invalid
input or reject valid input; that is the *corpus* axis, tracked per family in
[Roadmap and Live Status](roadmap-and-live-status.md). SystemVerilog's corpus axis is the
verdict-coverage tuple anchored in [Grammar well-formedness](grammar-wellformedness.md), which
`scripts/check_sv_corpus_denominator.sh` re-derives on every commit; this page does not restate it.
(Until 2026-10-02 this sentence carried two figures of its own, *46.3 % adjudicated* and *274 known
defects*. Nothing re-derived them here, and they had drifted: the instrument prints `45.8 %` adjudicated
on the raw lanes and a bar of `0`.)

## Status

<!-- BEGIN DERIVED: scripts/report_grammar_certification.sh --markdown -->

Measured at seed 0, `--count 40`, against the generated parsers in the tree.

| grammar | certified | coverage | notes |
|---|---|---|---|
| `json` | ✅ **yes** | 15 rules · 15 witness · 0 proof · 0 unknown | every rule proven or witnessed |
| `regex` | ✅ **yes** | 599 rules · 461 witness · 138 proof · 0 unknown | every rule proven or witnessed; 74 rule(s) have a text the grammar declares (`@witness`) as their only witness: the parser reaches them, the sample generator does not (56 of 56 declared texts hold) |
| `return_annotation` | ⛔ **no** | 35 rules · 33 witness · 0 proof · 2 unknown | **2 rule(s) UNKNOWN** — no generated sample reaches them and no proof covers them |
| `rtl_const_expr` | ✅ **yes** | 48 rules · 48 witness · 0 proof · 0 unknown | every rule proven or witnessed |
| `rtl_frontend` | ✅ **yes** | 169 rules · 168 witness · 1 proof · 0 unknown | every rule proven or witnessed |
| `semantic_annotation` | ⛔ **no** | 126 rules · 94 witness · 0 proof · 32 unknown | **32 rule(s) UNKNOWN** — no generated sample reaches them and no proof covers them |
| `systemverilog_preprocessor` | ✅ **yes** | 276 rules · 258 witness · 18 proof · 0 unknown | every rule proven or witnessed |
| `vhdl` | ✅ **yes** | 225 rules · 225 witness · 0 proof · 0 unknown | every rule proven or witnessed |
| `systemverilog` | ⚠️ **unverified** | 1533 rules · 1520 witness · 13 proof · 0 unknown (canonical unknown 14) | from the tracked union contract, **not re-measured here** (~2 min/seed × 3 seeds × 4 configs). Proof freshness vs the parser in the tree: **STALE** |

**6 of 9 shipped grammars are certified** — every rule proven or witnessed, UNKNOWN=0.

<!-- END DERIVED -->

> **The `regex` row counts declared witnesses.** At seed 0, 42 of its 393 witnessed rules have a declared text as their only witness (`@witness`: [Grammar well-formedness](grammar-wellformedness.md), *Declared witnesses*); five of the 42 are rules that the grammar closes to the sample generator ([the annotation system](annotation-system.md), *Closing a rule to the generator*). The certificate prints the count at every run (`only_declared=`). It is the open work on the generator: `ENGINE-UNIVERSAL-SERVICES.141` owns the class, `STIMULI-SIGNOFF.16` the closed rules.

## The two that are not certified — and exactly why

**31 rules** are uncertified across the two families. Every one of them is classified below, and
none of the classes is *"we don't know"*. The counts **and the rule sets** reproduce identically at
seeds 0, 7 and 42, so this describes the grammars rather than one sample.

### `return_annotation` — 2 unknown of 35

| rule | why it is unknown |
|---|---|
| `accessor_base` | ⭐ **Not a defect.** PGEN's own left-recursion elimination pass *replaced* it: the shipped parser carries `parse_accessor_base_lr_base` and `parse_accessor_base_lr_suffix`, which is where the language actually lives. Certifying the pre-elimination name would mean certifying a rule the parser deliberately does not have. |
| `parenthesized` | **A dead rule.** It is defined once and referenced by nothing, so no input can reach it from the entry. |

### `semantic_annotation` — 29 unknown of 119

| class | count | why |
|---|---|---|
| **Whitespace and comments** | 4 | `whitespace`, `line_comment`, `block_comment`, `doc_comment` are lexical constructs the grammar itself marks *"(ignored)"*. No production reaches them and none should. |
| **A duplicate of the entry rule** | 1 | `annotation` has a right-hand side **byte-identical** to the entry rule `semantic_annotation`. It is unreachable because it is a second copy of the start symbol. |
| **Left-recursion elimination artifacts** | 2 | `union_type` and `intersection_type` are alternatives of `type_reference`, which PGEN's own elimination pass replaced with `parse_type_reference_lr_base` / `_lr_suffix`. The same situation as `accessor_base` above — the language is covered, the names are not. |
| **Specialized value shapes that are written but not wired in** | 22 | Six complete feature islands — precedence, constraint, performance/complexity/memory/timing, version, exception, platform — none of which `annotation_value` routes to. It offers exactly `primitive_value`, `structured_value`, `expression_value` and `reference_value`. |

### The 22 unwired value shapes: **flagged and preserved, for review after the SV release**

These rules define an **alternative syntax** for annotation kinds that already have a working one.
The grammar's own documentation specifies `@precedence: {level: 5, associativity: "left"}`,
`@version: "2.1.0"`, `@platform: ["web", "mobile", "desktop"]` — and **every one of those spellings
parses today**. The bespoke spellings these rules would enable (`@precedence: 5 left`,
`@version: 1.2.3`) are **rejected** today.

⛔ **They are not being deleted.** An earlier version of this page said they would be, on the
strength of "nothing routes to them, nothing consumes them, the documented spelling already works".
Every one of those facts is true and **none of them establishes that the rules are debris**. The
question that settles it is *when and why were they written* — and
`git log --diff-filter=A` shows this grammar was **created** with all 22 already in it (2025-09-05),
in a commit whose own subject says *"placeholder targets"*. Their content is deliberate design work:
a semver pattern carrying prerelease and build metadata, a time unit ladder down to microseconds, a
full memory unit set.

⇒ **"Unreachable" is a fact about the grammar; "dead" is a claim about intent**, and only provenance
answers the second. Each rule now carries an `UNWIRED-PENDING-REVIEW` marker in the grammar itself,
with **⛔ DO NOT DELETE** and the open question written beside it. They will be reviewed individually
**after the SystemVerilog parser ships to Nexsim** (`GRAMMAR-CERT-STATUS.4`).

Keeping them costs nothing: an unreachable rule is emitted with its definition and a by-name entry
dispatcher and **no production call site**, so it can never be invoked by a parse. The consequence
is only to this page's own scoreboard — `semantic_annotation` stays at 29 unknown and
`return_annotation` at 2, which is a family uncertified because a decision is deliberately
**deferred**, not because nobody knows why.

⛔ **`annotation` and `parenthesized` are flagged on the same terms** — a duplicate start symbol and
an unreferenced rule. `parenthesized` has *different* provenance from the 22: it was added a month
after its file, in a test-infrastructure commit, so it may be scaffolding rather than a feature
placeholder. That distinction is for the review to settle, not for a status page to assume.

⭐ **These numbers track live development, which is the point of deriving them.**
`semantic_annotation` moved `115 / 84 witnessed / 31 unknown` → `119 / 90 / 29` when
`GRAMMAR-WELLFORMED.H.16.6b` added the `map_key` rules: the total rose because the grammar grew, and
unknown fell because more rules became witnessed.

## SystemVerilog, stated precisely

Its accounting is a **union over five** entry/profile configurations
(`systemverilog_file:sv_2023`, `sv_multi_entry_root:sv_2017`, `library_text:sv_2017`,
`systemverilog_parseable_file:sv_2017`, and — since `SV-CORPUS-GRAD.3.29`, 2026-09-03 —
`cross_body:sv_2017`), not a single run. Under that union the gate reads **0 unknown**; under the
**single canonical config, 13 rules remain unknown**, and **18 rules are credited by PROOF rather
than by a generated string** (ten of them since `SV-CORPUS-GRAD.3.30`: keyword terminals no table rule
references any more, provably unreachable from the entry). Two of the thirteen are unknown *by construction*: the recognizer for
a cross's two implicit typedefs (`CrossValType` / `CrossQueueType`, IEEE 1800-2017 §19.6.1.3) is
gated on a `cross` scope that only a cross body opens, so no sample rendered from the canonical
entry can pass its gate, and the `cross_body` union entry is what witnesses it. The live tuple, held
equal to the contract by `PUBLISHED-VERSION-CURRENCY`, is in
[Grammar Well-Formedness → The live tuple](grammar-wellformedness.md#the-live-tuple).

ℹ️ *History (2026-08-23):* this page once warned that the result was not verified against the parser
in the tree, because the contract pinned one `systemverilog_parser.rs` digest and the tree held
another. The union gate now runs on every SystemVerilog release and re-stamps the contract's
identity block from its own green run (`BASELINE-IDENTITY`), so the pinned digest is the parser that
ships.

## ⛔ Correction, 2026-08-23

The first version of this page reported **`certified_and_fresh = 0/9`** with seven families as
`NO ORACLE`. **That was wrong.** It asked *"does a `*cert*contract*.json` file exist for this
family?"* — a filesystem question — when the certificate-coverage **report is** the oracle and a
tracked contract is only a pin on top of it. Five families that certify cleanly were reported as
never scored. ⇒ **ask the instrument, not the filesystem.** The table above is now produced by
running the oracle.

## ⛔ Correction, 2026-08-23 — the second one, on the same page

The fix above shipped with a defect of its own, found the same day and owned by
`GRAMMAR-CERT-STATUS.1b`: the rewrite deleted the `--check` **implementation** but left the **flag**
in the argument parser. `--check` went on being accepted, printed a fresh table to stdout and
**exited 0 without ever opening this page** — so the sentence at the top of this page,
*"refuses when the two disagree"*, described a capability that had been deleted. Four arms measured
at that commit — this page, a page with a corrupted table, a page with no derived block, and a path
that does not exist — **all exited 0 and were mutually indistinguishable.**

⇒ **deleting an implementation while leaving its flag is worse than deleting the flag too**: an
unknown-argument error would have been loud on the very next run. Now restored, with five arms
observed: in sync → `OK`; drifted → exit 1 with a unified diff naming the row; no derived block →
refuse; missing page → refuse; an empty derivation → refuse rather than compare against nothing.

## Kept in sync, mechanically

A derivation nothing re-derives is a claim that rots — which is exactly how the roster this page
replaced went stale. So `GRAMMAR-CERT-CURRENCY` (doctrine 26) holds the page to the tree, in two
tiers, because the oracle costs about a minute and a pre-commit hook may not:

| tier | when | cost | what it proves |
|---|---|---|---|
| **1** (default) | **every commit**, via `.githooks/pre-commit` | **0.27 s** | the page carries exactly one well-formed derived block; the producer's `--check` is genuinely **wired**; the published **population** equals the families that actually ship; and no input the table depends on has **moved** — by sha256, against the digests recorded when the table was last re-derived — for more than a budget of commits |
| **2** (`--oracle`) | on demand | **64.5 s** | the whole table is **re-derived and diffed** against the published block — after first proving the producer still **refuses** a page it cannot read |

```bash
bash scripts/check_grammar_certification.sh              # tier 1 — the doctrine
bash scripts/check_grammar_certification.sh --oracle     # tier 2 — re-derive and diff
bash scripts/check_grammar_certification.sh --restamp    # tier 2, then record what the table was re-derived against
bash scripts/check_grammar_certification.sh --self-test  # prove the arms fire (13/13)
```

⭐ **What "moved" means, and why it is not a commit count** (`GRAMMAR-CERT-STATUS.6`, 2026-10-05). The fourth
arm used to count commits between the page's last commit and an input's. That measures how long ago the page was
*touched*, not whether the table is stale: a re-derivation that reads identical leaves no byte to commit, so the
count kept growing and the arm twice refused a table that had just been re-derived unchanged. `--restamp` now runs
tier 2 and, when the published block equals the fresh derivation, records the sha256 of every input. Tier 1
compares digests first: an input that still has its recorded digest has not moved since the table was last
re-derived, however many commits have passed; one that differs is counted against the budget, and its remedy always
produces a line to commit. A line that was written but not staged, or one made for another block, is not evidence,
and the commit count judges alone.

**The record of re-derivations** (2026-11-19). What `--restamp` writes is one line of a record,
`docs/tasks/artifacts/grammar_cert_status/derivations.tsv`: the day, the checksum of the published table, and the
checksum of each of its inputs. One line per re-derivation, added only when something moved since the line before,
and never edited afterwards:

```text
derived      block         inputs
2026-11-18   805319dc…     scripts/report_grammar_certification.sh=6a4eb444… grammars/json.ebnf=bf1ac3ee… …
```

Tier 1 holds the tree to the last line, and refuses a commit in which an earlier line was changed or removed. Until
that day the same checksums were in a file that `--restamp` rewrote whole. A release's last step runs `--restamp`,
so each release rewrote a tracked file, which the rule that generated files stay out of Git does not allow. Taking
the file out of Git was not the answer: the check would then have judged by checksums on the machine that ran the
release and by commit count everywhere else, two verdicts for one commit. A record keeps one verdict for every copy
of the repository, and each line stays as the trace of a re-derivation that happened.

⚠️ **Stated plainly, because a gate's limits belong beside its green tick**: tier 1 is a *staleness*
argument, not a correctness proof — it inherits whatever tier 2 last established. And because
`generated/` is not tracked, a fresh clone reports the population arm as **NOT EVALUATED**, loudly,
never as a pass.

⭐ **Tier 1 tests the instrument rather than trusting it**, and that is not defensive
over-engineering — it is this page's own history. The check that keeps this table honest was once
deleted while its flag survived, and nothing noticed for a commit. Two of the thirteen self-test arms
reconstruct that exact failure from both sides.

## Re-derive it yourself

```bash
bash scripts/report_grammar_certification.sh              # human-readable
bash scripts/report_grammar_certification.sh --markdown   # the table above
bash scripts/report_grammar_certification.sh --check docs/book/src/grammar-certification-status.md
```

Exit codes follow the repository convention: **0** the published table equals a fresh derivation,
**1** it has drifted (a unified diff naming the row is printed), **2** the check could not evaluate
its subject at all — a missing page, or one carrying no derived block.
