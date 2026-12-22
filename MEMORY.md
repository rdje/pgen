# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ANNOTATION-CONTRACT` `.2` to `.13`: both halves are measured (`-0018`, `docs/tasks/artifacts/annotation_contract/both_backends.py`, no backend difference on points 1 to 12); the answers go into `docs/reference/PGEN_ANNOTATION_NORMATIVE_SPEC.md` and the books, promised to GRAMORPH by 2026-12-24. `69e394208` is pushed; the commits after it are not.
- **next_action**: write the answers of points 1 to 12 into the specification (one section per point, both backends measured; the candidate defects of points 8 and 9 read in the code first, in `.9` and `.10`), then tell GRAMORPH the commit, with `.196` to `.198`. Then the code leaves, whose anchored patches are prepared and dry-run clean (untracked; re-run the dry run first, `--write` to apply): `.189` `rust/target/eng171/eus189/apply_189.py`, `.193` `rust/target/eng171/eus193/apply_193.py`, `.190` `rust/target/eng171/eus190/apply_190.py`; `.192`, `.194` to `.198` are designed in their leaves, no patch. Each is a tracked-source change that owes the doctrines; `.189` and `.196` move emitted parsers, so they owe the re-derivation chain (`scripts/emission_chain.sh`) and the VHDL/rtl_frontend releases. Ask RGX and Nexsim before each build; stop a run if free memory falls below 35 % while it runs. Also owed: the SystemVerilog censuses (`.189`, ANNOTATION-PLACEMENT `.1`, `.190`).
- **in_flight_uncommitted**: none. `rust/target/debug/ast_pipeline` is a build of the `-0236` tree (`64513ede80ad`; no code has changed since); the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none. `.188` waits for RTLSyn; `PARSE-DIAGNOSTICS.9` waits for RGX's corpus measurement.
