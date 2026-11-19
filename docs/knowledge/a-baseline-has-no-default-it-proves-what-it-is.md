---
id: a-baseline-has-no-default-it-proves-what-it-is
topic: release-and-ops
title: A baseline has no default, it proves what it is — and a duration comes from a record, not a recollection
answers:
  - "REKEY-MOVERS said IDENTICAL, how do I know which release it compared against"
  - "which copy does a release's re-key compare against"
  - "how do I run an svpp release, where is the ceremony"
  - "how long does an svpp release take, what do I tell the director"
  - "why is a re-key so much slower than it was"
  - "why does a script copied from the last release keep carrying its constants"
tags: [ops, ceremony, release, re-key, instruments, estimates]
date: 2026-11-07
provenance: SV-CORPUS-GRAD.13c.2v.28 (PGEN-SV-CORPUS-GRAD-0481); the findings of SV-CORPUS-GRAD.13c.2v.25
reverify: "bash scripts/check_sv_ceremony_instruments.sh   # six self-tests at or over their floors; python3 scripts/svpp_ceremony_durations.py estimate"
---

# A baseline has no default, it proves what it is

**What happened.** The svpp ceremony lived in scratch scripts cloned from the previous release. `1.0.12`'s comparator kept `rust/target/svpp11/before_dumps` as its default, so its `REKEY-MOVERS: IDENTICAL` was read against another release. The claim happened to stand. The same clone, given no file, printed `REKEY-MOVERS: IDENTICAL` and exited 0.

**The rule for a comparison.** A baseline is named, never defaulted, and it proves which state it is. The dumps are ignored by git, but the tracked reports name each one's digest, so `scripts/sv_rekey_movers.py compare` holds each copy to the digest the reports at the baseline revision name. That needs no trust in a directory's name. Then count what was compared: no group named, a row too short to key and a reading that went empty are each refused or red, not a pass.

**The rule for a chain.** A release is a parameter of a tracked script (`scripts/svpp_release_ceremony.sh`), not text in a clone. Each step stops on its printed verdict.

**The rule for a duration.** I told the director about 5 hours and it took 9 h 1 min, because I recalled one phase. `python3 scripts/svpp_ceremony_durations.py estimate` prints the whole span of recorded runs with the lane parameters each ran under. Quote that, and say what the host is doing.

**What the table showed that nobody had asked.** The re-key went from 2 h 49 at five lane jobs to 5 h 01 at three, on the same counts. I lowered the jobs for the host's sake and never looked at what it cost. A record of runs answers questions a recollection does not raise.
