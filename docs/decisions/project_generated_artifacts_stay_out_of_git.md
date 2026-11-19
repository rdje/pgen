---
name: project-generated-artifacts-stay-out-of-git
description: "DIRECTOR INSTRUCTION (2026-11-18, his global rule for every project, verbatim inside): generated artifacts are never Git tracked or committed; previous tracking exempts nothing; it supersedes every earlier instruction here to commit a regenerated output (book renders, census and characterization pages, caches, readings, derived indexes). Adopted by PGEN-REPO-HYGIENE-0003; the repair of what is tracked is leaf REPO-HYGIENE.3."
id: project-generated-artifacts-stay-out-of-git
topic: doctrine-and-process
title: "Generated artifacts stay out of Git: the director's global rule, adopted here"
date: 2026-11-18
evidence: "docs/tasks/REPO-HYGIENE.md leaf .3; commit PGEN-SV-CORPUS-GRAD-0523 (83eaec0da), the first made under the rule: 25 authored files committed, 46 generated files left in the working tree; docs/tasks/SV-CORPUS-GRAD.md, release block of preprocessing service 1.1.7, bullet 'Left out of the commit'"
reverify: "git ls-files 'docs/*-html/*' | wc -l; git ls-files stimuli/sv/characterization | wc -l; git ls-files docs/tasks/artifacts | grep -c '/readings_'; git status --short | wc -l"
answers:
  - "may I commit a rebuilt mdBook render, a census page, a lane table, a cache or a readings file"
  - "does a file that is already tracked stay exempt from the generated-artifacts rule"
  - "what do I do with the files a release chain re-derives"
  - "why is the working tree not clean after PGEN-SV-CORPUS-GRAD-0523"
  - "who decides whether unpublished history that holds generated files is published as it is"
  - "where does a consumer read a built parser book now that the renders are not in Git"
  - "is the table of release-chain durations a generated artifact"
  - "is an adjudication manifest or an answer key a generated artifact"
  - "how do I tell whether a tracked file is generated or written by hand"
  - "is a derived block inside a book page or a stamped identity block inside a contract a generated artifact"
  - "is a ceiling, an allow-list or a pinned sample that a rebaseline command writes a generated artifact"
tags: [generated-artifacts, git, repo-hygiene, release-ceremony, mdbook-render, director-decision]
status: current
metadata:
  node_type: memory
  type: project
  director_directive: true
  created: 2026-11-18
  owning_tree: REPO-HYGIENE
---

# Generated artifacts stay out of Git: the director's global rule, adopted here

## The rule, verbatim (the director's instruction of 2026-11-18 for every project he directs)

>
> Director instruction, 2026-11-18. Apply this rule to every project you work on.
>
> Generated artifacts must never be Git tracked, committed, or otherwise stored in
> version control. Keep authored sources, generators, build/test recipes, dependency
> declarations, hand-authored inputs, and canonical documentation. Regenerate outputs.
>
> This includes build products, caches, generated code, test and benchmark outputs,
> logs, traces, reports, diagnostic captures, generated snapshots, proof archives,
> recovery payloads, Git packs, and derived indexes. Compression, chunking, encoding,
> renaming, small size, or previous tracking does not exempt an artifact. This rule
> supersedes earlier project instructions to commit regeneratable outputs.
>
> For each project you are authorized to amend:
> - Adopt this rule in its agent instructions and canonical policy.
> - Declare generated destinations in ignore rules. Keep needed local outputs in
>   ignored repository-derived storage on the repository volume.
> - Enforce an index/staged-file artifact check in pre-commit and CI, including
>   forced additions. Review the staged diff before every commit.
> - If outputs are tracked, own and schedule the repair immediately: remove their
>   tracking, fix the producer workflow, retain recipes and required source inputs,
>   and verify regeneration. Preserve authored work and unique source data.
> - Inspect unpublished history before publishing: deleting a tracked file does not
>   remove its old blobs. Coordinate any already-published history rewrite explicitly.
> - Record concise outcomes and regeneration commands rather than bulk proof output;
>   disclose unavailable historical replay instead of manufacturing durable evidence.
>
> Do not cross repository write boundaries. An agent may adopt this rule only in the
> project it is authorized to amend. Other repositories remain read-only until their
> own authorized agent adopts it. Existing running agents need these instructions
> communicated or a new session; do not claim retroactive enforcement.

## What it supersedes in this repository

Every sentence that tells an agent to commit an output a command can write again. Known when this record was written:

- the mdBook renders under `docs/*-html/`, committed with each chapter edit (523 tracked files in 10 books; out of Git since
  `PGEN-REPO-HYGIENE-0006`: a book is read on GitHub from its Markdown source, or built with `mdbook build docs/<book>`);
- the pages and tables a release chain re-derives and commits with the release: the lanes' characterization pages and
  tables under `stimuli/sv/characterization/` (21 tracked files), the census pages under `docs/tasks/artifacts/`;
- the readings files of the evidence bundles (`readings_*.txt`, 59 tracked), caches (`store_gate_cache.tsv`), and records a
  gate stamps (`rust/test_data/grammar_quality/generated_reproducibility_v0.json`);
- the derived index `KNOWLEDGE_MAP.md`.

`generated/` was already out of Git (`COMMIT.md`).

## How it is applied until the repair is done (leaf `REPO-HYGIENE.3`)

- I add or change no generated file in a commit. The staged set is read before every commit, and the commit's file list after it.
- Through `PGEN-REPO-HYGIENE-0004` the pre-commit hook staged the Knowledge Map by itself: `PGEN-REPO-HYGIENE-0003` carries the map
  although its message says the opposite. Since `PGEN-REPO-HYGIENE-0005` the hook stages nothing and the map is untracked and ignored.
- A handoff-ready checkpoint has a clean tree: `git status` returns nothing (the director, 2026-11-19: "If they are not intended
  to be git tracked then please git ignored"). A tracked file that a chain or a script re-derived is never left modified: its
  tracking is removed and it is ignored, in the commit that would otherwise have carried it. Through `PGEN-REPO-HYGIENE-0007` I had
  left such files modified in the working tree and called the tree "not clean by design"; that was wrong.
- A record of one line per run (`svpp_ceremony_durations.tsv`) is committed: it is the concise outcome the rule asks for,
  and no command can write it again without the run.
- **The test, per file (decided 2026-11-19, `PGEN-REPO-HYGIENE-0015`): does a tracked command write its bytes?** The evidence
  is the write site, read in the script. A command writes the whole file: generated, declared in
  `scripts/check_generated_artifacts.py`, out of Git. A hand wrote the file and a command writes a block inside it: `mixed`
  (below). No command writes it: authored or an input. Bytes a hand typed or pasted are authored, whichever tool printed
  them first. A command a person runs only to adopt a value into a policy file (a ceiling lowered by a `--rebaseline`, an
  allow-list refreshed by a make target, a sample drawn once and pinned) acts as that person's hand: the adoption is the
  decision, and no gate or chain runs it. `python3 scripts/tracked_inventory.py` applies the test to every tracked file.
- **A block a command writes inside a file a hand wrote is generated content** (corrected 2026-11-19; this record said
  such a page "is canonical documentation and is committed", with no reservation). The rule exempts no artifact for its
  small size, and the canonical repository removed its embedded generated tables. 39 pages hold a `<!-- BEGIN DERIVED`
  block and 5 records hold an `identity` block a gate stamps (four contracts, and the per-frame census's record found by
  `-0034`; this line said 4 until `-0069`). Until `REPO-HYGIENE.3` item 9 moves the blocks out, such
  a file is committed with its block current, and every status report counts it as not yet compliant.
- **How a block leaves (decided 2026-11-19, `PGEN-REPO-HYGIENE-0069`).** The page keeps the block's two marker lines, with
  nothing between them; the book renders the body when it is built, through one mdBook preprocessor that every book
  registers (`scripts/mdbook_derived_blocks.py`, with a closed registry of the writers it may run). This is the canonical
  repository's practice too: its books run native preprocessors that derive their generated views at build time. A
  writer that reads only tracked files fails the build when it fails; a writer that needs a host's local outputs shows
  a notice where it cannot run. The commit hook refuses a registered block's body. The writers move one per slice, each
  with proof that the built book is unchanged; the first is the doctrine roster (`-0069`).

## The canonical text is fuller than the global rule (found 2026-11-18, after this record was first written)

The director's policy repository (`fsmgen`, read-only for this project) holds the canonical policy page
(`docs/book/src/91-generated-artifact-policy.md` there) and the reusable enforcement. Sentences it adds, each applied here:

- "An output does not become an authored input merely because a later test or replay consumes it." A baseline a gate stamps
  and then reads is an output.
- "Producers and hooks must never automatically stage their generated results."
- "Legacy tracking is noncompliance, not an exception; an adoption in progress must report that boundary explicitly."
- "Publication remains held until unpublished-history inspection and the required cleanup complete." Settled 2026-11-19
  (`project_unpublished_history_is_published_as_it_is.md`): the inspection is a tool every push runs, and the cleanup this
  repository makes is forward, in new commits. The push itself waits for the adoption's end and for the pacing rule.

`scripts/check_generated_artifacts.py` is that enforcement, copied, with this repository's output namespaces: the staged check is
doctrine `GENERATED-ARTIFACTS`; `--all-tracked` counts what is still tracked.

## Open, and the director's to settle

- **Unpublished history: DECIDED 2026-11-19, by his delegation** (`project_unpublished_history_is_published_as_it_is.md`).
  The commits not yet pushed hold generated files, as the published history does (76 % of its stored bytes). The rule
  says: "Inspect unpublished history before publishing: deleting a tracked file does not remove its old blobs." This
  repository's history is append-only by an earlier direction of his (never amend, rebase or force-push). The
  unpublished commits are published as they are; no commit is rewritten; `scripts/inspect_unpublished_history.py` reads
  what each push would publish, and `.githooks/pre-push` runs it.

## Decided 2026-11-19, by the director's delegation ("Decide for yourself")

- **The built books are published by CI, from source**, as a GitHub Pages site deployed from a build artifact, so that no built
  file enters any branch. The repository is public; the site shows nothing the Markdown source does not. Owed by `REPO-HYGIENE.3`.
- **The table of chain durations stays in Git**: one row per release ceremony, the concise outcome the policy asks to record. It
  stays one line per run.
- **An answer key is split, not kept whole**: the file where a hand-made decision is first written is a source; a value a command
  derives is an output. A file that holds both stays tracked, reported as not yet compliant, until `REPO-HYGIENE.3` splits it.
  ⛔ **Corrected the same day (`PGEN-REPO-HYGIENE-0015`): the principle stands, its example was wrong.** I had named
  `stimuli/sv/characterization/adjudication_manifest.tsv` as a file that holds decisions beside measured values. It does
  not: `stimuli/sv/adjudicate_external_corpus.py` writes every column of the three manifests on each run and reads none
  back; the decisions are first written in its source, in the suites' own keys and in three tables kept by hand
  (`stimuli/sv/adjudication_repros/MANIFEST.tsv`, `RESIDUAL_ROWS.tsv`, `characterization/refuted_dispositions.tsv`). The
  manifests are generated whole and leave Git with the other lane tables.
- A baseline a gate stamps is not kept: the canonical text classes it as an output.
