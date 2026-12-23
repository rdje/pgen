# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: `ENGINE-UNIVERSAL-SERVICES`: the SystemVerilog `1.0.257` batch. `.193` and `.190` are committed (`-0253`), `.189`'s census and ledger rows too (`-0252`). `69e394208` is pushed; the commits after it are not (push cadence 400, or the director's order; GRAMORPH's M0.10.4 waits on a push).
- **next_action**: the `1.0.257` batch, one emission chain (`scripts/emission_chain.sh`; `1.0.256`'s took 14 h 50 min): `.189`'s engine repair (`rust/target/eng171/eus189/apply_189.py`; it moves the emitted parsers of systemverilog, vhdl, rtl_frontend, ebnf, systemverilog_preprocessor and regex) with `SV-AST-SHAPE-FIDELITY.19` to `.25`; VHDL and rtl_frontend releases with it. `.192`, `.194` to `.201` are designed in their leaves. Ask RGX, NEXSIM, ARCHOGEN, GRAMORPH, SEMULITH and PORTWEAVE before each heavy run; give the compile footprint (14 to 20 GB), and hold a chain with a PAUSE file, never SIGSTOP.
- **in_flight_uncommitted**: none. `rust/target/debug/ast_pipeline` is a build of the `-0253` tree (`e2acf4dd4234`); the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none. `.188` waits for RTLSyn; `PARSE-DIAGNOSTICS.9` waits for RGX's corpus measurement.
