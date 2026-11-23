---
id: a-published-derived-table-has-its-own-invocation-run-its-check-before-a-release
topic: stimuli-and-certificates
title: A published derived table has its own invocation — run the table's check before a release; a look-alike command of mine answered another question
answers:
  - "the certificate says UNKNOWN=0 but the certification page says not certified — why"
  - "does --report-certificate-coverage read @default_profile"
  - "which command derives the grammar certification status page"
  - "how do I re-derive the certification table and record it"
  - "a rule reachable only under another profile — is it proved or unknown in the certificate"
  - "my battery passed and a derived page of the book is now false — how did that happen"
tags: [certificate, default-profile, profiles, derived-pages, certification-status, release, regex, proofs]
date: 2026-11-23
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, second slice (`PGEN-REGEX-PCRE2-0058`) and
  `ENGINE-UNIVERSAL-SERVICES.132`. Through two slices I read the regex certificate with `--grammar-profile pcre2`:
  `total=293 proof=19 witness=274 UNKNOWN=0`. The published table
  (`docs/book/src/grammar-certification-status.md`) is derived by `scripts/report_grammar_certification.sh`, which
  names no profile: on the same grammar it read `293 rules · 274 witness · 14 proof · 5 unknown`, not certified. The
  cause was in the tool (the proof pass was not told the default profile the grammar had been filtered by) and is
  repaired; the two commands now print the same bytes for every grammar that declares a default.
reverify: "bash scripts/report_grammar_certification.sh --check docs/book/src/grammar-certification-status.md   # rc 0: the published table equals a fresh derivation"
---

**What happened.** A release kept an older reading of a construct for the `relaxed` profile, behind a rule gated to
that profile. Five rules became reachable under `relaxed` alone. Under the default profile no sample can witness
them, and the certificate covers them with a proof that the profile strands them. That proof was gathered for a
*named* profile only. My command named it; the published table's command does not.

**The rule I take from it.** A page that a script derives is checked with that script, not with a command that
looks like what the script runs. Before a release:

```sh
bash scripts/report_grammar_certification.sh --check docs/book/src/grammar-certification-status.md
bash scripts/check_grammar_certification.sh --restamp      # after the table is re-derived: one line in the record
```

The first takes about a minute and names the row that moved. It is not in the commit hook (the hook's tier is a
staleness argument with a budget), so nothing else would have read the table that day.

**What the tool does since `ENGINE-UNIVERSAL-SERVICES.132`.** `--report-certificate-coverage` with no
`--grammar-profile` is asked under the grammar's declared `@default_profile`: the filter, the generated parser and
the proof pass read one configuration. A grammar that declares no default (SystemVerilog) is asked with no profile,
as before, and its per-profile proofs still need the profile named.

**The general form.** When two commands should give one answer and I have only ever run one of them, I have not
measured the other. The certificate, the linter and the generator each resolve a profile; ask each the way its
consumer asks.
