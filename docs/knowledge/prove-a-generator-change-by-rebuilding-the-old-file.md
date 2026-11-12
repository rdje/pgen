---
id: prove-a-generator-change-by-rebuilding-the-old-file
title: Prove what a generator change did by rebuilding the old file from the new one — a diff's added lines are not canonical
answers:
  - "how do I show a generator change left every rule body alone"
  - "how do I prove an emission change costs the parse path nothing"
  - "why do two files with the same inserted text give different diff hashes"
  - "what is the emission delta"
  - "the chain stopped on my own check and the artifacts were fine"
tags: [instruments, codegen, emission, diff, verification]
date: 2026-11-12
provenance: ENGINE-UNIVERSAL-SERVICES.121 L5 (PGEN-ENGINE-UNIVERSAL-SERVICES-0213)
reverify: "python3 -I docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/emission_delta.py <before_dir> <after_dir>   # one line per artifact, rebuilt_equals_before=yes; a one-byte change in a rule body reads NO"
---

# Prove a generator change by rebuilding the old file

**What happened.** A generator change added one block of two methods to every generated parser and reworded one
trace line. To show nothing else moved, I hashed the lines `diff` marks as added in each of the eleven artifacts and
required one hash. The chain stopped: two hashes. The artifacts were right. `diff` may attribute either of two
identical lines (here a closing `}`) to an insertion, and it chose differently in five files. Same text, two
orderings.

**The rule.** State the claim as an equation and check the equation: *old file = new file, minus the block, with the
old wording put back*, compared byte for byte. A diff is a description of a difference, and it is one of many; the
rebuilt file is the claim itself.

**What the check must also say.** That the block is in the file exactly once, that it is the same text in every
artifact, and that the number of reworded lines equals the number of lines holding the old wording in the old file.
And it needs a control that goes red: one byte changed inside a rule body.

**Why it matters here.** "This change costs a parse nothing" was the whole reason for choosing the design. With the
equation holding on all eleven artifacts, that sentence is a measurement about the emitted text and no clock is
needed to defend it.

**The second stop of the same chain.** My script waited for `TIER 2 OK` from the reproducibility gate's
`--rebaseline`. That line belongs to `--verify`; the rebaseline prints one `✓ … re-derives byte-identically` per
artifact and `baseline rewritten`. I had written the stop from the other mode's wording without running the mode.
Read the mode's own output once before writing a stop on it.
