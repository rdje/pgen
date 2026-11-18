---
name: project-generated-artifacts-stay-out-of-git
description: "DIRECTOR INSTRUCTION (2026-11-18, his global rule for every project, verbatim inside): generated artifacts are never Git tracked or committed; previous tracking exempts nothing; it supersedes every earlier instruction here to commit a regenerated output (book renders, census and characterization pages, caches, readings, derived indexes). Adopted by PGEN-REPO-HYGIENE-0003; the repair of what is tracked is leaf REPO-HYGIENE.3."
id: project-generated-artifacts-stay-out-of-git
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

- the mdBook renders under `docs/*-html/`, committed with each chapter edit (523 tracked files in 10 books);
- the pages and tables a release chain re-derives and commits with the release: the lanes' characterization pages and
  tables under `stimuli/sv/characterization/` (21 tracked files), the census pages under `docs/tasks/artifacts/`;
- the readings files of the evidence bundles (`readings_*.txt`, 59 tracked), caches (`store_gate_cache.tsv`), and records a
  gate stamps (`rust/test_data/grammar_quality/generated_reproducibility_v0.json`);
- the derived index `KNOWLEDGE_MAP.md`.

`generated/` was already out of Git (`COMMIT.md`).

## How it is applied until the repair is done (leaf `REPO-HYGIENE.3`)

- I add or change no generated file in a commit. The staged set is read before every commit, and the commit's file list after it.
- One exception until its class is repaired: `.githooks/pre-commit` regenerates the Knowledge Map and stages it by itself, so a commit
  that changes a decision record carries the map. It did in `PGEN-REPO-HYGIENE-0003`, whose message says the opposite (corrected in the
  leaf by `PGEN-REPO-HYGIENE-0004`). The Knowledge Map is the first class `REPO-HYGIENE.3` repairs.
- A file a chain or a script re-derives stays in the working tree. The working tree is therefore not clean between
  commits, and a status report says so with the count.
- An authored page that holds a derived block (a status page, a book chapter with a table a script splices) is canonical
  documentation and is committed. So is a record of one line per run (`svpp_ceremony_durations.tsv`): it is the concise
  outcome the rule asks for, and no command can write it again without the run.
- What I counted as generated: a file a command writes whole from tracked inputs or from a run.

## Open, and the director's to settle

- **Unpublished history.** The commits not yet pushed hold generated files, as the published history does. The rule says:
  "Inspect unpublished history before publishing: deleting a tracked file does not remove its old blobs." This
  repository's history is append-only by an earlier direction of his (never amend, rebase or force-push). Before the next
  push he decides whether the unpublished commits are published as they are.
- **Three classes I kept and want confirmed**: a baseline a gate stamps and then reads (a pinned identity, a golden
  shape); the durations table; an adjudicated answer key that a script writes from hand-made decisions.
