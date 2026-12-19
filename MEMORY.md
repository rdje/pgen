# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `PGEN-SV-AST-SHAPE-FIDELITY-0017` is committed (`96cbf3b4e`: SystemVerilog `1.0.256`, svpp `1.0.30`, VHDL `1.0.11`, regex `1.1.122`, JSON `1.0.1`, rtl_frontend `1.0.6`, rtl_const_expr `1.0.4`; the engine leaves `.163` to `.182`; Apache-2.0), then `PGEN-API-REFERENCE-0001` and `PGEN-OPS-MEMSAFE-0062` (documents: the API reference tree; the §8 pass; leaf `OPS-MEMSAFE.16`); none is pushed. Nexsim, RGX and GRAMORPH are told; RGX moves its pin to `1.1.122` at the push.
- **next_action**: the CI mirror and `bash scripts/replay_doctrines_fresh_clone.sh HEAD`, then the push; then send the pushed SHA to Nexsim, RGX and GRAMORPH (GRAMORPH: `.174` and `.175` are fixed in it, with the readings of its drivers; `.176` and `.177` are not). Then `.176`/`.177` (GRAMORPH), REGEX-0188 (`1.1.123`), SV `1.0.257` (`SV-AST-SHAPE-FIDELITY.19` to `.25`), `API-REFERENCE.1`, `SV-SPEED.5`.
- **in_flight_uncommitted**: none.
- **blockers**: none.
