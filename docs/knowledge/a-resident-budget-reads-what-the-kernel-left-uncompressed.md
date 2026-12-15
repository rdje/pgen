---
id: a-resident-budget-reads-what-the-kernel-left-uncompressed
topic: release-and-ops
title: The memory guard adds up resident size, and macOS compresses a large compiler while it runs, so the same compile reads 9.7 GB in one run and over 12.4 GB in the next; size a compile by its footprint
answers:
  - "the memory guard killed the CI mirror in a compile although nothing grew — why"
  - "why does the same cargo build show a different peak_tree_rss from one run to the next"
  - "how much memory does the whole-crate debug build of pgen really need"
  - "why was the hosted lib-unit-test-gate job losing its runner"
  - "which cargo setting lowers the memory of the big compile, and by how much"
  - "does the local CI mirror build the way a GitHub runner does"
  - "how do I see the memory of a hosted job that lost its runner"
tags: [memory, guard, footprint, resident, compressor, ci, mirror, runner, cargo, debuginfo, incremental]
date: 2026-12-15
status: current
evidence: >-
  "CI-PARITY-GATE-ROT.130 (PGEN-CI-PARITY-GATE-ROT-0139). Mirror run 17 on 84e1d7216 was stopped by the guard at
  12,432 MB resident against a budget of 12,288 MB, 1 min 56 s into cargo build --features 'generated_parsers
  ebnf_dual_run' --bin ast_pipeline, with the host at 79 % Memory Used; the crate had not grown (the regex parser
  is 1.5 MB smaller than at the release the previous run passed on). The same step re-run alone in that run's
  export: 212 s, footprint 17,705 MB, resident peak 9,705 MB. Eight builds from nothing on a 24 GB Mac, footprint
  beside the guard's resident peak: cargo's defaults 19 GB and 9,722 MB (328 s); CARGO_INCREMENTAL=0, 20 GB and
  12,868 MB (288 s); with debug information off as well, 15 GB and 12,107 MB (196 s); at four jobs 20,361 MB against
  15,652 MB; at one job 14,024 MB (282 s). A standard hosted runner has 16 GB, and the hosted unit-test job lost its
  runner twice in that compile on 2026-12-08."
reverify: "bash rust/scripts/ci_memory_trace.sh --self-test   # CI-MEMORY-TRACE-SELF-TEST: OK; and grep -n 'budget-mb 16384' rust/Makefile"
---

# A resident budget reads what the kernel left uncompressed

**The trap.** The memory guard (`scripts/run_with_memory_guard.sh`) stops a job when the resident size of its
processes passes a budget. For a compile of several gigabytes on macOS that figure is not the compile's size: the
kernel compresses part of the compiler's memory while it runs, and how much it has compressed at the moment of
the peak changes from run to run. The same step of the CI mirror read 12,432 MB and rising when the guard stopped
it, and 9,705 MB when it was re-run alone on the same cache.

**The two figures.**

- *Resident size* is what `ps` prints and what the guard reports as `peak_tree_rss`.
- *Footprint* is what the process holds in all, compressed pages included: `footprint -p PID`. It is stable for
  one build setting, and it is the figure to plan a host or a runner with.

For the crate with every family's generated parser (301 MiB of generated Rust in one compiler process) the
footprint is 14,024 to 20,361 MB by the build's settings, and the resident peak fell between 9,705 and 13,525 MB
without following it.

**What lowers the footprint.** Debug information off (`CARGO_PROFILE_DEV_DEBUG=0`): about a quarter less, and a
third less time. `line-tables-only`: a tenth. One compiler job instead of four: a tenth, for a third more time.
Incremental compilation does not lower it, and its cache made the mirror's export hold 18 GB after 27 minutes.
Nothing lowered the resident reading.

**What was done.** A hosted job and the mirror build without debug information; the mirror also has incremental
compilation off, as a runner has. The mirror's budget is 16,384 MB, derived from the measured resident peaks, with
the guard's Memory Used axis as the host's protection above half of RAM
(`docs/decisions/feedback_host_ram_budget_all_jobs.md`, addendum 5). The hosted jobs print a memory trace
(`rust/scripts/ci_memory_trace.sh`), so a lost runner is read from its log.

**How to apply.**

1. Before saying what a compile needs, read its footprint, not the guard's line.
2. A guard stop at `reason=rss-budget` with Memory Used well under 86 % and no change of size is a reading of this
   draw. Re-run the step alone and compare before looking for a growth.
3. A bound for a Linux runner taken from a Mac's resident peak is too low. The runner has no compressor.
4. The lasting repair is a smaller compile unit (`CI-PARITY-GATE-ROT.131`), not a larger number.
