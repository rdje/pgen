---
id: an-export-inside-the-working-tree-answers-git-for-the-live-repository
topic: gates-and-ci
title: A copy of the tracked files made under the repository's own working tree is not a checkout — git run inside it finds the enclosing repository, so HEAD is the live one and a relative listing is empty
answers:
  - "can I commit while the CI mirror is running"
  - "what does a running CI mirror read from the working tree"
  - "why does git ls-files return nothing inside the mirror's export"
  - "does a commit made during a mirror run change what the mirror verified"
  - "is the mirror's export the same thing as the checkout a hosted runner gets"
tags: [ci-mirror, export, git, parity, process]
date: 2026-11-12
provenance: CI-PARITY-GATE-ROT.125 run 14 and .126 (PGEN-CI-PARITY-GATE-ROT-0131)
reverify: "grep -cE 'git init|GIT_DIR|GIT_CEILING_DIRECTORIES|GIT_WORK_TREE' rust/scripts/ci_workflow_local_gate.sh   # 0 while CI-PARITY-GATE-ROT.126 is open"
---

# An export inside the working tree answers `git` for the live repository

**What happened.** The full CI mirror was six hours into nothing I could help. I wanted to commit documents beside
it, so I read its script to learn what a running mirror reads from the working tree. The answer was short: after the
copy and the audits, one workflow file as each job starts, and `rust/src/lib.rs` and `rust/build.rs` before the first
job. I narrowed "no commit while a mirror runs" to "no commit under those paths" and made four commits.

I had asked what the script reads. I had not asked what `git` answers for the gates it launches. The export is a
directory under `rust/target`, inside the repository's working tree, with no `.git` of its own. A `git` command run
there walks up and finds the live repository: `HEAD` is the last commit made, the history is the live one, a listing
of tracked files relative to the export is empty, and `git diff --quiet` of a relative path is always quiet.

After the run I read every `git` call a gate script can reach. Each asks either whether a stamped commit is an
ancestor of `HEAD`, or about a grammar, a generator source or the scratch slot. Appended commits cannot change the
first, and my four commits touched none of the second. The verdict stood. It stood by the content of those commits,
not by the rule I had written.

**The rule.**

- A question about isolation has two halves: what the tool reads, and what the things it launches can ask. A script
  read end to end answers the first half only.
- A directory is a checkout because it has its own `.git`. A copy placed under another repository's working tree
  belongs, for `git`, to that repository.
- While a mirror replays: no commit. Edits to documents in the working tree are fine. This holds until
  `CI-PARITY-GATE-ROT.126` gives the export a boundary.
- When a narrowed rule is tested only by nothing going wrong, test it by reading afterwards, and say which of the two
  it was.

**How to check.** From any directory under `rust/target`: `git rev-parse --show-toplevel` prints the repository's
root, and `git ls-files | wc -l` prints 0. The census of gate scripts that call `git` is in `CI-PARITY-GATE-ROT.126`.
