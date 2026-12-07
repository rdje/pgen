---
id: a-check-moved-to-another-layer-is-a-widening-wherever-that-layer-does-not-read
topic: release-and-ops
title: A check moved from one layer to another is a widening wherever the receiving layer does not read — list those places before the build, and state every newly accepted text against the last RELEASED parser, never against the candidate
answers:
  - "I moved a refusal from the grammar to the post-parse validator — what do I owe before the freeze"
  - "a repair of a false refusal leaves a check to another layer — which invalid texts does the release newly accept"
  - "against which parser do I state that a text is newly accepted or newly refused"
  - "how did regex release 1.1.115 come to accept a class range out of order that 1.1.114 refused"
  - "a release accepts invalid texts until the next one — may it ship, and what must it say"
  - "the validator fix refuses what the reference tool refuses — can it still narrow the relaxed profile"
tags: [release, widening, narrowing, over-acceptance, validator, profiles, regex, pcre2, claim-verification, downstream-consumers]
date: 2026-12-07
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, ninth slice (`PGEN-REGEX-PCRE2-0070`, regex release `1.1.115`). The
  repair of `[\ -a]` (ledger `REGEX-0135`) lets the grammar read a class range with a backslash before a whitespace
  character at one end and leaves the order of such a range to the compile-contract validator. The validator does not
  read a class in two places: after an escaped parenthesis and a question mark, and in a class nested in an extended
  class with a blank before the hyphen. Read on the kept probe of `1.1.114`, on the candidate and on `pcre2test` 10.47,
  under both profiles, 22 texts: 7 invalid ones are accepted by `1.1.115` and refused by `1.1.114` (`\(?[a-\ ]` under
  both profiles; `(?[[a - \ ]])` under the default profile, which `relaxed` accepted before). Found before the build,
  disclosed in ledger `REGEX-0137`, the contract and the books; the release's battery asserts the 22-row table before
  it writes a document. The same day a mail to the consumer had called the first text "accepted today": true of the
  candidate, false of every released parser, and corrected by mail. On the prototype of the repairing release
  (`1.1.116`), over 2,956 patterns, the prototype validator refused 11 that the released validator accepts; four are
  of a family the `relaxed` profile has accepted since `1.1.109`, so the release's validator is to read a nested class
  as the active profile's grammar reads it.
reverify: "printf '/\\\\(?[a-\\\\ ]/\\n\\n' | pcre2test   # PCRE2 10.47 prints 'Failed: error 108'; regex release 1.1.114 refuses the same text, 1.1.115 accepts it under both profiles, 1.1.116 is to refuse it again"
---

**Moving a check is two changes.** The layer that gives the check up now reads more; the layer that receives it
refuses only what it reads. Wherever the receiving layer does not look, the release accepts what the previous one
refused. The repair of a false refusal is the widening that was asked for; this second one comes with it unasked.

**List the receiving layer's blind places before the build.** A walk over the pattern's bytes has places where it
does not see a class, a group or a quantifier (after an escape it misreads, inside a construct it skips). Write one
text per place for the construct whose check moved, with its controls, and read each on the last released probe, on
the candidate and on the reference tool. The oracle held none of the seven texts: a population answers only for the
shapes it holds.

**State a change of verdict against the last released parser.** "Accepted today" measured on the candidate tells a
consumer about a parser it cannot have. Every sentence of a release note, a ledger row or a mail that says "newly
accepted" or "newly refused" names two released versions, or one released version and the release being cut.

**A release may ship with such a window, if it says so.** Decide it before the build, give the texts and the place
in the ledger row, the contract and the book, make the release's own battery assert the table, and schedule the
closing release. Publish the two together when a consumer adopts by published revision.

**Measure the repair's other direction per profile.** A validator that sees no profile narrows the permissive
profile whenever it starts to read what that profile's grammar reads differently. Count, over the whole population
and per profile, the texts the released parser accepts and the candidate refuses; a family the permissive profile
has accepted for several releases stays, unless the change is a declared narrowing with its release note.
