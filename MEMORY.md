# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: the push of releases `-0017` (SystemVerilog `1.0.256`, regex `1.1.122` and five more) with `ENGINE-UNIVERSAL-SERVICES.184` and `OPS-MEMSAFE.16`: CI mirror run 23 GREEN 2026-12-21 on `035f08e46` (`CI-PARITY-GATE-ROT.125`, `PGEN-CI-PARITY-GATE-ROT-0146`). Nexsim, RGX and GRAMORPH wait for the push; RGX moves its pin to `1.1.122` then.
- **next_action**: `bash scripts/replay_doctrines_fresh_clone.sh HEAD`, push, send the SHA to Nexsim, RGX and GRAMORPH (`.174`/`.175` fixed, `.176`/`.177` not); then the §8 pass the director asked for on 2026-12-21 (`scripts/artifact_cleanup.py`: census, dry runs, `caches`, `prune`, sweep; run 22's directory `rust/target/ci_workflow_local_gate/run.x6N5WH`, 11 GB). Then `.176`: its edits are written and checked, not applied (`rust/target/eng171/eus176/apply.py` and `docs.py`, `--check` first); then `.177` with `.183`, REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`.
- **in_flight_uncommitted**: none after `-0063`. `rust/target/debug/ast_pipeline` is a build of the `-0229` tree (the gates of `.184` built it); the copy saved before `.184` (`rust/target/eng171/cl256/pinned_debug_ast_pipeline`, 19 Dec, sha `3832253a1ef7`) is of the source before the change and is not restored.
- **blockers**: none.
