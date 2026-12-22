# MEMORY — resume pointer (layer A; overwrite-only)

> The next action, nothing else (`MEMORY_ARCHITECTURE.md` §6). ⛔ **Overwrite this file at each update, never append to it.** What is done is in git,
> `docs/tasks/` and `CHANGES.md`; what comes later is in `docs/TASK_TREE.md` and its leaves; a standing rule is a record in `docs/decisions/`.

## How to resume
- Read `MEMORY_ARCHITECTURE.md`, `README.md` and `TOOLBOX.md`, then the leaf below. Commits follow `COMMIT.md`. Decisions: `docs/decisions/INDEX.md`, first [[project_north_star]] and [[project_standing_tripwires]].

## Current state (OVERWRITE this block each update — do not append)
- **active_work_unit**: the push carrying `ENGINE-UNIVERSAL-SERVICES.176`, `.177` (with `.186`, `.187`; `-0236`) and `.185` (GRAMORPH's own driver read every row as expected, `-0238`), which GRAMORPH waits for (it wants the full SHA, and the `.186` break named in the notes). CI mirror run 24 runs since 2026-12-22 04:42:42 on `a7fc393cd` (log `rust/target/eng171/mirror24.log`, a 60-second memory profile in `rust/target/eng171/mirror24/profile.tsv`); only documents are committed beside it.
- **next_action**: when the mirror prints `MIRROR-RC=0`: record run 24 in `CI-PARITY-GATE-ROT.125`, `bash scripts/replay_doctrines_fresh_clone.sh HEAD`, push (a consumer's published fixes, agreed with GRAMORPH as the director's 2026-12-07 ruling for RGX allows, as was `0d9a375`; below the 400 cadence of `docs/decisions/feedback_push_pacing.md`). Then send the full SHA to GRAMORPH (with `.185`'s reading and the `.186` break: no field moves out of a `ParseOutcome`, take it with `take()`), to RGX ("slot open": its release build, about 25 to 45 min) and to Nexsim, with the memory profile. After RGX's "ended": build the ANNOTATION-CONTRACT probe (`rust/target/eng171/ac/both`) and read the generated half of points 1 to 12; answers promised to GRAMORPH by 2026-12-24.
- **in_flight_uncommitted**: none. `rust/target/debug/ast_pipeline` is a build of the `-0236` tree (no code has changed since); the release probe is `44bcda57bc9f` (`sv_ceremony_binaries.sh verify rust/target/rel256`).
- **blockers**: none. `.188` waits for RTLSyn; `PARSE-DIAGNOSTICS.9` waits for RGX's corpus measurement.
