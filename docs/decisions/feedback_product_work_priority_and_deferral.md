---
name: feedback-product-work-priority-and-deferral
description: "STANDING DIRECTIVE (director's session directive §24, 2026-11-20): spend the session on the requested product outcome (features, defect fixes, verification through normal entry points); governance, administration, standalone artifact generation, classification and historical cleanup are secondary unless requested or required; deferred work stays deferred until it concretely blocks the product work, and then only the unblocking part is done."
metadata:
  node_type: memory
  type: feedback
id: feedback-product-work-priority-and-deferral
topic: doctrine-and-process
title: Product work first; deferred work stays deferred until it blocks
date: 2026-11-20
answers:
  - "should I keep going on a governance or cleanup lane when product work is waiting"
  - "I found a cleanup opportunity next to my change — do I do it now"
  - "when may a deferred task be reopened"
  - "a deferred item blocks my product work — how much of it do I do"
  - "is REPO-HYGIENE work product work"
  - "how is progress judged in a session"
reverify: sed -n '/## The directive/,/## How it applies/p' docs/decisions/feedback_product_work_priority_and_deferral.md
---

# Product work first; deferred work stays deferred (director, session directive §24)

**Status:** standing directive, on file 2026-11-20 (`PGEN-REPO-HYGIENE-0074`).

## The directive (the director's words)

> **Prioritize work that delivers the requested product outcome.** Spend the session on implementing features, fixing
> defects, and verifying that the result works through its normal entry points. Include the investigation,
> integration, and validation needed to complete that work correctly.
>
> Treat governance, administration, standalone artifact generation, classification, historical cleanup, and similar
> maintenance as secondary unless the user explicitly requests them as deliverables or they are required to complete
> the current work. When you discover secondary work, continue with the product task if you can make meaningful
> progress.
>
> **Keep deferred work deferred.** Rediscovering an issue, touching a nearby file, or finding a convenient opportunity
> to clean it up does not change its priority. Reopen it only when it becomes a concrete blocker to implementing,
> integrating, or verifying the current product work, or when the user explicitly reprioritizes it.
>
> When deferred work becomes a blocker, identify what it prevents, address only the portion necessary to unblock the
> current task, and return to the product work immediately. Leave the remaining cleanup deferred.
>
> Apply this rule within the user's explicit instructions and any binding project requirements. Judge progress by the
> product behavior delivered and verified.

## How it applies here

- **The product work** is the parsers: the SystemVerilog release lane (`SV-CORPUS-GRAD`) first, under the lane lock in
  `MEMORY.md`, then the other families' feature and defect leaves.
- **Secondary, deferred:** `REPO-HYGIENE.3`'s remaining items (taking the last generated blocks and stamped records out
  of Git, the books site's record for the host-only status blocks), `REPO-HYGIENE.4` and `.5`, and the governance leaves
  routed beside them. Each stays owned and scheduled in its leaf, with what would reopen it.
- **Not relaxed:** binding project requirements still bind, among them the director's rule that no generated artifact is
  ever committed (the commit hook enforces it on every commit) and the defect-ownership rule (a defect found is logged
  and owned; its fix is scheduled by its impact on the product).
- **Reopening:** when a deferred item blocks the product task, say what it blocks, do only the unblocking part, return.

Related: [[feedback-answer-your-own-technical-questions]] (sequencing is the engineer's call),
[[feedback_small_checks_per_slice_full_verification_after_feature_completion]] (§22).
