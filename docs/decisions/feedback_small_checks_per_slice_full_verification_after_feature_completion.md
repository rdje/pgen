---
name: feedback_small_checks_per_slice_full_verification_after_feature_completion
description: "STANDING DIRECTIVE (director's session directive §22, 2026-11-05) — after each slice run only the smallest meaningful check of the changed behaviour; no full CI, broad regression suite, exhaustive audit or verification matrix between implementation slices; deferred verification is tracked in its own task and activated only after the agreed feature set is implemented; commit-integrity checks and post-push CI monitoring stay mandatory. It supersedes the earlier requirements for broad local verification after every slice."
metadata:
  node_type: memory
  type: feedback
---

# Small checks per slice, full verification after feature completion (director, session directive §22)

**Status:** standing directive, first on file 2026-11-05 (`PGEN-OPS-MEMSAFE-0029`). The owning deferred-verification task
is `CI-PARITY-GATE-ROT.125`.

## The directive (the director's words)

> Prioritize implementing the agreed feature set. Apply these rules:
>
> 1. After each slice, run only the smallest meaningful check of the changed behavior and directly affected functionality.
> 2. Fix failures exposed by that check, update the task tree and relevant documentation, commit, then continue immediately to the next slice.
> 3. Do not run full CI, broad regression suites, exhaustive audits, or verification matrices between implementation slices. Do not expand a focused check into a verification campaign.
> 4. Track deferred verification in a separate task-tree task. Activate it only after the agreed feature set is implemented.
> 5. Clearly distinguish implemented with focused checks passing from fully verified. Never imply that deferred verification has passed.
> 6. Preserve mandatory commit-integrity checks and post-push CI monitoring. This doctrine supersedes earlier requirements for broad local verification after every slice.

## How it reads against the standing rules already on file

- **Superseded:** the rule in `MEMORY.md` and `SV-CORPUS-GRAD.13c.2v.22` that a grammar or contract release runs
  `ci_workflow_local_gate` as part of the release. The mirror now runs before a push (directive §16 and
  [feedback_push_pacing.md](feedback_push_pacing.md), unchanged) and when `CI-PARITY-GATE-ROT.125` activates.
- **Unchanged — a commit-integrity check, not a verification campaign:** `scripts/check_doctrines.sh` through the
  pre-commit hook, and whatever a doctrine in it refuses a commit without. A grammar release still re-keys the identity
  carriers those doctrines hold (`GRAMMAR-CERT-CURRENCY`, `PIPELINE-LANE-CURRENCY`, `BASELINE-IDENTITY`,
  `SV-CONTRACT-CURRENCY`, `PARSER-BOOK-LOCKSTEP`, …), because the commit cannot land otherwise.
- **Reporting:** a slice's status says "implemented, focused checks passing" until `CI-PARITY-GATE-ROT.125` has run. A
  green focused check is never reported as a verified release.

## Why it matters here

A full mirror costs about 6 h on the 24 GB host and the 1.0.10 ceremony ran 8–9 h of sequential heavy chains beside it.
The doctrine moves the mirror's cost to where a red can no longer interrupt feature delivery, and keeps what the commit
itself must prove.
