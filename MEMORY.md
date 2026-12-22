# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ANNOTATION-CONTRACT` `.14` (the minor points left) and `.15` (the number repair); `.2` to `.13` are done (`-0019` to `-0021`). RGX's release run started before 11:13 on 2026-12-22 (its builds, then timing runs, 50 to 70 min): hold builds, probe runs and doctrine runs until its "ended". `69e394208` is pushed; the commits after it are not.
- **next_action**: tell GRAMORPH `-0021` (points 3 to 12 closed, `.201`); then `.14`'s remaining minor points, read in the leaf. Then the code leaves, whose anchored patches are prepared and dry-run clean (untracked; re-run the dry run first, `--write` to apply): `.189` `rust/target/eng171/eus189/apply_189.py`, `.193` `rust/target/eng171/eus193/apply_193.py`, `.190` `rust/target/eng171/eus190/apply_190.py`; `.192`, `.194` to `.201` are designed in their leaves, no patch. Each is a tracked-source change that owes the doctrines; `.189`, `.196`, `.200` and `.201` move emitted parsers (`.199` after its census), so they owe the re-derivation chain (`scripts/emission_chain.sh`) and the VHDL/rtl_frontend releases. Ask RGX and Nexsim before each build; stop a run if free memory falls below 35 % while it runs. Also owed: the SystemVerilog censuses (`.189`, ANNOTATION-PLACEMENT `.1`, `.190`).
- **in_flight_uncommitted**: none. `rust/target/debug/ast_pipeline` is a build of the `-0236` tree (`64513ede80ad`; no code has changed since); the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none. `.188` waits for RTLSyn; `PARSE-DIAGNOSTICS.9` waits for RGX's corpus measurement.
