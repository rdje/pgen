# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: the push carrying `ENGINE-UNIVERSAL-SERVICES.176`, `.177` (with `.186`, `.187`; `-0236`) and `.185`, which GRAMORPH waits for (it wants the full SHA and its five drivers' exits). RGX runs its waiting job first (it sends "started" and "ended").
- **next_action**: after RGX's "ended": `bash rust/target/eng171/eus185/stepE.sh` under the memory guard (GRAMORPH's `leading-byte-order-mark/reproduce.sh`, `.185`'s last reading, one long cargo job); then (a consumer's published fixes, agreed with GRAMORPH as the director's 2026-12-07 ruling for RGX allows, as was `0d9a375`; 9 commits unpushed, below the 400 cadence of `docs/decisions/feedback_push_pacing.md`) the full mirror `scripts/run_with_memory_guard.sh --budget-mb 13312 --timeout-s 43200 -- make -C rust SHELL=/bin/bash ci_workflow_local_gate` (~6 h) and `bash scripts/replay_doctrines_fresh_clone.sh HEAD`; push; send GRAMORPH the SHA. After the push: `ANNOTATION-CONTRACT.1` (answers promised to GRAMORPH by 2026-12-24), then `.14` (a) and (d).
- **in_flight_uncommitted**: none after `-0236`. `rust/target/debug/ast_pipeline` is a build of the `-0236` tree; the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none. `.188` waits for RTLSyn.
