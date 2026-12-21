# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ENGINE-UNIVERSAL-SERVICES.177` (a parse that runs out of depth is its own outcome, not a rejection; GRAMORPH's ask), with `.183` (the library API's contract), next. Done and not pushed: `.176` (`b0831c1af`, GRAMORPH told and asked whether it needs the push now, mail `msg_01a29a6ea9fe7381bdff8cf8dffa3a34`) and `OPS-MEMSAFE.17` (`-0065`).
- **next_action**: read GRAMORPH's answer on the push (`rb mailbox` with `REASONBRAID_CLI_STATE=rust/target/routed_in_5/rb/cli_state_65271`); then `.177`: read its leaf and design (the exit code distinct from 1 and 2; the categories it adds to `.183`), which needs consumer agreement for an embedding-API code. Then REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`. Push at the next full mirror (`ci_workflow_local_gate`, budget 13,312 MB). Nexsim's parser-backed slice waits for the director's decision.
- **in_flight_uncommitted**: none after `-0065`. `rust/target/debug/ast_pipeline` is a build of the `-0230` tree; the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none.
