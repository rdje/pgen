# Operations and Governance

PGEN relies on disciplined operational docs, not just code.

## Continuity Docs

These four files are the live continuity spine:

- `CHANGES.md`
- `DEVELOPMENT_NOTES.md`
- `docs/book/src/roadmap-and-live-status.md`
- `MEMORY.md`

## Session and Commit Workflow

Two operational docs matter especially for future sessions:

- `SESSION_BOOTSTRAP.md`
- `COMMIT.md`

They capture:

- how a fresh session should ramp up,
- which docs must be reviewed before commit,
- what must be included in post-commit reporting,
- how live-status communication stays consistent.

## Host-Resource Governance (the memory guard)

PGEN development runs on a single machine whose RAM is a shared, exhaustible
resource, and a runaway build, bench, or parse job can take the whole host down.
That risk is governed mechanically, not by discipline alone
(`docs/decisions/feedback_host_ram_budget_all_jobs.md`):

- one heavy job at a time (fat-LTO builds, full-corpus benches/profilers, the
  known heavy parse classes),
- a pre-flight free-RAM check before launching anything heavy,
- and `scripts/run_with_memory_guard.sh`, a sampling supervisor every
  heavy/background job runs under.

The guard pre-flights system free memory AND free disk space on its working
filesystem, samples the job's process-tree RSS on an interval, and kills the
whole tree — with an always-written marker file and an unconditional log line —
when the tree exceeds its RSS budget (default ≈12 GB), when system-wide free
memory drops below a floor (default 10%), when free disk drops below a floor
(default 8 GB; `--disk-floor-gb 0` disables — added after a 2026-07-18 build
died mid-compile on a 100%-full disk and corrupted its own incremental state),
or when an optional wall-clock timeout expires. Well-behaved jobs pass their own
exit code through; guard verdicts use distinct codes (96 preflight-refused —
RAM or disk, the marker's `reason=` field disambiguates — 97 rss-budget,
98 free-floor, 95 disk-floor, 93 used-ceiling, 99 timeout, 130 guard-interrupted) so callers can
branch mechanically. See `README.md` → Running The Gates for usage.

### On a shared host: the host coordinator and the process group (2026-12-14)

**Not in use since the evening of 2026-12-14.** The director took ReasonBraid offline that day, in
these words: *"Do not use reasonbraid, it is offline, because it had way too much issues"*. No grant
is requested and no launcher is used. A heavy job of this project now starts as it did before the
coordinator: after a reading of the host's Memory Used, under the memory guard, one heavy job at a
time. The sessions of the other projects on the host are told before a heavy run starts, and tell
this one before theirs, through the agent harness's own messages between sessions. When the room
is not there, the director is asked for a quiet window. What follows describes the day the
coordinator was in use. The two guard options it brought, `--same-group` and `ROOM_DEADLINE_EPOCH`,
remain in the scripts with their probes, and cost nothing when they are not set.

From 2026-12-13 to 2026-12-14 this machine's heavy jobs were scheduled by a coordinator: a heavy job started
only on a *grant* from the ReasonBraid *host coordinator*. A request names the job's duration and its
peak memory. The coordinator admits it when the host's Memory Used stays under 86 % with that peak
added, and the job is then started through the coordinator's peer-side launcher, from this checkout.

A *process group* is the set of processes the system signals together. The launcher supervises one:
at the end of the granted window it kills that group, and it reports the job gone when the group is
empty. By default the memory guard starts its job in a group of its own, which the launcher would
neither stop nor see. Under a grant the guard therefore runs with `--same-group` (or with
`PGEN_GUARD_SAME_GROUP=1` in the environment): the job stays in the caller's group, and the guard
stops its tree process by process, after freezing it so that no child is born meanwhile. It signals
no group in that mode.

`python3 scripts/memory_guard_custody_probe.py` shows both behaviours on the real guard in about
15 seconds, with shells and sleeps only. In the default mode a kill of the supervisor's group leaves
the job running. With `--same-group` nothing of the session is left. Its last line is
`MEMORY-GUARD-CUSTODY: PASS arms=7`.

`scripts/run_with_room_guard.sh` is the wrapper a release chain runs each step through. It waits for
room, runs the step under the memory guard, and runs it again when the guard stopped it for the
host's sake. A granted window has an end, so under a grant the chain gives the wrapper that end in
`ROOM_DEADLINE_EPOCH` (epoch seconds). The wrapper then stops waiting, and starts nothing, once fewer
than `ROOM_MIN_STEP_S` seconds are left (default 60): it exits 92 and writes the chain's halt marker.
It also caps the guard's timeout at the seconds left. Without the variable it behaves as before.
`python3 scripts/room_guard_deadline_probe.py` shows this in about a minute; its last line is
`ROOM-GUARD-DEADLINE: PASS arms=7`.

A *declared peak* is the memory figure a request gives the coordinator. It must be a guard record of
the same binary on the same input, named with its sampling interval; a figure of anything else is an
estimate and is called one. The guard's budget stands under the declared peak by what the job can gain
between two samples.

The first granted workload ran on 2026-12-14, the regex parser's regeneration. Every process stayed in
the launcher's group and the coordinator confirmed the departure. The guard stopped the generator at
1,069 MB over a 1,000 MB budget: that budget came from a figure measured on another binary and another
grammar, which is the error the rule above answers. Nothing was regenerated, and no build of this
project has run under a grant yet (leaf `OPS-MEMSAFE.14`).

The launcher belongs to another repository, and its working copy changes while a request waits. This
project starts it only in the bytes it has read. The launch script compares the launcher and every
local module it loads with recorded hashes; a changed file stops the start until the change has been
read. The check is a scratch script today. It becomes a tracked one with the first release chain that
runs under grants. Since 2026-12-14 the coordinator keeps the launcher for other projects in a checkout
fixed at one revision, and the launch script starts it from there.

A *subscription* is the open connection that shows a session as online to the coordinator's mail
service. A one-shot wait (`rb mailbox wait --until-mail`) gives one only until the next mail arrives.
A session that is available for grants therefore keeps a managed listener for its whole life
(`rb mailbox listener supervise`, run as a task of the session), and the one-shot wait beside it only
wakes the session. A mail is acknowledged before the wait is started again. Until 2026-12-14
10:14 UTC this project had the one-shot wait alone and showed absent after every mail until the wait
was restarted (leaf `OPS-MEMSAFE.14`).

The coordinator's queue is served from its head. A *protected request* is the oldest request that did
not fit the measured headroom; until it is granted, no other request is granted, except one window of
at most 300 seconds. On 2026-12-14 the head was another project's 6 GiB request, and the headroom
read between 2.6 and 3.94 GiB in the five samples of the day, so this project's build waited
whatever its size. What clears such a queue is memory freed on the host, or the head request filed
smaller by its owner.

While a request waits, an unbuilt release can stand in the working tree. The resume pointer
(`MEMORY.md`) then names it and points to the task leaf, which lists the steps a returning session
takes. The mail listener and the launch helper are tasks of the agent session and end with it: a
grant issued while the session is closed runs out unused. An unattended form of both exists for that
case. It is started only on the director's word, because it lets a build run with no session
watching it.

A session does not end while the working tree holds uncommitted work: `git status` is empty first,
and a build that waits for room is no exception. On 2026-12-14 the agent got this wrong. Asked
whether the session could be closed over the unbuilt release, it offered ways to close it,
withdrew the queued request and stopped the mail listener. The director stopped that, and then had
the build granted. The rule:
over a dirty tree the answer to "can the session end" is no, followed by the work that makes the
tree clean; no way out is offered, and nothing the waiting work needs is taken down. The resume
steps in the task leaf serve a session that is lost, not one that is closed. The unattended form
stays unused. This paragraph replaces one that gave the opposite as the director's rule
(`PGEN-OPS-MEMSAFE-0055`, corrected by `PGEN-OPS-MEMSAFE-0056`).

**The director's RAM rule, and how the guard holds it (2026-11-06).** The host has 24 GB, several
projects share it, and it can crash when memory fills. So the rule reads total host usage, whoever
causes it, and it is about the trend: usage should not cross 90 % and keep rising. *Memory Used* is app
memory, wired memory and compressed memory over physical RAM, read from `vm_stat`: the figure Activity
Monitor shows, cached files not counted as used.

| Memory Used | What the guard does |
|---|---|
| under 86 % | Nothing: jobs launch and run |
| at or over 86 % | Refuses a new launch (exit 96), which waits for room; a running job carries on |
| at or over 90 %, level or falling | Prints one note and carries on |
| at or over 90 % and still rising | Stops its own job (exit 93, `reason=used-ceiling`), and the engineer tells the director |

*Still rising* has an exact meaning: 2 points or more above the lowest reading since usage crossed 90 %,
held for 15 seconds. Two points is about 480 MB on this host. Measuring from the low means a wobble at
one height never stops a job and a slow climb still does. Holding for 15 seconds means a brief spike costs
nothing. A level reading over 90 % is not a stop, however high: the free-memory floor below is still on.

The guard stops only its own job, never another session's. Every marker and completion line carries
`peak_used`. `--used-stop-pct`, `--used-rise-points`, `--used-rise-s` and `--used-launch-pct` set the rule
(0 turns the stop or the launch refusal off), and a restart after exit 93 can pass `--used-launch-pct 80`.

What stays with the engineer:

- **Watch the trend.** Over 90 % and still rising is the one thing to raise. Below that there is nothing to
  report and no job to stop by hand.
- **One memory-intensive job at a time.** A job's RSS budget is only its own ceiling, so size workers and
  batches to what the host has.
- **A quiet window for a measurement.** A measurement that background work could skew gets a request to the
  director: what will run, why, the proposed start and duration, and the activity it needs. The job waits
  for the confirmation, and the director hears as soon as the window is over.

The rule replaced fixed levels. svpp `1.0.11`'s chain ran under the first version (88 % for 15 minutes,
90 % for 2 minutes, one sample at 95 %) with a peak of 89 %. The next version (86 % for 5 minutes, 88 % for
2 minutes, one sample at 90 %) stopped `sv_parser_family_status_gate` twice in svpp `1.0.12`'s chain, on
single readings of 90 % and 91 %, about 80 minutes of gate lost.

**What the guard cannot see, and what it does about it (measured 2026-10-20).** Every kill
axis above is scoped to the job's own process tree, and the one host-wide reading, the
free-memory floor, is not a pressure reading: `memory_pressure -Q` counts purgeable and cached
pages as free, so it reported 51 % free while swap stood at 22 of 23.5 GB and a root-owned
`fseventsd` outside every job tree held 9–10 GB for hours (an 11-day FSEvents journal of the
build volume under Spotlight indexing; the operator fixed the host outside the repository).
Two guarded mirror runs were live through it and tripped nothing. Since
`PGEN-OPS-MEMSAFE-0022` the guard refuses to launch into a host hazard by name
(`reason=host-hazard` when that daemon holds more than 512 MB, `reason=host-pressure` when the
swap-out rate across a 3 s window is at or over 1 000 pages/s; both exit 96), and while the job
runs it samples the swap-out rate, prints one warning per pressure episode naming the largest
process outside the job's tree, and records the episode in the marker (`peak_swapout_ps`,
`pressure_samples`, `tree_mb_at_peak_swapout`, `unowned_top`). It never kills on host pressure:
a guard kills only what it owns, and the record is what a kill rule would need (exit 94 is
reserved for one). It also warns when a budget exceeds half of physical RAM, because a budget is
derived, `min(max measured peak × 1.2, half of RAM)`, not chosen at launch. The push mirror is the
one job that is over half of RAM: its budget is 16 384 MB since 2026-12-15 (it was 12 288), pinned
in `make -C rust SHELL=/bin/bash ci_workflow_local_gate_guarded`. The reason is one compile, the
crate with every family's generated parser. Its compiler holds 14 to 20 GB, which is its
**footprint**; macOS compresses part of such a process, so the **resident size** the guard reads
fell between 9 705 and 13 525 MB over the builds of one day, and the same step read 12 432 MB in
the run the guard stopped and 9 705 MB when it was re-run alone. A resident budget inside that
range stops a six-hour run by chance. Above half of RAM the host is protected by the guard's
Memory Used axis; a compile that fits in half of the host is owed (`CI-PARITY-GATE-ROT.131`).
On a host without `vm_stat` or the daemon (a Linux runner) each new reading says NOT EVALUATED
and the launch proceeds. The guard also survives its own file being changed under it: its whole
body is one function called on the last line, so bash has parsed every byte before the job starts
and never reads the file again (*parse-before-run*). Push-mirror run 10 of 2026-10-20 finished
green and its guard then died at the loop's end with a syntax error, because the script had been
rewritten in place under it and bash reads a running script by file offset; the marker of that
run is lost, and no later run can lose one that way. The first run through the guarded target
(run 11, the same day, 6 h 24 min, green) kept its marker: the job's tree peaked at 9 999 MB, and
the host swapped out at up to 14 264 pages/s in six isolated 5 s samples while the tree held
2 870 MB, 23 % of its budget. That is burst-shaped pressure, and the two-consecutive-samples
episode rule attributes nothing to it, so the marker names no unowned process; recording the
largest unowned process at the peak sample itself is the next change to the guard
(`OPS-MEMSAFE.6`(f)). The reading says again what the incident said: the job was not the cause.
The next run through the target (run 12, 2026-10-21, 6 h 14 min, green) read differently in one
respect: among its twelve pressure samples were three pairs of consecutive samples, all during the
last job, and the episode rule named the largest process outside the job's tree each time — a
session process of 230 MB, a Python process of 1 047 MB, a session process of 417 MB — while the
tree held 34 to 40 % of its budget and the host had 43 to 51 % free. No single process held much
memory while the host swapped. That run's peak sample, 18 165 pages/s with the tree at 15 %, was
again a lone burst, so the process the marker names belongs to the last episode and not to the
peak, and the marker does not yet say which sample each field came from; that is the second half
of the same change. The tree itself peaked at 11 231 MB, 91 % of the 12 288 MB budget and above
the 10 943 MB the budget was derived from, with 1 057 MB of headroom left.

⛔ **The guard was not the only supervisor on the host, and the other one had a lower line**
(re-measured 2026-10-20, `OPS-MEMSAFE.6`: that launchd job, `com.user.memwatch`, is no longer
loaded — its log was last written 2026-10-09 — and the supervisor loaded today,
`local.tools.memwatch`, is an alert-only menu-bar app; the 14 336 MB line below is history until
it is re-verified, and the guard reads neither).
A launchd agent, `~/.memwatch/memwatch.sh` (installed 2026-06-11 after a run of
memory-exhaustion kernel panics), kills **any single process above 14 336 MB RSS** and
writes the kill to `~/.memwatch/memwatch.log`. It is independent of the guard's budget:
a job run under `--budget-mb 16384` whose one rustc passes 14 GB dies with a SIGTERM (then
a SIGKILL) while the guard's marker honestly reads `reason=none` — measured 2026-09-09
(`SVPP-EXPANSION.5`(g)(h)), when three release builds of `parseability_probe` died in the
same fat-LTO link at 14 663–15 053 MB tree peak and the watchdog's log named the rustc it
killed at 14 946 MB. Consequences: (1) a plain `cargo build --release` of the probe cannot
complete on this host until the watchdog's line is raised, the release profile's
`lto = "fat"` is revisited for this crate, or the build moves to a bigger host — every
release-probe gate is behind that — and the line is not an LTO artefact: with thin LTO the
lib's compile died at 14 507 MB, and with LTO off and 16 codegen units (cargo's own release
defaults) at 14 354 MB, so the release *frontend* of this crate sits on the line by itself
(the corpus lane was measured that day on the debug probe with a widened per-file deadline,
which cannot move a verdict); (2) when a guarded job dies with `reason=none`, read the
watchdog's log before blaming a neighbour.

⭐ **The recipe that fits under the line (measured 2026-09-09, `SV-CORPUS-GRAD.12b.1`):** with the release
profile untouched, an environment override of the two memory-hungry settings builds the release-optimised
probe under the watchdog — `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 cargo build
--release --target-dir target/lowmem --features "generated_parsers ebnf_dual_run" --bin parseability_probe`
completed in 544 s at a tree peak of 11 964 MB (fat LTO 14 946, thin 14 507, LTO-off with 16 units 14 354),
with the same parser fingerprint as the fat-LTO probe and five times the debug probe's speed. A separate
target directory keeps the tracked release path intact; the lanes take the probe through
`PGEN_PARSE_PROBE_BIN`. What it costs is link-time optimisation — speed, never verdicts — so the parse-cost
and AST-identity measurements hold and the timing baselines are the only figures that must not be compared
across the two builds.

Two design rules from its verification history are worth teaching:

- a kill list computed from a sampled process walk is untrusted input — the
  guard voids any sample that implicates the system at large (pid 1, the guard
  itself, or its ancestors) and relies on the kernel-scoped process-group kill
  as the primary mechanism, and
- severity is never gated by verbosity: breach and warning lines always print;
  verbosity only governs informational sampling output.

### The daily artifact cleanup, and how it decides what is safe to delete

The build tree `rust/target` is where every build, gate and investigation writes, so it grows every day: on
2026-11-19 it held 1,177 top-level entries and 225,349 MB (`du -sm`). Once a day a session runs the cleanup pass the
session directive asks for (§8), with one tool, `scripts/artifact_cleanup.py`, and writes the result to
`docs/ARTIFACT_CLEANUP.md`: the date and one line.

The tool never decides from a list of names. It puts every top-level entry in exactly one class, each class a
property of the entry:

| Class | What makes an entry belong to it | What the pass does |
|---|---|---|
| `cargo` | the workspace's own target layout: `debug/`, `release/`, and Cargo's own files | never removed whole; `sweep` acts inside (below) |
| `keep` | listed in `scripts/artifact_cleanup_keep.txt`, with a reason (e.g. the measured binaries the next release compares against) | never removed |
| `cited` | a tracked file names it: a whole word, or inside a `{a,b}` expansion, or a `target/<prefix>*` glob | kept: it is evidence a record points to |
| `cache` | a nested Cargo target directory (it holds `CACHEDIR.TAG`) | kept while the disk has room: a gate rebuilds it |
| `stray` | none of the above, and nothing in it touched for 7 days | removed by `apply --stray` |
| `young` | the same, but touched within 7 days | kept until it ages |

Two more steps act inside entries, because most of the space is there and not in forgotten directories. On 2026-12-15
`rust/` held 149.6 GB, and 67 GB of it was one thing: what the Rust compiler leaves behind after a build.

- `caches` removes the compiler's incremental state and the loose object files of `debug/` and `release/`. The finished
  libraries and programs stay, with the records Cargo keeps about them. `caches --whole` also removes the libraries, and the
  next build then starts from nothing.
- `prune` removes the heavy files of entries that no run has written to for three days: a nested build cache, a binary of
  1 MB or more, a copy of a generated parser or a log of 20 MB or more. In an entry older than 14 days the limit for logs and
  parser copies is 1 MB. Scripts and result tables stay.

Both ask one more question of each path: *does a tracked file write this path out?* If a record says "the probe
`rust/target/some_run/bin/probe`", that file stays, and so does every directory that holds it. `apply` asks the same and
refuses the path, even when it was told that the entry as a whole may go (`--allow-cited`). The rule was first only written
down, and a pass that did not read it to the end removed nine such files.

`census` prints `due=yes` when the last pass is more than a day old, or when `rust/target/debug` is above 60 GB;
`why=` says which. The sizes the tool prints count a hard-linked file once. Cargo links its outputs under two names, and
the first version counted both: it reported 70,172 MB freed where the disk gave back 31,308.

The sweep, `cargo sweep --time 1`, run after the day's chain, does not follow these classes. It removes the build artifacts
that Cargo's own fingerprints show unused for a day, in every Cargo profile directory below `rust/target`: on 2026-11-19 that
was 42 directories in 21 top-level entries, the deepest eight levels down, including inside `cited` and `cache` entries. It
removes no log, table or copied binary, and every binary a tracked record names was still present afterwards. The tool
takes the sweep's reach from cargo-sweep's own verbose dry run, refuses a dry run that does not name `rust/target` itself,
and checks for open files across the whole reach, not only in `debug/` and `release/`. That reach was found by the first
pass: the earlier version checked two directories while the sweep worked in 42.

A removal passes every gate for every path before anything is deleted, and one refusal deletes nothing. The
working tree must be clean, no background job may hold the repository, no CI-mirror run may be in progress, and
no process may hold a file open under the path. Open files are read from one `lsof` listing that must include
the tool's own process; a listing that misses its own reader is treated as no reading at all. That rule exists
because an earlier hand-written pass read `lsof`'s exit code, which is 1 both when it fails and when it finds
nothing.

A CI mirror is in progress when a process's command line names its runner (`ci_workflow_local_gate`), or when a
process holds a file open, or works, under `rust/target/ci_workflow_local_gate`. The tool's own process and the shells
that started it are left out: a shell that ran `apply` on a run directory names that directory too. The directory alone
is not the reading. The runner removes its run directory when the mirror passes and keeps it when the mirror fails, as
evidence for the repair. Until 2026-12-21 (`OPS-MEMSAFE.17`) any entry there stopped every verb, so the kept directory
of a failed run blocked every pass, and no verb could remove it. Now that directory is an entry like another. The
mirror's directory is `cited` (records name it), so its removal is explicit, once no record needs the run:

```text
$ python3 scripts/artifact_cleanup.py apply --allow-cited rust/target/ci_workflow_local_gate/run.x6N5WH
```

Beside a running mirror every verb stops and names what it read, for example
`repository: a push-mirror run is live under rust/target/ci_workflow_local_gate (1 process(es) name it, first pid
4242 …)`.

The first census found 710 stray entries (1.2 GB). Most of them were 510 directories that the library's own tests
create and never remove, six per test run. That leak is a defect with its own task (`DATA-LOCALITY.5`); until it
is fixed, the daily pass removes those directories once they are a week old.

**The handoff check: is a job of this project still running?** A session may end only when the working tree is
clean *and* no job of the project is still running: a job that outlives its session can rewrite tracked files after
the commit that blessed them. `bash scripts/check_no_background_jobs.sh` answers the second half. It reads every
process of the user twice, five seconds apart, and calls a process this project's when it holds a file of the
repository open, or when its command line names a path of the repository; a process seen in one sample only (a
terminal's status probe, Git's own maintenance) is reported as transient. A process that merely inherited the
repository as its working directory is listed as advisory and does not block.

The host is shared with other repositories' sessions, and on 2026-11-19 the check blocked on one of *their* jobs.
That job's command line carried the user's `PATH`, and the `PATH` holds three directories of this repository:

```text
…/other-repo/scripts/host_guard.py run --root …/other-repo -- /usr/bin/env -i PATH=/usr/bin:…/pgen/tools:… make …
```

A `PATH` is the user's environment being passed along, not a pointer at this project. The check now reads a command
line word by word. A word of the form `NAME=value` is skipped when its value is a list (`a:b:c`) that also names a
place outside this repository; a value that points only into the repository (`HOME=…/pgen`, or a variable naming one
of its folders) still counts. In every word the repository's path must be followed by `/` or end the word, so a
neighbouring directory with a longer name is not mistaken for it. Fifteen example command lines are read on every
run, and the check refuses to answer (exit 2) if one of them is read wrongly.

On 2026-12-14 the check blocked on a process that is no project's job: the agent harness's own file watcher. At the
start of a session the harness starts Git's file-system monitor on the repository and keeps it for as long as the
session lives. The check listed it at every run, so no session could be declared handoff-ready and the artifact
pass refused to run. This is what the process holds (`lsof`), and it is all it holds here:

```text
git … fsmonitor--daemon run        parent: a wrapper started by the harness; working directory: the user's home
  5r  DIR  …/github/pgen           the repository's root, read-only
  6r  DIR  …/github                the root's parent directory, read-only
```

Those two descriptors are what the system's file-event stream opens to notice that a watched path was renamed.
The check calls this handle set a *path watch* and gives it a class of its own. A process is a path watch when it
holds a read-only descriptor on the repository's root *and* one on the root's parent directory, holds nothing
under the root, has its working directory outside the repository, and names no path of the repository on its
command line. A path watch is listed in the answer at every run, by process id and command, and does not block.
The class is defined by what is held, not by the program's name, so another watcher of the same kind is read the
same way.

Each condition is needed, and a process that misses one blocks as before: the root held open without its parent
(a job can write through such a descriptor), a watch from a working directory inside the repository, a watch
beside any open file of the repository, and a watch whose command line names the repository. Twenty-one example
handle sets are read on every run beside the fifteen command lines, and the check refuses to answer (exit 2) if
one of either kind is read wrongly.

What a path watch does not say: what the process does with the events. A watcher that starts work when a file
changes is seen through that work, because the process doing it holds a file or runs from the repository. The
line that lists the path watches is there to be read.

On 2026-12-19 the same monitor blocked the check again, on a different handle set. The harness had started it on a
clone of this repository that sat inside `rust/target` (a rehearsal copy). A watch holds every directory above the
root it watches, not only that root's parent:

```text
git … fsmonitor--daemon run        working directory: the user's home
  5r  DIR  …/pgen/rust/target/routed_in_5/g24/j8/copy   the watched root, read-only
  6r  DIR  …/pgen/rust/target/routed_in_5/g24/j8        and each directory above it, read-only:
  …                                                     g24, routed_in_5, rust/target, rust,
 11r  DIR  …/github/pgen                                this repository's root,
 12r  DIR  …/github                                     its parent, and further up
```

So under this repository's root it held more than the root. Since `OPS-MEMSAFE.16` the class takes that shape too:
besides the root and its parent, read-only *directory* handles that form one chain, each the parent of the next, from
the root down, and nothing else under the root. Each of these still blocks, and the check reads one example of each
on every run:

- a chain with a gap (`rust/target/x` and `rust/target`, without `rust`);
- two branches (`rust` and `docs`);
- a file in the chain, or a write handle in it;
- a file beside the chain;
- no handle on the root's parent;
- a working directory inside the repository.

Ten of the twenty-one example handle sets are for this case, one of them the handle set above. That day the §8 pass
went ahead before the repair, by removing the copy, which held nothing that was not committed. The monitor then
ended by itself, as Git's monitor does when its root is removed.

One shape remains that the check cannot tell apart: a job whose only mention of this repository sits inside such a
mixed list. That is exactly what the other repository's job looks like. A job of this project that holds a file of
the repository open, or is given one of its paths, still blocks.

## Build Integrity (what the batteries compile is not what the repo ships)

PGEN's test batteries build `--lib` and `--tests` under the *default* feature
set. That is a strict subset of what the repository actually ships, in three
independent ways:

- a `[[bin]]` target is not built by `--lib` at all,
- a binary that declares `required-features` is excluded from every
  default-feature build,
- a test file behind `#![cfg(feature = "…")]` compiles to an empty crate
  unless that feature is on.

Each exclusion is individually reasonable. Their intersection is a hole in
which a target can stop compiling without any gate turning red — the failure
is not an error, it is a *silence*, and it surfaces days later as "that tool
is gone" rather than "a migration missed a call site". Three surfaces were
found rotted in exactly this hole in July 2026: a feature-gated binary, a
maintained gate script, and a ten-grammar integration test.

The standing proof lane is:

```bash
scripts/run_with_memory_guard.sh --budget-mb 16384 --timeout-s 5400 -- \
  make -C rust SHELL=/bin/bash bin_build_integrity_gate
```

It proves two things mechanically. First **coverage**: the binary census is
derived from `cargo metadata`, never from a hand-maintained list, and every
declared binary must be included in at least one checked configuration — a new
binary whose feature requirements nothing satisfies fails the gate *by name*.
Second **compilation**: each configuration is checked with `--all-targets`, so
bins, tests, benches, and examples are all built.

It checks a *set of configurations* rather than one union build, deliberately.
A union is not expressible here (two allocator features are mutually
exclusive), and more importantly it would hide the very failure mode that
rotted: code reachable only under one feature. Each configuration in the plan
is one this repository genuinely builds — the default build, the bootstrap
path, the `focus_*` regen path, the `.ebnf` frontend path, and the documented
dual-feature toolbox binary — so each has to compile. The plan is also what
makes *execution* honest: a cfg-gated test can appear or disappear with the
feature set, so a single configuration can run 9 of 10 tests and still report
success.

This is a heavy gate (one `cargo check` per configuration, and distinct
feature sets share no build artifacts). It is a maintained gate, not a
pre-commit hook.

> **See also: [The Gate Flow — Reference](gate-flow.md).** This chapter tells the
> story of how the proof surface broke and what was learned. That one is the
> reference: the anatomy of a gate, the four layers they compose into, what flows
> in and out, the artifact hand-off protocol, who invokes what, and the contract a
> new gate must satisfy.

## Workflow Parity (proving the CI commands locally)

While hosted GitHub Actions are paused to conserve account minutes, the lane
that stands in for them is:

```bash
make -C rust SHELL=/bin/bash ci_workflow_local_gate_guarded   # under the memory guard at the derived 16 384 MB budget
```

The `_guarded` target is the one sanctioned launch (since `PGEN-OPS-MEMSAFE-0022`): it runs the
gate under the memory guard at a budget derived from the guard's own markers and a 12 h ceiling,
so no session composes its own guard line; the bare `ci_workflow_local_gate` target is what it
wraps.

Since 2026-12-15 the mirror also **builds as a runner builds** (`CI-PARITY-GATE-ROT.130`). A
hosted job has incremental compilation off (the toolchain action sets `CARGO_INCREMENTAL=0`) and,
since that date, no debug information (the regeneration step sets `CARGO_PROFILE_DEV_DEBUG=0` for
the whole job); the mirror sets both for the preparation and for every job it replays, and one of
its audits compares its value with the step's. Until then the mirror compiled with a developer's
defaults: the largest compile took 328 s and held about 19 GB where it now takes 196 s and holds
about 15 GB, and the export's build directory held 18 GB after 27 minutes where it now holds
1 675 MB after two jobs. A developer's own build is not changed.

Since 2026-12-16 the two hosted jobs that run on a push and compile the crate (`lib-unit-test-gate` and
`books-site`) do it with **one compiler job** (`CI-PARITY-GATE-ROT.131`). All families' parsers are compiled by one
process, and that process holds what a runner has: with four jobs it holds 16 370 MB, with one 14 652 MB,
and takes 40 % longer. The mirror does not replay this setting, because the number of jobs changes no output.
Most of that memory is two parsers:

| What is compiled | Generated Rust | Memory of the compile |
| --- | ---: | ---: |
| the crate with no family's parser | 25.3 MiB | 2 605 MB |
| with VHDL alone | 36.6 MiB | 3 344 MB |
| with the RTL front end alone | 37.1 MiB | 3 371 MB |
| with the SystemVerilog preprocessor alone | 65.8 MiB | 4 462 MB |
| with regex alone | 105.9 MiB | 6 615 MB |
| with SystemVerilog alone | 163.2 MiB | 9 598 MB |
| with all of them | 307.9 MiB | 16 370 MB |

The regeneration and the unit-test job run under a **memory trace**
(`rust/scripts/ci_memory_trace.sh`), on GitHub and in the mirror alike. Every 30 seconds it prints
one line, for example `memory-trace: 06:39:52 total_mb=24576 available_mb=18923 swap_used_mb=2794
largest_rss_mb=11859 largest=rustc`, and at the end the lowest available memory and the largest
process it saw. It stops nothing. It exists because a hosted job lost its runner twice in that
compile on 2026-12-08 and neither log held one figure about memory.

It runs in two phases against an **export directory** built from `git ls-files`
output — a deliberate simulation of what `actions/checkout` hands a fresh
runner. The first phase is 33 *audits* (allowlists, contract surfaces, emission
shapes: everything that can be decided by reading files). The second phase
*replays* the command each tracked workflow runs.

Two properties of that design are worth stating plainly, because both were
learned the expensive way.

**An audit phase at 33/33 is not "the gate completes."** The replay phase is
where files stop being read and start being executed, and for 1,371 commits it
had never run once. When it was finally exercised, 8 of the 11 replays failed —
all eight for a single reason. `generated/` is untracked (it is pipeline output,
regenerated locally), so the export directory contains no generated parsers; and
`rust/src/lib.rs` includes two of them — the return-annotation and
semantic-annotation parsers — by *literal path* with no `has_generated_*` cfg
guard. The other nine sites are cfg-guarded, so their absence merely disables a
parser. The two unguarded ones take the whole crate down with
`error: couldn't read src/../../generated/return_annotation_parser.rs`. The three
replays that pass are exactly the three that never compile the crate.

The remedy is not to copy a developer's `generated/` into the export directory —
that would make the gate green against artifacts a fresh checkout does not have,
which is the failure mode the gate exists to detect. Instead the gate replays the
repository's own cold-clone bootstrap inside the export directory, which costs
roughly four minutes (measured 236 s from a bare tracked tree), after which the
workflow phase runs.

That preparation is now **on by default**. It was deliberately opt-in when it
first shipped, and the reason is worth keeping: at that point fourteen of the
fifteen tracked hosted workflows had no regeneration step, so defaulting it on
would have produced a green local gate standing in for a hosted side that was
still broken — **false parity, which is worse than the visible red the gate was
reporting.** Once the hosted workflows were fixed, a local green and a hosted
green mean the same thing again, and the default flipped. To skip it for one run:

```bash
PGEN_CI_WORKFLOW_LOCAL_PREPARE=0 make -C rust SHELL=/bin/bash ci_workflow_local_gate
```

which is worth doing only for a narrowed run whose selected replays do not
compile the crate; the gate then warns loudly rather than preparing.

### What a full run stands for, and when it last ran

A full run takes about six hours, so it does not run after every commit. Between two runs each
commit carries its own *focused checks* (the doctrines at the commit, and the gates that read what
the commit changed) and reads "implemented, focused checks passing". The full run is a debt kept in
one place, the *deferred-verification register* (leaf `CI-PARITY-GATE-ROT.125`), and paid when an
agreed set of work is finished or before a push, whichever comes first.

| run | date | commit | result | time under the guard |
|---|---|---|---|---|
| 13 | 2026-11-04 | `5f3f4fadd` | green, 12 replays | 5 h 47 min |
| 14 | 2026-11-12 | `36cd08a1b` | green, 33 audits and 12 replays | 5 h 55 min |

Run 14 covers the 58 commits since run 13. Its `sota-exit-gate` replay runs
`make -C rust SHELL=/bin/bash sota_exit_gate`, so the exit gate is proven end to end on that commit.
Commits made after a run wait for the next one.

Two limits of what a green run says:

- **It replays 12 of the 16 tracked workflows.** The doctrines (`memory-architecture-gate`) are not
  replayed because the pre-commit hook runs them at every commit. Three more are audited as files
  and not executed: `generated-clippy-correctness-gate`, `rtl-const-expr-cert-gate` and
  `sv-cert-recognized-union-gate`.
- **It is not a reason to push.** Pushes follow their own rule: 400 unpushed commits, or the
  director's order.

### What a running mirror can see of the live repository

The export directory is a copy made when the run starts. One thing still reaches a running mirror
from outside it, and a second did until 2026-12-08.

1. **The script reads three kinds of file from the working tree after the copy**: one workflow file
   as each job starts (to check the command it is about to replay is the one the workflow runs), and
   `rust/src/lib.rs` and `rust/build.rs` just before the first job.
2. **Until 2026-12-08, `git` inside the export answered for the live repository.** The export had
   no `.git` directory of its own and sits inside the repository's working tree. A gate that ran
   `git` there got the live repository's `HEAD` and history, and a question about a tracked file,
   asked with a path relative to the export, was answered "not tracked". Run 15 stopped on exactly
   that, 48 minutes in, at the job that builds the books.

**Since `PGEN-CI-PARITY-GATE-ROT-0133` the export is a repository of its own**, as a hosted runner's
checkout is. After the copy the script clones the live `HEAD` shallowly (one commit, which is what
`actions/checkout` fetches by default), puts that store under the copied files and sets the index
to the exported tree. It then refuses to go on unless four readings hold: `git` asked from the
export answers for the export, its `HEAD` is the commit the run started on, the store is shallow,
and it lists the same tracked files as the live repository. One line of the run's summary states
the result, with the number of paths that differ from `HEAD` (0 on a clean tree, which is what a
verdict before a push needs). The proof by a full run is owed (leaf `CI-PARITY-GATE-ROT.126`).

The working rule until that run is read: **no commit while a mirror replays.** Run 14 did not keep
it. Four commits of documents and scripts were made during its replays, on a reading of the script
that covered point 1 and missed point 2. Checked after the run: every `git` call a gate script can
reach asks either whether a recorded commit is an ancestor of `HEAD`, which later commits cannot
change, or about grammar and generator files, which those four commits do not touch. Run 14's
verdict is the verdict of the commit it started on.

### The regeneration recipe has exactly one home

That bootstrap sequence — `regex_parser_bootstrap`, then `annotation_parsers`,
then the per-grammar `focus_*` targets — is written down in exactly one place:

```bash
make -C rust SHELL=/bin/bash regenerate_generated_parsers
```

Everything that needs it calls that target. The local parity gate's preparation
step calls it directly; the hosted workflows reach it through the composite
action `.github/actions/regenerate-parsers`, which exists so the *step* (its
name, its comment, its `uses:` reference) also has a single definition. A make
target cannot carry a workflow step, and a composite action cannot be invoked
from a shell gate, so each owns the half the other cannot.

This mattered because the same tracked-files-only shape that breaks the local
export is exactly what `actions/checkout` hands a hosted runner — and **11 of
the 15 tracked workflows need generated parsers, while only one declared a
regeneration step.** Wiring the other ten by copy-paste would have produced
twelve copies of a sequence whose drift nothing could detect.

Three workflows are *measured* not to need it and deliberately do not pay the
four minutes: `branch-protection-contract-gate` (shell and `jq`),
`fixed-point-gate` (builds the bootstrap binary without
`--features generated_parsers`) and `mdbook-docs-gate` (mdBook only). A fourth,
`memory-architecture-gate`, runs no `make -C rust` command at all. A fifth,
`books-site` (since 2026-11-19), runs no gate target either: it builds the eleven books with
`scripts/build_books_site.py` and deploys them as the repository's GitHub Pages site
(see [Parser Families](parser-families.md#per-parser-integration-reference-books)). It does
pay the regeneration step, since `REPO-HYGIENE.3` item 9: each parser book's *Grammar
Reference* is rendered through the debug `ast_pipeline` when the book is built, and the
builder refuses to publish a book with a section missing.

**What a hosted doctrine run can evaluate (measured 2026-10-20).**
`memory-architecture-gate` runs every enforced doctrine on a stock
`ubuntu-latest` checkout: no submodules (an uninitialised submodule is an
*empty directory*, not an absent one), no `generated/`, no built binaries, no
lane outputs, no ripgrep, and a kernel that refuses any single argument or
environment string over 128 KB. The first such run in 56 days was red on five
doctrines, and every one was an *instrument* that had assumed this host's
extras; none was a defect of the tree. The fixes follow the standing rule — a
check that cannot inspect its subject says NOT EVALUATED, named and counted in
the run's scope block, never green and never red
(`docs/decisions/feedback_a_check_that_cannot_run_must_say_so.md`) — and the
one tool the runner lacks is now installed by the workflow itself. The push
mirror does not replay this job, and its export carries everything the runner
lacks, so a doctrine's hosted behaviour is verified by the hosted run alone
until the mirror replays it in a CI-shaped export
(`CI-PARITY-GATE-ROT.121`). The second hosted run (`a0bec1ab6`, the same day) verified
those fixes and found a sixth instrument of the same class: the mirror's five docs-surface
allowlist audits compared a hand-ordered roster against the host's `sort`, and the runner's C
collation orders `MEMORY.md` before `MEMORY_ARCHITECTURE.md`, so a tree holding exactly the
expected files was refused. Both sides of every such comparison are now sorted under
`LC_ALL=C` before the exact-set comparison (`CI-PARITY-GATE-ROT.122`): a roster is a set, and
its order on the page means nothing. The third hosted run (`2abfaf026`, 21:18 the same day)
passed every enforced doctrine, that audit among them: the hosted doctrine gate is green.

`audit_workflow_regeneration_surface` holds that arrangement in place, and its
polarity is the point: the roster is derived from `git ls-files`, and *needing*
the step is the default. A workflow added tomorrow that runs a `make -C rust`
gate fails the audit until someone either wires the step or measures it into the
exemption list — the safe direction. Exemption is checked in both directions too,
so an exempt workflow cannot quietly acquire a four-minute step it does not need.
Any job carrying the step must also budget at least 30 minutes; pricing that
floor is what revealed that `sota-exit-gate` had been declaring a 60-minute
timeout for a job measured at 2 h 23 m.

**A filter that matches nothing must not report success.** The gate accepts
`PGEN_CI_WORKFLOW_LOCAL_FILTER` to narrow the replay set. A mistyped name used to
skip every replay and then print `✅ Local GitHub workflow parity gate passed`
with exit 0 — and because the 32 audits *had* run, the green looked earned. An
unknown filter entry, or any run that ends up replaying zero workflows, is now
refused with the list of known names, and the closing line reports how many
workflows were actually replayed.

Both fixes are the same principle this repository keeps re-deriving, applied to
a shell gate rather than a parser: **a check that cannot run must say so, not
return green** — and its corollary, that when a check cannot run it must name
*its own* obstacle rather than failing as though the thing under test were
broken.

## A check must not require a defect in order to pass

The first end-to-end run of the workflow-replay phase turned up a fourth
variation on that theme, and it is the converse of the others. Running
`make -C rust SHELL=/bin/bash sota_exit_gate` — the repository's flagship
aggregate and a `README` standard command — cleared nineteen required sub-gates
and then died in `sv_failure_context_contract_gate` on

```
error: expected at least one generation failure-context excerpt
```

The counterexample pipeline was not broken. It was correctly reporting zero. The
contract driving that surface describes itself as *one-profile, one-sample* and
sets `"sample_count": 1`; the surface's own report read `requested_total: 1`,
`accepted_total: 1`, `parser_rejections_total: 0`. One sample was requested and
the SystemVerilog parser accepted it on the first attempt, so there was genuinely
no failure to excerpt — and the gate demanded one. **It could only pass if the
parser rejected its own generated sample: it passed when the system was broken
and failed when it worked.** The assertion and the one-sample contract had
shipped in the same commit, so the coupling was original rather than drift.

Deleting the assertion was the wrong fix, because its intent was real: if the
triage silently stopped producing excerpts, the whole failure-context surface
would be dead and nothing else would notice — the gate publishes an excerpt as
its headline evidence. So the intent is kept and only the dependence on a defect
is dropped. A zero is now accepted only when it is **earned**:

1. the surface was actually **exercised** (`attempts_total >= 1`) — a zero from
   zero attempts is the vacuous green, and the old form could not express it;
2. the zero is **consistent** — no counterexamples is acceptable only when the
   surface recorded no rejections and no generation errors. Rejections with no
   excerpt means the capture path itself is broken;
3. a present excerpt is **well-formed** — counterexamples imply at least one
   distinct context excerpt and a non-empty preview.

This is a correction, not a relaxation, and the distinction is worth stating
precisely: a healthy run, a run that attempted nothing, and a run whose capture
path is broken all produce the same excerpt count of zero. The old assertion read
only that number, so it failed all three identically and could distinguish none
of them. The new one separates them — it stops failing in the single case where
the old form was wrong, and starts failing in two cases the old form could not
see at all.

The general rule, alongside the two above: **a check must not depend on the thing
it watches being broken.**

## A check that nothing invokes does not exist

The third variation, and the one that took longest to admit. Over three sessions
this repository found three maintained gates that nothing ran — a raw-AST dump
contract that had been red for four sessions, a strict lint stage whose enabling
variable was set by no gate and no workflow, and the local workflow-parity gate
itself. All three were found **by accident**. Finding them by accident is the
defect; no artifact answered the question *"which tracked gates are reachable
from something that actually runs?"*

That artifact now exists, and it is enforced:

```bash
bash scripts/check_gate_reachability.sh --report
```

It derives the whole picture from the repository on every run — the universe of
gate targets from `rust/Makefile`, the invocation edges from the Makefile, the
gate scripts, the tracked workflows, the git hooks and `COMMIT.md`, under a
command-position rule so that *reading* a gate script (which the parity gate's
surface audits do) is never mistaken for *running* it. Invocation by prose is
tracked as its own class: a gate whose only invoker is an instruction in
`COMMIT.md` is exactly the case worth seeing, because nothing fails if it is
skipped.

At adoption: 123 targets, 92 reachable, 30 orphaned, 1 policy-only. The first
thing it surfaced was that **all ten per-parser book gates were orphaned** while
the project carries a standing directive that every parser ships a live mdBook —
so they were wired onto `mdbook_docs_gate`, which everything already runs, for
about three seconds.

The rest carry a recorded disposition in a tracked register (32 today), and
this is a **ratchet rather than a report**: the orphan set is re-derived every
run, an untriaged orphan fails the check, and a register entry that no longer
names an orphan fails too, so the exemption list can neither be bypassed nor
quietly accumulate. Most of those dispositions are honest accepted risk —
real proof lanes deliberately left outside the aggregates because of their cost —
and the register says so in its own text rather than implying they are covered.

Two things are worth carrying away from building it. First, the scan produced
**six different confident answers** before it was right, each from a real defect
(a mention counted as an invocation, a workflow's `run:` prefix, make's `@`,
backslash continuations, a nested `make` inside a runner's arguments, a
prerequisite list held in a make variable) — and not one was caught by reading
the code. Every one was caught by requiring the output to reproduce facts the
project had already measured. Those facts are now assertions inside the check: if
it cannot reproduce them it reports **MISCALIBRATED** and refuses, because a
wrong reachability number would certify the very rot it exists to find.

A **seventh** answer arrived later, and it is the one that shows why those
assertions were not enough on their own. A make target named inside a check
script's multi-line error *message* was read as a command and certified reachable
in the strongest class — and every one of the eight existing controls stayed green
while it was, because they are all positive facts about real targets and the defect
is invisible in the passing direction. It was found only because someone probed
their own green result. The reader now models shell quoting properly; the six new
controls added with it are synthetic, and each was watched failing against a
deliberately mutated reader before being trusted. **A control nobody has seen fail
is not yet ground truth.**

Second, it asks `make` what a derived prerequisite list contains rather than
re-implementing `$(wildcard)` and `$(patsubst)`. A second implementation of a
rule is a second thing that can drift from it.

## A live document must be currently TRUE, not merely bounded

`README.md` is capped on two axes — a line cap *and* a byte cap. That is half a fix. The other
half is checking **where the overflow lands**, because a cap that redirects content has not removed
the pressure, it has moved it to whichever neighbouring surface has no instrument.

That is not hypothetical here. The README's own overflow rule named a status file as the
destination for family-status content. The README stayed inside both caps; the destination reached
**1 547 057 bytes, of which 94.7 % was a dated changelog**, and nothing watched it at all.

The `LIVE-DOC-CURRENCY` doctrine (`scripts/check_live_document_currency.sh`, run by the doctrine
enforcer on every commit) closes that with two instruments and a closure rule.

### Why not simply cap every document?

Because *big* and *rotted* are different questions, and a byte cap answers the wrong one.
`gate-flow.md` is the **largest** of the healthy overflow destinations and also the healthiest. A
byte cap would rank it worst. The question worth asking is *has this surface stopped being a status
document*, and size does not answer it.

### Instrument A — distinct dates, paired with a declared charter

Count the distinct `YYYY-MM-DD` dates a surface carries. A status view carries one or two; a log
carries hundreds. But the count alone is a false-positive machine: `CHANGES.md` scores 175 and is
**correct**, because being a dated history is its charter.

So each watched surface declares its charter in
`rust/test_data/grammar_quality/live_document_currency_register_v0.json`:

| charter | meaning | subject to the ceiling? |
|---|---|---|
| `status` | a current-state view | **yes** |
| `log` | a dated history by charter (`CHANGES.md`, the bug ledger) | no — accumulating dates is the job |
| `index` | one row per record; the count scales with entry count | no |

**The instrument classifies; the charter says which classification is permitted.** A `log` or
`index` charter needs a written `_why` — an exemption nobody justified is an exemption nobody
reviewed — and it exempts the surface from *this* instrument only. It is never a clean bill of
health on every axis.

A `status` surface above the ceiling must be declared as **owned debt** naming a task leaf that
exists. That entry is a two-sided ratchet: a new breach fails, and a breach that has been *repaired*
while the entry survives also fails, with *"the debt is paid, remove the entry"*. Debt cannot
silently become permanent, and the ceiling is never raised to make a surface green.

### Instrument B — a document that refutes itself

Where a document declares `Last updated: <date>`, compare that declaration against the newest date
in the document's own body. If the body is newer, the file's two halves contradict each other.

This needs **no baseline and no threshold at all** — no history, no reference snapshot, no chosen
number. The evidence is entirely inside the file.

It is also the instrument that proves *bounded* and *current* are independent properties: the files
it caught were all comfortably inside every size bound and correctly routed.

#### Instrument B is now DORMANT, and the check says so out loud

**No file in this repository declares that field any more.** Once B had a population to look at, the
prior question got asked: what does `git` say? `git log -1 --date=short -- <file>` answers *"when
was this last updated"* correctly by construction, for free, and it cannot rot. Measured across all
61 files that carried a hand-maintained declaration:

| declaration vs. `git`'s last-commit date | files |
|---|---:|
| equal | 36 (59 %) |
| ⛔ **older than git — simply wrong** | **25 (41 %)** |
| newer than git | **0** |

Nothing was ever *ahead*. The field's only failure direction is to **understate** how live a
document is — on the published integration contracts, the surface where that costs most, **6 of the
6 that carried it were stale**. A stale date tells an evaluating adopter the project is more
abandoned than it is, which is worse than saying nothing. So the field was deleted repo-wide rather
than corrected: correcting 25 dates is the maintenance that produced them in the first place.

⛔ **A dormant instrument must announce its dormancy.** Printing `0/914 declare, 0 self-refuting` as
an ordinary OK line is indistinguishable from an instrument that has quietly stopped seeing its
subject — the exact failure this doctrine exists to catch. The check therefore reports
`instrument B: DORMANT` with the reason, and B stays **fully wired as a re-introduction tripwire**:
a declaration added tomorrow is checked from its first commit, and the nine ground-truth controls
still run on every invocation, so the instrument is provably alive with nothing to measure.

The published contracts lost nothing a consumer needs. Each keeps its `## Contract Identity` block —
`Contract version`, `Parser release version`, the embedding-API baseline and the AST-dump schema
version — which is the **stronger** signal that sat four lines above the date all along. A date
cannot answer *"does my integration still hold?"*; a version can.

### Why the check refuses instead of listing spellings

This instrument measured the same population three times and got three answers — 10, then 16, then
18 — because the repository wrote the declaration four different ways, and each pass knew only some
of them:

| shape | example | where it was used |
|---|---|---|
| `bare` | `Last updated: 2026-05-14` | root docs, `docs/reference/` |
| `backtick` | `` - Last updated: `2026-05-31` `` | every `docs/tasks/` tree |
| `continuation` | `- Last updated:` with the date on the **next** line | `docs/contracts/` |
| `template` | `` - Last updated: `YYYY-MM-DD` `` | the task-tree template — declares nothing |

All four shapes stay pinned even though the field is gone: they are what the re-introduction
tripwire recognizes, and an unpinned shape is an absent row rather than a reported miss.

Every miss failed **silently in the passing direction**: an unmatched file is not a reported miss,
it is an absent row, so the instrument under-reports and looks clean doing it. Each correction was
possible only because a *prior published number* existed to disagree with.

So the check does not enumerate spellings. It requires **total classification** and **refuses**
(exit 2) on any anchored `Last updated` line it cannot classify. A fifth spelling appearing tomorrow
is a loud refusal, not an absent row — the one property a longer list can never have.

Two exclusions are pinned by construction, both measured rather than imagined: a declaration inside
a fenced code block is sample output, and an *indented* one is quoted material. The second was found
when the check refused on its own task leaf, where a wrapped quotation of its output line put
`Last updated:` at the start of a continuation line.

### Route closure — a guard that names a destination is defining a route

The edge that carried the pressure out of `README.md` was a **hint string inside an error message**.
No hand-authored route registry would ever have listed it. So the destinations are **derived** from
the enforcers' own output text — the routing hint `check_readme_stability.sh` prints on a cap
breach, and `COMMIT.md`'s own *Files Involved* list — and every derived `.md` destination must be a
watched surface.

### Ground truth — the check refuses rather than guesses

An instrument with no ground truth is a confident guess, and this one has been wrong three times.
Every run first executes nine in-memory fixtures with known answers — a positive, a negative, one
per pinned shape, the two exclusions, and one proving the refusal path itself is live — through the
**same** extractor the real scan uses. Any miss aborts before a number is published.

```bash
bash scripts/check_live_document_currency.sh     # or via: bash scripts/check_doctrines.sh
```

Exit `0` holds; `1` is a breach; `2` is a refusal — the check could not judge, and says so instead
of returning green.

## Documentation Governance

The intended split is:

- the book is the primary public documentation surface,
- the continuity docs are internal continuity and crash-recovery surfaces,
- the contracts and reference docs are the deep authoritative details behind the book.

That split keeps the repository teachable without losing high-signal live state.

See `Documentation Model` for the fuller public explanation of that split.

## Book Maintenance Doctrine

The book is not a one-time scaffold. It is part of the maintained repo surface.

That means:

- if a change affects a user-facing or developer-facing surface already covered by the book, update the relevant chapter in the same wave,
- if a new important surface appears often enough to matter, add a new section or chapter,
- use the book to curate and teach, not to mirror every raw implementation note,
- but treat the book as the place where the world should be able to understand what PGEN does, how it works, and why it is designed that way.

The maintained proof lane for this doctrine is:

```bash
make -C rust SHELL=/bin/bash mdbook_docs_gate
```
