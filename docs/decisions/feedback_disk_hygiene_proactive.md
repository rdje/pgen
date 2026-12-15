# ⛔ Disk hygiene is PROACTIVE — never reminded, never reactive (director, 2026-07-18)

- **Category:** feedback (standing discipline)
- **Date:** 2026-07-18
- **Status:** standing
- **Related:** [feedback_host_ram_budget_all_jobs.md](feedback_host_ram_budget_all_jobs.md) ·
  [feedback_cargo_sweep_cadence.md](feedback_cargo_sweep_cadence.md) ·
  `docs/tasks/OPS-MEMSAFE.md` leaf `.2`

## Context

2026-07-18, session #146: the RGX-0078 `.5.i.15` heavy probe build died ~5 minutes in on
`No space left on device` — the host disk was at **100% (1.1 GB free of 461 GB)** and the
failure tore the build's own incremental state. `rust/target/debug/incremental` alone held
**66 GB**; two forgotten 6.4 GB regen-train logs and ~15 GB of stale gate build caches sat
alongside. The session-startup directive (§8 artifact cleanup, every 12–24 h) existed but had
not been executed proactively; the RAM guard pre-flighted memory but NOTHING pre-flighted
disk. The director had to interrupt with an emergency stop-and-clean order and stated the
standing expectation verbatim: **"I shouldn't have to tell you to clean your work regularly.
I shouldn't have to remind you that."** Cleanup recovered ≈111 GB (1.1 GB → 112 GB free)
with zero loss of load-bearing artifacts (preserved floor probes, raw profile evidence, and
instruments all verified intact afterwards).

## Decision

1. **Proactive cadence, self-initiated.** At session start (and roughly every 12–24 h in
   long sessions), CHECK free disk (`df -h /`) and run the §8 artifact cleanup when free
   space is low or the last cleanup is >24 h old. The director must NEVER have to ask.
2. **Mechanical backstop.** `scripts/run_with_memory_guard.sh` now enforces a DISK floor
   alongside the RAM floor (`OPS-MEMSAFE.2`): pre-flight refusal (exit 96,
   `reason=disk-floor`) and in-flight breach kill (exit 95) below `--disk-floor-gb`
   (default 8; 0 disables). Every heavy job already runs under the guard, so a heavy job
   can no longer launch into — or silently fill — a nearly-full disk.
3. **The 100%-safe deletion inventory** (proven by this incident's cleanup):
   `rust/target/debug/incremental/` (pure rebuildable cache; the largest single consumer),
   `rust/target/release/incremental/`, gate-local cargo target caches
   (`rust/target/parse_harness_*`, `rust/target/ebnf_frontend_build`), `*.log`/`*.bin`
   under `rust/target/**`, bulk build logs under `rust/target/generated_logs/` whose
   durable extracts are already in-repo, and `cargo sweep --time 1` for the remainder.
4. **The KEEP list (never bulk-delete):** preserved bench probe binaries + `.sha` files
   (the validated floor references, e.g. `rust/target/generated_logs/spine_bench/`,
   `termlit_emission/bench/`), raw profiler sample data backing tracked categorizer
   regression proofs (`reprofile*/sample*_raw.txt`), artifact-vintage snapshots
   (`regex_parser.<hash>.rs`), and `~/.cargo` (offline-cached crates are load-bearing —
   the `-0118` smallvec decision depended on one).
5. **Sequencing hazard recorded:** `cargo sweep --time 1` and a checkpoint-warm profile
   build cache are in tension — sweep prunes by mtime and the warm cache lives under
   `rust/target/`; sweep AFTER a pending warm-cache build, not before. **Extended 2026-10-19
   (`PGEN-CI-PARITY-GATE-ROT-0121`): the push mirror's export builds under `rust/target/` too —
   no cleanup, sweep or mass deletion while a mirror run is live.** The `-0020` cleanup ran
   during run 4's VHDL promotion trials; trial 1's cold build died of a transient `ENOENT` on its
   fingerprint file the same minutes (the cleanup touched no live-run path and `cargo sweep` does
   not recurse into nested targets — measured — so the cause is not established; the rule costs
   nothing and removes the overlap).

## Consequences

- A full disk can no longer kill a guarded heavy job mid-write: the guard refuses at
  launch or kills cleanly at the floor with an observable marker, before ENOSPC corrupts
  incremental state.
- Session workflow gains a standing self-initiated hygiene step; being reminded by the
  director is treated as a discipline failure, not a normal trigger.
- The safe-delete/keep inventory above turns future cleanups into a mechanical sweep
  instead of a risk assessment under pressure.

## Addendum 2026-11-05 — a precondition that does not gate is decoration (`PGEN-OPS-MEMSAFE-0030`)

The deep pass the director ordered ran as one chained shell command: a job census, `cargo fetch --offline`, then the deletion.
The census printed `cargo=2 rustc=1` and the fetch failed, and the deletion ran anyway, because nothing gated on either; the fetch's
printed `rc=0` was the exit code of the `tail | cut` after it. Nothing was lost, and that was luck, measured afterwards: the cargo
processes were another repository's (`archogen`; no process held a file under this repo's `rust/target`), and the fetch's failure
was two crates for other platforms. **Rules from it:**

1. A check that precedes a deletion stops the deletion: `set -e` with `pipefail`, or `&&`, and never a `| tail` in front of the rc.
2. A census of `cargo` / `rustc` by name counts other repositories' jobs on this shared host. Ask what holds a file UNDER THE PATH
   being deleted (`lsof`, `check_no_background_jobs.sh`), not what is running.
3. `cargo fetch --offline` and `cargo metadata --offline` resolve EVERY platform and fail here on `windows-sys` / `android-tzdata`,
   which this host never downloaded. The question "can a cold build run offline?" is answered by
   `cargo fetch --offline --target aarch64-apple-darwin`, and finally by a cold `cargo check --offline` into a scratch `--target-dir`.
4. `CARGO_HOME` is `/Volumes/SSD/claude-scratch/pgen/cargo-home`, not `~/.cargo`: that is the load-bearing offline cache to keep.

## Addendum 2026-11-19 — the pass is one tool (`OPS-MEMSAFE.11`, `PGEN-OPS-MEMSAFE-0038`)

`scripts/artifact_cleanup.py` replaces the hand-written pass. What it changes in this record:

1. **The inventory is a classification by property**, not the list in Decision 3: `cargo` (only `sweep` acts there), `keep`,
   `cited` (a tracked file names the top-level entry, including `{a,b}` and `target/<prefix>*` forms), `cache` (a nested
   cargo target, by `CACHEDIR.TAG`), `stray` (none of these, untouched 7 days), `young`. The passes of 2026-10 kept every
   log "under a path a live tracked document cites"; `cited` is that rule, applied to whole entries.
2. **The KEEP list is a file**, `scripts/artifact_cleanup_keep.txt`, one path and its reason per line. Decision 4's July items
   (`rust/target/generated_logs/spine_bench/`, `termlit_emission/bench/`, `reprofile*/sample*_raw.txt`, `regex_parser.<hash>.rs`)
   are found nowhere under `rust/target` outside `debug/` and `release/` (searched 2026-11-19; the one match is a mirror
   export's copy of the tracked `docs/tasks/artifacts/spine_bench/` sources); `preserved_probes/` and `CARGO_HOME` are outside it, so
   the tool cannot reach them.
3. **The gate caches** (`parse_harness_*`, `ebnf_frontend_build`) are working sets the gates rebuild; they are removed with
   `apply --allow-cited` when the disk needs room, not by default (the 2026-11-12 pass removed them and the gates had
   rebuilt them by 2026-11-13).
4. The addendum of 2026-11-05 is now code: every gate stops the deletion, and the handle reading is valid only if it lists
   the tool's own process.
5. **Corrected the same day, by the first pass through the tool (`PGEN-OPS-MEMSAFE-0039`): Decision 5's extension of 2026-10-19
   says "`cargo sweep` does not recurse into nested targets — measured". For cargo-sweep `0.8.0` run from `rust/`, it does:
   `cargo sweep --time 1 --dry-run -v` names every Cargo profile directory below `rust/target`, 42 of them in 21 top-level
   entries, the deepest eight levels down, and the sweep of 2026-11-19 changed directories inside six of those nested targets.
   It removes only the hashed artifacts Cargo's fingerprints show unused for a day; every binary a tracked file names inside
   them was present afterwards. The tool now takes the sweep's reach from that listing and gates every directory of it.

## Addendum 2026-12-01 — nine days without a pass, and the director asked again (`PGEN-OPS-MEMSAFE-0043`)

The pass before this one was 2026-11-22. On 2026-12-01 the director measured the repository folder at 234.9 GB, 220.1 GB of it
under `rust/`, and asked for the clean-up. `python3 scripts/artifact_cleanup.py census` had read `due=yes` at every resume since
2026-11-23 and I did not run it. The pass then took `rust/target` from 312.5 GB to 38.0 GB; `rust/target/debug` alone held
213,480 MB. **Rules from it:**

1. `census` is the first command of a resume and the last before a handoff. When it reads `due=yes`, the pass (`apply --stray`,
   `sweep`, `record --summary`) runs in the same turn as the next commit of a slice, right after it. It does not wait for a quiet
   day: it needs a clean tree and no build of this project, which is what the minute after a commit is.
2. The one-day sweep does not hold the debug cache. Measured twice: 3 GiB of 103 GB on 2026-11-13, 9,752 MB of a 248,261 MB
   reach here. A slice that builds many candidates (thirteen in the regex release of this day) leaves a set of test binaries per
   candidate, all younger than a day. At the commit of such a slice, or when `census` shows `rust/target/debug` above 60 GB, its
   Cargo caches are removed whole (`deps`, `incremental`, `.fingerprint`, `build`, `examples`), under the gates of the tool. The
   price is one build from nothing. The binaries at the top of `debug/` stay, and the ceremony's pinned binaries are verified
   after it (`scripts/sv_ceremony_binaries.sh restore`).
3. A slice deletes its own copies at its commit: binaries, copies of a generated parser, logs of a regeneration. Its scripts,
   facts files and result tables stay.
4. The safe inventory gains one class, measured in this pass (37,876 MB, 342 paths, nothing a tracked file names): inside a
   scratch entry whose newest file is older than three days, a nested Cargo target, a Mach-O binary, archive or object of 1 MB or
   more, a `.rs` file of 20 MB or more, a `.log` or `.bin` file of 20 MB or more. Not `generated_logs`, not the KEEP list, not
   `engine_mini`, `lowmem` or `lr_ab_arms` (a tracked procedure or card reads them), and not a path a tracked file names exactly.
5. A gate is never a check piped into `grep -q` under `pipefail`: `grep` closes the pipe at the first match and the check's
   broken pipe reads as a refusal. The hand-written script of this pass refused twice with the check green. Capture the check's
   output, then read its exit code and its text (addendum 2026-11-05 said what a gate must stop; this is how one must be read).

The tool has no step for rules 2 and 4 yet: leaf `OPS-MEMSAFE.13`. (Done 2026-12-15, next addendum.)

## Addendum 2026-12-15 — the director asked a third time; the rules are steps of the tool now (`PGEN-OPS-MEMSAFE-0059`)

The director measured the repository at 164.7 GB, 149.6 GB under `rust/`. Rule 2's threshold (60 GB in `rust/target/debug`) had been
passed and nothing said so. What changes:

1. **The pass is** `census`, `apply --stray`, `caches`, `prune`, `sweep`, `record --summary`, all of `scripts/artifact_cleanup.py`, in the minutes
   after a commit. `census` prints `due=yes` for the record's age or for the size of `debug/`, and `why=` says which.
2. **`caches` replaces rule 2's removal as the usual step.** It takes the incremental state and the loose object files, which held
   67 of the 79 GB, and leaves what Cargo tracks. `caches --whole` is rule 2's form, for a pass that needs the rest.
3. **`prune` is rule 4**, with a tier for entries older than 14 days (logs, parser copies and `.bin` files of 1 MB or more).
4. **A path that a tracked file writes out is refused by the tool**, `--allow-cited` or not. Rule 4 said it in prose, and the pass
   of this day took nine such files because the one who ran it had not read that far. `--allow-named` passes the gate, after
   the text that names the path is repaired. Rule 4's excluded entries are rows of the KEEP file, `engine_mini` excepted: its
   tree is rebuilt by `scripts/engine_mini_tree.sh`, and its build cache is a cache.
5. **A leaf that would have kept the director from asking is not "not blocking".** `.13` waited two weeks under that word.
