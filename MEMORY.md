# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `PGEN-SV-AST-SHAPE-FIDELITY-0017` is committed (`96cbf3b4e`: SystemVerilog `1.0.256`, svpp `1.0.30`, VHDL `1.0.11`, regex `1.1.122`, JSON `1.0.1`, rtl_frontend `1.0.6`, rtl_const_expr `1.0.4`; the engine leaves `.163` to `.182`; Apache-2.0), then `PGEN-API-REFERENCE-0001` and `PGEN-OPS-MEMSAFE-0062` (documents: the API reference tree; the §8 pass; leaf `OPS-MEMSAFE.16`); none is pushed. Nexsim, RGX and GRAMORPH are told; RGX moves its pin to `1.1.122` at the push.
- **next_action**: CI mirror run 22 runs on `d3743f933` (launched 2026-12-19 07:54:40, log `rust/target/eng171/mirror22.log`, about 6 h): read `MIRROR-RC`; green: record it in `CI-PARITY-GATE-ROT.125`, `bash scripts/replay_doctrines_fresh_clone.sh HEAD`, push, send the pushed SHA to Nexsim, RGX and GRAMORPH (GRAMORPH: `.174`, `.175` fixed; `.176`, `.177` not). Then `OPS-MEMSAFE.16` (written in `rust/target/eng171/ops16/`, with its book and decision text), `.176`/`.177` with `.183`, REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`.
- **in_flight_uncommitted**: none in the tree. Running: the mirror (above); its run directory is `rust/target/ci_workflow_local_gate/run.x6N5WH`. Beside it, documents only.
- **blockers**: none.
