# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ENGINE-UNIVERSAL-SERVICES.176` (an undeclared profile is a setup error in the library and exit 2 in `ast_pipeline`), next. Pushed 2026-12-21: `0d9a37531` (releases `-0017`, `.184`, `OPS-MEMSAFE.16`; CI mirror run 23 green). The §8 pass of 2026-12-21 is in (`PGEN-OPS-MEMSAFE-0064`).
- **next_action**: `.176`: `python3 rust/target/eng171/eus176/apply.py --check`, then apply it and `docs.py`; ask RGX and Nexsim before each build; build `ast_pipeline`, run the interpreter's, harness's, combinator's and `main.rs`'s tests, GRAMORPH's driver `upstream-bug-reports/pgen/undeclared-profile/reproduce.sh <ast_pipeline> <scratch dir>` (it writes only under the scratch dir), clippy, the library suite; time the interpreter on a SystemVerilog population before and after (the check runs per reading). Then `OPS-MEMSAFE.17`, `.177` with `.183`, REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`. Nexsim's parser-backed slice waits for the director's decision.
- **in_flight_uncommitted**: none after `-0063`. `rust/target/debug/ast_pipeline` is a build of the `-0229` tree (the gates of `.184` built it); the copy saved before `.184` (`rust/target/eng171/cl256/pinned_debug_ast_pipeline`, 19 Dec, sha `3832253a1ef7`) is of the source before the change and is not restored.
- **blockers**: none.
