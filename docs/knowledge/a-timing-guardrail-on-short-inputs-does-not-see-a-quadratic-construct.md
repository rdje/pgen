---
id: a-timing-guardrail-on-short-inputs-does-not-see-a-quadratic-construct
topic: performance
title: A timing guardrail on short inputs does not see a quadratic construct — time one construct at several lengths, and time a form before its battery and its documents
answers:
  - "my change passed the performance A/B — can it still be quadratic"
  - "how do I check that a grammar rule reads its input in linear time"
  - "what is perf_ab/scale.py and when do I run it"
  - "when in a release do I run the timing comparison"
  - "why did every pattern get 1 % slower when I added rules that those patterns never enter"
  - "does the number of rules in a grammar cost parse time"
  - "how deep may an extended class nest before its parse time grows with the square of the depth"
tags: [performance, regex, guardrail, quadratic, scaling, rule-count, release, perf-ab, instruments]
date: 2026-11-23
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, second slice (`PGEN-REGEX-PCRE2-0058`, regex `1.1.109`). A candidate for
  the extended class `(?[ … ])` was certified, exact against PCRE2 and tree-identical on 1,903 patterns. The guardrail
  (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/run_ab.sh` and `adjudicate.py`, the PCRE2 oracle's 2,309
  patterns) read `pooled_delta_pct=+1.066` against a ceiling of 1.0. A table of one construct at eight lengths then
  read an extended class of 800 operands in 5.4 ms where the release before took 0.045 ms. The released form reads the
  same class in 0.10 ms and the guardrail reads `pooled_delta_pct=-0.649`.
reverify: "python3 docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/scale.py preserved_probes/regex_perf_probe_r1108_81d1584c rust/target/regex_perf_build/release/regex_perf_probe rust/target/regex_perf_ab/scale   # the ratio of n=800 to n=100: about 8 is linear, about 64 quadratic"
---

**Two costs, and the guardrail saw one by 0.07 of a point.** The oracle's patterns are short; the longest extended
class in it is 180 bytes. A construct whose time grows with the square of its length adds almost nothing there. The
guardrail refused the candidate on a uniform cost of about 1 % and has no cell long enough to show the other one.

**The table.** `perf_ab/scale.py BASE_PROBE CAND_PROBE OUT_DIR` writes seven families of patterns at eight sizes
(5 to 800) and prints the minimum time of a parse for both probes, with the ratio of n=800 to n=100 per family.
About 8 is linear; about 64 is quadratic. It judges nothing: read it. For release `1.1.109`:

- An extended class of n operands reads in 13.2 µs at n=100 and 100.1 µs at n=800 (7.6 times for 8 times the length; release `1.1.108`, which read a free run, 6.2 and 46.2 µs); a nested class of n members 13.6 and 103.2 µs (3.0 and 19.3 µs before), where an ordinary class of 800 members takes 117.2 µs.
- Parentheses nested n deep around one operand read in 45.9 µs at n=100 and 2,442 µs at n=800 (53 times for 8 times the depth: each level copies the array of the level inside it; 3.9 and 27.2 µs before); at 15 levels, PCRE2's limit, about 3 µs; for scale, ordinary groups nested 200 deep take 805 µs in this parser and 815 µs in the one before.

**The uniform 1 % was the grammar's size.** Patterns with no class at all were slower, and their rule entry counts
were identical before and after, so no path had become slower. The generated constructor builds, for each parse,
structures sized by the number of rules; the candidate had 54 rules more than the release, the released form has 24.
Before adding a family of rules (one per depth, one per case), count what each rule costs every parse of every
pattern. That cost is owned by `RGX-0078.9`.

**When to time.** Time a form on the oracle and on the table before its battery and its documents. The candidate
above was timed last: its gates had passed and its release notes were drafted when the two numbers arrived.

**What stays quadratic in this parser, measured, and who owns it.** Ordinary groups nested deeply (the oracle's
line 1653, 200 groups in 0.84 ms; `RGX-0078.9`). The parentheses of an extended class were the other case until
release `1.1.110`, which refuses more than PCRE2's 15 levels
(`docs/knowledge/a-nesting-bound-is-a-count-of-open-scopes-no-rule-per-depth.md`).
