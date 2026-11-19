---
name: project_sv_release_history_demoted_from_layer_a_2026_11
description: "HISTORY (svpp 1.0.17 to 1.0.24, preprocessing service 1.1.0 to 1.1.7; PGEN-SV-CORPUS-GRAD-0503 to -0523, 2026-11-10 to 2026-11-18), demoted VERBATIM from MEMORY.md by MEMORY-ARCH.8 on 2026-11-19: one sentence per release commit, what it shipped and which ledger items it released, and the standing rules that were written into that chain as each was paid for (an emission change owes the whole re-derivation chain; a generator's branch count is not text the parser read; before a release that reverses a reading; the measured binaries and the next release's --previous)."
id: project-sv-release-history-demoted-from-layer-a-2026-11
topic: release-and-ops
title: "The SystemVerilog preprocessor release history that sat in the resume pointer, kept verbatim"
date: 2026-11-19
evidence: "MEMORY.md at 036d5e956, the bullet in_flight_uncommitted, from 'The last commit is PGEN-SV-CORPUS-GRAD-0523' to the sentence before the mirror's line: 7005 bytes, copied here unchanged. Each release it names has its own block in docs/tasks/SV-CORPUS-GRAD.md and its entry in CHANGES.md; this record is the compressed chain, not the system of record of any release."
reverify: "bash scripts/check_memory_architecture.sh   # MEMORY.md under both caps, one pointer here; git log --oneline --grep='PGEN-SV-CORPUS-GRAD-05' | head   # the commits it names"
answers:
  - "which svpp and preprocessing-service releases shipped between 1.0.17 and service 1.1.7, and in which commits"
  - "what did each svpp release from 1.0.17 to 1.0.24 release from the bug ledger"
  - "where did the release history that used to be in MEMORY.md go"
  - "what does an emission change that moves the generated SystemVerilog parser's text owe before its commit"
  - "which scratch directory is the next svpp release's --previous"
  - "why does the svpp family's claimed status read Mostly Done"
tags: [memory-architecture, layer-a, svpp, release-history, sv-corpus-grad]
status: current
metadata:
  node_type: memory
  type: project
  created: 2026-11-19
  owning_tree: MEMORY-ARCH
---

# The SystemVerilog preprocessor release history that sat in the resume pointer

Layer A (`MEMORY.md`) holds where the work is now and nothing else. Its `in_flight_uncommitted` bullet had grown a chain
of one sentence per release commit, newest first, each joined to the next by "on". It is history: every release it
names has its block in `docs/tasks/SV-CORPUS-GRAD.md` and its entry in `CHANGES.md`. `MEMORY-ARCH.8` moved the chain here
on 2026-11-19, unchanged, because rules that were paid for are written into it and must stay findable.

Two things in it are no longer current and are kept as written: "The last commit is" (the last commit is what
`git log -1` prints), and the measured binaries' directory where an older sentence names an earlier one (the current
one is in `MEMORY.md`).

## The chain, verbatim

The last commit is `PGEN-SV-CORPUS-GRAD-0523` (preprocessing service `1.1.7`, no grammar byte, svpp stays
`1.0.24`: `.13c.2v.64` DONE, `SVPP-0060` and `SVPP-0061` released; a formal in a string literal inside a macro
string is not replaced (`MARK_NESTED`, read through `plain_string_substitution`), a define that leaves a
`` `" `` open is refused at the define; held by one test of both readers on 19 texts, the bundle
`what_a_macro_string_means/` and the differential's 20 pins and eight closed classes; chain scratch
`rust/target/svpp_1025r`, release probe `eeebdad524c9`, the next release's `--previous`; ⛔ OPEN, and next
after that repair: `.13c.2v.65` (`SVPP-0063`, svpp `1.0.25`: the GRAMMAR refuses a define whose text leaves a
string literal open; it reverses a reading, so the whole bank, every contract sentence and grammar comment
that says the quotation mark "stays a character", and three tests of `tree.rs` that parse such defines come
first); `.13c.2v.66` owns what was owed beside; a macro inside the inner literal is NOT decided by the
standard, the service's reading is a recorded decision), on `PGEN-SV-CORPUS-GRAD-0522` (documents and a
bundle: `docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/`, 13 texts, 14 of 26 readings as the
standard reads on `1.0.24` and 2 of 7 with the parser alone; `.13c.2v.65` OPENED, ledger `SVPP-0063`: the
parser alone accepts a define that leaves a string literal open; it goes with `.13c.2v.64` in svpp release
`1.0.25`), on `PGEN-SV-CORPUS-GRAD-0521` (svpp `1.0.24`, AST-dump schema `13` kept, service `1.1.6`:
`.13c.2v.56`, `.62`, `.63` DONE, `SVPP-0052`, `SVPP-0058`, `SVPP-0059` released; a macro string closes on its
logical line and each `` `" `` carries what it is, a define whose line ends inside a block comment is refused
under the 2005 and 2017 editions, generation writes white space after an escaped name; held by two tests of
both readers, five bank cases and the standing differential's 22 pins and eight closed classes; chain scratch
`rust/target/svpp_1024r`, the next release's `--previous`; `SVPP-0062` rejected by the sentence on macro text
split across a string literal; director 2026-11-18: the LRM is the judge, no deviation by default, tools at
their latest version (Verilator 5.054); `.13c.2v.59` for the SV parser's string literal; the label stays
`Mostly Done`), on `PGEN-SV-CORPUS-GRAD-0520` (documents and a bundle: `.13c.2v.62` opened, ledger
`SVPP-0058`), on `PGEN-SV-CORPUS-GRAD-0519` (svpp `1.0.23`, AST-dump schema `13`, service `1.1.5`:
`.13c.2v.58`, `.55`, `.60`, `.61` DONE, `SVPP-0055`, `SVPP-0051`, `SVPP-0056`, `SVPP-0057` released; an
escaped name in a define ends before a backslash that continues the line), on `PGEN-SV-CORPUS-GRAD-0518` (svpp
`1.0.22`, schema `12`, service `1.1.4`: `.13c.2v.54` DONE, `SVPP-0049`, `SVPP-0050`, `SVPP-0053`, `SVPP-0054`
released), on `PGEN-SV-CORPUS-GRAD-0517` (documents and scripts: `.13c.2v.57` DONE, the svpp book prints no
stray backtick, `scripts/book_stray_backticks.py`, the book gate's arm `rendered_code_spans`;
`LIVE-DOC-CONTAINMENT.14` opened for the four other books), on `PGEN-SV-CORPUS-GRAD-0516` (svpp `1.0.21`,
AST-dump schema `11`, service `1.1.3`: `.13c.2v.50`, `.52`, `.53` DONE, `SVPP-0040`, `SVPP-0041`, `SVPP-0043`
to `SVPP-0048` released; macro text is read by its tokens, held by
`the_two_readers_and_the_tree_read_every_short_text_alike`, `TOOLBOX.md` §1.5m; ⛔ OPEN and NEXT: `.13c.2v.54`
with `.13c.2v.56` (`SVPP-0049`, `SVPP-0050`, `SVPP-0052`), then `.13c.2v.55` (`SVPP-0051`); the label stays
`Mostly Done`), on `PGEN-SV-CORPUS-GRAD-0515` (preprocessing service `1.1.2`: `.13c.2v.51` DONE, `SVPP-0042`
released; the service returns on every text, held by `the_service_returns_on_every_short_text`, `TOOLBOX.md`
§1.5l; no svpp parser release), on `PGEN-SV-CORPUS-GRAD-0514` (documents only: the clause-22 examples are a
population, `docs/tasks/artifacts/sv_corpus_grad/clause22_examples/run.py`; the panic logged), on
`PGEN-SV-CORPUS-GRAD-0513` (svpp `1.0.20`, schema `10` unchanged, service `1.1.1`: `.13c.2v.48`, `.49` DONE,
`SVPP-0038`, `SVPP-0039` released; a quotation mark is read by the edition in the scanner of lists and in the
grammar's text, lists and defaults; `SVPP-EXPANSION.9.3`(d) part 3 closed, the prediction stays, `TOOLBOX.md`
§1.5l), on `PGEN-OPS-MEMSAFE-0037` (the sweep after `1.0.19`, and what it measured), on
`PGEN-SV-CORPUS-GRAD-0512` (svpp `1.0.19`, AST-dump schema `10`: `.13c.2v.45`, `.46`, `.47` DONE, `SVPP-0035`
to `SVPP-0037` released; the tree closes a list where the service's scanner does, held by the standing test
`the_grammar_and_the_scanner_close_a_list_at_the_same_byte`, `TOOLBOX.md` §1.5k; `.13c.2v.48` / `SVPP-0038`
OPEN; `GRAMMAR-WELLFORMED.H.20.4` done), on `PGEN-OPS-MEMSAFE-0036` (the §8 pass and its record; `.11` opened,
parked), on `PGEN-CI-PARITY-GATE-ROT-0131` (mirror run 14 recorded GREEN in `.125`; `.126` opened; documents
only), on `PGEN-SV-CORPUS-GRAD-0509` to `-0511` (`.13c.2v.45`, `.46` opened, enumerated and read three ways;
their leaves hold it). ⛔ THE SVPP FAMILY'S `claimed_status` READS `Mostly Done` UNTIL RELEASE `1.0.21` CLOSES
`SVPP-0040` AND `SVPP-0041` (`SV-CORPUS-GRAD.13c.2v.50`) AND `SVPP-0043` AND `SVPP-0044` (`.13c.2v.52`) AND
`SVPP-0045` (`.13c.2v.53`) AND MOVES IT BACK IN THE SAME COMMIT), on `PGEN-ENGINE-UNIVERSAL-SERVICES-0214`
(leaf `.127` DONE: the director returned `-0213`'s seven findings to me, and each is closed, decided or
scheduled in its leaf; ⛔ AN EMISSION CHANGE THAT MOVES THE GENERATED SYSTEMVERILOG PARSER'S TEXT OWES THE
WHOLE RE-DERIVATION CHAIN BEFORE ITS COMMIT: PRICE IT, BATCH IT, AND LAUNCH IT WITH
`scripts/emission_chain.sh` (`prep` runs `scripts/emission_delta.py` on a declarations file with both
identities and its control; `run` re-derives the parse-cost baseline at the planned stop and resumes;
`TOOLBOX.md` §1.4c, `docs/knowledge/an-emission-change-owes-the-rederivation-chain.md`); THE LAUNCHER HAS NOT
YET RUN A WHOLE CHAIN, SO READ ITS FIRST ONE STEP BY STEP), on `PGEN-ENGINE-UNIVERSAL-SERVICES-0213` (`.121`
L5 and `.126`: every generated parser offers `speculate(…)` and `position()`; one parser, one whole parse,
decided and final), on `PGEN-ENGINE-UNIVERSAL-SERVICES-0212` (the resume pointer's next action corrected), on
`PGEN-ENGINE-UNIVERSAL-SERVICES-0211` (`.121` L5: the entry twin and the `$text`-pieces fusion DECIDED NOT
BUILT, 0.63 / 0.67 % of a whole run), on `PGEN-SV-CORPUS-GRAD-0508` (`.13c.2v.44`: the bank pins a malformed
directive in a group under all 15 directive words; ⛔ A GENERATOR'S BRANCH COUNT IS NOT TEXT THE PARSER READ),
on `PGEN-SV-CORPUS-GRAD-0507` (`.13c.2v.43`: the stress's dead branch defined and tested), on
`PGEN-SV-CORPUS-GRAD-0506` (svpp `1.0.18`; `SVPP-0033` and `SVPP-0034` released), on
`PGEN-SV-CORPUS-GRAD-0503` (svpp `1.0.17`, schema `9`) and the switch's `PGEN-SVPP-EXPANSION-0075` (the tree
is the pipeline's default reader, service `1.1.0`);
