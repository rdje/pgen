# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `PGEN-SV-AST-SHAPE-FIDELITY-0017` is committed (SystemVerilog `1.0.256`, svpp `1.0.30`, VHDL `1.0.11`, regex `1.1.122`, JSON `1.0.1`, rtl_frontend `1.0.6`, rtl_const_expr `1.0.4`; the engine leaves `.163` to `.182`; Apache-2.0); not pushed.
- **next_action**: tell Nexsim, RGX and GRAMORPH the commit; then the CI mirror and `bash scripts/replay_doctrines_fresh_clone.sh HEAD`, then the push (RGX moves its pin to `1.1.122`). Beside the mirror, documents only: the API reference decision (`rust/target/eng171/api_reference_plan.md`). Then `.176`/`.177` (GRAMORPH), REGEX-0188 (`1.1.123`), SV `1.0.257` (`SV-AST-SHAPE-FIDELITY.19` to `.25`), `SV-SPEED.5`.
- **in_flight_uncommitted**: none.
- **blockers**: none.
