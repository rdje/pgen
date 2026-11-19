---
id: a-worked-example-is-a-claim-replay-it-on-a-current-probe
topic: doctrine-and-process
title: A book's worked example is a claim about the parser's output — replay it, and only against a probe that embeds the parser on disk
answers:
  - "how do I check that the JSON in a parser book's worked example is still what the parser emits"
  - "a worked example in the book shows an old AST shape — how would anything have caught it"
  - "why does my example replay fail right after I regenerated a parser"
  - "how do I tell a stale probe from a stale book page"
  - "an example block has '...' in it — is it checked"
  - "which tool replays the per-parser books' examples"
tags: [books, worked-examples, parser-book-lockstep, probes, fingerprints, doctrines]
date: 2026-11-04
status: current
evidence: PARSER-BOOK-LOCKSTEP.4 (`PGEN-PARSER-BOOK-LOCKSTEP-0002`). `scripts/replay_book_examples.py` over 18 example pages in six books, on the `1.0.10` release probe. Of 107 JSON blocks, 49 elided and 58 checkable, 55 reproduced. Three did not: the regex empty pattern, the regex `\Qa\E{3}`, and the vhdl binary addition's `name` in the old `{first, rest}` envelope, whose page's walker also read that envelope. Re-taken: 58 / 58. With the `1.0.9` probe and `--require-current-probe`, all six families read NOT EVALUATED.
reverify: "python3 -I scripts/replay_book_examples.py --require-current-probe   # REPLAY-EXAMPLES: abbreviated=49 reproduces=58 (no DIFFERS); bash scripts/check_parser_book_lockstep.sh  # tier 3 in the OK line"
---

**Every worked example publishes an input and the JSON the parser emits for it, and nothing re-checked either.** A page
stays internally consistent (its prose, its JSON and its walker code agree), so a reader cannot see that the parser moved
on. Three of 58 checkable blocks had: the parser changed shape at a release, and the example was never re-taken.

**The replay**: `python3 -I scripts/replay_book_examples.py` parses each page's input with the release probe and looks
for each JSON block in the dump: as the envelope, the typed tree, any subtree, or a `"key": value` fragment's pairs. A
block that elides part of the tree on purpose (`...`, a `"..."` key, `<target>`) is not a claim, so it is counted as
abbreviated and never passed. Classify the block before parsing the input.

**Bind only against a current probe.** Between a regeneration and the next ceremony build, the release probe embeds an
older parser than `generated/` holds. `--require-current-probe` compares the probe's `--parser-fingerprint` with the
sha256 of `generated/<family>_parser.rs` and reports a mismatching family NOT EVALUATED, by name. That is what separates a
stale page (DIFFERS, a breach) from a stale binary (not a verdict). The doctrine `PARSER-BOOK-LOCKSTEP` runs it as its
tier 3.
