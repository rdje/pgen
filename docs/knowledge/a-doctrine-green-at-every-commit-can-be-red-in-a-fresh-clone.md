---
id: a-doctrine-green-at-every-commit-can-be-red-in-a-fresh-clone
topic: gates-and-ci
title: The commit hook runs the doctrines in the working tree, where the tools are built and the parsers generated; the hosted job runs them in a fresh checkout, so replay them in a fresh clone before a push
answers:
  - "the hosted doctrine job is red but every commit passed the hook — what differs"
  - "how do I reproduce a red memory-architecture-gate run on this machine"
  - "how do I run the doctrines the way the hosted runner does before I push"
  - "my self-test passes locally and fails in CI — it reads generated/ or a built binary"
  - "what should a check do when the tool it judges with is not built"
  - "the hosted log shows only the last lines of a failing self-test — how do I find the failing arm"
tags: [gates, ci, doctrines, hooks, push, self-test, portability, instruments]
date: 2026-12-08
status: current
evidence: >-
  "CI-PARITY-GATE-ROT.129 (PGEN-CI-PARITY-GATE-ROT-0135 and -0136). The push of f1da06079 started the hosted job
  memory-architecture-gate, which runs scripts/check_doctrines.sh in a checkout that has built and generated
  nothing: red on SV-CEREMONY-INSTRUMENTS, two instruments. (1) check_grammar_certification.sh --self-test,
  pass=20 fail=1: its population arm ran the check on the checkout's generated/, where the check rightly says
  NOT EVALUATED and exits 0, and the arm wants 1. (2) lrm_keyword_enumeration_census.py --self-test REFUSED:
  every arm derives a raw AST with rust/target/debug/ast_pipeline. Both had passed at every commit since
  2026-11-19, in the working tree. Reproduced line for line in a plain clone on the development machine, in
  under a minute. The same job was red after a push on 2026-10-19 on five instruments (leaf .121)."
reverify: "bash scripts/replay_doctrines_fresh_clone.sh f1da06079   # exit 1 with the two breach lines; on HEAD it prints FRESH-CLONE-DOCTRINES: OK"
---

**The doctrines run in two places that do not hold the same things.** The commit hook runs
`scripts/check_doctrines.sh` in the working tree: the frontend binary is built, `generated/` holds the
parsers, the corpora are checked out. The hosted job runs the same driver in a fresh checkout, where none
of that is. A check that needs one of them, and does not say so when it is absent, is green at every
commit and red at the push, and the hosted run says so after the commits are published.

**Ask first.** `bash scripts/replay_doctrines_fresh_clone.sh [COMMIT]` clones one commit under
`rust/target/`, runs the driver in the clone and prints `FRESH-CLONE-DOCTRINES: OK` or `FAILED`. It takes
about a minute. On a failure the clone and its log are kept. Git's pre-push hook runs it on every commit
a push would publish and stops the push when it fails.

**When a hosted doctrine job is red**, the hosted log is not where the cause is read: it shows the last
lines of the failing enforcer only. Run the replay on that commit, then run the failing enforcer inside
the kept clone and read its whole output. The failing arm of (1) was named there and nowhere in the
hosted log.

**Two rules keep an enforcer green in both places.**

- *A check that cannot judge says so.* Where the tool it judges with is not built, it prints `NOT
  EVALUATED`, names the tool, and exits 0: no breach, and no pass either. The driver's scope note lists
  the doctrines that name the release probe or the frontend binary when one is not built.
- *A self-test brings its own inputs.* An arm that proves a refusal builds the state that is refused. If
  it runs the check on the checkout's own `generated/` or `rust/target/`, its verdict is a fact about the
  machine. Give the check a knob for the directory and hand the arm a scratch one.

**What the replay is not.** It runs on this machine's system, shell tools and Python. A failure that
needs the hosted runner's own (a missing `rg`, the kernel's limit on one environment string, another
Python: all three met in leaf `.121`) is not seen by it.
