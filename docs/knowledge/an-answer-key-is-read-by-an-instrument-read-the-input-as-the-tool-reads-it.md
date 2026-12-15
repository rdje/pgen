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
  - "a reader checked on testinput2 — can I use it on the other pcre2test inputs"
  - "does a pattern compiled with push take subject lines in a pcre2test input"
  - "a line that begins with ** in a pcre2test output — was the pattern refused"
  - "how does pcre2test print a compile failure under the POSIX interface"
  - "how do I run pcre2test the way PCRE2's RunTest runs a test input"
  - "how many patterns do the thirty PCRE2 test inputs hold"
  - "a test compiles its pattern with an option — how do I ask my parser the same question"
  - "which pcre2test modifiers have an inline form in the pattern"
tags: [oracles, instruments, pcre2, regex, expected-output, pairing, self-test, witnesses, answer-key]
date: 2026-11-22
status: current (EXTENDED 2026-12-15, PGEN-REGEX-PCRE2-0090: a fifth rule and three forms of the other 29 inputs, in the last section)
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

**A reader checked on one file is checked on that file (2026-12-15, `PGEN-REGEX-PCRE2-0090`, `ROUTED-IN-6`).**
The reader above was checked on `testinput2` and then used, unchecked, to count the patterns of PCRE2's 29 other
inputs. It missed 3 patterns and misread 25 verdicts there, and two comparisons were published on its rows.

5. **Run rule 3 on every file the reader is given, before its first number is written.** A plain search of the
   46 expected outputs finds 703 compile-failure lines; the reader found 687. The 16 missing are one form.
   That search takes a second and was not run.

Three forms `testinput2` does not hold:

- **A pattern compiled with `push` takes no subject line.** The lines under it, up to the empty line, are
  patterns or commands (`/abc/push,tables=1` then `/xyz/push,tables=2` then `#save testsaved1`). `push` may be a
  default set by `#pattern push`. A pattern compiled with `pushcopy` keeps its subject lines.
- **Some `** ` lines are warnings.** After `** Ignored with POSIX interface: …`, `** Applies only to compile when
  pattern is stacked with 'push': …`, `** Ignored when compiled pattern is stacked with 'push': …` and
  `** regerror() message truncated`, the pattern was compiled (or its failure is the line above). The other
  `** ` lines met in the 30 inputs are refusals: nothing was compiled.
- **Under the POSIX interface a compile failure reads `Failed: POSIX code N: message at offset M`**
  (`#pattern posix`, tests 18 and 19). A reader that knows `Failed: error N` alone reads such a pattern as
  compiled.

**How to find such a form: read what stands under a case.** List every line between a pattern and the next
empty line that begins with `#` or `/`: 12 lines in the 30 inputs, 11 of them under a pushed pattern. List the
patterns that have a `** ` line by their message: 48 patterns here, and the warnings are four of the messages.
Both lists are short and are read in a minute.

**The upstream runner's command.** `RunTest` runs `pcre2test -q -8 testdata/testinputN OUT` from a directory
that holds `testdata`; for test 2 it copies `testbtables` beside it and appends the output of `pcre2test -q -8
-error -80,-62,-2,-1,0,100,101,191,300`. Run so, the pinned 10.47 build (8-bit, UTF, no JIT) writes the expected
output byte for byte for 22 of the 30 inputs. The others need a 16-bit or 32-bit library (11, 12, 13), the JIT
(17), a build without `\C` (23) or EBCDIC (28, 29); `heap` tests the environment. Scratch tools of the
measurement: `rust/target/routed_in_5/g20/repro30.py` and `reader30.py` (ignored storage; the tracked reader
takes the three forms with `ROUTED-IN-6`'s step (2)).

**Where the tool can state an option in the text, write it there (2026-12-15, `PGEN-REGEX-PCRE2-0091`).** Rule 4
asks a pattern without its test's options. The other half: put each option that has an inline form in front of
the pattern (`i`, `m`, `s`, `x`, `xx`, `n`, `r`, `a` as `(?…)`; `dupnames` as `(?J)`; `utf`, `ucp`, a newline
convention, `no_auto_possess` and others as `(*…)` items, before the letters). The new text is a pattern of its
own: its reference is the tool on that text with no modifier, so no judgement of mine about an option enters the
comparison. The test's own verdict only says whether the text states the test's conditions (4,649 of 4,686
here). On 4,686 such texts the parser refused none that PCRE2 compiles and two new causes of a false accept
appeared, neither visible on a pattern's text alone (ledger `REGEX-0161`, `REGEX-0162`). Ask a text that both
8-bit modes refuse of the 16-bit and 32-bit libraries before calling it a defect: 13 of 39 compiled there.
