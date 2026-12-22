# MEMORY-ARCH: Durable Agent Memory Architecture Adoption

## Metadata

- Tree ID: `MEMORY-ARCH`
- Status: `done` (adoption CLOSED 2026-06-02; re-opened 2026-08-09 for `.6`, closed same day —
  layer-A headroom restored 99.2 % → 69.2 % full by DEMOTION, cap unchanged)
- Roadmap lane: `Cross-cutting infrastructure — durable, harness-agnostic agent memory + enforcement`
- Created: `2026-06-02`
- Owner: repo-local workflow

## Goal

Adopt the portable, harness-agnostic **Durable Agent Memory Architecture**
standard in pgen so agent memory survives session loss, app/machine crash, a
switch of AI model, and a switch of harness (Claude Code → Codex → Cursor → …),
and is **hard to ignore** (mechanical enforcement). Source standard:
`/Users/richarddje/Documents/github/specforge/MEMORY_ARCHITECTURE.md` (408 lines,
project-agnostic, copy-as-is). Adapt only the documented knobs to pgen's
conventions (commit-msg scheme `PGEN-<FAMILY>-<NNNN>` / `<TREE>-Slice-N`,
`docs/tasks/` as the task-tree dir, `COMMIT.md` as the commit-workflow doc).

Director decisions (2026-06-02):
- Sequencing: AFTER the SV-EXH-PROOF `.7.2` reach campaign reached its logged
  checkpoint (done — see SV-EXH-PROOF `.7.2 CAMPAIGN SUMMARY`).
- Enforcement: FULL (E1 bootstrap pointers · E2 self-check · E3 git hooks · E4 CI).
- Resume pointer: REPLACE the stale 1.37 MB tracked root `MEMORY.md` with the
  bounded ≤~50-line pointer (history stays in git); make it canonical.
- Migration: MIGRATE ALL durable `~/.claude` records into tracked
  `docs/decisions/` now (full untracked-memory exposure closure).

## Non-Goals

- Not replacing the existing task-tree system (layer B) — pgen already has it
  (31 trees + `docs/TASK_TREE.md` + `docs/TASK_TREE_README.md`); this composes
  AROUND it (adds layers A/C/D-discipline + enforcement).
- Not replacing `COMMIT.md` / `LIVE_ACHIEVEMENT_STATUS.md` — the standard must
  COMPOSE with them. The commit-msg hook regex must accept pgen's EXISTING commit
  style (verify against real subjects before activating, so normal work is never
  blocked).
- Not deleting historical `MEMORY.md` content — git already preserves it; we stop
  carrying it forward.

## Context / why now

Factual gap assessment (2026-06-02): pgen is STRONG on layer B (task-trees) and D
(git + `CHANGES.md`), but: layer A is split-brain (stale 1.37 MB tracked root
`MEMORY.md` + the live ~53-line one in untracked `~/.claude`); layer C
(`docs/decisions/`) is MISSING — all durable feedback/decisions (incl. this
session's, e.g. the no-guess discipline born from the `.7.2.10` regression) live
ONLY in `~/.claude` (untracked, harness-local, lost on tool/machine switch);
E1–E4 enforcement absent. The exposure: everything called "memory" this campaign
sits in `~/.claude` and would not survive a machine loss or harness switch.

## Acceptance Criteria

- `MEMORY_ARCHITECTURE.md` at repo root; `README.md` doc-map points at it.
- `docs/decisions/` (layer C) with INDEX; ALL durable `~/.claude` records migrated
  to dated ADR records.
- Root `MEMORY.md` is the bounded ≤~50-line resume pointer (overwrite-only).
- Enforcement: `scripts/check_memory_architecture.sh` (E2) + `.githooks/`
  pre-commit + commit-msg (E3, `core.hooksPath`) + CI step (E4) + bootstrap
  pointers `AGENTS.md`/`CLAUDE.md`/`.cursorrules`/`.github/copilot-instructions.md`
  (E1) — commit-msg regex VERIFIED to accept pgen's existing subjects.
- Gates demonstrably bite (a bad subject rejected, an over-cap MEMORY.md fails the
  check) + live-docs sync; tree closed through `COMMIT.md`.

## Task Tree

- ID: `MEMORY-ARCH`
  Status: `done` (CLOSED 2026-06-02; `PGEN-MEMORY-ARCH-0001..0006`; `.6` 2026-08-09 and `.7` 2026-09-03 opened AND closed as headroom demotions, `-0007`/`-0008`) — all leaves done; layers A/B/C/D + enforcement E1–E4 in place, gates proven to bite, untracked-memory exposure closed.
  Goal: `Adopt the durable memory architecture standard in pgen (full enforcement), composing with the existing task-tree + COMMIT.md systems.`
  Children: `MEMORY-ARCH.1 .. .5` (adoption, done) + `.6` (headroom demotion 2026-08-09, done) + `.7` (headroom demotion 2026-09-03, done)

- ID: `MEMORY-ARCH.6`
  Status: `done` (`PGEN-MEMORY-ARCH-0007`, opened AND closed 2026-08-09; routed from `SV-CORPUS-GRAD.3.23`)
  Goal: `Restore working HEADROOM under the layer-A BYTE cap by DEMOTING content to layers B/C — never by raising the cap.`
  Context: `MEASURED at that commit: MEMORY.md = 7 114 of 7 168 bytes = 99.2 % full, 54 bytes spare, on 38 of 50 permitted lines. So the LINE cap is not the binding constraint and never will be — the file is bound entirely on bytes, exactly the asymmetry MEMORY_ARCHITECTURE.md §6 warns about ("neither cap may be the soft one that absorbs all the growth"). The routine next_action rewrite that every leaf performs is ~300-500 bytes; it therefore has roughly a 1-in-1 chance of BLOCKING THE NEXT COMMIT at the pre-commit hook, and the tempting fix at that moment — under commit pressure, with the work already done — is the one thing the doctrine names as the failure restated as a policy: raise the cap. This leaf exists so that decision is made calmly, in advance, and as a demotion.`
  Acceptance: `MEMORY.md back under ~85 % of the byte cap (>= ~1 000 bytes spare) with NO cap change and NO pointer lost: every demoted fact reachable from what remains, via docs/tasks/ (B) or docs/decisions/ (C). Candidates, largest-first and all measurable with `awk '{print length, NR}' MEMORY.md | sort -rn | head`: the standing-tripwires line (7 tripwires inlined, each already owned by a named leaf that could carry it), the North-star block (11 pointer lines whose targets are authoritative layer-C records), and the flow-health line. ⛔ The DERIVED-state banner and the DERIVED fields it protects are NOT candidates — they are what stops the file re-accreting.`
  Verification: `done — DEMOTED, cap UNCHANGED at 7 168 bytes. MEMORY.md 7 156 -> 4 961 bytes (99.8 % -> 69.2 % full; spare 12 -> 2 207 bytes) and 38 -> 29 of 50 lines. Two layer-C records created and INDEXED: docs/decisions/project_north_star.md (the 2 273-byte curated-constraints block) and docs/decisions/project_standing_tripwires.md (the 985-byte, 8-entry trap list). NO POINTER LOST, and that is MEASURED rather than asserted: a diff of the pre-change MEMORY.md against {new MEMORY.md + both records} finds 19/19 wiki-links and 23/23 leaf ids still reachable, 0 lost. scripts/check_memory_architecture.sh green (index<->record sync included); all 17 doctrines PASS. BY-PRODUCT, and the better half of the leaf: both blocks are now RETRIEVABLE BY QUESTION for the first time -- they carry answers: front-matter and are in the Knowledge Map (74 -> 76 facts), whereas in layer A they were reachable only by reading layer A. A demotion that also makes the content findable is strictly better than the state it replaced, which is why the doctrine says demote rather than raise.`
  Commit: `done — PGEN-MEMORY-ARCH-0007`

- ID: `MEMORY-ARCH.7`
  Status: `done` (`PGEN-MEMORY-ARCH-0008`, opened AND closed 2026-09-03; the second time `.6`'s shape recurred)
  Goal: `Restore working HEADROOM under the layer-A BYTE cap by DEMOTING content to layer C — never by raising the cap.`
  Context: `MEASURED: MEMORY.md = 32 693 of 32 768 bytes (99.8 %, 75 bytes spare) on 49 of 50 lines, after nine slices in one session each rewrote the next_action line and trimmed it back under the cap by hand. The file was bound on BOTH axes at once. The content spending it: ten bullets (lines 29, 30, 32, 33, 34, 38, 40, 41, 47, 48 — 13 681 bytes, 42 % of the file) each headed "kept in layer A because it is about HOW I read/measure/publish", i.e. standing DISCIPLINES whose lifecycle is layer C's (append-once, supersede), not layer A's (overwrite each update) — the exact class .6 demoted a year of layer-A growth ago, grown back.`
  Acceptance: `MEMORY.md back under ~85 % of the byte cap with NO cap change and NO pointer lost: every [[wiki-link]] and every slice/leaf id in the demoted text reachable from the record it moved to; the record carries answers: so the Knowledge Map retrieves it; index<->record sync green.`
  Verification: `done — MEMORY.md 32 694 -> 19 804 bytes (99.8 % -> 60 %), 50 -> 40 lines, cap UNCHANGED at 32 768 / 50. The ten bullets moved VERBATIM into docs/decisions/feedback_standing_evidence_reading_disciplines.md (10 answers: keys); one pointer bullet replaces them. No-loss control: 6/6 wiki-links and 20/20 ids present in the record, lost=[]. check_memory_architecture.sh OK; knowledge map 250 -> 251 facts, in sync.`
  Commit: `done — PGEN-MEMORY-ARCH-0008`

#### Acceptance Checklist (enforced) — `.7`

- [x] **REPRODUCE / ISSUE** — `bash scripts/check_memory_architecture.sh` → `layer A 32693/32768 bytes
      = 99% of cap, 49/50 lines = 98% of cap`: **75 bytes** spare. A routine `next_action` rewrite is
      300–500 bytes; the next leaf would have been blocked at `.githooks/pre-commit`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `awk '{printf "%6d L%d\n", length, NR}' MEMORY.md |
      sort -rn` names L33 (3 368 B), L41 (1 846), L29 (1 769), L32 (1 367), L34 (1 308), L48 (1 189),
      L40 (1 027), L30 (745), L47 (608), L38 (454) — ten bullets, **13 681 B**, every one of them
      self-described as *"kept in layer A because it is about HOW I …"*. WHY: they are standing
      disciplines (layer C lifecycle) written into the overwrite-each-update layer because they felt
      urgent, then never demoted — the `.6` shape recurring. `git ls-files docs/decisions | wc -l`
      confirmed layer C exists and is indexed (the check enforces index↔record sync), so the home
      was already there.
- [x] **ADDRESSED (verified)** — `bash scripts/check_memory_architecture.sh` → `memory-arch: OK
      (layer A 19804/32768 bytes = 60% of cap, 39/50 lines = 78% of cap)`, cap UNCHANGED.
- [x] **NO REGRESSION** — no pointer lost, MEASURED: every `[[wiki-link]]` (6) and every slice/leaf id
      (20) extracted from the ten demoted lines is present in the record — `lost=[]`; the record is
      **byte-identical** to the demoted bullets in body (they are copied, not retyped); index↔record
      sync green; `knowledge-map: OK (facts valid, ids unique, map in sync)` at 251 facts.
      `bash scripts/check_doctrines.sh` ALL 34 PASS.
- [x] **LOCKSTEP** — `MEMORY.md` + `docs/decisions/feedback_standing_evidence_reading_disciplines.md`
      + `docs/decisions/INDEX.md` + `KNOWLEDGE_MAP.md` + this tree + `docs/TASK_TREE.md` + `CHANGES.md`
      + `DEVELOPMENT_NOTES.md`.

#### Acceptance Checklist (enforced)

- [ ] **REPRODUCE / ISSUE** — `wc -c MEMORY.md` = **7 156** against a 7 168-byte cap: **12 bytes**
      spare on 38 of 50 permitted lines. A routine `next_action` rewrite is 300-500 bytes, so the
      next leaf would have been blocked at `.githooks/pre-commit`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `MEMORY.md` lines 18-28 (the North-star block,
      **2 273 B**) and line 36 (the standing-tripwires line, **985 B**) — measured with
      `awk '{printf "%5d L%d\n", length, NR}' MEMORY.md | sort -rn`, which shows one line at 985 B
      and the layer-A cap being spent on 3 258 B (45 %) of content whose lifecycle is layer C's
      (`MEMORY_ARCHITECTURE.md` §3: append-once / supersede), not layer A's (overwrite-each-update).
      WHY the LINE cap never fires: at 38/50 lines and 4 961 B the file is bound ENTIRELY on bytes,
      so a two-axis cap had silently become one-axis — the soft-axis asymmetry §6 warns about.
- [x] **ADDRESSED (verified)** — `bash scripts/check_memory_architecture.sh` → `memory-arch: OK`
      with the cap UNCHANGED; `wc -c MEMORY.md` **7 156 → 4 961** (spare **12 → 2 207**), `wc -l`
      **38 → 29**. Acceptance bar was ≥ ~1 000 B spare; delivered 2 207.
- [x] **NO REGRESSION** — no pointer lost, MEASURED not asserted: diffing the pre-change file
      against {new file + both new records} leaves **19/19 wiki-links and 23/23 leaf ids**
      reachable, **0 lost**. Index↔record sync green (the check fails on an unindexed record and on
      an index row with no record). `bash scripts/check_doctrines.sh` → **ALL 17 PASS**. ZERO parser
      bytes.
- [x] **LOCKSTEP** — `docs/decisions/INDEX.md` gains both rows; `KNOWLEDGE_MAP.md` regenerated;
      `docs/TASK_TREE.md`, `CHANGES.md`, `DEVELOPMENT_NOTES.md` updated. Book/contract/ledger/
      schema/register: **N/A — no user-visible or parser surface changed** (this is continuity
      plumbing).

- ID: `MEMORY-ARCH.1`
  Status: `done` (`PGEN-MEMORY-ARCH-0002`, 2026-06-02)
  Goal: `Author/copy MEMORY_ARCHITECTURE.md to the repo root (from the specforge standard, verbatim where project-agnostic) + add a README.md doc-map pointer to it. Establishes the system-of-record document before the layers/enforcement land.`
  Acceptance: `MEMORY_ARCHITECTURE.md present at root; README.md references it (+ the task-tree + COMMIT.md conventions) so it is discoverable from the tool-neutral entrypoint; committed via COMMIT.md.`
  Verification: `done — copied /Users/richarddje/Documents/github/specforge/MEMORY_ARCHITECTURE.md to repo root VERBATIM (diff -q = identical; 408 lines; the standard is project-agnostic, copy-as-is per its §0). Added README.md pointers in TWO discoverable places: the "Fast Ramp-Up (Read In This Order)" list (MEMORY_ARCHITECTURE.md as #14, with MEMORY.md reframed as "layer A — bounded resume pointer; read first on resume") + the "Active Markdown Index" (MEMORY_ARCHITECTURE.md = the memory/continuity system of record). README already references docs/TASK_TREE.md (layer B) + COMMIT.md (commit workflow), so the tool-neutral entrypoint now routes to the full system. NO code, no release bump. (Per-harness bootstrap pointer files AGENTS.md/CLAUDE.md/etc. land in .4 E1.)`
  Commit: `done — PGEN-MEMORY-ARCH-0002`

- ID: `MEMORY-ARCH.2`
  Status: `done` (`PGEN-MEMORY-ARCH-0003`, 2026-06-02)
  Goal: `Create docs/decisions/ (layer C) + INDEX.md, and MIGRATE ALL durable records currently in ~/.claude (the feedback_*/project_*/reference_* memory files: standing disciplines, decisions, env quirks, failed-approach learnings) into ADR-style records, linked from the INDEX. Closes the untracked-memory exposure.`
  Acceptance: `docs/decisions/ with INDEX in sync with the record files; every durable ~/.claude memory has a tracked record; records are plain-text self-describing; committed.`
  Verification: `done — created docs/decisions/ + migrated ALL 54 durable ~/.claude memory records (45 feedback_ + 7 project_ + 2 reference_; ~236 KB; MEMORY.md itself excluded — that is layer A, handled by .3) into tracked files, each preserving the original content VERBATIM (self-verified: tail-after-banner diff vs source = 0 mismatches across all 54) with a provenance banner noting the migration + that ~/.claude is now a cache. Generated INDEX.md DERIVED from each record's frontmatter (name/description → 54 rows, category from filename prefix) so it cannot drift. The records keep their original frontmatter (name/description/metadata.type) → plain-text + self-describing per the standard. This CLOSES THE UNTRACKED-MEMORY EXPOSURE: every durable discipline/decision (incl. this campaign's no-guess discipline, parser-agnostic mandate, director-role, fix-hierarchy, etc.) is now git-tracked + harness-portable. NO code, no release bump. Note: the records are migrated as-is (not re-authored into strict Context→Decision→Consequences prose) — faithful preservation was prioritized over reformatting; future edits can ADR-ify individual records. Frontier → MEMORY-ARCH.3 (root MEMORY.md → bounded pointer).`
  Commit: `done — PGEN-MEMORY-ARCH-0003`

- ID: `MEMORY-ARCH.3`
  Status: `done` (`PGEN-MEMORY-ARCH-0004`, 2026-06-02)
  Goal: `Reconcile layer A: REPLACE the stale 1.37 MB tracked root MEMORY.md with the bounded ≤~50-line resume-pointer template. History stays in git. Make the tracked root MEMORY.md canonical.`
  Acceptance: `root MEMORY.md ≤ the line cap, overwrite-only resume-pointer shape, no history; points at MEMORY_ARCHITECTURE.md + docs/tasks/ + docs/decisions/; committed.`
  Verification: `done — overwrote the root MEMORY.md (was 18562 lines / 1.37 MB of stale carried-forward session prose, last real update 2026-05-05 SV-Slice-19 era — pure layer-A/B/D content conflated, the standard's #1 anti-pattern) with the bounded resume-pointer template: now 23 lines / 2.1 KB (≤ the ~50-line target + the 60-line check cap). Contains How-to-resume (points at MEMORY_ARCHITECTURE.md + README + docs/tasks/ + docs/TASK_TREE.md + COMMIT.md + docs/decisions/INDEX.md + LIVE_ACHIEVEMENT_STATUS.md + CHANGES.md) + the OVERWRITE-only Current-state block (latest_commit / active_work_unit+frontier / next_action / in_flight / blockers) + a short Other-open-threads note (SV-EXH-PROOF paused at logged checkpoint). The old 1.37 MB content is PRESERVED in git (HEAD~:MEMORY.md = 1369466 bytes; last touched commit b632c680) — not deleted, just no longer carried forward, per the standard §6. The tracked root MEMORY.md is now canonical layer A; the ~/.claude/.../memory/MEMORY.md (53-line harness index) is now a cache (its durable referenced records were migrated to docs/decisions/ in .2). NO code, no release bump. Frontier → MEMORY-ARCH.4 (enforcement kit).`
  Commit: `done — PGEN-MEMORY-ARCH-0004`

- ID: `MEMORY-ARCH.4`
  Status: `done` (`PGEN-MEMORY-ARCH-0005`, 2026-06-02)
  Goal: `Enforcement kit E1–E4 (check script + .githooks + core.hooksPath + CI + bootstrap pointers), commit-msg regex adapted to pgen + verified against real subjects before arming.`
  Acceptance: `the check script + hooks + CI step + bootstrap pointers exist and are wired; the commit-msg regex provably accepts pgen's existing commit subjects; committed.`
  Verification: `done — E2: scripts/check_memory_architecture.sh (single source of truth) checks MEMORY_ARCHITECTURE.md present, MEMORY.md ≤ cap (default 60, env MEMORY_POINTER_LINE_CAP), AGENTS.md+CLAUDE.md point at the standard, docs/TASK_TREE.md + docs/tasks/ exist, docs/decisions/ + INDEX present + index-not-empty-while-records-exist; exits nonzero on any breach. E1: 6 bootstrap pointer files (AGENTS.md, CLAUDE.md, GEMINI.md, .cursorrules, .windsurfrules, .github/copilot-instructions.md) — each a 14-line pointer to README + MEMORY_ARCHITECTURE.md + the layers; all 6 reference MEMORY_ARCHITECTURE.md. (CLAUDE.md confirmed NOT previously tracked → safe additive pointer, no behavior conflict.) E3: .githooks/pre-commit (runs the check) + .githooks/commit-msg + `git config core.hooksPath .githooks` (armed; director-approved local-git-behavior change). E4: .github/workflows/memory-architecture-gate.yml runs the SAME check script + a commit-subject validation (un-bypassable backstop; --no-verify doesn't reach CI). COMMIT-MSG REGEX — VERIFY-BEFORE-ARM (per [[feedback_no_codebase_change_without_tool_backed_facts]]): tested candidates against ALL 1699 historical subjects. A STRICT work-unit-id pattern would have BLOCKED 1280/1699 (~75% — pgen's history is mostly free-form prose; the id-in-subject convention is recent). So chose a PERMISSIVE leading-token regex `^[A-Za-z][A-Za-z0-9._-]+` (accepts all 1699 real subjects, rejects only blank/whitespace/punct-led); the work-unit-id convention is carried by discipline + COMMIT.md + the task-tree doctrine + review + CI, NOT a brittle hook (matches the standard §9 E3 "honest limit"; documented in both the hook + the check script). GATES PROVEN TO BITE: commit-msg REJECTS "   bad subject" + ACCEPTS "PGEN-MEMORY-ARCH-0005 ..."; the check FAILS at MEMORY_POINTER_LINE_CAP=5 (MEMORY.md=23 lines) + passes at default; self-check green with all layers present. NO Rust/grammar/generated code (shell scripts + yaml + md only); no release bump. Frontier → MEMORY-ARCH.5 (end-to-end verify incl. this tree's own commits passing the armed hooks + live-docs sync + close).`
  Commit: `done — PGEN-MEMORY-ARCH-0005`

- ID: `MEMORY-ARCH.5`
  Status: `done` (`PGEN-MEMORY-ARCH-0006`, 2026-06-02)
  Goal: `Verify end-to-end: the gates demonstrably BITE; the install commits pass through the armed hooks; live-docs sync; close the tree.`
  Acceptance: `proof the gates bite (recorded); live-docs synced; tree promoted to Completed in docs/TASK_TREE.md.`
  Verification: `done — E2E battery (all from the live repo): [1] scripts/check_memory_architecture.sh green at HEAD ("memory-arch: OK"); [2] core.hooksPath=.githooks (armed); [3] the .4 install commit 0ed9d83c was created WITH the hooks active (pre-commit printed "memory-arch: OK") — live proof; [4] commit-msg REJECTS "   no id here" + ACCEPTS "PGEN-MEMORY-ARCH-0006 ..."; [5] check FAILS at MEMORY_POINTER_LINE_CAP=5 (MEMORY.md=23 lines) + passes at default; [6] layer inventory: A=MEMORY.md 23 lines, B=33 task-trees + TASK_TREE.md, C=54 decision records + INDEX, D=git 1700 commits + CHANGES.md, E1=6/6 bootstrap pointers. LIVE-DOCS SYNCED: LIVE_ACHIEVEMENT_STATUS.md (refreshed stale header + 2 new tracker notes: MEMORY-ARCH closed + the SV .7.2 reach consolidation), CHANGES.md (per-leaf), docs/TASK_TREE.md (tree promoted active→Completed). NOTE: E4 CI workflow added + is valid YAML running the same check, but a live CI run is not exercised from this local session (the local hooks + the in-session check ARE exercised; CI will run server-side on push per push-pacing). Tree CLOSED. NO Rust/grammar/generated code; no release bump.`
  Commit: `done — PGEN-MEMORY-ARCH-0006`

- ID: `MEMORY-ARCH.8`
  Status: `done` (`PGEN-MEMORY-ARCH-0009`, opened AND closed 2026-11-19; the third time `.6`'s shape recurred)
  Goal: `Restore working headroom under the layer-A byte cap by demoting history to layer C, never by raising the cap.`
  Context: `MEASURED: MEMORY.md = 32 722 of 32 768 bytes (46 spare) after fourteen REPO-HYGIENE slices in one session, each of which rewrote one sentence of the next action and four of which had to trim other sentences to commit; one commit was refused by MEMORY-ARCH at 32 773 bytes (PGEN-REPO-HYGIENE-0028, first attempt). The weight is one bullet, in_flight_uncommitted, 10 610 bytes, of which 7 005 are a chain of one sentence per release commit from svpp 1.0.17 to service 1.1.7, joined by "on": history, which this layer's own header forbids ("OVERWRITE … never append").`
  Acceptance: `MEMORY.md back under ~85 % of the byte cap with no cap change and no pointer lost: every slice, leaf and ledger id of the demoted text present in the record it moved to; the record indexed and carrying answers:.`
  Verification: `done — MEMORY.md 32 722 -> 26 181 bytes (99 % -> 79 %), 38 lines, cap unchanged at 32 768 / 50. The chain moved verbatim into docs/decisions/project_sv_release_history_demoted_from_layer_a_2026_11.md; 74 ids extracted from it by pattern, all 74 present in the record; it holds no wiki-link. The pointer keeps what is current: the next release (.13c.2v.65) and the record's name.`
  Commit: `done — PGEN-MEMORY-ARCH-0009`
  Note: `The shape recurs because a release's one-line summary is written where the next action is rewritten. Since this slice the summary of a finished release goes to its task-tree block and CHANGES.md only; layer A names the next release and nothing of the last.`

- ID: `MEMORY-ARCH.9`
  Status: `in progress` (opened 2026-12-17 on the director's question; `PGEN-MEMORY-ARCH-0026`)
  Goal: `MEMORY.md holds the next action alone and is overwritten, and a check refuses it when it grows into a log again.`
  Context: `The fourth time of .6, .7 and .8. At 32 420 of 32 768 bytes, two bullets held 19 400 of them: finished releases from August to December. .8 had written the rule that a finished release goes to its task block only, and the next releases were added all the same. A sentence did not hold it, and a cap of 32 kB has room for a log.`
  Done: `the file is the template of MEMORY_ARCHITECTURE.md section 6; its old text is word for word in docs/decisions/project_resume_pointer_log_demoted_from_layer_a_2026_12.md; the work that waits stands in its own leaves.`
  Owed: `the byte cap of scripts/check_memory_architecture.sh from 32 768 to 4 096, with its self-test, with the next commit that touches a script.`
  Correction: `47a2c4e90 (2026-12-22, the resume pointer naming the prepared patches of ENGINE-UNIVERSAL-SERVICES .189, .190 and .193) is PGEN-MEMORY-ARCH-0028 of this leaf. Its subject names neither the slice nor the leaf, against COMMIT.md line 14. Git history is append-only, so this line is the record; PGEN-MEMORY-ARCH-0029 is the slice that writes it.`

## Decisions

- `2026-06-02`: full migration + full enforcement + replace-root-MEMORY.md (director).
- `2026-06-02`: sequenced after SV `.7.2` reach campaign (logged checkpoint reached).

## Notes / watch-outs

- Compose, don't replace: COMMIT.md + LIVE_ACHIEVEMENT_STATUS.md + the task-tree
  doctrine already exist and are binding; the standard adds layers A/C + enforcement
  around them.
- The commit-msg regex MUST accept pgen's existing subject styles before
  activation; test against a sample of real `git log` subjects (verify-before-arm).
- Two MEMORY.md locations exist (repo root vs `~/.claude`); `.3` makes the tracked
  root one canonical and migrates the `~/.claude` durable content in `.2`.
- Per [[feedback_no_codebase_change_without_tool_backed_facts]] + the task-tree
  doctrine: scripts/hooks are code → owned by this tree's leaves; verify each gate
  actually bites rather than assuming.
