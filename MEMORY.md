# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `CI-PARITY-GATE-ROT`, leaf `.125` (`docs/tasks/CI-PARITY-GATE-ROT.md`).
- **next_action**: mirror run 21 on this commit, as that leaf's *Owed now* says; what follows a green run, and what follows the push, stands there too.
- **in_flight_uncommitted**: none.
- **blockers**: none.
