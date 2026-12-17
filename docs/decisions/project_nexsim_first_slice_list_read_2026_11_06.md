---
name: project-nexsim-first-slice-list-read-2026-11-06
description: "Nexsim's own list of what it needs from PGEN (PGD-01..13, last updated 2026-03-22) says the first SV slice does not need corpus sign-off and lists a bundle export and a named subset as blocking; no PGEN tree owned them on 2026-11-06. The director: Nexsim is on hold, the list may be stale, carry on. Re-read at the SV release."
id: project-nexsim-first-slice-list-read-2026-11-06
topic: direction
title: "Nexsim's first-slice list, read 2026-11-06: not owned in PGEN, possibly stale, re-read at the SV release"
date: 2026-11-06
evidence: "read-only: ../nexsim/docs/interfaces/PGEN_NEXSIM_FRONTEND_DELIVERABLES.md (last updated 2026-03-22); owner leaf SV-CORPUS-GRAD.13c.2v.24 (PGEN-SV-CORPUS-GRAD-0479)"
reverify: "read ../nexsim/docs/interfaces/PGEN_NEXSIM_FRONTEND_DELIVERABLES.md without writing there; grep -rl ParserCompilationBundle rust/src docs/contracts docs/book"
answers:
  - "what does Nexsim need from PGEN for its first SystemVerilog slice"
  - "does the first Nexsim slice need the SV corpus sign-off"
  - "who owns ParserCompilationBundle or PGD-05 and PGD-07 in PGEN"
  - "did the director change the plan when told about the Nexsim list"
tags: [nexsim, systemverilog, vhdl, downstream, director-decision, parked]
status: current
metadata:
  node_type: memory
  type: project
  director_directive: true
  created: 2026-11-06
  owning_tree: SV-CORPUS-GRAD
  owning_leaf: SV-CORPUS-GRAD.13c.2v.24
---

**The question came from the director (2026-11-06), verbatim:** *"You are focusing on the SVPP parser, that's perfect, but what about the other ones, like the SV parser, the VHDL parser, the regex parser, ... What happened to those. For example, NEXSIM project, is blocked on the SV and VHDL parsers."*

**What the list says.** `../nexsim/docs/interfaces/PGEN_NEXSIM_FRONTEND_DELIVERABLES.md`, last updated 2026-03-22, read only:
- The first parser-backed SV slice does not need exhaustive closure or full external-corpus sign-off.
- VHDL (`PGD-12`) does not block that slice.
- It lists as blocking, among others, `PGD-05` (a versioned `ParserCompilationBundle` export) and `PGD-07` (a named first subset).

**What PGEN held on 2026-11-06, before this record.**
- `ParserCompilationBundle` had no hit in `rust/src`, `docs/tasks`, `docs/contracts`, `docs/book`, `docs/decisions` or `MEMORY.md`.
- `PGD-0` and the document's name had no hit in any task tree, only two 2026-03-22 mentions of the document in `CHANGES.md` and `DEVELOPMENT_NOTES.md`.
- On the Nexsim side, `nexsim-parser-bridge` is a 57-byte placeholder, its roadmap marks the track blocked on PGEN, and its last commit was 2026-07-25.

**Why it matters.** The lane lock (director, 2026-08-08) drives SV toward the corpus bar, which is higher than this list asks for. Reaching that bar would not by itself deliver what the list calls blocking.

**Not established.**
- Whether the March list is still what Nexsim needs.
- Whether the bundle was dropped: `docs/tasks/SV-SPEED.md` says Nexsim's front end ends at the AST, but no decision record says so.
- Whether `PGD-01` to `PGD-04` still read as the list says. They were not audited.

**⛔ The director's answer (2026-11-06), verbatim:** *"NEXSIM is on hold for months now, so the March list could be stale. Since you are saying SVPP is part of the SV parser work please continue and sorry for the misunderstanding and the interruption. Please continue, as if I said nothing."*

**So the plan did not change.** SV and SVPP stay the lane, and nothing was opened to build against the list.

**Re-read on 2026-12-17 with Nexsim itself:** `project_nexsim_answers_2026_12_17.md` holds its answers, and that card is the current one.

**How to apply.** Do not re-raise this as a question or reorder work on it. Leaf `SV-CORPUS-GRAD.13c.2v.24` re-reads the list when the SV release is prepared or Nexsim comes off hold, whichever is first. Nexsim is read-only from this repository.
