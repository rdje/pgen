# Welcome

This book is the live, public documentation surface for PGEN.

PGEN is a production-focused parser and stimuli generation platform built around EBNF-driven parser generation, AST shaping through return annotations, semantic steering, deterministic quality gates, and cross-family proof surfaces. The goal of this book is to make that platform learnable in layers:

1. understand what PGEN is and how to use it,
2. learn the user-facing commands, contracts, and parser families,
3. dive into the stimuli, coverage, and quality model,
4. move into the Rust architecture and operational rules used to evolve the system.

This book is intentionally a live document. As PGEN evolves, its chapters, sections, and learning path are expected to evolve too. The book is not meant to freeze the project; it is meant to make the project understandable, transparent, and externally legible while it changes.

## License

PGEN is licensed under the **Apache License, Version 2.0** (SPDX identifier `Apache-2.0`): the file `LICENSE` at the
root of the repository holds the text, and every crate of the repository declares `license = "Apache-2.0"` in its
`Cargo.toml`. The director decided it on 2026-12-18 (`docs/decisions/project_pgen_license_is_apache_2_0.md`), when a
consumer asked which license controls: `LICENSE` had said Apache 2.0 since the first commit, while the `pgen` crate's
manifest said MIT and four other manifests said nothing. The doctrine `LICENSE-AGREEMENT` (see
[The Enforced Doctrines](the-enforced-doctrines.md)) refuses a commit in which they disagree again. Material the repository
takes from other projects keeps its own license: the submodules under `stimuli/` (the test corpora of other tools) and
the regex corpora under `regex_corpus_bundle/third_party/`, whose licenses `regex_corpus_bundle/manifests/licenses.json`
records.

## What This Book Covers

- the documentation model that explains how the public book, deep reference docs, and continuity docs fit together,
- the mental model of the platform,
- the main CLI and workflow surfaces,
- the annotation system and why it is core to the platform,
- the embedding and downstream integration model,
- the currently relevant parser families,
- the roadmap and live-status model used to steer and evaluate the project,
- the quality and closure doctrine that explains how PGEN decides what is really done,
- the stimuli-generation and proof doctrine,
- downstream contracts and support expectations,
- architecture and implementation guidance for contributors,
- operational governance for sessions, commits, and release-quality work.

## What Remains Outside The Book

Some documents are still best treated as internal continuity sources rather than public book chapters:

- `CHANGES.md`
- `DEVELOPMENT_NOTES.md`
- `docs/book/src/roadmap-and-live-status.md`
- `MEMORY.md`

Those files remain authoritative for live progress, continuity, and recent implementation waves inside the repository workflow. They are not the primary outward-facing documentation surface; the book is.

The next chapter, `Documentation Model`, explains that split directly.
