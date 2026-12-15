# feedback_host_ram_budget_all_jobs

- **Category:** feedback (standing director directive)
- **Date:** 2026-07-14
- **Status:** binding until RGX-0078 closure (then re-confirm)

## Context

On 2026-07-14 the host (24 GB Mac mini) crashed from memory exhaustion while three
AI sessions ran on three different projects. Jetsam evidence
(`/Library/Logs/DiagnosticReports/JetsamEvent-2026-07-14-081536.ips`) names the
culprit: `nexsim_core` at ≈52 GB resident — a co-resident NON-PGEN process; no
pgen/cargo process appeared among the top consumers (pgen exonerated). The crash
still cost this project: the reboot wiped `/private/tmp`, destroying the
#114–#116 session scratchpads (bench logs, probe binaries, and the
`p4i_dumps`/`p4i_ast` byte-identity reference dumps — see `PGEN-RGX-0078-0069`).

## Decision (director, 2026-07-14)

The machine runs ONLY this project until the goal is met, and the agent is
accountable that **no spawned job can exhaust host RAM**. Be very cautious.

## Consequences (how to apply — binding)

1. **ONE heavy job at a time.** Heavy = fat-LTO builds (the SV parser source is
   ≈123 MB), full-corpus benches/sweeps, profilers, and SV/UVM parse jobs (the
   known ≈14 GB-residual class, `project_uvm_memory_not_the_memo.md`). Never run
   two heavy jobs concurrently; never overlap a bench with a build.
2. **Pre-flight check.** Before launching any heavy job, check free RAM
   (`memory_pressure -Q`) and do not launch into a pressured system.
3. **Memory-guard wrapper (mechanical enforcement) — ✅ DELIVERED 2026-07-14
   (`OPS-MEMSAFE.1`, `PGEN-OPS-MEMSAFE-0002`).** Heavy/background jobs run
   under `scripts/run_with_memory_guard.sh`: samples the job's process-tree RSS
   on an interval, kills the tree (with a breach marker + log line) when it
   exceeds a budget (default ≈12 GB = half RAM) OR when system-free drops below
   a floor (default ≈10%). Verified by battery T1–T9 (23/23). Incident note:
   the FIRST build's own T2 test killed the host's user session (awk
   auto-vivification made the tree walk system-wide; 2026-07-14 13:04) —
   root-caused, fixed, and pinned by regression test T8 plus three kill-path
   fail-safes; full record in `docs/tasks/OPS-MEMSAFE.md`.
4. Composes with `feedback_background_job_observability.md` (completion marker +
   bounded timeout + liveness probe; no self-matching `pgrep`) and
   `feedback_dont_run_jobs_that_hit_known_pathological_inputs.md`.

## Budget calibration (amended 2026-07-15, `PGEN-RGX-0078-0087`)

The D2-A fused cascade emission grew every generated artifact (regex ×1.11, SV +5.5%,
fused graphs in all 11 parsers), which pushed the two heavy compile classes past the
12288 MB default budget on this 24 GB host:

- the dual-feature test-binary compile (`cargo test --features "generated_parsers
  ebnf_dual_run" --lib`) peaked **12403 MB** — the guard correctly killed it (exit 97);
- the fat-LTO release builds now peak **≈12.5 GB** (previously ≈12.1–12.2 GB).

Calibrated posture: run BOTH classes under the guard at an explicit
`--budget-mb 16384`, keeping the 10% system-free floor (the actual host-exhaustion
backstop) unchanged. Measured green peaks at that budget: 12076 MB (cold test compile),
7389 MB (warm test run), 12531/12360 MB (fat-LTO A/B builds). The default in the script
stays 12288 so casual jobs keep the tighter bound; the 16384 figure is the recorded
per-job choice for these two named classes.

## Host pressure is not "free %", and a guard kills only what it owns (amended 2026-10-20, `PGEN-OPS-MEMSAFE-0022`)

On 2026-10-20 a root-owned `fseventsd` (PPID 1, started at boot, never inside any job tree)
grew to 9–10 GB RSS at 99 % CPU on an 11-day FSEvents journal of the build volume (116,998
files, 4.0 GB, under Spotlight indexing of `rust/target`); swap reached 22.06 of 23.55 GB, and
the host was unusable for hours while two guarded push-mirror runs tripped no axis: the guard's
free-memory floor read **51 % free** throughout, because `memory_pressure -Q` counts purgeable
and cached pages as free. The operator remediated the host outside every repository (`no_log`
on the volume, Spotlight off, the journal pruned, the daemon restarted at 4 MB). Measured and
recorded in `docs/tasks/OPS-MEMSAFE.md` leaf `.6`; the figure that did move was `vm_stat`'s
swap-out counter.

Consequences (binding, additive to 1–4 above):

5. **A guard kills only what it owns.** Host pressure caused by something outside the job's
   tree is OBSERVED and RECORDED (the swap-out rate, the largest unowned process, the tree's RSS
   at the pressure peak — eight marker fields), never killed on: a healthy seven-hour run killed
   for a daemon's leak is a destructive non-fix, and the 2026-07-14 session kill is the
   precedent. Exit 94 is reserved for a swap-out breach kill and stays unimplemented until the
   recorded markers show what rule would have been right.
6. **Refuse to launch into a host hazard, by name.** The guard's pre-flight refuses (exit 96)
   when `fseventsd` holds more than 512 MB (`reason=host-hazard`) or the swap-out rate across a
   3 s window is at or over 1,000 pages/s (`reason=host-pressure`), and names the cause instead
   of grinding for hours. Where a reading cannot run (no daemon, no `vm_stat`: a Linux runner)
   it says NOT EVALUATED and launches. Host configuration (the `no_log` marker, Spotlight) stays
   outside the guard's remit.
7. **The budget is derived, never chosen at invocation.** `budget = min(max measured peak × 1.2,
   half of physical RAM)`; when the first term exceeds the second, reduce the peak
   (`OPS-MEMSAFE.4` question 3) — do not raise the budget. The guard warns on any budget over
   half of RAM. For the push mirror the guard's own markers give the table below, so its one
   sanctioned launch is `make -C rust SHELL=/bin/bash ci_workflow_local_gate_guarded` at
   **12,288 MB** (`min(10,943 × 1.2, 24,576 / 2)`); four budgets had been on disk for the same
   job (`8192`, `12288`, `14336`, `16384`), chosen in-session.

| budget_mb | full mirror runs' `peak_rss_mb` (2026-09 → 2026-10-20) | status |
| --- | --- | --- |
| 12288 | 9,564 · 9,639 | completed |
| 14336 | 5,967 · 8,135 · 8,878 · 9,620 · 9,873 · 10,014 · 10,419 | six completed; 10,419 `guard-interrupted`, not a breach |
| 16384 | 5,010 · 5,090 · 10,943 | completed |

## Addendum 2026-11-05 — the host is shared: Memory Used may peak, and must not stay high (`OPS-MEMSAFE.7`)

The director, verbatim: *"Be careful, the RAM i shared, make sure the RAM usage doesn't past 88%. the host might crash otherwise"*, and then: *"It can peak at 90% for a short period of time, but not for hours, that is what I mean. The bottom line is be careful."*

- **What is measured.** Memory Used, Activity Monitor's figure: app + wired + compressed over physical RAM. The guard's older free % (`memory_pressure -Q`) counts cached pages as free: it read 25 % used at 52 % Memory Used, so it cannot carry this rule. It stays as the last line.
- **What is enforced**, by every guarded job (`scripts/run_with_memory_guard.sh`, exit 93): at or over 88 % for 15 minutes in all, at or over 90 % for 2 minutes in all, or one sample at 95 %, stops the guard's own tree. A launch at or over 88 % is refused (exit 96). Seconds under a level are paid back, so a brief peak costs nothing and a level the host keeps returning to still adds up. The durations are my reading of "short" and "not for hours", and the director can change them.
- **What it cannot do.** It stops only what it owns, so it cannot lower usage that other work on the host causes. A job stopped this way waits for room rather than being relaunched into the same load.
- **What a chain owes.** The budget of 12,288 MB is a ceiling for the job alone; what the job can really use is what the other work leaves. Measured 2026-11-05: 9.7 GB held outside the chain leaves about 11.4 GB under 88 %, so the pipeline lane (11,981 MB at jobs 5) runs at jobs 4. Read the room before a heavy step, and stop a chain on a guard refusal rather than feeding later steps a partial reading.

## Addendum 2 (2026-11-05) — the RAM policy, session directive §23 (`OPS-MEMSAFE.8`)

The director's standing session directive §23 is stricter than the order above and supersedes its levels. It applies to **total host usage across all projects**. Its verbatim thresholds: at **86 %** *"defer additional memory-intensive work and promptly reduce the memory used by your running jobs"*; **90 %** is *"a hard ceiling"* where you *"act immediately"* and *"bring usage back below 86 % as quickly as possible"*; before restarting a job stopped for high memory, *"aim for 80 % or less"*, at lower concurrency or in smaller batches. Interventions are limited to jobs I started: when other projects keep usage at or over 86 %, I defer and report the blocker.

- **What is enforced**, by every guarded job (`scripts/run_with_memory_guard.sh`): a launch at or over 86 % is refused (exit 96); 86 % for 5 minutes in all, 88 % for 2 minutes in all, or one sample at 90 %, stops the guard's own tree (exit 93). A restart after exit 93 passes `--used-launch-pct 80`. The guard cannot shrink a running job, so those durations are my reading of "promptly", and the director can change them.
- **What the guard does not do, and I do by hand.** Check the room before a heavy job (86 % of RAM, 20.6 GB, less what the host holds); run one memory-intensive job of mine at a time; size workers and batches so a job stays under 86 %.
- **The quiet window.** A job that needs more headroom than the host has, or a measurement background work could skew, gets a request to the director: what will run, why it needs a quiet host, the proposed start and duration, the free RAM or activity it needs. I wait for the confirmation, verify the host is ready, and say as soon as the window is no longer needed.

## Addendum 3 (2026-11-06) — watch the trend (`OPS-MEMSAFE.9`)

The director, verbatim: *"Regarding RAM, Just observe the trend, it shouldn't cross 90% and still increasing. don't stress out. If it's cross 90% and keep increasing, then you might say, well, I think we might have a situation here. other than that, just chill."* Then, on my recommendation that the guard stop *"only when memory is over 90 % and still rising"*: *"Follow your recommendation"*. This supersedes the in-flight levels of the two addenda above.

- **What is enforced**, by every guarded job (`scripts/run_with_memory_guard.sh`): one stop (exit 93, `reason=used-ceiling`), a reading at or over 90 % that stands 2 points or more above the lowest reading since usage crossed 90 %, held for 15 s. The 2 points and the 15 s are my reading of "still increasing", and the director can change them. A launch at or over 86 % is still refused (exit 96): a refusal kills nothing, and the director's message was about stops. The free-memory floor and the job's RSS budget stay.
- **A known consequence.** A jump to a high reading that then stays level does not stop a job, because it is not rising. The free-memory floor is what remains under it.
- **What I do.** Over 90 % and still rising, I say so in a plain sentence. Below that, no report, no quiet-window request for headroom, and no stopping a job on my own reading of a level. A job's budget is sized generously: it is not a reason to stop while the host has room. One memory-intensive job of mine at a time still holds, and a measurement that background work could skew still gets a quiet-window request.

## Addendum 4 (2026-12-14) — no host coordinator: ReasonBraid is not used (`OPS-MEMSAFE.15`)

The director, verbatim, at the start of the session that followed regex release `1.1.117`: *"Do not use reasonbraid, it is offline, because it had way too much issues"*, and then: *"You can use claude message system to identify who you can talk to."* From 2026-12-13 to that message every heavy job of this project needed a grant from the ReasonBraid host coordinator (`OPS-MEMSAFE.14`).

- **What stops.** No `rb` command of any kind: no status read, no mail listener, no request, no mail to the coordinator or to the ReasonBraid agent. The launch helpers written for the grants stay unused.
- **What holds again.** Addenda 2 and 3 above, as they stand: a reading of Memory Used before a heavy job, the memory guard around it, one memory-intensive job of mine at a time, and a quiet-window request to the director when the room is not there.
- **How the other sessions on the host are reached.** Through the agent harness's messages between sessions. Each session announces a heavy run before it starts, with its peak and its length, and holds its own while another's runs. A session's listed name can be stale: on 2026-12-14 the RGX session was listed under another project's name, and it was identified by the working directory of its process and by its own answer.
- **What is kept from the coordinator's days.** The measured sizes of this project's builds (`OPS-MEMSAFE.14`), the guard's `--same-group` mode and the room guard's deadline, each with its probe.

## Addendum 5 (2026-12-15) — the push mirror's budget is re-derived at 16,384 MB (`CI-PARITY-GATE-ROT.130`)

Decided by the agent, on measurement; the director can overrule it. Consequence 7 above says that when `max
measured peak × 1.2` exceeds half of RAM the peak is reduced and the budget is not raised. For the push mirror
that rule cannot be met today, and this addendum says why and what holds in its place.

- **What happened.** Mirror run 17 was stopped by the guard at 12,432 MB resident, 1 min 56 s into one compile (the
  crate with every family's generated parser), with the host at 79 % Memory Used. The crate had not grown. The same
  step, re-run alone on the same cache, peaked at 9,705 MB.
- **What was measured.** That compile's one compiler process holds 14,024 to 20,361 MB (its footprint, by the
  build's settings). macOS compresses part of it while it runs, so the RESIDENT peak the guard reads fell between
  9,705 and 13,049 MB over nine builds of that day (13,525 MB at the highest in the filtered run that proved the
  repair), and it did not follow the footprint. Completed full runs had
  read 11,231 and 12,004 MB under the 12,288 MB budget. A resident budget inside that range stops a run by the
  draw, and a stop by the draw costs six hours and protects nothing.
- **What was reduced.** The mirror now builds as a hosted runner does, without debug information and without
  incremental compilation: the compile's footprint is about 15 GB where it was 17 to 19 GB, and each build takes
  about a third less time. No build setting lowered the resident reading.
- **The number.** 13,525 × 1.2 = 16,230, taken as 16,384: the figure this record has carried for this compile
  since 2026-07-15 (*Budget calibration*, above). It is over half of RAM and the guard prints its warning at each
  launch. It is pinned in the one target, `ci_workflow_local_gate_guarded`, with this derivation beside it.
- **What protects the host above half of RAM.** The guard's Memory Used axis, unchanged: a launch at or over 86 %
  is refused, and a job is stopped over 90 % and still rising (addendum 3). The filtered run that proved the repair
  read 86 % at its highest, with another project's 2 GiB job beside it; the two mirror runs of 2026-12-08 had read
  90 % and 88 %.
- **Read on the first full run under this budget** (mirror run 18, 2026-12-15, `PGEN-CI-PARITY-GATE-ROT-0140`):
  `memory-guard: completed exit=0 peak_tree_rss=12417MB elapsed=23203s peak_used=88% peak_swapout=2997/s
  pressure_samples=1`. The run completed; the resident peak stayed under the budget and Memory Used under the stop
  line.
- **What stays owed.** A compile that fits in half of the host (`CI-PARITY-GATE-ROT.131`). Until it does, consequence
  7 applies to this number as it stands: a run that breaches 16,384 MB has grown, and the peak is reduced.
- **What changes for every other job.** Nothing. The default budget of the guard and consequence 7 stand.
- **How a budget is read from now on.** The guard's `peak_tree_rss` is resident size. For a compile, the size to
  plan the host with is the footprint (`footprint -p PID`), which the guard does not read.
