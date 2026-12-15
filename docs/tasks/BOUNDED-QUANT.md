# BOUNDED-QUANT — bounded quantifiers `{n}` / `{n,m}` / `{n,}` / `{,m}`: close the codegen half-wire (full generator⟷parser duality)

- Status: `complete` — `.1` done (`PGEN-BOUNDED-QUANT-0001`); reopened 2026-12-14 by `.2` (three more readers of
  the quantifier's spelling, one that `.1` had not found and two written after it, decoded the braced form only)
  and closed 2026-12-15
  (`PGEN-BOUNDED-QUANT-0002`). No frontier.
- Roadmap lane: cross-cutting engine correctness — the EBNF input language's declared repetition
  surface must be honored END-TO-END (frontend → codegen → generated parser → interpreter →
  linter → stimuli), per the Layer-0 strategic line (director, 2026-05-21: *"After Layer 0, all
  the repetition in the EBNF shall have the right behavior"*) and the EBNF-single-source-of-truth
  doctrine ([[project_ebnf_is_single_source_of_truth]]).
- Origin: tool-established finding #1 of `PARSE-HARNESS.6.1` (session #46, recorded in
  `DEVELOPMENT_NOTES.md` and `docs/tasks/PARSE-HARNESS.md` §20): *"bounded quantifiers are
  expressible in `.ebnf` and supported at runtime, but cannot be compiled."* Parked there
  one-clean-slice; picked up as its own tree by PNT (session #53).

## 1. Problem statement (tool-backed, reproduced live 2026-07-07)

The EBNF meta-grammar **declares** the four bounded quantifier forms (`grammars/ebnf.ebnf:164-186`:
`exact_count` `{n}`, `min_count` `{n,}`, `max_count` `{,m}`, `range_count` `{n,m}`), and the
ebnf parser book **documents all seven quantifier forms as first-class codegen surface**
(`docs/ebnf_parser_book/src/quantifiers.md`, `codegen-model.md`, `welcome.md`). In reality the
surface is HALF-WIRED:

- **REPRODUCE (generation side — WORKS).** Minimal grammar
  `scratch := item{2,3}` / `item := "a"`:
  `ast_pipeline bounded_quant.ebnf --generate-stimuli --count 5 --seed 0` →
  `a a a` / `a a` / `a a a` / `a a` / `a a a`,
  `Stimuli coverage: rules 2/2 (100.00%) … sample_successes=5/5` — correct 2..3 repetition.
- **REPRODUCE (parser side — HARD ABORT).** Same grammar:
  `ast_pipeline bounded_quant.ebnf --generate-parser --output …` →
  `Error: Failed to generate parser using AST-based generator` / `Unknown quantifier: 2,3`.

So the stimuli generator emits strings for a grammar whose parser **cannot even be built** — a
live generator⟷parser duality break (the exact defect class `EBNF-SOURCE-OF-TRUTH` /
`GRAMMAR-WELLFORMED` protect against), plus a live book⟷codebase drift on the user-facing
surface (the book is the director's only window; it promises a capability the toolchain refuses).

## 2. Root cause (WHY + WHERE — pinned before any code change)

The quantifier *surface string* carried in `ASTNode::Quantified::quantifier` has TWO dialects and
the consumers disagree on which one they speak:

1. **Emission (brace-less).** The Rust EBNF frontend `parse_braced_quantifier`
   (`rust/src/ebnf_frontend.rs:1013-1032`) strips the braces: `item{2,3}` → raw-AST token
   `["quantifier","2,3"]` (verified via `--emit-raw-ast-json`; contract-locked by the frontend
   test `tokenizes_regex_and_bounded_quantifier`, `ebnf_frontend.rs:1169`). The token flows
   unchanged into `RawRuleElement::Quantifier` → `ASTNode::Quantified { quantifier: "2,3" }`
   (`rust/src/ast_pipeline/mod.rs:3065`, `:3491`).
2. **Canonical decode (braced-only).** The shared Layer-0 helper `parse_quantifier_bounds`
   (`rust/src/ast_pipeline/mod.rs:925`) accepts `?` / `*` / `+` and the **braced** forms
   `{N}` / `{N,M}` / `{N,}` / `{,M}` — and returns `None` for the brace-less strings the
   frontend actually emits.
3. **The abort.** Both parser codegens delegate to the canonical helper and hard-error on
   `None`: `ast_based_generator.rs:4013-4015` and `ast_code_generator.rs:437-439`
   (`Unknown quantifier: 2,3`).
4. **The asymmetry (why generation works).** The stimuli generator does NOT use the canonical
   helper — it has a **private, duplicated** `parse_quantifier_bounds`
   (`stimuli_generator.rs:10346-10391`) that accepts the brace-less forms (`"2"`, `"2,3"`,
   `"2,"`, `",3"`). Duplicated logic drifted exactly as
   [[feedback_duplicated_metadata_needs_derived_drift_gate]] predicts.
5. **Silent misreads (collateral).** Every other canonical-helper consumer decodes a bounded
   form as its `unwrap_or` fallback instead of its true bounds: the interpreter
   (`parse_harness_interpreter.rs:2073`, `unwrap_or((0, None))` → `{2,3}` silently behaves like
   `*`) and 7 `grammar_wellformedness.rs` sites (`:197`, `:531`, `:583`, `:664`, `:725`,
   `:2314`, `:2639` — min/max misclassification for nullability/liveness analyses), plus
   `stimuli_generator.rs::count_mandatory_yield_atoms` (`:7344`, `unwrap_or(true)`).

Fix-direction adjudication (PINPOINT, one clean fix, no menu): extend the **canonical decoder**
to also accept the brace-less normalized forms. The alternative (make the frontend emit braced
forms) is rejected: the brace-less token is a pinned cross-frontend raw-AST JSON contract
(`ebnf_frontend.rs:1169` + stored raw_ast artifacts), and the stimuli generator's acceptance is
already brace-less — decoder extension is strictly additive (braced forms remain accepted),
zero contract churn, and it heals codegen + interpreter + linter through the one shared helper
they already call. The stimuli generator's private parser is then DELEGATED to the canonical
helper (single source of truth; keeps its `max_repeat` clamping), so the two dialect speakers
can never drift again.

## 3. Tree

- `BOUNDED-QUANT.1` — **the decoder wire + stimuli delegation + per-combinator proof + lockstep**
  (one clean slice). Status: `done` (2026-07-07, session #53, `PGEN-BOUNDED-QUANT-0001`).

- `BOUNDED-QUANT.2` — **the first-set analysis reads a counted quantifier through the one decoder** (opened
  2026-12-14 from the speed repair of regex release 1.1.117, where a candidate grammar that wrote
  `concatenation{0,1}` refused the empty pattern in the built parser and nowhere else). Status: `done`
  (2026-12-15, `PGEN-BOUNDED-QUANT-0002`). Record: §8, with its acceptance checklist.

## 4. Tree-level acceptance criteria

1. A grammar using any of the four declared bounded forms compiles through
   `--generate-parser` (both codegens), parses with correct accept/reject windows, interprets
   byte-identically to the generated parser, stimuli-generates, and lints — no dialect split.
2. The combinator suite (`parse_harness_combinator_gate`) covers the bounded forms as
   first-class isolating cases (interp == compile-and-run oracle, byte-identical verdict +
   `furthest_position` + typed AST) — the `.6.1` honest bound is CLOSED, not re-documented.
3. Exactly ONE bounds decoder exists (`ast_pipeline::parse_quantifier_bounds`); the stimuli
   generator delegates to it.
4. Lockstep: TOOLBOX 1.7 honest-bound text, book *Parse Harness* chapter, ebnf parser book
   claims corrected to truth (including the false "used throughout `grammars/regex.ebnf`"
   claim — tool-scan shows ZERO bounded tokens in any frontend-parseable shipped grammar),
   PARSE-HARNESS §20 live-spec note, continuity docs.
5. No regression: full lib suite, the three parse-harness gates, emit-neutrality for every
   shipped generated parser (no shipped grammar uses bounded forms — regen byte-identical),
   clippy strict-source, mdbook gates.

## 5. BOUNDED-QUANT.1 — acceptance checklist (enforced)

## Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — `ast_pipeline bounded_quant.ebnf --generate-parser` →
  `Error: Failed to generate parser using AST-based generator` / `Unknown quantifier: 2,3`,
  while `--generate-stimuli --count 5 --seed 0` on the SAME grammar emits `a a a`/`a a`
  (`sample_successes=5/5`) — the duality break, reproduced live 2026-07-07 (§1).
- [x] **ROOT CAUSE (WHY + WHERE)** — dialect split on `Quantified::quantifier`: frontend emits
  brace-less `["quantifier","2,3"]` (`ebnf_frontend.rs:1027`, shown by `--emit-raw-ast-json`);
  canonical `parse_quantifier_bounds` (`mod.rs:925`) decodes braced-only → `None` →
  `ast_based_generator.rs:4015` / `ast_code_generator.rs:439` abort; stimuli generator speaks
  brace-less via its private duplicate decoder (`stimuli_generator.rs:10346`) — full chain in §2.
- [x] **FIX** — minimal shared-helper extension (fix tier: parser-agnostic engine helper — the
  lowest tier that can fix a codegen-internal abort; no annotation/store level applies):
  `parse_quantifier_bounds` (`rust/src/ast_pipeline/mod.rs`) now strips the braces when present
  and decodes BOTH spellings through one inner parser (braced acceptance unchanged; +6 unit
  assertions incl. both-spelling invalid-form rejection and the degenerate `{,}`≡`,`≡`(0,None)`
  consistency); the stimuli generator's private decoder is replaced by a delegation to the
  canonical helper (`stimuli_generator.rs`, unbounded maxima still clamp
  `config.max_repeat.max(min)`); the combinator suite gains 4 `Combinator` variants + 4
  `quant_bounded_*` isolating cases (16→20) and its stale honest-bound module doc is rewritten;
  the interpreter's stale bounded-unreachable NOTE updated.
- [x] **ADDRESSED (verified)** — before→after on the §1 reproducer: `--generate-parser` was
  `Error: Failed to generate parser using AST-based generator / Unknown quantifier: 2,3` →
  now `SOTA parser generated: …/bounded_quant_parser.rs` (129 231 bytes, rc=0); the same-grammar
  stimuli run is byte-identical pre/post delegation (`a a a`/`a a`/…, `sample_successes=5/5`,
  seed 0). Re-runnable oracle: `make -C rust SHELL=/bin/bash parse_harness_combinator_gate` →
  `every_structural_combinator_is_byte_identical` + `combinator_coverage_is_complete` **2 passed /
  0 failed**, per-case report **20/20 CLEAN** incl. `quant_bounded_exact` / `quant_bounded_range` /
  `quant_bounded_at_least` / `quant_bounded_at_most` (each `diverge=0 anchor_miss=0` — the exact
  accept windows `{2}`:only-`xx`, `{2,3}`:2..=3, `{2,}`:≥2, `{,2}`:0..=2 hold byte-identically on
  the interpreter AND the compile-and-run oracle, i.e. the REAL codegen + runtime, authoritative
  by construction — TOOLBOX 1.4).
- [x] **NO REGRESSION** — features-on lib suite `cargo test --lib --features "generated_parsers
  ebnf_dual_run"` → **811 passed / 0 failed** (29 ignored — the durable `--ignored` probes);
  `make -C rust parse_harness_equivalence_gate` → **4 passed / 0 failed** (11 CERTIFIED grammars
  byte-identical); `make -C rust parse_harness_semantic_gate` → **2 passed / 0 failed** (24/24
  CLEAN); emit-neutrality PROVEN: `make focus_json` + `make focus_regex` regen → `cmp` clean
  ("json BYTE-IDENTICAL" / "regex BYTE-IDENTICAL") and the §1 raw-AST scan shows ZERO bounded
  tokens in all 15 frontend-parseable shipped grammars (so no other generated parser can be
  affected); `clippy_on_rust_change` strict source stage `clippy_source_all_targets: ok`
  (generated stage = the KNOWN pre-existing `eq_op` debt, non-strict by design, unchanged);
  `mdbook_docs_gate` + `ebnf_parser_book_gate` both ✅.
- [x] **LOCKSTEP** — TOOLBOX §1.7 (20 cases; bounded forms covered; honest bound narrowed to
  direct-LR); top book `docs/book/src/parse-harness.md` (20-case table incl. the bounded row;
  the "two subtleties" section rewritten to record the closure; combinator count in the
  trust-story bullet); ebnf parser book `quantifiers.md` (the "all seven first-class" claim now
  TRUE + proof pointer; the false "used throughout `grammars/regex.ebnf`" claim corrected —
  regex-literal quantifiers, not EBNF ones) + rendered `docs/ebnf_parser_book-html/` regenerated;
  `docs/tasks/PARSE-HARNESS.md` §20 LIVE-SPEC note (finding #1 → RESOLVED here);
  `parse_harness_interpreter.rs` smoke-set NOTE updated; CHANGES.md + DEVELOPMENT_NOTES.md
  entries; MEMORY.md overwritten; docs/TASK_TREE.md row; LIVE_ACHIEVEMENT_STATUS tracker note
  (status rows UNCHANGED — engine-internal closure, no family status moves).

## 6. Verification log

- 2026-07-07 (session #53): §1 reproduction (frontend token dump, codegen abort, stimuli
  success), §2 chain pinned by direct source reads at the cited lines, all-grammars raw-AST
  bounded-token scan (15/15 frontend-parseable grammars: ZERO bounded tokens; the 3
  `*_lrm_extracted.ebnf` snapshots are frontend-unparseable raw extraction artifacts —
  pre-existing, unrelated).
- 2026-07-07 (session #53, post-fix): decoder unit tests 5/5 (`parse_quantifier_bounds_tests`,
  incl. the new `brace_stripped_bounded_quantifiers`); reproducer `--generate-parser`
  REJECT→PASS (129 231-byte parser emitted); stimuli byte-identical pre/post delegation (seed 0,
  5/5); `parse_harness_combinator_gate` 2/2 with **20/20 CLEAN** (4 new `quant_bounded_*` cases
  each `diverge=0 anchor_miss=0`); `parse_harness_equivalence_gate` 4/4;
  `parse_harness_semantic_gate` 2/2; features-on lib 811/0; emit-neutrality `cmp` clean for
  json + regex regen; clippy strict-source ok; `mdbook_docs_gate` + `ebnf_parser_book_gate` ✅.
  Commit `PGEN-BOUNDED-QUANT-0001`.

## 7. Decisions

- Decoder-extension over frontend-emission-change (rationale in §2 adjudication).
- The interpreter's `unwrap_or((0, None))` fallback for *invalid* quantifier strings is kept:
  an invalid quantifier cannot compile through the oracle side at all, so no differential case
  can exist; the fallback is unreachable for any grammar the harness can compare. Recorded, not
  changed (one-clean-slice).
- The private stimuli decoder's bespoke per-shape error messages collapse into one clear
  message on delegation; a repo-wide grep proved none of the old message strings are
  test-pinned.

## 8. BOUNDED-QUANT.2 — the first-set analysis read the braced spelling only

Opened 2026-12-14 (UTC) inside the speed repair of regex release 1.1.117 (`REGEX-PCRE2-FIDELITY`, work unit
`PGEN-REGEX-PCRE2-0085`). Criterion 3 of §4 says the engine holds exactly one bounds decoder. It held four, in
`rust/src/ast_pipeline/first_set.rs`, each reading `?`, `*`, `+` and the BRACED counted forms, where the raw AST
holds the brace-stripped form (§2, item 1). Their history, read from `git log -S`:

- `quantifier_min_repeat` is older than `.1`: written 2026-02-20 in `annotation_validator.rs` for the ambiguity
  diagnostics' nullable analysis (`b87d23be5`). `.1` closed on 2026-07-07 with criterion 3 ticked and this
  function standing; its search was for the stimuli generator's duplicate and did not find a third. Five days
  later the function moved into the new `first_set.rs` with the first-byte dispatch (`PGEN-RGX-0078-0013`),
  where its answer began to decide what a generated parser tries.
- `quantifier_max_allows_second_repeat` (2026-07-14, `PGEN-RGX-0078-0073`) and `quantifier_max_repeat`
  (2026-07-19, `PGEN-RGX-0078-0160`) were written after `.1`, beside the first and on its model.

### 8.1 What was observed

- A candidate grammar of the regex speed repair wrote an alternative as a sequence,
  `alternative = ignored_run? concatenation{0,1}`. The grammar interpreter read every pattern as the released
  grammar does (five pattern lists, 336 patterns, `verdict_differs=0 tree_differs=0`). The BUILT parser refused
  every pattern whose first alternative is empty: the empty pattern, `|a`, `||`, `(|)`, `(?:|b)`. On the oracle's
  2,309 cells 27 verdicts moved from accepted to refused (`verdict_cmp.py`, the built probe of the release against
  the built probe of the candidate). `a|` was accepted: an empty alternative after the first was read.
- Four candidates had been built and timed with that defect before it was seen. Their speed was read on patterns
  that hold no empty first alternative, and their verdicts were compared with the interpreter only. The defect
  showed when the end-to-end instruction count of the empty pattern read +52 %: the parse was a refusal, and a
  refusal is costlier through the embedding API than an acceptance.
- Six-line reproducer, whitespace-sensitive as the regex grammar is:

  ```text
  @entry: true
  @whitespace_sensitive: true
  start := "(" body? ")"
  body := alt ( "|" alt )*
  alt := item{0,1}
  item := "x"
  ```

  The interpreter accepts `()`, `(x)`, `(x|)`, `(|x)`, `(|)` and refuses `(xx)`. The parser generated from it
  guards `body?` in `parse_start` with `matches!(byte, 120u8)`: the letter `x` alone. At `(|x)` the guard reads
  "no body here", and the `)` that must follow is a `|`. At `()` both accept and the trees differ: the guard
  skips a body that the interpreter reads as one empty alternative.

### 8.2 Root cause (why and where)

`quantifier_min_repeat` (`first_set.rs`) returned 1 for every spelling it did not know, and it did not know `0,1`:
it accepted a counted form only between braces. So `X{0,1}`, `X{0,4}` and `X{0,127}` were "at least one X" to every
reader of a first set: a rule that opens with one was not nullable, the rules that open with THAT rule lost the
bytes of what may follow it, and an optional reference to such a rule got a first-byte guard without them. The
matching code itself reads the bounds through `parse_quantifier_bounds` and accepted the empty repetition; only
the guard in front of it refused. The interpreter has no guards, hence the split.

The two other decoders failed in the safe direction (an unknown spelling was "no upper bound", "a second
repetition may follow"), which over-approximates and prunes nothing. Only the minimum was unsound.

Exposure of the released parsers, measured: the raw AST of every tracked grammar was scanned for counted
quantifiers (`["quantifier", …]` tokens; `?`, `*` and `+` are operators there). Thirteen grammars the front end
reads hold none. The regex grammar holds twenty: eighteen `{1,1}`, read as minimum 1 by accident of the default,
and two from zero, `digit{0,4}` in `group_number_value` and the tail of `name`, `{0,127}`. Both stand after an
element that is not nullable, so no first set was wrong. Their second-byte and prefix summaries were: a name was
"at least two characters" to them. Whether a released regex parser pruned on that is read in §8.4 by regenerating
the released grammar with the repaired generator and comparing the bytes.

### 8.3 The repair

Engine tier, no grammar byte. The three private decoders of `first_set.rs` are three lines that call the engine's
one decoder, `ast_pipeline::parse_quantifier_bounds`, which has read both spellings since `.1`:

- `quantifier_min_repeat` = the decoder's minimum; a spelling the decoder cannot read is 0, "may be absent", the
  direction that only widens what a guard admits and licenses no dispatch (it was 1);
- `quantifier_max_repeat` = the decoder's maximum; unreadable is "no bound", as before;
- `quantifier_max_allows_second_repeat` = the maximum is absent or at least 2; unreadable is "yes", as before.

For `?`, `*` and `+` and for every braced form the three return what they returned (the unit test
`counted_quantifier_bounds_are_read_in_both_spellings` holds each spelling of eight counted forms and the three
symbols to one table). What changes is the brace-stripped spelling, the only one a grammar's raw AST holds: `0,1`
and `0,4` are nullable, and `1,1` has an upper bound where it had none (the over-approximation it replaces pruned
nothing). Criterion 3 of §4 holds again: a search of `rust/src` for a match on a quantifier's symbol finds the
decoder, the AST's construction, ten tests of `"?"` alone (an optional has a value shape of its own) and one of
`"+"` in a lint's fingerprint; none of them decodes a bound.

Two guards against a fifth decoder: the unit test above, and the combinator case
`quant_bounded_from_zero_behind_a_guard` (the reproducer of §8.1 with its seven inputs), which compares the
interpreter with the compiled parser on the shape itself. The four `quant_bounded_*` cases of `.1` could not see the
defect: each puts its counted repetition at the head of the entry rule, where no optional reference stands in
front of it and no guard is emitted.

### 8.4 Measured

All times UTC, 2026-12-14 to 2026-12-15. Builds in a cut-down build of the crate (the five large family parsers
pointed at an absent file, `CARGO_TARGET_DIR=target/lean_dbg`), each under `scripts/run_with_room_guard.sh`.

| What | Before the repair | After the repair |
|---|---|---|
| `cargo test --lib ast_pipeline::first_set::tests` | 38 tests | 40 passed, 0 failed: the two new tests and the 38 that stood |
| the combinator gate, 37 cases (`parse_harness_combinator_suite::gate`) | 36 clean, 1 failed: `quant_bounded_from_zero_behind_a_guard`, 3 of 7 inputs (`()` a tree, `(\|x)` and `(\|)` a verdict: interpreter accepts, parser refuses); `rc=101`, 1,145 s | 37 of 37 clean; the new case `samples=7 diverge=0 anchor_miss=0`; `2 passed; 0 failed`, 1,176 s |
| the guard on `body?` in the reproducer's `parse_start` | `matches!(byte, 120u8)` | none: `body` may match nothing |
| the regex speed-repair candidate that wrote `concatenation{0,1}` | a first-byte guard on a group's `pattern?` without `\|` | no guard there (emitted parser `35d5ea7eb1f2a49d…`) |

"Before" is the gate run with the generator built from the tree at `PGEN-REGEX-PCRE2-0084`
(`ast_pipeline_r117m`, sha256 `b52287aa4d7d2ebd…`) as the oracle's generator and the new case in the suite;
"after" is the same test binary with the repaired generator (`bd0909484ee30ff7…`). The gate reads its
generator at the fixed path `rust/target/debug/ast_pipeline`; the build that stands there was copied aside
and put back with its checksum and its time.

**No released parser moves.** Each tracked grammar's raw AST went through the generator before the repair and
after it, under the recipe's flags, and every file each run writes was compared byte for byte:

| Grammar | Emitted parser, sha256 (first 16) | Bytes | Before = after | = the local `generated/` file |
|---|---|---|---|---|
| `systemverilog` | `5ac5177bad48aa1b` | 144,574,110 | yes | yes |
| `systemverilog_lrm_profiled_wrapper` | `62b1c5e673681703` | 122,297,166 | yes | not kept locally |
| `systemverilog_preprocessor` | `f45763ddf8c5dda2` | 42,396,609 | yes | yes |
| `vhdl` | `74d2a5a0249a133f` | 11,785,553 | yes | yes |
| `rtl_frontend` | `6ba5421110837951` | 10,237,140 | yes | yes |
| `rtl_const_expr` | `381cc9c0ca68cb03` | 2,133,996 | yes | yes |
| `regex` | `653a21d292c7bbe1` | 79,423,560 | yes | yes |
| `json` | `d9bc2f5f3fe4db6d` | 708,670 | yes | yes |
| `ebnf` | `ec9227193d74df0f` | 11,883,024 | yes | yes |
| `return_annotation` | `12fee03d2513e67e` | 2,140,849 | yes | yes |
| `semantic_annotation` | `981e7f94dd63d239` | 12,546,537 | yes | yes |
| `builtin_return_annotation` | `866b685269f2b88d` | 1,773,794 | yes | not kept locally |
| `builtin_semantic_annotation` | `594c8a21a93d02ea` | 2,195,034 | yes | not kept locally |

`systemverilog_lrm_profiled_generated` is a fragment with no entry rule; both generators refuse it with the same
message, and the wrapper that includes it is in the table. So the question §8.2 left open is answered: the two
counted repetitions from zero of the released regex grammar (`digit{0,4}`, the `{0,127}` of a name) stood where
no guard and no dispatch read their minimum, and the release's parser is byte for byte what the repaired
generator emits. No release is cut, no version moves, and the SystemVerilog re-derivation chain is not owed.

The commit hook's own check reads the same. Its identity tier refused the tree, as it must when a
code-generator source moves (`the EMISSION SOURCES moved`). Its second tier
(`scripts/check_generated_reproducibility.sh --verify`) then compiled the generator from the tree and re-derived
the eleven generated artifacts through the tracked recipe: `TIER 2 OK — every checked artifact is what HEAD
produces`, 197 s, and it recorded the result. The identity tier after it: `OK (11 artifacts unmoved, emission
sources unmoved since 45bcb50)`.

**A finding of the recount.** The gate printed 37 cases where the book and `TOOLBOX.md` §1.7 said 35. One is the
new case. The other is `indirect_left_recursion_folded_ast`, in the suite since `ENGINE-UNIVERSAL-SERVICES.13`
(2026-08-13) and never counted in either document, nor given a row in the book's table. Both documents now say
37 and the row is written.

**My own errors in this leaf, kept for the record.** (1) The first run of the unit tests failed on my new test,
not on the repair: it read a quoted terminal's first byte in `first_bytes`, which carries the bytes of regex
atoms only (a quoted terminal's are in `terminals`). The test now uses a one-byte regex literal and says why.
(2) I announced the proof block to the RGX session as 12 to 15 minutes; it took 40 (23:41:10 to 00:21:25): the
gate compiles an oracle parser per case and runs 19 minutes, and I ran it twice. (3) I told RGX the commit
check for this leaf was "light"; this leaf changes a code-generator source, so the reproducibility check
re-derives every generated parser and compiles the generator for it. I corrected both before acting on them.

### 8.5 Verification log

- 2026-12-14, 22:55 to 23:13: three builds of the regex candidate. Between then and 23:27: the end-to-end
  count of the empty pattern read as a refusal; `verdict_cmp.py` on built probes, release against candidate:
  the oracle's 2,309 cells accepted 1,827 against 1,800, 27 differ; three lists that hold alternations 5, 1 and
  1; the class, group and lookaround lists 0 (run again on 2026-12-15 at 00:27 and kept: the same figures). The
  six-line reproducer generated: guard `120u8`.
- 2026-12-14, 23:27 to 23:29: the repaired generator built (105 s, 5,408 MB); then the released regex grammar
  regenerated with it, byte-identical (`653a21d292c7bbe1…`).
- 2026-12-14, 23:36 to 23:40: first proof block, stopped at the unit tests on my own test's error (§8.4).
- 2026-12-14 23:41 to 2026-12-15 00:21: second proof block. Generator with both features `rc=0`; unit tests
  `40 passed; 0 failed`; gate before `rc=101` (the new case alone); gate after `rc=0`, 37 of 37 clean; the build
  at the gate's fixed path restored, checksum and time as before.
- 2026-12-15, 00:03 to 00:26: thirteen grammars emitted before and after, byte-identical; each table row of
  §8.4 re-read from the files by a script, 13 of 13.
- 2026-12-15, 00:28 to 00:32: the reproducibility check's second tier, `TIER 2 OK`, eleven artifacts.
- 2026-12-15, 00:32 to 00:34: the clippy flow (`make -C rust clippy_on_rust_change`, cut-down crate):
  `clippy_source_all_targets` ok, `clippy_generated_all_targets` ok, no error; 106 s, peak 7,854 MB, Memory
  Used 84 % at its peak.
- The books rebuilt (`mdbook build`, platform book and EBNF parser book, no warning); `mdbook_docs_gate` and
  `ebnf_parser_book_gate` pass; the table check on the staged documents `OK`; no stray backtick on the two
  rendered pages.

### 8.6 Decisions

- The repair is in the engine and is its own commit, before the regex slice that found it. The candidate
  grammar could have been written with `?` and the defect left standing; a grammar may write `X{0,1}`, and
  where it stands decides nothing about what it means.
- An unreadable quantifier is "may be absent" to the first-set analysis, not "at least one". The front end
  refuses an unreadable quantifier long before, so the case is unreachable from a grammar; the default is
  chosen for the direction of its error. The interpreter's fallback for the same case is unchanged (§7).
- The three functions keep their names and signatures and call the decoder: fifty lines of decoding replaced
  by three calls, and no reader of a first set changes.
- No release, no ledger entry: no released parser's bytes move, and no released parser read a text wrongly.
- One style hint of clippy is left standing on a line this leaf wrote (`map_or(true, …)` where `is_none_or`
  reads shorter; the file holds the same form sixty lines above, the sources 518 hints in all, none an error).
  The two forms are the same function; changing it would have moved the emission digest and cost the proofs
  above a second run on a shared host. It goes with the next change to that function.
- The speed figures of the four regex candidates built with the defect, which I had sent to the RGX session,
  were withdrawn by message the same day; no tracked document held them. The candidate is measured again on a
  parser generated after this repair, and its verdicts are compared on a built probe first.

## Acceptance Checklist (enforced) — BOUNDED-QUANT.2

- [x] **REPRODUCE / ISSUE** — the six-line grammar of §8.1 through the unrepaired generator: guard
  `matches!(byte, 120u8)` on `body?`; on the combinator gate the case reads 3 differences on 7 inputs
  (`rc=101`). In the regex candidate: 27 of the oracle's 2,309 cells accepted by the release's built probe and
  refused by the candidate's (`verdict_cmp.py`), the interpreter reading both alike.
- [x] **ROOT CAUSE (WHY + WHERE)** — §8.2: `quantifier_min_repeat` in `rust/src/ast_pipeline/first_set.rs`
  read a counted quantifier between braces only and returned 1 for the brace-stripped spelling the raw AST
  holds, so `X{0,m}` was not nullable to the first-set analysis; the matching code reads the bounds through
  `parse_quantifier_bounds` and was right. Tools, in the order they were run: the interpreter
  (`ast_pipeline G.ebnf --interpret-parse`) accepted what the built probe refused, which put the defect in the
  generation and not in the grammar; the census (`--report-fusibility-census`) printed the site of the regex
  candidate with `quantifier: "0,1"` and a first set without the byte 124; the emitted `parse_start` of the
  six-line reproducer held the guard `matches!(byte, 120u8)`; `git log -S` dated the three decoders (§8).
- [x] **FIX** — §8.3, engine tier, three functions of one file made to call the engine's one decoder; no
  grammar byte, no generated-parser byte, no version. A spelling the decoder cannot read is "may be absent".
- [x] **ADDRESSED (verified)** — §8.4, first table: the new combinator case from 3 differences to `diverge=0`,
  the guard gone from the reproducer and from the regex candidate, two unit tests that hold both spellings.
- [x] **NO REGRESSION** — every tracked grammar's emission is byte-identical before and after the repair
  (thirteen grammars, §8.4, second table), each equal to the local generated file where one is kept; the
  combinator gate reads 37 of 37 clean, the 36 cases that stood among them; the first-set module's 38 earlier
  tests pass unchanged; the clippy flow passes, source and generated stage.
- [x] **LOCKSTEP** — `TOOLBOX.md` §1.7 (37 of 37); the platform book's *Parse Harness* chapter (the new row,
  the row of the indirect left-recursion case that was missing, the count, the finding among the suite's
  findings); the EBNF parser book's *Quantifiers* page (a counted form from zero may be absent, the grammar
  that showed it, and the sentence "no shipped grammar used a bounded form" corrected: the regex grammar holds
  twenty); this tree; `docs/TASK_TREE.md`; `CHANGES.md`; `MEMORY.md`. Status rows unchanged: no family's
  status moves.

