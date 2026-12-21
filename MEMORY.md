# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `OPS-MEMSAFE.17` (the cleanup tool reads a finished mirror's kept run directory as a running mirror), next. `.176` is done (`PGEN-ENGINE-UNIVERSAL-SERVICES-0230`, not pushed: an undeclared profile is a setup error in the library and exit 2 in `ast_pipeline`); GRAMORPH is told the SHA when it is pushed.
- **next_action**: `.17`: in `scripts/artifact_cleanup.py` `repository_gates`, stop on a RUNNING mirror (a process naming the runner, or an open file under `rust/target/ci_workflow_local_gate`), not on a directory; split the self-test's case in two (live process: stop; none: pass); run `--self-test` and the mutants of `.13`. Then `.177` with `.183`, REGEX-0188 (`1.1.123`), SV `1.0.257`, `API-REFERENCE.1`, `SV-SPEED.5`. Push at the next full mirror (`ci_workflow_local_gate`, budget 13,312 MB). Nexsim's parser-backed slice waits for the director's decision.
- **in_flight_uncommitted**: none after `-0230`. `rust/target/debug/ast_pipeline` is a build of the `-0230` tree; the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none.
