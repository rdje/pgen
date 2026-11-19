---
id: a-sentence-of-a-standard-is-implemented-condition-by-condition-and-its-own-example-is-run
topic: sv-preprocessor
title: A sentence of a standard quoted as the basis of a change is implemented condition by condition, and the example the standard prints under it is run through the product before the change is called done — one condition implemented and the sentence quoted reads as the whole sentence implemented
answers:
  - "I quoted the clause in the leaf and implemented it — how do I know I implemented all of it"
  - "the standard's own example is refused by the parser — how did that get past every gate"
  - "the corpus is green and the clause is cited — what did nobody run"
  - "a sentence has two exemptions and I needed one — what do I owe for the other"
  - "which texts do I run before a release that cites a clause"
  - "the service panicked on a non-ASCII character — why did no enumeration find it"
tags: [standard, clause, example, census, svpp, release, verification]
date: 2026-11-13
provenance: SV-CORPUS-GRAD.13c.2v.50 (ledger SVPP-0040, SVPP-0041), found while preparing svpp release 1.0.20; the sentence was first quoted by SVPP-EXPANSION.5(p) on 2026-10-06
reverify: "bash docs/tasks/artifacts/sv_corpus_grad/triple_quoted_string_outside_lists/run.sh | grep -c 'text=f1_standard_example_macro_text_across_lines reader=.* rc=3 '   # 2 while SV-CORPUS-GRAD.13c.2v.50 is open, 0 after"
---

# A sentence of a standard is implemented condition by condition, and its own example is run

**What happened.** 1800-2023 §22.5.1 says: "A newline character that is not contained in a triple-quoted string
literal or in a block comment and is not preceded by a backslash shall end the macro text." Two exemptions in one
sentence. On 2026-10-06 a leaf quoted the sentence and implemented the block comment, which was the case at hand. The
leaf closed with the sentence in it. The table of what differs between the editions listed the triple-quoted string
"in text and macro text", and no leaf took that row for macro text.

Five weeks later a release let a formal's default value hold a triple-quoted string across a line, and its test case
quoted the next sentence of the same clause: "Newline characters within a triple-quoted sting literal used in a macro
will not terminate the macro definition". The standard prints an example under it. Run through the product, the
example was refused, by the parser and by both readers of the preprocessing service. Eleven more texts followed: under
that edition the service substitutes an argument, and expands a macro, inside a triple-quoted string that holds a
quotation mark, and reports nothing.

No gate could have seen it. The corpus has 16,336 files; 4 hold three quotation marks in a row, and none in the
affected shape. Every gate that was green was green about the texts it read.

**The rule.**

- A sentence quoted as the basis of a change is taken apart: each condition, each exemption, each construct it names.
  Each gets a test in the change, or a leaf that owns it. "Quoted" is not "implemented".
- The examples the standard prints under a clause are texts. Run each through the product, under its edition, before a
  change that cites the clause is called done: a legal one must pass with the output the standard shows, an illegal one
  must be refused. This costs minutes, and it is the one population no corpus contains by accident.
- A table that says an edition "has" a construct is a list of work. Each row is implemented, or owned.
- A new citation of an old clause is a reason to re-read the old one: the second sentence was found only because a
  later change needed the first.

**What the examples found next (2026-11-16).** Transcribed as a population, the 44 examples 1800-2023 prints under
clause 22 read wrongly in four places on the release just shipped. One of them was a crash: the standard prints an en
dash in a macro's text, and two functions of the service slice their text at every byte. `module m; wire é;
endmodule` ended the process. No enumeration had given the whole service a character of more than one byte: the one
that held such characters drove a single reader function.

- The examples are transcribed once, with what the standard says of each, and run at every release
  (`docs/tasks/artifacts/sv_corpus_grad/clause22_examples/run.py`).
- Transcribe the standard's characters as printed. The en dash was the finding; a tidied copy would have hidden it.
- Every enumeration alphabet holds a character of more than one byte, and at least one enumeration drives the
  whole service with it, not one function.

**How to check.** `docs/tasks/artifacts/sv_corpus_grad/triple_quoted_string_outside_lists/`: the texts, `run.sh`, and
the released pipeline's readings. `docs/tasks/artifacts/sv_corpus_grad/clause22_examples/`: the examples and their
runner. `TOOLBOX.md` §1.5l for running the service's two readers on written texts.
