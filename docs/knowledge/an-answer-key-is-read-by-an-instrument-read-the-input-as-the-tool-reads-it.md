---
id: an-answer-key-is-read-by-an-instrument-read-the-input-as-the-tool-reads-it
topic: instruments
title: An answer key is read by an instrument — read a reference tool's test file by the tool's own manual, pair input and expected output by the tool's echo, and check the reader with a count that does not go through it
answers:
  - "how do I turn a reference tool's test input and expected output into an oracle"
  - "how do I pair a pcre2test input file with its expected output"
  - "why did the PCRE2 oracle move from 2189 cells to 2256"
  - "a Failed line in a pcre2test output — is it always a compile error"
  - "which characters can delimit a pattern in a pcre2test input file"
  - "how do I check an oracle's reader without trusting the reader"
  - "my oracle says the reference refuses a pattern the reference tool accepts — where do I look first"
  - "what happens to the neighbour of a case an oracle's reader does not see"
  - "under which options does the regex oracle ask PCRE2 about each pattern"
  - "a reference test compiles a pattern with an option turned on — is its verdict my parser's answer key"
  - "what is the adopted record of default-option verdicts and who writes it"
tags: [oracles, instruments, pcre2, regex, expected-output, pairing, self-test, witnesses, answer-key]
date: 2026-11-22
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 1 (`PGEN-REGEX-PCRE2-0053`). The normalizer between PCRE2's
  `testinput2` / `testoutput2` and the regex gate took a pattern only on a line that begins with `/` and closes on
  that line. The manual of the pinned release (`doc/html/pcre2test.html`, PATTERN SYNTAX) lists fifteen delimiters
  and lets a pattern run over several lines: the reader found 2,239 of 2,311 patterns, gave the `Failed:` line of a
  pattern it missed to the pattern before it (5 verdicts), and read 110 match-time and substitution failures
  (a negative code, or `in replacement`) as compile errors. The published tuple read `2189/1879/262/48`; on the same
  build of the parser the corrected oracle reads `2256/2053/153/50`. Two witnesses: the local tool on the same file
  (2,311 of 2,311), and the tool on every pattern alone, whose output holds 482 positive-code `Failed:` lines, the
  reader's count of failures.
reverify: "python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py --self-test   # 23 checks: each delimiter rule, a pattern over two lines, the three Failed: forms, a refused line, three controls"
---

**The reference was right and nobody had tested the thing that reads it.** A reference tool's test file and its
expected output are an answer key. Between the key and the gate stands a script that decides what a case is and
which output lines belong to it. That script is an instrument, and an instrument is tested before its numbers
are believed.

**Three rules, each from this measurement.**

1. **Read the input by the tool's manual, sentence by sentence.** The manual of the pinned release is vendored
   beside the test data. Quote the sentence each rule of the reader comes from, in the reader's header. A rule
   written from memory of another release is a guess: the first corrected reader here took "any non-alphanumeric
   character" for a delimiter, which the pinned manual does not say.
2. **Pair by what the tool does, not by detecting cases twice.** `pcre2test` echoes every input line. Walking both
   files in step, the lines between two echoes belong to the input line before them. Detecting "patterns" in the
   output with the same rule as in the input makes the two sides agree with each other and be wrong together: a
   case the rule does not see vanishes from both, and its output is read as its neighbour's.
3. **Check the reader with a number that does not pass through it.** Run the tool on every case alone and count
   its error lines with a plain search. The count must equal the reader's count of failures. A second run of the
   tool on the whole file, read by the same reader, proves less: both readings share the pairing.

4. **Ask the reference the question the parser answers.** A test file compiles each pattern under the options the
   test wants to exercise. A parser of the default syntax is held to the verdict under default options. Here 1,617
   of 2,311 patterns carry a modifier; asked without it, 156 change verdict, code or offset. Where the expected
   output cannot answer, a qualified run of the tool does, and its answers are an adopted record with the tool's
   version in it (`regex_corpus_bundle/manifests/pcre2_default_option_verdicts.tsv`, part 2 of the same leaf,
   `PGEN-REGEX-PCRE2-0054`: the tuple read `2256/2053/153/50` under the tests' options and `2309/2143/162/4` under
   default options, on one build of the parser).

**What a later stage's failure is.** A tool prints the same word for errors of different stages. PCRE2's compile
errors are positive; a negative code, or a failure `in replacement`, means the pattern compiled. An oracle of
compile verdicts records such a case as compiled, with the later failure beside it.

**A case the tool itself refuses has no verdict.** `** Unrecognized modifier` means nothing was compiled. Such a
case is declined and counted, never recorded as accepted.
