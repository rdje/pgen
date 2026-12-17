# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `CI-PARITY-GATE-ROT`, leaf `.125` (`docs/tasks/CI-PARITY-GATE-ROT.md`).
- **next_action**: ⛔ **publish regex `1.1.121`** (the director asked for it again on 2026-12-17 at 22:03). Read the result of mirror run 21, started 2026-12-17 18:29 on `2ff4872cf`, in `rust/target/mirror_21/mirror.log`. Green: replay the doctrines in a fresh clone, push, send RGX the full commit id with "slot open". Red: find and repair the failed job, run again, then push. The details are in that leaf's *Owed now*. Beside the run, documents and scratch work only: the next SystemVerilog release, `SV-AST-SHAPE-FIDELITY.6` to `.12` with `SV-PARSE-STRICT.5` to `.8`.
- **in_flight_uncommitted**: none.
- **blockers**: none.
