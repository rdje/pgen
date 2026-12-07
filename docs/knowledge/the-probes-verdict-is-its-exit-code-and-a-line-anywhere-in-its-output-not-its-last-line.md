---
id: the-probes-verdict-is-its-exit-code-and-a-line-anywhere-in-its-output-not-its-last-line
topic: instruments
title: The parse probe's verdict is its exit code together with a verdict line that may stand anywhere in its output — a refusal that carries a rule stack ends on the stack, so a script that reads the last line reads no verdict
answers:
  - "my script prints an unknown verdict for some refused patterns — why"
  - "where does parseability_probe print parse_full rejected when the refusal carries a rule stack"
  - "how should a scratch script read the verdict of parseability_probe --parse"
  - "does the list harness of the regex releases read the probe's exit code or its last line"
  - "what should a verdict reader do when the probe says neither passed nor rejected"
tags: [instruments, parseability-probe, verdict, exit-code, scratch-scripts, regex, claim-verification]
date: 2026-12-07
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, ninth slice (`PGEN-REGEX-PCRE2-0070`). On the release probe of regex
  `1.1.115`, `--parse regex` on a file holding `\k<nope>` exits 1 and prints eight lines: line 1 is
  `Error: parse_full rejected sample for grammar 'regex' …`, the last is the rule stack's
  `[furthest_position=8, +8 bytes deeper than surface position]`. Scratch scripts written that day read the last line
  and printed `??` for such texts (a reference to a missing group, a condition on a missing name), while a refusal
  without a stack ends on the verdict line and read correctly. The release's instruments were not affected: the list
  harness and the contract-sample reader return `returncode == 0`, and the lock-text check searches the whole output
  for `parse_full passed`. The table check the battery runs was changed before the battery ran it.
reverify: "printf '%s' '\\k<nope>' > rust/target/k_nope.re && rust/target/debug/parseability_probe --parse regex rust/target/k_nope.re; echo rc=$?   # with a probe that holds the regex parser: rc=1, 'parse_full rejected' on the first line, the rule stack after it"
---

**Read both, and stop on neither.** A verdict reader for `parseability_probe --parse` takes the whole of stdout and
stderr and the exit code:

- accepted: exit code 0 and `parse_full passed` somewhere in the output;
- refused: a non-zero exit code and `parse_full rejected` somewhere in the output;
- anything else stops the script with the text and the output's tail. It is a missing file, a wrong grammar name,
  an option in the wrong place (`--profile` goes after the file), a crash. It is never a verdict.

**Why the last line fails silently.** Most refusals end on the verdict line, so a last-line reader passes its
controls. A refusal decided at the end of the parse (a whole-input predicate, a post-parse check) prints the rule
stack after the verdict. The controls of a new reader hold one refusal of each kind: one that ends on the verdict
line and one that carries a stack.

**A reader that prints a third value has told you it is broken.** A column of `??` among `ok` and `refused` is the
instrument, read before any count is taken from the table.
