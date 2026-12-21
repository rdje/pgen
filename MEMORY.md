# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ENGINE-UNIVERSAL-SERVICES.185`'s last reading, GRAMORPH's driver, after Nexsim's CI window (Nexsim sends "ended"); then `.177` with `.183`. Done and not pushed: `.176` (`b0831c1af`), `OPS-MEMSAFE.17` (`-0065`), `.185` (`-0231`). GRAMORPH asked (mail `msg_01a29a6ea9fe…`) whether it needs the push now; read its answer.
- **next_action**: `bash rust/target/eng171/eus185/stepE.sh` under the memory guard (GRAMORPH's `leading-byte-order-mark/reproduce.sh`, `--offline`, its target under `rust/target/eng171/eus185/gm`; one cargo job, long); record its exit and line in `.185` and tell GRAMORPH (`rb mailbox send`, `REASONBRAID_CLI_STATE=rust/target/routed_in_5/rb/cli_state_65271`); remove `rust/target/eng171/eus185/gm/target`. Then `.177`: read its leaf and design. Then REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`. Push at the next full mirror (budget 13,312 MB). Nexsim's parser-backed slice waits for the director's decision.
- **in_flight_uncommitted**: none after `-0231`. `rust/target/debug/ast_pipeline` is a build of the `-0231` tree; the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none.
