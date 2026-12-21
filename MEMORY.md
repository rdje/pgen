# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: the push of releases `-0017` (SystemVerilog `1.0.256` and six others) with `ENGINE-UNIVERSAL-SERVICES.184` (done 2026-12-21, `PGEN-ENGINE-UNIVERSAL-SERVICES-0229`): CI mirror run 22 on `d3743f933` failed on the SystemVerilog closed-loop residual (9 and 8 against pins of 0, `CI-PARITY-GATE-ROT.125`); `.184` repairs the sample generator, and its gates pass. Nexsim, RGX and GRAMORPH wait for the push; RGX moves its pin to `1.1.122` then.
- **next_action**: remove the kept run directory `rust/target/ci_workflow_local_gate/run.x6N5WH`, then run the full CI mirror (`make -C rust SHELL=/bin/bash ci_workflow_local_gate_guarded`, about 6 h, asked of RGX and Nexsim first) and record it in `CI-PARITY-GATE-ROT.125`; on green, `bash scripts/replay_doctrines_fresh_clone.sh HEAD`, push, and send the SHA to Nexsim, RGX and GRAMORPH (`.174`/`.175` fixed, `.176`/`.177` not). (`OPS-MEMSAFE.16` is in, `PGEN-OPS-MEMSAFE-0063`.) Then `.176`/`.177` with `.183`, REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`.
- **in_flight_uncommitted**: none after `-0063`. `rust/target/debug/ast_pipeline` is a build of the `-0229` tree (the gates of `.184` built it); the copy saved before `.184` (`rust/target/eng171/cl256/pinned_debug_ast_pipeline`, 19 Dec, sha `3832253a1ef7`) is of the source before the change and is not restored.
- **blockers**: none.
