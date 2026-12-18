# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ENGINE-UNIVERSAL-SERVICES` `.163` to `.171` (`docs/tasks/ENGINE-UNIVERSAL-SERVICES.md`), then SystemVerilog `1.0.256` (`SV-AST-SHAPE-FIDELITY`, `SV-PARSE-STRICT`).
- **next_action**: the engine change by `scripts/emission_chain.sh` (about 4.75 h), from `rust/target/routed_in_5/g24/tape/fresh.sh` (steps `apply like ceiling proof comment extract rank lrprof profname`); RGX's 3-to-5-minute C ABI build runs first, on my word, and ends with its "done". Then SystemVerilog `1.0.256` from `rust/target/routed_in_5/g24/sv/l.ebnf`, and the regex release with `REGEX-0188` (the 8-bit library's name limits under the default profile, decided 2026-12-18).
- **in_flight_uncommitted**: none.
- **blockers**: none.
