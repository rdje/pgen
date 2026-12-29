# TOOLBOX.md — PGEN's diagnostic & debug toolbox (USE THIS FIRST)

> **STANDING DIRECTIVE (director, 2026-06-22, emphatic, non-negotiable).** PGEN ships a deep,
> self-explaining debug surface. For **any** `UNKNOWN`, rejected parse, hang, reach gap, or "why
> isn't this witnessed / why was this rejected" question, you **reach for these tools FIRST and
> systematically** — never eyeball a grammar, never guess a root cause, never offer a strategy menu
> before the toolbox has shown you the exact mechanism and source location. *"We are not progressing
> because [the toolbox is ignored]. This needs to stop for good — we have the toolbox, so use it."*
> If the existing tools cannot surface the WHY and WHERE, the next step is to **build** a tool, not
> to speculate.

This file is the **single, authoritative, meticulous catalog**. Each tool entry says **WHAT** it is,
**WHEN** to reach for it, **HOW** to run it (exact command), and **WHAT** the output looks like.

- Mirrored, navigable surfaces (kept in lockstep): the book chapters
  [`docs/book/src/diagnosing-unknowns.md`](docs/book/src/diagnosing-unknowns.md) (master index + the
  `UNKNOWN` protocol) and [`docs/book/src/parseability-probe-debug.md`](docs/book/src/parseability-probe-debug.md)
  (parser-level deep dive); the Knowledge-Map cards under `docs/knowledge/tool-*.md` (one per tool,
  retrieval-indexed by "when/how" questions); the standing decision
  [`docs/decisions/feedback_systematically_use_debug_toolbox.md`](docs/decisions/feedback_systematically_use_debug_toolbox.md).

## Enforcement — this is not optional, and not "trust me"

Using the toolbox is **mechanically enforced**, so it cannot be silently skipped:

- A **code change cannot commit** unless its owning task leaf (`docs/tasks/<TREE>.md`) carries BOTH
  (1) a tool-backed **DIAGNOSIS** (WHY+WHERE — a pasted `CERTIFICATE-COVERAGE:` line, a
  `[plannable-probe]` verdict, a `rejected by post predicate` trace, a `furthest_position=` error,
  or the exact toolbox command) **and** (2) a measured **VERIFICATION** (before→after metric,
  `REJECT→PASS`, determinism at seeds 0/7/42). Enforced by `scripts/check_diagnosis_evidence.sh`,
  run by the general doctrine enforcer `scripts/check_doctrines.sh` via `.githooks/pre-commit` (E3)
  and CI (E4). Demonstrated: a staged code change without that evidence is **blocked**.
- The project's **deterministic gates** (certificate-coverage at seeds 0/7/42, `ast_shape_contract`,
  syntax-closure) **re-run the real tools**, so any number you cite is independently re-verified —
  a fabricated final state does not reproduce and fails. That is the "not trust-me-bro" leg.
- The portable model for how every mechanizable doctrine is enforced is `DOCTRINE_ENFORCEMENT.md`
  (the "rule enforcer" framework: a check-script contract + a registry/driver + the E1→E4 wiring,
  adoptable by any project).
- Reminders fire at **session start** and **before every code edit** (`.claude/settings.json`
  `SessionStart` + `PreToolUse` hooks), so the toolbox-first rule is in context the moment it matters.

### The task-acceptance checklist (required for any code-change commit)

Every code-landing task leaf (`docs/tasks/<TREE>.md`) MUST carry this checklist, each box **ticked
`[x]`** and backed by the cited tool output. An **unticked or missing required box BLOCKS the
commit** (`scripts/check_diagnosis_evidence.sh`, run by the doctrine enforcer). Copy this into the leaf:

```markdown
## Acceptance Checklist (enforced)
- [ ] **REPRODUCE / ISSUE** — <tool command + symptom output proving the issue (parse REJECT, UNKNOWN=N, …)>
- [ ] **ROOT CAUSE (WHY + WHERE)** — <debug-tool output naming the mechanism + location: predicate rejection / [plannable-probe] verdict / furthest_position= + file:line or rule>
- [ ] **FIX** — <the minimal change + fix-hierarchy tier: declarative > grammar > engine>
- [ ] **ADDRESSED (verified)** — <before→after on the symptom: REJECT→PASS, UNKNOWN N→M>
- [ ] **NO REGRESSION** — <cert seeds 0/7/42 spf=0; the 6 fully-certified grammars byte-identical; external corpus 14/14; ast_shape_contract GREEN; clippy clean>
- [ ] **LOCKSTEP** — <book / contract / ledger / schema updated, or N/A + reason>
- [ ] **NEUTRALITY TIER** (a leaf that ADDS a capability the EBNF could not express; director 2026-09-29) — <the tier reached: (1) a grammar directive the engine serves for everyone, (2) a neutral engine service, (3) a family component shaped to be lifted; and the MEASURED reason for not reaching the tier above, naming the second language that diverges — `docs/decisions/a-capability-a-grammar-cannot-express-climbs-the-neutrality-ladder-before-it-becomes-a-family-component.md`>
```

⭐ **AND THE ROOT CAUSE BOX MUST ACTUALLY BE A ROOT CAUSE BOX** (`GENERATED-LINT-CORRECTNESS.9`).
The keyword matches `root cause` or `why <connector> where` — **not the bare word "why"**. It used
to, and that was FAILS-OPEN on a named step: a `**FIX**` box writing *"Why no lower tier: …"* and
quoting a command satisfied box 1 in a leaf carrying no ROOT CAUSE box at all. The same alternative
also failed CLOSED, blocking a complete leaf that happened to hold an *unticked* `**FIX**` box
mentioning "why". Write the template header and neither happens.

**Hard-gated (required, must be ticked + evidence-backed): ROOT CAUSE, ADDRESSED, NO REGRESSION** —
these are the director's named steps (analyse → root cause → addressed → no regression). REPRODUCE /
FIX / LOCKSTEP are part of the template and good practice, but not hard-blocked, to avoid
false-positives. The whole task-tree's "start→finish" is then the sequence of its leaves, each
passing this checklist, plus the tree's own Acceptance Criteria.

⭐ **THE SIGNATURE MUST SIT INSIDE THE BOX'S OWN BULLET** (box-scoped since
`GENERATED-LINT-CORRECTNESS.3`). A token elsewhere in the leaf — or in a co-staged tree file — does
not count. Pick the signature family that matches YOUR defect; there are **five**, and a defect that
fits none of them is a signal worth raising, not a reason to waive:

⭐⭐ **AND THE BOX MUST BE ONE THIS CHANGE WROTE** (leaf-scoped since `GENERATED-LINT-CORRECTNESS.7`).
A satisfying box must sit inside a **leaf section** (bounded by headings of level ≤ 3, so a
`#### Acceptance Checklist` block belongs to its `###` leaf) that your staged change **touches**,
and all three required boxes must be met within **one** file. ⛔ Box-scoping alone was *vacuous*:
`box_matches` accepted **any** ticked box in **any** staged task file, so a tree already holding one
compliant leaf supplied the checklist for every later leaf — measured, **33 tracked task files
carried that standing free pass**, and 7 of the last 138 code-change commits passed only by
borrowing. It is deliberately permissive *inside* a leaf: a follow-up commit editing any part of the
same leaf keeps its checklist, and a deletion-only edit still counts as touching it.

| # | family | when it applies | verbatim tokens that count |
|---|---|---|---|
| 1 | **correctness** | the parser accepts/rejects the wrong thing — or the SystemVerilog PREPROCESSOR expands it wrongly | `CERTIFICATE-COVERAGE:`, `[plannable-probe]`, `rejected by post predicate`, `furthest_position=`, the preprocessor's own diagnostics `W_SVPP_*` / `E_SVPP_*` and its `preprocess_failed` line, `--event-log-json` / `--diagnostics-json` (`ast_pipeline --preprocess systemverilog`'s event log and diagnostics — registered by `SVPP-EXPANSION.5`, whose three defects were located by exactly those: an `ifdef` event missing for a mid-line directive, a symbol diagnostic carrying `X // a trailing comment`), `--trace-rules`, `--lint-grammar`, `PGEN_LINT_DUMP_ALL`, `--dump-rule-call-counts`/`--dump-rule-outcome-counts`, `--parse-dump-ast`, `INTERPRET-PARSE:`/`--interpret-parse`, `DRIVEN-ENTRY:` (`pgen::parse_harness::compile_and_drive` — rule methods driven on ONE generated parser, and what each call leaves in it: the cursor, the semantic store's facts, the rules coverage counts; §1.4b), `PARSER-REUSE:` (the same harness, two whole parses in a row on one parser: what the second one reads; §1.4b), `INDIRECT-LR-SURVEY:`/`--report-indirect-lr-plan`, `PGEN_REACH_PATH_DUMP`, `PGEN_REACH_FORCED_OVERRIDE_DUMP`/`[forced-override]`, `LAYOUT-OWNING-TERMINALS:`/`--report-layout-owning-terminals`, `SAMPLE-PROFILE-PARITY:`/`--report-sample-parity`, `INLINE-ALT-CENSUS:` (`docs/tasks/artifacts/sv_corpus_grad/inline_alt_census/inline_alt_census.py` — every inline alternation a rule's return templates can type by branch index, the `ENGINE-UNIVERSAL-SERVICES.96` shape; §1.5d), `AST-IDENTITY-SWEEP:` / `LIVENESS-CENSUS:` (`docs/tasks/artifacts/sv_corpus_grad/inline_alt_lift/` — did any accepted tree MOVE between two parser binaries over the corpus; which corpus files make a rule commit; §1.5e), `SVPP-CORPUS-CENSUS:` (`docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py` — what the GENERATED `systemverilog_preprocessor` parser refuses across the SystemVerilog corpus, each rejection classed by the word opening its stopping line and joined to a written disposition, with transitions and AST identity against another binary; §1.5j), `AST-FIELD-CENSUS:` / `DPI-RESULT-CLASSIFY:` / `DIRECTIVE-CLASSIFY:` / `TF-BODY-CLASSIFY:` (`docs/tasks/artifacts/sv_corpus_grad/ast_field_census/`, `…/dpi_result_census/`, `…/directive_census/`, `…/tf_body_census/` — what the corpus actually WRITES at one typed-AST slot, read by the parser itself, one row per node (selected by `kind` or, for a slot without one, by exact key set), then bucketed by a domain classifier; §1.5f), `PARTIAL-TYPING-CENSUS:` (`docs/tasks/artifacts/sv_corpus_grad/tf_body_census/partial_typing_census.py` — every multi-alternative rule whose return templates cover SOME alternatives and not others, each untyped alternative bucketed `passthrough` / `RAW_ENVELOPE` by what it emits; §1.5g), `RAW-ENVELOPE-CENSUS:` (`docs/tasks/artifacts/sv_corpus_grad/partial_typing_residue/raw_envelope_census.py` — what the corpus WRITES at every alternative of the eight partial rules, typed or raw, read in the parent's context, with the movers pre-registered by name; §1.5h), `PASTE-ORDER-PROBE:` / `STRING-REGION-PROBE:` / `POPULATION-DIFF:` (`docs/tasks/artifacts/svpp_expansion/{paste_order,string_region}/{probe.sh,population_diff.sh}` — the EXPANSION stage's output on a file compared three ways against two reference tools installed on this host, `verilator -E -P` and `iverilog -E`, modulo layout; and every corpus file selected by a NEEDLE (a ``` `` ``` paste, a `` `" `` marker, an empty invocation `` `NAME() ``) expanded by TWO `ast_pipeline` binaries and diffed byte for byte — the `SVPP-EXPANSION.5`(i)/(j) instruments, the first that put a reference tool's reading beside the engine's rather than quoting it), and — registered by `ENGINE-UNIVERSAL-SERVICES.81` (2026-09-29), the instruments this table's own §1–§6 headings documented and the gate could not score — `PGEN_CERT_COVERAGE_DUMP_ALL` / `PGEN_CERT_COVERAGE_DEBUG_PROBES` (§4.2 / §4.3), `PGEN_CERT_RESIDUAL_CLASSIFICATION` (§4.6), `PGEN_REACH_ESCAPE_DUMP` (§4.4a), `PGEN_WITNESS_BLOCKED_VERDICT_CENSUS` (§6.3), `PGEN_TRACE_VERBOSITY=high` / `PGEN_TRACE_VERBOSITY=debug` (§2.1 — the spelling that turns the trace ON; the bare knob name is not a signature), `--dump-gen-ast` / `--dump-gen-ast-pretty` (§5.2), `--dump-rule-profiles` (§5.4), `--dump-rule-entry-counts-json` (§3.4), `--emit-raw-ast-json` (§5.5b, the frontend's envelope), `PGEN_ENVELOPE_DUMP_ALL` (§1.9), `--report-fusibility-census` / `PGEN_FUSIBILITY_DUMP_ALL` / `FUSIBILITY-CENSUS:` (§5.3), `PGEN_INDIRECT_LR_GATE_DUMP` / `PGEN_INDIRECT_LR_DUMP_ALL` (§5.5) |
| 2 | **performance / SPEED / FOOTPRINT** | it is correct but slow, or its memory is the problem | `/usr/bin/sample`, `otool` (annotated disassembly), `spindump`, `filtercalltree`, `ITIMER_PROF`, `self-time`, `call-graph attribution`, `cargo flamegraph`, `ARENA-CHUNK-ORACLE:` (`rust/target/release/arena_chunk_oracle_probe` — proves the `typed_arena` chunk-capacity model against a counting `GlobalAlloc`; `--red-control` required to go red), `PARSE-ALLOC-CENSUS:` (`rust/target/release/parse_alloc_census_probe` — the whole parse's requested-live-bytes high-water and a size-class table at that high-water, so a structure can be attributed by NAME instead of subtracted for; `--red-control-arm` required to go red), `PARSE-THIN-OCCUPANCY:` (same probe — how much of the dense `THIN_RULE_COUNT × (len + 1)` thin-memo table a parse actually WRITES; `NOT_MEASURED` is never `0`), `PARSE-ALLOC-TAPE:` (same probe — one row per large allocation with the events at which it was made and released, so SUCCESSION, position relative to the peak, and never-freed are OBSERVED rather than inferred from a class total; `complete=false` invalidates the input), `PGEN_REPORT_MEMO_STATS` (§3.3 — the memo INSERT / EVICT / REPLAY census), `PGEN_REPORT_PARSE_FOOTPRINT` (§3.3b — the parse's arena / memo / stack footprint), `PGEN_REPORT_STACK_PROBE` / its `stack_probe:` line (§3.3d — WHY the recursion ceiling refused, in bytes; the instrument `ENGINE-UNIVERSAL-SERVICES.79` led with and the gate could not score until `.81`) |
| 3 | **build integrity** | a target no longer COMPILES — no parse to trace, no run to sample | `error[EXXXX]`, `could not compile` |
| 4 | **codegen emission** | the GENERATOR emits the wrong code — it compiles and parses fine | `GENERATED-CLIPPY-CORRECTNESS:`, `clippy::<lint>`, `PGEN_CLIPPY_GENERATED_STRICT` |
| 5 | **ops / build-flow** | the defect is in the repo's OWN scripts, Makefiles, hooks or tracking state — shell/make, so no rustc error either | `git ls-files`/`log -S`/`rev-list`/`fsck`/`reflog`/`diff-tree`/`merge-base`, `shellcheck`, `bash -n`, `make -n`/`make --dry-run`, `E2BIG`/`ENOSPC`/`EACCES`/`ARG_MAX`, `guard.<pid>.marker`, `reason=rss-budget\|free-floor\|disk-floor\|used-ceiling\|timeout`, `GATE-REACHABILITY-PROBE:`, `SV-CONTRACT-CURRENCY:` (`scripts/check_sv_contract_currency.sh` — the SV grammar's semantic digest versus the contract's), `ACCEPT-SET-LEDGER:` (`docs/tasks/artifacts/sv_corpus_grad/contract_accept_set_ledger/measure_accept_set_transitions.py` — which grammar commit moved which verdict or which typed AST), `LRM-ANNEX-A-GAP:` (`stimuli/sv/lrm_annex_a_gap_census.py` — the IEEE 1800 productions the CLAUSE bodies define and Annex A, the only surface the extractor reads, does not), `V2005-KEYWORD-FAITHFULNESS:` (§5.11 — the keyword-faithfulness census: does a dialect profile accept a keyword its LRM never defined), `DIAG-VOCABULARY:` (`scripts/check_diagnosis_vocabulary_currency.sh` — the acceptance gate's diagnosis vocabulary held against this table and the §1–§6 headings in both directions, `ENGINE-UNIVERSAL-SERVICES.81`; `--self-test` drives its two RED controls), `LRM-KEYWORD-ENUMERATION:` (`stimuli/sv/lrm_keyword_enumeration_census.py` — every LRM production that ENUMERATES reserved keywords, member by member against the shipped grammar under the edition's own profile; the `net_type` class, and the RED control replays `SV-CORPUS-GRAD.13n`)), `SV-KEYWORD-VERSIONS:` (`stimuli/sv/check_sv_keyword_versions.py` — the preprocessor's IEEE 1800-2017 §22.14 per-version keyword tables against the LRM's own, with the two split points the PDF→md extraction destroys recovered by oracles blind to each other; §5.16), `LRM-CLAUSE-CITATION:` (`stimuli/sv/lrm_clause_citation_census.py` — does the CLAUSE NUMBER a citation names actually enclose the LRM line it names; the fourth measurement in a citation, and the one `SV-CORPUS-GRAD.13p` shipped wrong to a release ledger), `IDENTITY-CARRIERS:` (`scripts/check_identity_carriers.sh` — every tracked artifact that tells its reader to re-hash its inputs IS re-hashed, over a derived population, the subject read from each row's LABEL; `--report` for every row's verdict; the guard on carriers no other doctrine checks, `SV-CORPUS-GRAD.13i`), `PER-FRAME-CENSUS:` (`scripts/check_per_frame_census_currency.sh` — the per-frame stack-cost census's published margin figures re-derived from the tracked census on every commit and held on all four surfaces plus the book's two tables row by row, the census's engine drift printed as a note; `--tuple` prints the anchor, `--self-test` drives its three RED controls; `ENGINE-UNIVERSAL-SERVICES.83`), `STORE-GATE-IDENTITY:` (`stimuli/sv/store_gate_explanations.py --check-identity` — every row of the tracked store-gate memo names the parse binary its lane's TRACKED report names, lane by lane; rc 1 names the lane, both digests and each split row; rc 2 when a report names nothing; the store-gate bank's A13 arm runs it on every commit with a flipped-row RED control; `SV-CORPUS-GRAD.53`: release 1.0.252 committed 54 rows a gate's scratch run had measured against a rebuilt probe), `SV-CEREMONY-BINARIES:` (`scripts/sv_ceremony_binaries.sh snapshot\|restore\|verify <scratch-dir>` — the release ceremony's three measured binaries copied aside at build time, put back at their published paths before every measuring step and LAST, and the RED arm: copies against the recorded digests, the published paths against the copies (the debug `ast_pipeline` a NOTE, never a breach — cargo re-uplifts it on every build of its feature set, every doctrines run and the pre-commit hook, after the chain's last restore; `.56`), every tracked identity row against the copy of its role (the lane reports' `parse binary`, the rejects-own-file census's `expansion binary`), the memo identity above; `--self-test` drives nine arms; `SV-CORPUS-GRAD.53`, `.56`) |

⛔ **A bare `file.rs:NNN` citation is NOT a signature, and neither is *"verified by grep"*.** Both
were measured and deliberately refused (`GENERATED-LINT-CORRECTNESS.4`): a line number is a
*location*, and "verified by grep" is a *claim* — the box asks for the output of a tool you ran.
Groups 2 and 5 exist because this repo's SPEED campaign and its ops defects were being forced to
waive an otherwise-correct gate; if you find a sixth such class, **open a leaf rather than waive**.

⭐⭐ **A NEW INSTRUMENT MUST BE REGISTERED IN THE SAME COMMIT THAT LANDS IT.** Group 1 is a
*vocabulary of tools*, so an instrument whose token is not in `DIAGNOSIS_SIG`
(`scripts/check_diagnosis_evidence.sh`) is invisible to the gate, and every leaf root-caused with it
is blocked — leaving only two ways out, citing a tool that did **not** produce the diagnosis, or
waiving. Both are dishonest. Measured: the gate correctly refused `ENGINE-UNIVERSAL-SERVICES.11`
slice 1 — *the leaf that built `PGEN_REACH_FORCED_OVERRIDE_DUMP`* — because the token it had just
created was not yet listed. This is not a sixth family and not a relaxation; it is the same
correction group 2 made for the SPEED profilers, a bar aimed at a stale tool list. ⛔ The obligation
is two-way: register a token **only** when a real, runnable instrument emits it, and update this
table in the same commit.

**A box is EARNED, not ticked.** A `[x]` you write is a *claim*; the proof is the **oracle re-run**.
The ADDRESSED and NO-REGRESSION boxes must cite a **named, re-runnable oracle** (the exact gate /
command + its deterministic result — e.g. cert-coverage at seeds 0/7/42, `ast_shape_contract_gate`,
the byte-identical check across the fully-certified grammars, the external corpus 14/14), so CI
re-executes exactly that and earns the box independently of your tick. A self-ticked-but-false box
passes the local presence check and **fails when the oracle is re-run** (locally via the `make`
gates, un-bypassably in CI). The local pre-commit hook is leg 1 (presence) — necessary, not
sufficient; the oracle re-run (`DOCTRINE_ENFORCEMENT.md` §6.1, leg 3) is what makes the box
un-self-tickable. Honest gap: that re-run is at CI, currently manual-only.

## The two binaries

| Binary | Build | Path | Used for |
|---|---|---|---|
| `parseability_probe` | `cargo build --release --features generated_parsers` (from `rust/`) | `./rust/target/release/parseability_probe` | parse a file, dump AST, trace, dashboards |

⛔ **WARM A REBUILT OR COPIED BINARY ONCE BEFORE TIMING ANYTHING** (`SVPP-EXPANSION.5`(k), 2026-09-15): on this host the FIRST launch of a freshly built 83 MB probe took **43.49 s** (and exceeded a 60 s runner timeout the attempt before), the second **0.008 s**; a fresh copy is a new inode and pays again. It timed out the first two packages of a pipeline library pass (both parse in under half a second) and aborted a pin bank on `--parser-fingerprint`. Run `<binary> --parser-fingerprint` once after every build or `cp`, then measure — and read a timeout on a run's FIRST rows as this before reading it as the parser.
| `ast_pipeline` | `cargo build --features "generated_parsers ebnf_dual_run"` (from `rust/`, debug) | `./rust/target/debug/ast_pipeline` | certificate-coverage, lint, gen-AST, stimuli, `.ebnf`-direct |

`ast_pipeline` needs `--features ebnf_dual_run` to read a `.ebnf` directly, and `--features
generated_parsers` for certificate-coverage (it verifies witnesses through the real generated parser).

---

## Quick chooser — symptom → tool

| Symptom / question | Go to |
|---|---|
| **"Has this been established before?" — ASK BEFORE YOU INVESTIGATE.** A fact card records a settled question with what proves it and one command that re-checks it | `bash knowledge-map/scripts/query_knowledge_map.sh 'words of the question'` — a case-insensitive search of every card's question keys; each line is the question, the fact ids, the cards' paths. `--all` lists every question; the root `KNOWLEDGE_MAP.md` lists the topics and their shards (local views: the first query writes them) |
| **"A book page shows `<!-- BEGIN DERIVED … -->` and nothing under it — where is the section, and what will the built book say?"** — since `REPO-HYGIENE.3` item 9 a derived section is rendered when the book is built and its body is never in Git; ⛔ a check that reads the section reads the page AS BUILT, never the tracked file | `python3 scripts/mdbook_derived_blocks.py expand PAGE` (the page as the book builds it) · `… list` (the registered writers) · `… check --render` (every block empty in its page and renderable; the docs gate runs it) · the book's [Derived blocks](docs/book/src/documentation-model.md#derived-blocks-rendered-when-the-book-is-built) |
| **"Does this link of a book lead anywhere on the published site, and is the section it names still called that?"** — a relative path that is right in the repository is rewritten when the book is built; an anchor exists only in a render | `python3 -I scripts/mdbook_out_links.py check` (the sources, 1 s) · `… rendered` (every link and anchor of the built books; build them first with `mdbook_docs_gate`) · the book's [A link that leaves its book](docs/book/src/documentation-model.md#a-link-that-leaves-its-book) |
| **"A rule misbehaves / a quantifier iterates once / my rule seems ignored" — ASK FIRST: is that rule even the ENTRY?** | [1.1 first question](#11---parse--supports) — the entry is the rule DEFINED FIRST; `--lint-grammar` will not tell you, `--report-certificate-coverage` will |
| "Does this file parse? Where does it fail?" | [1.1 `--parse`](#11---parse--supports) + [3.2 furthest-position](#32-furthest-position-error-diagnostic) |
| **"Does this file parse AFTER PREPROCESSING — and what does the whole macro-heavy corpus read through the pipeline?"** — ⛔ a raw `--parse` verdict on a file that `include`s or uses a macro is not a parser verdict; a raw `pass` on an include hub is HOLLOW | [1.1 `--preprocess`](#11---parse--supports) for one file; [1.1b the pipeline lane](#11b-the-preprocessparse-lane--what-a-corpus-row-reads-after-preprocessing) for a suite — `stimuli/run_pipeline_lane.sh`, joined against the raw lane by `stimuli/sv/pipeline_vs_raw.py` |
| **"Does the EXPANSION stage read this macro the way a reference tool does — and which tool?"** — ⛔ a parse verdict cannot tell `3 , 4` from `1_MAGIC , 2_MAGIC` when the grammar tolerates a stray token; the BYTES decide | `bash docs/tasks/artifacts/svpp_expansion/paste_order/probe.sh` — PGEN vs Verilator vs Icarus per file, `PASTE-ORDER-PROBE:` summary; both tools are installed here (`verilator`, `iverilog`), so RUN them — and when they split, the standard's sentence decides and the split is recorded (`SVPP-EXPANSION.5`(i)) |
| **"The probe said `stream did not contain valid UTF-8` / the reported position looks shifted"** | the probe DECODES (BOM → UTF-8/UTF-16 → ISO-8859-1) since `SV-CORPUS-GRAD.12c.1` and prints `source-encoding: …` on stderr for anything that is not plain UTF-8. ⛔ Those positions are offsets into the **decoded** text, not the file. A remaining refusal means a BOM that CONTRADICTS the body — the message names the byte offset |
| "What AST did it produce? Is the shape right?" | [1.2 `--parse-dump-ast-pretty`](#12---parse-dump-ast-pretty) |
| **"Parse an input against an ARBITRARY / synthetic grammar (not registered)?"** | **[1.5b `--interpret-parse`](#15b---interpret-parse--the-interpreter-as-a-cli-one-command-no-codegen-no-compile) — START HERE, it is one command** · [1.3 the `scratch` slot](#13-the-scratch-slot--drive-the-toolbox-on-an-arbitrary-grammar) (full CLI toolbox incl. `--trace-rules`; authoritative by construction) · [1.4 compile-and-run](#14-the-compile-and-run-harness--parse-an-arbitrary-grammar-with-no-registry-edit--no-pgen-rebuild) (Rust API, authoritative by construction) · [1.5 the interpreter](#15-the-grammar-ast-interpreter--parse-an-arbitrary-grammar-in-process-with-no-codegen--no-compile) (Rust API) |
| **"I edited the SV grammar — which pin or corpus row will MOVE, and is my shape-neutral claim measured?"** | [1.5c the grammar-candidate pre-screen](#15c-the-grammar-candidate-pre-screen--will-this-grammar-edit-move-a-pin-or-a-corpus-row-before-generating) — every pin × profile and a seeded corpus list under the interpreter, HEAD vs candidate, before a byte is generated; ⛔ seed the list with the known rows first |
| **"Does this grammar carry an inline `( a \| b )` group that its rule's return templates can TYPE BY BRANCH INDEX?"** — the `ENGINE-UNIVERSAL-SERVICES.96` shape, through `1.0.256`; since `.189` the census names the groups whose alternatives give their raw sequence; ⛔ a textual eyeball found 3 sites where the census finds 16 | [1.5d the inline-alternation census](#15d-the-inline-alternation-census--does-a-rules-return-template-reach-into-an-inline-group) |
| **"Did ANY accepted tree move between two parser builds — and which corpus files make rule R commit?"** — the measured form of a shape-neutral claim | [1.5e the AST identity sweep + liveness census](#15e-the-ast-identity-sweep-and-the-liveness-census--did-any-accepted-tree-move-and-which-files-make-a-rule-commit) |
| **"What does the corpus actually WRITE at this AST slot — every DPI result type, every port direction, every X?"** — a corpus census of one typed field, read by the parser | [1.5f the AST-field census](#15f-the-ast-field-census--what-does-the-corpus-actually-write-at-one-typed-ast-slot) — `ast_field_census.py --probe <release probe> --profile P --files <list> --kind K --field a.b.c`; `AST-FIELD-CENSUS:` one row per node, rejected files counted and regex-scanned as tagged fallback rows; a domain classifier (first: `dpi_result_census/classify.py`) buckets the rows and names every `unclassified` one |
| **"How often does each UNTYPED alternative of a rule actually fire in the corpus — and which accepting files will move when I type it?"** — the raw-envelope reading of a `PARTIAL` rule, movers named before a byte is generated | [1.5h the raw-envelope census](#15h-the-raw-envelope-census--what-does-the-corpus-write-at-every-alternative-of-a-partial-rule) — ⛔ a zero can mean SHADOWED rather than absent: the nettype alias form read 0 raw rows because the data-type alternative won every tie (Protocol D decides) |
| **"I typed a rule behind a `!x` guard and `$1` came back EMPTY — or my list is full of `comma` nodes after the first item"** — a lookahead is a positional CHILD that binds `[]`; the identifier behind a leading guard is `$2`, the item of `( !( … ) comma item )*` is `$N::3*`, and no verdict, sweep or certificate will say so | [1.5i the lookahead-slot audit](#15i-the-lookahead-slot-audit--does-a-return-template-bind-a-lookahead-child) — three finding kinds, self-tested, every commit (`LOOKAHEAD-SLOT-TEMPLATES`) |
| **"Which alternative WINS this choice on this input? Is this branch LIVE or dead?"** | [Protocol D](#protocol-d--which-alternative-wins-this-choice--is-this-branch-live-the-a22a23-class-probe) — scratch slot + the `🏁 selected branch N/M` trace line + the 1.7 policy matrix |
| **"Is the interpreter byte-identical to the generated parser? which input diverges?"** | [1.6 the differential-equivalence gate](#16-the-differential-equivalence-gate--is-the-interpreter-byte-identical-to-the-generated-parser) |
| **"Is the interpreter byte-identical PER COMBINATOR (on a synthetic grammar, in isolation)?"** | [1.7 the structural combinator suite](#17-the-structural-combinator-suite--is-the-interpreter-byte-identical-per-combinator) |
| **"Is the interpreter byte-identical on the SEMANTIC-DIRECTIVE surface (`@predicate`/`@emit_fact`/scope/rollback/memo×store)?"** | [1.8 the semantic-directive orchestration suite](#18-the-semantic-directive-orchestration-suite--is-the-interpreter-byte-identical-on-the-store-gated-surface) |
| **"Can `grammars/ebnf.ebnf` REPLACE the hand-written frontend? Does the meta-parser read this grammar the SAME WAY?"** | [1.9 the envelope differential](#19-the-frontendmeta-parser-envelope-differential--does-ebnfebnf-read-a-grammar-the-same-way-the-hand-written-frontend-does) — ⛔ a parse verdict cannot answer this; it found two live `ebnf.ebnf` defects that both parse `Ok` |
| "A `@predicate` rejected valid input — which one, why?" | [2.4 predicate self-explaining trace](#24-predicate-self-explaining-trace) |
| "The parse is slow / stuck — which rules dominate?" | [3.1 `--dump-rule-call-counts`](#31---dump-rule-call-counts) |
| "I need to watch the parser step by step" | [2.1 trace verbosity](#21-trace-verbosity) + [2.2 `--trace-rules`](#22---trace-rules) |
| "How trustworthy is this grammar? proof/witness/UNKNOWN?" | [4.1 `--report-certificate-coverage`](#41---report-certificate-coverage) |
| **"A gate printed `signature drift vs seed 0` / a rule COUNT moved with the seed"** | ⛔ **[4.7 the cert-count determinism probe](#47-certificate_coverage-s-total-moved--determinism-and-how-to-tell-which-thing-moved) BEFORE hypothesising about the tool** — `total` is a pure function of the loaded grammar, and the gate re-reads that grammar once per seed while pinning NOTHING, so its drift message cannot tell "nondeterministic tool" from "the file changed under me". Measured `.13c.2x.1`: invariant across 3 processes AND 3 seeds |
| "Give me ALL the UNKNOWN rules" | [4.2 `PGEN_CERT_COVERAGE_DUMP_ALL`](#42-pgen_cert_coverage_dump_all) |
| **"The certificate reads `sample_parse_failures` above 0 — generator bug or parser bug?"** — ⛔ never discount the set | [4.8 the three-way triage](#48-sample_parse_failures--0--the-three-way-triage-cert_sample_failurestriagepy) |
| **"WHY is this rule UNKNOWN / not witnessed?"** | [4.3 `PGEN_CERT_COVERAGE_DEBUG_PROBES`](#43-pgen_cert_coverage_debug_probes) → [the 3-step protocol](#protocol-a-diagnose-an-unknown-3-steps) |
| "Which path did the witness planner take?" | [4.4 `PGEN_REACH_PATH_DUMP`](#44-pgen_reach_path_dump) |
| "Which residual `UNKNOWN`s are profile-excluded by construction?" | [4.6 `PGEN_CERT_RESIDUAL_CLASSIFICATION`](#46-pgen_cert_residual_classification) |
| **"WHY is this closed-loop coverage target still residual?" — ⛔ the pass-summary counters are TARGET-scoped and read 0 while branches die** | [6.1 `failure_reasons`](#61-failure_reasons--why-a-residual-coverage-target-survived-already-written-no-re-run) — the per-branch record every gate run already wrote |
| **"`--max-depth` is 20 — why does the log say `max_depth=448`? and does that escalation ever PAY?"** | [6.2 depth-slack retry census](#62-depth-slack-retry-census--does-the-generators-depth-escalation-ever-pay) — the retry adds slack to the LIVE budget, so nesting is cumulative; the census prices each rung |
| **"`store_entry_raises=N` — but how many of those raises were actually NEEDED?"** | [6.3 blocked-verdict census](#63-store-entry-blocked-verdict-census--is-a-witness-entry-raise-actually-needed-or-is-the-verdict-over-approximating) — names each blocked target SPURIOUS vs GENUINE; measured 15 of 16 spurious on `sv_2017` |
| **"The plan FORCES branch N — so why does the probe show branch 0? was the branch ever driven at all?"** — ⛔ `generate_or` falls back SILENTLY, and on the cert-coverage path 6.1 cannot answer (`--coverage-output` is refused there) | [6.4 `PGEN_REACH_FORCED_OVERRIDE_DUMP`](#64-pgen_reach_forced_override_dump--the-reach-plan-forced-a-branch-did-it-actually-render) — pairs the lost directive with the generator's own reason string |
| "Is my grammar well-formed (LR / shadowing / non-terminating)?" | [5.1 `--lint-grammar`](#51---lint-grammar) |
| **"A rule whose terminal is `/\s+/` is never witnessed — is the LAYOUT SKIP eating it?"** | [5.10 `--report-layout-owning-terminals`](#510---report-layout-owning-terminals) — the closed population of terminals that OWN their leading layout; ⛔ a text sweep for `\s` misses `[ \t\r\n]+` and `\r?\n`, which is how the first census of this class was wrong in two directions |
| **"`--lint-grammar` says `left_recursion_unhandled=N` — so WHICH rule could absorb the chain, what suffix, and what does it cost?"** | [5.5 `--report-indirect-lr-plan`](#55---report-indirect-lr-plan) — ⛔ the lint names the cycle, not the fix; picking the wrong base rule is a measured REGRESSION |
| "What IR do the generators actually consume?" | [5.2 `--dump-gen-ast`](#52---dump-gen-ast) |
| "Packrat memo hit/miss perf?" | [3.3 `PGEN_REPORT_MEMO_STATS`](#33-pgen_report_memo_stats) |
| "Where does the parse MEMORY go?" | [3.3b `PGEN_REPORT_PARSE_FOOTPRINT`](#33b-pgen_report_parse_footprint) (the AST arena), [3.3c `PARSE-ALLOC-CENSUS:`](#33c-parse-alloc-census--where-the-rest-of-the-parse-memory-is) (everything else), [3.3d `PARSE-THIN-OCCUPANCY:`](#33d-parse-thin-occupancy--how-much-of-the-dense-thin-memo-table-a-parse-writes) (is the biggest of them USED?), [3.3e `PARSE-ALLOC-TAPE:`](#33e-parse-alloc-tape--lifetimes-for-the-questions-a-snapshot-cannot-answer) (WHEN was it live, was it ever freed, and what was allocated and thrown away) |
| "EXACT per-rule entry counts for a parse (machine-readable)?" | [3.4 `--dump-rule-entry-counts-json`](#34---dump-rule-entry-counts-json) |
| "How much parse work is DISCARDED (failed speculation)? committed vs wasted per rule?" | [3.5 `--dump-rule-outcome-counts-json`](#35---dump-rule-outcome-counts-json) |
| **"Did the whole SV parser get SLOWER — and would anything have told me?"** — ⛔ never answer with an ad-hoc timing script against a remembered number; that produced `~11 %`, then `+24.3 %`, and **BOTH were machine-variance artifacts** (`.26`) | [3.7 the SV parse-cost ratchet](#37-the-sv-parse-cost-ratchet--did-the-whole-parser-get-slower-and-would-anything-have-told-me) |
| **"Two spellings of the same fix — which is correct, and which is cheaper?"** — ⛔ never answer by reasoning from the CURRENT per-rule counters: the fix moves references between rules, which is what the generator's INLINING keys on, so the profile you priced from describes a parser that will not exist. Build the arms | [3.7b parser arms](#37b-parser-arms--two-spellings-of-one-fix-which-is-correct-and-which-is-cheaper) |
| **"WHERE does the parse time actually go?"** — ⛔ the counters cannot answer this: they all route to the PROTOCOL graph, and a production parse runs the FUSED one. Three traps, all silent | [3.8 sampling a parse with `/usr/bin/sample`](#38-sampling-a-parse-with-usrbinsample--the-only-view-of-the-fused-graph-and-its-two-traps) |
| **"Is the memo actually SERVING this rule?" — ⛔ `rule_memo_hit_counts` FUSES success replays with cached failures; 208 "hits" were 208 failures and 0 replays** | [3.6 memo insert/evict/replay census](#36-per-rule-memo-insert--evict--replay-census--is-the-memo-actually-serving-this-rule) |
| **"These two generated parsers differ by N bytes — what moved?"** — ⭐ since `ENGINE-UNIVERSAL-SERVICES.31`(e) the artifact embeds its own output path **ZERO** times (it was **36 346**), so the difference you read IS the source; the normalisation step is now a no-op kept as a tripwire | [5.6 normalise the embedded `-o` path first](#56-comparing-two-generated-parsers--normalise-the-embedded--o-path-first) |
| "Which rules could a derived DFA scanner fuse? the measured ceiling? the choice-site / merged-choice surface?" | [5.3 `--report-fusibility-census`](#53---report-fusibility-census) |
| **"WHICH grammar commit changed what a CONSUMER sees — and is it a WIDEN, a NARROW or a replaced AST SHAPE?"** — ⛔ a verdict-only answer is blind to the largest class: 12 pinned witnesses once moved with ZERO verdict movement | [5.7 the accept-set / AST-shape transition ledger](#57-which-grammar-commit-changed-what-a-consumer-sees--the-accept-set--ast-shape-transition-ledger) |
| "Which rules exist under which `@profiles`? Which rules can a corpus run under profile P ever exercise?" | [5.4 `--dump-rule-profiles`](#54---dump-rule-profiles) |
| **"Does the LRM define a production the SHIPPED grammar has never seen?"** — ⛔ Annex A is the only surface the SV extractor reads, and IEEE captions 60 of its own 2017 syntax boxes `(not in Annex A)` | [5.8 the Annex A gap census](#58-does-the-lrm-define-a-production-the-shipped-grammar-has-never-seen--the-annex-a-gap-census) |
| "Which LRM chapters/clauses does the keyed corpus target? Where is the negative-axis gap?" | [5.4 companion — `corpus_clause_coverage.py`](#54---dump-rule-profiles) |
| "Does the clause number I am about to publish actually contain the line I am citing?" | [5.14 — the LRM clause-citation census](#514-does-the-clause-number-i-cited-actually-contain-the-line-i-cited--the-lrm-clause-citation-census) |
| **"Does this DIALECT PROFILE accept something its LRM never defined?"** — ⛔ a different question from *"is the profile COHERENT"*, which is the only one gated; and 5.4's `satisfiable_under` will look like it answers it and does not (it is bottom-up: `void` reports satisfiable under `verilog_2005` and REJECTS there) | [5.11 the keyword-faithfulness census](#511-does-this-dialect-profile-accept-something-its-lrm-never-defined--the-keyword-faithfulness-census) — closed population, three legs per row, and the third leg moved the founding headline by seven |
| **"Does every LRM keyword ENUMERATION still carry ALL its members in the shipped grammar?"** — ⛔ the quietest defect shape this grammar has: a dropped alternative resolves every name (`--lint-grammar` green), witnesses every rule that EXISTS (certificates green) and hides from the corpus until a vendored file spells it — `net_type` shipped 10 of 12 for the grammar's whole life | [5.13 the keyword-enumeration membership census](#513-does-every-lrm-keyword-enumeration-still-carry-all-its-members-in-the-shipped-grammar--the-keyword-enumeration-membership-census) — 289 members over 97 name-matched productions, three editions each judged under its own profile, `unmatched` and `extra` printed but never scored, and a RED control that replays `.13n` |
| **"Which INPUTS does my change actually move?" — for a behaviour implemented TWICE and held equal by a gate** | [Protocol E](#protocol-e--which-inputs-does-my-change-move-break-the-mirror-on-purpose) — apply it to ONE side and every divergence the differential reports IS an input the change moves; ⛔ then prove the sweep can go RED, or clean and never-reached read identically |
| **"Is it safe to delete this under `rust/target`? Is the daily §8 cleanup due?"** — ⛔ never hand-write the pass's gates again: two hand-written passes stopped on the wrong gate, and a gate that fails the other way deletes on a reading it never took | `python3 scripts/artifact_cleanup.py census` (read-only: `due=` with `why=`, and every top-level entry in one class: `cargo`, `keep`, `cited`, `cache`, `stray`, `young`), then `apply --stray`, `caches` (the compiler's incremental state and loose objects, the largest class), `prune` (heavy files of old entries; `--dry-run` prints the plan), `sweep` after the day's chain, `record --summary "…"`; `apply --allow-cited PATH` only after reading what cites it, and a path a tracked file writes out is refused until that text is repaired (`--allow-named`); `--self-test`. Classes and gates: the script's header and `docs/decisions/feedback_disk_hygiene_proactive.md` (leaves `OPS-MEMSAFE.11`, `.13`) |

---

## 1. Parse & inspect (`parseability_probe`)

### 1.1 `--parse` / `--supports`
- **WHAT:** parse a file with a registered grammar; exit `0` on a fully-consuming parse, non-zero on rejection. `--supports` just checks a grammar is registered.
- **WHEN:** the first thing to run on any "does X parse / where does it fail" question; the minimal reproducer check after you isolate a construct.
- **HOW:**
  ```bash
  ./rust/target/release/parseability_probe --supports systemverilog
  ./rust/target/release/parseability_probe --parse systemverilog file.sv --profile sv_2017
  # the PIPELINE: preprocess in-process, parse the EXPANDED text, map the rejection back to its origin
  ./rust/target/release/parseability_probe --parse systemverilog file.sv --profile sv_2017 --preprocess \
      --include-dir DIR --symbol UVM --unit-file defines_first.svh     # exit 3 = the preprocessor refused
  ```
- ⭐ **`--profile` reaches the PREPROCESSOR too** (`SVPP-EXPANSION.8`): it decides which identifiers a
  `` `begin_keywords "…" `` region has to hand the parser as ESCAPED identifiers (IEEE 1800-2017 §22.14
  / §5.6.2). `ast_pipeline --preprocess systemverilog` takes the same `--profile` (`.113`; `--sv-keyword-profile` accepted through `1.0.247`).
  ⭐ Since `SVPP-EXPANSION.5`(p) the profile's EDITION also selects three macro readings (a block comment in macro
  text, a block comment that continues past a `` `define ``'s newline, a macro usage as a conditional directive's
  argument): diagnose an expansion under the SAME `--profile` the file will be parsed with — the 2017 and 2023
  readings of one file can differ.
  Omitted, the parser's UNPROFILED reading is used, which reserves Table B.1. The tables are §5.16's.
- ⭐ **`--preprocess` (`SVPP-EXPANSION.3`) is how a REAL file is judged.** A corpus row that the raw
  `--parse` rejects on a `` `uvm_… `` macro or an unresolved `` `include `` is not a parser verdict at
  all; under `--preprocess` the same row either PARSES, or REJECTS with `[origin=FILE:LINE:COL]` — the
  `furthest_position` mapped through the preprocessor's source map (an included file names itself; a
  macro expansion names the line of its USE). The context flags are `ast_pipeline --preprocess
  systemverilog`'s own (`--include-dir` / `--symbol` (alias `--define`) / `--unit-file` / `--profile` / `--stage-opt KEY=VALUE`;
  `ENGINE-UNIVERSAL-SERVICES.113` — the stage is the FAMILY's, `rust/src/families/systemverilog/`, behind the
  engine's neutral `preprocessing_stage`; `--list-stage-options` lists a family's keys; the pre-`.113` `--sv-…`
  spellings are accepted through `1.0.247`). Book: the SV parser book's *The Preprocess→Parse Pipeline*.
- **⭐ FIRST QUESTION ON ANY "THIS RULE MISBEHAVES" (`QUANT-PLUS-ITER.1`): *is the rule you are
  testing the rule being run?*** The canonical entry is `rule_order[0]` — **the rule DEFINED FIRST in
  the grammar file** — so a helper rule written above your start symbol silently re-roots the
  grammar, and `--lint-grammar` will NOT tell you (an unreferenced rule counts as a root ⇒
  `unreachable_rules=0`, exit 0). Confirm the entry before interrogating any rule's internals:
  ```bash
  # names the resolved entry on its headline + flags rules with no reach path from it
  ./rust/target/debug/ast_pipeline grammars/<g>.ebnf --report-certificate-coverage --count 40 --seed 0
  # CERTIFICATE-COVERAGE: grammar='…' entry='stmt' … UNKNOWN=1 fully_certified=false
  #   WARNING … 1 UNKNOWN rules have NO reach path from the entry … ["scratch"]
  ```
  (Registered grammars only — it verifies witnesses through a real generated parser.) Session #211
  - ⛔ **REPRODUCING A GATE's NUMBERS? PASS THE GATE's `--cert-union-config` ENTRIES** (`SV-CORPUS-GRAD.3.30`). The
    entry-unreachability PROOF quantifies over the DECLARED ENTRY UNIVERSE (see 4.6): a bare run proves the entry-relative
    cohort (`library_text`, `include_statement`, …) dead from the single entry — `verilog_2005` reads `proof 394 / UNKNOWN 3`
    bare and `383 / 14` with the contract's three union entries, on the SAME tree. Only the flagged run is the gate's number.
  spent a whole task-tree on a "`+` consumes one occurrence" bug that was this, and every one of its
  six exonerations was correct and irrelevant.
- **⚠️⚠️ ROUTING — `--entry-rule` ALSO CHANGES WHICH ENGINE RUNS (`QUANT-PLUS-ITER.3`, measured
  across all 10 generated parsers).** `parse_from` sets `self.bare_parse = false;` **unconditionally**,
  so an `--entry-rule` run always takes the PROTOCOL graph while a default `--parse` takes the fused
  `cascade_*` graph. ⇒ **a `--entry-rule X` vs default comparison varies TWO things** (start symbol
  AND execution graph). To isolate the start symbol, pass `--entry-rule` on **both** arms — including
  the canonical entry — so only the rule name differs. (See 2.1 for the same hazard under tracing.)
- **OUTPUT:** `parse_full passed for grammar '…' on '…'` (rc 0), or an error line carrying both the surface position and the `furthest_position` (see 3.2).
- **Profiles:** SV accepts `2017`/`sv_2017`/`ieee1800-2017` and the `2023`/`1364-2005` equivalents — the request spellings are GRAMMAR-DECLARED via `@profile_alias` in `systemverilog.ebnf` (PROFILE-ALIAS.2; the generated parser carries them in `GRAMMAR_PROFILE_ALIASES` and resolves them case-insensitively in `set_grammar_profile`).

- **`PGEN_PARSER_LIBS_DIR=<dir>` — the SystemVerilog standard-library bundle override** (`ENGINE-UNIVERSAL-SERVICES.73`, embedding API `2.1.0`). Every SV parse preloads the §G.2 `std::` classes (`process` / `semaphore` / `mailbox`) as `type_name` facts from a bundle EMBEDDED in the binary (`parser_libs/sv_<profile>_std/package/std.facts.json` at build time); this knob substitutes `<dir>/sv_<profile>_std/package/std.facts.json`, and a directory named here that lacks the bundle REFUSES the parse naming the knob, the bundle and the path. ⛔ Before `.73` the bundle was resolved from a compile-time absolute path and a moved tree parsed with NO stdlib, silently: `mailbox m;` and the corpus rows `15.4--mailbox-{blocking,non-blocking}.sv` went `parse_full passed` → `Parser did not consume full input` with the bundle hidden — a rejection naming the wrong cause. If a `mailbox`/`semaphore`/`process` declaration rejects at its identifier, check this knob before the grammar.
### 1.1b The preprocess→parse LANE — what a corpus row reads AFTER preprocessing
- **WHAT:** `stimuli/run_pipeline_lane.sh <suite>…` runs every source file of a corpus suite through
  `parseability_probe --parse systemverilog FILE --profile sv_2017 --preprocess <the suite's context>`
  and writes `stimuli/sv/characterization/pipeline_results.tsv` (`suite status relpath secs rc
  furthest origin`, five statuses: `pass` / `fail` / `pp_fail` (rc 3, the preprocessor refused) /
  `timeout` / `crash`); `stimuli/sv/pipeline_vs_raw.py` joins it row for row with the raw lane's
  `results.tsv` and the answer key's `adjudication_manifest.tsv` and writes the report (a local output)
  `stimuli/sv/characterization/pipeline_characterization.md` (per-suite table, the raw→pipeline
  transition matrix with `pass → fail` split into HOLLOW raw passes — the rejection lands in an
  included file — and own-file ones, the by-adjudication-class table, the top ORIGIN files and lines,
  the `pp_fail` reasons, and the context the lane ran under). The context itself is DERIVED from the
  corpus by `stimuli/sv/pipeline_context.py` (`--write` / `--check` / `--self-test`): for every
  `` `include "NAME" `` that its includer's own directory does not satisfy, the ONE directory that
  does; a name that exists under several directories is resolved PER FILE to the NEAREST candidate
  (the one sharing the longest path prefix with the includer — `pipeline_context_files.tsv`, applied
  to that file first), and a tie is REPORTED with its candidates, never guessed. The DEFINES a
  file's own driver passes for it are derived the same way (`pipeline_context_defines.tsv`, applied
  per file as `--symbol`; `SVPP-EXPANSION.4c.1`): verilator's same-stem `t_x.py` (its
  `+define+NAME[=VALUE]` / `-DNAME[=VALUE]` tokens in the SV flag lists — `-CFLAGS`, `make_flags`
  and `iv_flags` spans reach the C++ compiler or iverilog and are skipped), a single variant driver
  naming the file as `top_filename` when no same-stem driver exists, and sv-tests' `:defines:`
  header; a value the driver computes at run time (`"+define+SIM_CYCLES=" + str(test.cycles)`,
  an f-string) and a file several variant drivers configure differently are REPORTED by the
  deriver (`computed` / `tie` lines), never guessed. The UNIT PREDECESSORS a file's own harness
  compiles before it — so their `` `define ``s are in scope (§22.5.1) — are derived the same way
  (`pipeline_context_units.tsv`, applied per file as `--unit-file` in order; `SVPP-EXPANSION.4c.2`):
  verilator's source-file arguments in the driver's SV flag lists (the harness puts them before the
  top file), slang's `tests/unittests/data/*.f` command files (`-F` expanded, `-v` library files
  skipped, the units unioned in order), sv2v's `test/*/run.sh` explicit multi-file `convert` /
  `runAndCapture` lines (sv2v lexes its inputs as one unit unless `--siloed`); since `SVPP-EXPANSION.4c.5`
  verilator's `-f` / `-F` option files are READ as the tool reads them (`//`, `/* */`, leading-`#` comments; nested
  `-f` / `-F`, the latter relative to its own directory; `$TEST_ROOT` / `$TEST_REGRESS`; `-v` a library file
  parsed after every listed file; `+define+A+B=V` plus-args into the top's defines) and every listed member of a
  unit reads after the files its command line compiles before it; a glob, a `--siloed` run, a pair two
  declarations order differently, an absent or unreadable option file, a run-time environment name and a
  QUOTED `+define+` value are REPORTED (`unit` lines), never applied. An include FRAGMENT (`SVPP-EXPANSION.4c.6`,
  `pipeline_context_fragments.tsv`) is read as its includer compiles it: the chain of includer prefixes — the text
  before each `include` line, the conditional regions open at the cut closed with `endif`s (the probe refuses an open
  one) — materialized by the lane under `rust/target/pipeline_prefix/` as unit files, root first, with the root's own
  context — the suite's flow predecessors first; a prefix that refuses to preprocess sends the row to its standalone
  reading and is recorded beside the dump (`fragment_fallbacks=` in the lane line); a tie (several includers), a cycle
  and a package target are REPORTED (`fragment` lines), never applied. A `-DNAME` the same command line `-U`s again is not a define the driver passes. OpenTitan's PER-IP build defines are read from the IP's own `dv/*_sim_cfg.hjson` (`SVPP-EXPANSION.4c.3`): a cfg nobody imports is a run cfg (a cfg another imports is a base run through its importers), its default build carries the import chain's top-level `build_opts` plus its `en_build_modes`, and each `build_mode:` a test picks is one more build; a define is applied to the files the cfg directory owns ONLY when every build of the directory carries it with one value, a name the builds disagree on is REPORTED per build (`variant` lines; `define_variant_dirs` / `define_variant_names`), never applied, and a templated value is `computed`. Every directory
  under `stimuli/sv/subs/` is a suite (`--list-suites`; the runner takes `all`). `SVPP-EXPANSION.4`/`.4b`.
  ⭐ THE LIBRARY PASS (`SVPP-EXPANSION.6d.1`, `stimuli/sv/pipeline_library.py`, run by the lane before
  the per-file rows): a design suite's file imports typedefs, classes and parameters a PACKAGE in
  another file declares, and the parser's fact-gated productions (`known_unscoped_data_type_identifier`,
  `known_unscoped_base_class_type_identifier`, …) admit such a name only once the package's facts are
  in scope — the grammar exports them (`@export_to_library` on `package_declaration`; `--lib-out DIR`
  writes `DIR/package/<name>.facts.json`) and imports them (`@import_from_library` on
  `package_import_item`; `--lib-in DIR`). The pass inventories every package file of the design suites
  (`DESIGN_SUITES` in `pipeline_context.py`), reads each one's `import X::` edges from its PREPROCESSED
  text, orders them topologically (a cycle is reported, its members parsed last), parses each with its own
  derived context, `--lib-in` of the library so far and `--lib-out` into a private directory, and PUBLISHES
  a passing file's exports into the shared library `stimuli/sv/characterization/pipeline_library/` — at
  once for a package one file declares, and for a package several files declare (`prim_pkg` ×4, one per
  vendor) only when every declaring file passed and their fact sets agree after normalisation
  (`variants_agree`; else `variants_disagree` / `variants_incomplete`, reported — the build declaration
  picks, the lane does not guess). A rejecting or refused file exports nothing (the engine writes no facts
  for a rejected parse), so every package importing it stays dark on its names — measured, not papered
  over. Then EVERY row runs with `--lib-in` of the result (`pipeline_context_args.sh`, the ONE place the
  five context tables and the library become probe flags; the lane and the builder both source it). The
  per-package outcome is the dump `pipeline_library.tsv` (`.gitignore`d, rebuilt every run); the report's
  *"The library the lane built"* section is its published summary. `PGEN_PIPELINE_LIBRARY=0` skips the pass.
  ⭐ THE UNIT-MEMBERSHIP READING (`.6d.2`): an `` `include ``d class file has no `import` of its own, so
  per file it rejects on its first cross-file name whatever the library holds; the pass records which
  files each package unit's preprocessed text came from (the source map → `pipeline_library_members.tsv`,
  a dump) and the re-adjudication instrument reads a member's verdict THROUGH its unit —
  `accepted_in_unit` when a unit including it passes (every byte of the member was parsed there), the
  per-file verdict kept when the unit's rejection lands in this file, `unreached_in_unit` when every
  unit including it rejects elsewhere (the bytes were never judged; the unit's origin is named). The
  `unit` column of `pipeline_readjudication.tsv` names the unit; the coverage census counts
  `accepted_in_unit` as ADJUDICATED in the design suites, exactly as `accepted_under_expansion`.
  ⭐ All five tracked tables, the tracked report, the re-adjudication, the rejects-own-file census and the two
  profile censuses (six arms since `SV-CORPUS-GRAD.58b`) are held to a fresh derivation on every commit by the
  `PIPELINE-LANE-CURRENCY` doctrine (`scripts/check_pipeline_lane_currency.sh`; the dumps being
  `.gitignore`d, a tree without them is NOT EVALUATED, loudly).
  ⭐ **The rows the re-adjudication files as `rejects_own_file` are a CENSUS, not a residue**
  (`SVPP-EXPANSION.6e`): `python3 docs/tasks/artifacts/sv_corpus_grad/rejects_own_file_census/census.py`
  re-expands every such row under the lane's own derived context and classes it by what the parser SAW
  — `raw_backtick` (an undefined macro reached the parser: context, not syntax), `base_class` /
  `undeclared_type` (the cross-file declaration barrier — an identifier stop, or since `SV-CORPUS-GRAD.58a` the `;` that ends `T name`), `edition_2023` / `edition_2023_moves` (the 2023
  text licenses the stop), `tolerated_spelling`, `error_test`, `preprocess_only` (a verilator `-E`
  driver), `declared_fragment`, `fragment` (an `include` target), `residue` (one by one). Run it after
  every lane reading; `--check` (cheap, the identity block) is arm (4) of the doctrine; `--check --full`
  re-derives. ⛔ Read the census BEFORE reading a rejecting file: 47 of the 310 rows of 2026-10-06 were
  missing build defines filed as parser rejections, and 55 were files only ever read through an includer.
- **WHEN:** any *"how much of this corpus does the SV front end actually recognise?"* question —
  the raw lane defers every macro-dependent row (`deferred:chained_only`, `explained_svpp_*`), so
  the raw number is grammar-development scaffolding and this lane's is the release reading; before
  believing a raw `pass` on an include hub; and to find WHERE the rejections land once the macro
  barrier is gone (the origin tables name the header line most includers die on).
- **HOW:**
  ```bash
  python3 stimuli/sv/pipeline_context.py --write                       # (re)derive the context; --check in a gate
  scripts/run_with_memory_guard.sh --budget-mb 12288 --timeout-s 3600 -- \
      env PGEN_PIPELINE_JOBS=8 stimuli/run_pipeline_lane.sh all           # or a suite list; 16 336 rows in ~155 s
  python3 stimuli/sv/pipeline_vs_raw.py                                # → pipeline_characterization.md + one summary line
  python3 stimuli/sv/pipeline_vs_raw.py --check                        # the doctrine's arm: the report equals a fresh render
  python3 stimuli/sv/pipeline_readjudication.py [--probe P]            # SVPP-EXPANSION.6a: the DEFERRED population re-read —
                                                                       #   pipeline_readjudication.md + .tsv (tracked; --check in the gate)
  scripts/run_with_memory_guard.sh --budget-mb 12288 --timeout-s 3600 -- \
      env PGEN_PIPELINE_PROFILE=sv_2023 stimuli/run_pipeline_lane.sh all  # SV-CORPUS-GRAD.38: the SECOND reading, under sv_2023 — the same rows,
                                                                       #   context and library pass; dumps suffixed `_sv2023`, never the 2017 paths
  python3 docs/tasks/artifacts/sv_corpus_grad/pipeline_sv2023_lane/census.py [--check|--self-test]
                                                                       #   the two-edition census of the pipeline: the per-file matrix, the library
                                                                       #   matrix, the members a 2023-passing unit reaches (census.md + .tsv, tracked);
                                                                       #   `--check` is arm (5) of PIPELINE-LANE-CURRENCY, `--other sv_2023_tolerant
                                                                       #   --check` arm (6) — SV-CORPUS-GRAD.58b
  ```
  ⭐ **THE RE-ADJUDICATION REPORT** (`stimuli/sv/characterization/pipeline_readjudication.md`, per row in the
  `.tsv`): every `divergence:explained_svpp_*`, `deferred:chained_only` and `deferred:svpp_owned` row of the
  answer key (a `deferred:no_unit` row — `SV-CORPUS-GRAD.59`, a file no unit compiles — is not re-read: no unit to read it through) joined with the `.12a` position verdict / the `.13c` stratum and the pipeline's outcome —
  `corroborated` (a must-accept row the raw lane explained away now PASSES preprocessed), `refuted` (it still
  fails in its OWN file: a defect candidate for `.6b`), `hollow` (the rejection lands in an included file),
  `refused_context` / `refused_engine`, the `chained:` / `svpp_owned:` forms for rows the key holds no
  expected verdict for — among them `chained:explained_store_gate` (`SV-CORPUS-GRAD.57b`: the `.13w` store-gate
  proof read under the pipeline from the dark worklist's `CROSS-FILE-FACTS`; ADJUDICATED-explained, never a pass;
  `.57c`: a demanded name declared in the suite but in NO file of the row's own unit qualifies too — the dark audit's
  `FACT-GATED-OUT-OF-UNIT` channel, a Surelog row's unit read off the tree as the key defines it (its test's directory),
  `audit_dark_chained_only.py --self-test` eleven arms; `pipeline_readjudication.py --self-test`, twelve arms) —, and the `must_reject:` forms for every row the key expects rejected — the manifest's
  `expected`, or a pin the raw lane demoted (`reject_arm_demotion`), read from the adjudicator's own pin tables
  (`.6b.1`): `match_under_expansion`, or `accepts_invalid` = an over-acceptance only the pipeline can see. A `refuted` row DISPOSITIONED in the tracked `refuted_dispositions.tsv` (`.6b.3`: `suite relpath disposition basis`, a closed vocabulary — `cross_file_base_class`, `vendor_identity_branch`, `driver_define`, `cross_file_define`, `parser_question`, `key_question`, `preprocessor_item`; a row that moved is REFUSED) reads `refuted:<disposition>`, and the summary line's `refuted_awaiting_disposition` is the `.6b` worklist. ⛔ It
  READS the answer key, never writes it; a `chained:accepted_under_expansion` row is not a `match` until its
  expected verdict is derived from the suite's convention (`.6c`).
  The probe defaults to `rust/target/release/parseability_probe`; `PGEN_PARSE_PROBE_BIN=rust/target/debug/parseability_probe`
  runs the lane on the debug probe (then render with `--probe` the same path — the identity block RECORDS the build
  mode), and `PGEN_PIPELINE_TIMEOUT_S` widens the per-file deadline (default 60 s, the raw lane's) so a slower probe
  cannot manufacture `timeout` rows: a build profile cannot change a verdict, only its clock. ⛔ Needed 2026-09-09
  (`SVPP-EXPANSION.5`(g)(h)): no release build of the crate could pass the host watchdog's 14 336 MB single-process
  ⭐ SINCE `SV-CORPUS-GRAD.12b.1` (2026-09-09) a release-optimised probe DOES build under the line:
  `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 cargo build --release --target-dir target/lowmem
  --features "generated_parsers ebnf_dual_run" --bin parseability_probe` (544 s, peak 11 964 MB, the same parser
  fingerprint, 5× the debug probe's speed); point the lanes at it with `PGEN_PARSE_PROBE_BIN=rust/target/lowmem/release/parseability_probe`.
  line (see the operations chapter), so the tracked report of that day is a debug-probe reading at 600 s.
- ⛔ **NEVER EDIT A RUNNING BASH SCRIPT** (`.4b`, measured): bash reads a script incrementally, so an
  edit to `run_pipeline_lane.sh` while a run was in progress made that run die on a garbled line at its
  summary step (*"syntax error near unexpected token `then'"*) after 13 676 rows of correct work. Copy
  the script before running a long lane, or edit only after the run's marker.
- **OUTPUT:** `PIPELINE-LANE: files=N pass=… fail=… pp_fail=… timeout=… crash=… wall_s=… probe=… timeout_s=60 jobs=8`
  and `PIPELINE-VS-RAW: suites=… rows=… raw_pass=… pipeline_pass=… pipeline_fail=… pp_fail=… …`.
- ⛔ **READ THE SPLIT, NOT THE DELTA.** `Δ pass` can be NEGATIVE on a suite whose raw passes were hollow
  (measured on `uvm-core`: raw 33 pass, pipeline 28 — all six `pass → fail` land in an included header,
  the honest verdict arriving). Measured over the whole lane (`.4b`): `raw pass 9 847 → 11 673`, 80
  hollow raw passes revoked and **5 own-file** `pass → fail` — every one a PREPROCESSOR FIXTURE whose raw
  pass was wrong (two `:should_fail_because:` chapter-22 tests, a circular-substitution test, a bare
  `` `__FILE__ `` fragment, one owed) — so an own-file mover is a row to READ, not a regression to assume.
  `.5`(g)(h) then moved those fixtures to `pp_fail` (the refusal at the preprocess stage, with the standard's
  sentence) and REVOKED six more `pass` rows that were intended-fail fixtures both lanes had accepted
  (`_fail`, `_bad`, `test/error/`, `:should_fail_because:`): a `pass → pp_fail` mover is read the same way. ⛔ A `pp_fail` is not a parser verdict: it is a context gap (an ambiguous
  or absent include) or a preprocessor defect, and the reason table says which. ⛔ The lane parses each
  row as its OWN one-file unit: a `.svh` fragment of a package fails on cross-file facts exactly as the
  raw lane's `FRAGMENT-*` class predicts; the unit-level reading of such a suite is its package files
  (for UVM, `uvm_pkg.sv` + `uvm_compat_pkg.sv`, run by the triage cases).

### 1.2 `--parse-dump-ast-pretty`
- **WHAT:** parse + write the typed AST as pretty JSON (`--parse-dump-ast` for compact).
- **WHEN:** "did it parse the *right* shape?", verifying a return-annotation `{kind,…}`, or confirming a fact-gated construct realized (e.g. `grep -c context_member_method out.json`).
- **HOW:**
  ```bash
  ./rust/target/release/parseability_probe --parse-dump-ast-pretty systemverilog file.sv out.json --profile sv_2017
  ```
- **OUTPUT:** AST JSON at `out.json` (default `<grammar>_ast.json`). Bound size with `--max-bytes N` / `PGEN_PARSE_DUMP_AST_MAX_BYTES`.
- **ENTRY-RELATIVE (`--entry-rule RULE`, SV-AST-SHAPE-FIDELITY.2.4):** dump the AST parsed from an ALTERNATE start symbol via `parse_full_from`, so a rule that is **PEG-shadowed** or entry-relative (unreachable from the canonical entry) can be inspected in isolation. ⭐ To PIN a nested value of such a dump, the AST-shape contract's `expected_json_pointer_values` / `expected_json_pointer_absent` (`ENGINE-UNIVERSAL-SERVICES.97`, every family) name it by RFC 6901 pointer — the only claim form that tells `scope: {name: {kind: "dot"}, scope: {kind: "this"}}` from `scope: [{kind: "this"}, {kind: "dot"}]`; `docs/tasks/artifacts/engine_universal_services/eus97_json_pointer_pins/probe.sh` drives three such pins RED on the 1.0.214 grammar (through the interpreter, from git) and GREEN on HEAD. Essential for the `<invalid_sequence_access>` return-annotation corruption class: `parseability_probe --parse-dump-ast-pretty systemverilog scoped.sv out.json --profile sv_2017 --entry-rule interface_class_type` reveals the sentinel a canonical-entry parse would never reach. Wired for `systemverilog` and `scratch`; omit for the byte-identical canonical dump. (Empty store ⇒ only non-store-gated scoped branches — `this.` / `pkg::` — fire in isolation.)

### 1.3 The `scratch` slot — drive the toolbox on an ARBITRARY grammar
- **WHAT:** a blessed, throwaway registered grammar (`grammar_name` = `scratch`) whose body you overwrite freely, so an **arbitrary / synthetic grammar** becomes a first-class registered parser drivable by the WHOLE toolbox above (`--parse`, `--parse-dump-ast-pretty`, `--trace-rules`, `--report-certificate-coverage`, `--lint-grammar`) — with semantics identical to the shipped generated parsers (authoritative **by construction**). This is the tool for the "which alternative wins on this input?" / linter-soundness / grammar-authoring probe (the `--build-a-tool` answer to the arbitrary-grammar capability gap). PARSE-HARNESS approach 3.
- **WHEN:** you need to parse a one-off / made-up grammar that is NOT registered — e.g. "does `r := \"a\" | \"a\" \"b\"` on `\"ab\"` pick the first or the longest alt?" (the exact `A2.3`-style evidence).
- **HOW:**
  ```bash
  # 1. Edit the grammar BODY of grammars/scratch/scratch.ebnf, BELOW its header block
  #    (keep the entry rule named `scratch`), e.g.:
  #        scratch := "a" | "a" "b"
  make -C rust SHELL=/bin/bash focus_scratch                       # regen the scratch parser artifact
  (cd rust && cargo build --release --features generated_parsers --bin parseability_probe)
  printf 'ab' > /tmp/in.txt
  ./rust/target/release/parseability_probe --parse scratch /tmp/in.txt
  ./rust/target/release/parseability_probe --parse-dump-ast-pretty scratch /tmp/in.txt /tmp/out.json
  PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe --parse scratch /tmp/in.txt --trace-rules scratch
  ./rust/target/debug/ast_pipeline grammars/scratch/scratch.ebnf --lint-grammar
  ```
- **OUTPUT:** exactly as for any registered grammar (rc 0 + `parse_full passed`, the typed AST, branch-entry trace, `furthest_position` on reject).
- ⭐⭐ **PRESERVE THE PROBE, THEN RESTORE — in that order** (`GENERATED-LINT-CORRECTNESS.13`). The restore is TOTAL: the slot returns to its committed fixture and your synthetic leaves **no trace in git, by construction**. If the probe backs a claim in a task leaf, snapshot it first — one command, which also `git add`s it and prints the path to cite:
  ```bash
  scripts/preserve_scratch_probe.sh <TREE-ID> <probe_name>   # e.g. ENGINE-UNIVERSAL-SERVICES seed_shadowing
  git checkout grammars/scratch/scratch.ebnf                 # NOW restore the default fixture
  ```
  ⛔ **This is not tidiness.** `PGEN-ENGINE-UNIVERSAL-SERVICES-0005` proved a defect on an 11-rule synthetic and restored the slot; the grammar survived only as a sentence, and session #218 spent **longer rebuilding it from that sentence than the next mechanism's fix took** — on a leaf that had said *"prove it on the synthetic first"* twice. The instruction, not the intent, was what was missing. The script refuses rather than guesses (4 self-test controls, `--self-test`): an already-restored slot, an empty slot, an unsafe name, and an existing artifact with different content each stop with an actionable message.
  ⛔ **There is deliberately NO GATE for this, and the refusal is priced, not preferential.** A gate would have to detect *"an author built and destroyed a probe"*, and that act leaves nothing to key on — a correct workflow restores the slot, so the commit shows no diff there. The only remaining signal is PROSE, measured over the whole corpus: a trigger on scratch-slot phrasing inside ticked acceptance boxes fires on **24** boxes of which **22** would fail, but most are legitimate non-obligations (`PARSE-HARNESS.2` is the leaf that *created* the slot; `CI-PARITY-GATE-ROT.24` names `focus_scratch` only to demonstrate a build-flow trap and never had a probe grammar). 91 % false positives is a gate that teaches waivers — the failure `GENERATED-LINT-CORRECTNESS.6`/`.12` document, and the third chartered addition to that checker refused on measurement after `.4` (2/304) and `.7` (0/307).
- ⛔⛔ **OVERWRITE THE BODY, KEEP THE HEADER — and this half IS gated** (`PARSE-HARNESS.11`, doctrine `SCRATCH-SLOT-HEADER`). Do not confuse it with the un-gateable act above: *preserving a probe* leaves no artifact to key on, but *destroying the header* leaves the destroyed file on disk for as long as the probe is loaded, so it is catchable **at that moment and only then**. The slot's 32-line header is its operating manual (regeneration, the ordering trap below, the git-ignored artifacts, the restore) and whole-file replacement eats it — measured 2026-08-15, with all 19 doctrines green and the scratch integration test passing, because that test asserts the BODY parses. ⇒ `make focus_scratch` now refuses on a header that no longer matches the committed one, and the refusal is a one-command repair that keeps your probe:
  ```bash
  bash scripts/check_scratch_slot_header.sh --restore-header   # re-attach the committed header
  bash scripts/check_scratch_slot_header.sh --self-test        # 8/8 — every refusal proven to fire
  ```
  Rewording the manual is free at commit time (the doctrine tier checks only that it still names its four operational anchors); while probing, declare it with `PGEN_SCRATCH_HEADER_EDIT=1`. ⚠️ Honest limit: the probe-time tier rides `make focus_scratch` and `preserve_scratch_probe.sh`, so invoking `ast_pipeline` on the slot by hand gets only the commit-time tier.
- ⛔⛔ **THE BUILD TOOL ITSELF CAN HAND YOU THE PREVIOUS GRAMMAR — and this is the trap that fires hardest on an AGENT LOOP** (`CI-PARITY-GATE-ROT.32`). `/usr/bin/make` here is **GNU Make 3.81**, which compares mtimes at **WHOLE-SECOND** granularity (sub-second landed in make 4.x), so a grammar rewritten in the same wall-clock second as the previous build's output is INVISIBLE and the rule is skipped at exit 0. A human edits, thinks, types `make` — over a second, every time, so it cannot be seen by hand; a scripted probe loop hits it constantly, **silently and in the PASSING direction**. It was found by a control: an adversarial batch of four scratch grammars reported `expr_lr_base` for a grammar containing no rule `expr`. Deterministic replay with the slot pinned 0.8 s newer than `generated/scratch.json` inside one second: frontend ran **0** times, the parser still declared `alpha` while the slot said `bravo`. ⇒ `focus_scratch` now `rm`s both scratch artifacts and re-enters `make`, so the probe path does not depend on a timestamp comparison at all (cost: always ~2-4 s instead of ~0 s). Every other family carries the exact-window guard `scripts/make_freshness_guard.sh`, which forces a rebuild ONLY where make's comparison is provably wrong (same whole second AND the prerequisite genuinely newer), so `focus_systemverilog` keeps its no-op. ⚠️ **Do not reason "my family is slow, so I am safe"** — the gap a driver must beat is the work AFTER the target is written, not the total build: on the `parser ← json` edge that gap is the 0.006-0.111 s frontend step and **all 10 families are exposed, SV included** (census: `docs/tasks/artifacts/ci_parity_gate_rot/make_freshness_window_census.txt`). ⭐ If you drive ANY generation from a script, assert the work happened (`grep -c 'Generating' log` = 1) rather than trusting `make`'s exit 0 — `-0039`'s probes were audited exactly that way.
- ⛔ **`make focus_scratch` builds `ast_pipeline` BEFORE it regenerates the parser**, so a binary built by that run judges the PREVIOUS grammar. Rebuild it afterwards (`cargo build --features "generated_parsers ebnf_dual_run" --bin ast_pipeline`) before any cert-coverage run on `scratch`. Session #218 hit this: a correct probe grammar reported `UNKNOWN=9, witness=0, every probe parsed=false` — which reads as a broken grammar and was a stale binary. Distinct from the `#140` family in 1.4: the binary has both features, it merely predates the artifact. The target now prints both reminders.
  - ⛔⛔ **IT IS NOT A `scratch`-ONLY TRAP, AND ITS OTHER SIGNATURE READS AS HEALTHY** (`GRAMMAR-WELLFORMED.H.16.6b`, session #258). `make <family>_parser` regenerates the family's parser and prints **no** reminder, so ANY family hits this the moment you regenerate and re-measure without rebuilding `ast_pipeline`. ⭐⭐ The tell is that **`--report-certificate-coverage` mixes two vintages in ONE report**: `total` and the rule inventory come from the `.ebnf` you passed, while witnesses are verified through the generated parser the BINARY was linked against. A grammar that adds rules therefore reports the new `total` — which looks like the tool saw your change — with every new rule `UNKNOWN`. Measured: a 4-rule addition read `total=119 witness=84 UNKNOWN=35 spf=0/1/0` on a binary 10 minutes stale and **`total=119 witness=90 UNKNOWN=29 spf=0/0/0`** once rebuilt. ⛔ The per-rule signature is `[plannable-probe] … parsed=true witnessed_target=false` — **`parsed=true` is what makes it deceptive**, unlike #218's `parsed=false`: the sample really does parse, because the OLD parser accepts it; the old parser simply has no such rule to record. ⇒ **`ls -la rust/target/debug/ast_pipeline generated/<g>_parser.rs` before quoting any cert number after a regeneration**, and rebuild with `cargo build --features "generated_parsers ebnf_dual_run" --bin ast_pipeline` (~1 m 20 s) if the binary is older.
  - ⭐ **WHICH MEASUREMENTS THIS CAN AND CANNOT CORRUPT — it is narrower than it feels.** Only tools that verify through the GENERATED parser are exposed: `--report-certificate-coverage`, and the `parseability_probe` surface (§1.1/§1.2/§2.2/§3.x). `--interpret-parse` (§1.5b), `--lint-grammar` (§5.1), `--dump-gen-ast` (§5.2) and everything else that reads the `.ebnf` and dispatches over the gen-AST are **unaffected by a stale binary**, because they never link the generated parser at all. In the same session that is what let an accept-set ledger and two AST-identity sweeps stand while only the cert tuple had to be re-derived. ⛔ A stale binary is still a different failure from a stale ARTIFACT: check both — and note a `parseability_probe` release rebuild is **~20 min**, so sequence it early. Full design + trust architecture: book chapter *The Parse Harness* + `docs/tasks/PARSE-HARNESS.md`.

### 1.4 The compile-and-run harness — parse an ARBITRARY grammar with NO registry edit / NO `pgen` rebuild
- **WHAT:** `pgen::parse_harness::compile_and_parse(grammar_ebnf, input, &opts) -> ParseOutcome` — runs the REAL codegen on an arbitrary `.ebnf`, compiles the emitted parser as a **throwaway external crate**, runs it, and returns `{accepted, furthest_position, error, ast_json}`. Authoritative **BY CONSTRUCTION** (the shipped codegen + runtime); self-contained (touches neither the registry nor `pgen`). PARSE-HARNESS approach 2 — the in-process API a gate/oracle can call (vs the scratch slot 1.3, which is the CLI-toolbox path). It IS the CI oracle for the `.5` differential-equivalence gate.
- **WHEN:** you need the verdict + typed AST for a synthetic grammar **programmatically** (a Rust test/gate), without the scratch slot's `focus_scratch` + probe-rebuild ceremony; or to cross-check the scratch slot / interpreter.
- **HOW (Rust):**
  ```rust
  use pgen::parse_harness::{compile_and_parse, CompileAndParseOptions};
  let out = compile_and_parse(
      std::path::Path::new("grammars/scratch/scratch.ebnf"),
      "hello, world!",
      &CompileAndParseOptions::default(), // .entry_rule = alternate start; .workdir = reuse to keep pgen cached
  )?;
  assert!(out.accepted);              // out.furthest_position / out.error on reject; out.ast_json (typed AST) on accept
  ```
- **OUTPUT:** a `ParseOutcome` whose `ast_json` is **byte-identical** to `parser_registry::parse_sample_ast_json` for a registered grammar (pinned by the integration test `parse_harness::tests::compile_and_run_harness_reproduces_json_registry_verdict_and_ast`). Needs an `ast_pipeline` binary built with `--features ebnf_dual_run` (the standard `target/debug/ast_pipeline`). **Feature-surface tripwire (PARSE-HARNESS.10):** before any codegen the harness probes the binary with `ast_pipeline --report-feature-surface` (a feature-independent pre-clap flag printing `AST-PIPELINE-FEATURE-SURFACE: ebnf_dual_run=<b> generated_parsers=<b>`) and REFUSES a stale single-feature binary up front with the exact dual-feature rebuild command — the #140-class trap (a build at the same path silently overwriting the dual-feature binary) now fails actionably instead of as a generic mid-gate codegen error. ⭐ **The `make focus_*` half of that trap is CLOSED since `CI-PARITY-GATE-ROT.24` slice 2** — the canonical `$(RUST_AST_PIPELINE)` rule now declares `--features "generated_parsers ebnf_dual_run"`, so the 21 targets depending on it can no longer rebuild an under-featured binary (generation-time cost only: codegen has zero `ebnf_dual_run` `cfg` sites and the regenerated parsers are byte-identical). ⛔ **The bootstrap half is NOT closed**: `regex_parser_bootstrap` still writes this path with `ebnf_dual_run` ALONE, dropping `generated_parsers` — tracked as `.24` slice 3, which is why the guard below still earns its place. ⭐ **The same trap fires against ANY ad-hoc measurement, and there the pre-check is yours to call:** `scripts/require_ast_pipeline_features.sh rust/target/debug/ast_pipeline generated_parsers ebnf_dual_run` refuses an under-featured binary with the exact rebuild command, and `--self-test` proves it fires (4 controls: complete / under-featured / missing / cannot-describe-itself). Run it before ANY sweep that scrapes a metric line — an under-featured binary errors on **stderr** and yields an EMPTY metric row on stdout, and two empty result sets **diff clean** (`CI-PARITY-GATE-ROT.24`: 18 empty rows per side nearly published as "zero drift"). First probe compiles `pgen` as a dep (~seconds→minutes cold); reuse `opts.workdir` to keep it warm. Full design: book chapter *The Parse Harness* + `docs/tasks/PARSE-HARNESS.md`.

### 1.4b Driving rule methods on ONE parser: `compile_and_drive`, its `DRIVEN-ENTRY:` line and its `PARSER-REUSE:` line
- **WHAT:** `pgen::parse_harness::compile_and_drive(grammar_ebnf, input, &DriveScript, &opts) -> Vec<DrivenEntryOutcome>` (`ENGINE-UNIVERSAL-SERVICES.121` L5). The harness of 1.4, with a different `main`: the script's rule methods are called in order on one parser, each directly (`parser.parse_<rule>()`) or through `parser.speculate(…)`, and after each call the parser is read: `span` or `error`, `cursor_before` / `cursor_after`, `facts` (the semantic store's fact count), `covered` (the rules coverage counts), `furthest_position`. `DriveScript.coverage` calls `enable_coverage()` first; `.bare` calls `enter_bare_parse()` first.
- **WHEN:** the question is what a rule method leaves in the parser, not whether a text parses: a consumer that drives rule methods one at a time reads wrong positions, a fact survives a failed rule, coverage counts a rule nothing accepted. A rule method that fails does NOT put the parser back (the callers inside a grammar do, through `try_parse`); `speculate` is the public rollback.
- **HOW:** `cd rust && cargo test --features "generated_parsers ebnf_dual_run" --lib parse_harness_driven_entry_suite -- --nocapture` (on the mini tree: `scripts/engine_mini_tree.sh test parse_harness_driven_entry_suite -- --nocapture`). To read a new grammar, add a `Case` to `rust/src/parse_harness_driven_entry_suite.rs` or call `compile_and_drive` from a test of your own.
- **OUTPUT:** one line per grammar and parser set-up: `DRIVEN-ENTRY: <case> [<plain|bare|coverage>] direct failure left cursor=… facts=… covered=[…], the next rule read …; speculative failure left cursor=… facts=… covered=[…], the next rule read …`. The `direct` half is the control (the residue the instrument must be able to see); the `speculative` half must read `cursor=0 facts=0 covered=[]`.
- **A SECOND WHOLE PARSE on one parser** (`ENGINE-UNIVERSAL-SERVICES.126`): a script entry may also be `DrivenEntry::whole_parse()` (`parse_full()`) or `DrivenEntry::whole_parse_from(rule)` (`parse_full_from`). The suite's second test prints `PARSER-REUSE: <case> [<set-up>] "<text>" (<pair>) first=… cursor=… second=…`, one line per pair of whole parses; `second=` must read the named refusal (`a second whole parse on one parser is refused, …`). The stand-alone probe is `docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/parser_reuse/run.sh`.
- ⛔ **A parser the generator emitted before this instrument existed has no `position()` and no `speculate()`**: the probe crate then fails to compile with `error[E0599]: no method named \`position\``, which is the suite's RED control on an older `ast_pipeline` (`PGEN_AST_PIPELINE_BIN`).

### 1.4c A generator change: `emission_delta.py` (what it did to every generated artifact) and `emission_chain.sh` (the chain it owes)
- **WHAT:** two tracked tools for a change to what the generator writes (`ENGINE-UNIVERSAL-SERVICES.127`). `scripts/emission_delta.py` checks, per generated artifact and byte for byte, that the old text equals the new one minus the declared blocks and lines, with each declared rewording put back. It says which two emissions it compared (the reproducibility baseline's digests at a commit, and in the tree) and has its own control. `scripts/emission_chain.sh` launches the re-derivation chain such a change owes: the release ceremony's driver, with its step `sv_parser_unchanged` accepted by name and the parse-cost baseline re-derived at the driver's stop.
- **WHEN:** any change that moves the text of `generated/systemverilog_parser.rs`. Two pre-commit doctrines hold that file's digest (`PARSE-COST-RATCHET`, `PIPELINE-LANE-CURRENCY`), so the commit waits for the chain. Price it first (`python3 scripts/svpp_ceremony_durations.py estimate`; the first such chain took 4 h 46 min) and put every emission change found together into one chain. `emission_delta.py` alone answers *did this generator change touch anything it did not mean to?* in about 16 s and 2.9 GB on the eleven artifacts, control included.
- **HOW:** before touching the generator, `mkdir -p rust/target/<dir>/before && cp generated/*.rs rust/target/<dir>/before/`. After the change: `make -C rust SHELL=/bin/bash regenerate_generated_parsers`, the reproducibility gate's `--rebaseline`, and a declarations file (JSON with `blocks`, `lines`, `rewordings`; the worked one is `docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/declarations_0213.json`). Then `bash scripts/emission_chain.sh prep --scratch rust/target/<dir> --previous <the last chain's scratch> --declarations <file> --before-dir rust/target/<dir>/before`, and with no other heavy job on the host `bash scripts/emission_chain.sh run --scratch … --previous … --reason "<why the SystemVerilog parser's text moves>" --entries identical|may-move`. `commands <verb> …` prints what a verb would run and runs nothing. A change that rewrites rule bodies cannot be declared; it says so: `prep … --undeclared-delta "<reason>"`, and the chain's AST sweeps are then its only evidence.
- **OUTPUT:** from the instrument: `identity BEFORE: N of N parser digests of the baseline at <commit> are artifacts of <dir>`; one line per artifact ending `rebuilt_equals_before=yes` or `NO`; `control <artifact>: 3 of 3 one-byte changes read rebuilt_equals_before=NO (…)`; `EMISSION-DELTA: OK` or `RED`; `EMISSION-DELTA-CONTROL: RED on every changed copy (changes=… artifacts=…)`. From the launcher: `EMISSION-CHAIN-PREP-DONE:`, `EMISSION-CHAIN-REBASELINE: OK entries.tsv is the one HEAD's record names, as declared` (the table is a local file since `REPO-HYGIENE.3`; its sha256 is compared with the one the last line of HEAD's `adopted_baselines.tsv` names, and a question with no answer stops the chain), `EMISSION-CHAIN: DONE CEREMONY-DURATION: …`, or `EMISSION-CHAIN-STOPPED: <step>: …`. The driver's legs are in `<scratch>/master.log`, each ending `CEREMONY-RC=`.
- ⛔ **The stop at `parse_cost` is planned** (the baseline names the generated parser): the launcher re-derives the baseline once and resumes; a second stop there ends the chain. ⛔ **`prep` refuses live probes that are not the previous chain's**, because the driver copies them as the BEFORE of every sweep (`bash scripts/sv_ceremony_binaries.sh restore <previous>` first). ⛔ **While the chain runs: no edit under `grammars/` or `rust/src`, no tracked-document edit, no commit**: the driver's resume refuses moved source, and its steps rewrite tracked reports.
- ⚠️ **The launcher has not yet run a whole chain.** It is held by its self-test on a stand-in driver and by its command listing, which is what `PGEN-ENGINE-UNIVERSAL-SERVICES-0213`'s chain ran (`docs/tasks/artifacts/engine_universal_services/emission_chain/commands_0213.txt`). Its first real run is the next emission change.
- Self-tests, on every commit through `SV-CEREMONY-INSTRUMENTS`: `python3 -I scripts/emission_delta.py --self-test` (`EMISSION-DELTA-SELF-TEST: pass=34 fail=0`) and `bash scripts/emission_chain.sh --self-test` (`EMISSION-CHAIN-SELF-TEST: pass=59 fail=0`). Card: `docs/knowledge/an-emission-change-owes-the-rederivation-chain.md`.

### 1.4d Before a push: `inspect_unpublished_history.py` (what the push would publish)
- **WHAT:** a read-only tool that lists every blob a push would hand to the remote for the first time, classes each with the commit hook's own classifier, and reads each whole for secret-shaped strings (`REPO-HYGIENE.3` item 6; `docs/decisions/project_unpublished_history_is_published_as_it_is.md`). The history is append-only: it reports and it stops a push, it rewrites nothing.
- **HOW:** `python3 scripts/inspect_unpublished_history.py` (default range `origin/main..HEAD`; `--base REV --head REV` for another). `--published [REV]` says what a revision's own history holds; `--citations` counts the commit ids the tracked files cite. `.githooks/pre-push` runs the first form at every push, for every ref.
- **OUTPUT:** `UNPUBLISHED-HISTORY: commits=… new_blobs=… stored_mb=… generated_blobs=… generated_stored_mb=… commits_adding_generated=… of_which_after_enforcement=… secret_shaped_blobs=… home_path_blobs=… OK`. Exit 1 and `BREACH` on a secret-shaped string, or on a commit later than `31eb84c0d` that adds or changes a generated file; exit 2 `REFUSED` when the base is not an ancestor of the head or a revision does not exist.
- **WHEN IT STOPS A PUSH:** read the `✗` line. A secret: revoke it and tell the director; do not rewrite. A generated file: remove it in a new commit and find how it passed the commit hook.
- Self-test, on every commit through `SV-CEREMONY-INSTRUMENTS`: `python3 scripts/inspect_unpublished_history.py --self-test` (`INSPECT-UNPUBLISHED-HISTORY-SELF-TEST: pass=29 fail=0`).

### 1.4e Before a push, and for a red hosted doctrine job: `replay_doctrines_fresh_clone.sh` (the doctrines where nothing is built)
- **WHAT:** the doctrines run in a new clone of one commit, where nothing is built and nothing is generated and the submodule directories are empty: what the hosted job `memory-architecture-gate` runs (`CI-PARITY-GATE-ROT.129`). The commit hook runs the same driver in the working tree, where the frontend binary and the generated parsers are; a doctrine that needs one of them and does not say so is green at every commit and red at the push.
- **HOW:** `bash scripts/replay_doctrines_fresh_clone.sh [COMMIT]` (default `HEAD`), about a minute. `.githooks/pre-push` runs it for each commit a push would publish.
- **OUTPUT:** `FRESH-CLONE-DOCTRINES: OK commit=… the doctrines pass in a clone that has built and generated nothing (…s)`, with the driver's `scope:` lines above it; the clone is removed. Exit 1 and `FAILED` with the failing lines when the driver fails there: the clone and its log are kept under `rust/target/fresh_clone_doctrines/` and their paths printed. Exit 2 `REFUSED` when the commit cannot be read or the clone cannot be made.
- **WHEN IT STOPS A PUSH, OR A HOSTED DOCTRINE JOB IS RED:** run the failing enforcer inside the kept clone and read its whole output; the hosted log shows only its last lines. The repair is in the enforcer: a check that cannot judge without a built tool says `NOT EVALUATED` and names the tool; a self-test arm brings its own inputs.
- ⚠️ **What it is not:** the hosted runner. It runs on this machine's system, shell tools and Python; a failure that needs the runner's Linux tools is not seen by it (`CI-PARITY-GATE-ROT.119`(c) keeps that part).
- Self-test, on every commit through `SV-CEREMONY-INSTRUMENTS`: `bash scripts/replay_doctrines_fresh_clone.sh --self-test` (`FRESH-CLONE-DOCTRINES-SELF-TEST: pass=9 fail=0`).

### 1.4f A hosted job's memory, in its own log: `ci_memory_trace.sh`
- **WHAT:** `bash rust/scripts/ci_memory_trace.sh [--interval-s N] -- COMMAND` runs COMMAND and prints one line before it starts and every N seconds (default 30): `memory-trace: HH:MM:SS total_mb=… available_mb=… swap_used_mb=… largest_rss_mb=… largest=NAME`, then `memory-trace: done exit=… elapsed_s=… samples=… min_available_mb=… peak_largest_rss_mb=… largest=…`. The command's exit status is the script's. It stops nothing: `scripts/run_with_memory_guard.sh` is the guard (`CI-PARITY-GATE-ROT.130`).
- **WHERE IT RUNS:** the hosted regeneration step and the hosted unit-test step, and the mirror's replay of both. The samples are also kept under `rust/target/generated_logs/ci_memory_trace/`.
- **WHEN:** a hosted job that regenerates the parsers is lost or slow: `grep 'memory-trace:'` in its log reads the runner's memory up to its last uploaded line. For a compile on this machine, read `footprint -p PID` beside the guard's resident peak: the two differ by gigabytes (`docs/knowledge/a-resident-budget-reads-what-the-kernel-left-uncompressed.md`).
- ⚠️ **What it is not:** a footprint. `largest_rss_mb` is resident size; on a Linux runner that is close to what the process holds, on macOS it is less. `available_mb` is the kernel's MemAvailable on Linux and the free percentage of `memory_pressure` on macOS, which counts cached pages as free.
- Self-test: `bash rust/scripts/ci_memory_trace.sh --self-test` (`CI-MEMORY-TRACE-SELF-TEST: OK`, 16 arms; a runner's `/proc/meminfo` is read from a canned file).

### 1.5 The grammar-AST interpreter — parse an ARBITRARY grammar IN-PROCESS with NO codegen / NO compile
- **WHAT:** `pgen::parse_harness_interpreter::interpret_parse(grammar_ebnf, input, &opts) -> ParseOutcome` — an in-process **interpreter** that dynamically dispatches over the normalized gen-AST (the `--dump-gen-ast` IR) reusing the shipped `ParseNode`/`ParseContent`/semantic runtime, so it needs **neither codegen nor a compile**. Same `ParseOutcome{accepted, furthest_position, error, ast_json}` as `compile_and_parse` (1.4), so the two are directly diffable. Authoritative **BY VERIFICATION** — a second implementation whose thin dispatch layer is proven byte-identical to the generated parser by a differential oracle. PARSE-HARNESS approach 1 (`.4` core). The fast path for "which alternative wins on this input?" / grammar-authoring / linter-soundness probes when you do NOT want the per-probe `rustc` compile of 1.4.
- **WHEN:** you need the verdict + typed AST for a synthetic grammar **fast and in-process** (a Rust test/gate/REPL-style probe), and the grammar is on the `.4` structural + return-annotation surface (no store-gated `@predicate`/`@emit_fact` parse outcomes — those are the `.5`/`.6` extension). Cross-checks the scratch slot / compile-and-run harness with no compile.
- **HOW (Rust):**
  ```rust
  use pgen::parse_harness_interpreter::{interpret_parse, InterpretOptions};
  let out = interpret_parse(
      std::path::Path::new("grammars/json.ebnf"),
      r#"{"a": [1, true, null]}"#,
      &InterpretOptions::default(), // .entry_rule = Some("rule") for an alternate start symbol
  )?;
  assert!(out.accepted);            // out.furthest_position / out.error on reject; out.ast_json on accept
  // feature-independent core (already-normalized gen-AST): interpret_parse_gen_ast(tree, order, anns, entry, input)
  ```
- **OUTPUT:** a `ParseOutcome` whose `ast_json` is **byte-identical** to `parser_registry::parse_sample_ast_json` for a registered grammar (pinned by `parse_harness_interpreter::tests::interpreter_is_byte_identical_to_the_json_registry_parser`) and to `compile_and_parse` (1.4) on synthetic grammars. Needs `--features ebnf_dual_run` (the `.ebnf` frontend). No `rustc` per probe → the fast oracle-side of the `.5` differential-equivalence gate. Full design: book chapter *The Parse Harness* + `docs/tasks/PARSE-HARNESS.md` §13.

### 1.5b `--interpret-parse` — the interpreter as a CLI, one command, no codegen, no compile
- **A refused input names its clause** (`ENGINE-UNIVERSAL-SERVICES.123`): on a reject, a grammar with `@refusal` rules gets one more line, `INTERPRET-REFUSAL: code='…' rule='…' start=… end=… clause="…"`. Try a clause on a copy of the grammar before any build.
- **WHAT:** `ast_pipeline <grammar.ebnf> --interpret-parse <INPUT_FILE>` — 1.5's interpreter driven from a shell. Prints one greppable verdict line and exits **rc 0 on accept, rc 1 on reject** (the `--parse` convention, so a shell instrument can gate on it directly). Companions: `--interpret-entry-rule <RULE>` (alternate start symbol; the default is the grammar's declared `@entry: true` rule) and `--interpret-parse-ast-json <FILE>` (the typed AST on accept).
- **WHEN:** the "does this ARBITRARY grammar accept this input?" question, from a shell, on a synthetic you are still editing. This is the **fast rung**: no `focus_scratch`, no relink, no Rust test — so a five-rule synthetic is a one-second question instead of a three-minute one. Also the fast way to probe a MID-GRAMMAR rule (`--interpret-entry-rule`) when isolating which rule in a chain fails.
- **HOW:**
  ```bash
  printf "t'(n)" > rust/target/in.txt
  ./rust/target/debug/ast_pipeline docs/tasks/artifacts/engine_universal_services/indirect_lr/p1_knot_a_defect.ebnf \
      --interpret-parse rust/target/in.txt
  # isolate WHICH rule fails — same grammar, different start symbol:
  ./rust/target/debug/ast_pipeline <g>.ebnf --interpret-parse rust/target/in.txt --interpret-entry-rule cast_expr
  ```
- **OUTPUT:**
  ```text
  INTERPRET-PARSE: grammar='p1_knot_a_defect' entry='scratch' profile='<unspecified>' input_bytes=5 accepted=true furthest_position=5
  ```
  (on reject the same line carries `accepted=false` + `error=…`, printed on **stdout before** the rc-1 exit, so the measurement is greppable in both directions).
- ⛔⛔ **AUTHORITATIVE BY VERIFICATION, NOT BY CONSTRUCTION — AND THE VERIFICATION HAS A MEASURED HOLE.** This is the interpreter, whose credibility comes from 1.6/1.7 pinning it byte-identical to the real generated parser. On an **un-eliminated left-recursive cycle** that pinning does not hold: `ENGINE-UNIVERSAL-SERVICES.13` measured it disagreeing with the generated parser **in both directions** on a six-rule indirect-LR synthetic (`t'(n)` gen=accept/interp=reject; `n'(n)` gen=reject/interp=accept), because the generated parsers block on `check_cycle_id` while the interpreter then had no cycle guard at all — only a whole-stack depth ceiling. ⭐ **Since 2026-12-22 (`ENGINE-UNIVERSAL-SERVICES.177`) the interpreter makes the same check** (a rule entered again at a byte where a live frame of it began at or after that byte is refused there), and the two banks that measured it (`docs/tasks/artifacts/engine_universal_services/indirect_lr/` and `guard_parses/`) agree on every row on both oracles, 20 of 20 and 26 of 26, where they differed on 2 and 6. The sweep of the shipped grammars' surviving cycles (`.14` (d)) is still owed. ⇒ **Until it closes: if `--lint-grammar` reports `left_recursion_unhandled>0` for your grammar, cross-check every verdict against 1.3 or 1.4 before quoting it.** Elsewhere on the certified structural + return-annotation surface it is the fast, trustworthy rung; store-gated `@predicate` outcomes are outside it either way.
- ⭐ Runs on the UNFILTERED grammar with `--grammar-profile` applied as the interpreter's runtime profile — the same posture `--lint-grammar` uses, so a `@profiles`-gated rule is gated the way the generated parser gates it rather than stripped at load. A profile the grammar does not declare is refused by name before the input is read (`ENGINE-UNIVERSAL-SERVICES.171`); it used to read as `accepted=false` at position 0.

### 1.5c The grammar-candidate pre-screen — will this grammar edit move a pin or a corpus row? (before generating)
- **WHAT:** two tracked, parametric instruments under `docs/tasks/artifacts/sv_corpus_grad/prescreen/` that run 1.5b
  over a POPULATION, HEAD grammar vs candidate grammar, on a COPY of the debug `ast_pipeline` taken before the
  slice's builds: `prescreen_pins.py` (every reproducer pin × its profiles — verdict AND typed-AST sha per arm) and
  `prescreen_corpus.py` (a caller-supplied list of corpus files × the SV profiles — verdict + furthest position).
- **WHEN:** after editing `grammars/systemverilog.ebnf` and BEFORE `make focus_systemverilog` — the answer to "which
  existing tree moves, which row flips" arrives in minutes instead of after a 25-minute build and three lanes, and
  a shape-neutral claim is a measured `ast_moved=0` rather than a reading.
- **HOW:**
  ```bash
  mkdir -p rust/target/sNNN && cp grammars/systemverilog.ebnf rust/target/sNNN/g_head.ebnf \
    && cp rust/target/debug/ast_pipeline rust/target/sNNN/ast_pipeline_interp      # BEFORE the edit
  python3 docs/tasks/artifacts/sv_corpus_grad/prescreen/prescreen_pins.py --head rust/target/sNNN/g_head.ebnf \
    --new grammars/systemverilog.ebnf --bin rust/target/sNNN/ast_pipeline_interp --out rust/target/sNNN --jobs 5
  python3 docs/tasks/artifacts/sv_corpus_grad/prescreen/prescreen_corpus.py --head rust/target/sNNN/g_head.ebnf \
    --new grammars/systemverilog.ebnf --bin rust/target/sNNN/ast_pipeline_interp --out rust/target/sNNN \
    --files rust/target/sNNN/corpus_candidates.txt --jobs 4
  ```
- **OUTPUT:** `PRESCREEN-PINS: jobs=593 verdict_moved=0 ast_moved=0 in 583s` (+ one line per moved arm) and
  `PRESCREEN-CORPUS: files=174 arms=348 …` with the `(profile, head, new)` verdict histogram and every
  `PASS->FAIL` / `FAIL->PASS` / `FURTHEST-MOVED` arm; both write a TSV beside them.
- ⛔⛔ **SEED THE CORPUS LIST WITH THE ROWS THE SLICE WAS OPENED ON, BY NAME, BEFORE ANY GREP ADDS TO IT**
  (`SV-CORPUS-GRAD.3.38`, measured): a broad ugrep pre-screen returned 33 files and MISSED 5 of the 6 known rows —
  a `\\` alternative inside a group made the regex fail on `reg [] illegal;` itself — so the interpreter read
  *zero movers* over 168 files while the two rows that had to move were not in the list. A non-empty candidate
  list looks tested and is not; the known positive is the control.
- ⚠️ The interpreter's byte-identity to the generated parser is 1.6's gate, and it has a measured hole on an
  un-eliminated left-recursive cycle (1.5b); the pre-screen PREDICTS the lanes, the lanes on the final bytes
  decide. Measured peaks under the guard: pins 235 MB, corpus 3 379 MB (336 arms).
- ⛔ **A SHAPE-NEUTRAL PROFILE TWIN IS WRITTEN AGAINST THE CARRIER, NOT AGAINST THE GRAMMAR TEXT** (`SV-CORPUS-GRAD.3.65` /
  `.3.66`, measured): before spelling a `_v2005` twin that must render the sv rule's tree byte-for-byte, put the shape
  question to a ten-rule synthetic grammar under 1.5b (`rust/target/s366/shape/g.ebnf` is the worked set). Measured facts:
  a matched optional, a required group and a lookahead-guarded optional render identically; an unmatched optional, an empty
  repetition, a never-matching repetition and a literal `[]` render identically; a one-element repetition and a helper
  returning `[$1]` render identically; `+` renders as `*`; a pass-through dispatcher (`-> $1`) over a typed twin renders the
  inline twin; the carrier sorts keys. And the three that bit: an UNTYPED rule renders `{body: <child>}`; a rule whose whole
  body is ONE optional group renders that optional as a LIST where two children render the second as the object; a
  `-> $N` pass-through behind a LEADING lookahead wraps the child in an `Alternative` envelope (a `{…: $N}` template embeds it
  cleanly), and an optional over a NULLABLE rule matches empty and renders the rule's object — which is why a header-less
  ANSI port item carries a header. Then run a dozen legal shapes through the interpreter A/B (`ast=SAME`) BEFORE the
  forty-minute lane pre-screen: `.3.66`'s first cut read three DIFFs in forty seconds.
- ⛔ **AND SELECT ON THE CONSTRUCT'S OWN TOKEN, NEVER ON A COLUMN** (`SV-CORPUS-GRAD.3.39`, measured): a
  `^[[:space:]]*`` selector for compiler directives missed **19** files whose directive sits after a block comment
  on its line, and **4** of them were `fail → pass` movers the lanes reported and the pre-screen never saw
  (iverilog's GitHub-782 family). The known-positive control (`.3.38`) proves the selector reaches the rows you
  KNOW; it says nothing about the rows you do not — only a selector keyed on the construct's token does.

- ⛔ **THE TRACKED SCRIPTS COULD NOT RUN FROM THEIR TRACKED LOCATION UNTIL `SV-CORPUS-GRAD.3.42` (2026-09-06).**
  Both derived the repo root as `parents[4]` — `docs/` — so `.3.38`'s numbers came from the scratch copies under
  `rust/target/s338/` while its leaf credited *"the tracked form"*. Fixed to `parents[5]`, and each script now
  REFUSES when the derived root holds no `grammars/systemverilog.ebnf`. ⇒ **an instrument is tracked when the
  tracked copy has produced a number, not when a copy of it has.**

- ⭐ **A TERMINAL THAT ONLY SHRINKS PRE-REGISTERS ITS OWN MOVERS — the cheap form of the corpus pre-screen** (`SV-CORPUS-GRAD.3.67`,
  measured): when a regex terminal's new language is a SUBSET of the old and the text between its tokens is byte-identical,
  no file outside the set carrying an old-not-new match can change its token stream. Scan the whole corpus with comments and
  strings blanked (`stimuli/sv/adjudicate_external_corpus.py` `blank_comments_and_strings`, seconds; `rust/target/s367/population.tsv`
  was 7 files of 18 942), then run `prescreen_corpus.py --files <population>` on every profile (38 s for 7 × 3). The scan
  over-approximates on purpose (`` `define `` bodies, template lines the raw parser never lexes) and the pre-screen decides; the
  population bounds the movers from above, so the lanes have nothing left to discover. The whole-lane pre-screen above stays
  the general tool for a rule-level change, where reach — not a token — moves.
- ⛔ **A RULE'S PROFILE GATE IS THE `@profiles:` LINE ABOVE ITS DEFINITION — a grep on `name :=` never shows it**
  (`SV-CORPUS-GRAD.3.67`, measured): `.3.66` read two helpers as "ungated" from their definition lines, published it, and
  the prescribed fix (add a `verilog_2005` gate) overrode the sv-only gate one line up and re-admitted `a.b` under
  `verilog_2005`. Read `grep -n -B2 'name :='`; and before publishing a reachability claim about a rule, ask the
  certificate (4.2) AND the interpreter (1.5c) — the pins pre-screen caught this one in 27 minutes, the record did not.
- ⭐ **A BODY THAT IS ONE OPTIONAL RENDERS AS A LIST EVEN WHEN ITS RULE IS NULLABLE** (`.3.67`, measured on a DIFF): the
  `.3.66` twin device `( gated_out_rule )? ( nullable_rule )? -> {a: $1, b: $2}` renders `b` as the nullable rule's empty
  object because the optional has a sibling; drop the sibling and `( nullable_rule )? -> {a: [], b: $1}` renders `b: []`.
  The byte-identical twin is the nullable rule REQUIRED: `nullable_rule -> {a: [], b: $1}` (it matches empty and renders
  its object). Measure with `--interpret-parse-ast-json` + `cmp` before trusting any template re-spelling.
- ⛔ **AN ESCAPE THAT WIDENS `data_type` RE-READS EVERY SITE WHERE THE SAME BYTES ALREADY HAD A RESOLUTION-FREE READING**
  (`SV-CORPUS-GRAD.27`, measured): the wildcard type escape made `nettype unknown_t x;` (a nettype alias since
  SV-PARSE-STRICT.2) and a direction-less ANSI port `foo_t a` (an interface port) readable a second way, and under the
  default `longest_match` policy the tie went to declaration order — two accepted trees moved. The pins pre-screen's
  `ast_moved` column caught the first (a pin existed); the second had no pin and was found by asking HEAD a different
  question — *which `ident ident` shapes do you accept under an open import?* — with ten tiny probes through the
  interpreter A/B (tracked: `docs/tasks/artifacts/sv_corpus_grad/wildcard_escape_yield/`), and 419 population files carried it. Rule: an escape YIELDS wherever a
  resolution-free reading of the same bytes already stands (`!( <unresolved name> <identifier> … )` in front of the
  type route — `nettype_alias_shape_ahead`, `wildcard_escape_interface_port_shape`), and the pre-screen's identity
  column is read BEFORE the build, never after the sweeps.
- ⛔ **AND A VERDICT COUNT CANNOT SEE A STOLEN NAME** (`SV-CORPUS-GRAD.27`, measured): the same escape read a LONE
  unresolved identifier as the type at `data_type_or_implicit` sites where the implicit reading served it as the NAME —
  the engine does not re-open a matched optional or a committed choice, so `read_pat : coverpoint …` and
  `property p(a, b)` LOST acceptance (the population pre-screen: 3 files) while `function f(input a)` KEPT its verdict
  with a moved tree (the name gone). Sites with a required name after the type held (`_declared`'s
  `&( declaration_identifier | hash )`, a `priority_first` untyped arm, a sibling arm). Rule: when a change widens what
  an identifier can be, list every site where the OLD reading made that identifier something else and probe each for
  the TREE, not the verdict (`docs/tasks/artifacts/sv_corpus_grad/wildcard_escape_yield/probes/r_*.sv`); the guard is
  the grammar's own following-name lookahead, restricted to the escape (`wildcard_escape_lone_name_shape`) — and the
  follower set is read off the grammar, not guessed: its first cut (a name or `#`) left out `::`, and the SECOND
  population pre-screen read 7 losses and 12 lost gains, every one a scoped type `pkg::t x` at such a site.
- ⛔ **THE POPULATION PRE-SCREEN TAKES A FILE LIST — `.3.39`'S SELECTOR RULE APPLIES TO IT** (`SV-CORPUS-GRAD.27`,
  measured): a line-anchored `import pkg::*` selector chose 1 454 files and missed every HEADER-form import
  `module x import pkg::*;` (178 files); three clean pre-screen rounds later the lanes' two-sided reading returned
  `moved_but_not_predicted=46` (all header-form, all gains) and ONE loss in a hidden file (slang `all.sv`, a
  randsequence production `main : first second;` — the coverpoint label's theft site under another name). Select on
  the construct's token over blanked text (`\bimport\s+ident\s*::\s*\*`), and read `moved_but_not_predicted` as
  the selector's own error count, never as noise.

### 1.5d The inline-alternation census — does a rule's return template reach INTO an inline group?
- **WHAT:** `python3 docs/tasks/artifacts/sv_corpus_grad/inline_alt_census/inline_alt_census.py <grammar.ebnf>` —
  for every rule carrying at least one return template, every inline alternation `( a | b … )` sitting inside a
  group (bare, `?`, `*`, `+`) of one of its alternatives, with the branch indices that a template of the rule
  would TYPE (`shadowed=[…]`). The `ENGINE-UNIVERSAL-SERVICES.96` shape, through SystemVerilog `1.0.256`: the group's
  branch N wore the enclosing rule's template N wherever one existed, so the shipped tree carried the host's template
  wrapped around the branch — `<invalid_sequence_access>` when that template named a `$n` the branch lacked. `--self-test` replays
  the seven tracked synthetics (`docs/tasks/artifacts/engine_universal_services/es96_inline_alt_template/`) and
  exits 7 when one does not fire.
- **WHEN:** before spelling `( … | … )` inside any rule that has a `->`; after editing one; and before believing
  a textual count of the class. ⛔ Measured `SV-CORPUS-GRAD.3.42`: the `.96` textual census read **3 sites in 3
  rules** (multi-alternative hosts only); this census read **16 sites in 12 rules** on the same grammar, because
  a ONE-template host shadows branch 0 (`foreach (this.arr[i])` emitted `scope: {name: {kind: "dot"}, scope:
  {kind: "this"}}`) and an UNANNOTATED alternative keeps the corrupted element in its raw envelope
  (`function void I.h();` emitted six `<invalid_sequence_access>` in an ACCEPTING file).
- ⛔ **SINCE `ENGINE-UNIVERSAL-SERVICES.189` (2026-12-23) no site takes a template.** Both backends give an inline group's
  alternative none of its rule's templates, only the default: `-> $1` for a single element, else its raw sequence. A site
  the census names is now a place to check that the raw sequence is the value the rule's `$n` wants. Measured on VHDL:
  `exit_statement := kw_exit (kw_when expression | identifier (kw_when expression)?)? semi -> {condition_or_label: $2}`
  gave `exit when v > 0;` the keyword and the condition as one list, `[[[], "when"], <the condition>]`, once the template
  no longer landed inside the group; the rule now has its own fields (`{loop_label, condition}`, VHDL `1.0.12`).
- **OUTPUT:** `INLINE-ALT-CENSUS: grammar=… annotated_rules_with_inline_alternation_sites=N exposed(…)=E` and one
  line per site (`EXPOSED` / `EXPOSED(raw-envelope)` / `unreferenced` / `no_template_at_branch_index`).
- ⚠️ **HONEST BOUND:** text-level triage on the `.ebnf`. It names the sites a template CAN type; whether a shadowed
  branch ever WINS a final tree is Protocol D (`--trace-rules` + `🏁`) and §1.5e's liveness census. Through `1.0.256` the
  fix at every site was the same one line: lift the group into a named, unannotated rule (`.3.41`'s
  `expression_chain_step`) — byte-identical on every non-shadowed branch, correct on the shadowed one (measured
  on the synthetics AND the shipped grammar). Since `.189` no lift is needed for the template's sake; an alternative
  that must give something other than its raw sequence becomes a named rule with its own template (an inline `->`
  inside a group is refused at load). ⛔ **Unless every branch of the group is dead by tie or
  store-gated** — then the helper cannot be WITNESSED deterministically (`.3.42`: `btf_method_scope` was witnessed
  at seeds 0 and 7 through a union entry's diverse pass and not at 42), and the answer is the closure
  discipline's: delete the dead forms and spell the live one (`hierarchical_btf_identifier`'s third alternative is
  `class_scope method_identifier`).

### 1.5e The AST identity sweep and the liveness census — did ANY accepted tree move, and which files make a rule commit?
- **WHAT:** two instruments under `docs/tasks/artifacts/sv_corpus_grad/inline_alt_lift/`:
  `ast_identity_sweep.py --a <probe A> --b <probe B> --profile P --files <list>` dumps every file's typed AST
  with BOTH binaries (§1.2, scratch files on the repo volume, deleted after hashing) and reports
  `AST-IDENTITY-SWEEP: … both_accepted=N identical=I ast_moved=M verdict_moved=V` plus every moved file;
  `liveness_census.py --probe <probe> --profile P --files <list> --rules r1,r2` runs §3.5's outcome dump per
  file and reports `LIVENESS-CENSUS: … r1:entered_files=…,committed_files=…` plus every file with
  `committed > 0` for each rule.
- **WHEN:** any grammar change that claims to be SHAPE-NEUTRAL (the sweep MEASURES it over the whole lane — pass
  every corpus row, not a candidate list), and any "is this rule DEAD on the corpus?" question (the census —
  `committed == 0` on every file IS dead; `committed > 0` is C3-B, a SUPERSET of final-tree membership, so the
  sweep is what decides whether the tree moved, per §3.5's operating rule). First use: `SV-CORPUS-GRAD.3.42`, the
  eight lifted scope rules over 16 335 files × two SV profiles.
- ⛔ **GREEN AND RED CONTROLS BEFORE THE READING**: `--a X --b X` must read `ast_moved=0`; the same binary under
  two profiles on a file with an edition discriminator must read `ast_moved` (both measured on the HEAD probe
  before the slice's build). A `timeout` / `nodump` / `malformed` row is COUNTED in the headline, never dropped.

### 1.5f The AST-field census — what does the corpus actually WRITE at one typed-AST slot?
- **WHAT:** `python3 docs/tasks/artifacts/sv_corpus_grad/ast_field_census/ast_field_census.py --probe <release probe>
  --profile P --files <list> --kind K --field a.b.c --out <tsv> [--fallback-regex RE]` dumps every file's typed AST
  with the probe (§1.2, scratch files on the repo volume, deleted after reading), selects every node whose `kind` is
  `K`, reads the dotted field off it and writes one TSV row per node with the field's compact JSON verbatim. Files the
  probe REJECTS (or times out on) have no tree: they are COUNTED, and with `--fallback-regex` scanned textually into
  rows tagged `regex` — never mixed with the parser's reading. A domain classifier reads the TSV and buckets the rows
  (first: `docs/tasks/artifacts/sv_corpus_grad/dpi_result_census/classify.py`, `DPI-RESULT-CLASSIFY:`, against IEEE
  1800-2017 §35.5.5; second: `…/directive_census/classify.py`, `DIRECTIVE-CLASSIFY:`, every compiler-directive line
  against the thirteen clause-22 syntax boxes, per edition — `SV-CORPUS-GRAD.3.39`; its `unclassified` bucket is what
  shows the regex or the classifier is short, and its `no_node` bucket is what shows the FILE LIST selected by text a
  file whose directives sit in a comment; third: `…/tf_body_census/classify.py`, `TF-BODY-CLASSIFY:`, every function /
  task BODY by the A.2.6 / A.2.7 alternative that produced it and whether the parser TYPED it or left the raw `Sequence`
  envelope — `SV-CORPUS-GRAD.3.44`, which read 2 211 of 3 411 bodies RAW on `sv_2017` and pre-registered the 1 060 files
  whose typed AST the release must move). ⭐ **A slot whose node carries no `kind` is selected by its KEY SET**:
  `--select-keys lifetime,body` (in place of `--kind`) selects every object whose keys are exactly those — the
  `function_declaration_sv_2017` / `task_declaration_sv_2017` return — so a census can read a slot the campaign typed
  without a discriminator (`.3.44`; `--select-keys dynamic_override,lifetime,body` for the `sv_2023` declarations).
- **WHEN:** before narrowing a grammar slot to what the LRM admits — "what does the corpus write there, and which
  accepting rows will move?" is answered by name, per file and line, before a byte is generated (`.3.43`: 1 298 DPI
  result slots over the 172 files carrying a DPI spec string, 24 illegal in four files, exactly two of them accepting
  → the pre-registered `pass → fail` set); and for any "does anything in the corpus use X at slot S?" question.
- **OUTPUT:** `AST-FIELD-CENSUS: kind=K field=F profile=P files=N accepted=A rejected=R timeout=T nodump=D nodes=M
  distinct=X fallback_rows=Y` + the TSV (`file status index value`). `--self-test` replays two synthetics (exit 7 on a
  miss); exit 2 on an empty list or a non-executable probe.
- ⛔ **THE CENSUS IS ONLY AS STRONG AS ITS FILE LIST** (§1.5c's rule): select with a token the construct cannot lack
  (the DPI spec string), then check the list against the rows already known by name. ⛔ A `regex` row sits in a file
  the parser already rejects and cannot move a verdict; it is in the count so the census is of the CORPUS, not of the
  parser's accepting half. ⛔ Read the classifier's `unclassified` rows before publishing a number — `.3.43`'s first run
  carried three from a name pattern that did not admit escaped identifiers.

### 1.5g The partial-typing census — is this rule TYPED, or is one of its alternatives?
- **WHAT:** `python3 docs/tasks/artifacts/sv_corpus_grad/tf_body_census/partial_typing_census.py <raw.json> [--list]`
  over the frontend's own `raw_ast` envelope (`ast_pipeline <grammar> --emit-raw-ast-json <raw.json>`, the reading
  the code generator consumes): for every rule with two or more top-level alternatives, which of them end in a
  return template. A rule typed on SOME alternatives is `PARTIAL`, and each of its untyped alternatives is bucketed by
  what it EMITS — `passthrough` (exactly one rule reference: the child's node passes through, the profile-split
  `_sv_only` helper pattern) or `RAW_ENVELOPE` (two or more elements: the positional `Sequence` envelope).
- **WHEN:** before believing any register that counts a rule as typed — the json-carrier row, the annotation
  inventory, the AST-shape contract all count a rule with ONE template as typed. ⛔ Measured `SV-CORPUS-GRAD.3.44`:
  `function_body_declaration` had carried a template on alternative 1 since SV-Slice-25 (release `1.0.25`) and none on
  the PORTED form `type f(ports); …` — the most common function in any corpus — so 2 211 of the 3 411 function / task
  bodies the parser wrote on `sv_2017` were raw envelopes in every register that said the rule was typed; the census
  read **40 PARTIAL rules (70 untyped alternatives, 25 of them raw envelopes)** on 1.0.217 and 38 / 64 / 19 after.
- **OUTPUT:** `PARTIAL-TYPING-CENSUS: grammar=… rules=N multi_alternative=M fully_typed=F untyped=U PARTIAL=P
  partial_untyped_alternatives=A passthrough=B RAW_ENVELOPE=C` and, with `--list`, one line per PARTIAL rule naming
  each untyped alternative's index and bucket. `--self-test` replays five synthetic rules (exit 7 on a miss).
- ⚠️ **HONEST BOUND:** a rule with NO template on any alternative is `untyped`, the campaign's ordinary backlog, not
  `PARTIAL`; and `passthrough` names the mechanism, not intent — a passed-through child may itself be raw. Which
  corpus files a `RAW_ENVELOPE` alternative moves when typed is §1.5f's question (`--select-keys` on the slot).

### 1.5h The raw-envelope census — what does the corpus WRITE at every alternative of a PARTIAL rule?
- **WHAT:** `python3 docs/tasks/artifacts/sv_corpus_grad/partial_typing_residue/raw_envelope_census.py --probe <release probe>
  --profile P --files <every lane row> --out <tsv> --prediction <movers.txt> [--jobs N]` — §1.5g names the alternatives the
  GRAMMAR leaves untyped; this reads the CORPUS through the release probe (every lane file's typed AST, §1.2, via
  `ast_field_census.py`'s shared `dump_tree`) and classifies every node of the eight `.3.45` rules by the alternative that
  produced it and whether the parser TYPED it or left the raw `Sequence` envelope, reading each node in its PARENT's context
  where the shape alone is ambiguous (the `.3.45` README tabulates every signature and why it needs the context it needs —
  e.g. a typed `clocking_event_sv_2017` `{kind: "expression", body}` is indistinguishable from `event_control_sv_2017`'s
  without the `event` / `clocking` key above it). A raw and a typed reading of one alternative are told apart by SHAPE, so
  the same classifier reads the HEAD census and the final-probe census and must agree row for row on the alternative.
- **WHEN:** before typing an alternative — "how often does this alternative fire in the corpus, and which accepting files
  will move?" — and after: `RAW=0` on every lane is the release's closing reading. First use: `SV-CORPUS-GRAD.3.45`, where it
  read 2 319 raw envelopes in 1 088 accepting files on `sv_2017` (873 of them the integer-atom block declaration
  `integer i;`, 542 the parenthesised clocking event, 524 the structure-keyed assignment pattern), and ZERO raw nettype rows
  — because IEEE 1800-2017 §6.6.7's alias form `nettype wTsum nettypeid2;` was not raw but SHADOWED: both alternatives
  succeed on the LRM's own example and the longest-match tie went to the data-type form (Protocol D, `selected branch 1/2`
  on both SV profiles), which the census reports as an `alias_shadowed` note instead and counts among the movers.
- **OUTPUT:** `RAW-ENVELOPE-CENSUS: profile=P files=N accepted=A rejected=R timeout=T nodump=D rows=M typed=X RAW=Y
  passthrough=Z unclassified=U alias_shadowed=S`, one `<rule>:alt<k>:<bucket> <count>` line per populated bucket, and
  `PREDICTION raw_files=… alias_shadowed_files=… movers=…` — the accepted files whose typed AST the release must move; every
  other accepted file must be byte-identical, which the §1.5e sweep is read against two-sidedly. `--self-test` replays nine
  synthetic trees (every raw alternative in its observed shape, the typed siblings, the post-release shapes, an event control
  OUTSIDE a clocking context that must NOT be counted, a RED control with no rows) and, with `--probe`, the nineteen
  reproducers (exit 7 on a miss).
- ⛔ **`unclassified=0` is part of the reading, not a formality**: a rendering none of the signatures admits is a defect in the
  classifier, and publishing a count over it is publishing a count of the classifier's blind spot. ⚠️ HONEST BOUND:
  `block_data_type`'s thirteen passthrough alternatives are one `other:passthrough` bucket; a `passthrough` names the
  mechanism, not intent (§1.5g).

### 1.5i The lookahead-slot audit — does a return template bind a LOOKAHEAD child?
- **WHAT:** `python3 scripts/lookahead_slot_audit.py [GRAMMAR...]` (default: the twelve space-separated-token grammars; `--self-test`
  first) — reads every annotated alternative's TOP-LEVEL element list against its template and reports the three shapes the engine can
  never bind usefully: `la_slot` (`$p` where child p is `!x` / `&x` / `!( … )` — it binds `[]`), `slice_child` (`$N::K*` whose K-th
  child of the repeated group is the guard, the separator the guard shifted, or past the arity) and `raw_guarded` (a guard-opened group
  bound raw, so the envelope carries the guard's `[]` beside every item). In the engine a lookahead IS a child (the interpreter's `/l`
  node path; the generated parser keeps a successful lookahead's pushes), so `!kw_type ident -> {name: $2}` and
  `( !( … ) comma item )* -> [$1, $2::3*]` are the correct spellings.
- **WHEN:** before annotating any rule that carries a guard, and whenever a guard is ADDED to an already-typed rule or group — the
  template's indices shift by one and nothing else will say so: the verdict does not move, the identity sweep compares a release with
  the one before, and the certificate reads reachability. It is the `LOOKAHEAD-SLOT-TEMPLATES` doctrine's instrument
  (`scripts/check_lookahead_slot_templates.sh`, every commit). First use `SV-CORPUS-GRAD.3.61` (2026-09-10): **10 findings on
  `1.0.229`** — the four `type_assignment*` templates (`{name: $1, value: $2}` behind `!kw_type`, so every `parameter type T = int`
  since `1.0.79` read `name: []`, `value: T` and lost the `int`), the two `.3.35` type lists (`::2*` took the guard's comma in place of
  every assignment after the first, since `1.0.210`), the three `.13c.2s` argument lists (`[$2::2*]` over `( comma !dot ( arg )? )*`
  filled `ordered_tail` with `[]`, since `1.0.191`) and the mixed string parameter port list's raw envelopes — 0 after.
- **OUTPUT:** `LOOKAHEAD-SLOT-AUDIT: grammars=N alternatives=A with_lookaheads=L findings=F` and one `✗ grammar:rule: kind …` line per
  finding; exit 0 clean, 1 findings, 2 a missing grammar, 7 a self-test miss. `--self-test` replays the three kinds and four clean
  controls (a guard COUNTED, a `::3*` slice, a trailing `&comma` inside a group, a plain list).
- ⛔ **HONEST BOUND:** textual — it reads the grammar's spelling, not the engine's child list, and its scope is a LIST: the bootstrap-chain
  grammars (`ebnf.ebnf`, `return_annotation.ebnf`, `semantic_annotation.ebnf`, `builtin_*.ebnf`) spell tokens as `'('` and break a
  sequence across lines, which this tokenizer reads as one element, so they are OUT of the default scope by measurement and an
  explicit run on them says so. The engine-side lint that reads the real child list (`--lint-grammar`) is routed by `.3.61`, not built.

### 1.5i-bis Asking a generated parser which clause it refused, and building the engine without the family parsers
- **`parseability_probe --read-refusal <grammar> <file> [--profile P]`** (`ENGINE-UNIVERSAL-SERVICES.123`, `SV-CORPUS-GRAD.13c.2v.23`): the second pass of a grammar with `@refusal` rules. It prints one line, `GRAMMAR-REFUSAL: grammar='…' code='…' rule='…' start=… end=… clause="…"`, or `GRAMMAR-REFUSAL: grammar='…' names nothing for this input`. It reports only the second pass: `--parse` gives the verdict. A grammar with no such rule always names nothing. The interpreter's line for a candidate grammar is `INTERPRET-REFUSAL:`.
- **`scripts/engine_mini_tree.sh`** (`setup [family ...]`, `build`, `test`, `parser`, `path`): the crate through symlinks, with its own `generated/` holding only the meta parsers and any family you name, and its own target directory. It builds `ast_pipeline` in about 40 s at about 3 GB and touches no pinned binary, so it can run beside a chain and beside other sessions. Measured: `build` 40.07 s, peak 3,056 MB; a `test` run on one family's parser, peak 4,400 MB. Tests that name another family's parser do not compile or pass there: use it for the engine and for one family, and leave the whole-tree verdict to the release chain.
- **A "before" reading with the same tool:** the script takes its root from its own path. So `git archive HEAD` the crate and `grammars/` into a scratch directory, copy in `rust/Cargo.lock`, the script, the guard and the meta parsers from `generated/`, run `setup`, link `docs` and `stimuli` to the real ones, then `build`, `parser <grammar>`, `test`. It took 188 s at 2,866 MB for the committed tree, and it emitted the committed parser's own digest. Delete the directory afterwards. Paths in messages differ by the scratch prefix, so compare with it removed.

### 1.5j The svpp corpus census — `SVPP-CORPUS-CENSUS:`, what does the GENERATED preprocessor parser refuse across the corpus?
- **WHAT:** `python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/census.py --probe <release probe>` runs
  `--parse systemverilog_preprocessor` (the GENERATED parser, never the interpreter) over every file of the SV raw lane's
  population (the path column of the gitignored `stimuli/sv/characterization/results.tsv`; absent ⇒ REFUSE, exit 2) and
  prints `SVPP-CORPUS-CENSUS: files=N fail=F pass=P unadjudicated=U stale_dispositions=S`; `census.md` classes every
  rejection by the backtick word opening the line that holds `furthest_position=` (a clause-22 directive, a text macro
  usage, or neither) and `rejections.tsv` lists each. `--before <probe>` adds the transitions and the AST identity of
  every file both binaries accept (`--parse-dump-ast`, byte for byte; `movers.tsv`). `--check-dispositions` refuses a
  rejection that `residual_dispositions.tsv` does not explain, or a disposition for a file now accepted. `--bank --probe
  <probe>` runs the clause-22 reproducer bank (`bank/MANIFEST.tsv`, ACCEPT and REJECT cases with their clauses;
  `SVPP-CORPUS-CENSUS-BANK: cases=… profiled=… failures=0`; a fifth manifest column names the PROFILE a case is read
  under, blank for the default) and needs no corpus. Since release `1.0.9` (`SV-CORPUS-GRAD.13c.2v.13`): `--profile P`
  selects the READING — the default is the grammar's `@default_profile` (IEEE 1800-2017); `sv_2023` reads the same
  population under 1800-2023; `verilog_2005` reads the v2005 lane's own (`results_v2005.tsv`) — each with its own
  `rejections_<P>.tsv`, `movers_<P>.tsv`, `census_<P>.md` and `residual_dispositions_<P>.tsv`. And the OVER-ACCEPTANCE
  half: every reading also selects the corpus's preprocessor-themed suite error tests by naming convention (`ERROR_TESTS`
  in the script) and prints `SVPP-CORPUS-CENSUS-ERROR-TESTS: profile=… selected=N refused=R accepted=A
  unadjudicated_accepts=U`; every accepted one needs a row in `error_test_dispositions.tsv` saying why accepting it is
  right (the error is the expansion stage's or SystemVerilog's), and `--check-dispositions` refuses one without.
- **WHEN:** every `systemverilog_preprocessor` release (its corpus reading; `SV-CORPUS-GRAD.13c.2v.2`), and any "why does
  the preprocessor parser refuse this file?" question at corpus scale. To prototype a grammar change BEFORE generating,
  drive the same population through §1.5b's `--interpret-parse` with two grammars and compare — the generated census then
  confirms it (on `1.0.8` the interpreter and the generated parser named identical rejection and mover sets).
- ⛔ A moved tree is a claim to explain: attribute each mover to one grammar delta (re-run the prototype one step back), as
  `1.0.8`'s 69 movers were (38 continuation, 31 string atom).
- ⛔ A census of refusals cannot see an over-acceptance (`docs/knowledge/a-census-of-refusals-cannot-see-an-over-acceptance.md`):
  `pass → fail = 0` compares two releases, never a release with the requirement — read the ERROR-TESTS headline too.

- **`--declared-deltas`** (release `1.0.11`, `declared_deltas.py`): `census.py --before` compares two binaries' trees byte for byte, so a release that deliberately adds carrier fields reads every accepted file as moved. With the flag, each tree is compared with the shape changes the release DECLARES removed (a named list in `declared_deltas.py`, per release): what remains is what the release did not declare. `shape_attribution.py --a OLD --b NEW --profile P --files LIST --out DIR` classes every file `same` / `both_refuse` / `end_layout` / `default_group`, and refuses any other class. `default_rows.py` (env `SHAPE_TMP`) compares every define's default atoms with the stage's reading of the same define.
- **`CLOSED-LOOP-STRESS:`** (release `1.0.11`, `closed_loop_stress.py [--count 4000] [--seeds 1,2,3,4] [--profile P]`): does the generator write text its own parser refuses? The closure gates ask at one pinned seed and about 700 samples, so a disagreement once in thousands of samples hides until a grammar edit moves the stream onto it. This runs the same filter (`--generate-stimuli --validate-parseability` at the full entry rule) over many more, and prints `furthest_position=` with the bytes either side of each refused sample. The generator reads the grammar file at run time, so a generation-only edit can be screened before a rebuild. Read a refused sample by its position; the shrunk sample (`` ` ``, `/*`) is a different failure. **What the samples reach** (`.13c.2v.40`, `.13c.2v.43`): the line also carries `branches_succeeded=S of T`, `dead_branches=D` (picked and never completed: the depth budget is too small for that alternative, so `refused=0` says nothing about it) and `untested_fallbacks=N` (a later alternative of an `@branch_policy: ordered` rule, picked only where an earlier one had failed; not a dead branch, no stop). A refused sample's position comes from `--probe`, by default the `parseability_probe` beside `--bin` (since svpp `1.0.25`: with a candidate's pipeline the fixed default re-parsed with the released parser and printed `furthest=-1`). `--max-depth N` sets the budget, `--require-no-dead-branch` makes `D > 0` an exit 1, `--reread --out DIR` re-reads a stored run's records by today's definition with no binary, `--self-test` runs 21 arms (`SV-CEREMONY-INSTRUMENTS` runs it on every commit). **Two companions** (`.13c.2v.44`, same directory): `target_drive.py --profile P` steers generation at every target of the engine's reach report under a profile and prints `SVPP-TARGET-DRIVE: … reachable_not_completed=N unreachable_but_completed=U … parser_rejections=X`; it shows the generator's reach equals the report's and that every steered sample parses, NOT that the parser read each construct (a branch is counted completed in helper probes too, and the steered samples hold no malformed directive). `malformed_directive_census.py --probe … --profile P --list FILES` counts the directive words the parser reads inside malformed-directive items (`SVPP-MALFORMED-DIRECTIVE-CENSUS: … directive_words_held=K of 15`): what no generated sample holds, the bank must. To ask whether a construct reached the PARSER, parse the samples and read the tree; a generator's branch count does not answer it.

### 1.5k The pairs differential — do the preprocessor grammar and the service's scanner close a list at the same byte?
- **WHAT:** 1800 §22.5.1's sentence on matched pairs is read twice in the SystemVerilog family: by the grammar's list and
  default rules, and by the preprocessing service's scanner (`scan_macro_invocation_arg_list`). Three things in
  `rust/src/families/systemverilog/expander/harness.rs` read both in one process, the grammar's rule through the parser's
  `speculate` on a fresh parser per string:
  - the standing test `the_grammar_and_the_scanner_close_a_list_at_the_same_byte`: every string of up to four or five
    characters over the pairs alphabet `( ) [ ] { } , a` and over the wide one (plus a quote, a backslash, a slash, a star,
    a space), as a one-line list, as a list that may cross lines, and as a formal's default; since svpp `1.0.20` also
    over the quotes alphabet `( ) " , a` up to seven characters (three quotation marks in a row are a triple-quoted
    string under 1800-2023 and two strings before it), each with a newline, and over `" \n )` up to nine;
    twenty-two runs and twenty written cases; it prints one `SVPP-PAIRS-DIFFERENTIAL:` line per run and fails on a
    string the two close at different bytes. For the one-line form the scanner is given the text up to its first line
    end: that is what the service gives it for a directive's parameter;
  - the instrument `pairs_census` (`--ignored`): the same reading for an alphabet and a length of the caller's
    (`PGEN_SVPP_PAIRS_FORM=one_line|lines|default`, `_PROFILE`, `_ALPHABET`, `_LEN`, `_BARE`); it prints
    `SVPP-PAIRS-CENSUS: … differ=N grammar_closes_scanner_does_not=… scanner_closes_grammar_does_not=…`, the differing
    strings by what they hold (a quote, a `/*`, a `//`, a backslash, pairs only) and the first three of each class;
  - the instrument `string_line_end_census` (`--ignored`, `PGEN_SVPP_PAIRS_LIST=<file list>`, `PGEN_SVPP_PAIRS_PROFILE`):
    over corpus files, every argument list as the scanner closed it through service `1.1.0` (a string ran across line
    ends) beside its end now (`SVPP-STRING-LINE-END-CENSUS: profile=… files=… sites=… moved=…`).
- **WHEN:** before any edit to a rule that reads a usage's actuals or a formal's default (`macro_argument_*`,
  `macro_default_*`, `macro_usage_arguments*`), and before any edit to the scanner. RED first on the tree as it is, then the
  edit. A new delimiter or lexeme in either reader goes into the alphabet before the edit, so that the test can see it.
- **HOW:** no probe build and no pinned binary moves (the mini tree, about 40 s):
  ```bash
  scripts/engine_mini_tree.sh setup systemverilog_preprocessor          # once; or `parser <grammar.ebnf>` for a candidate
  scripts/engine_mini_tree.sh test the_grammar_and_the_scanner_close_a_list_at_the_same_byte -- --nocapture
  PGEN_SVPP_PAIRS_FORM=lines PGEN_SVPP_PAIRS_PROFILE=sv_2017 PGEN_SVPP_PAIRS_ALPHABET='()[]{},a"\\/* \n' PGEN_SVPP_PAIRS_LEN=4 \
    scripts/engine_mini_tree.sh test pairs_census -- --ignored --nocapture
  ```
- **OUTPUT (measured 2026-11-12):** on svpp `1.0.18`'s parser the standing test reads `differ=3978` of 37,448 one-line
  lists and `differ=318` of 4,501 defaults over the pairs alphabet, every one `grammar_closes_scanner_does_not`; on
  `1.0.19`'s, `differ=0` in every run, 12.7 s for 189,401 strings in a debug build. On `1.0.20`'s (measured
  2026-11-13): 22 runs, 686,801 strings, `differ=0`, 35 s in a debug build.
- **A quote together with a line end is inside the standing test since svpp `1.0.20`.** Through `1.0.19` it was left
  out, because the scanner let a string cross a bare line end and the grammar did not (59 of 1,118,480 strings of up to
  five characters; `SV-CORPUS-GRAD.13c.2v.48`, ledger `SVPP-0038`, closed). A test must not need a defect in order to
  pass, so a difference that is open is left out and read by `pairs_census`, and it goes in the day it closes.
- ⛔ **Give each reader what the service gives it, and run the service's two readers as well.** The differential holds
  two functions together. The service is more than its scanner: its line discipline decides what the scanner is handed.
  The first candidate of `1.0.20` let a triple-quoted string cross a line inside a directive's parameter; the test read
  0, because it gave the scanner the whole text, and a written case pinned what the two functions printed. The older
  reader, which hands the scanner one line, refused the text the tree accepted. It was found by `replay_fixtures`
  (§1.5l) on eight written texts. After an edit here, run the written texts through both readers too, and take a
  written case's expected value from the clause, never from the two readers' output.
- ⚠️ The differential compares two readers with each other, not with the standard. Where they agree and are both wrong it
  reads 0. The written cases carry the standard's answer for each text; add one for every clause the alphabet cannot spell.

### 1.5l The copies' census and the two readers side by side — does the expander read what the grammar reads?
- **WHAT:** two readings in `rust/src/families/systemverilog/expander/harness.rs`, both in process on the mini tree.
  - **The copies' census.** The expander reads a conditional piece by piece (`conditions::read_items_once`) and chooses
    the next rule from the text ahead. That look repeats four facts of the grammar: what inline trivia is, where a
    keyword ends, that a trailing comment opens with `//`, how a line ends. The standing test
    `the_single_readings_copies_answer_as_the_grammar_does` asks the grammar's own rule, through the parser's
    `speculate`, at every such decision, and reads each text with the reader's other form (the pieces taken from the
    grammar) as well. It prints `SVPP-COPIES-CENSUS: … keyword=N keyword_differ=… tail=N tail_differ=… line_end=N
    line_end_differ=… forms_differ=… only_the_prediction_gave_up=… only_the_speculative_form_gave_up=…
    both_tiled_and_differ=…` and fails unless every difference is 0. Unit of the first three pairs: decisions. Of the
    last four: texts. `both_tiled_and_differ` is the one that would mean a wrong reading; `only_the_prediction_gave_up`
    means the grammar's whole reading took the text (correct, slower). The instrument `copies_census` (`--ignored`,
    `PGEN_SVPP_COPIES_LIST=<file list>`, `PGEN_SVPP_COPIES_PROFILE`) reads a file list the same way.
  - **The two readers side by side.** The instrument `replay_fixtures` (`--ignored`, `PGEN_SVPP_REPLAY_LIST`,
    `_PROFILE`, `_OUT`) runs the service's stage reader and tree reader on each listed file and writes one row per file:
    `same`, `same_refusal`, `differs:refusal` (both refuse, with different words), `differs:<outputs>`,
    `stage_refused`, `tree_refused`. A `stage_refused` or `tree_refused` row is a text one reader accepts and the other
    refuses. `PGEN_SVPP_REPLAY_PIECES=speculated` runs the tree's conditional reader in its other form.
  - **The service returns.** The standing test `the_service_returns_on_every_short_text` gives the service every string of
    up to four symbols over a character of two bytes, a quotation mark, a backtick, a slash, a star, a backslash, a line
    end, a letter and a parenthesis, as source text, as macro text and as an actual; and every string of up to three as a
    default, inside a macro string, after a paste, as a condition, as each directive's argument and in an ignored group.
    Both readers. The property is that the call comes back, accepted or refused. It prints `SVPP-SERVICE-RETURNS: …
    texts=N panics=…` per run and fails on a panic. The instrument `service_returns_census` (`--ignored --test-threads 1`,
    `PGEN_SVPP_RETURNS_ALPHABET` with the symbols separated by spaces, `_LEN`, `_PROFILE`) reads another alphabet and
    prints `SVPP-SERVICE-PANIC-SITE: <file>:<line> panics=…` for every source line a panic was raised at.
- **WHEN:** the census before any edit to `conditions.rs`'s reader or to the grammar's `inline_trivia`, `newline`,
  `conditional_tail` or a conditional keyword's token. The side-by-side reading after any edit to a rule or a scanner
  that decides where a list, a string or a directive ends: write the texts the edit is about, with their macros
  defined, and read every row.
- **HOW:**
  ```bash
  scripts/engine_mini_tree.sh test the_single_readings_copies_answer_as_the_grammar_does -- --nocapture
  PGEN_SVPP_COPIES_LIST=$PWD/list.txt PGEN_SVPP_COPIES_PROFILE=sv_2023 \
    scripts/engine_mini_tree.sh test copies_census -- --ignored --nocapture
  PGEN_SVPP_REPLAY_LIST=$PWD/texts.list PGEN_SVPP_REPLAY_PROFILE=sv_2023 PGEN_SVPP_REPLAY_OUT=$PWD/rows.tsv \
    scripts/engine_mini_tree.sh test replay_fixtures -- --ignored --nocapture
  ```
  The lists hold one path per line, absolute or relative to the repository root.
- **OUTPUT (measured 2026-11-13):** on svpp `1.0.19`'s reader the census read `keyword_differ=5053` of 130,701 decisions
  over 33,357 written and enumerated texts (a keyword followed by a character outside ASCII), `forms_differ=1474`, all
  of them `only_the_prediction_gave_up`; 0 on the 1,504 fixture texts and on a 12,308-file corpus sample. On
  `1.0.20`'s: every difference 0, 24 s in a debug build. The clock of the reader's two forms, and why the prediction
  stays: `docs/tasks/artifacts/svpp_expansion/once_reader_pieces/README.md`. The returns test (measured 2026-11-16): on
  service `1.1.1`'s scanners 7,200 of 29,524 texts panic under the stage reader and `sv_2017`; on `1.1.2`'s, 0 of 190,256
  in twelve runs, 30 s in a debug build.
- ⛔ **Every enumeration alphabet holds a character of more than one byte, and one enumeration drives the whole service.**
  Through 2026-11-16 the pairs differential and the stress were over ASCII and the copies' census drove one function; a
  panic on `x é y` sat in the released service for six weeks (`SV-CORPUS-GRAD.13c.2v.51`).
- ⚠️ The census compares the reader with the grammar, not with the standard. The enumerated texts are short; a decision
  the alphabet cannot spell needs a written edge in `COPIES_EDGES`.

### 1.5m The readers' differential — do the two readers and the grammar's tree read a short text alike?
- **WHAT:** three readers of one text in `rust/src/families/systemverilog/expander/harness.rs`, in process on the mini
  tree. `readers_differential` writes every string of up to N symbols of an alphabet as source text, as an object-like
  macro's text, as a function-like macro's text whose formal is `p`, and as an actual with a second usage on the next
  line, and reads each text four ways:
  - **the two readers:** the stage reader and the tree reader accept the same texts, expand them to the same text and
    refuse the others with the same code;
  - **the rendered text:** a define's macro text rendered from the tree's fragments and cut is the text the service's
    define reader keeps;
  - **the tokens:** the tree's fragments hold the tokens that a reference written from the standard's sentences
    (`reference_macro_tokens`: `` `" ``, `` `""" ``, `` `\`" ``, a paste, a backtick with its name) reads in the kept
    text;
  - **the substitution:** the function-like macro's expansion holds its actual once per use of the formal that the
    same reference counts.
  It prints `SVPP-READERS: profile=… strings_up_to=N texts=… both_accept=… both_refuse=… defines_read=… differences=…
  <class>=<texts> … | after_a_backslash=… <class>=<texts> …`. Unit: texts. The classes after the bar are the same
  classes over the texts that hold a backslash before something other than a line end (ledger `SVPP-0050`).
  - **The standing test** `the_two_readers_and_the_tree_read_every_short_text_alike` runs two alphabets at four
    symbols under `sv_2017` and `sv_2023`: the bytes a reader stumbles on, and the tokens of macro text as wholes. Eight
    classes are closed and must read 0: `a_reader_panics`, `the_readers_expand_to_two_texts`,
    `the_tree_accepts_and_the_stage_refuses`, `the_rendered_text_is_not_the_kept_text`, since svpp `1.0.23`
    `the_tree_calls_undefined_a_macro_the_stage_expands` (the default reader refuses a usage as one of an undefined
    macro where the older reader expands the text: the two read another name, or another extent, for a define),
    and since svpp `1.0.24` `the_tree_and_the_kept_text_hold_other_tokens`, `the_actual_is_substituted_elsewhere`
    (pinned open in one population, below) and `the_tree_and_the_text_as_written_hold_other_tokens`. The last is a
    second reference: the sentences of §22.5.1 and §5.9 read from the define AS WRITTEN, by no scanner and no joiner
    of this family, against the grammar's tree. The first reads the service's kept text with the marks the service
    gave it, so it no longer shares the service's blind spot for a line end.
    Every other class is pinned at
    its count with its ledger row; a count that moves, up or down, fails the test until the texts have been read.
    Since the second chain of svpp `1.0.21` it runs a third population under `sv_2023`, `lines`: a `` `" ``, then up to
    five of `//`, three quotation marks, a LINE END that no backslash precedes, `` `" ``, `/*` and `*/`. No earlier
    alphabet held such a line end beside a token. Its three classes of ledger `SVPP-0052` read 0 since svpp `1.0.24`
    (40, 8 and 3 of 37,324 texts through `1.0.23`). Since `1.0.24` it runs under `sv_2017` too, where the released
    source read 56 texts in a closed class (`SVPP-0058`), and there is a fourth population, `continued`: a quotation
    mark, a continuation, a `` `" `` and a formal, at up to seven symbols (87,380 texts per edition), which reaches a
    string literal continued over a line inside a macro string. Its class `the_actual_is_substituted_elsewhere` is
    closed since preprocessing service `1.1.7`: it read 80 and 79 texts through `1.1.6`, one shape (ledger `SVPP-0060`). That
    release moved 17 pins, all down: a define that leaves a macro string open is refused where it is read, by both
    readers with one code. A class is open where a row pins it and closed elsewhere.
  - **The property test** `a_defines_lines_do_not_depend_on_the_lines_after_it` puts one more define after every
    short define that parses alone, and requires the first define to keep its lines and the two to parse. It prints
    `SVPP-DEFINE-LINES: profile=… alphabet=… strings_up_to=N defines=… read_on=…` per population and profile. Unit:
    defines whose lines changed. It must read 0. The lines put after hold what closes something a define may have
    left open under some reading: three quotation marks and a `` `" ``; a `` `" ``; a `` `""" ``; a `*/` inside a
    string literal.
  - **The instrument** `readers_census` (`--ignored`; `PGEN_SVPP_READERS_ALPHABET` with the symbols separated by
    spaces, `\n` for a line end and `SP` for a space; `PGEN_SVPP_READERS_LEN`, default 3; `PGEN_SVPP_READERS_PROFILE`,
    default `sv_2023`; `PGEN_SVPP_READERS_HEAD`, a text before every string, so that five symbols reach a text of six;
    `PGEN_SVPP_READERS_ROWS`, the texts printed per class, default 6) reads another alphabet or length and prints the
    first texts of each class.
  - **The instrument** `readers_dump` (`--ignored`; the environment of `readers_census`; since svpp `1.0.24`) prints
    one `READING` line per text of a population: its form, the text, and what each reader makes of it. Run it on
    two builds and compare the lines. `readers_census` prints the texts on which the two readers differ; a text
    that both accepted and both now refuse is in none of its classes, before or after (svpp `1.0.24`: 601 texts of
    one population had a reading that moved, 12 of them in a class).
  - **The instrument** `readers_read` (`--ignored`; `PGEN_SVPP_READ_TEXTS` names a file with one text per line, `\n`
    for a line end and `\\` for a backslash; `PGEN_SVPP_READ_PROFILE`) prints one `SVPP-READING:` line per text and
    reader: what it expands to, or the code of its refusal.
  - **The test** `the_two_readers_judge_an_ignored_block_alike` (since `PGEN-SV-CORPUS-GRAD-0528`, ledger `SVPP-0065`)
    puts every short text of two alphabets (bytes up to four symbols, tokens up to three) in a block whose condition is
    false, as a line of text, as a define's text, inside a define's macro string and on the line a define's continuation
    carries (the last two since `PGEN-SV-CORPUS-GRAD-0531`), under `verilog_2005`, `sv_2017` and `sv_2023`, and counts the texts
    the two readers judge apart (one accepts, the other refuses). It prints `SVPP-IGNORED-BLOCK: profile=… alphabet=…
    texts=… <class>=<n>` and, per class, form and refusing code, a count with its first text (`by_code`). Nothing reads
    an ignored line after the reader, so the reader's verdict there is the verdict. Its counts are pinned; on svpp
    `1.0.25` the older reader passed 6,390 of 14,762 texts (bytes, `sv_2017`) that the default reader refuses; on svpp
    `1.0.26` with service `1.1.10`, of 29,524, the readers judge 11 apart under each 1800 edition and none under
    `verilog_2005` (a macro string whose line ends in two backslashes, leaf `.13c.2v.70`). The bundle
    `docs/tasks/artifacts/sv_corpus_grad/how_an_ignored_define_is_read/run.sh [probe] [profile]` reads its eleven
    witnesses with the parser alone and both readers. On svpp `1.0.27` with service `1.1.11` the readers judge every text
    alike under the three editions (`PGEN-SV-CORPUS-GRAD-0534`). The bundle
    `docs/tasks/artifacts/sv_corpus_grad/how_a_string_crosses_a_line_end/run.sh [probe] [profile]` reads fifteen texts on
    where a string literal, a macro string and the escaped quote end, by the edition, each a verdict of the preprocessor's
    own. To compare two builds text by text, run `readers_dump` (`--ignored`, `PGEN_SVPP_READERS_ALPHABET` / `_LEN` /
    `_PROFILE`) on each and diff the `READING` lines: the counts of `the_two_readers_and_the_tree_read_every_short_text_alike`
    are a projection of those lines, and a moved count is attributed by them before its pin moves.
- **WHEN:** after any edit to a scanner of `preprocessor.rs` that reads a quotation mark, a backtick, a comment opener
  or a backslash, to a line loop of either reader, or to a rule of the grammar's macro text. Before writing a leaf
  about what a text "should" expand to: write the text and read it with `readers_read` first.
- **HOW:**
  ```bash
  scripts/engine_mini_tree.sh test the_two_readers_and_the_tree_read_every_short_text_alike -- --nocapture
  PGEN_SVPP_READERS_ALPHABET='`" " // /* */ p SP \\n `\`" ``' PGEN_SVPP_READERS_LEN=5 PGEN_SVPP_READERS_PROFILE=sv_2023 \
    scripts/engine_mini_tree.sh test readers_census -- --ignored --nocapture
  PGEN_SVPP_READ_TEXTS=$PWD/texts.txt PGEN_SVPP_READ_PROFILE=sv_2017 \
    scripts/engine_mini_tree.sh test readers_read -- --ignored --nocapture
  ```
- **OUTPUT (measured 2026-11-16):** on release `1.0.20`'s source the standing test fails. With the tokens alphabet (44444 texts) it reads `the_tree_accepts_and_the_stage_refuses=27` under both editions (the stage reader took the lines after a usage for comment text, `SVPP-0045`), `the_readers_expand_to_two_texts=4` under `sv_2023` (a block comment's opener inside a macro string, `SVPP-0044`), `the_actual_is_substituted_elsewhere=56` under `sv_2017` and `28` under `sv_2023` (`SVPP-0047`, `SVPP-0048`), and `the_tree_and_the_kept_text_hold_other_tokens=174` and `212`. On release `1.0.21` the first three read 0 and the last reads `112` and `114`: the later lines of a string literal continued in macro text, which the tree reads as macro text (`SVPP-0049`, leaf `.13c.2v.54`). The four runs take 64 s in a debug build.
- **READ IT RIGHT:** `the_stage_accepts_and_the_tree_refuses` and `the_readers_refuse_with_two_codes` count texts the DEFAULT reader refuses: the older reader passes on text the lexical conventions refuse (an unclosed string literal, an unclosed block comment) and names another code where both refuse. No text the default reader accepts is among them. They are pinned so that a change shows, and they close when the older reader is retired (`SVPP-EXPANSION.9.3`). ⛔ "The older reader's own" was never a reading of the rows. Through svpp `1.0.22`, 16 texts per edition of the bytes population stood in the first class that were LEGAL and that the default reader refused (`SVPP-0055`: an escaped name before a continuation). The code of the tree's refusal told them apart, `E_SVPP_UNDEFINED_MACRO`, and nobody had tallied the class by it. Before calling a pinned class one reader's own, print every row (`PGEN_SVPP_READERS_ROWS=1000000`) and tally by the refusal's code; before predicting how a pin moves, diff the rows of the two builds. `the_actual_is_substituted_elsewhere` after a backslash is counted against §5.6.1's sentence (an escaped identifier is one token), which the corpus's own escaped names do not follow: it is the open question of `SVPP-0050`, not a count of wrong expansions. A text of four symbols is short: a shape that needs more (a macro string with a string literal inside and a formal in both) is read with `readers_census` at five or six symbols, or written out and read with `readers_read`.

### 1.5n The joined file — which generated sample makes a seed's file a text the parser refuses?
- **WHAT:** `docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/joined_sample_refusal.py`. The stress tool
  (`closed_loop_stress.py`) has the generator write a seed's samples and parse each one alone. The pipeline also
  writes them into one file, a line end after each (`seedN.json.txt`), and the svpp release chain reads that file as
  ONE text (`joined_samples_<profile>`, then the round trip). A joined file that is refused, where every sample was
  accepted alone, holds a sample whose reading changed because of the samples around it. The tool has the pipeline
  write the seed again with the samples one by one, finds the sample that holds the byte the refusal names, and
  removes samples before it while the probe still refuses what is left (delta debugging). It prints
  `JOINED-SAMPLE-REFUSAL: profile=… seed=… samples=… position=… sample=K alone=accepted|refused needs=[…]
  reduced_bytes=…` and writes `sample_K.txt`, each `needed_I.txt` and `reduced.txt` into a fresh directory.
- **WHEN:** a `joined_samples_<profile>` step or `round_trip_generated_<profile>` reads `refused` above 0. Before
  reading the grammar: the tool says which two texts to read.
- **HOW:**
  ```bash
  python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/joined_sample_refusal.py \
    --bin <scratch>/bin/debug/ast_pipeline --probe <scratch>/bin/release/parseability_probe \
    --grammar grammars/systemverilog_preprocessor.ebnf --profile sv_2023 --seed 7 \
    --joined <scratch>/stress_final_sv_2023/seed7.json.txt --out <a fresh directory>
  python3 docs/tasks/artifacts/sv_corpus_grad/svpp_corpus_census/joined_sample_refusal.py --self-test
  ```
- **OUTPUT (measured 2026-11-17, the second chain of svpp `1.0.21`, its own binaries and grammar):**
  `JOINED-SAMPLE-REFUSAL: profile=sv_2023 seed=7 samples=4000 position=340679 sample=1213 alone=accepted needs=[1207] reduced_bytes=5804`. One sample of the 4,000 before it was needed.
- **READ IT RIGHT:** the tool names the samples, not the cause. `reduced.txt` is long (5,804 bytes here) and most
  of it is beside the point. Cut it at the refusal's position, dump the tree of that part
  (`parseability_probe --parse-dump-ast-pretty`) and look for the item that took more lines than it does alone;
  then write the smallest text of the same shape by hand and read it with `readers_read` (§1.5m). In the measured
  case a `` `define `` of the needed sample ran on over six line ends into the refused one. ⛔ A fix that makes
  generation avoid the shape hides it: the parser's reading of a text must not depend on the lines after a line
  that is whole (`a_defines_lines_do_not_depend_on_the_lines_after_it`, §1.5m).

### 1.5p The corpus text comparison — does the service write the same text for every corpus file, and which lane rows will move?
- **WHAT:** `scripts/sv_corpus_text_same.py`. Two release builds of `ast_pipeline --preprocess systemverilog` (the released
  source's and the working tree's; `scripts/engine_mini_tree.sh build --release --bin ast_pipeline` in each tree) are each
  given every file of the SystemVerilog corpus with the pipeline lane's own flags. Each file is `same_text`,
  `same_refusal`, `refusal_message_differs`, `verdict_accepted_to_refused` (or the reverse),
  `text_differs_inside_block_comments_only` or `text_differs`. Against the lane's dump as it stands before the release
  it then names the rows the re-key will name: a verdict mover, and a POSITION mover (a row the parser refuses after the
  first byte that differs), in the table `sv_rekey_movers.py --declared-movers` reads (`<out>/predicted_movers.tsv`).
- **WHEN:** before `prep` of any release that changes the preprocessing service or the preprocessor grammar. It is the
  population proof of "no corpus text moves", and where text moves it writes the declared table.
- **THE SOURCE MAP TOO** (`--source-maps`, since svpp `1.0.23`): each build also writes its source map, and for every
  file with the same text and another map the tool reads, as the probe does, where the byte of the lane's refusal came
  from (`file:line:column`). A row whose origin differs is a predicted ORIGIN mover (`<out>/predicted_origin_movers.tsv`).
  The re-key counts it as a moved message (`--messages-may-move`), which names no row in advance: read the moved rows
  against that table after the chain. `origin_before_is_the_lanes=N of M` must read every row, or the tool reads a map
  otherwise than the probe.
- **HOW:**
  ```bash
  python3 scripts/sv_corpus_text_same.py --old <export of HEAD>/rust/target/engine_mini/tgt/release/ast_pipeline \
    --new rust/target/engine_mini/tgt/release/ast_pipeline --profile sv_2017 --out <a fresh directory>
  python3 scripts/sv_corpus_text_same.py --self-test
  ```
- **OUTPUT (measured 2026-11-17 on release `1.0.21`'s own two builds, against the lane's copy from before that release):**
  `CORPUS-TEXT-SAME: profile=sv_2017 files=16336 same_refusal=721 same_text=15400 text_differs_inside_block_comments_only=214 verdict_accepted_to_refused=1`,
  `MOVERS-PREDICTED: profile=sv_2017 texts_that_differ=214 of_those_refused_by_the_parser=142 position=3 verdict=1`: the four
  rows that release's chain declared, three of them only after its third run had stopped on them. About eleven minutes a profile.
  On release `1.0.22`'s two builds: `CORPUS-TEXT-SAME: profile=sv_2017 files=16336 same_refusal=722 same_text=15613 text_differs=1`,
  `MOVERS-PREDICTED: profile=sv_2017 texts_that_differ=1 of_those_refused_by_the_parser=1 position=0 verdict=0`: one text
  changed (a backslash the service wrote after cutting a comment), in a file the parser refuses earlier, so no row.
- **READ IT RIGHT:** a verdict row carries `?` or `pp_fail` for the lane's status after the release: the parser has not
  run, so read the file and write the two statuses. The prediction reads the text without the lane's library, as the
  preprocessor does. A row it does not name can still move if the PARSER's reading moves; the chain's sweeps read that.

### 1.5o The moved row — a re-key names a row; did the service's text move, or the parser's reading of it?
- **WHAT:** `scripts/sv_rekey_mover_text.py`, beside the comparator (`scripts/sv_rekey_movers.py compare`). The
  comparator names a row of a pipeline reading whose cells differ from the copy taken before the release. Where the
  verdict stands and the byte moved at which the parser refuses the expanded text (`furthest`), either the release
  wrote other text before that byte, or the parser reads the same text another way. The tool reads the row under
  the previous release's probe and under this release's, with the lane's own flags
  (`stimuli/sv/pipeline_context_args.sh`, the profile's library), writes both expanded texts into a fresh directory
  and prints one `REKEY-MOVER-TEXT:` line with a verdict: `the_text_is_the_same`,
  `text_moved_inside_block_comments_only` (every line that differs is the same without its block comments, the
  refusal's source line and column are the same, and the refusal moved by exactly the bytes the text before it
  lost) or `not_explained`.
- **WHEN:** a `movers_pipeline` step reads `undeclared` above 0 on a row whose two statuses are equal. Before
  reading the service's source: the tool says whether there is anything to read there.
- **HOW:**
  ```bash
  python3 scripts/sv_rekey_mover_text.py --old <previous release's scratch>/bin/release/parseability_probe \
    --new <scratch>/bin/release/parseability_probe --profile sv_2017 --suite opentitan \
    --file stimuli/sv/subs/opentitan/hw/dv/sv/tl_agent/tl_agent_pkg.sv --out <a fresh directory>
  python3 scripts/sv_rekey_mover_text.py --self-test
  python3 scripts/sv_rekey_movers.py compare <scratch> pipeline --declared-movers <table>   # reads; writes nothing
  ```
- **OUTPUT (measured 2026-11-17, the third chain of svpp `1.0.21`, against the probe of service `1.1.2`):**
  `REKEY-MOVER-TEXT: profile=sv_2017 file=stimuli/sv/subs/opentitan/hw/dv/sv/tl_agent/tl_agent_pkg.sv old_rc=1 new_rc=1 old_bytes=437200 new_bytes=437155 lines_that_differ=3 differing_inside_block_comments_only=3 refused_at_old=201933 refused_at_new=201923 moved_by=10 bytes_shorter_before_the_refusal=10 origin_same=yes verdict=text_moved_inside_block_comments_only`.
  The two other rows read the same verdict (moved by 15 and by 18); the same file under `sv_2023` reads
  `the_text_is_the_same`, since that edition drops a block comment when the macro is defined.
- **READ IT RIGHT:** a row the tool explains is a row to DECLARE, not to accept: add it to the release's table
  with its two equal statuses and `moved` in the column `position`, and the comparator holds it to that (the byte
  is the one cell that may differ). The table's paths are relative to the suite: the re-adjudication table keys
  its rows so, and a lane row is matched by its path's end. ⛔ The tool reads ONE row after the fact. Which rows
  a release will move this way is known before the chain: compare the service's text over the corpus before and
  after the change, and of the files whose text differs take the rows the parser refuses after the first byte
  that differs. For `1.0.21` that comparison counted 214 files whose text differs inside block comments, 142 of
  them refused by the parser, three after the first differing byte: the three rows the chain stopped on 4 h 27 min
  in. The comparison had been run and that last question not asked. It is a tracked tool that asks it since release
  `1.0.22` (§1.5p).

### 1.5q The refusal-message census — what does each parser SAY when it refuses?

- **`python3 scripts/parse_diagnostics_census.py all [--probe P] [--jobs N] [--only GRAMMAR]`** (`PARSE-DIAGNOSTICS.1`): every
  refused input on disk (the SystemVerilog pipeline lanes run as the lane runs them, the preprocessor census and bank, the VHDL
  corpus, the PCRE2 oracle) through the probe; one `DIAG-CENSUS:` line per population (what the message says: specific,
  mechanism, generic, limit, other; where it points: line and column, line, byte offset, none; named on request; the distance
  to a reference position) and `DIAG-STUCK:` lines (the ten most frequent stuck points). Outputs under
  `rust/target/parse_diagnostics_census/`, one TSV per population with each message. `self-test` checks the classifier.
- Use it before and after any change to a refusal message: a class that moves is the change's effect, printed.

### 1.6 The differential-equivalence gate — is the interpreter byte-identical to the generated parser?
- **WHAT:** `make -C rust SHELL=/bin/bash parse_harness_equivalence_gate` (module `rust/src/parse_harness_equivalence.rs`) — the certifying oracle for the interpreter (1.5). For each registered grammar it runs the interpreter AND the shipped generated parser over ONE deterministic stimuli corpus (seeds 0/7/42, bounded generation, large-stack workers) and asserts **byte-identical** verdict + typed AST. Report-first API (`evaluate_grammar_equivalence` collects divergences, never panics) + 3 enforcing gate tests. PARSE-HARNESS.5.
- **WHEN:** after ANY interpreter change (regression guard); to MEASURE whether the interpreter matches the generated parser on a grammar; to see WHICH input first diverges and WHERE the two ASTs differ (the divergence names the grammar + sample + byte offset). The scouting probes (`cargo test … parse_harness_equivalence::measurement -- --ignored --nocapture`) print the full per-grammar map + a regex-divergence minimizer.
- **HOW:**
  ```bash
  make -C rust SHELL=/bin/bash parse_harness_equivalence_gate
  # measurement / scouting (per-grammar CLEAN/DIVERGE + first divergence):
  cargo test --features "generated_parsers ebnf_dual_run" --lib \
    parse_harness_equivalence::measurement::measure_equivalence_across_registered_grammars -- --ignored --nocapture
  # isolate one grammar under a shell timeout (no-memo interpreter can be slow on deep samples):
  PGEN_PHEQ_ONLY=regex cargo test --features "generated_parsers ebnf_dual_run" --lib \
    parse_harness_equivalence::measurement::measure_equivalence_across_registered_grammars -- --ignored --nocapture
  ```
- **OUTPUT:** the gate tests pass/fail (`certified_grammars_are_byte_identical`, `deferred_grammars_are_still_divergent_or_promote_them`, `every_registered_grammar_is_classified_exactly_once`, `declared_comments_are_pinned`). CERTIFIED (byte-identical, **11**): json, semantic_annotation, rtl_frontend, vhdl, systemverilog (sv_2017), scratch, **regex** + **systemverilog_preprocessor** (promoted by `.5.1`, session #42), **ebnf** (promoted by `.5.2`, session #43), **return_annotation** (promoted by `.5.3`, session #44), **rtl_const_expr** (promoted by `.5.5`, session #45 — a CORPUS fix, not a fidelity fix: a curated-input corpus, since its ~16-level precedence cascade is un-generatable within the bounded ladder). DEFERRED: *(empty — all promoted; the ratchet stays wired for a future divergent grammar)*. EXCLUDED (oracle is not own-grammar codegen): builtin_return_annotation, builtin_semantic_annotation. The `.5.1` regex fidelity closure mirrored four codegen decisions in the interpreter — whitespace-sensitive layout policy / unresolved-reference built-ins (`builtin_any_char`/`builtin_ascii_char`) / `@transform` numeric coercion + the PCRE2 post-parse contract / `@profiles` dialect gating — general primitives that also closed svpp. The `.5.2` ebnf closure added a fifth: per-introducer **comment-arm suppression** — the interpreter's layout skippers gate the `#`/`//`/`/*` comment arms via codegen's OWN predicate (`comment_arm_suppression_for_grammar`), so a grammar that claims an introducer as a real token (ebnf's `block_comment := "/*" …`) is matched structurally, not skipped as trivia. The `.5.3` return_annotation closure added a sixth (a SHARED codegen fix, not interpreter-only): the `_pgen_lr_chain` `wrapper_specs` blob (the serialized per-alt `annotation_template`s of an LR-eliminated rule) was serialized from a non-deterministic std `HashMap` (`UnifiedReturnAST::Object`) — codegen froze one arbitrary order, the interpreter re-serialized a fresh non-deterministic order each load; a `serialize_with` SORTED serializer on `UnifiedReturnAST::Object.properties` canonicalizes every site (also closing a latent codegen non-determinism). The `.5.5` rtl_const_expr closure is NOT a fidelity fix but a CORPUS fix: the stimuli generator yields zero usable samples for its ~16-level precedence cascade within the bounded ladder (depths ≤28 fail `depth exceeded`, ~32 emits pathologically-huge expressions, ≥40 hang), so a general parser-agnostic **curated-input corpus** (`CURATED_CORPUS`, keyed by grammar name) gives the differential inputs — the generated parser still supplies the authoritative verdict+AST, so curated INPUTS carry no mirror risk; the interpreter is byte-identical over it (151 samples), confirming a corpus gap, not a divergence. Deep-stress scouting: `PGEN_PHEQ_ONLY=<g> … parse_harness_equivalence::measurement::probe_layout_deep_stress -- --ignored --nocapture` (ladder 6-30, 5 seeds; covers regex/svpp/ebnf); the `.5.3` byte-level scout is `probe_return_annotation_divergence`. Full map: book chapter *The Parse Harness* → *The differential-equivalence gate* + `docs/tasks/PARSE-HARNESS.md` §14/§15/§16/§17/§18.

### 1.7 The structural combinator suite — is the interpreter byte-identical PER COMBINATOR?
- **WHAT:** `make -C rust SHELL=/bin/bash parse_harness_combinator_gate` (module `rust/src/parse_harness_combinator_suite.rs`) — the per-combinator differential (PARSE-HARNESS.6.1). The `.5` gate (1.6) proves byte-identity only over constructs the SHIPPED grammars use; this suite proves it **per structural combinator** on **35 small synthetic isolating grammars** (one per construct the `.4` interpreter dispatches), each run through BOTH the interpreter (1.5) and the compile-and-run oracle (1.4) and asserted byte-identical (verdict + `furthest_position` + typed AST). This is the coverage that upgrades the claim from "trusted on the shipped grammars" to "trusted on ANY grammar built from PGEN's structural constructs" — the answer to the "which alternative wins on this synthetic input?" / A2.2/A2.3 linter-soundness question.
- **WHEN:** after ANY interpreter change (regression guard for the combinator surface); to prove/measure the interpreter on a *specific* structural combinator (choice under each `branch_policy`, `?`/`*`/`+` incl. zero-length guard, the four bounded forms `{N}`/`{N,M}`/`{N,}`/`{,M}`, lookahead `&`/`!`, sequence-backtrack, atom/regex-token, rule-ref, LR-eliminated, the three `@whitespace_sensitive` layout-policy shapes — insensitive default / `true` / `{ regex_tokens: true }`, WS-DIRECTIVE.2 — the two `@default_profile` shapes — permissive unspecified default / declared-default gate, DEFAULT-PROFILE.2 — and the two `@profile_alias` shapes — declared-spelling resolution / unknown-spelling pass-through, PROFILE-ALIAS.2, driven end-to-end via each case's `requested_profile`); to see the A2.2/A2.3 discrimination directly (longest_match accepts `a|ab` on `"ab"`, ordered rejects it — on both implementations, in agreement).
- **HOW:**
  ```bash
  make -C rust SHELL=/bin/bash parse_harness_combinator_gate
  # scouting: the full per-case, per-input interp-vs-oracle map
  cargo test --features "generated_parsers ebnf_dual_run" --lib \
    parse_harness_combinator_suite::measurement::measure_combinator_suite -- --ignored --nocapture
  ```
  ⛔ The `measure_direct_left_recursion_known_divergence` probe that used to live here is **retired**
  (`GRAMMAR-WELLFORMED.A2.5`): its subject is fixed, and direct LR is now certified by three
  first-class GATE cases instead of a print-only `--ignored` probe. See §1.7's honest bound.
- **OUTPUT:** 2 gate tests pass (`every_structural_combinator_is_byte_identical` — 39/39 CLEAN + the folded-in A2.2/A2.3 discrimination proof + the ENGINE-UNIVERSAL-SERVICES.8 declared-shape proof + the GRAMMAR-WELLFORMED.A2.5 direct-LR annotation-hoist proof; `combinator_coverage_is_complete`). Deterministic by construction (fixed grammars × curated inputs, no seeds); runs on a 512 MiB large-stack worker (the interpreter's logical recursion guard fires only past the 2 MiB default stack on the LR case). Bounded quantifiers `{N}`/`{N,M}`/`{N,}`/`{,M}` are covered first-class by the four `quant_bounded_*` cases since **BOUNDED-QUANT.1** closed the codegen half-wire (the canonical `parse_quantifier_bounds` decoder now also accepts the frontend's brace-stripped raw-AST spelling `"2,3"`; previously codegen aborted `Unknown quantifier` while stimuli generation accepted the same grammar — a generator⟷parser duality break). The grammar-level `@whitespace_sensitive` LAYOUT policy is covered first-class by the three `layout_*` cases since **WS-DIRECTIVE.2** replaced the grammar-NAME layout gate with the declarative directive (insensitive default / full `true` / granular `{ regex_tokens: true }` — so a whitespace-sensitive SYNTHETIC/scratch grammar is now expressible and probe-able). The grammar-level `@default_profile` DEFAULT-DIALECT policy is covered first-class by the `profile_unspecified_permissive`/`profile_default_gate` pair since **DEFAULT-PROFILE.2** replaced the regex→`pcre2` name literals with the declarative directive (no directive = permissive unspecified profile / directive = the declared default gates `@profiles` rules — so a profiled SYNTHETIC/scratch grammar can now declare its default and be probe-able). The grammar-level `@profile_alias` REQUEST-SPELLING policy is covered first-class by the `profile_alias_resolves`/`profile_alias_unknown_passthrough` pair since **PROFILE-ALIAS.2** replaced the engine alias tables (`parser_registry.rs` `"systemverilog"` arm + the global `main.rs` spelling table) with the declarative directive (a declared spelling resolves to its canonical profile / an undeclared spelling passes through un-coerced — driven end-to-end through each case's `requested_profile`, which both the interpreter and the compile-and-run oracle apply identically). The packrat memo × RUNTIME CYCLE-BREAKING composition is covered first-class by `recursion_guarded_memo_isolation` since **SV-CORPUS-GRAD.3.12**: an INDIRECT left-recursive cycle the LR eliminator does not rewrite, reaching one rule at the same position both from inside the cycle (guard-blocked) and from outside it (legal, longer match) — the shape in which a cycle-guard rejection cached under the stack-blind `(rule, position)` key refuses a valid parse. ⭐ The LR-eliminated rule's **declared AST** is covered first-class by `left_recursion_folded_ast` since **ENGINE-UNIVERSAL-SERVICES.8** — and it is the case that shows what byte-identity CANNOT prove: the pre-existing `left_recursion` case is annotation-free, so its typed AST is structural, and while every LR-eliminated rule in every grammar was publishing the eliminator's internal `_pgen_lr_chain` record instead of the author's shape, both implementations leaked identically and the suite stayed green. The new case declares object annotations on TWO distinct operators and the gate asserts the EXACT left-nested value against the declaration (plus the absence of any `_pgen_` marker), because agreement between two implementations of the same engine is not evidence either is right. ⭐ Bare DIRECT left-recursion (`A := A x | y`) stopped being an honest-bound and became a CERTIFIED combinator with **GRAMMAR-WELLFORMED.A2.5**: a pre-pass normalizes the inline-in-the-choice shape into the wrapper shape before planning, so the existing eliminator handles it and the old `furthest_position` divergence has no path left to occur. Three cases cover it — `direct_left_recursion` (agrees with the wrapper row input-for-input), `direct_left_recursion_multi_alt` (each alternative gets its own wrapper with its own `$N`), and `direct_left_recursion_folded_ast` (annotations SURVIVE the hoist — the `select_expression` shape, asserted exact against the declaration). ⛔ Honest bound (no silent caps): the retired probe those cases replaced had been unable to measure its oracle half since `QUANT-PLUS-ITER.2` made `@entry: true` mandatory — its grammar declared none, so codegen refused it and the probe printed the error instead of failing. It is `--ignored` and print-only, so nothing reported it; its stale numbers were still quoted here, in the book and in its own docstring. The class is tracked in `LANG-CAPABILITY-AUDIT.10.16`. Full map: book chapter *The Parse Harness* → *The structural combinator suite* + `docs/tasks/PARSE-HARNESS.md` §20 + `docs/tasks/BOUNDED-QUANT.md` + `docs/tasks/WS-DIRECTIVE.md` + `docs/tasks/DEFAULT-PROFILE.md` + `docs/tasks/PROFILE-ALIAS.md`.

### 1.8 The semantic-directive orchestration suite — is the interpreter byte-identical on the STORE-GATED surface?
- **WHAT:** `make -C rust SHELL=/bin/bash parse_harness_semantic_gate` (module `rust/src/parse_harness_semantic_suite.rs`) — the `.6.1` sibling for the **semantic-directive orchestration** surface (PARSE-HARNESS.6.2): **44 isolating grammars**, one or more per store-gated construct — `@predicate` gates in every phase (`pre`/`branch`/`post`, hit AND miss, plus **`final`** — the FINAL-PHASE-PREDICATE.2 whole-input deferred-obligation gate: a legal forward reference ACCEPTs, an undefined reference REJECTs at parse completion, and a losing tournament branch's obligation is rolled back; plus **the FINAL-PHASE-PREDICATE.3 multi-branch shaped-key case** — a `phase: final` shaped-key `$ref` on an `Or` rule under the DEFAULT `view: raw` resolves via the other-view fallback), `@emit_fact` + the full builtin query vocabulary (`has_fact`/`lacks_fact`/`fact_attribute_equals`/`fact_count_at_least`/`fact_number_at_least`/`fact_number_from_here_at_least`/`has_fact_in_current_scope`/`current_scope_is`), the scope tree (`@open_scope`/`@close_scope`), **`visibility: lexical` on a `@fact_kind:`** (`ENGINE-UNIVERSAL-SERVICES.89` — the existence family confined to the OPEN scopes: a closed region's fact and a sibling region's fact both REJECT where the store-wide default accepts), C3-B tournament rollback (a successful-but-losing branch's emissions must not persist), zero-length-success emission, `$reference` resolution (named raw-tree walk / shaped view / `.len` / the positional-`$N` hard-error parity / **positional `$N` under a `->` transform** — RAWCAP-TRANSFORM-PATH.2, raw captured before the transform for a positional raw-view predicate), the `value_compare` rule-span constraint (six ops + backtrack + under-transform), branch-start inline actions (INLINE-ACTIONS.2), library no-op parity, and **memoization × store** composition (gates re-evaluate fresh on memo hits; the memo is TAINT-GATED with write-epoch VALIDATION since MEMO-STORE-SOUNDNESS.2 — a store-consulting body's outcome is epoch-stamped, replayable only while the store is unchanged, evicted after any store write; all pinned) — each run through BOTH the interpreter (1.5) and the compile-and-run oracle (1.4), asserted **byte-identical** (verdict + `furthest_position` + typed AST). Landing the suite also landed the interpreter's semantic-orchestration mirror + split memo, closing the §13.4/§3.4 honest bound.
- **WHEN:** after ANY interpreter or semantic-runtime orchestration change (regression guard); to prove/measure a *specific* store-gated construct in isolation; to consult the pinned grammar-author facts (unquoted predicate-arg identifiers; inline branch predicates flatten rule-wide; positional `$N` never resolves in directive payloads; the memo is taint-gated with write-epoch validation (stale store-dependent entries never replay)).
- **HOW:**
  ```bash
  make -C rust SHELL=/bin/bash parse_harness_semantic_gate
  # scouting: the full per-construct, per-input interp-vs-oracle map
  cargo test --features "generated_parsers ebnf_dual_run" --lib \
    parse_harness_semantic_suite::measurement::measure_semantic_suite -- --ignored --nocapture
  ```
- **OUTPUT:** 2 gate tests pass (`every_semantic_construct_is_byte_identical` — 38/38 CLEAN; `semantic_construct_coverage_is_complete`). Deterministic by construction (fixed grammars × curated inputs). Honest bounds (§21.3): bootstrap facts + real library I/O are registry-owned (out of harness scope); no coverage lane. Full map: book chapter *The Parse Harness* → *The semantic-directive orchestration suite* + `docs/tasks/PARSE-HARNESS.md` §21.

### 1.9 The frontend⟷meta-parser ENVELOPE differential — does `ebnf.ebnf` read a grammar the SAME WAY the hand-written frontend does?
- **WHAT:** `make -C rust SHELL=/bin/bash ebnf_frontend_dual_run_gate` (module `rust/src/ebnf_envelope_differential.rs`, driver `ebnf_dual_run_diff --envelope-differential`) — the OUTPUT-level comparison between the two EBNF frontends. **Arm 1** is the hand-written Rust frontend (`pgen::ebnf_frontend`), which emits the flat `raw_ast` token envelope; **arm 2** is the parser GENERATED from `grammars/ebnf.ebnf`, whose return annotations shape a tree. The module projects arm 2 into arm 1's 14-kind envelope vocabulary and diffs them **token by token**, classifying every position as match / payload-divergence / kind-divergence. The text of a return template is compared too: both arms keep it as text since 2026-12-16, with comments taken out of it by one shared function. Both arms run in ONE process from one input read, so the two sides can never be compared across stale artifacts. LANG-CAPABILITY-AUDIT.10.6 part 2.
- **WHEN:** ⛔ whenever the question is *"can `ebnf.ebnf` REPLACE the hand-written frontend?"*, or *"does the meta-parser understand this construct the way the frontend does?"*. **A parse verdict cannot answer either** — that is the whole point of this instrument. Reach for it after ANY `grammars/ebnf.ebnf` change; after any `ebnf_frontend.rs` change; and when a grammar behaves differently depending on which frontend read it. Also the right tool to SIZE a meta-grammar defect before fixing it: it names the rule, the token index and both arms' values.
- **HOW:**
  ```bash
  make -C rust SHELL=/bin/bash ebnf_frontend_dual_run_gate      # strict, every grammar file under grammars/, no difference allowed
  make -C rust SHELL=/bin/bash ebnf_frontend_dual_run_diff      # report-only

  # one grammar, straight to the located divergence list:
  cd rust && cargo build --features ebnf_dual_run --bin ebnf_dual_run_diff
  ./target/debug/ebnf_dual_run_diff --input ../grammars/<g>.ebnf \
      --output /tmp/report.json --envelope-differential /tmp/envelope.json
  python3 -c "import json;d=json.load(open('/tmp/envelope.json'))['envelope_differential'];
  print(d['is_envelope_equivalent'], d['tokens_compared'], d['divergence_total']);
  [print(x) for x in d['divergences'][:10]]"

  # arm 2's raw typed AST, when you need to see the shape yourself:
  ./target/debug/ebnf_dual_run_diff --input ../grammars/<g>.ebnf \
      --output /tmp/r.json --emit-ast-json /tmp/arm2.json
  ```
- ⛔⛔ **A BARE `--input … --output …` RUNS ARM 1 ONLY AND EXITS 0 — it does NOT compare the two
  frontends** (`LANG-CAPABILITY-AUDIT.10.6a`, measured). Arm 2 runs only when you pass
  `--envelope-differential` (what the gate and the recipes above use) or `--emit-ast-json`. On a
  grammar the hand-written frontend accepts and the generated meta-parser rejects, the three
  invocations give `rc=0 (silent)` / `rc=1` / `rc=1` respectively. ⇒ **never read a bare run's `rc=0`
  as "both frontends agree"** — it is one arm reporting success. This cost real time in session #221:
  a probe harness omitted the flag and printed three green rows where two were rejections. Same shape
  as the under-featured-`ast_pipeline` trap in 1.4 — an incomplete invocation yields a clean-looking
  result, in the passing direction, with nothing on stdout to notice.
- **OUTPUT:** a per-grammar report — `is_envelope_equivalent`, `tokens_compared`, `token_matches`, `payload_divergences`, `kind_divergences`, `tokens_unverified`, `divergence_total`, `unmapped_arm2_constructs`, `unresolved_include_directives`, and a located `divergences` list (rule name + token index + both arms' tokens, capped at 40 with the uncapped total alongside). On 2026-12-16: 15 grammar files, the included files composed in, every one equivalent, 0 divergences, 0 unmapped constructs.
- ⭐ **GROUND TRUTH — it refuses rather than guesses.** Every run first executes a **positive** control (a synthetic grammar that must project identically — 27/27 positions) and a **negative** control (a planted mutation the differ must catch exactly once, at exactly that index). A positive miss means the PROJECTION is broken; a negative miss means the DIFFER is blind. Either aborts before a number is published.
- ⭐⭐ **`PGEN_ENVELOPE_DUMP_ALL=1` LIFTS THE 40-ROW DIVERGENCE CAP — reach for it the moment you need
  to know WHICH divergence, not how many** (`SV-CORPUS-GRAD.13c.2i`). The report caps `divergences`
  at 40 and carries the uncapped `divergence_total` alongside, which the source calls *"truncation is
  always visible"* — ⛔ **and visible is not diagnosable.** Measured: with the gate RED on
  `systemverilog` at `151 > ceiling 150`, a set-diff of the ceiling-era report against today's came
  back **empty on both sides** — same first 40 rows, extra row past the cap — so the instrument could
  count the defect and never name it. With the cap lifted, one command names it
  (`use_clause_param_override_sv_only`, `arm1=semantic_annotation_inline` vs
  `arm2=semantic_annotation`). Same failure the lint's per-class cap had before `PGEN_LINT_DUMP_ALL`
  (5.1), which is why the variable is named after it.
  ```bash
  PGEN_ENVELOPE_DUMP_ALL=1 ./target/debug/ebnf_dual_run_diff --input ../grammars/<g>.ebnf \
      --output /tmp/r.json --envelope-differential /tmp/envelope.json
  ```
  ⭐ It is a REPORTING knob and that is asserted, not assumed: `divergence_total`, `tokens_compared`,
  `token_matches` and `kind_divergences` are byte-identical with it set and unset (bank
  `docs/tasks/artifacts/sv_corpus_grad/es13c2i_envelope_cap/probe.sh`, **11/11**, four identity arms).
  `0` and empty mean OFF, so it cannot be enabled by accident.
- **What it does not say:** the three `*_lrm_extracted.ebnf` files are outside it (they are in the notation of the IEEE standards; both arms refuse them). A token after a rule's first KIND divergence is counted `tokens_unverified`: never as agreement, never as disagreement.
- **The gate allows no difference.** From July to December 2026 it held one ceiling per grammar (2 to 1,399 rows); they went with the causes (`LANG-CAPABILITY-AUDIT.10.13`, `.10.14`, `.10.17`, `.10.19` to `.10.21`). A red row now is a new defect in one of the two readers: name it with the report, repair it. The generator itself asks the meta-grammar on every grammar it loads and refuses what that parser refuses; `PGEN_EBNF_FRONTEND_REQUIRE_GENERATED_VERIFY=0` makes that a warning, for the one step that reads a newer `ebnf.ebnf` with an older `generated/ebnf.rs` (`make -C rust reseed_ebnf` sets it). Book: *The Gate Flow* §7.9.

---

### 1.10 The ENGINE-NEUTRALITY census — does the engine know a language's name?
- **WHAT:** `scripts/check_engine_neutrality.sh` (the standing gate, doctrine `ENGINE-NEUTRALITY`) and
  its `--census` mode (the instrument). The forbidden vocabulary is DERIVED on every run from
  `grammars/*.ebnf` classed by `rust/test_data/grammar_quality/engine_neutrality_register_v0.json` as
  `language` or `meta` — a language grammar's name, its `@profiles` values, its `kw_*_<hash>` tokens and
  its multi-word rule names, minus every name a meta grammar (the EBNF meta-grammar, the annotation
  languages, the example grammars) defines. Every `rust/src` source the register does not class as a
  per-family component (classed BY PATH since `.113`: `rust/src/families/<name>.rs` and everything under
  `rust/src/families/<name>/` is that family's — the SystemVerilog preprocessor lives there), the registry,
  the embedding API, an operator binary or a harness is the ENGINE,
  and it may carry none of that vocabulary in PRODUCTION code (`#[cfg(test)]` / `mod tests` and comments
  are exempt: fixtures and prose, not behaviour). The non-engine classes sit under per-file ceilings that
  only FALL, each non-zero one naming the leaf that owes its zero. `ENGINE-UNIVERSAL-SERVICES.4`.
- **WHEN:** ⛔ before ANY edit under `rust/src` that names a grammar, a profile, a keyword or a rule —
  a help string, an example, an enum, a match arm, a flag. And the first thing to read when asking
  *"is this fact the engine's to know, or the grammar's?"*: a hit in the engine means the fact belongs
  in the EBNF or in a per-family component.
- **WHY IT EXISTS:** the director's 2026-09-28 order — the boundary that opened
  `ENGINE-UNIVERSAL-SERVICES` had been violated silently because nothing read for it: on `7ac640e94`
  the engine's behaviour was neutral and its example text was not (six tokens in three universal help
  / lint strings), the embedding API typed a family's profiles by hand and the SystemVerilog
  preprocessor lived inside the engine crate. Every doctrine was green.
- **HOW:**
  ```bash
  bash scripts/check_engine_neutrality.sh              # the gate: self-test first, then the tree, ~1 s
  bash scripts/check_engine_neutrality.sh --census     # every hit by class / position / kind
  bash scripts/check_engine_neutrality.sh --self-test  # the thirteen arms alone
  bash scripts/check_engine_neutrality.sh --rebaseline # promote a FALL of a classed file's ceiling
  ./rust/target/debug/ast_pipeline INPUT --preprocess <family> --list-stage-options   # a family's preprocessing stage, declared beside the family (`.113`)
  ```
- **OUTPUT / READ:** `engine-neutrality: OK (engine: 0 language tokens in production code over N files; …)`
  is the only green; `ENGINE source <file>:<line> names the <kind> <token> of a language grammar in
  production code` is a breach (move the fact, never allow-list it — the allow-list is empty by
  design); `<file> ROSE a → b` is a classed file that gained language knowledge it had been shedding;
  `engine-neutrality census: families=… profiles=[…] rules=… files=…` heads the census, followed by
  the per-(class, position, kind) counts. A `--rebaseline` that would RAISE a ceiling is refused.
- **ROUTING:** a breach in a `per-family` / `registry` / `api` / `bin` / `harness` file is that class's
  ceiling, owned by the leaf on its register row (`.112` the embedding API, `.113` the preprocessor); a
  breach in an unclassed file is the engine's and is fixed in the commit that made it.

## 2. Trace — watch the parser explain itself (`parseability_probe`)

### 2.1 Trace verbosity
- **WHAT:** five additive levels — `none` < `low` (🧭 errors/backtracks) < `medium` (🧩 success exits) < `high` (🔎 branch dispatch + **predicate verdicts**) < `debug` (🧠 + predicate mechanism / resolved args).
- **WHEN:** you need to see what the parser *did*. Start at `high` for predicate/branch questions; `debug` when `high` isn't enough.
- **HOW:**
  ```bash
  PGEN_TRACE_VERBOSITY=high ./rust/target/release/parseability_probe --parse systemverilog f.sv --profile sv_2017 --trace
  ```
  `--trace` alone implies `debug`. The `[file:position]` in each line is the **input byte position**, not a source line.
- **⚠️ VOLUME:** full trace on a real input is hundreds of MB — almost always scope it with `--trace-rules` (2.2).
- **⚠️⚠️ ROUTING — TRACING CHANGES WHICH ENGINE RUNS (`QUANT-PLUS-ITER.3`, measured).** Every
  generated parser computes, at the top of `parse()`:
  ```rust
  self.bare_parse = !self.coverage_enabled && !self.logger_enabled
      && !self.counters_observed.get()
      && !crate::ast_pipeline::report_memo_stats_enabled();
  ```
  so **enabling a trace makes `logger_enabled` true and routes the parse off the fused `cascade_*`
  graph onto the PROTOCOL graph** — the same observability-twin routing already documented for
  memo-stats (3.3) and the counter dumps (3.4/3.5), but far easier to forget because tracing feels
  passive. ⇒ **a traced run is not necessarily the run that produced the untraced verdict.** The two
  graphs are held byte-identical by the equivalence/AST oracles (1.6), so this is a *reasoning*
  hazard, not a known correctness difference — but when you are chasing a verdict, say which graph
  you observed. Cost this trap real time in session #211.

### 2.2 `--trace-rules R1,R2,…`
- **WHAT:** activate trace ONLY inside the call-tree of the listed rules (100–1000× volume reduction). Implies `--trace`.
- **WHEN:** you already suspect a rule (e.g. from the dashboard, 3.1) and want just its story.
- **HOW:**
  ```bash
  PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe \
    --parse systemverilog f.sv --profile sv_2017 --trace-rules known_unscoped_covergroup_type_identifier
  ```
- **OUTPUT:** trace lines only within those rules' subtrees. Add `--trace-log-file dbg.log` to capture; strip ANSI with `sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g'`.
- **⚠️ TRACE THE PARENT, NOT ONLY THE SUSPECT (`SV-CORPUS-GRAD.3.11`, measured).** The filter selects a
  rule's **call-tree**, so a rule's own outcome line is emitted in the frame that CALLED it — naming a
  leaf rule alone can print **nothing at all even while that rule is succeeding**. Measured on
  `module m; logic clk,a,s,b; sequence r; @(posedge clk) a ##1 s ##1 b; endsequence endmodule`:
  `--trace-rules time_literal` → **0** `Rule 'time_literal' successfully parsed` lines;
  `--trace-rules cycle_delay_range` (its caller) → **1**, and that line is the whole root cause.
  ⇒ an empty trace is **NOT** evidence a rule is unreached. Always add the suspected caller(s) —
  or confirm reach first with `--dump-rule-entry-counts-json` (3.4), which is call-site-independent.

### 2.3 `--trace-log-file [FILE]`
- **WHAT:** route trace to a file (default `trace.log`). **WHEN:** large traces you want to grep. **HOW:** append `--trace-log-file dbg.log` to any `--trace`/`--trace-rules` run.

### 2.4 Predicate self-explaining trace
- **WHAT:** at `high`/`debug`, every `@predicate` evaluation emits a verdict (`🛡️ PASSED/REJECTED/INAPPLICABLE`) and, on rejection, the resolved args and the `🚫 Rule '…' rejected by post predicate '…'` line.
- **WHEN:** a parser rejects valid input and you suspect a semantic gate (`has_fact`/`fact_attribute_equals`/`lacks_fact`/…). **This is Step 2 of the `UNKNOWN` protocol.**
- **HOW:** run 2.2 scoped to the suspect rule and grep:
  ```bash
  ... --trace-rules <rule> 2>&1 | grep -iE "🚫|🛡️|has_fact|fact_attribute|NEGATIVE"
  ```
- **OUTPUT (example):**
  ```
  🚫 Rule 'known_unscoped_covergroup_type_identifier' rejected by post predicate
     'fact_attribute_equals [type_name, "\foo", declaration_family, covergroup]'
     ↪ NEGATIVE: 3 facts of kind 'type_name' exist (none matched name "\foo")
  ```
  → the use-site identifier was never declared with the required fact.

---

## 3. Performance, stuck parses, error locus

### 3.1 `--dump-rule-call-counts [N]` (+ `--dump-rule-call-counts-exclude`)
- **WHAT:** live top-N per-rule call-count dashboard (refreshes 250 ms in place); keeps refreshing until a timeout kills the process, so you see the last snapshot.
- **WHEN:** a parse hangs / is slow and you don't yet know which rules dominate; to confirm "is the recursion in `expression`?".
- **HOW:**
  ```bash
  timeout 30 ./rust/target/release/parseability_probe --parse systemverilog f.sv --profile sv_2017 \
    --dump-rule-call-counts 20 --dump-rule-call-counts-exclude "trivia,identifier,lparen,rparen,comma,dot"
  ```
- **OUTPUT:** a live table of rule → call count, exclusion applied before the top-N so noise (`trivia`…) doesn't eat slots.

### 3.2 Furthest-position error diagnostic (always on, EVERY family)
- **WHAT:** every parse-failure error is augmented with `furthest_position` — the deepest byte any branch reached (even backtracked), which is where the real defect lives (the surface position is often megabytes shallower).
- **WHEN:** any "did not consume full input at position N" — map `furthest_position` to a line instead of bisecting.
- **HOW:**
  ```bash
  ./rust/target/release/parseability_probe --parse systemverilog f.sv --profile sv_2017 2>&1 | tail -1
  # → Parser did not consume full input at position 113637 [furthest_position=643297, +529660 bytes deeper]
  F=643297; L=$(head -c "$F" f.sv | wc -l); sed -n "$((L-3)),$((L+3))p" f.sv
  ```
- ⭐ **"ALWAYS ON" IS TRUE SINCE `CORPUS-GRAD-ALL.2.0` — AND WAS FALSE WHEN THIS SECTION FIRST CLAIMED IT.**
  The augmentation was born as an inline `map_err` block in the SystemVerilog detail path
  (`SV-EXH-PROOF.3.3.4.b.6.2.25`) and hand-copied ONCE to `scratch`. Because it was a copied code
  block and not a shared function, it reached **2 of the 12** own-parser detail paths in
  `rust/src/parser_registry.rs` — not even uniformly within SV, since the `--library-in-dir` variant
  lacked it — while this catalog described it as universal. ⛔ **The cost was not theoretical:** on a
  flat item-list entry (`vhdl_file := design_unit*`, `json_file`, `grammar_file`, …) the surface
  position is only where the item list gave up, so every VHDL corpus rejection reported the START of
  the failing design unit. Measured on one OSVVM file: surface `1651` = `package … is` (names nothing)
  vs `furthest_position=3852` = `AxiBus : view … of … ;`, the actual unsupported VHDL-2019 construct —
  **+2 201 bytes, 58 source lines.** Stuck-point CLUSTERING of a corpus population
  (`stimuli/sv/cluster_rejects_valid.py` — **family-neutral despite its `sv/` home**, see below)
  keys on this bracket, so without it a 9 689-file rejection population collapses into two useless
  clusters. It is now ONE shared helper
  (`augment_error_with_furthest_position`) called by all 12, so a new family inherits it by
  construction. **Honest exclusion, by design:** `builtin_semantic_annotation` parses via the
  bootstrap `UnifiedSemanticAST::parse_bootstrap` and owns no parser object, so it has no furthest
  position to report.
- **THE CONSUMER — rank a corpus rejection population into defect classes (ANY family).**
  `stimuli/sv/cluster_rejects_valid.py` probes each rejecting file, reads `furthest_position`, and
  clusters by a normalized 3-token signature at that locus. Family-parameterized since
  `CORPUS-GRAD-ALL.2.1` (a `FAMILIES` table of keywords + multi-char operators + case-folding; add a
  family by adding an entry, never by copying the file). It still lives under `stimuli/sv/` because
  historical task leaves cite that path.
  ```bash
  # raw-fail lane (a family with no adjudication manifest yet), profile-less grammar:
  python3 stimuli/sv/cluster_rejects_valid.py --results stimuli/vhdl/characterization/results.tsv \
      --grammar vhdl --jobs 8 \
      --out docs/tasks/artifacts/corpus_grad_all/vhdl_fail_clusters.tsv \
      --summary docs/tasks/artifacts/corpus_grad_all/vhdl_fail_clusters.md
  # → rows: 9689  clusters: 861   (26 s; the ranked worklist leaves are cut from)
  # adjudicated lane (SV): defaults read the manifest and cluster only unexplained_rejects_valid
  ```
  ⚠️ The **raw-fail** lane SIZES a candidate class; it does not adjudicate one. Some corpus files are
  intentionally invalid, so a fail can be the correct outcome — expected verdicts come from the LRM /
  suite metadata, never from what the parser does today. ⛔ VHDL requires case-folding (it is a
  case-insensitive language); without it `ENTITY`/`entity` are separate clusters and neither shows
  its size. Feed it with `stimuli/run_external_corpus.sh <fam>` (VHDL: 13 720 files in **71 s**),
  whose column 3 is repo-root-relative — the clusterer REFUSES an absolute row.
- **A rejection SIGNATURE is decoration-independent.** `normalize_rejection_signature` (the
  duality-hunt / STIMULI-SIGNOFF clustering key) strips the ` [furthest_position=…]` bracket before
  collapsing digit runs: a signature names the failure CLASS, and after digit normalization the
  bracket is a constant suffix with zero discriminating power. That is why rolling the augmentation
  out to 12 families needed **no rebaseline** of the pinned signatures in
  `rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json`.

### 3.3 `PGEN_REPORT_MEMO_STATS`
- **WHAT:** print packrat memo hit/miss statistics. **WHEN:** perf triage of a slow parse. **HOW:** `PGEN_REPORT_MEMO_STATS=1 ./rust/target/release/parseability_probe --parse <g> f.sv`.
- **ROUTING (RGX-0078.5.i.7 D2-A):** setting the env routes the parse to the PROTOCOL graph (fused `cascade_*` fns carry no memo lane, so memo stats are truthful only there) — automatic, like every diagnostic consumer under the observability twin.
- **OUTPUT (headline):**
  ```
  === MEMO STATS: 8431 success entries (12 tainted) + 20117 cached failures (54 store-tainted, 0 depth-gated)
      = 28548 total, 411903 subtree-nodes, 612 distinct rules, 0 depth-ceiling rejections ===
  ```
- ⭐⭐ **READ THE LAST FIELD FIRST ON ANY "THIS PARSE NEVER RETURNS" QUESTION** (`ENGINE-UNIVERSAL-SERVICES.43`).
  `depth-ceiling rejections` is the count of times this parse crossed the engine's whole-stack
  recursion ceiling, and `depth-gated` is how many failures were cached under the depth stamp that
  crossing produces. ⛔ **Since `ENGINE-UNIVERSAL-SERVICES.65` that ceiling is NOT 4096 frames and is
  not a constant at all** — it is measured from the parse thread's real stack headroom, so it moves
  with `PGEN_PARSE_STACK_BYTES` and with the build mode. Read the depth out of the rejection's own
  label (*"this host's parse stack ran out at N parser frames"*) rather than assuming a number. **A healthy parse of any shipped corpus file reads `0` for both.** A non-zero
  count means the input is at or past the ceiling — the parse is bounded and will reject, but the
  numbers tell you *that* is why, before you go looking for a grammar defect. ⛔ A ceiling rejection
  used to be un-cacheable outright, and one trip disabled failure memoisation for the whole remaining
  parse: 315 nested parens parsed in 0.16 s and 320 returned nothing in 30 s. Those two fields exist
  so that state is legible from one command instead of inferred from a hang.

### 3.3b `PGEN_REPORT_PARSE_FOOTPRINT`
- **WHAT:** print the ARENA leg of a parse's memory footprint — how many `ParseNode`s, shaped values,
  shaped pairs and rendered strings the parse allocated, and what they cost in bytes — **plus the
  AST-owned heap that lives OUTSIDE the arena**: the `Vec<&ParseNode>` a `Sequence`/`Quantified`
  node owns, and the `String` payloads behind `TransformedTerminal` and the interned rendered
  strings. **WHEN:** a parse whose peak RSS is the problem, or any "why does this file need N GB"
  question (`ENGINE-UNIVERSAL-SERVICES.67`). **HOW:**
  `PGEN_REPORT_PARSE_FOOTPRINT=1 ./rust/target/release/parseability_probe --parse <g> f.sv --profile <p>`
- ⭐⭐ **UNLIKE 3.3 IT DOES NOT ROUTE THE PARSE, WHICH IS THE WHOLE POINT.**
  `PGEN_REPORT_MEMO_STATS` clears `bare_parse` and moves the parse onto the PROTOCOL graph, so it
  measures a *different, larger* parse — measured on `iverilog/ivtest/ivltests/br_gh330.v`,
  **299.9 MB** fused against **345.2 MB** with memo stats on, a **15.1 % confound**. This report is
  read-only over the arena, so it observes the graph the process was already going to run. ⇒ **use
  3.3b when you want the production parse's memory and 3.3 when you want the memo's contents; the
  two numbers are not about the same parse.**
- ⛔⛔ **`parse_from(entry)` / `parse_full_from(entry)` ROUTE THE PARSE TOO — onto the PROTOCOL graph,
  by design of the generator** (`RGX-0078.5.i.7`: the entry-relative path pins `bare_parse = false`,
  because the fused cascade graph is compiled for the canonical entry). So an `--entry-rule RULE`
  parse measures the protocol graph, and — from `f04f5b807` (2026-09-28, `ENGINE-UNIVERSAL-SERVICES.112`
  slice 2) until `.116` (2026-09-30) — so did EVERY registry parse with no entry requested, because the
  derived registry template called `parse_full_from(GRAMMAR_ENTRY_RULE)` for the canonical entry: the
  shipped `--parse`, the corpus runs and the embedding API all ran the slower, protocol graph while
  every verdict and AST stayed byte-identical (the two graphs are twins by contract, so no sweep could
  see it; `PARSE-COST-RATCHET` runs under `PGEN_REPORT_MEMO_STATS`, i.e. on the protocol graph BY
  CONSTRUCTION, so it cannot see a graph-selection change either). The registry now calls
  `parse_full()` for the canonical entry and `parse_full_from(RULE)` only for an explicit one. ⭐ The
  two graphs leave a DETERMINISTIC fingerprint in this instrument: the fused MTB graph builds values
  once over the derivation tape, the protocol graph allocates a `ParseNode` per rule frame, so the
  same input reads FEWER `nodes=` on the fused graph —
  `docs/tasks/artifacts/engine_universal_services/eus116_default_graph/probe.sh <probe>` parses one
  deep input per family twice (default, and under `PGEN_REPORT_MEMO_STATS=1`, protocol by construction)
  and prints `DEFAULT-GRAPH: … verdict=FUSED|PROTOCOL`; equal counts are the regression.
- **OUTPUT (TWO lines per parse, on stderr — the second was added by leg 3):**
  ```
  === PARSE FOOTPRINT (arena + AST-owned heap) [systemverilog]: nodes=N (X.XX MB @ 48 B) ·
      shaped_values=N (X.XX MB) · shaped_pairs=N (X.XX MB) ·
      rendered_strings=N (X.XX MB, header only) · arena item total X.XX MB ·
      child_vecs=N (N slots, X.XX MB) · transformed_strings=N (X.XX MB) ·
      rendered_payload X.XX MB · AST-owned heap total X.XX MB · arena+owned total X.XX MB
      [ITEM BYTES - the CHUNK CAPACITY holding them is on the next line] ===
  === PARSE FOOTPRINT (typed_arena chunk capacity) [systemverilog]: nodes cap=N items=N
      touched=N chunks=N (X.XX MB) · shaped_values cap=N items=N touched=N chunks=N (X.XX MB) ·
      shaped_pairs cap=N items=N touched=N chunks=N (X.XX MB) ·
      rendered_strings cap=N items=N touched=N chunks=N (X.XX MB) · spines N B ·
      allocated total X.XX MB · touched total X.XX MB ·
      arena+AST touched X.XX MB .. allocated X.XX MB · items_agree=true · extend_regrow=0 ===
  ```
  ⛔ **TWO LINES AND NOT MORE FIELDS ON ONE, for a mechanical reason worth copying.** The tracked
  producer `docs/tasks/artifacts/eus67/measure_parse_footprint.sh` extracts with GREEDY
  `sed 's/.*<token>=…/'` patterns, so a new token ending in `nodes=` would have silently
  re-targeted the existing `nodes=` capture at it — a *passing* extraction of the wrong number.
  A separate line with its own anchor cannot do that.
- ⭐⭐ **THREE COUNTS PER ARENA, AND YOU MUST NOT SUBSTITUTE ANY OF THEM FOR ANOTHER.** `items=` is
  what the arena holds (`Arena::len()`); `cap=` is the slots it took from the ALLOCATOR; `touched=`
  is the slots that were actually WRITTEN. The crate exposes no capacity accessor, so `cap`/`touched`
  come from a MODEL of its chunk arithmetic (`rust/src/ast_pipeline/arena_chunk_model.rs`) driven by
  the real call sequence — a model and not a formula precisely because no closed form exists for two
  of the four arenas: `shaped_values`/`shaped_pairs` are fed by `alloc_extend`, whose capacity
  depends on the SEQUENCE of extend sizes rather than their total.
- ⛔⛔ **`allocated` IS NOT RESIDENT, AND THAT IS MEASURED RATHER THAN ASSERTED — USE THE BAND.** A
  fresh chunk is untouched anonymous memory; its pages enter RSS when they are first written. So
  quoting `allocated` against a peak-RSS denominator attributes the arena's unused chunk slack to
  the arena. `docs/tasks/artifacts/eus67/measure_chunk_residency.sh` decides it with no floor model
  at all — the same workload at `N` and `N + 1` items where `N` fills the last chunk exactly:
  **allocated 1 008 MB → 2 016 MB (×2.0000) while peak RSS moved 1 063 174 144 → 1 063 206 912 B,
  i.e. 32 768 bytes, ×1.0000.** ⇒ **`touched` is the RSS-relevant end**; `allocated` is the upper
  bound; report `arena+AST touched X .. allocated Y` and never the second alone.
  ⭐ `touched` is neither `items` nor `cap`: a chunk is normally retired FULL, so its whole capacity
  is written, and `alloc_extend`'s overflow path drains already-written items out of a chunk,
  lowering its item count without un-writing its pages.
- ⛔ **THE MODEL IS PROVED, NOT ASSERTED — `ARENA-CHUNK-ORACLE:`.**
  `./rust/target/release/arena_chunk_oracle_probe` drives a REAL `typed_arena::Arena` under a
  counting `#[global_allocator]` and compares measured live bytes to the model's, for EXACT
  equality — no tolerance. **230 cases (46 scripts × 5 item sizes): 0 byte mismatches, 0 item
  mismatches.** `--red-control` perturbs the model by one 48-byte item and requires the comparison
  to notice: **230 of 230 rejected it**. Run it whenever `typed-arena` is upgraded — the model
  transcribes version **2.0.2** and a chunk-growth change would silently bias every footprint.
- ⭐ **`items_agree` IS A FREE CONTINUOUS ORACLE AND IT MUST READ `true`.** The model's item count is
  compared against the arena's own `Arena::len()` on every report; a `false` there invalidates that
  arena's byte figure outright. `extend_regrow` counts `alloc_extend` calls that outran their own
  `size_hint` (both PGEN call sites pass exact-size iterators, so it must read **0**; a non-zero
  value means the chunk figure has fallen back on modelling `std`'s `Vec` growth).
- ⭐⭐ **THE OWNED-HEAP LEG IS MEASURED AT ALLOCATION TIME, BECAUSE THE ARENA CANNOT BE WALKED
  AFTERWARDS — and that is a property of `NodeArena`'s lifetime design, not an oversight.** A walk
  needs `typed_arena::Arena::iter_mut`, i.e. `&mut self`, but `'input` is unified to the arena's own
  scope, so a consumer holds `&'input NodeArena<'input>` and the shared borrow lives as long as the
  arena. All three escapes were COMPILED and all three are refused: dropping the parser first
  `E0502`, confining the parser to an inner scope `E0502`, consuming the arena by value (`into_vec`)
  `E0505` — the same root cause as the `E0597` that already refuses a `Drop` impl.
- ⛔ **`NOT MEASURED` IS NOT ZERO.** The owned legs are armed once per parse from this variable, so a
  `NodeArena` built before it was read reports **`AST-owned heap NOT MEASURED`** rather than `0.00 MB`.
  `NodeArenaFootprint::owned` is an `Option` for the same reason. To arm it without the variable —
  an embedder budgeting its own parse — build the arena with `NodeArena::with_owned_heap_census(true)`.
- ⭐ **MEASURED: THE OWNED HEAP IS SMALL, AND KNOWING THAT IS THE POINT OF HAVING MEASURED IT.**
  Over the ten-input ladder it is **0.00 %–1.49 % of the arena item bytes** (median 0.40 %), so it
  moves the AST's share of the floor-subtracted peak from `-0121`'s headers-only **14.1–35.6 %** to
  **14.8–36.2 %** — at most **+0.6 percentage points**. `transformed_strings` and `rendered_payload`
  measured **exactly 0 on all eleven inputs**; the child `Vec`s are the whole of it.
  ⚠️ **Do not read `child_vecs` as "vectors that cost something"**: 53–91 % of all nodes carry one,
  at a mean of **0.00–0.15 slots each**. On `syn_case_items` 10 000 that is **≥ 99.9990 % of them
  EMPTY** (3 941 540 vecs against 40 slots, and a non-empty vec holds ≥ 1) — which is arithmetic on
  two measured counters. ⛔ **WHY they are empty is NOT measured**: there is no per-variant
  empty/non-empty breakdown here. Measured instead: the per-item content lands in the SHAPED arenas,
  at **+2.0 `shaped_values` and +148.0 `shaped_pairs` per case item** — i.e. predominantly
  `PgenValue::Object` PAIRS. The sharpest case is `syn_case_items`: **40 slots at both 2 500 and
  10 000 items** — 7 500 more case items, zero more resident child-vec slots.
- ⭐⭐⭐ **THE RULING LEG 3 REACHED, because it changes how you READ every number above.** Written
  slots equal live items on **44 of 44** arena measurements (11 inputs × 4 arenas), because a chunk
  is retired either FULL or at exactly the item count it held, and the only path that leaves
  written-but-dead slots behind needs an iterator that understates its own `size_hint`
  (`extend_regrow`, **0 on 11 of 11**). ⇒ **the arena ITEM bytes were already the RSS-relevant
  figure, and the old 28–71 % band was an artifact of bounding ALLOCATION.** Measured over the
  ladder, the AST — arena items plus everything a node owns outside them — is **15.6 %–36.3 % of the
  floor-subtracted peak (median 28.6 %)** at the 14.72 MB floor and **14.6 %–36.0 %** at 18.86 MB: a
  minority on every input, at both ends of the floor band. ⚠️ Had the ALLOCATED end been quoted
  against the same denominator it would have read **17.7 %–66.6 %** — a majority on one input. The
  chunk slack it counts runs **2.5 %–45.7 %** of allocated arena bytes and is address space, not RAM.
- ⛔⛔ **IT STILL MEASURES LESS THAN THE WHOLE PARSE — do not subtract it from peak RSS and call the
  remainder "not the AST". That inference was published once and WITHDRAWN**
  (`ENGINE-UNIVERSAL-SERVICES.67`(b), `-0122`). Closing the omission that caused the withdrawal did
  NOT license it back; leg 3 closed the one that was actually binding, and **TWO named exclusions
  remain, BOTH of them memo-leg or transient bytes rather than arena bytes:**
  1. **`ParseNode`s THE MEMO OWNS** — `MemoEntry::result` is an `Option<ParseNode>` and
     `raw_semantic_content` an `Option<ParseContent>`, owned clones that never pass through
     `NodeArena::alloc`, so neither their headers nor their child `Vec`s appear in any field here.
     Those are MEMO-leg bytes, and the memo leg is still unmeasured.
  2. **TRANSIENT COLLECTION VECTORS** — a quantifier collects into a local `Vec` that is freed once
     its contents move into the shaped-value arena. Those bytes can contribute to PEAK RSS and are
     resident nowhere at report time, so this instrument cannot see them.
  ✅ **CLOSED by leg 3 — `typed_arena` CHUNK CAPACITY.** It used to be the binding one, keeping the
  arena's share anywhere in **28–71 %** on a *reasoned* `[items, 2 × items]` bound; the second
  report line MEASURES it per input, and the residency experiment then says which end of the
  measured band an RSS denominator may be divided by. ⚠️ Closed by a *model with an oracle*, not by
  an accessor the crate does not have — see the `ARENA-CHUNK-ORACLE:` bullet above, and re-run that
  probe on any `typed-arena` upgrade.
- **COVERAGE — 12 of 35 arena-owning parse lanes, and the gap is pinned, not hidden.** The report is
  wired into every `parse_with_<family>_detail*` path (the `Result` lane `--parse` runs). The bare
  `bool` and `_ast_json` lanes do NOT report. ⛔ It is not a `Drop` impl — which would have covered
  all of them by construction — because `NodeArena`'s `'input` is unified to its own scope, so
  dropck answers `E0597`; the reasoning is recorded on the type. The unit test
  `parser_registry::tests::parse_paths_all_report_footprint` censuses this crate's own source and
  fails if a detail lane loses its call OR if the unwired population moves off 23.
- ⚠️ **AND THE SHADOW ITSELF IS A TRAP FOR YOUR OWN DIAGNOSTICS.** `ast_pipeline/mod.rs:532` and
  `ast_based_generator.rs:90` redefine `eprintln!` as `pgen_trace_debug!`, so **247 call sites below
  those definitions are debug-gated traces, not stderr** (`ENGINE-UNIVERSAL-SERVICES.72`). If you add
  a diagnostic to either file and it does not appear, that is why — use `std::eprintln!`, and note
  that `macro_rules!` is TEXTUALLY SCOPED so sites ABOVE the definition are unaffected.

### 3.3c `PARSE-ALLOC-CENSUS:` — where the rest of the parse memory is
- **WHAT:** the WHOLE parse's requested-live-byte high-water mark, plus a per-power-of-two
  SIZE-CLASS table at that high-water, from a counting `#[global_allocator]`. 3.3b reads the
  ENGINE's own accounting and therefore sees only what passes through `NodeArena`; this reads the
  ALLOCATOR and therefore sees the memo tables, the failure tables, the derivation tape and the
  thin-memo scratch too — everything, regardless of which struct owns it.
  **WHEN:** you have 3.3b's arena number and want to know what the REST is
  (`ENGINE-UNIVERSAL-SERVICES.67`(b) leg 4). **HOW:**
  `PGEN_REPORT_PARSE_FOOTPRINT=1 ./rust/target/release/parse_alloc_census_probe systemverilog f.sv --profile sv_2017`
- ⭐⭐ **RUN IT WITH `PGEN_REPORT_PARSE_FOOTPRINT=1` — THAT IS THE POINT.** The probe calls the same
  `parse_sample_detail_with_options` entry point `--parse` calls, so 3.3b's two stderr lines and
  this probe's stdout describe **the same parse in the same process**. Nothing pairs two runs and
  hopes they agree. (Cross-checked: the arena figures reproduce the tracked `-0126` ladder EXACTLY
  on 11 of 11 inputs.)
- ⛔⛔ **IT READS AN *ALLOCATION* QUANTITY. 3.3b's denominator is a *RESIDENCY* quantity.** `peak_live`
  is Σ `Layout::size()` over unfreed allocations; peak RSS is pages the kernel backed. Leg 3
  measured 1 008 MB of allocation costing 32 768 B of RSS, so do not divide one by the other without
  saying so. Measured on the SV ladder they happen to be close — `peak_live / (peak_rss − floor)`
  is **0.584–1.230, median 0.974** — which is itself the finding that allocator overhead is not
  where this workload's memory goes.
- **OUTPUT (stdout; three anchors):** `PARSE-ALLOC-CENSUS:` (one line of `key=value` scalars),
  `PARSE-ALLOC-TYPE-SIZES:` (the `size_of` of every candidate structure, MEASURED — `MemoEntry`
  carries four `Option`s whose niches the compiler may pack, so a hand-computed bucket size is an
  inference dressed as a measurement), and one `  ALLOC-CLASS ` line per non-empty size class.
  ⛔ **Every value is emitted UNPADDED, deliberately.** The first cut printed a human-aligned table
  (`live_bytes={:>14}`), which puts whitespace between a key and its number — a whitespace-split
  `key=value` reader then took the bare token and left the column EMPTY, on every row, at exit 0.
  Alignment is the analysis' job.
- ⛔ **VERIFY THE ARM — `--red-control-arm`.** `#[global_allocator]` is a whole-program property and
  a build believed to have installed one may not have (`-0123`: a `--features mimalloc_perf` build
  of `parseability_probe` is NOT a mimalloc arm, because that bin never declares one). The probe
  REFUSES to report if its counters read zero at entry to `main`, and `--red-control-arm` feeds the
  check the value it would read with no allocator installed and requires the refusal. Run it once
  after any rebuild.
- ⭐ **TWO FREE CONTINUOUS ORACLES, in the `items_agree` spirit — both must read `true`.**
  `class_sum_agrees` and `snap_sum_agrees` compare the per-class table against the running total,
  which are maintained by independent code paths; a `false` invalidates the class table, and would
  also be what catches a TORN snapshot (a second thread allocating during the copy), which is the
  assumption every `Relaxed` ordering in the probe rests on.
- ⚠️ **`snapshot_live` IS NOT `peak_live`, AND THE GAP IS REPORTED.** Copying 96 counters at every
  new high-water mark would cost O(classes) per allocation through the whole growth phase, so the
  class table is snapshotted only when the live total beats the snapshot's by a 64 KiB hysteresis.
  Measured max gap over the ladder: **5 417 B**. Divide class shares by `snapshot_live`, not by
  `peak_live`.
- ⭐⭐⭐ **WHAT IT MEASURED, so you know what to expect** (8 ladder inputs, shares of near-peak live
  bytes): **arena 15.6–47.0 % · memo tables 18.3–46.3 % · failure-memo 4.2–9.5 · THIN-MEMO SCRATCH
  10.4–44.6 % · deriv tape 0.00–0.55 % · unattributed 3.0–9.2 %.** Two things to carry away. The
  **deriv tape is not where the memory goes** — it is capped at 40 960 words. And the biggest single
  structure is a **dense `THIN_RULE_COUNT × (len + 1)` table of `u64`** (872 B per input byte on
  SystemVerilog) that `ThinMemoScratchLease::drop` returns to a `thread_local` instead of freeing,
  so it is **still resident after the parse returns** — `end_live` minus its predicted size is a
  flat 1.56–3.77 MB on 11 of 11 inputs. `docs/tasks/artifacts/eus67/thin_scratch_census.sh` reports
  the constant for every generated family (json 48 B/byte … systemverilog 872 B/byte).
- ⛔⛔ **PEAK RSS IS CONTENDED-MACHINE-SENSITIVE AND `peak_live` IS NOT — MEASURED THE HARD WAY.**
  A ladder run alongside a 10 GB build read peak RSS **−13.6 %, −27.9 % and −25.8 % LOW** on exactly
  the three inputs peaking above ~1.9 GB, while the allocation-side figures were BYTE-IDENTICAL
  across the two runs on 11 of 11. Re-run idle, RSS agreed with the canonical probe within ±0.95 %.
  ⇒ **run any RSS measurement on an idle machine; nothing in the harness enforces it.**

### 3.3d `PARSE-THIN-OCCUPANCY:` — how much of the dense thin-memo table a parse WRITES
- **WHAT:** the occupancy census of `ThinMemoScratch`, the dense `THIN_RULE_COUNT × (len + 1)`
  direct-address memo every generated parser sizes before reading a token. Reports the slots this
  parse ASKED for, the slots it actually WROTE, and the store/clear counts.
  **WHEN:** you are deciding whether that table's memory is earning anything
  (`ENGINE-UNIVERSAL-SERVICES.67`(c)). **HOW:** it prints beside §3.3c —
  `PGEN_REPORT_PARSE_FOOTPRINT=1 ./rust/target/release/parse_alloc_census_probe systemverilog f.sv --profile sv_2017`
- ⛔⛔ **THE DENOMINATOR IS `need_slots`, NOT `capacity_slots`.** The table is leased from a
  thread-local and NEVER SHRINKS, so a small file parsed after a large one sees a capacity unrelated
  to its own cost; dividing by it understates occupancy by however much bigger the previous file was.
  `need_slots` is what this parse asked for and what the 872 B/input-byte figure is made of. (One
  parse per process makes them equal — an embedder reusing a thread will not.)
- ⛔ **READ IT AFTER THE PARSE RETURNS.** A live parser holds the table through
  `ThinMemoScratchLease`, so mid-parse the thread-local is empty and `thin_memo_scratch_stats()`
  answers `None` — which looks exactly like "no census". The lease's `Drop` puts it back, which is
  also why the table stays resident after the call returns.
- ⛔ **`occupancy=NOT_MEASURED` IS NOT `0`.** Disarmed, the probe prints the token, never a number:
  a census that did not run and a table nothing wrote are different facts.
- ⚠️ **`distinct_slots` is EXACT only when `clear_calls == 0`, and an UPPER BOUND otherwise** — a
  cleared slot re-stored is counted twice. `distinct_exact=` says which case you are in. The bound
  errs toward MORE occupancy, so a low reading is safe to act on.
- ⭐⭐⭐ **MEASURED, so you know what to expect: occupancy is 0.07 %–4.58 % (median 3.74 %) over ten
  real and synthetic inputs ≥ 30 KB — the table is 95.4 %–99.93 % NEVER WRITTEN** — and
  `store_calls / distinct_slots` is **exactly 1.00 on every input**, so it is a write-once scatter
  rather than a churned working set.
- ⛔⛔⛔ **AND IT IS RESIDENT ANYWAY, WHICH IS THE HALF THAT DECIDES ANYTHING.** Occupancy is an
  ALLOCATION-side ratio; whether the untouched pages cost RAM is a separate question, and the
  aggregate cannot answer it (an attempt to bound it from `peak_live` vs `peak_rss − floor` leaves an
  unmeasured allocator-overhead term and produces a saturated, meaningless result — see
  `docs/tasks/artifacts/eus67c/measure_thin_residency.sh` for why it was discarded). The isolating
  shape answers it: a file that is almost all COMMENT makes the table huge while the parse does
  nothing. **262 KB → 241.5 MB, 524 KB → 463.6 MB, 1 049 KB → 906.0 MB of peak RSS, with 14 slots
  written in every case; slope 885.9 B per input byte against a table costing 872.0.** ⇒ the
  never-written pages ARE faulted in — `Vec::resize(need, 0)` writes them all.
  ⭐ The SLOPE is the invariant, not the level, which is why three sizes are run and not one.

### 3.3e `PARSE-ALLOC-TAPE:` — LIFETIMES, for the questions a snapshot cannot answer
- **WHAT:** one row per allocation at or above a threshold (default 8 KiB), carrying its requested
  size, the EVENT sequence number at which it was made, and the one at which it was released —
  `18446744073709551615` if the process never released it. Prints beside §3.3c, from the same probe
  and the same parse. **WHEN:** the question is SUCCESSION (*was A still live when B was
  allocated*), POSITION (*was X live at the instant the peak was set*), LIFETIME (*is Y ever freed*)
  or TRAFFIC (*how many allocations were made and thrown away*) — `ENGINE-UNIVERSAL-SERVICES.67`(c)(iii).
  **HOW:** `PGEN_REPORT_PARSE_FOOTPRINT=1 ./rust/target/release/parse_alloc_census_probe systemverilog f.sv --profile sv_2017 [--tape-min-bytes N]`
- ⛔⛔⛔ **A SIZE-CLASS SNAPSHOT ANSWERS NONE OF THOSE, AND THIS SECTION EXISTS BECAUSE IT WAS ASKED
  TO ANSWER TWO.** §3.3c reports a TOTAL PER CLASS at one instant. (1) Two tables being live
  together is CO-RESIDENCE; "rehash" claims SUCCESSION, which is not in a snapshot. (2) Naming the
  individual structures inside a class total is a SUBSET-SUM search, and a total has many
  decompositions. Both were done, and the tape settled both: the rehash IS real (succession verified
  on 5 of 10 inputs, ratio exactly 1.5000) and the floor-row naming was **fabricated** — the search
  named four `T=296` tables on `floor.sv` where the ladder never allocated 19 016 or 38 024 bytes at
  all. ⚠️ On the eight attributed BODY inputs the two agree table for table; the failure is on the
  crowded low classes where the search has the most freedom and the least evidence. ⛔ **And a
  fabricated decomposition still reaches a published number**: `alloc_attribution.txt`'s own band
  line `memo table  n=9  min 9.74%` IS the floor row's share, derived from three tables that were
  never allocated. A band a producer prints is published output — check the producer's bands, not
  only the leaf's.
- ⛔⛔ **ONE CLOCK. `alloc_calls` AND `free_calls` ARE TWO.** An allocation stamped `alloc_ord=988`
  beside a release stamped `free_ord=195` is not out of order — they count different events and
  cannot be compared. The tape stamps a single `EVENT_SEQ` that every allocation AND every release
  advances, which is the only reason `alloc(A) < alloc(B) < free(A)` means anything. ⭐ **The tape's
  own control could not have caught the two-clock version**: "live at instant I" compares alloc
  ordinals to I's alloc ordinal and free ordinals to I's free ordinal, each staying inside one clock,
  so the control passes while succession is nonsense. **A control validates the property it is built
  from** — a new property needs a new argument, not the old control run again.
- ⭐ **`peak_at_event_seq` AND `snap_at_event_seq` ARE DIFFERENT INSTANTS AND BOTH ARE PRINTED.** The
  class table is snapshotted at the hysteresis instant; `peak_live` is set later. Ask your question
  at the instant it is about.
- ⛔ **`complete=false` INVALIDATES EVERY LIFETIME CONCLUSION FOR THAT INPUT**, and the analysers
  REFUSE such an input by name rather than averaging it. Not theoretical: at 2^16 entries
  `br_gh330.v` — a **36 KB** file — overflowed by **185 902**. ⚠️ **A truncated tape is a PREFIX, not
  a sample**: read as one it understated that input's 8 192-byte allocation count by 3.4×.
- ⭐⭐ **THE CONTROL IS AN EQUALITY.** The tape and §3.3c's class table are maintained by independent
  code paths, so the tape's reconstruction of "live at the snapshot instant" must reproduce the class
  table byte-for-byte in every class at or above the threshold. `rehash_spike_report.py` prints the
  count of mismatching (input, class) pairs; measured **148 checked, 0 mismatched**.
- ⭐⭐⭐ **WHAT IT MEASURED, so you know what to expect.** The memo REHASH SPIKE: on **5 of 10**
  inputs a doubling straddles the peak and the memo's peak is **exactly 1.5×** its steady size,
  worth **8.2 %–15.4 %** of `peak_live` (median 15.0 %); on the other five it is exactly 1.0×. The
  THIN-MEMO TABLE: `free_seq=NEVER` on **11 of 11**, allocated at the same event position on every
  input — a second instrument for `.67`(b) leg 4's subtraction. And TRAFFIC nothing else could see:
  `br_gh330.v` makes **220 773** allocations of exactly 8 192 B and **30 561** of exactly 16 384 B —
  6.85 per input byte — and frees all but three, so they never touch a high-water mark.

### 3.3d `PGEN_REPORT_STACK_PROBE` — WHY the recursion ceiling refused, in BYTES

- **WHAT:** print the depth probe's own reading at its last refusal — the named CAUSE plus the stack
  bytes actually spent, the reservation, the spendable budget and the MEASURED per-frame cost.
  **WHEN:** any *"is this input too deep, or did something else refuse?"* question, and any parse
  whose cost jumps for no visible reason. **HOW:**
  `PGEN_REPORT_STACK_PROBE=1 ./rust/target/release/parseability_probe --parse <g> f.sv --profile <p>`
- **OUTPUT:**
  ```
  stack_probe: cause=BudgetExhausted depth=81624 used_bytes=251668848 reservation_bytes=268435456 \
      budget_bytes=251658240 bytes_per_frame=3083 used_pct_of_budget=100.004
  stack_probe: no_refusal (the recursion ceiling was never contacted)
  ```
- ⭐⭐⭐ **READ THIS BEFORE CONCLUDING A DEEP PARSE IS FINE BECAUSE IT PASSED.** A parse can CONTACT
  the ceiling, have the guard refuse, back-track and STILL ACCEPT — same verdict, same AST, and a
  cost that is not close. Measured (`ENGINE-UNIVERSAL-SERVICES.69`(d), release, `--profile sv_2017`,
  3 000 nested parens): **9.67 s** at the 256 MiB default and **162.96 s** at the 96 MiB floor,
  **16.9×**, both `rc=0`. Before this line the only evidence was the wall clock, and a wall clock does
  not say *why*.
- ⛔ **THE CAUSE IS THE POINT — `false` MEANT FIVE DIFFERENT THINGS.** Four of the five say what the
  process could not LEARN; only one is the stack really being spent:

  | cause | meaning | is the input too deep? |
  |---|---|---|
  | `ExtentUnknown` | not a dedicated parse thread, so the stack size is unknown | NO — the compiled floor refused |
  | `DirectionUnknown` | the stack did not grow down from the recorded base | NO |
  | `FrameCostUnmeasurable` | under one byte spent per live frame | NO |
  | `BudgetExhausted` | the spendable budget is used up | YES |
  | `NoFrameAffordable` | headroom left, but not one whole frame of it | YES |

  ⇒ an `ExtentUnknown` on a rejection means you are measuring the wrong thing: run the parse through
  `parseability_probe`/`ast_pipeline` (whose whole `main` runs on a dedicated parse stack) or the
  embedding API, not off a thread PGEN did not create.
- ⭐⭐ **LOWERING `PGEN_PARSE_STACK_BYTES` USED TO KILL THE PROCESS RATHER THAN PRODUCE ONE OF THESE
  CAUSES, AND THAT IS FIXED** (`ENGINE-UNIVERSAL-SERVICES.79`, 2026-08-30). The guard's FIRST sample
  was a compiled-in 4 096 frames whatever the reservation, and reaching it costs 99–113 MiB in debug
  — more than the 96 MiB floor makes spendable — so at the floor a **642-byte** file gave
  `fatal runtime error: stack overflow, aborting`, **rc 134**, in 0.5 s, with no `stack_probe:` line
  at all because the guard never ran. Measured over nine depths, **7 of 9 rungs aborted**. The first
  sample is now DERIVED from the reservation, so every reservation reports a cause.
  ⇒ **if you are debugging a deep parse and get rc 134 with NO `stack_probe:` line, you are on a
  binary older than `-0142`** — that silence is itself the diagnosis.
- ⛔ **A ZERO BYTE FIELD MEANS NOT MEASURED, NEVER A MEASURED ZERO** — the probe refuses at the first
  thing it cannot establish, so a later quantity was never computed. The report prints
  `not_measured` rather than `0` for exactly this reason.
- ⚠️ **`used_bytes` is an OVER-estimate by up to 64 KiB** (`STACK_BASE_ANCHOR_PAD_BYTES`; the anchor
  is a slot inside the entry frame, and padding upward is the safe direction). That is 0.026 % at a
  256 MiB reservation and dominates any comparison finer than that — do not quote per-frame costs to
  a tighter tolerance than the pad allows.
- ⚠️ **The record is the LAST refusal on the thread, not the first or the deepest.** It is a
  per-thread latch; `--parse` clears it before each parse, and an embedder wanting a per-parse
  reading calls `clear_last_stack_probe_refusal()` itself.
- ⭐ **OPT-IN ON PURPOSE:** `stimuli/run_external_corpus.sh` captures this binary's stderr as a
  per-file corpus column (`SV-CORPUS-GRAD.12a`), so an unconditional line would edit a tracked
  measurement surface. The PROGRAMMATIC surface
  (`pgen::dedicated_parse_stack::last_stack_probe_refusal()`) is always live, costs the accept path
  nothing, and is carried across the dedicated-parse-thread join so embedders see it too.
- **CROSS-CHECK:** 3.3's `depth-ceiling rejections` counter says THAT the ceiling was crossed; this
  says *why and at what price*. Use them together — the counter is per-parse and cumulative, this is
  the reading at one refusal.

### 3.4 `--dump-rule-entry-counts-json`
- **WHAT:** after a `--parse`, write the parser's monotone per-rule ENTRY counters (every rule-method entry, successful AND backtracked — the always-on `fetch_add` on rule entry) as JSON `{grammar, accepted, total_entries, rule_entry_counts}`. The machine-readable dual of the live dashboard (3.1), which is stderr-only/refresh-based and useless for a sub-millisecond parse. Counts are a DELTA past a pre-parse baseline (SV's stdlib preload never pollutes them) and deterministic for a deterministic parser ⇒ a re-runnable oracle. Wired for every registered grammar's canonical-entry `--parse` path (not `--entry-rule`). RGX-0078.5.h.1.
- **WHEN:** quantifying rule-entry cost models (the ~262ns/entry rule-cascade analysis); feeding the fusibility census's measured entry share (5.3); any "how many times was rule R actually entered" question needing exact numbers, not a dashboard.
- **HOW:**
  ```bash
  ./rust/target/debug/parseability_probe --parse regex /tmp/pattern.txt --dump-rule-entry-counts-json /tmp/counts.json
  ```
- **OUTPUT:** the JSON file (rules sorted, zero-count rules omitted). Counts are build-mode-independent (a debug probe gives the same numbers as release).
- **ROUTING (RGX-0078.5.i.7 D2-A):** requesting this dump routes the parse to the PROTOCOL graph automatically — the `rule_call_counts()` accessor (grabbed pre-parse for the baseline) marks the parser's counter-consumer flag, so the fused cascade graph (which ticks no per-rule counters) never serves a counted parse. (The regex dedicated-stack lane constructs a fresh worker parser that needs no baseline, so it fires the trigger explicitly pre-parse — `RGX-0078.5.i.8.t1` fixed a lane that skipped it and undercounted to protocol-boundary frames only.)

### 3.5 `--dump-rule-outcome-counts-json`
- **WHAT:** after a `--parse` run with the transactional coverage stack enabled, write the raw monotone per-rule entry counters, the COMMITTED (surviving) per-rule counts, AND the per-rule memo-HIT counts as JSON `{grammar, accepted, total_entries, total_committed, total_memo_hits, rule_entry_counts, rule_committed_counts, rule_memo_hit_counts}` — plus the parse's semantic-store counter DELTAS (`store_counters`: rollbacks / facts emitted / rolled back / scopes± / predicate evaluations — RGX-0078.5.i.1 — and the checkpoint/delta-protocol exposure classification `rollbacks_unchanged` / `rollbacks_tournament` (=`extract_delta_since` calls) / `rollbacks_tournament_unchanged` (=empty-delta extractions) / `rollbacks_nonempty_chain` — RGX-0078.5.i.5, the P3c scout). ⚠️ OBSERVED-PARSE boundary (RGX-0078.5.j.4 `-0201`): this dump's pre-parse opt-in routes the parse to the PROTOCOL graph, so every counter it serializes is exact; a BARE parse (no diagnostic consumer — which this dump can therefore never describe) skips the diagnostic-only `rollbacks_nonempty_chain` classification, while the telemetry quartet and the REQUIRED `predicate_evaluations` memo-taint signal stay exact on every parse — the same documented boundary the per-rule entry counters already have. `raw − committed` ≈ the rule's FAILED-speculation entries (every entry `try_parse` rolled back — the parse's probing waste), ⛔ **an APPROXIMATION and not an identity — it can go NEGATIVE, per-rule and corpus-wide; see the `committed > entered` bullet below BEFORE you subtract**; `raw − memo_hits` = the rule's BODY executions (a memo hit answers from cache without running the body — RGX-0078.5.i.4, the P1 inline census's lost-hit input; hits are recorded by `memoized_call` under the same coverage opt-in, so ordinary parsing pays nothing). Committed semantics are C3-B: tournament winners AND successful-but-losing branches both survive. Deterministic ⇒ a re-runnable oracle; committed counts are meaningful only for an ACCEPTED parse. RGX-0078.5.h.1b + .5.i.4.
- **WHEN:** quantifying wasted vs productive parse work per rule; feeding the choice-site + inline census's dynamic input (5.3 `--fusibility-outcome-counts`); any "how much of this parse was failing probes" or "how memo-hot is this rule" question.
- **HOW:**
  ```bash
  ./rust/target/debug/parseability_probe --parse regex /tmp/pattern.txt --dump-rule-outcome-counts-json /tmp/outcome.json
  ```
- **OUTPUT:** the JSON file (rules sorted; zero-count rules omitted per map). Opt-in: unset ⇒ the coverage stack stays disabled and behavior is byte-identical. Build-mode-independent like 3.4.
- **ROUTING (RGX-0078.5.i.7 D2-A):** the outcome dump enables coverage ⇒ the parse runs the PROTOCOL graph, so the raw/committed/memo-hit pins stay byte-exact forever under the observability twin (a BARE parse — no coverage/trace/counters/memo-stats consumer — runs the fused `cascade_*` graph instead; its byte-identity is enforced by the equivalence/AST oracles, not by counters).
- ⛔⛔ **`committed` CAN EXCEED `entered` FOR A SINGLE RULE IN A SINGLE PARSE, AND THAT IS THE
  INSTRUMENT WORKING — NOT A DEFECT (`SV-CORPUS-GRAD.13e.12`, 2026-08-25, measured).** The trap is
  that a reader assumes entries bound commits. They do not, **by construction**, because the two
  maps count different populations:
  - **`rule_entry_counts[R]` = INVOCATIONS of `R`'s generated rule method.** One monotone
    `fetch_add` at the top of the method (`ast_based_generator.rs:4285`) and at
    `inlined_frame_call` (`:7122`). Never rolled back; reported as a delta past a pre-parse
    baseline. ⚠️ A memo **HIT** at `R` still invokes `R`'s method, so a hit counts as an entry.
  - **`rule_committed_counts[R]` = OCCURRENCES of `R` in the FULLY EXPANDED derivation tree of the
    accepted parse.** It is not a counter at all — it is a post-parse **fold**
    (`exercised_rule_entry_counts`, `:1973`) over two structures. The push site is the same place
    as the entry counter but gated on `coverage_enabled` (`:4295` / `:7125`); `try_parse`'s **Err**
    arm truncates it (`:9318`), which is what discards failed speculation; and when a **memoized
    body completes**, its slots are `split_off` into the append-only `coverage_deltas` side table
    and replaced by **ONE `REPLAY|d` marker** (`:9776`). A later memo hit pushes another marker
    (`:9586`). The fold expands each marker **with its multiplicity**.
  - **`rule_memo_hit_counts[R]`** — `record_memo_hit` inside `memoized_call`, same coverage opt-in.
  ⇒ **a memo hit on an ANCESTOR of `R` adds an occurrence of `R` without invoking `R` at all.**
  ⭐ **MEASURED** on `module s; endmodule` / `module m; s u(.*); endmodule` under
  `--profile verilog_2005`: `dot_star` **entered 1, committed 3**, because the enclosing
  `list_of_port_connections` is invoked 3× (**1 memo miss + 2 memo hits**, confirmed independently
  by `--trace-rules list_of_port_connections` → `Memo hit for rule 571` ×2) and its body delta
  contains `dot_star` once. The **multiplicity law** is the control: two `.*` sites → committed
  **6**, memo hits **4**. Same file: entry keys **298**, committed keys **35**,
  committed-not-entered **0** — the maps are NESTED (263 rules were entered only inside truncated
  speculation), and exactly **5** rules overshoot.
  - ⚠️ **A SECOND CONTRIBUTOR, AND IT IS NOT MEMO-SHAPED.** `try_parse` truncates coverage only on
    the **Err** arm, so a **positive lookahead that SUCCEEDS** keeps its inner pushes even though
    the position is restored (`generate_lookahead_logic` restores `parser.position` by hand). The
    SV grammar has **7** positive-lookahead sites (measured over comment-stripped
    `grammars/systemverilog.ebnf`), every one of them a *peek-the-token-the-next-element-consumes*
    shape, so today it inflates a multiplicity rather than manufacturing a phantom — ⛔ but that is
    a property of **this grammar**, not of the instrument. A `&( X )` whose body is not
    subsequently consumed WOULD put `X`'s rules in `committed` without them appearing in the
    accepted tree.
  - ✅ **THE PRIMARY CONSUMER ALREADY KNEW.** `--fusibility-outcome-counts` carries a named
    `committed_overshoot` field, accumulates it with `saturating_sub` so per-rule discards can
    never go silently negative (`fusibility_census.rs:2493`), and prints a loud `WARNING:
    committed_overshoot=…` (`:5528`). ⇒ this was a **documented, handled consequence** that TOOLBOX
    had never stated in its per-rule form.
  - ⭐⭐ **THE OPERATING RULE.** Use `rule_committed_counts` as an **OCCURRENCE oracle**
    (`committed ≥ 1` ⇔ the rule is in the accepted parse), never as an arithmetic operand.
    **Never subtract it from entries without checking the sign first.** And because a *reading* is
    not a *measurement*, pair every `committed ≥ 1` verdict with a **matched control** in which the
    construct is absent and the count must read **0** — see Protocol D and the probe below.
  - **Re-derive it all, with its own RED control:**
    `bash docs/tasks/artifacts/sv_corpus_grad/committed_vs_entered/probe.sh` (16 arms, ~1 s;
    refuses `rc=2` when the release probe is absent rather than reporting a flattering zero).
- ✅ **AND THE TWIN IS NOW MEASURED TO AGREE ON THE DERIVATION, NOT JUST THE VERDICT
  (`ENGINE-UNIVERSAL-SERVICES.22` (b), 2026-08-16).** *A verdict agreement is not a derivation
  agreement*, and this is the assumption every counter-based tool in 3.1-3.6 rests on. Measured
  with `parseability_probe --parse-dump-ast --dump-ast-with-coverage` over three arms of ONE
  binary — bare (FUSED), `PGEN_REPORT_MEMO_STATS=1` (PROTOCOL, coverage off), and coverage ON — the
  ASTs are **byte-identical**, one sha256 across all three, on the pathological file and on a
  strided sample (7 identical, 0 differing, tiers `hot=3 lr=2 breadth=4`). Probe:
  `docs/tasks/artifacts/engine_universal_services/derivation_twin/probe.sh`.
- ⛔⛔ **TWO OBVIOUS WAYS TO BUILD THAT A/B PRODUCE A FALSE PASS, AND BOTH WERE MEASURED.**
  (1) `--dump-rule-outcome-counts-json` beside `--parse-dump-ast` is parsed and then dropped: the
  `enable_coverage()` call lives in the `--parse` detail macro, so **no counts file is written and
  both arms come out bare**. (2) `PGEN_REPORT_MEMO_STATS=1` routes the parse but is **not** a
  coverage tell — its aggregate header is byte-identical with and without coverage, and the whole
  visible diff is which members of a tie group the top-30 cutoff prints. ⇒ the flag's own tell is
  the recorder's read-back (`COVERAGE-DUMP-AST: enable_coverage=true exercised_rules=N`), which is
  zero by construction when coverage is off. **If you build an observability A/B, make each arm
  print something only that arm can produce.**
- ✅ **FIXED 2026-08-16 (`ENGINE-UNIVERSAL-SERVICES.22` (e)) — READ THIS BEFORE THE PARAGRAPH
  BELOW.** The memo now stores an INDEX into an append-only side table and a hit pushes ONE tagged
  marker; read-back is a linear multiplicity fold. The file described below dumps in **0.04 s**, the
  full-corpus census is **16 336/16 336 with 0 no-dump**, and the reported numbers are byte-identical
  (the pinned 192-file `entries.tsv` did not move by one byte, and certificate coverage at seed 0 is
  character-identical). ⇒ if a 3.5 dump hangs for you TODAY, it is a NEW defect, not this one.
  The historical account is kept because it is the fastest way to recognise the shape:
- ⛔⛔ **(HISTORICAL) THIS DUMP COULD FAIL TO TERMINATE ON AN INPUT THAT PARSES IN 0.1 s, AND IT WAS
  THE COVERAGE STACK — measured, not suspected (`ENGINE-UNIVERSAL-SERVICES.22`).** `stimuli/sv/subs/Surelog/
  tests/ExponTimeIfElseGen/dut.sv` (**2 787 bytes**) parses BARE in 0.108 s and dumps under **3.4**
  in 0.056 s with 200 975 entries — and under 3.5 it peaks at **13.7 GB RSS inside ONE SECOND** on a
  24 GB machine and never writes a dump. 3.4 and 3.5 take the SAME graph, so the delta is the
  transactional coverage stack alone. WHY: `memoized_call` stores `coverage_stack[checkpoint..]
  .to_vec()` in every MemoEntry and replays it with `extend_from_slice` on every hit, which
  materialises the shared parse DAG as a **TREE** — the memo makes the parse linear by SHARING, and
  the coverage recorder undoes exactly that sharing. Measured growth law on an `else if` ladder
  (`docs/tasks/artifacts/engine_universal_services/coverage_stack_blowup/probe.sh`): rule entries
  **LINEAR** (+19 295 per arm, constant) while the coverage stack is **EXPONENTIAL (×4.14 per
  arm)**, reaching **353 005 042** slots at 7 arms; the corpus file carries 10, extrapolating to
  ~93 GB. ⇒ ⛔ **do not answer a 3.5 hang with a bigger timeout** — no timeout is large enough. If
  3.5 hangs, take the measurement with **3.4** (which has no coverage stack) and say which columns
  you therefore do not have. ⭐ The general lesson outlived the defect:
  [[an-observer-that-replays-a-memoized-result-turns-the-dag-back-into-a-tree]].
- ⛔⛔ **AND THAT BREAKS `raw − committed` AS A GENERAL IDENTITY — THIS HALF IS *NOT* FIXED, AND THE
  FIX IS WHAT PROVES IT.** Making the true multiplicity computable is exactly what let it be
  measured; the sign caveat below therefore stands and is now checkable rather than latent.** Until `SV-CORPUS-GRAD.13e.12`(d) (`-0336`) the docstring above READ
  *"`raw − committed` = the rule's FAILED-speculation entries"* — in **ten** source sites, one of
  them emitted into every generated parser — and it holds only while memo
  REPLAY is negligible; all ten now state the occurrence-oracle rule and name `committed_overshoot`. It is not an invariant: `committed` is `coverage_stack.len()` folded per
  rule, so a memo hit re-appends a whole cached subtree that the parser never re-entered, while
  `raw` counts real invocations only. Measured on the ladder above, `committed / entries` runs
  **0.62× → 2 173.88×** across 8 rungs — i.e. `raw − committed` goes NEGATIVE. It is positive on
  all 192 rows of the pinned parse-cost sample, and that is an empirical fact about those files,
  ⛔ **not a guarantee**. ⚠️ Until `.22`(e) the sample was additionally selected from a census that
  DROPPED exactly the file where it fails; the census is now complete (16 336/16 336), so that
  particular blind spot is closed — the identity is still not one. ⛔⛔ **AND OVER THE WHOLE CORPUS
  THE SIGN IS NOW NEGATIVE, MEASURED**: `entries 899 264 997` vs `committed 5 682 584 657` ⇒
  `entries − committed = −4 783 319 660`, i.e. `committed/entries = 6.32×`. Before the fix the same
  subtraction was POSITIVE (+864 629 799) only because the dominant file was being dropped. ⇒ this
  is no longer a synthetic-ladder hazard; a corpus-wide failed-speculation figure computed this way
  is now flatly wrong. Before quoting a failed-speculation percentage, check the sign.

### 3.6 Per-rule memo INSERT / EVICT / REPLAY census — "is the memo actually serving this rule?"
- **WHAT:** `docs/tasks/artifacts/sv_corpus_grad/memo_insert_evict_census.py` — splits a parse's memo
  activity per rule into **success inserts**, **stale-tainted evictions**, **success replays** and
  **failure hits**. Needs no engine change: the generated `memoized_call` already logs every memo
  transition at `PGEN_TRACE_VERBOSITY=debug`, keyed by numeric rule id; the script joins those lines
  against the parser's own `RULE_NAMES` table. `SV-CORPUS-GRAD.11a`.
- **WHEN:** ⛔ whenever a rule looks memo-served but the parse is still super-linear, and **before
  concluding anything from `rule_memo_hit_counts` (3.5)** — that field **FUSES three different memo
  paths** (replayed success, cached clean failure, cached tainted failure). The distinction is not
  academic: `conditional_statement` reports **208 hits** on the `.11a` chain at n=6, and **all 208
  are cached FAILURES with 0 success replays**. Reading the fused counter as "the memo already
  collapses this rule" is exactly the wrong conclusion, and it was drawn once (`-0194`, corrected by
  `-0195`).
- **HOW:**
  ```bash
  PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe --parse systemverilog \
      in.sv --profile sv_2017 --trace --trace-log-file t.log
  ./rust/target/release/parseability_probe --parse systemverilog in.sv \
      --profile sv_2017 --dump-rule-outcome-counts-json oc.json
  python3 docs/tasks/artifacts/sv_corpus_grad/memo_insert_evict_census.py t.log \
      --verify oc.json --rules rule_a,rule_b --top 20
  ```
- **OUTPUT:** a per-rule table over the nine memo transitions + the whole-parse totals. **Success
  replays are the packrat guarantee; everything else is bookkeeping.**
- ⭐ **GROUND TRUTH — it refuses rather than guesses.** `--verify` cross-checks the trace census
  against the independent atomic counters: `miss + hits` must equal `rule_entry_counts` exactly, and
  the id→name join is itself verified (every `RULE_*` const must index its own name). A mismatch
  exits 2 instead of publishing.
- ⛔ **The control is PARTITIONED, and you must know why: NOT EVERY RULE IS MEMOIZED.** A rule
  reached through the generated `inlined_frame_call` helper gets a full observable frame — entry
  counter, coverage push, enter/exit trace — but **no `memoized_call` at all**. On
  `systemverilog.ebnf` that is **663 of 1481 rules across 2871 call sites**, so a flat
  "every rule must balance" control fails on ~305 live rules and teaches you nothing. Strictly
  memoized rules must balance exactly; inlined-reachable rules may only fall short, and the
  shortfall is reported rather than dropped. ⚠️ ⇒ *"rule R has a `memoized_call` in its method"* does
  NOT mean R's executed path was memoized — check the inlined set first.
- **ROUTING:** both runs take the PROTOCOL graph (tracing and counters each clear `bare_parse` —
  2.1), which is the correct graph here: it is the one whose `memoized_call` is under study.

### 3.7 The SV parse-cost RATCHET — "did the whole parser get slower, and would anything have told me?"
- **WHAT:** `stimuli/sv/corpus_parse_cost.py` (the instrument) + `scripts/check_parse_cost_ratchet.sh`
  (the standing gate, doctrine `PARSE-COST-RATCHET`). Measures the SV parser's cost over a **pinned
  192-file corpus sample** — 40 heaviest by entries, 40 heaviest by guarded-admission entries, 112 a
  stratified stride guaranteeing all 14 sub-corpora — and refuses if it RISES.
  `ENGINE-UNIVERSAL-SERVICES.20` acceptance (d).
  ⚠️ **`breadth` is 120 REQUESTED / 112 REALIZED**: the request is spent as an equal per-sub-corpus
  quota, so the file holds `14 × (120 // 14)` rows. `40 + 40 + 120` is not the sample's length.
  ⛔ **The `lr` tier was ranked by the PRE-`.21` classifier**, and `.21`(b) re-derived it under the
  corrected one and **DECLINED to adopt**, on a measurement: `hot` **0/40**, `lr` **5/40**,
  `breadth` **19/112** change, which would move the ratchet's binding baseline **+0.40 %** to buy
  **+0.45 %** family coverage. Declared in the manifest's own header; re-adjudicate with
  `docs/tasks/artifacts/engine_universal_services/sample_rederivation/compare_sample.py` (4 legs,
  incl. an external oracle holding the fresh census to the baseline's `entries.tsv`).
- **WHEN:** ⛔ before and after ANY change that can touch the parse hot path — a grammar edit, a
  codegen change, a left-recursion admission policy, a memo change. Also the first thing to read when
  asking *"is the parser slower than it was?"*
- **WHY IT EXISTS:** `.17` slice 9's guarded LR admission shipped and every gate in the repository
  stayed GREEN, because nothing measured parse cost at all. Its deterministic cost, measured
  afterwards: **+10.59 % rule entries**. ⛔ Its *wall-clock* cost was published as **+24.3 %** and is
  **REFUTED** — see the blind-spot block below and `.20` slice 5.
- **HOW:**
  ```bash
  bash scripts/check_parse_cost_ratchet.sh                    # tier 1, all five arms, ~2 s
  make -C rust SHELL=/bin/bash sv_parse_cost_ratchet          # the full ratchet, ~2.5 min
  make -C rust SHELL=/bin/bash sv_parse_cost_rebaseline       # promote a new baseline (deliberate)
  make -C rust SHELL=/bin/bash sv_parse_cost_family_share     # re-derive the family share, ~70 s
  python3 stimuli/sv/corpus_parse_cost.py --verify-probe-fingerprint   # which parser is IN the probe?
  ```
- **OUTPUT:** `docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/` — `cost.md` (the
  byte-compared report), `entries.tsv` (per-file), `rule_costs.tsv` (**per-rule**, 4 columns,
  `SV-CORPUS-GRAD.13c.2w`), `advisory.json` (wall clock), `family_share.json`
  (the corpus-wide LR-family share + the four identity rows it is a function of). A tier-2 run also
  writes `rule_graph.json` — the measured grammar's rule-reference graph — into its SCRATCH dir; it
  is deliberately NOT promoted, being an exact function of a tracked grammar.
  ⭐ **Those five are LOCAL files since `REPO-HYGIENE.3` (2026-11-19), ignored by Git.** What Git holds of a
  baseline is one line of `adopted_baselines.tsv` beside them: the day, the four identity digests, the three
  binding totals, and the sha256 of `entries.tsv`, `rule_costs.tsv` and `cost.md`. The gate reads the identity
  from the last line, so tier 1 is evaluated on a checkout that has none of the files; a local file that is not
  the one the line names is a breach (`is NOT the adopted baseline`); a re-measure of an unmoved tree writes the
  absent ones back and says `WRITTEN`; a re-measure that was asked for and cannot run exits 2. The rebaseline
  writes the files and appends the line together, and keeps what it replaced under
  `rust/target/parse_cost_ratchet/previous_baseline/`: the commit of an adoption is that one line.
  `python3 scripts/parse_cost_baseline_record.py last` prints the adopted baseline; `--self-test` is run on every
  commit through `SV-CEREMONY-INSTRUMENTS`.
- ⭐⭐ **A RISE CAN BE ACCEPTED, BUT ONLY BY A CODED PREDICATE THAT IS RE-DERIVED**
  (`ENGINE-UNIVERSAL-SERVICES.36` + `SV-CORPUS-GRAD.13c.2w`). `accepted_rises.tsv` names one exact
  from/to plus an `invariant` that is CODE in the gate, plus — for a scoped invariant — the
  `introduced` rule set, in a 7th column so a row cannot silently widen its own scope. Four are
  coded: `pure_memo_lookups` (Δentries == Δmemo ∧ Δcommitted == 0),
  `unmatched_terminal_alternatives` and `unmatched_lookahead_terminals` (Δentries == 2·Δmemo ∧
  Δcommitted == 0), and **`contained_in_introduced_subgraph`** — the first that is not an identity
  over three totals. It reads `rule_costs.tsv` and asks: Δcommitted ≤ 0, no rule's entries FELL, and
  every rule whose entries ROSE is reachable, in the measured grammar's own reference graph, from
  one of the `introduced` rules. ⛔ Three totals cannot distinguish *"the added alternative
  speculates inside its own sub-graph"* from *"the parser now speculates everywhere"* — which is
  why `SV-0065`'s `Δentries/Δmemo = 1.893` fits no identity and a fourth would be numerology.
  ⭐ ONE implementation, `scripts/parse_cost_containment.py`, imported by the gate and adapted by
  the arm toolkit's `containment.py`; ⚠️ measured rules the eliminator SYNTHESISED (`_lr_*`) are
  folded onto their source rule by asking the GRAPH, and an unplaceable rule REFUSES the whole
  verdict rather than being dropped — **67 of 1 077** on the tracked arm.
  ⚠️ **HONEST BOUND**: containment says the rise is CONFINED to the construct that caused it, never
  that it was UNAVOIDABLE. Only another ARM (3.7b) can say that.
  **Refusals proven:** `docs/tasks/artifacts/sv_corpus_grad/containment_invariant/probe.sh`.
- ⭐ **`guarded_typed_reading` (`ENGINE-UNIVERSAL-SERVICES.105`, `SV-CORPUS-GRAD.3.60`, release `1.0.230`) — the arm for a
  POSITIVE lookahead on a reading the grammar always offered.** `data_type_or_implicit_declared := data_type &( declaration_identifier
  | hash ) | implicit_data_type`: the typed arm admitted only where a declarator follows, so a visible typedef name before `=` `;` `,`
  `)` falls to the implicit sibling. Three things move and nothing else may — a RENAME (the copied reading rises by exactly what the
  reading it replaces falls, `±2,355` entries / `±1,664` committed), the guard's LOOKUPS (parsed once, replayed by the declarator:
  `declaration_identifier +2,141` entries, `non_keyword_identifier +2,141` memo hits, the terminal tries) and the KEPT PUSHES of the
  successful positive lookahead (`committed +990` on the subject, counted again on replay — C3-B). The row declares the introduced
  reading, `=the_replaced_reading`, `!the_guard_subjects` and, optionally, `~the_hosts` whose own spelling carries a guard in
  place (their own frames may move — a guarded arm answered from the memo instead of re-parsed — and are admitted for the host
  alone, never its sub-graph); clause (5) bounds the committed rise outside the introduced reading by
  the guards' own entries — ⛔ **that clause is what refuses the twin-ALTERNATIVE spelling of the same widening**: the engine derives
  EVERY alternative (a longest-match tournament, first on a tie), so an implicit twin re-derives each typed declaration it also
  matches — measured `committed +3.41 %`, `br_gh330.v` `+127,080` on `+245` entries, both function bodies parsed twice. ⚠️ HONEST
  BOUND: a cheaper guard is an ARM's question (3.7b), and `committed` still prices a replay as work (`.101`).
- ⭐ **`reached_files_and_contained_guards` (`ENGINE-UNIVERSAL-SERVICES.110`, `SV-CORPUS-GRAD.27`, release `1.0.239`) — the arm
  for a WIDENING THAT ALSO GUARDS A SITE EVERYWHERE.** The wildcard type escape let 170 corpus files parse (three sampled
  files flipped, five stopped further — their trees commit) and put a lookahead in front of every `data_type_or_implicit`
  entry, so every sampled import file paid the guard's identifier lookups: `advanced_files_only` needs every other file
  byte-identical, containment refuses a committed rise, and the third candidate read `committed +2.87 %` with all 192
  sampled files moved. Costs are ADDITIVE over files (Σ per-rule = Σ per-file, exactly, on the tracked baseline), so the
  predicate DERIVES the REACHED set from the per-file table (advanced, or `new_rule_commits` > 0 — commits of
  rules the baseline table does not know — or `reach_marker_entries` > 0 — commits of the pre-existing rules
  `reach_markers.tsv` names, because a guard that fires by refusing commits nothing), takes a per-leaf subset artifact
  (`parse_cost_ratchet/reached_subsets/<leaf>/`: `manifest.tsv`, `base_rule_costs.tsv`, `new_rule_costs.tsv` — the
  instrument run with `--manifest <subset> --probe <parser>` under the baseline probe and the new one), REFUSES it unless
  its file list is the derived set and its sums reconcile with the per-file sums on every metric for both parsers,
  subtracts it from the whole sample, and requires every rule not reachable from `introduced` to do no more work on
  the files the change did not reach (entries and committed byte-identical, memo hits not fallen). Its FIRST evaluation failed on 60 escaped rules and was right: the
  `net_port_header` split's second arm ran at every directed port under `longest_match` (+1,266 entries on
  `data_type_or_implicit_declared` in files with no import) — made `ordered`; its second caught a shape that read the
  store before looking for an identifier, tainting the memo of keyword-typed ports (`memo_store_tainted`) — the
  shapes now open with `&( declaration_identifier )`. Eighteen arms in `--self-test`. Keep the baseline probe: the
  `1.0.238` bytes were still at `rust/target/s371/probe_head` when `.27` needed them; the `reproducibility` gate is what
  makes that binary re-derivable from its commit. ⭐ The subset is a LOCAL OUTPUT (`REPO-HYGIENE.3`, 2026-11-19): it is made
  and read on the host that measures the acceptance, its three tables are declared in `docs/tasks/artifacts/.gitignore`
  when the acceptance is committed, and what Git holds of it is the accepted-rise row and a `provenance.json` beside the
  subset (the day, the instrument's command, the two probes by fingerprint), with its row in
  `docs/tasks/artifacts/HAND_KEPT.tsv`. Once a later baseline is adopted the row's `from` and `to` can no longer be met
  and the subset is read by nothing.
- ⭐ **`deferred_by_functionality_first` (`ENGINE-UNIVERSAL-SERVICES.182`, release `1.0.256`) — the arm for a rise the
  release does not wait for.** The director's ruling (`docs/decisions/feedback_correctness_before_speed.md`) is that a
  refused speed gate does not hold a functional release. This invariant gives that outcome a form and keeps it gated.
  A row holds only while its leaf is an OPEN leaf of its tree (`- ID:` / `Status:` form) whose text names the metric and
  both integers; a closed leaf or a missing number refuses. It explains nothing: the per-rule reading it prints (rules
  new and retired, pre-existing rises and falls, the rise outside the sub-graph that the new rules reach) is for the
  owning leaf (`SV-SPEED.5` for release `1.0.256`) and decides nothing. Controls: two positives, six refusals, the leaf
  reader. The same leaf fixed `_net_of_retired_work_verdict`, which raised `KeyError` on a rule a change retired.
- ⭐⭐ **TIER 1 IS FIVE ARMS, NOT ONE.** (1) baseline identity; (2) `--verify-families` — every
  generated parser's declared `_lr` names are classified (0.1 s); (3) `--verify-family-share` — the
  published corpus share is re-hashed against its canonical derivation (~1 s); (4) co-publication —
  every designated live surface carries that derived pair; (5) `--verify-probe-fingerprint` — the
  PROBE is asked which generated parser it was compiled against (0.02 s). Arms 2-4 were on demand or
  ungated before `.21` (f), which is why the bound below could go stale in four documents at once.
  Their refusals are proven by
  `docs/tasks/artifacts/engine_universal_services/family_share_gate/probe.sh` (**11/11**, incl. a
  RED arm replaying the pre-`.21` classifier, and two added by `.26` for the leg that holds the
  artifact's RAW COUNTS to the share it declares).
- ⭐⭐ **ARM 5 — THE FOUR IDENTITY ROWS ARE ALL SOURCES; ARM 5 IS THE EXECUTABLE (`.24`).** Grammar,
  generated parser, instrument and sampled inputs are inputs; the numbers are produced by
  `rust/target/release/parseability_probe`, an **untracked build artifact** nothing hashed and
  nothing tied to the parser it was compiled from. `.20` slice 4 built one from a guard-suppressed
  experimental arm and the gate printed *"the measurement cannot have moved"* while
  `nm … | grep -c _lr_guard` read **0** against a pinned parser declaring **6**.
  ⛔ **It fails in the PASSING direction, which is why it is a refusal and not a footnote:** on four
  sampled files that wrong binary reports **762,345** rule entries where the shipped one reports
  **11,240,430** (**14.7×**), and this ratchet breaches on a RISE — a FALL is a note reading
  *"an improvement — promote it deliberately"*. So the gap invited a rebaseline that would have
  lowered the ratchet permanently to a number no real parser produces.
  **How:** `rust/build.rs` already resolves each generated parser and already `rerun-if-changed`s
  it, so it re-runs exactly when one moves; it now sha256s each and publishes
  `PGEN_<FAMILY>_PARSER_SHA256`, which `parseability_probe --parser-fingerprint` reports as JSON.
  **ZERO generated bytes** — emitting the fingerprint into the parser instead would move every
  artifact and re-baseline everything keyed on them.
  ⚠️ **Tier 1 NOTES, tier 2 REFUSES.** Tier 1 computes no measurement, so a stale probe misleads
  nothing it prints; failing every commit over an untracked build artifact is how a gate teaches
  people to bypass it. Tier 2 measures, so it refuses before the first file.
  ⚠️ **Measuring an experimental arm on purpose:** `PGEN_PARSE_COST_ALLOW_PROBE_MISMATCH=1`
  downgrades the instrument's refusal to a warning and **stamps the mismatch into `advisory.json`**,
  so the result cannot later pass for a baseline. The gate strips it from the environment — the path
  whose output becomes the tracked reference does not get an escape hatch.
- ⭐⭐ **WHAT BINDS, AND WHY IT IS NOT WALL CLOCK.** The binding numbers are exact integers from 3.5 —
  rule entries, COMMITTED entries, memo hits — each verified deterministic across repeated release
  runs AND byte-identical between the debug and release probes. Wall clock is **advisory only**, on a
  wide ±50 % band that never fails the gate: a wall-clock-primary ratchet inherits the very defect
  this leaf demonstrated **twice**. It first published `~11 %` (compared across *"materially faster
  machine conditions"*), corrected that to `+24.3 %` — and `.20` slice 5 then refuted the correction
  too, as a fixed-arm-order artifact. ⛔ Two wall-clock figures, three sessions apart, both wrong,
  neither caught by anything but a re-analysis of their own raw data.
- ⚠️ **THE PROCESS FLOOR IS SUBTRACTED AND RE-MEASURED EVERY RUN, NEVER ASSUMED.** A probe invocation
  costs ~9.8 ms before it parses anything (fork + exec + SV stdlib preload) and the median corpus file
  takes ~18 ms total — so a raw per-file wall-clock number is mostly a measurement of `fork`.
- ⛔ **THE DECLARED BLIND SPOT — A PROPERTY, NOT A NUMBER (`.26`, 2026-08-16).** The counters tick
  only in the PROTOCOL graph (3.4/3.5 ROUTING); the fused `cascade_*` twins — including
  `cascade_match_casting_type_lr_suffix` and friends — tick nothing. And a counter counts **events**:
  a rise in the cost PER event is invisible to it on any graph. That limit is a property of the
  metric, so unlike a measured bound it cannot go stale.
  **Live LR-family share `2.761`** (corpus-entry share %) — the LR-elimination family's share of all
  corpus rule entries. ⭐ **GATED, not quoted** since `.21` acceptance (f): `PARSE-COST-RATCHET`'s
  every-run tier re-hashes the four inputs it is a function of (grammar, generated parser,
  classifier, corpus) against
  `docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/family_share.json`, holds this
  paragraph equal to it, and re-checks that the artifact's own raw counts reproduce it. Re-derive
  with `--rederive-family-share` (~70 s); never by editing the digits here.

  ⛔⛔ **This anchor was the PAIR `2.741/8.9` until `.26`, and the retired half was wrong in BOTH
  its terms.** The factor was `24.3 / 2.741`. The **numerator** — a `+24.3 %` wall-clock regression
  — is REFUTED (`.20` slice 5, `PGEN-ENGINE-UNIVERSAL-SERVICES-0050`): not reproducible from the raw
  data of the runs that produced it, a fixed-arm-order artifact. The **denominator** was the wrong
  quantity independently of that — sensitivity is how much the counter MOVED, not how large the rule
  family is. Measured: the flip moved the binding counters **+10.59 %** (ARM 1 812 963 769 → ARM 2
  899 064 022, `guard_ab_entries.txt`), **3.49× larger** than the family's own 24 644 435 entries, so
  the counters saw that change plainly. The published bound had reasoned the opposite from an
  inference — *"the flip's entry delta is strictly smaller"* — that a tracked artifact in its own
  leaf had already refuted. ⇒ the factor is **retired, not re-computed**: it fails under every
  available reading (0.41× on the point estimate, 1.82× on the most adversarial pairing) and `.20`
  (b) established that no admissible wall-clock figure for the change exists to rebuild it from.
  ⭐ The share itself is a correctly measured quantity and is **unaffected**.

  ⚠️ The share read **0.681 %** (and the retired factor `~35×`) until `ENGINE-UNIVERSAL-SERVICES.21`:
  the classifier counted only `_lr_base`/`_lr_suffix`, so it saw 97 of the parser's **127** LR rule
  names — no `_lr_seed`, and, in a family named for the GUARD, **no `_lr_guard` rule at all** —
  leaving **75.1 %** of the family's entries uncounted. ⚠️ That denominator read **128** until `.21`
  slice 2 and was wrong by one — its own decomposition (97 + 24 `_lr_seed` + 6 `_lr_guard`) already
  summed to 127, and three independent surfaces of the generated parser agree (the `RULE_NAMES`
  registry, the `fn parse_*` names, the string literals). It is now GATED, not carried:
  `python3 stimuli/sv/corpus_parse_cost.py --verify-families` re-derives it across all ten generated
  parsers and refuses on drift. It guards STRUCTURAL work exactly; it does not price the fused
  graph. Neither metric alone is sufficient and the report says so every run.

### 3.7b Parser ARMS — "two spellings of one fix: which is correct, and which is cheaper?"
- **WHAT:** `docs/tasks/artifacts/sv_corpus_grad/strictness_cost_arms/` — build a candidate grammar
  arm, regenerate, rebuild, and measure it, then diff two arms per rule and per file.
  `SV-CORPUS-GRAD.13c.2k`.
  * `apply_arm.py --arm {t_only,designB,designA}` — writes the arm's grammar, DERIVED from HEAD's
    text read out of **git** (never the working tree) and refusing to stack arms. Design A's 45
    call sites come from `raw_identifier_census/census.py` at apply time and the count is asserted.
  * `measure_arm.sh <arm>` — apply → `focus_systemverilog` → `cargo build` → measure → restore.
  * `arm_cost.py --measure --arm N --probe P` / `--compare BASE ARM` — totals, the FULL per-rule
    entry/memo/committed breakdown, and **each file's `accepted` verdict**.
  * `arm_graph.py --arm N` — freezes that arm's grammar reference graph; `containment.py` refuses
    unless the graph's grammar sha equals the arm's.
  * `inline_decision.py` — ⭐ **the one to use**: prints the GENERATOR's own verdict per rule per arm
    (`<class> refs=<n> body_nodes=<n> INLINED|over-budget`) beside the `duplication_cap` it is
    judged against, from `--report-fusibility-census` (5.3).
  * `inline_census.sh` — counts `memoized_call` / `inlined_frame_call` sites in the GENERATED
    parser. ⛔ **These are EMITTED sites after transitive expansion, NOT the decision.** Reading
    them as the decision is a measured error: it made `-0236` explain an arm's +1.78 % as an
    inlining change that the census says never happened (corrected in `-0238`). Use it to see where
    a rule ended up, never to infer why.
  * `arm_verdicts.sh [probe]` — the pinned reproducers' verdicts under whatever probe is on disk.
- **WHEN:** whenever a fix is refused on cost, or two spellings of one change must be compared.
  ⛔ **Before writing "irreducible" anywhere.**
- ⭐⭐ **A DEBUG PROBE IS ENOUGH, AND THAT IS WHAT MAKES THIS AFFORDABLE.** Measured this slice at
  HEAD: the debug and release probes agree on all three binding counters AND on all **1,077** rules,
  delta 0. An arm is then ~3 min of `cargo build` instead of ~22, so three arms cost ~20 minutes.
- ⛔ **CHECK VERDICTS BEFORE COMPARING COSTS.** Two arms that accept different languages have
  incomparable costs. `--compare` prints a per-file verdict diff and says so loudly; schema 1 did
  not record verdicts and a `committed` move of `+51,611` was uninterpretable until it did.
- ⛔⛔ **NEVER PRICE A CALL-GRAPH CHANGE FROM THE OLD CALL GRAPH — and get the mechanism from the
  generator, not from its output.** A rule is INLINED (taking **no memo lookup at all**) while its
  reference count × body size stays under a duplication budget the census names. Measured on this
  fix: moving 45 references carried `identifier` 47 → 1 refs (over-budget ⇒ memoized → INLINED) and
  `non_keyword_identifier` 7 → 52 (INLINED → over-budget ⇒ memo-served at 94.5 % hits) — **both
  rules across the budget, in opposite directions**. ⚠️ The bare-alias arm changed NEITHER decision;
  its rise was redirected speculation. Re-derive with `inline_decision.py`.
- ⛔ **THE ARM BASE IS A PINNED COMMIT.** These arms are transforms of a PRE-FIX grammar, so the
  harness reads `ARM_BASE_COMMIT` (`arm_graph.py`), not `HEAD` — which broke the day the fix landed
  and every anchor moved, i.e. a tracked reproduction script that could no longer reproduce. It
  refused loudly, which is the only reason it was caught.
- ⛔ **AN ARM'S IDENTITY IS ITS PROBE FINGERPRINT, NOT THE TREE.** Every arm file records
  `--parser-fingerprint` and a grammar sha DERIVED from the arm NAME. The first cut derived it from
  the working tree and stamped HEAD's grammar onto a designA measurement —
  `ENGINE-UNIVERSAL-SERVICES.20` slice 4 in miniature.
- ⚠️ **TRAPS THIS DIRECTORY HAS ALREADY PAID FOR** (all three are guarded now): a `parents[]` depth
  one level short (twice — the `accepts_invalid` probe and this driver); `${1:?usage: … {a|b}}`,
  where the first `}` closes the expansion and the arm name arrives as `t_only}`; and a verdict
  check that grepped the probe's message for `/accept/` while the probe echoes a path containing
  the word *"accepts"*. **Use `parseability_probe --parse`'s EXIT CODE: 0 = ACCEPT, 1 = REJECT.**
- **ROUTING:** the counters take the PROTOCOL graph (3.4/3.5), so the fused `cascade_*` twins are
  invisible here exactly as they are to the ratchet (3.7).

### 3.8 Sampling a parse with `/usr/bin/sample` — the ONLY view of the fused graph, and its four traps
- **WHAT:** `/usr/bin/sample <pid> <secs> 1 -f out.txt` on a **BARE** parse. ⭐ This is the only
  instrument in the toolbox that observes the FUSED `cascade_*` graph: every counter-based tool
  (3.1/3.4/3.5/3.6) routes the parse to the PROTOCOL graph by construction, so none of them can see
  the code a production parse actually runs.
- **WHEN:** attributing a *speed* result — above all when a counter says a change is small and the
  clock says it is large. `ENGINE-UNIVERSAL-SERVICES.20` slice 2.
- **HOW:**
  ```bash
  ./rust/target/release/parseability_probe --parse systemverilog big.sv --profile sv_2017 & PID=$!
  sleep 0.3 && /usr/bin/sample $PID 4 1 -f /tmp/prof.txt && wait $PID
  ```
  Pick a file with a multi-second parse; `stimuli/sv/characterization/durations.tsv` sorted on
  column 4 names them.
- ⛔ **TRAP 1 — THE DENOMINATOR IS THE WORKER THREAD, NOT THE PROCESS.** The probe runs the parse on
  a spawned thread (`pgen-parseability-probe`) while the main thread blocks in `__ulock_wait`.
  `sample` reports BOTH at the same count, so dividing by the process total **halves every
  percentage**. Take the non-main thread's root count as the denominator; a main thread that is
  100 % `__ulock_wait` is idle, not work.
- ⛔⛔ **TRAP 2 — SELF-TIME ANSWERS "WHERE IS THE CPU", NOT "WHO CAUSED IT".** Measured on the SV LR
  machinery: **self 1.9 %, inclusive 27.3 %** — a 14× gap. A rule that re-routes a hot path costs
  almost nothing itself and everything underneath. Read `Sort by top of stack` for self-time and the
  `Call graph:` section for inclusive, and when summing an inclusive share count **only the
  OUTERMOST** nodes of the family, or nested frames double-count.
- ⛔⛔⛔ **TRAP 3 — THE LINKER FOLDS THE GENERATED PARSERS TOGETHER, SO A PER-FAMILY SYMBOL NAME CAN
  BE A LIE.** A SystemVerilog parse will attribute samples to
  `generated_parsers::rtl_frontend::…::cascade_error_from_parse` — because the binary contains **10**
  generated families and exactly **one** copy of that helper. The generated helpers are byte-identical
  across families (one codegen template), the linker merges them, and the surviving symbol name is
  arbitrary. ⚠️ It fails **silently and plausibly**: it looks like a cross-parser call.
  **Check before trusting any per-family attribution** — and check the specific symbols your
  conclusion rests on, not the binary in general:
  ```bash
  nm -C rust/target/release/parseability_probe | grep '::<helper>::'    # 1 symbol, N families = FOLDED
  nm -C rust/target/release/parseability_probe | grep -E '_lr_(base|suffix|seed|guard)' \
      | grep -oE 'generated_parsers::[a-z_0-9]+::' | sort | uniq -c     # 165 of 174 are SV's own = SAFE
  ```
  Folding is heaviest on the generic helpers (`cascade_error_from_parse`, `byte_window_lossy`) and
  absent on rule methods carrying family-specific literals (`create_contextual_error`: 9 symbols;
  `memoized_call`: 516).
  ⭐ **The MECHANISM is now proven, not inferred** (`ENGINE-UNIVERSAL-SERVICES.20` slice 4). Symbol
  counts alone cannot separate folding from *"this family's copy was INLINED away, so `sample`
  attributed to the nearest preceding symbol"* — the two make opposite call-graph predictions. Decide
  it with `otool` annotated disassembly, and with the PRE-LINK archive:
  ```bash
  otool -tV -p '<mangled SV caller symbol>' rust/target/release/parseability_probe | grep -A0 'bl\t'
  #   bl __ZN4pgen17generated_parsers12rtl_frontend…cascade_error_from_parse…   <- SV really calls it
  strings -a rust/target/release/deps/libpgen-*.rlib | grep -oE '_ZN4pgen17generated_parsers.*24cascade_error_from_parse17h[0-9a-f]+E' | sort -u | wc -l
  #   9   <- the COMPILER emitted 9 per-family copies; the linked binary has 1 ⇒ the LINKER folded
  ```

- ⛔⛔ **TRAP 4 — A `sample` REPORT HAS FOUR SECTIONS AND ONLY THE FIRST IS A CALL GRAPH.** In order:
  `Call graph:` · `Total number in stack (recursive counted multiple, when >=5):` ·
  `Sort by top of stack, same collapsed (when >= 5):` · `Binary Images:`. Section 2 is **not** a tree
  and its rows are indented like one. Measured (`ENGINE-UNIVERSAL-SERVICES.20` slice 4): a parser
  that stopped at sections 3 and 4 but not at section 2 ingested 694 of its lines as call-graph rows,
  re-parented **14 022** samples, and reported LR self-time at **18.12 %** against a true **2.27 %** —
  **8× wrong**, and wrong in the direction that produced a (false) finding.
  ⭐⭐ **And the obvious ground-truth control cannot catch it.** `sum(self) == worker root count` is a
  CONSERVATION identity; a MISASSIGNMENT conserves the total, so it passes. Two controls that DO work,
  both cheap:
  ```bash
  # C-a (free): self-time is non-negative BY DEFINITION — assert it, and refuse rather than print.
  # C-b (binding): your per-symbol self-time must EQUAL sample's own `Sort by top of stack` table
  #                for every symbol it lists (139-209 symbols/report). That table is an INDEPENDENT
  #                oracle sitting in the same file. Its `>= 5` collapse only hides the tail.
  ```
  ⇒ [[a-conservation-control-cannot-catch-a-misassignment]]. ⚠️ And when a re-derivation disagrees
  with a published number, **the re-derivation is the new instrument and carries the heavier burden
  of proof** — it has been run once.

---

## 4. Certificate-coverage — the `UNKNOWN` / trustworthiness toolbox (`ast_pipeline`)

### 4.1 `--report-certificate-coverage`
- **WHAT:** for every rule, is it covered by a verified unreachability PROOF or a verified reachability WITNESS? Prints `proof/witness/UNKNOWN`. `UNKNOWN=0` with no failures = the objective "trustworthy on this grammar" number.
- **WHEN:** measuring a grammar's trustworthiness; the headline number before/after any grammar or generator change. **Always confirm determinism at seeds 0/7/42.**
- **HOW:**
  ```bash
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --report-certificate-coverage \
    --grammar-profile sv_2017 --entry-rule systemverilog_file --count 40 --seed 0
  ```
- **OUTPUT:** `CERTIFICATE-COVERAGE: … total=1300 witness=1244 UNKNOWN=55 (sample_parse_failures=0, proof_reverify_failures=0)`.
- **DECLARED WITNESSES:** a grammar that writes `@witness: "…"` on a rule gets one more line, `CERTIFICATE-DECLARED-WITNESS: … declared=N held=N refused=N rule_not_committed=N only_declared=N`, and a `DECLARED-WITNESS-REFUSED` or `DECLARED-WITNESS-RULE-NOT-COMMITTED` line for each declaration that does not hold (`ENGINE-UNIVERSAL-SERVICES.148`). `held` under `declared` means a grammar edit broke a declared text: read the named rule first. `only_declared` counts the rules the generator does not reach.
- **PROFILE:** with no `--grammar-profile`, a grammar that declares `@default_profile` is asked under that profile: the filter, the generated parser and the proof pass read the same one, and the answer is the one of the run that names it (`ENGINE-UNIVERSAL-SERVICES.132`). A grammar that declares none is asked with no profile.

### 4.2 `PGEN_CERT_COVERAGE_DUMP_ALL`
- **WHAT:** prints the **full** `UNKNOWN` rule list (the default truncates to "25 of N") plus the `WARNING … NO reach path from the entry` dead-rule-candidate list.
- **WHEN:** Step 0 of the protocol — you need every residual rule by name to categorize them.
- **HOW:** prefix 4.1: `PGEN_CERT_COVERAGE_DUMP_ALL=1 ./rust/target/debug/ast_pipeline … --report-certificate-coverage …`.

### 4.3 `PGEN_CERT_COVERAGE_DEBUG_PROBES`
- **WHAT:** for each targeted `UNKNOWN`, prints a `[plannable-probe] rule='X' parsed=<b> witnessed_target=<b> sample="…"` line — the **forced witness sample** the pass generated and whether it parsed / hit the target.
- **WHEN:** **the WHY tool.** Step 1 of the protocol — tells you *how* each `UNKNOWN` failed.
- **HOW:**
  ```bash
  PGEN_CERT_COVERAGE_DEBUG_PROBES=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
    --report-certificate-coverage --grammar-profile sv_2017 --entry-rule systemverilog_file --count 40 --seed 0 \
    > /tmp/probe.txt 2>&1
  grep "rule='<target>'" /tmp/probe.txt
  echo "parsed=false (malformed/store-gate): $(grep -c 'parsed=false' /tmp/probe.txt)"
  echo "parsed=true witnessed=false (reach gap): $(grep -c 'parsed=true witnessed_target=false' /tmp/probe.txt)"
  ```
- **READING:** `parsed=true witnessed_target=true` = witnessed; `parsed=true witnessed_target=false` = **reach/routing gap**; `parsed=false` = **malformed forced sample** (usually a store-gate rejection — confirm with 2.4).

### 4.4 `PGEN_REACH_PATH_DUMP`
- **WHAT:** prints the BFS hop chain (`reach_hops`) the planner installs to steer generation toward each target — the entry→target rule path + chosen branch per hop.
- **WHEN:** a `parsed=true witnessed_target=false` result — to see *which* path stole the bytes.
- **HOW:** prefix any generation/cert command: `PGEN_REACH_PATH_DUMP=1 ./rust/target/debug/ast_pipeline … 2>&1 | grep -i reach`.
- ⭐ **BRANCH-target plans print too, and a REFUSED plan names WHY** (`SV-CORPUS-GRAD.34`, 2026-09-29). The
  witness pass's `set_reach_plan_forcing_quantifiers` (every `branch::rule::path#i` target — the `.7.4.6.11`
  class-B installer) used to return a bare `false` with no line, so a refused branch target had no dump at all;
  the founding real-grammar class-B unit test was red for twenty releases on exactly such a `false`, and its
  cause took a raw-AST diff of two grammar vintages to read. Now every branch plan prints
  `[reach-path] target='rule@path#i' entry='…' hops=[…] forced_quantifier_sites=[…]` — the hop chain AND the
  `?`/`*` sites it will force — and a refusal prints
  `[reach-path] target='rule@path#i' entry='…' REFUSED: <reason>`, the reason re-checked in the installer's
  own order: the rule is not in the grammar / no node at the path / *the node at 'root/s0/q' in
  'nonrange_variable_lvalue' is not an OR but a rule reference to 'nonrange_lvalue_scope'* (the `.34` line — a
  helper-rule lift moved the OR one hop down) / the branch index is out of range / the target is not
  graph-reachable from the entry (lookahead-only references are not edges). A unit test on the real grammar
  runs under it as `PGEN_REACH_PATH_DUMP=1 cargo test --features "generated_parsers ebnf_dual_run" --lib <name> -- --nocapture`.
- ⛔⛔ **RUN THIS BEFORE YOU BLAME THE PLANNER — a probe SAMPLE cannot tell you what the plan ASKED
  for** (`ENGINE-UNIVERSAL-SERVICES.10`, measured). A `witnessed_target=false` sample shows where
  generation *ended up*; the hop dump shows what it was *instructed to do*. They are different
  instruments and the gap between them is the diagnosis. Reading only the samples produced a
  confident, **wrong** root cause that reached a task leaf *and* a tracked gate contract: SV's two
  `_lr_suffix` residuals were recorded as *"the reach planner cannot route to a rule that did not
  exist when it built its graph"*, when `PGEN_REACH_PATH_DUMP=1` shows a **complete, correct** 21-hop
  chain ending `("bins_selection","root/s3"), ("select_expression","root/s1/q")` — every OR steered,
  the quantifier forced. The real defect was one stack frame away, in the RENDER
  (`generate_quantified` re-forcing its site on every recursive re-entry). ⇒ the cause map below
  splits `parsed=true witnessed=false` into **plan-side** and **render-side**, and this dump is what
  separates them.
- ⭐⭐ **THE HOPS ARE PROFILE-RENDERABLE SINCE `ENGINE-UNIVERSAL-SERVICES.51`, AND THAT CHANGES HOW YOU READ A DUMP.** The BFS used to admit a hop whenever the rule REFERENCED at that site survived the profile filter, without asking whether the ALTERNATIVE containing it could still be rendered — so a plan could route through a branch holding a profile-removed MANDATORY SIBLING, the renderer could not execute it, and the target silently fell back elsewhere. Measured on `systemverilog`/`verilog_2005`: `kw_macromodule_df04b866` planned through `("module_declaration_sv_2017", "root/o2/s1")`, the implicit-port alternative whose `dot_star` the filter removes, while two live sibling routes both accepted. ⇒ **a hop chain that looks complete but whose target never witnesses is no longer explained by "the branch is dead"** — cross-check the hop's branch against `--dump-rule-profiles`' `branch_satisfiable_under` (5.4) before suspecting the planner. ⚠️ The pass PREFERS a renderable route and FALLS BACK to the unpruned walk, so a dump CAN still show a dead branch: that means the target is reachable ONLY that way, which is itself the finding.
- **PAIR IT WITH** `PGEN_TRACE_VERBOSITY=high … | grep "Quantifier decision"` when the path crosses a
  `?`/`*`: a forced site prints `candidates=[1]` (exactly one repeat count, so a downstream failure
  has **no fallback** and propagates to the nearest OR, which *does* fall back — silently). Counting
  those lines is how a runaway forcing loop is caught: 119 at one site in a single probe was the
  `.10` signature, versus 5 after the fix.

### 4.4a `PGEN_REACH_ESCAPE_DUMP`
- **WHAT:** prints the **sibling-escape directives** a reach plan installs — `  [reach-escape] target='X' sites=[("rule", "root/oN"), …]` — one line per installed plan. `PGEN_REACH_PATH_DUMP` (4.4) shows the hops ON the path to the target; this shows the branches forced on rules that are MANDATORY SIBLINGS of those hops, which the plan would otherwise leave to the ordinary generator.
- **WHEN:** any `parsed=true witnessed_target=false` whose hop chain checks out — the **sibling-store-gate** class in Protocol A's cause map. Also the A/B for this mechanism: `sites=[]` for a target means no escape was installed, which is a different failure from an escape that was installed and then overridden.
- **HOW:**
  ```bash
  PGEN_REACH_ESCAPE_DUMP=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
    --report-certificate-coverage --grammar-profile sv_2017 --entry-rule systemverilog_file \
    --count 40 --seed 0 2>&1 | grep "reach-escape.*target='<your rule>'" | sort -u
  ```
- **OUTPUT:** e.g. `[reach-escape] target='known_unscoped_property_identifier' sites=[("ps_checker_identifier", "root/o0")]` — the plan forces `ps_checker_identifier` to render its scoped alternative, because its unscoped one is gated on a `checker_name` fact nothing on the path emits.
- ⛔ **WHY A DUMP AND NOT A COUNTER** (`SV-CORPUS-GRAD.13c.2x.9`(c1)): the first cut of this analysis produced **zero** sites for the very target it was built for, and from outside that is indistinguishable from an escape that fired and was overridden. The cause was a scope error — `StoreGateScope::AnyQuery` counts a `lacks_fact*` gate as unsatisfiable, but an EMPTY STORE SATISFIES IT, so `scoped_checker_identifier` read as gated and the `Or` looked like "every alternative gated, no escape". `StoreGateScope::ParseRejects` (positive gates only) is the scope a *parse* prediction needs. **Off by default ⇒ generation is byte-identical whether it is set or not.**
- **CROSS-CHECK:** pair with `--dump-rule-outcome-counts-json` (3.5) on the probe's own sample and walk the committed counts of the hop chain — the first `0` names the sibling the escape has to steer.

### 4.5 Witness-pass knobs (A/B isolation; default-off / default-floor)
- `PGEN_WITNESS_NO_PURDOM=1` — disable Purdom shortest-derivation ordering (A/B: is the ordering the cause?).
- `PGEN_WITNESS_TIMEOUT_FLOOR_MS` — per-target witness budget floor (default 200 ms); raise to give a deep target more budget.
- `PGEN_GENERATION_STEPS_PER_MS` — steps→time calibration for the step budget.
- `PGEN_CERT_DIVERSE_GENERATION_TIMEOUT_MS` — per-sample deterministic step-budget (B1) for the cert-coverage **PASS-1 diverse pass** (default `4000` ms = 4 000 000 steps). Bounds the diverse generation so a deeply-recursive grammar cannot hang the cert (e.g. `rtl_const_expr` / `conditional_expr` at `--max-depth` 40/48 spin unboundedly without it; the budget cuts them deterministically in ~15 s). The default is far above any well-behaved grammar's per-sample cost (byte-identical cert for the 6 fully-certified grammars + SV at their canonical depths). Set `0` for the legacy unbounded pass deliberately. (CERT-GEN-BUDGET.2.)
- **NOT-depth check:** re-run 4.1 at `--max-depth 24`, `32`, `40`; an unchanged `UNKNOWN` set proves the per-target budget is adequate and the cause is a forcing/store-gate bug, not depth.

### 4.6 `PGEN_CERT_RESIDUAL_CLASSIFICATION`
- **WHAT:** read-only machine classification of the residual `UNKNOWN` set under a dialect profile into `profile_entry_unreachable` (P1: not positively reachable from any DECLARED entry over the active profile-filtered tree, satisfiability-honest edges) / `store_unproducible_under_profile` (P2: a mandatory positive store-gate — `has_fact`/`fact_attribute_equals`/`fact_count_at_least`≥1, never `lacks_fact` — whose kind no live rule can emit, cascaded to fixpoint) / `genuine` (the honest remainder). Reports `DEGRADED-INERT` when a live rule carries `@import_from_library`.
- **WHEN:** adjudicating a profiled residual (e.g. `verilog_2005`'s 327) — which entries are profile-excluded BY CONSTRUCTION vs genuinely actionable. Diagnostic only; headlines/generation untouched (byte-identical with the var unset).
- **HOW:** prefix 4.1; the entry universe = the cert entry + every `--cert-union-config` entry present in the active tree, so pass the alternate entries or an entry-relative cohort (`library_text`, …) will honestly read "unreachable from the single entry":
  ```bash
  PGEN_CERT_RESIDUAL_CLASSIFICATION=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf \
    --report-certificate-coverage --grammar-profile verilog_2005 --entry-rule systemverilog_file \
    --count 40 --seed 0 --cert-union-config sv_multi_entry_root:verilog_2005 --cert-union-config library_text:verilog_2005
  ```
- **OUTPUT:** a `RESIDUAL-CLASSIFICATION` block after the `UNKNOWN` list — the three named lists, with per-rule reasons on the store class (`gate kind 'type_name' unproducible` / `mandatory descent forces '<rule>'` / `stranded by the store fixpoint`). Promotion to per-profile `proof` certificates = `VERILOG-2005-PROFILE.6.7`.

### 4.7 `certificate_coverage()`'s `total` moved — determinism, and how to tell WHICH thing moved
- **WHAT:** `docs/tasks/artifacts/sv_corpus_grad/cert_count_determinism/probe.sh` — de-confounds the two axes a multi-seed gate run leaves tangled. It runs the cert pass **N times at ONE fixed seed** (axis A) and **once per declared seed** (axis B), reading every parameter from the contract the gate reads. Varies on A ⇒ per-process nondeterminism. Stable on A while B moves ⇒ real seed-dependence. Stable on both ⇒ neither, and the variance is not the tool's.
- **WHEN:** ⛔ **the moment a gate prints `signature drift vs seed 0`, and BEFORE forming a hypothesis about the tool.** Also whenever a rule count appears to depend on something that provably cannot move it.
- ⛔⛔ **READ THIS BEFORE BELIEVING THE DRIFT MESSAGE.** `total` is `grammar.rule_order.len()` — a pure function of the loaded grammar. The gate re-reads `$GRAMMAR_FILE` **once per seed** and its determinism signature is ten OUTPUT fields with **no input identity** (`sv_cert_recognized_union_gate.sh:307`; its one identity call at `:177` is hoisted out of the loop and checks the CONTRACT, not the grammar). ⇒ `signature drift` is exactly as consistent with *"the grammar file changed under me between iterations"* as with *"the tool is nondeterministic"*, and a multi-seed run takes minutes — long enough for an ordinary apply/revert of an experimental arm to land inside it. **Measured `.13c.2x.1`: the count is invariant across 3 processes AND 3 seeds on the very arm that exhibited 1434/1433/1433.**
- **HOW:**
  ```bash
  bash docs/tasks/artifacts/sv_corpus_grad/cert_count_determinism/probe.sh      # ~16 min, peak ~841 MB
  bash docs/tasks/artifacts/sv_corpus_grad/cert_count_determinism/gate_input_pin_census.sh
  ```
- **OUTPUT:** `X1-CERT-DETERMINISM: axisA_distinct_totals=<n> axisB_distinct_totals=<n>` plus a named VERDICT (`H1` / `H2` / `NEITHER`); rc `0`/`1`/`2` (`2` = harness pre-flight refused, so nothing was scored). The census prints `GATE-INPUT-PIN-CENSUS: asserts_determinism=5 blind_to_input_change=4`.
- ✅ **THE SV CERT GATE NO LONGER MAKES YOU GUESS** (`SV-CORPUS-GRAD.13c.2x.1` (d)). It digests the grammar **per seed**, records it as `grammar_sha256` in the per-seed JSON, and on drift calls the shared `rust/scripts/lib/drift_attribution.sh`, which prints one of two mutually exclusive verdicts: *the input CHANGED under this run* (naming both digests and the file) or *the input was HELD BYTE-IDENTICAL, so this IS a tool-side finding* (pointing here). ⛔ The digest is **evidence, never a standalone failure condition** — one that failed on its own would fire on a comment-only edit the frontend strips, which is `.13c.2x.4`, where one comment line blocked every commit. **Refusals proven:** `docs/tasks/artifacts/sv_corpus_grad/cert_count_determinism/attribution_probe.sh` (**20/20**). ⚠️ **Honest bound**: the guard has never run inside a real gate execution — that gate refuses in 0 s while its contract is `unconfirmed` — so what is proven is the helper's behaviour plus the wiring, statically. ⛔ **FOUR gates are still BLIND** (`rtl_const_expr_cert_gate`, `verilog_2005_conformance_gate`, `ast_dump_contract_gate`, `duality_hunt_gate`) → `ENGINE-UNIVERSAL-SERVICES.41`.
- ⭐ **ALWAYS PAIR IT WITH A CONTROL THAT MUST GO RED.** Run the identical command against a grammar you know differs by one rule; if the probe cannot tell 1433 from 1434, its "stable" says nothing. And cross-check the delta on instruments that share no code — `--lint-grammar`'s rule count and `parse_cost_containment.py --graph`'s graph size both moved by exactly +1 for the same one-rule patch, which is what turns *repeatable* into *correct*.
- ⚠️ **It needs NO regeneration.** The cert pass reads the `.ebnf` directly; only WITNESS verification touches the generated parser, and `total` does not depend on it — so this runs against any grammar copy, in ~16 min, at any commit. The leaf that opened the question assumed the opposite and blocked itself for two sessions on a 25-minute regeneration it never needed.

---

### 4.8 `sample_parse_failures > 0` — the three-way triage (`cert_sample_failures/triage.py`)
- **WHAT:** `docs/tasks/artifacts/sv_corpus_grad/cert_sample_failures/triage.py` cuts every `SAMPLE-PARSE FAILURES`
  sample out of 4.1's logs BYTE-EXACT (`N bytes` after its header, the log read with `newline=""` — a text-mode read
  folds CR LF and shifts every offset) and reads each three ways: the release probe, the interpreter on the committed
  grammar, the interpreter on a `--candidate` grammar. Headline `CERT-SAMPLE-TRIAGE: failures=F engine_divergent=D
  candidate_accepts=A still_refused=R`; exit 1 on any divergence.
- **WHEN:** the moment a certificate reads `sample_parse_failures` above 0 — ⛔ never discount the set. Each refused
  sample is a lexical BOUNDARY the grammar never declared for generation (the parser is right) or a parser DEFECT (the
  text is valid); `systemverilog_preprocessor` `1.0.9`'s first build had 101 over 32 seeds and they held three parser
  defects no corpus file contains (`SV-CORPUS-GRAD.13c.2v.16`).
- **HOW:**
  ```bash
  for s in $(seq 0 31); do ./rust/target/debug/ast_pipeline grammars/G.ebnf --report-certificate-coverage \
    --entry-rule E --count 40 --seed $s > rust/target/cert/seed$s.log 2>&1; done
  python3 docs/tasks/artifacts/sv_corpus_grad/cert_sample_failures/triage.py --logs 'rust/target/cert/seed*.log' \
    --grammar grammars/G.ebnf --candidate rust/target/cand/G.ebnf --out rust/target/cert/triage
  ```
  A candidate is a scratch copy of the grammar under the SAME file name (the certificate needs the registered
  parser's name); the stale binary still judges it, and `[>! … ]` is a parse no-op, so a generation-side candidate
  is measured without a rebuild. Bisect each `still_refused` sample to a minimal reproducer and run it on the RELEASED
  parser too: that decides a ledger row (released) from this build's regression.
- **OUTPUT / CAUSE MAP:** `engine_divergent` → the interpreter and the generated parser disagree (§1.5); a sample the
  candidate accepts → a parser fix its rebuild delivers; `still_refused` → re-run the sweep with the candidate: a
  boundary the generation fix removes disappears from the next sweep, a defect does not. The declarations are the
  `[>! … ]` follow restriction (a rule's match is not followed by X — the generator appends a separator X cannot start)
  and, for the end-of-input anchor, the generator's own reading of `\z` (an alternative holding one is drawn only where
  nothing mandatory follows). A rule-level `@sample` renders the rule's text and nothing else: it bypasses every
  restriction below it.

## 5. Static analysis & generation IR (`ast_pipeline`)

### 5.1 `--lint-grammar`
- **WHAT:** static well-formedness report — left-recursion info; HARD-gated errors for non-terminating rules, ordered-choice shadowing (both verdicts are now SELECTION-SEMANTICS-CONDITIONAL: exact-duplicate fires only where the tie-break provably keeps the EARLIER twin — under `@associativity: right`, a later-higher `@priority`, or `@deterministic_group` evaluation-order rotation the engine SELECTS the later twin, so no verdict; under `@associativity: nonassoc` an equal-priority tie fails the whole choice — a distinct "restructure deliberately" verdict since merge/remove would change acceptance (A2.4); fixed-terminal-prefix ONLY on an `@branch_policy: ordered` rule with no branch-phase predicate and no partition rotation — under the default `longest_match`/`priority_first` the later alternative is LIVE (A2.3)), unreachable rules, **undefined references** (a rule referencing a rule never defined — codegen would emit a never-matching stub; the check runs on the UNFILTERED grammar and allowlists codegen's native builtins), unbound fact-kinds, and profile orphans; nullable-repetition warnings; always-succeeds notes — then exits (nonzero on any error-class finding).
- **WHEN:** after any grammar edit; to adjudicate a `no_path`/dead-rule candidate; **"every parse rejects at `furthest_position=0` and nothing points at the cause"** (the undefined-ref signature); "is my grammar well-formed?".
- **HOW:** `./rust/target/debug/ast_pipeline grammars/<g>.ebnf --lint-grammar`.
- ⭐⭐ **THE LEFT-RECURSION VERDICT IS DERIVED FROM THE ELIMINATION PASS, NOT ASSERTED (`GRAMMAR-WELLFORMED.A2.6`).** The lint runs on the **post-elimination** grammar, so a cycle still present is one the pass **declined**, and the headline says exactly that — `left_recursion_eliminated=N` (the pass's own record, and it NAMES the rules) versus `left_recursion_unhandled=M` (a **warning**). Until `A2.6` this class printed *"handled by PGEN's LR elimination + runtime cycle-breaking (informational, not an error)"* about every cycle it found; measured on the shipped SV grammar that sentence was false for **30 of 30** — the pass had rewritten **2** rules. ⛔ An `unhandled` cycle is not merely untidy: the runtime guard does not handle it, it **rejects** same-position re-entry, so those derivations are unreachable. ✅ **AND IT IS NOW RATCHETED (`ENGINE-UNIVERSAL-SERVICES.50`(d), the 29th doctrine `LR-ELIMINATION-RATCHET`)**: a staged grammar edit may not RAISE this counter, compared against the SAME file at `HEAD` — git is the baseline, so there is no artifact to rot and both sides are linted with the same binary. Costs ONE lint whenever the staged grammar reads 0, which is every grammar that generates a parser. ⚠️ Staged-scope-aware on GRAMMARS: an ENGINE change that raises it without touching a grammar is not caught there. The demonstrated case was SV's `casting_type -> constant_primary -> constant_cast -> casting_type` — LRM-legal `int'(2)'(3)` was REJECTED (`ENGINE-UNIVERSAL-SERVICES.13`), and `.17` slice 9's guarded admission **CLOSED it**. ⭐⭐ **THE PER-GRAMMAR COUNTS ARE DERIVED HERE, NEVER STORED — this line used to store them and ROTTED, so it now names the command instead (`DERIVED_STATE_CONTAINMENT.md` R1/R3: a field a command answers EXACTLY is looked up, not written down).** Re-derive all eleven in ~6 s: `for g in grammars/*.ebnf; do ./rust/target/debug/ast_pipeline "$g" --lint-grammar | grep -m1 '^grammar lint:'; done`. ⭐ What is worth reading here is what no single run prints — the INVARIANTS, each of which has survived every re-derivation: **every grammar that ships is `left_recursion_unhandled=0`**; SystemVerilog is the only one with a non-zero INDIRECT count; `ebnf`, whose elimination was *purely* indirect until 2026-12-17 (which is why it was the row that exposed the direct-only headline bug below), has no left recursion any more: its expression grammar of return templates is gone (`LANG-CAPABILITY-AUDIT.10.21`); and the only grammar with survivors is `systemverilog_lrm_profiled_wrapper`. ⛔⛔ **MEASURED ROT, recorded because it is the reason this line stopped storing numbers (`ENGINE-UNIVERSAL-SERVICES.54`).** From 2026-08-21 to 2026-08-26 this bullet published SV `eliminated=5 (2 direct + 3 indirect)` — naming `property_expr (indirect)` — while the tool read **`4 (2 direct + 2 indirect)`**, across 7 commits with nothing re-deriving it (censused: **0** consumers of `left_recursion_eliminated` in `scripts/`, `rust/scripts/`, `rust/Makefile`, `rust/test_data/`, `.github/`). ⭐ The mover was bisected on a **FIXED binary** over 18 SV grammar revisions, which isolates the GRAMMAR axis from the engine axis: `958fcc24` (`PGEN-SV-CORPUS-GRAD-0261`, leaf `SV-CORPUS-GRAD.13c.2y`, ledger `SV-0066`, release 1.0.193) moved the `implies` property operator out of `prop_primary_sv_2017/2023` into the `prop_until_sv_*` precedence cascade, deleting the `property_expr implies property_expr` alternative — so `property_expr`'s CYCLE ceased to exist rather than stopping being handled. `left_recursion_unhandled` stayed **0** on every one of the 18 revisions ⇒ **a correct consequence of a fix, and no capability was lost.** ⚠️ That is exactly why the census earns no gate: this count moves LEGITIMATELY whenever a cascade is re-factored, so an instrument holding it equal would fire on correct work. The invariant that *is* worth blocking on — `left_recursion_unhandled` rising off 0 — is a **warning** today with exit 0, and its severity is owned by `ENGINE-UNIVERSAL-SERVICES.50`, not by this bullet. ⛔⛔ **THE HEADLINE COUNTED ONLY THE *DIRECT* PASS UNTIL `.27` FIXED IT, so every number this bullet used to publish was an UNDER-count**: `.13` slice 5 added the indirect pass and its outcome fields and never extended the lint call site, which read `eliminated_base_rules` alone. At `.27` (2026-08-16) SV published **2** where the pass had eliminated **5**, and `ebnf` published **0** where it had eliminated **1**. The headline now prints the split — e.g. `left_recursion_eliminated=4 (info — 2 direct + 2 indirect, disjoint by construction)` — and the `[info]` line NAMES the indirect rules, which on a purely-indirect grammar did not print at all before. ⚠️ Those two figures are DATED READINGS illustrating the bug, not current state; run the command above for current state. The ONLY grammar with survivors is `systemverilog_lrm_profiled_wrapper` (**23** unhandled, 4 eliminated), which is the `lrm_extraction_harness` and **not a family** — it also carries 42 profile-orphans, 23 shadowed branches and 5 undefined references, and has never generated a shipped parser. ⛔ The previously published line here (*"SV **30**, wrapper 23, `ebnf` **5**"*) was the PRE-flip state and had gone stale by two of its three numbers; `ebnf` is **0**. ✅ **THAT CONTEST IS RESOLVED (`ENGINE-UNIVERSAL-SERVICES.27`, 2026-08-16) AND `--verify-families` WAS THE CORRECT SIDE.** It reads `generated/ebnf.rs` and finds **6** declared `_lr_*` names (`base=1 seed=1 suffix=4`); the lint said `eliminated=0`. Neither instrument was stale — `generated/ebnf.rs` re-derives **byte-identically** from today's `grammars/ebnf.ebnf` (sha `97c17533…`), so the `.16` seed-divergence hypothesis is REFUTED too. The lint headline was DIRECT-ONLY, and `ebnf` is the only one of the eleven grammars whose elimination is *purely* indirect, so it was the only row where the omission read as *"nothing was eliminated"* — SV's non-zero direct count masked its own three. `--report-indirect-lr-plan` named it all along: `indirect_eliminated_base_rules=1 … ✅ absorbed at 'return_expression'`. The full join was **11 of 11 consistent** when `.27` closed it (2026-08-16). ⚠️ LR elimination is CORRECT and CLOSED for everything that ships — what remains open is its **cost**, and ⛔ the `+24.3 % parse time` this line used to name is **REFUTED** (`ENGINE-UNIVERSAL-SERVICES.20` slice 5): the measured, deterministic cost is **+10.59 % rule entries**, and no admissible wall-clock figure exists.
- ⭐ **`PGEN_LINT_DUMP_ALL=1` prints EVERY finding of EVERY class** (the per-class print cap is 40; left-recursion's was **10**, and it hid 20 of SV's 30 — the sweep that found `A2.6` had to go around the instrument). The truncation line now names the escape:
  ```bash
  PGEN_LINT_DUMP_ALL=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --lint-grammar
  #   [warn]  … rule 'casting_type' is left-recursive (cycle: …) and PGEN's LR-elimination pass did NOT eliminate it …
  #   [note]  ... and 12 more always-succeeds-alternative notes (set PGEN_LINT_DUMP_ALL=1 to print all 52)
  ```
- ⭐ **`profile_orphans` and the `profiles=[…]` it prints are read off the UNFILTERED grammar widened
  by `@default_profile`** (`ENGINE-UNIVERSAL-SERVICES.47`, 2026-09-30). Before that the arm read the
  grammar AFTER the load-time profile filter, so on a grammar declaring a default (regex, vhdl) the
  gated rules and their `@profiles` lists were already gone: regex linted `profile_orphans=0 (error;
  profiles=[])` — an EMPTY universe on which the arm's own `>= 2` guard skipped it, an unevaluated
  ERROR-class counter reading as a clean grammar. Now regex reads `profiles=["pcre2", "relaxed"]` and
  is evaluated (0 orphans); vhdl reads `profiles=["vhdl_1076_2019"]`, a universe of one with no
  "elsewhere", and is skipped honestly. ⛔ If `profiles=[]` ever prints for a grammar that declares
  `@profiles` or `@default_profile`, the arm did not run — read that before reading the 0. The control
  is `docs/tasks/artifacts/engine_universal_services/profile_gate_neg_lookahead/probe_orphan_context.sh`.
- ⛔ **A LINT-GREEN GRAMMAR CAN STILL FAIL TO COMPILE, and the lint does not know it (measured,
  `SV-CORPUS-GRAD.3.30`, 2026-09-03).** Two rules whose names differ only by case — `udp_sym_x` and
  `udp_sym_X` — lint clean and parse identically at the interpreter (it keys rules by name), and the
  generator then emits ONE `RULE_UDP_SYM_X` constant twice: `error[E0592]: duplicate definitions`,
  six of them, at the debug build. The grammar's hash-suffixed keyword pairs (`kw_s_a0f1490a` /
  `kw_S_02aa629c`; the `x`/`X` pair this note first cited was orphaned by `SV-CORPUS-GRAD.3.63` and
  deleted by `.3.64`, release `1.0.232`) are the standing workaround; name such twins `<name>_upper`.
  ✅ **Since `ENGINE-UNIVERSAL-SERVICES.91` (2026-09-30) the lint REFUSES the class**:
  `case_colliding_rule_names=N (error)` names every group of rules equal under the generator's own
  constant key (`rule_constant_key`, the name uppercased — ONE definition, read by the lint and by
  the generator), and codegen itself refuses such a grammar by rule name before emitting a byte, so
  a grammar that reaches generation past an older lint still fails with the rule names rather than
  at rustc with the constant name. Control: `docs/tasks/artifacts/engine_universal_services/eus91_case_collision/probe.sh`
  (the synthetic pair; the SV grammar with `.3.30`'s spelling restored; every tracked grammar at 0).
  ⇒ after a grammar edit that adds rules, the debug `ast_pipeline` build is still part of the
  measurement for every OTHER class the lint cannot see.

### 5.2 `--dump-gen-ast` (+ `--dump-gen-ast-pretty`)
- **WHAT:** dump the **normalized generation-input AST** — the grammar IR the parser/stimuli generators actually consume (post LR-elimination etc.).
- **WHEN:** "what does the generator actually see?", debugging a codegen/stimuli surprise, diffing IR across a grammar edit.
- **HOW:**
  ```bash
  ./rust/target/debug/ast_pipeline grammars/<g>.ebnf --generate-parser \
    --dump-gen-ast gen_ast.json --dump-gen-ast-pretty --eliminate-left-recursion --output /tmp/p.rs
  ```

### 5.3 `--report-fusibility-census`
- **WHAT:** the DERIVED-SCANNER capability-gate classifier (RGX-0078.5.h STEP-0, `rust/src/ast_pipeline/fusibility_census.rs`) — for every rule of the UNFILTERED grammar, is its subtree compilable to a direct-coded DFA `scan_R(pos)` under the increment-1 strict gate (regular + effect-free + text-folding + policy-encodable + layout-contiguous, each criterion mirroring the engine's own resolution)? Prints per-tier counts (`fusible_token`/`fusible_lookahead`/`not_fusible`, plus `shape_only` = language-encodable but value-blocked), the MAXIMAL fusible roots (future `scan_*` sites), a disqualification histogram, and the grammar's regex-literal ATOM-site count (the `match_regex`/self-hosting surface). With `--fusibility-entry-counts F1,F2,…` (files from 3.4) it prints the measured `FUSIBILITY-ENTRY-SHARE` — the share of real parse entries fusion would eliminate and the implied ceiling (a conservative lower bound). Read-only; verdicts are sound under-approximations.
- **WHEN:** gating/sizing any scanner-fusion or token-DFA work (which rules, how many real entries, what ceiling); asking "why is rule R not token-shaped?" (`PGEN_FUSIBILITY_DUMP_ALL=1` per-rule reasons + per-site verdicts); measuring a grammar's "token-shapedness" as a standing metric; measuring the increment-(ii) MERGED-CHOICE surface (every Or site's token-shaped branch subset + the measured discarded-work kill surface — RGX-0078.5.h.1b); sizing the P2 DEGENERATE-DISPATCH surface (RGX-0078.5.i.3 — which rule-top-level choice sites can byte-switch dispatch with the tournament protocol elided, what blocks the rest, and the measured Or-body-execution exposure); sizing the P1 CASCADE/WRAPPER-INLINING surface (RGX-0078.5.i.4 — which rules are inline-eligible under gates a–d: acyclic + directive-free frame + non-entry + no `@profiles`/`@transform`, with the failing gate NAMED per rule, the wrapper-class split, and the measured frame exposure incl. the memo-hit share P1b would re-execute).
- **HOW:**
  ```bash
  ./rust/target/debug/ast_pipeline grammars/regex.ebnf --report-fusibility-census \
    --fusibility-entry-counts /tmp/c1.json,/tmp/c2.json --fusibility-census-json /tmp/census.json
  # the .5.h.1b merged-choice join (files from 3.5):
  ./rust/target/debug/ast_pipeline grammars/regex.ebnf --report-fusibility-census \
    --fusibility-outcome-counts /tmp/o1.json,/tmp/o2.json
  PGEN_FUSIBILITY_DUMP_ALL=1 ./rust/target/debug/ast_pipeline grammars/regex.ebnf --report-fusibility-census
  ```
- **OUTPUT:** `FUSIBILITY-CENSUS: grammar=regex rules=274 fusible=68 (token=40 lookahead=28) not_fusible=206 (shape_only=75) maximal_roots=57 static_share=24.8%` + the roots list + histogram; with entry counts: `FUSIBILITY-ENTRY-SHARE: … eliminated_below_roots=83 at_roots=495 … ceiling≈1.04x`. Always also prints `CHOICE-SITE-CENSUS: … sites=N with_encodable_subset=M all_encodable=A` (every Or site classified for merged-choice); with outcome counts (3.5): `OUTCOME-SHARE: … total_entries=… committed=… discarded=… (on_encodable=… on_structural=…) ceiling≈…x` — discarded = raw − committed (failed-speculation work), and the kill surface = discarded entries on shape-encodable rules (choice/optional/iteration attempts alike), plus the top choice sites by sole-attributable discarded entries. Always also prints `DEGENERACY-CENSUS: … top_level_sites=N degenerate_dispatch=K` (RGX-0078.5.i.3 — the P2 byte-switch gate per top-level site: all branches first-byte-decided + pairwise-disjoint + terminal-ws-sensitive + no branch predicates/effects; blockers NAMED per site under `PGEN_FUSIBILITY_DUMP_ALL=1`, histogram always) and, with outcome counts, `DEGENERACY-EXPOSURE: … degenerate_site_entries=… committed=… discarded=…` — the Or-body executions the degenerate emission strips of tournament protocol. Always also prints `PREFIX2-CENSUS: … blocked_top_level_sites=N prefix2_dispatchable=K (wildcard_limited=W)` (RGX-0078.5.i.7 D1 — the FIRST₂ two-level-dispatch gate per blocked top-level site: the P2 gates minus first-byte disjointness, plus per shared first byte the admitting subset's second-byte facts RESOLVED and its non-WILDCARD members pairwise-disjoint on byte 2 — a byte-2 WILDCARD member is `len1_possible` (a 1-byte match leaves byte 2 unconstrained), nullable, OR `offset1_rule_entry` (the D1 emission's furthest-position-parity license: a byte-2-refuted attempt could still enter a rule at offset ≥1, so the emitted guard never byte-2-prunes it) — wildcards are legal but kill-capping; blockers + `[PREFIX2]` per site under `PGEN_FUSIBILITY_DUMP_ALL=1`, histogram always) and, with outcome counts, `PREFIX2-EXPOSURE: … prefix2_site_entries=… committed=… discarded=…` — the Or-body executions a two-level byte dispatch strips (byte-1-admitted/byte-2-refuted attempts never entered). Note the LANDED D1 emission is per-BRANCH FIRST₂ prune guards (needing NO byte-2 disjointness), so its kill surface EXCEEDS the census's dispatchable-site model; the census remains the site-level dispatchability instrument. Always also prints `INLINE-CENSUS: … rules=N inline_eligible=K (pass_through=… alternation_leaf=… shaped=…)` (RGX-0078.5.i.4 — the P1 rule-inlining gate: acyclic + directive-free frame + non-entry + no `@profiles`/`@transform`; blocker histogram always, per-rule class/refs/body-size + emission decision under `PGEN_FUSIBILITY_DUMP_ALL=1`) followed by `INLINE-DECISIONS: … decided_under_budget=K over_budget=M (expansion_cap=12 duplication_cap=192)` — the P1a EMISSION decision under the shared code-size budget (`fusibility_census::compute_inline_decisions`, the SAME function codegen consumes, so this report and the emitted parser cannot drift; `decided` rules' call sites receive the rule body inline under `inlined_frame_call`, memo preserved) — and, with outcome counts, `INLINE-EXPOSURE: … eligible_entries=… committed=… discarded=… memo_hits_on_eligible=…` — the collapsible wrapper frames plus the memo-hit share a memo-eliding inline (P1b) would re-execute (hits require dumps from a `.5.i.4`+ parser generation) — plus `INLINE-EXPOSURE-DECIDED: … decided_entries=… committed=… discarded=… memo_hits_on_decided=…` — the same sums restricted to the budget-DECIDED emission plan (`compute_inline_decisions`): the frames the landed P1a emission actually collapses, and the lost-hit surface P1b's memo elision re-executes at the budget. Always also prints `QUANT-SITE-CENSUS: … quantified_sites=N min_zero=M guardable=K (bare_ref=… no_refs=… mixed=…)` (RGX-0078.5.i.7 Q-GUARD — every `Quantified` site classified for FIRST-guarded ATTEMPT ELISION at min-0 sites; the frontier split is the `first_set::quantified_element_frontier` furthest-emulation exactness class the LANDED `-0077` emission consumes — `bare_ref` sites get the guard + the exact `furthest` emulation, `no_refs` sites the guard alone, `mixed` sites stay unguarded: gates = min-0 quantifier + terminal whitespace-sensitivity (the raw-byte peek) + element first-byte-decided via the SHARED `first_set::branch_dispatch_first_bytes` predicate + a Branch-predicate/branch-start-effect-free reachable closure; blockers named per site, histogram always; sites censused at ANY nesting — the elision is local to the quantifier loop, and a min-0 quantifier ALWAYS attempts its element exactly once at the current position, so the furthest-position diagnostic is EXACTLY emulable) and, with outcome counts, `QUANT-EXPOSURE: … attributable_rules=… entries=… committed=… discarded=… | shared_rules=…` — POPULATION-attributed: a rule counts only when EVERY grammar-wide reference occurrence sits under a guardable min-0 site's element subtree (occurrences counted at outermost guardable sites, so nesting never double-counts); honest bounds printed alongside (attributable discards OVER-approximate the kill — byte-1-admitted refutations survive; terminal-only sites are invisible to per-rule counters). Always also prints `CASCADE-CENSUS: … cascade_eligible=N (roots=R internal=I internal_cyclic=C) residual=X boundary_edges=B` (RGX-0078.5.i.7 D2 — the FULL-CASCADE-FOLD gate per rule: can it live INSIDE a fused direct-coded region, i.e. is it EFFECT-FREE (no runtime directive any phase, no mid-sequence inline, no follow restriction) + policy-encodable + free of `@profiles`/`@transform`/value-constraints? Deliberately NOT the scanner tier gate: cycles, layout skips, lookahead, and every `UnifiedReturnAST` value shape are all emittable by a fused *matcher* and are named facts, not blockers; regions root at protocol boundaries, references eligible→ineligible are per-rule `boundary_refs` call-outs; blocker histogram always, per-rule ROOT/internal/BLOCKED verdicts under `PGEN_FUSIBILITY_DUMP_ALL=1`) and, with outcome counts, `CASCADE-EXPOSURE: … internal=… (…%) committed=… discarded=… memo_hits=… | roots=… committed=… | residual=… committed=… | committed_floor=…` — the first-order fold model: internal entries' per-entry protocol is eliminated, root entries become one specialized-function call each, `committed_floor` = the post-fold protocol-paying committed entries (the honest pricing denominator); internal memo hits re-execute (the emission design owns the re-probe boundedness proof). Always also prints `CASCADE-PLAN: … increment=A(acyclic-subregions) sub_roots=S internal=I effect_reaching_fused=E` (RGX-0078.5.i.7 D2-A — the SHARED acyclic-sub-region emission plan `fusibility_census::compute_cascade_emission_plan`, the SAME map codegen consumes so report and emission cannot drift: CYCLIC eligible rules stay protocol boundaries in this increment, sub-roots keep the full protocol frame + the observability-twin dispatch, internal rules run as fused `cascade_*` functions on the bare-parse path, and `effect_reaching` marks rules from whose body an ineligible rule is reachable — the conservative C3-B snapshot/island obligation set; the plan additionally carries `effect_targets` (= ineligible rules ∪ effect_reaching — the per-SITE membership test the LANDED `-0087` emitter uses to pick plain-restore vs `try_parse` speculation and plain-vs-island Or sites); per-rule `[cascade-plan]` verdicts under `PGEN_FUSIBILITY_DUMP_ALL=1`). Always also prints `CASCADE-PLAN-B: … increment=B(cyclic-spine) sub_roots=S internal=I thin_memo=T effect_reaching_fused=E` (RGX-0078.5.i.7 D2-B plan seam — the SAME plan function at the `CyclicSpine` increment, the map the D2-B emitter will consume: EVERY cascade-eligible rule fused, sub-roots = the census's own full-fold roots, `thin_memo` = the cycle-participating fused rules, which carry the epoch-stamped thin memo — ⛔ the session-#49 bound, they never lose memo protection; the effect fixpoint is increment-independent; per-rule `[cascade-plan-b]` verdicts under `PGEN_FUSIBILITY_DUMP_ALL=1`). BOTH cascade emitters ARE LANDED — the emitter consumes the CASCADE-PLAN-B map (D2-B, the cyclic-spine increment): every generated parser carries its full fused graph (acyclic sub-regions + the cyclic spine), entered only on bare parses (see the routing notes at 3.3/3.4/3.5 — any diagnostic consumer routes to the protocol graph automatically); cycle-participating internal rules carry the protocol-mirror recursion guard + the taint-classed thin memo (⛔ the #49 bound — see `ThinMemoEntry`). Always also prints `BOUNDARY-SCANNER-PLAN: … rules=N (text=… span_transform=… shaped_object=…; sub_roots=… residual=…; post_predicates=…) dropped_candidates=M` (RGX-0078.5.i.9 D3 — the SHARED boundary-scanner gate `fusibility_census::compute_boundary_scanner_plan`, the SAME map the scan emitter consumes so report and emission cannot drift: a PLAN-B protocol boundary — sub-root or residual — qualifies iff its text surface is scanner-encodable, its directive residue is within {rule-level matched-text `@transform`, read-only post-phase `@predicate`}, it is non-entry, and its committed value is reproducible per class — `text` = the matched span, `span_transform` = the span-fallback `TransformedTerminal`, `shaped_object` = a static-key `-> {…}` template over plan-rule elements; per-rule `[scanner-plan]` verdicts AND every dropped candidate's NAMED reasons under `PGEN_FUSIBILITY_DUMP_ALL=1`). The D3 scan emitter IS LANDED: per plan rule the generated parser carries a direct-coded frameless `scan_<rule>` serving BARE-path call sites (fused `cascade_*` bodies call it in place of the boundary method; protocol bodies dispatch on `bare_parse`), with exact furthest-position emulation and the protocol twin verbatim — diagnostic dumps are unaffected by construction. The full 11-grammar census + method notes live in the `.5.h.1`/`.5.h.1b`/`.5.i.3`/`.5.i.4`/`.5.i.7`/`.5.i.9` sections of `docs/tasks/RGX-0078.md`.

- ⛔⛔ **A ZERO FROM THE ATTEMPT-ELISION GATES IS THE GATE, NOT THE GRAMMAR — READ THE BLOCKER HISTOGRAM BEFORE CONCLUDING ANYTHING** (`ENGINE-UNIVERSAL-SERVICES.44`(b) step 2, 2026-08-27). On **systemverilog** all four dispatch gates read exactly zero — `DEGENERACY-CENSUS` **0** of 535 top-level sites, `PREFIX2-CENSUS` **0** of 535, `FIRSTK-CENSUS` **0** of 1 934 branches, `QUANT-SITE-CENSUS` **0** of 1 157 min-0 sites — and joined to real outcome counts every `*-EXPOSURE` line reads **0 entries of 18 901 646**. ⭐ It is ONE cause, not four: `terminals skip leading layout (R2 raw-byte peek unsound)` fires on **100 % of every gate's population** (`fusibility_census.rs:1789`/`:1863`/`:2288`, each gated on `classifier.layout.terminals`), because every one of these gates models an emission that peeks the RAW byte at `pos`. `FIRSTK`'s histogram is the clean demonstration — exactly ONE entry, covering all 1 934 branches. ⇒ on ANY layout-skipping grammar these gates report zero BY CONSTRUCTION; they are not measuring its dispatchability, they are declining to look. ⛔ **The RED/GREEN control is mandatory before quoting a zero**: the SAME binary on `grammars/regex.ebnf` reads **60 / 33 / 853 / 102**, which is what makes the SV zero a fact about SystemVerilog rather than a dead census. Re-derive both sides in 36 s: `docs/tasks/artifacts/engine_universal_services/deep_nesting_cliff/census_attempt_elision.sh`.

- ⭐⭐ **AND THE FOLLOW-UP THAT COSTS ZERO RUST BYTES: A/B THE LAYOUT FACET ON A *COPY* OF THE GRAMMAR** (`ENGINE-UNIVERSAL-SERVICES.44`(b) step 3, 2026-08-27). Every one of those gates takes the layout facet as an INPUT (`site_degeneracy_verdict(top_level, layout_terminals, …)`, `branch_dispatch_first_bytes(…, trust_regex_token_bytes)`), and the facet is a GRAMMAR-LEVEL directive — so the hypothetical *"what would these gates say if a raw byte peek were sound here?"* is answered by running the census on the tracked grammar and on a copy carrying one added line, `@whitespace_sensitive: { terminals: true, regex_tokens: true }`. On **systemverilog** the delta is the headroom: `FIRSTK` **0 → 1 906** of 1 934 branches, `PREFIX2` **0 → 249** of 535 sites, `QUANT-SITE` **0 → 317** of 1 157, `PREFIX2-EXPOSURE` **0 → 29.5 %** of a depth-800 workload — and `FIRSTK`'s refusal histogram collapses from `1 934 terminals skip leading layout` to `28 nullable (can match empty)`, so the layout gate alone owns **98.6 %** of the undecided branches. ⛔ **ASSERT the one-line diff in the producer** (`+1 −0`, added line compared verbatim) or the probe silently becomes a different experiment. ⛔ `DEGENERACY` stays **0** even under the flip — its blocker becomes `12 105 first-byte overlap between branches`, which is a grammar fact layout-awareness cannot touch. Producer: `docs/tasks/artifacts/engine_universal_services/deep_nesting_cliff/census_layout_aware_dispatch.sh` (arm A).
- ⛔⛔ **A ZERO THAT A HEALTHY SUBJECT ALSO REPORTS IS A SYMPTOM, NOT A DIAGNOSIS — AND THE CONTROL THAT SETTLES IT IS A DIFFERENT ONE FROM THE INSTRUMENT-IS-ALIVE CONTROL** (`ENGINE-UNIVERSAL-SERVICES.44`(b) step 3, 2026-08-27). The regex control above proves the census is not dead; it does **not** prove the zero is why SystemVerilog is slow, because regex differs from SystemVerilog in TWO ways at once (layout policy AND grammar scale). The control that answers the second question is a family that shares the zero and is FINE: **`json` and `rtl_const_expr` are layout-skipping, report the same zero on all four gates for the same reason, and reject an over-ceiling input at ≈1× their own deepest accepted parse** — while SystemVerilog reads 81–86× and VHDL 199–204× on the same input shape. ⇒ before spending a lane on "make the gate applicable", check whether a subject that already fails the gate is nonetheless healthy. Producer: the same script, arm E (five families, plain FUSED runs, ratios are UPPER bounds because the accept anchor comes from a coarse ladder).
- ⚠️ **A STATIC RANKING OVER A GRAMMAR WITH CLONE FAMILIES RANKS DEAD CODE** (same slice). SystemVerilog carries `_sv_2017`/`_sv_2023` profile twins and LR-elimination seed copies that name IDENTICAL rules, so a purely static "which choice site would elide the most" ranking ties four sites exactly and may pick one entered **4 558** times over its twin entered **601 658** — **379 of 535 top-level sites are never entered at all** on a given input. Cap any such ranking by what the site can ISSUE (`entries(rule) × refuted branches`) and print the never-entered count rather than filtering it silently.

### 5.4 `--dump-rule-profiles`
- **WHAT:** (SV-CORPUS-GRAD.7, parser-agnostic) machine-readable per-profile RULE INVENTORY — for every rule of the UNFILTERED grammar: its declared `@profiles` set (absent = universal) and its DERIVED per-profile satisfiability (`derive_rule_profiles` — the same transitive computation the profile-orphan lint gates on). Deterministic JSON (sorted rules + profile lists).
- **WHEN:** the external-corpus rule-coverage instrument's denominator ("which rules can a corpus run under profile P ever exercise?" — see `stimuli/sv/corpus_rule_coverage.py`); adjudicating whether an unfired/unwitnessed rule is a corpus gap vs N/A-for-profile; auditing a profile-gating edit's satisfiability effect (the `.3.1` interface-class class).
- **HOW:** `./rust/target/debug/ast_pipeline grammars/<g>.ebnf --dump-rule-profiles /tmp/rule_profiles.json`
- ⭐ **`profiles` includes the grammar's `@default_profile`** (`ENGINE-UNIVERSAL-SERVICES.47`): the
  universe is the one the lint's orphan arm and `--report-sample-parity` read, so a grammar with a
  default plus a gated dialect (regex) gets a column for the profile that ships (`pcre2`) beside the
  gated one — under it the `["relaxed"]`-gated rules are `satisfiable_under` nothing, which is the fact
  a consumer sizing "what can a default-profile run exercise" needs. Grammars without a default (the
  SystemVerilog family) are unchanged.
- **OUTPUT:** `{"grammar", "profiles", "rule_count", "rules": {rule: {"declared_profiles": [...]|null, "satisfiable_under": [...]}}}` — for systemverilog: 1,466 rules; satisfiable_under sv_2017=1,343 / sv_2023=1,362 / verilog_2005=1,115 (the sv_2017/v2005 counts equal the cert-coverage canonical totals — the two instruments cross-confirm).
- ⭐⭐ **`branch_satisfiable_under` — the BRANCH-level companion, and the one you want for any per-branch fact** (SV-CORPUS-GRAD.13e.11(a)). Each rule also carries `branch_count` and `branch_satisfiable_under`: **one profile set per TOP-LEVEL ALTERNATIVE, in body order** — the same index space `branch_semantic_annotations` uses, so the two join on the index. Same fixpoint (`derive_branch_profiles` reuses `compute_sat_by_profile`/`node_satisfiable`), so there is no second model to drift; a non-`Or` body yields exactly one entry, so the join is total.
- ⛔⛔ **`satisfiable_under` OVER-REPORTS FOR ANY BRANCH-LEVEL QUESTION, BY CONSTRUCTION — this is the trap the field exists to close.** `@profiles` is RULE-level, so a rule stays live under P as long as SOME alternative survives the filter, while its other alternatives are dead there. **Measured on SystemVerilog:** 43 of the 52 `@sample` annotations are branch-level; joining them against `satisfiable_under` reports **8 defects over 115 checks and all 8 are false positives**, while the branch-level join reports **0 over 101**. The 8 are exactly the 7 `SV-CORPUS-GRAD.13e.9` adjudicated by hand as *"branch DEAD under v2005 — sample honest"* plus the 1 `-0305` created. ⇒ **if your fact is per-branch, join per-branch.**
- ⭐ **THE INVARIANT, which is also the cheapest correctness check on the field:** `node_satisfiable` on an `Or` is exactly *"some alternative is satisfiable"*, so the UNION of a rule's per-branch sets EQUALS its `satisfiable_under` — always. Measured over all **1 537** SV rules: **0 violations**. A consumer can assert it; `derive_branch_profiles_unions_to_the_rule_level_set` pins it.
- ⚠️ **The 5.11 bottom-up trap applies to the branch field VERBATIM** — it is satisfiability (*can this branch derive a string under P*), never reachability (*can a parse ARRIVE here*). Right for a `@sample` join, because a sample is parsed AT its owning rule as the entry; **wrong for any entry-relative claim.**
- **COMPANION — the `@sample`-vs-profile census (SV-CORPUS-GRAD.13e.11(a)):** `docs/tasks/artifacts/sv_corpus_grad/sample_profile_parity/sample_profile_parity.py` — grammar-agnostic; reads the `@sample` population from the NORMALIZED gen-AST (never by grepping the `.ebnf`: an annotation binds to the NEXT rule, and grep over-counts prose — 54→52 on SV, 6→2 on the preprocessor), joins it against `branch_satisfiable_under`, and drives `--interpret-parse` per `(sample × live profile)`. `--join rule` reproduces the wrong join so its cost is a measurement; `--self-test` proves both refusals fire (`arms=2/2`). ~2 m 39 s for SV's 101 checks. A grammar with no `@profiles` reports **NOT EVALUATED, loudly — never a pass**.
  ```bash
  python3 docs/tasks/artifacts/sv_corpus_grad/sample_profile_parity/sample_profile_parity.py \
      --grammar grammars/systemverilog.ebnf --json rust/target/parity.json
  python3 docs/tasks/artifacts/sv_corpus_grad/sample_profile_parity/sample_profile_parity.py --self-test
  ```
- **COMPANION — the LRM-structure lens (SV-CORPUS-GRAD.7b):** `stimuli/sv/corpus_clause_coverage.py` maps the *keyed* corpus (sv-tests `:tags:`, ispras clause-encoded filenames) onto the LRM's own chapter/clause structure — the complement to the rule lens. Reads only the committed adjudication manifests (main + v2005; **no parser run**), deterministic. Answers "which LRM chapters/clauses does the keyed corpus target, and where is the negative-axis gap?" — surfaces parse-bearing chapters with no keyed case and chapters with no keyed `must_reject` (the thinnest axis). NOT a competing coverage % (only ~14% of the universe is clause-keyed; `.7a` owns the authoritative parseable-surface denominator). Output: `stimuli/sv/characterization/clause_coverage.md` + per-clause `.tsv`.

### 5.5 `--report-indirect-lr-plan`
- **WHAT:** (ENGINE-UNIVERSAL-SERVICES.13, `rust/src/ast_pipeline/indirect_lr_plan.rs`) the INDIRECT-left-recursion SURVEY — for every cycle `--lint-grammar` reports as `left_recursion_unhandled`, which rule could absorb the chain (`X := X_lr_base ( X_lr_suffix )*`), what SUFFIX it would iterate, how many CLONE rules that costs, and — the load-bearing column — every **starvation site**: a rule holding the candidate at its left corner with a NON-EMPTY residual, which a greedy non-backtracking `*` can starve. PURE analysis; plans nothing, changes no grammar byte, always rc 0.
- **WHEN:** `--lint-grammar` printed `left_recursion_unhandled=N` and you need to know what a fix would have to DO — ⛔ **the lint names the cycle, never the fix, and the rule it names FIRST is a measured regression to eliminate at**: rewriting SV's `casting_type` turns the accepted `int'(3)` into a rejection (`docs/tasks/artifacts/engine_universal_services/indirect_lr/`, probe P2).
- **HOW:**
  ```bash
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --report-indirect-lr-plan
  PGEN_INDIRECT_LR_DUMP_ALL=1 ./rust/target/debug/ast_pipeline grammars/<g>.ebnf \
    --report-indirect-lr-plan --indirect-lr-plan-json /tmp/survey.json

  # the BEFORE column, on the same binary — hold the grammar at the direct/wrapper-only shape
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --lint-grammar \
    --no-eliminate-indirect-left-recursion

  # the OTHER before column (`.17` slice 9) — the pass runs, but with the pre-flip ADMISSION
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --lint-grammar \
    --indirect-lr-admit-starvation-safe-only
  ```
- ⭐⭐ **`PGEN_INDIRECT_LR_GATE_DUMP=1` — the per-route `@profiles` verdict the pass computes and
  never printed** (`ENGINE-UNIVERSAL-SERVICES.50`(a)). Presence-gated `eprintln!` in the elimination
  pass, so generation is byte-identical when it is unset. One line per route:
  ```bash
  PGEN_INDIRECT_LR_GATE_DUMP=1 ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --lint-grammar 2>&1 \
    | grep '^\[indirect-lr-gate\]'
  #  [indirect-lr-gate] base='casting_type' route=0 verdict=gated hops=12 declaring_hops=3 \
  #                     distinct_lists=3 nested=false intersection=sv_2017 donor=true lists=[…]
  ```
  Verdicts: `unconstrained` (no `@profiles` on the route) · `gated` (a rule on the route declares
  EXACTLY the intersection, so the gate is copied verbatim) · `underivable` (empty intersection —
  sheared, contributes no suffix branch) · ⛔ `REFUSED-CROSSING` (the intersection is not itself a
  declared list, so the whole elimination candidate is abandoned).
- ⛔⛔ **READ `donor=`, NOT `nested=` — and the difference is a measured refutation.** The pass's own
  doc-comment justified its refusal with *"rare by construction — dialect gates nest"*. Censused over
  all 18 tracked grammars, **44 routes: 10 already CROSS** (6 on `systemverilog`) with **0**
  refusals, because a crossing route can still carry a donor: `["sv_2017"]`,
  `["sv_2017","sv_2023"]`, `["sv_2017","verilog_2005"]` cross pairwise and intersect to
  `["sv_2017"]`, which one hop declares. ⇒ nesting is SUFFICIENT for a verbatim donor, never
  necessary, and the protection is coincidental: adding the ONE `@profiles` tag the lint itself
  derives for `constant_cast` moves refusals **0 → 4**, elimination **4 → 3** and
  `left_recursion_unhandled` **0 → 15**, from a single annotation.
- ✅ **`REFUSED-CROSSING` IS NOW UNREACHABLE, AND THE VERDICT IS KEPT AS AN OBSERVABLE**
  (`ENGINE-UNIVERSAL-SERVICES.50`(b)): the pass SYNTHESIZES the intersection onto the clone instead
  of abandoning the candidate, so on that same one-tag grammar `left_recursion_unhandled` goes
  **15 → 0**, `left_recursion_eliminated` **3 → 4** and rules **1513 → 1537** — the synthesized
  clones coming back. ⛔ The dump still prints the verdict because a future refusal would mean a
  route whose constraint cannot be expressed at all, which is worth seeing rather than inferring.
  ⭐ **The per-profile proof on BOTH engines is probe P6** (`.50`(c), 2026-09-30):
  `docs/tasks/artifacts/engine_universal_services/indirect_lr/p6_crossing_profile_gates.ebnf`, six
  rules with `prim_a` gated `["x", "y"]` and `cast_expr` gated `["x", "z"]` on one route. The dump
  reads `route=0 … intersection=x donor=false` (synthesized) and `route=1 … intersection=x,z
  donor=true` (copied verbatim); `probe_profiles.sh` beside it drives 18 (input × profile) cells on
  the generated parser (scratch slot) and the interpreter, holding each to a pre-registered verdict
  AND outer `kind`, and exits nonzero on any disagreement (`P6-CROSSING-GATES: OK …`). ⛔ The `kind`
  column is the load-bearing one: the two suffix routes iterate a byte-identical suffix and differ
  only in the AST they declare, so a gate copied from the wrong donor shows up as a wrong `kind`
  under one profile (`m'(n)` under `z` must read `b`), never as a wrong verdict.


- ⭐ **`--no-eliminate-indirect-left-recursion` is the A/B switch, and it is a MEASUREMENT switch, not a policy one.** A shipped parser is always generated with the pass on. It exists because every left-recursion counter this repository quotes (`--lint-grammar`'s headline, this survey's census) loses its "before" the moment the pass lands, and a before→after taken from two different binaries is not a measurement.
- ⭐⭐ **`--indirect-lr-admit-starvation-safe-only` IS THE SECOND A/B LEVER, AND THE TWO ARE NOT THE SAME QUESTION** (`.17` slice 9). The first asks *"what if the indirect pass never ran?"*; this one asks *"what if it ran with the pre-flip ADMISSION?"* — the criterion every generated parser shipped under up to `PGEN-ENGINE-UNIVERSAL-SERVICES-0030`. Measured on one binary: `systemverilog` `left_recursion_unhandled` **28 under the lever → 0 shipped**, every other family 0 under both. ⛔ **It NARROWS, and a parser built with it REJECTS LRM-legal SystemVerilog** (`8'(1)` in a constant expression). It prints a loud banner at default verbosity for that reason; it is a measurement arm, never a way to build a deliverable, and no `make` target passes it. ⭐ It is also what keeps the `guard_feasibility` and `guard_dry_run` banks measuring their own subject: a census OF THE UNABSORBED KNOTS is empty once the knots are absorbed, and reading that emptiness as "option (iii) is free" would be exactly backwards.
- **OUTPUT:** `=== INDIRECT-LR-SURVEY: '<grammar>' ===`, then per candidate `routes=/seeds=/clone_cost=/verdict=MAY-ABSORB|STARVED`, each route as `path -> base   suffix: …`, and each starvation site. `PGEN_INDIRECT_LR_DUMP_ALL=1` lifts the per-candidate print caps (3 routes / 5 sites / 5 declines).
- ⭐⭐ **The third header line is what the ENGINE DID, not what it could do** (slice 5): `indirect_eliminated_base_rules=/indirect_clone_rules=/indirect_refusals=/indirect_guard_chains=` (the last one `.17` slice 7; ⛔ **it was `0` everywhere until `.17` slice 9 flipped the admission and is now `3` on `systemverilog` and `0` on every other family** — see the census bullet below), then one `✅ absorbed at '<rule>'` per rewrite, one `🛡 guard '<rule>' [<positions>] chain: … (max_hops=N) residual '…'` per synthesized guard chain with its `sites:`/`rules:` line, and one `⛔ REFUSED '<rule>': <reason>` per decline. ⛔ The `🛡` block on the SHIPPED path is `.17` slice 9's own addition and the flip is why it had to exist: before it, a reader was told *how many* guards their parser contains and never *which*. ⛔ Read it FIRST: the survey runs on the POST-elimination grammar, so a knot the pass already absorbed is simply absent from the candidate list, and a candidate still printed `MAY-ABSORB` is one the pass **refused** — the refusal names why, and for a partial shear it prints the surviving cycle path.
- ⭐ **The verdict is calibrated against measured ground truth, in both directions**: on the P1 synthetic it independently calls `prim` MAY-ABSORB (probe P3 accepts all five inputs on both oracles) and `ct` STARVED (probe P2 regresses) — unit-tested in `indirect_lr_plan.rs` so the criterion cannot drift back.
- ⛔ **DECLINES LOUDLY.** The walk only follows a **bare leading rule reference**; a cycle closing through a nullable prefix, a quantifier or a group is listed under `DECLINED` with its reason (`no_bare_left_corner_route`), never silently dropped.
- **Measured, post-slice-9** (the pass absorbs what it can, so these are the RESIDUALS): `ebnf` 5 → **0**, `systemverilog` 30 → **0** (⛔ **28 until `.17` slice 9**, when the flipped admission absorbed the cast/call and property knots at `casting_type` and `property_expr`; before that only `incomplete_class_scoped_type_sv_2023` was absorbed), `systemverilog_lrm_profiled_wrapper` 23 → 23 (its 13 guard-feasible candidates are refused for a missing return annotation under either admission, which is why it is the flip's blast-radius control). Every other grammar was and stays 0.
- ⛔⛔ **`starvation-safe candidates: 0/28` ON SYSTEMVERILOG WAS THE LINE TO READ UNTIL `.17` SLICE 9, and the shipped report now prints `candidates=0` because the knots are absorbed. Pass `--indirect-lr-admit-starvation-safe-only` to see it. It meant UNPLANNABLE, not unplanned.** Every candidate on the cast/call and property knots is transitively starved, so no choice of base rule helps; the blocker is PGEN's **commit-once** combinators (`ENGINE-UNIVERSAL-SERVICES.17` / `.15`), not the route walk. ⛔ **Read "commit-once", not "the greedy `*`"** — `.17` slice 4 measured the CHOICE committing too (one `best_content` winner, losers discarded, `ast_based_generator.rs:5037`), which is a second, independent starvation source; the earlier framing as a quantifier-only asymmetry is superseded ([[project_pgen_gives_back_at_neither_combinator]]).
- ⭐⭐ **`guard-feasible candidates: N/M` IS THE SECOND HEADLINE, and it answers a DIFFERENT question — read both** (`.17` slice 2). The line above says which rules a rewrite may target **today**; this one says which it could target if the eliminator synthesized a **call-site follow-restriction guard** on the sheared clone (`X_guarded := X_lr_base ( X_lr_suffix &( residual ) )* &( residual )` — ⛔ STRUCTURAL and TWO positions since `.17` slice 4; the byte-set single-position form this line used to print is measured dead). A candidate that is `STARVED` **and** guard-feasible is exactly the population that design would unlock. Measured **under `--indirect-lr-admit-starvation-safe-only`** (⛔ since `.17` slice 9 that population IS what the shipped pass absorbs, so a bare report shows `0/0` — an empty census, not a free one): `systemverilog` **0/28 starvation-safe vs 16/28 guard-feasible**, `systemverilog_lrm_profiled_wrapper` **3/18 vs 13/18**. Both remaining SV knots are guard-feasible at their DOMINATORS with one variant each — `constant_primary` (`max_hops=1`) and `property_expr` (`max_hops=0`).
- **Per-candidate `guard:` line and per-site `[guard=… first=… hops=…]` column** — how to read them:
  - `suffix_first=` the FIRST byte set of the suffix the `*` iterates, unioned over ALL routes (one base rule emits one `*`, so one guard must be complete against all of them).
  - `variants=N {…} {…}` the DISTINCT residual byte tests the surviving sites need — the "do two holders of the same clone disagree?" price. 17 of SV's 28 candidates report exactly 1. ⛔⛔ **IT IS A LOWER BOUND ON THE CHAIN COUNT, NOT THE CHAIN COUNT** (`.17` slice 7, measured on the driver's own first pick): it keys on a FIRST **byte set**, which is what the DEAD byte-test form compared, while the shipped guard is a structural sub-parse. `casting_type` reports `variants=1` and the planner emits **2** chains — `tick lparen constant_expression rparen` and `tick lparen expression rparen` share a FIRST set and are different rules. Read the `🛡` lines for the real count.
  - `max_hops=` how many TRANSPARENT rules the guard must be cloned through to reach the `*`. `0` means the holder names the base directly. ⛔⛔ **IT IS A LOWER BOUND ON THE CLONE COUNT** (`.17` slice 7): `hops` is the SHORTEST transparency distance, and the per-site `chain=` beside it is EVERY rule on any transparent path — they disagree wherever transparency BRANCHES. SystemVerilog's dialect twins do exactly that (`primary` reaches `cast` through `primary_sv_2017` AND `primary_sv_2023`, so five rules get cloned where `hops=3` reads as four), and leaving either twin unguarded leaves a live unguarded route to the same starvation. Measured: **6 of 129** SV sites and **5 of 77** wrapper sites (bank D13/D13b). ⇒ price a guard from `chain=`, never from `max_hops`.
  - per-site verdicts: `guardable` (competing, `FIRST(suffix) ⊆ FIRST(residual)` ⇒ the guard refuses the fatal iteration and provably no earlier one) · `no_competition` (disjoint ⇒ **no guard owed**) · `residual_nullable` (the residual can match empty ⇒ the holder cannot starve ⇒ **no guard owed**) · `guard_incomplete` (competing but not contained ⇒ the guard would cut the loop short at an intermediate iteration) · `undecidable` (a FIRST set is `unresolved`, or the suffix is nullable).
  - `chain=a>b>c` (`.17` slice 7) — the RULES a guard would be cloned through for THIS site, deepest first, ending at the base rule. `hops=` is `len(chain)-1` only when the transparency is a simple path; read the bullet above for what the difference costs.
- ⛔⛔ **THE CENSUS IS NOW APPLIED — `.17` SLICE 9 FLIPPED IT, AND THIS BULLET SAID THE OPPOSITE FOR SIX SLICES.** It read *"THE CENSUS IS REPORTED, NOT APPLIED … consulting the guard census there would change which knots get absorbed, i.e. a real parser change owed a two-sided repro ratchet"*. That ratchet was paid and the change landed: the eliminator's criterion is `guard_admissible_candidates()`, a surviving starvation site is closed by an emitted guarded clone chain instead of declining the whole knot, and `generated/systemverilog_parser.rs` is the one artifact that moved (the other 10 byte-identical). ⭐ The check that used to be *"`indirect_guard_chains=` is 0 everywhere"* is now an EXACT-SET check, which is strictly stronger — `casting_type_lr_guard0[loop]`, `casting_type_lr_guard1[loop]`, `property_expr_lr_guard0[loop+trailing]` on `systemverilog` and **0 on every other family** (bank `guard_dry_run` D11/D11a/D11b). A count of 0 could not tell "the criterion holds" from "the pass stopped running"; a set can. ⛔ Any movement in that set — an emptied set, a fourth chain, a moved position — is a shipped-parser change owed a two-sided repro ratchet and a corpus re-measure, in either direction.
- ⭐⭐ **`--indirect-lr-plan-guard-dry-run` ANSWERS THE NEXT QUESTION — *"of the 16, how many actually reach a PLAN?"*** (`.17` slice 3). The census says a guard is EXPRESSIBLE at a candidate; it says nothing about the three refusals that live DOWNSTREAM of the starvation gate (a hop with no declared return annotation, the trial re-lint, the ambiguity comparison), and those are unobservable for a starved candidate because `plan_elimination` is only ever reached from `safe_candidates()`. The flag admits the guard-feasible candidates into the **real** driver on a CLONE and prints what it did. Measured on the shipped grammar **under `--indirect-lr-admit-starvation-safe-only`**: `would_absorb=2 would_refuse=0 clone_rules=24 left_recursive_rule_rows 28 -> 0` — **`casting_type` and `property_expr`, the two DOMINATORS, clear all 28 rows between them**. ⇒ 16 guard-feasible candidates are 16 rules on TWO knots, not 16 rewrites. ⭐⭐ **AND `.17` SLICE 9 TURNED THAT PREDICTION INTO A SHIPPED MEASUREMENT: the flip absorbs exactly those two rules and the real lint reads `left_recursion_unhandled` 28 → 0.** What the dry run predicted is what the pass did, rule for rule — which is the strongest available evidence that this instrument models the driver rather than approximating it. ⛔ Without the lever the dry run now correctly answers `would_absorb=0`: nothing left to unlock, because it shipped. Its verb is `🛡 would guard` where the shipped block's is `🛡 guard`, so a scraper can tell the two apart in one report.
  - ⛔⛔ **`28 -> 0` IS PLAN-STAGE REACHABILITY, NOT CLOSURE — and the reason NARROWED at `.17` slice 7 rather than going away.** Through slice 6 the dry run emitted no guard at all, so the grammar it built was the measured-regressing one (`casting_type` unguarded turns the accepted `int'(3)` into a rejection, probe P2). It now SYNTHESIZES the guarded clone chains — but nothing here generates a parser or runs an input, so no verdict about what the rewritten grammar accepts or rejects is available from this flag at all. Read it next to the `~` exactness result (0 of 129 sites exact), never instead of it.
  - ⭐⭐ **`guard_chains=N guard_rules=M` AND THE `🛡` LINES ARE THE EMISSION** (`.17` slice 7): per chain, the guarded base rule, its `[positions]` (`loop` · `trailing` · `loop+trailing`), the transparent `chain:` of rules cloned, the `residual` both lookaheads test, the holder `sites:` whose left corner was repointed, and every `rules:` name synthesized. Measured on `systemverilog`: `guard_chains=3 guard_rules=6` — `casting_type_lr_guard0/1` `[loop]` and `property_expr_lr_guard0` `[loop+trailing]`, which is slice 5's per-candidate `seed:` verdict reproduced by a different code path. ⭐ Since `.17` slice 9 those same three are what the SHIPPED pass emits, printed by the same renderer under the `guard` verb. ⛔ **Every SV chain is `max_hops=0`** — printed by the tool since slice 9 rather than counted off `chain:` by eye, and mechanised as bank `guard_dry_run` D11c — so the corpus-scale run **never exercises the guarded HOP clone** `X_lr_guard{v}_<hop>`. Its coverage is the unit test `the_guarded_clone_chain_reproduces_the_hand_written_g7_shape` plus the end-to-end `guard_parses` bank (slice 8), and `.17` acceptance (d) is discharged by that measurement rather than by an SV exercise.
  - ⛔ **READ THE `inputs:` LINE FIRST.** `compose_route_template` returns *"nothing to compose"* on a grammar that declares no annotations, so `would_refuse=0` has two readings and only the annotation census separates them: `systemverilog` **1069** annotated rules vs `systemverilog_lrm_profiled_wrapper` **21**. That is also the whole explanation of the wrapper's contrasting `would_absorb=0 would_refuse=13` (every one *"declares no return annotation"*): its body is generated from the LRM Annex A markdown and carries a single `->` line in 148 KB. ⇒ **the two SV views are structurally comparable and NOT annotation-comparable** — the wrapper is the right oracle for `.15`'s scar-tissue argument and the wrong one for any composability question.
  - **Bank:** `docs/tasks/artifacts/engine_universal_services/guard_dry_run/probe.sh` → `GUARD-DRY-RUN: N/N as declared` (the total is DERIVED from the cases that ran — never read a stored one). Opt-in: without the flag the report carries no dry-run section at all.
- ⛔⛔ **`no_competition=0` ON SYSTEMVERILOG IS A FACT ABOUT THE GRAMMAR'S LAYOUT MODEL, NOT A BUG.** `trivia := (line_comment | block_comment)*` (`grammars/systemverilog.ebnf:619`) is nullable and every token is `trivia "X"`, so **`/` is in the FIRST set of every token** and no two token-led sets are ever disjoint. Two consequences: the disjointness refinement cannot fire here, and a byte-test guard is defeated by an intervening comment (`int'(2)/*c*/'(3)`) — sound (it can only fail to fire) but not exhaustive. A trivia-aware guard would have to be a structural lookahead, not a byte test.
- ⛔⛔ **`~` ON A BYTE SET IS THE QUALIFIER ON EVERY `FEASIBLE` ABOVE — feasible means SOUND, not CLOSED.** `~` marks an OVER-APPROXIMATED FIRST set: the guard passes at positions the residual cannot actually start from, so it silently declines to refuse the fatal iteration. It never becomes unsound (`L(X_guarded) ⊆ L(X)` — an over-permissive guard can only fail to fire, never over-accept), but it is not a proof the knot closes. **Measured: 129 of 129 sites on SystemVerilog and 77 of 77 on the wrapper are `~` — not one exact guard exists** (⛔ the denominator read **157** until `.17` slice 5 corrected it: the bank counted lines containing `first=`, and the per-candidate `suffix_first=` summary line carries that substring, so 28 candidate rows were counted as sites — the conclusion is unaffected, every candidate summary is approximated too), for two compounding reasons: `FirstSetSummary::byte_decided` holds only for single-byte-decided shapes so any multi-element residual is approximate by construction, and the nullable `trivia` above puts `/` in every set. ⇒ a trivia-aware STRUCTURAL lookahead, not the byte test, is the form `.17` slice 3 has to price.
- ⭐⭐ **SLICE 4 MEASURED THAT FORM, AND IT WORKS — but a guard on the `*` ALONE IS NOT ENOUGH.** Bank: `docs/tasks/artifacts/engine_universal_services/guard_effectiveness/probe.sh` → `GUARD-EFFECTIVENESS: N/N as declared` (the total is DERIVED by the run — never read a stored one; ⛔ this bullet said **`37/37`** until `.17` slice 8, for a bank that has been 44 rows since slice 6, while the bullet twelve lines below said `44/44` — two numbers for one bank in one section, which is `CI-PARITY-GATE-ROT.29`'s class living in the TOOLBOX rather than in a bank), every row on BOTH oracles, over a synthetic that carries SystemVerilog's own nullable-`trivia` layout model. Three results, and two of them were not on the leaf's map:
  - **The byte form is DEAD, not merely weaker.** `k = n'(n)/*c*/;` — the starvation case with a comment at the iteration boundary — is ACCEPTed by the structural guard and **REJECTed** by the byte guard, because `/` ∈ `FIRST(residual)` makes the byte test pass exactly where it had to refuse. Next to `exact = 0 of 129`, the cheap form is a proof of closure nowhere on SystemVerilog.
  - ⛔⛔ **There is a SECOND starvation, at the CHOICE, and no guard on the `*` can reach it.** `k = t'(n);` starves under the unguarded, byte-guarded and structurally-guarded loops alike, and still starves with the quantifier deleted outright: the over-long match comes from the rewritten base's own SHEARED CLONE winning the holder's alternation. Shipped analogue: `casting_type := simple_type | constant_primary | …` over a `constant_primary` whose post-rewrite base carries the `constant_cast` clone, so `initial k = int'(1);` — accepted today — would REGRESS. ⇒ absorbing at these knots with the loop guard alone trades one defect for another.
  - ⭐⭐ **The repair has TWO POSITIONS on ONE clone, and they close DISJOINT starvations.** `X_guarded := X_lr_base ( X_lr_suffix &( residual ) )* &( residual )`. Per-iteration stops the LOOP at the right count and cannot touch an over-long seed (there the loop runs zero times); trailing refuses an over-long SEED and cannot touch the loop (by then the possessive `*` has committed, with no give-back to a shorter count). Only both together close all six measured shapes, and both are CALL-SITE scoped — a residual-free holder of the same rule breaks under either.
  - ⭐⭐ **AND THE CALL-SITE-SCOPED SHAPE IS NOW BUILT, not just decided** (`.17` slice 6, bank row `g7_guarded_clone_chain`). Until then the ladder proved the two halves and never the combination: `g3` (guard on the SHARED rule) closes all six inputs, `g4` (same guard plus a residual-free holder) REJECTs `k = n;`, and nothing expressed the shape with `g3`'s power and without `g4`'s damage. `g7` is `g4` with ONE difference — the lookaheads moved onto a clone chain:
    ```text
    outer_cast := ct_guard tick lparen lit rparen     # only the holder's LEFT CORNER is repointed
    ct         := kw | prim                           # the originals stay, for the residual-free holder
    prim       := prim_base ( prim_suffix )*
    ct_guard   := kw | prim_guard                     # one guarded clone per TRANSPARENT hop (= guard_hops)
    prim_guard := prim_base ( prim_suffix &( R ) )* &( R )
    ```
    Measured on BOTH oracles: `g7` accepts all six starvation inputs **and** `e7` (`k = n;`), the row `g4` rejects. ⭐ The fallback IS the mechanism — when the trailing guard refuses the over-long seed, `prim_guard` FAILS and `ct_guard`'s other alternative `kw` wins the tournament with the short match, handing the holder its residual back; a guard placed at the holder's own call would have nothing to fall back to. ⇒ this grammar is the rule-for-rule TARGET a guard planner must synthesize.
    ⛔⛔ **READ `g7`'s SIX ACCEPTS CORRECTLY — ONLY `e7` DISCRIMINATES** (corrected by `.17` slice 8, which found it with a plant). `g7` carries `g4`'s two holders, and this bank already runs `g4`/`g5` on `e1`+`e7` ONLY *"because their second alternative absorbs e2–e6 on its own, so those rows would pass under BOTH hypotheses"* — the same is true of `g7`, whose `e1`–`e6` reach `prim` **unguarded** through that alternative. ⇒ on `g7` those six rows prove the guard does NO DAMAGE; the POWER claim rests on the single-holder rungs `g0`/`g2`/`g6`/`g3`, and the discriminating guarded-chain control is `guard_parses/s2_holder_only.ebnf`. Every verdict in this bank is still correct — what was too strong was the sentence about six of them.
- ⭐⭐ **AND SINCE `.17` SLICE 8 THAT TARGET IS HIT BY PGEN ITSELF, EXECUTED — and since `.17` SLICE 9 it is what `make` BUILDS.** Everything above is measured on grammars a PERSON wrote (`g0`–`g7` are hand-eliminated post-rewrite shapes) or on the emitter's generated AST. Slice 8 took the guard-feasible admission all the way to **codegen** behind an opt-in flag so a parser could be built from PGEN's own guarded emission and fed bytes; slice 9 made that admission the shipped one, so the flag inverted into `--indirect-lr-admit-starvation-safe-only` and the bank's arms swapped which one carries it.
  - **Bank:** `docs/tasks/artifacts/engine_universal_services/guard_parses/probe.sh` → `GUARD-PARSES: N/N as declared` (~7 min; the totals, the flip count and the divergence count are all DERIVED by the run). Source grammar `s1_guard_source.ebnf` is **pre-rewrite** — still left recursive, no helper rules, no lookaheads.
  - **What it measures:** two arms over ONE grammar, differing only in the admission. ARM A adds `--indirect-lr-admit-starvation-safe-only` ⇒ `starvation-safe candidates: 0/3`, nothing absorbed, and the generated parser's runtime cycle guard REJECTs the chained casts. ARM B is `make focus_scratch` (shipped) ⇒ `prim` absorbed **and** guarded, and **all seven inputs ACCEPT** — including `k = n;`, the residual-free holder `g4` rejects. **3 GEN rows flip REJECT → ACCEPT**, and the bank FAILS if that count reaches zero. ⛔ **The arms swapped which one carries the flag at `.17` slice 9 and not one expectation moved** — what used to need an opt-in is what `make` now produces, and only the two BANNER rows inverted, because the warning follows the non-shipped policy.
  - ⭐⭐ **It is the only end-to-end exercise of the guarded HOP clone.** Its holder names `ct`, not the base, so `chain: ct > prim` (`max_hops=1`) and PGEN must emit `prim_lr_guard0_ct`; the bank asserts that function is in the COMPILED parser. Every SystemVerilog chain is `max_hops=0`, so no corpus run reaches that rule.
  - ⛔⛔ **The LEVER is not a deliverable path, in whichever direction it points.** `grep -rn "indirect.lr.admit" rust/Makefile scripts/ .github/` returns **0**. The pass prints a warning banner at DEFAULT verbosity when the flag is on — ⛔ and it must be `std::eprintln!`, because `ast_pipeline/mod.rs:513` shadows `eprintln!` with a `pgen_trace_debug!` forwarder, so a bare `eprintln!` anywhere under `ast_pipeline` is invisible unless `PGEN_TRACE_VERBOSITY=debug`. The first draft of that banner was silent for exactly that reason.
  - ⛔ **ARM A is also the smallest `.14` reproducer in the repository**: three rows where `GEN=REJECT INTERP=ACCEPT` on a 20-line grammar, because the generated parser has a runtime cycle guard and the interpreter has none. The bank declares a verdict PER ORACLE rather than failing on disagreement — the only way to measure an un-eliminated arm at all.
- ⛔ **THE CANDIDATE ORDERING CARRIES NO GUARD TERM AND NO SEED TERM.** `indirect_lr_elimination.rs:330-343` sorts by `covered_rules().len()` desc, then `acyclic_alternative_indices.len()` desc, then `clone_cost().len()` asc, then rule-order position — it never reads the guard census. On SystemVerilog the resulting pick (`casting_type`, `max_hops=0`) happens to be the cheaper guard site, which is exactly the condition under which such a coupling ships unnoticed. ⭐ **The model is no longer the blocker — `.17` slice 5 added the seed term (below), so the ordering CAN now be decided against a complete one.** It still is not, and making it so is a parser-behaviour change owed its own slice.
- ⭐⭐ **THE `seed:` LINE IS THE SECOND GUARD POSITION, AND IT IS A DIFFERENT MEASUREMENT FROM `guard:`** (`.17` slice 5). Read both; neither implies the other, and slice 4 measured them closing DISJOINT starvations.
  - `seed_first=` FIRST of the **seed tail** — what the sheared clone chain can consume after its acyclic left corner. ⛔ That is the route suffix **minus the cycle-closing step's residual**, because `clone_rule` DROPS the closing alternative rather than redirecting it, so its residual reaches the `*` and never the seed.
  - `seed_routes=N/M` how many of the candidate's `M` routes contribute such a tail. A route contributes only if the tail is non-empty **and** its clone chain survives the shear — `clone_rule` returns `None` when every alternative of a rule was sheared away. `0/M` means the rewrite introduces **no over-long seed at this base rule**, which is stronger than an empty byte set.
  - per-site `seed=`: `trailing_guard_required` (the seed can eat this holder's residual ⇒ the trailing guard is MANDATORY here) · `no_seed_tail` / `seed_no_competition` / `seed_residual_nullable` (no trailing guard owed) · `seed_undecidable` (a FIRST set is unresolved ⇒ blocks feasibility, exactly as `undecidable` does on the loop).
  - ⛔ There is deliberately **no `seed_incomplete` tier**. The loop guard can cut a chain short at an intermediate iteration; the trailing guard runs once, at rule exit, on a clone reached only from a holder that wants the residual next — so refusing an over-long seed there loses no derivation the holder had.
- ⛔⛔ **AND IT SPLITS SYSTEMVERILOG'S TWO CANDIDATES ON ONE KNOT, WHICH CORRECTS SLICE 4'S OWN SHIPPED ANALOGUE.** Measured: `casting_type` (the driver's actual first pick) `seed_routes=0/10` — **no trailing guard owed**; `constant_primary` `10/10`; `property_expr` `78/80`; `cast` `8/8`. `casting_type`'s routes CLOSE at `cast` / `constant_cast`, each of which has exactly ONE alternative — the cycle-closing one — so the shear leaves no clone and no seed. Ground truth from the REAL eliminator, not the model: the guard dry run's clone set contains `casting_type_lr_seed_constant_primary` and eleven others but **no `casting_type_lr_seed_cast` and no `casting_type_lr_seed_constant_cast`**. ⇒ slice 4's *"`casting_type_lr_base` carries the sheared `constant_cast` clone"* named the wrong base rule; the rule that carries it is `constant_primary`. Slice 4's DECISION (c) — never ship (iii) without the trailing guard — is unaffected and now per-candidate measured: SV **15/28** candidates need it, the wrapper **13/18**, and `ebnf` — the one knot the pass absorbs today — **0/5**.
- ⛔ **A QUANTIFIED GROUP KEEPS ITS PARENTHESES in every rendered residual and suffix** (`.17` slice 2). `( binary_operator … )* ( question … )?` used to print as `binary_operator … * question … ?`, which reads as a MANDATORY leading element — and next to it a `residual_nullable` verdict looks like a tool bug rather than the grammar's own shape. ⛔ **The fix is in `render_elements_display`, NOT in `render_elements`, and the split is load-bearing**: `indirect_lr_elimination.rs:483` decides an ambiguity refusal by comparing `render_elements` output, so parenthesising there would make the pass absorb knots it refuses today. `render_elements` is FROZEN until `.18` gives that check a structural key.
- ⛔ **A TRUNCATED route set REFUSES a guard verdict.** `suffix_first` is a union over routes and every test reads it as an over-approximation; a partial union is an UNDER-approximation, which would make the containment test pass too easily and print a false `FEASIBLE` that nothing downstream could catch. Truncation therefore poisons the summary to `unresolved` ⇒ every site `undecidable` ⇒ candidate BLOCKED. Never fires on a shipped grammar today (widest knot: 80 routes against a 128 budget).
- ⛔⛔ **THE STARVATION CHECK IS TRANSITIVE, and the version that was not shipped a REGRESSION.** A bare-reference alternative (`casting_type := … | constant_primary`) is *consumption*-transparent as well as AST-transparent, so it inherits the base's greed and `cast := casting_type tick lparen expression rparen` starves — `initial k = 8'(1);` went ACCEPT → REJECT while `parameter logic [7:0] K = 8'(1);` still passed. `rules_transparent_to` closes it. ⇒ when reading a `verdict=`, remember a STARVED holder may never name the candidate at all.
- ⛔ **`seeds=0` IS NOT A DISQUALIFICATION.** The direct/wrapper elimination DROPS a left-recursive alternative, so a rule with no acyclic alternative has nothing left to seed from; the indirect transformation CLONES it with the cycle edge sheared, so the seeds come from *under* the cyclic alternative. The `no_acyclic_seed` decline this report used to print was wrong for its own purpose and is gone — it was excluding `constant_primary`, the only rule that DOMINATES SV's cast/call knot (its two clones carry 13 and 14 seeds), which the trial-then-commit check then identified independently.

### 5.5b "Is `generated/` what HEAD's source produces?" — and why `make`'s exit 0 is not the answer

- **WHAT:** `make -C rust SHELL=/bin/bash generated_reproducibility_gate` (doctrine
  `GENERATED-REPRODUCIBILITY`, tier 2) — re-derives all **eleven** artifacts through the tracked recipe and
  demands byte-identity. `bash scripts/check_generated_reproducibility.sh` alone is tier 1 (identity
  only, every commit); `--self-test` fires all **20** refusal arms.
- **WHEN:** after ANY emission-source change, before quoting *"the parser is what HEAD produces"* in
  a release argument, and ⛔ **whenever you have just run a `make` target that was supposed to
  regenerate something**.
- ⛔⛔ **`make` CAN HAND YOU A STALE GENERATOR AT EXIT 0, AND THE LOG WILL NOT SAY SO.** `/usr/bin/make`
  here is **GNU Make 3.81**, which compares mtimes at WHOLE SECONDS, so an emission source rewritten
  in the same second as the last generator build is INVISIBLE and the rule is skipped. Measured
  2026-08-17: the prerequisite was **127.2 ms newer** than `ast_pipeline_bootstrap`,
  `regenerate_generated_parsers` printed `SOTA parser generated:` for all nine artifacts, exited 0,
  and **two of them came out of the PRE-edit emitter**. Generation has been QUIET since
  `CI-PARITY-GATE-ROT.31`, so log volume is no tell either. ⇒ **assert an sha against an arm
  generated by a binary you built directly, never `make`'s exit code.** The `sources → generator
  binary` edge is not covered by `scripts/make_freshness_guard.sh` (`CI-PARITY-GATE-ROT.37`, open).
  ```bash
  rm -f rust/target/debug/ast_pipeline rust/target/debug/ast_pipeline_bootstrap   # the workaround
  make -C rust SHELL=/bin/bash regenerate_generated_parsers
  make -C rust SHELL=/bin/bash generated_reproducibility_gate                     # then PROVE it
  ```
- ⭐ **The gate itself had the mirror-image hole until `ENGINE-UNIVERSAL-SERVICES.32`** and it is
  worth knowing why the fix is shaped as it is: tier 2 re-derived the eight FAMILY artifacts with
  whatever `ast_pipeline` was on disk, so a stale generator produced BOTH sides and byte-identity was
  guaranteed — measured, it printed *"TIER 2 OK — every checked artifact is what HEAD produces"* over
  eight artifacts that were not. It now asks **cargo** (**0.8 s** when the binary is current), and a
  cohort it cannot check reports **TIER 2 PARTIAL** and names it rather than claiming coverage.
- ⚠️ **Read the headline, not the exit code.** `TIER 2 PARTIAL` exits 0 — NOT EVALUATED is not a
  failure — so a caller that keys on `rc` alone cannot tell a full verification from a two-of-ten one.
- ⛔⛔ **AND UNTIL `ENGINE-UNIVERSAL-SERVICES.33` IT MIRRORED THE MAKEFILE'S GENERATOR FLAGS, WHICH IS
  THE PART TO REMEMBER WHEN YOU CHANGE A RECIPE.** Cargo answers *"is this binary current"*; it sees
  the crate, not the recipe — so the flags were a hand-kept copy. Measured before the fix, with a flag
  added to `RUST_GENERATOR` and the artifacts untouched: tier 1 breached (rc 1) → the operator did
  what the message says and ran `--rebaseline` → tier 2 re-derived with the STALE flags, matched, and
  **RECORDED** it (rc 0) → tier 1 went green over a parser `make` would emit at **130 878 616 B**
  against the **143 072 420 B** on disk. ⇒ **a cheap tier that tells you to re-run the oracle inherits
  the oracle's blind spot, and the recording step makes the wrong answer permanent.** The recipe is now
  DERIVED and PRINTED on every tier-2 run — read that line when you are debugging a re-derivation:
  ```text
  generated-reproducibility: recipe DERIVED from rust/Makefile — families: --generate-parser
      --eliminate-left-recursion | annotation pair: --generate-parser --bootstrap-mode --eliminate-left-recursion
  ```
- ⚠️ **`--eliminate-left-recursion` on that line is INERT and will mislead an A/B** (`.34`, open):
  `main.rs:1104` only ever sets a field `PipelineConfig::default()` already sets `true`, and there is
  no negating flag — json / regex / vhdl / systemverilog re-derive **byte-identically** with and
  without it. It cost a slice: a false-pass demonstration built on that flag reproduced a `TIER 2 OK`
  that was **correct behaviour**. If you need a genuinely emission-affecting generator flag for a
  control, `--indirect-lr-admit-starvation-safe-only` moves SystemVerilog by **12 193 804 B**.
- ⚠️ **Eighteen other places in `scripts/` + `rust/scripts/` still spell the recipe by hand, eleven of
  them substituting their parser as a family's SHIPPED one** — census instrument
  `docs/tasks/artifacts/engine_universal_services/es33_makefile_mirror/census.sh`, routed as
  `CI-PARITY-GATE-ROT.38`. All five current differences are the inert flag, so this is *at risk*, not
  wrong today; re-run the census rather than trusting that sentence.

### 5.6 Comparing two GENERATED PARSERS — normalise the embedded `-o` path FIRST

- **WHAT:** not a tool — a **mandatory pre-step** for any comparison of two generated parser artifacts (byte-identity, size delta, `diff`, a codegen-determinism control, an A/B on emitted bytes). Every generated parser writes its own `-o` destination into the emitted source. ⇒ **the artifact's size is a function of its own output path**, and one extra character in the `-o` spelling adds one byte per embedded site.
- ⭐⭐⭐ **THE SITE COUNT IS NOW ZERO — NO GENERATED PARSER EMBEDS ITS OUTPUT PATH AT ALL.** `.31` slice 3 / acceptance (e) corrected what the emitted constant HOLDS: the path was the *wrong label*, because the `Logger` renders it as `[{file}:{line}]` where `line` is `self.position`, an **input byte offset** — so every trace line read `[../generated/json_parser.rs:0]`, a path beside a number that indexes a different file, in the `file:line` shape it violates. The constant now reads `"<grammar> input byte"` (`[systemverilog input byte:113637]`), the path has no consumer left, and the trap this section exists for is **eliminated rather than reduced**. Two `-o` spellings now produce **byte-identical** parsers with nothing to normalise. ⭐ The old value carried no information either: the family is already on the same line twice, as the module path (`pgen::generated_parsers::json::…`) and as the trace component (`[TRACE][generated.json]`). ⛔ **`scripts/compare_generated_parsers.py` is KEPT as a re-introduction TRIPWIRE, not deleted** — `--sites` reports `0` (the correct answer, no longer a refusal) and `GENERATED-REPRODUCIBILITY` breaches on any non-zero. The progression across the three slices: **63 186 → 60 482 → 11 → 0**.
- ⭐⭐ **THE HISTORY, because every number below sits on one of these eras. The count was 1 per artifact after `.31` SLICE 2** (2026-08-17). The path is emitted once, as `const PGEN_SOURCE_LABEL: &str = "<path>";`, and every `Logger::log_*` site references it by name. Before that it was a literal at every site: **36 346** occurrences in the shipped SystemVerilog parser (1 308 456 B, **0.91 %** of the artifact), **33 249** in the narrow-admission arm, **63 186** across the eleven artifacts (**60 482** after `.31` slice 1 deleted the dead class-D bindings). Measured price of the hoist, two arms into a mimic tree: **−1 131 846 bytes (−0.48 %)** across all eleven, of which **−729 426** is SystemVerilog. ⛔ **The trap is REDUCED, not removed** — a 3-character spelling difference now moves an artifact by **3 bytes** where it moved SystemVerilog by **109 038** — so the pre-step below is still mandatory, and the helper still refuses rather than guesses. ⭐ The load-bearing proof that the hoist changed nothing else: ARM 2 with its `const` declaration deleted and every `PGEN_SOURCE_LABEL` token replaced by the literal it declares is **byte-identical to ARM 1 in all eleven artifacts**, so the `file` argument of every diagnostic still receives the same string. Bank: `docs/tasks/artifacts/engine_universal_services/es31_label_hoist/probe.sh` (6 arms, 2 RED-by-design, ~20 min).
- ⭐ **AND THE STATED REASON FOR FORBIDDING `sites × Δlen` DID NOT MATERIALISE, WHICH IS ITSELF A MEASUREMENT.** `.31` acceptance (b) forbade pricing class L by arithmetic because *"`prettyplease` re-wraps lines when a 38-character literal becomes a short identifier"*. Measured: it does not — every log site already occupies its own line, so shortening one argument moves no line break, and the residual in **all eleven** rows is exactly the length of the constant's own declaration line, with nothing left over. The prohibition was still correct: that is a *result*, and it took two arms to learn it. ⇒ price an emission change by generating both arms; quote the arithmetic only as the **check** on a measurement you already took.
- **WHEN:** ⛔ **before you believe ANY byte-level difference between two generated parsers.** If the two arms were not written through a **character-for-character identical `-o` string**, the difference you are reading is at least partly the path. Reproduce the spelling exactly (`rust/Makefile` passes `-o ../generated/<fam>_parser.rs` from `rust/`, 36 chars for SV; an ad-hoc run from the repo root passes `generated/<fam>_parser.rs`, 33 chars), or normalise before comparing.
- **HOW — ⭐ ONE HOME SINCE `ENGINE-UNIVERSAL-SERVICES.25` (c): `scripts/compare_generated_parsers.py`.**
  Do not hand-roll this again; there were three independent copies and the third was written after
  the first defect was recorded.
  ```bash
  python3 scripts/compare_generated_parsers.py --compare armA.rs armB.rs   # rc 0 same / 1 differ / 2 refuse
  python3 scripts/compare_generated_parsers.py --sites    generated/systemverilog_parser.rs   # 0 (was 36346, then 1)
  python3 scripts/compare_generated_parsers.py --spelling generated/systemverilog_parser.rs
  python3 scripts/compare_generated_parsers.py --describe armA.rs           # every derived figure, JSON
  python3 scripts/compare_generated_parsers.py --self-test                  # 8/8, four RED-by-design
  ```
- ⛔⛔ **NEVER TELL A COMPARISON HELPER WHICH PATH TO NORMALISE — IT MUST READ IT OUT OF THE
  ARTIFACT, AND THE REASON IS A SUBSTRING.** `generated/x_parser.rs` (33 chars, the ad-hoc spelling)
  is a SUBSTRING of `../generated/x_parser.rs` (36 chars, what `rust/Makefile` passes). Measured on
  the shipped SV parser, normalising with the short spelling leaves **36 346 `"../<TOKEN>"` residues
  and 0 normalised sites** — it reports success and normalises nothing, and two arms treated that way
  still differ by 3 bytes per site, which reads as *"something other than the path moved"*. The
  helper derives the spelling instead (every generated parser holds **exactly one** distinct
  `"….rs"` literal, 11/11 exact against `grep -oF`) and REFUSES with exit 2 on zero or on ambiguity.
  ⚠️ One further silent-zero variant it removes: a helper that uses its FILE ARGUMENT as the
  spelling reports `path_sites=0` with unnormalised bytes the moment an artifact is read from
  anywhere but its generation path.
  Full record → [[derive-the-comparison-key-from-the-artifact-not-from-the-caller]].
- ⛔ **AND A SEPARATE HAZARD, WHICH IS NOT THIS ONE: A CARRIED COPY OF A DERIVED COUNT.**
  `run_guard_ab_structural.sh`'s block comment published the SV site count as **43 615** for four
  sessions; it is **36 346**, and the script's own tracked output
  (`docs/tasks/artifacts/engine_universal_services/guard_ab_structural.txt`) recorded
  `path_sites=33249 / 36346 / 36291` in the same commit. ⛔⛔ **`.25` slice 1 first published a
  mechanism for that number — *"36 346 × 42 ÷ 35, the right delta over the wrong width"* — and it is
  RETRACTED**: the instrument never mis-computed, and the arithmetic was fitted (the identity needs
  a ratio of exactly `6/5`, and the real arm-2 numerator implies a non-integer denominator). The
  class is **instrument right, prose copy wrong** (`DERIVED_STATE_CONTAINMENT.md` R1/R3, as in
  `CI-PARITY-GATE-ROT.36`) — a *carried* number, not a mis-derived one. ⇒ derive the count with the
  helper above rather than typing it into prose beside the run that already printed it.
- ⚠️ **CHARACTERS ARE NOT BYTES HERE, AND BOTH ARE PUBLISHED SOMEWHERE.** These artifacts carry emoji
  in their trace strings: `generated/systemverilog_parser.rs` is **143 909 594 bytes** and
  **143 801 151 characters** — a 108 443 gap. `wc -c`/`stat` report bytes; Python `len(str)` reports
  characters, which is the basis `.20` slice 3's three-arm table was published on. The helper reports
  `raw_chars`/`raw_bytes` and `normalised_chars`/`normalised_bytes` under separate names, and its
  `--token` argument exists so a caller comparing against an already-published normalised figure can
  ask for the token that figure was produced with instead of silently re-basing it.
- **Doing it by hand anyway** (the helper is strictly better — this is only for reading its guts):
  ```bash
  # count the sites (occurrences, NOT `grep -c` lines, and -F so `.` is not a wildcard)
  grep -oF '../generated/systemverilog_parser.rs' generated/systemverilog_parser.rs | wc -l

  # normalise arm A's spelling to arm B's, then compare — identity, not arithmetic
  LC_ALL=C sed 's|\.\./generated/systemverilog_parser\.rs|generated/systemverilog_parser.rs|g' \
      armA.rs > armA_normalised.rs
  shasum -a 256 armA_normalised.rs armB.rs
  ```
- **OUTPUT:** equal sha256 ⇒ the path was the ONLY difference. ⭐ Demand **identity**, never a matching byte COUNT: a count that matches is equally consistent with *"the path explains every byte"* and *"the path explains N bytes and something else nets to zero"* — that is an illustration, not a test (`docs/CLAIM_VERIFICATION.md` §3 leg 2). The reference instrument, with a RED control proving the comparison can fail, is `docs/tasks/artifacts/engine_universal_services/es19_path_embedding/probe.sh` (6 arms, ~1 m 44 s, and it never touches the shipped artifact — it generates into a mimic `<work>/root/{generated,rust}` tree so both `-o` strings are byte-identical to the real invocations).
- ⛔⛔ **THIS TRAP HAS INVERTED THREE PUBLISHED READINGS, AND ONE OF THEM FOUNDED A TASK LEAF** (owner: `ENGINE-UNIVERSAL-SERVICES.25`). ⚠️ **`.25` slice 1 reported a FOURTH instance inside the script that carries the warning, and that count is CORRECTED to three under a director challenge.** `run_guard_ab_structural.sh` did publish **43 615** where the true value is **36 346** — but its own tracked output printed 36 346 correctly in the same commit, so nothing was ever *mis-normalised* there. It is a carried prose copy (`DERIVED_STATE_CONTAINMENT.md` R1/R3), a different and separately-listed hazard, **not** a fourth inversion of this trap. ⇒ writing the warning down a third time was not what fixed the trap; deleting the parameter that carries the mistake was. (1) `CI-PARITY-GATE-ROT.32`(d)'s census identity control reported **10/10 families mismatching** their shipped artifacts — read as a codegen-determinism emergency; the census simply wrote to a different path. (2) `.20` slice 3's three-arm table, read from raw `stat` bytes, made the guard-suppressed arm look **203 KB LARGER** than the shipped parser, i.e. *guards make the parser smaller* — the exact opposite of the truth. (3) `.19` was **opened as a leaf** because a re-derivation came out **99 747 bytes** from the tracked artifact, with two hypotheses (the flip's diff moved codegen / the git-ignored input JSON moved) that were **both refuted**: the two arms differ by 3 path characters × 33 249 sites = 99 747, exactly, and normalising makes them sha256-identical. ⛔ The sharpest part of (3) is the TIMING — the mechanism was already known when the leaf was written up, having been found by this same tree in session #238 while `.19` was opened in #232, so wrong hypotheses sat in the queue for three sessions after the answer existed.
- ⚠️ **The input path is NOT embedded, and that was tested rather than assumed** — generating with the input JSON named absolutely and relatively yields a byte-identical parser, and `grep -c 'systemverilog\.json'` over the emitted parser is **0**, as is any `generated_at`/date string. The `-o` path is the only provenance a generated parser carries, which is exactly why it is the only thing to normalise.

---

### 5.7 "WHICH grammar commit changed what a CONSUMER sees?" — the accept-set / AST-shape transition ledger
- **WHAT:** `docs/tasks/artifacts/sv_corpus_grad/contract_accept_set_ledger/measure_accept_set_transitions.py` — replays every pinned reproducer in `stimuli/sv/adjudication_repros/MANIFEST.tsv`, on every profile it declares, against **every** revision of `grammars/systemverilog.ebnf` since the downstream contract was last written (the base is DERIVED with `git log -1 -- <contract>`, never typed), and attributes each transition to the commit that caused it. Reports **two axes**: `ACCEPT-SET` (the verdict moved — `WIDEN`/`NARROW`) and `AST-SHAPE` (the verdict did NOT move and the typed AST did).
- **WHEN:** before writing a contract release section or a bug-ledger row; when asking *"is this grammar commit consumer-visible, and in which direction?"*; when deciding the **schema** question, since the contract's trigger is a REPLACED shape rather than an added one.
- ⛔ **WHY THE SECOND AXIS EXISTS, measured:** the first cut reported `PGEN-SV-CORPUS-GRAD-0233` as *"no verdict moved (comment-only)"*. `bufif0 g(o,i,e);` parsed before that fix and parses after; what changed is that it became a `gate_instantiation` instead of a `udp_instantiation`. **Twelve pinned witnesses moved and zero verdicts did.** A verdict-only ledger is blind to the largest class of consumer break there is — the same lesson the manifest's `arm` column exists for (§1.2, `.13c.2a.2`).
- **HOW:**
  ```bash
  python3 docs/tasks/artifacts/sv_corpus_grad/contract_accept_set_ledger/measure_accept_set_transitions.py
  # ~7 min at PGEN_ACCEPT_SET_JOBS=8; writes accept_set_transitions.tsv beside itself
  ```
- **OUTPUT:**
  ```text
  ACCEPT-SET-LEDGER: base=438c475c candidates=9 repro_checks=151 jobs=8
  ACCEPT-SET-LEDGER: interpreter agrees with the shipped parser on 151/151 verdicts at HEAD — historical arms are quotable
    f9cff55e  PGEN-SV-CORPUS-GRAD-0233      widen=0   narrow=0   shape=12  CONSUMER-VISIBLE CHANGE
  ACCEPT-SET-LEDGER: consumer_visible_commits=7/9 (of which move an AST SHAPE: 4) transitions=71
  ```
- ⭐ **It falsifies its own oracle before quoting it.** Historical grammars are measured on the INTERPRETER (§1.5b), because the shipped parser would need a ~22-minute regeneration per commit. So at HEAD every row is *also* run through the shipped release probe and any disagreement is a hard error — the interpreter is trusted for the arms we cannot see only because it is observed to match on the one we can.
- ⚠️ **HONEST BOUND, printed rather than implied:** the input population is the PINNED MANIFEST, not the language. Measured: `-0220` widened the accept set and moved nothing here, because no row pinned its witness (now pinned). Read `shape=0 widen=0 narrow=0` as *"no PINNED witness moved"*, never as *"nothing changed"*.
- ⭐ **The companion instrument has no such bound and is one command:** the grammar's **semantic digest** — sha256 of the EBNF frontend's own `raw_ast` envelope, i.e. what the code generator consumes, so comments cannot move it. `scripts/check_sv_contract_currency.sh` re-derives it and refuses a tree where the grammar moved and the contract did not. The two classifiers share no parent and agreed 9/9 on the population; that agreement is the evidence, not either one alone.
  ```bash
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --emit-raw-ast-json raw.json   # ⛔ a FILE, never /dev/stdout
  python3 -c "import json,hashlib;print(hashlib.sha256(json.dumps(json.load(open('raw.json'))['raw_ast'],sort_keys=True,separators=(',',':')).encode()).hexdigest())"
  bash scripts/check_sv_contract_currency.sh   # SV-CONTRACT-CURRENCY: rows=10 genesis=438c475c newest=… digest=…
  ```

### 5.8 "Does the LRM define a production the SHIPPED grammar has never seen?" — the Annex A gap census

- **WHAT:** `python3 stimuli/sv/lrm_annex_a_gap_census.py` — enumerates every IEEE 1800 production
  that the standard defines in a **clause body** and that **Annex A does not carry**, for both
  tracked editions, and classifies each one. `grammars/systemverilog.ebnf` descends from Annex A
  alone (`tools/extract_systemverilog_lrm_profiles.py`), so that population is a normative surface
  the extraction pipeline is blind to by construction.
- **WHEN:** *"is this construct even modelled?"*, *"where else could a rejects-valid defect be
  hiding that no corpus row has hit yet?"*, or before claiming a family is LRM-complete. ⛔ It is a
  **worklist generator, not a defect list** — most rows are outside the source language.
- **HOW:**
  ```bash
  python3 stimuli/sv/lrm_annex_a_gap_census.py            # gate mode: recompute + fail on drift
  python3 stimuli/sv/lrm_annex_a_gap_census.py --write     # refresh the tracked artifact
  bash docs/tasks/artifacts/sv_corpus_grad/lrm_annex_a_gap/worklist_probes/probe_worklist.sh
  ```
- **OUTPUT:**
  ```text
  LRM-ANNEX-A-GAP: clause_only=294 ieee_labelled_not_in_annex_a=293 sv_source_worklist=14 editions=2017,2023
  ```
  plus `docs/tasks/artifacts/sv_corpus_grad/lrm_annex_a_gap/{census.tsv,census.md}`.
- ⭐⭐ **THE SIGNAL IS IEEE'S OWN, NOT AN INFERENCE.** Every clause syntax box carries a caption that
  states its provenance — `Syntax 10-5—Assignment patterns syntax (excerpt from Annex A)` versus
  `Syntax 18-11—Scope randomize function syntax (not in Annex A)`. The census reads that caption.
  Measured in the 2017 edition: **304** boxes say *excerpt*, **60** say *not in*. Where IEEE writes
  the marker as a `// not in Annex A` comment INSIDE the box instead, the in-box marker wins.
- ⭐ **BOTH SIDES ARE SCRAPED WITH THE EXTRACTOR'S OWN `extract_rules`**, deliberately — a
  divergence this reports cannot be an artifact of a second, differently-buggy scraper.
- ⛔ **IT REFUSES RATHER THAN GUESSING.** A clause-only production with no caption, or a caption
  whose clause number has no declared bucket, exits **1**. On its first run that caught Annex F's
  formal-semantics metavariables (`P ::= strong ( R )`); they are now a declared bucket guarded by a
  proof that Annex A names no single-uppercase-letter production.
- ⛔⛔ **DO NOT KEY ANYTHING HERE ON FILE NAMES.** The PDF→markdown splitter titled sections from
  nearby lines: the 2017 Annex A holds **0** productions in the file named for it and **736** in
  `section-41-data-read-api.md`, and the Annex F metavariables are filed under
  `section-100-time-units.md`. The census keys on the clause number IEEE prints in the caption.
- **FIRST CUSTOMER** (`SV-CORPUS-GRAD.13c.2v` slice 1, ledger `SV-0065`): of the seven
  `sv_source_syntax` rows per edition, six were already covered by a general Annex A rule and
  `scope_randomize` (Syntax 18-11) was **unreachable** — `std::randomize(a, b) with { a < b; }`
  REJECTED in every expression.

### 5.9 "Is this BASELINE still describing THIS tree?" — the baseline-identity verifier

- **WHAT:** `bash scripts/check_baseline_identity.sh` — the `BASELINE-IDENTITY` doctrine
  (`SV-CORPUS-GRAD.13c.2x.2`). A tracked baseline that holds a number **derived from the tree**
  carries an `identity` block naming the inputs it was derived from; this verifier **re-hashes
  every one of them on every run**, and holds a CLOSED two-sided register over
  `rust/test_data/grammar_quality/` so a new baseline cannot appear without a verdict.
- **WHEN:** a gate is RED and you cannot tell a real regression from a stale expectation; you are
  about to rebaseline; you are adding a contract that pins a derived number; or you are wondering
  *"how old is this expectation?"*. ⛔ **Run it BEFORE spending two minutes a seed on a
  measurement you will not be able to attribute.**
- **HOW:**
  ```bash
  bash scripts/check_baseline_identity.sh                        # doctrine mode: register + all adopted
  bash scripts/check_baseline_identity.sh --report               # the 53-row inventory by disposition
  bash scripts/check_baseline_identity.sh --verify <baseline>    # one baseline — what a GATE calls
  # a stamp is an ASSERTION, so it must say WHICH assertion — there is no default
  bash scripts/check_baseline_identity.sh --stamp <baseline> [--input <path>]… \
       --confirmed-by "<the run that re-derived the numbers>"
  bash scripts/check_baseline_identity.sh --stamp <baseline> [--input <path>]… \
       --unconfirmed "<why they do not describe this tree>" --owner-leaf <TREE.leaf>
  ```
- ⛔⛔ **THE BLOCK ANSWERS TWO QUESTIONS AND BOTH ARE REQUIRED.** `verified_at_commit` + `inputs`
  answer *"have the inputs moved since this checkpoint?"*. `expectations` answers *"were these
  numbers ever right about that checkpoint?"* — and it has **no default**, because a block that
  carries only the first silently implies the second. That omission is not a smaller version of the
  defect, it is a worse one: it turns an honest vague RED into a confident WRONG answer
  → [[a-provenance-block-must-say-whether-the-numbers-were-ever-right]].
  ```json
  "expectations": "confirmed",   "confirmed_by": "<the run that re-derived them>"
  "expectations": "unconfirmed", "unconfirmed_reason": "<what measured them wrong>",
                                 "owner_leaf": "<who owes the re-derivation>"
  ```
  ⭐ **You MAY adopt on an artifact you cannot re-derive today — that is often the most valuable
  case**, because an artifact nobody can re-derive is the one that has been rotting. `unconfirmed`
  is **RED for every consumer**, never a waiver: input drift is still detected, the owing leaf is
  named, and the only route to green is a real re-derivation.
- ⛔⛔ **THE FOUR-WAY EXIT CONTRACT, AND A GATE MUST BRANCH ON ALL OF IT.** `1` and `3` demand
  OPPOSITE actions, and collapsing them made a gate start a two-minute measurement it was built to
  skip:
  ```text
  0  OK — identity fresh and expectations CONFIRMED          -> measure
  1  THE BASELINE IS STALE (an input moved, nobody adjudicated) -> MEASURE ANYWAY; running is what
                                                                   resolves it
  2  REFUSING — no identity block, or a malformed one        -> refuse
  3  THE EXPECTATIONS … ARE UNCONFIRMED (a person ruled them wrong) -> refuse BEFORE measuring
  ```
- ⭐⭐ **THE MATRIX A CONSUMING GATE IMPLEMENTS — provenance DISAMBIGUATES the verdict, it does not
  gate the measurement.** Only one cell needs a person:

  | identity | constraints | what the gate does |
  |---|---|---|
  | fresh | green | pass |
  | fresh | **red** | **REAL REGRESSION** — the sharp verdict this doctrine exists to produce |
  | **stale** | green | the baseline was stale and still correct ⇒ **the gate RE-STAMPS itself** |
  | **stale** | **red** | AMBIGUOUS ⇒ refuse, naming both halves |
  | `unconfirmed` | — | refuse before spending the measurement |

  ⛔ Getting this wrong is not academic: refusing on merely-stale made `check_doctrines.sh` exit 1,
  which **blocked every commit in the repository** (`SV-CORPUS-GRAD.13c.2x.4`).
- ⭐⭐ **THE DEPENDENCY SET IS DATA, AND THAT IS THE WHOLE POINT.** `PARSE-COST-RATCHET` hard-codes
  its four inputs in its gate, and `ENGINE-UNIVERSAL-SERVICES.21` is the record of an input being
  forgotten there. Here each baseline declares its own `inputs` map, so a forgotten input is a
  missing key in the artifact rather than a missing line in a script.
- ⛔⛔ **DECLARE THE PRODUCERS, NOT THE CONSUMERS.** The first adoption declared the gate that
  ASSERTS its numbers; that was corrected before commit. `ast_pipeline` produces the certificate
  lines, the gate only checks them — and declaring the checker would stale the baseline on every
  cosmetic edit to a 400-line shell script. A gate that cries wolf is a gate people learn to bypass.
- ⛔ **A BLOCK NOBODY READS IS THE DEFECT, NOT THE FIX** (`SV-CORPUS-GRAD.13i`: six oracles carried
  one, ONE was gate-checked, FOUR were measurably stale). So an adoption ships block **and** reader
  **and** an observed refusal in the same commit, and a row registered anything but `adopted` that
  *carries* a block is a hard failure.
- ⚠️ **An input that is absent is reported NOT EVALUATED, never counted as fresh** — `generated/` is
  untracked, and a shallow clone cannot resolve `verified_at_commit`. If **nothing** could be
  hashed the verifier REFUSES rather than reporting a clean tree.
- ⭐ **STALENESS IS BUDGETED, NOT FATAL.** At the commit tier a stale `adopted` baseline is a
  printed NOTE while `git rev-list --count <verified_at_commit>..HEAD -- <inputs>` stays within
  `stale_budget_commits` (default **20**), and a HARD FAILURE past it. The budget bounds ROT, which
  is the founding defect — one artifact sat **69** input-touching revisions stale with nothing able
  to say so — while normal work is never blocked.
- ⭐⭐⭐ **AND IT CANNOT COME BACK: an every-commit STRUCTURAL GUARD** scans every tracked JSON and
  every `cost.md` — population derived from `git ls-files`, never hand-listed — and REFUSES any
  provenance row pairing a `.ebnf` path with a **byte** digest. Two such rows existed, in one
  doctrine, one of them since its founding commit, and together they blocked every commit on a
  comment. Re-keying them fixed that day; this is what stops the third. ⚠️ Markdown carriers are
  scoped to `cost.md`: the guard's first run flagged dated CHARACTERIZATION RECORDS, which
  correctly capture the byte sha that was true when written — **a guard fires on live provenance,
  not on history**.
- ⭐⭐ **FALSE STALENESS IS DESIGNED OUT, NOT TOLERATED.** An input may declare a digest KIND:
  `bytes` (default) or `ebnf_raw_ast`, the frontend's own `raw_ast` envelope — *what the code
  generator consumes*, comment- and layout-insensitive **by construction**. A comment-only grammar
  edit therefore stales nothing. ⛔ Same definition as
  `scripts/check_sv_contract_currency.sh::sv_semantic_digest`, deliberately; probe **arm 17**
  executes both implementations on the same grammar and fails on any divergence, because two
  copies are only safe while something compares them.
- **CLEARING STALENESS — one command, or none at all:**
  ```bash
  bash scripts/check_baseline_identity.sh --stale           # who is stale, and the gate that fixes it
  bash scripts/check_baseline_identity.sh --resolve-stale   # run those gates, cheapest first
  ```
  Usually none: the owning gate re-stamps itself on its next green run. Every `adopted` row names
  its `resolved_by` make target (checked to exist), so *"your baseline is stale"* is an instruction
  rather than a puzzle.
- **PROBE:** `bash docs/tasks/artifacts/sv_corpus_grad/baseline_identity/probe.sh` — **28 arms**,
  including the two that matter most: **arm 18** asserts a comment-only grammar edit leaves every
  registered doctrine GREEN, and **arm 19** asserts a REAL semantic edit is still seen — without
  19, deleting the freshness check would score a pass on 18, run recorded beside it in `probe_run.txt`.
  It restores every file it mutates and byte-compares against its own backup.
  ⚠️ **Its arm NAMES carry no backticks, deliberately**: they are double-quoted shell words, so a
  backtick opens a command substitution and the printed name silently loses the word. Measured
  here, and the same defect `scripts/check_doctrines.sh` shipped in its own registry descriptions —
  `bash -n` is clean throughout, so only RUNNING it shows the loss.

### 5.10 `--report-layout-owning-terminals`
- **WHAT:** the closed population of regex terminals that **own their leading layout** — every
  match is whitespace AND the pattern cannot match empty. That is exactly the class for which the
  engine's pre-match layout skip is not a convenience but a THEFT: `consume_layout_for_regex` runs
  `consume_optional_whitespace()` unconditionally at the head of its loop, so such a terminal is
  never offered the bytes it exists to match. Prints one line per whitespace-only regex atom —
  `[layout-owning]` for the exposed class, `[separator]` for the `/\s*/` majority that takes the
  `can_match_empty` early return and is unaffected — then one `LAYOUT-OWNING-TERMINALS:` summary.
  Read-only; no codegen, no generation, no seeds. `GRAMMAR-WELLFORMED.H.16.4a`.
- **WHEN:** a rule whose whole body is a whitespace terminal is `UNKNOWN` with
  `parsed=true witnessed_target=false` and the reach plan checks out (Protocol A's cause map has no
  arm for this — the bytes were gone before anything was routed anywhere); before changing the
  layout skip, to price the blast radius; and to confirm a grammar you are authoring has not
  acquired a layout-owning terminal by accident.
- **HOW:**
  ```bash
  ./rust/target/debug/ast_pipeline grammars/<g>.ebnf --report-layout-owning-terminals
  # the whole population, plus the reproducer and the json.ebnf control, in one command:
  bash docs/tasks/artifacts/grammar_wellformed/layout_owning_terminals/probe.sh
  ```
- **OUTPUT:**
  ```text
    [layout-owning] rule='whitespace' pattern='(\s+)' can_match_empty=false compiles=true
  LAYOUT-OWNING-TERMINALS: grammar='ebnf' rules=144 regex_atoms=32 whitespace_only=1 layout_owning=1 separators=0 uncompilable=0
  ```
- ⛔⛔ **DO NOT ANSWER THIS QUESTION WITH A TEXT SWEEP — the inherited census was wrong in BOTH
  directions.** `H.16.4a` priced the class from a regex over grammar text and got two errors a
  reader could not see: it named *"the two `systemverilog_lrm_profiled_*` `white_space`"* (there is
  **one**; the other grammar declares no `@entry` and the frontend cannot load it, so it has no
  verdict in either direction), and it MISSED `systemverilog_preprocessor`'s
  `newline := /\r?\n/` — whitespace-only, non-empty-matching, and invisible to any search for `\s`.
  It also published *"112 whitespace-only sites across the grammars"*, which is
  `semantic_annotation`'s own count read as a repository total; the HIR walk says **121** over the
  14 loadable grammars, of which **7** are layout-owning. This report calls codegen's OWN predicate
  (`AstBasedGenerator::regex_pattern_layout_facts`), so the census and the emitted parser cannot
  disagree about which rules are in the class.
- ⭐ **It prints the SEPARATORS too, on purpose.** 114 of the 121 whitespace-only atoms are `/\s*/`
  separators that never reach the unconditional skip. A census that showed only the rules the fix
  acts on could not be read as a blast radius — it would look like the class was seven sites out of
  seven rather than seven out of a hundred and twenty-one.
- ⚠️ **A grammar the frontend cannot load has NO verdict** and is reported `[not-loadable]` with the
  refusal text, never counted as zero. Four of the eighteen `.ebnf` files under `grammars/` are raw
  LRM extraction inputs in that state.

### 5.11 "Does this DIALECT PROFILE accept something its LRM never defined?" — the keyword-faithfulness census
- **WHAT:** `stimuli/sv/v2005_keyword_faithfulness_census.py` — the CLOSED population of IEEE-1800-only **keywords** a `verilog_2005` parse can still reach, each one adjudicated on the shipped release probe. Profile-filtered, **alternative-aware** reachability from the declared entry roots over the frontend's own `raw_ast` envelope, intersected with the `kw_*` terminals, minus IEEE 1364-2005 Annex B. Deterministic, ~2.3 s, reads the repository and mutates nothing.
- **WHEN:** any *"is this profile FAITHFUL to its standard?"* question — as opposed to *"is this profile COHERENT?"*, which `--lint-grammar`'s `profile_orphans` already holds at 0 on every commit. ⛔ **The two are not the same check and only the second was ever gated**, which is how nine `verilog_2005` over-acceptances sat behind one `@profiles` annotation.
- **HOW:**
  ```bash
  python3 stimuli/sv/v2005_keyword_faithfulness_census.py            # gate mode: recompute + diff the tracked artifact
  python3 stimuli/sv/v2005_keyword_faithfulness_census.py --write    # promote a new baseline (deliberate)
  bash docs/tasks/artifacts/sv_corpus_grad/v2005_keyword_faithfulness/probe.sh   # 18/18 refusal + control arms
  ```
- **OUTPUT:** `docs/tasks/artifacts/sv_corpus_grad/v2005_keyword_faithfulness/` — `census.tsv` (per-keyword, the four legs as columns) and `census.md` (population, verdicts, honest bound), both under an instrument-identity block.
  ```text
  V2005-KEYWORD-FAITHFULNESS: reachable_rules=827 reachable_keywords=161 candidates=24
                              over_acceptances=14 gated=10 identifier_consumed=7 directive_argument=0
  ```
- ⛔⛔ **A ROW NEEDS THREE LEGS AND THE THIRD IS THE ONE THAT GETS SKIPPED — it moved the founding headline by SEVEN.** (1) the probe accepts the witness under the censused profile; (2) it accepts under `sv_2017`, proving the witness is well-formed SV isolating a PROFILE difference; **(3) substituting the keyword for a fresh identifier makes it REJECT.** Without leg 3 the census reported 21; seven were `type`, `this`, `super`, `new`, `null`, `randomize` and `tx_path_delay_expression` — none reserved by IEEE 1364-2005, so `type(y)` is a legal call to a function NAMED `type`, and `--parse-dump-ast-pretty` puts it in a `plain_tf` **function-call** slot. **The parser was right and the witness was lying.** This is `SV-CORPUS-GRAD.13c.2q`'s *"the slot is NAMED, not inferred"* as a mechanical leg instead of per-row discipline.
- ⭐ **LEG 4 (`SV-CORPUS-GRAD.3.39`): A KEYWORD CONSUMED AS A KEYWORD IS STILL NOT AN OVER-ACCEPTANCE WHEN IEEE 1364-2005 GIVES IT THAT ROLE OUTSIDE ANNEX B.** Typing the compiler directives made `fs`/`ms`/`ns`/`ps`/`us` reachable under `verilog_2005` through `` `timescale `` alone, and leg 3 rightly says they are consumed as keywords there — clause 19.8 spells `time_unit` as exactly those words, and Annex B lists no directive's arguments. The row is EARNED, never declared: the manifest's optional fourth column names an **identifier witness**, and the census requires (4a) every occurrence of the keyword in the directive witness to sit on a backtick-led line and (4b) the identifier witness to ACCEPT under `verilog_2005` before AND after the word is swapped for the fresh identifier — so the parser has not reserved it. A rejecting identifier witness keeps the row an over-acceptance (the verdict column MOVES, `probe.sh` [9]); a word used off a directive line, a load-bearing identifier witness or a missing file REFUSES. Verdict `directive_argument`, its own headline field.
- ⭐⭐ **THE BASELINE RUN CARRIES ITS OWN RED CONTROL.** The identical computation under `sv_2017` reaches **136** word-shaped IEEE-1800-only keywords, so `verilog_2005` **gates 112 and leaks 24** — printed as a pair, because a census blind to the profile would print one number twice. Censusing the control profile itself is refused BY NAME as a degenerate self-comparison rather than reporting a flattering `leaks 0`.
- ⛔ **`--dump-rule-profiles` (5.4) CANNOT ANSWER THIS AND WILL LOOK LIKE IT CAN.** Its `satisfiable_under` is `compute_sat_by_profile`, a BOTTOM-UP fixpoint asking *"can this rule derive a string under P"* — never *"can a parse ARRIVE here"*. Measured: `kw_void_e9cede9b` reports `satisfiable_under … verilog_2005` while `void` **rejects** under `verilog_2005`, because both rules that reference it are `_sv_only`. ⚠️ **But do NOT conclude the certificate accounting has a hole — that inference was published and RETRACTED** (`SV-CORPUS-GRAD.13e.8`, `-0294`). `gather_verified_profile_proof_covered_rules` (`VERILOG-2005-PROFILE.6.7`, wired at `rust/src/main.rs:3409`) already crosses the two directions over the WHOLE active rule set and issues every profile-entry-unreachable rule a RE-VERIFIED `ProfileEntryUnreachable` certificate. Measured post-fix: **all 323** satisfiable-but-unreachable `verilog_2005` rules sit in the cert pass's `proof` category, exactly — which is the sound accounting, not a gap. The two directions are complements: use 5.4 for satisfiability, this for reachability, and never subtract one from the other without first removing the **19** `_lr_*` rules the eliminator synthesises, which exist in the post-elimination grammar and in no `.ebnf` file.
- ⚠️ **HONEST BOUND, printed by the report rather than implied — this is lens L1 of three.** **L1** keyword admission (this census) · **L2** POSITION, a genuine 1364-2005 keyword accepted where the LRM never allows it (`automatic integer i;` at module scope) · **L3** SHAPE/CARDINALITY, the right keywords in the wrong arity (`reg [7:0][3:0] r;` — `reg_declaration` carries exactly one `[ range ]`). L2 and L3 are structurally invisible here because neither introduces a keyword Annex B lacks, and two of the nine rows that founded the census are exactly those.
- ⭐ **PARSER-AGNOSTIC IN THE HALF THAT MATTERS.** The reachability computation reads only `@profiles` and the `raw_ast` envelope, so any grammar with a dialect profile and a closed keyword oracle can be censused the same way; only the Annex B path is SV-specific.
- **Refusals proven:** `docs/tasks/artifacts/sv_corpus_grad/v2005_keyword_faithfulness/probe.sh` (**18/18**, incl. a GREEN control on the real tree and the five leg-4 arms). ⭐ The missing-witness refusal fired **on its own first real run**, on `with` — a reachable IEEE-1800-only keyword absent from every hand list that preceded it.

### 5.12 "Does every `@sample` still parse under the profiles its own branch is live in?" — the sample/profile parity census

- **WHAT:** `--report-sample-parity` (`SV-CORPUS-GRAD.13e.11`) — interprets **every `@sample` in the
  grammar** under exactly the profiles that sample's own BRANCH is satisfiable in, and prints one
  `SAMPLE-PROFILE-PARITY:` headline. rc 0 clean, rc 1 on any defect or unjoinable rule. Read-only;
  no codegen, no `rustc`, no registered parser.
- ⭐ **The universe it checks against includes the grammar's `@default_profile`**
  (`ENGINE-UNIVERSAL-SERVICES.47`, 2026-09-30): it is the ONE profile context the lint's orphan and
  lookahead arms and `--dump-rule-profiles` read, so a sample on a rule live under the profile that
  ships is checked under that profile too. Before, the universe was the `@profiles` lists alone, and
  regex read `profiles=1` — `relaxed`, the gated dialect — never `pcre2`, the profile every parse runs
  under unless one is requested.
- **WHEN:** you added or narrowed a `@profiles` dialect. An `@sample` is a **single profile-blind
  string**, and declaring a dialect NARROWS the accepted language — so every sample already written
  against the wider language becomes a candidate defect the moment the narrower profile exists.
  ⛔ Measured: `.13e.9` found **four** such samples costing **10** certificate rules, latent for
  **54 days**, with no gate, workflow, hook or lint reading `@sample` at all.
- **HOW:**
  ```bash
  ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --report-sample-parity
  #   SAMPLE-PROFILE-PARITY: grammar='systemverilog' join=branch profiles=3 samples=52 \
  #                          checks=101 defects=0 unjoinable=0
  ```
  `--sample-parity-json <FILE>` writes every check (`rule`, `branch`, `profile`, `sample`,
  `accepted`, `furthest_position`).
- ⭐⭐ **THE JOIN IS THE WHOLE DESIGN, AND THE WRONG ONE IS 100 % FALSE POSITIVES.** `@profiles` is a
  RULE-level annotation while **43 of SystemVerilog's 52 samples are BRANCH-level**. A rule stays
  live while individual alternatives are dead under a profile, so joining a branch sample against the
  rule's `satisfiable_under` over-reports BY CONSTRUCTION. `--sample-parity-rule-join` reproduces
  that wrong join **as a contrast mode, never a gate mode**, so the cost stays measured:

  | join | checks | reported | TRUE defects |
  |---|---|---|---|
  | ⛔ `--sample-parity-rule-join` | 115 | 8 | **0 — every row a false positive** |
  | ⭐ default (branch) | 101 | 0 | 0 |

- ⛔ **A GRAMMAR WITH NO `@profiles` REPORTS `NOT EVALUATED`, LOUDLY — NEVER A PASS.** There is no
  profile universe to check against, and a reader that treats what it cannot evaluate as *no
  findings* fails in the PASSING direction. `systemverilog_preprocessor` is the live example: **2**
  real `@sample` annotations, **0** profiles, and the sample count is printed beside the refusal.
  ⭐ The population is read from the NORMALIZED gen-AST, never by grepping the `.ebnf` — that file
  has **6** `grep -c '@sample:'` hits and 2 real annotations; four sit in prose comments.
- ⛔ **A RULE WHOSE BRANCH-ANNOTATION VECTOR NO LONGER INDEXES ITS BODY IS REFUSED, not joined on a
  guessed index** — left-recursion elimination rewrites a top-level `Or`. It counts as `unjoinable`
  only when it actually carries a `@sample`, so a re-indexed rule with nothing to check is not
  reported as a problem. Measured on SV: 2 such rules, neither carrying one.
- ⭐⭐ **IT IS THE 28th REGISTERED DOCTRINE** — `SAMPLE-PROFILE-PARITY`,
  `scripts/check_sample_profile_parity.sh`, **oracle** archetype (it re-executes the census, so it
  gates whether the samples PARSE — never whether the census was re-run). **STAGED-DIFF-SCOPED**:
  **0.026 s** and inert when no `grammars/**.ebnf` is staged, one census when one is.
  `--all` sweeps the closed population of all 18 tracked grammars in **41.8 s** (3 censused,
  15 NOT EVALUATED); `--self-test` fires **5/5** refusal arms, including a GREEN control so the RED
  arms are not red for the copy.
- ⛔ **A GRAMMAR THAT DOES NOT LOAD IS `NOT EVALUATED`, NEVER A BLOCK — and that distinction was
  MEASURED, not designed.** The gate's first cut treated *"no headline"* as one failing case; the
  `--all` sweep then refused **4 of the 18** grammars — `verilog_2005_lrm_extracted` and the two
  `systemverilog_*_lrm_extracted` files carry raw LRM text the loader rejects (*"unterminated regex
  literal"*), and `systemverilog_lrm_profiled_generated` is an include fragment with no `@entry`. A
  load failure and a parity defect are both nonzero and need OPPOSITE dispositions; the block is
  reserved for a **clean exit with no verdict line**, the one case that reads as *"checked
  everything, found nothing"*.
- ⭐ **PRICE, and why it lives in the engine.** The census was first shipped as a Python driver
  shelling out to `--interpret-parse` once per (sample, profile):
  `docs/tasks/artifacts/sv_corpus_grad/sample_profile_parity/sample_profile_parity.py`, **2 m 43 s**
  for SV's 101 checks, because a single `--interpret-parse` is 1.46 s and it is nearly all grammar
  LOAD. In-process the grammar is loaded once: **33 s**. ⛔ That driver is deliberately KEPT — it is
  the independent oracle the engine census was falsified against, and the two agree on every number
  in BOTH joins.

### 5.13 "Does every LRM keyword ENUMERATION still carry ALL its members in the shipped grammar?" — the keyword-enumeration membership census

- **WHAT:** `python3 stimuli/sv/lrm_keyword_enumeration_census.py` (`LRM-GRAMMAR-FIDELITY.1e`, the
  instrument `SV-CORPUS-GRAD.13n`(e) asked for) — the CLOSED population of LRM productions whose
  alternatives are all bare tokens and that name at least one reserved keyword
  (`net_type ::= supply0 | supply1 | … | wor`, `lifetime ::= static | automatic`, `strength0`,
  `port_direction`, …), checked MEMBER BY MEMBER against the shipped grammar's rule of the same
  name under the profile that edition is released as. Deterministic, ~1.9 s, reads the repository
  and mutates nothing.
- **WHEN:** after ANY edit to a keyword-bearing alternation, before claiming an edition is
  LRM-complete, and whenever a corpus row stops on a reserved word that "should" parse. ⛔ **This
  is the class nothing else can see.** `net_type` shipped TEN of the LRM's TWELVE branches for the
  whole life of the flattened grammar: `--lint-grammar` was green (every name resolves), the
  certificate pass was green (every rule that EXISTS is witnessed), and the corpus lanes saw it
  only where a vendored file happened to spell `tri0` — nine rows, found by `.13k`(b)'s census
  of the rejects-valid rows, never by a guard.
- **HOW:**
  ```bash
  python3 stimuli/sv/lrm_keyword_enumeration_census.py              # gate mode: recompute + diff the tracked artifact
  python3 stimuli/sv/lrm_keyword_enumeration_census.py --write      # promote a new baseline (deliberate)
  python3 stimuli/sv/lrm_keyword_enumeration_census.py --self-test  # 13/13 refusal + RED/GREEN arms
  python3 stimuli/sv/lrm_keyword_enumeration_census.py --grammar rust/target/x.ebnf   # a control run; --write refused
  ```
- **OUTPUT:** `docs/tasks/artifacts/sv_corpus_grad/lrm_keyword_enumeration/` — `census.tsv` (one
  row per keyword member: edition, profile, production, LRM citation, verdict, the shipped rules
  consulted) and `census.md` (the headline per edition, every `MISSING` row, the `unmatched`
  worklist, the `extra` members, the honest bound), both under an instrument-identity block.
  ```text
  LRM-KEYWORD-ENUMERATION: editions=3 productions=109 matched=97 unmatched=12 keyword_members=289 \
                           present=289 missing=0 missing_no_terminal=0 incomplete_productions=0 \
                           extra_members=9 literal_members=3
  ```
- ⭐⭐ **THE TWO ORACLES, AND WHY EACH IS THE ONE IT IS.** The LRM side is the vendored Annex A
  markdown read with the extractor's OWN primitives (`normalize_text`, `RULE_HEAD_RE`,
  `is_noise_line`, `looks_like_grammar_line`, the same body-assembly loop), so the shipped grammar's
  ancestor and this census cannot disagree about what a syntax line is — a self-test arm pins the
  reader equal to `extract_rules` after canonicalisation on all three editions (734 / 747 / 381
  rules). The tracked snapshots `grammars/*_lrm_extracted.ebnf` are a SECONDARY source: measured,
  they are SUBSETS of Annex A for 1800 (424 and 490 rules — the 2023 snapshot does not even carry
  `net_type`) and a SUPERSET for 1364-2005 (they add the clause-body VCD / system-task / directive
  productions). A shared enumeration must agree across the two or the run refuses (0 today). The
  shipped side is the frontend's `raw_ast` envelope plus `--dump-rule-profiles` (5.4), read through
  the sibling census's own functions (5.11) rather than a second copy.
- ⛔⛔ **"RESERVED KEYWORD" IS IEEE'S LIST, NEVER A GUESS FROM THE SPELLING — AND A TRAILING DIGIT
  IS A FOOTNOTE ONLY WHEN NOTHING USES THAT SPELLING.** Membership is decided against Annex B of the
  edition (248 / 248 / 124 words, pinned). IEEE prints footnote numbers on definitions
  (`class_item_qualifier10 ::=`) AND on uses (`assignment_pattern_expression37`), but never spells
  one production with the same digits in both places; a real name (`strength0`, `delay2`, `tri0`) is
  defined and used verbatim, and a keyword is never stripped. ⛔ Until `LRM-GRAMMAR-FIDELITY.1f`
  (2026-09-03) the extractor's own `canonicalize_rule_name` stripped UNCONDITIONALLY: measured, it
  merged `strength0`/`strength1` into `strength` and `delay2`/`delay3` into `delay` in all three
  editions, and `grammars/systemverilog_lrm_profiled_generated.ebnf:1860` carries the consequence —
  `strength := kw_supply_… | kw_strong_… | kw_pull_… | kw_weak_…`, the digits gone from the KEYWORDS
  too. ⭐ Since `.1f` the extractor IMPORTS this census's `make_canonicalizer` (one discriminator, two
  readers; the parity arms hold them equal on all three editions) and judges a clause-body file
  against its edition's whole Annex A — a fresh run now splits both pairs, keeps every `*0`/`*1`
  keyword's digit, and restores `unique0` to `unique_priority` (bank
  `docs/tasks/artifacts/lrm_grammar_fidelity/footnote_discriminator/probe.sh`). The hand-maintained
  ancestor is deliberately NOT regenerated (the tool refuses to overwrite it). The shipped
  hand-synthesised grammar has `strength0`/`strength1` right; the generated
  ancestor does not (`LRM-GRAMMAR-FIDELITY.1f`). The first cut of this census reused that
  canonicaliser and reported `strength0` missing `strong` and `weak` — members the LRM never wrote.
- **VERDICTS, and what is deliberately NOT one.** `present` · `MISSING` (a `kw_*` terminal spells
  the word, the rule named for the production cannot reach it under the profile — the `.13n` shape
  once the terminal exists) · `MISSING_NO_TERMINAL` (no terminal spells it at all — `.13n` as
  shipped). A production with no shipped rule by name or profile-variant suffix is `unmatched` and
  NOT scored: the shipped grammar is a flattened synthesis, so a lifted or renamed production is an
  adjudication row (12 today: 9 are VCD / directive / `$`-task productions that are not source
  syntax, and the 3 that are — 1364-2005 `output_variable_type`, `parameter_type`, `task_port_type`
  — all PARSE on the release probe under both profiles). `extra` (the shipped closure reaches a
  keyword the LRM enumeration does not) is printed and NOT scored, because *"the annex does not
  derive it"* is a KNOWN-BAD over-acceptance classifier (`LRM-GRAMMAR-FIDELITY.1c`): the
  `assignment_pattern_key` extras `string`/`chandle`/`event` are legal by §10.9.2's own example
  (`.13c.2t`), which is the built-in negative control for that column. ⭐ But the column is a
  worklist, and its first real customer came from the first run: `edge` in 1364-2005
  `edge_identifier` — three probe legs later a CONFIRMED `verilog_2005` over-acceptance
  (`SV-CORPUS-GRAD.13o`).
- ⛔ **TEXT-LEVEL TRIAGE, NOT A PARSE VERDICT — and the closure is STRICT on purpose.** A member is
  `present` when the shipped rule reaches its terminal through BARE single-reference alternatives
  (`kw_x` alone, a rule reference alone, a parenthesised group) that are LIVE under the profile;
  `kw_x kw_y?` does not count as `x`. That errs toward REPORTING, which is the direction nothing
  else catches, and every `MISSING` row is then settled by the release probe with `.13k`(b)'s
  two-sided bisect (the input rejects; substituting a sibling member accepts). The LRM side is
  closed by the same bare-alternative rule, so a mixed production's own nonterminal expansion
  (`casting_type` → `simple_type` → `integer_type` → `bit | logic | reg …`) is never `extra`.
- ⭐ **THE RED CONTROL REPLAYS THE FOUNDING DEFECT ON THE REAL TREE**, not on a synthetic copy:
  `--self-test` removes the two `net_type` branches from a copy of the shipped grammar and must read
  `MISSING` 6 of 6 (three editions × two members) with EXACTLY six rows moving; then removes the two
  terminals and must read `MISSING_NO_TERMINAL` 6 of 6; the GREEN arm is HEAD reading `net_type`
  complete on every edition. Plus determinism (two derivations byte-identical), the Annex B pin, the
  footnote canonicaliser, the reader-parity arms (since `.1f`: canonical heads equal AND the four real digits present in both readers) and an unterminated-snapshot refusal — the arm count is printed by `--self-test` (17 on 2026-09-03).
- ⚠️ **HONEST BOUND, printed by the report:** name-matched (the `unmatched` list IS the bound on
  what it could not see), under-acceptance only, text-level, and blind to a production neither LRM
  surface carries (5.8's business). Gate mode compares the tracked artifact to a fresh derivation
  when RUN; no registered doctrine runs it yet — the same standing as 5.11 (`SV-CORPUS-GRAD.13i`).

### 5.14 "Does the clause number I cited actually contain the line I cited?" — the LRM clause-citation census

- **WHAT:** `python3 stimuli/sv/lrm_clause_citation_census.py` (`SV-CORPUS-GRAD.13q` / `.13q`(c)) —
  for every `§X.Y` in a tracked file it resolves the LRM lines cited alongside it and reports
  whether the innermost numbered heading enclosing each line IS that clause (or a descendant of it).
  ⭐ **REGISTERED DOCTRINE `LRM-CLAUSE-CITATION`** (`scripts/check_lrm_clause_citation.sh`), so it
  runs on every commit. **0.43 s** over 439 files, reads the repository and mutates nothing.
  `--self-test` adds a RED control per structural rule plus a GREEN control.
- **WHEN:** before publishing ANY conformance claim that names a clause, and after editing one.
  ⛔ **This is a class no other instrument can see.** A quoted sentence, a file and a line number
  are all checkable by grep; the CLAUSE NUMBER attached to them is a fourth, independent
  measurement, and `.13p` shipped the wrong one to a release ledger, a downstream contract, the
  parser book and the grammar because *"Delays are discussed in more detail in 28.16"* was sitting
  four lines from the text it had located. Seven cited lines, seven wrong clause labels, every
  quotation correct.
- **IT BINDS STRUCTURALLY OR NOT AT ALL.** A line reference is judged only when its file is pinned
  by an explicit `…/section-….md:N` path (whose directory also fixes the edition), by the
  clause-adjacent forms `§X.Y:N` / ``§X.Y (`:N`)``, or by a bare `` `:N` `` continuing one of those
  inside a bounded span. Everything else lands in `no_line_ref` / `no_edition` / `annex_ref` /
  `unresolved_file` and is COUNTED — an enumerating instrument refuses rather than reporting a
  clean tree (`docs/decisions/feedback_enumerating_instrument_must_refuse.md`).
- ⛔⛔ **THE FIRST CUT REPORTED 160 DISAGREEMENTS AND NOT ONE OF THEM WAS A COUNT.** Resolving the
  file from the clause's own major number and sweeping every `:N` up to the next `§` attributes a
  `furthest_position=`, a source line or the neighbouring citation's line to the wrong clause — a
  ledger row is one physical line thousands of characters long, so *"the next `§`"* is not a
  boundary. Tight binding gives 31 rows; reading all 31 gives 24 real and 7 of a named shape.
- ⭐⭐ **THE ENCLOSURE PREMISE IS A PROPERTY OF A CITATION SHAPE, NOT OF CITATIONS — AND BOTH
  BREAKING SHAPES ARE RECOGNISED STRUCTURALLY, WITH NO ALLOWANCE LIST AT ALL.** (1) the
  *defined-here / absent-there* sentence (*"defined (§8.26.1) but NOT referenced in `class_item`
  (`section-8-classes.md:95`)"* — two correct parentheticals about deliberately different places)
  is unbound by **bracket scope**: the clause's own group CLOSES before the ref's group opens, so a
  relative depth going negative severs the binding. (2) the mis-titled corpus file is unbound by
  **addressability**, asked per **(file, CITED CLAUSE)** — *does this file carry any heading of
  that clause's major at all?* ⛔ The first cut carried both as SEVEN hand-written exceptions keyed by LRM line
  numbers that MOVE; **a gate whose green depends on a hand-maintained exception list is not a
  gate, it is a promise**, and removing it cost ZERO reach (`agree=33` either way, `.13q`(c)).
- ⛔⛔ **`.13u` CORRECTED THAT RULE AND WITHDREW A PUBLISHED NUMBER.** The first cut tested a FILE
  against its own FILENAME (the **modal heading major**) and reported *"17 of 124 vendored section
  files carry a filename their own headings refute"* — **FALSE**. The modal major measures which
  clause is BIGGEST, not whether the filename lies: `section-15-…md` opens at **15.1** with **26**
  clause-15 headings (correctly named — the defect is a missing SPLIT), and `section-29-…md` is
  **29.1 → 29.10** and is not defective at all. ⛔ The control never run: **spanning is the NORM** —
  34 of 55, 25 of 41, and **17 of 28 in the edition the first cut called clean**. What survives is
  at most **5** files in 1800-2017 and **2** in 1800-2023, each still owing adjudication (`.13t`).
- ⭐ **THE FILENAME'S NUMBER IS NOW READ NOWHERE.** The `section_mismatch` comparison went with it,
  having fired on **two CORRECT citations** of §11.4.12 into a file carrying 35 of its 39 headings
  in clause 11. The corrected rule judges **MORE** — `agree` **33 → 35**, `unaddressable_section`
  **2 → 0** — so *the hole the first cut reported in its own reach was the instrument's, not the
  corpus's.*
- ⭐ **A THIRD RULE GUARDS THE ENCLOSURE READ ITSELF**: a heading whose major differs from the
  **CITED** clause's major cannot be a subheading of it and is skipped.
  `docs/verilog/2005/md/section-7-…md` carries four stray `## 2 delays` / `## 3 delays` headings
  that are *fragments of §7.14's own prose*; unfiltered, line `2328` reads clause `3` instead of
  §7.14. ⛔ Keying that filter on the FILE's modal major (the first cut) was latently wrong for a
  spanning file — in `section-15-…md` it would have skipped all 26 clause-15 headings.
- ⭐ **IT AUDITS THE FIX, NOT JUST THE TREE.** Splitting one clause into two while writing `.13q`'s
  own correction left the second half unbindable and judged rows fell 35 → 17 with `no_line_ref`
  rising 27: the tree was getting LESS checkable and the census read clean. Binding the
  clause-adjacent form restored 35 and immediately failed three rows of that same new text (a
  `§28.6` whose nearest edition token was `1364-2005`, two bare refs chained to the wrong
  neighbour). ⇒ **a census that gets cleaner because it stopped looking is the failure mode that
  looks most like success.**
- **GROUND TRUTH, every invocation** (an instrument with no ground truth is a confident guess):
  **18 pairs** covering all three structural rules — including the two files the first cut got
  wrong, pinned in both directions — plus the founding known-bad `§28.16 → :396` and an
  ANCESTOR-citation known-good `§28.3 → :243`. A miss exits **7** —
  MISCALIBRATED — rather than reporting a clean tree, and it **caught its own author** writing the
  noise pair off the FIRST stray heading instead of the innermost one; the pair now asserts its own
  NAIVE leg so it refuses once stale. Exit `0` clean · `1` a disagreement.
- ⚠️ **HONEST BOUND:** it is a LEAD GENERATOR whose rows are read, not an oracle — the shapes above
  are why. It checks the clause↔line relation only; whether the quoted sentence says what the
  claim needs is still 5.13 / 5.11 / the LRM itself. `no_line_ref` (~1 449) is the size of what it
  declines to judge, printed so the reach is never mistaken for the population. ⭐ Unlike 5.11 and
  5.13, this one IS a registered doctrine — `LRM-CLAUSE-CITATION`, entry 34. ⛔ `--self-test`'s arms
  each carry their OWN SUBJECT (three synthetic probes driven through the real pipeline), because
  when `.13u` corrected addressability the tree-level arm had nothing left to mutate and correctly
  reported itself **inert** rather than passing — `.87`(e)'s lesson, enforced by machinery.

### 5.15 "Is every word the LRM reserves actually REFUSED as an identifier?" — the reserved-word census
- **WHAT:** `stimuli/sv/check_sv_reserved_keywords.py` — derives IEEE 1800-2017 Table B.1 (248 words; 1800-2023 lists the same 248) and IEEE 1364-2005 Annex B (124) from the in-repo LRM text and compares them, as SETS in both directions, with the two regex alternations the grammar refuses identifiers through (`reserved_non_keyword_identifier_sv` for `sv_2017`/`sv_2023`, `_v2005` for `verilog_2005`). Enforced on every commit as doctrine `SV-RESERVED-WORDS` (`scripts/check_sv_reserved_words.sh`).
- **WHEN:** a keyword parses as a NAME — `reg global;`, `i.super.i = 1;`, `function new; input x;` (an ordinary function NAMED `new`), `var final;` — or an accepts-invalid row whose only illegality is a reserved word in identifier position. ⛔ Nothing downstream can see this class: the certificates, the corpus lanes and `--lint-grammar` all consume the same `non_keyword_identifier` rule, so a word that rule does not refuse IS an identifier to every one of them. Founding measurement (`SV-CORPUS-GRAD.3.37`, 2026-09-04): the hand-typed list held **173 of 248** — `new`, `this`, `super`, `null`, `static`, `var`, `const`, `global`, `final`, every assertion operator (`until`, `s_eventually`, …), every coverage word (`bins`, `cross`, …) were admissible identifiers.
- **HOW:**
  ```bash
  python3 stimuli/sv/check_sv_reserved_keywords.py               # gate mode: derive + compare, exit 1 naming every word
  python3 stimuli/sv/check_sv_reserved_keywords.py --self-test   # a planted missing word and a planted foreign word are refused
  python3 stimuli/sv/check_sv_reserved_keywords.py --write       # regenerate BOTH regex lines from the tables (alphabetical)
  ```
- **OUTPUT:** one line, e.g. `SV-RESERVED-KEYWORDS: OK — reserved_non_keyword_identifier_sv == Table B.1 and reserved_non_keyword_identifier_v2005 == 1364-2005 Annex B, both directions (1800-2017=248 1800-2023=248 1364-2005=124)`; on a miss, `NOT reserved: <words>` / `NOT in Annex B: <words>` per regex.
- **HONEST BOUND:** this is keyword ADMISSION only (the v2005 census's lens L1) for the identifier rule. A keyword accepted in a position its clause forbids (L2) or a legal keyword in the wrong arity (L3) is invisible here — and so is a keyword the grammar spells as its own terminal (`kw_*`) at a site that should have been an identifier. The extractor treats a line holding exactly one identifier-shaped token between the table heading and the first prose line as a row, skipping the PDF's page furniture by pattern; the table sizes are pinned in `--self-test` (248 / 248 / 124), so a re-extraction that drifts refuses instead of quietly re-deriving a smaller table.

### 5.16 "Which words does a `` `begin_keywords `` region UNRESERVE?" — the §22.14 version-table census
- **WHAT:** `stimuli/sv/check_sv_keyword_versions.py` — derives IEEE 1800-2017 §22.14's per-version reserved-keyword tables (Table 22-1 … Table 22-6 plus §22.14.4's "1364-2001-noconfig" exclusion list) from the in-repo LRM text and compares them, as SETS in both directions, with the tables `rust/src/families/systemverilog/keyword_versions.rs` carries — the tables the preprocessor reads to decide which tokens a region hands the parser as ESCAPED identifiers (`SVPP-EXPANSION.8`). Enforced on every commit as doctrine `SV-KEYWORD-VERSIONS` (`scripts/check_sv_keyword_versions.sh`).
- **WHEN:** a row inside a `` `begin_keywords `` region rejects on a word the region's version does not reserve (or accepts one it does); before changing anything the preprocessor's §22.14 rendering reads; and after any re-extraction of the vendored LRM markdown. ⛔ **A wrong table is an ACCEPT-SET change nothing else can see**: the grammar does not move, the certificates do not move, and the corpus lanes see it only on the handful of rows that carry the directive at all (**five** in 16 336, measured).
- **HOW:**
  ```bash
  python3 stimuli/sv/check_sv_keyword_versions.py               # gate mode: derive + compare, exit 1 naming every word
  python3 stimuli/sv/check_sv_keyword_versions.py --print       # the six tables + the exclusion list, one line each
  python3 stimuli/sv/check_sv_keyword_versions.py --self-test   # six refusal arms incl. a GREEN control on the real tree
  python3 stimuli/sv/check_sv_keyword_versions.py --write       # regenerate the derived block of families/systemverilog/keyword_versions.rs
  ```
- **OUTPUT:** one line, e.g. `SV-KEYWORD-VERSIONS: OK — rust/src/families/systemverilog/keyword_versions.rs == IEEE 1800-2017 §22.14 Tables 22-1…22-6 + §22.14.4, cross-checked against IEEE 1364-2005 §19.11 and IEEE 1800-2023 §22.14, Σ == Annex B Table B.1 (22-1=102 22-2=21 22-3=1 22-4=97 22-5=23 22-6=4 noconfig=10)`; on a miss, `NOT in the table: <words>` / `NOT in the LRM: <words>` per table.
- ⛔⛔ **THE SPLIT POINTS ARE DERIVED, NOT ASSUMED — READ THIS BEFORE CHANGING THE EXTRACTOR.** The PDF→md extraction displaces every table body PAST the prose that follows its caption and MERGES consecutive bodies, so §22.14 yields four runs for six tables. Each split is recovered by an oracle blind to the others: Table 22-2 vs 22-3 is **not separable by any property of the 1800 text** — the merged body is strictly alphabetical, so *every* cut is admissible — and is split by **IEEE 1364-2005 §19.11** Tables 19-2/19-3/19-4 (full sets, a different standard and a different PDF), whose differences are then checked EQUAL to the merged body; Table 22-4 vs 22-5 has no second document and is split at the **unique** cut leaving both tables strictly increasing (the body carries exactly one descent, `within` → `accept_on`), and a body whose descent count is not *(tables − 1)* is **REFUSED rather than guessed**. Σ of the six tables is held equal to Annex B Table B.1 (**248**) — §22.14.9's own sentence — and the 1800-2017 and 1800-2023 extractions are held equal word for word.
- **HONEST BOUND:** it checks the TABLES, not the RENDERING. Whether the preprocessor escapes the right tokens at the right places is the `sv_preprocessor` unit tests' and the pipeline lane's question; whether the profile the rendering runs under is the profile the parse runs under is held here only as far as the grammar's own `@profile_alias` and `keywords_version_specifier_*` declarations reach.

## 6. Coverage / gap reports (`ast_pipeline`)

- `--report-k-path-coverage K` — k-path (Havrikov-Zeller) coverage report at depth K (use 2–3); read-only.
- `--gap-report-json FILE` / `--gap-report-text FILE` (+ `--gap-report-threshold`) — emit the coverage-gap / unreachable-rule-debt report consumed downstream.
- `--target-report-input FILE` — load a prior gap report and apply its targets as generation priorities (the witness/closed-loop replay surface).
- ⭐ **Read a residual's `reason` before chasing it** — every reason is a GENERATOR verdict (`docs/knowledge/coverage-gap-reason-codes-are-generator-verdicts.md`): `never_selected` / `selected_but_failed` / `below_threshold` / `never_hit` are generation debt; `unreachable_from_entry` / `references_rule_missing_from_active_grammar` are structural; and since `SV-CORPUS-GRAD.35` (2026-09-29) **`inside_lookahead`** (a branch group inside a `&( … )` / `!( … )`, or owned by a rule reachable only through one) and **`reachable_only_inside_lookahead`** (such a rule — a guard) are PERMANENT for generation: the generator renders nothing for a lookahead, so they are never targets, and the summary counts them in `unreachable_branches_inside_lookahead` / `unreachable_rules_inside_lookahead`. Measured the day they were classed: 16 of the SV closed-loop residual's 20 targets had read `never_selected` for three weeks and could never have been witnessed; the syntax-closure contracts pin both counts two-sided (`expected_inside_lookahead_branches`, `expected_lookahead_only_rules`).

### 6.1 `failure_reasons` — WHY a residual coverage target survived (already written, no re-run)

- **WHAT:** the per-branch failure record. `record_branch_failure`
  (`stimuli_generator.rs:460`, called from every OR-failure path — `:10461`, `:10557`, `:10577`)
  stores the error string for each `(rule::node_path, branch_index)`. It is published twice by any
  run that already emits reports: as `top_failure_reasons` in the gap report (rendered
  `failure_reasons=[reason (count), …]`, ⚠️ **truncated to the top 3**) and **untruncated** in the
  coverage artifact as `branch_groups["<rule>::<path>"].failure_reasons`.
- **WHEN:** ⛔ **the FIRST thing to read on any "why is this coverage target still residual"
  question** — before designing a new probe, and before trusting the pass summary. The witness
  pass's `depth_exceeded=…, target_timeout=…, helper_timeout=…` counters are **target-scoped**: they
  move only when a *whole target* errors. A forced branch that fails is rescued by
  `generate_or`'s sibling fallback, the rule returns `Ok`, and every counter stays **0**. Measured
  signature of that trap: *42 targets unresolved against exactly 1 recorded failure*
  (`SV-EXH-PROOF.7.4.6.9` — the whole 79-branch class was then explained from disk, in minutes).
- **HOW:**
  ```bash
  python3 - <<'EOF'
  import json
  report = json.load(open('rust/target/sv_stimuli_quality_gate/work/profile_2017_replay_gap.json'))
  for debt in report['reachable_branch_debt']:
      print(debt['branch_id'], debt['selected_hits'], debt['success_hits'])
      for reason in debt['top_failure_reasons']:
          print('   %6d  %s' % (reason['count'], reason['reason']))
  EOF
  ```
- **READING:** sum each row's reason counts and compare against `selected_hits` — equal means the
  top-3 cut hides nothing. Each reason names the PASS that produced it via its own budget:
  `budget=<N>ms` on a helper probe is the target-drive helper timeout, and the witness pass runs at
  **≥ 2× the configured `--max-depth`** — since `SV-EXH-PROOF.7.4.6.9` its budget is PER TARGET,
  `2 × --max-depth` (the reach prefix) **plus that target's own minimal derivation depth** (the
  targeted ALTERNATIVE's, for a branch target). So under `--max-depth 20` a witness-pass attempt
  records `max_depth=40` only when the target's addend is 0, and `max_depth=40+k` otherwise; what
  identifies the pass is the value being at or above `2 × --max-depth` and OFF the `+4` slack ladder
  (`20, 24, 28, …`, which belongs to the target-drive/diverse retry). See the KM cards
  `branch-failure-reasons-are-the-witness-why` and `coverage-gap-reason-codes-are-generator-verdicts`.

### 6.2 `Depth-slack retry census` — does the generator's depth ESCALATION ever pay?

- **WHAT:** one stdout line from any `--target-report-input` (closed-loop replay) run, pricing
  `generate_or`'s depth-slack retry (`target_branch_depth_retry_slack`). Per NESTING LEVEL:
  `successes/attempts@max_budget`. Per BRANCH: `branch_retry_max` (the most retries any single
  targeted branch spent) and the `success_ordinal:count` histogram — *at which of a branch's
  retries a success actually landed*. Read-only; it never changes a generation decision.
- **WHEN:** ⛔ the FIRST thing to read before bounding, tuning or trusting any generation retry —
  and the answer to *"`--max-depth` is 20, so why does `failure_reasons` say `max_depth=448`?"*.
  The retry adds its slack to the **live** `config.max_depth`, so nesting makes it CUMULATIVE and
  `--max-depth` bounds only the outermost descent. 6.1's `failure_reasons` shows that ladder's
  FAILURES; only this census shows whether the escalated rungs BUY anything.
- **HOW:** it is already in every closed-loop replay log — no flag, no re-run:
  ```bash
  grep "Depth-slack retry census:" rust/target/sv_stimuli_quality_gate/logs/profile_2017_closed_loop_replay.log
  ```
- **OUTPUT (measured, `systemverilog` at `--max-depth 20`):**
  ```
  Depth-slack retry census: nesting_levels=100 attempts=318117 successes=390
    deepest_paying_level=89 branches_retried=578 branch_retry_max=4096
    success_ordinal_max=3886 [successes/attempts@max_budget] L1:33/602@24 L2:42/488@28 …
    [success_ordinal:count] 1:145 2:22 3:7 …
    | explicit-grant: max_explicit_budget=463 vs max_granted_budget=444 covers_successes=233/252
      at_least_as_generous=302507/302526 success_shortfall_max=1
    | declared-ceiling: ceiling_budget=420 refusals=2429
  ```
- **READING:** `attempts` ≫ `successes` is normal; the number that matters is where the successes
  STOP. `sv_2023` measured `deepest_paying_level=24` against 164 levels climbed — **99.5 % of its
  retry work returned zero successes**. `branch_retry_max` ≫ `success_ordinal_max` is the runaway
  signature (`726 836` vs `103 829` on `sv_2017`; one branch took 37 % of the whole run's retries).
- ⭐ **THE `explicit-grant:` ARM — what a DERIVATION-JUSTIFIED budget would have given at every rung**
  (`SV-EXH-PROOF.7.4.6.13`). The line's tail reads
  `explicit-grant: max_explicit_budget=463 vs max_granted_budget=444 covers_successes=233/252
  at_least_as_generous=302507/302526 success_shortfall_max=1`, where the explicit budget is
  `depth + min_full_derivation_depth(TARGETED ALTERNATIVE)` — the same quantity the closed-loop
  witness pass grants a witness target, evaluated at the rung the retry is standing on.
  ⛔ **Read `max_explicit_budget` against `max_granted_budget` FIRST, and do not assume the explicit
  grant is the tighter one — measured on SV it is the LOOSER one** (`463 > 444` on `sv_2017`,
  `695 > 672` on `sv_2023`), because the grant is `depth + need` and `depth` is the LIVE descent
  position, so it inherits the very ladder it looks like it would bound. `covers_successes` is the
  only sufficiency claim the instrument makes: a success with `explicit >= granted` would certainly
  still have been bought; a shorter one is recorded under `success_shortfall_max` as **UNKNOWN**
  (the generator need not take a minimal derivation), never as a loss.
- ⭐ **THE `declared-ceiling:` ARM — the bound the artifact was produced under, and how often it
  fired** (`SV-EXH-PROOF.7.4.6.13`, the leaf's closing fix). The line ends
  `declared-ceiling: ceiling_budget=420 refusals=2429`. The escalated budget may never exceed
  `DEPTH_SLACK_RETRY_CEILING_MULTIPLE` (**21**) × the **configured** `--max-depth`, so a reader
  never has to infer the bound from the ladder's shape, and `ceiling_budget=disabled` (via
  `PGEN_DEPTH_SLACK_CEILING_MULTIPLE=0`) is distinguishable from a ceiling that is in force and
  simply never bound (`refusals=0`).
  ⛔ **This is the bound `--max-depth` itself was never going to be.** Making `--max-depth` literal
  was measured and REJECTED: it costs residual `0 → 17` / `0 → 10`, because the cumulative
  escalation is load-bearing. Landing the ceiling instead took the ladder `444 → 420` / `672 → 420`
  (both profiles to exactly `nesting_levels=100`) at **zero** coverage and **zero** residual cost.
  Price a multiple for your own grammar off any census line with
  `python3 docs/tasks/artifacts/sv_exh_proof/depth_slack_ceiling_pricing.py <stage.log>` — it
  verifies the `configured + 4L` rung identity at every level and REFUSES a non-arithmetic ladder
  rather than pricing one.
- ⭐ **GROUND TRUTH — it is silent when the retry never fires.** A grammar with no targeted,
  depth-blocked branch prints NOTHING (pinned by
  `depth_slack_retry_census_is_silent_when_the_retry_never_fires`), so a census line in a log is
  evidence the retry ran — not evidence it was compiled in. The positive control lives in
  `target_driven_generation_retries_target_branch_with_depth_slack`; the ceiling's own pair is
  `depth_slack_retry_ceiling_is_a_multiple_of_the_configured_depth_not_the_live_one` and
  `depth_slack_retry_ceiling_refuses_the_rung_that_would_climb_past_it`.
- ⚠️ **HONEST BOUND:** a cap or ceiling read off this histogram prices *the run you measured*.
  Capping changes generation downstream, so the after-run finds different successes —
  `SV-EXH-PROOF.7.4.6.13` measured `sv_2023` successes go **147 → 398** under a cap, and the
  declared ceiling's static pricing was wrong in **both** directions a third time (predicted
  `3 814`/`33 424` refusals and no gain; measured `2 429`/`1 116` and successes **up**
  `252 → 390` / `398 → 426`). Always A/B the residual, never infer it.
  Full map: `docs/tasks/SV-EXH-PROOF.md` `.7.4.6.13` + book *Stimuli and Quality*.

### 6.3 `Store-entry-blocked verdict census` — is a witness-entry RAISE actually NEEDED, or is the verdict over-approximating?

- **WHAT:** one stdout line per **store-entry-blocked** witness target, classifying it `SPURIOUS`
  (the verdict called the target structurally unwitnessable from its own rule, and its own rule
  witnessed it anyway) or `GENUINE` (it did not). Read-only, opt-in, and it perturbs nothing —
  measured byte-identical artifacts with it ON.
- **WHEN:** ⛔ before tightening, trusting or extending `witness_target_is_store_entry_blocked` — and
  the answer to *"`store_entry_raises` says N, but how many of those raises were NEEDED?"* The pass
  summary counts raises; only this names them and says which were unnecessary.
  ⭐ **The general lesson it encodes:** a policy's over-approximation is measurable only where the
  policy's decision AND its outcome are both in hand. A harness that re-evaluated the verdict
  statically would report the verdict and nothing else — "was the raise necessary" is knowable only
  after the own-rule attempt has run, which is why this lives inside the witness pass.
- **HOW:**
  ```bash
  PGEN_WITNESS_BLOCKED_VERDICT_CENSUS=1 bash docs/tasks/artifacts/sv_exh_proof/run_closed_loop_replay_stage.sh 2017 /path/to/out
  grep -c 'classification=SPURIOUS' /path/to/log ; grep -c 'classification=GENUINE' /path/to/log
  ```
- **OUTPUT:**
  ```
  [blocked-verdict-census] target='branch::net_declaration_sv_2017::root#1' rule='net_declaration_sv_2017'
    type=Branch node_path=Some("root") branch=Some(1) verdict=blocked own_rule_attempt=ok
    own_rule_resolved=true classification=SPURIOUS
  ```
- **READING:** `own_rule_attempt=ok` does **not** mean the target was covered — a forced branch whose
  gated content prunes lets a `generate_or` sibling rescue the rule, so the attempt returns `Ok` with
  the branch uncredited (`selected_but_failed`). The discriminator is `own_rule_resolved`, which is
  coverage-based; `attempt=ok` appears on GENUINE rows too.
- ⭐ **GROUND TRUTH — it reconciles against two independently-measured numbers before its list is
  trusted:** its `GENUINE` count must equal the pass summary's own `store_entry_raises`, and its
  TOTAL must equal the pre-`SV-EXH-PROOF.7.4.6.15` raise count. Measured: `sv_2017` **16 = 15 + 1**,
  `sv_2023` **11 = 10 + 1**, both exact, `store_entry_raises=1` on each. A census that fails to
  reconcile is reporting a broken instrument, not a finding.
- **Measured at the time of writing:** **every** blocked target on both profiles is a `type=Branch`
  target — zero rule targets — so the over-approximation lived entirely in the BRANCH arm of
  `target_forces_positive_store_gate`.
- ⭐ **AND THE CENSUS HAS SINCE ANSWERED ITS OWN QUESTION — read this before treating a `SPURIOUS`
  row as normal.** Classified by GATE CLASS the split was perfect: the genuine target is a
  `fact_count_at_least` COUNT gate, every spurious one a `has_fact`/`fact_attribute_equals` NAME
  gate. Root cause: **the generator has exactly one store prune and it is count-only**
  (`gen_count_predicate_satisfiable`), so a name gate can never make a target unwitnessable at
  generation time. The verdict is now scoped to that map (`StoreGateScope::GenerationPruned`), and
  the census reads **`sv_2017` 1 = 0 SPURIOUS + 1 GENUINE**, **`sv_2023` 1 = 0 + 1**, with the stage
  artifacts byte-identical. ⇒ **a `SPURIOUS` row today is a REGRESSION signal, not background
  noise.** The cross-language mirror `docs/tasks/artifacts/sv_exh_proof/class_c_store_entry_closure.py`
  re-derives the same verdict and REFUSES (exit 2) if it drifts back to scoping on polarity.
  Full map: `docs/tasks/SV-EXH-PROOF.md` `.7.4.6.17`.

### 6.4 `PGEN_REACH_FORCED_OVERRIDE_DUMP` — the reach plan forced a branch; did it actually RENDER?

- **WHAT:** `PGEN_REACH_FORCED_OVERRIDE_DUMP=1` makes `generate_or`'s documented
  forced-first-**with-fallback** visible. When a reach-plan-forced branch fails, the OR silently
  renders a sibling and returns `Ok`, so the directive is lost with **no trace at any verbosity**.
  This flag emits two paired stderr records — `outcome=failed reason=…` (the generator's own error
  string for the forced branch, the same text `record_branch_failure` files under `failure_reasons`)
  and `outcome=overridden rendered_branch=M` (what got substituted). Presence-gated print only, read
  once per process; generation stays byte-identical. `ENGINE-UNIVERSAL-SERVICES.11` slice 1.
- **WHEN:** ⛔ **the FIRST thing to run when a probe "did not witness" and you cannot tell whether it
  was ever actually driven down the intended branch** — a `witnessed_target=false` verdict, a
  `parsed-but-routed-elsewhere` residual, or any *"the plan says it forces branch N, so why does the
  sample show branch 0?"* question. ⭐ It is the one that answers WHY on the cert-coverage path,
  where **6.1 cannot**: `--report-certificate-coverage` returns at `rust/src/main.rs:1149` and
  `--coverage-output` is refused alongside it (it `require`s `--generate-stimuli`), so the
  per-branch `failure_reasons` a cert run writes are discarded at process exit. 6.1 stays the tool
  for the closed-loop replay gap report; this is the tool for the witness passes.
- **HOW:**
  ```bash
  PGEN_REACH_FORCED_OVERRIDE_DUMP=1 PGEN_CERT_COVERAGE_DEBUG_PROBES=1 \
    ./rust/target/debug/ast_pipeline grammars/systemverilog.ebnf --report-certificate-coverage \
    --grammar-profile sv_2017 --entry-rule systemverilog_file --count 40 --seed 0 2>&1 \
    | grep "forced-override" | grep "<your residual rule>"
  ```
  Pairs naturally with `PGEN_REACH_PATH_DUMP=1` (4.4): that one prints the plan, this one prints the
  RENDER — the pairing lesson `.10` paid for is that the two need different instruments.
- **OUTPUT (the real one that closed `.11`'s diagnosis, on its first run):**
  ```
  [forced-override] rule='select_expression_lr_suffix' path='root' forced_branch=2/3 outcome=failed
      reason="Stimuli generation depth exceeded max_depth=67 while expanding rule 'real_number'"
  [forced-override] rule='select_expression_lr_suffix' path='root' forced_branch=2/3
      outcome=overridden rendered_branch=0
  ```
  `forced_branch=2/3` = branch index 2 of 3 alternatives. 1 784 override records across that whole
  SV run — so **scope it with `grep`**, exactly like `--trace-rules` (2.2).
- **READING:** an `outcome=failed` line is the directive being LOST; the reason string names the
  mechanism verbatim (`depth exceeded max_depth=N while expanding rule 'R'` = budget,
  `target timeout`/`helper timeout` = time, anything else = a prune). An `outcome=overridden` with no
  preceding `outcome=failed` for the same site means the forced branch was never *attempted* — check
  `suppress_recursive_forced_branch` and the `bypass_fuel` re-admission instead.
- ⚠️ **The reason is only half the answer — the OTHER half is whether the budget is scoped right.**
  A `depth exceeded max_depth=N` prints identically whether the budget is genuinely too small or
  merely measured against the wrong thing, so **read `N`'s provenance, not just that it was hit**.
  `.11` measured `max_depth=67` = `reach_prefix_budget + min_derivation_depths[rule]`, i.e. the
  rule's SHALLOWEST alternative, on a pass that was at that moment forcing a much deeper one. ⭐ That
  instance is CLOSED — the target-own tier now budgets the alternative it forces
  (`min_full_derivation_depth_of_node(alt) + 1`, `witness_target_depth_budget`'s formula), and SV's
  union basis reached `UNKNOWN=0`. The mandatory-CHILD and seed-SIBLING tiers, and
  `generate_structured_witnesses`' own branch loop, still use the flat rule-scoped budget — the same
  under-funding is possible there and no case has been observed, so that is where to look next.
  ⛔ Do NOT reach for a bigger global `--max-depth`: measured on SV it buys `UNKNOWN 1→0` by paying
  `sample_parse_failures 0→8→17` — witness samples the real parser then rejects. Full map:
  `docs/tasks/ENGINE-UNIVERSAL-SERVICES.md` `.11`.

---

## Protocol A — diagnose an `UNKNOWN` (4 steps)

1. **Full list + honest number** — `PGEN_CERT_COVERAGE_DUMP_ALL=1 … --report-certificate-coverage … --seed 0` (re-run seeds 7, 42 for determinism).
2. **WHY each one failed** — `PGEN_CERT_COVERAGE_DEBUG_PROBES=1 …` → read `parsed` / `witnessed_target` per `[plannable-probe]` line.
3. ⭐ **WHAT THE PLAN ASKED FOR** — for any `parsed=true witnessed_target=false`, `PGEN_REACH_PATH_DUMP=1 …` (4.4). ⛔ **Do not skip to a conclusion after step 2.** Step 2 shows where generation *ended up*; only step 3 shows what it was *instructed to do*, and the whole diagnosis is the gap between them. Skipping it is how `ENGINE-UNIVERSAL-SERVICES.10`'s first root cause was written down wrong — in a task leaf and in a tracked gate contract.
4. **Exact rejection** — for a `parsed=false` rule, feed its forced sample back through `--trace-rules <rule>` at `PGEN_TRACE_VERBOSITY=debug` → the `🚫 rejected by post predicate …` line.

Cause map: `NO reach path` = dead-rule candidate (adjudicate via 5.1) · `parsed=false` + predicate-reject = store-gate (the precondition fact was never generated → store-aware generation) · `parsed=true witnessed=false` splits in **three**, and step 3 is what tells them apart (two more sides stand below them: a stale binary, and a seed's draw):
- **plan-side** — the hop dump is missing, short, or routes through the wrong carrier ⇒ a reach/routing gap.
- **render-side** — the hop chain is complete and correct but the sample ignores it ⇒ generation was steered and *failed*, then fell back. Look for a forced site that re-fires (4.4's `Quantifier decision` pairing); `generate_or`'s forced-first-**with-fallback** makes this silent by design.
- ⛔⛔ **sibling-store-gate side** (`SV-CORPUS-GRAD.13c.2x.9`(c), 2026-08-22) — the hop chain is complete and correct, the sample renders it correctly, **and the parse is re-routed to a different alternative by a store gate on a rule the plan never steered.** The reach plan constrains the hops ON the path to the target; a rule that is a MANDATORY SIBLING of one of those hops is rendered by the ordinary generator, and if its parse-time `has_fact` gate fails the enclosing choice commits some other branch — taking the whole plan with it. ⭐ **The tell is that `parsed` stays TRUE**: the store-gate signature below is `parsed=false`, and that only catches a gate on the TARGET; a gate on an intermediate hop leaves a file that parses perfectly, as something else. MEASURED: SV's last union residual routed through `checker_instantiation`, whose first element `ps_checker_identifier` is not on the path; the generator drew `known_unscoped_checker_identifier`, its `has_fact(checker_name, …)` rejected (the prelude plants `package_name` and `property_name`, never `checker_name`), and `bind_instantiation` committed the textually identical `program_instantiation` instead — target `committed=0`. Rendering the sibling as `pkg::name` instead, which needs only the `package_name` fact the prelude ALREADY plants, flips it to `committed=2`. **Confirm with `--dump-rule-outcome-counts-json` on the probe's own sample and read the committed count of each hop in the chain — the first `0` names the sibling.** Probe: `docs/tasks/artifacts/sv_corpus_grad/kupi_planner_gap/probe.sh`. ⛔ This class cost TWO wrong root-cause labels before it was named.
- **parser-side** — the sample renders the target construct correctly and still does not witness ⇒ the PARSER never commits to the target, typically a longest-match sibling that spans the same syntax (`.10` mechanism 2: SV's `select_expression` catch-all reaches the full expression grammar, which parses `&&` itself, so a bare-identifier seed absorbs the operand). ⛔⛔ **Confirm with `--dump-rule-outcome-counts-json` (3.5), by rule NAME, and read `rule_committed_counts` — not `rule_entry_counts`, and not the AST.** Entry counts show the rule *entered* and mislead you; the AST answers a strictly NARROWER question than the certificate asks, because the dump's committed semantics are **C3-B — tournament winners AND successful-but-losing branches both survive** — so a rule that ties for the longest match, loses the tie to declaration order and is therefore absent from the tree is nonetheless COMMITTED for coverage purposes. `--parse-dump-ast-pretty` + the discriminator `kind` still tells you which branch WON, which is the right follow-up once the committed count is known. ⛔ **And never score a rule by grepping the AST dump for its NAME**: PGEN's AST is annotation-shaped and carries only what a `->` return annotation writes, so for any rule without one that grep is pinned at 0 and cannot report a commit for ANY input — `SV-CORPUS-GRAD.13c.2x.9` published "7 carriers, 0 commits" and two successive root-cause labels off exactly that stuck needle, and the one-command outcome dump then showed the rule committing on a two-line carrier.
- **stale-binary side** (`GRAMMAR-WELLFORMED.H.16.6b`, §1.4) — the rule was ADDED (or renamed) since the `ast_pipeline` binary was built: `total` comes from the `.ebnf`, witnesses from the generated parser the binary links, so EVERY probe of the new rule reads `parsed=true witnessed_target=false` on text that cannot parse without it, while its pre-existing parent is witnessed by the same samples (`SV-CORPUS-GRAD.3.43`, 2026-09-06: five new DPI result-type rules UNKNOWN under the previous release's binary, all five witnessed by the same union config once rebuilt). Check `ls -la rust/target/debug/ast_pipeline generated/<g>_parser.rs` FIRST; rebuild, do not respell — a preview of a rule addition on a pre-build binary is parse-only.
- **seed-draw side** (`SV-CORPUS-GRAD.13c.2v.50`, the first chain of svpp `1.0.21`, 2026-11-16) — the rule is UNKNOWN at ONE seed and witnessed at the others, and every probe at that seed reads `parsed=true witnessed_target=false` on a sample whose text before the forced construct differs from probe to probe.
  - **What it is.** The construct stands in a min-0 repetition, and before the repetition stands an inline choice, `P := (a | b) ( … T … )*`. A probe writes the choice's first alternative as the generator draws it. If a draw can take `T`'s text with it (a `//` comment drawn before a forced block comment), the probe parses and misses. The seed tier does not steer an inline choice (`ENGINE-UNIVERSAL-SERVICES.128`).
  - **How to read it.** `bash docs/tasks/artifacts/sv_corpus_grad/cert_probe_misses/run.sh <ast_pipeline> <grammar> <fresh dir> 0 127 <rule>`. `CERT-PROBE-CLASSES:` classes the rule's missed probes, and the table lists every rule that some run probed three times without a witness.
  - **The fix is the order of the choice.** Put first the alternative that writes one fixed character, where the two alternatives open on no common character: then the order changes no parse. Hold that with a tree comparison of the two grammars over the bank and the corpus.
  - ⛔ **A sweep that is green at 32 seeds is not a margin.** On the released svpp grammar 117 of 265 probes of this rule missed over 128 seeds, one run found its witness at its tenth and last probe, and all 128 were certified. The first build of the next release lost all ten at seed 20.

## Protocol B — a parser rejects valid input
1. `--parse` and read `furthest_position` (3.2) → map to a line.
2. Minimal-reproduce that construct; `--parse` it. Fails on the minimal = localized; passes = contextual (bisect what precedes).
3. If a `@predicate` is suspected, `--trace-rules <suspect>` at `high`/`debug` (2.4) → the verdict names the rejecting predicate and resolved args.
4. ⭐ **PAIR THE REPRODUCER WITH AN ACCEPTING CONTROL, then PIN BOTH** (`SV-CORPUS-GRAD.13c.2`). A
   reproducer alone proves a rejection; a reproducer plus the nearest construct that DOES parse
   proves *what the defect is*. `parameter logic [7:0] K = 8'(1);` rejecting means little until
   `initial k = 8'(1);` is shown to pass — then the defect is the CONSTANT-expression path, not the
   cast. Add both to `stimuli/sv/adjudication_repros/` + `MANIFEST.tsv`; `stimuli/sv/run_adjudication_repros.py`
   then re-runs them as a **two-sided ratchet**: `class=defect` fails when it starts parsing (flip it
   — the fix landed), `class=invalid` fails when it starts parsing (an **over-acceptance**
   regression), `class=control` fails when it stops parsing (the reproducer no longer isolates one
   difference). ⛔ A verdict of *"the parser is right to reject this"* MUST be pinned as
   `class=invalid` — otherwise the day a rule is relaxed for some other row, that text starts
   passing and the pass rate **improves**.
   ```bash
   python3 stimuli/sv/run_adjudication_repros.py --verbose
   # ADJUDICATION-REPROS: checked=16 listed=16 failures=0
   ```
5. ⭐ **BEFORE CALLING A CORPUS ROW A DEFECT, SUBTRACT THE CHEAP EXPLANATIONS — BY PARSING, not by
   argument** (`stimuli/sv/adjudicate_dark_worklist.py`). It declares the names the parser says it
   lacks, wraps the file in a compilation unit if it needs one, re-parses to a fixed point, then
   MINIMIZES the prelude — so a row is classified `CROSS-FILE-FACTS` / `FRAGMENT-<kind>` /
   `MACRO-BLOCKED` / `RESIDUAL` by what actually parses. ⛔ Each candidate declaration is admitted
   only if it does not REDUCE how far the parse reaches: declaring a speculated name that is really a
   PORT shadows the port and drives the parse **backwards**, which reports "unexplained" for files
   that are fully explained.

6. **A text is refused only when other text stands before it** (a seed's joined file of generated samples, a
   file that parses once its first lines are removed): find the fewest lines that are needed before reading any
   rule ([1.5n](#15n-the-joined-file--which-generated-sample-makes-a-seeds-file-a-text-the-parser-refuses) for a
   joined file). The cause is then an item ABOVE the refusal that took more lines than it takes alone: dump the tree
   of the part before the refusal and read each item's extent. svpp `1.0.21`'s second chain: the refusal named an
   `` `else ``, and the cause was a `` `define `` 4,400 bytes above it.

## Protocol C — a parse is slow / hangs
1. `--dump-rule-call-counts 30 --dump-rule-call-counts-exclude "trivia,…"` (3.1) → the dominating rules.
2. `--trace-rules <dominator>` (2.2) → the actual call pattern; `PGEN_REPORT_MEMO_STATS=1` (3.3) for memo behavior.
3. ⛔ **"Did the whole SV parser get slower?" is a different question, and it has a standing
   instrument** — see 3.7. Do NOT answer it with an ad-hoc timing script against a remembered
   number: this repository did that twice on one change and got `~11 %` and then `+24.3 %`, and
   **both were machine-variance artifacts** (`ENGINE-UNIVERSAL-SERVICES.20` slice 5 / `.26`).
4. ⛔ **"WHERE does the time go?" needs a SAMPLER, not a counter** — 3.8. Every tool in 3.1–3.6
   routes the parse to the PROTOCOL graph, so none of them observes the fused `cascade_*` code a
   production parse runs. Measured consequence: the SV LR machinery is **1.9 % of self-time and
   27.3 % of inclusive time**, and no counter can distinguish those.

## Protocol D — which alternative WINS this choice? / is this branch LIVE? (the A2.2/A2.3-class probe)

For any "is this ordered-choice branch dead or live / which alt does the engine actually select?"
question — NEVER answer it from the grammar text (PGEN's `|` is a branch TOURNAMENT, default
`longest_match`, NOT PEG first-match commit; two linter verdicts were unsound for exactly this reason).

1. **Isolate the choice in the scratch slot (1.3)** — `scratch := <alt0> | <alt1> | …`, carrying the
   real rule's `@branch_policy` / `@priority` / `@associativity` annotations if any; then
   `make -C rust SHELL=/bin/bash focus_scratch` + rebuild the release probe (it embeds scratch at
   COMPILE time).
2. **Parse the discriminating input and READ THE WINNER** — codegen's own selection line:
   ```bash
   PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe \
     --parse scratch /tmp/in.txt --trace-rules scratch 2>&1 | grep 🏁
   # → 🏁 Rule 'scratch' selected branch N/M consuming K chars (priority=…, associativity=…, branch_policy=…)
   ```
   `N` names the winning alternative; `--parse-dump-ast-pretty` (1.2) confirms the winner's shape.
   (For a rule inside a REAL registered grammar, skip the slot and run step 2 directly with
   `--trace-rules <rule>` on the real parser.)
3. **Cross-check against the pinned policy matrix** (`parse_harness_combinator_gate`, 1.7): only
   `ordered` commits to the first success; `longest_match` (the default) tries every alternative and
   keeps the longest (ties → earlier, or later under `@associativity: right`); `priority_first` ranks
   by `@priority` with longest-match tie-break.

Cause map: a branch the engine SELECTS is **LIVE** — any deadness verdict must be conditioned on the
rule's actual selection semantics (precedents: A2.2 `EarlierAlwaysMatches` retired; A2.3
`FixedTerminalPrefix` policy-conditioned — `docs/decisions/project_fixed_terminal_prefix_policy_conditional.md`;
A2.4 `DuplicateAlternative` tie-break-conditioned on `@associativity`/`@priority`/`@deterministic_group` —
`docs/decisions/project_duplicate_alternative_selection_semantics_conditional.md`, the R/P/D/N probes
above are its worked example). With A2.2/A2.3/A2.4 every ordered-choice deadness verdict now names AND
checks its selection semantics.

## Protocol E — which INPUTS does my change move? (break the mirror on purpose)

For any change to a behaviour that is deliberately implemented **twice** and held equal by a gate —
in PGEN, codegen versus `parse_harness_interpreter.rs`, held byte-identical by 1.6 over a
deterministic corpus of 11 grammars at seeds 0/7/42.

1. **Apply the change to ONE side.**
2. **Run the differential** — `make -C rust SHELL=/bin/bash parse_harness_equivalence_gate`.
3. **Every divergence it reports IS an input on which your change matters.** The corpus enumerates
   your blast radius; you do not guess at it with hand-built reproducers.
4. ⛔ **Then prove the sweep can go RED on the thing you changed.** Replace the same expression with
   an obviously-wrong value and re-run; it MUST fail. A clean sweep and a corpus that never reaches
   your code read identically, and only the control tells them apart
   ([[feedback_an_instrument_that_can_only_return_one_reading_is_not_a_measurement]]).
5. **Apply the change to the other side** and confirm the gate returns to green. ⛔ Never leave the
   tree half-applied — that is a divergence the next author inherits as a mystery.

**Worked example** (`GRAMMAR-WELLFORMED.H.16.2b`): the comment-skip guard's prefix test read
**4/4 CLEAN** one-sided; the control `allow_comment_skip = false` on the same line read
`rtl_frontend DIVERGE 5 · systemverilog_preprocessor DIVERGE 2 · ebnf DIVERGE 3`. Three hand-built
reproducers at the one site an artifact census called behavioural had all passed in both arms, and
could never have licensed the corpus-wide claim on their own.

⚠️ **HONEST BOUND**: it measures what the corpus reaches. Clean + a passing red control says *"no
input in this corpus discriminates"*, which is strictly weaker than *"no input exists"*. Say which
one you are claiming.

⛔ **DELIBERATELY NOT A DOCTRINE, and the refusal is priced.** Measured over the whole history:
**19 of 3 040 commits** touch both an `ast_based_generator*` emission module and the interpreter, and
only ~6 of those are behaviour-changing *policy* edits where this technique adds anything — the rest
either BUILD the mirror (no "before" to break) or are deliberately AST-neutral representation work
the two-sided gate already covers. A gate firing on all 19 to help ~6 is past the bar
`GENERATED-LINT-CORRECTNESS.6`/`.12` set when they refused a trigger at 91 % false positives, and
`.4` (2/304) / `.7` (0/307) refused on thin corpus pressure. ⭐⭐ **And the act leaves nothing to key
on**: a correct application ends with BOTH sides changed, so the tree is byte-identical whether the
sweep was run or not — the same un-gateable shape §1.3 documents for the scratch-slot probe. The only
remaining signal is prose, which is the 91 %-FP trigger already refused. ⇒ it lives HERE, in the file
the standing toolbox-first directive forces you to open, plus a Knowledge-Map card
([[half-apply-a-mirrored-change-and-let-the-differential-find-the-inputs]]).

---

*This catalog is part of the four-surface "impossible to ignore" debug-toolbox capture (book + KM +
decisions + project memory). Keep it in lockstep when a debug surface is added or changed.*
