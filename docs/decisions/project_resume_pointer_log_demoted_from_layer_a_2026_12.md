---
name: project_resume_pointer_log_demoted_from_layer_a_2026_12
description: "HISTORY, demoted VERBATIM from MEMORY.md at f302fafcf by MEMORY-ARCH.9 on 2026-12-17, on the director's question why the file was appended to: the whole block Current state of the resume pointer, above all its bullets next_action (9 kB) and in_flight_uncommitted (10 kB), which had become a log of finished releases and of rules paid for, 2026-08 to 2026-12. Nothing here says what is next: MEMORY.md does. Read this only to find an old rule or the context of an old release."
id: project-resume-pointer-log-demoted-from-layer-a-2026-12
topic: release-and-ops
title: "The log that had grown in the resume pointer until December 2026, kept verbatim"
date: 2026-12-17
evidence: "git show f302fafcf:MEMORY.md, 32403 bytes: everything from its heading 'Current state' on, with line breaks added and no word changed (checked by the script that moved it)."
reverify: "bash scripts/check_memory_architecture.sh; git show f302fafcf:MEMORY.md | less"
answers:
  - "where did the text that used to be in MEMORY.md go"
  - "which standing rules were written into the old next_action bullet of the resume pointer"
  - "what may be written into MEMORY.md and what may not"
tags: [memory-architecture, layer-a, history]
status: current
metadata:
  node_type: memory
  type: project
  created: 2026-12-17
  owning_tree: MEMORY-ARCH
---

# The log that had grown in the resume pointer, kept verbatim

`MEMORY.md` is overwritten at each update and holds the next action. That is the rule of `MEMORY_ARCHITECTURE.md` §6 and of the file's own header, and it
was broken: each finished release was added beside the next step instead of replacing it. The director asked about it on 2026-12-17: *"Isn't MEMORY.md there to
point to the next action. and it shall be override and not append"*, and *"it shall contain only the next action"*.

The text below is what stood there, unchanged. It is history. The releases it names have their task leaves and their entries in `CHANGES.md`. Where it says
"next", "now" or "open", it speaks of its own day.

## The text, verbatim

### Current state (OVERWRITE this block each update — do not append) (as it stood)
> ⛔ **DERIVED, never stored** (`docs/DERIVED_STATE_CONTAINMENT.md` R1/R3): a field a command answers EXACTLY is not written here — it is looked up.
> `git log -1 --oneline` = last commit · `git rev-list --count origin/main..HEAD` = unpushed (cadence **400** or an explicit order →
> [[feedback_push_pacing]]) · `docs/TASK_TREE.md` = every tree, its frontier, and the routed queue. A stored copy of these drifts silently; the push
> counter did, and was wrong BY CONSTRUCTION (writing it takes a commit, which increments it).
- **active_work_unit**: ⭐⭐ **MAKE THE SV PARSER RELEASE-READY — ALL AXES. The other consumed parsers progress beside it, in an order I set (director
  2026-12-16, replaces the lane lock: [[feedback_every_consumed_parser_progresses]]). SV ships to Nexsim "with 100 % confidence"** ("100 % confidence"
  = the EXISTING bar with no waivers — axis 1 ✅ literal 0, **the axis-2 bar is DERIVED by `SV-CORPUS-DENOMINATOR` on every commit and is NEVER stored
  here — it read **288** in this block while the gate derived **282**, which is the drift R1/R3 exists to stop; run `bash
  scripts/check_sv_corpus_denominator.sh` for the live `adjudicated/routed/no-verdict/dark/bar` tuple — but the DENOMINATOR is the real bar: only 46.3
  % of the corpus is adjudicated (`.13`)**, no residual explained away) → [[project_nexsim_sv_signoff_delivery_focus]] (**read its 2026-08-08 section
  first**). ⛔ **PARKED, not abandoned — the roster is DERIVED, so read `docs/TASK_TREE.md` for it** (this block's own header: the index is where every
  tree, its frontier and its status live; a copy here rots). ⭐ **The horizon REGISTER is `LANG-CAPABILITY-AUDIT.11`** (director 2026-08-10): every
  commitment in [[project_horizon_universal_parser]] is owned or explicitly parked there — 6 priced rows had NO owning leaf; capability work is
  greenlit standing ([[feedback_capability_work_is_greenlit_by_standing_authorization]]) but the P2-5 parametric SYNTAX is an open director call.
- ⭐⭐⭐ **DIRECTOR ORDERING 2026-08-15 — its first half is DISCHARGED (`CI-PARITY-GATE-ROT.32`(d), `-0032`, leaf CLOSED), so the second half IS the
  standing order**: *"we absolutely need to make the necessary agnostic changes to PGEN engine and the SV EBNF to release the SV parser"* — HIGH
  PRIORITY, the make lane CLOSED. ⛔ Note **agnostic** engine changes + **SV EBNF**: the release path is engine-universal work, not SV special-casing.
- ⛔⛔ **NEVER COMMIT A NUMBER THE SAME COMMAND DID NOT PRINT** (2026-09-03, `-0007`/`-0008`: twice "bank 7/7" was committed while the bank crashed on
  an unbound variable) — every commit that quotes a bank/gate count runs that bank in the SAME shell command and is chained on its exit code AND its
  summary line (`&& grep -q 'N/N as declared'`); read the instrument's last line, never the number you intended.
- **next_action**: ▶ **PNT mode, ordered by the director 2026-11-10**, from `PGEN-SV-CORPUS-GRAD-0506` (svpp `1.0.18`, AST-dump schema `9` unchanged,
  SHIPPED 2026-11-12: `.13c.2v.41` and `.13c.2v.42`, a comment ending `\*/` in a macro ends at its `*/` under `verilog_2005` / `sv_2017`, and
  generation's default values parse; `SVPP-0033` and `SVPP-0034` released, no corpus tree or verdict moved; ceremony binaries
  `rust/target/svpp_1018/bin/`, release probe `8f99c99d317f`, scratch `rust/target/svpp_1018/` with `prereg.md` (three amendments), `notes.md` and
  `clock/`; before it `1.0.17`, `-0503`, release probe `659bef713ace`, the tree holds every byte). ⭐ **DIRECTOR 2026-11-11: the four decisions and the
  not-done list are MINE to decide, to the bar "sota, signoff, production-grade, highly beneficial to PGEN"**
  (`docs/decisions/feedback_answer_your_own_technical_questions.md`, the seventh costume; the decisions and their reasons are the delegation section
  of `docs/tasks/SV-CORPUS-GRAD.md`, `PGEN-SV-CORPUS-GRAD-0497`). Decided: the default reader MOVES TO `tree`; the `` `endif `` comment is not shipped
  alone, its whole class (36 to 46 dropped comments in the census) ships in one schema-`9` release; the embedding API contract's statement on the
  integration surface stands (the svpp contract is corrected); the family-neutral checker is unparked. **Next, in order:** (1) done,
  `PGEN-SV-CORPUS-GRAD-0498`: **`SV-CORPUS-GRAD.13c.2v.39`**, `systemverilog` and `systemverilog_preprocessor` publish a `FamilyContract` through the
  API (`2.4.0`); A RELEASE NOW MOVES THREE CONSTANTS WITH ITS CONTRACT (`rust/src/families/systemverilog/mod.rs`,
  `rust/src/families/systemverilog_preprocessor.rs`), and check J of `SVPP-CONTRACT-REFERENCE` refuses a commit where they differ. (2)
  **`DOCTRINE-GAP-OWNERSHIP.24`**, first slice done (`PGEN-SV-CORPUS-GRAD-0499`: `item` blocks; the SystemVerilog book's rules from its own grammar;
  seven of its pages and the svpp API page rewritten on tested code, 67 derived blocks). ⛔ BEFORE WRITING "nothing reads X", SEARCH FOR A GLOB:
  `scripts/replay_book_examples.py` replays every `examples-*.md` page and my census by page name missed it. Second slice done
  (`PGEN-SV-CORPUS-GRAD-0500`): the replay reads elided trees as patterns and the Json Carrier pages by section (check H retired), a test holds the
  dump envelope for all seven families, and the `vhdl` / `rtl_frontend` / `rtl_const_expr` books are corrected in 20 places. Owed there: those books'
  Rust compiled, their quoted rules read, the instrument reading `rtl_const_expr`, `json`, `regex`. **`.13c.2v.38`** still owes `json-carrier.md`,
  `schema-versioning.md`, `preprocess-parse-pipeline.md`, `speed.md`, `glossary.md`, `welcome.md`; **`.13c.2v.37`** the contract's *Runtime Execution
  Stage* and *Editions and Profiles*, and `preprocessing-service.md` (read with the switch). (3) done, `PGEN-SVPP-EXPANSION-0075`: **the switch**. ⛔ A
  PRE-FLIGHT FOR A RELEASE THAT MOVES A DEFAULT REPLAYS EVERYTHING DOWNSTREAM OF THE LANES (the pins, the re-adjudication, both censuses, the
  denominator), not the lanes alone: four of its seven stops were that; and a ledger entry opened without its release moves the family's
  `claimed_status` in the same commit. (4) done, `PGEN-SV-CORPUS-GRAD-0503`: **`.13c.2v.35`**, svpp `1.0.17`; the ceremony now runs the round trip
  (`docs/tasks/artifacts/sv_corpus_grad/svpp_round_trip/roundtrip.py`), the comment census with `--check` and the added-fields comparison under four
  profiles. ⛔ A RELEASE THAT RENAMES OR REMOVES A RULE GREPS EVERY GATE SCRIPT AND CONTRACT FOR THE OLD NAME AND RUNS THE FAMILY'S QUALITY GATE IN ITS
  PRE-FLIGHT (its one stop); and a population proof is read per FIELD, not per file. (4b) `PGEN-SV-CORPUS-GRAD-0504`: **`.13c.2v.40`** (a), (c) done,
  (b) diagnosed: the ceremony's `round_trip_coverage` step stops on a tree shape nothing held (`roundtrip.py coverage`), and `closed_loop_stress.py`
  counts the branches it picks and never completes (`--max-depth`, `--require-no-dead-branch`; 25 dead at the default budget, the generator falls back
  silently). ⛔ READ THE GENERATOR'S OWN BRANCH RECORD (`--coverage-output`: picked, completed, reasons) BEFORE CALLING A STRESS RESULT A STATEMENT
  ABOUT THE GRAMMAR; after any doctrine run or `make` gate, `sv_ceremony_binaries.sh restore` before measuring on `rust/target/debug/ast_pipeline`; a
  drafted result is a script that refuses any other log. (4d) done, `PGEN-SV-CORPUS-GRAD-0506`: **`.13c.2v.41` and `.13c.2v.42`**, svpp `1.0.18`; the
  ceremony's stress steps run at `--max-depth 48 --require-no-dead-branch`. ⛔ A STRESS THAT READS CLEAN HAS A REACH: READ `branches_succeeded` AND
  `dead_branches` BESIDE `refused`; SCREEN A GENERATION-ONLY CANDIDATE ON THE GRAMMAR FILE AGAINST THE RELEASED PARSER BEFORE ANY REBUILD, AND A
  LANGUAGE-MOVING ONE ON ITS OWN EMITTED PARSER IN THE MINI TREE (`rust/target/svpp_1018/chain.sh`); A REFUSED GENERATED SAMPLE MAY BE THE PARSER'S
  FAULT, READ IT AGAINST THE STANDARD BEFORE BLAMING GENERATION (`SVPP-0034`). The engine's sampler question is `ENGINE-UNIVERSAL-SERVICES.125`,
  parked. (4c) history, **`.13c.2v.41`, ledger `SVPP-0033`**: at depth 40 the parser refuses 82 of 144,082 generated samples, an escaped identifier in
  a default value with no white space after it (`macro_default_chunk_line` / `_multiline`); generation side, release `1.0.18`: screen the candidate on
  the grammar file before any rebuild, find the budget with no dead branch on twelve seeds (40 leaves one), then the ceremony's stress steps at that
  budget. The svpp family's `claimed_status` reads `Mostly Done` until that release sets it back. Open beside it: `.13c.2v.40`(d). (5) done,
  `PGEN-ENGINE-UNIVERSAL-SERVICES-0213`: `ENGINE-UNIVERSAL-SERVICES.121` closed (L5's last item is `speculate(…)` / `position()` in every generated
  parser; the comment that named `macro_formals` was already corrected by `-0506`) and `.126` (one parser, one whole parse). (6) done 2026-11-12:
  `CI-PARITY-GATE-ROT.125`, the whole mirror, once, on the program's last commit (run 14, GREEN). A ceremony runs alone on the host; I prepare
  documents and the checker beside it and commit after it. Parked behind these: `ENGINE-UNIVERSAL-SERVICES.124`. A ceremony's length: `python3
  scripts/svpp_ceremony_durations.py estimate`, never recalled (`1.0.16`: 3 h 55 min; `1.0.17`: 4 h 29 min). The §8 census ran 2026-11-11 02:00 and
  removed nothing (disk 37 % used; the large directories are the build cache and evidence directories that tracked records name); next due after
  2026-11-12 02:00, never beside a chain. ⛔ STANDING RULES, each paid for: before a release chain's build run `scripts/check_doctrines.sh` (90 s,
  reads the working tree); a grammar release goes through `scripts/svpp_release_ceremony.sh` (prep, run, `--resume`), which stops on each step's
  printed verdict; write the pre-registration before any release byte moves, name the instrument of every refutation criterion, and screen the
  candidate with `closed_loop_stress.py` at twelve seeds under ALL FOUR profiles first (`rust/target/svpp16/chain.sh` is the form); a hand re-pin is
  done by a script that refuses a moved row outside the release's rules; never carry an estimate from the tree reader alone to a pipeline row, measure
  the row; on a loaded host read instructions and the median beside the lowest seconds; no commit and no edit under `grammars/` or `rust/src` while a
  ceremony runs (its source stamp); no commit at all while a mirror replays (`CI-PARITY-GATE-ROT.126`); a mirror is NOT a push trigger (400 unpushed
  or the director's explicit order); stop a guarded chain by signalling the GUARD; prove a measured binary by fingerprint (`sv_ceremony_binaries.sh`);
  a NEW tracked doc under `docs/contracts/`, `docs/reference/` or the root must be listed in the mirror's allowlists; the mirror launches through
  `make -C rust SHELL=/bin/bash ci_workflow_local_gate_guarded`, never a hand-composed guard line, and no cleanup or sweep runs beside it; a closure
  gate's rc 0 does not say its surface is true, read the printed line; a status umbrella's `passed` is its computation's bit. ⭐ DIRECTOR 2026-10-19:
  svpp expansion is a service over the svpp AST (`project_svpp_expansion_is_a_service_over_the_svpp_ast`,
  `project_pgen_is_a_service_provider_shared_contracted_services`); the code's default reader is still `stage` until the switch's commit (decided
  2026-11-11, above). ⭐ DIRECTOR 2026-11-04: every parser book in lockstep with its EBNF (`PARSER-BOOK-LOCKSTEP`). **Open (unchanged)**:
  `SVPP-EXPANSION.4c.4` (director's call); `.6d.9` / `.6d.5` parked; `.13c.2x.5` / `.13c.2x.8` governance; `.13c.2v.10`'s leg-3 wiring; the burnable
  classes; `LANG-CAPABILITY-AUDIT.10.19`; embedding API `2.2.0` stays a minor (decided 2026-11-11, `.13c.2v.39`). ⇒ (earlier entries demoted
  2026-11-10 to keep this layer inside its byte cap: each DONE slice has its task-tree section and its `CHANGES.md` entry.)
- ✅ `ENGINE-UNIVERSAL-SERVICES.79` DONE 2026-08-31 (the per-frame census: DEBUG is the binding build mode by 7.83× and SystemVerilog the binding
  family in both; a release cell cannot be derived from its debug cell; 9 of 22 cells unmeasured, each naming the leaf that removes it) · `.87` CLOSED
  `-0160` (the reservation default `max(96 MiB, physical_memory / 64)` with NO cap; the linearity measured 0.010 % off the reservation ratio; `.84`
  ROUTED + PARKED: peak RSS QUADRATIC in nesting depth on `return_annotation`, linear on SV, WHERE not pinned — an INSTRUMENT question first) · `.62`
  ROUTED + PARKED behind `.61`(b) (SystemVerilog declares NO `@default_profile`, so an UNNAMED profile parses the UNION of every dialect — 28 of 28
  verdict differences; every tracked number is an `sv_2017` number and the bare `--parse systemverilog <f>` spelling is NOT comparable). ⛔ Full detail
  is layer B (those leaves) — do not re-derive here; `contacting a limit is not being stopped by it` →
  [[contacting-a-limit-is-not-the-same-as-being-stopped-by-it]].
- ⛔⛔⛔ **HOW I READ EVIDENCE, MEASURE AND PUBLISH — ten standing disciplines, each one paid for by a withdrawn claim, live VERBATIM in
  [[feedback_standing_evidence_reading_disciplines]]** (demoted from here by `MEMORY-ARCH.7`, 2026-09-03, at 32 693 of 32 768 bytes; a cap is never
  raised): the FRAME a number arrives with · apply-test-revert in ONE step · falsify the EXPLANATION of a green control · the pre-registration series
  (quantity/sentence/set/lifetime/estimator/bound/count/identity/control-scope/provenance) · an oracle's blind spot is inherited · never measure RSS
  on a busy machine · `^#{2,6} [^\`]*\`` never `^### \`` · on a dirty resume `ps` for orphans BEFORE reading the diff · a findings callout and an
  ESCALATION are claims — grep whether the tree already decided it.

- **in_flight_uncommitted**: none. ✅ DONE `PGEN-REGEX-PCRE2-0103`: regex `1.1.121`, svpp `1.0.29` + service `1.1.13`, SystemVerilog `1.0.255`, VHDL
  `1.0.10`, rtl_const_expr `1.0.3`, one chain, with the neutrality repair `ENGINE-UNIVERSAL-SERVICES.161` in it. ✅ DONE `PGEN-JSON-RFC8259-0005`: JSON
  `1.0.0`, the whole standard. ▶ NEXT: the full CI mirror on `ff264633e` (run 20, `rust/target/mirror_20/mirror.log`), the push if it is green, then
  `JSON-RFC8259.8` with `DONE-BAR.5d` (ready and rehearsed: `rust/target/routed_in_5/g24/j8/`, message `msg8.txt`), `REGEX-0168` (ready: `g24/r168/`),
  and `ENGINE-UNIVERSAL-SERVICES.163` + `.164` (written, not compiled: `g24/tape/fresh.sh`). ✅ DONE `-0536` (2026-11-22):
  `ENGINE-UNIVERSAL-SERVICES.129` + `.13c.2v.71`, SystemVerilog `1.0.254`, VHDL `1.0.9`, svpp `1.0.28` + service `1.1.12`, one chain (`SVPP-0072`,
  `SV-0139`, `VHDL-0008` released: a form feed is white space; a grammar declares its white space with `@whitespace_characters:`); notes
  `rust/target/eus129/design_129.md`. ✅ DONE `-0534` (2026-11-21): `.13c.2v.70` + `.69`, svpp `1.0.27` + service `1.1.11`, schema `15` kept
  (`SVPP-0067` to `SVPP-0071` released); notes `rust/target/svpp_1027/design_1027.md` (D1–D5, the witness matrix) and `prereg_1027.md` (the
  pre-flight's misses). ✅ `ROUTED-IN-5` parts 1 and 2 DONE `PGEN-REGEX-PCRE2-0053`, `-0054` (2026-11-22): the oracle's reader reads the test input as
  pcre2test does and asks each pattern under PCRE2's default options (no parser byte); the gate holds the divergences by case
  (`rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv`). ✅ part 3's first slice DONE `PGEN-REGEX-PCRE2-0055` (2026-11-23):
  regex `1.1.108` / contract `1.1.111`, ledger `REGEX-0117` to `REGEX-0119`; the oracle gate runs under `relaxed` too. ✅ second slice DONE
  `PGEN-REGEX-PCRE2-0058` (2026-11-23): regex `1.1.109` / contract `1.1.112`, ledger `REGEX-0120`, `REGEX-0121`, the extended class `(?[…])` as
  PCRE2's expression with the body's shape kept, by plain recursion on three engine fixes (`ENGINE-UNIVERSAL-SERVICES.130` two `**` in one array,
  `.131` the generator's blank, `.132` the certificate's default profile); ✅ third slice DONE `PGEN-REGEX-PCRE2-0059` (2026-11-30; built and measured
  2026-11-23): regex `1.1.110` / contract `1.1.113`, ledger `REGEX-0122`, 15 nested levels (`scope_kind_depth_below`, `.133`; `.134` DONE `-0215`,
  repaired `-0063`; `DOCTRINE-GAP-OWNERSHIP.27` parked: the prior-art check reads `@predicate_def` as new); ✅ fourth slice DONE
  `PGEN-REGEX-PCRE2-0060` (2026-11-30): regex `1.1.111` / contract `1.1.114`, `REGEX-0123`/`0124`: the syntax of a group number, a name in a
  condition, `\g` no escape (23 cells); the check that a NUMBERED group exists was built and set aside on its timing (+8.4 %):
  `ENGINE-UNIVERSAL-SERVICES.135` (its 29 rows) and `.136` (what a directive costs a parse). ✅ `REGEX-0125` released by `-0098`. ✅ sixth to ninth
  `-0063` to `-0070`: `1.1.112` to `1.1.115` (`CHANGES.md`). ⛔ OPEN in the ledger: `0133`, `0136` (trees), `0151`, `0152`, `0160` (speed), `0161`,
  `0163` (one form), `0166`, `SV-0140` (label `Mostly Done`) (`.151`, with `.140`); `.141` (generator: no forced witness above a gated name). ✅
  eleventh `-0083`: `1.1.117` / `1.1.120`, `x`/`xx`; `.146`, `.148`. ✅ `BOUNDED-QUANT.2` `-0002`: `X{0,m}` is nullable to the guards. ✅ thirteenth
  `-0085`: speed by the grammar's shape, +16.2 %/+21.3 % vs `1.1.116` (was +104 %), verdicts and trees kept; GATE STILL REFUSED. ✅ fourteenth `-0096`:
  `1.1.118`; fifteenth `-0098`: `1.1.119`, oracle `2309/2308/1/0`, speed second by the director. ▶ NOW: CI mirror run 19 on `64c4b8e83` (since 08:34
  UTC, ~6.5 h), then ONE push (SHA to RGX); then `1.1.121` with the engine's emission change, written as `g24/apply_*.py`
  (`MEMO-STORE-SOUNDNESS.4`-`.6`, `.154`); `.140` + `.151` in one emission change; `0161`; `.139`; `.142`; `.143`. the default-option record is the
  pinned release's own since `-0056` (a scratch-built `pcre2test` 10.47; the host's 10.48 verifies it). Scratch: `rust/target/routed_in_5/plan.md`.
  `REPO-HYGIENE.6` DONE `-0075`, `.7` DONE `-0076` (the scope-prefix sweep's scratch is under `rust/target/`). ▶ NEXT `ROUTED-IN-5`, then
  `.13c.2v.72`. The rule (the director, 2026-11-19): `git status` returns nothing at every handoff. A verified copy of the 15 files `-0523`'s chain
  re-derived: `rust/target/svpp_1025r/rederived_tracked/`. ⛔ NEXT, before any release: `REPO-HYGIENE.3` (its step log of `-0005` to `-0065` was
  demoted word for word on 2026-11-19 to the leaf's section *Step log demoted from the resume pointer*, `-0066`: READ IT BEFORE TOUCHING A BUNDLE
  FILE, A HAND_KEPT ROW OR A LANE TOOL; items 1 to 6 are done; item 5 but for 29 lines that ride the chain (`.13c.2v.65` item 9); item 8 done `-0063`:
  `books-site.yml` + `scripts/build_books_site.py`, and AT THE FIRST PUSH the Pages source is set to GitHub Actions, the hosted run is read, then the
  address is named; ITEM 7 DONE `-0068` (the director delegated it 2026-11-19, bar "sota, signoff and production-grade"): the Knowledge Map is the
  canonical core + ONE recorded patch (`knowledge-map/core_delta.patch`, held to `canonical_core.tsv` by the check), topics are a closed register
  (`knowledge-map/topics.tsv`: A NEW CARD DECLARES `topic:` AND STAYS UNDER 819 BYTES PER LINE, fold a long value under `key: >-`), ASK FIRST with
  `bash knowledge-map/scripts/query_knowledge_map.sh 'words'`; ITEM 9 first slice DONE `-0069`: a `<!-- BEGIN DERIVED` block is rendered at book build
  by `scripts/mdbook_derived_blocks.py` (all 11 `book.toml` register it; a closed `WRITERS` registry; `tree` fails the build, `host` shows a notice);
  a moved page keeps the two marker lines only, read it with `… expand PAGE`; the doctrine roster moved, the durations table (`-0070`), the 10 grammar
  references (`-0071`: class `build` = needs debug `ast_pipeline`, notice where absent; the site builder sets `PGEN_DERIVED_BLOCKS_REQUIRE_BUILD=1`
  and `books-site.yml` regenerates first); the svpp reference (`-0072`: a writer by pattern gets `{page}` `{marker}`; the svpp contract is the svpp
  book's chapter *Integration Contract* by include, so the preprocessor runs `after = ["links"]`); the 11 status blocks (`-0073`;
  `systemverilog`/`vhdl`/cross are `host`, measured on a CI-shaped `git worktree`); ⏸ THE REST OF REPO-HYGIENE IS DEFERRED (director's §24,
  2026-11-20, `-0074`: product first; reopened by an order to push or a blocked release step); deferred order: the per-release record of corpus tuples
  (BEFORE ANY PUSH), then the certification table, then the 5 stamped records; then `.4` (`--locked` rides the chain), `.5`; before a push only the
  full mirror is owed; owed elsewhere: `DOCTRINE-GAP-OWNERSHIP.26`). ✅ The unpublished history is published AS IT IS, no commit is ever rewritten,
  every push is read first (decided 2026-11-19 by his delegation, [[project_unpublished_history_is_published_as_it_is]]; `.githooks/pre-push` runs
  `scripts/inspect_unpublished_history.py`). ⛔ STILL NO PUSH: the adoption's end, slice (j), a full mirror and the pacing rule come first. Decided
  2026-11-19 by his delegation (the leaf holds each): built books published by CI as a Pages site; a derived block leaves its page (item 9). The
  canonical policy and reusable scripts are in the sibling repository `fsmgen` (read-only): copy from there. The release history from svpp `1.0.17` to
  preprocessing service `1.1.7` (`PGEN-SV-CORPUS-GRAD-0503` to `-0523`), with the standing rules written into it, is in
  [[project_sv_release_history_demoted_from_layer_a_2026_11]] (demoted verbatim by `MEMORY-ARCH.8`, 2026-11-19). ✅ DONE `-0524`: `.13c.2v.65`, svpp
  `1.0.25` + service `1.1.8`, schema `14` (`SVPP-0063`, `SVPP-0064`); the family is `Provisional (corpus pending)` again. ✅ THE FULL CI MIRROR OF
  `CI-PARITY-GATE-ROT.125` IS GREEN: run 14 on `36cd08a1b`, 2026-11-12 15:21 to 21:16, 12 replays `ok`, `MIRROR-RC=0`
  (`rust/target/mirror_125/mirror.log`); it covers the 58 commits since run 13, and what came after it holds focused checks only. ⛔ NO COMMIT WHILE A
  MIRROR REPLAYS (`CI-PARITY-GATE-ROT.126`, open): its export has no `.git`, so `git` inside it answers for the live repository; document edits in the
  working tree are fine. **The measured binaries are now `rust/target/rel121r/bin/` (release probe `b26271686901`, whose regex parser is older than
  `1.1.121`'s last repairs); the next svpp release's `--previous` is `rust/target/rel121r`, KEPT at a disk census
  (`scripts/artifact_cleanup_keep.txt`).** After a doctrines run: `bash scripts/sv_ceremony_binaries.sh restore rust/target/eus129r`. The reference
  tools are at their latest release since 2026-11-18 (Verilator 5.054, with 5.050 kept beside it under `/opt/homebrew/Cellar/verilator/`; Icarus
  13.0); no VHDL tool is installed on the host. The §8 pass: `python3 scripts/artifact_cleanup.py census` says when it is due
  (`docs/ARTIFACT_CLEANUP.md`); its sweep reaches every Cargo profile directory below `rust/target`, so never beside a chain. **Next, in order (§24:
  product work first):** ▶ `REGEX-PCRE2-FIDELITY` `ROUTED-IN-5` (the PCRE2 oracle's 110 non-compile failures; a disposition per divergent case, the
  director 2026-11-20), then **`SV-CORPUS-GRAD.13c.2v.72`** (`SVPP-0073` to `SVPP-0075` and the two message readings of `.69`; the next svpp release),
  then `PARSE-DIAGNOSTICS.2` and `.8` (`.1` done `-0002`: `scripts/parse_diagnostics_census.py all`), then `.13c.2v.66` (items 7 and 10 done, `-0525`,
  `-0526`; then 1, 2, 4, 5, 6; `1.0.25`'s scratch is `rust/target/svpp_1025g/`, with `dumps/dump_v3b_*.log`, every short text's reading on its
  source), then `.13c.2v.59`. ⛔ BEFORE A RELEASE THAT REVERSES A READING: THE WHOLE BANK ON THE CANDIDATE THROUGH THE INTERPRETER, EVERY CONTRACT THAT
  NAMES A BRANCH THE EDIT MAKES UNREACHABLE, THE GRAMMAR'S COMMENTS BEFORE THE FREEZE, EACH GATE'S VERDICT LINE AND NEVER ITS `✅`, THE DUAL-RUN
  TABLE'S ROW, BOTH READERS SIDE BY SIDE ON THE RELEASE'S WRITTEN TEXTS (`replay_fixtures`, `TOOLBOX.md` §1.5l), AND THE STANDARD'S OWN EXAMPLES OF
  EVERY CLAUSE THE RELEASE CITES. Owed beside it: `DOCTRINE-GAP-OWNERSHIP.25`(b),(c),(d); after `REPO-HYGIENE.3`: `DATA-LOCALITY.5`,
  `LIVE-DOC-CONTAINMENT.14`(3), `EBNF-FRONTEND-SILENT-TRUNCATION.7`, `DOCTRINE-GAP-OWNERSHIP.26`; `CI-PARITY-GATE-ROT.126` and
  `GRAMMAR-WELLFORMED.H.20.2` with the next full mirror.
- ⚠️ **Heavy jobs run under the memory guard**; `--budget-mb 16384` is a safe default. ⛔ **RAM (director 2026-11-06): watch the trend; the one
  situation is Memory Used over 90 % and still rising, and then I say so. The guard stops on exactly that (exit 93) and refuses a launch at 86 % (exit
  96), `OPS-MEMSAFE.9`. A job's budget is not a reason to stop while the host has room.** ⛔ **Release `parseability_probe` is 28–39 min / peak
  8.9–11.6 GB (svpp `1.0.12`: 11,580 MB in 1,670 s, 9,600 MB in 2,352 s; `1.0.13`: 8,936 MB in 2,320 s)**; the SV corpus run is cheap (~4 min, 0
  timeouts). Unguarded builds die at ~10 min with `signal: 15` + zero rustc errors.
- **blockers**: ✅ **NONE for the SV release.** ⛔ **The ROUTED + PARKED queue is DERIVED — read `docs/TASK_TREE.md`, never a copy here** (this file's
  own header says so; the copy that used to sit in this bullet is exactly the drift R1/R3 exists to stop). I sequence the parked ones myself rather
  than asking; every consumed parser progresses ([[feedback_every_consumed_parser_progresses]]). ⏳ 3 older director calls open (⛔ all OBJECTIVE/SCOPE
  → [[feedback_answer_your_own_technical_questions]]): `LESSON-RETRIEVAL.2` scope; a priced `schedule:` lane for `sota_exit_gate`; the ANVIL
  README-policy note.
- ⭐⭐⭐ **BEFORE PUBLISHING ANY CLAIM — director standing directive 2026-08-15, the SECOND time: verify it THREE DIFFERENT WAYS, not three repetitions
  (a repeated pass repeats its own blind spot). (1) RE-DERIVE by command · (2) FALSIFY against an oracle you did not build + prove the control can go
  RED · (3) DURABILITY — producer TRACKED, claim WATCHED. Leg 3 is the one that gets skipped. When a leg is missing, NAME it rather than publishing
  unqualified** → [[feedback_verify_a_claim_three_ways_before_publishing_it]].
- ⚠️ **standing tripwires — every one failing SILENTLY or in the PASSING direction (the COUNT is derived by the record's own `reverify`, not stored
  here)**: ⛔ **read [[project_standing_tripwires]] BEFORE acting** — it names each trap and its owning leaf.
- **live doctrine anchor** — a DELIBERATE class-(b) pinned duplicate, legal because `REGEX-ORACLE-ANCHOR-SYNC` fails on drift: regex oracle real tuple
  **`2189/1879/262/48`**.
- **flow health**: `sota_exit_gate` proven end to end by mirror run 14 on `36cd08a1b` (2026-11-12; the `sota-exit-gate` replay runs the make target);
  auto CI tier = the **50** doctrines + 4 gates (the five workflows with a `push` / `pull_request` trigger), ~120 `make` targets operator-invoked. ✅
  **`CI-PARITY-GATE-ROT.32` CLOSED (`-0030` acute + `-0032` sweep)** — GNU Make **3.81** compares mtimes at WHOLE SECONDS, so a prerequisite rewritten
  in the same second is INVISIBLE and the rule is skipped at exit 0. ⛔ The sweep REFUTED the acute fix's own bound: the gap a driver must beat is the
  work AFTER the target is written, so edge B (parser←json, gap = the 0.006-0.111 s FRONTEND step) leaves **10 of 10 families exposed, SV included** ⇒
  a FRESH json beside a STALE parser. Fix = `scripts/make_freshness_guard.sh` (exact-window, ns integers, zero cost when up to date), gated by
  `FLOW-INTEGRITY` **(11)**. `make>=4.0` PRICED+DECLINED. ⭐ `generated/*.json` embeds `generated_at` ⇒ never byte-comparable across runs;
  content-addressed freshness must key on the GRAMMAR → [[your-build-tools-timestamp-resolution-is-part-of-your-correctness-argument]].
- ⛔ **the enforced-doctrine COUNT is DERIVED, never stored here** (R1/R3 — the stored `28` sat beside a registry of **29** and is exactly the drift
  that rule exists to stop): `grep -c '^  "' scripts/check_doctrines.sh` is the roster size, and `bash scripts/check_doctrines.sh` prints it with two
  meta-checks holding `DOCTRINE_ENFORCEMENT.md` §10 and the book's `<!-- DOCTRINE-COUNT -->` equal to it. ⭐ Newest: **`CORPUS-CENSUS-CURRENCY`**
  (`-0010`, a published corpus rate is re-derived from the tracked census that holds it), `GAP-CLAIM-CENSUS`, `LR-ELIMINATION-RATCHET`,
  `SAMPLE-PROFILE-PARITY`, `CORPUS-KEY-INTEGRITY`, `GRAMMAR-CERT-CURRENCY`, `PARSER-BOOK-CURRENCY`, `BASELINE-IDENTITY`, `SV-CONTRACT-CURRENCY`,
  `SV-RULE-FIRE-PARTITION`. ⛔ The registry's own descriptions had UNESCAPED backticks inside a double-quoted bash string, so the driver ran a command
  substitution and swallowed a rule name from its report; `bash -n` was clean throughout. Partly fixed by `-0241`; ✅ **the FOURTH occurrence is CLOSED
  by `.16` (`-0297`)**: escaped, and `<meta:registry-escaping>` now refuses the whole CLASS (unescaped `` ` `` `$` `"`, stray `\`) by reading the
  driver's UNEXPANDED SOURCE — the array holds the post-substitution result, so a guard over its values is blind by construction. ⛔ Its own RED
  control caught the new guard reading a RELATIVE `${BASH_SOURCE[0]}` after a `cd`, inspecting nothing and PASSING; `SELF` is now absolute and an
  unreadable one is a hard FAIL. ⛔ Full records for every doctrine's founding measurement are LAYER B + `DOCTRINE_ENFORCEMENT.md` §10; operating
  instructions are `TOOLBOX.md`.
