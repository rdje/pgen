# Task Tree: EBNF-SOURCE-OF-TRUTH (the grammar is the single source of truth for the accepted language)

> **Status:** `done` (2026-12-17; opened 2026-06-07). **Family / slice-id prefix:** `PGEN-EBNF-SOT-<NNNN>`.
> **Frontier:** none. The regex compile checker is deleted (`PGEN-REGEX-PCRE2-0103`, `.3`), no other family had one (`.2`), and the gate refuses a new one in any form (`.5`). DONE earlier: `.2` audit, `.2.1` root-cause correction (cert-coverage failures are LEXICAL, not validator), `.5` enforcement gate (`scripts/check_ebnf_source_of_truth.sh`, pre-commit + CI). The cert-coverage lever `LEXICAL-ANNOTATIONS.5` is DONE (39→9→3).
> **Decision record:** [`project_ebnf_is_single_source_of_truth`](../decisions/project_ebnf_is_single_source_of_truth.md).
> **KM card:** [`docs/knowledge/ebnf-single-source-of-truth.md`](../knowledge/ebnf-single-source-of-truth.md).
> **Book chapter:** [`docs/book/src/quality-and-closure-model.md`](../book/src/quality-and-closure-model.md) (the loud rule).

## THE RULE (bold and loud)

> **THE EBNF — together with its `@predicate` / `@generate` / `@semantic` annotations — IS THE SINGLE
> SOURCE OF TRUTH FOR WHAT A PGEN PARSER ACCEPTS.** The stimuli generator derives samples from the EBNF
> (its structure + its semantic annotations) and NOTHING ELSE. Therefore **any acceptance constraint that
> lives OUTSIDE the EBNF — in a hand-written post-parse validation layer — is INVISIBLE to the generator,
> so the generator WILL emit structurally-valid samples the parser rejects, silently breaking the
> generator⟷parser duality** (and the certifying-linter's "generation constructively corroborates the
> grammar" guarantee). An out-of-band acceptance gate the generator cannot see is a **DEFECT**. Every
> acceptance constraint MUST be encoded IN the EBNF (as a semantic annotation, the one shared source of
> truth for both generation and parsing) — or it must be removed/relaxed. The grammar defines the
> language; a separate validator must never silently narrow it.

## The frame (why this tree exists)

The certifying-linter doctrine ([[GRAMMAR-WELLFORMED]]) rests on a DUALITY: the linter PROVES the grammar
well-formed (static side), and the stimuli generator CONSTRUCTIVELY CORROBORATES it by generating samples
that re-parse (constructive side). That duality is **only valid if the EBNF is the complete spec of the
accepted language.** This tree exists because we found a case where it is NOT.

### Trigger (the tool-backed root cause, 2026-06-07)

`GRAMMAR-WELLFORMED.H.1` enabled certificate-coverage for `regex`; it reported `sample_parse_failures=6`.
Investigation (`PGEN-GRAMMAR-WELLFORMED-0035` then this tree), tools-first via `parseability_probe`:

- The EBNF **structurally accepts** the failing constructs: `unicode_escape = "u{" hex_digits "}"`
  generates `\u{…}`; `directive_verb = "(*" directive_body ")"` (with `directive_body = directive_named
  | directive_mark_shorthand`, `directive_named = directive_name …`) generates `(*<any-name>)`.
- The rejection is **NOT** structural / PEG-ordering. `parseability_probe --parse regex` returns explicit
  SEMANTIC errors: `\u{b7a2}` → **"unsupported regex escape \u"**; `(*xjDD)` → **"unrecognized PCRE2 verb
  or start option"**. `\x{b7a2}` (the supported braced-hex form) PARSES; `(?|a)` / `(?P>n)` / `(?(1)a)`
  PARSE (so the earlier G.4.9 list over-claimed — only `\u` and unrecognized `(*verb)` actually fail).
- Source of the rejection: **`rust/src/regex_compile_validation.rs`** (`validate_regex_compile_contract`),
  a hand-written post-parse PCRE2-compile-contract check run by `parse_with_regex_detail`. It is **NOT**
  referenced by the stimuli generator (`grep` of `stimuli_generator.rs` = 0) and **NOT** encoded in the
  EBNF as `@predicate`/`@generate` (`grep` of `regex.ebnf` = 0).

⇒ The regex parser's accepted language = (structural `regex.ebnf`) ∩ (`regex_compile_validation.rs`). The
generator targets only the first set. So it generates `\u{…}` / `(*xjDD)` — valid per the EBNF, rejected
by the validator. **The EBNF is broader than the accepted language; the gap lives out-of-band.** This is
the general defect class this tree owns.

## Acceptance (tree-level)

- The rule above is documented LOUD in the book, a KM card, and a decision record (this slice).
- Every grammar is audited for out-of-band acceptance validation invisible to the generator (`.2`).
- For each gap, the constraint is either encoded in the EBNF (semantic annotation) or the out-of-band
  validation removed/relaxed — so `generation ⊆ accepted-language` holds and cert-coverage
  `sample_parse_failures → 0` from the general mechanism (`.3`/`.4`).
- An enforcement so a new out-of-band acceptance gate cannot silently reappear (`.5`).

## Non-goals

- Re-deriving PCRE2 semantics in the EBNF wholesale. The point is consistency (generator sees what the
  parser enforces), not moving every byte of validation into the grammar — relaxing/removing an
  over-strict out-of-band check is an equally valid resolution.

## Task tree

- `.1` — **DONE (this slice, `PGEN-EBNF-SOT-0001`):** name the rule + root-cause the regex trigger
  (above) + write it LOUD in the book + KM card + decision record + this tree. Correct the G.4.9
  over-claim (only `\u`/`(*verb)` fail; `(?|)`/`(?P>)`/`(?(…))` parse).
- `.2` — **AUDIT (DONE, `PGEN-EBNF-SOT-0002`):** enumerated every grammar's parse path
  (`parser_registry.rs` `parse_sample_detail_with_profile` dispatch → the 12 `parse_with_*_detail`
  functions) and inspected each for a hand-written acceptance check applied AFTER the structural parse
  that is NOT mirrored in the EBNF. **RESULT: `regex` is the SOLE instance** of the out-of-band
  acceptance-validator defect class across all 12 parse paths. See the audit table below.
- `.2.1` — **ROOT-CAUSE CORRECTION (DONE, `PGEN-EBNF-SOT-0003`):** measuring `.3` tools-first proved the
  regex cert-coverage `sample_parse_failures` are STRUCTURAL (generator word-boundary over-insertion,
  LEXICAL), NOT validator (cert-coverage's `parse_and_cover_regex` skips the validator). Corrects `.1`'s
  attribution; re-scopes `.3` to the consumer path; routes the dominant cause to `LEXICAL-ANNOTATIONS.5`.
  See the "Root-cause correction" section below.
- `.3` — **FIX regex** (the trigger), RE-SCOPED by `.2.1` to the CONSUMER path. **SUBSUMED 2026-06-07 by
  the `REGEX-PCRE2-FIDELITY` tree** per the director directive
  ([[project_regex_pcre2_faithful_by_default_relaxed_optout]]): rather than a one-off encode-vs-relax per
  construct, the whole `validate_regex_compile_contract` (10 sub-checks, incl. `\u`/`(*verb)`) migrates
  INTO `regex.ebnf` as profile-gated semantic annotations — **default = strict PCRE2, `relaxed` = opt-out**
  — and the out-of-band validator is deleted. Tracked there (`PGEN-REGEX-PCRE2-*`); this leaf is closed as
  superseded. (The EBNF-SOT *principle* + `.5` enforcement gate remain this tree's contribution.)
  - **DONE 2026-12-17 (`PGEN-REGEX-PCRE2-0103`).** The module, its benchmark program and the family hook `consumer_gate` are
    deleted. Evidence, old parser against new on 7,626 distinct texts (the oracle's 1,938, the 5,001 of the other tracked lists, 687 of
    the lookbehind length lists): **default profile, no verdict and no tree differs**; `relaxed` accepts 31 more, 30 with a group
    reference by number in `(*scs:…)` and one, `[\x{100000000}]`, with a character above `U+FFFFFFFF`. `relaxed` checked no group number in any other construct (`\g{5}`,
    `(?5)`, `(?(5)a)`), so the 30 were the exception, not the rule.
- `.4` — **GENERALIZE:** apply `.3`'s resolutions to the `.2` audit's other grammars. **DONE 2026-12-17: nothing to apply.** The
  audit of `.2` found no second instance; the audit of 2026-12-16 (`ENGINE-UNIVERSAL-SERVICES.161`) read the engine itself for the
  same class and repaired what it found there.
- `.5` — **ENFORCE (DONE, `PGEN-EBNF-SOT-0004`):** `scripts/check_ebnf_source_of_truth.sh` flags any NEW
  out-of-band acceptance validator wired into the parser registry — a `crate::*_validation::` reference in
  `rust/src/parser_registry.rs` beyond the tracked allowlist (`regex_compile_validation`, pending `.3`).
  Wired into `.githooks/pre-commit` + the CI workflow (`memory-architecture-gate.yml`), mirroring the
  MEMORY-ARCH / DIAG-SEVERITY guard pattern. Verified: passes clean on the current tree; a simulated new
  `crate::vhdl_compile_validation::…` reference FAILS it (negative test); restored clean. Book lockstep:
  `quality-and-closure-model.md` notes the gate. So the defect class cannot silently reappear while `.3`
  removes/relaxes the one existing instance.
  - **Rewritten 2026-12-17 (`PGEN-REGEX-PCRE2-0103`).** It looked for one spelling, a reference to a `…_validation` module in the
    registry, and its list named the regex checker as allowed. It now has no list and reads three things: a module of that
    name anywhere, a family hook that takes the text and can answer no, a hook of an unknown name. Nine self-test arms run on
    every call.

## `.2` Audit result (2026-06-07, `PGEN-EBNF-SOT-0002`) — tools-first

**Method.** All parse paths route through `parser_registry::parse_sample_detail_with_profile`
(`parser_registry.rs:873`), which dispatches each grammar to a `parse_with_<grammar>_detail`
function. Read every one of the 12 bodies and checked for any Rust-level acceptance check applied
*after* the generated parser's `parse_full_*()` call that is not encoded in the EBNF / not seen by
the generator (`grep` of `stimuli_generator.rs` + the grammar `.ebnf`).

**Per-grammar table {grammar → out-of-band post-parse acceptance check → in EBNF? → generator-aware? → verdict}:**

| Grammar | `parse_*_detail` | Out-of-band acceptance check after parse | In EBNF? | Generator-aware? | Verdict |
| --- | --- | --- | --- | --- | --- |
| **regex** | `parse_with_regex_detail` (:301) | **YES — `validate_regex_compile_contract`** (`regex_compile_validation.rs`) | NO | NO | **DEFECT** (the trigger → `.3`) |
| return_annotation | `parse_with_return_annotation_detail` | none (only `parse_full_*` + map_err) | n/a | yes | clean |
| semantic_annotation | `parse_with_semantic_annotation_detail` | none | n/a | yes | clean |
| builtin_return_annotation | → `parse_with_return_annotation_detail` | none | n/a | yes | clean |
| builtin_semantic_annotation | `UnifiedSemanticAST::parse_bootstrap` | none | n/a | yes | clean |
| ebnf | `parse_with_ebnf_detail` | none | n/a | yes | clean |
| json | `parse_with_json_detail` | none | n/a | yes | clean |
| rtl_const_expr | `parse_with_rtl_const_expr_detail` | none | n/a | yes | clean |
| rtl_frontend | `parse_with_rtl_frontend_detail` | none | n/a | yes | clean |
| systemverilog | `parse_with_systemverilog_detail_profile` (:501) | none¹ | n/a | yes | clean |
| systemverilog_preprocessor | `parse_with_systemverilog_preprocessor_detail` | none | n/a | yes | clean |
| vhdl | `parse_with_vhdl_detail` | none | n/a | yes | clean |

¹ The SV path has two extra steps that are **not** out-of-band acceptance narrowing: (a)
`preload_systemverilog_stdlib` runs *before* the parse and is the in-EBNF `@import_from_library`
mechanism (generator-aware); (b) `furthest_position` only *enriches the error message* on an
already-failing parse — it never changes accept/reject. The `@import`/`@export` library-options path
(`parse_with_systemverilog_detail_profile_with_library`) is likewise in-EBNF semantic annotations.

**The regex out-of-band surface (full, feeds `.3`/`.4`).** `validate_regex_compile_contract`
(`regex_compile_validation.rs:18`) is broader than the `\u`/`(*verb)` subset found in `.1` — it runs
**10** PCRE2-compile sub-checks, each able to reject an EBNF-structurally-valid pattern:
`find_invalid_escape_i` (the `\u` case), `find_invalid_property_escape`,
`find_invalid_named_escape_or_group_name` (PCRE2 name ≤ 128), `find_invalid_counted_quantifier`,
`find_invalid_numeric_callout`, `find_invalid_verb_construct` (the unrecognized-`(*verb)` case),
`find_invalid_char_class_construct`, `find_invalid_quantified_anchor`,
`find_invalid_scan_substring_capture_list`, `find_invalid_keep_out_escape_in_lookaround`.

**Not in scope (confirmed):** `ast_pipeline/annotation_validator.rs` is a *build-time* validator of the
`@return`/`@semantic` annotation DSL during grammar compilation (in-band, generator-aware by
definition); it is not referenced by `parser_registry.rs` and is not a runtime sample-acceptance gate.
`parse_and_cover_regex` (the cert-coverage witness path) deliberately does NOT apply the validator
(`parser_registry.rs:324`) — it asks "did the grammar parse", not "is it PCRE2-valid".

**Consequence for the tree.** Because the audit found regex is the *only* instance, `.4` (generalize to
other grammars) has no other targets — it reduces to "no additional grammars affected; `.5` enforcement
prevents recurrence." The remaining substantive work is `.3` (fix regex) + `.5` (enforce).

## ⚠️ Root-cause correction (`.2.1`, 2026-06-07, `PGEN-EBNF-SOT-0003`) — tool-backed; corrects `.1`'s attribution

Driving `.3` tools-first (measure before fixing) surfaced that **`.1` mis-attributed the regex
cert-coverage `sample_parse_failures` to the out-of-band validator.** Two parse paths must be
distinguished:

1. **Consumer path** — `parse_with_regex_detail` (`parser_registry.rs:301`) runs `parse_full_regex()`
   **then** `validate_regex_compile_contract`. This is the real EBNF-SOT defect: the generator emits
   `\u{…}` / unrecognized `(*verb)` (valid per the EBNF) which the validator rejects.
2. **Cert-coverage witness path** — `parse_and_cover_regex` (`parser_registry.rs:327`) runs ONLY
   `parse_full_regex()` and **deliberately omits the validator** (explicit comment, `:324`). So
   `\u{…}` / `(*verb)` **parse here** (structural success) → counted as *witnesses*, never failures.

Therefore the validator can NOT be the cause of cert-coverage `sample_parse_failures`. The actual cause,
measured deterministically (`--count 200 --seed 0`, identical across two runs):

- cert-coverage `sample_parse_failures = 39`, and a per-sample bucket of the same 200 via
  `parseability_probe` gives **39 STRUCTURAL** (`"did not consume full input"`) + 8 validator-only
  (1 `\u` + 7 other). The 39 structural == cert-coverage's 39 (the validator-only 8 parse structurally,
  so cert-coverage scores them as witnesses).
- **Clinching experiment:** regenerating the same 200 with `--no-word-boundary-spacing` collapses
  STRUCTURAL 39 → **2**. So ~37/39 are caused by the generator's `apply_word_boundary_spacing`
  (`stimuli_generator.rs:7016+`) inserting a trailing `" "` separator after an identifier token even
  when the next character is `)` — breaking `(*VERB )`, `(?P>NAME )`, `(?(COND ))` on re-parse
  (verified clean-vs-spaced: `(*ACCEPT)`✓/`(*ACCEPT )`✗, `(?P>Nae)`✓/`(?P>Nae )`✗, `(?(j))`✓/`(?(j ))`✗;
  `(*MARK:x )` and `a{1 ,1 }` tolerate the space — those sub-rules allow trailing whitespace).

**Conclusion / re-routing:**
- The dominant regex generator⟷grammar duality break (the cert-coverage metric) is a **LEXICAL
  word-boundary-spacing over-insertion** defect, NOT an EBNF-SOT validator issue. Routed to a re-opened
  **`LEXICAL-ANNOTATIONS.5`** (its `apply_word_boundary_spacing` is the rightful owner). This is also the
  honest root cause of the "6 regex witness-parseability residuals" `GRAMMAR-WELLFORMED.H.1` surfaced.
- The EBNF-SOT validator defect (path 1) **is still real and `.3` still owns it**, but its evidence is
  the **consumer-path** divergence (`parse_with_regex_detail` rejecting generator-valid `\u`/`(*verb)`),
  NOT cert-coverage `sample_parse_failures`. `.3`'s acceptance is re-scoped accordingly below.
- Fairness to `.1`: the EBNF-SOT *rule* and the validator-defect *existence* were correct; only the
  *metric attribution* (cert-coverage) was wrong. The two issues were conflated; this slice disentangles
  them. (Same mis-attribution mode — regex parse-path conflation — that the BE-ALERT discipline targets.)

## 📌 ROUTED IN 2026-08-01 (`LESSON-RETRIEVAL.3`, `PGEN-LESSON-RETRIEVAL-0002`) — the doctrine has TWO named breach shapes and only ONE is mechanized

⭐ **Found by a `reverify:` command, not by an audit.** Promoting
`project_ebnf_is_single_source_of_truth` into the Knowledge Map required authoring a runnable
`reverify:`; the obvious one — `grep -rn 'matches!(rule_name' rust/src/ast_pipeline/*.rs`, expected to
return nothing — **fired on live code the moment it was run**. The card's re-verification is therefore
already acting as the tripwire the doctrine lacked.

**The decision record names two breach shapes.** Verbatim: an out-of-band acceptance validator, AND
*"a hard-coded rule-NAME `matches!` arm ... this doctrine's breach in its commonest disguise"*.
`scripts/check_ebnf_source_of_truth.sh` mechanizes **only the first** — its own header says it flags
*"any `*_validation` module referenced from the parser registry's parse paths"*, and it is deliberately
scoped to *"the unambiguous anti-pattern"*. So the shape the record calls **the commonest** has no
enforcer at all, and the gate is green while instances exist.

**TWO CONFIRMED live instances in SHARED CODEGEN** (`rust/src/ast_pipeline/ast_based_generator.rs`),
both read in context, neither in a test module:

| site | code | why it breaches |
|---|---|---|
| `:5713` | `let skip_leading_whitespace = !matches!(rule_name, "string_content_double" \| "string_content_single");` | those two rules belong to **`grammars/return_annotation.ebnf`** alone (`grep -rln` over `grammars/*.ebnf` returns exactly that file), so the shared generator carries a special case for one grammar's rule names |
| `:9855-9860` | `effective_regex_pattern(...)`: `if self.grammar_name == "semantic_annotation" && rule_name == "identifier_literal" && grammar_pattern == "([a-zA-Z_][a-zA-Z0-9_]*)" { "…(?:\\.[a-zA-Z_][a-zA-Z0-9_]*)*…" }` | ⛔ **the more serious of the two — codegen OVERRIDES the pattern the EBNF declares.** Reading `semantic_annotation.ebnf` no longer tells you what the parser accepts, which is the doctrine's whole claim |

⚠️ **HONEST BOUND — this is NOT a complete census, and one grep is itself an enumerating instrument**
([[feedback_enumerating_instrument_must_refuse]]). A four-spelling sweep
(`matches!(rule_name`, `rule_name == "`, `rule_name.as_str() == "`, `rule_name != "`) over
`rust/src/ast_pipeline/*.rs` + `rust/src/*.rs` returns **26** sites. The two above were adjudicated by
reading them; the other 24 were **not**, and most look legitimate on inspection — the hand-written
**bootstrap** annotation parsers (`unified_return_ast.rs`, `unified_semantic_ast.rs`) are parsers *for*
one specific grammar by construction (README: the annotation parsers bootstrap themselves out of a
cycle), several are test assertions, and engine-builtin names such as `epsilon` are not grammar rule
names at all. ⛔ Do NOT quote "26 breaches"; the measured claim is **2 adjudicated, 24 unadjudicated,
and no enforcer for the class**.

**What this leaf should own (not started, not blocking):** (a) adjudicate the remaining 24 with a
stated legitimacy criterion — bootstrap parser / test / engine builtin vs. shared engine-codegen;
(b) decide whether the two confirmed sites move INTO the EBNF (a lexical/`@generate` annotation for
the whitespace case; the real pattern written into `semantic_annotation.ebnf` for the override case)
or are recorded as justified exemptions; (c) extend `check_ebnf_source_of_truth.sh` to the second
breach shape, since the record names it and nothing enforces it. ⛔ (c) needs (a) first — an enforcer
built before the legitimacy criterion exists would fail on the bootstrap parsers and be waived
immediately, which is how a gate becomes decoration.

## Current Frontier

- `.3` FIX regex (EBNF-SOT, CONSUMER path) — the remaining substantive leaf. (See below.)
- **DONE this session:** `.2` audit, `.2.1` root-cause correction, `.5` enforcement gate.
  `LEXICAL-ANNOTATIONS.5` (routed OUT — the cert-coverage lever) is also DONE (`-0022`/`-0023`, 39→9→3).
- `.3` FIX regex (EBNF-SOT, CONSUMER path) — RE-SCOPED after `.2.1`: for the validator-rejected constructs
  the generator emits (`\u` via `find_invalid_escape_i`; unrecognized `(*verb)` via
  `find_invalid_verb_construct`), decide encode-in-EBNF (tighten the grammar to match PCRE2 — e.g. drop
  `unicode_escape`; gate `directive_name` to the recognized verb set) vs relax/remove the out-of-band
  check. **Acceptance (re-scoped): the CONSUMER path `parse_with_regex_detail` no longer rejects
  generator-valid samples — the generate→`parse_with_regex_detail` divergence (8 with spacing / up to 19
  without) → 0 — NOT cert-coverage `sample_parse_failures`** (which is validator-free). RGX conformance
  unchanged. Each construct its own leaf, tools-first, measured. Lower priority than the LEXICAL fix.
- (then) `.5` ENFORCE — a gate/lint flagging any new hand-written post-parse acceptance check not encoded
  in the EBNF.
- `.4` GENERALIZE — NO-OP per the `.2` audit (regex is the sole instance); kept as a checkpoint to
  re-run the audit after `.5` lands.

## Decisions

- The rule (above) is the binding principle. Recorded as decision
  [[project_ebnf_is_single_source_of_truth]] and KM `ebnf-single-source-of-truth`.
- Composes with — does NOT replace — `GRAMMAR-WELLFORMED` (the certifying-linter duality this protects).

## Verification log

- `.1` — tool-backed root cause (`parseability_probe`: `\u{b7a2}`→"unsupported regex escape \u";
  `(*xjDD)`→"unrecognized PCRE2 verb"; `\x{b7a2}`/`(?|a)`/`(?P>n)`/`(?(1)a)` parse). Source pinned:
  `rust/src/regex_compile_validation.rs`. Generator + EBNF confirmed to NOT reference it.
- `.2` — read all 12 `parse_with_*_detail` bodies in `parser_registry.rs`; only `parse_with_regex_detail`
  (:301) applies a post-parse check (`validate_regex_compile_contract`, :305). Enumerated its 10
  sub-validators (`grep find_invalid_*` over `regex_compile_validation.rs:18-52`). Confirmed
  `annotation_validator.rs` is build-time (not referenced by `parser_registry.rs`). Pure-docs audit; no
  code change. `mdbook_docs_gate` green; docpath + memarch guards green.
- `.2.1` — regex-focused `ast_pipeline` build (`--features generated_parsers,ebnf_dual_run`, big parsers
  skipped via `PGEN_*_PARSER_PATH=/nonexistent`). Baseline `--report-certificate-coverage --entry-rule
  regex --count 200 --seed 0` = `sample_parse_failures=39`, DETERMINISTIC across 2 runs. Bucketed the
  same 200 via `parseability_probe --parse regex`: 39 STRUCTURAL + 8 validator-only (1 `\u` + 7 other);
  39 structural == cert-coverage's 39. Clean-vs-spaced probes: `(*ACCEPT)`✓/`(*ACCEPT )`✗,
  `(?P>Nae)`✓/`(?P>Nae )`✗, `(?(j))`✓/`(?(j ))`✗. Clinching: `--no-word-boundary-spacing` regen collapses
  STRUCTURAL 39→2. Source-confirmed `parse_and_cover_regex` (:327) omits the validator (:324). Pure-docs
  correction; no code change.
- `.5` — `scripts/check_ebnf_source_of_truth.sh` passes clean on the tree (`ebnf-source-of-truth: OK`);
  negative test (appended a simulated `use crate::vhdl_compile_validation::…` to `parser_registry.rs`)
  FAILS it with the diagnostic, then restored clean. Wired into `.githooks/pre-commit` + CI
  (`memory-architecture-gate.yml`). Book note added (`mdbook_docs_gate` green).

## Commit log

- `.1` → `PGEN-EBNF-SOT-0001`.
- `.2` → `PGEN-EBNF-SOT-0002`.
- `.2.1` → `PGEN-EBNF-SOT-0003`.
- `.5` → `PGEN-EBNF-SOT-0004` (this slice).

## Changelog

- 2026-06-07: tree created (`PGEN-EBNF-SOT-0001`), triggered by the regex cert-coverage `\u`/`(*verb)`
  finding routed from `GRAMMAR-WELLFORMED.H.1`/`.G.4.9`.
- 2026-06-07: `.5` enforcement gate DONE (`PGEN-EBNF-SOT-0004`) — `scripts/check_ebnf_source_of_truth.sh`
  flags any NEW out-of-band acceptance validator wired into the parser registry; pre-commit + CI wired.
  Remaining substantive leaf: `.3` (consumer-path regex fix). `LEXICAL-ANNOTATIONS.5` (the cert-coverage
  lever) DONE separately (39→9→3).
- 2026-06-07: `.2` audit DONE (`PGEN-EBNF-SOT-0002`) — regex is the sole out-of-band-validator instance
  across all 12 parse paths; full 10-check surface recorded; `.4` reduced to no-op; frontier → `.3`.
- 2026-06-07: `.2.1` root-cause correction DONE (`PGEN-EBNF-SOT-0003`) — cert-coverage `sample_parse_failures`
  are LEXICAL (word-boundary over-insertion), NOT validator; `.1` attribution corrected; `.3` re-scoped to
  the consumer path; dominant cause routed to `LEXICAL-ANNOTATIONS.5`; frontier → `LEXICAL-ANNOTATIONS.5`
  then `.3`.
