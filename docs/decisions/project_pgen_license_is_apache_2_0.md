---
name: project-pgen-license-is-apache-2-0
description: "DECIDED by the director 2026-12-18: PGEN's own work is licensed under the Apache License 2.0 (SPDX Apache-2.0) in every crate. The files had disagreed: LICENSE and README.md said Apache 2.0 since the first commit, rust/Cargo.toml said MIT, four manifests said nothing. Enforced by the LICENSE-AGREEMENT doctrine; each published crate carries the license text (PARSER-PUBLISH .2)."
id: project-pgen-license-is-apache-2-0
topic: direction
title: "PGEN is licensed under Apache-2.0, in every crate (the director, 2026-12-18)"
date: 2026-12-18
evidence: "docs/tasks/PARSER-PUBLISH.md decision 4; scripts/check_license_agreement.py (doctrine LICENSE-AGREEMENT), red on the tree before the change: the five manifests named, LICENSE and README.md held"
reverify: "python3 scripts/check_license_agreement.py; git ls-files '*Cargo.toml' | xargs grep -n '^license'; head -3 LICENSE"
answers:
  - "what license is PGEN under"
  - "which license applies to the pgen crate a consumer links"
  - "may a crate of this repository declare MIT, or MIT OR Apache-2.0"
  - "why did rust/Cargo.toml say MIT while LICENSE is Apache 2.0"
  - "what must a new parser crate declare as its license"
  - "does a published PGEN crate carry the license text"
tags: [license, parser-publish, crates, director-decision, gramorph]
status: current
metadata:
  node_type: memory
  type: project
  director_directive: true
  created: 2026-12-18
  owning_tree: PARSER-PUBLISH
---

# PGEN is licensed under Apache-2.0, in every crate

## The decision

**The director, 2026-12-18, verbatim:** *"Let's apply your recommendation and let's GRAMORPH know."*

The recommendation it applies was asked as: *"Which license should PGEN's crates carry: Apache-2.0 everywhere (my
recommendation), MIT OR Apache-2.0, or MIT?"* So PGEN's own work is licensed under the Apache License, Version 2.0, and
every crate of the repository declares it with the SPDX identifier `Apache-2.0`.

## What the files said before it (read 2026-12-18)

| Where | What it said | Since |
|---|---|---|
| `LICENSE` | the full text of the Apache License 2.0 | the first commit, `2295bdfc0` (2025-08-28) |
| `README.md` | "Apache-2.0, see `LICENSE`" | — |
| `rust/Cargo.toml` (crate `pgen`) | `license = "MIT"` | `2baa468f0` (2025-09-02) |
| `rtl_const_expr`, `rtl_frontend`, `tools/generators`, `test_parsers/json_test` | no license field | — |

No record said which one controls. The question came from GRAMORPH, which links the `pgen` crate and asked which license
applies to it (mail `msg_01a288568b3375f1a6b6821ef557a6fb`). The MIT line probably came with the manifest's first form, five
days after the license text. Nothing records an intent, so that origin is a guess.

## What it means

- `LICENSE` and `README.md` are unchanged; they already said it.
- Every tracked `Cargo.toml` with a `[package]` table declares `license = "Apache-2.0"`, never a `license-file`, never another
  identifier. A new crate, one per parser under `PARSER-PUBLISH`, declares it from its first commit.
- Third-party material keeps its own license: the submodules under `stimuli/` and the vendored corpora (whose licenses
  `regex_corpus_bundle/manifests/licenses.json` records) are not PGEN's work, and this decision does not relicense them.
- A published crate carries the license text. `LICENSE`'s section 4(a): *"You must give any other recipients of the Work or
  Derivative Works a copy of this License"*. The package of a crate holds the files of its own directory, and the text sits
  at the repository's root: `cargo package --list --allow-dirty --offline` in `rtl_const_expr/` (2026-12-18, before the change)
  listed `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig` and `src/lib.rs`, no `LICENSE`, and warned that
  the manifest has no license. How each crate's package carries a copy is decided in the packaging pipeline, `PARSER-PUBLISH`
  leaf `.2`.

## How it is held

The doctrine `LICENSE-AGREEMENT` (`scripts/check_license_agreement.py`, on every commit and in CI) reads the index. It
requires that `LICENSE` opens with the title of the Apache License 2.0, that `README.md` names `Apache-2.0`, and that every
tracked manifest with a `[package]` table outside the vendored trees declares `license = "Apache-2.0"`. On the tree before the
change it named exactly the five manifests of the table above, and passed `LICENSE` and `README.md`.

## Who was told

GRAMORPH, by ReasonBraid mail the day of the decision (`msg_01a288dfd6c977d19f00754c54a4d0c6`, 12:18); it had been told to treat the question as open until then. RGX and
Nexsim are told with the commit that changes the manifests.
