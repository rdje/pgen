# Status and Distance to `Done`

**One question, answered by measurement: how far is this parser from `Done`, and how much of the
corpus passes today?**

A status label — `Mostly Done`, `In Progress` — says where a family sits on a ladder. It does not
say how far it still has to climb, and a reader who only sees the label has no way to tell whether
the remaining work is a week or a year. This page publishes the **distance** behind the label.

> This page is **DERIVED BY MEASUREMENT**. The block below is produced by
> [`scripts/report_family_status.sh`](../../../scripts/report_family_status.sh), which reads the
> done-bar audit and the corpus census rather than any hand-maintained note. It is not kept in the
> page: the page's source holds the block's two marker lines, and the block is rendered each time
> this book is built (`systemverilog --markdown`). Where the family's corpus outputs are absent (a
> checkout that has not run the corpus), the built page shows a notice in its place. `--check
> docs/systemverilog_parser_book/src/status-and-distance.md` holds the block empty in the source and
> renderable. Every field, and the producer that answers it, is declared in
> `rust/test_data/grammar_quality/family_status_block_v0.json`.

## The three-leg bar, and what it takes to clear it

`Done` here is not a feeling about maturity. It is a three-leg bar, defined in the main book's
[Quality and Closure Model](../../book/src/quality-and-closure-model.md) and audited by
`scripts/audit_done_bar.sh`:

1. **Stimuli-generator proof** — the family's own generated samples close the loop with zero
   residual actionable-target debt.
2. **All our gates** — every gate covering the family is green *now* and is actually invoked by
   something. A gate nothing invokes is indistinguishable from a gate that does not exist.
3. **All the external test corpus, passing** — and a *triage* gate is not a conformance gate, a
   characterization is not a pass, and the **absence** of a corpus is an unmet leg, never an
   inapplicable one.

## Where SystemVerilog stands

<!-- BEGIN DERIVED: scripts/report_family_status.sh systemverilog --markdown -->
<!-- END DERIVED -->

## How to read the corpus table honestly

The denominator is every row of the SystemVerilog corpus adjudication manifests — not the subset
that happens to have been looked at. That choice is deliberate and it is the whole point of the
`SV-CORPUS-DENOMINATOR` doctrine: a defect count published without its denominator is not a claim
about the corpus. A row carrying **no verdict** is not evidence of correctness; it is not evidence
of anything, and *unknown* and *clean* are different words.

The **dark** rows are the sharpest edge in the table: the parse failed, and the row's deferral
reason is why nobody has looked at it since. Every one of them is a question the project has not
yet asked.

**What leg 3 actually demands of these rows.** The table above is the **raw lane** — every file
parsed on its own bytes. The bar's assertion does not stop there, and since `DONE-BAR.3f`
(2026-10-08) it could not honestly: three classes of no-verdict row are not parser gaps at all.

- A **chained** row (a multi-file design, `deferred:chained_only`) is deferred by the raw lane *by
  design* and read under the preprocess→parse pipeline's re-adjudication
  (`stimuli/sv/characterization/pipeline_readjudication.tsv`, the lane
  [the pipeline chapter](preprocess-parse-pipeline.md) describes). The assertion reads it there —
  and counts it adjudicated only when the **key** expects the file must-accept *as part of its unit*
  (`expected = chained_must_accept`: a design corpus's file by the suite convention, or since
  `SV-CORPUS-GRAD.57` a Surelog multi-source unit whose committed golden log completes clean and whose
  driver names the file). A chained row the pipeline accepts with **no per-file expectation** stays
  burnable: an accept is not a verdict until something independent of the parser expected it.
- A **permanently unadjudicable** row — a `$readmemh` memory image, a Verilog-AMS file, a test whose
  own suite marks the verdict implementation-dependent, a construct the upstream runner skips — can
  never carry a verdict about SystemVerilog, and the project said so in
  `SV-CORPUS-GRAD.13f`: each class states its argument and is held under a recorded ceiling the
  instruments refuse to exceed. The assertion names and counts these rows; it does not demand them,
  and it never relabels them as a pass — they stay in the table above as no-verdict rows.
- Everything else with no verdict is **burnable**: a row the project still owes a verdict.

Before `.3f` the assertion was *zero no-verdict rows on the raw lane*, which demanded a verdict for
the first two classes too — a bar no parser could meet. The counts under this reading are the
*Under the reading leg 3 asserts* table inside the derived block above (`DONE-BAR.3g`): per lane,
adjudicated + permanently unadjudicable + **still awaiting a verdict** = the denominator, with the
unexplained and bar counts and `full_pass` itself. They are derived on every render from the
register's canonical assertion (`stimuli/sv/corpus_conformance_compare.py --assert-canonical …`), the
same command the done-bar audit evaluates, and cross-checked against the tuple *under the pipeline*
that `bash scripts/check_sv_corpus_denominator.sh` prints — so the book, the audit and the
denominator doctrine cannot disagree about this reading.

## How this page stays true

- One producer emits both renderings — the brief form reported in the engineer's completion
  messages and the thorough block above — so the two cannot tell different stories.
- `--check` re-derives the block and diffs it against what is published here, refusing on any
  difference. Republishing is the only way to change a number on this page.
- The block is derived **without this machine's gate artifacts**. Legs 1 and the *green-now* half
  of leg 2 rest on gate artifacts under `rust/target/`, which is never tracked, so publishing this
  machine's reading of them would make the check fail on a fresh clone. Run
  `bash scripts/audit_done_bar.sh` to see what the gate artifacts in *your* tree say.
- The corpus table and the reading leg 3 asserts are read from the corpus run's **canonical outputs**:
  the verdict-coverage tables (`docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/`) and the
  answer-key manifests (`stimuli/sv/characterization/adjudication_manifest*.tsv`). A *canonical output* is a file the corpus run writes again at one fixed path: Git does not
  hold it (a generated file is never tracked; until 2026-11-19 these files were, and the tools
  called them *tracked*). On a checkout that does not have them the producer says `NOT EVALUATED`
  for this family and compares nothing. It never publishes another block in their absence.

## Why this page publishes no "release distance"

Until `1.0.252` this page ended with a derived *release distance* — `items = legs_unmet + bar_rows + open_leaves`, with a
trailing-rate ETA. It was retired in `1.0.253` (`SV-CORPUS-GRAD.55`) on the director's ruling of 2026-10-10 that **a wrong
distance is worse than reporting nothing**: the number had read 10 → 20 in two days while the parser got no further from
`Done`, because its open-leaf census had stopped under-counting, and the sum added a done-bar leg, a corpus row and a
tracker leaf as if they were one unit. The three-leg bar above is the only distance this book publishes — each leg a
defined, measured condition — and the corpus table says how many rows still await a verdict.
