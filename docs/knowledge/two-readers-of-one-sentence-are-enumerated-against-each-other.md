---
id: two-readers-of-one-sentence-are-enumerated-against-each-other
topic: instruments
title: Two implementations of one sentence of a standard are held together by enumerating every short input into both, in one process, over an alphabet that names every delimiter either reads — a handful of agreeing texts and a second tool's agreement say nothing about where they part
answers:
  - "the grammar and a hand-written scanner implement the same clause — how do I know they agree"
  - "how do I compare a generated parser's rule with a hand-written function on every input"
  - "two tools agree on my three examples — is the reading settled"
  - "how do I drive one grammar rule on thousands of small texts without building a probe"
  - "why did the differential pass and a defect remain"
  - "the differential read zero and the service's two readers still disagree on a text — what did it not compare"
  - "where does a written case's expected value come from"
tags: [differential, enumeration, grammar, scanner, speculate, svpp, testing]
date: 2026-11-12
provenance: SV-CORPUS-GRAD.13c.2v.46 and .13c.2v.47 (svpp release 1.0.19; ledger SVPP-0036, SVPP-0037), .13c.2v.48 and .13c.2v.49 (svpp release 1.0.20; ledger SVPP-0038, SVPP-0039)
reverify: "scripts/engine_mini_tree.sh test the_grammar_and_the_scanner_close_a_list_at_the_same_byte -- --nocapture | grep -c 'SVPP-PAIRS-DIFFERENTIAL: .* differ=0 '   # 22"
---

# Two readers of one sentence are enumerated against each other

**What happened.** 1800 §22.5.1 says where a macro's argument list ends: at a `)` outside matched pairs. The
SystemVerilog family read that sentence in two places, the preprocessor grammar and the preprocessing service's
scanner, written a week apart. A family test set them side by side on two texts, both with matched pairs. They
differed on an opener that nothing closes, and nobody had asked.

The first reading of the difference was three texts and a second tool: "the service reads as Verilator does". Read on
fourteen shapes, Verilator agreed on ten, by a rule that ignores the kind of bracket. Three texts had quoted an
agreement without its mechanism.

Enumerating settled it. Every string of up to five characters over `( ) [ ] { } , a`, put after a list's `(` and given
to both readers: 3,978 of 37,448 lists and 318 of 4,501 defaults differ, all in one direction. A candidate grammar
either reads 0 on that or it does not.

The enumeration then found what it had not been pointed at. With a quote, a slash and a star in the alphabet, 528
defaults differed: a quote that no string closes, and a comment opener, read as characters. With a newline as well,
59 lists differed, and there the scanner was the one off the standard. None of the three was on anyone's list.

**The rule.**

- Two implementations of one clause get a differential test, in one process, before either is trusted and before
  either is edited. The generated rule runs through the parser's `speculate` on a fresh parser per input; the
  hand-written side is called directly. 189,401 strings take 13 s in a debug build.
- The alphabet names every delimiter and lexeme opener that either reader treats specially, not the ones the defect
  at hand involves. A reader's special characters are in its source: read them off, then add a filler letter.
- Count by direction (only A closes, only B closes, both close elsewhere) and by what the differing strings hold.
  One direction and one class means one cause.
- A second tool's agreement is evidence about that tool. Read how it decides before quoting it, on shapes built to
  separate the candidate rules.
- The differential compares the two readers with each other. Where both are wrong it reads 0. Written cases carry
  the standard's answer for what the alphabet cannot spell.
- A difference that stays open is left out of the standing test and read by an instrument, with its leaf named in
  the test. A test that needs a defect in order to pass hides the day the defect goes.

**What the differential did not compare (2026-11-13, release 1.0.20).** The open difference was closed: the scanner
got the edition, the grammar got 1800-2023's triple-quoted string, and the test read 0 with a quote and a newline
together. The first candidate was still wrong. It let a triple-quoted string cross a line inside a directive's
parameter, and the service's older reader refused the text the tree accepted. The test had given the scanner the whole
text. The service gives it one line there, because a directive is one line under that edition. And I had written a
case for exactly that text, with the value the two functions printed. The clause says the opposite. It was found by
running the service's two readers on eight written texts, before any release chain.

- The differential holds two functions together. A service is more than its function: what it hands the function
  decides too. Give each side what its caller gives it, and say so in the test.
- Run the service's whole readers on the written texts as well. A row where one refuses and the other accepts is the
  finding the differential cannot make.
- A written case's expected value comes from the clause. A case filled in from what the two readers print pins their
  agreement, and their agreement is what the test already measures.

**How to check.** `TOOLBOX.md` §1.5k: the standing test and the `pairs_census` instrument, in the mini tree. §1.5l:
the two readers side by side.
