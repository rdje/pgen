---
id: one-percent-is-read-in-instructions-retired-not-in-seconds
topic: instruments
title: One percent is read in instructions retired, not in seconds — a timing A/B whose two base sweeps part by half a percent cannot attribute a change of one; the count of instructions can, and says whether a change added work or moved the layout
answers:
  - "the timing A/B refused a release by a tenth of a point — how do I find where the time went"
  - "how do I tell added work from a change of code layout"
  - "how reproducible is the count of instructions retired on this host"
  - "how do I count instructions retired on macOS"
  - "every population of patterns is one percent slower, even those the change cannot touch — what does that mean"
  - "which instrument finds a regression that every grammar pays"
  - "how do I price one construct of a regex in the generated parser"
tags: [instruments, performance, timing, instructions-retired, regex, ab, guardrail, attribution]
date: 2026-12-01
status: current
evidence: >-
  `PGEN-REGEX-PCRE2-0063` (regex `1.1.112`; `ENGINE-UNIVERSAL-SERVICES.134` reopened). The A/B of a candidate read
  `pooled_delta_pct=+1.145` against a ceiling of 1.0, its base sweeps 0.69 % apart, every population between +1.1 % and
  +2.0 %. Instructions retired per parse against the released probe: a capture group +270, a letter about nothing, the
  oracle's patterns without a backslash +0.991 % on the runtime of the day before, with the released grammar or the
  candidate's alike. After the engine repair: -251 for a group, -0.448 % on those patterns.
reverify: "python3 docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py rust/target/regex_perf_instructions/check preserved_probes/regex_perf_probe_r1111_afec6a62 rust/target/regex_perf_build/release/regex_perf_probe   # macOS; prints one row per corpus and REGEX-PERF-INSTRUCTIONS"
---

**Seconds have a floor of noise, and a small change lives under it.** On this host two sweeps of one probe over the
regex oracle part by 0.2 % to 1.4 %. A guardrail with a ceiling of 1.0 % can refuse or pass a change of that size
on the host's mood, and it cannot say where the time went.

**The count of instructions a process retires barely moves with the host.** `/usr/bin/time -l` prints it on macOS.
With a fixed number of parses per pattern, two runs of one probe agree to about one part in 100,000 on a quiet
host and to a few parts in 1,000 beside other builds. Take the lowest of three runs: load only adds.

**Read it by construct, on tiny patterns.** One pattern repeated 1,500 times makes one construct the whole parse.
The difference between two probes, divided by the parses, is a number of instructions for that construct: a
letter, a shorthand, a group, six groups, an option group, a conditional. A cost that grows with the groups and is
absent without one names its place before any profile is taken.

**What it tells apart.** A change that adds work moves the count. A change that only moved the compiler's layout
of a 49 MB generated file moves the seconds and not the count. A population the change cannot touch that moved
all the same means the change is not where one looked: here, in the runtime under every grammar.

**What it does not tell.** How long the work takes. An instruction that misses the cache costs more than one that
does not. The count is read beside the A/B and never replaces it: the release still has to pass in seconds.

**When to read it.** Before the cycle of any change to the generator or the runtime, and whenever an A/B stands
within a point of its ceiling. It takes two minutes and one core.
