# REGEX-PCRE2-FIDELITY: regex accepts/rejects exactly what PCRE2 does (default), with a relaxed opt-out — EBNF-driven

## Metadata

- Tree ID: `REGEX-PCRE2-FIDELITY`
- Status: `active`
- Family / slice-id prefix: `PGEN-REGEX-PCRE2-<NNNN>`
- Roadmap lane: regex parser quality — PCRE2-faithful-by-default acceptance with an opt-out relaxed mode,
  encoded in the EBNF via semantic annotations (engine = last resort)
- Created: `2026-06-07`
- Owner: repo-local workflow
- Director directive: [[project_regex_pcre2_faithful_by_default_relaxed_optout]]

## Goal

The `regex` parser SHALL, in its **default** mode, accept exactly what **PCRE2** accepts and reject
exactly what PCRE2 rejects (PCRE2 is the de-facto reference; the oracle is `pcre2test` via
`regex_pcre2_compile_oracle_gate`). A **`relaxed`** profile (opt-out) re-admits the broader, non-PCRE2
set. The PCRE2 acceptance rules currently in the out-of-band validator
(`rust/src/regex_compile_validation.rs::validate_regex_compile_contract`, 10 sub-checks) must be encoded
**IN `grammars/regex.ebnf`** as semantic annotations (profile-gating + value-constraint predicates), so
the stimuli generator honors them too; the validator is then removed (the EBNF becomes the single source
of truth — [[project_ebnf_is_single_source_of_truth]], and `scripts/check_ebnf_source_of_truth.sh` is
satisfied by construction). Engine changes ONLY as a last resort (the standing no-workarounds hierarchy).

## Non-Goals

- Re-implementing PCRE2's *matching* engine. This is about the **accepted language** (compile-time
  accept/reject) + the **AST shape**, not runtime match semantics.
- Forcing a relaxed-mode definition of "valid" — relaxed simply lifts the PCRE2-only restrictions.
- A regex-specific engine hack. Any new primitive must be GENERAL/parser-agnostic.

## Acceptance Criteria

- `regex.ebnf` carries a `relaxed` profile; **default mode = strict PCRE2**, `relaxed` = superset.
- Every PCRE2 accept/reject rule in `validate_regex_compile_contract` is encoded in the EBNF (profile-gate
  or value-constraint predicate); the validator is deleted.
- Default mode passes `regex_pcre2_compile_oracle_gate` (matches `pcre2test`) with no new divergence;
  relaxed mode is covered by its own tests.
- The stimuli generator, default mode, emits only PCRE2-valid samples (regex cert-coverage
  `sample_parse_failures` → its true floor; the `[]`/`\u`/`(*verb)` residuals resolve here).
- `check_ebnf_source_of_truth.sh` green with the validator gone (no out-of-band acceptance gate).
- Full released-parser lockstep per `COMMIT.md` (regen + RGX conformance + AST-shape manifest + regex
  book + integration contract + bug ledger + release/contract version) on each behaviour-affecting leaf.

## `.1` Scoping result (2026-06-07, `PGEN-REGEX-PCRE2-0001`) — tool-backed

**Mechanisms confirmed present (parser-agnostic):** `@profiles` profile-gating (codegen emits a profile
guard for any grammar, `ast_based_generator.rs:7969`; `set_grammar_profile`/`grammar_profile` plumbing);
annotation value-constraints `@predicate` + `len_bounds` + `numeric_bounds`; PCRE2 oracle
`regex_pcre2_compile_oracle_gate.sh` (`pcre2test`). `regex.ebnf` is currently single-profile → adding
`relaxed` is additive.

**The PCRE2 rules to migrate (the 10 `validate_regex_compile_contract` sub-checks) → EBNF encoding plan:**

| # | Validator check | PCRE2 rule (rejects) | EBNF encoding approach |
| --- | --- | --- | --- |
| 1 | `find_invalid_escape_i` | unsupported escapes (`\u`, …) | profile-gate `unicode_escape` etc. `@profiles:["relaxed"]` |
| 2 | `find_invalid_property_escape` | invalid `\p{…}` property names | `@predicate` on property name (valid set) / profile-gate |
| 3 | `find_invalid_named_escape_or_group_name` | group/name validity + length ≤ 128 | `@predicate` `len_bounds` + name charset |
| 4 | `find_invalid_counted_quantifier` | `{N,M}` bounds (N≤M, ≤ 65535) | `@predicate` `numeric_bounds` / N≤M |
| 5 | `find_invalid_numeric_callout` | `(?C N)` numeric range | `@predicate` `numeric_bounds` |
| 6 | `find_invalid_verb_construct` | unrecognized `(*VERB)` / start-option | gate `directive_name` to the known verb/option set (keyword rule); arbitrary names → `relaxed` |
| 7 | `find_invalid_char_class_construct` | empty `[]`, malformed class | require non-empty class (PCRE2 first-`]`-is-literal); empty `[]` → `relaxed` |
| 8 | `find_invalid_quantified_anchor` | quantified anchors (`^*`, …) | `@predicate` / structural; lift in `relaxed` |
| 9 | `find_invalid_scan_substring_capture_list` | malformed scan/substring capture list | structural / `@predicate` |
| 10 | `find_invalid_keep_out_escape_in_lookaround` | `\K` inside lookaround | **contextual** — likely the hard one; may need a new parser-agnostic annotation primitive (rung 3), engine only if proven necessary |

**Risk flags:** #10 (`\K`-in-lookaround) is contextual (depends on enclosing construct) — the current
annotation vocabulary may not express it; that is the first candidate for a NEW parser-agnostic
annotation feature (NOT an engine change unless proven necessary). #6 (verb set) needs the full
recognized PCRE2 verb + start-option list (from `pcre2_verb_argument_rule` / `is_pcre2_start_option_name`).

## Task Tree

- ID: `REGEX-PCRE2-FIDELITY`  Status: `active`  Children: `.1`..`.5`
- ID: `.1`  Status: `done`  Goal: scope — confirm mechanisms, enumerate PCRE2 rules, map each to its
  EBNF encoding, flag risks. Acceptance: the table above + the decision record. Commit: `PGEN-REGEX-PCRE2-0001`.
- ID: `.2`  Status: `done` (`PGEN-REGEX-PCRE2-0003`)  Goal: profile scaffolding — establish the explicit
  `pcre2` default (parse side). DONE: `normalize_generated_grammar_profile` gained a `regex` arm
  (unspecified/`pcre2`/`strict` → `pcre2`; `relaxed` → `relaxed`; its cfg widened to
  `any(sv, regex)`); `parse_with_regex_detail` / `parse_with_regex_ast_json` take + thread a profile and
  `set_grammar_profile` (owned into the worker closure); `parse_and_cover_regex` honors its profile param;
  the 2 dispatch call sites pass `grammar_profile`. VERIFIED no-op: regex cert-coverage `sample_parse_failures`
  = 3 (default) AND 3 (`--grammar-profile relaxed`) — unchanged (no constructs gated yet); lib `--lib`
  614/614; regex-focused tests 110/0; clippy source 0 errors. Rust-only (NO regen). The generator-side
  default rides with `.3.1` (where it first matters for not emitting `\u`).
- ID: `.3`  Status: `pending`  Goal: encode-in-EBNF per construct (one sub-leaf per row above), each:
  encode (profile-gate / predicate) → migrate/refine the matching `validate_regex_compile_contract` check
  → verify PCRE2-oracle (default) + relaxed-mode + cert-coverage, tools-first, one at a time, measured.
  Children `.3.1`..`.3.10` map to rows 1–10 (start with the generator-tripping `\u`, then `(*verb)`, `[]`).
- ID: `.3.1`  Status: **`done`** (`PGEN-REGEX-PCRE2-0007`; implemented per **DESIGN COMPLETE
  `PGEN-REGEX-PCRE2-0006`**, which superseded `-0004`/`-0005`) — see the "`.3.1` DESIGN COMPLETION"
  section below for the executed plan and the "`.3.1` IMPLEMENTATION OUTCOME" note.
  Goal: PCRE2-align `\u` (and its 5 validator siblings `\U \F \l \L \i`).
  **Design history (provenance):** `-0004` "bounded `\u{…}`" was flawed; `-0005` corrected to the
  `simple_escape`/`class_simple_escape` catch-all restructure but was STILL INCOMPLETE — it omitted the
  THIRD catch-all `class_range_literal_escape_letter` (it explicitly lists `F L U I i l u`), which would
  leak `\u` etc. in class-range position once `find_invalid_escape_i` is deleted. `-0006` (tool-backed:
  `pcre2test` oracle + grammar read) completes the design across all three catch-alls and pins exact
  positional-ref recomputations.
  **⚠️ `-0004` correction (tool-backed): gating `unicode_escape` alone is INSUFFICIENT.** Empirically
  (`parseability_probe`): `\g`/`\a` parse via the `simple_escape` catch-all; `\u{41}`/`\uZ` are rejected
  by the VALIDATOR, not structurally — `simple_escape` (`escape_unit`'s last alt, `regex.ebnf:531/:543`,
  `!"o{" !"x{" !"p{" !"P{" any_char`) matches `\u` (any letter). So with `unicode_escape` gated out in
  default, `\u{…}` does NOT get rejected — it just shifts to `simple_escape` (parsed as `\u` + `{…}`), and
  the `-0004` "refine the validator to not reject `\u{`" tweak would make default *accept* it. WRONG.
  **Corrected design — the real lever is the `simple_escape` (+ `class_simple_escape`, `:449`) catch-all:**
  (1) profile-gate the 6 unsupported escape letters (`i F l L u U`): a strict (untagged, always-active)
  `simple_escape` variant that EXCLUDES them (`!"i" !"F" !"l" !"L" !"u" !"U"` added to the existing
  `!"o{" !"x{" !"p{" !"P{"` + RGX-0087 `\8`/`\9` guards) + a `@profiles:["relaxed"]` variant that admits
  them (`simple_escape = simple_escape_strict | simple_escape_relaxed`); same for `class_simple_escape`;
  (2) tag `unicode_escape` `@profiles:["relaxed"]` (braced shape relaxed-only); (3) generator-side `pcre2`
  default (the `.2` parse-side default's GENERATION twin — via `apply_grammar_profile_filter` defaulting
  regex `None`→`pcre2`, `main.rs:2196`); (4) then `find_invalid_escape_i` can be FULLY removed (grammar
  owns all 6). **MUST preserve** `simple_escape`'s existing guards (`\o{`/`\x{`/`\p{`/`\P{`, RGX-0087
  `[89]`) + the `{type:"escape",kind:"shorthand",char:$N}` AST shape in both variants — a core-rule
  restructure, higher-risk → careful released slice. Conformance-neutral on DEFAULT (default rejected the
  6 escapes before via the validator, after via the strict variant) → RGX conformance unchanged; relaxed
  GAINS them. Verify: `regex_pcre2_compile_oracle_gate` (default), relaxed probe, cert-coverage (no new
  fail), lib, RGX conformance; regen `generated/regex_parser.rs`; released lockstep (manifest `unicode_escape`
  now relaxed-only + book + contract + ledger + release/contract bump). Fresh context for the lockstep.
- ID: `.3.2`  Status: **`done`** (`PGEN-REGEX-PCRE2-0008`) — landed: `directive_name` split strict (8 verbs +
  26 start-options, longest-first, case-sensitive) | `@profiles:["relaxed"]` catch-all; validator's
  unrecognized-name reject removed (structural checks kept), so default rejects unrecognized verb names by
  grammar (conformance-neutral: oracle 46/292/338 byte-identical) + relaxed re-admits arbitrary names.
  VERIFIED: matrix (default rejects `(*FOO)`/`(*MARKX)`/`(*accept)`, accepts recognized; relaxed accepts
  arbitrary; `(*MARK)`/`a(*UTF)` structural-reject both) + lib 612/0 + 651/0 + oracle GREEN + clippy strict
  + cert-cov default 4→1 (only empty-`[]` residual left; relaxed 5 all empty-class residuals, no verb
  failures) + both book gates GREEN. Surface-neutral, no version bump. Lockstep: regex book `directive_name`
  + changelog + HTML, contract Maintenance-Update addendum, parser-families. Goal: PCRE2-align `(*verb)` NAMES — validator
  check #6 `find_invalid_verb_construct` (NOTE: leaf numbers follow priority/work-order `\u`→`(*verb)`→`[]`,
  NOT the validator row index; this is row 6 of the `.1` table). The grammar's `directive_name`
  (`regex.ebnf`, `/([A-Za-z][A-Za-z0-9_\-]*)/`) accepts ANY name, so the generator emits `(*FOO)` that the
  out-of-band validator rejects (the EBNF-SOT duality). **Design (tool-backed `pcre2test` 10.47):** split
  `directive_name` into a strict (default `pcre2`) keyword ordered-choice of EXACTLY the recognized set —
  8 verbs (`MARK ACCEPT F FAIL COMMIT PRUNE SKIP THEN`) + 26 start-options (`UTF UTF8 UTF16 UTF32 UCP
  NOTEMPTY NOTEMPTY_ATSTART NO_AUTO_POSSESS NO_DOTSTAR_ANCHOR NO_JIT NO_START_OPT CASELESS_RESTRICT
  TURKISH_CASING LIMIT_HEAP LIMIT_MATCH LIMIT_DEPTH LIMIT_RECURSION CR LF CRLF ANY NUL ANYCRLF
  BSR_ANYCRLF BSR_UNICODE`), ordered **longest-first** for prefix overlaps (`FAIL`>`F`,
  `UTF32/16/8`>`UTF`, `NOTEMPTY_ATSTART`>`NOTEMPTY`, `ANYCRLF`>`ANY`, `CRLF`>`CR`) — and a
  `@profiles:["relaxed"]` catch-all variant = the original regex (`directive_name = directive_name_strict |
  directive_name_relaxed`). Case-sensitive (`(*accept)`/`(*Skip)` → REJECT, matches PCRE2). Default then
  rejects unrecognized verb names BY GRAMMAR (conformance-neutral: rejected before via validator); `relaxed`
  re-admits arbitrary names. **No AST-shape/manifest change** (`directive_name` has no return annotation;
  the strict/relaxed variants are passthrough). The finer STRUCTURAL checks (MARK-arg-required,
  start-option position, `=value` numeric, quantified-ACCEPT-only) STAY in `find_invalid_verb_construct`
  for now (harder to express in grammar; the validator's unrecognized-name branch becomes grammar-shadowed
  but is removed at capstone `.4`). Verify: matrix (default rejects `(*FOO)`/`(*MARKX)`/`(*accept)`,
  accepts the recognized set; relaxed accepts arbitrary) + `regex_pcre2_compile_oracle_gate` (no new
  divergence) + cert-coverage + lib + clippy; regen LOCAL. Lockstep IFF surface changes (assess —
  likely surface-neutral like `.3.1`, so book note only, no version bump).
- ID: `.3.7`  Status: `done` (root-cause `PGEN-REGEX-PCRE2-0009`; (a) DONE `PGEN-REGEX-PCRE2-0010`;
  (b)+(c) DONE `PGEN-LEXICAL-ANNOTATIONS-0024` via the LEXICAL-ANNOTATIONS tree)
  Goal: drive regex DEFAULT-profile cert-coverage `sample_parse_failures` → 0. Root-caused (2026-06-08) into
  3 generator↔parser round-trip causes (each minimal-repro'd via `parseability_probe --parse regex`).
  **ALL THREE CLOSED:** regex DEFAULT cert-coverage `sample_parse_failures` **16→0** (count 200/seed 0,
  deterministic), seed 7 17→0, count 500/seed 0 0 — the empty-class + spacing categories are gone. A
  DISTINCT residual surfaced at seed 1 (18→1): `\98495*`, a **numeric-backreference over-generation** (the
  generator emits `\98495` = a backref to a non-existent group, which the parser correctly REJECTS
  PCRE2-faithfully). It is NOT spacing — the (b)/(c) fix UNMASKED it (the spacing bug had been emitting
  `\9 8495`, which parsed as `\9`+literals). NEW leaf `.3.12` owns it (see below):
  - **(a) empty char class `[]`/`[^]`** — DONE (`-0010`). PCRE2: the first `]` after `[`/`[^` is a LITERAL
    member, so `[]`/`[^]` are unterminated, not empty classes. The former `char_class = "[" negation?
    class_initial_close? class_body "]"` (`class_body = class_item*`) let the generator emit `[]`/`[^]`
    (no-initial-close AND empty-body). FIX = split `char_class` into two alts so a class always has ≥1
    member: alt 1 `"[" negation? class_initial_close class_body "]"` (the `[]…]` form, `initial_close:true`)
    | alt 2 `"[" negation? class_body_nonempty "]"` (`class_body_nonempty = class_item+`, `initial_close:[]`).
    AST shape PRESERVED exactly (`[]]`→initial_close:true,body:[]; `[x]`→initial_close:[],body:[x];
    `[^x]`→negated:true). VERIFIED: `[]`/`[^]` reject, `[]]`/`[^]]`/`[a-z]`/`[]x]`/`[\QxY\E]` pass; oracle
    BYTE-IDENTICAL; manifest synced (172→173, both char_class branches); self-hosting intact (0 `/.../`, 0
    `match_regex`); lib 615/0, generated_parsers 654/0, clippy ✓. The generator can no longer emit `[]`/`[^]`.
    (Note: the cert-cov COUNT is sample-dependent — at count 200/seed 0 it read 14→16 across the grammar
    change, NOT a regression: the empty-class CATEGORY is structurally gone; the residual is now spacing.)
  - **(b) `(?(R N)` spacing** + **(c) name/condition spacing** — **DONE (`PGEN-LEXICAL-ANNOTATIONS-0024`,
    2026-06-08)** via the LEXICAL-ANNOTATIONS tree (leaf `.6`, lexical-token cohesion). Fix = generator-only
    declarative atomicity: a rule whose return is `$text`/`$0` (`MatchedText`) or which carries a
    `@transform` directive is ONE lexical token, so (intra-rule) its internal word-boundary joins are
    suppressed and (cross-rule) a preceding word char fuses with a following atomic-token-rule segment.
    Fixes `name` (`abc`), `recursion_condition` (`R1`), `hex_escape` (`xAB`), `hex_digits`/`octal_digits`,
    `prop_name`, `directive_name_relaxed`, the comment/callout payloads. Surface-neutral (no grammar/regen/
    AST/version change). VERIFIED: cert-cov 16→0; repros pass; lib 618/0; cross-family + oracle + self-host
    gates green. CONFIRMED root-cause (2026-06-08, repros + grammar read): the word-boundary spacing's concat
    join (`stimuli_generator.rs::append_generated_segment`, the choke point for sequences + quantifier
    repetition) works on ACCUMULATED characters and CROSSES rule boundaries by design (so it separates
    `module` + `automatic`). It inserts a space whenever the tail is word-shaped and the next char is a word
    char — which is WRONG inside a single lexical token. **(c)** `name = (letter|'_'|unicode_char)(letter|
    digit|'_'|unicode_char)* -> $text` is a CHAR-SEQUENCE (self-hosting; was a `/.../` single unit before),
    so the join separates its chars → `(?P=a b c)`/`(?P<a b>x)` reject (vs `(?P=abc)` pass). **(b)**
    `recursion_condition = "R" digits?` → the join separates `R` from `digits` → `(?(R 1)x)` rejects (vs
    `(?(R1)x)` pass). SELF-HOSTING-INDUCED: the `/.../`→char-sequence/`$text` conversions exposed the join.
    The hard part = the heuristic can't distinguish intra-token fusion (`R1`, name chars) from legitimate
    inter-token separation (`module automatic`) by word-shape alone. FIX DIRECTION (LEXICAL-ANNOTATIONS,
    careful, cross-grammar — must keep `stimuli_cross_family_platform_gate` green): a rule that IS one lexical
    token must generate its body as ONE fused unit (no internal word-boundary join). For (c) the `$text`
    annotation already declares "one token" → suppress the intra-rule join when generating a `$text` rule.
    For (b) `recursion_condition` returns a STRUCTURED object (not `$text`) yet `R`+digits is one token → needs
    a token-cohesion signal (e.g. a no-internal-spacing annotation, or treating a `literal + $text-rule`
    adjacency as cohesive). THEN re-measure → regex default `sample_parse_failures` → 0. (cert-cov count is
    sample-dependent — judge by the category being gone, not the raw number.)
- ID: `.3.11`  Status: `pending` (DISCOVERED `PGEN-REGEX-PCRE2-0006`, tool-backed)  Goal: full PCRE2
  **escape whitelist** — strict/default mode accepts ONLY PCRE2's recognized escape letters; the broad
  `simple_escape`/`class_simple_escape`/`class_range_literal_escape_letter` catch-alls become the `relaxed`
  superset. **Why a new leaf:** the `pcre2test` oracle shows PCRE2 rejects EVERY unrecognized `\<letter>`
  (e.g. `\I \J \m \M` → error 103), not just `find_invalid_escape_i`'s 6 (`i F l L u U`). So `.3.1`
  (six-letter migration) is a conformance-NEUTRAL stepping stone that only re-homes the validator into
  the grammar; this leaf is the eventual full-fidelity end-state and would SUBSUME `.3.1`'s six
  exclusions (strict variant = recognized-only). Bigger/riskier restructure → its own design + released
  slice. Oracle facts: [[reference_pcre2_unsupported_escape_oracle]].
- ID: `.3.12`  Status: **`done`** (DISCOVERED `PGEN-LEXICAL-ANNOTATIONS-0024`; CLOSED `PGEN-STORE-AWARE-GEN-0003`, 2026-06-08, via the `STORE-AWARE-GEN` tree)
  Goal: **stop the generator emitting PCRE2-INVALID numeric backreferences.** CLOSED: the
  semantic-store-aware generation MVP (`STORE-AWARE-GEN.3`) emits `regex_capture_group` facts during
  generation and prunes `numeric_backreference` when no groups exist (the sound `count==0` necessary
  condition), so the generator no longer emits `\98495`-style backrefs to non-existent groups. regex
  DEFAULT cert-coverage `sample_parse_failures` = 0 across the seed sweep (seed 0/1/7/13 + count 500).
  Surface-neutral (generator-only, no regen/version bump). The tight `$index ≤ count` bound (count ≥ 1
  over-value) is the `STORE-AWARE-GEN.4` refinement (did not arise in the sweep). Surfaced when the `.3.7`
  (b)/(c) spacing fix UNMASKED it (it had been hidden because the spacing emitted `\9 8495` = `\9`+literals,
  which parsed; the faithful generator now emits `\98495` which the parser correctly rejects). Tool-backed
  (`parseability_probe --parse regex`): `\9` PASSES, `\98`/`\984`/`\98495*` REJECT (PCRE2-faithful: `\98…`
  with no group 98 is err 115, the documented RGX-0087/0088 family). Root: `numeric_backreference =
  "\\" backreference_digits` with `backreference_digits = nonzero_digit digit+` over-generates multi-digit
  backreferences to non-existent groups. Fix direction (director-decided 2026-06-08): the grammar already
  gates this PCRE2-faithfully via `@predicate fact_count_at_least(regex_capture_group, $index)` on
  `numeric_backreference`; the defect is that the GENERATOR is predicate-blind. A fixed `numeric_bounds`
  cap would be a guess (the valid bound is the context-dependent capture-group count). The principled fix
  is the new **semantic-store-aware generation** capability — owned by the **`STORE-AWARE-GEN`** tree
  (director directive 2026-06-08, [[project_store_aware_generation]]): a generation-time semantic store
  that emits `regex_capture_group` facts as it generates and gates the backreference index by
  `fact_count_at_least`. `.3.12` is the concrete driver/closer of `STORE-AWARE-GEN.3`; verify cert-cov
  seed 1 → 0 + seed sweep + RGX conformance + oracle. Low-frequency (seed-dependent); not a spacing
  concern. Composes with `.3.11` (escape whitelist).
- ID: `.3.13`  Status: **`done`** (`PGEN-REGEX-PCRE2-0011`, 2026-07-07 session #60; regex release
  `1.1.81`→**`1.1.82`**, contract `1.1.83`→**`1.1.84`**, AST-dump schema stays `1`, ledger **`REGEX-0088`**;
  EVIDENCED by `PGEN-STIMULI-SIGNOFF-0015` — the STIMULI-SIGNOFF.13 duality-break hunt + differential oracle
  probe; design §3/§4 of `docs/tasks/STIMULI-SIGNOFF-13-post-parse-contract-design.md`)
  Goal: encode row 8 (quantified anchors) STRUCTURALLY — split `piece` so the full non-quantifiable anchor
  set `{^, $, \A, \b, \B, \G, \z, \Z, \K}` cannot take a quantifier (POSIX aliases `[[:<:]]`/`[[:>:]]` STAY
  quantifiable — oracle-verified parity); AST shape preserved; migrate/remove
  `find_invalid_quantified_anchor` same-slice. **This leaf ALSO fixed a REAL released-parser
  accepts-invalid DIVERGENCE:** PGEN accepted `\A*` `\b*` `\B?` `\G+` `\z*` `\Z*` `\K*`, PCRE2 10.47
  rejects all seven (err 109) — the validator checked only `^`/`$`; latent because the oracle corpus lacks
  the forms.
  Verification: `done — full evidence in the Acceptance Checklist below. LANDED: (1) piece gains the anchor
  branch (anchor !quantifier -> {type:"piece", atom:$1, quantifier:[]}; anchor removed from atom) — the
  !quantifier lookahead gives the ORACLE-EXACT boundary (counted forms \A{2}/\A{2,}/\A{2,3}/\A{,2} reject;
  non-quantifier braces ${/\A{a}/\A{2/\A{}/^{a} stay literal-accepted); (2) simple_escape restructured to a
  POSITIVE letter enumeration (simple_escape_tail/letter + strict 39 letters + @profiles:["relaxed"] extra
  6) excluding the 7 anchor letters in BOTH profiles — generation-faithful (the generator is
  lookahead-blind, so the old guard idiom was invisible to generation; also retro-fixes the .3.1 six-letter
  guards the same way); the o{/x{/p{/P{ 2-char guards stay (no positive spelling; generation-safe since the
  brace forms belong to the dedicated octal/hex/property rules); (3) find_invalid_quantified_anchor DELETED
  (call + fn + test); new full-stack pin regex_quantified_anchors_reject_at_the_grammar_layer_pcre2_faithfully
  in parser_registry (18 rejects / 22 accepts / both-profile tightening via parse_sample_detail_with_profile
  — NOTE: parse_sample_with_profile threads profiles only for SV — / relaxed \u regression guard); manifest
  inventory re-derived from generated/regex_return_annotations.json (5-entry diff: piece branch insert +
  shift, simple_escape_strict/relaxed → simple_escape@$5).`
  Commit: `PGEN-REGEX-PCRE2-0011`

### REGEX-PCRE2-FIDELITY.3.13 — Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — duality class: hunter `--directed-generation-goal duality_break` on regex seeds 0/7/42 emitted `DUALITY-BREAK: signature="quantifier cannot be applied directly to an anchor" … shrunk_reproducer="$*"` at every seed. Divergence: `printf '\A*' | parseability_probe --parse regex` → ACCEPT while `pcre2test` 10.47 rejects `/\A*/` err 109 (same for `\b* \B? \G+ \z* \Z* \K*` + counted forms — the full differential matrix in the STIMULI-SIGNOFF-13 design §3).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: `piece = atom quantifier?` with `atom = … | anchor | …` (regex.ebnf:54/:149) structurally permits any anchor+quantifier, and the PCRE2 rule lived OUT-OF-BAND in `find_invalid_quantified_anchor` (regex_compile_validation.rs:1356), invisible to generation ([[project_ebnf_is_single_source_of_truth]]). WHERE the divergence: that validator matched only bytes `^`/`$` (`b'^' | b'$'` arm) — the 7 escape-anchor spellings were never checked; latent because the PCRE2-oracle corpus contains no quantified escape-anchors. Probe evidence: every reproducer failed with the CONTRACT message (not a grammar backtrack) pre-change ⇒ grammar-accepted; `\A*` failed NOWHERE ⇒ parser-accepted (the divergence).
- [x] **FIX** — fix-hierarchy GRAMMAR tier (no engine change): the anchor `piece` branch + `!quantifier` + the positive `simple_escape` letter enumeration (both profiles); validator branch deleted same-slice (the `.3.2` migration precedent).
- [x] **ADDRESSED (verified)** — verdict matrix pre→post: EXACTLY the 8 target flips (`\A*` `\A{2}` `\b*` `\B?` `\G+` `\z*` `\Z*` `\K*` ACCEPT→REJECT), zero collateral changes across the 49-pattern matrix; `$*`/`^*`/`${2}` now reject at the GRAMMAR layer (`Parser did not consume full input`, not the contract message); hunter re-run seeds 0/7/42: the quantified-anchor signature GONE (directed rejections 6/7/11 → 4/1/1 per 100; residual classes = the `.3.14`/`.3.15`/`.3.17` classes + the predicted latent start-option-position class, exactly per the design); new full-stack pin green.
- [x] **NO REGRESSION** — 34/34 still-accepted matrix samples' ASTs cmp BYTE-IDENTICAL pre/post (anchors, groups, quoted-runs, escapes, POSIX aliases, `${`); regex cert `CERTIFICATE-COVERAGE: grammar='regex' … total=200 proof=0 witness=200 UNKNOWN=0 fully_certified=true (sample_parse_failures=0 …)` at seeds 0/7/42, byte-identical re-runs (total 198→200 = the 2 net new rules, both witnessed); `--lint-grammar` 0 errors / 0 profile-orphans (200 rules); lib suites dual **880/0** (+1 pin), `generated_parsers` **838/0**, no-features **763/0**; `parse_harness_equivalence_gate` ✅ (regex stays differential-CERTIFIED); `ebnf_frontend_dual_run_gate` ✅; `regex_pcre2_compile_oracle_gate` ✅; `regex_broader_corpus_proof_gate` ✅ (0 parse failures); svpp cross-guard cert unchanged (`total=74 witness=74 UNKNOWN=0 fully_certified=true spf=0`); clippy source-strict clean.
- [x] **LOCKSTEP** — ledger `REGEX-0088` row (drift-gate authoritative Fixed-in pair) + embedding consts + tracked contract JSON bumped to 1.1.82/1.1.84; integration contract Identity + "Release 1.1.82 / Contract 1.1.84 Highlights — REGEX-0088"; regex book: changelog entry, anchors-chapter "Quantified anchors reject" section, piece/atom/escape chapters updated, tracked HTML regenerated; top-book `parser-families.md` handoff pair + `stimuli-and-quality.md` closure-progress note; ast_shape_contract manifest inventory synced; latent `\E*`/`\Q\E*` spun out to `.3.19`.
- ID: `.3.14`  Status: **`done`** (`PGEN-REGEX-PCRE2-0012`, 2026-07-08 session #61; regex release
  `1.1.82`→**`1.1.83`**, contract `1.1.84`→**`1.1.85`**, AST-dump schema stays `1`, ledger **`REGEX-0089`**
  + **`REGEX-0090`**; EVIDENCED `-0015`)
  Goal: encode row 6's STRUCTURAL residual
  (names were `.3.2`): name-class-conditional directive shapes — MARK-shorthand payload REQUIRED non-empty
  (`(*:)` rejects, err 166); verbs (`MARK ACCEPT F FAIL COMMIT PRUNE SKIP THEN`) take `:`-suffix only
  (`(*SKIP=)`/`(*PRUNE=)` reject, err 160; `(*PRUNE:)` stays accepted — oracle-verified); `=`-suffix only for
  the numeric-value start options (digits payload). Honest bounds: the start-option POSITION check (`a(*UTF)`)
  is contextual — stays in the validator until the capstone finds a shape; quantified-verb (`(*:x)+` rejects,
  `(*ACCEPT)+` accepts) adjudicated during design. Migrate the matched validator branches same-slice.
  Verification: `done — full evidence in the Acceptance Checklist below. LANDED: (1) directive_named split
  into name-class-conditional branches (directive_mark_named "MARK"+required :-payload / directive_verb_named
  7 verbs+optional :-payload / directive_limit_named 4 LIMIT_*+required =digit+ / directive_option_named 21
  bare-only options with literal payload:[] / @profiles:["relaxed"] directive_relaxed_named with an INLINE
  recognized-name-at-boundary negative lookahead so strict shapes bind in BOTH profiles — inlined over the
  positively-witnessed name rules on purpose: a helper referenced only under a negative lookahead can never
  be coverage-witnessed); directive_mark_shorthand requires the payload (the duality-class kill). (2) The
  ORACLE MATRIX (96 patterns, pcre2test 10.47) found and this slice FIXED 3 real accepts-invalid divergence
  spellings beyond the migration set: =digits on non-LIMIT options ((*UTF=5)/(*CR=5)/(*TURKISH_CASING=5)) +
  bare (*LIMIT_HEAP) [REGEX-0089, grammar-encoded] and mid-pattern =-form options a(*LIMIT_HEAP=500) /
  (*FAIL)(*LIMIT_HEAP=5)a [REGEX-0090 — the validator position check ran only in the bare-')' else-branch;
  now unconditional for recognized option names; position stays validator-owned per the honest bound]. (3)
  Validator migration: MARK-shorthand/MARK-required/verb-'='/option-shape branches DELETED;
  pcre2_verb_argument_rule → is_pcre2_verb_name; quantified-verb checks KEPT (→ .3.20). (4) CERT REGRESSION
  root-caused TOOLS-FIRST and fixed in-slice: 4 UNKNOWNs = the stimuli generator has NO generation arm for
  builtin_any_char (mini-grammar isolation: ( !")" builtin_any_char )+ errors "Missing rule"; latent because
  every prior use sat under * where EMPTY generation sufficed — exactly how (*:) was ever emitted) → fix =
  directive_payload_required pairs a positively-enumerated generatable core (directive_payload_core) with the
  superset branch (parse-identical union under longest_match; engine debt → NEW STIMULI-SIGNOFF.14); 1
  UNKNOWN (directive_payload_suffix "NO reach path") = an UNGATED rule referenced only from a PROFILE-GATED
  rule stays in the default cert universe with no reach path (scratch-slot V6 reproduction; the gated parent
  itself is excluded — the 210=200+11-1 arithmetic) → fix = @profiles:["relaxed"] on directive_payload_suffix
  (the directive_name_relaxed precedent; it IS relaxed-only now). (5) In-slice adjudications: quantified-verb
  encoding SPUN to .3.20 (different mechanism — piece-level quantifiability — + needs a relaxed-semantics
  decision; hunter then OBSERVED it at seed 42: (*F)+); LIMIT value RANGE spun to .3.21 (oracle: overflow
  rejects err 160; value-constraint class blocked on 13.2 like .3.16). New full-stack pin
  regex_verb_argument_shapes_reject_at_the_grammar_layer_pcre2_faithfully (25 rejects / 37 accepts /
  both-profile tightening / relaxed unrecognized-name regression). Manifest inventory re-derived (12-entry
  diff: directive_named out, 11 per-class entries in).`
  Commit: `PGEN-REGEX-PCRE2-0012`

### REGEX-PCRE2-FIDELITY.3.14 — Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — duality classes: the `.13.1` hunter emitted `DUALITY-BREAK: signature="MARK shorthand verb requires a non-empty argument" … shrunk_reproducer="(*:)"` (seeds 0/7/42) and `signature="PCRE2 verb is malformed" … shrunk_reproducer="(*PRUNE=)"` (seed 7). Divergences: pre-change probe matrix vs `pcre2test` 10.47 — `printf '(*UTF=5)' | parseability_probe --parse regex` → ACCEPT / PCRE2 err 160; same for `(*CR=5)` `(*TURKISH_CASING=5)` `(*LIMIT_HEAP)` `a(*LIMIT_HEAP=500)` `(*FAIL)(*LIMIT_HEAP=5)a`.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: `directive_mark_shorthand = ":" directive_payload_simple?` (payload OPTIONAL) + `directive_payload_suffix` attaching `:`/`=` to ANY `directive_name` (regex.ebnf pre-change :1143-1149) structurally admit every arg shape; the PCRE2 per-name-class rules lived OUT-OF-BAND in `find_invalid_verb_construct` (regex_compile_validation.rs :436-514), invisible to generation ([[project_ebnf_is_single_source_of_truth]]). WHERE the divergences: the validator's start-option arm accepted `=<digits>)` for EVERY option name and bare `)` unconditionally (no LIMIT-vs-plain distinction, :455-470) — REGEX-0089; and its POSITION check sat in the bare-`)` `else`-branch so `=`-forms skipped it (:456 vs :476) — REGEX-0090. Cert-regression root causes: `Error: Missing rule 'builtin_any_char'` (mini-grammar `( !")" builtin_any_char )+` isolation; zero generation arms in stimuli_generator.rs vs the native matcher at ast_based_generator.rs:1022) and the scratch-slot V6 reproduction of the gated-parent/ungated-child cert-universe signature (`name_part`/`suffix_part` UNKNOWN "NO reach path" exactly mirroring `directive_payload_suffix`).
- [x] **FIX** — fix-hierarchy GRAMMAR tier (no engine change): name-class-conditional `directive_named` branches + required/equals/bare payload rules + the guarded relaxed catch-all + `directive_payload_core` generatable-core pairing + `@profiles` gate on the now-relaxed-only `directive_payload_suffix`; validator shape-branches deleted same-slice (the `.3.2`/`.3.13` precedent), position check made unconditional (REGEX-0090, validator-owned per the honest bound).
- [x] **ADDRESSED (verified)** — verdict matrix pre→post over 96 oracle-pinned patterns: EXACTLY the 6 divergence flips (`(*UTF=5)` `(*CR=5)` `(*TURKISH_CASING=5)` `(*LIMIT_HEAP)` `a(*LIMIT_HEAP=500)` `(*FAIL)(*LIMIT_HEAP=5)a` ACCEPT→REJECT), zero collateral changes; `(*:)`/`(*MARK)`/`(*SKIP=)`-class forms now reject at the GRAMMAR layer; hunter re-run seeds 0/7/42: BOTH `.3.14` signatures GONE (directed rejections 4/1/1 → **1/1/2** per 100; residuals = the tracked `.3.15` `[\E]`, `.3.20` `(*F)+` — now OBSERVED — and the position class, exactly per the design); relaxed-profile matrix: parity preserved (invalid recognized-name shapes reject in relaxed too; `(*FOO)`/`(*FOO=x)`/`(*SKIPX)`/`(*LIMIT_HEAPX=5)` stay relaxed-accepted); new full-stack pin green in-suite.
- [x] **NO REGRESSION** — 30/30 still-accepted directive/verb matrix ASTs cmp BYTE-IDENTICAL pre/post (`--parse-dump-ast-pretty`); regex cert `CERTIFICATE-COVERAGE: grammar='regex' … total=210 proof=0 witness=210 UNKNOWN=0 fully_certified=true (sample_parse_failures=0 …)` at seeds 0/7/42 (total 200→210 = the 11 net-new rules witnessed, `directive_relaxed_named` profile-excluded by construction); `--lint-grammar` 0 errors / 0 profile-orphans (210 rules); lib suites dual **879/0** (= 880 − 2 migrated validator tests + 1 pin), `generated_parsers` **837/0**, no-features **761/0**; `parse_harness_equivalence_gate` ✅ (regex stays differential-CERTIFIED); `ebnf_frontend_dual_run_gate` ✅; `regex_pcre2_compile_oracle_gate` ✅; `regex_broader_corpus_proof_gate` ✅; svpp cross-guard cert `total=74 witness=74 UNKNOWN=0 fully_certified=true spf=0` ×3 seeds unchanged; `mdbook_docs_gate` + `regex_parser_book_gate` ✅; clippy source-strict clean (generated stage = the known pre-existing 178 `eq_op` debt, non-strict by design).
- [x] **LOCKSTEP** — ledger `REGEX-0089`+`REGEX-0090` rows (drift-gate authoritative Fixed-in pair) + embedding consts + tracked contract JSON bumped to 1.1.83/1.1.85; integration contract Identity + "Release 1.1.83 / Contract 1.1.85 Highlights — REGEX-0089/0090" + a supersession pointer on the `.3.2` historical note; regex book: changelog entry, `rules-misc.md` directive section REWRITTEN to the current per-class truth (also purging the stale pre-typed `directive_payload_char` era text), `json-carrier.md` inventory rows re-derived, tracked HTML regenerated; top book `parser-families.md` handoff pair + `stimuli-and-quality.md` closure-progress note (incl. the STIMULI-SIGNOFF.14 finding); ast_shape_contract manifest inventory synced (12-entry diff); new leaves `.3.20`/`.3.21` + `STIMULI-SIGNOFF.14` recorded; `docs/TASK_TREE.md` index updated.
- ID: `.3.15`  Status: **`done`** (`PGEN-REGEX-PCRE2-0013`, 2026-07-08 session #62; regex release
  `1.1.83`→**`1.1.84`**, contract `1.1.85`→**`1.1.86`**, AST-dump schema stays `1`, ledger **`REGEX-0091`**;
  EVIDENCED `-0015`)  Goal: encode row 7's residual (empty-`[]` was `.3.7(a)`): class-member VISIBILITY —
  `stray_class_end_quote` (`\E`), empty `quoted_class_literal` (`\Q\E`) and `empty_quoted_class_literal`
  are PCRE2-INVISIBLE members; the non-empty-class requirement must count only VISIBLE members, allowing
  invisible prefixes before the first-`]`-literal form (`[\E]` / `[\Q]` / `[\E\E]` reject err 106;
  `[\E]x]` stays ACCEPTED — oracle-verified). Migrate the matched class-analyzer paths.
  IN-SLICE ADJUDICATION (design, session #62): the pre-encode oracle matrix (84 cells + 4 range cells,
  pcre2test 10.47) widened the class — PCRE2's class-open model recognizes the NEGATION caret THROUGH
  invisibles (`[\E^]` rejects 106 = the `^` negated, `]` became the initial literal, unterminated) and a
  caret after the negation is an ordinary MEMBER (`[^^]` ACCEPTS — PGEN wrongly rejected, previously
  UNTRACKED). The caret and visibility mechanisms are ONE entangled model in both layers (the validator's
  `^`-skip at `regex_compile_validation.rs:769` approximated negation-through-invisibles), so splitting
  would leave either new accepts-invalid (`[\E^]`) or the flips unfixed → ONE slice encoded the full model.
  17 rejects-valid verdict flips; 3 accepted inputs (`[\E^a]` `[\Q\E^a]` `[\E^-z]`) got the SEMANTIC AST
  correction (negation was mis-parsed as members).
  Verification: `done — full evidence in the Acceptance Checklist below. LANDED: (1) char_class → 3 alts
  ("[" class_negated_open? class_zero_width* class_initial_close class_body "]" / "[" class_negated_open
  class_body_nonempty "]" / "[" class_body_nonempty_nocaret "]"); class_negated_open = class_zero_width*
  negation class_zero_width* -> $2 (negation-through-invisibles; bare-true slot convention);
  class_body_nonempty(_nocaret) = class_zero_width* class_item_visible(_nocaret) class_item*
  -> [$1*, $2, $3*] (mixed-position spread VERIFIED; body list byte-identical);
  class_safe_special_nocaret (the 29-set minus ^) keeps the no-negation first-visible slot caret-free
  STRUCTURALLY (generation-sound, no lookahead); quoted_class_literal_nonempty (char+) fills the visible
  slot; empty_quoted_class_literal -> {type:"class_quoted_literal", body:[]} (zw-position byte-parity);
  !"Q" !"E" guards on BOTH class_simple_escape_strict ($11→$13) / _relaxed ($5→$7) — \Q always the
  quote-opener in classes, so [\Q]/[\Qa]/[a\Q] reject at the grammar. (2) Validator migration:
  scan_char_class's open phase rewritten to the PCRE2 model via new skip_invisible_class_items
  (invisibles → optional ^ → invisibles → optional ]-literal that can seed a RANGE — [\E]-z] accepts /
  [\E]-A] rejects err-108-faithfully, post-land oracle-pinned); the has_substantive_item machinery + the
  no-substantive-] "unterminated character class" error + the ^-skip DELETED (4th compile-contract
  migration); range/POSIX/escape-letter/\N checks unchanged. (3) Scratch-slot design validation BEFORE
  landing: control run (unmodified grammar) byte-identical modulo rule_name; candidate 80/80
  oracle-expected verdicts + still-accepted ASTs byte-identical; forced char_class duality probe
  37/129→7/130 rejects (residual = the pre-existing generation-truncation class, STIMULI-SIGNOFF-tracked).
  One landing bug caught by the post-land matrix re-run: a python-heredoc escaping slip wrote "\Q" for
  "\\Q" in quoted_class_literal_nonempty — fixed, full matrix re-verified. Matrix + baselines + pre/post
  ASTs archived in session scratchpad cls_matrix/. New full-stack pin
  regex_class_member_visibility_rejects_at_the_grammar_layer_pcre2_faithfully (18 rejects / 40 accepts /
  negated-AST assertion / both-profile agreement / relaxed class-escape-letter regression). Manifest
  inventory re-derived (196→202: +6 new annotations, 3 renumbered).`
  Commit: `PGEN-REGEX-PCRE2-0013`

### REGEX-PCRE2-FIDELITY.3.15 — Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — duality class: the `.13.1` hunter emitted `DUALITY-BREAK: signature="unterminated character class" … shrunk_reproducer="[\E]"` at EVERY seed (the standing residual). Divergences: pre-change probe matrix vs `pcre2test` 10.47 — `printf '[\E]x]' | parseability_probe --parse regex` → REJECT ("unterminated character class") while PCRE2 ACCEPTS `/[\E]x]/`; same rejects-valid for 16 more spellings incl. `[^^]` (PCRE2 ACCEPT — negated class of a literal `^`; PGEN REJECT, previously untracked).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: `class_body_nonempty = class_item+` (regex.ebnf) counted the PCRE2-INVISIBLE items (stray `\E`, empty `\Q\E`) toward class non-emptiness, and the `class_simple_escape_*` `any_char` catch-alls admitted `\Q`/`\E` as shorthand escapes — so the generator could emit invisible-only classes ([[project_ebnf_is_single_source_of_truth]]). WHERE the rejects-valid: `scan_char_class` (regex_compile_validation.rs:744) applied the initial-`]`-literal rule only IMMEDIATELY after `[`/`[^` (never after invisibles), errored "unterminated character class" on `]`-with-no-substantive-item (:759-767), and silently SKIPPED a pre-member `^` (:769) instead of modeling negation-through-invisibles — so `[\E]x]`-family and `[^^]`-family valid patterns rejected, and `[\E^a]`-family accepted with a PCRE2-unfaithful non-negated AST.
- [x] **FIX** — fix-hierarchy GRAMMAR tier (no engine change): the full PCRE2 class-open model encoded (3-alt `char_class`, `class_negated_open`, visibility-led bodies with `-> [$1*, $2, $3*]`, structural nocaret first-visible slot, `!"Q"`/`!"E"` guards both profiles); matched validator class-open paths deleted same-slice, scanner aligned via `skip_invisible_class_items` (the `.3.2`/`.3.13`/`.3.14` migration precedent).
- [x] **ADDRESSED (verified)** — verdict matrix pre→post over 84 oracle-pinned cells (80 strict + 4 relaxed): EXACTLY the 17 divergence flips (all REJECT→ACCEPT: `[\E]x]` `[\Q\E]x]` `[\E\E]x]` `[\E\Q\E]x]` `[^\E]x]` `[^\Q\E]x]` `[\E]]` `[\Q\E]]` `[^\E]]` `[^^]` `[^^]x]` `[^\E^]` `[^\Q\E^]` `[\E^]x]` `[\E^\E]x]` `[\E^^]` `[\E\E^]y]`), zero collateral, BOTH profiles oracle-faithful; invisible-only/unterminated-quote/caret-negated-empty families now reject at the GRAMMAR layer; post-land range pins `[\E]-z]`/`[]-z]` ACCEPT + `[\E]-A]`/`[]-A]` REJECT (err-108-faithful); hunter re-run seeds 0/7/42: the `[\E]` signature GONE (directed rejections 1/1/2 → **1/0/0** per 100; sole residual = the tracked `.3.17` scs class); new full-stack pin green in-suite.
- [x] **NO REGRESSION** — still-accepted matrix ASTs cmp BYTE-IDENTICAL pre/post in BOTH profiles except EXACTLY the 3 documented semantic corrections (`[\E^a]` `[\Q\E^a]` `[\E^-z]` → `negated:true`, invisibles dropped — the fix's intended effect, ledger-documented); regex cert `CERTIFICATE-COVERAGE: grammar='regex' … total=217 proof=0 witness=217 UNKNOWN=0 fully_certified=true (sample_parse_failures=0 …)` at seeds 0/7/42, byte-identical re-runs (total 210→217 = the 7 net-new rules, all witnessed); `--lint-grammar` 0 errors / 0 profile-orphans (217 rules); lib suites dual **880/0** (+1 pin), `generated_parsers` **838/0**, no-features **761/0**; validator unit tests 51/51 pre AND post (no stale expectations); `parse_harness_equivalence_gate` ✅ (regex stays differential-CERTIFIED); `ebnf_frontend_dual_run_gate` ✅; `regex_pcre2_compile_oracle_gate` ✅; `regex_broader_corpus_proof_gate` ✅ (0 parse failures); svpp cross-guard cert `total=74 witness=74 UNKNOWN=0 fully_certified=true spf=0` ×3 seeds unchanged; `mdbook_docs_gate` + `regex_parser_book_gate` ✅; clippy: zero findings in touched regions (generated stage = the known pre-existing debt, non-strict by design).
- [x] **LOCKSTEP** — ledger `REGEX-0091` row (drift-gate authoritative Fixed-in pair) + embedding consts + tracked contract JSON bumped to 1.1.84/1.1.86; integration contract Identity + "Release 1.1.84 / Contract 1.1.86 Highlights — REGEX-0091" (verdict table + AST-correction + rejection-layer + duality-closure notes); regex book: changelog entry, `rules-char-class.md` REWRITTEN to the current typed truth (the chapter was raw-envelope-era stale — pre-.3.7 rule text, wrong walking code), `examples-char-class.md` stale "future direction" tail replaced with the class-open model examples (verified shapes), `json-carrier.md` inventory rows (+6 new / char_class updated), tracked HTML regenerated; top book `parser-families.md` handoff pair + `stimuli-and-quality.md` closure-progress note; ast_shape_contract manifest inventory re-derived (196→202); `docs/TASK_TREE.md` index updated.
- ID: `.3.16`  Status: **`done`** (`PGEN-REGEX-PCRE2-0014`, 2026-07-08 session #64; SURFACE-NEUTRAL —
  release stays `1.1.84`, contract stays `1.1.86`, schema stays `1`, NO ledger row; EVIDENCED `-0015`;
  was UNBLOCKED by `STIMULI-SIGNOFF.13.2`)
  Goal (as declared): encode row 5 — `@range: [0, 255]` on a dedicated `callout_number` rule; migrate
  `find_invalid_numeric_callout`.
  **IN-SLICE DESIGN ADJUDICATION (tools-first): the declared `@range` design was REFUTED and the bound
  encoded STRUCTURALLY instead.** The SC-08 value-constraint machinery is ATOM-scoped on BOTH sides —
  the parse guard is spliced only after `match_string`/`match_regex` atoms of the constraint-bearing
  rule (`semantic_value_constraint_tokens` call sites `ast_based_generator.rs:3993/:4054/:4090/:4126/:4142`;
  the `.13.2` interpreter mirror doc pins it: "`rule_reference` delegates to the referenced rule's own
  guards", `parse_harness_interpreter.rs:2505`) and generation sampling lives in `generate_regex_sample`
  (`stimuli_generator.rs:11545`, regex atoms only) — and the self-hosted regex grammar HAS no regex/single
  literal atom spanning a multi-digit number. Generation-probed on a mini grammar: `@range: [0, 255]` on a
  native `digits` body emitted `7562`, `3245`, `0935`, `504`, … (out-of-range) ⇒ `@range` would be INERT on
  both sides and deleting the validator would have opened an accepts-invalid hole. The `.13.2` unblock was
  real only for `/regex/`-bodied rules (the suite shape). SECOND probed hazard: an Or-ROOTED rule gets NO
  rule-level `@transform` span fallback (`semantic_span_transform_tokens` excludes `ASTNode::Or`,
  `ast_based_generator.rs` — emitted-parser probes: choice-root and inline-group-root minis have ZERO
  `__pgen_span_text` blocks; the wrapper shape has it) ⇒ the typed-int carrier needs the wrapper
  indirection. Oracle pinned FIRST (`pcre2test` 10.47): the bound is the VALUE with ARBITRARY leading
  zeros — `(?C255)`/`(?C0255)`/`(?C00)`/`(?C000000000255)`/`(?C010)` ACCEPT; `(?C256)`/`(?C262)`/
  `(?C000000000256)`/`(?C999999999999999999999)` REJECT err 138; condition-callout site identical.
  Verification: `done — full evidence in the Acceptance Checklist below. LANDED: (1) grammar (structural
  tier): callout_arg = callout_number | callout_string; @transform-span callout_number = callout_number_body
  (wrapper — Or-root span-transform hazard); callout_number_body = "0"+ callout_number_core? |
  callout_number_core; callout_number_core = the 5-branch nonzero-led ≤255 encode (250-255 / 200-249 /
  100-199 / 10-99 / 1-9) — out-of-range runs have no fully-consuming parse (the trailing ")" fails) and
  generation is in-range BY CONSTRUCTION (120/120 across seeds 0/7/42 from entry callout_number).
  (2) find_invalid_numeric_callout DELETED (fn + call + 2 unit tests; 5th compile-contract migration).
  (3) New full-stack pin regex_numeric_callout_range_rejects_at_the_grammar_layer_pcre2_faithfully
  (10 rejects / 19 accepts / typed-int AST assertion "arg":255 for (?C0255) / both-profile agreement).
  (4) In-slice incident root-caused tools-first: a mid-verification cert read UNKNOWN=3
  (parsed=true witnessed_target=false on the 3 new rules) — mtime proof: debug ast_pipeline (08:19)
  predated the regen (09:04), so the WITNESS side ran the STALE embedded parser (no callout_number rules
  to witness) while the planner read the new .ebnf; dual-feature rebuild → 220/220 clean ×3 seeds.
  Reinforces [[feedback_verify_sv_parser_regen_mtime]].`
  Commit: `PGEN-REGEX-PCRE2-0014`

### REGEX-PCRE2-FIDELITY.3.16 — Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — duality class (EVIDENCED `-0015`): `printf '(?C262)' | parseability_probe --parse regex` → `Error: parse_full rejected sample … : numeric callout argument exceeds PCRE2 compile limit 255` (the CONTRACT message ⇒ grammar-ACCEPTED, validator-layer reject; same for the condition site `(?(?C262)(?=y)x|z)`); generation duality: `ast_pipeline grammars/regex.ebnf --generate-stimuli --count 60 --seed 0 --entry-rule callout` → **5/60 parser-rejected** (`(?C4135)` `(?C4612)` `(?C359)` `(?C4601)` `(?C3742)`) — the generator is validator-blind ([[project_ebnf_is_single_source_of_truth]]).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: the PCRE2 bound lived OUT-OF-BAND in `find_invalid_numeric_callout` (`regex_compile_validation.rs:364`, call `:34`) while the grammar's `callout_arg = digits | callout_string` admits ANY digit run — invisible to generation. WHERE the declared design fails: the `@range` guard + sampling are ATOM-scoped (codegen call sites `:3993/:4054/:4090/:4126/:4142`; interpreter mirror "rule_reference delegates" `parse_harness_interpreter.rs:2505`; generation `stimuli_generator.rs:11545`) — mini-grammar probe: `@range` on a native `digits` body emits `7562`/`3245`/`0935`/… (inert both sides); plus the Or-root `@transform` span-fallback exclusion (`semantic_span_transform_tokens`, emitted-parser probes: 0 `__pgen_span_text` on choice/group roots vs present on the wrapper shape).
- [x] **FIX** — fix-hierarchy GRAMMAR tier (structural; no engine change, no new annotation): the `callout_number`/`callout_number_body`/`callout_number_core` structural [0, 255] encode with the `@transform`-span wrapper preserving the exact typed-int carrier; validator check deleted same-slice (the `.3.2`/`.3.13`/`.3.14`/`.3.15` migration precedent).
- [x] **ADDRESSED (verified)** — post-land matrix **31/31 oracle-exact** (12 rejects incl. `(?C0256)`/`(?C000000000256)`/`(?C999999999999999999999)`/both sites + 19 accepts incl. `(?C0255)`/`(?C00)`/`(?C010)`/string forms), BOTH profiles agree (pin test); rejection LAYER flipped ((?C262): contract message → `Parser did not consume full input at position 0` = grammar layer, code `E_PARSE_FAILURE` unchanged); duality probe **5/60 → 0/60** (seed 0); generation from `callout_number` **120/120 in-range** ×seeds 0/7/42; new full-stack pin green in-suite.
- [x] **NO REGRESSION** — accepted-callout ASTs **19/19 cmp BYTE-IDENTICAL** pre/post (`--parse-dump-ast-pretty`, incl. `(?C0255)`→`"arg": 255`, `(?C)`→`"arg": []`, string forms, condition site); regex cert `CERTIFICATE-COVERAGE: grammar='regex' … total=220 proof=0 witness=220 UNKNOWN=0 fully_certified=true (sample_parse_failures=0, proof_reverify_failures=0)` ×seeds 0/7/42 (217→220 = exactly the 3 net-new rules, all witnessed); `--lint-grammar` 0 errors / 0 profile-orphans (220 rules); svpp cross-guard cert `total=74 witness=74 UNKNOWN=0 fully_certified=true spf=0` ×3 seeds unchanged; `regex_pcre2_compile_oracle_gate` ✅ **byte-identical baseline** (1857 matches / 46 false-rejects / 292 false-accepts / 338 mismatches = conformance-NEUTRAL); `regex_broader_corpus_proof_gate` ✅ (0 parse failures); `parse_harness_equivalence_gate` ✅ 4/4 (regex stays differential-CERTIFIED over the new rules); `ebnf_frontend_dual_run_gate` ✅; lib suites dual **880/0** / `generated_parsers` **838/0** / no-features **760/0** (= baselines −2 migrated validator tests +1 pin); `check_regex_self_hosting.sh` OK (new rules are literal-only); clippy `clippy_source_all_targets: ok` (generated stage = the known pre-existing 178 `eq_op` debt, non-strict by design); `mdbook_docs_gate` + `regex_parser_book_gate` ✅.
- [x] **LOCKSTEP** — NO version bump (conformance- & surface-neutral, the `.3.1`/`.3.2` precedent; embedding consts untouched; no ledger row — no released divergence existed); integration contract **"Maintenance Update 2026-07-08"** (before/after table: identical language, byte-identical ASTs, code-not-message guidance); regex book: `rules-misc.md` new § `callout_number`, `json-carrier.md` callout row, `changelog-index.md` maintenance entry, tracked HTML regenerated; top book `stimuli-and-quality.md` duality-closure note (incl. the @range-inert adjudication); AST shape-contract manifest UNCHANGED (inventory stays 202 entries — no return-annotation change; shape gate green in-suite); tree + `docs/TASK_TREE.md` index + live docs updated.
- ID: `.3.17`  Status: **`done`** (`PGEN-STIMULI-SIGNOFF-0017`, 2026-07-08 session #65, paired with
  `STIMULI-SIGNOFF.13.4` which owns the general capability; conformance- & surface-NEUTRAL — NO version
  bump: release `1.1.84`/contract `1.1.86`/schema `1` stay, no ledger row; full evidence in the
  Acceptance Checklist below. EVIDENCED `-0015`, re-reproduced at HEAD `ed1861be`: hunter seed 0
  `(*scs:('_'))` + entry-probe 54/57 scs samples contract-rejected — 34 numeric "unavailable capture" +
  20 named "unknown named capture")  Goal: row 9
  generation-side — scs capture-list references. Parse-time predicate is UNSOUND (forward refs LEGAL:
  `(*scs:('a'))(?<a>x)` oracle-accepted), so the parse-side check STAYS in the validator; the generator-side
  fix = store-aware generation draws `name_ref` from generation-emitted capture-name facts (the sound
  already-generated subset, the `.3.12` precedent) via a grammar-declared generation-side gate.
  REGEX APPLICATION of the `.13.4` capability (parse-language + AST byte-identical, generator-side only —
  NO version bump): (a) `capture_name = name -> $1` wrapper in the three named-open markers
  carrying `@gen_emit_fact {kind: regex_capture_name, name: $name}` (whole-render resolution registers the
  REAL generated name, the instant the name renders — maximizing the sound prefix); (b) the scs list split
  `returned_capture_group = scs_capture_number | scs_capture_name_ref` with
  `scs_capture_number = signed_digits -> $1` gated `@gen_predicate fact_count_at_least(regex_capture_group,
  $value)` (index draw 1..=count — the `.3.12` tight-bound refinement, needed here because scs digits ARE
  reachable) and `scs_capture_name = name -> $1` gated `@gen_predicate has_fact(regex_capture_name, $text)`
  (name draw from live facts). Also narrows the (unvalidated) subroutine-call capture-list generation to the
  same sound subset — harmless, parse-side unchanged.

### REGEX-PCRE2-FIDELITY.3.17 — Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — see `STIMULI-SIGNOFF.13.4`'s REPRODUCE box (same slice): hunter seed 0 at HEAD `ed1861be` → `DUALITY-BREAK: … shrunk_reproducer="(*scs:('_'))"`; scs entry-probe **54/57** samples parser-rejected (34 numeric-unavailable + 20 unknown-named).
- [x] **ROOT CAUSE (WHY + WHERE)** — the `.13.1` design §2 row 6: `returned_capture_group = signed_digits | name_ref` (regex.ebnf:1016 pre-change) unconstrained; validator full-inventory check `validate_scan_substring_capture_refs` (regex_compile_validation.rs:1240); forward refs LEGAL (pcre2test 10.47: `(*scs:('a'))(?<a>x)` compiles — re-verified) ⇒ parse-side encode UNSOUND; the generator never consults the contract.
- [x] **FIX** — the `.13.4` capability applied to `grammars/regex.ebnf`: `capture_name` carrier (+`@gen_emit_fact`) in the 3 named-open markers; `returned_capture_group = scs_capture_number | scs_capture_name_ref` (+`@gen_predicate` draws on the two value rules); parse language + AST shape identical by construction (`-> $1`/`-> $2` pass-throughs mirroring `name_ref`).
- [x] **ADDRESSED (verified)** — hunter re-run seeds 0/7/42: the scs signature **GONE** (seed 0: 2 breaks → 1, the survivor = the separately-tracked start-option-position class `E(*UTF16)` — now OBSERVED, was latent; seeds 7/42: 0 breaks); entry-relative scs generation now fails HONESTLY at the count-prune (`STORE-AWARE-GEN: rule 'scs_capture_number' fact_count_at_least predicate unsatisfiable`) — the documented forward-only-position bound; full-entry witness samples draw live values: `()(*scs:(1))` / `(?<A>)(*scs:(<A>))` (DEBUG_PROBES).
- [x] **NO REGRESSION** — accepted-pattern ASTs **21/21 cmp BYTE-IDENTICAL** pre/post (`--parse-dump-ast-pretty` matrix: named/quote/python groups, scs numeric/named/relative `+0`/`-1`/forward forms, `\k` both spellings, `(?P=…)`, conditional `(?(<a>)y|z)`, subroutine-call captures `(x)(?1(1))`); regex cert `CERTIFICATE-COVERAGE: grammar='regex' … total=224 proof=0 witness=224 UNKNOWN=0 fully_certified=true (sample_parse_failures=0, proof_reverify_failures=0)` ×seeds 0/7/42 (220→224 = exactly the 4 net-new rules, all witnessed — the initial `UNKNOWN=1` on `scs_capture_name_ref` was root-caused via DEBUG_PROBES and fixed by the `.13.4` count-gate mandatory descent); `--lint-grammar` 0 errors (224 rules); `regex_pcre2_compile_oracle_gate` ✅ **byte-identical baseline** (1857/46/292/338); `regex_broader_corpus_proof_gate` ✅; `parse_harness_equivalence_gate` ✅ (regex stays differential-CERTIFIED over the new grammar); `ebnf_frontend_dual_run_gate` ✅; svpp cert byte-identical ×3 seeds (stash A/B); lib suites 766/844/886 all green; `check_regex_self_hosting.sh` OK; clippy source ok; `mdbook_docs_gate` + `regex_parser_book_gate` + `ebnf_parser_book_gate` ✅.
- [x] **LOCKSTEP** — NO version bump (conformance- & surface-neutral, the `.3.16` precedent; embedding consts untouched; no ledger row — the parse surface is unchanged and the parse-side check stays in the validator until capstone `.4`); integration contract **"Maintenance Update 2026-07-08 — REGEX-PCRE2-FIDELITY.3.17"** (before/after table: identical language, 21/21 byte-identical ASTs, unchanged codes/messages); regex book: `changelog-index.md` maintenance entry, `json-carrier.md` +5 inventory rows (`capture_name`/`scs_*`), tracked HTML regenerated; AST shape-contract manifest `regex_v1.json` inventory 202→207 (exactly the 5 new declared annotations, multiset-verified vs HEAD; gate green); top book + matrix + spec + ebnf book in the `.13.4` checklist; trees + `docs/TASK_TREE.md` + live docs updated.
- ID: `.3.22`  Status: **`done`** (`PGEN-REGEX-PCRE2-0020`, session #70 2026-07-08 — PURE-DOCS scoping per the
  frozen plan: oracle matrix + ledger `REGEX-0098` (Deferred) + encode design; NO code change, the parse-side
  fix is deferred to capstone `.4`. Was: `pending`, 🔎 NEW FINDING 2026-07-08 session #65, oracle-verified while
  scoping `.3.17`)  Goal: the NAMED-REFERENCE UNKNOWN-NAME family — PGEN ACCEPTS `\k<zzz>` `(?P=zzz)` `(?&zzz)`
  `\g{zzz}` (no group named `zzz` anywhere) which PCRE2 10.47 REJECTS (err 115 "reference to non-existent
  subpattern"); control `(?'aa'x)\k<aa>` parity-ACCEPTED by both. The validator has NO named-reference
  inventory check (only malformed-escape shape checks — `regex_compile_validation.rs:188/:194`), so this is
  a latent accepts-invalid divergence in the RELEASED parser, invisible to the duality hunter (generator AND
  parser agree — only oracle-differential coverage can see it; the `.3.19` discovery class). Fix shape:
  parse-time inventory encoding is the same two-pass problem as scs (forward refs LEGAL: `\k<a>(?<a>x)`
  oracle-accepted) ⇒ parse-side stays validator-tier until the capstone `.4` two-pass design; the
  GENERATION side can meanwhile draw named-backref/subroutine names from the `.3.17`
  `regex_capture_name` facts (the same `@gen_predicate` idiom) if the hunter ever observes over-generation
  there (today the generator's named-ref sites are rare enough that no break was observed at the
  100-sample budget). Ledger row + oracle-matrix + encode design = this leaf, sequenced after `.3.18`–`.3.21`.

  **SCOPING LOG (session #70, `PGEN-REGEX-PCRE2-0020`, PURE-DOCS).** Tools-first re-verification (both oracles
  re-run this session, not trusted from the #65 note):
  - **ORACLE (`pcre2test` 10.47).** 9 named-reference spellings for an UNKNOWN name `zzz` all → **err 115**
    "reference to non-existent subpattern": `\k<zzz>` `\k'zzz'` `\k{zzz}` (named backrefs), `(?P=zzz)` (Python
    named backref), `\g{zzz}` (braced named backref), `(?&zzz)` `(?P>zzz)` `\g<zzz>` `\g'zzz'` (named subroutine
    calls). CONTROL parity ACCEPTS (both sides): `(?'aa'x)\k<aa>`, `\k<aa>(?'aa'x)` (**FORWARD ref LEGAL**),
    `(?<a>x)(?&a)`, `(?&a)(?<a>x)`, `\g{a}(?<a>x)`. (Also `\g1`@0-groups → err 115, but that is the numeric
    single-digit N<10 Non-Goal — REGEX-0083/0086, `numeric_backreference_single` ungated — NOT this named family;
    excluded from this leaf's inventory.)
  - **RELEASED PROBE (`parseability_probe` `1.1.88`).** All 10 unknown-name spellings ACCEPT (accepts-invalid vs
    err 115); all 4 named controls ACCEPT (parity). Divergence CONFIRMED in the released parser.
  - **WHY+WHERE (grammar + validator).** No named-reference inventory exists anywhere. `grammars/regex.ebnf`
    reference rules carry NO `@predicate`: `\k…`→`backreference` (`:366`/`:367`), `\g<…>`/`\g'…'`→`subroutine_named`
    (`:368`/`:370`), `\g{…}`→`named_braced` (`:372`), `(?&…)`/`(?P>…)`→`subroutine_call` (`:1135`/`:1136`),
    `(?P=…)`→`python_named_backreference` (`:285`). The validator `regex_compile_validation.rs::find_invalid_named_escape_or_group_name`
    (`:177-228`) only SHAPE-checks names (`is_pcre2_capture_name`), never inventories definitions. The name fact
    `regex_capture_name` is only `@gen_emit_fact` (`:1045`, generation-side) — no parse-side inventory. Contrast:
    `numeric_backreference` IS gated (`@predicate fact_count_at_least[regex_capture_group,$index] phase:post`, `:415`).
  - **WHY DEFERRED (two-pass necessity, proven).** Forward references are LEGAL, so at the point a reference is
    parsed the target group may be defined LATER; a left-to-right `has_fact`/`post`-predicate on the reference rule
    fires before the forward name is emitted and would reject the legal `\k<aa>(?'aa'x)` (rejects-valid regression).
    The `fact_count_at_least` numeric trick works only because it tests a MONOTONE count; "does name X exist
    anywhere" is a for-all set-inclusion across two fact-kinds, outside the current per-call predicate vocabulary.
    ⇒ inherently WHOLE-PATTERN two-pass ⇒ owned by capstone `.4` (same class as start-option POSITION).
  - **ENCODE DESIGN (frozen for `.4`).** Pass 1: parse-side `@emit_fact` a `regex_capture_name` inventory per
    group definition + a reference-name fact per use-site. Pass 2 (whole-pattern post-parse): assert every
    reference name ∈ the definition set (order-independent → forward refs pass). Requires a GENERAL
    parser-agnostic primitive — a whole-pattern post-parse verification hook OR a quantified/set-inclusion
    predicate — NOT a regex special-case. GENERATION: no over-generation break observed at 100-sample or scaled
    22k `.13.3`; if the hunter ever sees one, gate generation via the `.3.17` `regex_capture_name` facts
    (`scs_capture_name` `@gen_predicate` idiom).
  - **NO-REGRESSION (docs-only slice).** No grammar/Rust/codegen/generated/manifest change ⇒ no parser, cert,
    or gate impact; release stays `1.1.88`, contract stays `1.1.90`, schema `1`. Lockstep: ledger `REGEX-0098`
    (Deferred), integration contract "Known deferred (`.3.22`)" note, regex book (changelog-index consolidated
    deferred-divergences note + `rules-groups.md` callouts on `subroutine_call`/`python_named_backreference`),
    CHANGES / DEVELOPMENT_NOTES / LIVE_ACHIEVEMENT_STATUS / MEMORY / TASK_TREE.
- ID: `.3.18`  Status: `done` (session #67, 2026-07-08, `PGEN-REGEX-PCRE2-0016` — IMPLEMENTED per the frozen
  `-0015` scoping; regex release `1.1.84`→`1.1.85`, contract `1.1.86`→`1.1.87`, schema stays `1`, ledger
  `REGEX-0092`/`0093`/`0094`; acceptance checklist below) — **SCOPED tools-first 2026-07-08 session #66**
  (oracle matrix + released-parser
  probes run; 🔎 FOUR NEW accepts-invalid divergences CONFIRMED, surfaced to the director)  Goal: row 4 —
  counted-quantifier bounds + the brace tokenization model. THE PCRE2 10.47 MODEL (oracle-pinned, corrected
  matrix with proper pcre2test blank-line separation — an earlier unseparated run silently treated patterns as
  subjects): a syntactically-valid quantifier brace (digits + SPACES/TABS anywhere inside — `{n}` `{n,}` `{n,m}`
  `{,m}`; tab-form `a{\t2\t,\t5\t}` oracle-verified a QUANTIFIER) is ALWAYS a quantifier, then three ordered
  checks: (1) any bound VALUE > 65535 → err 105 (value-based: `a{0000000000065535}` ACCEPTS as quantifier;
  `a{065536}`/`a{ 65536 }`/`a{4294967296}` all err 105), (2) min > max → err 104 (`a{5,2}`, `a{ 5 , 2 }`,
  `(){5,2}`, and POSITION-INDEPENDENT `^{5,2}$` → 104), (3) non-repeatable position → err 109 (`^{2,5}$`,
  `x|{2,5}`, `a{2}{3}`). Non-quantifier syntax (`{}`, `{,}`, `{a}`) = literal (`^a{}$` matches "a{}").
  🔎 CONFIRMED RELEASED-PARSER DIVERGENCES (release probe vs oracle, 2026-07-08): PGEN ACCEPTS
  `a{4294967296}` (the validator's `parse::<u32>().ok()?` silently returns None on overflow —
  regex_compile_validation.rs:604-610 — so >u32 bounds skip ALL checks; PCRE2 err 105) + `{2,5}` at pattern
  start + `x|{2,5}` + `a{2}{3}` (PGEN parses literal braces; PCRE2 err 109 position class). Parity cells
  confirmed: `a{5,2}`/`a{65536}`/`a{ 5 , 2 }`/`a{,65536}`/`(){5,2}` R/R; `a{2,5}`/`a{ 3 }`/`a{0000000000065535}`
  A/A. ENCODE DESIGN (the `.3.15`-guard + `.3.16`-value idiom composed): (i) value bound STRUCTURAL — a
  `quant_bound_number` wrapper (the `callout_number` idiom scaled to ≤65535: `"0"* core?`, core = 1-4 digits
  nonzero-led | 5-digit boundary cascade) replacing `digits` in all four `counted_quantifier_body` branches;
  (ii) the literal-`{` atom gains a NEGATIVE LOOKAHEAD guard on quantifier-SYNTAX (digits/spaces/tabs shape,
  value-UNBOUNDED) so a valid-syntax-but-bad brace can neither parse as quantifier NOR fall back to literal ⇒
  grammar-REJECT — this ONE guard makes err-105 grammar-faithful AND closes the err-109 position class
  (`{2,5}`-at-start / `x|{2,5}` / `a{2}{3}` all reject: no preceding atom ⇒ no quantifier slot, literal blocked)
  AND fixes the u32-overflow hole (syntax-valid ⇒ guard blocks literal; value-encode fails quantifier);
  (iii) `ws`-in-braces parity: the guard's syntax shape AND `counted_quantifier`'s `ws` must match PCRE2's
  exact allowed set (space + tab — verify regex.ebnf `ws` covers tab, else `a{\t2\t}` would newly REJECT while
  PCRE2 accepts, a rejects-valid regression; oracle newline/formfeed cells before freezing the set);
  (iv) validator: DELETE the two 65535-limit branches + the overflow-holed parse path; KEEP the min>max order
  branch (out-of-order needs cross-number value comparison — grammar-hostile with leading zeros; stays
  validator-owned until capstone `.4` or a rule-span value-constraint extension, the `.3.21` sibling need);
  (v) generation: bounds in-range BY CONSTRUCTION via the structural rule; out-of-order {n,m} draws remain a
  rare residual (never observed at the 22k `.13.3` budget; the duality gate watches). Ledger rows for the 4
  divergences + version bump (parse surface: new rejects) + oracle-matrix pin test + cert re-baseline (new
  rules) + possible duality-gate contract re-baseline (grammar change shifts distributions — the gate will
  say) + books/contract/manifest lockstep. Full slice — needs a fresh-session context budget.

  **IMPLEMENTATION LOG (session #67, `PGEN-REGEX-PCRE2-0016`).** Landed exactly the scoped design (i)–(v):
  `quant_bound_number`/`quant_bound_number_body`/`quant_bound_core` (the `.3.16` idiom scaled to ≤65535, 9-branch
  nonzero-led cascade, `@transform` typed-int carrier preserved) replacing `digits` in all four
  `counted_quantifier_body` branches with `$N` positions unchanged (manifest annotations byte-stable);
  `literal_open_brace = !( "{" brace_ws? ( digit+ brace_ws? ( "," brace_ws? ( digit+ brace_ws? )? )? | ","
  brace_ws? digit+ brace_ws? ) "}" ) "{" -> $2` — the guard INLINE (a named guard rule would be a permanently
  never-committing cert `UNKNOWN`; the `directive_relaxed_named` inline-group precedent), `'{'` removed from
  `literal_char`; quantifier-internal whitespace `ws?`→`brace_ws?` everywhere. ORACLE ADDITIONS beyond the
  `-0015` matrix (all pcre2test 10.47): the ws set FROZEN via hex-pattern 65536-discriminator cells — space+tab
  → err 105 (quantifier ws), `\n`/`\f`/`\r`/`\v` leading AND trailing → clean compile (literal brace);
  `a{ ,65536}`/`a{, 65536}` → err 105 (ws-comma forms ARE quantifier syntax → the guard's `{,m}` form carries
  ws slots); `a{ }`/`a{ ,}`/`a{\t}` compile clean (ws-only braces are literals — the guard requires digits).
  🔎 TWO MORE in-class divergences confirmed during implementation (both fixed same-slice, folded into ledger
  `REGEX-0094`): (5th) `a{\t5\t,\t2\t}` PGEN-ACCEPT vs PCRE2 err 104 — the validator's recognizer byte-set was
  space-only (`regex_compile_validation.rs:594` pre-fix), so tab-spaced order violations were never checked;
  (6th, REJECTS-VALID) `a{\n5,2\n}` PGEN-REJECT ("minimum cannot exceed") vs PCRE2 clean — the validator's
  whole-body `str::trim()` stripped ALL whitespace, order-checking a brace PCRE2 treats as literal. Validator
  narrowed to ORDER-only per (iv): both 65535-limit branches + the `parse::<u32>().ok()?` overflow path
  DELETED; recognizer gained `b'\t'`; `trim_matches([' ', '\t'])` per part; bounds parse as saturating u64.
  DUALITY-GATE RE-BASELINE (the scoped "the gate will say"): the same TWO adjudicated classes only
  (quantified-verb → `.3.20`, start-option-position → `.4`) shifted lanes with the new RNG stream positions
  (canonical seed0 now quantified-verb, seed42 now start-option; scaled seed7 emptied, seed42 gained
  start-option) — NO novel class at 6,300 gate samples; the literal-brace generation-adjacency concern did NOT
  materialize; contract re-baselined same-commit, owners unchanged, gate GREEN ×2. ADJACENT DEFECT fixed
  same-slice (surfaced by the oracle-gate ratchet): the corpus normalizer ingested pcre2test `expand`-modifier
  lines as raw patterns (`/\[AB]{6000000000000000000000}/expand` → expectation "ok" while the raw text is a
  plain err-105 reject — pcre2test macro-expands `\[...]{n}` BEFORE compiling, so raw-text↔verdict pairing is
  unsound by construction); `"expand"` added to `UNSUPPORTED_SUFFIX_TOKENS`, 6 cells skipped (2195→2189),
  canonical corpus artifacts regenerated, baseline env → v11 with the false-reject ratchet EXACT at 46.

  ## Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — release probe (pre-change, `1.1.84` binary): `a{4294967296}` / `{2,5}` /
    `x|{2,5}` / `a{2}{3}` / `a{\t5\t,\t2\t}` all ACCEPT and `a{\n5,2\n}` REJECTS, vs pcre2test 10.47
    err 105 / 109 / 109 / 109 / 104 / clean-compile respectively (parity cells `a{5,2}`/`a{65536}` REJECT,
    `a{2,5}`/`a{}`/`a{0000000000065535}` ACCEPT — matrix in this leaf + the `-0015` scoping).
  - [x] **ROOT CAUSE (WHY + WHERE)** — (a) value hole: `validate_counted_quantifier_body::parse_bound` used
    `raw.parse::<u32>().ok()` and the single-bound arm consumed it with `?` (`regex_compile_validation.rs:604-621`
    pre-fix) ⇒ >u32 bounds returned `None` from the whole check; (b) position class: `literal_char` carried an
    UNGUARDED `'{'` (`regex.ebnf:211` pre-fix) ⇒ any brace failing `counted_quantifier` fell back to literal
    pieces; (c) ws set: grammar used `ws?` (6-char set) while the validator recognizer was space-only + all-ws
    `trim()` — each the opposite of PCRE2's oracle-frozen space+tab set (hex-cell matrix in this leaf).
  - [x] **FIX** — grammar tier (fix hierarchy: no engine change; 6th validator→grammar migration): the
    value-STRUCTURAL `quant_bound_number` + the inline `literal_open_brace` guard + `brace_ws` everywhere;
    validator narrowed to tab-aware order-only; corpus normalizer `expand` skip (adjacent defect, corpus tier).
  - [x] **ADDRESSED (verified)** — release probe (rebuilt `1.1.85`): all six divergence cells flipped to the
    oracle verdict (ACCEPT→REJECT ×5, REJECT→ACCEPT ×1); full 47-cell oracle matrix green on the release
    binary (12 value-reject + 5 order-reject + 6 position-reject + 16 quantifier-accept + 13 literal-accept
    spot-checks minus overlaps); literal-`{` AST byte-identical (`a{}` JSON cmp); typed min/max ints preserved
    (`a{ 2 , 5 }` → `{min:2,max:5}`; `a{065535}` → 65535); new pin
    `parser_registry::tests::regex_counted_quantifier_brace_model_rejects_at_the_grammar_layer_pcre2_faithfully`.
  - [x] **NO REGRESSION** — regex cert `total=228 witness=228 UNKNOWN=0 fully_certified=true spf=0` at seeds
    0/7/42 (224→228 = exactly the 4 new rules, all witnessed); `--lint-grammar` 0 errors (228 rules); lib
    suites **889/847/768** all 0-fail (dual/`generated_parsers`/no-features = 886/844/766 + the 2 validator
    pins + the 1 registry pin, cfg-gated); `parse_harness_equivalence_gate` ✅ (regex stays
    differential-CERTIFIED over the new grammar — `certified_grammars_are_byte_identical` green); combinator +
    semantic suites ✅; `duality_hunt_gate` ✅ post-re-baseline (same 2 adjudicated classes, owners unchanged,
    determinism tripwire green); `regex_pcre2_compile_oracle_gate` ✅ v11 (false_accept 292→286, false_reject
    46 EXACT); `regex_corpus_bundle_contract_gate` + `regex_pcre2_textsafe_corpus_gate` ✅; contract-JSON
    literal-brace/quantifier samples green (suite); clippy strict-source ok (generated debt unchanged at the
    known 178-eq_op).
  - [x] **LOCKSTEP** — ledger rows `REGEX-0092`/`0093`/`0094` + version consts (`embedding_api.rs`) + tracked
    contract JSON (`1.1.85`/`1.1.87`); contract MD Identity + "Release 1.1.85 / Contract 1.1.87 Highlights";
    regex book `rules-quantifier.md` (counted_quantifier/body rewritten to current truth + § `quant_bound_number`
    + the stale `digits`-appears-in list fixed) + `rules-atom.md` (literal split + § `literal_open_brace` +
    the stale pre-self-hosting `literal_char` body fixed) + `examples-quantifiers.md` (brace-model section +
    ws-set note) + `json-carrier.md` (+2 rows) + `changelog-index.md` (1.1.85 entry) + tracked HTML rebuilt
    (`regex_parser_book_gate` ✅); top book `parser-families.md` handoff line → `1.1.85`/`1.1.87` + the
    REGEX-0092/0093/0094 clause (`mdbook_docs_gate` ✅); AST-shape manifest `regex_v1.json` inventory 207→208
    (the `literal_open_brace` return_scalar entry at the alphabetical slot); duality contract re-baselined +
    `STIMULI-SIGNOFF.13.3` gate-lane note; corpus bundle: normalizer + regenerated canonical artifacts +
    baseline env v11; `MEMORY.md`/`CHANGES.md`/`DEVELOPMENT_NOTES.md`/`LIVE_ACHIEVEMENT_STATUS.md`/`docs/TASK_TREE.md`.
- ID: `.3.19`  Status: **`done`** (`PGEN-REGEX-PCRE2-0017`, session #68 2026-07-08; regex release
  `1.1.85`→**`1.1.86`**, contract `1.1.87`→**`1.1.88`**, AST-dump schema stays `1`, ledger **`REGEX-0095`**;
  STRAY-`\E` scope — empty-`\Q\E`-quantified spun out to `.3.23`. Full evidence in the Acceptance Checklist
  below) — LATENT accepts-invalid divergences, oracle-verified 2026-07-07
  during the `.3.13` implementation)  Goal: the ZERO-WIDTH-QUANTIFIED family beyond anchors — PGEN ACCEPTS
  `\E*` (stray `\E` is zero-width) and `\Q\E*` (empty quoted literal) which PCRE2 10.47 REJECTS (err 109);
  `\Qa\E*` correctly accepted by both. Both sides of PGEN (generator AND parser) agree today, so the
  duality hunter can NEVER surface these — only oracle-differential coverage can. Distinct from `.3.13`'s
  anchor-rule scope; spun out to keep that slice bounded.

  **🔎 IN-SLICE DESIGN ADJUDICATION (tools-first, session #68): the leaf's declared candidate encode —
  "the stray-`\E`/empty-`\Q\E` atoms joining the anchor treatment (non-quantifiable `!quantifier` piece
  forms)" — is REFUTED by the `pcre2test` 10.47 oracle.** Anchors and zero-widths behave DIFFERENTLY under
  a quantifier (44-cell oracle map, `scratchpad/zw_full_map.py`):
  - Anchors are OPAQUE non-repeatable items: `a^*` `a\A*` `a\b*` all REJECT (err 109) — the `*` binds to
    the anchor even with a repeatable `a` before it.
  - Stray `\E` / empty `\Q\E` are TRANSPARENT (elided): `a\E*` `\Ea*` `a\E\E*` `()\E*` `\Qa\E\E*` all
    ACCEPT — the `*` binds THROUGH the zero-width to the preceding repeatable atom.
  So the anchor `!quantifier` encode would NEWLY REJECT `a\E*` (a rejects-valid regression). The faithful
  rule is CONTEXTUAL: a quantifier on a stray-`\E`/empty-`\Q\E` is legal iff, skipping backward over
  transparent zero-widths ONLY (not anchors), the immediately-preceding item is a repeatable atom. The
  full divergence set (11 in the 44-cell map, all accepts-invalid): `\E*` `\Q\E*` `\E\E*` `\Q\E\Q\E*`
  (no repeatable predecessor); `^\E*` `\A\E*` `a^\E*` (predecessor after elision is an ANCHOR, non-repeatable);
  `(\E*)` `|\E*` `a|\E*` `(a|\E*)` (group/alternation edge resets the predecessor). Mirrors `.3.16`'s
  declared-design refutation (`@range` refuted atom-scoped).

  **🔎 SECOND IN-SLICE ADJUDICATION (interpreter-validated, session #68): the EMPTY `\Q\E`-quantified
  sub-family is SPUN OUT to a new leaf `.3.23`.** The first design attempt made empty `\Q\E`
  non-quantifiable too (`quoted_literal_char*`→`+` + a dedicated `empty_quoted_literal` in `zero_width`).
  The regex-CERTIFIED interpreter (`parse_harness_interpreter::interpret_parse` on the edited `.ebnf`,
  byte-identical to the generated parser) caught 8 residual accepts-invalid: `\Q\E*` `\Q\E+` `\Q\E?`
  `\Q\E{2}` `\Q\E{2,}` `\Q\E{2,3}` `\Q\E{,2}` `\Q\E\Q\E*` still ACCEPTED. Root cause (tools-first): `\Q` is
  ITSELF a valid `simple_escape` (char `Q`) — because PGEN models unterminated `\Q...` (PCRE2 quote-to-end:
  `\Qabc` `\Qa*b` ACCEPT in both, oracle-verified) via the `\Q`-as-escape path — so once empty `\Q\E` is
  split off `quoted_literal`, the longest_match tournament decomposes `\Q\E*` as `\Q`(escape) + `\E`(zero-
  width) + `*` (the ABSORPTION branch). Blocking that needs either a NEGATIVE lookahead on `simple_escape`
  (generation-BLIND → reintroduces the `.3.13` duality-break class) or removing `'Q'` from `simple_escape`
  (a rejects-valid regression on unterminated `\Qabc`, which the oracle corpus exercises — 41 `\Q` lines).
  Both entangle with the pre-existing `\Q`-as-`simple_escape` / unterminated-`\Q...\E` quoting model — a
  distinct, larger fidelity concern. So `.3.19` is scoped to the STRAY-`\E` family (the `.3.14` spin-out
  discipline); `.3.23` owns empty-`\Q\E`-quantified with its own tools-first `\Q`-model treatment.

  **FINAL ENCODE (Model A — transparent elision within a piece; STRAY-`\E` scope; interpreter-validated
  against all 60 curated cells + 27 AST byte-diffs):**
  (1) Re-home stray `\E` out of the quantifiable `atom` (the `.3.13` anchor-split precedent, a POSITIVE
  exclusion — generation-faithful): drop `'E'` from `simple_escape_letter_strict` (so a bare `\E` is no
  longer a general shorthand escape) and add `stray_end_quote_escape = "\\E" -> {type:"escape",
  kind:"shorthand", char:"E"}` preserving the exact pre-`.3.19` AST byte-shape. (2)
  `zero_width = stray_end_quote_escape` (empty `\Q\E` is NOT a member — deferred to `.3.23`). (3)
  Restructure `piece` (longest_match tournament), branch order:
  `piece_quoted_run_quantified | anchor !quantifier | zero_width !quantifier | atom quantifier? |
  atom zero_width+ quantifier`. The STANDALONE branch `zero_width !quantifier` (a stray `\E` never carries
  its own quantifier). The ABSORPTION branch `atom zero_width+ quantifier -> {type:"piece", atom:$1,
  quantifier:$3}` (a quantifier reaches through ≥1 transparent stray `\E` to bind the preceding atom; the
  `\E`s ELIDED, the PCRE2 delete-`\E` model; the `+` confines it to `<atom><\E>+<quant>` so plain `x*` is
  untouched) is placed LAST so its `\Q\E*` tie (5 bytes both ways) loses to the earlier `atom quantifier?`
  — leaving empty-`\Q\E`-quantified BYTE-IDENTICAL as the deferred divergence. `quoted_literal` is
  UNCHANGED (`*`). (4) NO validator migration — there is NO pattern-level zero-width-quantified check in
  `regex_compile_validation.rs` (the `ZeroWidth` references are all in `scan_char_class`, the `.3.15` class
  surface); this is a purely latent divergence, grammar-only. Both profiles tighten (the `.3.13` precedent
  — quantifier-target validity is not a relaxed-escape concern). AST semantic-correction (documented,
  `.3.13`/`.3.15` precedent, 8/27 curated patterns): `<atom><\E>+<quant>` patterns (`a\E*`, `ab\E*` binds
  `b`, `a\E\E*`, `\Qa\E\E*`, `()\E*`, `(a)\E*`, `(?:)\E*`, `(a|b)\E*`) change from `[piece(atom),
  piece(\E, quant)]` to `[piece(atom, quant)]` with the stray `\E`(s) elided — the quantifier now binds to
  the repeatable atom (PCRE2-faithful) instead of the zero-width; the other 19 curated patterns are
  byte-identical (incl. the deferred `\Q\E*`/`\Q\E{2}`).

  ### REGEX-PCRE2-FIDELITY.3.19 — Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — `printf '%s' '\E*' | parseability_probe` → ACCEPT; `pcre2test` 10.47
    rejects err 109 ("quantifier does not follow a repeatable item"). A 44-cell oracle interaction map
    (scratchpad `zw_full_map.py`) pinned **11 accepts-invalid** stray-`\E`-quantified divergences: bare
    `\E*` `\E{2}` `\E\E*`; anchor-blocked `^\E*` `\A\E*` `a^\E*`; group/alternation-edge `(\E*)` `|\E*`
    `a|\E*` `(a|\E*)` — with the discriminating parity cells `a^*` REJECT (anchor opaque) vs `a\E*` ACCEPT
    (stray `\E` transparent), `()\E*`/`\Ea*` ACCEPT.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `piece = … | atom quantifier?` (regex.ebnf) bound a quantifier to a
    stray `\E` because `\E` matched as a general `simple_escape` shorthand (char `"E"`, via
    `simple_escape_letter_strict`), making it a quantifiable `atom`. NO validator check exists — the
    `ZeroWidth` references in `regex_compile_validation.rs` are all class-scoped (`scan_char_class`, the
    `.3.15` surface), so this is a purely LATENT, hunter-invisible divergence (both PGEN sides agree). The
    leaf's original `anchor !quantifier` hypothesis was **REFUTED tools-first** by the oracle (anchors are
    OPAQUE — `a^*` rejects — but stray `\E` is TRANSPARENT — `a\E*` accepts; the anchor encode would have
    newly rejected `a\E*`, a rejects-valid regression). In-slice adjudication recorded above.
  - [x] **FIX (tier: GRAMMAR — no engine, no validator; never validator-owned)** — dropped `'E'` from
    `simple_escape_letter_strict` (positive exclusion, generation-faithful, `.3.13` precedent); added
    `stray_end_quote_escape` + `zero_width`; restructured `piece` with a STANDALONE (`zero_width
    !quantifier`) and a LAST-placed ABSORPTION (`atom zero_width+ quantifier`) branch that reaches a
    quantifier THROUGH the transparent `\E`(s), eliding them (PCRE2 delete-`\E` model). Empty-`\Q\E`-quantified
    spun out to `.3.23` (the absorption branch's `\Q\E*` tie loses to `atom quantifier?`, leaving it
    byte-identical). `quoted_literal` UNCHANGED.
  - [x] **ADDRESSED (verified)** — design validated ENTIRELY before the rebuild via the regex-CERTIFIED
    interpreter (all 60 curated cells + 27 AST byte-diffs); the **rebuilt release probe** then confirmed the
    44-cell map shows only the 2 empty-`\Q\E` deferred cells diverging (probe == interpreter == `pcre2test`).
    8 `<atom>\E<quant>` AST semantic-corrections (quantifier→atom, `\E` elided); 19/27 byte-identical. New
    pin `regex_stray_end_quote_quantifier_binds_through_pcre2_faithfully` green (10 rejects + 9 accepts +
    both-profile tightening + `.3.23`-deferred `\Q\E*` still-accepts + relaxed `\u` guard).
  - [x] **NO REGRESSION** — regex cert `total=230 witness=230 UNKNOWN=0 fully_certified=true
    sample_parse_failures=0` at seeds 0/7/42 (228→230 = the 2 new rules `zero_width`/`stray_end_quote_escape`,
    both witnessed — NO witness gap); `--lint-grammar` clean (230 rules); `parse_harness_equivalence_gate` ✅
    (regex stays differential-CERTIFIED — `certified_grammars_are_byte_identical`); `ast_shape_contract`
    regex ✅ (manifest inventory 208→211, re-derived from the regenerated `regex_return_annotations.json`);
    `regex_pcre2_compile_oracle_gate` ✅ **byte-identical baseline** (conformance-neutral — the stray-`\E`
    forms aren't in the 2189-cell corpus, exactly the `.3.13` anchor precedent); dual-feature lib suite
    **890 passed / 0 failed** (baseline 889 + the 1 new pin; the pin is `has_generated_regex_parser`-gated so
    no-features stays 768); `regex_parser_book_gate` + `mdbook_docs_gate` ✅ (tracked HTML regenerated);
    clippy source clean.
  - [x] **LOCKSTEP** — ledger **`REGEX-0095`** + `embedding_api.rs` version consts (release **1.1.86** /
    contract **1.1.88**, schema `1`) + tracked contract JSON + contract MD (Identity + "Release 1.1.86 /
    Contract 1.1.88 Highlights — REGEX-0095"); regex book `rules-piece` (§ `piece` 5 branches + § `zero_width`),
    `examples-anchors` ("Stray `\E` transparent quantifier binding"), `rules-escape` (38-letter strict set),
    `changelog-index`, tracked `regex_parser_book-html` regenerated; top book `parser-families` (version chain)
    + `stimuli-and-quality` (residual-class note), tracked `book-html` regenerated; ast_shape manifest 208→211;
    new leaf `.3.23` + live docs (CHANGES / DEVELOPMENT_NOTES / LIVE_ACHIEVEMENT_STATUS / MEMORY / TASK_TREE).

- ID: `.3.23`  Status: **`done`** (`PGEN-REGEX-PCRE2-0021`, session #71 2026-07-08; regex release
  `1.1.88`→**`1.1.89`**, contract `1.1.90`→**`1.1.91`**, AST-dump schema stays `1`, ledger
  **`REGEX-0099`**; spun out of `.3.19`, session #68) — the PCRE2 `\Q` QUOTING model made first-class,
  closing TWO sibling divergence classes with ONE root cause (`\Q`-as-`simple_escape`).
  Goal (as landed): (a) EMPTY `\Q\E`-QUANTIFIED accepts-invalid — `\Q\E*` `\Q\E+` `\Q\E?` `\Q\E{2}`
  `\Q\E{2,}` `\Q\E{2,3}` `\Q\E{,2}` `\Q\E\Q\E*` now REJECT (err 109 — empty `\Q\E` is zero-width); AND
  (b) 🔎 NEW FINDING (this session): UNTERMINATED `\Q…` metachar-tail REJECTS-VALID — `\Q)` `\Q(` `\Q[`
  `\Q(?:` `\Q**` `\Qa**` `\Qa)b` now ACCEPT (PCRE2 quotes `\Q…` to end-of-pattern as literal). Both flow
  from `\Q` being a bare `simple_escape` (char `Q`); the two are INSEPARABLE (see ROOT CAUSE), so one
  grammar restructure closes both.

  **🔎 IN-SLICE FINDING (surfaced to the director):** the `\Q`-as-`simple_escape` hack was not only the
  accepts-invalid empty-quantified blocker `.3.23` was scoped for — it ALSO carried a whole REJECTS-VALID
  class (unterminated `\Q…` with a structural metachar tail: `\Q^` mis-parsed `^` as an anchor, `\Q|` as
  alternation, `\Q)` as an unbalanced group). The leaf's own candidate design ("model `\Q…\E` AND
  unterminated `\Q…` as first-class quoting") already sanctioned the fix that closes both, so this slice
  delivers a strictly bigger fidelity win than the empty-quantified target alone.

  **🔎 SECOND IN-SLICE ROOT-CAUSE (tools-first, cert seed 42 spf=1):** the first encode made
  `unterminated_quoted_literal` a quantifiable `atom`. The cert diverse pass then flagged a
  generator-produced sample the (correct) parser rejects — `…\Q\E{0 ,0 }…` (dumped by the
  `SAMPLE-PARSE FAILURES` block). Root cause: the lookahead-blind generator used a BARE `\Q` (unterminated
  atom) as the absorption branch's atom (`atom zero_width+ quantifier`) + a stray `\E` + a quantifier; the
  parser re-fuses `\Q\E` into `empty_quoted_literal` (longest-match) and orphans the quantifier → correct
  REJECT, but a generator↔parser DUALITY break (the `.3.13`/`.3.19` lookahead-blindness anti-pattern, which
  a `!"\\E"` guard would have re-introduced). FIX: make `unterminated_quoted_literal` a NON-atom STANDALONE
  `piece` — it can then never be the absorption atom, and needs no lookahead (generation-faithful by
  construction). Re-verified spf=0 across seeds 0/1/2/3/5/13/42/100/314/500.

  **FINAL ENCODE (grammar tier, no engine change; the host validator already skips `\Q…` as
  quote-to-end):** (1) `'Q'` dropped from `simple_escape_letter_strict` (positive exclusion). (2)
  `quoted_literal` narrowed to nonempty terminated (`"\\Q" quoted_literal_char+ "\\E"`). (3) NEW
  `unterminated_quoted_literal = "\\Q" quoted_literal_char*` consumed by a NEW standalone `piece` branch
  (`-> {type:"piece", atom:$1, quantifier:[]}`, a NON-atom quote-to-end). (4) NEW `empty_quoted_literal =
  "\\Q" "\\E"` added to the non-quantifiable `zero_width` (joins stray `\E`). So `\Q\E*` rejects via the
  standalone `!quantifier` branch, `a\Q\E*` = `a*` via ABSORPTION, unterminated `\Q…` accepts as one
  literal run, and terminated `\Q…\E` / bare `\Q\E` / `\Qa\E*` stay byte-identical.

  ### REGEX-PCRE2-FIDELITY.3.23 — Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — release probe `1.1.88`: `printf '\Q)' | parseability_probe --parse regex`
    → REJECT where `pcre2test` 10.47 ACCEPTs `/\Q)/`; `printf '\Q\E*'` → ACCEPT where `pcre2test` rejects
    err 109. An 85-cell `pcre2test` 10.47 oracle matrix pinned this session (14 REJECT / 71 ACCEPT).
  - [x] **ROOT CAUSE (WHY + WHERE)** — `'Q'` ∈ `simple_escape_letter_strict` (`grammars/regex.ebnf:882`
    pre-fix) ⇒ `\Q` = `{escape, shorthand, char:"Q"}`, so unterminated `\Q…` parsed as escape-`Q` + live
    regex (metachar tail breaks: `\Q)` unbalanced-group REJECT; `\Q^` anchor mis-parse); and empty `\Q\E`
    was a quantifiable `quoted_literal` atom (`char*` admits empty body), so `atom quantifier?` bound the
    `*`. ENTANGLED: fixing empty-quantified needs `Q` out of `simple_escape` (else longest-match
    re-decomposes `\Q\E*` = `\Q`(escape) + `\E`(zero_width) + `*` via `.3.19` absorption), which needs a
    first-class unterminated model to avoid regressing `\Qabc`. Second-order: cert seed-42 `SAMPLE-PARSE
    FAILURES` dump (`\Q\E{0,0}`) named the generator over-generation via the absorption branch.
  - [x] **FIX** — GRAMMAR tier (no engine, no validator), per FINAL ENCODE. `unterminated_quoted_literal`
    is a NON-atom `piece` (the generation-faithful duality-break fix, no lookahead). `lint` 0 errors /
    0 undefined-refs (236 rules).
  - [x] **ADDRESSED (verified)** — regex-CERTIFIED interpreter (`parse_harness_interpreter::interpret_parse`)
    == `pcre2test` on all 85 cells (**0 divergences**), with exactly 23 intended AST byte-changes
    (unterminated `\Q…` → one `{atom,quoted_literal,body}`; `a\Q\E*` → `a*`) and every must-stay-identical
    case (terminated `\Q…\E`, bare `\Q\E`, `\Qa\E*`, normal regex, `\E`/`\e`-families) UNCHANGED. Behavior
    flips: 7 unterminated-metachar REJECT→ACCEPT + 8 empty-quantified ACCEPT→REJECT, both profiles. New pin
    `parser_registry::tests::regex_quoted_literal_model_pcre2_faithfully` green; the `.3.19` pin's deferred
    `\Q\E*`→ACCEPT assertion flipped to REJECT.
  - [x] **NO REGRESSION** — regex cert `total=236 witness=236 UNKNOWN=0 fully_certified=true spf=0` at
    seeds 0/7/42 (234→236 = the 2 net-new rules, all witnessed, no gap; spf=0 also across seeds
    0/1/2/3/5/13/42/100/314/500 after the duality-break fix); `--lint-grammar` 0 errors (236 rules);
    `regex_pcre2_compile_oracle_gate` byte-identical baseline `2189/1858/285/46` (the `\Q`-model forms are
    not in the pcre2test corpus — the `.3.19`/`.3.21` precedent); `parse_harness_equivalence_gate` ✅ regex
    stays differential-CERTIFIED; `duality_hunt_gate` ✅ 9 lanes, NO new signature; `ast_shape_contract`
    regex ✅ inventory 214→217 (the 2 new rules + the new `piece` branch); dual lib suite **893/0**;
    version-consts-match-ledger ✅.
  - [x] **LOCKSTEP** — ledger `REGEX-0099` + embedding version consts (release **1.1.89** / contract
    **1.1.91**, schema `1`) + tracked contract JSON (`regex_parser_integration_contract_v1.json`) +
    contract MD ("Release 1.1.89 / Contract 1.1.91 Highlights — REGEX-0099" + Identity) + regex book
    (changelog + piece/atom/escape/quoted-literal chapters + regenerated HTML) + top book
    (`parser-families` version chain) + ast_shape manifest inventory 214→217; trees + `docs/TASK_TREE.md` +
    live docs (CHANGES / DEVELOPMENT_NOTES / LIVE_ACHIEVEMENT_STATUS / MEMORY / TASK_TREE).
- ID: `.3.20`  Status: **`done`** (`PGEN-REGEX-PCRE2-0018`, session #69 2026-07-08; regex release
  `1.1.86`→**`1.1.87`**, contract `1.1.88`→**`1.1.89`**, AST-dump schema stays `1`, ledger
  **`REGEX-0096`**; spun out of `.3.14`'s in-slice adjudication; oracle matrix re-pinned this session;
  the post-`.3.14` hunter had OBSERVED it at seed 42: `DUALITY-BREAK: signature="only ACCEPT verb may
  be quantified…" shrunk_reproducer="(*F)+"`)
  Goal: QUANTIFIED-VERB encoding — only `(*ACCEPT)` may take a quantifier (oracle
  `pcre2test` 10.47: `(*ACCEPT)+` AND `(*ACCEPT:x)+` ACCEPT; `(*:x)+` `(*PRUNE)+` `(*FAIL)*` `(*MARK:x)+`
  all err 109). Candidate mechanism = the `.3.13` piece-level split (non-ACCEPT `directive_verb` forms get
  a `!quantifier` piece branch; the ACCEPT-named form stays quantifiable in `atom`). Adjudicated OUT of
  `.3.14` to keep that slice bounded to arg shapes AND because it needs its own relaxed-semantics decision.
  GATE-PINNED (`STIMULI-SIGNOFF.13.3`, 2026-07-08): this class's signature (`only ACCEPT verb may be
  quantified…`) is pinned with THIS leaf as owner in
  `rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json` (regex canonical seed0 + scaled
  seed0/seed42) — the closing slice MUST re-baseline that contract same-commit (the vanished-signature
  discipline; `make -C rust duality_hunt_gate` fails until it does).

  **🔎 IN-SLICE OScope (tools-first, session #69): the oracle matrix widens the class beyond the leaf's
  stated `(*PRUNE)+`/`(*:x)+`/`(*MARK:x)+` set — EVERY `(*...)` directive except `(*ACCEPT)` rejects a
  following quantifier (err 109).** `pcre2test` 10.47 (this session): `(*ACCEPT)+` `(*ACCEPT:x)+`
  `(*ACCEPT)*` `(*ACCEPT)?` `(*ACCEPT){2,3}` ACCEPT; `(*:x)+` `(*PRUNE)+` `(*FAIL)*` `(*F)+` `(*SKIP)+`
  `(*COMMIT)+` `(*THEN)+` `(*MARK:x)+` **`(*UTF)+` `(*LIMIT_HEAP=5)+`** all err 109. The released
  parser (`1.1.86`) matches the oracle on verbs/shorthand/MARK (validator-rejected) but **ACCEPTS
  `(*UTF)+` / `(*LIMIT_HEAP=5)+`** — a NEW latent accepts-invalid: `find_invalid_verb_construct`'s
  start-option arm (`regex_compile_validation.rs:420-438`) checks POSITION but never a trailing
  quantifier, so a prefix-position start-option passes and the grammar's `atom quantifier?` binds the
  `+`. So `.3.20` both MIGRATES the existing verb/shorthand/MARK quantifier checks to the grammar AND
  CLOSES the start-option-quantified hole (ledger `REGEX-0096`).

  **🔎 RELAXED-SEMANTICS DECISION (within the ratified `project_regex_pcre2_faithful_by_default`
  principle — relaxed = a strict SUPERSET opt-out that only GAINS acceptance, never newly rejects):
  preserve relaxed acceptance of quantified UNKNOWN-name verbs `(*foo)+`.** Encode: the two quantifiable
  directive forms (`(*ACCEPT...)` and the `@profiles:["relaxed"]` catch-all `directive_relaxed_named`)
  stay in `atom` (quantifiable); every KNOWN non-ACCEPT directive moves to a non-quantifiable piece
  branch. So in DEFAULT (pcre2) `(*foo)+` still rejects (catch-all disabled ⇒ no directive matches ⇒
  parse fails); in RELAXED `(*foo)+` still ACCEPTS (catch-all quantifiable) while a KNOWN `(*PRUNE)+`
  rejects in BOTH profiles (the established relaxed-parity design — known names keep their exact PCRE2
  shape, unknown names are permissively accepted). No relaxed regression.

  **FINAL ENCODE (Model — piece-level split, the `.3.13`/`.3.19` idiom; validated pre-rebuild via the
  regex-CERTIFIED interpreter):**
  (1) Split `directive_verb` (the single quantifiable-`atom` rule) into two atom-producing rules with
  the SAME `{type:"atom", kind:"directive_verb", body:$2}` carrier: `directive_verb` (KEPT in `atom`,
  quantifiable) whose body is `directive_body_quantifiable = directive_accept_named | directive_relaxed_named`,
  and NEW `directive_verb_nonquant` whose body is `directive_body_nonquantifiable = directive_mark_named |
  directive_verb_named | directive_limit_named | directive_option_named | directive_mark_shorthand`.
  (2) `directive_accept_named = "ACCEPT" directive_payload_colon?` (the ACCEPT verb, byte-identical
  `{kind:"named",name,payload}` carrier); `directive_verb_named` re-points to `directive_verb_name_nonaccept
  = "FAIL" | "F" | "COMMIT" | "PRUNE" | "SKIP" | "THEN"` (ACCEPT removed). The relaxed guard swaps
  `directive_verb_name` → inline `"ACCEPT"` + `directive_verb_name_nonaccept` so it still excludes ALL 7
  recognized verb names at a name boundary (keeping the strict shapes authoritative in both profiles and
  avoiding an `(*ACCEPT)`-in-relaxed accept_named⟷catch-all tie). REMOVE the now-dead `directive_body`,
  `directive_named`, `directive_verb_name` (the H.10.1 proven-dead precedent). (3) `piece` gains a
  STANDALONE branch `directive_verb_nonquant !quantifier -> {type:"piece", atom:$1, quantifier:[]}` placed
  with the other non-quantifiable branches (after `zero_width !quantifier`, before `atom quantifier?`).
  Since `atom`'s directive coverage is now ACCEPT+catch-all only, a quantified non-ACCEPT directive:
  `directive_verb_nonquant !quantifier` matches the directive then the `!quantifier` lookahead FAILS on
  the trailing quantifier ⇒ backtrack, and `atom quantifier?` finds no matching atom ⇒ whole parse REJECTS
  (err-109-faithful). (4) Validator: `find_invalid_verb_construct` loses both quantified-verb arms (the
  empty-name shorthand check + the named-verb check) — it reduces to the start-option POSITION rule only
  (capstone `.4` scope); dead helper `quantifier_starts_at` removed (`is_pcre2_verb_name`/`find_star_verb_end`
  stay — still used by `star_directive_group_end_at`). AST byte-identical for every accepted directive
  (all carriers unchanged); the only behavior change is quantified non-ACCEPT directives flip ACCEPT→REJECT
  (verbs/shorthand/MARK move validator→grammar, no verdict change; start-options newly reject —
  `REGEX-0096`). Both profiles tighten identically for KNOWN names; relaxed `(*foo)+` preserved.

  ### REGEX-PCRE2-FIDELITY.3.20 — Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — release probe `1.1.86`: `printf '(*UTF)+' | parseability_probe --parse
    regex` → ACCEPT and `printf '(*LIMIT_HEAP=5)+'` → ACCEPT, where `pcre2test` 10.47 rejects both err
    109; verbs/shorthand/MARK quantified already rejected. A 30-cell oracle matrix pinned this session
    (release-probe vs `pcre2test`): only `(*ACCEPT)`-family quantified ACCEPTs; all other directives
    quantified REJECT.
  - [x] **ROOT CAUSE (WHY + WHERE)** — quantified-verb checks were OUT-OF-BAND in
    `regex_compile_validation.rs::find_invalid_verb_construct` (empty-name arm `:403-418` + named-verb arm
    `:440-456`), and the start-option arm (`:420-438`) never checked a trailing quantifier at all ⇒
    `(*UTF)+`/`(*LIMIT_HEAP=5)+` latently accepted. `directive_verb` was a single quantifiable `atom`
    (`grammars/regex.ebnf:270,1378`), so the grammar imposed no per-name quantifiability rule.
  - [x] **FIX (tier: GRAMMAR — no engine; validator loses two arms)** — piece-level split per FINAL
    ENCODE: `directive_verb` (quantifiable, ACCEPT + relaxed catch-all) stays in `atom`; NEW
    `directive_verb_nonquant` (the rest) is a non-quantifiable `piece` branch (`directive_verb_nonquant
    !quantifier`). Validator's two quantified-verb arms + dead `quantifier_starts_at` DELETED. `lint` 0
    errors / 0 undefined-refs.
  - [x] **ADDRESSED (verified)** — 30-cell release-probe verdict matrix == `pcre2test` 10.47 (**0
    mismatches**): `(*UTF)+`/`(*LIMIT_HEAP=5)+` flip ACCEPT→REJECT, `(*ACCEPT)+`/`(*ACCEPT:x)+`/
    `(*ACCEPT){2,3}` accept, all bare directives accept. Relaxed matrix (`--profile relaxed`) confirms the
    RELAXED-SEMANTICS decision: `(*foo)+`/`(*bar)*`/`(*baz){2}` relaxed-ACCEPT / default-REJECT; KNOWN
    `(*PRUNE)+`/`(*UTF)+`/`(*LIMIT_HEAP=5)+` reject in BOTH. New pin
    `parser_registry::tests::regex_quantified_verb_rejects_at_the_grammar_layer_pcre2_faithfully` green.
  - [x] **NO REGRESSION** — regex cert `total=232 witness=232 UNKNOWN=0 fully_certified=true spf=0` at
    seeds 0/7/42 (230→232 = net +2 rules, all witnessed, NO gap); `--lint-grammar` 0 errors (232 rules);
    dual-feature lib suite **891 passed / 0 failed / 29 ignored** (890→891 = the new registry pin;
    `parse_harness_equivalence_gate` ✅ regex stays differential-CERTIFIED over the new grammar,
    `ast_shape_contract` regex ✅ manifest 211→214, version drift gate ✅, all 93 contract success samples
    parse); `duality_hunt_gate` ✅ re-baselined same-commit (the `only ACCEPT verb…` signature VANISHED
    from all lanes; the sole remaining regex class is the start-option-position class owned by `.4`, now
    in all 6 regex lanes — RNG-stream shift, NO novel class; tripwire green); `regex_pcre2_compile_oracle_gate`
    ✅ byte-identical baseline v11 (conformance-neutral — the start-option-quantified forms aren't in the
    2189-cell corpus, the `.3.19` precedent); `mdbook_docs_gate` + `regex_parser_book_gate` ✅.
  - [x] **LOCKSTEP** — ledger `REGEX-0096` + `embedding_api.rs` version consts (release **1.1.87** /
    contract **1.1.89**, schema `1`) + tracked contract JSON (`regex_parser_integration_contract_v1.json`
    version fields) + contract MD (Identity + "Release 1.1.87 / Contract 1.1.89 Highlights"); regex book
    (`rules-misc` § `directive_verb` rewritten, `rules-piece` § `piece` 6 branches, `changelog-index`) +
    tracked `regex_parser_book-html` regenerated; top book `parser-families` version chain +
    `stimuli-and-quality` residual-universe note (top book-html is gitignored); ast_shape manifest inventory
    211→214 (re-derived byte-exact from the regenerated inventory); duality contract re-baseline; live docs
    (CHANGES / DEVELOPMENT_NOTES / LIVE_ACHIEVEMENT_STATUS / MEMORY / TASK_TREE). Known pre-existing
    staleness recorded (NOT introduced here): the `#[ignore]`d contract fixture's `directive_named`/
    `directive_name` `required_rule_names` (see DEVELOPMENT_NOTES) — the non-ignored success test only
    checks parseability; all 93 samples parse.
- ID: `.3.21`  Status: **`done`** (`PGEN-REGEX-PCRE2-0019`, session #70 2026-07-08; regex release
  `1.1.87`→**`1.1.88`**, contract `1.1.89`→**`1.1.90`**, schema `1`, ledger `REGEX-0097`) — LATENT
  accepts-invalid divergence, oracle-verified 2026-07-08 during `.3.14`; UNBLOCKED like `.3.16` on
  2026-07-08 (`STIMULI-SIGNOFF.13.2` interpreter value-constraint mirror).
  Goal: LIMIT `=value` RANGE — PGEN accepts `(*LIMIT_HEAP=99999999999999999999)` (the `.3.14` grammar
  requires `digit+` but bounds no value) where PCRE2 10.47 REJECTS (err 160). This is a RELEASED
  accepts-invalid hole (parseability_probe release `1.1.87`: `(*LIMIT_HEAP=4294967290)abc`,
  `(*LIMIT_HEAP=4294967295)abc`, `(*LIMIT_HEAP=99999999999999999999)abc` all ACCEPT) — NOT a validator
  migration (`find_invalid_verb_construct` never value-checked LIMIT, `regex_compile_validation.rs:369-497`),
  so it takes a ledger row + release bump like `.3.18`/`.3.20`.
  **IN-SLICE ORACLE ADJUDICATION (tools-first — the leaf's own u32-max hypothesis was REFUTED):** the
  candidate boundary `4294967295`/`4294967296` is WRONG. `pcre2test` 10.47, one-pattern-per-run, binary
  search: last ACCEPT = **`4294967289`** (`0xFFFFFFF9`), first REJECT = **`4294967290`** (`0xFFFFFFFA`) —
  `4294967295` (u32 max) itself REJECTS. This is PCRE2's Horner-with-pre-check overflow guard
  (`n > UINT32_MAX/10 - 1` = `n > 429496728` before appending each digit ⇒ max accepted = `429496728*10+9
  = 4294967289`; the err-160 "here" marker sat right before the last digit). Uniform across all 4 names
  (LIMIT_HEAP/MATCH/DEPTH/RECURSION). Purely VALUE-based: unlimited leading zeros
  (`(*LIMIT_HEAP=0000000000000000004294967289)` ACCEPT, `…4294967290` REJECT; all-zeros = value 0 ACCEPT).
  **ENCODE (the `.3.16`/`.3.18` STRUCTURAL idiom scaled to ≤4294967289, NOT `@range` — `@range` proved
  atom-scoped/inert on native-body self-hosted rules by `.3.16`):** wrapper `directive_payload_digits =
  directive_limit_value_body -> $text` (keeps the released `value:"…"` STRING carrier byte-identically;
  the wrapper single-rule-ref body dodges the Or-root span hazard — `$text` spans the whole body);
  `directive_limit_value_body = "0"+ directive_limit_value_core? | directive_limit_value_core` (leading
  zeros + optional nonzero-led core, all-zeros ⇒ value 0); `directive_limit_value_core` = the nonzero-led
  1..4294967289 ladder (10-digit lexicographic bound `4294967289` most-specific-first + free 9..1-digit
  branches), so an out-of-range run has NO fully-consuming parse (the trailing `)` fails) and generation
  is in-range BY CONSTRUCTION. NOT `@profiles`-gated: value bound universal in both profiles (the `.3.18`
  quant-bound precedent; `.3.14`/`.3.20` known-name shapes stay authoritative in relaxed).
  See the Acceptance Checklist below for the executed evidence.

  ### REGEX-PCRE2-FIDELITY.3.21 — Acceptance Checklist (enforced)
  - [x] **REPRODUCE / ISSUE** — release probe `1.1.87`: `printf '(*LIMIT_HEAP=4294967290)a' |
    parseability_probe --parse regex` → ACCEPT, same for `(*LIMIT_HEAP=4294967295)a` (u32 max) and
    `(*LIMIT_HEAP=99999999999999999999)a`, where `pcre2test` 10.47 rejects all err 160. In-range values
    (`=0`/`=500`/`=65535`/`=4294967289`) correctly ACCEPT. Purely LATENT accepts-invalid — no validator
    check ever bounded the LIMIT value (`find_invalid_verb_construct` checks name/shape/POSITION only),
    invisible to the duality hunter (generator + parser agree; the `.3.19`/`.3.22` oracle-differential class).
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHY: `directive_payload_digits = digit+` (`grammars/regex.ebnf:1477`
    pre-fix) bounds the LIMIT `=value` SHAPE but no VALUE, so any digit run parses; and no out-of-band
    check bounded it (`regex_compile_validation.rs::find_invalid_verb_construct:369-497`). WHERE:
    `directive_payload_digits` ← `directive_payload_equals` (`:1476`) ← `directive_limit_named` (`:1448`).
    Oracle-pinned FIRST (`pcre2test` 10.47, one-pattern-per-run, binary search): last ACCEPT =
    **`4294967289`** (`0xFFFFFFF9`), first REJECT = **`4294967290`** — PCRE2's Horner overflow guard
    `n > UINT32_MAX/10 - 1` (max = `429496728*10 + 9 = 4294967289`), NOT u32 max (which itself rejects).
    Uniform across all 4 LIMIT names, purely value-based (unlimited leading zeros; all-zeros = 0). The
    leaf's own candidate boundary (`4294967295`/`4294967296`) was REFUTED tools-first.
  - [x] **FIX (tier: GRAMMAR — no engine, no validator; NEW bound, not a migration)** — structural encode
    (`.3.16`/`.3.18` idiom, NOT `@range` — proved atom-scoped/inert by `.3.16`): wrapper
    `directive_payload_digits = directive_limit_value_body -> $text` (keeps the `{separator, value:"…"}`
    STRING carrier byte-identically; single-rule-ref body dodges the Or-root span hazard);
    `directive_limit_value_body = "0"+ directive_limit_value_core? | directive_limit_value_core` (leading
    zeros + optional nonzero-led core, all-zeros ⇒ 0); `directive_limit_value_core` = the nonzero-led
    1..4294967289 ladder (10 lexicographic-bound branches on `4294967289` + 9 free 9..1-digit branches).
    NOT `@profiles`-gated (value bound universal, the `.3.18` precedent). `lint` 0 errors / 0
    undefined-refs / 0 unreachable (234 rules).
  - [x] **ADDRESSED (verified)** — 21-cell release-probe verdict matrix == `pcre2test` 10.47 (**0
    mismatches**, both profiles): `4294967290`/`4294967295`/`4294967296`/`99999999999999999999` +
    leading-zero `…4294967290` flip ACCEPT→REJECT; boundary `4294967289` + `65536` + all-zeros + `500`
    (empty body) stay ACCEPT; all 4 LIMIT names uniform; relaxed == default (proving no fallback hole —
    out-of-range does NOT reparse as anything else). AST byte-identical for in-range (release
    `--parse-dump-ast`: `(*LIMIT_HEAP=00700)a` → `payload:{separator:"=", value:"00700"}`, raw digit
    string with leading zeros). Generation in-range BY CONSTRUCTION (debug `--generate-stimuli
    --entry-rule directive_limit_named --count 200`, seeds 0/7/42: **0/601 over-max**, incl.
    boundary-adjacent `4294967286`/`4294967236` + leading-zero forms). New pin
    `parser_registry::tests::regex_limit_value_range_rejects_at_the_grammar_layer_pcre2_faithfully` green.
  - [x] **NO REGRESSION** — regex cert `total=234 witness=234 UNKNOWN=0 fully_certified=true spf=0` at
    seeds 0/7/42 (232→234 = net +2 rules `directive_limit_value_body`/`directive_limit_value_core`, both
    witnessed, NO gap); `--lint-grammar` 0 errors (234 rules); dual-feature lib suite **892 passed / 0
    failed / 29 ignored** (891→892 = the new registry pin; `parse_harness_equivalence_gate` ✅ regex stays
    differential-CERTIFIED — `certified_grammars_are_byte_identical` + combinator/semantic byte-identity
    green); `duality_hunt_gate` ✅ UNCHANGED (9 lanes byte-identical to the pinned contract — the sole
    regex class stays the start-option-position signature owned by `.4`; NO new/vanished signature,
    because the generator now emits only in-range values so there is no new break, and the parser
    rejecting out-of-range creates none — oracle-differential, hunter-invisible; NO re-baseline);
    `regex_pcre2_compile_oracle_gate` ✅ EXACTLY byte-identical — **decisive stash-baseline** (grammar
    reverted + parser regen): OLD `1858/285/46` == NEW `1858/285/46` (match/false_accept/false_reject on
    2189 cases), zero corpus cells flipped (every corpus `LIMIT=value` is in-range: `=0`/`=123`/`=1`;
    change is grammatically isolated to `directive_payload_digits`). 🔎 the previously-recorded oracle
    baseline `1857/286` was STALE (a `.3.18` universe-shift bookkeeping artifact carried through the
    `.3.19`/`.3.20` "byte-identical" assertions without re-measurement) — corrected to the true measured
    **`1858/285/46`** this slice; gate ratchets (`MAX_FALSE_ACCEPT=299`, `MIN_MATCH=1845`) unaffected.
  - [x] **LOCKSTEP** — ledger `REGEX-0097` + `embedding_api.rs` version consts (release **1.1.88** /
    contract **1.1.90**, schema `1`) + tracked contract JSON version fields + contract MD (Identity +
    "Release 1.1.88 / Contract 1.1.90 Highlights — REGEX-0097"); regex book (`rules-misc` § `directive`
    LIMIT-value paragraph + `changelog-index` entry) + tracked `regex_parser_book-html` regenerated; top
    book `parser-families` version chain + `stimuli-and-quality` closure note (the last `@range`-class
    honest bound closed); ast_shape manifest UNCHANGED (no new return annotation — `$text` on
    `directive_payload_digits` preserved, the new rules are unannotated; inventory stays 214); oracle-gate
    env comment corrected (stale `1857/286`→true `1858/285`); live docs (CHANGES / DEVELOPMENT_NOTES /
    LIVE_ACHIEVEMENT_STATUS / MEMORY / TASK_TREE).
- ID: `.4`  Status: `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`, release `1.1.121`; re-scoped 2026-07-09 `PGEN-REGEX-PCRE2-0022` — see the SCOPING LOG below)
  **What was done.** `rust/src/regex_compile_validation.rs` and every call of it are deleted; `grammars/regex.ebnf` alone decides, under both profiles. What the paragraph below calls blocked was
  encoded leaf by leaf, the default profile's last check with `1.1.119`. **Measured** on 7,626 stored texts, the probe before the deletion against the probe after it: under the default profile no verdict and no tree moves; under
  `relaxed` 31 texts are newly accepted and none is refused (a wrong group number in `(*scs:(5)a)`, a code point above `U+FFFFFFFF` in a class, a bare `\o` at the end of a range), each a thing that profile accepts everywhere else:
  ledger `REGEX-0173`. The order came with the director's word of 2026-12-16 on neutrality (`ENGINE-UNIVERSAL-SERVICES.161`), and `scripts/check_ebnf_source_of_truth.sh` refuses a new checker of this kind for any family.
  Goal: capstone — delete `validate_regex_compile_contract` + its module so the EBNF is the sole source
  of truth (`check_ebnf_source_of_truth.sh` green with no validator). **BLOCKED**: a tool-backed
  message-source probe (session #72) proved the validator is NOT residual — **8 check families / 54 of
  its 58 pinned reject inputs are still LOAD-BEARING** (the grammar ACCEPTS them; only the validator
  rejects — deleting it today = 54 accepts-invalid PCRE2 divergences). So `.4` is now a *deletion* leaf
  gated on the encode-in-EBNF child leaves `.4.1`..`.4.11` below; it runs LAST, once every family is
  grammar-owned. It still owns the `STIMULI-SIGNOFF.13.3` GATE-PINNED start-option POSITION duality
  re-baseline (`rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json`, regex canonical seed 0
  + scaled seed 0; `make -C rust duality_hunt_gate` fails until the encoding slice re-baselines it) — now
  carried by `.4.8`.
- ID: `.4.1` Status: `done` (`PGEN-REGEX-PCRE2-0023`, session #73) Goal: encode BARE property escape —
  `\p`/`\P` unbraced must be a 1-letter Unicode general category (`\pA`/`\P_`/`\p`@EOF reject). Owns
  `find_invalid_property_escape`. **STRUCTURAL** (the `property_escape` `p short_prop_letter` branch already
  exists; the leak is the fallback that lets `\p`+bad-letter parse — positive-exclusion in the escape rule,
  the `.3.13` idiom). Low risk. Released slice: release `1.1.89`→`1.1.90` / contract `1.1.91`→`1.1.92` /
  schema `1` (unchanged — no AST-shape change); ledger `REGEX-0100` (internal, behavior-NEUTRAL downstream).

#### `.4.1` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — release `parseability_probe --parse regex --profile pcre2` on `\pA` / `\P_` / `\p`
  rejects with the VALIDATOR's message (`\p without braces must use a one-letter Unicode general category` /
  `malformed Unicode property escape`), which fires only AFTER a grammar-accept → the grammar ALONE accepts
  these 3 PCRE2-invalid patterns (message-source probe; the `.4` SCOPING LOG technique).
- [x] **ROOT CAUSE (WHY + WHERE)** — normal context: `simple_escape_letter_strict` (`regex.ebnf:934-935`)
  positively enumerates `'P'`/`'p'`, so `\pA` → `property_escape` fails (A ∉ short-category set) → `simple_escape`
  matches `\p` as a bare shorthand + `A` literal. Class context: `class_simple_escape_{strict,relaxed}`
  (`:745`/`:748`) use `any_char` with only `!"p{"`/`!"P{"` guards (braced form only) → `[\pA]` leaks the same
  way. `whitespace`/`special_char`/`unicode_char` (the other `simple_escape_tail` arms) are all `p`/`P`-free
  (`unicode_char = !builtin_ascii_char …`), confirmed. Validator: `regex_compile_validation.rs:25,127`.
- [x] **FIX** — grammar (fix-tier: DECLARATIVE, EBNF-only): drop `'P'`/`'p'` from `simple_escape_letter_strict`
  (positive-exclusion, generation-faithful half); broaden `!"p{"`/`!"P{"` → whole-letter `!"p"`/`!"P"` on
  `simple_escape` + both `class_simple_escape` variants (positional-safe: `$5`/`$13`/`$7` unchanged). Remove
  `find_invalid_property_escape` + its call site + its 2 unit tests from the validator (`is_short_unicode_property_letter`
  retained — `skip_regex_escape` still uses it for the other checks).
- [x] **ADDRESSED (verified)** — after regen + release-probe rebuild, the reject corpus REJECTS with the
  GRAMMAR message `Parser did not consume full input` (validator-free — proving grammar ownership): `\pA`
  `\P_` `\p` `\P` (pos 0), `[\pA]` `[\P_]` `[a\pA]` (class), `a\pAb`/`x\p` (pos 1, mid-pattern); relaxed also
  rejects `\pA`. ACCEPTS (unchanged): `\pL` `\PN` `[\pL\PN]` `\pl` `\Pn` `\pC` `\pZ` `\p{Lu}` `\P{Han}` `[\p{L}]`.
- [x] **NO REGRESSION** — regex cert-coverage `total=236 proof=0 witness=236 UNKNOWN=0 fully_certified=true
  spf=0` at seeds 0/7/42 (rule-count unchanged); `regex_pcre2_compile_oracle_gate` EXACTLY byte-identical
  baseline `2189/1858/285/46` (fresh recompile confirmed); `duality_hunt_gate` ✅ 9 lanes, 1/1 pinned per regex
  lane, byte-identical determinism (no new/vanished signature); `parse_harness_equivalence_gate` ✅
  `certified_grammars_are_byte_identical` (regex interpreter↔generated byte-identical); `regex_ast_shape_
  contract_gate` ✅ drift aligned; `regex_parser_integration_contract_gate` ✅; 51 focused lib tests pass (new
  pin + `regex_parser_pgen_rgx_0086_embedding_version_consts_match_ledger` at `1.1.90`/`1.1.92` + all
  `regex_compile_validation` tests); `--lint-grammar` 0 errors (236 rules); the other 5 fully-certified
  grammars untouched (only regex regenerated); clippy no-new-findings (178 eq_op generated debt pre-existing,
  none cite the 3 changed files).
- [x] **LOCKSTEP** — `grammars/regex.ebnf`; `regex_compile_validation.rs`; `parser_registry.rs` (pin
  `regex_bare_property_escape_pcre2_faithfully`); `embedding_api.rs` consts `1.1.90`/`1.1.92`;
  `regex_parser_integration_contract_v1.json`; ledger `REGEX-0100`; contract Identity + `1.1.90`/`1.1.92`
  Highlights; regex book (`rules-escape.md` § `simple_escape`/`property_escape` + `changelog-index.md` +
  tracked `-html`); top book `parser-families.md`; `CHANGES.md`; `DEVELOPMENT_NOTES.md`;
  `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`.
- ID: `.4.2` Status: **`done`** (`PGEN-REGEX-PCRE2-0027`, session #76; release `1.1.92`→`1.1.93`, contract `1.1.94`→`1.1.95`, schema `1`, ledger `REGEX-0103`) Goal: encode `\k`/group NAME
  validity — charset (letter/digit/`_`/Unicode, no leading digit) + length ≤ 128
  (`\k`/`\kabc`/`\k''`/`\k<>`/`\k{}` + a 129-char capture name reject). Owns
  `find_invalid_named_escape_or_group_name`. **DESIGN RESOLVED tools-first (session #76)** — the length half's
  byte-vs-code-unit question (SCOPING §`.4.2`) is settled: `pcre2test` 10.47 gives err 148 "subpattern name
  is too long (maximum 128 **code units**)" and the code-unit is width-dependent (8-bit → byte, 32-bit →
  code-point; measured: 64×'é'=128B OK/65×'é' REJECT @8-bit, 128×'é' OK/129 REJECT @32-bit). RGX is
  Unicode-only ([[feedback_rgx_unicode_only_8bit_test_divergence]]) ⇒ the faithful limit is **128 code
  points**, which PGEN's `name` rule counts natively ⇒ a pure-grammar `{0,127}` bound (BOUNDED-QUANT.1),
  **NO new primitive**. All three fixes are STRUCTURAL/DECLARATIVE (fix-hierarchy GRAMMAR tier): (1) bound the
  shared `name` rule `* → {0,127}` (PCRE2 enforces 128 UNIFORMLY on every name — defs AND `\g`/`(?&`/`(?P=`/
  `\k`/condition refs, all err 148, measured); (2) `\k` always-introducer: `!"k"` guard on `simple_escape` +
  drop `'k'` from `simple_escape_letter_strict` (the `.4.1` `\p`/`\P` precedent); (3) add the missing
  `\k'name'` quote branch to `backreference`. See the `.4.2` implementation section + Acceptance Checklist below.
- ID: `.4.3` Status: **`done`** (`PGEN-REGEX-PCRE2-0029`, session #77; release `1.1.93`→`1.1.94`, contract
  `1.1.95`→`1.1.96`, schema `1`, ledger `REGEX-0104`) Goal: encode counted-quantifier `{N,M}` min>max ORDER
  (err 104; `x{5,4}`/`a{\t5\t,\t2\t}` reject). Owns the residual of `find_invalid_counted_quantifier`.
  **VALUE-COMPARISON** (cross-number, leading-zero-hostile) — `.3.18` explicitly deferred it here; used the
  RULE-SPAN `value_compare` `@predicate` primitive (RULE-SPAN-VALUE-CONSTRAINT.2). Behavior-NEUTRAL
  validator→grammar migration; oracle byte-identical. See the `.4.3` implementation section + Acceptance
  Checklist below.
- ID: `.4.4` Status: **`done`** (`PGEN-REGEX-PCRE2-0025`, session #75; release `1.1.91`→`1.1.92`, contract
  `1.1.93`→`1.1.94`, schema `1`, ledger `REGEX-0102`) Goal: encode class shorthand/escape rejects —
  `\A \B \C \G \K \N`(unbraced)`\R \X \Z \z` inside `[...]` (`[\B]`/`[\K]`/`a[\NB]c` reject). Part of
  `find_invalid_char_class_construct`. **STRUCTURAL** (positive class-escape enumeration; separable from
  ranges). Behavior-NEUTRAL validator→grammar migration; oracle byte-identical. See the `.4.4`
  implementation section + Acceptance Checklist below.
- ID: `.4.5` Status: `active` (tools-first INVESTIGATION done 2026-07-09 session #77, `PGEN-REGEX-PCRE2-0030`, PURE-DOCS; BUILD pending) Goal: encode class RANGE validity — nonliteral endpoints (`[\d-x]`,
  `[a-\p{Lu}]`, …) + DESCENDING ranges (`[z-a]`, `[\x{100}-z]`, decoded octal/hex/control endpoints).
  Part of `find_invalid_char_class_construct`. nonliteral = **STRUCTURAL-ish** (a range endpoint must be a
  literal-class atom); descending = **VALUE-COMPARISON over DECODED codepoints** (hard — needs a
  value-constraint primitive that decodes `\x{}`/`\NNN`/`\cX`/`\a`/`\e` endpoints and compares).
  🔎 INVESTIGATION REFRAMED THE SCOPE (see the `.4.5` section below): three sub-classes, NOT two — (a) a
  NEW **accepts-invalid divergence** the SCOPING-LOG sample missed: a `-[…` right endpoint in a NORMAL
  class (`[x-[:alpha:]]` err 150, `[a-[b]]`/`[z-[a]]` err 108) is rejected by PCRE2 but the released
  parser+validator BOTH ACCEPT it (root: `dash_starts_alt_extended_class_operator` `regex_compile_validation.rs:716`
  wrongly suppresses range detection for `-[` inside `scan_char_class`, which only runs on normal classes);
  (b) non-`[` nonliteral migration (grammar ACCEPTS as split members today, validator rejects) — STRUCTURAL
  PEG-ordering; (c) non-`[` descending migration (grammar accepts, validator rejects via codepoint decode) —
  needs the `codepoint`-coercion `value_compare` widening. Frozen oracle matrix in the section below.
- ID: `.4.5.a` Status: **`done`** (`PGEN-REGEX-PCRE2-0031`, session #78; release `1.1.94`→`1.1.95`, contract
  `1.1.96`→`1.1.97`, schema `1`, ledger `REGEX-0105`) Goal: fix the `-[` (and `-||`) accepts-invalid class-RANGE
  divergence — a range whose right endpoint begins with `[` or `||` inside a NORMAL class. VALIDATOR-tier fix
  (corrects a mis-scoped check; grammar-migration of the whole class-range family stays the deferred `.4.5.b`/
  `.4.5.c` — those need the PEG-ordering + `value_compare` codepoint-widening primitives). BUILD-time refinement
  of the investigation's root cause (AST-dump-proven): the grammar ALREADY forms `class_range` correctly for
  `-[` (treats `[` as literal `0x5B`) — the divergence is ENTIRELY the validator's `dash_starts_alt_extended_class_operator`
  guard skipping range detection. See the `.4.5.a` implementation section + Acceptance Checklist below.
- ID: `.4.5.a.1` Status: **`done`** (`PGEN-REGEX-PCRE2-0032`, session #79; release `1.1.95`→`1.1.96`, contract
  `1.1.97`→`1.1.98`, schema `1`, ledger `REGEX-0106`) Goal: fix the `\v` / `\V` accepts-invalid class-RANGE
  divergence — the vertical-whitespace shorthands were treated as LITERAL range endpoints, so `[\v-x]`,
  `[\V-x]`, `[a-\v]` were ACCEPTED where PCRE2 10.47 rejects them err 150 "invalid range" (they are NONLITERAL,
  exactly like `\h` / `\H`). A SECOND class-range accepts-invalid correctness fix in the `.4.5.a` vein, surfaced
  by the `.4.5.b` tools-first investigation (session #79). GRAMMAR+VALIDATOR tier (unlike `.4.5.a`, which was
  validator-only): the two-halved `\v`/`\V` bug is (1) a GRAMMAR mis-classification — `v`/`V` were in
  `class_range_literal_escape_letter_strict` (regex.ebnf:878-879) so `\v`/`\V` formed a `class_range` endpoint
  and the store-aware generator could emit `\v`-ranges — and (2) a VALIDATOR omission —
  `is_nonliteral_class_escape` (regex_compile_validation.rs:652) enumerated `d D h H s S w W p P` but omitted
  `v`/`V`, so they fell through to `class_escape_literal_codepoint`'s `_ => next as u32` and decoded to literal
  `118`/`86`. FIX makes `\v`/`\V` byte-identical in structure to the already-correct `\h`/`\H`: remove `v`/`V`
  from the range-letter set (members via `class_simple_escape` unaffected; stops generation) + add `b'v'|b'V'`
  to `is_nonliteral_class_escape` (validator rejects the range). Behavior-CHANGING (3 accepts-invalid cells
  flip to reject) — oracle NET improvement. The class-range family stays validator-owned pending the deferred
  `.4.5.b`/`.4.5.c` grammar migration, which now migrates a CONSISTENT nonliteral family (`d D h H s S v V w W
  p P`). See the `.4.5.a.1` implementation section + Acceptance Checklist below.
- ID: `.4.5.b` Status: **`done`** (`PGEN-REGEX-PCRE2-0033`, session #80; release `1.1.96`→`1.1.97`, contract `1.1.98`→`1.1.99`, schema `1`, ledger `REGEX-0107`) Goal: migrate the non-`[` NONLITERAL class-range reject
  from the out-of-band validator INTO the grammar — a `class_range` whose LEFT or RIGHT endpoint is a
  NONLITERAL SHORTHAND (`\d \D \h \H \s \S \v \V \w \W`) or PROPERTY (`\p… \P…`) escape is PCRE2 err 150
  "invalid range" (oracle `pcre2test` 10.47), but the grammar today SPLITS it into separate members
  (`class_atom` excludes the shorthand/property escapes so `class_range` never forms → the mid-class `-`
  falls through to a literal member) so the GRAMMAR ACCEPTS it and only `validate_regex_compile_contract`
  rejects it. **STRUCTURAL** (a negative-lookahead `!invalid_class_range` guarding `class_item` /
  `class_item_visible` / `class_item_visible_nocaret`; two shapes — nonliteral-LEFT `<nl> - <atom>` and
  literal-LEFT/nonliteral-RIGHT `<atom> - <nl>`), duality-safe because the store-aware generator never
  emits these ranges (the oracle already rejects them). SCOPE (per the frontier design note + the
  resume-pointer migration set `d D h H s S v V w W p P` + `\p{}`): shorthand + property endpoints only;
  the POSIX-left (`[[:alpha:]-z]`) and the `-[`-right cases (`.4.5.a`, `[a-[:digit:]]`) stay
  validator-owned, migrated with `.4.5.c`. Because the validator STILL rejects these post-`.4.5.b` (its
  range-check deletion is deferred to after `.4.5.c`), the released `--parse` verdict is UNCHANGED — the
  migration's EFFECT is observable only at the GRAMMAR layer, so the before→after proof is the certified
  interpreter (grammar-only, no validator): grammar ACCEPTS the invalid ranges before → REJECTS after,
  carve-outs (`[a-]` `[-a]` `[\d-]` `[\d\-x]` `[\da-z]` `[-\d]` `[a-z]` `[--/]`) stay ACCEPT. See the
  `.4.5.b` implementation section + Acceptance Checklist below.
- ID: `.4.5.c` Status: **`done`** (`PGEN-REGEX-PCRE2-0034`, session #81; release `1.1.97`→`1.1.98`, contract
  `1.1.99`→`1.1.100`, schema `1`, ledger `REGEX-0108`) Goal: migrate the non-`[` DESCENDING class-range
  reject INTO the grammar — a `class_range` of two LITERAL endpoints whose left code point exceeds the
  right (`[z-a]`, `[9-0]`, `[\x39-\x30]`, `[\x{100}-a]`, PCRE2 err 108 "range out of order in character
  class", oracle `pcre2test` 10.47) is accepted by the GRAMMAR today (the `@validate: ord($1)<=ord($5)`
  is a non-parse-gating codegen annotation, proven `.4.5.a`) and rejected only by
  `validate_regex_compile_contract`. **VALUE-COMPARISON over DECODED code points** using the new
  `value_compare_codepoint` `@predicate` (`RULE-SPAN-VALUE-CONSTRAINT.3`, `PGEN-RSVC-0003`), consumed via
  a THIRD `invalid_class_range` alternative (the `.4.5.b` `!invalid_class_range` lookahead pattern
  extended to a value constraint), NOT a direct `@predicate` on `class_range`. Three tools-first
  root-causes drove the final design (each an interpreter/`--parse-dump-ast` finding): (1) a `le` gate ON
  `class_range` does not work — the failed range branch just BACKTRACKS and the class reparses `z`,`-`,`a`
  as members → still accepts; the descending range must be BLOCKED at the `class_item` level, so
  `descending_class_range` (the 5-element `class_range` shape gated `value_compare_codepoint gt`, matching
  iff descending) is added as an `invalid_class_range` alternative under the existing `!` guard. (2) The
  endpoints must reach the gate as RAW spellings — a bare ref to `class_atom` gives its typed RETURN
  value (`{type:escape,…}` for escapes, `scalar_text`→`None`→INAPPLICABLE→over-block ascending), so
  `class_range_endpoint = … -> $text` re-emits the raw matched text. (3) an UNDECODABLE endpoint
  (`\Q..\E`, `\u{...}`) → `None` → non-blocking → over-block (cert regression: `quoted_class_range_atom`
  UNKNOWN), so `class_range_endpoint` matches only the DECODABLE forms (bare literal + hex/octal/control/
  simple escapes), leaving `\Q..\E`/`\u{}` descending to the validator (join `.4.5.d`). (4) a BARE
  WHITESPACE endpoint (` `, `\t`, …) is the SAME non-blocking failure mode — caught by the
  `regex_pcre2_compile_oracle_gate` (false_reject `48→50`, cell `[ --]` + one `--`-operator cell): a
  `class_literal → whitespace` match reaches the `post` predicate with an EMPTY raw spelling
  (`value_compare_codepoint("" > "!") → None` for `[ -!]`, EITHER slot — proven by runtime trace; the
  whitespace-only span is not recovered through `$text` in the predicate-arg path, while every
  non-whitespace literal AND the escape spellings `\x20`/`\t`/`\040` resolve correctly), so an ASCENDING
  whitespace range (`[ -!]`, `[ --]`, `[\t-a]`) was wrongly matched and OVER-BLOCKED. FIX: `class_range_
  decodable_atom` spells out the NON-WHITESPACE `class_literal` alternatives directly (`class_range_
  decodable_escape | letter | digit | class_safe_special | unicode_char`), dropping the `whitespace`
  branch → `descending_class_range` does not form for a bare-whitespace endpoint → the range is left to
  the validator (joins the `.4.5.d` deferred set). The empty-`$text`-for-whitespace-in-a-post-predicate-
  arg is a GENERAL latent pipeline finding, recorded durably ([[project_dollar_text_whitespace_empty_in_predicate_arg]])
  for a future engine investigation. Post-fix oracle `2189/1867/274/48` byte-identical. Behavior-NEUTRAL
  validator→grammar migration (validator STILL rejects, so `--parse` verdict UNCHANGED; before→after
  proven at the GRAMMAR layer by the certified interpreter). Duality-safe by the `.4.3` empirical argument.
  SCOPE: non-`[` descending LITERAL (bare + decodable-escape) only; the `-[`-right (`.4.5.a`), POSIX-left,
  and `\Q..\E`/`\u{}`-endpoint cases stay validator-owned, migrated by the follow-up **`.4.5.d`** which
  then DELETES the `find_invalid_char_class_construct` range-check. Also surfaced a separate finding
  (G2/G3 bisect): a POST predicate on a TOP/ENTRY rule with a leading literal + no `->` mis-resolves
  positional args in the interpreter — recorded for a future investigation; does NOT affect `class_range`
  (a deep sub-rule). See the `.4.5.c` implementation section + Acceptance Checklist below.
- ID: `.4.5.d` Status: **`done`** (`PGEN-REGEX-PCRE2-0035`, session #82; release `1.1.98`→`1.1.99`, contract
  `1.1.100`→`1.1.101`, schema `1`, ledger `REGEX-0109`) Goal: migrate the still-validator-owned **POSIX-class
  (`[:name:]`) nonliteral class-range endpoint** reject INTO the grammar — a `class_range` whose LEFT or RIGHT
  endpoint is a valid POSIX class (`[[:alpha:]-z]`, `[!-[:alpha:]]`) is PCRE2 err 150 "invalid range in
  character class" (`pcre2test` 10.47). Tools-first (grammar-only interpreter, `zz_diag_class_range_residual`)
  pinned the EXACT residual: the DESCENDING posix-right cases (`[x-[:alpha:]]`, `[a-[:digit:]]`, left>`[`=0x5B)
  already reject via `.4.5.c`'s `descending_class_range` (the `[` reads as a `class_safe_special` literal 0x5B),
  so the genuine grammar-over-accept residual is the ASCENDING posix-right (`[!-[:alpha:]]`, `!`=33 < `[`=91) and
  the posix-LEFT (`[[:alpha:]-z]`). FIX (grammar tier, `feedback_no_workarounds_fix_hierarchy` tier 1 — the
  existing `.4.5.b` `!invalid_class_range` lookahead): two new alternatives referencing the EXISTING
  positively-reachable `posix_class` rule — `posix_class zw* "-" zw* class_atom` (posix LEFT) and `class_atom
  zw* "-" zw* posix_class` (posix RIGHT). No new rules (cert total stays 249), no engine, no `$text`, no
  blocker. The `class_atom`-after-`-` requirement preserves the trailing-dash carve-out (`[[:alpha:]-]` stays
  ACCEPT). **NOT fully behavior-neutral — a genuine PCRE2-CONVERGENT correctness fix for one subset (surfaced
  when the contract-manifest gate flipped, then root-caused).** For MOST posix-endpoint cases the validator
  ALREADY rejected them (released `--parse` unchanged), BUT the validator has an accepts-invalid HOLE:
  `dash_is_trailing_literal` skips whitespace/zero-width after the dash and treats it as a literal trailing dash
  even for a NonLiteral (posix) LEFT endpoint — so `[[:digit:]-   ]` (dash + only whitespace before `]`) was
  ACCEPTED by the released parser, where `pcre2test` 10.47 rejects err 150. The grammar migration flips that
  subset ACCEPT→REJECT at `--parse` (one contract success sample → failure; oracle byte-identical because the
  flip cells are not in the corpus). SCOPE: valid-POSIX-name
  endpoints only. The remaining class-range residuals stay validator-owned: the **collating/equivalence**
  bracket-tokens (`[!-[.a.]]`, `[!-[=a=]]` — no grammar recognizer yet; joins `.4.12`) and the **blocked
  descending** endpoints (`\Q..\E`/`\u{}` decode-`None`, bare-whitespace empty-`$text` —
  [[project_dollar_text_whitespace_empty_in_predicate_arg]]). The `find_invalid_char_class_construct`
  range-check DELETION waits until ALL of these land. See the `.4.5.d` implementation section + Acceptance
  Checklist below.
- ID: `.4.6` Status: **`done`** (`PGEN-REGEX-PCRE2-0024`, session #74; release `1.1.90`→`1.1.91`, contract
  `1.1.92`→`1.1.93`, schema `1`, ledger `REGEX-0101`) Goal: encode POSIX class NAME validity — unknown
  `[[:foo:]]` reject + the exact `[[:<:]]`/`[[:>:]]` word-boundary aliases (mixed `[a[:<:]]` reject). Part of
  `find_invalid_char_class_construct`. **STRUCTURAL** (an inline negative-lookahead guard on the class-member
  `[` literal for the `[:…:]` posix-token shape — the `literal_open_brace` `!(…) X -> $2` precedent).
  Behavior-NEUTRAL migration (scans to first `:]` like the deleted validator); oracle byte-identical. See the
  `.4.6` implementation section + Acceptance Checklist below.
- ID: `.4.7` Status: **`done`** (2026-12-15, `PGEN-REGEX-PCRE2-0098`, with `.4.7.c`; decomposed into `.4.7.a`/`.4.7.b`/`.4.7.c`) Goal: encode scan-substring
  capture inventory — `(*scs:(N))`/`(*scs:(<name>))` must reference an AVAILABLE capture (`(*scs:(1)…)`@0-groups,
  `(*scs:(0)…)`, `(*scs:(<name>)…)`@unknown reject; forward refs LEGAL). Owns
  `find_invalid_scan_substring_capture_list`. **WHOLE-PATTERN two-pass** (capture count + name inventory) — the
  same store-aware class as `.3.22`; forward-ref legality forbids a single-pass `has_fact`. Consumes the
  `FINAL-PHASE-PREDICATE` primitive (tree COMPLETE). **DECOMPOSED tools-first** (`PGEN-REGEX-PCRE2-0046`,
  session #89) once the numeric sub-cases were PCRE2-oracled (`pcre2test` 10.47): the absolute + `-N` + named
  cases are cleanly expressible via `phase: final`/`phase: post`, but `+N` FORWARD-relative needs
  `prior_count + N ≤ full_count` — arithmetic the predicate vocabulary lacks (no "N groups defined at-or-after
  this position" fact). So:
  - ID: `.4.7.a` Status: **`done`** (`PGEN-REGEX-PCRE2-0046`, session #89; surface- & conformance-NEUTRAL, no
    version bump — the `.3.16`/`.3.17` precedent) Goal: NAMED scan-substring refs (`(*scs:(<name>))` /
    `(*scs:('name'))`) grammar-owned. The **second consumer** of `FINAL-PHASE-PREDICATE` after `.4.11`:
    `has_fact(regex_defined_capture_name, $name) phase: final` on `scs_capture_name`, reshaped `-> { name: $1 }`
    (from bare `-> $1`) so `$name` resolves — a parse `@predicate` arg resolves against the produced STRUCTURE,
    and ONLY a shaped object-key ref resolves (a bare carrier's `$text` and positional `$1` do NOT —
    interpreter-probed, see the `.4.7.a` implementation section). `scs_capture_name_ref` extracts `$2.name` to
    keep the embedded `captures` AST byte-identical. Validator's NAMED branch + `CaptureInventory.names` DELETED
    (behavior-neutral migration). Full evidence: the `.4.7.a` implementation section + Acceptance Checklist below.
  - ID: `.4.7.b` Status: **`done`** (`PGEN-REGEX-PCRE2-0047`, session #89; behavior-CHANGING accepts-invalid FIX,
    release `1.1.103`→`1.1.104` / contract `1.1.105`→`1.1.106` / schema `1` / ledger `REGEX-0113` per the `.4.11`
    precedent) Goal (REVISED): the RELATIVE-ZERO correctness fix ONLY — `(*scs:(+0))`/`(*scs:(-0))` (incl.
    leading-zero `+00`/`-00`) now REJECT (PCRE2 err 126 "a relative value of zero is not allowed"). The released
    validator ACCEPTED-invalid these (`+0`→prior_count, `-0`→prior_count+1, both in range). Fixed with a SINGLE
    validator guard (`is_relative_reference && reference == 0` in `validate_scan_substring_capture_refs`); absolute
    `0`/`00` already rejected (resolved index 0). **The grammar sign-split migration (absolute `phase:final` +
    backward `-N` `phase:post`) was BUILT + oracle-proven in-slice, then REVERTED and ABSORBED into `.4.7.c` — a
    WITNESSING WALL (below) makes it not-cleanly-achievable now, and it carries ZERO correctness value (the
    validator already handles absolute/backward correctly), so only the real bug is fixed.** See the `.4.7.b`
    implementation section + Acceptance Checklist below.
  - ID: `.4.7.c` Status: **`done`** (2026-12-15, `PGEN-REGEX-PCRE2-0098`, regex release `1.1.119`): the three forms are the grammar's under the
    default profile, through `fact_number_at_least` and `fact_number_from_here_at_least` (`ENGINE-UNIVERSAL-SERVICES.135`), and the
    validator judges nothing there. Its check was NOT deleted: it runs under `relaxed` alone, which keeps the older count. The
    text below is the plan as it stood. Goal: migrate the scan-substring NUMERIC refs
    (ABSOLUTE `(*scs:(N))`, BACKWARD `(*scs:(-N))`, FORWARD `(*scs:(+N))`) into the grammar → final
    `find_invalid_scan_substring_capture_list` deletion. **🧱 WITNESSING WALL (discovered `PGEN-REGEX-PCRE2-0047`,
    tools-first cert-coverage):** sound scs generation is ABSOLUTE-ONLY — the `@gen_predicate
    fact_count_at_least(regex_capture_group, $value)` compiles to a VALUE-DRAW `IndexUpTo` that replaces
    `scs_capture_number`'s whole render with an integer in `1..=prior_count` (empirically 0 signed scs refs in 60k
    stimuli). So a sign-split into `scs_capture_number_{absolute,backward,forward}` rules cannot keep BOTH
    `fully_certified` AND `spf=0`: with whole-render-replace the signed rules are never generated ⇒ `UNKNOWN=2`
    (cert regress, measured); with generation DESCENT the forward `+N` branch draws N≤prior_count and renders
    `+N` — UNSOUND (no group at-or-after) ⇒ the validator rejects it ⇒ `spf` spike. Backward `-N` alone IS
    soundly generatable (literal `-` + int≤prior) but cannot be isolated from forward without a branch-suppression
    mechanism that does not exist (no `@gen_weight`/`@gen_never`); and any scs-specific signed rule loses the
    shared-`signed_digits`-via-subroutines witness the current design relies on. Forward `+N` valid ⟺
    `prior_count + N ≤ full_count` ⟺ "≥ N capture groups defined AT-OR-AFTER this position" — a SUFFIX/forward
    count no predicate expresses AND the cert reach-driver cannot synthesize (its target-own-structure pass forces
    the rule but not a trailing group, so `+N` probes fail to re-parse ⇒ `SelectedButFailed`). **Needs a new
    parser-agnostic forward/suffix-count primitive** (which ALSO unblocks sound forward generation/witnessing).
    🔎 SURFACED for the director (see the Changelog callout + `docs/decisions/`). Until then ALL numeric scs refs
    stay validator-owned — correctness is PCRE2-faithful (the `.4.7.b` relative-zero fix included), full validator
    deletion deferred.
- ID: `.4.8` Status: `pending` Goal: encode start-option POSITION — a recognized `(*UTF)`… start option
  must appear only at the very start of the ENTIRE pattern, before any other construct AND not nested
  (`a(*CR)b`/`a(*LIMIT_HEAP=500)`/`(*FAIL)(*LIMIT_HEAP=5)a` FLAT-reject; `((*CRLF)a)`/`(?:(*CRLF)a)`/
  `(?=(*CRLF)a)`/`(*CRLF)((*LF)a)` NESTED-reject — all err 160). Owns the residual of
  `find_invalid_verb_construct` + the `STIMULI-SIGNOFF.13.3` duality pin (re-baseline
  `duality_hunt_gate_contract_v0.json` same-commit). **NO new primitive; grammar-only via the `.4.10`
  open-marker idiom.** ⚠️ SHARPENED `PGEN-REGEX-PCRE2-0041` (session #85, tool-backed, see the
  `.4.8 — NESTED-CASE DISCOVERY + DESIGN` section below): the earlier "LEFT-CONTEXT single-pass / CHEAPEST
  residual" framing was INCOMPLETE — it missed the NESTED-group rejects, which the released validator ALSO
  enforces (`is_start_option_position`), so behavior-neutrality needs the grammar to reject them too. Because
  the engine has NO pre-body emit, a monotonic `@emit_fact regex_body_started` must be set AT EVERY nesting
  OPENER (before the inner body) plus post-body on top-level flat pieces, gated by a single
  `@predicate lacks_fact(regex_body_started, body) phase:pre` on the extracted `start_option_piece`. This is
  a BROAD grammar migration (~8 new open-markers + ~11 existing-marker emits), NOT the cheapest residual. A
  future general pre-body-emit primitive (Option B) is SURFACED in that section but NOT taken this slice.
  ✅ **IMPLEMENTED via grammar design A″ (STRUCTURAL, not the fact-based A′), `PGEN-REGEX-PCRE2-0044`, session
  #86 — see the `.4.8 — IMPLEMENTATION LOG + A′→A″ PIVOT` section.** A′ (fact-based) was built + parse-derisked
  green, but its `@emit_fact`/`lacks_fact` gate is un-mirrorable on the GENERATION side (the stimuli generator
  has no `lacks_fact` branch-prune), so the generator emitted mis-positioned start options the A′ grammar then
  rejected (cert spf 0→65 — a duality break). A″ makes `start_option_piece` reachable ONLY off the whole-pattern
  `entry_concatenation` chain → position enforced STRUCTURALLY (no fact/predicate, zero hot-path cost, generation
  duality-clean by construction). Byte-identical (interpreter, 60+ patterns) + full oracle matrix (flat/nested/
  global-alternation) green; validator `find_invalid_verb_construct` + `is_start_option_position` DELETED; duality
  gate rebaselined (start-option class CLOSED). Migration test `regex_start_option_position_grammar_migration`.
- ID: `.4.8.1` Status: `pending` Goal: TIGHTEN the regex stimuli generator so it stops emitting PCRE2-INVALID
  patterns (be-alert tracking leaf, opened `PGEN-REGEX-PCRE2-0044`). **Not a `.4.8` regression** — a PRE-EXISTING
  generator over-approximation that A″ merely SURFACED: closing the dominant start-option duality-break class let
  the directed duality hunter re-target the next-easiest frontier, the generic `"Parser did not consume full
  input at position #"` signature. WHY+WHERE: the generator emits patterns PCRE2 10.47 ALSO rejects — a quantifier
  on a `(?#)` comment (`(?#)?+`, err 109), unbalanced parens (err 114), and conditional / nested `\Q\Q` forms —
  which the parser CORRECTLY rejects (verdict+furthest-pos identical on the pre-`.4.8` grammar, so pre-existing;
  NOT a parser rejects-valid bug). Currently PINNED in `duality_hunt_gate_contract_v0.json` (all 6 regex lanes,
  owner `.4.8.1`) so the gate stays honest while tracked. Cross-ref `STIMULI-SIGNOFF` (the generator-signoff
  vision + the 13.3 duality gate). ➕ 2026-11-30 (`PGEN-REGEX-PCRE2-0060`), ONE SUB-CLASS CLOSED: an UNTERMINATED
  `\Q` WRITTEN INSIDE A GROUP (`(?(DEFINE)\Q)\Q||`). `unterminated_quoted_literal` was a branch of the one `piece`
  rule, so the generator drew it anywhere; it is valid at the top level alone, and since regex release `1.1.111`
  the grammar says so (the entry chain reads `piece`, a nested pattern `inner_piece`; no verdict, no tree moves).
  `--report-certificate-coverage --count 40` at seeds 0 7 42 1 2 3 5 11 13 100: release `1.1.110` has one refused sample at seeds 1, 2 and 100, release `1.1.111` at none. Written and read back with no build (`--generate-stimuli`, then `--interpret-parse` on the same grammar file), 40 samples at each of fifty seeds: 16 of 2,000 refused on `1.1.110`, 4 on `1.1.111` (1 under `relaxed`). What is left is this leaf's still: a top-level `\Q` that a later `\E` ends, with the text after it read out of its context (seeds 16, 25, 31, 32; PCRE2 refuses each of the four as well, with error 122, 122, 112 and 109). A form that took the quote as the last piece of an alternative only left 1 of 2,000 and cost every pattern 6.7 % (a rule attempted and refused per alternative); it was not released. ➕ 2026-12-02 (`PGEN-REGEX-PCRE2-0066`, regex `1.1.114`): the gate's lane `regex_scaled_seed42` draws one such sample again (1 of 2,000; PCRE2's error 122; release `1.1.113` refuses the same text at the same offset), so the signature is pinned on that lane again, with this leaf as its owner. The release changes no rule of a quoted literal; it adds rules, and the samples drawn at a seed moved.
  Fix = constrain generation of quantifier-after-zero-width / conditional /
  nested-quoted-run so the generator never emits an invalid pattern; MEASURE the pinned-signature set shrinks.
  ➕ **Counted, and one class closed (2026-11-23, `PGEN-REGEX-PCRE2-0058`, `ENGINE-UNIVERSAL-SERVICES.131`).** Of
  2,000 generated samples per seed (0, 7, 42) the parser refused 21, 24 and 22. A third of them were not this
  leaf's forms but a blank the generator wrote between two modifier letters (`(?x a:)`; 8, 10 and 5 samples): the
  generator no longer writes it in a grammar where no terminal skips layout. 14, 14 and 17 are left, 45 in all,
  each refused by PCRE2 too where it can be asked. By PCRE2's code: 114, a missing closing parenthesis, 24 (a `\Q`
  swallows the parenthesis that closes a condition or a group); 162 and 142, the name in a condition, 9; 122, an
  unmatched closing parenthesis, 3 (a `\Q` swallows the opening of an extended class); 109, 115 and 160, one each;
  6 hold a newline and were not asked. The duality pins are unchanged (scaled lanes 5, 0 and 2 of 2,000). The leaf
  stays `pending` for those forms.
  ➕ **Two forms that the eleventh slice found (2026-12-14, `PGEN-REGEX-PCRE2-0083`, regex release `1.1.117`), one of them new with that release.** The release's rule `quoted_lone_backslash` lets the generator write a backslash as a character of a quote and the letter `E` after it, which reads as the quote's end: lanes `regex_scaled_seed0` and `regex_scaled_seed7` of the duality hunt, 1 and 12 of 2,000 samples, pinned with this leaf as their owner. And under `relaxed` the generator writes `\c` before a comment, which reads as a control escape: 1 of 9,000 samples of the closed-loop runs. Both are findings of that slice's record (6 and 2), with the measurements. Repair FIRST in the next regex slice, before the whole-crate reruns that the release owes, so that they run once: for `quoted_lone_backslash` the generation-side predicate and the declared witness that the release gives the three other forms the generator cannot write soundly; for the rule that reads a bare `\c`, a statement for the generator of what may follow it. The leaf stays `pending`.
  ➕ **The first of the two is repaired, and it had four causes where the eleventh slice named one; the second is not, by decision (2026-12-14, `PGEN-REGEX-PCRE2-0084`, the twelfth slice's record below; regex release `1.1.117` kept, a maintenance update).** The early end of a quote had three writers, not one (`quoted_lone_backslash`, `quoted_final_backslash`, and an inline alternative of `quoted_run_inner_piece`), and three in four of the refused samples were another form, new with `1.1.117`: text written as if the option `x` were unset after the generator wrote `(?x)`. Four rules are closed to the generator by a generation-side gate and certified by a declared witness; `samples=40016 refused=16` reads `samples=40003 refused=3` at ten seeds, and the two duality pins are removed. The form under `relaxed` (`\c` before a comment) is NOT gated: 0 of 40,004 `relaxed` samples hold it at ten seeds, and a gate there costs a rule per letter in the escape path. **Still written, each refused by PCRE2 too** (ten seeds of 4,000 samples, the whole-crate build): by default 3 of 40,003, a numbered reference to a group the pattern does not hold (`\858`, `\9321`; error 115) and a group name used twice (error 143); under `relaxed` 4 of 40,004, an extended class `(?[…])` in a form `relaxed` reads alone and PCRE2 refuses (twice; errors 122 and 107), `\o` before a brace (error 164), and a quantifier after a verb (`(*F:)+?`, error 109). The capabilities that would let the generator write the closed rules soundly are `STIMULI-SIGNOFF.16`'s. The leaf stays `pending`.
- ID: `.4.9` Status: `done` (2026-12-17, `PGEN-REGEX-PCRE2-0103`, release `1.1.121`) Goal: encode unbounded-lookbehind — a variable-length lookbehind body must
  be bounded (`(?<=a+)b`/`(?<=a*)b`/`(?<=a{2,})b`/`(?<=…(c+)…)` reject; fixed `(?<=a{2})b` accept). Owns
  `find_unbounded_quantified_lookbehind`. **LOOKBEHIND-LENGTH ANALYSIS** (hard — the body's max match
  length must be finite; needs a new parser-agnostic primitive). **Owns since 2026-12-01 (`PGEN-REGEX-PCRE2-0063`)** the 18 rows of the
  class `lookbehind_length` in the oracle's divergence table (PCRE2's errors 125, 187, 200 and 135): the longest
  text a branch of a lookbehind can match, through a group called by `(?1)`, a backreference and a counted
  quantifier, compared with 255 for a branch of variable length and 65,535 for any.
  ➕ **Read ahead, 2026-12-16 (documents; a scratch prototype, no parser byte).** PCRE2's rule was read in the pinned 10.47
  (`src/pcre2_compile.c`: `get_branchlength`, `get_grouplength`, `set_lookbehind_lengths`, `check_lookbehinds`), and it
  is one attribute: the shortest and the longest text an item can match.
  - A branch is the sum of its items, a group the longest of its alternatives and the shortest of them, a counted
    quantifier a multiple. `\R` is 1 to 2, `\X` has no limit, an assertion and a `DEFINE` group are 0, and a quantifier
    on a lookahead is ignored.
  - A back reference or a call has the length of the first group of its number. It has no limit when it stands inside
    that group, when the groups call each other in a ring, or, for a back reference, when its name stands at two
    numbers or the pattern uses `(?|` anywhere. That is the whole of ledger `REGEX-0161`.
  - Refused: no limit (error 125); a branch over 65,535 (187); a branch of variable length over 255 (200); more than
    2,000 branches read (135).
  - *So the 18 rows and `REGEX-0161` are one piece of work*, and `REGEX-0161` gets no gate of its own before it.
  - *Where it can be judged.* On the tree the parser returns, at the end of the parse, and only where the pattern holds
    a lookbehind, so that no other pattern pays. The tree holds all it needs but the number of a group under the
    option `n` and in a branch reset, which the store knows (`ENGINE-UNIVERSAL-SERVICES.135`).
  - *What carries it: a directive of the grammar, not the family's own check.* The family has a check that runs after
    an accepted parse (`regex_compile_validation.rs`), and the length does not go there: the grammar is the one source
    of what a parser accepts (`docs/decisions/project_ebnf_is_single_source_of_truth.md`), and that check was emptied
    for the default profile in release 1.1.119. Candidate: a table that the grammar declares, from the shapes it
    returns to a measure (nothing, a constant interval, the sum of a list, the widest of the alternatives, a multiple,
    the measure of the group a number names, no limit), and the bounds it is held to. One engine function reads the
    table over the returned tree, for the generated parser and the interpreter alike.
  - *Not chosen: a fact for each item while the pattern is read.* Every literal would then carry an effect, so every
    pattern would pay, lookbehind or not.
  - *Open:* how a group's number reaches its node. Decided after the prototype was read beside PCRE2.
  - *First step:* the prototype of the rule over returned trees, beside `pcre2test`, on every stored text. It exists
    (`rust/target/routed_in_5/g24/length.py`, ignored storage) and agrees on 14 forms built by hand.
  - **Read on returned trees, 2026-12-16** (`g24/length_read.py`: the interpreter on the candidate grammar of `1.1.121`, the prototype on its
    tree, and `pcre2test` 10.47 on the same text). All 435 stored texts that hold a lookbehind (the oracle's list and the 5,001 other tracked
    texts): 264 compile on both sides, 24 are refused by both with the same code, 147 the parser refuses already and PCRE2 too; none
    is refused that PCRE2 compiles and none is missed. The private lists of `REGEX-0161`, 170 texts: 84 the same code, 68 compile, 18 refused already.
    So the rule is PCRE2's, on every text stored here.
  - **Read on 3,000 generated patterns** (`g24/lb_gen.py 1 3000`: groups, names, references, options, repetitions and nested assertions in and
    around a lookbehind). The candidate grammar returns a tree for 687, and on each the code is PCRE2's but for three classes that are none of the
    rule's: 41 texts write `\N{U+…}` without UTF (its error 193, which the parser does not judge), 13 are too large for PCRE2's link size (its error 120), and 25
    hold the extended class of the next line.
  - *One thing the rule does not copy, decided.* PCRE2 10.47 refuses any extended class `(?[…])` in a lookbehind, as having no limit, though it
    matches one character (in a lookahead inside one it answers its own internal error 170, "unknown meta code in check_lookbehinds()"); the host's PCRE2 10.48 and Perl 5.34 compile `(?<=(?[[a-z]-[b]]))z`, and 10.48 matches with it. It is a
    defect of 10.47 that 10.48 does not have, so the parser keeps accepting it.
  - *How a group's number reaches its node, the open question: it does not have to.* The prototype counts the groups of the tree as PCRE2 counts
    them (by order, anew in each alternative of a branch reset, none for a plain group under the option `n`), and every text above reads right.
  - **What carries it, decided: `ENGINE-UNIVERSAL-SERVICES.154`,** a measure over the returned tree that the grammar declares as a table, asked by a question of
    the final phase that the lookbehind rules leave. A pattern without a lookbehind leaves no question and pays nothing.
  - **Written in the scratch copy the same day** (`g24/apply_measure.py`, `g24/apply_length.py`): the engine's evaluator gives the prototype's verdict on all 433 stored
    trees and all 687 generated ones, at 3 to 5 microseconds a tree. The table has 32 rows; the openings of the lookbehinds leave the
    question under the default profile alone, so `relaxed` keeps its reading; `uncounted_open` records a fact of its own kind, which says which plain
    groups have no number.
  - **Read on the engine, candidate grammar against the same grammar without the table, 2026-12-16** (`g24/oracle_i.py`, the 1,938
    distinct patterns of the oracle's list, both profiles). Under the default profile 18 rows are newly refused, PCRE2 refuses each of them (errors 125, 135, 187 and 200), and no
    tree moves. Under `relaxed` nothing moves. These are the 18 rows this leaf was opened for. On the 5,001 other tracked
    texts 6 are newly refused under the default profile, each by PCRE2 as well (error 125), such as `(?<=(?1)a)(b*)` and `(?<=\X)b`; no tree moves, and `relaxed` stays.
  - *The sample generator does not know the measure, and the release does not wait for it.* Of 30,000 generated patterns 724 hold a lookbehind and
    the measure refuses none of them: at the default depth the body of a group is empty or nearly so. Asked for the lookbehind rules themselves, 5 of about
    700 samples draw a reference the measure refuses, beside the hundreds with `*` or `+` that the rules of today refuse. Both are `STIMULI-SIGNOFF.15`.
- ID: `.4.10` Status: **`done`** (`PGEN-REGEX-PCRE2-0038`, session #84; release `1.1.100`→`1.1.101`, contract
  `1.1.102`→`1.1.103`, schema `1`, ledger `REGEX-0111`; see the `.4.10` implementation section + Acceptance
  Checklist below) Goal: encode `\K`-in-lookaround — `\K` inside any lookaround body rejects
  (`(?=a\Kb)`/`(?<=\K.)`/`(*pla:a\Kb)` reject; `\Kword` outside accepts). Owns
  `find_invalid_keep_out_escape_in_lookaround` (MIGRATED to the grammar + DELETED). **CONTEXTUAL** — the
  original `.1` table row 10 "hard one" (depends on the enclosing construct); the first grammar consumer of the
  scope-ancestry `@predicate` primitive `not_in_scope_kind` (`SCOPE-CONTEXT-PREDICATE.1`, landed `PGEN-SCP-0001`).
- ID: `.4.11` Status: **`done`** (`PGEN-REGEX-PCRE2-0045`, session #87; release `1.1.101`→`1.1.102`, contract
  `1.1.103`→`1.1.104`, schema `1`, ledger `REGEX-0098` Deferred→Fixed; see the `.4.11` implementation section +
  Acceptance Checklist below) Goal: encode the named-reference UNKNOWN-name inventory scoped by `.3.22`
  (`\k<zzz>`/`(?P=zzz)`/`(?&zzz)`/`\g{zzz}`… @undefined reject; forward/subroutine refs accept). **NOT** a
  current `validate_regex_compile_contract` check (validator is shape-only here) — a genuine
  released-parser accepts-invalid divergence (ledger `REGEX-0098`). **WHOLE-PATTERN two-pass**, same class
  as `.4.7`. The `.3.22` oracle matrix (17 cells) is its frozen acceptance spec — **17/17 PASS**.
  **FIRST CONSUMER of the `FINAL-PHASE-PREDICATE` primitive** (`.1` `PGEN-FPP-0001`, `.2` `PGEN-FPP-0002`).
  **As-built (differs from the pre-build sketch):** (1) a two-kind fact split — `regex_defined_capture_name`
  (parse INVENTORY, `@emit_fact name=$name` on the shaped `named_group`/`python_named_group` rules) vs
  `regex_capture_name` (gen-draw SOURCE, `@gen_emit_fact` on the bare `capture_name`) — the split stops the
  stimuli generator (which keys fact-draws on the producer rule's WHOLE RENDER) from splicing a whole
  `(?<name>…)` group into a reference slot; (2) named forms PEELED into HOMOGENEOUS rules so the gate binds
  to every named branch and never the numeric siblings — `named_backreference` (6 br) out of `backreference`,
  `named_subroutine_target` (2 br) out of `subroutine_target`, `reference_name` carrier added, `braced_name_ref`
  removed; (3) `has_fact(regex_defined_capture_name, $ref|$name) phase: final, **view: shaped**` on the three
  named-reference gates. **Root cause of the multi-branch reject-even-when-defined bug (PROVEN tools-first,
  `--trace-rules named_backreference`):** a `@predicate` defaults to `view: raw`; a multi-branch tournament
  captures the winner's raw `Sequence` for the final-predicate view, so a shaped-key `$ref` cannot resolve
  ("could not resolve attribute reference 'ref'") and the rule REJECTS a defined name. Single-branch rules only
  worked by the `semantic_raw_content=None` shaped-fallback accident (why the FPP.2 single-branch isolation
  proof missed it — see [[project_final_phase_deferred_predicate_primitive]] FIRST-CONSUMER FINDING). **Fix
  (hierarchy level 1, existing annotation option):** `view: shaped`. A second bug — `\g<zzz>` accepting undefined
  — SELF-RESOLVED: once `named_backreference` no longer fails structurally, longest-match routes `\g<zzz>`
  (7 chars) to it over `simple_escape` (2 chars); no `!"g"` guard needed.

  **`.4.11` Acceptance Checklist** (root cause + addressed + no regression):
  - **Root cause:** proven tools-first via `--trace-rules` (multi-branch `phase:final` shaped-key `$ref`
    resolved against raw `Sequence` under the `view:raw` default) — NOT eyeballed. WHY+WHERE both surfaced
    (resolver error + rule stack `…backreference > named_backreference`).
  - **Addressed:** `view: shaped` on the three named-reference `phase:final` gates in `grammars/regex.ebnf`
    (the lowest fix-hierarchy level that cleanly solves it — an existing annotation option). Zero engine/Rust
    change; `generated/*` are DERIVED (regenerated).
  - **No regression (tool-backed):** `.3.22` oracle matrix **17/17**; regex cert-coverage seeds 0/7/42
    **UNKNOWN 2→0, `fully_certified=true`**, witness 256→258; `ast_shape_contract` regex **aligned=4 drift=0
    regression_lock_failures=0** (inventory 236→238 re-synced; accepted-AST shapes byte-identical — `view` is a
    predicate, not a return-shape); `certified_grammars_are_byte_identical` regex byte-identical (interpreter
    mirror honors `view: shaped`); `duality_hunt` pass; `regex_pcre2_compile_oracle_gate` [result recorded in
    the implementation section]. **spf independence PROVEN by decisive clean-main baseline** (git-restored
    `regex.ebnf`, full regen+rebuild): clean-main spf **2/2/0** vs `.4.11` **0/1/1** — a NET IMPROVEMENT, so the
    residual seed-7/42 spf=1 (`\Q\E`/conditional/verb generator sample) is pre-existing and separately tracked,
    NOT a `.4.11` regression ([[feedback_prove_independence_with_decisive_baseline]]).
- ID: `.4.12` Status: **`done`** (`PGEN-REGEX-PCRE2-0037`, session #83; release `1.1.99`→`1.1.100`, contract
  `1.1.101`→`1.1.102`, schema `1`, ledger `REGEX-0110`; see the `.4.12` implementation section + Acceptance
  Checklist below) Goal: encode STANDALONE collating-element / equivalence-class
  reject — a `[.coll.]` / `[=equiv=]` token used as a plain class MEMBER (not a range endpoint). `pcre2test`
  10.47: `[[.a.]]` / `[[=a=]]` → err 113 "POSIX collating elements are not supported"; the released parser
  ACCEPTS both (grammar reads `[` as a literal member; the validator has no standalone collating/equivalence
  recognition). A genuine released-parser accepts-invalid gap, ledger `REGEX-00xx` candidate. DISTINCT from
  `.4.5.a` (which is the `-[` RANGE endpoint, err 150/108): the standalone-member reject is err 113 and needs
  its own recognizer (validator or grammar). `.4.5.a` deliberately did NOT fix this (surgical one-defect scope).
  Sequence after the remaining `.4.5.b`/`.4.5.c` class-range family, alongside the other `.4.7`..`.4.11` residuals.
  **🔎 ORACLE-SCOPED 2026-07-09 session #82 (post-`.4.5.d`; `pcre2test` 10.47, verified — NOT annotated):** PCRE2
  rejects a collating `[.x.]` / equivalence `[=x=]` bracket-token in a class **UNCONDITIONALLY** — `[[.a.]]`
  `[[=a=]]` (standalone) / `[a[.a.]b]` `[a[=a=]b]` (member) / `[[.a.]-z]` `[[=a=]-z]` (range LEFT) all err **113**
  "POSIX collating elements are not supported"; ONLY as a range RIGHT endpoint (`[a-[.a.]]` `[!-[.a.]]`
  `[!-[=a=]]`) does the `-` trigger err **150** first. This UNIFIES the standalone `.4.12` gap with the residual
  range-endpoint cases (the `.4.5.d` deferred collating/equivalence family): a SINGLE grammar recognizer that
  matches the `[.` … `.]` / `[=` … `=]` shape and REJECTS it (default/pcre2 profile) subsumes all of them — the
  `-` never even needs a range interpretation. Design: recognize the shape at the class-member position and make
  it non-parseable (or profile-gate to `relaxed`), mirroring the `.4.6` `class_member_literal` inline-lookahead
  idiom for the `[:...:]` posix shape. Careful boundary: `[.]`/`[=]` (single literal `.`/`=` member) and
  `[a.b]`/`[a=b]` (literals, no `[.`/`[=` opener) must stay ACCEPT; the opener is specifically `[.`/`[=`. This is
  the next slice after `.4.5.d` (a NEW recognizer, its own full lockstep + ledger `REGEX-00xx`).
- ID: `.5`  Status: `pending`  Goal: verification — full `regex_pcre2_compile_oracle_gate` parity
  (default), relaxed-mode test suite, cert-coverage at floor, RGX conformance ratchet, lockstep.

### REGEX-PCRE2-FIDELITY.4 — SCOPING LOG (`PGEN-REGEX-PCRE2-0022`, 2026-07-09, session #72, tool-backed, PURE-DOCS)

**Trigger.** The `MEMORY.md` resume pointer framed the next action as "delete the residual validator —
**only the start-option POSITION rule remains validator-owned**". A tools-first read of the ACTUAL code
found `validate_regex_compile_contract` (`rust/src/regex_compile_validation.rs`) still dispatches EIGHT
live checks (`parser_registry.rs:393-394` runs `parse_full_regex()` THEN the validator) — so the claim
needed verification, not trust ([[feedback_be_alert_root_cause_fishy_immediately]]).

**Method (definitive, no rebuild of logic).** The parse path runs the GRAMMAR first, then the validator
ONLY if the grammar accepted. So the rejection MESSAGE names the source:
`"Parser did not consume full input"` = grammar rejected (validator shadowed/dead for that input); a
validator `"…compile contract"` string = grammar ACCEPTED, validator rejected (**load-bearing** — deleting
it makes that input ACCEPT). Ran the validator's OWN pinned reject corpus (its `#[test]` `expect_err`
inputs, 58 cases) through the current release `parseability_probe --parse regex --profile pcre2` (rebuilt
this session to embed the `.3.23` parser) and classified each by message source. (First-pass classifier
naively read exit code and mis-reported ALL as "shadowed" — caught immediately as too-good-to-be-true;
the message-source correction gave the true map. Deterministic on re-run.)

**Result: 8/8 checks LOAD-BEARING; 54/58 reject inputs validator-owned; 4 grammar-shadowed**
(the empty-`\Q\E`-region / orphan-`\E` char-class cases already closed by `.3.15`/`.3.23`). Per-family
map + encodability = the `.4.1`..`.4.11` leaves above and the decision record
[[project_regex_validator_deletion_blocked_load_bearing]] (full table). Load-bearing sample reject
inputs the grammar ACCEPTS today: `\pA` `\k<>` `x{5,4}` `[\B]` `[z-a]` `[\d-x]` `[[:foo:]]` `(*scs:(1)a)`
`a(*CR)b` `(?<=a+)b` `(?=a\Kb)ab`.

**Why the belief was wrong (the key insight).** Two DIFFERENT axes were conflated:
(1) generator↔parser DUALITY (hunter-visible) IS clean except start-option-position — because the
store-aware generator never GENERATES these invalid forms; (2) validator LOAD-BEARING-ness is whether the
GRAMMAR ALONE accepts a HAND-WRITTEN invalid pattern — 8 families still do. "Duality-clean" ≠
"validator-deletable"; the capstone is about deletion, so it needs the grammar to reject all 54.

**Decision.** `.4` re-scoped into `.4.1`..`.4.11` (encode-per-family, released slices) THEN a final `.4`
deletion. Recommended order (structural/cheap first, so the validator shrinks monotonically with released
proof): `.4.1` → `.4.6` → `.4.4` → `.4.2` → then the hard families (`.4.3` order, `.4.5` descending
ranges, `.4.7`/`.4.11` two-pass inventories, `.4.8` start-option position, `.4.9` lookbehind length,
`.4.10` `\K`-in-lookaround) as their own design+build slices — several likely need a NEW parser-agnostic
primitive (value-comparison over decoded ranges / whole-pattern two-pass / contextual gate), the same
"hard" class flagged in the `.1` table (rows 9/10) and the `.3.18`/`.3.22` deferrals. No engine/grammar
change this slice (PURE-DOCS scope + re-scope).

### REGEX-PCRE2-FIDELITY.4 residual family — PRIMITIVE-GAP SCOPING (`PGEN-REGEX-PCRE2-0039`, 2026-07-10, session #84, tool-backed, PURE-DOCS)

**Trigger.** With `.4.10` landed (`\K`-in-lookaround grammar-owned), the residual `.4` family is
`.4.7`/`.4.8`/`.4.9`/`.4.11` + the blocked-descending class-range endpoints. The `.4` SCOPING LOG (above)
lumped `.4.7`/`.4.8`/`.4.11` as "two-pass / contextual — several likely need a NEW primitive." A tools-first
read of the ACTUAL engine + validators SHARPENS which primitive each needs — they do NOT all share one, and
`.4.8` needs none.

**Method (toolbox-first, per [[feedback_systematically_use_debug_toolbox]]).** Read the engine's
`@predicate` phase enum (`semantic_runtime.rs`) and the residual validators
(`find_invalid_scan_substring_capture_list`:783 + its `capture_inventory_before`:840,
`find_invalid_verb_construct`:170 + `is_start_option_position`; confirmed `.4.11` has NO validator — only
4 checks remain dispatched: verb / char-class / scs / lookbehind). Grepped the shared engine for any
whole-pattern / deferred / end-of-parse / two-pass / pre-scan hook.

**Decisive engine fact (WHY the primitive boundary is where it is).** `SemanticPredicatePhase` is EXACTLY
`Pre | Branch | Post` (`semantic_runtime.rs`; `@predicate.phase` parsing rejects anything else, `:4202`).
ALL THREE fire at the rule's LEFT-TO-RIGHT parse position — `Post` fires after the rule BODY but STILL at
that position, seeing only what has parsed SO FAR. There is NO whole-pattern pre-scan, no deferred /
end-of-parse resolution phase, no two-pass hook anywhere in the shared engine (grep: zero hits). So NO
existing phase can consult a capture that is defined LATER in the pattern (a legal forward reference). That
is the exact primitive boundary: a left-context/prior-state question is answerable today; a
whole-pattern/forward question is not.

**Per-leaf primitive gap (the sharpened map).**
- `.4.8` start-option POSITION — **LEFT-CONTEXT, single-pass; NO new primitive.** The validator's whole test
  is `is_start_option_position(bytes, index)` — "is every group before this position itself a start option",
  examining ONLY bytes BEFORE the position. Expressible today with the existing store: a monotonic
  `@emit_fact` "start-option prefix ended" set by the first non-start-option construct + a
  `@predicate lacks_fact(prefix_ended) phase:pre` gate on the start-option rule (the `.4.10` gate shape, but
  a monotonic left-context fact rather than a scope-ancestry walk — a monotonic fact is CORRECT here because
  once the prefix ends it never re-opens). ⇒ the CHEAPEST residual; owns the `STIMULI-SIGNOFF.13.3` duality
  pin (re-baseline `duality_hunt_gate` same-commit). The `.4` SCOPING LOG's "may need a new primitive" was
  imprecise for `.4.8`.
- `.4.7` scan-substring `(*scs:(N))`/`(*scs:(<name>))` inventory — **FORWARD-LOOKING; needs the new
  primitive.** Forward refs are LEGAL, so a ref must validate against the WHOLE-PATTERN capture inventory
  (captures defined AFTER the ref, not yet parsed). The validator is the reference two-pass:
  `capture_inventory_before(bytes, bytes.len())` (full, for forward refs) + `capture_inventory_before(bytes,
  index)` (prior). No left-to-right phase can produce `full` at the ref's position.
- `.4.11` named-reference UNKNOWN-name inventory — **FORWARD-LOOKING; needs the new primitive; the ONLY real
  correctness FIX.** Forward/subroutine refs accept; backward-defined names must exist. `.4.11` has NO
  validator at all → the released parser genuinely ACCEPTS-INVALID undefined `\k<zzz>`/`(?P=zzz)`/`(?&zzz)`/
  `\g{zzz}` (ledger `REGEX-0098`). `.4.7`/`.4.8` are behavior-NEUTRAL migrations; `.4.11` closes an ACTUAL
  released-parser divergence ([[feedback_correctness_before_speed]]). Frozen acceptance spec = the `.3.22`
  oracle matrix.
- `.4.9` unbounded-lookbehind — **LOOKBEHIND-LENGTH ANALYSIS; a DIFFERENT new primitive.** The body's max
  match length must be finite (`(?<=a+)b`/`(?<=a*)b`/`(?<=a{2,})b` reject; `(?<=a{2})b` accept). Not an
  inventory question — a bounded-length property computed over the body's sub-AST. Owns
  `find_unbounded_quantified_lookbehind`.

**🔎 SURFACED — the one genuinely-novel architectural direction (level-5 general engine primitive).**
`.4.7` + `.4.11` share ONE missing parser-agnostic capability: a WHOLE-PATTERN semantic inventory available
to a forward reference. SOTA anchor: PCRE2 itself runs a compile-time PRE-PASS to count captures / resolve
forward names before the main compile — the standard way to admit legal forward refs. Two candidate forms:
  (A) a true TWO-PASS parse — a pre-pass collects all capture definitions into the store, the main pass gates
      refs against the now-complete store; or
  (B) a DEFERRED-OBLIGATION terminal phase — during the single pass a ref registers a "must resolve against
      the FINAL inventory" obligation; at parse-completion all obligations are checked against the completed
      store (a new terminal phase, far smaller than a full re-parse, reusing the existing single-pass store +
      scope tree, and mirroring the existing `Post`-effect model).
(B) looks minimal, general, and idiomatic to the current engine; a design + SOTA-citation slice will settle
A-vs-B BEFORE any engine code ([[feedback_research_grounded_sota_no_trial_and_revert]],
[[feedback_no_workarounds_fix_hierarchy]] — nothing lower in the hierarchy works: the Pre/Branch/Post
enumeration is the proof that no existing annotation/store/phase can see a forward capture). Building this ONE
primitive unlocks BOTH `.4.7` and `.4.11`. This is the parser-agnostic, all-parsers primitive the whole `.4`
capstone has been converging on — flagged here for the director per [[feedback_surface_insights_prominently]].

**Recommended sequence (structural/cheap first, correctness-weighted).** `.4.8` (single-pass, no primitive,
in the `.4.10` groove, shrinks the validator by one check) → design + build the whole-pattern-inventory
primitive (SOTA-cited A-vs-B decision slice, then the engine slice) → apply to `.4.11` FIRST (the real
accepts-invalid fix, `REGEX-0098`) then `.4.7` → `.4.9` (its own lookbehind-length primitive) →
blocked-descending class-range endpoints → DELETE the `find_invalid_char_class_construct` range-check →
final `.4` deletion → `.5`. No engine/grammar change this slice (PURE-DOCS scope + sharpen).

**✅ DIRECTOR ENDORSEMENT (2026-07-10, session #84 close).** On seeing this SURFACED primitive, the director
replied verbatim: *"Please do what you see fit to achieve sota, signoff level quality."* — i.e. the
whole-pattern-inventory primitive is AUTHORIZED to be built at signoff grade. Binding constraints carried
forward: (1) survey the literature FIRST and act on a citation + worked mapping, not trial-and-revert
([[feedback_research_grounded_sota_no_trial_and_revert]]); (2) it is a parser-AGNOSTIC, all-parsers primitive
([[feedback_ast_pipeline_parser_agnostic]], [[feedback_features_parser_agnostic_enable_all_parsers]]) —
never regex-name-gated; (3) correctness is the floor ([[feedback_correctness_before_speed]]); (4) the A-vs-B
choice is settled in a SOTA-cited DESIGN slice BEFORE any engine code, and the commit states which
fix-hierarchy level it lands at + why nothing lower works ([[feedback_no_workarounds_fix_hierarchy]]). The
director opened a fresh session immediately after (deliberate `/clear`); the `MEMORY.md` resume pointer +
this section are the handoff.

### REGEX-PCRE2-FIDELITY — WHOLE-PATTERN-INVENTORY PRIMITIVE: A-vs-B DECIDED + tree spun out (`PGEN-FPP-0001`, 2026-07-10 session #86, PURE-DOCS)

**What this slice did.** Executed the director-authorized SOTA-cited DESIGN slice for the SURFACED
whole-pattern-inventory primitive (the shared `.4.7`+`.4.11` unlock). Two tool-backed research streams
(engine ground-truth by `file:line`; SOTA literature survey with primary-source citations), then synthesis.
The primitive is spun out to its own GENERAL, parser-agnostic tree — **`FINAL-PHASE-PREDICATE`** (the RSVC/SCP
model: a general engine primitive gets its own tree + decision record, consumed by the regex leaves) — with
`.1` DESIGN DONE and `.2` BUILD pending. Full record: decision [[project_final_phase_deferred_predicate_primitive]].

**The primitive (chosen shape).** A fourth `@predicate` phase, **`phase: final`**: checked ONCE at
whole-input parse completion (`parse_full` success, `ast_based_generator.rs:1649-1663`) against the
now-complete store — so it sees facts emitted ANYWHERE, including LATER than the carrying rule (a legal
forward reference). Realized via DEFERRED OBLIGATIONS (resolve args at rule-commit → enqueue a transactional
obligation → terminal discharge at completion) = backpatching generalized to a semantic check.

**A-vs-B → B (single pass + deferred obligations, terminal discharge), not A (two-pass pre-scan).** The
SOTA discriminator (survey, primary sources): a pre-pass (PCRE2 `parse_regex`, .NET `CountCaptures`) is
warranted ONLY when an *irreversible pre-emission global aggregate* forces the count to be known before the
main pass (PCRE2 memory-sizing/opcode selection — `HACKING`: "full knowledge of group names and numbers
throughout"). A reference **validator** has no such dependency, so it defers — the LLVM `ForwardRefVals`→
`validateEndOfModule` / Dragon §6.7 backpatching / Rust-Roslyn late-binding pattern. B reuses PGEN's one
authoritative parse + the store that already survives to a clean whole-pattern state at completion, so the
check cannot diverge from the parse; A would force re-running the grammar's structural recognition. Theory
backbone: a forward reference is a non-L-attributed right-to-left dependency ⇒ provably not
single-left-to-right-evaluable (Dragon §5.2.3–5.2.4; Knuth 1968; Bochmann 1976, Algol-60 scope example) ⇒
defer-or-pre-scan is REQUIRED (fix-hierarchy tier-5 proof nothing lower works).

**Duality-clean (no `.4.8`-style break).** `phase: final` gates no branch during the single pass, so the
stimuli generator ignores it safely; each consumer keeps its existing conservative `@gen_predicate` draw
(references only already-emitted names ⇒ sound). NO new generation primitive — the trap that killed `.4.8`'s
fact-based A′ ([[project_gen_side_no_lacks_fact_branch_prune]]) does not recur here.

**Frozen BUILD SPEC + consumer mapping** live in the decision record and `docs/tasks/FINAL-PHASE-PREDICATE.md`.
Sequencing (updated): **`FINAL-PHASE-PREDICATE.2` (engine BUILD)** → apply to **`.4.11`** FIRST (the real
accepts-invalid fix, `REGEX-0098`) → **`.4.7`** → `.4.9` (its own lookbehind-length primitive) →
blocked-descending class-range endpoints → DELETE `find_invalid_char_class_construct` range-check → final
`.4` deletion → `.5`.

### REGEX-PCRE2-FIDELITY.4.8 — NESTED-CASE DISCOVERY + DESIGN (`PGEN-REGEX-PCRE2-0041`, 2026-07-10, session #85, tool-backed, PURE-DOCS)

**Trigger / the scope-changing finding.** The resume pointer + the `.4` PRIMITIVE-GAP SCOPING framed `.4.8`
as "the CHEAPEST residual — a single monotonic `@emit_fact` prefix-ended fact + a `@predicate lacks_fact`
gate, LEFT-CONTEXT single-pass, NO new primitive, in the `.4.10` groove." A tools-first read BEFORE any code
found that framing **INCOMPLETE**: it modelled only the FLAT top-level ordering and MISSED the NESTED-group
cases — which the released validator ALSO rejects, so behavior-neutrality REQUIRES the grammar to reject them
too. `.4.8` is therefore NOT cheap; it is a broad (grammar-only) migration touching every pattern-nesting
opener. Recorded here per [[feedback_be_alert_root_cause_fishy_immediately]] +
[[feedback_surface_insights_prominently]] (I should never let the director be the one to notice a plan/reality
gap).

**Method (toolbox-first, per [[feedback_systematically_use_debug_toolbox]]).** (1) Froze the authoritative
accept/reject spec with `pcre2test` 10.47 (one pattern per invocation, blank-line-separated). (2) Read the
engine's effect-application timing in `rust/src/ast_pipeline/ast_based_generator.rs` (branch-start inline
effects + rule-level `@emit_fact`). (3) Enumerated the residual validator (`find_invalid_verb_construct` +
`is_start_option_position`, `regex_compile_validation.rs:170`/`:310`) and every grammar rule with an inner
`pattern` (the nesting constructs).

**Frozen oracle matrix (the acceptance spec for the BUILD; `pcre2test` 10.47, verified string-by-string).**
- ACCEPT (start-option prefix at byte 0, contiguous, then the body): `(*CRLF)abc`, `(*UTF)abc`,
  `(*CRLF)(*LIMIT_MATCH=123)abc`, `(*CRLF)(*UTF)(?:x)`, `(*CRLF)(a)`, `(*CRLF)a|b`, `((*ACCEPT))` (ACCEPT is a
  VERB, not a start option — verbs are valid ANYWHERE incl. nested).
- REJECT err 160 — FLAT (a top-level non-start-option precedes it): `a(*CR)b`, `a(*LIMIT_HEAP=500)`,
  `(*FAIL)(*LIMIT_HEAP=5)a` (a verb ends the prefix), `(a)(*CRLF)` (after a group).
- REJECT err 160 — **NESTED (start option inside ANY group; the cases the scoping MISSED):** `((*CRLF)a)`
  (capture), `(?:(*CRLF)a)` (non-capture), `(?=(*CRLF)a)` (lookaround), `(*CRLF)((*LF)a)` (group after a start
  option, still in prefix), `(*sr:(*CRLF)a)` (script-run), `(*scs:(1)(*CRLF)a)` (scan-substring),
  `(?i:(*CRLF)a)` (scoped modifiers), `(?|(*CRLF)a)` (branch-reset). PCRE2 requires a start option at the very
  start of the ENTIRE pattern, before any other construct AND not nested at any depth.

**Decisive engine fact (WHY the nested case is hard).** `SemanticRuntimeDirective::EmitFact` is an EFFECT that
fires POST-body: rule-level `@emit_fact` after the whole rule, and "branch-start" inline effects (INLINE-ACTIONS.2)
ALSO fire after the winning branch's body (`ast_based_generator.rs:3885` — "fire here — after the winner's body
delta is replayed"). There is NO pre-body emit anywhere in the engine. So a fact CANNOT be set before descending
into a group's inner `pattern` — a naive post-body monotonic fact leaves a nested start option (e.g. the FIRST
inner piece of a first-position group `((*CRLF)a)`) seeing the fact still UNSET ⇒ wrongly ACCEPTED. The
released validator rejects it (`is_start_option_position` walks from byte 0 and requires every prior `(*…)` to
be a start option — a `(` group-opener at byte 0 fails immediately), so a post-body-only migration would be an
accepts-invalid REGRESSION vs the released parser. The fix must set the fact AT THE OPENER, before the inner body.

**Design (Option A — grammar-only, the `.4.10` `capture_open` open-marker idiom; NO new primitive; CHOSEN).**
A single monotonic fact (kind `regex_body_started`, name `body`) means "a non-start-option construct has begun /
the start-option prefix has ended." It is CORRECT to be monotonic: once ANY top-level non-SO piece OR any group
has been entered, NO start option is ever valid again (a group is itself a non-SO construct, and a start option
is never valid inside one) — so the fact never needs retraction (unlike `.4.10`'s scope, which must auto-unwind).
  1. **Gate.** Split the start options (`directive_limit_named | directive_option_named`) out of the shared
     `directive_verb_nonquant` into a dedicated `start_option_piece` gated
     `@predicate { name: lacks_fact, args: [regex_body_started, body], phase: pre }` + `!quantifier` (preserving
     the err-109 non-quantifiable shape), emitting NOTHING. The verbs/MARK stay in `directive_verb_nonquant`.
  2. **Top-level ordering.** Wrap the non-SO `piece` branches so they carry `@emit_fact {regex_body_started, body}`
     (post-body — fires after each top-level flat piece / group, blocking a LATER top-level start option:
     `a(*CR)b`, `(*FAIL)(*LIMIT_HEAP=5)a`, `(a)(*CRLF)`).
  3. **Nesting.** Add `@emit_fact {regex_body_started, body}` to EVERY pattern-nesting OPENER MARKER (fires
     right after the opener token, BEFORE the inner body — the proven `capture_open`/lookaround-open idiom), so a
     start option nested at the start of a first-position group is blocked. Openers: reuse the EXISTING markers
     `capture_open`, `named_group_open_angle`/`_quote`, `python_named_group_open`, and the 7 lookaround `*_open`
     + `alpha_lookaround_open` (add the emit alongside their current `@emit_fact regex_capture_group` /
     `@open_scope lookaround`); CREATE byte-identity-preserving open-markers (the `.4.10` split) for the ~8
     currently-INLINE nesting constructs: `noncapturing_group` `(?:`, `atomic_group` `(?>` and `(*atomic:`,
     `scan_substring_group` `(*scs:…`, `script_run_group` `(*sr:…`, `scoped_inline_modifiers` `(?flags:`,
     `branch_reset_group` `(?|`, and `conditional` `(?(…)` (nests via `conditional_branch = piece*`).
  4. **Deletion.** With the grammar fully owning the position rule, DELETE `find_invalid_verb_construct` +
     `is_start_option_position` + the now-exclusive helpers (`find_star_verb_end`, `is_pcre2_start_option_name`,
     `is_pcre2_verb_name`, `is_non_verb_star_group_name` — keeping any still shared), the `.3.1`/`.3.2`/`.4.10`
     standalone-deletion precedent. Re-baseline `duality_hunt_gate_contract_v0.json` same-commit (the
     `STIMULI-SIGNOFF.13.3` start-option-class duality pin this leaf owns).

**🔎 SURFACED — Option B (a future general elegance; NOT taken this slice).** A general **pre-body `@emit_fact`
phase** (an "on-enter" effect symmetric to the existing post-body effect) would let ONE `@emit_fact
{regex_body_started, body} phase:pre` on the `atom` rule cover ALL nesting in a single place (every group is an
`atom`; entering it emits before its inner body), collapsing Option A's ~19 emit sites + ~8 new markers to ~5
sites AND auto-covering any FUTURE nesting construct (Option A's residual maintainability footgun: a new nesting
construct added without the emit would silently accept an invalid nested start option). Option B is an ENGINE
change — it needs the SOTA-cited design slice + parse-harness combinator/semantic-suite coverage + the
interpreter mirror, and it MAY compose with the already-endorsed whole-pattern-inventory primitive
(`.4.7`/`.4.11`). **Recommendation:** land `.4.8` via Option A (correctness-first, behavior-neutral,
grammar-only, leaves the stable engine alone per [[feedback_prefer_grammar_leave_engine_alone]], stays within
the endorsed "no primitive for `.4.8`" plan), and mitigate the footgun with a coverage guard test (assert every
nesting construct sets `regex_body_started`). Option B is flagged for the director as a candidate to FOLD into
the endorsed engine-primitive workstream later, NOT to block `.4.8`. Per [[feedback_pinpoint_real_blocker_not_menu]]
this is a recommendation with a noted alternative, not a menu — the tools prove Option A is correct and
within-principle, so `.4.8` proceeds on Option A unless the director redirects.

**⟳ DECISION REOPENED — director challenge, session #85 (2026-07-10): the A-vs-B choice reconsidered on SPEED
+ long-term-elegance grounds.** The director pushed back on the reflexive Option-A recommendation ("why is a
3rd engine primitive bad? Option B feels the cleaner, most elegant long-term route — and which impacts runtime
speed?"). Three corrections came out of it, recorded so they survive `/clear`:
- **"3rd primitive" is NOT a real cost — the framing is RETRACTED.** A GENERAL, parser-agnostic engine
  capability that lets the EBNF cleanly express the language is an asset, not debt
  ([[feedback_features_parser_agnostic_enable_all_parsers]], [[feedback_prefer_grammar_leave_engine_alone]]'s
  "engine features that let the EBNF cleanly express the language ARE on the table"). What matters is
  generality + net-complexity reduction + parse-harness-suite verification — the count of primitives is
  irrelevant. A pre-body/on-entry effect (the missing symmetry: the engine has POST-body effects but NO
  pre-body ones) passes all three.
- **Option A above was UNDER-DESIGNED (a strawman at ~19 sites). The refined grammar design A′ is ~2 sites,
  no engine change, and future-proof.** A′: a single ZERO-WIDTH boundary marker in `concatenation`
  (`concatenation = start_option_piece* body_boundary regular_piece*`) that emits `regex_body_started` ONCE —
  after the leading start-option run, BEFORE the body. Because every group is a `regular_piece` entered AFTER
  that boundary, `regex_body_started` is ALREADY set when we descend into ANY group, so a nested start option
  is blocked with NO per-opener markers — and a FUTURE nesting construct is auto-covered (no footgun). Removes
  the per-opener emits (design step 3 above) AND the per-piece emits (step 2). ⚠️ VERIFY before landing: the
  two-spread AST shape `[$1**, $3**]` byte-identity (mixed spread caveat, [[feedback_annotation_no_mixed_spread]]),
  the empty-concatenation interaction (`piece+`→boundary must not make `concatenation` match empty and change
  `alternative = concatenation?`), and boundary rollback on backtrack.
- **SPEED is the decisive axis (RGX-0078 imminent), and it cuts ACROSS A/B, not between them — driven by EMIT
  + GATE FREQUENCY on the parse hot path (inside the backtracking loop), NOT grammar-vs-engine.** Naive-A emits
  per-piece O(chars); naive-B (on-entry emit on `atom`) emits per ATOM-ATTEMPT incl. backtracked ones + rollback
  (potentially WORSE); A′ emits O(concatenations) (naturally minimal, no engine change). The GATE must be
  `phase:post` (evaluate `lacks_fact` only AFTER a real `(*NAME)` start-option token matched — near-zero for
  normal patterns), NOT `phase:pre` (a store lookup on EVERY piece attempt — the design steps above wrongly say
  `phase:pre`; A′/B both should use `phase:post`). So a well-designed grammar approach (A′) is at least as fast
  as B and faster than naive-B; B is only speed-competitive if deliberately designed for zero-cost-when-unused +
  IDEMPOTENT (emit-if-absent) semantics. The actual delta MUST be MEASURED vs the RGX-0078 baseline, not asserted
  ([[project_uvm_memory_not_the_memo]] "profile, don't infer"; correctness AND speed are BOTH floors now,
  [[feedback_correctness_before_speed]] ⛔ hardening).
- **Refined recommendation (mine): land `.4.8` on A′** (correct + speed-safe + no engine risk, `phase:post`
  gate + single boundary emit), and pursue the general on-entry-effect primitive (B) as a DELIBERATELY
  SOTA-designed platform capability inside the engine-lifecycle workstream (with the whole-pattern-inventory
  primitive) — designed for zero-cost-when-unused + idempotent emit + measured — then OPTIONALLY migrate `.4.8`
  onto it. **Alternative (if the director commits to B as the direction):** build B first, land `.4.8` directly
  on it (no rework), under two non-negotiables — zero hot-path cost when unused, and a measured before/after
  parse-speed delta. **DECISION PENDING director direction (A′ vs commit-to-B-first).** No code touched.

**✅ DECISION (director, 2026-07-10, session #85): "let's go for A′ now + B later."** Land `.4.8` on the
refined grammar design A′ NOW (correct + speed-safe + no engine risk); pursue the general on-entry-effect
primitive (B) LATER as a deliberately SOTA-designed, zero-cost-when-unused + idempotent platform capability in
the engine-lifecycle workstream, then optionally migrate `.4.8` onto it. Additional oracle facts gathered this
session (`pcre2test` 10.47, for the A′ BUILD spec — the grammar restructure must honor ALL of these):
- `(*CRLF)` ALONE -> **ACCEPT** (a start-option-only pattern, no body, is valid) — so `concatenation` must admit
  a leading-start-option run with ZERO following body pieces.
- `(*CRLF)|a` -> ACCEPT, `(*CRLF)a|(*LF)b` -> REJECT, `a(*CRLF)|b` -> REJECT — start options bind to the very
  start of the WHOLE pattern, NEVER per-alternative (so the `regex_body_started` fact, set by the FIRST
  alternative's first non-SO piece, correctly blocks a start option in a later alternative — the monotonic
  global fact is exactly right here; a per-alternative scope would be WRONG).
- empty pattern -> ACCEPT (current parser) — so `alternative = concatenation?` must stay able to match empty;
  the restructured `concatenation` must NOT itself become empty-matchable (else the `?` shape drifts).
- **⚠️ AST-shape RISK (verify FIRST, toolbox): the two-spread `[$1**, $3**]` is UNPROVEN** — no grammar uses it;
  `return_annotation.ebnf:63` + `regex.ebnf:1512` note mixed-spread "doesn't flatten in the mixed position."
  So A′'s flat-piece-list output MUST be verified byte-identical in the scratch slot (1.3) BEFORE relying on it,
  OR structured to avoid two-spread (e.g. a helper rule that returns a single flat Sequence which the parent
  flattens with the PROVEN single `[$1**]`).
- **A′ concatenation structure (candidate, honors the above):**
  `concatenation = start_option_piece+ body_boundary regular_piece* -> <flat> | body_boundary regular_piece+ -> <flat>`
  — branch 1 = a leading start-option run (incl. start-option-only, zero following regular pieces) then the
  boundary emit then the rest; branch 2 = no start options, boundary emit first then >=1 regular piece. Both emit
  `regex_body_started` exactly once via the zero-width `body_boundary`; NEITHER matches empty (so
  `concatenation?` empty semantics are preserved); every group is a `regular_piece` entered AFTER the boundary,
  so nested start options are blocked with NO per-opener markers. Gate the extracted `start_option_piece` with
  `@predicate lacks_fact(regex_body_started, body) phase:post` (NOT `pre` — post evals only after a real
  `(*NAME)` start-option token matched, near-zero hot-path cost) + `!quantifier`. `<flat>` = the two-spread to
  verify/replace per the RISK note above.
- IMPLEMENTATION SEQUENCE (fresh session): (1) scratch-verify the flat-list annotation; (2) split start options
  out of `directive_verb_nonquant` -> `start_option_piece` (gated `phase:post`); (3) restructure `concatenation`
  + `body_boundary` emit; (4) regen regex parser, run the FROZEN oracle matrix (ACCEPT/FLAT-reject/NESTED-reject
  + these edge cases) via released `--parse` byte-identical; (5) cert seeds 0/7/42, `duality_hunt_gate`
  rebaseline (`STIMULI-SIGNOFF.13.3` pin), `regex_pcre2_compile_oracle_gate`, differential-equivalence +
  ast_shape gates; (6) DELETE `find_invalid_verb_construct` + `is_start_option_position` + now-exclusive helpers;
  (7) lockstep book/contract/ledger/schema + release bump. Behavior-NEUTRAL (released `--parse` verdict
  byte-identical before/after).

### REGEX-PCRE2-FIDELITY.4.8 — IMPLEMENTATION LOG + A′→A″ PIVOT (`PGEN-REGEX-PCRE2-0044`, 2026-07-10, session #86, tool-backed)

**Built A′ (fact-based) first, exactly per the frozen spec; interpreter-derisked it GREEN (parse), then the
cert surfaced a generation defect that forced a within-principle pivot to A″ (structural). Recorded here so the
pivot survives `/clear`.** Method was toolbox-first throughout ([[feedback_systematically_use_debug_toolbox]],
[[feedback_be_alert_root_cause_fishy_immediately]]).

- **STEP 1 (scratch slot).** The two-spread `[$1**, $3**]` is HARD-BROKEN at codegen: two `**` peel-helpers
  (`__pgen_peel_alternative`) land in one lexical scope → **E0428 duplicate-definition** (not the "silent nest"
  the spec feared — a compile error). Tool-proven in the scratch slot. FIX: a single mixed run keeps `**` in the
  one array position it flattens cleanly — `[$1*, $2**]` (shallow-spread the leading start-option run, which is
  flat objects; deep-spread the body `piece*`). Verified byte-identical.
- **STEPS 2–4 (A′ built + interpreter-derisked).** Built A′: epsilon `body_boundary = "" @emit_fact
  regex_body_started` in a 2-branch `concatenation`, `start_option_piece` gated `@predicate
  lacks_fact(regex_body_started, body) phase:post`. The certified interpreter (`interpret_parse`, byte-identical
  to the generated parser) proved, WITHOUT regen: (a) A′ is byte-identical to pristine on 60+ valid patterns
  (shape-neutral); (b) A′'s grammar-only verdict matches the FULL `pcre2test` 10.47 oracle — flat rejects,
  NESTED rejects inside capture/noncapture/lookaround/script-run/scan-substring/scoped-mod/branch-reset, and the
  GLOBAL-alternation cases (`(*CRLF)a|(*LF)b` reject, `(*CRLF)|a` accept); (c) pristine ACCEPTED all 14
  violations (the single-source hole). `lacks_fact` queries the GLOBAL `fact_index` (`any_with_name`,
  `semantic_runtime.rs:2987`), so one boundary emit is visible inside every nested scope — the nesting works.
- **THE DEFECT (cert, post-regen).** Cert `fully_certified=true UNKNOWN=0` BUT **`sample_parse_failures=65`**
  (was **0** pre-`.4.8`). The failing samples are the GENERATOR emitting start options in invalid positions
  (`||(*CR)…` in later alternatives, mid-pattern `…(*UTF)…`) which the A′ grammar now REJECTS — a
  generator↔parser DUALITY BREAK ([[feedback_be_alert_root_cause_fishy_immediately]]). ROOT CAUSE (WHY+WHERE):
  the stimuli generator's store-aware machinery (`stimuli_generator.rs`) supports `fact_count_at_least` (a
  count-PRUNE: backtrack if too FEW facts) and `has_fact` (a NAME-DRAW), but there is **NO `lacks_fact`
  branch-prune** (backtrack if a fact IS present). So `@gen_predicate lacks_fact` is inert for gating a branch —
  the generator freely picks `concatenation` branch 1 (`start_option_piece+`) in later/nested concatenations.
  Making A′'s generation clean would need a NEW gen-engine primitive (a `lacks_fact` prune) — an ENGINE change.
- **PIVOT → A″ (structural, grammar-only, CHOSEN).** Per the fix hierarchy (grammar before engine,
  [[feedback_no_workarounds_fix_hierarchy]], [[feedback_prefer_grammar_leave_engine_alone]]) and "one clean fix"
  ([[feedback_pinpoint_real_blocker_not_menu]]): make `start_option_piece` reachable at EXACTLY ONE place — the
  whole-pattern entry — via a distinguished entry chain (`regex = entry_alternation`; `entry_alternation =
  entry_alternative ("|" alternative)*`; `entry_alternative = entry_concatenation?`; `entry_concatenation =
  start_option_piece+ piece* -> [$1*, $2**] | piece+ -> [$1**]`). Every LATER alternative and every NESTED
  pattern routes through the SHARED `alternative`/`concatenation` (no start-option branch), so a start option
  has NO derivation off the entry prefix. The position rule is now PURELY STRUCTURAL: NO fact, NO predicate, NO
  `body_boundary`, NO gen-dual, and ZERO fact-queries on the parse hot path (so it is also the FASTEST option —
  aligns with the RGX-0078 speed priority). Generation is duality-clean BY CONSTRUCTION (no grammar derivation
  reaches a mis-positioned start option). A″ re-derisked GREEN on the same interpreter suite (byte-identical +
  full oracle). 265 rules (pristine 259 +6: entry_alternation/entry_alternative/entry_concatenation +
  start_option_piece/start_option_verb/start_option_body); lint 0/0.
- **🔎 SURFACED to the director (this is a mechanism change from the explicitly-named A′).** A″ keeps the
  DECISION's essence (grammar-only, byte-neutral, no engine change, correct+fast, land now) and is strictly
  cleaner (no semantic-runtime interaction), so it is a within-principle technical decision — but because the
  director named "A′ (fact-based)" specifically, the pivot is flagged in the resume pointer + the reply callout
  for explicit feedback ([[feedback_surface_insights_prominently]]). Option B (the general on-entry-effect
  primitive) is UNAFFECTED — still the future platform capability; note it would ALSO need the dual gen-side
  `lacks_fact`-prune primitive to make a fact-based approach generation-clean, which is itself a candidate
  general stimuli-generator capability for the engine-lifecycle workstream.

**ORACLE-VERIFICATION INVESTIGATION (session #86, tool-backed — a `274 vs 270` discrepancy caught before commit).**
While consuming the compile-oracle gate, the corpus probe reported `false_accept_total=270`, but the draft
`.4.8` docs (copied from the REGEX-0111 sibling entry) claimed "oracle byte-identical `2189/1867/274/48`".
Toolbox-first ([[feedback_systematically_use_debug_toolbox]], [[feedback_be_alert_root_cause_fishy_immediately]]),
built a throwaway grammar-verdict flip-diff (`interpret_parse` on the pristine grammar `git show HEAD:…` vs A″,
over all **283 corpus `(*`-containing patterns**, no regen). Findings:
- **Exactly ONE grammar-verdict diff:** `a(*CR)b` (pcre2 rejects err 160) — pristine grammar ACCEPTED (the
  single-source hole), A″ grammar REJECTS. Every other star pattern (and, by the entry-chain falling through to
  the shared `piece+`, every non-star pattern) is **grammar-identical** to pristine. So the A″ grammar change is
  minimal and exactly the intended target.
- **Released verdict for `a(*CR)b` is UNCHANGED** (⇒ `.4.8` is genuinely behavior-neutral / corpus-invisible):
  pristine-released = grammar-accept AND validator-`is_start_option_position`-REJECT (the `a` before `(*CR)`
  fails the byte-0 walk) = REJECT; A″-released = grammar-REJECT = REJECT. Both MATCH pcre2. The reject LAYER
  moved validator→grammar, the verdict did not.
- **The gate asserts BOUNDS, not the tuple.** `regex_pcre2_compile_oracle_lightweight_v0.env` pins
  `MIN_MATCH_TOTAL=1845`, `MAX_MISMATCH_TOTAL=344`, `MAX_FALSE_ACCEPT_TOTAL=299`, `MAX_FALSE_REJECT_TOTAL=48`.
  A″ (subset 2188, line-1340 excluded): `match=1870, mismatch=318, fa=270, fr=48` — all within bounds; `fr=48`
  is EXACTLY at the ceiling, confirming A″ adds **zero** new false-rejects (the one change is fa→match, the safe
  direction). Full 2189 adds line-1340 (a non-changed pcre2-accept match) ⇒ `~2189/1871/270/48`.
- **🔎 SURFACED (pre-existing doc-integrity drift, NOT caused by `.4.8`):** the exact tuple `2189/1867/274/48` is
  STALE — it appears verbatim in **17 doc locations** (every REGEX-0105…0111 release entry) but the live
  false-accept count is `270` (drifted 274→270 at an earlier release — a corpus cell the "byte-identical" copy
  never re-measured, likely REGEX-0110's collating fix). `.4.8`'s OWN entries are corrected to the accurate
  framing (the `a(*CR)b`-only neutrality + the gate's real bounds + the measured tuple); the 17 historical
  occurrences are logged as a follow-up doc-drift sweep (a separate leaf, not rewritten mid-`.4.8`).

**ACCEPTANCE CHECKLIST (`.4.8` / `PGEN-REGEX-PCRE2-0044`).**
- [x] **ROOT CAUSE (WHY + WHERE)** — WHY: a recognized `(*UTF)`/`(*CRLF)`/`(*LIMIT_HEAP=…)`-class start option was an UNGATED member of `directive_body_nonquantifiable` (matched by the `directive_verb_nonquant` piece branch, reachable in ANY piece position at ANY nesting depth), while the PCRE2 err-160 POSITION rule (a start option is valid only as a contiguous prefix at the very start of the WHOLE pattern) lived OUT-OF-BAND in `regex_compile_validation.rs::find_invalid_verb_construct` → `is_start_option_position` (a byte-0 walk) — invisible to generation ([[project_ebnf_is_single_source_of_truth]]). WHERE (tool signatures): the certified interpreter (`interpret_parse`, grammar-only) shows pristine ACCEPTS all 14 mis-positioned forms; a grammar-verdict flip-diff over ALL 283 corpus `(*` patterns isolates the change to EXACTLY ONE cell (`a(*CR)b`: pristine grammar `accepted=true` → A″ `accepted=false`); the released `--parse` 27-case oracle matrix matches `pcre2test` 10.47.
- [x] **ADDRESSED (verified)** — verdict matrix pre→post: EXACTLY the 14 mis-positioned forms (flat `a(*CR)b` `a(*LIMIT_HEAP=500)` `(*FAIL)(*LIMIT_HEAP=5)a` `(a)(*CRLF)`; nested `((*CRLF)a)` `(?:(*CRLF)a)` `(?=(*CRLF)a)` `(*CRLF)((*LF)a)` `(*sr:…` `(*scs:…` `(?i:…` `(?|…`; post-`|` `(*CRLF)a|(*LF)b` `a(*CRLF)|b`) flip grammar ACCEPT→REJECT; leading runs / `(*CRLF)` alone / empty / `(*CRLF)|a` / verbs-anywhere stay ACCEPT — permanent test `rust/tests/regex_start_option_position_grammar_migration.rs` 2/2, plus released `--parse` 27/27 all matching `pcre2test` 10.47 (behavior-neutral: the deleted `is_start_option_position` rejected the SAME set from byte 0).
- [x] **NO REGRESSION** — regex cert-coverage `total=265 UNKNOWN=0 fully_certified=true` at seeds 0/7/42 (259→265: +6 structural rules; `sample_parse_failures` 4/4/6 = the PRE-EXISTING generic "did not consume full input" generator over-approximation, tracked `.4.8.1`, NOT a `.4.8` regression — verdict+furthest-pos identical on the pre-`.4.8` grammar); `--lint-grammar` 0 errors (265 rules); `regex_pcre2_compile_oracle_gate` bounds SATISFIED — A″ = `2189/1871/270/48` (match 1871 ≥ 1845, false-accept 270 ≤ 299, false-reject 48 ≤ 48 at the ceiling ⇒ ZERO new false-rejects), **byte-identical to the pristine-HEAD gate result**. HOW MEASURED (the full DEBUG gate could NOT complete this session — the RGX-0078 line-1340 80-deep-nested-paren pattern super-exponentially backtracks, killed at 5h45m; ORTHOGONAL to `.4.8`, which adds only O(1) top-level): (a) a fresh captured probe on the 2188 NON-pathological patterns (line-1340 excluded) = `1870/270/48`; (b) line-1340 is a pcre2-accept, non-changed match (`a(*CR)b`-only flip-diff ⇒ A″ = pristine on it) whose verdict is captured in the pristine-HEAD 00:19 full-gate summary `2189/1871/270/48`; (a)+(b) ⇒ A″ full = `2189/1871/270/48`. The flip-diff proves the sole grammar change `a(*CR)b` is released-neutral. ⚠️ NB the historical `2189/1867/274/48` tuple is stale (pre-existing drift, `fa` 274→270); `parse_harness_equivalence_gate` regex byte-identical; `ast_shape_contract` regex aligned (inventory 232→236, accepted-AST byte-identical); `duality_hunt_gate` regex lanes rebaselined (start-option-prefix signature VANISHED; residual = the `.4.8.1` over-approximation); 36 `regex_compile_validation` unit tests green; `metadata_is_stable` + version-drift gate `1.1.102`/`1.1.104` match the `REGEX-0112` ledger row.

### REGEX-PCRE2-FIDELITY.4.7.a — NAMED scan-substring refs are GRAMMAR-owned (`PGEN-REGEX-PCRE2-0046`, session #89)

**What landed.** The NAMED scan-substring capture reference (`(*scs:(<name>))` / `(*scs:('name'))`) is now
grammar-owned — the **second consumer** of the `FINAL-PHASE-PREDICATE` whole-input deferred-obligation
primitive after `.4.11`. A `phase: final` `has_fact(regex_defined_capture_name, $name)` gate on
`scs_capture_name` checks the referenced name against the whole-pattern capture-name inventory (emitted by
`named_group` / `python_named_group`, `.4.11`'s parse-side `regex_defined_capture_name` fact); a name defined
NOWHERE rejects at parse completion (PCRE2 err 115), a legal FORWARD reference accepts. The validator's NAMED
branch (`validate_scan_substring_capture_refs`'s `<name>`/`'name'` handling) + `CaptureInventory.names` are
DELETED. Numeric refs stay validator-owned (`.4.7.b`/`.4.7.c`).

**The reshape + the tools-first reference-resolution finding (the non-obvious part).** `scs_capture_name`
was `name -> $1` (a BARE STRING). A parse `@predicate` arg resolves against the rule's PRODUCED STRUCTURE,
and — proven by an in-process interpreter probe on three candidate designs (`interpret_parse`, no regen) —
ONLY a shaped OBJECT-KEY reference resolves on a bare-string carrier at `phase: final`:
| design | gate arg | carrier | forward-ref `ua;da;` | undefined `ua;db;` |
|---|---|---|---|---|
| A | positional `$1` | `-> $1` | **REJECT (wrong)** | reject |
| B | `$text` | `-> $1` | **REJECT (wrong)** | reject |
| C | `$name` | `-> { name: $1 }` | **ACCEPT (correct)** | reject |
Positional `$N` and `$text` do NOT resolve as parse-`@predicate` args (`$text` routes to an object-key
"text" lookup that misses a bare string; positional `$N` is unresolved in a directive payload). So
`scs_capture_name` is reshaped `-> { name: $1 }` and gated with `$name` (the proven `.4.11` `$ref`/`$name`
shaped-field idiom). `scs_capture_name_ref`'s two branches extract `-> $2.name` (was `-> $2`) so the embedded
`captures` AST is byte-identical. Single-branch, so no `view: shaped` needed (the `.3` other-view fallback
covers the default `raw` view). The pre-existing `@gen_predicate has_fact(regex_capture_name, $text)` stays —
`$text` (matched name) is unchanged by the `->` reshape, so generation still draws only defined names
(duality-clean, the `.4.11` gen-source/parse-inventory two-fact split).

**Behavior-neutral migration ⇒ NO version bump** (surface- & conformance-neutral, the `.3.16`/`.3.17`
precedent): the validator already rejected undefined named scs refs; the grammar now does so PCRE2-faithfully
(the check moved, the accept/reject language is unchanged), and all accepted-scs ASTs are byte-identical.

**🔎 SURFACED in-slice (be-alert):** the `.4.7` regen brought the local `generated/regex_parser.rs` current
with the committed `.4.11` grammar and surfaced TWO STALE assertions in
`parser_registry::tests::regex_parseability_adapter_accepts_valid_regex_and_rejects_garbage`: standalone
`(?P=name)` / `(?&name)` (UNDEFINED name) were asserted `Some(true)` (pre-`.4.11` accepts-invalid) but
`.4.11` (REGEX-0098) correctly rejects them (`pcre2test` 10.47: err 115). Fixed to `Some(false)` — a stale
test `.4.11` left behind, NOT a `.4.7.a` regression (the rules `python_named_backreference` /
`named_subroutine_target` are untouched by this slice). Root-caused per [[feedback_be_alert_root_cause_fishy_immediately]].

**`.4.7.a` Acceptance Checklist** (root cause + addressed + no regression):
- [x] **REPRODUCE / ISSUE** — `parseability_probe --parse regex '(*scs:(<zzz>)a)' --profile pcre2` rejected
  via the VALIDATOR (`scan_substring capture list references an unknown named capture`) — load-bearing; the
  grammar ALONE accepted it. Goal: move the named check into the grammar (validator shrink toward `.4` capstone).
- [x] **ROOT CAUSE (WHY + WHERE)** — tools-first, NOT eyeballed: (1) rejection-LAYER probe (grammar
  vs validator message source) confirmed named scs = validator-owned; (2) the interpreter reference-resolution
  probe (table above) proved WHY a bare-string carrier needs the `-> { name }` reshape (WHERE: the parse-arg
  resolver `resolve_semantic_reference` → `resolve_named_semantic_reference`, an object-key lookup); (3) the
  post-fix rejection is the self-explaining engine line `whole-input predicate 'has_fact' not satisfied at
  parse completion (phase:final obligation unresolved: args [regex_defined_capture_name, zzz])`.
- [x] **FIX** — fix-hierarchy **level 1** (existing declarative mechanism): a `phase: final` `@predicate` +
  a return-annotation reshape in `grammars/regex.ebnf`; ZERO engine/Rust-runtime change. Validator's named
  branch + `names` field deleted (the migrated code). `generated/*` DERIVED (regenerated).
- [x] **ADDRESSED (verified)** — named scs oracle 8/8 vs `pcre2test` 10.47: undefined `(*scs:(<zzz>)a)` /
  `(*scs:('zzz')a)` / `(*scs:(<name>)a|b)` / `()()(*scs:(1,2,'XYZ'))` REJECT (at the grammar `phase:final`
  gate); defined forward+backward across all three definition delimiters (`(?<>`,`(?'`,`(?P<`) + mixed
  numeric+named ACCEPT. New grammar-layer test
  `parser_registry::tests::regex_scan_substring_named_refs_reject_at_the_grammar_layer_pcre2_faithfully`.
- [x] **NO REGRESSION** — AST byte-identical 4/4 named-scs accept cases (`--parse-dump-ast-pretty` before/after
  regen); regex cert-coverage `total=267 witness=258 UNKNOWN=0 fully_certified=true`, `sample_parse_failures`
  **0/1/1** at seeds 0/7/42 = the `.4.11` baseline (unchanged; the seed-7/42 residual is the tracked pre-existing
  `\Q\E`/verb generator sample); `--lint-grammar` 0 errors (267 rules); `ast_shape_contract` regex **aligned=4
  drift=0 regression_lock_failures=0** (inventory re-synced: 3 changed return-annotation entries, accepted-AST
  byte-identical); `parse_harness_equivalence` regex **CLEAN 57/57** (interpreter mirrors the new `phase:final`
  gate) + full gate `certified_grammars_are_byte_identical`; `parse_harness_semantic_gate` 36/36; 36
  `regex_compile_validation` unit tests + all `parser_registry` regex grammar-layer tests green (incl. the 2
  fixed stale `.4.11` assertions); clippy source clean.
- [x] **LOCKSTEP** — NO version bump (surface- & conformance-neutral); `ast_shape_contract` manifest
  `regex_v1.json` re-synced (3 entries); regex book (`scan-substring` / scs reference doc) + top-book + this
  tree + `MEMORY.md` + `CHANGES.md`. No ledger row (behavior-neutral migration; the accepts-invalid FIX is
  `.4.7.b`'s relative-zero).

### REGEX-PCRE2-FIDELITY.4.7.b — relative-zero scan-substring accepts-invalid FIX + the numeric-migration WITNESSING WALL (`PGEN-REGEX-PCRE2-0047`, session #89)

**What landed.** A behavior-CHANGING accepts-invalid FIX: a RELATIVE scan-substring capture reference of value
zero (`(*scs:(+0))` / `(*scs:(-0))`, incl. leading-zero `+00`/`-00`) now REJECTS (PCRE2 err 126). One validator
guard in `validate_scan_substring_capture_refs` (`is_relative_reference && reference == 0`). Release
`1.1.103`→`1.1.104`, contract `1.1.105`→`1.1.106`, schema `1`, ledger `REGEX-0113` (per the `.4.11` precedent).

**🧱 WHY it is ONLY the validator fix (the numeric grammar migration was built, oracle-proven, then REVERTED).**
The original `.4.7.b` plan (split `scs_capture_number` by sign → absolute `phase:final` + backward `-N`
`phase:post`, shrink the validator to `+N`) was fully implemented AND verified correct at the grammar layer
(interpreter de-risk 14/14; full-pipeline oracle matrix green). But cert-coverage then exposed a WITNESSING WALL
(tools-first — the cert `UNKNOWN` list named the exact rules):
- Sound scs generation is ABSOLUTE-ONLY. The `@gen_predicate fact_count_at_least(regex_capture_group, $value)`
  compiles to a VALUE-DRAW `IndexUpTo` that replaces `scs_capture_number`'s WHOLE render with an integer in
  `1..=prior_count` (`stimuli_generator.rs:1190`), never descending into the sign branches — empirically **0
  signed scs refs across 60k stimuli** (3 seeds × 20k).
- With whole-render-replace kept, the split's `scs_capture_number_backward`/`_forward` rules are never generated
  ⇒ cert `UNKNOWN=2 fully_certified=false` (**measured**, seed 0) — a `fully_certified` regress.
- With generation DESCENT + a leaf value-draw, backward `-N` becomes sound+witnessed, but the forward `+N` branch
  draws N≤prior_count and renders `+N` (unsound — no group at-or-after) ⇒ the validator rejects it ⇒ **spf spike**
  (the [[project_gen_side_no_lacks_fact_branch_prune]] class, the `.4.8` A′ trap). There is no branch-suppression
  mechanism (`@gen_weight`/`@gen_never` do not exist), and forward `+N` is the exact blocked class of `.4.7.c`
  (its validity is a SUFFIX/forward count the reach-driver cannot synthesize — `SelectedButFailed`).
- The migration also carries ZERO correctness value (the validator already handles absolute/backward correctly;
  only `+0`/`-0` is a real bug). So the split was reverted and the numeric migration ABSORBED into `.4.7.c` (to
  land as a UNIT when the forward/suffix-count primitive exists, which also unblocks sound forward witnessing).

**`.4.7.b` Acceptance Checklist** (root cause + addressed + no regression):
- [x] **REPRODUCE / ISSUE** — `parseability_probe --parse regex '()(*scs:(+0)a)'` → ACCEPT (full pipeline,
  parse+validator), where `pcre2test` 10.47 `/()(*scs:(+0)a)/` = err 126. Confirmed on the LIVE released pipeline
  (the probe applies the validator — proven by the `(0)`-rejects/`(+0)`-accepts asymmetry). Accepts-invalid set:
  `()(*scs:(+0)a)` `()(*scs:(-0)a)()` `()(*scs:(+00)a)` `()(*scs:(-00)a)()` `()(*scs:(1,+0)a)`.
- [x] **ROOT CAUSE (WHY + WHERE)** — tools-first (`pcre2test` oracle + validator source read + probe): WHERE =
  `rust/src/regex_compile_validation.rs::validate_scan_substring_capture_refs`; WHY = it resolves a relative ref
  by arithmetic (`+N`→prior_count+N, `-N`→prior_count+1-N) and rejects only a 0/out-of-range RESOLVED index, with
  NO guard on the relative reference VALUE being 0 — so `+0`→prior_count (≥1) and `-0`→prior_count+1 pass. PCRE2
  rejects a relative value of ZERO structurally (err 126) before resolution. The oracle also fixed the design:
  leading zeros are LEGAL and value-decoded (`(01)`=1 ACCEPT) but all-zero rejects (`(00)`=0), so the reject is
  VALUE-based, not digit-prefix-based.
- [x] **FIX** — fix-hierarchy **level 2** (the existing owner: the scs numeric refs are validator-owned and stay
  so until `.4.7.c`). One guard: `if is_relative_reference && reference == 0 { reject }`. NO grammar/generated
  change (grammar byte-unchanged ⇒ generated parser byte-unchanged). The grammar migration (fix-hierarchy level 1)
  was attempted first and is DEFERRED for the witnessing-wall reason above (documented, not a shortcut).
- [x] **ADDRESSED (verified)** — `pcre2test` 10.47 oracle (err 126); validator unit test
  `rejects_scan_substring_relative_zero_capture_refs`; full-pipeline registry pin
  `regex_scan_substring_relative_zero_refs_reject_pcre2_faithfully` (5 rejects incl. mixed list + leading-zeros,
  4 nonzero-accept regression guards, both profiles reject the zero forms). `+0`/`-0` flip ACCEPT→REJECT;
  absolute `0`/`00` unchanged (already rejected); every nonzero ref unchanged.
- [x] **NO REGRESSION** — grammar byte-unchanged ⇒ regex cert-coverage `total=267 witness=258 UNKNOWN=0
  fully_certified=true spf=0` at seeds 0/7/42 (fully_certified PRESERVED — the wall avoided); the `.4.7.a` named
  test + all scs validator/registry tests green; `regex_parser_pgen_rgx_0086_embedding_version_consts_match_ledger`
  + `regex_parser_integration_contract_metadata_is_stable` green (consts↔ledger↔manifest = 1.1.104/1.1.106);
  clippy source-strict exit 0. Equivalence/semantic/shape-contract gates structurally unaffected (grammar
  byte-identical).
- [x] **LOCKSTEP** — release+contract bump (embedding_api consts + JSON manifest `regex_parser_integration_contract_v1.json`
  + contract doc identity + a new "Release 1.1.104 / Contract 1.1.106 Highlights"); ledger `REGEX-0113`; regex
  book `changelog-index.md` + `compile-contract-validator.md` (scs numeric row: relative-zero fix, still
  validator-owned) + HTML regen; top-book `parser-families.md` handoff changelog; `.4.7.c` updated (absorbs the
  numeric migration + the witnessing wall); a durable decision note in `docs/decisions/`; this tree + `TASK_TREE.md`
  + `LIVE_ACHIEVEMENT_STATUS.md` + `CHANGES.md` + `DEVELOPMENT_NOTES.md` + `MEMORY.md`.

### REGEX-PCRE2-FIDELITY.4.5 — TOOLS-FIRST INVESTIGATION (`PGEN-REGEX-PCRE2-0030`, 2026-07-09, session #77, PURE-DOCS)

**Method (toolbox-first, per [[feedback_systematically_use_debug_toolbox]]).** Built the authoritative
accept/reject spec with `pcre2test` 10.47 (`/PATTERN/utf`, one pattern per invocation — pcre2test
consumes subsequent `/…/` lines as SUBJECT data unless blank-separated), then ran the SAME matrix through
the released `parseability_probe --parse regex` (grammar + `validate_regex_compile_contract` post-check,
the shipped behavior) and diffed. Then read the validator (`regex_compile_validation.rs`
`find_invalid_char_class_construct`/`scan_char_class`/`read_class_atom`/`class_escape_literal_codepoint`/
`read_substantive_class_atom`) + the grammar (`grammars/regex.ebnf` `class_range`:705 / `class_atom`:844).

**Frozen oracle matrix (the acceptance spec for the BUILD).**
- err 150 "invalid range" — a NONLITERAL range endpoint (either side): `[\d-x]` `[\s-x]` `[\w-x]` `[\D-x]`
  `[\p{Lu}-x]` `[[:alpha:]-z]` `[a-\d]` `[a-\p{Lu}]` `[x-[:alpha:]]` `[a-[:digit:]]` `[a-[.-.]]`.
- err 108 "range out of order" — both endpoints literal, left>right after DECODE: `[z-a]` `[b-a]`
  `[\x{100}-z]` `[\x41-\x30]` `[\x{7a}-\x{61}]` `[\132-\101]` `[\cz-\ca]` `[\e-\a]` `[a-[b]]` `[z-[a]]` `[a-[]`.
- ACCEPT — literal-dash carve-outs `[a-]` `[-a]` `[a\-z]` `[\d-]` `[\d\-x]` `[--/]` `[!--]`; ascending
  decoded ranges `[a-z]` `[\x30-\x41]` `[\x{61}-\x{7a}]` `[\101-\132]` `[\ca-\cz]` `[\a-\e]`; equal `[a-a]`;
  and `[!-[]` (`!`=33 .. `[`=91 ascending — a `-[` range that is VALID).

**Parser-vs-oracle diff — ONE divergence class, everything else already correct.**
- non-`[` NONLITERAL (`[\d-x]`, `[a-\d]`, `[[:alpha:]-z]`, …): grammar ACCEPTS (splits into separate
  members — `class_atom`:844 excludes `\d`/`\p`/posix so no `class_range` forms; the bare mid-class `-`
  parses as a literal member), validator REJECTS (`ClassAtomKind::NonLiteral` endpoint). Probe=R = oracle. ✓
- non-`[` DESCENDING (`[z-a]`, `[\x41-\x30]`, `[\cz-\ca]`, …): grammar ACCEPTS (structural range),
  validator REJECTS via `class_escape_literal_codepoint` decode + `left>right`. Probe=R = oracle. ✓
- `-[…` RIGHT endpoint in a NORMAL class (`[x-[:alpha:]]` `[a-[:digit:]]` `[a-[.-.]]` `[a-[b]]` `[z-[a]]`
  `[a-[]`): **grammar ACCEPTS *and* validator ACCEPTS → probe=A, oracle=R → ACCEPTS-INVALID DIVERGENCE.**

**🔎 ROOT CAUSE of the divergence (WHY + WHERE, per [[feedback_why_and_where_before_solution]]).**
`dash_starts_alt_extended_class_operator` (`regex_compile_validation.rs:716`) returns true whenever
`bytes[dash+1]=='['`, and both range branches (`:436` and `:488-489`) use it to SKIP range detection —
treating `-` as a literal and the following `[…` as a fresh member. That guard exists for the
extended-class set-difference operator `-[…]`, but `scan_char_class` is dispatched ONLY for NORMAL classes
(`find_invalid_char_class_construct:345` gates on `!is_extended_class_start`), where there is NO
set-difference operator — so `atom-[…` is ALWAYS a range whose right endpoint begins at `[` (a posix/
collating token ⇒ nonliteral ⇒ err 150; else a literal `[`=91 ⇒ ascending accept `[!-[]` / descending
err 108 `[a-[b]]`). The grammar mirrors the miss (bare mid-class `-` before `[` parses as a literal
member). `[!-[]` masks the bug (both accept, same verdict). This is a genuine RELEASED-parser
accepts-invalid gap (a `.4.11`-style divergence, ledger `REGEX-00xx` candidate — formalize in the BUILD).

**Reframed BUILD decomposition (three sub-slices; fix hierarchy [[feedback_no_workarounds_fix_hierarchy]]).**
1. `.4.5.a` — the `-[` accepts-invalid fix (NEW divergence; fixes BOTH the grammar range rule AND retires
   the mis-applied validator guard). Structural. Land first (a real correctness gap, and cheapest).
2. `.4.5.b` — migrate non-`[` NONLITERAL-endpoint reject into the grammar (grammar must REJECT `\d-x`
   which it currently splits into members — the hard PEG-ordering: a mid-class `-` after a nonliteral atom
   before a rangeable atom must fail, without breaking the `[a-]`/`[-a]`/`[\d-]` literal-dash carve-outs).
3. `.4.5.c` — migrate non-`[` DESCENDING reject into the grammar. Needs the pre-authorized `codepoint`-
   coercion WIDENING of the `value_compare` primitive (decode `\x{}`/`\NNN`/`\cX`/`\a`/`\e`/char to a
   Unicode scalar, then `le`) — the engine tier, done with fullest care ([[feedback_correctness_before_speed]]).
   Only after `.4.5.b`+`.4.5.c` land can the `find_invalid_char_class_construct` range checks be deleted.

Unicode-only note ([[feedback_rgx_unicode_only_8bit_test_divergence]]): `[\x{100}-z]` etc. tested with
`utf` for the RGX code-point-faithful reading; the local `pcre2test` is 8-bit — width-only negatives stay
consumer-owned. No code/grammar change this slice (investigation + reframe only).

### REGEX-PCRE2-FIDELITY.4.5.a — the `-[` / `-||` accepts-invalid class-range fix (`PGEN-REGEX-PCRE2-0031`, session #78)

**BUILD-time refinement of the investigation's root cause (tools-first, AST-dump-proven).** The `.4.5`
INVESTIGATION note said the grammar "mirrors the miss (bare mid-class `-` before `[` parses as a literal
member)". `--parse-dump-ast-pretty` DISPROVED that: the grammar ALREADY forms a `class_range` for every
`-[` case — `[a-[b]]` → `{class_range, start:"a", end:"["}`, `[!-[]` → `start:"!", end:"["`,
`[x-[:alpha:]]` → `start:"x", end:"["` (the `[` is a `class_safe_special` literal `0x5B`; the trailing
`:alpha:]` are separate literal members). So the divergence is **ENTIRELY the out-of-band validator**, not
the grammar. The grammar's `@validate: ord($1) <= ord($5)` on `class_range` is not parse-gating (proven:
`[a-[b]]` = `a`(97) > `[`(91) accepts), so the class-range descending/nonliteral reject is validator-owned
for ALL cases — `.4.5.a` corrects that validator, keeping the family uniformly validator-owned until the
wholesale grammar migration in `.4.5.b`/`.4.5.c`.

**🔎 ROOT CAUSE (WHY + WHERE).** `scan_char_class` (`regex_compile_validation.rs`) has two range-detection
branches (the `previous_atom` branch + the after-`left_atom` branch). Both gated range detection on
`!dash_starts_alt_extended_class_operator(bytes, dash)`, which returns true when the char after `-` is `[`
or `||` — a guard for PCRE2's ALTERNATE extended-class syntax `(?[...])`. But `scan_char_class` is
dispatched ONLY for NORMAL classes (`find_invalid_char_class_construct` gates `b'[' if !is_extended_class_start`,
and `is_extended_class_start` = preceded by `(?`), where `-[` / `-||` is ALWAYS a range. So the guard was
UNCONDITIONALLY mis-applied: it made the validator treat `-` as a literal and skip the range check, so
every `-[` / `-||` range was accepts-invalid. Additionally `read_class_atom` classifies any bare `[` as
`Literal(0x5B)` — it did not recognize a `[:..:]` / `[...]` / `[=..=]` bracket token as a NON-LITERAL
range endpoint.

**Extended oracle matrix (`pcre2test` 10.47, the acceptance spec — the frozen `.4.5` matrix PLUS the
ascending-left nonliteral + `-||` + `\d-[` variants the BUILD surfaced).**
- err 150 (nonliteral endpoint, REGARDLESS of order): `[x-[:alpha:]]` `[a-[:digit:]]` `[a-[.-.]]`
  `[!-[:alpha:]]` `[!-[.a.]]` `[!-[=a=]]` `[a-[=a=]]` `[\d-[z]]` `[\d-||z]` `[\w-[a]]` (a nonliteral
  LEFT or a bracket-token RIGHT ⇒ invalid range).
- err 108 (literal descending): `[a-[b]]` `[z-[a]]` `[a-[]` `[a-[` `[~-||]` `[}-||]` (`[`=0x5B / `|`=0x7C
  literal endpoint, left > right).
- ACCEPT (ascending literal `-[`/`-||` + literal-dash carve-outs): `[!-[]` (the MASKING case: `!`(33) <
  `[`(91)) `[+-[]` `[Z-[]` `[[-a]` `[--[]` `[a-||b]` `[|-||]` `[a-]` `[-a]` `[--/]` `[!--/]`.

**FIX (validator tier — corrects an existing mis-scoped check; fix-hierarchy justification).** The whole
class-range validity family (`.4.5.b` non-`[` nonliteral, `.4.5.c` descending) is validator-owned, its
grammar migration deliberately deferred because it needs the hard PEG-ordering (`.4.5.b`) + the
`value_compare` codepoint-coercion WIDENING (`.4.5.c`) primitives. `.4.5.a` is the cheap structural
correctness fix sequenced first (per the investigation): (1) remove `!dash_starts_alt_extended_class_operator(...)`
from BOTH range branches and delete the now-unused function; (2) add `scan_class_bracket_token` (recognizes
`[:..:]`/`[...]`/`[=..=]` by scanning to the first `:]`/`.]`/`=]`) and check it FIRST in
`read_substantive_class_atom` (the range right-endpoint reader, used only at the 2 range branches) so a
bracket-token right endpoint classifies `NonLiteral` → err 150. A bare `[` still reads `Literal(0x5B)` and
orders normally. No grammar / codegen / generated-parser change ⇒ the released parser is byte-identical
except for the validator; cert rule-count, ast_shape inventory, and duality signatures are unchanged.

**Behavior change (NOT a neutral migration — unlike `.4.4`/`.4.6`).** This flips real accepts-invalid inputs
to reject (the released parser+validator BOTH accepted them before). `[!-[]` and the ascending/carve-out
controls stay ACCEPT. A stale test `allows_alt_extended_class_dash_operators_after_shorthand_escape`
(`[\d-[z]]`/`[\d-||z]` "should not be treated as a range", added way back at `8ed45af9` regex `1.1.27`) had
LOCKED IN the bug — `pcre2test` 10.47 rejects both err 150 — so it was DELETED and the cases re-pinned as
rejects.

**🔎 NEW divergence surfaced (out of `.4.5.a` scope, tracked as `.4.12`).** STANDALONE collating `[[.a.]]`
and equivalence `[[=a=]]` tokens (used as plain class MEMBERS, not range endpoints) → `pcre2test` 10.47
err 113 "POSIX collating elements are not supported"; the released parser ACCEPTS both. Distinct class
(err 113 vs the range err 150/108); needs its own recognizer. `.4.5.a` deliberately did not fix it
(surgical one-defect scope).

#### `.4.5.a` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — released `parseability_probe --parse regex --profile pcre2` (11:22 `1.1.94`
  build): `[a-[b]]` `[z-[a]]` `[x-[:alpha:]]` `[a-[:digit:]]` `[a-[.-.]]` `[!-[:alpha:]]` `[!-[.a.]]`
  `[!-[=a=]]` `[\d-[z]]` `[\d-||z]` `[~-||]` `[}-||]` all "parse_full passed" (grammar AND validator ACCEPT)
  where `pcre2test` 10.47 `/PATTERN/utf` rejects them (err 150 nonliteral / err 108 descending) ⇒ a genuine
  released-parser accepts-invalid. `[a-[` already rejected (unterminated-class, same verdict). `[!-[]`
  (masking case) accepts on both.
- [x] **ROOT CAUSE (WHY + WHERE)** — `regex_compile_validation.rs::scan_char_class` two range branches gated
  on `!dash_starts_alt_extended_class_operator(bytes, dash)` (returns true on `-[`/`-||`), a guard for the
  ALTERNATE extended-class syntax `(?[...])`; but `scan_char_class` runs ONLY on NORMAL classes
  (`find_invalid_char_class_construct` gates `!is_extended_class_start`), so it was unconditionally mis-scoped.
  `read_class_atom` also classified any bare `[` as `Literal(0x5B)`, never recognizing a `[:..:]`/`[...]`/`[=..=]`
  token as a NON-LITERAL endpoint. `--parse-dump-ast-pretty` DISPROVED the investigation's "grammar splits `-`
  into a literal member" note — the grammar forms `class_range` correctly; the divergence is ENTIRELY the validator.
- [x] **FIX** — VALIDATOR tier (fix-hierarchy: corrects an existing mis-scoped check; the class-range validity
  FAMILY stays validator-owned pending the deferred `.4.5.b`/`.4.5.c` grammar migration, which need
  PEG-ordering + `value_compare` codepoint-widening — `.4.5.a` is the cheap structural fix sequenced first).
  Removed `!dash_starts_alt_extended_class_operator(...)` from both range branches + deleted the function;
  added `scan_class_bracket_token` (recognizes `[:..:]`/`[...]`/`[=..=]` by scanning to the first
  `:]`/`.]`/`=]`) checked first in `read_substantive_class_atom` → a bracket-token right endpoint classifies
  NON-LITERAL. A bare `[` still reads `Literal(0x5B)`. NO grammar/codegen/generated-parser change.
- [x] **ADDRESSED (verified)** — every frozen+extended-matrix cell flips to the `pcre2test` 10.47 verdict:
  the 15 accepts-invalid now REJECT (`E_PARSE_FAILURE`), the 11 controls (`[!-[]` `[+-[]` `[Z-[]` `[[-a]`
  `[--[]` `[a-||b]` `[|-||]` `[a-]` `[-a]` `[--/]` `[a-z]`) stay ACCEPT. New pins green:
  `regex_class_range_bracket_endpoint_rejects_pcre2_faithfully` (13 reject + 10 accept + 3 relaxed) +
  validator unit test `rejects_bracket_token_class_range_endpoints`. The stale
  `allows_alt_extended_class_dash_operators_after_shorthand_escape` (from `1.1.27`) DELETED — it had locked
  in the bug.
- [x] **NO REGRESSION** — `regex_pcre2_compile_oracle_gate` NET IMPROVEMENT, true-measured `2189/1867/274/48`
  (was `2189/1858/285/46`): ~11 DEFAULT-mode `-[`/`-[.`/`-[=` accepts-invalid corpus cells now correctly
  reject (false_accept 285→274), false-reject 46→48 for the 2 `alt_extended_class`-modifier cells
  `[\d-[z]]`/`[\d-||z]` (PCRE2_ALT_EXTENDED_CLASS — a NON-default mode PGEN does not model; same documented
  divergence class as `[A--B]`); env baseline v11→v12. regex cert-coverage `239/239 UNKNOWN=0
  fully_certified=true spf=0` at seeds 0/7/42 (UNCHANGED); `--lint-grammar` 0 errors (239 rules);
  `duality_hunt_gate` 9 lanes NO new/vanished signature (validator-only); `parse_harness_equivalence_gate`
  regex byte-identical; `ast_shape_contract` inventory 221 UNCHANGED; dual `--lib` suite green (my 2 pins
  pass; only the 2 version-drift gates flipped, satisfied by the `REGEX-0105` ledger row). cert rule-count,
  ast_shape, and duality all unchanged because there is NO grammar/generated change.
- [x] **LOCKSTEP** — `regex_compile_validation.rs` (fix + test); `parser_registry.rs` pin; `embedding_api.rs`
  consts `1.1.95`/`1.1.97`; `regex_parser_integration_contract_v1.json`; `regex_pcre2_compile_oracle_lightweight_v0.env`
  (v12, ratchet 48); ledger `REGEX-0105`; contract `1.1.95`/`1.1.97` Highlights + Identity; regex book
  `compile-contract-validator.md` + `changelog-index.md` + tracked HTML; top book `parser-families.md`;
  `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`;
  the new `.4.12` leaf (standalone collating/equivalence divergence).

### REGEX-PCRE2-FIDELITY.4.5.a.1 — the `\v` / `\V` accepts-invalid class-range fix (`PGEN-REGEX-PCRE2-0032`, session #79)

**Surfaced by the `.4.5.b` tools-first investigation (per [[feedback_be_alert_root_cause_fishy_immediately]]).** While mapping
the COMPLETE nonliteral-endpoint set for the planned `.4.5.b` grammar migration, the oracle sweep (`pcre2test`
10.47, `[\L-~]` for every candidate escape letter) found the nonliteral class-escape set is
`\d \D \h \H \s \S \v \V \w \W` + `\p{}` `\P{}` — but the released parser handled only `\d \D \h \H \s \S \w \W \p \P`
correctly. `\v`/`\V` (the VERTICAL-whitespace shorthands — the analogs of `\h`/`\H`) were treated as LITERAL
range endpoints, so `[\v-x]`, `[\V-x]`, `[a-\v]` were ACCEPTED where PCRE2 rejects them err 150. A genuine
released-parser accepts-invalid gap (not a documented divergence — ledger `REGEX-0106`).

**🔎 ROOT CAUSE (WHY + WHERE) — a two-halved bug, tool-backed.**
- **Validator omission** (`regex_compile_validation.rs:648-654`). `is_nonliteral_class_escape` enumerates
  `matches!(next, b'd'|b'D'|b'h'|b'H'|b's'|b'S'|b'w'|b'W') || matches!(next, b'p'|b'P') && …` — it MISSES `v`/`V`.
  So a `\v`/`\V` range endpoint falls through to `class_escape_literal_codepoint` (`:635` `_ => next as u32`),
  decoding `\v`→`118`, `\V`→`86` (literal). `[\v-x]` = `118..120` ascending → ACCEPT; `[\V-x]` = `86..120` →
  ACCEPT; `[a-\v]` = `97..118` → ACCEPT. (`[a-\V]` = `97..86` descending → err 108 reject — the released reject
  was RIGHT verdict, WRONG reason.)
- **Grammar mis-classification** (`grammars/regex.ebnf:878-879`). `v`/`V` were in
  `class_range_literal_escape_letter_strict`, so `\v`/`\V` form a `class_range` endpoint (via
  `class_range_escape` → `class_range_simple_escape`). This both feeds the validator's mis-read AND lets the
  store-aware generator EMIT `\v`-ranges. (The already-correct `\h`/`\H` are NOT in this set — they are members
  only, via `class_simple_escape` — which is why they are handled right.) `--parse-dump-ast` on `[\v-x]` was
  blocked by the validator; the classification was read directly from the two rule sets + the oracle.

**Frozen oracle matrix (`pcre2test` 10.47, `/PATTERN/utf`, the acceptance spec).**
- err 150 (nonliteral `\v`/`\V` endpoint): `[\v-x]` `[\V-x]` `[a-\v]` `[a-\V]` `[\v-\v]` `[\V-\v]` `[\d-\v]`
  `[\v-\d]` `[\v-\x7f]` (a `\v`/`\V` on EITHER side ⇒ invalid range).
- ACCEPT (must stay): `[\v]` `[\V]` `[a\vb]` (valid MEMBERS — vertical-whitespace class); `[\x0b-\x0c]`
  `[\013-\014]` (codepoint 11-12 via HEX/OCTAL = LITERAL endpoints ⇒ valid range — the fix must NOT touch
  the hex/octal path, only the range-LETTER path); `[\h-x]` `[\d-x]` stay REJECT (unchanged).

**FIX (grammar + validator tier — makes `\v`/`\V` byte-identical in structure to the already-correct `\h`/`\H`;
fix-hierarchy justification).** The class-range validity FAMILY stays validator-owned pending the deferred
`.4.5.b`/`.4.5.c` grammar migration; `\v`/`\V` are corrected to MATCH the family's already-correct members:
(1) GRAMMAR — drop `'V'` (`:878`) and `'v'` (`:879`) from `class_range_literal_escape_letter_strict` so `\v`/`\V`
are no longer range endpoints (identical to `\h`/`\H`); the member path (`class_simple_escape`, `v`/`V` unguarded)
is untouched so `[\v]`/`[\V]` stay valid, and the generator can no longer emit `\v`-ranges (duality-safe — see
NO REGRESSION); (2) VALIDATOR — add `b'v'|b'V'` to `is_nonliteral_class_escape` so a `\v`/`\V` range endpoint
classifies `NonLiteral` → err 150. No change to hex/octal/control (`\x0b`/`\013` stay literal, valid). The
relaxed profile is unaffected (`v`/`V` were never in `class_range_literal_escape_letter_relaxed`; the validator
rejects nonliteral ranges in BOTH profiles, as it already does for `\h`/`\d`).

**Behavior change (NOT a neutral migration).** Flips `[\v-x]` `[\V-x]` `[a-\v]` from accepts-invalid to reject.
`[a-\V]` stays reject (verdict unchanged; now err 150 nonliteral not err 108 descending). Members + hex/octal
ranges + all other cells stay byte-identical.

**Why this is `.4.5.a.1`, not folded into `.4.5.b` (scope decision).** `.4.5.b` is the (harder) validator→grammar
MIGRATION of the whole nonliteral family via a negative-lookahead PEG. `\v`/`\V` is a CORRECTNESS bug (accepts-invalid)
in the SAME family. Per correctness-before-migration ([[feedback_correctness_before_speed]]) and one-defect-per-commit,
it lands FIRST as a surgical `.4.5.a`-style fix (making an inconsistent case consistent with `\h`/`\H`), which also
DE-RISKS `.4.5.b` — the migration now covers a uniformly-correct nonliteral set. A validator-only fix was rejected:
it would leave the generator emitting `\v`-ranges (grammar still forms them) that the corrected validator rejects →
a NEW duality break; the grammar half (stop generation) is required for duality-safety.

#### `.4.5.a.1` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — released `parseability_probe --parse regex --profile pcre2` (11:22 `1.1.95` build):
  `[\v-x]` `[\V-x]` `[a-\v]` all "parse_full passed" (grammar AND validator ACCEPT) where `pcre2test` 10.47
  `/PATTERN/utf` rejects them err 150 "invalid range in character class" ⇒ a genuine released-parser
  accepts-invalid. `[\h-x]`/`[\d-x]` already REJECT (the correct sibling behavior); `[\v]`/`[\V]` members
  ACCEPT (must stay). Confirmed on `--profile relaxed` too (`[\v-x]`/`[\V-x]` ACCEPT, where `[\h-x]`/`[\d-x]`
  already REJECT — the validator's nonliteral check is not a relaxed opt-out).
- [x] **ROOT CAUSE (WHY + WHERE)** — two-halved: (validator) `regex_compile_validation.rs:652`
  `is_nonliteral_class_escape` omits `v`/`V` from the nonliteral shorthand set, so `\v`/`\V` decode to literal
  `118`/`86` in `class_escape_literal_codepoint` (`:635`); (grammar) `regex.ebnf:878-879`
  `class_range_literal_escape_letter_strict` includes `V`/`v`, so `\v`/`\V` form a `class_range` endpoint AND
  the generator can emit `\v`-ranges. Oracle sweep `[\L-~]` over the range-letter set isolated `\v`/`\V` (err 150)
  from the distinct `.3.11`-owned invalid-escape letters (`\I \J \M \O \T \Y …`, err 107, invalid EVERYWHERE).
- [x] **FIX** — GRAMMAR + VALIDATOR tier (make `\v`/`\V` consistent with `\h`/`\H`): drop `'V'`/`'v'` from
  `class_range_literal_escape_letter_strict`; add `b'v'|b'V'` to `is_nonliteral_class_escape`. Member path and
  hex/octal/control decode untouched. No new rule / no new primitive.
- [x] **ADDRESSED (verified)** — every matrix cell flips to the `pcre2test` 10.47 verdict: the 3 accepts-invalid
  `[\v-x]` `[\V-x]` `[a-\v]` now REJECT (`E_PARSE_FAILURE` from the validator's err-150 path); `[a-\V]` stays
  REJECT; the members `[\v]` `[\V]` `[a\vb]` and the hex/octal ranges `[\x0b-\x0c]` `[\013-\014]` stay ACCEPT;
  `[\h-x]`/`[\d-x]` unchanged. New validator unit pin `rejects_vertical_whitespace_shorthand_class_range_endpoints`.
- [x] **NO REGRESSION** — `regex_pcre2_compile_oracle_gate` NET IMPROVEMENT (false_accept drops by the
  default-mode `\v`/`\V` accepts-invalid corpus cells; env baseline re-pinned). regex cert-coverage
  `239/239 UNKNOWN=0 fully_certified=true spf=0` at seeds 0/7/42 (UNCHANGED — the rule count and reachability
  are unaffected; `class_range_literal_escape_letter_strict` still witnessed via its remaining terminals);
  `--lint-grammar` 0 errors (239 rules); `duality_hunt_gate` 9 lanes NO new/vanished signature (the generator
  no longer emits `\v`-ranges — the range endpoint was removed — so it now shares `\h`/`\H`'s generation profile,
  and the oracle verdict on `[\v-x]` was already reject before this change surfaced it); `parse_harness_equivalence_gate`
  regex byte-identical (interpreter tracks the regenerated grammar); `ast_shape_contract` inventory 221 UNCHANGED
  (no `\v`/`\V` range samples pinned); dual `--lib` suite green (new pin passes; the 2 version-drift gates
  satisfied by the `REGEX-0106` ledger row).
- [x] **LOCKSTEP** — `grammars/regex.ebnf` (range-letter set); `regex_compile_validation.rs` (fix + test);
  regenerated `generated/regex_parser.rs`; `parser_registry.rs` version pin; `embedding_api.rs` consts
  `1.1.96`/`1.1.98`; `regex_parser_integration_contract_v1.json`; `regex_pcre2_compile_oracle_lightweight_v0.env`
  (re-baseline); ledger `REGEX-0106`; contract `1.1.96`/`1.1.98` Highlights + Identity; regex book
  `compile-contract-validator.md` + `changelog-index.md` + tracked HTML; top book `parser-families.md`;
  `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.5.b — non-`[` NONLITERAL class-range reject is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0033`, session #80)

**Tools-first root cause (grammar-only via the certified interpreter).** The `.4.5` investigation established
that a range with a nonliteral shorthand/property endpoint (`[\d-x]`, `[a-\d]`, …) is grammar-ACCEPT /
validator-REJECT. This slice PROVED it decisively with the interpreter (`interpret_parse`, which runs the
grammar WITHOUT `validate_regex_compile_contract`): all 23 nonliteral-endpoint cells `accepted=true` (the
grammar splits `[\d-x]` into 3 members `\d`,`-`,`x`, because `class_atom = quoted_class_range_atom |
class_range_escape | class_literal` excludes the shorthand escapes — `\d` isn't in `class_range_escape`'s
letter set — and the property escapes — `property_escape` isn't in `class_range_escape_unit` — so
`class_range` never forms and the mid-class `-` falls through to a literal member). `pcre2test` 10.47
`/…/utf` = err 150 for all 23 (frozen oracle). The reject lived only in `find_invalid_char_class_construct`.

**Fix (grammar tier — no engine, `feedback_no_workarounds_fix_hierarchy` tier 1).** A zero-width negative
lookahead `!invalid_class_range` on the three class-item positions (`class_item`, `class_item_visible`,
`class_item_visible_nocaret`), each delegating to a NAMED `*_core` passthrough (`-> $2`). `invalid_class_range`
= two shapes: `class_range_nonliteral_atom zw* "-" zw* ( class_range_nonliteral_atom | class_atom )` (nonliteral
LEFT) and `class_atom zw* "-" zw* class_range_nonliteral_atom` (literal-LEFT/nonliteral-RIGHT), where
`class_range_nonliteral_atom = "\\" (class_range_nonliteral_shorthand | property_escape)` and
`class_range_nonliteral_shorthand = d|D|h|H|s|S|v|V|w|W`. Shape 1's right side must be a real endpoint atom
(so `[\d-]` — dash then `]` — stays ACCEPT); the `-` is a BARE terminal (so `[\d\-x]`'s escaped dash stays a
member).

**Two engineering findings.** (1) The initial inline wiring `class_item = !invalid_class_range ( <alt> ) -> $2`
produced `<invalid_sequence_access>` for the `posix_class` branch (byte-parity pre-check caught it) — the
"inline alternation corrupts positions" hazard (`feedback_quantified_group_extraction`); fixed by the NAMED
`*_core` rule so `$2` is a single rule ref (the `.4.6` precedent). (2) `invalid_class_range` + its sub-rules
are referenced ONLY inside `!(…)` ⇒ lookahead-only / positively-unreachable ⇒ certified by PROOF
(`gather_verified_proof_covered_rules`), so cert stays `UNKNOWN=0` while total grows 239→245.

**Scope + why the validator stays.** Shorthand + property endpoints only; POSIX-left (`[[:alpha:]-z]`) and the
`-[`-right cases (`.4.5.a`, `[a-[:digit:]]`) stay validator-owned. The validator range-check is NOT deleted —
its deletion waits until the WHOLE class-range family (nonliteral + descending `.4.5.c` + the `.4.5.a`/`.4.5.a.1`
cases) is grammar-owned. So this slice is behavior-NEUTRAL at the released `--parse` surface (validator still
rejects); the effect is observable only at the grammar layer.

#### `.4.5.b` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — certified interpreter grammar-only (`interpret_parse("grammars/regex.ebnf",
  "[\\d-x]", pcre2)`) → `accepted=true` for all 23 nonliteral-endpoint cells (shorthand+property, both sides),
  where `pcre2test` 10.47 `/[\d-x]/utf` = err 150 AND the released `--parse` (grammar+validator) already
  REJECTS — a grammar-accepts-invalid single-source-of-truth hole. Pin: `rust/tests/regex_class_range_nonliteral_grammar_migration.rs` (FAILS on all 23 REJECT cases before the edit).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf::class_atom` (the range-endpoint reader) excludes the
  shorthand escapes (`\d` etc. not in `class_range_escape`'s letter set) and property escapes (`property_escape`
  not in `class_range_escape_unit`), so `class_range` never forms for a nonliteral endpoint and the item
  alternation falls through to `class_escape` (member) + a literal `-`. The err-150 reject lived out-of-band in
  `regex_compile_validation.rs::find_invalid_char_class_construct` (`ClassAtomKind::NonLiteral` endpoint).
- [x] **FIX** — grammar tier (fix-hierarchy 1, existing declarative construct — negative lookahead): new
  `!invalid_class_range` guard + `class_range_nonliteral_atom` / `class_range_nonliteral_shorthand` +
  `class_item*_core` passthroughs (`grammars/regex.ebnf`). No engine/codegen change.
- [x] **ADDRESSED (verified)** — the interpreter grammar-only test flips all 23 nonliteral-endpoint cells
  ACCEPT→REJECT and keeps all 16 carve-outs (`[a-]` `[-a]` `[\d-]` `[\d\-x]` `[\da-z]` `[-\d]` `[--/]` `[!--]`
  `[a-z]` `[\n-\r]` `[\x30-\x39]` + members) ACCEPT; 22 valid-class ASTs byte-identical interp==generated
  (`accepted_class_inputs_keep_byte_identical_ast_through_the_guard`). Released `--parse` matrix 28/28 unchanged.
- [x] **NO REGRESSION** — regex cert `total=245 proof=3 witness=242 UNKNOWN=0 fully_certified=true
  sample_parse_failures=0` at seeds 0/7/42 (239→245: +3 witnessed `*_core`, +3 lookahead-only PROOF rules);
  `--lint-grammar` 0 errors (245 rules); `regex_pcre2_compile_oracle_gate` byte-identical `2189/1867/274/48`;
  `duality_hunt_gate` 9 lanes no new/vanished; `parse_harness_equivalence_gate` regex byte-identical (certified
  11/11); `ast_shape_contract` regex inventory 221→224 aligned; `parse_harness_combinator_gate` 27/27 +
  `parse_harness_semantic_gate` 32/32 (shared engine untouched); embedding version-drift + metadata gates green
  (`1.1.97`/`1.1.99`); the other fully-certified grammars' generated parsers untouched (only regex regenerated).
- [x] **LOCKSTEP** — `grammars/regex.ebnf` (+6 rules); regenerated `generated/regex_parser.rs`; new test
  `rust/tests/regex_class_range_nonliteral_grammar_migration.rs`; `embedding_api.rs` consts `1.1.97`/`1.1.99`;
  `regex_parser_integration_contract_v1.json`; `ast_shape_contract/regex_v1.json` (221→224 re-baseline); ledger
  `REGEX-0107`; contract `1.1.97`/`1.1.99` Highlights + Identity; regex book `rules-char-class.md` +
  `changelog-index.md` + `compile-contract-validator.md` + tracked HTML; `CHANGES.md`; `DEVELOPMENT_NOTES.md`;
  `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.5.c — non-`[` DESCENDING class-range reject is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0034`, session #81)

**Tools-first root cause (grammar-only via the certified interpreter).** A `class_range` of two LITERAL
endpoints whose left code point exceeds the right (`[z-a]`, `[9-0]`, `[\x39-\x30]`, `[\x{100}-a]`) is PCRE2 err
108 "range out of order in character class" (`pcre2test` 10.47). The GRAMMAR accepted these — `class_range`
forms for any two literals and its `@validate: ord($1)<=ord($5)` is a NON-parse-gating codegen annotation
(proven `.4.5.a`), so the reject lived only in `validate_regex_compile_contract`. This is the descending-literal
sibling of the nonliteral-endpoint hole `.4.5.b`/`REGEX-0107`.

**Fix (grammar tier — consumes the RSVC.3 engine primitive, `feedback_no_workarounds_fix_hierarchy` tier 3
"new annotation" only because the general `value_compare` could not widen char-escapes to code points).** A
THIRD `invalid_class_range` alternative `descending_class_range = class_range_endpoint zw* "-" zw*
class_range_endpoint`, gated by `@predicate { name: value_compare_codepoint, args: [$1, gt, $5], phase: post }`
(`RULE-SPAN-VALUE-CONSTRAINT.3`, `PGEN-RSVC-0003`): the predicate DECODES each raw endpoint spelling to its
Unicode code point (bare char + `\xHH`/`\x{}`/`\NNN`/`\o{}`/`\cX`/named escapes) and matches iff left > right.
Because it is an alternative of the zero-width `!invalid_class_range` guard (the `.4.5.b` infrastructure), a
descending range is BLOCKED at the `class_item` level and cannot fall back to being reparsed as separate
members. `class_range_endpoint = class_range_decodable_atom -> $text` re-emits the RAW matched text so the
predicate sees uniform spellings.

**Four tools-first findings drove the final endpoint set (each an interpreter/`--parse-dump-ast`/runtime-trace
result — never eyeballed).** (1) A `le` gate directly ON `class_range` does NOT reject: the failed range branch
just backtracks and the class reparses `z`,`-`,`a` as members → the descending gate must live on the
`class_item` guard, not on `class_range`. (2) A bare positional ref to `class_atom` yields its TYPED return
(`{type:escape,…}` for escapes → `scalar_text` `None` → non-blocking → over-block ascending), so
`class_range_endpoint -> $text` returns the raw spelling. (3) an UNDECODABLE endpoint (`\Q..\E`, `\u{...}`) →
decode `None` → non-blocking → over-block (cert regression: `quoted_class_range_atom` went UNKNOWN), so the
endpoint is restricted to DECODABLE forms. (4) **a BARE WHITESPACE endpoint is the same non-blocking failure**
— caught by `regex_pcre2_compile_oracle_gate` (false_reject `48→50`): a `class_literal → whitespace` match
reaches the `post` predicate with an EMPTY raw spelling (`value_compare_codepoint("" > "!") → None` for
`[ -!]`, proven by runtime trace in EITHER endpoint slot; every non-whitespace literal and the ESCAPE spellings
`\x20`/`\t`/`\040` resolve correctly), so an ASCENDING whitespace range (`[ -!]`, `[ --]`, `[\t-a]`) was wrongly
OVER-BLOCKED. FIX: `class_range_decodable_atom` spells out the NON-WHITESPACE `class_literal` alternatives
directly (`class_range_decodable_escape | letter | digit | class_safe_special | unicode_char`), dropping the
`whitespace` branch — `descending_class_range` simply does not form for a bare-whitespace endpoint; the range is
left to the validator. The empty-`$text`-for-a-whitespace-match-in-a-`post`-predicate-arg is a GENERAL latent
pipeline finding, recorded durably (`project_dollar_text_whitespace_empty_in_predicate_arg`) for a future engine
investigation; a whitespace ESCAPE spelling stays gated.

**Scope + why the validator stays.** Non-`[` descending LITERAL ranges with a DECODABLE (bare non-whitespace +
hex/octal/control/simple-escape) endpoint only. The `-[`-right (`.4.5.a`), POSIX-left, `\Q..\E`/`\u{}`-endpoint,
and bare-whitespace-endpoint descending cases stay validator-owned, migrated by the follow-up **`.4.5.d`**,
which then DELETES the `find_invalid_char_class_construct` range-check. Behavior-NEUTRAL at the released
`--parse` surface (validator still rejects; the before→after ACCEPT→REJECT is observable only at the GRAMMAR
layer via the certified interpreter). Also surfaced (NOT fixed): a POST predicate on a TOP/ENTRY rule with a
leading literal + no `->` mis-resolves positional args (the direct-on-`class_range` attempt) — the named
guard-rule indirection sidesteps it.

#### `.4.5.c` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — certified interpreter grammar-only (`interpret_parse("grammars/regex.ebnf",
  "[z-a]", pcre2)`) → `accepted=true` for the 10 descending-literal cells (bare/hex/octal/braced), where
  `pcre2test` 10.47 `/[z-a]/utf` = err 108 AND the released `--parse` (grammar+validator) already REJECTS.
  The braced `[\x{100}-a]` is the code-point discriminator (textual `"\x{100}" < "a"` would accept). Pin:
  `rust/tests/regex_class_range_descending_grammar_migration.rs`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf::class_range` forms for two literals regardless of
  order; its `@validate: ord($1)<=ord($5)` is a non-parse-gating codegen annotation (`.4.5.a`). The err-108
  reject lived out-of-band in `regex_compile_validation.rs::find_invalid_char_class_construct` (range ordering).
- [x] **FIX** — grammar tier consuming `value_compare_codepoint` (`RULE-SPAN-VALUE-CONSTRAINT.3`): third
  `invalid_class_range` alternative `descending_class_range` + `class_range_endpoint`/`class_range_decodable_atom`/
  `class_range_decodable_escape` (`grammars/regex.ebnf`). No new engine change (the primitive landed in RSVC.3,
  commit `20bc0462`). Bare-whitespace endpoints excluded (finding 4).
- [x] **ADDRESSED (verified)** — the interpreter grammar-only test flips all 10 descending cells ACCEPT→REJECT
  and keeps the ascending/equal/carve-out controls (`[a-z]` `[a-a]` `[0-9]` `[\x30-\x39]` `[a-\x{100}]` `[a-]`
  `[-a]` `[\d-]` `[\d\-x]` `[--/]` + members) ACCEPT; ascending WHITESPACE ranges (`[ -!]` `[ --]` `[\t-a]`)
  stay ACCEPT (finding 4). Released `--parse` verdict UNCHANGED (behavior-neutral).
- [x] **NO REGRESSION** — regex cert `total=249 proof=7 witness=242 UNKNOWN=0 fully_certified=true
  sample_parse_failures=0` at seeds 0/7/42 (245→249: +4 lookahead-only PROOF rules); `--lint-grammar` 0 errors
  (249 rules); `regex_pcre2_compile_oracle_gate` byte-identical `2189/1867/274/48` (the false_reject `48→50`
  whitespace regression ROOT-CAUSED and fixed before commit); `duality_hunt_gate` 9 lanes no new/vanished;
  `parse_harness_equivalence_gate` regex byte-identical (certified 4/4 gate tests); `ast_shape_contract` regex
  inventory 224→225 aligned (+1 `class_range_endpoint` `-> $text`); `parse_harness_combinator_gate` 27/27 +
  `parse_harness_semantic_gate` 33/33 (shared engine untouched); embedding version-drift + metadata gates green
  (`1.1.98`/`1.1.100`); other fully-certified grammars' generated parsers untouched (only regex regenerated).
- [x] **LOCKSTEP** — `grammars/regex.ebnf` (+4 rules, whitespace-excluded endpoint); regenerated
  `generated/regex_parser.rs`; new test `rust/tests/regex_class_range_descending_grammar_migration.rs`;
  `embedding_api.rs` consts `1.1.98`/`1.1.100`; `regex_parser_integration_contract_v1.json`;
  `ast_shape_contract/regex_v1.json` (224→225 re-baseline); ledger `REGEX-0108`; contract `1.1.98`/`1.1.100`
  Highlights + Identity; regex book `rules-char-class.md` + `changelog-index.md` + `compile-contract-validator.md`
  + tracked HTML; top book `parser-families.md`; `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`;
  `MEMORY.md`; `docs/TASK_TREE.md`; durable decision `project_dollar_text_whitespace_empty_in_predicate_arg`.

### REGEX-PCRE2-FIDELITY.4.5.d — POSIX-class nonliteral class-range endpoint is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0035`, session #82)

**Tools-first root cause (grammar-only via the certified interpreter — `zz_diag_class_range_residual`, run then
deleted).** A `class_range` whose LEFT or RIGHT endpoint is a valid POSIX class (`[[:alpha:]-z]`,
`[!-[:alpha:]]`) is PCRE2 err 150 "invalid range in character class" (`pcre2test` 10.47). A grammar-only
residual sweep over the whole `.4.5` matrix pinned the EXACT over-accept set: the DESCENDING posix-right cases
(`[x-[:alpha:]]`, `[a-[:digit:]]`, left code point > `[`=0x5B) ALREADY reject via `.4.5.c`'s
`descending_class_range` (the bracket's `[` reads as a `class_safe_special` literal 0x5B, so `x-[` is a
descending literal range), so the genuine grammar-over-accept residual is only the ASCENDING posix-right
(`[!-[:alpha:]]`, `!`=33 < `[`=91 → not descending) and the posix-LEFT (`[[:alpha:]-z]`). The grammar accepted
these by forming an ascending `!-[` `class_range` and reading the trailing `:alpha:]` as separate literal
members, so the err-150 reject lived only in `validate_regex_compile_contract`.

**Fix (grammar tier — the existing `.4.5.b` `!invalid_class_range` lookahead, `feedback_no_workarounds_fix_hierarchy`
tier 1).** Two new `invalid_class_range` alternatives referencing the EXISTING positively-reachable `posix_class`
rule: `posix_class zw* "-" zw* class_atom` (posix LEFT) and `class_atom zw* "-" zw* posix_class` (posix RIGHT).
Because `posix_class` is already positively entered (the first `class_item_core` alternative), no new
lookahead-only rule is created — cert `total` stays 249 (unlike `.4.5.b`/`.4.5.c`, which added rules). The
`class_atom`-after-`-` requirement (the `.4.5.b` shape-design) preserves the trailing-dash carve-out:
`[[:alpha:]-]` (posix then end-of-class dash) has no atom after `-`, so the alternative does not match → ACCEPT,
exactly like PCRE2. One EBNF hazard re-confirmed the hard way: a comment line inserted BETWEEN `|` alternatives
TERMINATES the rule in the frontend (the two new branches were silently dropped — grammar-only verdict
unchanged until the comment was moved ABOVE the rule and the alternatives made contiguous). Recorded on the rule
and in [[feedback_ebnf_meta_grammar_lockstep]]-adjacent notes.

**🔎 NOT fully behavior-neutral — a validator accepts-invalid HOLE surfaced + closed (tools-first, second
diagnostic `zz_diag_posix_validator`).** The `regex_parser_integration_contract` success-sample gate FLIPPED on
`[[:digit:]-   ]` (a declared-success sample). Root cause (a validator/grammar/pcre2 three-way diagnostic, run
then deleted): the released parser (grammar + validator) had ACCEPTED `[[:digit:]-   ]`, because the validator's
`dash_is_trailing_literal` (`regex_compile_validation.rs:707`) skips SPACE/TAB (and `\Q\E`/`\E` zero-width) after
the dash and returns "trailing literal dash" if it then hits `]` — but it applies that skip even when the range's
LEFT endpoint is a NonLiteral POSIX class, so `[:digit:]-<whitespace>]` skipped the NonLiteral-range reject →
accepts-invalid. `pcre2test` 10.47 rejects `[[:digit:]-   ]`/`[[:alpha:]- ]`/`[[:digit:]-\t]` err 150. So for
this **flip subset** (posix-LEFT range, dash followed only by whitespace/zero-width before `]`) the grammar
migration flips the released `--parse` verdict **ACCEPT→REJECT**, PCRE2-convergently — a genuine correctness fix,
NOT a neutral migration. It is PERFECTLY PCRE2-convergent (verified string-by-string against `pcre2test`): the
`\Q\E`-only-trailing carve-out `[[:alpha:]-\Q\E]` stays ACCEPT in both PCRE2 and the grammar (no over-reject).
The oracle gate stayed byte-identical `2189/1867/274/48` because the flip cells are NOT in the corpus — the
CONTRACT MANIFEST (a different surface) caught it. One contract success sample (`[[:digit:]-   ]`) moved to
failure. For every OTHER posix-endpoint case the validator ALREADY rejected, so those stay behavior-neutral.

**Scope + why the validator stays.** VALID-POSIX-name endpoints only. The remaining class-range residuals stay
validator-owned: the **collating/equivalence** bracket-tokens (`[!-[.a.]]`, `[!-[=a=]]` — no grammar recognizer
yet; joins the `.4.12` collating/equivalence family) and the **blocked descending** endpoints (`\Q..\E`/`\u{}`
whose `$text` decodes `None`, and bare-whitespace whose `$text` is empty —
[[project_dollar_text_whitespace_empty_in_predicate_arg]]). The `find_invalid_char_class_construct` range-check
DELETION waits until ALL of these land (and until the `dash_is_trailing_literal` whitespace-skip hole above is
also resolved on the validator side, or the whole range-check is deleted with the grammar owning it).

#### `.4.5.d` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — grammar-only interpreter (`interpret_parse("grammars/regex.ebnf", "[!-[:alpha:]]",
  pcre2)`) → `accepted=true` for the ascending posix-right (`[!-[:alpha:]]`) and posix-left (`[[:alpha:]-z]`)
  cells, where `pcre2test` 10.47 = err 150 AND the released `--parse` (grammar+validator) already REJECTS — a
  grammar-accepts-invalid single-source-of-truth hole. Pin: `rust/tests/regex_class_range_posix_grammar_migration.rs`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf::class_atom` reads the bracket's `[` as a
  `class_safe_special` literal 0x5B, so an ASCENDING `!-[` `class_range` forms and `:alpha:]` fall through to
  literal members; `class_range`'s `@validate: ord($1)<=ord($5)` is a non-parse-gating codegen annotation
  (`.4.5.a`). The err-150 reject lived out-of-band in `regex_compile_validation.rs::find_invalid_char_class_construct`
  (`ClassAtomKind::NonLiteral` posix endpoint). Descending posix-right was already owned by `.4.5.c`.
- [x] **FIX** — grammar tier (fix-hierarchy 1, existing negative-lookahead construct): two `invalid_class_range`
  alternatives `posix_class zw* "-" zw* class_atom` / `class_atom zw* "-" zw* posix_class` referencing the
  existing `posix_class` rule. No new rule, no engine/codegen change.
- [x] **ADDRESSED (verified)** — the interpreter grammar-only test flips the posix-endpoint cells
  (`[!-[:alpha:]]` `[[:alpha:]-z]` `[[:alpha:]-a]` `[[:digit:]-9]` `[[:^alpha:]-z]` `[[:alpha:]-[:digit:]]`
  `[a-[:alpha:]]` + the whitespace flip subset `[[:digit:]-   ]` `[[:alpha:]- ]` `[[:digit:]-\t]`) grammar
  ACCEPT→REJECT, keeps the `.4.5.c` descending posix-right (`[x-[:alpha:]]` `[a-[:digit:]]`) REJECT (regression
  pin), and keeps every carve-out ACCEPT (`[[:alpha:]-]` `[[:alpha:]-\Q\E]` `[[:alpha:]a]` `[a[:alpha:]]`
  `[a-z[:digit:]]` `[[:alpha:][:digit:]]` `[!-[]` `[a-z]` `[ -!]`) — every string verified against `pcre2test`
  10.47. Released `--parse` verdict is UNCHANGED for the neutral majority (validator already rejected) but FLIPS
  ACCEPT→REJECT for the whitespace subset (`[[:digit:]-   ]` family) — PCRE2-convergent (the validator's
  `dash_is_trailing_literal` accepts-invalid hole); one contract success sample moved to failure.
- [x] **NO REGRESSION** — regex cert `total=249 proof=7 witness=242 UNKNOWN=0 fully_certified=true
  sample_parse_failures=0` at seeds 0/7/42 (UNCHANGED — no new rules); `--lint-grammar` 0 errors (249 rules);
  `regex_pcre2_compile_oracle_gate` byte-identical `2189/1867/274/48` (gate probe recompiled fresh with the new
  grammar); `duality_hunt_gate` 9 lanes no new/vanished; `parse_harness_equivalence_gate` regex byte-identical;
  `ast_shape_contract` regex inventory 225 aligned (no new `->` shape — `invalid_class_range` is lookahead-only);
  `parse_harness_combinator_gate` 2/2 + `parse_harness_semantic_gate` 33/33 (shared engine untouched);
  embedding version-drift + metadata gates green (`1.1.99`/`1.1.101`; success/failure sample counts re-pinned
  93/25 → **92/26** for the moved sample); the 18 regex integration-contract lib tests green; other
  fully-certified grammars' generated parsers untouched (only regex regenerated). NOTE the released-verdict FLIP
  for the `[[:digit:]-   ]` whitespace subset is a PCRE2-CONVERGENT correctness improvement (not a regression),
  corpus-invisible, caught by the contract manifest.
- [x] **LOCKSTEP** — `grammars/regex.ebnf` (+2 alternatives on `invalid_class_range`, no new rule); regenerated
  `generated/regex_parser.rs`; new test `rust/tests/regex_class_range_posix_grammar_migration.rs` (incl. the flip
  subset + `\Q\E` carve-out, all pcre2test-verified); `embedding_api.rs` consts `1.1.99`/`1.1.101` + the metadata
  test (sample counts 92/26, moved-sample name assertion); `regex_parser_integration_contract_v1.json` (sample
  `[[:digit:]-   ]` moved success→failure as
  `posix_class_range_left_endpoint_dash_whitespace_rejects_pcre2_faithfully`, version fields
  `1.1.99`/`1.1.101`); ledger `REGEX-0109`; contract `1.1.99`/`1.1.101` Highlights + Identity; regex book
  `rules-char-class.md` + `changelog-index.md` + `compile-contract-validator.md` + tracked HTML; `CHANGES.md`;
  `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`. (ast_shape manifest
  UNCHANGED — no new shape.)

### REGEX-PCRE2-FIDELITY.4.12 — collating-element / equivalence-class bracket-token is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0037`, session #83)

**Tools-first root cause (grammar-only via the certified interpreter — reproduced by the permanent test
`rust/tests/regex_class_bracket_token_grammar_migration.rs`, run against the pre-fix grammar).** A POSIX
collating-element `[.….]` or equivalence-class `[=…=]` bracket-token in a character class is REJECTED by
`pcre2test` 10.47 — err 113 "POSIX collating elements are not supported" as a standalone / member / range-LEFT
token, and err 150 "invalid range in character class" as a range-RIGHT endpoint (the `-` triggers the range
error first). The released parser ACCEPTED all of these: `grammars/regex.ebnf`'s `class_literal` reads a class
`[` as a `class_safe_special` literal 0x5B, so the surrounding `.`/`a`/`=` fell through to separate literal
members and neither the grammar nor the out-of-band `validate_regex_compile_contract` ever recognised the token
(a genuine released-parser accepts-invalid gap — NOT a validator→grammar migration; ledger `REGEX-0110`). The
pre-fix interpreter run flipped 21 tokens grammar-ACCEPT; the 3 DESCENDING range-right cells
(`[a-[.a.]]` `[z-[.a.]]` `[a-[=a=]]`) already rejected via `.4.5.c`'s `descending_class_range` (regression pins).

**Tokenization is PCRE2-EXACT — every case oracle-verified against `pcre2test` 10.47 directly (NOT task-note
annotations; the [[feedback_report_expected_verify_against_oracle]] discipline).** The `0036` scoping had only
captured the range-endpoint err codes; the live oracle surfaced three subtleties it missed: (1) the opener `[`
can be the CLASS-OPENING bracket itself, not only a member `[` — `[.a.]` (single leading bracket) is err 113;
(2) an opener is formed ONLY when `.`/`=` IMMEDIATELY follows `[` — a `^` negation or an invisible `\E`/`\Q\E`
between breaks it (`[^.a.]`, `[\E.a.]` ACCEPT); (3) the content scan is escape-aware and stops at an UNESCAPED
`]` (the class close) — `[.].]` ACCEPT (class `[.]` closes at the first `]`, then `.]` are body literals),
`[.\].]` REJECT (the escaped `\]` is crossed as content, the `.]` terminator found), and `\` escapes ONLY `]`,
not the terminator dot (`[.a\.]` REJECT — the `.]` still terminates). A lone `.`/`=` is a literal (`[.]`/`[=]`
ACCEPT); an empty token still rejects (`[..]` err 113).

**Fix (grammar tier — a new `class_bracket_token` recognizer + three lookahead guards, `feedback_no_workarounds_fix_hierarchy`
tier 1).** `class_bracket_token = "[" class_bracket_token_tail`; `class_bracket_token_tail = "." ( "\\" "]" |
!".]" !"]" builtin_any_char )* ".]" | "=" ( "\\" "]" | !"=]" !"]" builtin_any_char )* "=]"`. Referenced ONLY
inside `!(…)` lookaheads (and inside the already-lookahead-only `invalid_class_range`), so both rules are
lookahead-only / positively-unreachable → certified by PROOF (cert `total` 249→251, proof 7→9). Three guard
sites block the shape wherever a class `[` reads as a literal: (1) the MEMBER guard `!class_bracket_token` on
`class_member_literal` / `class_member_literal_nocaret` (`-> $2`→`-> $3` for the inserted lookahead; mirrors the
`.4.6` `[:name:]` posix idiom); (2) the class-OPEN guard `!class_bracket_token_tail` in `char_class`'s no-caret
alternative (`body: $2`→`body: $3`) — placed BEFORE the `class_zero_width*` prefix so it fires ONLY when `.`/`=`
is literally the first char after `[` (an invisible/`^` structurally routes the parse away, matching PCRE2);
(3) the range-RIGHT `class_atom … "-" … class_bracket_token` alternative on `invalid_class_range` (an ASCENDING
`[!-[.a.]]` (33 < 91) not caught by `.4.5.c`'s descending guard). The class-open guard sits only on the no-caret
alternative because the initial-`]` alternative (needs `]` after `[`) and the caret alternative (needs `^`) both
structurally exclude a `.`/`=`-immediate opener.

**Scope + the validator range-check deletion.** This closes the collating/equivalence half of the `.4.5.d`
deferred residual. The remaining class-range residual is the **blocked descending** endpoints (`\Q..\E`/`\u{}`
whose `$text` decodes `None`, and bare-whitespace whose `$text` is empty —
[[project_dollar_text_whitespace_empty_in_predicate_arg]]). The `find_invalid_char_class_construct` range-check
DELETION still waits until those land (and the `dash_is_trailing_literal` whitespace-skip hole is resolved), so
the validator stays wired for now — behavior-changing here only because the grammar now REJECTS the
collating/equivalence tokens the validator never recognised.

#### `.4.12` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — the permanent test `rust/tests/regex_class_bracket_token_grammar_migration.rs` run
  against the pre-fix grammar via `interpret_parse("grammars/regex.ebnf", <pat>, pcre2)`: 21 collating/equivalence
  tokens (`[.a.]` `[=a=]` `[..]` `[[.a.]]` `[a[.a.]b]` `[[.a.]-z]` `[!-[.a.]]` `[.\].]` `[.a\.]` …) `accepted=true`
  where `pcre2test` 10.47 = err 113/150; the 3 descending range-right cells already rejected via `.4.5.c`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf::class_literal` (via `class_safe_special`) reads a class
  `[` as literal 0x5B, so a `[.`/`[=` token decomposes into separate literal members and no recognizer fires;
  the err-113/150 reject existed in NEITHER the grammar NOR `validate_regex_compile_contract` (a genuine
  accepts-invalid gap, not a masked migration). Tokenization boundaries (class-open opener, `^`/invisible break,
  escape-aware `]`-stopping terminator) established string-by-string against `pcre2test` 10.47.
- [x] **FIX** — grammar tier (fix-hierarchy 1): new lookahead-only `class_bracket_token` / `class_bracket_token_tail`
  recognizer + `!class_bracket_token` member guards + `!class_bracket_token_tail` class-open guard + a
  `class_atom … "-" … class_bracket_token` `invalid_class_range` alternative. No engine/codegen change.
- [x] **ADDRESSED (verified)** — `regex_class_bracket_token_grammar_migration.rs` GREEN: all 21 tokens flip grammar
  ACCEPT→REJECT, the 3 descending controls stay REJECT (regression pins), and all 23 carve-outs stay ACCEPT
  (`[.]` `[=]` `[a.b]` `[[]` `[[.]` `[.].]` `[.a].]` `[^.a.]` `[\E.a.]` `[].a.]` `[\.a.]` `[\[.a.]` `[[:alpha:]]`
  `[a-z]` …) — every string verified against `pcre2test` 10.47. Behavior-CHANGING at the released `--parse`
  surface (accepts-invalid → PCRE2-convergent reject).
- [x] **NO REGRESSION** — regex cert `total=251 proof=9 witness=242 UNKNOWN=0 fully_certified=true
  sample_parse_failures=0` at seeds 0/7/42 (249→251: +2 lookahead-only PROOF rules, witness/UNKNOWN unchanged);
  `--lint-grammar` 0 errors (251 rules, 0 unreachable/undefined); `regex_pcre2_compile_oracle_gate` byte-identical
  `2189/1867/274/48` (collating cells corpus-invisible; probe recompiled fresh); `duality_hunt_gate` 9 lanes no
  new/vanished (generator never emits the tokens); `parse_harness_equivalence_gate` regex byte-identical (11
  certified grammars); `ast_shape_contract` 18/18 (3 inventory entries re-baselined `$2`→`$3`, count 225 —
  accepted-AST shape byte-identical); `parse_harness_combinator_gate` + `parse_harness_semantic_gate` green
  (shared engine untouched); regex integration-contract lib tests green (`metadata_is_stable` at `1.1.100`/`1.1.102`,
  sample counts UNCHANGED 92/26 — contract-sample-invisible); only regex regenerated.
- [x] **LOCKSTEP** — `grammars/regex.ebnf` (+2 rules, 3 guard sites); regenerated `generated/regex_parser.rs`;
  new test `rust/tests/regex_class_bracket_token_grammar_migration.rs`; `embedding_api.rs` consts
  `1.1.100`/`1.1.102`; `regex_v1.json` ast_shape inventory (`char_class` branch 2 + `class_member_literal`(_nocaret)
  `$2`→`$3`); ledger `REGEX-0110`; contract `1.1.100`/`1.1.102` Highlights + Identity; regex book
  `rules-char-class.md` + `changelog-index.md` + `compile-contract-validator.md` + tracked HTML; top book
  `parser-families.md`; `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`;
  `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.10 — `\K`-in-lookaround is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0038`, session #84)

**Tools-first root cause (oracle-frozen, grammar-only via the certified interpreter — reproduced by the
permanent test `rust/tests/regex_keep_out_in_lookaround_grammar_migration.rs`).** `pcre2test` 10.47 rejects
`\K` inside ANY lookaround body with err 199 "\K is not allowed in lookarounds" — every form (`(?=`/`(?!`/
`(?<=`/`(?<!`/`(?*`/`(?<*` + the alpha `(*pla:`…`(*naplb:`), INCLUDING when the `\K` sits inside a group
nested in the lookaround (`(?=a(b\Kc))`, `((?=x\Ky))`, `(?=a(?:b\Kc))`, `(?:(?=a\Kb))`, `(?=a|b\Kc)`,
`(?=(?<=x\Ky))`) — and ACCEPTS it everywhere else (`a\Kb`, `\Kword`, `(?>a\Kb)`, `(a\Kb)`, `(?:a\Kb)`,
`(?<name>a\Kb)`, and AFTER a lookaround closes: `(?=ab)\K`, `(?<=ab)\Kc`, `(*pla:ab)\K`, `a(?=b)\Kc`). Every
one of the 19 reject + 16 accept cells was verified string-by-string against `pcre2test` 10.47 (the
[[feedback_report_expected_verify_against_oracle]] discipline). The released parser already REJECTED all the
`\K`-in-lookaround forms — but via the **out-of-band validator** `find_invalid_keep_out_escape_in_lookaround`
(`regex_compile_validation.rs`), while the GRAMMAR ALONE ACCEPTED them (`keep_out`/`\K` was an ungated `anchor`
branch). A single-source-of-truth hole, so this is a **behavior-NEUTRAL validator→grammar migration** (NOT a
released-parser accepts-invalid gap): the released `--parse` accept/reject verdict is byte-identical before and
after; only the owning layer moves.

**Why the whole-active-chain scope walk (and not the innermost-only `current_scope_is` or the global
`has_fact`).** `\K`-in-lookaround is inherently CONTEXTUAL — it depends on an ENCLOSING construct that can be
several levels up (`(?=a(b\Kc))` — the `\K` is inside a capture group inside the lookaround). It is the
original `.1` table row 10 "hard one" flagged as needing a new parser-agnostic primitive. That primitive is
`not_in_scope_kind(lookaround)` (`SCOPE-CONTEXT-PREDICATE.1`, landed source-only in `PGEN-SCP-0001`): TRUE iff
NO currently-open scope — the innermost frame OR any ancestor up to root — is a `lookaround`. The innermost-only
`current_scope_is` misses the nested case; the global+monotonic `has_fact` is wrong because `close_scope` never
retracts it, so it would leak past the lookaround close and wrongly reject the valid `(?=ab)\K`. The
active-chain walk auto-unwinds the instant the scope closes — the honest, robust, general expression (fix
hierarchy tier 5 justified: no lower tier can express a whole-ancestor contextual gate). **This is the first
GRAMMAR consumer of the scope-tree `@open_scope`/`@close_scope` directives.**

**Fix (grammar tier + validator deletion, `feedback_no_workarounds_fix_hierarchy`).** (1) Each lookaround OPENS
a `lookaround` scope at its opener and CLOSES it after its body. `@open_scope` fires as an EFFECT *after* its
rule body, so it MUST bind to a small OPEN-MARKER rule matching just the opener token (the proven
`capture_open`/`named_group_open` idiom) — binding it to the whole `"(?=" pattern ")"` rule would open the scope
only after the body already parsed, too late to gate an inner `\K`. Seven markers: `lookahead_pos_open`,
`lookahead_neg_open`, `lookbehind_pos_open`, `lookbehind_neg_open`, `non_atomic_lookahead_pos_open`,
`non_atomic_lookbehind_pos_open` (`-> {type:atom, kind:lookaround_open}`) and `alpha_lookaround_open` (`-> $2`,
surfacing the alpha name so the parent's `name:$1` stays shape-preserving). `@close_scope` binds to each outer
rule (fires post-body); opens/closes are LIFO so arbitrary lookaround nesting balances, and a FAILED lookaround
rolls the scope back via the checkpoint snapshot. The marker's output ($1) is discarded by the parent's
`-> {…, body: $2}`, so every accepted lookaround AST is BYTE-IDENTICAL to the pre-marker form. (2) `\K` is
extracted from the `anchor` alternation into its own `keep_out` rule gated by
`@predicate { name: not_in_scope_kind, args: [lookaround], phase: pre }` — `\K` has a single parse
(`K` ∉ `simple_escape_letter_strict`, no literal fallback), so gating this one rule is complete; `phase: pre`
short-circuits (the predicate reads no capture). (3) Because the grammar now fully owns the reject (proven
grammar-only by the migration test), the STANDALONE validator check `find_invalid_keep_out_escape_in_lookaround`
+ its 4 exclusive helpers (`lookaround_body_start_at`, `alpha_lookaround_body_start_at`,
`is_alpha_lookaround_name`, `find_keep_out_escape`) were DELETED (the `.3.1`/`.3.2`/`.3.16` standalone-deletion
precedent; the shared `find_matching_group_end` is kept — 7 other refs). The deleted validator's
`find_matching_group_end` is depth-tracked and `find_keep_out_escape` descends into nested groups, and its
`is_alpha_lookaround_name` set equals the grammar's `alpha_lookaround_name` — so the grammar rejects EXACTLY the
validator's set (deletion is behavior-neutral).

**Duality (empirical, the `.4.5.c` argument).** The generator honors only `@gen_predicate`, never parse-time
`@predicate`, and does NOT maintain a scope chain during generation — so a gen-side scope dual is unavailable.
The migration is duality-safe by measurement: the store-aware generator provably never emits `\K` inside a
lookaround — `duality_hunt_gate` shows no new/vanished signature across 9 lanes (canonical + scaled 2000-sample,
seeds 0/7/42), and cert `sample_parse_failures=0` over 600 samples. (Root-caused a red-herring during
verification: the oracle gate's DEBUG probe grinds ~20 min on ONE pre-existing pathological corpus pattern
`((((…(x))))` — deeply-nested balanced capture groups, catastrophic `capturing_group` backtracking, RGX-0078.
Proven ORTHOGONAL to this slice by construction: that pattern's charset is `( ) 0 8 \ x` — no `(?`/`(*`/`\K`, so
none of the 7 markers or the `keep_out` gate can engage; the lookbehind-heavy `(?<=(()()…` corpus pattern, which
DOES open scopes, parses in 0.44 s. Not a regression — `.4.12`'s gate ran the same corpus.)

#### `.4.10` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — the permanent test `rust/tests/regex_keep_out_in_lookaround_grammar_migration.rs`
  run against the pre-fix grammar via `interpret_parse("grammars/regex.ebnf", <pat>, pcre2)`: all 19
  `\K`-in-lookaround forms (`(?=a\Kb)` … `(?=(?<=x\Ky))`) `accepted=true` where `pcre2test` 10.47 = err 199,
  while the released `--parse` already REJECTED them (via the out-of-band validator) — the single-source-of-truth
  hole. Every one of the 19 reject + 16 accept cells oracle-verified against `pcre2test` 10.47.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf::keep_out`/`\K` was an ungated `anchor` branch (grammar
  ACCEPTED `\K` anywhere); the err-199 reject lived ONLY in `regex_compile_validation.rs::find_invalid_keep_out_escape_in_lookaround`.
  The reject is inherently CONTEXTUAL (an enclosing lookaround, possibly several groups up), so no lower fix
  tier can express it — it needs the whole-active-chain scope-ancestry gate `not_in_scope_kind`.
- [x] **FIX** — grammar tier (fix-hierarchy grammar + engine-primitive-consumer): 7 lookaround open-markers with
  `@open_scope {kind: lookaround}` + `@close_scope {kind: lookaround}` on the outer rules; `keep_out` extracted
  from `anchor` and gated `@predicate not_in_scope_kind(lookaround) phase:pre`; the standalone validator check
  `find_invalid_keep_out_escape_in_lookaround` + 4 exclusive helpers DELETED. First grammar consumer of the
  `SCOPE-CONTEXT-PREDICATE.1` primitive (landed `PGEN-SCP-0001`). No engine change this slice.
- [x] **ADDRESSED (verified)** — `regex_keep_out_in_lookaround_grammar_migration.rs` GREEN: all 19
  `\K`-in-lookaround forms REJECT and all 16 controls ACCEPT at the GRAMMAR layer (certified interpreter, no
  validator). Released `--parse` (grammar + remaining validator, post-deletion probe): the 21-case oracle matrix
  21/21 (11 reject + 10 accept), byte-identical to the pre-change verdict — behavior-NEUTRAL migration confirmed.
  37 remaining `regex_compile_validation` unit tests pass (deletion clean).
- [x] **NO REGRESSION** — regex cert `total=259 proof=9 witness=250 UNKNOWN=0 fully_certified=true
  sample_parse_failures=0` at seeds 0/7/42 (251→259: +8 WITNESSED rules — 7 lookaround open-markers + `keep_out`;
  proof/UNKNOWN unchanged); `--lint-grammar` 0 errors (259 rules, 0 unreachable/undefined/shadowing);
  `regex_pcre2_compile_oracle_gate` byte-identical `2189/1867/274/48` (`\K`-in-lookaround cells corpus-invisible;
  probe recompiled fresh with the validator deletion); `duality_hunt_gate` 9 lanes no new/vanished signature (the
  store-aware generator never emits `\K`-in-lookaround); `parse_harness_equivalence_gate` regex byte-identical (11
  certified grammars — the interpreter reproduces the new `@open_scope`/`@close_scope`/`not_in_scope_kind` parse);
  `ast_shape_contract` 4 aligned / drift=0, inventory 225→232 (+7 markers +`keep_out`, −`anchor` branch 8,
  `alpha_lookaround` `name:$2,body:$4`→`name:$1,body:$2`; accepted-AST shape byte-identical);
  `parse_harness_combinator_gate` 2/2 + `parse_harness_semantic_gate` 2/2 (shared engine untouched);
  `metadata_is_stable` at `1.1.101`/`1.1.103`; AST-dump schema stays `1`. Only regex regenerated; the pathological
  corpus-pattern slowness is pre-existing RGX-0078, proven orthogonal.
- [x] **LOCKSTEP** — `grammars/regex.ebnf` (+7 markers, +`keep_out`, `anchor` branch → rule-ref); regenerated
  `generated/regex_parser.rs`; `rust/src/regex_compile_validation.rs` (check + 4 helpers + 2 tests DELETED, note
  added); new test `rust/tests/regex_keep_out_in_lookaround_grammar_migration.rs`; `embedding_api.rs` consts +
  `regex_parser_integration_contract_v1.json` manifest `1.1.101`/`1.1.103`; `regex_v1.json` ast_shape inventory
  (225→232); ledger `REGEX-0111`; contract `1.1.101`/`1.1.103` Highlights + Identity; regex book
  `examples-anchors.md` + `rules-groups.md` + `compile-contract-validator.md` + `changelog-index.md` + tracked
  HTML; `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.6 — POSIX class NAME validity is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0024`, session #74)

**Design (tool-backed, `pcre2test` 10.47 oracle + message-source probe).** PCRE2 treats a `[:name:]` token
inside a class as a POSIX-class ATTEMPT: the name (after an optional `^`) must be one of the 14 valid names,
else err 130 "unknown POSIX class name"; with no `:]` terminator before the class ends, `[:` is ordinary
literals (`[[:foo]` ACCEPT). The `[[:<:]]`/`[[:>:]]` word-boundary aliases are anchor atoms (already
`posix_word_boundary_alias`, matched before `char_class`); inside a larger class `[a[:<:]]` the `[:<:]` is an
invalid-name attempt → reject.

This slice is a BEHAVIOR-NEUTRAL migration (the `.4.1` precedent): the grammar guard scans to the FIRST `:]`
EXACTLY like the deleted validator `scan_posix_class`, so the accept/reject SET is byte-identical (oracle gate
stays `2189/1858/285/46`) — only the reject source/message moves validator→grammar. Honest bound (pre-existing,
out of `.4.6` scope): the validator (and thus this guard) scan to the first `:]` across BOTH escaped and
unescaped `]`, whereas PCRE2's posix-name boundary stops at an UNESCAPED `]` (`[x[:foo]bar:]y]` ACCEPT in PCRE2,
REJECT in PGEN both before and after this slice). A first PCRE2-exact-boundary attempt (`!"]"` in the run)
introduced a +1 oracle false-accept on the corpus's escaped-`]` case `[abc[:x\]pqr:]]` — reverted for
zero-regression; the PCRE2-exact `]`-boundary (a name-`]`-boundary primitive) is a dedicated follow-up.

The grammar's `posix_class` (`"[:" posix_negation? posix_name ":]"`) already accepts the 14 valid names and
wins the `class_item` tournament by longest-match; the DEFECT was the LITERAL FALLBACK — when `posix_class`
fails on a bad name, the `[`/`:`/letters matched as `class_literal`s, so the grammar ACCEPTED `[[:foo:]]`
(only the out-of-band `find_invalid_char_class_construct` rejected it — the single-source-of-truth hole).

FIX (grammar tier, DECLARATIVE): guard the class-member `[` literal with an inline negative lookahead for
the `[:…:]` posix-token shape, at the 3 member positions (`class_item`, `class_item_visible`,
`class_item_visible_nocaret`) via two wrapper rules `class_member_literal` / `class_member_literal_nocaret`
(`!( "[:" "^"? ( !":]" !"]" builtin_any_char )* ":]" ) class_literal[_nocaret] -> $2`). Name-agnostic on
purpose: for a VALID name `posix_class` wins so blocking the literal is inert; for an INVALID name the literal
is blocked and the class cannot close → reject. `scan_posix_class` recognition STAYS in the validator (range
analysis `[[:alpha:]-z]` err 150, owned by `.4.5`); only its name-reject + `is_valid_posix_class_name` are
deleted. Zero-width guard → generation unchanged (duality-neutral); `-> $2` preserves the bare-string
class-member value (the `literal_open_brace` regex.ebnf:327 precedent).

Released slice: release `1.1.90`→`1.1.91` / contract `1.1.92`→`1.1.93` / schema `1` (unchanged — no
AST-shape change on accepted inputs); ledger `REGEX-0101` (internal, behavior-neutral downstream; reject
CODE `E_PARSE_FAILURE` unchanged, only the reject MESSAGE moves validator→grammar; accept/reject SET
byte-identical to `1.1.90`, oracle gate `2189/1858/285/46` unchanged).

#### `.4.6` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — message-source probe (release `parseability_probe --parse regex --profile pcre2`,
  the `.4` SCOPING-LOG technique): `[[:foo:]]` `[[:foo:]` `[a[:<:]]` `[a[:>:]]` `[[::]]` `[[:al pha:]]`
  `[x[:foo:]y]` `[[:foo:]x]` `[^[:foo:]]` `[[:^foo:]]` `[[:foo:bar:]]` `[[:al:num:]]` all REJECT with the
  VALIDATOR message `unknown POSIX character class name` (fires only AFTER a grammar-accept) ⇒ the GRAMMAR
  ALONE accepts these 13 PCRE2-invalid patterns (`pcre2test` 10.47 rejects all 13, err 130).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf`: `posix_class` fails on an invalid name, so the
  `[`/`:`/letters fall back to `class_literal` (via `class_safe_special`, incl. `[` and `:`) →
  `char_class` closes as a class of literals. The PCRE2 name-validity rule lived OUT-OF-BAND in
  `find_invalid_char_class_construct` → `scan_posix_class` → `is_valid_posix_class_name`
  (`rust/src/regex_compile_validation.rs`), invisible to the single-source-of-truth EBNF
  ([[project_ebnf_is_single_source_of_truth]]).
- [x] **FIX** — fix-hierarchy GRAMMAR tier (no engine change): the `class_member_literal` /
  `class_member_literal_nocaret` inline-lookahead wrappers (`!( "[:" "^"? ( !":]" builtin_any_char )* ":]" )
  class_literal[_nocaret] -> $2`) block the `[` literal for the `[:…:]` shape at the 3 member positions
  (`class_item`, `class_item_visible`, `class_item_visible_nocaret`); `is_valid_posix_class_name` + its call
  + 2 validator unit tests deleted same-slice; `scan_posix_class` recognition retained for range analysis.
- [x] **ADDRESSED (verified)** — 33-cell before→after matrix: the 13 REJECT now via the GRAMMAR message
  (`Parser did not consume full input at position 0`, both profiles), the ≥20 controls stay ACCEPT; EVERY
  verdict matches `pcre2test` 10.47 (incl. the escaped-`]` corpus case `[abc[:x\]pqr:]]` REJECT). The 4
  contract-pinned POSIX AST shapes (`[[:space:]]+` `[[:blank:]]+` `^[:a[:digit:]]+` `^[:a[:digit:]:b]+`)
  byte-identical + 5 baseline class ASTs (`[abc]`/`[a-z]`/`[[:alpha:]]`/`[^xy]`/`[]x]`) byte-identical.
- [x] **NO REGRESSION** — regex cert-coverage `total=238 witness=238 UNKNOWN=0 fully_certified=true spf=0` at
  seeds 0/7/42 (236→238, the 2 net-new wrapper rules witnessed); `regex_pcre2_compile_oracle_gate` EXACTLY
  byte-identical baseline `2189/1858/285/46` (a first `!"]"` PCRE2-exact attempt regressed +1 false-accept on
  `[abc[:x\]pqr:]]` and was reverted); `duality_hunt_gate` 9 lanes NO new signature; `parse_harness_equivalence_gate`
  regex byte-identical (differential-CERTIFIED); `regex_ast_shape_contract_gate` aligned (inventory 217→219);
  dual `--lib` suite **891/0/29** (892 − 2 deleted validator tests + 1 new pin); `--lint-grammar` 0 errors
  (238 rules); the other 5 fully-certified grammars untouched (only `regex_parser.rs` regenerated); clippy
  no-new-findings (pre-existing codegen `ToTokens`/`Span`/`Range` debt only).
- [x] **LOCKSTEP** — `grammars/regex.ebnf`; `regex_compile_validation.rs`; `parser_registry.rs` pin
  `regex_posix_class_names_reject_at_the_grammar_layer_pcre2_faithfully`; `embedding_api.rs` consts
  `1.1.91`/`1.1.93`; `regex_parser_integration_contract_v1.json`; contract Identity + `1.1.91`/`1.1.93`
  Highlights; ledger `REGEX-0101`; `ast_shape_contract/regex_v1.json` (+2 inventory entries); regex book
  (`rules-char-class` § POSIX-name-validity + `changelog-index` + tracked HTML); top book `parser-families.md`;
  `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.4 — escape-in-class rejects are GRAMMAR-owned (`PGEN-REGEX-PCRE2-0025`, session #75)

**Design (tool-backed, message-source probe + `pcre2test` 10.47 oracle).** Inside a character class PCRE2
forbids the anchor / assertion / special escapes `\A \B \C \G \K \R \X \Z \z` outright, and `\N` unless it
is the braced named-codepoint form `\N{…}`. These were the escape-in-class half of the out-of-band
`find_invalid_char_class_construct` (`read_class_atom`'s `\N`-unbraced check + the `A|B|C|G|K|Q|R|X|Z|z`
`matches!`). The message-source probe (both profiles) proved every reject form is **VALIDATOR-reject =
load-bearing** — the GRAMMAR alone accepted `[\B]`/`[\K]`/`a[\NB]c`/`[\C]`/`[\A-x]`/`[a-\B]`/`[\z-\x{FFFF}]`
— and every control (`[\b]`/`[\d]`/`[\N{U+00E9}]`/`[\g]`/`[\j]`/`[\I-x]` + all pattern-body `\C`/`\B`/`\K`/`\N`)
stays ACCEPT.

Three grammar reach paths admitted these escapes and all three are closed this slice (STRUCTURAL, DECLARATIVE):
1. **Class-member catch-all** — `class_simple_escape_{strict,relaxed}` matched `\<letter>` via `any_char`.
   Guarded with `!"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !( "N" !"{" )` (positions shift → `char:$23`
   strict / `char:$17` relaxed). `!( "N" !"{" )` is the only conditional guard — it rejects a bare `\N`
   while a following `{` keeps `\N{…}` a valid member.
2. **`\C` via `single_byte_escape`** — the FIRST alt of `class_escape_unit` unconditionally matched `\C`.
   `single_byte_escape` is DROPPED from `class_escape_unit` (it stays in `escape_unit` for the pattern body,
   where `\C` is valid); the `!"C"` guard then also blocks the catch-all.
3. **Range endpoint** — `A`/`G` (and lowercase `z`) were in `class_range_literal_escape_letter_strict`, so
   `[\A-x]`/`[\G-x]`/`[\z-\x{FFFF}]` parsed via the RANGE path (which the member guards do not cover). `A`,
   `G`, `z` are dropped from that rule; the other range letters (`I J M O T V Y` + lowercase) are untouched
   (out of the `.4.4` reject set — `\I` etc. are owned by `.3.11`/`.4.5`).

Name-agnostic and duality-neutral: the guards are zero-width lookaheads, and the removed productions were
never part of a NET-accepted input (each was validator-rejected), so generation is unchanged and no NET
accept/reject verdict flips — only the reject SOURCE/message moves validator→grammar. The validator's two
`read_class_atom` reject blocks are deleted (dead post-migration); `scan_char_class` range analysis
(`.4.5`) is untouched. NO new rule (`single_byte_escape` still exists), so cert rule-count stays 238 and
ast_shape inventory stays 219.

Released slice: release `1.1.91`→`1.1.92` / contract `1.1.93`→`1.1.94` / schema `1` (unchanged — no
AST-shape change on accepted inputs); ledger `REGEX-0102` (internal, behavior-neutral downstream; reject
CODE `E_PARSE_FAILURE` unchanged, only the reject MESSAGE moves validator→grammar; accept/reject SET
byte-identical to `1.1.91`, oracle gate `2189/1858/285/46` unchanged).

#### `.4.4` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — message-source probe (release `parseability_probe --parse regex --profile
  {pcre2,relaxed}`, the `.4` SCOPING-LOG technique): `[\A]` `[\B]` `[\C]` `[\G]` `[\K]` `[\N]` `[\R]` `[\X]`
  `[\Z]` `[\z]` `a[\NB]c` `[a\Kb]` and the range forms `[\B-x]` `[a-\B]` `[\A-x]` `[\G-x]` `[\z-\x{FFFF}]`
  all REJECT with the VALIDATOR message (`… character class …` / `\N is not accepted …`), firing only AFTER
  a grammar-accept ⇒ the GRAMMAR ALONE accepts these PCRE2-invalid patterns (`pcre2test` 10.47 rejects all).
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf`: (1) `class_simple_escape_{strict,relaxed}`
  (`:778`/`:781`) matched `\<reject-letter>` via `any_char`; (2) `class_escape_unit` (`:744`) tried
  `single_byte_escape = "C"` first, so `[\C]` accepted; (3) `class_range_literal_escape_letter_strict`
  (`:827-828`) listed `A`/`G`/`z`, so `[\A-x]`/`[\z-\x{FFFF}]` parsed via the RANGE path. The reject lived
  OUT-OF-BAND in `regex_compile_validation.rs::read_class_atom` (`:778-792`: `\N`-unbraced + the
  `A|B|C|G|K|Q|R|X|Z|z` `matches!`) — a single-source-of-truth hole ([[project_ebnf_is_single_source_of_truth]]).
- [x] **FIX** — fix-hierarchy GRAMMAR tier (no engine change): the 10 member guards on both
  `class_simple_escape` variants + drop `single_byte_escape` from `class_escape_unit` + drop `A`/`G`/`z`
  from `class_range_literal_escape_letter_strict`. Validator: delete the two `read_class_atom` reject blocks
  + the 3 unit tests (`rejects_invalid_class_escape` / `rejects_keep_out_escape_in_character_class` /
  `rejects_not_newline_escape_in_character_class`); ADD the `parser_registry.rs` pin
  `regex_class_escapes_reject_at_the_grammar_layer_pcre2_faithfully`.
- [x] **ADDRESSED (verified)** — after regen + both-binary rebuild, the message-source probe shows the 18
  reject forms (member/mid/range) flip to the GRAMMAR message (`Parser did not consume full input`, both
  profiles) and the 28 controls (20 class members incl. braced `\N{…}` + 8 pattern-body) stay ACCEPT. The
  pin `regex_class_escapes_reject_at_the_grammar_layer_pcre2_faithfully` (19 reject + 20 accept + 8 body + 6
  relaxed cells) is GREEN. Every verdict matches `pcre2test` 10.47.
- [x] **NO REGRESSION** — regex cert-coverage `total=238 witness=238 UNKNOWN=0 fully_certified=true spf=0` at
  seeds 0/7/42 (rule-count unchanged); `regex_pcre2_compile_oracle_gate` EXACTLY byte-identical baseline
  `2189/1858/285/46`; `duality_hunt_gate` 9 lanes NO new/vanished signature; `parse_harness_equivalence_gate`
  regex byte-identical (differential-CERTIFIED); `regex_ast_shape_contract_gate` aligned (inventory 219,
  unchanged); dual `--lib` suite (−3 deleted validator tests + 1 new pin); `--lint-grammar` 0 errors (238
  rules); the other 5 fully-certified grammars untouched (only `regex_parser.rs` regenerated); clippy
  no-new-findings.
- [x] **LOCKSTEP** — `grammars/regex.ebnf`; `regex_compile_validation.rs`; `parser_registry.rs` pin;
  `embedding_api.rs` consts `1.1.92`/`1.1.94`; `regex_parser_integration_contract_v1.json`; contract Identity
  + `1.1.92`/`1.1.94` Highlights; ledger `REGEX-0102`; regex book (`rules-char-class` § escape-in-class +
  `rules-escape` + `compile-contract-validator` + `changelog-index` + tracked HTML); top book
  `parser-families.md`; `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`;
  `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.2 — SCOPING (tools-first, session #75, PURE-DOCS)

Message-source probe (release `parseability_probe`, both profiles) + grammar read of the name rules
(`grammars/regex.ebnf`) **before** any edit, to split `.4.2` into its load-bearing vs already-owned parts:

- **Named-group CHARSET is ALREADY grammar-owned — nothing to migrate.** `name = ( letter | '_' |
  unicode_char ) ( letter | digit | '_' | unicode_char )*` (`regex.ebnf:528`) already enforces first-char ≠
  digit + the charset, so `(?<>x)` `(?<1bad>x)` `(?'1bad'x)` `(?P<1bad>x)` `(?<a b>x)` all **GRAMMAR-reject**
  today (probe: GRAMMAR-reject, not VALIDATOR-reject). The `capture_name`/`named_group_open_*` rules
  (`:1163`–`:1180`) delegate to `name`, so the named-group charset half is a no-op.
- **`\k` backreference shape + non-empty name is LOAD-BEARING.** `\k` `\kabc` `\k''` `\k<>` `\k{}` are
  **VALIDATOR-reject** (grammar accepts) — the `\k` rule does not require a delimiter + non-empty `name` the
  way `read_delimited_name_at` does. STRUCTURAL: route `\k` through a delimited non-empty `name` (the
  `named_group_open_*` idiom).
- **Length ≤ 128 is LOAD-BEARING for BOTH named groups and `\k`, and carries a real design question.** The
  129-char `(?<a…a>x)` / `\k<a…a>` are **VALIDATOR-reject** (grammar's `name` is unbounded `*`). A bounded
  quantifier `( first )( rest ){0,127}` is now expressible (BOUNDED-QUANT.1 landed `{N,M}` first-class), so
  the ASCII case is STRUCTURAL. **BUT** PCRE2's `PCRE2_MAX_NAME_SIZE` is 128 **code units** and the deleted
  validator uses **byte** `name.len()`, whereas a `{0,127}` char-quantifier counts **characters** — they
  DIVERGE for a multi-byte Unicode name (`unicode_char` in `name`). So a byte-exact migration needs either a
  Unicode-aware code-unit bound or a rule-span byte-length primitive; the fix-hierarchy escalation (new
  primitive) must be justified tools-first against PCRE2's exact code-unit rule before it is chosen.

**Decision.** `.4.2` is NOT a one-shot structural slice like `.4.4`/`.4.6`: the charset half is already
owned, the `\k` shape half is clean STRUCTURAL, but the length half has a byte-vs-char-count subtlety that
wants a deliberate design pass (measure PCRE2's exact code-unit limit across widths; decide bounded-quant
vs a length primitive per the fix hierarchy). Recommended: take `.4.2` up in a FRESH design-focused session
with this scoping as the starting point. `find_invalid_named_escape_or_group_name` stays validator-owned
until then.

### REGEX-PCRE2-FIDELITY.4.2 — `\k`/group NAME validity is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0027`, session #76)

**Design (tool-backed, `pcre2test` 10.47 oracle + message-source probe).** The fresh design-focused session
the SCOPING called for. Three tool-backed facts settle it:
- **Name length = 128 code units, UNIFORM across ALL name positions.** `pcre2test` gives err 148 "subpattern
  name is too long (maximum 128 code units)" for a 129-char name in EVERY position — def `(?<…>x)` AND refs
  `\g<…>` / `(?&…)` / `(?P=…)` / `\k<…>` / condition `(?(…)a)` (all measured). ⇒ bounding the SHARED `name`
  rule is the faithful, simplest, duality-safe (gen+parse share the rule) encoding, orthogonal to `.4.11`
  (existence, not length).
- **The code-unit is width-dependent; RGX is Unicode-only ⇒ 128 code POINTS.** 8-bit: 64×'é' (128 bytes) OK /
  65×'é' (130 bytes) REJECT (code-unit = byte). 32-bit: 128×'é' OK / 129×'é' REJECT (code-unit = code-point).
  Per [[feedback_rgx_unicode_only_8bit_test_divergence]] RGX matches the Unicode (code-point) semantics, so
  the faithful limit is 128 code-points. PGEN's `name` counts Unicode scalars natively ⇒ `( first )( rest ){0,127}`
  = max 128 code-points = EXACT. **NO new primitive** (BOUNDED-QUANT.1 made `{N,M}` first-class). The deleted
  validator used BYTE `name.len()` (8-bit semantics); the grammar's code-point count is MORE correct for RGX —
  the only behavior change is multi-byte names of 65–128 code-points, now ACCEPT (was validator-REJECT), which
  is the ratified Unicode-only posture, not a fidelity regression.
- **`\k` shape.** `pcre2test`: bare `\k` / `\kabc` → err 169 "\k is not followed by a braced, angle-bracketed,
  or quoted name"; empty `\k''` / `\k<>` / `\k{}` → err 162 "subpattern name expected"; `\k<n>` / `\k'n'` /
  `\k{n}` → COMPILE-OK. So `\k` is ALWAYS a named-backref introducer (never a bare shorthand), needing a
  non-empty delimited name. The GRAMMAR alone accepted `\k`/`\kabc`/`\k<>`/…: lowercase `k` was in
  `simple_escape_letter_strict`, so `\k` matched the `simple_escape` catch-all (`{kind:"shorthand",char:"k"}`)
  and the trailing chars parsed as literals — the `.4.1` `\p`/`\P` reach-path exactly. (Bonus latent fix:
  `\k'n'` was silently mis-parsed as shorthand-`k` + `'`/`n`/`'` literals — NO `\k'…'` branch existed — so its
  AST shape was WRONG though ACCEPTED; this slice makes it a proper `{type:"backreference",kind:"named"}`.)

Three grammar edits (STRUCTURAL/DECLARATIVE, fix-hierarchy GRAMMAR tier, no engine change):
1. **Length** — `name = ( letter | '_' | unicode_char ) ( letter | digit | '_' | unicode_char ){0,127} -> $text`
   (was `*`). Bounds every name to ≤128 code-points, matching PCRE2 err 148 uniformly.
2. **`\k` always-introducer** — `!"k"` guard added to `simple_escape` (`char:$5`→`$6`) + `'k'` dropped from
   `simple_escape_letter_strict`. `\k` never matches the shorthand catch-all in EITHER profile (relaxed does
   not re-admit `k`), so a malformed `\k` has no rule ⇒ hard REJECT.
3. **`\k'name'` quote branch** — `| "\\k" "'" name "'" -> {type:"backreference", kind:"named", ref:$3}` added
   to `backreference` (the angle/braced forms already exist via `name_ref`/`braced_name_ref`).

Validator: `find_invalid_named_escape_or_group_name` + its 5 EXCLUSIVE helpers (`read_delimited_name_at`,
`read_named_group_name_at`, `is_pcre2_capture_name`, `is_pcre2_name_char`, `is_pcre2_name_digit`) + the
`PCRE2_MAX_NAME_SIZE` const are DELETED (charset was already grammar-owned per SCOPING; shape+length now are
too). Shared helpers (`skip_char_class_for_group` / `is_extended_class_start` / `skip_quoted_literal_escape`
/ `is_short_unicode_property_letter`) STAY. 3 validator tests deleted
(`allows_unicode_capture_names_and_named_backreferences` / `rejects_malformed_named_backreference_escapes` /
`rejects_capture_names_beyond_pcre2_limit`); ADD `parser_registry.rs` pin
`regex_named_names_reject_at_the_grammar_layer_pcre2_faithfully`. This is the 4th `.4` deletion-prep child +
the 11th compile-contract check migrated; `find_invalid_named_escape_or_group_name` fully retired.

Released slice: release `1.1.92`→`1.1.93` / contract `1.1.94`→`1.1.95` / schema `1` (the backreference typed
shape already exists; `\k'n'`'s shape change is a fix within the existing carrier, no schema bump); ledger
`REGEX-0103`.

#### `.4.2` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — message-source probe (release `parseability_probe --parse regex --profile
  {pcre2,relaxed}`) + `pcre2test` 10.47: `\k` `\kabc` `\k''` `\k<>` `\k{}` REJECT with the VALIDATOR message
  ("malformed/invalid named backreference escape") firing only AFTER a grammar-accept; a 129-char capture
  name / `\k` name REJECT with the VALIDATOR "capture group name" message ⇒ the GRAMMAR ALONE accepts these
  PCRE2-invalid patterns.
- [x] **ROOT CAUSE (WHY + WHERE)** — `grammars/regex.ebnf`: (1) `name` (`:528`) was unbounded `*` (no length
  gate); (2) `simple_escape_letter_strict` (`:1000`) listed lowercase `k`, so `\k` matched the `simple_escape`
  (`:979`) catch-all as a shorthand and trailing chars parsed as literals; (3) no `\k'…'` branch existed in
  `backreference` (`:409`). The shape+length rejects lived OUT-OF-BAND in
  `regex_compile_validation.rs::find_invalid_named_escape_or_group_name` (`:138`) — a single-source-of-truth
  hole ([[project_ebnf_is_single_source_of_truth]]).
- [x] **FIX** — fix-hierarchy GRAMMAR tier (no engine change): (1) `name` `*`→`{0,127}`; (2) `!"k"` guard on
  `simple_escape` + drop `'k'` from `simple_escape_letter_strict`; (3) add `"\\k" "'" name "'"` branch.
  Validator: delete `find_invalid_named_escape_or_group_name` + its 5 exclusive helpers + `PCRE2_MAX_NAME_SIZE`
  + 3 tests; ADD the `parser_registry.rs` pin.
- [x] **ADDRESSED (verified)** — after regen + both-binary rebuild, the message-source probe shows the malformed
  `\k` forms + the 129-char names flip to the GRAMMAR message (`Parser did not consume full input`, both
  profiles) and the controls (`\k<n>`/`\k'n'`/`\k{n}`, valid + 128-char + Unicode names) stay ACCEPT; `\k'n'`
  now dumps a `backreference` AST. Every verdict matches `pcre2test` 10.47.
- [x] **NO REGRESSION** — regex cert-coverage `total=238 witness=238 UNKNOWN=0 fully_certified=true spf=0` at
  seeds 0/7/42; `regex_pcre2_compile_oracle_gate` byte-identical baseline `2189/1858/285/46`; `duality_hunt_gate`
  9 lanes NO new/vanished signature; `parse_harness_equivalence_gate` regex byte-identical; `regex_ast_shape_contract_gate`
  aligned; dual `--lib` suite (−3 deleted validator tests + 1 new pin); `--lint-grammar` 0 errors; the other 5
  fully-certified grammars untouched; clippy no-new-findings.
- [x] **LOCKSTEP** — `grammars/regex.ebnf`; `regex_compile_validation.rs`; `parser_registry.rs` pin;
  `embedding_api.rs` consts `1.1.93`/`1.1.95`; `regex_parser_integration_contract_v1.json`; contract Identity +
  Highlights; ledger `REGEX-0103`; regex book (`rules-escape` + `rules-groups` + `compile-contract-validator` +
  `changelog-index` + tracked HTML); top book `parser-families.md`; `CHANGES.md`; `DEVELOPMENT_NOTES.md`;
  `LIVE_ACHIEVEMENT_STATUS.md`; `MEMORY.md`; `docs/TASK_TREE.md`.

### REGEX-PCRE2-FIDELITY.4.3 — counted-quantifier `{N,M}` min>max ORDER is GRAMMAR-owned (`PGEN-REGEX-PCRE2-0029`, session #77)

**Design (tool-backed, `pcre2test` 10.47 oracle + empirical duality analysis).** PCRE2 rejects a counted
quantifier whose minimum exceeds its maximum: `pcre2test` 10.47 gives err 104 "numbers out of order in {}
quantifier" for `x{5,4}` / `a{\t5\t,\t2\t}`, while `{4,5}` / `{5,5}` / `{5,}` / `{,5}` / `{5}` all compile
clean. This min>max ORDER rule was the LAST residual of the out-of-band validator
`find_invalid_counted_quantifier` (`regex_compile_validation.rs:162`) → `validate_counted_quantifier_body`
(`:400`) — a RULE-SPAN VALUE COMPARISON across the two bound captures that no CONTEXT-FREE structural
encoding can express (min ≤ max over two independent [0,65535] numbers is not context-free; `.3.18`
explicitly DEFERRED it here for exactly this reason). It is the first consumer of the general
`value_compare` `@predicate` primitive (RULE-SPAN-VALUE-CONSTRAINT.2, [[project_rule_span_value_compare_primitive]]).

The GRAMMAR change (STRUCTURAL/DECLARATIVE, fix-hierarchy tier-1 existing annotation, no engine change):
extract the `{n,m}` range form of `counted_quantifier_body` into a dedicated rule and gate it with the
value comparison:
```ebnf
@predicate: { name: value_compare, args: [$1, le, $5], phase: post }
counted_quantifier_range = quant_bound_number brace_ws? "," brace_ws? quant_bound_number brace_ws?  -> {min: $1, max: $5}
```
and reference it as the first body branch (`counted_quantifier_range -> $1`). `$1`/`$5` are the two
`quant_bound_number` bound captures; `compare_values` is decimal-integer numeric when both parse as i64, so
`{05,4}` = 5>4 REJECTS and `{05,5}` = 5≤5 ACCEPTS (the leading-zero-hostile case the validator's own comment
named). Scoping to a dedicated single-sequence rule is the PROVEN idiom (`sem_value_compare`) and avoids the
`{n,}` null-max branch entirely (where a cross-capture compare would be ill-defined).

**WHY the whole-pattern REJECT is automatic (tool-traced, no guard change).** A `value_compare` `post`
rejection is BACKTRACKABLE (proven by `sem_value_compare_backtrack`): on `{5,4}` the range branch LOSES the
`counted_quantifier_body` tournament; the other three body branches each fully-consume only a PREFIX
(`{n,}`→`5,`, `{n}`→`5`) so the outer `counted_quantifier` `"}"` never follows → `counted_quantifier` fails
as a whole → `quantifier?` matches empty → the `literal_open_brace` guard's negative lookahead
(`grammars/regex.ebnf:327`, raw `digit+`) still recognizes `{5,4}` as quantifier-shaped and BLOCKS the
literal fallback ⇒ whole-pattern REJECT, err-104-faithful. This is the identical mechanism `.3.18` already
uses for the err-105 out-of-range VALUE bound; the `literal_open_brace` guard needs NO change.

**WHY it is duality-neutral (empirical, tools-first — the `.4.3`-owned generation-satisfaction question).**
The duality oracle is grammar-parse + `validate_regex_compile_contract`, which ALREADY rejects `{5,4}` today,
so if the generator emitted min>max it would ALREADY be a pinned duality break — it is NOT (the only pinned
regex signature is the start-option class, `.4.8`). Confirmed empirically: (a) the 2000-sample directed
duality hunt at seeds 0/7/42 surfaces ONLY the start-option signature; (b) a 3000-sample plain generation
(seeds 0/7/42) emits 11 `{n,m}` range forms, ALL `{0,0}` variants — 0 min>max (the generator favors the
`"0"+` expansion of `quant_bound_number`). Parse-time `@predicate` is not honored generation-side (the
generator draws only off `@gen_predicate`, never parse-time `@predicate`), so adding the gate leaves
generation byte-identical and the emitted values already satisfy min≤max ⇒ NO `@gen_predicate` companion
needed. The `duality_hunt_gate` remains the standing guard if a future generator distribution ever emits
min>max.
➕ **Correction, 2026-12-15 (`PGEN-REGEX-PCRE2-0085`): this conclusion did not hold.** The generator does write a range out of
order: 866 of 2,000 when it is asked for the rule itself, on every generator since this leaf. Plain generation
rarely reaches the rule, which is all the reading above saw. Finding 9 of `ROUTED-IN-5`, part 3, thirteenth slice,
has the measurement; the owner is `STIMULI-SIGNOFF.16`.

Validator: `find_invalid_counted_quantifier` + `validate_counted_quantifier_body` (both min>max-only) are
DELETED, plus the `find_invalid_counted_quantifier(input)` call at `validate_regex_compile_contract:46`;
the entry `.3.18` narrowing comment is updated to record the migration. The min>max validator tests are
deleted. This ADDS a rule (`counted_quantifier_range`) → cert rule-count 238→239 and ast_shape inventory
+1 (the range rule's `{min,max}` carrier).

Released slice: release `1.1.93`→`1.1.94` / contract `1.1.95`→`1.1.96` / schema `1` (unchanged — the
`{min,max}` typed shape is preserved through the extracted rule); ledger `REGEX-0104` (internal,
behavior-neutral downstream; reject CODE `E_PARSE_FAILURE` unchanged, only the reject MESSAGE moves
validator→grammar; accept/reject SET byte-identical to `1.1.93`, oracle gate `2189/1858/285/46` unchanged).

🔎 **SURFACED FINDING (latent codegen gap — routed for a future engine leaf).** The natural gate
`@predicate value_compare [$1, le, $5]` (raw-view positional) HARD-ERRORED at parse time —
`--trace-rules counted_quantifier_range` at `PGEN_TRACE_VERBOSITY=debug` on `A{0,0}` showed
`❌ Exiting rule 'counted_quantifier_range' with error: "Semantic runtime could not resolve attribute
reference '$1'"` (cert `A{0,0}` `parsed=false`, UNKNOWN=1). ROOT CAUSE (code-read, `ast_based_generator.rs`):
a Raw-view post-predicate resolves its `$N` refs against `semantic_raw_content`, which is captured only when
`semantic_capture_raw_for_post` is true, via `if semantic_capture_raw_for_post { semantic_raw_content =
Some(result.clone()); }` emitted BEFORE the return transform — but on the **sequence-with-return-transform**
path (a rule with a `->` object annotation over a sequence body) that raw-capture line is NOT emitted, so
`semantic_raw_content` stays `None` and falls back to `node.content` = the shaped JSON, where positional
`$N` resolution returns `None` (JSON has no positional slots) ⇒ hard error. **Any raw-view positional
`@predicate` on a rule that also has a `->` sequence transform will similarly fail.** Worked around here with
`view: shaped` + NAMED refs (the proven SV idiom, robust to both the JSON shape and the unmatched
`brace_ws?` optionals). The codegen fix (emit the raw capture on the transform path too) is a separate,
parser-agnostic engine leaf — deferred, not needed for `.4.3`. **NOW TASK-TREE OWNED** by
[`RAWCAP-TRANSFORM-PATH`](RAWCAP-TRANSFORM-PATH.md) (created 2026-07-09 session #77, director
directive): root cause PINNED to `ast_based_generator.rs:2917-2928` — the non-`Or` `rule_body_inner`
inits `semantic_raw_content = None` and `#post_parse_transform_tokens` shadows `result` with the
shaped Json without ever capturing the raw content (the `Or` path does, at `:3358`/`:3377`/`:3731`);
`.1` will audit the `SEMREF-SHAPED` blast radius before the codegen fix lands in `.2`.

#### `.4.3` Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — `pcre2test` 10.47: `x{5,4}` / `a{\t5\t,\t2\t}` / `a{5,2}` REJECT err 104
  "numbers out of order in {} quantifier"; `{4,5}` `{5,5}` `{5,}` `{,5}` `{5}` compile-clean. Message-source
  probe (release `parseability_probe --parse regex`, before the fix): `x{5,4}` REJECTs with the VALIDATOR
  message ("counted quantifier minimum cannot exceed counted quantifier maximum") firing only AFTER a
  grammar-accept ⇒ the GRAMMAR ALONE accepts these PCRE2-invalid patterns.
- [x] **ROOT CAUSE (WHY + WHERE)** — the min>max ORDER reject lived OUT-OF-BAND in
  `regex_compile_validation.rs::validate_counted_quantifier_body` (`:433-440`, the `minimum > maximum` check),
  reached from `find_invalid_counted_quantifier` (`:162`), invoked as a post-parse contract at
  `validate_regex_compile_contract:46` — a single-source-of-truth hole ([[project_ebnf_is_single_source_of_truth]]).
  The grammar's `counted_quantifier_body` range branch (`grammars/regex.ebnf:230`) accepted min>max structurally.
  (The `value_compare`-resolution mechanism is the SURFACED FINDING above, WHY+WHERE tool-traced.)
- [x] **FIX** — fix-hierarchy tier-1 (existing declarative `@predicate` primitive, no engine change): extract
  `counted_quantifier_range` gated by `@predicate value_compare [$min, le, $max] phase:post view:shaped`
  (named refs to the shaped `{min,max}` — see the SURFACED FINDING for why raw positional fails); reference it
  as body branch 0 (`-> $1`). Validator: delete `find_invalid_counted_quantifier` +
  `validate_counted_quantifier_body` + the call + the 3 min>max tests; ADD the `parser_registry.rs` pin.
- [x] **ADDRESSED (verified)** — after regen + both-binary rebuild, the message-source probe shows `x{5,4}` /
  `a{05,4}` / `a{\t5\t,\t2\t}` / `a{ 5 , 2 }` / `a{10,2}` flip to the GRAMMAR message (`Parser did not consume
  full input`) while the controls `{4,5}` `{5,5}` `{05,5}` `{0,65535}` `{5,}` `{,5}` `{5}` `{\n5,2\n}` stay
  ACCEPT. Every verdict matches `pcre2test` 10.47. The pin
  `regex_counted_quantifier_order_rejects_at_the_grammar_layer_pcre2_faithfully` (6 reject + 8 accept + 3
  relaxed) is GREEN.
- [x] **NO REGRESSION** — regex cert-coverage `total=239 witness=239 UNKNOWN=0 fully_certified=true spf=0` at
  seeds 0/7/42; `regex_pcre2_compile_oracle_gate` byte-identical baseline `2189/1858/285/46`;
  `duality_hunt_gate` regex 3 seeds NO new/vanished signature (only the start-option class);
  `parse_harness_equivalence_gate` regex byte-identical (4 gate tests pass); `regex_ast_shape_contract_gate`
  aligned (inventory 220→221); dual `--lib` suite (883 pass with generated_parsers after the version lockstep
  — −3 deleted validator tests + 1 pin); `--lint-grammar` 0 errors (239 rules); the other 5 fully-certified
  grammars untouched (only `regex_parser.rs` regenerated).
- [x] **LOCKSTEP** — `grammars/regex.ebnf`; `regex_compile_validation.rs`; `parser_registry.rs` pin;
  `embedding_api.rs` consts `1.1.94`/`1.1.96`; `regex_parser_integration_contract_v1.json`; `regex_v1.json`
  manifest inventory 220→221; contract Identity + `1.1.94`/`1.1.96` Highlights; ledger `REGEX-0104`; regex book
  (`rules-quantifier` § `counted_quantifier_range` + `compile-contract-validator` + `changelog-index` + tracked
  HTML); top book `parser-families.md`; `CHANGES.md`; `DEVELOPMENT_NOTES.md`; `LIVE_ACHIEVEMENT_STATUS.md`;
  `MEMORY.md`; `docs/TASK_TREE.md`.

## `.2` DESIGN — the explicit `pcre2` default (uncovered scoping `.3.1`, 2026-06-07)

**The wrinkle (tool-backed):** the codegen profile guard `rule_profile_is_enabled`
(`ast_based_generator.rs:3806`) returns `true` when `grammar_profile` is `None`
(`None => true` = permissive: ALL gated rules active). And `normalize_generated_grammar_profile`
(`parser_registry.rs:110`) returns `None` for an unspecified/empty profile. So if regex's default stays
`None`, a `@profiles:["relaxed"]` rule (e.g. `unicode_escape`) would be ENABLED by default → `\u` accepted
by default — the OPPOSITE of strict. ⇒ the default-strict design REQUIRES regex to default to an explicit
named profile **`pcre2`** (not `None`), so relaxed-tagged rules are excluded by default
(`"pcre2" ∉ {"relaxed"}`). Changing the `None => true` engine semantics is OUT (it would break SV's
"None = all editions" + is an engine change; last resort only).

The regex generated parser ALREADY carries the profile machinery (`set_grammar_profile` /
`grammar_profile` / `rule_profile_is_enabled` present), so **no regen is needed for `.2`** — it is Rust
wiring + the `normalize` default.

**`.2` implementation plan (precise sites):**
1. `normalize_generated_grammar_profile` (`parser_registry.rs:110`): add a `"regex"` arm — unspecified/
   empty/`pcre2`/`strict`/`default` → `Some("pcre2")`; `relaxed` → `Some("relaxed")`.
2. Thread a profile into the regex parse paths (they currently take no profile): give
   `parse_with_regex_detail` / `parse_with_regex_ast_json` a `grammar_profile: Option<&str>` param,
   normalize it (`"regex"`), and `parser.set_grammar_profile(...)`. Update the dispatch
   (`parse_sample_detail_with_profile` regex arm, `parse_with_regex_ast_json` caller) to pass the
   incoming profile. `parse_and_cover_regex` already takes `_grammar_profile` — normalize + set it.
3. Generation side: default the regex generator profile to `pcre2` when none is specified (the
   cert-coverage + `--generate-stimuli` paths), so default-mode generation also excludes relaxed
   constructs once `.3.x` gates them.
4. Verify NO behaviour change (no constructs gated yet): regex cert-coverage identical (still 3), lib
   614/614, RGX conformance unchanged. Then `.3.1` gates `unicode_escape` and the default flips to reject.

## `.3.1` DESIGN COMPLETION (2026-06-07, `PGEN-REGEX-PCRE2-0006`) — tool-backed, implementable

Supersedes `-0004`/`-0005`. Established with `pcre2test` 10.47 (oracle) + a full read of the regex
grammar, validator, and profile-gating codegen. Durable oracle facts:
[[reference_pcre2_unsupported_escape_oracle]].

**Mechanism verified (no assumptions):**
- The profile guard is RULE-level and emits a clean backtrack:
  `if !self.rule_profile_is_enabled(&["relaxed"]) { return Err(ParseError::Backtrack { position }); }`
  (`ast_based_generator.rs:2376`). So a `@profiles:["relaxed"]` rule cleanly fails under any non-relaxed
  profile.
- `rule_profile_is_enabled` (`:3806`) returns `true` for `None` active profile (permissive). ⇒ regex MUST
  default GENERATION to an explicit `pcre2` profile (the parse side was already defaulted in `.2`).
- A pure-alternation rule with no `->` (e.g. the existing `escape_unit`) passes the matched branch
  through and carries NO shape-contract manifest entry — the template for the strict/relaxed splits below.

**The validator being migrated:** `find_invalid_escape_i` (`regex_compile_validation.rs:118`, called at
`:19`) rejects EXACTLY `\i \F \l \L \u \U` context-insensitively. PCRE2 rejects these in atom, class, AND
class-range (oracle), so the grammar must reject them in ALL THREE catch-alls. **Conformance-neutral on
default** (default rejected the 6 via the validator before; via the grammar after) — RGX conformance
unchanged; relaxed GAINS the 6.

**The three catch-alls + their exact edits (positional refs recomputed; AST shape `{type:"escape",
kind:"shorthand", char:$N}` preserved in every variant):**

1. **`simple_escape`** (atom, `regex.ebnf:581`; current 14 lookaheads → `$15`). Split:
   - `simple_escape = simple_escape_strict | simple_escape_relaxed` (no `->`, passthrough).
   - `simple_escape_strict` = existing guards **+** `!"i" !"F" !"l" !"L" !"u" !"U"` (now 20 lookaheads) +
     `any_char` → `char: $21`.
   - `@profiles:["relaxed"]` `simple_escape_relaxed` = the ORIGINAL body (14 lookaheads) → `char: $15`.
2. **`class_simple_escape`** (class, `:449`; current 4 lookaheads → `$5`; NO digit guards by RGX-0088). Split:
   - `class_simple_escape = class_simple_escape_strict | class_simple_escape_relaxed`.
   - `class_simple_escape_strict` = `!"o{" !"x{" !"p{" !"P{" !"i" !"F" !"l" !"L" !"u" !"U"` (10 lookaheads)
     + `any_char` → `char: $11`.
   - `@profiles:["relaxed"]` `class_simple_escape_relaxed` = ORIGINAL (4 lookaheads) → `char: $5`.
3. **`class_range_literal_escape_letter`** (class-range, `:486-487`; explicit letter list, NO `->`, NOT in
   manifest). Split (remove exactly the 6 validator letters from strict; KEEP `I` — see below):
   - `class_range_literal_escape_letter = class_range_literal_escape_letter_strict | ..._relaxed`.
   - `_strict` = the current list MINUS `F L U i l u` (keep `A G I J M O T V Y` / `a b e f g j k m n o q r
     t v x y z`).
   - `@profiles:["relaxed"]` `..._relaxed` = `'F' | 'L' | 'U' | 'i' | 'l' | 'u'`.

**Plus:**
4. `unicode_escape` (`:606`) gets `@profiles:["relaxed"]` (braced `\u{…}` is relaxed-only). It is referenced
   by `escape_unit`/`class_escape_unit`/`class_range_escape_unit` — all three gate off together in default.
   Shape unchanged → manifest entry unchanged.
5. Generator-side `pcre2` default in `apply_grammar_profile_filter` (`main.rs:2196`) — the GENERATION twin
   of `.2`'s parse-side default (pin the exact line during implementation).
6. Delete `find_invalid_escape_i` + its call site (`:19`); `validate_regex_compile_contract` keeps its
   other 9 checks (module stays allowlisted until `.4`).

**`\I` decision (resolves an Open Question):** `pcre2test` REJECTS `\I` (error 103), but `\I` is NOT in
`find_invalid_escape_i`'s set, so PGEN-default currently ACCEPTS `\I` (a pre-existing divergence). `.3.1`
is validator-parity (conformance-neutral) → it LEAVES `\I` accepted (keep `I` in the strict list). The
broader unrecognized-escape divergence (every `\<unrecognized-letter>`) is owned by the new leaf `.3.11`.

**Shape-contract manifest (`regex_v1.json`) churn (alphabetical insertion per
[[feedback_manifest_alphabetical_order]]):** remove `simple_escape`/`class_simple_escape` direct entries;
add `simple_escape_strict`($21)/`simple_escape_relaxed`($15) and
`class_simple_escape_strict`($11)/`class_simple_escape_relaxed`($5); `unicode_escape` unchanged;
`class_range_literal_escape_letter*` carry no entries.

**Verification plan (implementation slice):** regen `generated/regex_parser.rs` locally; `pcre2test`
oracle gate (`regex_pcre2_compile_oracle_gate`) default-mode no new divergence; `--grammar-profile
relaxed` probe accepts the 6; cert-coverage no new `sample_parse_failures`; `cargo test --lib`; RGX
conformance ratchet. Released lockstep: manifest + regex book + integration contract + bug ledger +
release/contract bump. Build: `ast_pipeline --features generated_parsers,ebnf_dual_run` +
`PGEN_<big>_PARSER_PATH=/nonexistent`.

## `.3.1` IMPLEMENTATION OUTCOME (2026-06-07, `PGEN-REGEX-PCRE2-0007`)

Executed the DESIGN COMPLETION plan exactly. Landed (source only; `generated/regex_parser.rs` regenerated
locally, gitignored): `regex.ebnf` — `simple_escape`/`class_simple_escape`/`class_range_literal_escape_letter`
each split into strict/`@profiles:["relaxed"]` variants (recomputed refs `$21`/`$11`; `class_range` strict
drops `F L U i l u`, keeps `I`) + `unicode_escape` tagged `@profiles:["relaxed"]`; `main.rs` — regex
generation default `pcre2` in `apply_grammar_profile_filter` **and** an explicit exemption so the
`generate_parser` codegen path always emits the FULL grammar (the default would otherwise strip the
relaxed rules → unresolved-reference fallback stubs — a bug caught + fixed in-slice); `regex_compile_validation.rs`
— `find_invalid_escape_i` + call site DELETED, two obsolete validator unit tests removed; `embedding_api.rs` —
both regex parse paths now `set_grammar_profile(Some("pcre2"))` (the embedding default was permissive `None`
→ leaked the 6 in default; caught by the contract failure-sample tests); manifest `regex_v1.json` (4
strict/relaxed entries, alphabetical); oracle baseline env 45→46 (PRE-EXISTING drift, stash-baseline
proven — see below).

**Verified (tools-first):** behaviour matrix (default REJECTS `\i \F \l \L \u \U`/`\u{…}` in atom+class+class-range,
ACCEPTS `\d \w \I`; `relaxed` ACCEPTS the 6) 15/15; AST shapes preserved (shorthand/unicode); `cargo test
--lib` 612/0; `cargo test --lib --features generated_parsers` (heavy parsers skipped) 651/0 incl. regex
shape-contract + integration-contract failure-sample tests; clippy strict source ✓ (generated `useless_vec`
non-strict, pre-existing); **`regex_pcre2_compile_oracle_gate` GREEN** — and proven CONFORMANCE-NEUTRAL via a
stash-baseline: the OLD parser (changes reverted) produced an IDENTICAL 46-element false-reject set (+292
false-accept/+338 mismatch unchanged), so the gate's 45→46 was a PRE-EXISTING stale baseline, not a `.3.1`
regression (all 46 are documented strict-default divergence classes); cert-coverage default 4 (all known
structural residuals — empty `[]`/`[^]` ×3 + `(?(R 1)` ×1, none escape-related) / relaxed 3 (= prior floor).
Released-parser lockstep: handoff contract "Maintenance Update 2026-06-07" (SURFACE-NEUTRAL — no version
bump; same accepted language + AST shape + `E_PARSE_FAILURE` code; message text changed → match on code),
regex book escapes chapter + Profiles section + changelog-index + regenerated tracked HTML, platform book
`parser-families.md`. **No version bump** (release stays 1.1.81 / contract 1.1.83) — the embedding surface is
unchanged; the `relaxed` profile is CLI-only (embedding-API exposure is a tracked follow-on).

### REGEX-PCRE2-FIDELITY.DOCSYNC.1 — the stale-oracle-tuple DOC-DRIFT SWEEP (session #141, 2026-07-17, `PGEN-REGEX-PCRE2-0048`, status: `done` — docs-only; the deferred "doc-drift sweep" item executed)

**WHY (the tracked debt, mechanized):** the oracle gate asserts EXACT case counts (2189 cells + the ok/fail split) but only **BOUNDS** on match/mismatch/false-accept/false-reject (`regex_pcre2_compile_oracle_gate.sh:151-166` — `-ge MIN_MATCH`, `-le MAX_MISMATCH`) — so the REAL tuple improves silently under a green gate, and doc claims pinned to older tuples drift. The real tuple = **`2189/1879/262/48`** (cells / oracle matches / false-accepts / false-rejects — see the `.t1` field-semantics correction below), first measured at the `.5.i.4` P1a battery (session #112, proven P1a-independent by decisive stash-baseline; the +8-match shift vs the then-recorded `1871/270` = the `.4.11` named-reference acceptance change) and stable through every subsequent battery incl. `PGEN-RGX-0078-0110` (D3 values byte-identical by the equivalence gate + oracle gate green).

**CENSUS (tool-backed, tracked `*.md` excluding rendered HTML):** four tuple generations on record — `2189/1858/285/46` ×70 (the `.4.1`–`.4.4` era) / `2189/1867/274/48` ×71 (the `REGEX-0105`–`0112` era) / `2189/1871/270/48` ×7 (early RGX-0078) / `1878/310/262/48` ×26 (the pre-freeze 2188-cell layout) = **174 stale-form occurrences**, + 11 current-tuple occurrences (MEMORY/CHANGES/trees only).

**ADJUDICATION (the supersede-don't-mutate doctrine applied per occurrence class):**
1. **KEPT (era-accurate history, ~170):** dated tracker notes (`LIVE_ACHIEVEMENT_STATUS.md` ×20), per-bug ledger rows (×15), per-release contract Highlights (×11), per-release book callouts (`compile-contract-validator.md` ×4 + `changelog-index.md` ×12), landing narratives (`inside-parser-performance.md` ×3), dated decision-card verification logs (×5), task-tree per-slice records + CHANGES/DEV_NOTES entries (the remainder). Every one is a dated record of what the oracle measured AT that era — rewriting them would falsify history.
2. **FIXED (live claims presenting a stale tuple as current, 2):** `docs/book/src/diagnosing-unknowns.md` (the migration how-to cited `2189/1858/285/46` — three generations stale — as the expected gate value; now cites the current tuple, era-stamped, and instructs comparing against YOUR OWN pre-change run since the corpus-wide tuple evolves) + `docs/regex_parser_book/src/compile-contract-validator.md` ("As of regex release `1.1.100`" on the remaining-families table — the current release is `1.1.104`; the 3-row table itself verified CURRENT against the live dispatch: `validate_regex_compile_contract` runs exactly `find_invalid_char_class_construct` / `find_invalid_scan_substring_capture_list` / `find_unbounded_quantified_lookbehind`).
3. **ADDED (the real exposure — NO live surface carried the current tuple at all):** a current-conformance-snapshot anchor in the regex INTEGRATION CONTRACT (a dated Maintenance Update, surface-neutral, versions unchanged) + at the head of the book's validator chapter — both stating the current real tuple, the BOUNDS gate semantics (why the tuple improves without gate churn), the tuple evolution (`1858/285/46` → `1867/274/48` → `1871/270/48` → `1879/262/48`), and that per-release notes cite era-accurate values.

**FOLLOW-UP CANDIDATE (recorded, not built — code-change territory):** per [[feedback_duplicated_metadata_needs_derived_drift_gate]], a derived drift check could grep the LIVE surfaces (contract Maintenance anchor + the two book chapters) for tuple-shaped literals and assert they equal the gate baseline's real tuple — making this drift class mechanical instead of a periodic sweep.

**VERIFICATION:** docs-only (no code/grammar/artifact change) ⇒ all baselines unchanged by construction; `mdbook_docs_gate` + `regex_parser_book_gate` green after the chapter edits + tracked-HTML regeneration (recorded below at commit).

**`.t1` FIELD-SEMANTICS DEFECT CAUGHT SAME-SESSION + CORRECTED (`PGEN-REGEX-PCRE2-0049`):** the `-0048` anchors glossed the tuple fields as "matches / tracked divergences / skips" and attributed the 262 to divergence classes — WRONG, published to the authoritative contract for ~minutes. Tool-backed correction from the tracked baseline env (`regex_pcre2_compile_oracle_lightweight_v0.env`): the v12 record writes match=1867 / false_accept=274 / false_reject=48 as `2189/1867/274/48` ⇒ fields = **cells / matches / FALSE-ACCEPTS / FALSE-REJECTS** (mismatch = fa+fr; cross-check `1879+262+48=2189` ✓ AND `1867+322=2189` with v12 mismatch=322=274+48 ✓). Semantics corrected everywhere the gloss appeared (contract anchor, validator chapter, this leaf, `docs/TASK_TREE.md` cell): the **48 false-rejects** = the ratcheted documented strict-default divergence classes (`MAX_FALSE_REJECT_TOTAL=48` EXACT); the **262 false-accepts** = the remaining accepts-invalid debt this campaign burns down. LESSON (the [[feedback_report_expected_verify_against_oracle]] class, generalized): NEVER publish a metric-field gloss without deriving it from the producing tool's own record — both arithmetic readings summed to 2189, so only the env's labeled per-field record could discriminate. Bounds-sanity of the current tuple against the tracked ratchets: `1879 ≥ MIN_MATCH 1845` ✓, `262 ≤ MAX_FALSE_ACCEPT 299` ✓, `48 ≤ MAX_FALSE_REJECT 48` ✓ (the fr ratchet is SATURATED — any new false-reject fails the gate immediately).

### REGEX-PCRE2-FIDELITY.DOCSYNC.2 — the derived oracle-tuple ANCHOR-SYNC doctrine check (session #141, 2026-07-17, `PGEN-REGEX-PCRE2-0050`, status: `done` — the DOCSYNC.1 follow-up built)

**WHY (the DOCSYNC.1 follow-up, mechanized per [[feedback_duplicated_metadata_needs_derived_drift_gate]]):** DOCSYNC.1 put the current real tuple on 3 designated live anchors + MEMORY — a copy-set whose most likely future failure is a PARTIAL update (one surface bumped at the next fidelity slice, others forgotten), i.e. exactly the drift class the sweep just paid for once (174 stale-form occurrences accumulated because nothing checked). The design process itself already caught the `.t1` field-gloss defect — evidence the mechanical check has real teeth. WHY not assert against a measurement: the oracle gate deliberately asserts only BOUNDS (fidelity improvements must not force per-slice re-baselines) and its per-run real-tuple summary is untracked ⇒ the strongest structural claim available = (a) all live anchors agree byte-for-byte with the contract's maintained reference, (b) the agreed tuple is CONSISTENT with the tracked ratchet env (`cells == EXPECTED_CASES 2189`, `matches ≥ MIN_MATCH 1845`, `fa ≤ MAX_FALSE_ACCEPT 299`, `fr ≤ MAX_FALSE_REJECT 48`, `matches+fa+fr == cells`).

**WHAT (the §4-contract check + registration):** `scripts/check_regex_oracle_anchor_sync.sh` — structural archetype; reference = the contract anchor line (`The current real tuple … **\`cells/m/fa/fr\`**`); asserts the validator chapter's BOLD tuple (bold = the discriminator; era tuples in the evolution chain + per-release callouts stay unbolded), the single `diagnosing-unknowns.md` occurrence, and every `MEMORY.md` occurrence all equal the reference, then the env-bounds sanity above. Registered in `scripts/check_doctrines.sh` (`REGEX-ORACLE-ANCHOR-SYNC`) + the `DOCTRINE_ENFORCEMENT.md` §10 registry row (drive-by: the driver's stale mirror-path comment `docs/decisions/DOCTRINE_ENFORCEMENT.md` corrected to the real root-level mirror). Runs in pre-commit + CI from here on.

**VERIFIED (mutation matrix, tree restored byte-exact after each):** clean tree → `OK`; chapter bold-tuple mutated → FAIL naming the chapter; `diagnosing-unknowns.md` tuple mutated → FAIL; `MEMORY.md` tuple mutated → FAIL; contract reference line removed → FAIL (missing-anchor); full `check_doctrines.sh` driver green with the new row (7/7 PASS). Before-state honestly stated: no check existed — the same mutations passed the full enforcer silently. ⚠️ NEGATIVE-TEST HYGIENE incident recorded: the first matrix run used BSD-style `sed -i ''` but this host's PATH `sed` is GNU — every mutation ERRORED WITHOUT APPLYING and all four "expect FAIL" runs passed `OK` vacuously; caught because the expectation was FAIL, re-run with GNU `-i`. Lesson: a mutation test must prove the mutation APPLIED before its verdict counts.

##### Acceptance Checklist (enforced) — the `DOCSYNC.2` anchor-sync check slice
- [x] **ROOT CAUSE (WHY + WHERE)** — the drift-class mechanism, tool-located: the oracle gate asserts only BOUNDS on the match/mismatch split (`rust/scripts/regex_pcre2_compile_oracle_gate.sh:151-166`, `-ge MIN_MATCH`/`-le MAX_*`) and its per-run real-tuple summary is untracked ⇒ NOTHING forces doc claims to the real tuple; measured consequence = the DOCSYNC.1 census (174 stale-form occurrences across 4 tuple generations).
- [x] **ADDRESSED (verified, before→after on the symptom)** — before: all four anchor mutations pass the full enforcer silently (no check existed); after: 4/4 mutations FAIL loudly naming the exact file + values, clean tree passes `OK` (mutation-application verified after the sed-GNU incident above).
- [x] **NO REGRESSION** — full `check_doctrines.sh` driver 7/7 PASS on the clean tree (every pre-existing doctrine green, incl. TASK-ACCEPTANCE + KNOWLEDGE-MAP); shell-script + docs change only — no Rust, no grammar, no artifact ⇒ cert seeds 0/7/42 / PCRE2 / shape-contract / duality / bench baselines all unchanged by construction (values byte-identical; clippy not applicable).
- [x] **LOCKSTEP** — `scripts/check_doctrines.sh` registry entry + `DOCTRINE_ENFORCEMENT.md` §10 row (drive-by: the driver's stale mirror-path comment corrected) + this leaf + `docs/TASK_TREE.md` cell + MEMORY + CHANGES + DEVELOPMENT_NOTES same-commit; books untouched (no book-surfaced behavior change — the check is an internal gate; the anchors it guards were book-updated in `-0048`/`-0049`).

## Current Frontier

- **(2026-11-20)** `ROUTED-IN-5` OPENED (`PGEN-PARSE-DIAGNOSTICS-0002`): the PCRE2 oracle records 110 later-stage failures as compile failures (PGEN accepts 108, all counted in the 262 false accepts), and PCRE2's limit and policy refusals of pathological patterns have no PGEN decision (the director, 2026-11-20). Scheduled after `SV-CORPUS-GRAD.13c.2v.68`.
- **(2026-07-17, session #141)** `DOCSYNC.2` DONE (`PGEN-REGEX-PCRE2-0050`) — the DOCSYNC.1 follow-up built: `scripts/check_regex_oracle_anchor_sync.sh` registered as the `REGEX-ORACLE-ANCHOR-SYNC` doctrine (anchors mutual-consistency + tracked-ratchet sanity; mutation-matrix-verified). The oracle-tuple drift class is now MECHANICAL: a partial anchor update fails pre-commit/CI.
- **(2026-07-17, session #141)** `DOCSYNC.1` DONE (`PGEN-REGEX-PCRE2-0048`, docs-only) — the deferred oracle-tuple DOC-DRIFT SWEEP executed: 174 stale-form occurrences censused + adjudicated (era-accurate dated records KEPT; 2 live stale claims FIXED; current-conformance anchors ADDED to the integration contract + validator chapter — no live surface had carried the real tuple `2189/1879/262/48` at all). The `.4.x` grammar-migration frontier itself is UNCHANGED (`.4.5.c` descending remainder / `.4.7.c` scs-numeric witnessing wall / `.4.9` lookbehind — parked during the RGX-0078 speed campaign).
- **(2026-07-09, session #80)** `.4.5.b` LANDED (`PGEN-REGEX-PCRE2-0033`, RELEASED regex slice — release
  `1.1.96`→`1.1.97`, contract `1.1.98`→`1.1.99`, schema `1`, ledger `REGEX-0107`) — the non-`[` NONLITERAL
  class-range reject (shorthand `\d \D \h \H \s \S \v \V \w \W` + property `\p…`/`\P…` endpoints, err 150) is now
  GRAMMAR-owned via a zero-width `!invalid_class_range` negative lookahead on the three class-item positions
  (`*_core` passthroughs `-> $2` — a NAMED core rule, since inline `(…)` corrupts positional refs). Behavior-NEUTRAL
  at the released `--parse` surface (the validator still rejects — its range-check deletion waits until the whole
  family is grammar-owned), so the before→after is proven at the GRAMMAR layer by the certified interpreter
  (`rust/tests/regex_class_range_nonliteral_grammar_migration.rs`: 23 invalid ranges flip ACCEPT→REJECT, 16
  carve-outs + 22 valid ASTs stay identical). cert **245/245 UNKNOWN=0** ×0/7/42 (239→245: +3 witnessed `*_core`,
  +3 lookahead-only PROOF rules); oracle byte-identical `2189/1867/274/48`; duality 9 lanes; equivalence + combinator
  27/27 + semantic 32/32; ast_shape 221→224. SCOPE: shorthand + property only; POSIX-left + the `-[`-right (`.4.5.a`)
  stay validator-owned. Frontier → **`.4.5.c`** (non-`[` DESCENDING reject to grammar; engine-tier `value_compare`
  codepoint-coercion WIDENING decoding `\x{}`/`\NNN`/`\cX`/`\a`/`\e` — MUST also migrate the `.4.5.a` (`-[`) +
  `.4.5.a.1` (`\v`/`\V`) + POSIX-left cases so the whole class-range family is grammar-owned, THEN delete the
  `find_invalid_char_class_construct` range-check) → `.4.7`..`.4.12` → final `.4` deletion → `.5`.
- **(2026-07-09, session #79)** `.4.5.a.1` LANDED (`PGEN-REGEX-PCRE2-0032`, RELEASED regex slice — release
  `1.1.95`→`1.1.96`, contract `1.1.97`→`1.1.98`, schema `1`, ledger `REGEX-0106`) — the `\v` / `\V` class-range
  accepts-invalid FIX (a genuine correctness fix, sibling of `REGEX-0105`), surfaced by the `.4.5.b` tools-first
  investigation. The vertical-whitespace shorthands `\v` / `\V` were treated as LITERAL range endpoints, so
  `[\v-x]` / `[\V-x]` / `[a-\v]` were accepted where PCRE2 10.47 rejects err 150; two-halved root cause —
  `is_nonliteral_class_escape` omitted `v`/`V` (validator) and `class_range_literal_escape_letter_strict`
  listed `v`/`V` (grammar). FIX makes `\v`/`\V` byte-identical to `\h`/`\H`: dropped `'V'`/`'v'` from the
  range-letter set (members via `class_simple_escape` untouched ⇒ `[\v]`/`[\V]` valid; stops `\v`-range
  generation ⇒ duality-safe) + added `b'v'|b'V'` to `is_nonliteral_class_escape` (err-150 reject). Behavior-CHANGING
  (3 cells flip ACCEPT→REJECT); regenerated `generated/regex_parser.rs`; cert 239 / ast_shape 221 UNCHANGED;
  oracle byte-identical `2189/1867/274/48` (corpus-invisible). Full release-probe matrix == oracle (0
  divergences); duality 9 lanes no new/vanished; equivalence byte-identical; new validator pin
  `rejects_vertical_whitespace_shorthand_class_range_endpoints`. The class-range family stays validator-owned
  pending `.4.5.b`/`.4.5.c`, now over a UNIFORMLY-correct nonliteral family (`d D h H s S v V w W p P`).
  Frontier → **`.4.5.b`** (grammar-migrate the nonliteral class-range family; a negative-lookahead
  `!invalid_class_range` at `class_item`, nonliteral atom set = shorthand `\d\D\h\H\s\S\v\V\w\W` + property
  `\p\P`, NOT single-char escapes) → `.4.5.c` (descending, engine-tier `value_compare` codepoint-widening) →
  `.4.7`..`.4.12` → final `.4` deletion → `.5`.
- **(2026-07-09, session #78)** `.4.5.a` LANDED (`PGEN-REGEX-PCRE2-0031`, RELEASED regex slice — release
  `1.1.94`→`1.1.95`, contract `1.1.96`→`1.1.97`, schema `1`, ledger `REGEX-0105`) — the `-[` / `-||`
  class-range accepts-invalid FIX. A range whose right endpoint began with `[` or `||` inside a NORMAL class
  (`[a-[b]]` descending, `[x-[:alpha:]]` nonliteral, `[~-||]` descending, `[\d-[z]]`) was accepted by the
  released parser (grammar AND validator) but PCRE2 10.47 rejects it — the validator's `scan_char_class`
  gated range detection on the mis-scoped `dash_starts_alt_extended_class_operator` guard (an ALTERNATE
  extended-class `(?[...])` operator, but `scan_char_class` runs only on NORMAL classes). VALIDATOR-tier fix
  (the class-range family stays validator-owned pending `.4.5.b`/`.4.5.c`): guard removed from both branches
  + deleted; new `scan_class_bracket_token` makes `read_substantive_class_atom` classify a `[:..:]`/`[...]`/`[=..=]`
  right endpoint NON-LITERAL. AST-dump PROVED the grammar already forms the range correctly (the investigation's
  grammar-side note was imprecise) ⇒ NO grammar/codegen/generated change (cert 239, ast_shape 221, duality
  UNCHANGED). Oracle NET IMPROVEMENT `2189/1867/274/48` (was `2189/1858/285/46`) — ~11 default-mode accepts-invalid
  fixed; the 2 new false-rejects `[\d-[z]]`/`[\d-||z]` are `alt_extended_class`-modifier corpus cells (a
  non-default mode PGEN does not model), ratchet 46→48 (env v12). Stale `1.1.27` test that locked in the bug
  DELETED. 🔎 NEW `.4.12` opened (standalone collating `[[.a.]]`/equivalence `[[=a=]]` = err 113, still accepts-invalid,
  distinct class). Frontier → `.4.5.b`/`.4.5.c` (grammar-migrate the whole class-range family, then delete the
  validator range checks) → the other hard/two-pass families (`.4.7`,`.4.8`,`.4.9`,`.4.10`,`.4.11`,`.4.12`) →
  final `.4` deletion → `.5`.
- **(2026-07-09, session #76)** `.4.2` LANDED (`PGEN-REGEX-PCRE2-0027`, RELEASED regex slice — release
  `1.1.92`→`1.1.93`, contract `1.1.94`→`1.1.95`, schema `1`, ledger `REGEX-0103`): `\k`/group NAME validity
  is now GRAMMAR-owned — the design-focused session the `.4.2` SCOPING called for. Tool-backed (`pcre2test`
  10.47): name ≤ 128 CODE UNITS (err 148) UNIFORM across every position; code-unit = byte@8-bit /
  code-point@32-bit; RGX Unicode-only ⇒ 128 code points ⇒ pure-grammar `{0,127}` (BOUNDED-QUANT.1), NO new
  primitive. 3 grammar edits: `name` `*`→`{0,127}`; `!"k"` on `simple_escape` + `'k'` dropped from
  `simple_escape_letter_strict` (`.4.1` `\p`/`\P` precedent); `\k'name'` quote branch added to `backreference`.
  `find_invalid_named_escape_or_group_name` + 5 exclusive helpers + `PCRE2_MAX_NAME_SIZE` + 3 tests DELETED
  (11th check migrated, 4th `.4` deletion-prep child; function FULLY retired). NOT byte-neutral — 2 fidelity
  refinements: `\k'name'` shape corrected (shorthand+literals→`backreference`) + multi-byte 65–128 code-point
  names now ACCEPT (was 8-bit-BYTE validator-REJECT), Unicode-only-faithful. VERIFIED tools-first: message-source
  probe 10 malformed `\k` flip VALIDATOR→GRAMMAR-reject both profiles; `\k'n'`→proper backref AST; `\d`→
  `char:d` (`$5`→`$6` correct); 128 ACCEPT/129 REJECT (ASCII); 65×é ACCEPT/129×é REJECT (code-point, =32-bit
  PCRE2). cert 238/238/0 ×seeds 0/7/42; oracle byte-identical `2189/1858/285/46`; duality 9 lanes; differential
  CERTIFIED; ast_shape 219→220; dual lib `887/0`; drift gate green. Frontier → the hard/primitive families
  (`.4.3`,`.4.5`,`.4.7`,`.4.8`,`.4.9`,`.4.10`,`.4.11`) → final `.4` deletion → `.5`.
- **(2026-07-09, session #75)** `.4.4` LANDED (`PGEN-REGEX-PCRE2-0025`, RELEASED regex slice — release
  `1.1.91`→`1.1.92`, contract `1.1.93`→`1.1.94`, schema `1`, ledger `REGEX-0102`) — the escape-in-class
  rejects (`\A \B \C \G \K \N`-unbraced `\R \X \Z \z`) are now GRAMMAR-owned (behavior-NEUTRAL
  validator→grammar migration, the 3rd `.4` deletion-prep child, the 10th compile-contract check migrated).
  Three reach paths closed: 10 guards `!"A"…!"z" !( "N" !"{" )` on both `class_simple_escape` variants
  (`char:$23`/`$17`); `single_byte_escape` dropped from `class_escape_unit` (kept in `escape_unit` for the
  pattern body); `A`/`G`/`z` dropped from `class_range_literal_escape_letter_strict` (range-endpoint
  reachable). `!( "N" !"{" )` keeps `\N{…}` valid. The two `read_class_atom` reject blocks + 3 validator unit
  tests deleted; `parser_registry.rs` pin `regex_class_escapes_reject_at_the_grammar_layer_pcre2_faithfully`
  added. VERIFIED: message-source probe 18 reject forms flip VALIDATOR→GRAMMAR-reject (both profiles), 28
  controls stay ACCEPT (`pcre2test` 10.47 agrees); cert 238/238/0 spf=0 ×seeds 0/7/42; oracle byte-identical
  `2189/1858/285/46`; duality 9 lanes no new signature; equivalence byte-identical; ast_shape aligned
  (manifest `$7`→`$17` / `$13`→`$23`, text-only positional bump; inventory stays 219). NO new rule → cert
  stays 238. Frontier per the standing PNT order → `.4.2` (`\k`/group NAME charset+len) → the
  hard/primitive-needing families (`.4.3`,`.4.5`,`.4.7`,`.4.8`,`.4.9`,`.4.10`,`.4.11`) → final `.4`
  deletion → `.5`.
- **(2026-07-09, session #74)** `.4.6` LANDED (`PGEN-REGEX-PCRE2-0024`, RELEASED regex slice — release
  `1.1.90`→`1.1.91`, contract `1.1.92`→`1.1.93`, schema `1`, ledger `REGEX-0101`) — POSIX character-class NAME
  validity is now GRAMMAR-owned (behavior-NEUTRAL validator→grammar migration, the 2nd `.4` deletion-prep
  child). The class-member `[` literal is guarded by an inline `[:…:]`-posix-shape negative lookahead
  (`class_member_literal`/`class_member_literal_nocaret`), so an unknown name has no fully-consuming parse →
  grammar-REJECT; `is_valid_posix_class_name` + 2 validator tests deleted (`scan_posix_class` recognition
  retained for range analysis). VERIFIED: 33-cell matrix 100% == `pcre2test` 10.47; cert 238/238/0 spf=0
  ×seeds 0/7/42; oracle byte-identical `2189/1858/285/46` (a first `!"]"` PCRE2-exact attempt regressed +1
  false-accept on the escaped-`]` case `[abc[:x\]pqr:]]` — reverted); duality 9 lanes no new signature;
  equivalence + ast_shape (217→219) green; dual lib 891/0. Honest bound (pre-existing): the scan crosses
  escaped/unescaped `]` (like the validator) vs PCRE2's unescaped-only boundary (`[x[:foo]bar:]y]`) — a
  PCRE2-exact `]`-boundary follow-up. Frontier per the standing PNT order → `.4.4` (`\B`/`\K`/`\N`-in-class,
  STRUCTURAL) → `.4.2` (name charset+len) → the hard/primitive-needing families (`.4.3`,`.4.5`,`.4.7`,`.4.8`,
  `.4.9`,`.4.10`,`.4.11`) → final `.4` deletion → `.5`.
- **(2026-07-09, session #72)** `.4` capstone RE-SCOPED (`PGEN-REGEX-PCRE2-0022`, PURE-DOCS — no
  release/contract/schema bump; stays `1.1.89`/`1.1.91`/`1`). 🔎 Tool-backed finding: the `MEMORY`
  "only the start-option POSITION rule remains validator-owned" was WRONG. A message-source probe (the
  parse path rejects with a GRAMMAR message vs a VALIDATOR "…compile contract" message —
  `parser_registry.rs:393-394`) of `validate_regex_compile_contract`'s 58-input pinned reject corpus
  proved **8 check families / 54 inputs are still LOAD-BEARING** (grammar accepts, only the validator
  rejects); only 4 (empty-`\Q\E`-region) are grammar-shadowed. Deleting the validator today = 54
  accepts-invalid PCRE2 divergences. Root of the wrong belief: DUALITY-clean (the generator never EMITS
  these) ≠ VALIDATOR-deletable (a user can HAND-WRITE them). `.4` re-scoped into encode-per-family child
  leaves `.4.1`..`.4.11` (see the SCOPING LOG + [[project_regex_validator_deletion_blocked_load_bearing]])
  THEN a final deletion; several need a NEW parser-agnostic primitive (value-comparison / whole-pattern
  two-pass / contextual). Recommended next actionable slice = `.4.1` (bare property escape, STRUCTURAL,
  low-risk) — a released slice, best in fresh context. Frontier per the standing PNT order → `.4.1` →
  `.4.6`/`.4.4`/`.4.2` (structural) → the hard/primitive-needing families → final `.4` deletion → `.5`.
- **(2026-07-08, session #71)** `.3.23` LANDED (`PGEN-REGEX-PCRE2-0021`, regex release `1.1.88`→`1.1.89`,
  contract `1.1.90`→`1.1.91`, schema `1`, ledger `REGEX-0099`) — the PCRE2 `\Q` QUOTING model made
  first-class (`Q` dropped from `simple_escape_letter_strict`), closing TWO sibling divergence classes with
  ONE root cause: (a) empty-`\Q\E`-quantified accepts-invalid (`\Q\E*` `\Q\E{2}` now REJECT err-109) — the
  `.3.19`-deferred target; AND (b) 🔎 NEW unterminated-`\Q…`-metachar-tail REJECTS-VALID (`\Q)` `\Q(` `\Q[`
  `\Q^` `\Q|` `\Q(?:` now ACCEPT — PCRE2 quotes to end-of-pattern). NEW rules: `unterminated_quoted_literal`
  (a NON-atom quote-to-end `piece`) + `empty_quoted_literal` (a non-quantifiable `zero_width`). Two in-slice
  root-causes tools-first: the leaf's stated empty-quantified blocker (the `\Q`-as-`simple_escape`
  entanglement) AND a cert seed-42 duality break (the generator over-generated `\Q\E{0,0}` when unterminated
  was a quantifiable atom — fixed by the non-atom piece, generation-faithful, no lookahead). Validated
  pre-rebuild by the regex-CERTIFIED interpreter (85/85 vs oracle, 23 intended AST changes). Cert 236/236/0
  spf=0 seeds 0/7/42 (+ 8 more seeds); oracle gate byte-identical `2189/1858/285/46`; equivalence gate ✅;
  duality gate 9 lanes NO new signature; ast_shape 214→217; dual suite 893/0. Full evidence: the `.3.23`
  leaf checklist. Frontier per the standing PNT order → capstone `.4` (delete the validator; owns the
  start-option POSITION duality re-baseline AND the `.3.22` named-reference two-pass check) → `.5`
  (verification).
- **(2026-07-08, session #70)** `.3.22` SCOPED + CLOSED (`PGEN-REGEX-PCRE2-0020`, PURE-DOCS — no release/contract
  bump; release stays `1.1.88`, contract `1.1.90`, schema `1`; ledger `REGEX-0098` **Deferred**). The
  named-reference UNKNOWN-name family — PGEN `1.1.88` ACCEPTS 9 spellings (`\k<zzz>`/`\k'zzz'`/`\k{zzz}` +
  `(?P=zzz)` + `\g{zzz}` + `(?&zzz)`/`(?P>zzz)`/`\g<zzz>`/`\g'zzz'`) that `pcre2test` 10.47 rejects err 115;
  controls (define-then-ref + FORWARD-ref + subroutine) parity-ACCEPT. Tools-first re-verified this session
  (oracle + released probe). Root cause: NO parse-side named-reference inventory (grammar refs ungated; validator
  shape-only; `regex_capture_name` is `@gen_emit_fact`-only). The fix is inherently WHOLE-PATTERN two-pass
  (forward refs LEGAL ⇒ a single-pass `has_fact` would reject `\k<aa>(?'aa'x)`), so it is DEFERRED to capstone
  `.4` (same two-pass class as start-option POSITION); the oracle matrix + encode design are the frozen `.4`
  acceptance spec (leaf SCOPING LOG). NOTE: `\g1`@0-groups (numeric single-digit N<10 Non-Goal, REGEX-0083/0086)
  is a related-but-DISTINCT pre-existing divergence, not this named family. Frontier per the standing PNT order →
  `.3.23` (empty-`\Q\E`-quantified, blocked on the `\Q`-model) → capstone `.4` (delete the validator; owns the
  start-option POSITION duality re-baseline AND now the `.3.22` named-reference two-pass check) → `.5`.
- **(2026-07-08, session #68)** `.3.19` LANDED (`PGEN-REGEX-PCRE2-0017`, regex release `1.1.85`→`1.1.86`,
  contract `1.1.87`→`1.1.88`, schema `1`, ledger `REGEX-0095`) — a quantifier on a **stray `\E`**
  (PCRE2 zero-width but TRANSPARENT, unlike an opaque anchor) now rejects err-109-faithfully, grammar-encoded:
  stray `\E` re-homed out of quantifiable `atom` into a non-quantifiable `zero_width` piece (`'E'` dropped
  from `simple_escape_letter_strict`, positive-exclusion), plus a `piece` ABSORPTION branch
  (`atom zero_width+ quantifier`) that lets a quantifier reach THROUGH the transparent `\E`(s), eliding them
  (PCRE2 delete-`\E` model). 11 accepts-invalid spellings (bare `\E*`/`\E{2}`/`\E\E*`, anchor-blocked
  `^\E*`/`a^\E*`, group/alt-edge `(\E*)`/`|\E*`) fixed; 8 `<atom>\E<quant>` AST semantic-corrections; all
  else byte-identical. Two in-slice adjudications: the leaf's `anchor !quantifier` hypothesis REFUTED
  tools-first by the oracle (anchors opaque, stray `\E` transparent); the full-family design REFUTED by the
  interpreter (empty-`\Q\E` unmasks the `\Q`-as-`simple_escape` model) → empty-`\Q\E`-quantified SPUN OUT to
  `.3.23`. Cert 230/230/0 ×3 seeds (2 new rules witnessed, no gap); dual suite 890/0; oracle gate
  byte-identical (conformance-neutral, `.3.13` precedent). Full evidence: the `.3.19` leaf checklist.
  Frontier per the standing PNT order → `.3.20`–`.3.23` (`.3.20` quantified-verb, needs its relaxed-semantics
  decision + gate-contract re-baseline; `.3.21` LIMIT value range, needs the structural-shape decision;
  `.3.22` named-reference inventory; `.3.23` empty-`\Q\E`-quantified, blocked on the `\Q`-model) → capstone
  `.4` → `.5`.
- **(2026-07-08, session #67)** `.3.18` LANDED (`PGEN-REGEX-PCRE2-0016`, regex release `1.1.84`→`1.1.85`,
  contract `1.1.86`→`1.1.87`, schema `1`, ledger `REGEX-0092`/`0093`/`0094`) — the full PCRE2 brace
  tokenization model grammar-encoded per the `-0015` frozen scoping: value-structural `quant_bound_number`
  (≤65535 by construction; the u32-overflow hole closed), the inline `literal_open_brace` negative-lookahead
  guard (the err-109 position class closed), `brace_ws` (space+tab, oracle-frozen via hex cells) end-to-end,
  the validator narrowed to tab-aware min>max ORDER only (6th migration; two MORE ws-set divergences found +
  fixed in-slice: tab-order accepts-invalid, newline-brace rejects-valid). Duality-gate contract re-baselined
  same-commit (same 2 adjudicated classes, owners `.3.20`/`.4` unchanged — lane/seed shifts only, NO novel
  class); the oracle-corpus normalizer now skips pcre2test `expand`-modifier lines (an ingestion soundness
  defect the ratchet surfaced; baseline env v11, false-reject ratchet EXACT at 46, false-accepts 292→286).
  Cert 228/228/0 ×3 seeds; suites 889/847/768. Full evidence: the `.3.18` leaf checklist. Frontier per the
  standing PNT order → `.3.19`–`.3.22` (`.3.19` zero-width-quantified family; `.3.20` quantified-verb, needs
  its relaxed-semantics decision + the gate-contract re-baseline; `.3.21` LIMIT value range, needs the
  structural-shape decision; `.3.22` named-reference inventory, sequenced after) → capstone `.4` → `.5`.
- **(2026-07-08, session #66)** `STIMULI-SIGNOFF.13.3` LANDED (`PGEN-STIMULI-SIGNOFF-0018`) — the
  duality-hunt gate lane + scaled enumeration that CLOSES the `STIMULI-SIGNOFF.13` node. Regex
  consequence: the hunter-visible residual universe is now PINNED in
  `rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json` — exactly 2 classes, both owned
  here (quantified-verb → `.3.20`; start-option-position → capstone `.4`); a 22,000-sample enumeration
  (16k directed 8 seeds + 6k diverse replay) found NO third class, and `.3.18`'s counted-quantifier
  class stayed latent even at scale (its leaf note stands: the generator CAN emit `a{5,2}`, just rarely).
  The `.3.20`/`.4` closing slices must re-baseline the gate contract same-commit (notes added to both
  leaves). Frontier per the standing PNT order → `.3.18`–`.3.22` below. SAME SESSION, `.3.18` was then
  SCOPED tools-first (`PGEN-REGEX-PCRE2-0015`, PURE-DOCS): the full PCRE2 10.47 brace-tokenization model
  oracle-pinned and 🔎 FOUR NEW released-parser accepts-invalid divergences CONFIRMED (`a{4294967296}`
  validator-u32-overflow hole + the err-109 position family `{2,5}`-at-start / `x|{2,5}` / `a{2}{3}`) —
  full matrix + encode design in the `.3.18` leaf; implementation = the next fresh-session slice.
- **(2026-07-08, session #65)** `.3.13`/`.3.14`/`.3.15`/`.3.16`/**`.3.17`** are DONE (see the leaves +
  enforced checklists above — the live frontier is tracked in `MEMORY.md` + `docs/TASK_TREE.md`). `.3.17`
  closed the LAST hunter-visible scs class via the `STIMULI-SIGNOFF.13.4` generation-side store gates;
  the hunter's sole residual is now the START-OPTION-POSITION class (`E(*UTF16)`, observed seed 0 —
  previously latent, validator-owned position check). 🔎 NEW leaf `.3.22` records the named-reference
  unknown-name family (`\k<zzz>`/`(?P=zzz)`/`(?&zzz)`/`\g{zzz}` PGEN-accepts / PCRE2-err-115) —
  oracle-verified accepts-invalid divergences, hunter-invisible (both PGEN sides agree). Next per the
  standing PNT order: `STIMULI-SIGNOFF.13.3` (gate lane + scaled residual enumeration), then
  `.3.18`–`.3.22` (`.3.20` needs its relaxed-semantics decision; `.3.21` note: the interpreter
  value-constraint mirror is landed, but `.3.16` PROVED the SC-08 `@range` machinery is ATOM-scoped —
  inert on native-body rules of the self-hosted grammar — so `.3.21` needs either a
  digit-width-bounded structural shape or the rule-span value-constraint extension FIRST; pin the u32
  boundary with pcre2test before designing).
- *(historical, 2026-06-08)* `.3.1` (`\u`-family), `.3.2` (`(*verb)` names), and **`.3.7`
  (cert-coverage clean — all 3 causes closed)** are DONE. After `.3.7`, regex DEFAULT cert-coverage `sample_parse_failures` is **0 at most
  seeds** (16→0/seed 0, 17→0/seed 7, 0/count 500); the only remaining residual is the seed-1 `\98495`
  numeric-backreference over-generation, owned by the spun-out **`.3.12`** (a distinct, low-frequency
  generator-fidelity gap unmasked by the spacing fix, NOT spacing). Next candidates, **pending a director
  priority decision**:
  - `.3.12` — numeric-backreference over-generation (drive seed-1 cert-cov → 0). Then the cert-coverage
    lever is fully closed; proceed to GRAMMAR-WELLFORMED Phase H (wire cert-coverage for the other 10
    grammars) toward the director's standing "all parsers cert-coverage clean" ask.
  - `.3.11` (full unrecognized-escape whitelist) and `.4`/`.5` capstone (delete `validate_regex_compile_contract`
    + expose `relaxed` via the embedding API) remain.
  - (historical) `.3.7` — **the cert-coverage lever** (was the frontier; REGEX-SELF-HOSTING done 2026-06-08).
    RE-MEASURED 2026-06-08 (post-self-hosting): `ast_pipeline grammars/regex.ebnf
    --report-certificate-coverage --entry-rule regex --count 200 --seed 0` → `sample_parse_failures=14`
    (up from the pre-self-hosting 3 — NOT an accepted-language regression: oracle byte-identical; the
    self-hosting changed the grammar STRUCTURE so the generator explores different paths and surfaces more
    generator↔parser round-trip gaps). **ROOT-CAUSED into 3 isolated causes (each minimal-repro'd via
    `parseability_probe --parse regex`):** (a) **empty char class** `[]`/`[^]` REJECT (PCRE2: the first `]`
    after `[`/`[^]` is a literal member, so an empty class is unterminated) while `[]]`/`[^]]` PASS — the
    generator emits `[]`/`[^]` because `char_class = "[" negation? class_initial_close? class_body "]"` with
    `class_body = class_item*` allows the (no-initial-close AND empty-body) combination; FIX = a `regex.ebnf`
    char_class change that forbids that combination (require ≥1 member: an initial-close `]` OR ≥1
    class_item), preserving the `{negated, initial_close, body}` AST shape (`[]]` dumps
    `initial_close:true, negated:[], body:[]`); (b) **`(?(R N)` spacing** — `(?(R 1))` REJECTS, `(?(R1))`
    PASSES → word-boundary spacing inserts a space between `R` and the recursion digit; (c) **name spacing**
    — `(?P=a b)`/`(?P=_ _ _)` REJECT, `(?P=ab)` PASSES → word-boundary spacing inserts a space INSIDE a
    `name`. (The `\Q…\E`-with-`]` samples in the failure list are RED HERRINGS — they parse fine.) Causes
    (b)+(c) are LEXICAL-ANNOTATIONS spacing-generator residuals (the `apply_word_boundary_spacing`
    over-insertion, like the earlier `(*VERB )` family); (a) is THIS leaf's `regex.ebnf` fix. Closing all
    three drives regex default `sample_parse_failures` → 0. Highest-value for the "all parsers cert-coverage
    clean" goal.
  - **REGEX-SELF-HOSTING** (NEW, director 2026-06-07): make `regex.ebnf` use ONLY literal `"..."`
    terminals — eliminate every `/.../` regex-literal so the generated regex parser does not depend on
    Rust's `regex` engine (self-hosting; no regex-to-parse-regex circularity). Big refactor (replace
    `digit`/`letter`/`hex` classes / `unicode_char` / `special_char` / `directive_name_relaxed` / etc. with
    literal-built rules). Composes with this tree (`.3.2`'s strict `directive_name` is already
    `/.../`-free). Likely its own task tree once scoped.
  - `.3.11` (full unrecognized-escape whitelist) and `.4`/`.5` capstone (delete `validate_regex_compile_contract`
    + expose `relaxed` via the embedding API) remain.

## Decisions

- `2026-06-07`: PCRE2-faithful-by-default + relaxed opt-out, EBNF-driven, engine last resort
  ([[project_regex_pcre2_faithful_by_default_relaxed_optout]]). Subsumes `EBNF-SOURCE-OF-TRUTH.3` (the
  `\u`/`(*verb)` consumer-path fix) and the regex `[]` empty-class residual; composes with
  [[project_ebnf_is_single_source_of_truth]] (the validator migrates IN and is removed).
- `2026-06-07`: default profile name is the strict/PCRE2 base (relaxed is the additive opt-out), matching
  the PGEN convention that the base grammar is the default and a profile re-admits extras.
- `2026-06-07`: **PCRE2 verification surfaces.** Primary in-repo oracle: `regex_pcre2_compile_oracle_gate`
  (`pcre2test`) — directly proves default-mode accept/reject == PCRE2. Director hint: the external RGX
  bug reports `~/Documents/github/rgx/pgen-issues/PGEN-RGX-0017..0028.yaml` carry the broader PCRE2
  conformance corpus + how-to-run for the RGX PCRE2 conformance test (consult them for the full corpus +
  methodology when ratcheting conformance). The regex corpus bundle (`regex_corpus_bundle/`,
  `make -C rust regex_pcre2_compile_oracle_gate` / `regex_pcre2_textsafe_corpus_gate`) is the tracked
  in-repo PCRE2 corpus surface.
- `2026-06-07` (`-0006`): **`.3.1` is scoped to validator-parity (the 6 letters), NOT full escape
  fidelity.** Tool-backed oracle shows PCRE2 rejects every unrecognized `\<letter>`, but `.3.1` only
  migrates `find_invalid_escape_i` (conformance-neutral). The full recognized-escape WHITELIST is the
  separate, broader leaf `.3.11` (it would subsume `.3.1`). `\I` (PCRE2-rejected but outside the
  validator's set) stays accepted in `.3.1` and is owned by `.3.11`. Per [[feedback_no_workarounds_fix_hierarchy]]
  + targeted-fix discipline ([[feedback_tools_first_no_guessing]]).

## Open Questions

- ~~Profile naming: is the default literally `pcre2` (explicit) or the un-profiled base?~~ **RESOLVED
  (`.2`/`-0006`): explicit `pcre2`** — the codegen profile guard treats `None` as PERMISSIVE
  (`None => true`, enables relaxed-tagged rules), so the default MUST be an explicit named `pcre2`
  profile, not the un-profiled base. Parse side wired in `.2`; generation side rides with `.3.1`.
- #10 `\K`-in-lookaround: can it be expressed with a new parser-agnostic annotation, or is it the rare
  genuine engine case? (Resolve when `.3` reaches it; tools-first.)

## Blockers

- None. Each behaviour-affecting leaf is released-parser work (lockstep + RGX conformance), to be paced.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-06-07` | `.1` | mechanism greps (profiles/predicates/oracle), validator-check enumeration | confirmed feasible |
| `2026-06-07` | `.2` | regex-focused build + cert-coverage (default 3, relaxed 3 = no-op) + lib 614/614 + regex tests 110/0 + clippy source 0 | DONE |
| `2026-06-07` | `.3.1` design (`-0006`) | `pcre2test` 10.47 oracle matrix (6 letters reject in atom/class/class-range; broad unrecognized-escape reject); grammar read (3 catch-alls); profile-guard codegen read (clean backtrack, `None`=permissive); manifest read | DESIGN COMPLETE — found+fixed the omitted 3rd catch-all; spun out `.3.11` (full escape whitelist) |
| `2026-06-07` | `.3.1` impl (`-0007`) | behaviour matrix 15/15 (default rejects 6 / relaxed accepts 6 / controls unchanged); AST shapes preserved; `cargo test --lib` 612/0; `--features generated_parsers` 651/0 (incl. shape-contract + contract failure-samples); clippy strict source ✓; `regex_pcre2_compile_oracle_gate` GREEN + stash-baseline CONFORMANCE-NEUTRAL (OLD≡NEW 46/292/338); cert-coverage default 4 (known residuals)/relaxed 3 | **DONE** — landed; baseline 45→46 (pre-existing drift); surface-neutral, no version bump |
| `2026-06-07` | `.3.2` impl (`-0008`) | verb matrix (default rejects `(*FOO)`/`(*MARKX)`/`(*accept)`, accepts 8 verbs + start-options; relaxed accepts arbitrary; `(*MARK)`/`a(*UTF)` structural-reject both); `cargo test --lib` 612/0; `--features generated_parsers` 651/0; clippy strict source ✓; `regex_pcre2_compile_oracle_gate` GREEN (46/292/338 byte-identical = conformance-neutral); cert-cov default 4→1 (only empty-`[]`; relaxed 5 = empty-class residuals, no verb failures); both book gates GREEN | **DONE** — surface-neutral, no version bump |
| `2026-06-08` | `.3.7` root-cause (`-0009`) | `--report-certificate-coverage --entry-rule regex --count 200 --seed 0` → `sample_parse_failures=14`; `parseability_probe --parse regex` minimal repros isolated 3 causes (empty `[]`/`[^]`; `(?(R N)` spacing; name spacing); `\Q…\E`-with-`]` ruled out as red herrings | ROOT-CAUSE DONE (docs); 14 vs pre-self-hosting 3 = sample-set shift, oracle byte-identical (not a regression) |
| `2026-06-08` | `.3.7` (a) impl (`-0010`) | `char_class` two-alt split (always ≥1 member); `[]`/`[^]` reject + `[]]`/`[^]]`/`[a-z]`/`[]x]`/`[\QxY\E]` pass; AST shapes preserved (`[]]`→initial_close:true; `[x]`→initial_close:[]); `regex_pcre2_compile_oracle_gate` BYTE-IDENTICAL; manifest synced 172→173; self-hosting gate OK (0 `/.../`, 0 `match_regex`); lib 615/0, generated_parsers 654/0, clippy ✓ | **(a) DONE** — empty-class category structurally eliminated; surface-neutral (no version bump); (b)/(c) spacing next |
| `2026-06-08` | `.3.7` (b)+(c) impl (`PGEN-LEXICAL-ANNOTATIONS-0024`) | generator-only `$text`/`@transform` atomicity (intra-rule join suppression + cross-rule cohesion); cert-cov `sample_parse_failures` 16→**0** (count 200/seed 0 ×2), seed 7 17→0, count 500/seed 0 0, seed 1 18→**1** (the distinct `\98495` numeric-backref, routed to `.3.12`); repros `(?(R1)x)`/`(?P=abc)`/`(?P>vx)` pass; lib `--lib` 618/0 (+3 locks); `stimuli_cross_family_platform_gate` ✅; `regex_pcre2_compile_oracle_gate` byte-identical; self-hosting gate OK; strict source clippy clean | **(b)+(c) DONE** — spacing category eliminated; surface-neutral (no version bump). `.3.7` CLOSED; spun out `.3.12` (numeric-backref over-generation, unmasked) |
| `2026-07-08` | `.3.16` impl (`PGEN-REGEX-PCRE2-0014`) | oracle matrix (pcre2test 10.47, value-based + leading zeros); @range-inert adjudication probes (mini-grammar generation + emitted-parser span-transform greps); post-land matrix 31/31 oracle-exact both profiles; ASTs 19/19 byte-identical; duality 5/60→0/60; cert 220/220/0 fully_certified ×3 seeds (spf=0); svpp 74/74/0 ×3; oracle gate byte-identical (1857/46/292/338); broader corpus 0 fails; equivalence gate 4/4; dual-run gate ✅; suites 880/838/760 all /0; self-hosting OK; clippy source ok; both book gates ✅ | **DONE** — structural [0,255] encode (the declared @range design REFUTED tools-first: SC-08 is atom-scoped ⇒ inert on the self-hosted native body); validator check DELETED (5th migration); surface-neutral, no version bump; stale-binary cert incident root-caused (mtime) in-slice |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `PGEN-REGEX-PCRE2-0001` | scoping |
| `.2` design | `PGEN-REGEX-PCRE2-0002` | pinned the explicit-`pcre2`-default wiring plan |
| `.2` | `PGEN-REGEX-PCRE2-0003` | parse-side `pcre2` default (Rust-only, no-op verified) |
| `.3.1` design | `PGEN-REGEX-PCRE2-0004` | bounded `\u{…}` design — SUPERSEDED (flawed: simple_escape catches `\u`) |
| `.3.1` design correction | `PGEN-REGEX-PCRE2-0005` | the real lever is the simple_escape catch-all restructure (still incomplete — 2 catch-alls) |
| `.3.1` design completion | `PGEN-REGEX-PCRE2-0006` | tool-backed (pcre2test oracle); completes the design across ALL 3 catch-alls + recomputed positional refs; spun out `.3.11` (full escape whitelist) |
| `.3.1` implementation | `PGEN-REGEX-PCRE2-0007` | grammar 3-catch-all strict/relaxed split + `unicode_escape` relaxed + generator `pcre2` default (+ codegen-path exemption) + `find_invalid_escape_i` deleted + embedding `pcre2` default + manifest + oracle baseline 45→46 + handoff/book lockstep; conformance-neutral (stash-proven); no version bump |
| `.3.2` implementation | `PGEN-REGEX-PCRE2-0008` | `directive_name` strict (verbs+start-options, longest-first, case-sensitive) / `relaxed` split + validator unrecognized-name reject removed (structural checks kept) + book/contract/parser-families lockstep; conformance-neutral (oracle byte-identical); no version bump; no manifest change |
| `.3.7` root-cause | `PGEN-REGEX-PCRE2-0009` | regex default cert-coverage = 14, root-caused into 3 causes (empty `[]`/`[^]`; `(?(R N)` spacing; name spacing); docs-only |
| `.3.7` (a) char_class | `PGEN-REGEX-PCRE2-0010` | empty-class fix: `char_class` two-alt split (always ≥1 member) → generator can't emit `[]`/`[^]`; oracle byte-identical; AST shapes preserved; manifest 172→173; surface-neutral |
| `.3.7` (b)+(c) spacing | `PGEN-LEXICAL-ANNOTATIONS-0024` (LEXICAL-ANNOTATIONS `.6`) | lexical-token cohesion (generator-only `$text`/`@transform` atomicity); cert-cov 16→0; spacing category eliminated; surface-neutral; spun out `.3.12` (numeric-backref over-generation, unmasked) |
| `.3.16` | `PGEN-REGEX-PCRE2-0014` | numeric-callout [0,255] STRUCTURAL encode (`callout_number` cluster + @transform-span wrapper); `find_invalid_numeric_callout` deleted (5th migration); @range design refuted tools-first (SC-08 atom-scoped); conformance- & surface-neutral (no version bump); duality 5/60→0/60 |

## Changelog

- `2026-07-08`: `.3.16` IMPLEMENTATION DONE (`PGEN-REGEX-PCRE2-0014`, session #64). The numeric-callout
  [0, 255] bound migrated into the grammar — but NOT via the declared `@range` design: the pre-implementation
  mechanism probes REFUTED it (SC-08 value constraints are ATOM-scoped in parse-guard AND generation-sampling;
  the self-hosted grammar has no spanning atom, so `@range` on a native `digits` body is inert on both sides
  — generation-probed). Encoded STRUCTURALLY instead (`callout_number` = leading zeros + optional nonzero-led
  core ≤ 255, `@transform`-span wrapper for the typed-int carrier — the Or-root span-transform exclusion was
  also probe-confirmed and designed around). `find_invalid_numeric_callout` DELETED (5th compile-contract
  migration). Conformance-NEUTRAL (oracle byte-identical 1857/46/292/338) + surface-neutral (19/19 ASTs
  byte-identical) → NO version bump. Duality class closed at the source (generated-callout parser-rejections
  5/60 → 0/60). Cert 217→220/220/0 `fully_certified` ×3 seeds. IMPORTANT downstream design fact: `.3.21`
  (LIMIT `=value` u32 range) is in the SAME class and CANNOT use `@range` as-is either — it needs a
  structural/width-bounded shape or the rule-span value-constraint extension first. In-slice incident:
  a stale debug `ast_pipeline` (predating the regen) made cert read UNKNOWN=3 (`parsed=true
  witnessed_target=false` — the witness side ran the OLD embedded parser); mtime-proven, dual rebuild fixed;
  reinforces [[feedback_verify_sv_parser_regen_mtime]].
- `2026-06-07`: tree created + `.1` scoping done (`PGEN-REGEX-PCRE2-0001`), per the director directive to
  make regex PCRE2-faithful by default with a relaxed opt-out, EBNF-driven.
- `2026-06-07`: `.2` design (`PGEN-REGEX-PCRE2-0002`) pinned the explicit-`pcre2`-default wiring (the
  `None => true` permissive-guard wrinkle); `.2` DONE (`PGEN-REGEX-PCRE2-0003`) — parse-side `pcre2`
  default wired (Rust-only, no-op verified). Frontier → `.3.1` (`\u`).
- `2026-06-07`: `.3.1` DESIGN pinned (`PGEN-REGEX-PCRE2-0004`) — bounded to braced `\u{…}`. **SUPERSEDED
  by `-0005` (DESIGN CORRECTION):** empirically (`\g`/`\a` parse; `\u{41}`/`\uZ` validator-rejected) the
  `simple_escape` catch-all matches `\u`, so gating `unicode_escape` alone is INSUFFICIENT (shifts `\u{…}`
  to `simple_escape`). The real lever is the `simple_escape`/`class_simple_escape` catch-all restructure
  (profile-gate the 6 letters `i F l L u U`: strict-untagged excludes them, `@profiles:["relaxed"]`
  admits them) + `unicode_escape` gate + generator-side `pcre2` default, then remove
  `find_invalid_escape_i`. A core-rule restructure (preserve existing guards + AST shape) → higher-risk
  released slice; careful fresh-context execution.
- `2026-06-07`: `.3.2` IMPLEMENTATION DONE (`PGEN-REGEX-PCRE2-0008`). PCRE2-align `(*verb)` NAMES: split
  `directive_name` into a strict (default `pcre2`) ordered choice of the recognized 8 verbs + 26
  start-options (longest-first for prefix overlaps; case-sensitive) and a `@profiles:["relaxed"]` catch-all;
  removed the validator's unrecognized-name reject (kept the structural checks — MARK-arg, start-option
  position, `=value`, quantified-ACCEPT). Default rejects unrecognized verb names by grammar
  (conformance-neutral — oracle 46/292/338 byte-identical); `relaxed` re-admits arbitrary names. cert-cov
  default 4→1. Surface-neutral → no version bump. Lockstep: regex book `directive_name` + changelog + HTML,
  contract Maintenance-Update addendum, parser-families. DIRECTOR surfaced two cross-cutting goals
  (cert-coverage-clean across all parsers; regex.ebnf `"..."`-only / self-hosting, no Rust regex engine) —
  frontier now pending a priority decision (see Current Frontier).
- `2026-06-07`: `.3.1` IMPLEMENTATION DONE (`PGEN-REGEX-PCRE2-0007`). Executed the completed design: 3
  escape catch-alls split strict/`relaxed`, `unicode_escape` relaxed-gated, generator `pcre2` default
  (+ a `generate_parser` codegen-path exemption so the FULL grammar is always emitted — the default would
  otherwise strip the relaxed rules into fallback stubs, a bug caught + fixed in-slice), `find_invalid_escape_i`
  deleted, embedding regex paths set `pcre2` (was permissive `None`). Conformance-NEUTRAL on the PCRE2
  oracle (stash-baseline: OLD≡NEW 46/292/338) → no version bump (release 1.1.81 / contract 1.1.83 stay);
  oracle baseline corrected 45→46 (pre-existing drift). Lockstep: handoff contract maintenance section,
  regex book escapes/profiles/changelog + regenerated HTML, platform book. Frontier → `.3.2` `(*verb)`.
- `2026-06-07`: `.3.1` DESIGN COMPLETION (`PGEN-REGEX-PCRE2-0006`, docs-only, tool-backed). Ran the
  `pcre2test` 10.47 oracle + read the grammar/validator/profile-gating codegen. **Found the `-0005`
  design was STILL incomplete:** it named only `simple_escape` + `class_simple_escape`, but there is a
  THIRD catch-all — `class_range_literal_escape_letter` (`:486-487`, explicitly lists `F L U I i l u`) —
  that would leak `\u`/`\U`/`\F`/`\l`/`\L`/`\i` in class-range position once `find_invalid_escape_i` is
  deleted. Completed the design across all three catch-alls with recomputed positional refs
  (`simple_escape_strict` `$15`→`$21`, `class_simple_escape_strict` `$5`→`$11`). Also surfaced a broader
  tool-backed fact: PCRE2 rejects EVERY unrecognized `\<letter>` (`\I \J …` → error 103), not just the
  validator's 6 — so `.3.1` is a conformance-NEUTRAL stepping stone and full escape fidelity is a
  WHITELIST (new leaf `.3.11`). Profile naming resolved to explicit `pcre2` (per `.2`); `\K`-in-lookaround
  (#10) still open. Oracle facts recorded as [[reference_pcre2_unsupported_escape_oracle]]. Frontier →
  `.3.1` IMPLEMENTATION.

### `ROUTED-IN` — `regex_parser_family_contract_gate` is RED: the stimuli target-accounting assertion (`closed — routed BACK, premise refuted`)

- **Status: `closed` (2026-07-29, session #221) — NOT because it was fixed here, but because the
  premise on which it was routed here was REFUTED BY MEASUREMENT.** It is owned and fixed by
  `CI-PARITY-GATE-ROT.9`. This entry stays, with the refutation visible, rather than being deleted:
  the mis-route is part of the record.
- ⛔ **WHY THE ROUTING WAS WRONG.** It was filed as *"the regex family's stimuli target-accounting
  MODEL, not gate wiring"*. Measurement says the opposite on both halves:
  - **Not regex.** The defect is in the SHARED closed-loop gate `rust/scripts/ebnf_stimuli_quality_gate.sh`
    and the same run gets the `ebnf` row wrong too (drive-only `55` vs the true `60`). The identical
    stale reader sits in `annotation_stimuli_quality_gate.sh` and `sv_preprocessor_quality_gate.sh`.
  - **Not a model defect.** The regex accounting is CORRECT: the closed loop resolves `1002` of
    `1033` targets and `31` remain — `1002 + 31 = 1033` exactly. The gate was handed `723`, the
    count as of the end of the target DRIVE, discarding the appended witness pass
    (`SV-EXH-PROOF.7.4.3`) that runs after it in the same invocation and resolved the other `279`.
- ⭐ **The assertion this leaf was opened to adjudicate was RIGHT.** Both readings offered at routing
  time — *"the consumer assumes the target set is closed"* and *"`final_targets` may be a recomputed
  non-subset"* — were wrong; the target sets are strictly nested (`gap3 ⊆ gap1 ⊆ gap0`, 0 foreign
  entries) and nothing is dropped from the gap report. Full evidence, timeline and fix in
  `docs/tasks/CI-PARITY-GATE-ROT.md` leaf `.9`.
- ⚠️ **Nothing about `regex.ebnf`, the regex parser or PCRE2 fidelity changed.** This tree's own
  frontier is unaffected.

<details>
<summary>Original routing note, kept verbatim for the record</summary>

- **Status: `todo`** — routed in 2026-07-29 from `CI-PARITY-GATE-ROT.7` with evidence, because it
  belongs to the regex family and not to the gate-wiring flow: no state dir, no artifact hand-off,
  no workflow and no `generated/` dependency is involved. Only the regex stimuli target-accounting
  MODEL is.
- ⭐ **How it surfaced.** `make -C rust SHELL=/bin/bash sota_exit_gate` had never reached the regex
  family — five earlier blockers killed it first. With those fixed the aggregate now runs 4 h 59 m,
  clears 30+ required sub-gates including the entire SV and VHDL blocks, and dies here:

```
==> regex_parser_family_contract_gate (required)   fail
error: stimuli regex target accounting mismatch (723 + 31 != 1033)
```

- **WHERE:** `rust/scripts/regex_parser_family_contract_gate.sh:360` asserts
  `resolved_targets + final_targets == initial_targets`.
- **Measured** (`rust/target/sota_exit_gate/work/ebnf_stimuli_quality_gate/summary.csv`, regex row):
  `initial_targets=1033  resolved_targets=723  final_targets=31  status=pass` — deficit **279**.
- ⭐⭐ **THE PRODUCER SAYS PASS; THE CONSUMER'S MODEL SAYS MISMATCH.** `ebnf_stimuli_quality_gate`
  marks that row `pass`. The failure is the consumer assuming the target set is **closed** — that
  every initial target ends either resolved or still-open. The pipeline runs staged target drives
  (`stage0`/`stage3`, 5,000 `target_attempts`, 3,549 `stage3_successes`) with a recompute step, so
  `final_targets` may be a **recomputed** set rather than a subset of `initial_targets`; if so the
  equality is not an invariant of the pipeline at all.
- ⚠️ **DELIBERATELY NOT ADJUDICATED — the two readings have OPPOSITE fixes**, and guessing destroys
  either a real check or a real accounting bug. This is the same fork `CI-PARITY-GATE-ROT.5` faced
  and refused; that leaf's method is the template — settle it from the CONTRACT'S OWN description of
  what the numbers mean, and from the code that produces them, before touching either side.
- **Provenance:** `git log -S'target accounting mismatch'` → `ef15fac2` (2026-03-17) *"Add regex
  parser-family contract gate"* — the assertion and the gate shipped in the SAME commit, so the
  coupling is original, not drift.
- **Class sweep:** `grep -rn 'target accounting mismatch' rust/scripts/*.sh` → **exactly 1 site**.
  The SV and VHDL family gates make no equivalent assertion, which is itself evidence worth weighing
  when deciding which side is wrong.
- ⛔ **Acceptance must be the aggregate, not the sub-gate**: `sota_exit_gate` has revealed six
  blockers, one per fix, each hidden behind the last, and **no run has ever reached the end** — so
  fixing this one reveals whatever is behind it rather than turning the aggregate green.
- **Evidence:** `docs/tasks/artifacts/ci_parity_gate_rot/sota_exit_gate_after2.txt` (guard marker,
  the failing stage, the measured row, provenance and the class sweep).

</details>

### `ROUTED-IN-2` — the regex family status gate computes `In Progress` against a `Done` tracker row (`todo`)

- **Status: `todo`** — routed in 2026-07-29 (session #221) from `CI-PARITY-GATE-ROT.13`, **with a
  recorded cross-family reproduction check** (the `ROUTING-EVIDENCE` doctrine shipped the same
  session, and this is its first real use — see that leaf's `ROUTING EVIDENCE` section).
- ⭐ **How it surfaced.** `make -C rust SHELL=/bin/bash sota_exit_gate` acceptance run 3 —
  **5 h 05 m, 32 gates entered, 30 ok** — cleared the entire SV and VHDL blocks and
  `regex_parser_family_contract_gate`, then:

```
==> regex_parser_family_status_gate (required)   fail
error: regex tracker alignment mismatch: computed 'In Progress' but tracker says 'Done'
```

- **WHERE:** `rust/scripts/regex_parser_family_status_gate.sh:308` —
  `regex_stimuli_final_target_debt_zero` requires `final_targets == 0`. **Measured: 31.**
- ⛔ **NOT caused by the same session's `CI-PARITY-GATE-ROT.9` fix, checked first.** That fix changed
  `resolved_targets` (723 → 1002), which appears in this gate **only in reporting** (lines 202, 454,
  519, 588) and in no closure criterion. `final_targets` was **31 before and after**.
- **The 31 residuals cluster into named regex features**, from `regex_gap_stage3.json`:
  **backreferences** (`named_backreference`, `numeric_backreference`, `backreference` — 10),
  **subroutine calls** (`subroutine_call`, `subroutine_target`, `named_subroutine_target`,
  `returned_capture_subroutine` — 11), **bracket/brace tokens** (`class_bracket_token(_tail)`,
  `literal_open_brace` — 5). Reasons: **14 `selected_but_failed`, 12 `never_selected`, 5
  `never_hit`** ⇒ ⭐ the generator *tries* the backreference/subroutine constructs and cannot
  produce a witness.
- ⛔⛔ **TWO READINGS, OPPOSITE FIXES — deliberately NOT adjudicated by the routing leaf:**
  **(a)** genuine coverage debt ⇒ close it, or move the tracker row to `In Progress`;
  **(b)** scope drift ⇒ `initial_targets` was **355** when regex earned `Done` (tracker note
  2026-03-28, `final_targets=0`) and is **1033** now, so some residuals may never have been in scope
  for that claim.
- ~~**The deciding measurement, not yet taken:**~~ **TAKEN 2026-07-29 session #222
  (`PGEN-REGEX-PCRE2-0051`) — see the adjudication below.**
- ⚠️ **A `Done` row is currently asserted against a gate that disagrees with it.** Whatever the
  adjudication, that gap should not persist silently — it is the tracker-alignment check doing its
  job, and nothing ran it until this campaign made the aggregate reach it.
- **Evidence:** `docs/tasks/artifacts/ci_parity_gate_rot/sota_exit_gate_after3.txt`.

#### ⭐⭐⭐ ADJUDICATED 2026-07-29 (session #222) — READING (b) CONFIRMED, AND THE TWO READINGS CONVERGE ON THE SAME ACTION

The deciding measurement had been recorded as outstanding across two sessions. Taken now, against
tracked history only (`grammars/regex.ebnf` is tracked; `generated/` is not and was not needed).

**Baseline.** The last `grammars/regex.ebnf` commit at or before the `Done` claim of 2026-03-28 is
`67c2f089` (*"Fix regex layout-sensitive parseability"*, 2026-03-28).

**Measurement 1 — the grammar tripled.** Productions (`^name =`): **88 at the claim → 276 now,
`+188` (+214%)**. That alone accounts for `initial_targets` **355 → 1033**: the target universe is
derived from the grammar, and the grammar is a different, much larger object than the one the claim
was earned against.

**Measurement 2 — 9 of the 10 named residual rules did not exist at the claim.** Present/absent in
`git show 67c2f089:grammars/regex.ebnf`:

| rule | at the `Done` claim | introduced |
|---|---|---|
| `named_backreference` | ABSENT | `620b3d06` 2026-03-29 |
| `numeric_backreference` | ABSENT | `9e7ca180` 2026-05-05 |
| `subroutine_call` | ABSENT | `620b3d06` 2026-03-29 |
| `subroutine_target` / `named_subroutine_target` | ABSENT | `75422cee` 2026-07-11 |
| `returned_capture_subroutine` | ABSENT | `ac2acb36` 2026-04-08 |
| `class_bracket_token(_tail)` | ABSENT | `7ddfd3c2` 2026-07-10 |
| `literal_open_brace` | ABSENT | `c53be8e0` 2026-07-08 |
| `backreference` | **PRESENT** | — |

**Measurement 3 — and the one survivor is not a survivor.** `backreference` carried **2 branches**
at the claim (`"\\" digits` / `"\\k" name_ref`); it now carries **7+** (`numeric_backreference`,
`numeric_backreference_single`, `named_backreference`, and four `\g` forms). ⭐ **The NAME survived;
its target set did not.** Targets are branches, not rule names — so no residual in the 31
corresponds to a target that was in scope when regex earned `Done`.

⇒ ✅ **READING (b), SCOPE DRIFT, IS CONFIRMED. READING (a) IS REFUTED**: the 31 are not a regression
in previously-proven coverage. They are the un-witnessed tail of PCRE2-fidelity features added over
the four months *after* the claim — by this tree's own `.3.18`, `.4.11`, `.4.12` leaves among others.

#### ⛔⛔ BUT THE ACTION IS THE SAME AS READING (a)'s — AND THAT IS THE FINDING

The routing leaf framed these as *"two readings, OPPOSITE fixes"*. Measurement shows they **converge**,
because the standing `DONE-BAR` doctrine — adopted 2026-07-29, i.e. **after** the routing note was
written — settles exactly this case, verbatim: *"`Done` is NOT a snapshot: a family whose
grammar/target universe grew must RE-EARN it (*"it was true in March"* is not a defence). Demotion is
the correct action, not a failure."*

⇒ *"These targets were never in scope for the claim"* is **not a defence of the row; it is the
definition of a stale claim.** The row was earned against 355 targets and is now asserted over 1,033.

- ⛔ **The demotion is NOT taken here.** `DONE-BAR.1` is explicit — *"Do NOT demote rows inside `.1`.
  Audit first, adjudicate second… Demotions land in `.2` with the evidence attached."* This leaf owed
  the **adjudication**; the row movement is `DONE-BAR.2`'s, with this section as its evidence.
- ⭐ **What this unblocks:** `CI-PARITY-GATE-ROT.7`'s next `sota_exit_gate` acceptance run would
  otherwise burn **5 hours** to re-confirm a known, unfixed blocker. The gate is **right** and the
  tracker is **stale**; the aggregate cannot go green until the row moves (or the debt closes), so
  running it before `DONE-BAR.2` is waste.
- 🔜 **Residual owned here, not by `DONE-BAR`:** the 31 un-witnessed targets are genuine generator
  coverage debt for this family (14 `selected_but_failed` ⇒ the generator *tries* backreference and
  subroutine constructs and cannot produce a witness). Closing them is what would let regex re-earn
  leg 1. That is regex-family work and stays in this tree.

**ROUTING EVIDENCE (cross-family reproduction check).** The `final_targets == 0` criterion is regex-
and-family-status specific: `sv_parser_family_status_gate` and `vhdl_parser_family_status_gate` both
**passed** in the same acceptance run 3, so this is not a shared-gate defect being mis-routed — the
mistake `.9` made and this doctrine exists to prevent. The instrument used here was **calibrated
before its numbers were used**: the first production-counter reported **0 productions in the live
grammar**, which is definitively wrong (it matched `:=` where `grammars/regex.ebnf` uses `=`); it was
corrected and required to reproduce a known fact (`named_backreference` at `:573`) before any count
was trusted.

---

### `ROUTED-IN-3` — the regex integration contract is the ONLY family contract with no scope section (`todo`)

- **Status: `todo`** — routed in 2026-07-30 (session #227) from `DONE-BAR.5d`, with the cross-family
  reproduction check recorded below as the `ROUTING-EVIDENCE` doctrine requires.
- **THE MEASUREMENT** (calibrated census
  `docs/tasks/artifacts/done_bar/run_acceptance_boundary_census.sh`, capture
  `acceptance_boundary_census.txt`, calibration 6/6): over the **9** downstream integration contracts
  DERIVED from `docs/contracts/PGEN_*_PARSER_INTEGRATION_CONTRACT.md`, **8** carry the repo's standard
  `## Scope / Non-Goals` section. **`docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md` carries
  none** — pinned as census fact `CAL-3`, so it cannot silently become a different family.
- ⭐ **ROUTING EVIDENCE — does the finding reproduce OUTSIDE the regex family? NO, and that is exactly
  why it belongs here.** The check ran across all 9 contracts, not just regex: PNR, RETURN_ANNOTATION,
  RTL_CONST_EXPR, RTL_FRONTEND, SEMANTIC_ANNOTATION, SYSTEMVERILOG, SYSTEMVERILOG_PREPROCESSOR and
  VHDL all have the section; regex is the sole outlier. So this is **family content**, not a shared
  documentation-template defect — the opposite polarity from `ROUTED-IN`'s premise, which was refuted
  precisely because the defect turned out to be shared.
- ⚠️ **What was deliberately NOT counted, and why the gap is real rather than a naming difference.**
  The regex contract's `## Current Trust Statement` is its closest analogue and does not qualify: it
  states the flavor is *"closure-grade and fit for downstream parser consumption"* and that this
  *"does not automatically cover every regex dialect or every future contract widening"* — a
  **disclaimer about extent**, not a statement of what is accepted or of where acceptance is wrong.
  The contract's other headings are Purpose / Contract Identity / Current Trust Statement / Companion
  Documentation / a long chronology of Maintenance Updates and Release Highlights / Supporting
  Documents / Stable Integration Surface / Build requirements.
- ⭐⭐ **THE UNCOMFORTABLE SHAPE: the family with the MOST evidence discloses the LEAST boundary.**
  regex has ~100 releases, a 2,189-case PCRE2 corpus and three external hardening gates, and it is the
  one contract that never tells a consumer what is out of scope. That is the reverse of what a reader
  would assume from the volume of release notes.
- **Scope when taken up:** add a `## Scope / Non-Goals` section stating the supported flavor surface
  and its non-goals (which dialects are NOT covered, what the `pcre2` default does and does not
  promise), and — separately — decide whether regex should carry an acceptance-boundary disclosure of
  the kind only `systemverilog` has today.
- ⛔ **Sequencing, stated so nobody does it backwards:** `DONE-BAR.5d`'s gate does not exist yet.
  Writing a section to satisfy a gate that has not been designed would fix the *symptom the census
  measured* rather than the disclosure a consumer needs, and would then constrain the gate's design.
  Prefer landing this alongside or after `.5d`'s gate adjudication — and note `.5d` already warns that
  **a heading is not a boundary**, so an empty section would satisfy nothing.

---

### `ROUTED-IN-4` — regex leg-1 debt is larger than the record says: 40 parser rejections, not just 31 targets (`todo`)

- **Status: `todo`** — routed in 2026-07-30 (session #227) from `CI-PARITY-GATE-ROT.7`, with the
  cross-family reproduction check recorded below as the `ROUTING-EVIDENCE` doctrine requires.
- ⭐ **HOW IT SURFACED, and why nobody had seen it:** `sota_exit_gate` acceptance run 4 is the FIRST run
  ever to reach the end, so it is the first in which `regex_parser_family_status_gate` ran to
  completion and published its whole criteria set. Every earlier run died at that gate on the tracker
  alignment mismatch (`.13`), **before** the criteria were computed. `DONE-BAR.2b` cleared the
  alignment by moving the tracker row to `In Progress`; the criteria then became visible.
- **THE MEASUREMENT** (`docs/tasks/artifacts/ci_parity_gate_rot/sota_exit_gate_run4_green.txt`;
  `closure_criteria_satisfied 8 of 11`):

```
regex_family_status_regex_unmet_closure_criteria_json:
  ["stimuli_regex_parseability_parser_rejections_total=40 > 0",
   "stimuli_regex_final_targets=31 > 0",
   "external_corpus_conformance_pass=false (leg3_surface=<none>)"]
regex_family_status_regex_primary_unmet_closure_criterion:
  stimuli_regex_parseability_parser_rejections_total=40 > 0
```

  The gate's own detail for it: *"The parser-backed regex quality surface still records blocking or
  unexplained parser rejections, so parser-backed quality remains bounded debt rather than closed
  proof."*
- ⛔⛔ **THE POINT: the tracked record documents regex's leg-1 debt as `final_targets=31` ONLY.**
  `DONE-BAR` (`.1`/`.2b`/`.5d`), this tree's `ROUTED-IN-2`, and `MEMORY.md` all describe the 31
  un-witnessed targets and say nothing about parser rejections. The gate ranks the **40** rejections
  ABOVE the 31 targets as its primary unmet criterion. ⇒ **closing the 31 would not close leg 1**, and
  any plan built on *"regex needs its 31 targets witnessed to reach `Provisional`"* is incomplete.
- ⭐ **ROUTING EVIDENCE — does the finding reproduce outside the regex family?** A repo-wide
  `grep -rn 'parseability_parser_rejections_total' docs/tasks/*.md MEMORY.md` returns hits for the
  **systemverilog_preprocessor** only (`SV-EXH-PROOF`, at **3** rejections, root-caused there to a
  macro-body/block-comment backtick defect) and **none** for regex. So the *metric* is shared
  infrastructure and is tracked for another family, while **this family's 40 is undocumented** — the
  defect is regex-family debt, not a gate-wiring or metric problem, which is why it lands here rather
  than staying in `CI-PARITY-GATE-ROT`.
- ⚠️ **NOT YET DIAGNOSED, and deliberately not guessed at:** whether the 40 are (a) genuine
  generator⊋parser asymmetry like the preprocessor's 3, (b) target-drive output-filter rejections that
  the gate's own status rule says *may* be retained as diagnostics when `final_targets=0` — note that
  escape hatch is closed here precisely because `final_targets=31`, or (c) something else. The
  `SV-EXH-PROOF` precedent shows how to settle it: shrink each rejection to a minimal reproducer before
  proposing any fix, and ⛔ **never loosen the `==0` precondition.**
- **Scope when taken up:** extract the 40 rejected samples from the family-status gate's state dir,
  shrink them, classify (a)/(b)/(c), then fix at the grammar or generator per the classification. This
  is the second half of what regex needs to re-earn leg 1 alongside `ROUTED-IN-2`'s 31 targets.

### `ROUTED-IN-5` — the PCRE2 oracle records 110 failures as compile failures that are not, and PCRE2's limit and policy refusals have no PGEN decision (`in progress`)

- **Status: `in progress`** — part 1 (the oracle's reader, item (1) of *Owed*) DONE 2026-11-22, `PGEN-REGEX-PCRE2-0053`;
  part 2 (the default-option question, the gate by case and the disposition table, items (2) and (3)) DONE 2026-11-22,
  `PGEN-REGEX-PCRE2-0054`; part 3's first slice (four cells, regex release `1.1.108`) DONE 2026-11-23,
  `PGEN-REGEX-PCRE2-0055`; its second slice (23 cells, regex release `1.1.109`) DONE 2026-11-23,
  `PGEN-REGEX-PCRE2-0058`; its third slice (3 cells, regex release `1.1.110`) DONE 2026-11-30,
  `PGEN-REGEX-PCRE2-0059`; its fourth slice (23 cells, regex release `1.1.111`) DONE 2026-11-30,
  `PGEN-REGEX-PCRE2-0060`; all recorded at the end of this leaf. Part 3 stays open: 113 rows are left in the table,
  all false accepts.
  Routed in 2026-11-20 from `PARSE-DIAGNOSTICS.1` (`PGEN-PARSE-DIAGNOSTICS-0002`), whose `ROUTING EVIDENCE`
  section records that the defect reproduces only in this family's instrument.
- **The director's remark (2026-11-20, verbatim)**: *"some PGEN regex parser rejection can be flagged as a gap or bug, but some
  others shall be carefully analyzed because this might be due to a choice of PGEN regex parser decision. Because I heard the
  PCRE2 made some explicit choice to accept or reject some input patterns. I mean it is not all black or white."* and *"I'm
  talking about some pathological input pattern"*. This refines the tree's goal (PGEN accepts and rejects exactly what PCRE2
  does): PCRE2 is the witness, and where its verdict on a pathological pattern is an implementation limit, a resource cap, an
  option or a deliberate non-support, PGEN's verdict is a decision of its own, written down, not a copy.
- **The defect (reproduced).** `regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py` marks a case `fail` when any
  output line after the pattern, before the next pattern, starts with `Failed:` (line 150), and sets `error_layer` to
  `compile` for every failure (line 222). `pcre2test` also prints `Failed:` for a match-time or substitution error. Of the
  oracle's 580 failures, 40 are substitution errors (`… in replacement: …`) and 70 carry a negative code (PCRE2's compile
  errors are positive; negative codes come from later stages: `-48` no more memory, `-51`, `-34`, `-37`, `-75`, …). The
  local `pcre2test` 10.48 compiles the oracle's case `abc`, recorded as "Failed: error -49 at offset 3 in replacement:
  unknown substring". PGEN accepts 108 of the 110 (`scripts/parse_diagnostics_census.py all`, release probe `bcc36ba11892`),
  so the contract's current tuple counts them among its 262 false accepts, which it calls "the open debt".
- **The second half: PCRE2's own choices.** Among the oracle's positive-code refusals, some are limits or policies, not syntax:
  `125` length of lookbehind not limited, `187` lookbehind too long, `161` subpattern number too big, `105` number too big in
  `{}`, `207` extended class nesting too deep, `199` `\K` in a lookaround (an option since 10.38), `143` duplicate names without
  `PCRE2_DUPNAMES`, `137` / `113` / `171` deliberate non-support. A first cut by error number (to be read case by case) finds
  PGEN accepting some cases of a class and refusing others of the same class (unbounded lookbehind: 10 accepted, 6 refused),
  which reads as no decision having been taken.
- **Owed.** (1) The normalizer: a case fails to compile only on the compile result printed right after the pattern (a
  positive code); a later stage's failure is recorded as such and leaves the compile comparison. (2) A disposition per
  divergent case, three outcomes: a PGEN defect (fixed), a decided divergence (PGEN's own limit or policy, with its reason in
  the contract and the regex book), not comparable (no compile verdict). (3) The tuple re-derived (the `REGEX-ORACLE-ANCHOR-SYNC`
  doctrine keeps its copies in step) and the gate's ceilings pinned to the cases by id, not only to counts, if they are counts
  only (read the gate first: from the lines read, it checks totals and prints one example case).
- **Tier.** The instrument (OPS) for (1) and (3); FAMILY (the regex grammar and contract) for each decided divergence.
- ➕ **What `Done` needs here, and who decides (agreed with the director, 2026-11-20, `PGEN-REGEX-PCRE2-0052`).** The three-leg bar
  holds as written; regex lacks the decisions that make leg 3 decidable. (a) The reference and its version are named (the
  corpus is frozen at `pcre2test` 10.47; a version bump is a re-adjudication, never silent). (b) The scope: the pattern's
  syntax and its compile-time errors; matching, substitution and the test harness's memory or API failures are out; a
  compile option that changes the syntax (extended mode, `alt_extended_class`) is modelled or its cases are declared not
  comparable by name (1,521 of the 2,189 cases carry options). (c) A rule per class of pathological pattern, not per case:
  limits that are part of the pattern language (a `{}` count, a group number, a lookbehind length) as PCRE2; resource
  failures not comparable; a switchable PCRE2 policy as PCRE2's default, the switch being the relaxed profile; deliberate
  non-support refused as PCRE2 does. (d) The pass: every case matches, or is a decided divergence with its reason in the
  contract and the regex book, or is not comparable and held under a recorded ceiling (the mechanism `DONE-BAR.3f` gives
  SystemVerilog); zero undecided, zero open defects; that table becomes the register's `leg3_surface` for regex (check first
  whether `DONE-BAR` already owns declaring it). I classify the cases and propose the class rules; the list of decided
  divergences amends the director's PCRE2-faithful-by-default directive, so it goes to the director once, as a short dialect
  statement, and the per-case rulings follow from it.
- ➕ **The consumers (the director, 2026-11-20: "PGEN regex is already integrated in RGX … And RGX is now integrated in
  LINKEDSPEC project and used by its Rust backend").** Read in RGX, read-only: PGEN is its submodule `subs/pgen`, pinned at
  `d9d41c28d` (2026-07-21), and it calls `pgen::embedding_api::parse_grammar_profile_named("regex", "regex_default", …)`;
  regex has had one release since that pin (`1.1.106` to `1.1.107`, verdict-neutral), so both consumers run today's
  verdicts. Each outcome of this leaf is therefore sorted by direction before it ships: a widening (PGEN accepts what it
  refused) is compatible; a narrowing (PGEN refuses what it accepted, the likely bulk of the 154 compile errors it accepts)
  is correct and breaking for any consumer pattern among them, so it ships as a released regex slice with a contract
  version, a release note naming each moved class with an example, and the relaxed profile as the way to keep the old
  verdict while patterns are fixed. PGEN writes the note; when RGX moves its pin is RGX's decision (no write crosses the
  repository boundary).

#### `ROUTED-IN-5`, part 1 — the oracle's reader reads the input as `pcre2test` does (DONE 2026-11-22, `PGEN-REGEX-PCRE2-0053`)

- **What was wrong, beyond what the leaf named.** The leaf named one defect: a later stage's `Failed:` line read as a compile
  error. Reading the vendored manual of the pinned release (`regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/doc/html/pcre2test.html`,
  PATTERN SYNTAX) showed a second, upstream of it: "A pattern line must start with one of the following characters" (fifteen
  delimiters) and "A regular expression may be continued over several input lines". The normalizer took a pattern only on a
  line that begins with `/` and closes on that line. In `testinput2` it found 2,239 of the 2,311 patterns (52 use `"`, `'`,
  `%` or `-`; 20 written with `/` run over several lines), and it gave the `Failed:` line of a pattern it missed to the pattern
  before it. A third: `FAILED_RE` never matched `error N at offset M`, so no row carried its error code.
- **The reader now.** `regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py` reads the input by the manual's rules
  (its header quotes each sentence) and reads the verdict by walking input and expected output in step: `pcre2test` echoes
  every input line, so the lines between the echo of a pattern's last line and the echo of the next input line are what
  compiling it printed. A positive code there is the compile error (code, offset and message are fields of the row); a
  negative code or a failure `in replacement` is a later stage's, recorded as `expected.later_stage`, and the pattern compiled;
  a `** ` line there means `pcre2test` refused the line and compiled nothing, and the case is declined as
  `no_compile_verdict`. `--self-test`: 23 checks on texts the test writes (each delimiter rule, a pattern over two lines, the
  backslash after the closing delimiter, the three `Failed:` forms, a refused line, subjects after `#pop`, three controls). The
  oracle gate runs it as its first stage, and `scripts/check_corpus_census.sh regex` on every commit.
- **The population.** 2,311 patterns, both files; 2,256 cells (1,783 compile, 473 fail, each failure with a positive code); 55
  declined and named: 44 by a modifier under which the raw text is not what is compiled (`hex` 24, `literal` 15, `expand` 5),
  9 lines `pcre2test` refuses, 2 not UTF-8. 110 cells compiled and failed at a later stage. Before: 2,239 detected, 2,189
  cells (1,609 / 580), 50 declined.
- **Two witnesses, neither the reader itself.** (1) The local `pcre2test` 10.48 run on `testinput2`: the reader gives the
  same verdict, code, offset and message on all 2,311 cases as on the frozen 10.47 `testoutput2`. (2) Every pattern alone,
  no subject, one block each, run by the same tool: 2,311 of 2,311 verdicts equal, and its output holds 482 lines `Failed:
  error` with a positive code, the count of `fail` verdicts before the declined cases are taken out (473 cells + 9 declined
  by a modifier). The second does not depend on how a subject's lines are paired.
- **The tuple, on one probe build** (`rust/target/debug/regex_corpus_probe`, both oracles): the old oracle reads
  `2189/1879/262/48`, the published tuple; the corrected one `2256/2053/153/50`. Case by case: of the 262 false accepts 113
  left (107 compiled with a later-stage failure, 4 carried a missed pattern's failure, 2 lacked the backslash that follows
  their closing delimiter and are refused with it) and 4 came with newly found patterns (lines 4617, 4709, 5095, 6352); of the
  48 false rejects 2 left (lines 5722 and 6637: `pcre2test` refuses their modifier list) and 4 came (4736, whose recorded
  failure was another pattern's; 5054 and 5057, `\K` in a lookaround under `allow_lookaround_bsk`, whose failure was the
  substitution's; 5347, a new pattern). Among the 2,184 cases both oracles hold, 114 verdicts moved from fail to ok and none
  from ok to fail.
- **The gate.** `regex_pcre2_compile_oracle_lightweight_v0.env` v13: cases 2256, ok 1783, fail 473, and the four bounds at the
  measured values (2053 / 203 / 153 / 50): a ratchet, where v12 kept a margin of 22 matches and 25 false accepts.
  `scripts/check_regex_oracle_anchor_sync.sh` reads the cell count from that file, where it held the literal 2189.
  `scripts/parse_diagnostics_census.py` reads the offset as the row's field (`regex`: 2,256 inputs, 370 refused).
- **The 50 false rejects.** 47 carry a modifier under which `pcre2test` reads another syntax than PCRE2's default
  (`allow_lookaround_bsk` 16, `allow_empty_class` 11, `alt_extended_class` 9, `extra_alt_bsux` or `alt_bsux` 7,
  `alt_verbnames` 3, `bad_escape_is_literal` 1): the cell does not ask the default profile's question. 3 carry none and are
  defects of the parser: `[:a[:abc]b:]` (line 3444), `[[:\\](?'abc')[a:]` (4736) and the pattern at line 5387.
- **The 153 false accepts, by PCRE2's error code** (the gate's `observations.jsonl` joined with the oracle's rows; in
  brackets, the cells of that code PGEN refuses as PCRE2 does): `115` reference to a non-existent group 37 [18]; `213` 12
  [0], `209` 4 [0], `208` 4 [4], `216` 4 [1], `207` 5 [0], `211` 3 [3], `214` 2 [1], `212` 1 [2] of the extended class;
  `125` lookbehind length not limited 11 [6], `187` lookbehind too long 5 [0], `200` 2 [0], `135` 1 [0]; `219` 8 [0], `142`
  2 [8], `157` 1 [0] of `\g` and names; `103` 5 [1], `137` 5 [5], `178` 3 [3], `155` 2 [0], `102`, `168`, `198` one each of
  escapes; `143` duplicate names 4 [0], `165` 1 [0], `154` 1 [0], `161` number too big 4 [5], `126` 2 [0]; `116` 3, `133` 2,
  `119`, `188`, `201`, `203` one each, set by the test's own modifiers (a length limit, a nesting limit, a null pattern);
  and `114` 2 [12], `150` 2 [25], `194` 2 [1], `106`, `111`, `112`, `122`, `140`, `160` one each.
- **What part 1 does not do.** 1,521 of the old cells carried modifiers, and a cell's verdict is PCRE2's under those
  modifiers while PGEN's default profile reads the default syntax. The comparable question is each pattern under PCRE2's
  default options. Measured in scratch with the local 10.48 (not yet a tracked instrument): 133 of 2,263 patterns change
  verdict or code without their modifiers.
- **Next, in this leaf.** Part 2: the default-option surface as a tracked record (the cases whose verdict or code under
  default options differs from the one under their modifiers, adopted by a verb no gate runs, with the tool's version and
  its qualification: it reproduces the frozen output's 2,311 verdicts; verified where such a tool is installed), the gate
  held to cases by id, and the three-outcome disposition table. Part 3: the parser. Every remaining false accept is a
  compile error of PCRE2 under default options, so by rule (c) each class is refused as PCRE2 refuses it: narrowings, shipped
  as released regex slices with a note for the consumers and the relaxed profile; the three false rejects above are
  widenings.
- **TOOLBOX acceptance checklist** (the instrument is the change; no grammar, Rust or generated byte):
  - [x] **REPRODUCE / ISSUE** — at `ab590a176`: `python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py`
    prints `"cases_emitted": 2189` with 1,609 ok and 580 fail; `grep -c '^"' regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/testdata/testinput2`
    counts 40 lines that begin a pattern with a quotation mark, none of them a row; row `line_5335` (the pattern `//`) holds
    error 128 of the next pattern, `"(?(?C))"`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `git ls-files regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py` at
    `ab590a176`: `parse_spec_bytes` (line 77) returns a pattern only when the line starts with `/` and its closing `/` is on
    that line; `extract_output_specs` (line 150) marks `fail` on the first `Failed:` line before the next such line,
    whatever its code; `FAILED_RE` (line 36) has no `at offset` form. The manual of the pinned release gives the input's
    rules (quoted in the reader's header).
  - [x] **ADDRESSED (verified)** — the self-test, 23 of 23; the two witnesses above (2,311 of 2,311 twice, and the count 482);
    `make -C rust regex_pcre2_compile_oracle_gate` passes on v13 with `2256/2053/153/50`; `bash scripts/check_corpus_census.sh
    regex` and `bash scripts/check_regex_oracle_anchor_sync.sh` pass on the same tuple.
  - [x] **NO REGRESSION** — the parser is byte-identical (no grammar, Rust or generated byte in the commit): the same probe
    build reads the published `2189/1879/262/48` on the old oracle; among the 2,184 cases both oracles hold no verdict moved
    from ok to fail; `python3 scripts/parse_diagnostics_census.py self-test` 26 of 26; `bash scripts/check_doctrines.sh` on
    the staged set.

#### `ROUTED-IN-5`, part 2 — each pattern is asked under PCRE2's default options, and the gate holds every divergence by case (DONE 2026-11-22, `PGEN-REGEX-PCRE2-0054`)

- **The question was not the parser's.** A cell held PCRE2's verdict under the modifiers the test file gives the pattern, and
  1,617 of the 2,311 patterns carry some. `dupnames`, `alt_extended_class`, `allow_empty_class`, `extended` and others change
  the syntax PCRE2 reads; `stackguard`, `parens_nest_limit` and `max_pattern_length` set a limit the test wants to hit. PGEN's
  default profile reads PCRE2's default syntax. So 47 of part 1's 50 false rejects were patterns asked under a modifier, and
  36 patterns with two groups of one name counted as matches, because the file compiles them under `dupnames`.
- **The cell now.** `expected` is PCRE2's verdict on the pattern text under default options; `expected.verdict_source` says
  where it comes from: `expected_output` (the pattern has no modifier, 694 cells), `expected_output_same_under_default_options`
  (it has some and reads the same without them, 1,459), `default_options_record` (156). `expected.own_options` keeps what the
  expected output holds. A modifier is no reason to decline a pattern under this question, so the 53 cases part 1 declined
  for one are cells: 2,309 cells, 2 declined (not UTF-8).
- **The record.** `regex_corpus_bundle/manifests/pcre2_default_option_verdicts.tsv`: 156 rows, one per pattern whose verdict,
  code or offset under default options is not the expected output's, with the tool's version, the digests of the two test
  files and the qualification. It is an *adopted record* (`docs/decisions/project_generated_artifacts_stay_out_of_git.md`: a
  command a person runs only to adopt a value acts as that person's hand): `--adopt-default-options` writes it and no gate
  runs that verb. The verb runs the tool twice: on `testinput2` as it is, where it must give the expected output's verdict,
  code and offset on every pattern (the qualification: 2,311 of 2,311), then on every pattern alone with no modifier and no
  command line. `--verify-default-options` measures again and prints `VERIFIED`, `DIFFERS` or `NOT VERIFIED HERE` (no tool, or
  a tool that does not reproduce the expected output); the oracle gate runs it, and only `DIFFERS` stops the gate. The
  normalizer refuses a record adopted for another test file (the digests) and a row adopted against another verdict of the
  expected output. None of the 694 patterns with no modifier reads differently once the file's command lines (`#forbid_utf`,
  `#newline_default`) are dropped: for them the expected output of 10.47 is the answer, with no tool.
- **Whose word the 156 rows are: 10.48's, not 10.47's.** The host has `pcre2test` 10.48 (`PCRE2 version 10.48 2026-08-31`). It
  reproduces 10.47's expected output on all 2,311 patterns under their own modifiers, and the record says so in its header.
  The reference is pinned at 10.47, and rule (a) above says a version bump is never silent: **owed, the same measurement by a
  10.47 build.** I downloaded the release's source (`pcre2-10.47.tar.bz2`, sha256 `47fe8c99461250d42f89e6e8fdaeba9da057855d06eb7fc08d9ca03fd08d7bc7`;
  its `testinput2`, `testoutput2` and manual are byte-identical to the vendored copies) and the session's permission
  classifier refused the build. I did not work around it. With the director's go: build it under `rust/target`, run
  `--verify-default-options --pcre2test <that build>`, and adopt again from it if a row differs.
- **The gate holds each divergence by case.** `rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv`:
  one row per mismatching cell (the pattern's line, the kind, PCRE2's code, a class, a disposition, a note).
  `scripts/check_regex_oracle_divergences.py check` holds the run's mismatches equal to the rows: a mismatch with no row
  stops the gate, and so does a row whose divergence was closed, which leaves in the commit that closed it. Its self-test:
  10 checks. `scripts/check_regex_oracle_anchor_sync.sh` holds the table's counts equal to the published tuple on every
  commit, with no run of the parser.
- **The tuple, one probe build:** `2256/2053/153/50` on part 1's oracle, `2309/2143/162/4` on this one. Of the 50 false rejects
  46 left and none came. Of the 153 false accepts 30 left (an error only a modifier caused: a nesting or length limit, a null
  pattern, an operator of `alt_extended_class`, a verb name under `alt_verbnames`) and 39 came (the file compiles them under a
  modifier and PCRE2 refuses them by default: `143` two groups of one name 36, and one each of `137`, `103`, `200`). The 53
  new cells all match.
- **The disposition table: 166 rows, each a defect.** The three outcomes of *Owed* (2): a defect (the row, disposition
  `defect`), a decided divergence (disposition `decided_divergence`, with its reason; none today), not comparable (the 2
  declined patterns). By the rules of (c), every false accept is a compile error of PCRE2 under default options, so each is
  refused as PCRE2 refuses it:

  | class | rows | PCRE2 codes (rows) | rule of (c) |
  |---|---|---|---|
  | `references_and_names` | 85 | `143` two groups of one name (41), `115` reference to a group that does not exist (36), `161` number too big (4), `126` relative zero (2), `154` DEFINE with two branches (1), `165` two names for one number under <code>(?&#124;</code> (1) | `143`: a switchable policy, as PCRE2's default, the relaxed profile being the switch; the others: the pattern language |
  | `extended_class` | 25 | `213` (12), `216` (4), `207` nesting deeper than 15 (3), `114` (2), `214` (2), `122` (1), `209` (1) | the pattern language of `(?[…])`; `207` a limit that is part of it |
  | `escapes` | 19 | `103` (6), `137` (6), `178` (3), `155` (2), `102` (1), `168` (1) | `137` deliberate non-support, refused as PCRE2 does; the others: the pattern language |
  | `lookbehind_length` | 18 | `125` not limited (10), `187` too long (5), `200` branch too long (2), `135` too complicated (1) | limits that are part of the pattern language, as PCRE2 |
  | `g_and_name_syntax` | 11 | `219` (8), `142` (2), `157` (1) | the pattern language |
  | `other_syntax` | 4 | `194` (2), `111` (1), `112` (1) | the pattern language |
  | `refused_valid` | 4 | lines 3444, 4736, 5387, 7411 | PCRE2 compiles them: widenings |

  One row may yet become a decided divergence: `135` (lookbehind too complicated) is PCRE2's own give-up on a pattern its
  length analysis cannot follow; if PGEN's analysis cannot decide the same patterns, that is the one line of the dialect
  statement. It stays `defect` until part 3 measures it.
- **What part 3 is.** The parser, class by class, cheapest sound mechanism first (the grammar's facts and final predicates
  where it already owns names; the validator for lengths). Each class is a narrowing for RGX and LINKEDSPEC except
  `refused_valid`: a released regex slice with a contract version, a note naming the class with an example, and the relaxed
  profile keeping the old verdict. The rows leave the table in the commit that closes them.
- **TOOLBOX acceptance checklist** (instruments and a policy table; no grammar, Rust or generated byte):
  - [x] **REPRODUCE / ISSUE** — at `51a3cfc66`: the oracle's row for line 1484, `^((?P<A>a1)|(?P<A>a2)b)` with the modifiers
    `I,dupnames`, says `"parse": "ok"`; `printf '/^((?P<A>a1)|(?P<A>a2)b)/\n' | pcre2test` prints `Failed: error 143 at offset
    18: two named subpatterns have the same name (PCRE2_DUPNAMES not set)`; PGEN accepts the pattern, and the cell counted as
    a match. The gate's summary held four counts and no case.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `git ls-files regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py` at
    `51a3cfc66`: `build_case` writes `expected.parse` from the verdict `read_verdicts` reads in `testoutput2`, which is
    PCRE2's under the pattern's own modifier list (`compile.options`), and `normalize` declines a pattern for a modifier.
    `rust/scripts/regex_pcre2_compile_oracle_gate.sh` compared four totals of `summary.json` with the policy file's bounds.
  - [x] **ADDRESSED (verified)** — the normalizer's self-test, 31 of 31 (eight checks and three controls on the question and
    the record); `--adopt-default-options` then `--verify-default-options`: `PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156
    patterns=2311`; `make -C rust regex_pcre2_compile_oracle_gate` passes on v14 with `2309/2143/162/4`, its stages
    `divergences_by_case` (`REGEX-ORACLE-DIVERGENCES: OK rows=166 false_accept=162 false_reject=4`) and
    `verify_default_options` included; `python3 scripts/check_regex_oracle_divergences.py self-test`, 10 of 10; the anchor
    and census checks pass on the same tuple.
  - [x] **NO REGRESSION** — the parser is byte-identical (no grammar, Rust or generated byte in the commit): one probe build
    reads `2256/2053/153/50` on part 1's oracle and `2309/2143/162/4` on this one; the 53 cells that are new all match;
    `python3 scripts/tracked_inventory.py`: `unclassified=0` with the two new data files classed; `python3
    scripts/parse_diagnostics_census.py self-test` 26 of 26; `bash scripts/check_doctrines.sh` on the staged set.

#### `ROUTED-IN-5`, part 3, first slice — a POSIX token's boundary, `[:x:]` where a class would open, a condition's invisible items (DONE 2026-11-23, `PGEN-REGEX-PCRE2-0055`, regex release `1.1.108` / contract `1.1.111`, ledger `REGEX-0117` to `REGEX-0119`)

- **What closed.** Four rows left the divergence table: the false rejects at lines 3444, 4736 and 5387 of `testinput2`, and
  the false accept at line 913. The tuple reads `2309/2147/161/1` where it read `2309/2143/162/4`. The fourth false
  reject, `(?[ []] ])` at line 7411, stays: inside `(?[…])` a nested class that begins with `]` is refused, and the
  extended class has no grammar of its own yet (`extended_class_content = extended_class_element*`), which is also the 25
  false accepts of the class `extended_class`. They go together, next.
- **The four refusals were the grammar's.** `rust/target/debug/ast_pipeline grammars/regex.ebnf --interpret-parse <file>`
  (the interpreter: the grammar alone, no validator) gave each pattern the released probe's verdict and position:
  `furthest_position=5`, `3`, `7`, `6`. A scratch harness then put lists of patterns through three readers: `pcre2test`
  under default options, the interpreter on a grammar file, and a probe. On the released grammar 21 of 31 POSIX-token
  patterns and 16 of 21 condition patterns agreed with `pcre2test`.
- **`REGEX-0117`, the token's boundary (a widening, both profiles).** PCRE2 decides whether a `[` followed by `:`, `.` or
  `=` begins a POSIX-syntax item with one scan, `check_posix_syntax` (`src/pcre2_compile.c` of 10.47, line 2506, read in
  the release's source): from the character after the terminator, while two characters are left, a backslash before `]`
  or before a backslash skips both; a `]`, or a `[` followed by the terminator, ends the scan with NO; the terminator
  followed by `]` ends it with YES. The grammar's `:` scan ran to the first `:]` across anything (the bound its own
  comment recorded since `REGEX-0101`); the `.` / `=` scans crossed a `]` that follows `\\`. One scan now serves the
  three: `class_posix_token_tail` beside `class_bracket_token_tail`. `rust/src/regex_compile_validation.rs`'s
  `scan_posix_class` is the same function. Accepted now, as PCRE2: `[:a[:abc]b:]`, `[[:\\](?'abc')[a:]`,
  `[x[:foo]bar:]y]`, `[[:al[:alpha:]]`, `[a[:]b:]`, `[[.a\\].]]`, `[[=a\\]=]]`.
- **`REGEX-0118`, error 112 (a NARROWING of the default profile, with its opt-out).** Where a class would open, a `[`
  followed at once by a `:…:]` token is no class (`src/pcre2_compile.c`, line 3934). `[:x:]`, `[:alpha:]`, `[:a-z:]`
  and `a[:x:]b` are refused under `pcre2` and read as before under `relaxed`, with the tree of `1.1.107`. The grammar's
  form is the fifth one tried. Each of the first four failed on a measurement, and each failure is a rule for the next
  profile-gated rule (knowledge card
  `a-narrowing-with-an-opt-out-profile-gate-a-positive-alternative-and-give-the-gate-the-other-profile`):
  1. **The guard's rule gated to `pcre2`** (`!rule`, `rule` with `@profiles: ["pcre2"]`): `[:x:]` stayed refused under
     `relaxed`. The engine evaluates a negative lookahead with profile gates off, by design
     (`ENGINE-UNIVERSAL-SERVICES.46` (c): a narrower profile must not accept more).
  2. **A fourth alternative of `char_class` that was a `relaxed`-only rule parsing the class body.** Right verdicts; the
     certificate under `relaxed` read `UNKNOWN=1` (the generator does not steer a body towards a lookahead, and a rule's
     own `@sample` stands down when the reach plan descends through that rule, `rust/src/ast_pipeline/stimuli_generator.rs`);
     a child rule for the body with `@sample: ":x:"` gave `UNKNOWN=0`, and every gate passed. Then the performance run:
     +3.04 % pooled geomean against a probe of this commit's parent, +12.76 % on the 506 patterns that hold a `[`. Read
     in the generated parser: a rule gated to a profile is outside the generator's fused graph, and each rule it
     references loses its value-only build. Thirteen `cascade_build_value_class_*` functions, the class-body chain from
     `class_body_nonempty_nocaret` down to `class_literal`, had become node-building `cascade_build_class_*`.
  3. **A guard rule `!class_posix_token_tail | class_open_posix_kept`, the second a `relaxed`-only rule
     `&class_posix_token_tail`.** No generated function of `1.1.107` changed its form; the certificate under `relaxed` read
     `UNKNOWN=1` again: a rule that consumes nothing and is on the parsing path under one profile cannot be witnessed.
  4. **The same guard with the gated rule read inside a positive lookahead** (`class_open_posix_kept =
     class_posix_token_tail`, the guard's second alternative `&class_open_posix_kept`). A positive lookahead keeps the
     profile gate, and a rule read in lookaheads only is certified by proof: `UNKNOWN=0` under both profiles, every gate
     passed. Performance: +1.14 % pooled, +6.55 % on the 506 patterns with a `[`. Read in the generated parser: the
     guard entered the scan through `parse_class_posix_token_tail()`, the full-frame method (recursion guard, call
     counter, semantic transaction, memo), at every class open. The gated rule references the scan, so the scan had
     become an entry point of the fused graph and is entered by its method from inside the graph too.
  5. **The released form.** `char_class` has a fourth alternative, `"[" &class_posix_token_tail &class_open_posix_kept
     class_body_nonempty_nocaret "]"`, and the gated rule is `class_open_posix_kept = ":" -> true`: it references
     nothing and reads the `:` the scan before it has just proved. The scan is internal to the fused graph with a
     value-only build; where no token follows the `[`, the fourth alternative fails on the scan and no method is
     entered. Generated functions against `1.1.107`'s: none gone, four new.
- **`REGEX-0119`, the condition's invisible items (a widening, both profiles).** PCRE2 skips an empty quote `\Q\E` and a
  stray `\E` between a condition's callout and the assertion that must follow. `condition_callout_assertion` reads
  `zero_width*` there; the tree keeps `callout` and `assertion` as before.
- **No gate script asked for the `relaxed` profile.** At `0a14f331c`, `git grep -n -e '--grammar-profile relaxed' -e
  '--profile relaxed' 0a14f331c -- rust/scripts rust/Makefile scripts .github | wc -l` prints 0: the profile was
  exercised by a few unit tests of `rust/src/parser_registry.rs` alone, and no oracle, certificate or corpus ran under
  it. Part 3 leans on that profile, so the oracle gate has it now: `regex_corpus_probe` takes
  `--profile NAME`; the gate runs the cells a second time under `relaxed`; `scripts/check_regex_oracle_divergences.py
  relaxed` holds that `relaxed` refuses nothing the default profile accepts, and that every row of
  `rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv` (a cell a release narrowed; one row, line 913) is
  refused by PCRE2 with the row's code, refused by default, and accepted under `relaxed`. Its self-test has 17 checks, 7 of
  them on this verb.
- **The dual-run envelope held without a new ceiling.** Twice a placement of the gated rule read 40 against the ceiling 38: the meta-parser
  generated from `ebnf.ebnf` binds a leading `@` line to the rule before it when that rule's last alternative has no `->`
  (`LANG-CAPABILITY-AUDIT.10.14`), and each such line is a pair of rows. Attributed by content each time
  (`ebnf_dual_run_diff --envelope-differential` under `PGEN_ENVELOPE_DUMP_ALL=1`, the grammar before and after, one tool
  build: one new pair, one row's carrier renamed). The gated rule stands right after `class_initial_close = "]" -> true`,
  and the envelope reads 38.
- **The duality gate's contract: one lane's pin removed, and the break it names is not closed.** Lane
  `regex_scaled_seed7` held one pinned signature (`Parser did not consume full input at position #`, owner `.4.8.1`:
  the generator writes a sample the parser refuses). Under the released form the lane rejects 0 of 2,000 samples and
  the gate asks for the entry to be removed with the change: done, in this commit. Lanes `regex_scaled_seed0` and
  `regex_scaled_seed42` still show the signature (3 and 4 of 2,000) and `.4.8.1` stays `pending`. The entry follows the
  generator's draws, not a fix: the second form emptied the lane, the fourth showed the signature again (5 of 2,000),
  the fifth emptied it. The gate was read again on the form that ships before its contract was touched.
- **Performance, read against two bases** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`: `run_ab.sh` and
  `adjudicate.py`, the RGX-0078 protocol with its base, candidate and output directory as arguments; four interleaved
  sweeps, pooled per-cell minima, fat LTO and mimalloc). The numbers are the released form's:
  - against a probe built from this commit's parent (`preserved_probes/regex_perf_probe_head0a14f331c_cc3523d2`, built from an export of `0a14f331c`), the slice alone: pooled geomean 1100.44 → 1103.56 ns (+0.28 %), the two base sweeps -0.34 % apart; the 506 patterns that hold a `[`: +0.74 %, the 1,803 others: +0.16 %; verdicts moved on lines 913, 3444, 4736 and 5387 alone. This is the fifth run: the host is shared with another repository's test jobs, and the adjudicator refused four runs whose two base sweeps parted by 2.9 % to 14.4 % (the two nearest its 2.5 % limit read +0.03 % and -0.32 % pooled). On the same three readings the second form gave +3.04 %, +12.76 % and +0.47 %, and the fourth +1.14 %, +6.55 % and -0.33 %.
  - against the probe preserved at release `1.1.106` (`regex_perf_probe_ecbackspace_fa3127e7`, 2026-07-21):
    pooled geomean 1054.99 → 1102.79 ns (+4.53 %), the two base sweeps +0.13 % apart; the same four verdicts moved. This move is declared to the adjudicator (`--max-delta-pct`), because most of it is not this release's: see the last line.
  - **The slowest cell is one the speed campaign never measured.** Line 1653 of `testinput2`, 200 nested groups written over eight lines (420 bytes), takes 814,416 ns on the July probe, 843,833 ns on the parent's and 835,500 ns on this release. `RGX-0078` settled 425,000 ns for the slowest cell on the 2,189 cells the oracle held then; its reader took a pattern on one line alone (part 1), so this cell was in no sweep. On every other cell the bound holds (slowest: line 725, 387,750 ns). `adjudicate.py` now holds the bound cell by cell (a cell under it on the base stays under it; a cell over it on the base may be at most 10 % slower) and refuses a geomean move over a declared ceiling, +1.0 % by default; its self-test has 16 arms. `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=4 over_bound=1 inherited=1 cand_max_other_ns=387750 pooled_delta_pct=+0.283`. The cell is owned by `RGX-0078.9`.
  - **A move that is not this release's.** The parent's probe reads +4.31 % above the July probe on the same cells (1054.99 against 1100.44 ns, two runs of one session; +4.24 % through the one candidate both were measured against). Release `1.1.107` and the engine work since July ran no sweep of this guardrail. Owned by `RGX-0078.9`: the direct comparison of the two probes, then a bisect. (Read 2026-12-01, `PGEN-RGX-0078-0220`: release `1.1.112` against the July probe, three runs, -0.8 % to -1.1 % over the 2,309 cells and within 0.3 % where the verdict is the same; the patterns with `(?` +2.5 %. The record is in `RGX-0078.9`, item 2.)
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.107` (`rust/target/eus129r/bin/release/parseability_probe`):
    `--parse regex` on a file holding `[:a[:abc]b:]` prints `Parser did not consume full input at position 0
    [furthest_position=5, …]`, and `pcre2test` compiles the pattern; the same probe accepts `[:x:]`, and `pcre2test` prints
    `Failed: error 112 at offset 5: POSIX named classes are supported only within a class`; `(?(?C1)\Q\E(?=a)b)` is
    refused at `furthest_position=6` and compiled by `pcre2test`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse` on each pattern reproduces the
    verdict and the `furthest_position=` of the probe, so the grammar refuses, not the validator: `class_member_literal`'s
    guard `!( "[:" "^"? ( !":]" builtin_any_char )* ":]" )` (the scan to the first `:]`), `char_class`'s third
    alternative (guards for `.` and `=`, none for `:`), and `condition_callout_assertion = condition_callout "("
    condition_assertion`. PCRE2's rule for each is quoted above from its source.
  - [x] **ADDRESSED (verified)** — the interpreter and the rebuilt probe agree with `pcre2test` on 31 of 31 token patterns, 21
    of 21 condition patterns and 9 more used by the lock tests; `make -C rust regex_pcre2_compile_oracle_gate`:
    `2309/2147/161/1`, `REGEX-ORACLE-DIVERGENCES: OK rows=162 false_accept=161 false_reject=1`, `REGEX-ORACLE-RELAXED: OK
    cells=2309 default_refused=381 relaxed_refused=362 refused_by_relaxed_alone=0 optouts=1`; three lock tests in
    `rust/src/parser_registry.rs`; certificate coverage at seeds 0, 7, 42: `total=270 proof=10 witness=260 UNKNOWN=0 fully_certified=true` under `pcre2` and
    `total=278 proof=11 witness=267 UNKNOWN=0 fully_certified=true` under `relaxed`.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, old release probe against the rebuilt one: under `pcre2`
    1,925 patterns accepted by both, every tree byte-identical, verdicts moved on lines 913, 3444, 4736, 5387 alone; under
    `relaxed` 1,944 accepted by both, every tree byte-identical, no pattern newly refused. `--lint-grammar`: 270 rules, 0
    errors. `regex_ast_shape_contract_gate` (manifest 240 → 242 entries), `regex_parser_integration_contract_gate`,
    `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` (the dual-run envelope at its
    ceiling, 38) and `regex_parser_book_gate` passed; the library suite `1511 passed; 0 failed; 38 ignored`;
    `clippy_on_rust_change` completed; `bash scripts/check_doctrines.sh` on the staged set.
- **Closed from part 2: the default-option record is verified by the pinned release's own `pcre2test`.** Built on
  2026-11-23 from the release distribution (sha256 `47fe8c99…7bc7`; 111 files it shares with the vendored tag archive
  byte-identical, none differing; 8 vendored files are in the tag's tree alone, named nowhere in the distribution's
  `Makefile.am`), out of tree under `rust/target`, with the director's go.
  `normalize_pcre2_compile_oracle.py --verify-default-options --pcre2test <that build>` prints
  `PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156 patterns=2311 tool="PCRE2 version 10.47 2025-10-21" recorded_with="PCRE2
  version 10.48 2026-08-31"`. Two things follow in the next commit, not this one: the record adopted again under the
  pinned tool (its rows are the same; its header names the tool), and a defect this run found in the verb (a relative
  `--pcre2test` path ends in a traceback, because the tool is run from the test data's directory). Who refused the
  build twice, what cleared it, and what an agent does with such a refusal: knowledge card
  `a-command-refused-by-the-sessions-permission-layer-name-it-do-not-work-around-it`.
- **Next in part 3.** The extended class `(?[…])` as a grammar of its own (25 false accepts and line 7411), from the
  section PERL EXTENDED CHARACTER CLASSES of the vendored `pcre2pattern.html`; then code `115`, a numbered reference to a
  group that does not exist (36 rows, ten spellings: the whole-input count as a `phase: final` gate, the relative forms
  needing the count at the reference); then `143`, two groups of one name (41 rows; `(?J)` and the branch-reset group are
  the two exemptions to read first).

#### `ROUTED-IN-5`, part 2, the owed check — the default-option record is the pinned release's own, and the verbs run a tool given by a relative path (DONE 2026-11-23, `PGEN-REGEX-PCRE2-0056`; no parser byte)

- **The record.** `regex_corpus_bundle/manifests/pcre2_default_option_verdicts.tsv` was adopted on 2026-11-22 under the
  host's `pcre2test` 10.48, with the pinned tool's run owed. It is adopted again under a `pcre2test` 10.47 built from
  the release's source (scratch, under `rust/target`; the first slice's record says how the source is tied to the
  vendored copy): `PCRE2-DEFAULT-OPTIONS: ADOPTED rows=156 patterns=2311 without_modifier=694 with_modifier=1617
  tool="PCRE2 version 10.47 2025-10-21"`. Two header lines change (`tool_version`, `adopted`); the 156 rows are the same
  bytes. The host's tool verifies it: `PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156 patterns=2311 tool="PCRE2 version 10.48
  2026-08-31" recorded_with="PCRE2 version 10.47 2025-10-21"`.
- **The defect the check found.** `--verify-default-options --pcre2test rust/target/…/pcre2test` ended in a
  `FileNotFoundError` traceback. The verbs run the tool twice: `-version` from the caller's directory, then each
  measurement from the test data's directory (pcre2test resolves the files a test names against its working
  directory). A relative path answered the first and was not found by the second, and that call caught no error.
- **The fix.** `resolve_tool` makes a tool given by a path absolute before either run and leaves a bare name to the
  search path; a run that cannot start returns no output, so the qualification fails and the verb prints its `NOT
  VERIFIED HERE` line. Self-test: 33 checks (two new).
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on `7d05c0a36`: `python3 regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py
    --verify-default-options --pcre2test rust/target/routed_in_5/pcre2_1047_build/pcre2test` → `FileNotFoundError: [Errno
    2] No such file or directory: 'rust/target/routed_in_5/pcre2_1047_build/pcre2test'`; the same command with the
    absolute path → `PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156 patterns=2311`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `measure_default_options` in the one tracked reader (`git ls-files
    regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py`): `subprocess.run([tool, "-version"], …)` runs in the
    caller's directory, `subprocess.run([tool, source, target], cwd=str(cwd), …)` in the test data's, with `tool` passed
    as given and no `except` around the second call.
  - [x] **ADDRESSED (verified)** — the relative path now prints `PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156 patterns=2311
    tool="PCRE2 version 10.47 2025-10-21"`; a path that does not exist prints `PCRE2-DEFAULT-OPTIONS: NOT VERIFIED HERE
    (no pcre2test answers …)`; `--self-test`: `checks=33 passed=33 failed=0`.
  - [x] **NO REGRESSION** — the normalizer's output on the re-adopted record is byte-identical to the tracked corpus
    (`git status` shows the record and the script alone); `make -C rust regex_pcre2_compile_oracle_gate`: the tuple
    `2309/2147/161/1`, `REGEX-ORACLE-DIVERGENCES: OK rows=162`, `REGEX-ORACLE-RELAXED: OK`, the record `VERIFIED`;
    `bash scripts/check_doctrines.sh` on the staged set.

#### `ROUTED-IN-5`, part 3, second slice — the extended class `(?[…])`: measured, a first candidate set aside, the form to build (the measurements, 2026-11-23, `PGEN-REGEX-PCRE2-0057`; no parser byte; that form was built, measured and set aside, and the slice is DONE in the next section with another)

- **What is open.** 25 false accepts of the class `extended_class` and the false reject at line 7411. Release `1.1.108`
  reads the body as a free run (`extended_class_content = extended_class_element*`). PCRE2 reads an expression (the
  vendored `pcre2pattern`, PERL EXTENDED CHARACTER CLASSES; the state machine read in `src/pcre2_compile.c` of 10.47,
  the class loop at lines 3960 to 4712): space and tab skipped everywhere, also inside a nested class; operands are
  escapes, POSIX tokens, nested ordinary classes and parenthesised expressions; `+ | - & ^` need an operand before
  them (error 209), `!` must not follow one (213), two operands need an operator (213), a literal is refused (216),
  an empty expression is refused (214), parentheses balance (114, 122), `)` follows the last `]` at once (215), and
  no more than 15 levels nest (207; `ECLASS_NEST_LIMIT`, which the manual does not document).
- **The instrument** (`docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/`): `shape_harness.py` gives, for each
  pattern, `pcre2test`'s verdict, the grammar interpreter's verdict on two grammars, and whether the typed trees are
  identical where both accept. No compile. The interpreter's tree of `(?[ [a] + \n ])` under the released grammar is
  the release probe's tree, the whole tree. Baseline, release `1.1.108`: 11 of the oracle's 40 one-line patterns with
  `(?[`, and 43 of 76 edge cases written by hand, have PCRE2's verdict.
- **Who reads the tree.** RGX rebuilds the class's text from the body: strings in order, arrays walked in order,
  `escape` objects rendered by kind (`rgx-core/src/parsing.rs`, `reconstruct_typed_class_text`, read at RGX
  `f6e5acd`; nothing was written there). The director's rule of 2026-11-23 applies
  (`docs/decisions/project_regex_tree_change_needs_a_valid_reason_and_a_documented_handoff.md`): the tree is kept
  unless there is an objective reason and no other choice.
- **First candidate, set aside.** The old tree builder untouched, PCRE2's expression grammar in a lookahead before it,
  and a second alternative for what the old builder refuses and PCRE2 accepts (the bundle's
  `lookahead_candidate.diff`). On the interpreter it was exact: 76 of 76 edge cases, 34 of the oracle's 40 (the six
  others are an unknown escape, class `escapes`, and the 15-level limit), every tree accepted before and after
  identical under both profiles, nothing newly refused under `relaxed`. Built: `UNKNOWN=0` under both profiles, the
  duality gate passed, and `sample_parse_failures=1` at seeds 0 and 7 under `pcre2` (`(?[i\b[]])`, `(?[])`). The
  stimuli generator writes from the rules on the parsing path and does not read lookaheads; a grammar is certified
  with `sample_parse_failures=0`. Releasing it would take the regex grammar's certification away. It is not released.
- **What the annotation language splices** (knowledge card
  `a-flat-array-from-structured-rules-what-the-spread-operators-splice`): a repetition of a child rule that returns a
  flat array is spliced flat by one `**`, also an exact-count `X{1}`; a direct reference, a group or an optional is
  nested; one `**` per array. Read on ten scratch variants. The code generator accepted the working forms (the new
  rules get value-only builds) and the stimuli generator drew from them: of 150 extended classes it generated, the
  test variant and `pcre2test` gave the same verdict on 144. The six others had two causes, both in the test variant
  and both answered in the form below: an escape drawn from the pattern-level rule that PCRE2 refuses in a class
  (three), and a draw from the kept alternative, which the variant itself refuses under the default profile (three).
- **The form to build** keeps the flat body and puts PCRE2's grammar on the parsing path, so the generator is valid
  by construction:
  - rules indexed by depth, 0 to 14: an operand at depth `d` followed by everything up to the end of the body, and
    the continuation after an operand at depth `d` (an operator and an operand, or `)` and the continuation at
    `d - 1`); each returns a flat array and splices its one continuation with `X{1}`. The 15-level limit is then the
    grammar's own, and the three rows of code 207 close with the others;
  - escapes through `class_escape`: over 75 escapes asked where an operand may stand and inside a nested class, 103
    patterns are accepted before and after and all 103 trees are identical;
  - the reading of `1.1.108` kept under `relaxed` by a rule gated to `relaxed` (an alternative gated only by a
    lookahead is still drawn by the generator under the default profile);
  - still to write and measure: the nested class with PCRE2's blank skipping, a first `]`, no leading `^` member and
    ranges the generator cannot draw descending; the POSIX token as an operand, in the shape of today; `\E` and
    `\Q\E` between items.
- **Found on the way, not this slice's:** `\_` is refused in an extended class by `1.1.108` and by every variant
  (`(?[\_])`, `(?[[\_]])`), and PCRE2 compiles both. To read against the ordinary class and the pattern level, and to
  log with the class `escapes` if it is one defect.
- **Next:** the depth-indexed rules on the interpreter until the three lists are exact and no tree moves; then one
  build for the certificate (`sample_parse_failures=0` is the bar) and the timing against a probe of `1.1.108`
  before the long battery.

#### `ROUTED-IN-5`, part 3, second slice — the extended class `(?[…])` is PCRE2's expression, the body's shape kept (DONE 2026-11-23, `PGEN-REGEX-PCRE2-0058`, regex release `1.1.109` / contract `1.1.112`, ledger `REGEX-0120` and `REGEX-0121`)

- **What closed.** 23 rows left the divergence table: 22 false accepts of the class `extended_class` (lines 7440 to
  7500 of `testinput2`) and the false reject at line 7411. The tuple reads `2309/2170/139/0` where it read
  `2309/2147/161/1`. No false reject is left; 139 false accepts are (references and names 85, escapes 19, lookbehind
  length 18, `\g` and name syntax 11, other syntax 3, the extended class's nesting limit 3).
- **What did not close: PCRE2's 15 levels** (lines 7512, 7514, 7516; error 207). The released form does not count the
  depth. The three rows stay in the table as defects, with the reason in their note. They are this part's **next
  slice**, ahead of the numbered references, because they also bound the one growth that is not linear (below); the
  condition a grammar needs for it is `ENGINE-UNIVERSAL-SERVICES.133`.
- **Three forms, two set aside on measurements.**
  1. *The free run behind a lookahead* (`-0057`): exact, no tree moved, one sample failure in the certificate.
  2. *The form `-0057` ended on*: PCRE2's expression on the parsing path, with rules indexed by depth (`ecx_o0` to
     `ecx_o14`, `ecx_t0` to `ecx_t14`), each returning a flat array and splicing its one continuation `X{1,1}`. Built,
     certified under both profiles, exact on every list including the three depth rows (`2309/2173/136/0`), every tree
     of 1,903 patterns byte-identical. Then timed: `pooled_delta_pct=+1.066` against a ceiling of 1.0, uniformly, on
     patterns with no class at all; and an extended class of 800 operands read in 5.4 ms where `1.1.108` took 0.045 ms.
     Two causes, both read with a tool. The uniform 1 %: rule entry counts on an ordinary pattern are identical, and
     the generated constructor builds structures sized by the rule count for each parse (`RULE_COUNT` 278 → 332; routed
     to `RGX-0078.9`). The 5.4 ms: with one `**` per array, two parts of variable length are joined by passing the rest
     down a chain of rules, and every step copies what follows. Set aside.
  3. *The released form*: plain recursion. `ecx_body` is an operand and any number of `ecx_tail`; an operand in
     parentheses is `ecx_body{1,1}`, spliced; the second alternative holds two `**`. That needed the code generator
     to emit two flatten-spreads in one array (`ENGINE-UNIVERSAL-SERVICES.130`). 24 new rules where the second form had
     54.
- **What the grammar holds, and why each piece is as it is.**
  - The nested class (`ecx_leaf`) reads PCRE2's blank skipping, a first `]` and the caret; its ranges are held by
    `!ec_invalid_range`, the ordinary class's rule with the skipped blanks allowed around the hyphen. Escapes go
    through `class_escape`.
  - The reading of `1.1.108` is the second alternative of `extended_class`. It is ungated and opens with
    `extended_class_kept_open`, a rule gated to `relaxed` that consumes the opening literal and references nothing.
    Gating the free run's rules, or a gated rule that referenced them, took `escape` out of the fused graph.
  - Exactly-one is written `{1,1}`, not `{1}`: the dual-run envelope projects the range form alone (70 rows against
    38, the ceiling).
  - No spread stands on an optional: `"^"?` with `$2*` demoted `ecx_leaf_inner` and node-locked every rule it
    references, `class_escape` among them. The alternatives are split by the caret's presence: `demoted=0`, and none
    of the 237 fused rules of `1.1.108` changes class (97 barrier, 107 value-licensed, 33 node-locked; 22 new rules).
  - A POSIX name is one literal whose value is its letters (`"alpha" -> ["a", "l", "p", "h", "a"]`): spelled letter by
    letter it was drawn `a l p h a`. The generator's blank is repaired at the engine since (`.131`); the single literal
    stays, it is fewer rules.
- **Three engine changes ride the release**, each with its own leaf and checklist in
  `docs/tasks/ENGINE-UNIVERSAL-SERVICES.md`, and none moves another family's generated parser:
  `.130` (two `**` in one array), `.131` (the generator's blank inside `(?x a:)`, which the certificate caught at seed
  0), `.132` (the certificate asked with no profile did not prove the five rules of the kept free run; the published
  certification table asks that way).
- **Performance** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`, against the probe of `1.1.108` preserved as
  `preserved_probes/regex_perf_probe_r1108_81d1584c`): pooled geomean over the oracle's 2,309 patterns 1107.08 → 1099.89 ns (-0.65 %), the two base sweeps 1.90 % apart: no measurable change; the 463 patterns that hold an ordinary class -0.42 %, the 1,803 without a class -0.69 %. An extended class itself costs more to read than the free run did: of the oracle's 43, the 8 accepted before and after +133.46 % as a group (the deepest, line 7506, 14 levels in 178 bytes: 4,250 → 17,167 ns), the 22 now refused -32.80 % (a refusal ends early); the slowest pattern (line 1653, 200 nested groups) 834,666 → 841,209 ns; verdicts moved on the 23 lines alone. `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=23 over_bound=1 inherited=1 cand_max_other_ns=385292 pooled_delta_pct=-0.649`.
- **How the time grows** (`perf_ab/scale.py`, new with this slice, the same two probes): an extended class of n operands reads in 13.2 µs at n=100 and 100.1 µs at n=800 (7.6 times for 8 times the length; release `1.1.108`, which read a free run, 6.2 and 46.2 µs); a nested class of n members 13.6 and 103.2 µs (3.0 and 19.3 µs before), where an ordinary class of 800 members takes 117.2 µs. **The nesting
  is not linear:** parentheses nested n deep around one operand read in 45.9 µs at n=100 and 2,442 µs at n=800 (53 times for 8 times the depth: each level copies the array of the level inside it; 3.9 and 27.2 µs before); at 15 levels, PCRE2's limit, about 3 µs; for scale, ordinary groups nested 200 deep take 805 µs in this parser and 815 µs in the one before. PCRE2's limit makes it a constant, which is the second reason the three rows come
  next.
- **The generated parser grew** from 38.8 MB to 46.6 MB of Rust; the debug build of the crate peaked at 10.0 GB in
  100 s under the memory guard, the release build of the timing probe at 10.9 GB in 15 minutes.
- **Not in this slice.** The oracle's four cells with `\j` inside an extended class (lines 7419, 7430, 7434, 7436) are
  of the class `escapes`: an unknown escape letter is accepted in every class, extended or not. `\_` refused in an
  extended class where PCRE2 compiles it (found by the escapes list) goes with them.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.108` (`preserved_probes/regex_perf_probe_r1108_81d1584c`'s build; the
    interpreter on `git show 7d05c0a36:grammars/regex.ebnf`): `(?[])`, `(?[a])`, `(?[ \n \t ])`, `(?[^\n])` are accepted
    and `pcre2test` prints errors 214, 216, 213 and 209; `(?[ []] ])` is refused with `Parser did not consume full input`
    at `furthest_position=6` and `pcre2test` compiles it.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse` gives each pattern the same
    verdict and `furthest_position=` as the probe, so the grammar decides: `extended_class_content =
    extended_class_element*` is a free run, and `extended_class_nested = "[" extended_class_content "]"` a balanced
    pair around it. PCRE2's rule is an expression (quoted above from its manual and its source).
  - [x] **ADDRESSED (verified)** — `shape_harness.py` on the interpreter and `harness.py` through the generated parser:
    76 of 76 edge cases, 13 of 13, and 35 of the 48 depth cases have PCRE2's verdict (the 13 others nest deeper than
    15); `make -C rust regex_pcre2_compile_oracle_gate`: `2309/2170/139/0`, `REGEX-ORACLE-DIVERGENCES: OK rows=139
    false_accept=139 false_reject=0`, `REGEX-ORACLE-RELAXED: OK … refused_by_relaxed_alone=0 optouts=23`; three lock
    tests in `rust/src/parser_registry.rs`; certificate coverage at seeds 0, 7, 42: `total=293 proof=19 witness=274
    UNKNOWN=0 fully_certified=true` under `pcre2` and `total=302 proof=15 witness=287 UNKNOWN=0 fully_certified=true`
    under `relaxed`, `sample_parse_failures=0` (spf=0) in each, and the same with no profile named.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.108` against this one: under
    `pcre2` 1,906 patterns accepted by both, every tree byte-identical, verdicts moved on the 23 lines alone; under
    `relaxed` 1,947 accepted by both, every tree byte-identical, no pattern newly refused. `--lint-grammar`: 293 rules,
    0 errors. `regex_ast_shape_contract_gate` (the manifest 242 → 277 entries, none of `1.1.108`'s gone),
    `regex_parser_integration_contract_gate`, `parse_harness_equivalence_gate`, `duality_hunt_gate` (no new signature,
    the pins unchanged), `regex_parser_family_status_gate` (the dual-run envelope at its ceiling, 38) and
    `regex_parser_book_gate` passed; `check_generated_reproducibility.sh`: eleven of eleven, regex alone moved; the
    regex tests `test result: ok. 131 passed; 0 failed; 19 ignored; 0 measured; 1328 filtered out; finished in 0.05s`; the library suite ``test result: ok. 1516 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 400.41s``; `clippy_on_rust_change` completed; `bash
    scripts/check_doctrines.sh` on the staged set.
- **Next in part 3.** The nesting limit (3 rows, with `ENGINE-UNIVERSAL-SERVICES.133`); then code `115`, a numbered
  reference to a group that does not exist (36 rows, ten spellings); then `143`, two groups of one name (41 rows; `(?J)`
  and the branch-reset group are the exemptions to read first); then the class `escapes` (19 rows, with `\j` and `\_`
  in an extended class), lookbehind length (18), `\g` and name syntax (11), other syntax (3).

#### `ROUTED-IN-5`, part 3, third slice — an extended class nests no deeper than PCRE2 allows (DONE 2026-11-30, `PGEN-REGEX-PCRE2-0059`, regex release `1.1.110` / contract `1.1.113`, ledger `REGEX-0122`)

- **Dates.** Built, measured and run through its battery on 2026-11-23: every figure of this section is of that day.
  The session stopped after the battery and before the commit, which is of 2026-11-30. No tracked file changed
  between the battery's end (2026-11-23 15:35) and the documents of the commit, the built probe still holds the
  parser the battery read (`cc7e425e5d8c6e9a`), and the certification page, the knowledge map, both books and the
  gates that read the documents (the regex tests, the integration contract, the shape contract, the book gate) ran on
  2026-11-30.
- **PRIOR ART (`DESIGN-PRIOR-ART`).** This slice adds no directive to the language. `@open_scope`, `@close_scope` and `@predicate` are the
  directives the grammar already used for its lookarounds, and `@predicate_def`, named below for the form that was set aside, is the
  composed-predicate directive of `SV-EXH-PROOF.3.3.4.b.5.1.5` (May 2026; the platform book, *The semantic store*, *Composed
  predicates*). The doctrine's check read that name as new, because no grammar under `grammars/` uses it and the directive registry
  does not list it: `DOCTRINE-GAP-OWNERSHIP.27`. The search for the bound itself, over what a grammar could already write, the
  built-in predicates (`scope_depth_at_least` among them), the decisions, the task trees and the book, is recorded in
  `ENGINE-UNIVERSAL-SERVICES.133` (*PRIOR ART*): what is new is two built-in predicate names.
- **What closed.** The three rows the second slice left: lines 7512, 7514 and 7516 of `testinput2`, PCRE2's error 207.
  The tuple reads `2309/2173/136/0` where it read `2309/2170/139/0`. No row of the class `extended_class` is left; 136
  false accepts are (references and names 85, escapes 19, lookbehind length 18, `\g` and name syntax 11, other syntax
  3).
- **The bound, as PCRE2 holds it** (`ECLASS_NEST_LIMIT`, 15, in `src/pcre2_compile.c` of 10.47; not in its manual): 14
  parentheses may be open around an escape or a POSIX token, 13 around a nested class. Groups side by side do not
  count; the groups and lookarounds the class stands in do not count; a class that has ended counts for nothing.
  `docs/tasks/artifacts/regex_pcre2_fidelity/extended_class/depth_cases.txt` reads 48 of 48 where release `1.1.109`
  read 35, and fifteen more patterns written for those three sentences agree with `pcre2test` (the lock test holds
  fourteen of them).
- **The form: three markers and a count of open scopes.** `ecx_open` (`(`) opens a scope of the kind
  `regex_ec_group` and `ecx_close` (`)`) closes it; `ecx_open` and `ecx_leaf_open` (the `[` of a nested class) are
  gated at `phase: pre` by `scope_kind_depth_below(regex_ec_group, 14)`, a built-in the engine gained for this
  (`ENGINE-UNIVERSAL-SERVICES.133`). Each marker returns its own text, so `body` holds the strings it held. No rule
  per depth: 27 rules more than `1.1.108` where the form that wrote the depths out had 54.
- **What I had wrong in the slice before this one.** Its record, its contract section and the grammar's comment said
  the bound needed a condition the engine did not have, and I opened `ENGINE-UNIVERSAL-SERVICES.133` for it without
  reading the predicate vocabulary. The directives to state it existed.
- **Three forms of the bound; the first two set aside on measurements** (the first was built for `1.1.109`):
  1. *One pair of rules per depth*: exact; every pattern of every kind about 1 % slower.
  2. *A count of lexical facts behind a composed predicate* (`@fact_kind … visibility: lexical`, `@emit_fact` on the
     opener, `@predicate_def … "!fact_count_at_least(regex_ec_level, 14)"`): existing directives, read first on the
     interpreter, 48 of 48 depth cases and every tree unchanged. **Its first build enforced nothing** (35 of 48
     through the generated parser): the code generator had never written a `@predicate_def` into a generated parser,
     a gap its own comment recorded since May, and an undefined gate does not block. Repaired in `.133`; then 48 of
     48. **Its timing was refused**: `pooled_delta_pct=+23.434`, on every pattern of every kind, because the engine
     copies a non-empty predicate registry for each parse (`.134`), and an extended class's operands read twice as
     slowly, the gate being asked twice per operand.
  3. *The released form*: the count is of open scopes, which needs no fact and no registry.
- **A guard before the gated marker.** Timed without it, the released form read an extended class with no
  parenthesis 60 % slower than `1.1.109`: `ecx_open`, a rule with a gate and a scope, was entered after every
  operator to fail on its first byte. A `&"("` stands in front of it in `ecx_body` and `ecx_tail`; the lookahead counts
  as an element, so the two rules' captures move by one. With it: an extended class of 800 operands and no parenthesis reads in 107.0 µs (103.7 µs in release `1.1.109`; 160.2 µs before a literal guard was put in front of the gated marker, which was otherwise entered after every operator), and a nested class of 800 members in 106.2 µs (108.2 µs before).
- **What my instrument hid.** My scratch harness printed the generated parser's verdict on each row and counted the
  interpreter alone in its summary line; my scripts printed the summary. The oracle sweep, which reads the generated
  parser only, showed that no cell had moved. The summary counts both since. I read the claim of the slice before
  this one again with another instrument (the preserved probe of `1.1.109`, its verdict per pattern): 76 of 76, 13 of
  13 and 35 of 48 through the generated parser, as recorded.
- **What was checked on the released form**: through the generated parser and on the interpreter, each with its own
  count, the 48 depth cases, the 76 edge cases, the oracle's 13 one-line classes and 35 patterns written for the
  bound (parentheses after an operator, classes inside groups and lookarounds, two classes in a row): PCRE2's verdict
  on every one, and the two readers agree. Every tree identical where `1.1.109` and this release accept; under
  `relaxed` nothing newly refused. The dual-run envelope (38, its ceiling); the fusibility census (the 259 fused
  rules of `1.1.109` keep their classes; the three markers stand outside the fused graph and reference nothing).
- **Performance** (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/`, against the probe of `1.1.109` preserved as
  `preserved_probes/regex_perf_probe_r1109_90f83cbd`): pooled geomean over the oracle's 2,309 patterns 1096.56 → 1098.24 ns (+0.15 %), the two base sweeps 0.26 % apart: no measurable change; the 463 patterns that hold an ordinary class -0.42 %, the 1,803 without a class +0.13 %; the oracle's deepest extended class that PCRE2 compiles (line 7506, 14 levels in 178 bytes) 17,125 → 24,125 ns, with a scope opened and closed per parenthesis; the three now refused 17,555 → 13,847 ns; the slowest pattern (line 1653, 200 nested groups) 839,167 → 846,167 ns; verdicts moved on the 3 lines alone. It is the run that passed custody after 1 refused (a run whose two base sweeps part by more than 2.5 % is refused). `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=3 over_bound=1 inherited=1 cand_max_other_ns=385791 pooled_delta_pct=+0.154`.
- **The nesting, which was the one growth that was not linear** (`perf_ab/scale.py`): parentheses nested n deep around one operand: accepted at n=10 in 5.5 µs (1.8 µs in release `1.1.109`: a scope is opened and closed per parenthesis) and refused from n=20 on, at n=800 refused in 5.6 µs where `1.1.109` accepted it in 2616.1 µs; with an operand at each level, n=800 refused in 8.6 µs where `1.1.109` took 10039.0 µs.
  Three comparisons of the form before the guard read `pooled_delta_pct` +0.788, +0.295 and -0.284: the oracle's
  geomean does not see a construct this rare, which is what the table is for.
- **The generated parser**: 46.7 MB of Rust where release `1.1.109` had 46.6 MB.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.109` (`preserved_probes/regex_perf_probe_r1109_90f83cbd`'s build; the
    interpreter on `git show 01af444c0:grammars/regex.ebnf`): 15 parentheses open around `\n` inside `(?[ … ])`, and
    14 around `[a]`, are accepted, and `pcre2test` prints error 207 for each.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse` gives the same verdicts as
    the probe, so the grammar decides: `ecx_body` reads an operand in parentheses by calling itself, and nothing
    counted the calls. With the markers the same command refuses the first pattern at `furthest_position=17`, its
    fifteenth parenthesis, and the second at 18, the `[`.
  - [x] **ADDRESSED (verified)** — through the generated parser: `depth_cases.txt` 48 of 48, the edge cases 76 of 76,
    the fifteen nesting patterns 15 of 15; `make -C rust regex_pcre2_compile_oracle_gate`: `2309/2173/136/0`,
    `REGEX-ORACLE-DIVERGENCES: OK rows=136 false_accept=136 false_reject=0`, `REGEX-ORACLE-RELAXED: OK …
    refused_by_relaxed_alone=0 optouts=26`; lock test `regex_extended_class_nests_no_deeper_than_pcre2_allows`;
    certificate coverage at seeds 0, 7, 42, with no profile named and with each named: `total=296 proof=19 witness=277 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=305 proof=15 witness=290 UNKNOWN=0 fully_certified=true` under `relaxed`, `sample_parse_failures=0` (spf=0) in each.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.109` against this one: under
    `pcre2` 1,904 patterns accepted by both, every tree byte-identical, verdicts moved on the 3 lines alone; under `relaxed`
    1,948 accepted by both, every tree byte-identical, no pattern newly refused. `--lint-grammar`: 296 rules, 0 errors.
    `regex_ast_shape_contract_gate` (the manifest 277 → 280 entries: the three markers are new, and the second
    alternatives of `ecx_body` and `ecx_tail` build the same array with their captures renumbered, a lookahead
    standing before the opening marker),
    `regex_parser_integration_contract_gate`, `parse_harness_equivalence_gate`, `parse_harness_semantic_gate`
    (`sem_scope_kind_depth CLEAN samples=10 diverge=0 anchor_miss=0`, `sem_nesting_bound CLEAN samples=7 diverge=0 anchor_miss=0`, `sem_composed_predicate CLEAN samples=4 diverge=0 anchor_miss=0`), `duality_hunt_gate` (no new signature), `regex_parser_family_status_gate` (the dual-run envelope at its ceiling, 38) and
    `regex_parser_book_gate` passed; `check_generated_reproducibility.sh`: eleven of eleven, the regex file alone
    moved; the regex tests `test result: ok. 132 passed; 0 failed; 19 ignored; 0 measured; 1330 filtered out; finished in 0.06s`; the library suite `test result: ok. 1519 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 454.41s`; the binary's tests `test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`;
    `clippy_on_rust_change` completed; `bash scripts/check_doctrines.sh` on the staged set.
- **Next in part 3.** Code `115`, a numbered reference to a group that does not exist (36 rows, ten spellings); then
  `143`, two groups of one name (41 rows; `(?J)` and the branch-reset group are the exemptions to read first); then the
  class `escapes` (19 rows, with `\j` and `\_` in an extended class), lookbehind length (18), `\g` and name syntax (11),
  other syntax (3). Before each: read the predicate vocabulary and the semantic suite's table for what the engine
  already serves.

#### `ROUTED-IN-5`, part 3, fourth slice — a group number as PCRE2 writes one, a name in a condition, `\g` as no escape; and a check that was built, measured and set aside (DONE 2026-11-30, `PGEN-REGEX-PCRE2-0060`, regex release `1.1.111` / contract `1.1.114`, ledger `REGEX-0123` and `REGEX-0124`)

- **PRIOR ART (`DESIGN-PRIOR-ART`; read before the first rule was written).** No directive and no predicate is new, and the
  engine is unchanged. What the grammar already had: one `regex_capture_group` fact per group opened, and
  `fact_count_at_least(regex_capture_group, $index)` at `phase: post` on the two-digit `\NN` (`PGEN-RGX-0084`); one
  `regex_defined_capture_name` fact per name, and `has_fact(…)` at `phase: final` on `\k<n>`, `(?&n)`, `(?P>n)` and a
  list of `(*scs:…)` (`.4.7`, `.4.11`); the generation-side duals `@gen_predicate` and `@gen_emit_fact`
  (`STIMULI-SIGNOFF.13.4`). The decision record of the final phase is
  `docs/decisions/project_final_phase_deferred_predicate_primitive.md`.
- **What closed.** 23 rows of the divergence table: the class `g_and_name_syntax`, a `\g` that is no reference (11:
  PCRE2's errors 157, 219, 142); a relative zero (126: 2); a number above 65535 written with six significant digits
  or more (161: 3 of 4); zero where it names no group (115: lines 721, 2090, 8059); a name in a condition that no
  group has (115: lines 226, 1540, 1896, 1904). The tuple reads `2309/2196/113/0` where it read `2309/2173/136/0`.
  113 false accepts are left (references and names 73: 41 two groups of one name, 29 a numbered reference to a
  group that does not exist, line 5392 and the codes 154 and 165; escapes 19; lookbehind length 18; other syntax 3).
- **PCRE2's rules, measured.** 331 texts in `docs/tasks/artifacts/regex_pcre2_fidelity/group_references/`, each asked
  of `pcre2test` (its README quotes the manual's sentences and says where the manual is silent). A number N ≥ 1 names
  a group that may stand anywhere in the pattern (`\1(a)` compiles); `-N` names the Nth group opened before the
  reference, and a group counts from its opening parenthesis (`(\g{-1})` compiles); `+N` names the Nth group opened
  after it; zero is the whole pattern in a call and in `(?(R0)` and no group elsewhere; `-0` and `+0` are error 126;
  a number above 65535 is error 161; a name in a condition must exist, and `(?(Rx)`, `(?(R1x)`, `(?(VERSION)` are
  names; a `\g` that matches no form is an error, never the escape of a letter.
- **Two candidates were built. The first asked everything, and the timing refused it.** Candidate 6 put a
  `phase: final` question on every reference by number ("at least N groups in the whole pattern"; `phase: post` for
  `-N`). Through the generated parser it closed 52 rows with no tree moved and certified (`UNKNOWN=0` under both
  profiles). Timed against the preserved probe of `1.1.110`: `pooled_delta_pct=+9.047`, refused at the ceiling of
  1.0. By kind of pattern: the 1,661 patterns that hold no reference at all read +2.4 % (inside that run's drift of
  2.2 %), the 142 that hold `\N` +44 %, the 214 that hold a call +31 %, the 188 that hold a condition +26 %. One
  `\1` cost 849 ns where it had cost 158.
- **WHY, read in the profile and in the generated code** (`sample` on the release probe parsing `(a)` and forty
  `\1`; inclusive counts): 51 % of the parse was in `with_semantic_runtime_rule_transaction`, 37 % in the gated rule
  itself, 19 % on the escape path beside it, 10 % in `extract_delta_since_slow`.
  1. *Any directive on a rule wraps it.* A rule that carries a directive of any kind (`@predicate`, `@transform`,
     `@profiles`, even `@description` or `@sample`) is entered through the transaction and `memoized_call` while it
     is active: 85 rule functions of that parser. A helper tagged `@profiles: ["pcre2"]` therefore pays on every entry
     under the default profile, where a rule tagged for `relaxed` returns at its first line. A rule with
     `@gen_predicate` alone is not wrapped.
  2. *A `phase: final` obligation is an effect.* Every tournament around the rule that enqueues it captures a delta
     and replays the winner's. A reference sits under three of them.
  3. *It was always this dear.* On release `1.1.110` a second `\k<n>` costs 542 ns, and `(a)` costs 600 ns more than
     `a`. The check on numbered references would have put that price on the commonest reference.
- **DECISION: a check per numbered reference does not ship at that price.** `PGEN-RGX-0078`, the consumer's open issue,
  is this parser's speed. The release holds what costs a parse nothing, and the 29 rows of numbered references stay
  in the divergence table with their owner, `ENGINE-UNIVERSAL-SERVICES.135`: a requirement on the final count of a
  kind kept as one number per kind and checked once at the end, so that a reference enqueues nothing.
  `ENGINE-UNIVERSAL-SERVICES.136` owns the price of an effect itself.
- **The released form (candidate 8).** A number is one of four plain rules, none with a gate or a profile tag:
  `group_number` (1 to 99999, leading zeros read), `group_number_back` (`-N`), `group_number_ahead` (`+N`) and
  `group_number_whole` (zero). The composites `group_ref`, `group_ref_or_whole` and `group_number_or_whole` say
  where zero may stand, and replace `signed_digits` in the four `\g` forms, in a call, in a condition, after `R`
  and in a list of groups. `relaxed` keeps the reading of `1.1.110` through `group_number_unchecked` and
  `group_digits_unchecked`, which read exactly what the strict rules refuse (zeros, a signed zero, six significant
  digits and more): strict and relaxed forms match disjoint texts, so no choice rests on a tie and every rule is
  witnessed under its profile. A name in a condition is read through `scs_capture_name`, which already carried the
  `phase: final` question, behind literal guards against the condition's own words. `g` moves from
  `simple_escape_letter_strict` to `simple_escape_letter_relaxed`. Each rule returns the object `signed_digits`
  returned (`[]` written in the annotation): no tree moves. The alternative `digits` that stood last in `condition`
  is gone: it was shadowed.
- **The top level alone reads an unterminated `\Q`, and `.4.8.1`'s commonest sample is gone.** The one sample the
  certificate refused, at five seeds of ten, was `(?(DEFINE)\Q)\Q||`: an unterminated `\Q` written inside a group.
  The form quotes to the end of the pattern, so inside a group the group never closes (PCRE2's error 114); as a
  branch of the one `piece` rule the generator drew it anywhere. Now the entry chain keeps `piece`
  (`top_alternative`, `top_concatenation`) and every nested pattern reads `inner_piece`, the same five alternatives
  without that branch; the test `regex_inner_piece_is_piece_without_the_unterminated_quote` reads both rules from
  the grammar and holds them in step. No verdict and no tree moves (`quote_to_end.txt`, 31 texts: PCRE2's verdict
  on each, before and after; the sweeps are the same). Written and read back with no build (40 samples at each of
  fifty seeds, the interpreter on the grammar file): the parser refused 16 of 2,000 on release `1.1.110` and 4 of 2,000 on this one under the default profile (1 under `relaxed`); what is left is a top-level `\Q` that a later `\E` ends, with the text after it read out of its context.
- **The timing refused a second candidate, for a rule attempted and refused.** The first form of that change took the
  quote as an optional LAST piece of a top-level alternative (`quote_to_end?`, and a third branch of
  `entry_concatenation`). It left 1 refused sample of 2,000, certified with no refused sample at ten seeds, and read
  `pooled_delta_pct=+6.682`: every pattern, `a` included (291 ns to 333). A plain rule that is entered and fails on
  its first byte costs about 40 ns here, and that form entered one or two per alternative. The released form adds
  no call: the top level reads the rule it read, a nested pattern a rule with one branch fewer.
- **The released form reads 3.4 % UNDER release `1.1.110` on the oracle, and I did not measure why.** The gain is
  largest on the patterns that hold neither a backslash nor `(?` (4.3 %), smallest on those that hold `(?` (1.0 %);
  the build before the rule move read 3.7 % under. On the path of the first, one thing changed: `piece` is no
  longer entered from inside a group, so the rule no longer calls itself. That is a lead and no more. A compiler
  that lays the code out differently is another: the same release reads an extended class of 800 operands 6.8 %
  SLOWER when that case is parsed alone (twelve processes each: 105.3 µs against 98.6), and no rule on that path
  changed. `ENGINE-UNIVERSAL-SERVICES.136` owns both measurements. The timing guardrail is the oracle's pooled
  reading with a ceiling of +1.0 %; the scaling table is read for its growth, which is linear in both releases.
- **What the first battery found, and what I had not read before it.** Three things, none in the parser's reading.
  (1) The contract's own success sample `named_recursion_conditional` was `(?(R&word)a|b)`, kept since release
  `1.1.6` (`REGEX-0010`): a condition naming a group the pattern does not hold. PCRE2 refuses it (error 115) and so
  does this release. The sample is `(?<word>a)(?(R&word)b|c)` now; the old text also stood in two lists of accepted
  examples (the contract, the user guide) and in an ignored test, all corrected, and the contract says so to its
  consumers. (2) Two lanes of the duality-hunt contract pinned a refused sample that the generator no longer
  writes; they are re-baselined with the count beside them. (3) The dual-run gate counted 40 envelope divergences
  where its ceiling is 38: I had written `group_number_long` above a rule that opens with `@profiles`, and the
  parser generated from the meta-grammar reads such a line as part of the rule above
  (`LANG-CAPABILITY-AUDIT.10.14`). The ceiling is never raised to land a change: the rule stands three lines lower,
  the count is 38, and a comment in the grammar says why. That move changed the generated parser's bytes, so the
  readings, the release build, the timing and the battery were all run again on it; every number in this record is
  from that second pass. **My slip:** before the battery I had read the oracle, the lists and the certificate on
  the candidate, and not the contract's samples, the dual-run count or the duality-hunt lanes. Each takes seconds
  on a debug build. It cost a second pass of about seventy minutes on a host three sessions share.
  313 rules under `pcre2` where there were 296, 324 under `relaxed` where there were 305.
- **What the first candidate taught about the sample generator** (the certificate refused its first two builds; none of
  this is in the released grammar, and the knowledge card keeps it): a `@gen_predicate` with a `$` reference replaces
  the whole render of its rule; the generator solves no lookahead; a rule gated by a count with a `$` reference is
  witnessed in two phases and a drawn child starves the first; and a check on one reading turns another rule's text
  into an invalid sample (a lone `\5` written as an octal escape, read as a backreference).
- **Still accepted where PCRE2 refuses, owned.** A NUMBERED reference to a group that does not exist: 40 texts of
  `numbers.txt`, 5 of `zero_and_lists.txt`, 12 of `groups_counted.txt`; in the oracle, 29 rows of error 115 and line
  5392 (`\g+65534` beside two groups: error 161 by its sum). `.135` owns them, with three cases a count of facts
  cannot state at any price: `+N` as the Nth group after the reference, the shared numbers of a branch reset's
  alternatives (line 2607), and the option `n`.
- **Found beside it, a wrong TREE on a pattern PCRE2 compiles, to be logged in the next commit.** After a branch
  reset the count of group facts decides whether `\10` is a backreference: `(?|(a)|(b))(c)(d)(e)(f)(g)(h)(i)(j)\10`
  has nine groups in PCRE2 (`pcre2test -B` prints `\x08`, an octal escape) and ten facts here (the tree says
  `{"type":"backreference","kind":"numeric","index":10}`). Released parsers have read it so since `PGEN-RGX-0084`.
  It is a ledger entry of its own (`REGEX-0125`, `Root Caused`), with its text and the family's status, in
  `PGEN-REGEX-PCRE2-0061`; the fix is `.135`'s.
- **The certificate.** At seeds 0, 7 and 42, with no profile named and with each named: `total=313 proof=23 witness=290 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=324 proof=16 witness=308 UNKNOWN=0 fully_certified=true` under `relaxed`. `sample_parse_failures=0` (spf=0) in each of the nine runs.
- **Consumers.** The contract's section of the release (a table of what is refused now and what is still accepted,
  the rules, the opt-out), the regex book's changelog entry for RGX maintainers, and the pages `rules-atom.md` (*A
  group number*), `rules-misc.md` (`condition`, `recursion_condition`), `rules-escape.md` (`\g`).
- **Performance.** pooled geomean over the oracle's 2,309 patterns 1110.96 → 1072.96 ns (-3.42 %), the two base sweeps 0.05 % apart; of the patterns whose verdict does not move, the 782 that hold a backslash -3.43 %, the 873 that hold `(?` -1.02 %, the 863 that hold neither -4.32 %; the 24 now refused 1,137 → 773 ns; the slowest pattern (line 1653) 855,625 → 831,250 ns; verdicts moved on the 24 lines alone. `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=24 over_bound=1 inherited=1 cand_max_other_ns=381542 pooled_delta_pct=-3.420`. The scaling table: an extended class of 800 operands 105.8 µs (107.6 µs in release `1.1.110`), an ordinary class of 800 members 118.4 µs (117.6 µs), 400 nested groups 3080.7 µs (3093.9 µs), a blank run of 800 10.0 µs (10.7 µs); that table was read four times, and the case of 800 operands twelve more times alone, a process each: alone it takes 105.3 µs (median; 104.3 to 106.8) against 98.6 (97.6 to 99.5) in release `1.1.110`, 6.8 % more, and 14.1 against 13.5 µs at 100 operands, with the same linear growth; in two of the four readings of the whole table one process read the family a quarter slower (130.0 and 130.1 µs, and release `1.1.110`'s own 108.0 to 111.2 in three of four), a variation from process to process that I did not explain.
- **The generated parser**: 49.3 MB of Rust where release `1.1.110` had 46.7 MB.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.110` (the generated parser of `b87c8feaf`; the interpreter on
    `git show b87c8feaf:grammars/regex.ebnf`): `\g{0}`, `(?(0)a)`, `x(?-0)y`, `\g6666666666`, `(?(n)a)`, `(?(R&n)a)`
    and `\g{3` are accepted, and `pcre2test` prints error 115, 126, 161 or 219 for each; 23 rows of the divergence
    table say so on the oracle.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse` gives each text the same
    verdict as the generated parser (0 rows apart on eight lists), so the grammar decides: `signed_digits` read any
    `sign? digits`, the `name` of a condition asked nothing of the store, and `g` stood in
    `simple_escape_letter_strict` (`git ls-files grammars/regex.ebnf`). With the released rules the same command
    refuses `\g{0}` with `furthest_position=4` and `(?(n)a)` with `furthest_position=7` (the question is asked at
    the end of the parse).
  - [x] **ADDRESSED (verified)** — through the generated parser: `g_syntax.txt` 36 of 36, `condition_names.txt` 24 of 24, `numbers.txt` 76 of 116, `zero_and_lists.txt` 28 of 33, `octal.txt` 28 of 32, `groups_counted.txt` 47 of 59, `quote_to_end.txt` 31 of 31 read as PCRE2 reads them (the others are a numbered reference to a group that does not exist, and two texts of PCRE2's error 151), and of the oracle's 36 rows of error 115 7 of 36; the interpreter and the generated parser are apart on no row of the eight lists; `make -C rust
    regex_pcre2_compile_oracle_gate`: `2309/2196/113/0`, `REGEX-ORACLE-DIVERGENCES: OK rows=113 false_accept=113 false_reject=0 defect=113 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=428 relaxed_refused=361 refused_by_relaxed_alone=0 optouts=49`; lock test
    `regex_group_numbers_and_condition_names_read_as_pcre2_reads_them` (38 texts accepted, 33 refused by default
    and accepted under `relaxed`); the certificate above.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.110` against this one: under
    `pcre2` 1,881 patterns accepted by both, every tree byte-identical, verdicts moved on the 23 lines alone; under `relaxed`
    1,948 accepted by both, every tree byte-identical, no verdict moved; every list read under `relaxed` by the two grammars:
    trees identical, nothing newly refused. `--lint-grammar`: 313 rules, 0 errors.
    `regex_ast_shape_contract_gate` (the manifest 280 → 314 entries: 37 new or changed, 3 of `1.1.110` gone or changed, each named in the manifest's note), `regex_parser_integration_contract_gate`,
    `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` and
    `regex_parser_book_gate` passed; `check_generated_reproducibility.sh`: eleven of eleven generated files re-derive byte-identical, and against the baseline recorded for release `1.1.110` the regex file alone moved (by its grammar); the regex tests
    `test result: ok. 135 passed; 0 failed; 19 ignored; 0 measured; 1330 filtered out; finished in 0.07s`; the library suite `test result: ok. 1522 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 534.38s`; `clippy_on_rust_change` completed;
    `bash scripts/check_doctrines.sh` on the staged set.
- **Next in part 3.** `REGEX-0125` (the commit after this one). Then code `143`, two groups of one name (41 rows;
  `(?J)` and the branch reset are the exemptions to read first); the class `escapes` (19 rows, with `\j` and `\_` in
  an extended class); lookbehind length (18); codes 154 and 165; other syntax (3). The 29 rows of numbered
  references wait for `.135`. Before each: what the check costs a parse, timed on a probe before its documents.

#### `ROUTED-IN-5`, part 3 — ledger `REGEX-0125` logged: a two-digit `\N` after a branch reset or under the option `n` has the wrong tree (OPEN, `Root Caused`; 2026-11-30, `PGEN-REGEX-PCRE2-0061`; no parser byte)

- **What is wrong.** PCRE2 reads a two-digit `\N` as a backreference when at least N groups stand before it, and as
  an octal escape otherwise. The grammar decides with `fact_count_at_least(regex_capture_group, N)` (since
  `PGEN-RGX-0084`), and a fact is emitted for every capturing parenthesis written. PCRE2 numbers fewer groups in two
  places: the alternatives of a branch reset share their numbers, and under the option `n` a plain parenthesis
  takes none. There the parser returns a `backreference` node where PCRE2 compiles an octal escape. Both accept
  the pattern; the tree is wrong.
- **Measured** on seven texts (`docs/tasks/artifacts/regex_pcre2_fidelity/group_references/two_digits_after_shared_numbers.txt`;
  the README says how each side is read): five read apart (four with a branch reset, one with `n`; PCRE2 `\x08` or
  `\x09`, the parser `index` 10 or 11), two controls agree (ten plain groups: a backreference on both sides; nine:
  an octal escape on both). Release `1.1.111`, both profiles; the interpreter on the grammar file.
- **Decided.** It is a ledger entry of its own, open, in state `Root Caused`: the mechanism is known and the fix is
  not landed. The fix needs the number a group has as PCRE2 counts it, which is `ENGINE-UNIVERSAL-SERVICES.135`
  (its cases 3 and 4, and its `Done when` already names this entry's text). A grammar-only patch was not looked
  for: the same count decides the 29 rows of numbered references, and one service answers both.
- **What follows from an open entry.** The family-status gate reads `Mostly Done` and above only when the ledger
  holds no open entry of the family (`ledger_open_entries_zero`). The register's claimed status for `regex` moves
  from `Provisional (corpus pending)` to `In Progress`, with its published lines (the roadmap page's table, the
  platform book's family page, the user guide); the status blocks of the books are derived when a book is built.
  The contract tells a consumer how to recognise the case, and the regex book says it beside `backreference`.
- **Verified.** `make -C rust regex_parser_family_status_gate` passed with `regex_status: In Progress`,
  `regex_tracker_status: In Progress`, `regex_ledger_open_entry_count: 1` (`REGEX-0125`) and two unmet closure
  criteria (the open entry, and leg 3); `regex_parser_book_gate` passed. `bash scripts/check_doctrines.sh` on the
  staged set: every doctrine passes. No file under `rust/src` or `grammars` is touched.
- **Next.** Code `143`, two groups of one name (41 rows). This entry closes with the release that follows `.135`.

#### `ROUTED-IN-5`, part 3, fifth slice in progress — two groups of one name: PCRE2's rule measured, a candidate that is exact and too slow, set aside (2026-12-01, `PGEN-REGEX-PCRE2-0062`; no parser byte)

- **PCRE2's rule, measured** (`docs/tasks/artifacts/regex_pcre2_fidelity/duplicate_names/dupnames.txt`, 41 texts asked of `pcre2test` 10.48). A second group of a name is
  error 143 unless (1) the option `J` is in effect where the second is written, `J` being scoped like every inline
  option (to the end of its group, through the alternatives that follow, undone by `(?-J)`), or (2) both groups have
  one number, which a branch reset gives. Two names for one number are error 165, with `J` or without. Names are
  compared as written. Release `1.1.111` reads 22 of the 41 as PCRE2 does: it refuses none.
- **The candidate** (six on the interpreter; the sixth built). A second group of a name is refused unless `J` was
  written anywhere before it or a branch reset is open around it: a subset of what PCRE2 refuses, so nothing PCRE2
  accepts is refused. A rule read before the group's open marker carries one composed predicate (no fact of that
  name, or the lexical fact a branch reset emits into its own scope, or the fact `J` leaves); the open marker
  records the name; `relaxed` reads the name unchecked.
- **Its readings, through the generated parser** (debug cycle, 2026-12-01): of the oracle's 2,309 patterns, 37 become
  refused, every one a row of error 143; no other verdict moves; no tree of a pattern accepted before and after
  moves; under `relaxed` nothing moves. `dupnames.txt` 32 of 41 and the oracle's 41 one-line rows of errors 143 and
  165 36 of 41, the interpreter and the generated parser apart on no row. The certificate has no unknown rule and no
  refused sample at ten seeds (317 rules under `pcre2`, 328 under `relaxed`); the duality-hunt lanes are unchanged;
  the integration contract's 118 samples read as declared; the dual-run count is at its ceiling of 38; the formal
  closure gate passed. It would read `2309/2233/76/0`. Still accepted: lines 1489, 1520, 2969, 4686 and the row of
  error 165 (line 2951), which need the scope of `J` or a group's number (`ENGINE-UNIVERSAL-SERVICES.135`).
- **Its timing, and why it is set aside.** Four A/B runs against the preserved probe of `1.1.111`, 37 verdict flips
  as expected in each: `pooled_delta_pct` +0.756 (the two base sweeps 3.43 % apart, refused for custody), +0.974
  (2.14 %, green), +0.603 (0.68 %, green), +1.476 (2.37 %, refused: the ceiling is +1.0). By population the 269
  patterns that hold a named group read 9.7 % slower and the others the same. On tiny patterns (minimum of three
  runs of 4,000): one named group costs 333 ns more than it did (`(?<n>a)` 1,292 ns to 1,625, +26 %), a branch reset 916 ns more (`(?|(a)|(b))` 2,584 to 3,500), `(?J)(?<n>a)(?<n>b)` twice its time (2,500 to 5,208), and every inline option 42 ns more (`(?i)a` 583 to 625). A check that takes a quarter of the time of the construct it
  checks is not released on one green run of four.
- **Where the price is** (not profiled; from the forms): the name's check is a rule of its own, and a rule with a
  directive is entered through the semantic transaction (`ENGINE-UNIVERSAL-SERVICES.136`); the marker returns an
  object where it returned a string; `J` as a rule of its own is entered and refused for every other option letter;
  a branch reset opens a scope and emits a fact. The check cannot stand on the marker, which is already entered
  that way: a rule that emits a name and asks whether the name exists sees its own fact.
- **What it waits for.** `.136`, with this as its second measured need: a rule whose directives only ASK should not
  pay for a transaction, or the record of a name should be able to refuse a name already recorded. The candidate's
  scripts and its patch are kept in scratch (`rust/target/routed_in_5/g6/`: `make_c6.py`, `tree_candidate6.patch`).
- **What each candidate taught.** A composed body may hold `has_fact`, `fact_attribute_equals`,
  `fact_count_at_least` and `resolve_path` alone: `lacks_fact` is written `!has_fact`, and `in_scope_kind` becomes a
  lexical fact. On a rule that passes another rule's value on, `$text` does not resolve at `phase: post` and an
  argument that does not resolve blocks: `$1` resolves. An `@` line after a rule with no return annotation adds a
  pair to the dual-run count: the rule moved. `ENGINE-UNIVERSAL-SERVICES.134` was repaired for this candidate
  (`PGEN-ENGINE-UNIVERSAL-SERVICES-0215`): declaring a composed predicate cost every pattern a quarter of its time.
- **My slip.** I timed last. The cycle, the pre-flight and a release build (about 50 minutes of a host three
  sessions share) ran before the one reading that decided. A debug probe and three tiny patterns would have shown
  the price per named group first.
- **Next in part 3.** The class `escapes` (19 rows) and lookbehind length (18), each priced on tiny patterns before
  anything else is built. Duplicate names, the 29 numbered references and `REGEX-0125` wait for the engine.

#### `ROUTED-IN-5`, part 3, sixth slice — the escapes PCRE2 refuses and a `-` after `(?^` (DONE 2026-12-01, `PGEN-REGEX-PCRE2-0063`; regex release `1.1.112` / contract `1.1.115`; ledger `REGEX-0126`, `REGEX-0127`)

- **PCRE2's rules, measured** (`docs/tasks/artifacts/regex_pcre2_fidelity/escapes/`, four lists, 269 texts asked of `pcre2test` 10.48). After a backslash the
  letters `j m q y I J M O T Y` are error 103, in a pattern, in a class and in an extended class (all 62 letters and
  digits asked in each place); `\o` is an escape as `\o{…}` alone (155) and `\x` before a hex digit or `{` (178);
  `\c` needs a character of ASCII after it (102 at the end of the pattern, 168 before another character); `\N{`
  must open a quantifier, and in a class no `\N{…}` stands but `\N{U+hex}` (137). `\N{U+41}` is accepted in UTF mode,
  in a pattern, a class and an extended class, and is error 193 outside it (21 more texts asked with and without
  UTF mode, `code_point_escape.txt`). Beside them: after `(?^` a `-` is error 194, and a `DEFINE` group has one
  branch (154).
- **What the release refuses.** The escapes, under the default profile, except `\N{U+hex}` (the grammar does not
  know the mode, and a consumer may compile in UTF mode), and a `-` after `(?^`. 21 rows of the oracle close: the
  whole class `escapes` (19) and two of `other_syntax`. `relaxed` reads each as `1.1.111` did.
- **How the grammar states it: forms, no check.** Fourteen letters leave `simple_escape_letter_strict` (the ten,
  `c`, `o`, `x`, and `N`) and twelve leave `class_range_literal_escape_letter_strict` (they join the lists tagged
  `relaxed`); `class_simple_escape_strict` gains its guards. Three constructs have one form under each profile, and
  each has its choice BELOW the letter or the literal that tells the case: `N` in `simple_escape_letter_n`, a third
  alternative of the letter rule; the character after `\c` in `control_escape_char`; the options after `(?^` in
  `modifier_reset_seq`. No rule carries a directive it did not carry. 323 rules under `pcre2` where there were 313,
  334 under `relaxed` where there were 324.
- **Where a choice stands decides what it costs: four findings, each read before a build.** The generator's census
  (`ast_pipeline G.ebnf --report-fusibility-census`) and the parser generated from a candidate into a scratch
  directory (half a minute, no build) say what a form does to the rules around it.
  1. *Two alternatives that can begin alike cost their rule a tournament.* With `N` in both lists of letters (the fifth candidate), `parse_simple_escape_letter` is 713 lines with no choice on the first byte, a tournament of the two lists for every shorthand (8 checkpoints); in this release it chooses on the first byte again and the arm of `N` alone holds a tournament. With a third alternative in `modifier_spec` (the fourth candidate), `parse_modifier_spec` is 1,456 lines with no choice on the first byte; in this release it is the function of `1.1.111` (376 lines, no checkpoint), and its arm of `^` calls the reset's rule.
  2. *A rule read inline counts in its caller's weight.* With the two forms of the reset read inline in
     `modifier_spec`, `inline_modifiers` weighed 14 nodes where the generator inlines up to 12, and `atom` called it
     where it had read it inline, for every option group. `modifier_reset_seq` is tagged for both profiles (it has a
     form under each and none otherwise): a tagged rule stays a call, and the census reads the same inline decisions
     as for release `1.1.111` on every rule but four of the class ranges (two no longer read inline, two newly).
  3. *A tagged rule that names a rule makes that rule an entry point.* With `counted_quantifier` and `hex_digit`
     named in the lookahead of a tagged rule, and `modifier_group` in another, the parser of that candidate lost the
     value builders of six rules (`counted_quantifier` and its body, `hex_digit`, `modifier_char`, `modifier_group`,
     `modifier_item`) and built them as nodes wherever they are read (the census: 37 rules built as nodes became
     43): every counted quantifier, every hex digit, every option letter. Each tagged form of this release reads one rule with no tag
     (`simple_escape_n_checked`, `control_char_ascii`, `modifier_reset_set_only`, `modifier_reset_any`): the plan of
     every rule of `1.1.111` is unchanged but `modifier_spec`'s, which names the reset's rule.
  4. *A negative lookahead over a tagged rule does not follow the profile.* The engine reads it with the gate
     open, by design (`ENGINE-UNIVERSAL-SERVICES.46`), and emits the bypass into `memoized_call` for the whole
     parser. A candidate that switched a guard off with a tagged marker accepted `\N{name}` under the default
     profile. A profile is told by which tagged alternative is read, never by a lookahead.
  Of the 1,051 functions of the parser of `1.1.111`, 39 differ in this release's and none is gone: 31 are those of the escape and class rules this release narrowed; four differ by one line (`modifier_spec`, and `atom`, `inline_modifiers` and `scoped_inline_modifiers`, which read it inline: the arm of `^` calls the reset's rule); the last four are the fused twins of `modifier_spec` and `inline_modifiers`, for the same call, and the table of rule names. 30 functions are new.
- **The candidates before this one.** The first did not keep `\N{U+hex}`: it would have refused a pattern that is
  valid in UTF mode. The second, third and fourth also refused a `DEFINE` group with two branches, and put that and
  the option reset into the rules every conditional and every option group enters. The second kept `DEFINE` out of
  the general conditional with a lookahead, and the sample generator, which reads no lookahead, wrote
  `(?(DEFINE)|)` twice in 2,000 samples. The third and fourth did it by the rules themselves: `conditional` became
  a choice of three and `modifier_spec` gained a third alternative. Forty conditionals after one group read 20.8 µs
  on the release probe and 25.7 on the fourth candidate's (123 ns each), forty `(?i)` 9.5 µs and 12.4 (72 ns each);
  literal guards before the new alternatives changed neither; its A/B read `pooled_delta_pct=+0.810`, green, with
  +4.1 % on the patterns that hold a reference or a condition (`ENGINE-UNIVERSAL-SERVICES.136`, its third need, has
  the profile). The fifth was the escapes alone, and its A/B was refused: `pooled_delta_pct=+1.145`, every
  population between +1.1 % and +2.0 %, the patterns the grammar cannot touch among them. Instructions retired
  said what the seconds could not: the semantic runtime had cost every capture group two allocations since
  `PGEN-ENGINE-UNIVERSAL-SERVICES-0215` (`ENGINE-UNIVERSAL-SERVICES.134`, reopened and repaired in this commit), and the letter `N`
  in both twins had cost every shorthand a tournament. Candidate 5 on the runtime before the engine repair: +1.016 % and +1.223 % on the same two populations; `\d` +187 instructions per parse where the grammar of `1.1.111` on that runtime read +40: 147 instructions for each shorthand, the tournament of the two letter twins.
  Six more forms were then read by the census and the emitted parser alone, with no build: the findings above. The
  twelfth was built, exact on the oracle, green in time (`pooled_delta_pct=-1.587`), and WRONG: its first battery
  stopped on two unit tests. One held `(?^-i)AB`, and the other `[\j]` and `[\I-x]`, as valid texts: PCRE2 refuses
  the three, and the tests are corrected. The second also held `[\N{U+00E9}]`, and there the test was right: every
  candidate since the first guarded a class member with `!"N"` and refused `(*UTF)[\N{U+00E9}]`, which PCRE2
  compiles and `1.1.111` accepts. The oracle asks under default options, where that text is refused either way, and
  my lists asked the class forms without UTF mode. The thirteenth lets `N` through before `{U+hex}` and is this
  release. `DEFINE` with two branches (1 row) is not in it: `conditional` has no literal of its own to stand a
  choice below, and waits for `.136`.
- **Read after the release, 2026-12-01 (`PGEN-REGEX-PCRE2-0064`, no parser byte): what the slice of `REGEX-0128` has to build, and ledger `REGEX-0129`.**
  - *How PCRE2 reads `\N{U+hex}`* (`pcre2test` 10.47, UTF mode; 43 texts through a scratch script, the verdicts of the tracked ones in `escapes/code_point_escape.txt`): a blank or a tab may stand after `{` and before `}` (`\N{ U+41 }` compiles), never between `U+` and the digits (error 167); a lower-case `u` is error 137, no digit 178, a non-hex character 167. It is read in a pattern (and takes a quantifier), as a member of a class, as an endpoint of a range (`[\N{U+41}-\N{U+5A}]`, `[a-\N{U+7A}]`; a descending one is error 108) and in an extended class. Outside UTF mode every form is error 193.
  - *More false refusals of release `1.1.112`, same missing rule* (added to the ledger row of `REGEX-0128`): `\N{ U+41 }`, `\N{U+41 }`, `[\N{ U+41 }]`, `(?[ \N{U+41} | [b] ])`, `[\N{U+41}-z]`.
  - *A first candidate, read on the interpreter alone* (scratch, `rust/target/routed_in_5/g11/make_n1.py`): one rule tagged for the default profile, `codepoint_escape = "N{" brace_ws? "U+" hex_digits brace_ws? "}" -> {type: "escape", kind: "codepoint", digits: $4}`, read by `escape_unit`, `class_escape_unit`, `class_range_escape_unit` and `class_range_decodable_escape`; the two guards of `\N` lose their exception (`'N' !( &"{" !counted_quantifier )`, and `!"N"` in a class). It lints clean under both profiles. On the 43 texts it reads the pattern, class-member, blank and extended-class forms as PCRE2 does, and under `relaxed` every verdict and every tree is the release's. **What it does not do yet:** a range with such an endpoint is refused, because the engine's `decode_char_literal_to_codepoint` (the reader behind `value_compare_codepoint`) does not know the notation and answers "not applicable", which lets `descending_class_range` match. The slice owes that reader an arm for `\N{U+H..}` (a runtime change, no generated parser moves by it; prepared as a scratch script, not compiled).
  - *The value* (`escapes/code_point_value.txt`, sixteen texts in eight readings: the pinned 10.47 8-bit library and the host's 10.48 8-bit, 16-bit and 32-bit libraries, each without and with UTF mode). Six of the sixteen are valid in no library and no mode; the release accepts five of them: `\x{100000000}`, `\o{40000000000}`, `\N{U+110000}`, `\N{U+D800}`, `\N{U+DFFF}` (ledger `REGEX-0129`, open). The bound of `\x{…}` and `\o{…}` is 32 bits, not U+10FFFF: the 32-bit library without UTF mode compiles `\x{110000}`, `\x{D800}`, `\x{FFFFFFFF}` and `\o{37777777777}`. I had first read this on the 8-bit library alone and written five more texts down as defects; the comment of `PGEN-RGX-0088` in the grammar (what one mode of one library accepts stays accepted) sent me to the other two libraries before anything was logged.
  - *The slice, then* (one slice for both entries): the rule above with its value held by the form of its digits (at most `10FFFF`, no surrogate); the braced hex and octal forms held to 32 bits the same way; the reader's arm; a TREE change under the default profile (a node `{type: "escape", kind: "codepoint", digits}` where the release gives a shorthand `\N` and literal text), told to consumers in the contract with the before and the after, `relaxed` kept as it is.
  - *Which `pcre2test`.* The host's `/opt/homebrew/bin/pcre2test` is 10.48; the oracle's record is 10.47's (`PGEN-REGEX-PCRE2-0056`), built in `rust/target/routed_in_5/pcre2_1047_build`. The five lists of `escapes/` were asked of 10.48 (their README says so). Asked again of 10.47 on 2026-12-01: 311 questions, no verdict differs. The check of `PGEN-REGEX-PCRE2-0063` that no newly refused text compiles with `(*UTF)` in front was asked of 10.48 too; on 10.47 it reads the same (`asked=235 newly_refused=72 compiled_with_utf=0`). The pinned build and its source are now named in `scripts/artifact_cleanup_keep.txt`: rebuilding them needs a download.
- **Found beside it, logged and open: ledger `REGEX-0128`.** `\N{U+hex}` is accepted as the shorthand `\N` followed
  by the text `{U+hex}`: a tree without the code point, for a consumer that compiles in UTF mode. And an extended
  class refuses it (`(*UTF)(?[\N{U+41}])`, which PCRE2 compiles), in `1.1.111` as in this release. It needs a rule
  for the code point escape, a tree change to be told in the contract: a slice of its own. The family's status
  already reads `In Progress` (`REGEX-0125`).
- **The price, read before the A/B.** Twenty tiny patterns on the release probe of `1.1.111` and on this release's (three interleaved runs of 4,000 parses each, the minimum, in ns; the timer's tick is 41.67 ns): 7 read the same, 9 one tick apart (`a` 291 → 250, `\w+` 333 → 291, `[\d]` 541 → 500, `[a-z]` 958 → 916, `[\n-\r]` 1,125 → 1,083, `(?i)a` 541 → 500, `(a)(?(1)b|c)` 1,375 → 1,416, `\x41` 291 → 333, `\o{101}` 333 → 291), 4 more than a tick apart (`(?^i)a` 500 → 666, `\cA` 292 → 375, `\N` 291 → 375, `\N{3}` 459 → 666). Among them `a` 291 → 250, `\d` 291 → 291, `(a)(?(1)b|c)` 1,375 → 1,416, `(?i)a` 541 → 500, `[\d]` 541 → 500.
  The patterns that pay are those of the three constructs that have a choice below their letter or literal: `\N`,
  `\c` and `(?^` go through a tournament of two tagged forms and the rules those read, and `\N{3}` also reads its
  quantifier twice (once in the lookahead that decides whether `{` opens one). Every other pattern reads within a
  tick of `1.1.111`.
  Beside the timing (`perf_ab/instructions.py`, instructions retired per parse, the lowest of three runs of each probe on each corpus (the largest spread between runs of one probe: 0.139 %)), this release's probe against the probe of `1.1.111`: the oracle's 1,513 patterns without a backslash -0.448 %, its 796 with one -0.659 %; of the tiny patterns, in instructions per parse, `a` -205, `abcdef` -187, `\d` -172, `[a-z]` -258, `(a)` -251, `(a)(b)(c)` -262, `(a)(b)(c)(d)(e)(f)` -466, `(?<n>a)` -94, `(?i)a` -177, `(a)(?(1)b|c)` -225 (`a` is 8,659 with the harness, `(a)` 22,097).
- **The dual-run count.** 37 where the ceiling was 38: the entry at `hex_escape` left (its `@type` line followed
  `simple_escape_letter_relaxed`, a rule with no return annotation, and was read as part of it; the rules of `N`
  stand between the two now). The gate fails below its ceiling too; the ceiling is lowered to 37 in
  `rust/scripts/ebnf_frontend_dual_run_diff_gate.sh`, with the reason.
- **The duality-hunt contract.** The lane `regex_scaled_seed0` pinned a refused sample that the generator no longer writes at that seed (the release changes which letters a rule draws after a backslash); it is re-baselined, with the counts beside it. The six lanes read `regex_canonical_seed0` 0/100, `regex_canonical_seed42` 0/100, `regex_canonical_seed7` 0/100, `regex_scaled_seed0` 0/2000, `regex_scaled_seed42` 0/2000, `regex_scaled_seed7` 0/2000.
- **The generator.** Of 2,000 samples written at fifty seeds and read back by the interpreter, the parser refuses 4 on this release where it refused 4 on `1.1.111` (1 under `relaxed`): each is a top-level `\Q` that a later `\E` ends, which PCRE2 refuses too; no sample holds a narrowed form.
- **The certificate.** At seeds 0, 7 and 42, with no profile named and with each named: `total=323 proof=24 witness=299 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=334 proof=19 witness=315 UNKNOWN=0 fully_certified=true` under `relaxed`. `sample_parse_failures=0` (spf=0) in each of the nine runs.
- **Performance.** pooled geomean over the oracle's 2,309 patterns 1070.65 → 1046.88 ns (-2.22 %), the two base sweeps 1.15 % apart; of the patterns whose verdict does not move, the 777 that hold a backslash -2.11 %, the 878 that hold `(?` -0.56 %, the 864 that hold neither -2.08 %; the 21 now refused 655 → 351 ns; the slowest pattern (line 1653) 850,416 → 876,708 ns; verdicts moved on the 21 lines alone. `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=21 over_bound=1 inherited=1 cand_max_other_ns=385417 pooled_delta_pct=-2.220`. Seven runs were made, with other repositories' jobs on the host: 3 passed custody (-4.60 %, -2.22 %, -2.11 %) and 4 were refused for custody alone, their base sweeps 4.2 to 5.4 % apart (-1.78 %, -1.44 %, -1.42 %, -0.45 %); every run reads below zero. The figures here are the median of the runs that passed custody (run 5); the build before this one, one class guard apart, read -1.59 % on a quieter host with its base sweeps 0.27 % apart. The scaling table: an extended class of 800 operands 99.6 µs (104.5 µs in release `1.1.111`), an ordinary class of 800 members 116.8 µs (117.8 µs in release `1.1.111`), 400 nested groups 3,197.3 µs (3,061.4 µs in release `1.1.111`), a blank run of 800 10.3 µs (10.2 µs in release `1.1.111`). The table was read five times and each cell is the lowest of the five. The nested groups read +4.4 % there, and each of the five readings is above `1.1.111` (+2.8 % to +7.2 %); 200 nested groups read +5.3 % and 100 read +4.2 %. The two probes retire the same instructions on those patterns (-0.135 % at 50 levels, -0.057 % at 200, -0.001 % at 400), so no work was added: time that the count does not explain, logged in `ENGINE-UNIVERSAL-SERVICES.136` beside two readings of its kind.
- **The generated parser**: 50.4 MB of Rust where release `1.1.111` had 49.3 MB.
- **Left out, and why.** `^(?(DEFINE) abc | xyz ) ` (PCRE2's error 154): built, measured and set aside on its price,
  above; the row stays in the table. `a(?{"{"})b` (error 111): an embedded code block is a declared feature of this
  parser (`REGEX-CODE-HOOKS`); whether the default profile keeps it is a decision, not a defect to fix here.
  `()(\g+65534)` (161) needs a sum. `\8` and `\9` (115) are `.135`'s.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.111` (the interpreter on `git show a3ceaf63b:grammars/regex.ebnf`, and its
    generated parser): `\j`, `[\j]`, `\o`, `\xZ`, `\c`, `\N{name}` and `(?^-i)a` are accepted, and `pcre2test` prints
    error 103, 103, 155, 178, 102, 137 and 194; 21 rows of the divergence table say so.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse` gives each text the verdict of
    the generated parser, so the grammar decides: the letter lists held the ten letters and `c`, `o`, `x`, `N` as
    shorthands, `control_escape` read `any_char`, and `modifier_spec` read a whole sequence after `^`
    (`git ls-files grammars/regex.ebnf`). With the released rules the same command refuses `\j` with
    `furthest_position=1` and `(?^-i)a` with `furthest_position=3`.
  - [x] **ADDRESSED (verified)** — through the generated parser: `escapes.txt` 101 of 102, `class_letters.txt` 124 of 124, `atom_letters.txt` 18 of 20, `options_and_define.txt` 19 of 23 and of the oracle's 24 rows asked 21 of 24 read as PCRE2 reads them (what is left: `\N{U+41}` outside UTF mode, `\8` and `\9`, a DEFINE group with two branches, a code block, a relative number above the limit); the interpreter and the generated parser are apart on no row; `make -C rust
    regex_pcre2_compile_oracle_gate`: `2309/2217/92/0`, `REGEX-ORACLE-DIVERGENCES: OK rows=92 false_accept=92 false_reject=0 defect=92 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=449 relaxed_refused=361 refused_by_relaxed_alone=0 optouts=70`; lock test
    `regex_escapes_and_option_reset_pcre2_refuses_are_refused_and_kept_under_relaxed` (29 texts accepted, 30 refused by default and accepted under `relaxed`, 3 that PCRE2 refuses under default options and the release still accepts); the
    certificate above. Every text the release newly refuses among the oracle's 21 patterns, the lock test's refused texts and the five lists (72 of 235 distinct texts) was asked of `pcre2test` once more with `(*UTF)` in front: it compiles none of them.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.111` against this one: under
    `pcre2` 1,860 patterns accepted by both, every tree byte-identical, verdicts moved on the 21 lines alone; under `relaxed`
    1,948 accepted by both, every tree byte-identical, no verdict moved. `--lint-grammar`: 323 rules, 0 errors.
    `regex_ast_shape_contract_gate` (the manifest 314 → 330 entries: 17 new or changed, 1 of `1.1.111` gone or changed, each named in the manifest's note), `regex_parser_integration_contract_gate`,
    `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` (the dual-run count at
    its new ceiling of 37) and `regex_parser_book_gate` passed; `check_generated_reproducibility.sh`: eleven of eleven generated files re-derive byte-identical, and against the baseline recorded for release `1.1.111` the regex file alone moved (by its grammar); the regex tests
    `test result: ok. 136 passed; 0 failed; 19 ignored; 0 measured; 1333 filtered out; finished in 0.06s`; the library suite `test result: ok. 1526 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 810.75s`; `clippy_on_rust_change` completed;
    `bash scripts/check_doctrines.sh` on the staged set.
  - [x] **LOCKSTEP** — the regex contract (identity, the live paragraphs, the release section, the status line of its
    identity block, which still read `Done`), the ledger, the regex book (changelog, the validator page,
    `rules-escape.md`, `rules-modifiers.md`, `json-carrier.md`), the platform book, the user guide, the status
    block, the gate's tables and bounds, the dual-run ceiling, the duality-hunt contract, the shape manifest, the bundle
    `docs/tasks/artifacts/regex_pcre2_fidelity/escapes/`, `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`, `DEVELOPMENT_NOTES.md` with two knowledge cards;
    `ENGINE-UNIVERSAL-SERVICES.134` has the repair's record (and the platform book's page on the semantic store its
    sentence), `.136` gains its third measured need and `.4.9` the 18 rows it owns; the instrument
    `perf_ab/instructions.py` is new; the decision record on correctness before speed gains the director's
    restatement of the day (a speed campaign for every parser, later).
  - [x] **NEUTRALITY TIER** — the grammar alone: no directive added, no family component. The engine repair this
    release's timing needed is in the same commit under its own leaf (`ENGINE-UNIVERSAL-SERVICES.134`, ENGINE tier,
    for every grammar).
- **Next in part 3: the engine.** Every row left waits on it, but three (165, 161 and 111). `ENGINE-UNIVERSAL-SERVICES.136`
  first: two groups of one name (37 rows) and `DEFINE` (1) have their grammar written and wait for the price of a
  directive and of a choice to fall. Then `.135` (the 29 numbered references, four names under a branch reset,
  `REGEX-0125`). The 18 rows of lookbehind length are no grammar slice: `pcre2test` reads `(?<=(?1))(ab)` and
  refuses `(?<=(?1))(a+)` (125), reads `(?<=a{1,255})` and `(?<=a{256})` and refuses `(?<=a{1,256})` (200), reads
  `(?<=a{65535})` and refuses `(?<=a{65535}a)` (187): each asks how long a text a group, a recursion or a
  backreference can match. Leaf `.4.9` of this tree (the length of a lookbehind, a measure over a sub-tree) owns
  them since this slice.

#### `ROUTED-IN-5`, part 3, seventh slice — `\N{U+hex}` is one node, and its value is a code point (DONE 2026-12-01, `PGEN-REGEX-PCRE2-0065`; regex release `1.1.113` / contract `1.1.116`; ledger `REGEX-0128`, and `REGEX-0129` in part)

- **What PCRE2 does** is in the reading of `PGEN-REGEX-PCRE2-0064` above (43 texts for the form, sixteen for the value, the
  pinned 10.47 beside the host's 10.48 in its three libraries).
- **What the release reads.** Under the default profile `\N{U+hex}` is ONE node, `{type: "escape", kind: "codepoint",
  digits}`, in a pattern, a class, a range and an extended class, with a blank allowed after `{` and before `}`. Its
  value is at most `10FFFF` and no surrogate. `relaxed` reads every such text as `1.1.112` did, verdict and tree, but
  for the ranges of the next point.
- **Found by the first build of the release: a check outside the grammar read the endpoint as the letter `N`.** The
  lock test refused `[a-\N{U+7A}]` on the generated parser where the interpreter read it. After an accepted parse
  `rust/src/regex_compile_validation.rs` orders the endpoints of a class range from the pattern's bytes; it knows no
  profile, and for `\N{…}` it returned the code of `N` (0x4E), so `a` to `\N{U+7A}` was "descending", under both
  profiles and in release `1.1.112` too (and `[\N{U+41}-A]`). It now judges no range by such an endpoint: the grammar
  does, by code points under the default profile. Under `relaxed` the two texts are read now, a verdict that moves
  towards acceptance. The engine's reader got the same care: its new arm reads `\N{…}` alone, and a bare `\N` stays
  the escaped letter it was, which `relaxed`'s ranges rely on.
- **The tree changes, and why it had to.** Release `1.1.112` read `\N{U+41}` as the shorthand `\N`, a literal `{`, the
  letter `U` under the quantifier `+`, then `4`, `1` and `}`: a pattern that matches `x{UUU41}` and not `A`. No reading
  of that tree gives the code point. The contract's section of the release shows four patterns before and after.
- **How the grammar states it: forms, no check.** `codepoint_escape` (tagged for the default profile) reads one rule with
  no tag, `codepoint_escape_form = "N{" brace_ws? "U+" codepoint_scalar brace_ws? "}"`. `codepoint_scalar` holds the
  value as `quant_bound_number` holds a bound: leading zeros, then `10` and four digits, or five digits, or four that do
  not begin with `D`, or `D` and a digit below 8 and two more, or one to three. The surrogates have no alternative, so
  the generator cannot draw one (a first form left them out by a lookahead: a text it could draw and the parser
  refuse). The two guards of the shorthand `\N` lose their exception for `{U+hex}`.
- **Five candidates, four of them read without a build.** The first (the rule alone) refused a range with such an
  endpoint: the engine's reader of a character literal did not know the notation (`ENGINE-UNIVERSAL-SERVICES.137`, in
  this commit). The second and third added the value forms, with a strict and a relaxed twin inside `hex_escape` and
  `octal_escape` for the 32-bit bound of `REGEX-0129`. The generator's census (`ast_pipeline --report-fusibility-census`)
  said what that costs before any build: the two rules lose their encodable form, and `escape_unit` goes from 4
  encodable alternatives to 2, `class_escape_unit` from 3 to 1, `class_range_escape_unit` from 2 to 0. The fourth gave
  each tagged form one untagged rule of its own and read the same. The fifth, released, leaves `hex_escape` and
  `octal_escape` as they were (their emitted functions are byte-identical to `1.1.112`'s, every encodable count is
  unchanged, no rule of the release becomes a cascade root) and `simple_escape_n_checked` is read inline. So the 32-bit
  part of `REGEX-0129` stays OPEN, with that reason in the ledger; its `\N{U+…}` part is released.
- **Measured.** At seeds 0, 7 and 42, with no profile named and with each named: `total=330 proof=24 witness=306 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=340 proof=25 witness=315 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0` (spf=0) in each of the nine runs. Timing against the preserved probe of `1.1.112`: pooled geomean 1047.81 → 1046.48 ns (-0.13 %), the two base sweeps 0.30 % apart: no measurable change; the patterns that hold a backslash -0.18 %, those that hold `(?` -0.09 %, those that hold neither -0.11 %; `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=0 over_bound=1 inherited=1 cand_max_other_ns=386542 pooled_delta_pct=-0.126`. Instructions retired (`perf_ab/instructions.py`, the lowest of three runs, largest spread between runs of one probe 0.148 %) against the same probe: the oracle's patterns without a backslash -0.013 %, those with one -0.009 %. Per construct, instructions per parse against `1.1.112` (the tree of `\N{U+41}` and `[\N{U+41}]` differs, so those two compare two readings): `a` +0.3, `\d` +9.7, `\N` -719.6, `\N{3}` -915.6, `\n` +9.2, `\x41` +15.2, `\x{41}` +16.4, `\101` +16.2, `\o{101}` +16.7, `\cA` -12.9, `\p{L}` +16.8, `\N{U+41}` -7,776.0, `[\d]` +32.3, `[\x41]` +50.5, `[\x41-\x5A]` +85.4, `[\N{U+41}]` -15,447.7, `[a-z]` -15.6, `(a)` +0.0, `(?[\d])` -4.9.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.112` (`parseability_probe --parse regex FILE`, and the interpreter on
    `git show fecf23461:grammars/regex.ebnf`): `(?[\N{U+41}])` and `\N{ U+41 }` are refused where `pcre2test` 10.47 compiles
    them in UTF mode; `\N{U+41}` is accepted with a shorthand `N` and five more pieces; `\N{U+110000}` is accepted where
    no PCRE2 library compiles it.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse FILE --interpret-parse-ast-json`
    gives the generated parser's verdict and tree, so the grammar decides (`git ls-files grammars/regex.ebnf`): no rule
    read the form; `simple_escape_n_checked` let `N` stand before `{U+hex}` and the pieces after it read the braces'
    text. With the released rules the same command refuses `\N{U+110000}` with `furthest_position=10` and reads
    `\N{U+41}` as one piece.
  - [x] **ADDRESSED (verified)** — through the generated parser: the lock test's texts through the debug probe (`probe_check.py`: accepted=33 refused=18 still_accepted=2 failures=0); the six lists, read as PCRE2 reads them UNDER DEFAULT OPTIONS (where it refuses every `\N{U+…}`, which the release reads on purpose): `escapes.txt` 101 of 102, `class_letters.txt` 124 of 124, `atom_letters.txt` 18 of 20, `options_and_define.txt` 19 of 23, `code_point_escape.txt` 13 of 21, `code_point_value.txt` 5 of 16; the interpreter and the generated parser are apart on one row, `[\x{100000000}]`, which the grammar reads (ledger `REGEX-0129`, open) and the range check after the parse refuses; the lock test
    `regex_code_point_escape_is_read_whole_and_its_value_is_bounded` (33 texts accepted, 18 refused by default and accepted under `relaxed`, 2 that no PCRE2 library compiles and the release still accepts, 2 ranges ending in `\N{U+…}` that both profiles read now) and the node test
    `regex_parser_code_point_escape_is_one_node` (six patterns); the certificate above.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.112` against this one: under
    `pcre2` 1,860 patterns accepted by both, every tree byte-identical, no verdict moved; under `relaxed`
    1,948 patterns accepted by both, every tree byte-identical, no verdict moved. `--lint-grammar`: 330 rules, 0 errors.
    `regex_ast_shape_contract_gate` (the manifest 330 → 333 entries: 3 new or changed, 0 of `1.1.112` gone or changed), `regex_parser_integration_contract_gate`, `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` and `regex_parser_book_gate` passed; the oracle gate holds `2309/2217/92/0`. `check_generated_reproducibility.sh`: 11 of 11 generated files re-derive byte-identical from the tree, and against the baseline recorded for release `1.1.112` the regex file alone moved (by its grammar); the regex tests
    `test result: ok. 139 passed; 0 failed; 19 ignored; 0 measured; 1333 filtered out; finished in 0.07s`; the library suite `test result: ok. 1529 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 339.46s`; `clippy_on_rust_change` completed;
    `bash scripts/check_doctrines.sh` on the staged set.
  - [x] **LOCKSTEP** — the regex contract (identity, the tuple's sentence, the release section with the trees before and
    after), the ledger (two rows), the regex book (changelog, `rules-escape.md` with the rule's own section,
    `json-carrier.md`), the platform book (parser families: the handoff and the status sentence), the user guide, the
    shape manifest, the bundle `docs/tasks/artifacts/regex_pcre2_fidelity/escapes/` (its README), `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`;
    `ENGINE-UNIVERSAL-SERVICES.137` (the reader's arm, with its boxes) and `.136` (the build slot's readings).
  - [x] **NEUTRALITY TIER** — the grammar: forms, no directive added. One family component, the regex compile validator,
    which stops judging what the grammar now owns. One engine change, in the same commit under its own
    leaf (`ENGINE-UNIVERSAL-SERVICES.137`, ENGINE tier): the reader of a character literal learns a notation; it names no
    grammar, rule or kind.
- **Left open in part 3.** 92 rows, unchanged (this release closes no row of the oracle, which holds no `\N{U+`):
  `ENGINE-UNIVERSAL-SERVICES.136` 38, `.135` 33, `.4.9` 18, and 165, 161, 111. Ledger: `REGEX-0125`, and `REGEX-0129` for
  `\x{…}` and `\o{…}` wider than 32 bits.

#### `ROUTED-IN-5`, part 3, eighth slice — two groups of one name are refused as PCRE2 refuses them (DONE 2026-12-02, `PGEN-REGEX-PCRE2-0066`; regex release `1.1.114` / contract `1.1.117`; ledger `REGEX-0130`)

- **What PCRE2 does** is in the reading of `PGEN-REGEX-PCRE2-0062` above (41 texts, `duplicate_names/dupnames.txt`). The
  candidate measured there (the sixth) was exact and cost a quarter of the time of a named group; it waited for
  `ENGINE-UNIVERSAL-SERVICES.136`, whose two slices made a rule's transaction allocate nothing and a question build no
  string.
- **What the release reads.** Under the default profile a named group whose name another group already has is refused
  (PCRE2's error 143), in each spelling and wherever it stands, unless the option `J` was set before it or a branch
  reset is open around it. `relaxed` reads every such pattern as `1.1.113` did, with the same tree. 37 rows of the
  oracle close: `2309/2217/92/0` becomes `2309/2254/55/0`. No tree of an accepted pattern moves.
- **How the grammar states it.** The name asks, the marker records: `capture_name` carries
  `@predicate: regex_group_name_is_free` (phase `post`), and each of the three open markers emits
  `regex_defined_capture_name` after it (a rule that emits a name and asks whether the name exists would see its own
  fact). Until `1.1.113` the group emitted that fact when it CLOSED; it is emitted when the group opens now, so that
  `(?<a>(?<a>x))` is refused at the inner name. The references by name ask the fact at the end of the parse and read
  what they read. The composed predicate is four facts: no group has the name, or a branch reset is open (`branch_reset_open`, a
  lexical fact in a scope the group's `)` closes), or `J` was set (`dupnames_option_mark`), or the profile is `relaxed`
  (`relaxed_profile_mark`, tagged, tried inside each marker before the name).
- **The option `J`: five forms read in the generated parser before any build.** Each was generated from a scratch
  grammar (`ast_pipeline G --generate-parser`, three minutes, no cargo) and its emitted functions were read and counted.
  (1) The guard and the mark inline before `modifier_spec?` in the two option groups: exact, and the certificate had no
  sample for the mark, because the sample generator writes nothing for a lookahead. (2) A rule that holds a sample
  directive `"J"`, entered behind the guard: witnessed, but an inline optional group is not tested on its first byte
  (`RGX-0078.5.i.7`, the known Mixed case), so the guard ran twice for each of the 38 % of the oracle's patterns that
  hold `(?`, where 3 % hold an option group. (3) The choice between a marked reading and a plain one as a rule read by
  one optional reference: guarded on the first byte again, but the two sides begin alike, so every option group went
  through a tournament with a semantic checkpoint; its sample directive made half of the generated option groups `J`,
  and its rule level took `modifier_seq` out of the generator's reach. (4) With that directive after a rule that has no
  return annotation, the dual-run envelope count read 39 where the ceiling is 37 (`LANG-CAPABILITY-AUDIT.10.14`).
  (5) Released: the guard and the mark INSIDE `modifier_spec`, before the options of each of its two forms. No rule
  level, no choice, no sample directive; the two option groups keep their first-byte test and `modifier_spec` its
  first-byte choice. The mark's witness comes from `J` being a rule of its own with no directive
  (`modifier_dupnames_letter`): a sample generated to reach it holds a `J`, and the parser that reads it enters the mark.
- **Measured.** At seeds 0, 7 and 42, with no profile named and with each named: `total=335 proof=26 witness=309 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=346 proof=27 witness=319 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0` (spf=0) in each of the nine runs. Timing against the probe of `1.1.113` built on the committed runtime: pooled geomean 1029.17 → 1033.00 ns (+0.37 %), the two base sweeps 0.40 % apart: no measurable change; the patterns that hold a backslash +0.56 %, those that hold `(?` +2.89 %, those that hold neither -0.01 %; `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=37 over_bound=1 inherited=1 cand_max_other_ns=378875 pooled_delta_pct=+0.372`. Instructions retired (`perf_ab/instructions.py`, the lowest of three runs, largest spread between runs of one probe 0.051 %) against the same probe: the oracle's patterns without a backslash +0.035 %, those with one +0.214 %. Per construct, instructions per parse against `1.1.113` on the same runtime: `a` -48.1 (-0.569 %), `(?:a)` -266.1 (-1.463 %), `(a)` -80.3 (-0.379 %), `(a)(b)(c)(d)(e)(f)` +13.8 (+0.016 %), `(?<n>a)` +1,669.2 (+5.593 %), `(?<n>a)(?<m>b)` +3,633.1 (+7.215 %), `(?P<n>a)` +2,127.6 (+7.027 %), `(?'n'a)` +1,726.2 (+5.789 %), `(?J)(?<n>a)(?<n>b)` +16,625.1 (+29.470 %), `(?|(a)|(b))` +12,938.9 (+24.121 %), `(?i)a` +328.7 (+2.256 %), `(a)\1` -123.5 (-0.493 %), `(?<n>a)\k<n>` +1,806.7 (+4.481 %), `(a)(?(1)b|c)` -129.3 (-0.380 %), `(?J)a` +11,928.4 (+81.754 %), `(?i:a)` +196.5 (+0.971 %), `(?<n>a)|(?<m>b)` +3,469.7 (+6.688 %), `[a-z]` +105.1 (+0.468 %).
- **Where the price of `(?J)` and of `(?|` goes** (`ENGINE-UNIVERSAL-SERVICES.136`, sixth reading, `PGEN-ENGINE-UNIVERSAL-SERVICES-0218` and `-0219`): the mark and the branch reset are written by the tenth to twelfth of `atom`'s 24 alternatives, and a tournament takes what an early alternative wrote out of the store, rolls back and replays it, at each use (a quarter of the parse of `(?J)a`), because a later alternative is still tried: `group`, the last, guarded by the one byte `(`. A named group is read by that last alternative and pays its question alone. Release `1.1.113` already paid the same price on every lookaround. The engine change is that leaf's next slice; this release changes no order in `atom`.
- **Not in this release** (five rows of the oracle, kept as defects): `J` ends neither with the group it was set in nor
  with `(?-J)`; a group's number under a branch reset is not compared; two names for one number are not refused
  (error 165). Each needs a group's number as PCRE2 counts it, or a scoped option: `ENGINE-UNIVERSAL-SERVICES.135`.
- **The duality hunt reads one refused sample again, of the class `.4.8.1` keeps.** Lane `regex_scaled_seed42`: 1 of
  2,000 generated samples is refused, with the signature `Parser did not consume full input at position #`; the other
  eight lanes read none. The sample holds a `\Q` that the generator wrote at the top level as the form that runs to
  the end of the pattern, and went on writing; the parser ends the quote at the next `\E` and reads the rest out of
  its context. PCRE2 10.47 refuses the text (error 122); the interpreter and the generated parser refuse it at offset
  105, and so do the grammar and the generated parser of `1.1.113`, at the same offset. No rule of a quoted literal
  changes in this release: it adds rules, so the samples drawn at a seed are not those of the release before. The
  signature is pinned on that lane in `duality_hunt_gate_contract_v0.json` with `.4.8.1` as its owner, as it was
  before release `1.1.111`; the leaf's entry says so.
- **Read beside it: the pinned PCRE2 has an internal error of its own.** The same sample without that `\Q` is
  accepted by the parser, and PCRE2 10.47 answers `error 170 at offset 0: internal error: unknown meta code in
  check_lookbehinds()`. Shrunk with `pcre2test` alone to `[[:>:]](?[![]]])`. 10.47 reports it for a pattern that holds
  a lookbehind and an extended class with an operator (`!`, `+`, `-`, `&`, `^`), in either order: `(?<=a)(?[![a]])`,
  `(?[![a]])(?<=a)` (`[[:>:]]` is a lookbehind to PCRE2). A lookahead beside the class, or a class with no operator,
  does not show it; an extended class inside a lookbehind gets error 125 (`(?<=(?[[a]]))`). PCRE2 10.48, the system's
  `pcre2test`, compiles each of the 28 texts tried. It is the pinned tester's defect, fixed upstream: not comparable,
  and no report is owed. No cell of the oracle has code 170 (`regex_pcre2_compile_oracle_divergences_v0.tsv`), so the
  tuple is untouched; a 170 from the pinned tester on a generated text is not a verdict on the text.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.113` (`parseability_probe --parse regex FILE`): `(?<a>x)(?<a>y)`,
    `(?<a>(?<a>x))` and `(?<a>x)(?P<a>y)` are accepted where `pcre2test` 10.47 prints error 143; 41 rows of the oracle.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse FILE` gives the generated
    parser's verdict, so the grammar decides (`git ls-files grammars/regex.ebnf`): a named group recorded its name when
    it closed (the fact `regex_defined_capture_name`, which a reference by name asks) and nothing asked whether the
    name was taken. With the released rules the same command refuses `(?<a>x)(?<a>y)` at the second name.
  - [x] **ADDRESSED (verified)** — through the generated parser: the lock test's texts through the debug probe (`probe_check_143.py`: accepted=24 refused=20 still_accepted=7 not_as_declared=0); `dupnames.txt` 32 of 41 as PCRE2 reads them, with none refused that PCRE2 accepts, and of the oracle's one-line rows of errors 143 and 165 36 of 41; the lists of the releases before read as they did (`escapes.txt` 101 of 102, `options_and_define.txt` 19 of 23, `code_point_escape.txt` 13 of 21); the interpreter and the generated parser are apart on no row; the lock test
    `regex_two_groups_of_one_name_are_refused_as_pcre2_refuses_them` (24 texts accepted, 20 refused by default and accepted under `relaxed`, 7 that PCRE2 refuses and the release still accepts); the certificate above.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.113` against this one: under
    `pcre2` 1,823 patterns accepted by both, every tree byte-identical, verdicts moved on the 37 lines and on no other;
    under `relaxed` 1,948 patterns accepted by both, every tree byte-identical, no verdict moved.
    `regex_ast_shape_contract_gate` (the manifest 333 → 336 entries: 11 new or changed, 8 of `1.1.113` gone or changed), `regex_parser_integration_contract_gate`, `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` and `regex_parser_book_gate` passed; the oracle gate holds `2309/2254/55/0`, `REGEX-ORACLE-DIVERGENCES: OK rows=55 false_accept=55 false_reject=0 defect=55 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=486 relaxed_refused=361 refused_by_relaxed_alone=0 optouts=107`. `check_generated_reproducibility.sh`: 11 of 11 generated files re-derive byte-identical from the tree, and against the baseline recorded for release `1.1.113` the regex file alone moved (by its grammar); the regex tests
    `test result: ok. 140 passed; 0 failed; 19 ignored; 0 measured; 1335 filtered out; finished in 0.05s`; the library suite `test result: ok. 1532 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 313.87s`; `clippy_on_rust_change` completed;
    `bash scripts/check_doctrines.sh` on the staged set.
  - [x] **LOCKSTEP** — the regex contract (identity, the tuple's sentences, the release section), the ledger (one row),
    the regex book (changelog, the validator chapter, `rules-atom.md`, `rules-groups.md`, `rules-modifiers.md`,
    `json-carrier.md`; the grammar reference derives itself), the platform book (parser families, diagnosing unknowns),
    the user guide, the status block, the two oracle tables and their baseline, the shape manifest, the list's README,
    `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`; `ENGINE-UNIVERSAL-SERVICES.136` (the price of the released form).
  - [x] **NEUTRALITY TIER** — the grammar alone: directives the engine already offers (`@predicate`, `@emit_fact`,
    `@fact_kind`, `@open_scope`, `@close_scope`, `@predicate_def`, `@profiles`). No engine byte, no family component.
- **Left open in part 3.** 55 rows: `ENGINE-UNIVERSAL-SERVICES.135` 33 (29 of error 115, 4 of error 143), `.4.9` 18,
  `.136` 1 (a `DEFINE` group with two branches, error 154), and 165, 161, 111. Ledger: `REGEX-0125`, and `REGEX-0129` for
  `\x{…}` and `\o{…}` wider than 32 bits.

#### `ROUTED-IN-5`, part 3 — a refusal of valid patterns in releases `1.1.111` to `1.1.114` (LOGGED 2026-12-02, `PGEN-REGEX-PCRE2-0067`; ledger `REGEX-0131`, `Root Caused`, open; documents only)

- **Found** while a candidate for the numbered references (`ENGINE-UNIVERSAL-SERVICES.135`) was read against the pinned
  `pcre2test` 10.47 on the lists of `docs/tasks/artifacts/regex_pcre2_fidelity/group_references/`: one text stayed
  apart that no reference by number explains, `(?(R&R)a)(?<R>b)` (`zero_and_lists.txt`, line 29). PCRE2 compiles it;
  the released grammar and the released generated parser refuse it.
- **Reproduced** (2026-12-02; the interpreter on the grammar of release `1.1.114`, and its `parseability_probe --parse regex FILE`):
  `(?<R>b)(?(R&R)a)`, `(?(R&R)a)(?<R>b)`, `(?<R1>b)(?(R&R1)a)`, `(?(R&R1)a)(?<R1>b)`, `(?<R12>b)(?(R&R12)a)` and
  `(?<DEFINE>b)(?(R&DEFINE)a)` are refused (`Parser did not consume full input`), and PCRE2 compiles each. Controls
  that both read: `(?<Rx>b)(?(R&Rx)a)`, `(?<VERSION>b)(?(R&VERSION)a)`, `(?<R>b)(?(R)a)`, `(?<R1>b)(?(R1)a)`,
  `(?<R>b)(?(<R>)a)`, `(?<R>b)(?&R)`, `(?<R>b)\k<R>`. `(?(R&)a)` is refused by both (PCRE2's error 162).
- **Since when.** The kept timing probes of releases `1.1.108`, `1.1.109` and `1.1.110` accept the six texts tried on
  them (five of the six above and the control `(?<Rx>b)(?(R&Rx)a)`); those of `1.1.111`, `1.1.112`, `1.1.113` and
  `1.1.114` refuse the five. A regression of release `1.1.111` (`PGEN-REGEX-PCRE2-0060`).
- **Root cause (WHY + WHERE).** WHERE: `grammars/regex.ebnf`, `recursion_condition`, third alternative,
  `"R&" existing_group_name`. WHY: `existing_group_name` is the rule that reads a BARE name in a condition; since
  `1.1.111` its checked alternative opens with four lookaheads that keep the condition's own words out of a bare name
  (`DEFINE` before `)`, `R` with digits before `)`, `R&`, `VERSION` with an operator). After `R&` every name is a
  name, and the lookaheads refuse `R`, `R1` and `DEFINE` there too. No other alternative of `condition` reads `R&…`,
  so the pattern fails.
- **The fix, measured on the interpreter** (no build; the grammar of `1.1.114` with one rule added and read after
  `R&`, `recursion_group_name = existing_group_name_checked -> $1 | existing_group_name_unchecked -> $1`): the six
  patterns are accepted, every control keeps its verdict, `condition_names.txt` reads 24 of 24 as PCRE2 does and
  `zero_and_lists.txt` 29 of 33 (28 before). The node is the one any other name gets,
  `{"kind":"recursion_named","name":"R"}`: `relaxed` returns it for these patterns today.
- **Who meets it.** A pattern that names a group `R`, `R` followed by digits, or `DEFINE` and tests recursion into it
  by name, read under the default profile by releases `1.1.111` to `1.1.114`. `relaxed` reads it. The PCRE2 oracle
  holds no such pattern: its gate's `false_reject=0` is true of its 2,309 cells and says nothing here.
- **How it was missed, and what that corrects.** The text has been in the tracked list since the fourth slice. That
  slice's record counts "5 of `zero_and_lists.txt`" among the texts the release does not check for a numbered group:
  four are (PCRE2's error 115), and the fifth is this one, which differs the other way. I counted the rows that
  differ without reading each row's direction. The list's README is corrected in this commit.
- **Owned and scheduled.** The fix is the first item of the next regex release of this tree (the ninth slice of
  part 3), ahead of the numbered references and whatever their timing reads: the grammar, a lock test on the six
  patterns and their controls, the release chain. Until then the ledger row is `Root Caused`, and the contract, the
  regex book (`rules-misc.md`), the platform book and the user guide name the defect and the way around it.

#### `ROUTED-IN-5`, part 3 — a group named `R`, or `R` with digits, tested by its bare name: one more refusal and a wrong tree (LOGGED 2026-12-02, `PGEN-REGEX-PCRE2-0068`; ledger `REGEX-0132` and `REGEX-0133`, `Root Caused`, open; documents only)

- **Found** while the cause of `REGEX-0131` was read against PCRE2's manual. The fourth slice's record, the grammar's
  comment and the regex book all say that `R` and `R` with digits are "the condition's own words". The manual says
  otherwise (vendored: `regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/doc/html/pcre2pattern.html`,
  *Checking for pattern recursion*): "If a condition is the string (R), and there is no capture group with the name R, the condition is true if matching is currently in a recursion or subroutine call to the whole pattern or any capture group. If digits follow the letter R, and there is no group with that name, the condition is true if the most recent call is into a group with the given number, which must exist somewhere in the overall pattern." "However, in both cases, if there is a capture group with a matching name, the condition tests for its being set, as described in the section above, instead of testing for recursion. For example, creating a group with the name R1 by adding (?<R1>) to the above pattern completely changes its meaning."
- **The manual's own example, run** (the pinned `pcre2test` 10.47 with the modifier `B`; release `1.1.114`,
  `parseability_probe --parse-dump-ast regex FILE OUT`): `((?(R1)a+|(?1)b))` compiles `Cond rec 1` and carries
  `{"kind":"recursion","group":1}`: alike. With the group added, `((?(R1)a+|(?1)b))(?<R1>)` compiles `Capture ref` 2
  (a test that group 2, the one named `R1`, is set) and still carries `{"kind":"recursion","group":1}`: apart.
- **`REGEX-0133`, a wrong tree, every release.** `(?<R>b)(?(R)a)`, `(?(R)a)(?<R>b)`, `(?<R1>b)(?(R1)a)`,
  `(?(R1)a)(?<R1>b)`, `(?<R2>b)(?(R2)a)` and six more of the new list `r_as_a_name.txt` (11 of its 48 texts) carry a
  `recursion` value where PCRE2 tests a group; both profiles. Where no group has the name the two sides agree
  (`(b)(?(R)a)`: `Cond rec any`; `(b)(?(R1)a)`: `Cond rec 1`). Root cause (WHY + WHERE): `grammars/regex.ebnf`,
  `recursion_condition`, first and second alternative, read `R` and `R` with digits without asking the pattern's
  names. The group may stand after the condition, so the right node depends on a fact written LATER in the text.
  The grammar can ask such a fact once the text is read (`phase: final`), and that gate refuses or accepts a pattern;
  nothing lets a rule choose its node by it. PCRE2 itself keeps the item undecided until every name is known
  (its `pcre2_compile.c`: "The case of (?(Rdigits) is ambiguous because it could be a numerical check on recursion, or
  a name check on a group's being set … We first try for a name; if not found, process the number").
- **`REGEX-0132`, a refusal of valid patterns, releases `1.1.111` to `1.1.114`.** `(?<R100000>b)(?(R100000)a)`,
  `(?(R100000)a)(?<R100000>b)`, `(?<R0100000>b)(?(R0100000)a)`, `(?<R4294967296>b)(?(R4294967296)a)` and
  `(?<R99999999999999999999>b)(?(R99999999999999999999)a)` are refused under the default profile; PCRE2 compiles each
  (`Capture ref`). The kept timing probes of `1.1.108` to `1.1.110` accept the five, those of `1.1.111` to `1.1.114`
  refuse them, and each release reads the controls `(?<R65535>b)(?(R65535)a)`, `(?<R>b)(?(R)a)` and
  `(?<R1>b)(?(R1)a)`. Root cause (WHY + WHERE): `existing_group_name`, the lookahead `!( "R" digit* ")" )`. Release
  `1.1.111` gave a number the default profile's syntax (five significant digits at most), so the recursion
  alternative refuses a longer one, and the lookahead keeps the name alternative out of every `R` with digits: no
  alternative is left. Measured on the interpreter: with the lookahead narrowed to what the recursion alternative
  reads, `!( "R" ( group_number_value | group_number_zeros )? ")" )`, the five are accepted with the name string as the
  condition's value, `(b)(?(R100000)a)` stays refused (PCRE2's error 161), and the list reads 45 of 48 as PCRE2 does
  (33 before; the three left are PCRE2's error 115 on a numbered recursion test, `ENGINE-UNIVERSAL-SERVICES.135`).
- **The same miss as `REGEX-0131`, one step earlier.** On 2026-11-30 I asked `pcre2test` for `(?(R1)a)` and
  `(?(R1x)a)` without a group of the name and concluded that `R1` is the condition's word. I did not run the manual's
  own example of the clause, which is written with the group added. The three defects come from that reading.
- **Decided.** (1) The next regex release (the ninth slice) carries the two refusals' fixes together, `REGEX-0131`
  and `REGEX-0132`: one rule added, one lookahead narrowed, a lock test on the list, the grammar's comment and the
  book's sentence corrected. No tree of a pattern accepted today moves by it. (2) The wrong tree is NOT repaired by
  halves. The half the grammar could do today (a group that stands BEFORE the condition, asked at the condition)
  would move the tree twice for a consumer and leave `(?(R)a)(?<R>b)` wrong; the repair waits for
  `ENGINE-UNIVERSAL-SERVICES.139`, opened by this commit, and ships as one tree change with its before and after in
  the contract. (3) The check that a numbered group exists (`ENGINE-UNIVERSAL-SERVICES.135`) leaves `(?(R` digits
  `)…)` unasked until then: asked today it would refuse `(?<R2>b)(?(R2)a)`, which PCRE2 compiles. The oracle's 29
  rows of error 115 hold no such condition, so its count does not move by that.
- **Logged, owned, tracked, scheduled.** Ledger rows `REGEX-0132` and `REGEX-0133`; the contract, the regex book
  (`rules-misc.md`, `rules-groups.md`), the platform book and the user guide name both, with the way a consumer can
  tell the wrong tree by its own names until the fix; the list and its README hold the texts and how they were read.

#### `ROUTED-IN-5`, part 3 — the pre-flight of release `1.1.115` finds two more refusals and a wrong tree (LOGGED 2026-12-02, `PGEN-REGEX-PCRE2-0069`; ledger `REGEX-0134`, `REGEX-0135`, `REGEX-0136`, `Root Caused`, open; documents only)

- **How they were found.** The pre-flight of the ninth slice read every tracked list on the released grammar and on
  the candidate, and counted the rows that differ from PCRE2 by their direction. One row of
  `extended_class/escapes.txt` differed the wrong way: `\_` (line 47, in the list since 2026-11-23), refused here and
  compiled by PCRE2. Two sweeps on the released parser followed (the list's README has their counts): 322 patterns
  of a backslash before each ASCII punctuation character and of `\c` before each printable character, then 99 class
  ranges with an escaped punctuation endpoint.
- **`REGEX-0134`, a refusal of valid patterns, every release measured.** `\_`, `a\_b`, `[\_]`, `[\_-a]`,
  `(?[ [\_] ])` and `\c_` are refused; PCRE2 compiles each (its manual, *Backslash*: "it is always safe to precede a
  non-alphanumeric with backslash to specify that it stands for itself"). The seven kept release probes, `1.1.108` to
  `1.1.114`, all refuse them; `relaxed` refuses them too, but `\c_`, which it reads as the escape of `c` and an
  underscore. Root cause (WHY + WHERE): `grammars/regex.ebnf`, `special_char`, the punctuation a backslash may
  precede, holds 31 of the 32 ASCII punctuation characters and has lacked the underscore since the set was first
  written (`960797af6`, 2025-09-07). A bare underscore is read by other rules, so only the escaped form found none.
  Measured on the interpreter: with the underscore in the set the 21 texts of the new list are accepted, and a guard
  on `control_escape_char_relaxed` keeps `relaxed`'s tree of `\c_` as it is.
- **`REGEX-0135`, a refusal of valid patterns, every release measured.** `[\ -a]`, `[\ -\ ]`, `[\t-\ ]`,
  `[\x20-\ ]`, `[a\ -z]` and `[\ -~]` are refused under both profiles; PCRE2 compiles each. Root cause (WHY +
  WHERE), by the trace of the released debug parser on `[\ -a]`: `value_compare_codepoint("\\" > "a") → None`, then
  `Rule 'descending_class_range' successfully parsed from 1 to 5`. The endpoint's text reaches the order predicate as
  a lone backslash (the whitespace character is lost on the way, the finding of 2026-07-09 that
  `docs/decisions/project_dollar_text_whitespace_empty_in_predicate_arg.md` records for a bare space), the comparison has no
  answer, a predicate with no answer does not stop its rule, and the rule stands in the negative lookahead
  `!invalid_class_range`: the item is refused. `.4.5.c` took the bare whitespace literal out of
  `class_range_decodable_atom` for that reason and wrote that the escape spellings resolve; that holds for `\x20` and
  `\t`, and it never held for a backslash before the character itself. Measured on the interpreter: `!whitespace` in
  the last alternative of `class_range_decodable_escape` accepts the 13 texts of the new list, and `[\ -a]` returns
  the range from a space to `a`.
- **The price of that repair, stated.** The order of a range with such an endpoint is then not checked: `[a-\ ]`,
  `[!-\ ]`, `[\ -\t]` and `[\x21-\ ]`, which PCRE2 refuses (error 108) and release `1.1.114` refuses with every
  range of that spelling, are accepted, as `[!- ]` already is. A form that keeps the check was built and measured
  (six more alternatives of `class_range_endpoint`, each returning the character's `\xHH` spelling): the interpreter
  refused the 13 valid ranges again (the list read 37 of 51); why is not traced yet, and that trace is the first
  step of the engine leaf. I chose the
  repair that accepts every valid range and five invalid ones over the released state, which refuses thirteen kinds
  of valid range: a consumer cannot write around a refusal of a pattern it was given, and the five are of a kind the
  release accepts today. The order check for them is the engine's: `ENGINE-UNIVERSAL-SERVICES.140`, opened here.
- **`REGEX-0136`, a wrong tree, measured on `1.1.114`, both profiles.** Read while the repaired range's tree was
  checked: `[\t-z]` returns `{"type":"class_range","start":"t","end":"z"}`, the very tree of `[t-z]`; PCRE2 compiles
  `[\x09-z]`. The same for `\a`, `\b`, `\e`, `\f`, `\n`, `\r` at either end. Root cause (WHY + WHERE):
  `class_range_escape = "\\" class_range_escape_unit -> $2` drops the backslash and `class_range_simple_escape`
  returns the bare character, which is the value of a punctuation escape and not of a letter escape. Outside a range
  the same escape is a typed object, and a hex endpoint is one too. The verdict is right, since the order check
  reads the raw spelling. The endpoint's typed form dates from release `1.1.59`; releases before `1.1.114` were not
  replayed (no kept probe dumps a tree).
- **Decided.** (1) The ninth slice, regex release `1.1.115` / contract `1.1.118`, carries FOUR refusal repairs:
  `REGEX-0131`, `REGEX-0132`, `REGEX-0134` and `REGEX-0135`. This replaces "the two refusals' fixes" of the section
  above: each of the four is a text PCRE2 compiles and the release refuses, each repair is a widening, and one chain
  serves them. Six rule lines move; the release is accepted only if no tree of a pattern accepted today moves, under
  either profile (`relaxed` keeps its reading of `\c_` by a guard, measured on the interpreter). (2) `REGEX-0136` is a TREE change and gets a release of its own right after, the
  tenth slice: the endpoint of a letter escape becomes the typed object the member form returns, with the tree before
  and after in the contract; whether `relaxed` moves with it is decided there, against the director's rule on tree
  changes. It goes before `ENGINE-UNIVERSAL-SERVICES.135`'s first slice: a wrong range in a consumer's compiled
  pattern outranks a missing refusal. (3) The pre-flight's direction rule now reads EVERY tracked list, not the
  lists of the slice in hand.
- **Logged, owned, tracked, scheduled.** Ledger rows `REGEX-0134`, `REGEX-0135`, `REGEX-0136`; the contract, the
  regex book (`rules-escape.md`, `rules-char-class.md`), the platform book and the user guide name the three with
  the way around each; the tenth list `escapes/punctuation_escapes.txt` and its README hold the texts and the sweeps.
- **`REGEX-0136` planned for `1.1.121`, 2026-12-16, under both profiles.** An endpoint written `\a \b \e \f \n \r \t` returns the object the same escape has as a member, `[\t-z]` starting with
  `{"type":"escape","kind":"shorthand","char":"t"}`. One rule is added, `class_range_letter_escape`, before the reading of the bare letter. Read on 17
  classes beside `pcre2test`: the escaped ones name PCRE2's characters (`[\n-\r]` is its `[\x0a-\x0d]`), the others keep their tree. The director's two conditions for a tree
  change hold: the tree of `[\t-z]` is today the tree of `[t-z]`, so a consumer cannot tell them apart, and no form with the bare letter could carry the difference. `relaxed`
  moves with it, because the reading is as wrong there. It shares the release with `REGEX-0133`, so a consumer adapts once.

#### `ROUTED-IN-5`, part 3, ninth slice — four refusals of valid patterns are repaired (DONE 2026-12-07, `PGEN-REGEX-PCRE2-0070`; regex release `1.1.115` / contract `1.1.118`; ledger `REGEX-0131`, `REGEX-0132`, `REGEX-0134`, `REGEX-0135` released, `REGEX-0137` entered)

- **What the release reads.** Four kinds of pattern that PCRE2 compiles and earlier releases refused (the records of
  `PGEN-REGEX-PCRE2-0067`, `-0068` and `-0069` above hold the readings): a condition that tests recursion by name into a
  group called `R`, `R` with digits or `DEFINE` (`(?<R>b)(?(R&R)a)`); a condition on the bare name of a group called `R`
  with six or more significant digits (`(?<R100000>b)(?(R100000)a)`); a backslash before an underscore (`\_`, `[\_]`,
  and `\c_` under the default profile); a class range that starts or ends with a backslash before a whitespace
  character (`[\ -~]`). It refuses no pattern an earlier release accepted and moves no tree of one. The tuple of the
  oracle stays `2309/2254/55/0`: the oracle holds none of these patterns.
- **How the grammar states it: eight rule lines** of `grammars/regex.ebnf`. `recursion_condition` reads the name after
  `R&` with `recursion_group_name_checked` in one alternative and `recursion_group_name_unchecked` in the next (two
  lines, where one line read `existing_group_name`). The two rules are new, one line each: they are the two rules of
  a bare name over again (`scs_capture_name -> $1.name` for the default profile, `name -> $1` for `relaxed`), each
  bound to its profile, and neither carries the guards of a bare name. `existing_group_name` keeps `R` out of a bare name only before a group number or nothing
  (`!( "R" ( group_number_value | group_number_zeros )? ")" )`, where it kept out `R` before any digits).
  `special_char` holds the underscore. `control_escape_char_relaxed` refuses the underscore (`!"_" any_char -> $2`), so
  that `relaxed` keeps its tree of `\c_`. The last alternative of `class_range_decodable_escape` is
  `"\\" !whitespace class_range_simple_escape`.
- **Four forms of the name after `R&`; three were set aside, the third by the built candidate.** (1) One rule holding the two names
  (`recursion_group_name`, the form the record of `-0067` measured on the interpreter): right on every list, and the
  certificate had no witness for it, `UNKNOWN=1` in each of nine runs. Its probe (`PGEN_CERT_COVERAGE_DEBUG_PROBES=1`)
  built `(?<A>)(?(R&(?<A>))`: the declaration, written where the name goes. No sample made for the two name rules
  passes through `R&`, so nothing else entered the new rule. (2) The choice in a group below the literal,
  `"R&" ( existing_group_name_checked | existing_group_name_unchecked )`: certified at seed 0, and it MOVES THE TREE. `$2`
  is then the group's value, an object, and `name` is no longer a string: 12 of 69 trees apart under `relaxed` on
  `r_as_a_name.txt` and `condition_names.txt`. (3) One alternative per rule of a BARE name (`existing_group_name_checked`,
  `existing_group_name_unchecked`): the pre-flight's certificate was whole, and the chain stopped on 2026-12-07 at the
  certificate of the BUILT candidate, `UNKNOWN=1` (`existing_group_name`) in the six runs of the default profile. The
  pre-flight ran on the released binary, and a certificate counts a sample's rules with the parser built into the
  binary: there `(?(R&A))` still passed through `existing_group_name`. In the candidate only a bare name enters that
  rule, and the generator cannot build a bare name's sample by force: its probe writes `(?<A>)(?((?<A>))`, in release
  `1.1.114` as well, where the rule was witnessed only on the way to the checked rule through `R&`
  (`ENGINE-UNIVERSAL-SERVICES.141`, opened here). (4) Released: one alternative per profile, each through a rule of
  its own. The probe of `existing_group_name_checked` then has one way, through `existing_group_name`, and writes
  `(?<A>)(?(A))`; the probes of the two new rules write `(?<A>)(?(R&A))` and `(?(R&A))`. The certificate is whole on
  the built candidate, and the trees are those of release `1.1.114`. Before the build, on the interpreter, the grammar
  of `1.1.114` against the candidate over 1,053 texts (the 983 of the tracked lists, the 51 of the punctuation list a
  second time from its scratch copy, 19 more conditions): 644 accepted by both under the default profile and 888 under
  `relaxed`, no tree apart, no text lost, 93 and 73 gained. A first comparison had compared verdict lines, which hold
  no tree; a control that must differ (the bare name read before the recursion test: 31 trees apart under `relaxed`)
  showed it. After the build: the oracle and every list. The rule's four alternatives all begin with `R`,
  as its three did.
- **The range repair, and the price I announced: the release pays it in two places (ledger `REGEX-0137`, entered here).** A
  backslash before a whitespace character is no longer an endpoint the grammar's order check reads, as a bare
  whitespace character has not been since 2026-07-09. On the interpreter the four ranges out of order of that
  spelling, `[a-\ ]`, `[!-\ ]`, `[\ -\t]` and `[\x21-\ ]` (PCRE2's error 108), are therefore accepted, and `-0069`
  published that as the price of the repair. The release's own cycle refused it: my lock test expected the four
  accepted and the generated parser refused them. The trace shows the grammar reading each and the compile-contract
  validator, which the registry and the embedding API run behind the generated parser, refusing each: `descending
  character class range`. The interpreter runs no validator. So the parser's verdict on the four is PCRE2's, as it
  was in `1.1.114`, and the list reads 50 of 51 through the parser (46 for the grammar alone). What stays accepted is
  the bare spelling, `[!- ]`, `[~- ]` and `[a- ]`, in each of the seven kept release probes (`1.1.108` to `1.1.114`),
  under both profiles of `1.1.114`, and in this release. Two readers miss it: the trace of `[!- ]` shows
  `class_range_endpoint` failing at the space and `descending_class_range` giving up, and the validator takes the
  dash for a trailing literal (`dash_is_trailing_literal` skips spaces and tabs before the bracket, the reading PCRE2
  has under `xx` alone). That acceptance had an owner (`ENGINE-UNIVERSAL-SERVICES.140`) and no ledger row; it has one
  now. A form that keeps
  the check (the endpoint rule returning a constant `\xHH` spelling) read 37 of 51 on the interpreter, refusing the
  13 valid ranges again; why is not traced, and that trace is `.140`'s first step.
- **Two places where the release does pay it, found on 2026-12-07 before the build.** `1.1.114` refused every range
  whose end is a backslash and a space, the valid with the invalid. This release leaves the order of that spelling to
  the validator, and the validator does not read every class: its walk takes `?[` after an ESCAPED parenthesis for the
  start of an extended class and steps over the class, and it reads a class nested in an extended class as an ordinary
  one, where a blank before the hyphen is a member. So `\(?[a-\ ]`, `\(?[!-\ ]` and `a\(?[a-\ ]` (both profiles) and
  `(?[[a - \ ]])`, `(?[[a -\ ]])`, `(?[[! - \ ]])` and `(?[ [a - \ ] ])` (the default profile; `relaxed` accepted them
  before) are accepted by this release, refused by `1.1.114` and by PCRE2 (error 108): 7 of the 22 texts of
  `window_check_144.py`, which reads both probes under both profiles and the pinned `pcre2test`, and which the battery
  runs before it writes a document. The ends `\t` and `\x20` are not concerned (the grammar checks them), nor is any
  ordinary class. The oracle holds no such pattern, which is why its sweep reads no verdict moved. I found it while
  reading the lists prepared for the next release against the probe of `1.1.114`: two of their rows had been filed as
  refusals that release would ADD, measured against this candidate alone. Decided: this release stays the grammar's
  alone, the acceptance is stated in the ledger row, the contract and the books, and the next release, the validator's
  (`1.1.116`), refuses both again; the two are published together. Set aside: the validator's repair in this release
  (its lock test, its lists and its documents are not written, and the tier of this slice is the grammar alone), and
  the validator's release first (it renumbers both).
- **Measured.** At seeds 0, 7 and 42, with no profile named and with each named: `total=336 proof=26 witness=310 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=347 proof=27 witness=320 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0` (spf=0) in each of the nine runs. Timing against the kept probe of `1.1.114`: pooled geomean 1028.47 → 1027.28 ns (-0.12 %), the two base sweeps 0.84 % apart: no measurable change; the patterns that hold a backslash -0.20 %, those that hold `(?` +0.18 %, those that hold neither -0.28 %; `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=0 over_bound=1 inherited=1 cand_max_other_ns=376000 pooled_delta_pct=-0.116`. Instructions retired (`perf_ab/instructions.py`, the lowest of three runs, largest spread between runs of one probe 0.048 %) against the same probe: the oracle's patterns without a backslash +0.018 %, those with one -0.005 %. Per construct the release touches (a condition in each form, a punctuation escape, a range from a space, a control escape), instructions per parse against `1.1.114`: `a` -1.7 (-0.02 %), `(a)` -27.4 (-0.13 %), `(?<n>a)` -28.2 (-0.09 %), `(a)(?(1)b)` -26.2 (-0.08 %), `(?<n>a)(?(<n>)b)` -18.9 (-0.04 %), `(?<n>a)(?(n)b)` -19.8 (-0.04 %), `(?<n>a)(?(n)b)(?(n)c)` +2.6 (+0.00 %), `(?<Rx>a)(?(Rx)b)` +351.1 (+0.69 %), `(a)(?(R)b)` +312.8 (+1.01 %), `(a)(?(R1)b)` +609.0 (+1.88 %), `(?<n>a)(?(R&n)b)` +207.8 (+0.39 %), `(?<n>a)(?(R&n)b)(?(R&n)c)` +435.9 (+0.60 %), `(?(DEFINE)(?<n>a))` -37.6 (-0.09 %), `(?(VERSION>=10)a)` +32.1 (+0.18 %), `(?(?=a)b)` +3.0 (+0.01 %), `\-` -1.5 (-0.02 %), `[\-]` +40.3 (+0.26 %), `[ -a]` +0.3 (+0.00 %), `[\x20-a]` -26.3 (-0.10 %), `\cA` -42.0 (-0.39 %).
- **A slip the build caught.** `-0069` stated what the PARSER accepts from a reading of the GRAMMAR (the interpreter).
  A verdict of the parser needs the validator behind it; the cycle's lock test is what told me. The lists are now
  counted through the parser, with the grammar's count beside it where the two differ.
- **Slips of mine, each caught before a build.** Two runs of the comparison harness at once wrote their pattern to one
  scratch file, and the readings of the first pre-flight's last lists were each other's (`[a-z_]` read as refused);
  the harness names its file by its process now, and everything was read again. The first pre-flight asked the
  certificate of a grammar under a scratch name, for which no generated parser is registered (0 of 9); under the name
  `regex` it showed the unwitnessed rule of form (1).
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.114` (`parseability_probe --parse regex FILE`): `(?<R>b)(?(R&R)a)`,
    `(?<R100000>b)(?(R100000)a)`, `\_`, `[\_]`, `[\ -a]` and `[\ -~]` are refused where `pcre2test` 10.47 compiles
    each; 12 texts of `group_references/r_as_a_name.txt` and 34 of `escapes/punctuation_escapes.txt`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — `ast_pipeline grammars/regex.ebnf --interpret-parse FILE` gives the generated
    parser's verdict on each text, so the grammar decides (`git ls-files grammars/regex.ebnf`). WHERE and WHY, one rule
    each: `recursion_condition` read the name after `R&` with the guarded rule of a bare name; `existing_group_name`
    kept `R` before any digits out of a bare name; `special_char` lacked the underscore; the order check received a
    backslash before a whitespace character as a lone backslash (trace of `[\ -a]`:
    `value_compare_codepoint("\\" > "a") → None`, then `descending_class_range` matched inside `!invalid_class_range`).
  - [x] **ADDRESSED (verified)** — through the generated parser: the lock tests' texts through the debug probe (`probe_check_144.py`: accepted_now=12 accepted=27 refused=7 still_accepted=3 punctuation_checks=106 trees_read=18 not_as_declared=0); every tracked list, 20 lists and 983 texts, through `pcre2test` 10.47, the interpreter and the generated parser: no text is refused that PCRE2 compiles; `escapes/punctuation_escapes.txt` 50 of 51 as PCRE2 reads them (16 in release `1.1.114`), of which the grammar alone reads 46 and the compile validator refuses the other 4, ranges out of order, `extended_class/escapes.txt` 67 of 75 as PCRE2 reads them (66 in release `1.1.114`), `group_references/r_as_a_name.txt` 45 of 48 as PCRE2 reads them (33 in release `1.1.114`), `group_references/zero_and_lists.txt` 29 of 33 as PCRE2 reads them (28 in release `1.1.114`); the other 16 lists read as release `1.1.114` read them; the interpreter and the generated parser are apart on 5 rows (`escapes/code_point_value.txt` 1, `escapes/punctuation_escapes.txt` 4). The lock tests
    `regex_a_condition_reads_a_group_named_like_its_own_words` (12 texts that releases `1.1.111` to `1.1.114` refused and PCRE2 compiles, 27 controls accepted before and now, 7 that PCRE2 and the release refuse, 3 that PCRE2 refuses and the release still accepts, the condition's value of 8 texts, and 4 values held wrong while `REGEX-0133` is open) and
    `regex_a_backslash_before_an_underscore_or_a_space_is_that_character` (30 texts that release `1.1.114` refused under both profiles and PCRE2 compiles, 3 it refused under the default profile alone, 13 controls accepted before and now, 3 that PCRE2 and the release refuse, 4 ranges out of order with an escaped whitespace end that the grammar reads and the compile validator refuses, 3 with a bare whitespace end that PCRE2 refuses and the release accepts as `1.1.114` did (`REGEX-0137`), and the tree of 6 texts); the certificate above.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.114` against this one: under
    `pcre2` 1,823 patterns accepted by both, every tree byte-identical, no verdict moved; under `relaxed`
    1,948 patterns accepted by both, every tree byte-identical, no verdict moved.
    Outside the oracle, 7 measured texts that PCRE2 refuses are accepted here and were refused by `1.1.114` (the
    bullet *Two places where the release does pay it*; ledger `REGEX-0137`; refused again by `1.1.116`).
    `regex_ast_shape_contract_gate` (the manifest 336 → 339 entries: 4 new, 1 of `1.1.114` gone or changed), `regex_parser_integration_contract_gate`, `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` and `regex_parser_book_gate` passed; the oracle gate holds `2309/2254/55/0` as before, `REGEX-ORACLE-DIVERGENCES: OK rows=55 false_accept=55 false_reject=0 defect=55 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=486 relaxed_refused=361 refused_by_relaxed_alone=0 optouts=107`. `check_generated_reproducibility.sh`: 11 of 11 generated files re-derive byte-identical from the tree, and against the baseline recorded for release `1.1.114` the regex file alone moved (by its grammar); the regex tests
    `test result: ok. 142 passed; 0 failed; 19 ignored; 0 measured; 1335 filtered out; finished in 0.05s`; the library suite `test result: ok. 1534 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 341.85s`; `clippy_on_rust_change` completed;
    `bash scripts/check_doctrines.sh` on the staged set.
  - [x] **LOCKSTEP** — the regex contract (identity, the open entries, the tuple's sentences, the release section, the
    paragraph of `REGEX-0137`), the ledger (four rows released, one entered), the regex book (changelog,
    `rules-misc.md`, `rules-escape.md`, `rules-char-class.md`, `json-carrier.md`; the grammar reference derives itself),
    the platform book (parser families), the user guide, the shape manifest, the two lists' READMEs, `CHANGES.md`,
    `docs/TASK_TREE.md`, `MEMORY.md`; `ENGINE-UNIVERSAL-SERVICES.140` (the ledger row it owns).
  - [x] **NEUTRALITY TIER** — the grammar alone: rules, lookaheads and `@profiles`. No engine byte, no family component.
- **Left open in part 3.** 55 rows of the oracle: `ENGINE-UNIVERSAL-SERVICES.135` 33, `.4.9` 18, `.136` 1, and 165, 161,
  111. Ledger: `REGEX-0125`; `REGEX-0129` for `\x{…}` and `\o{…}` wider than 32 bits; `REGEX-0133` (a wrong tree,
  `ENGINE-UNIVERSAL-SERVICES.139`); `REGEX-0136` (a wrong tree: a release of its own, a tree change entered
  in the contract with the tree before and after); `REGEX-0137` (`ENGINE-UNIVERSAL-SERVICES.140`).

#### `ROUTED-IN-5`, part 3 — RGX's three reports of 2026-12-06 taken in; the validator's walks and the options `x` and `xx` measured against PCRE2 (LOGGED 2026-12-07, `PGEN-REGEX-PCRE2-0071`; ledger `REGEX-0138` to `REGEX-0143`, `Root Caused`, open; documents only, no parser byte)

- **What RGX reported** (ReasonBraid mail of 2026-12-06, against its pin `1.1.106`; `pgen-issues/PGEN-RGX-0092.yaml`,
  `-0093.yaml`, `-0094.yaml`, report commit `a5e3d2a1`; RGX's repository was read, never written). `PGEN-RGX-0092`, a
  quoted run in a class nested in an extended class: refused by the kept probe of `1.1.108`, accepted by `1.1.109` to
  `1.1.115`; it is `REGEX-0121`, released with `REGEX-0120`. `PGEN-RGX-0093`, a backslash before an underscore: it is
  `REGEX-0134`, released in `1.1.115`. `PGEN-RGX-0094`, a blank after the hyphen of a class range: open, and two defects.
- **`PGEN-RGX-0094` is two entries, split with RGX's agreement.** `REGEX-0138`: in a class nested in an extended class
  the grammar reads the text and the compile-contract validator refuses it (`scan_char_class` takes the blank for the
  range's end). `REGEX-0141`: in an ordinary class under `xx` the grammar itself reads the blank as a member or as a
  range's end, a refusal (`(?xx)[a- z]`) and a wrong tree (`(?xx)[a b]`). The first is the validator's alone and moves
  no tree. The second needs the grammar to know which option is in force and changes a tree.
- **Found while scoping the repair.** For each construct the validator's walks do not name, I asked PCRE2 whether a
  bracket or a parenthesis inside it is pattern. `REGEX-0139`: a comment `(?#…)`, a verb's name, a callout's string and a
  class that begins with `]` are misread by the five walks, each of which has its own list of what to step over.
  `REGEX-0142`: the lookbehind walk counts a possessive mark after a bounded quantifier and a lookahead nested in the
  lookbehind as unbounded. `REGEX-0143`: it looks for `(?<=` and `(?<!` only, two of PCRE2's nine spellings.
  `REGEX-0140`: under `x` or `xx` the text of a `#` comment is parsed as pattern text. The ledger rows hold the
  reproducers, each asked of the pinned `pcre2test` 10.47 and of the debug probes of `1.1.114` and `1.1.115`.
- **PCRE2 10.47 on the scope of `x` and `xx`, measured for the repair** (79 patterns in two sweeps; the probe is
  `[a- z]`, which compiles exactly when `xx` is in force). `(?x)` alone clears `xx`, so `(?xx)(?x:…)` is `x` inside the
  group and `xx` after it; `(?-x)`, `(?^)` and `(?xx-x)` clear both; `(?xxx)` reads as `xx`; `(?xix)` is NOT `xx`, and
  `(?x)(?x)` is `x`. An option set inside ANY group ends at the group's close: a capture, a named group, an atomic
  group, a lookaround in either spelling, a branch reset, `DEFINE`, a scan-substring, a scoped setting, the assertion of
  a condition. A later alternative inherits it, at the top level and from the yes branch of a condition to the no
  branch. Only a space and a tab are ignored in a class; a newline is a range's end. An escaped space stays a member.
- **Decided.** (1) The tenth slice is regex release `1.1.116`, the validator alone: `REGEX-0138`, `REGEX-0139`, and
  `REGEX-0142` for the mark and the nested lookaround. One reader of a pattern's items replaces the five walks' own
  lists. Measured on a scratch copy against PCRE2: 188 corner patterns, 75 apart before and 3 after (the 3 belong to
  other open entries); over the oracle and the tracked lists no verdict of the parser moves. Not a byte of it is in this
  commit. (2) The release refuses three families that PCRE2 refuses: a range out of order to an escaped space in a class
  after `\(?`, the same range in a class nested in an extended class with a blank before the hyphen (both accepted
  since `1.1.115` alone: release `-0070`'s record), and a scan-substring list that names a missing group in a pattern
  the walks miscounted (accepted by `1.1.114` too). RGX, asked on 2026-12-07 about each of the three, had no objection to its refusal under both profiles (its public command already rejects the nested range); told the same day that `relaxed` keeps the second, it adds the profile controls to its publication checks.
  Under `relaxed`, measured on the prototype over 2,956 patterns (the oracle, the tracked lists, the release's lists):
  it refuses 11 that the released validator accepts. Four are ranges out of order with a blank before the hyphen in a
  nested class, which `relaxed` has accepted for every end since `1.1.109` (`(?[[z - a]])`; of 26 hand-written texts of
  that family the prototype would take 15 from `relaxed`). Decided: the hook receives the resolved profile, as
  `pre_parse` does (an engine service, no family name in it), and the validator reads a nested class as the active
  profile's grammar reads it, so `relaxed` keeps that family. The five scan-substring texts are refused under both
  profiles: that check is made under both in every release, what moves is its count of groups, and an opt-out would
  keep a miscount. Owed before the freeze of `1.1.116`: the same measurement on the built candidate, with the gate
  that `relaxed` loses the scan-substring family and nothing else. (3) `REGEX-0143` is held out of
  `1.1.116` at RGX's request: on its pin the alphabetic lookbehinds compile and return results, so RGX reviews the
  refusal first. When it ships it is a narrowing with a `relaxed` opt-out, through the profile that `1.1.116` hands the
  validator's hook. (4) The sign of `(?+1)` in a lookbehind stays refused: read as a sign it accepts a pattern of the
  oracle that PCRE2 refuses for its call of a missing group; `ENGINE-UNIVERSAL-SERVICES.135` owns that reading.
  (5) The eleventh slice applies `x` and `xx` in the grammar: `REGEX-0140` and `REGEX-0141`. `(?xx)[a- z]` stays
  refused until then: accepted with today's tree it would hand a consumer a range from `a` to a space. Design note,
  not built: a scope per group form closed at `)`, a fact for the blank mode in force, and a guard on the class's
  blank that reads the latest fact; the engine's built-in predicates are listed before the slice says what it lacks.
  (6) `REGEX-0136` follows in a release of its own. A consumer's report goes first; `-0069` had it next.
- **Publication, agreed with RGX** on the director's instruction of 2026-12-07 ("please agree with RGX directly what is
  best"): one push after `1.1.116` passes the full CI mirror. RGX receives each local commit id with its release and
  contract version as it lands, and the pushed id at the end. The repository stays under the 400-commit threshold.
- **A consumer request, recorded and owned.** RGX asks for a host call that returns the validated tree as a typed value
  with the limits and the structured diagnostics of the AST-dump call. `ENGINE-UNIVERSAL-SERVICES.142`, opened here.
- **Not done here.** No parser byte. The two sweeps of `x` and `xx` are in scratch and enter the tree as a reference
  list with the eleventh slice. The oracle's 18 open rows of the class `lookbehind_length` were not read one by one.
  Releases before `1.1.114` were not replayed through the validator.
- **Two findings of the ninth slice, recorded as knowledge cards here.** A check moved from one layer to another is a
  widening wherever the receiving layer does not read, and a newly accepted text is stated against the last released
  parser (`docs/knowledge/a-check-moved-to-another-layer-is-a-widening-wherever-that-layer-does-not-read.md`). The
  probe's verdict is its exit code and a line anywhere in its output: a refusal with a rule stack does not end on the
  verdict line (`docs/knowledge/the-probes-verdict-is-its-exit-code-and-a-line-anywhere-in-its-output-not-its-last-line.md`).
- **Files.** The ledger (six rows, two notes), the regex contract (the status line, three paragraphs of the snapshot,
  a maintenance update), `docs/book/src/parser-families.md` and `PGEN_USER_GUIDE.md` (one sentence, in lockstep),
  `docs/regex_parser_book/src/compile-contract-validator.md`, `rules-modifiers.md` and `rules-char-class.md`,
  `docs/tasks/ENGINE-UNIVERSAL-SERVICES.md` (leaf `.142`), two knowledge cards, `docs/TASK_TREE.md`, `CHANGES.md`,
  `MEMORY.md`.

#### `ROUTED-IN-5`, part 3, tenth slice — the compile-contract validator reads a pattern through one reader, as the profile's grammar read it (DONE 2026-12-07, `PGEN-REGEX-PCRE2-0072`; regex release `1.1.116` / contract `1.1.119`; ledger `REGEX-0138` and `REGEX-0139` released, `REGEX-0142` in part; the two places of `REGEX-0137` that `1.1.115` opened are closed)

- **What the release reads.** The validator alone: no grammar byte, no byte of the generated parser, no tree. Accepted
  now, as PCRE2 accepts it, and refused by `1.1.115` under both profiles: a blank after the hyphen of a range in a
  class nested in an extended class (`(?[[a- z]])`, RGX's `PGEN-RGX-0094`); a bracket or a parenthesis in a comment, a
  verb's name or a callout's string, and a class that begins with `]` (`(?#[z-a])b`, `(*MARK:[)b`, `(?C"[z-a]")b`,
  `[](?<=a*)]b`); in a lookbehind, a possessive mark after a bounded quantifier and a nested lookahead (`(?<=a?+)b`,
  `(?<=a(?=b*))c`). Refused now, as PCRE2 refuses it: a scan-substring list that names a missing group where a
  parenthesis that opens no group was counted (`(?C"(")(*scs:(1)a)`; accepted by `1.1.114` and `1.1.115`; both
  profiles), and a range out of order to an escaped space in the two places where `1.1.115` alone accepted it
  (`\(?[a-\ ]` under both profiles, `(?[[a - \ ]])` under the default one). The tuple of the oracle stays
  `2309/2254/55/0`: the oracle holds none of these patterns.
- **How it is built, in three places.** (1) ENGINE, neutral: the family hook `post_parse` receives the profile the
  parse resolved, as `pre_parse` does (`rust/src/families/mod.rs`, `fn(&str, Option<&str>)`); the registry passes it
  on both of its paths, and `post_parse_semantic_contract` takes it as a third argument and resolves it as a parse
  does (`rust/src/parser_registry.rs`; its caller `rust/src/parse_harness_equivalence.rs`). (2) The regex family's
  component names the profile: `compile_contract_reading` in `rust/src/families/regex.rs` gives `relaxed` its reading
  and every other call the default one. (3) The validator (`rust/src/regex_compile_validation.rs`) names no profile.
  It holds the two readings as constants, takes one through `validate_regex_compile_contract_as`, and keeps
  `validate_regex_compile_contract(input)` as the default reading. One reader, `PatternItems`, hands every check the
  pattern's items (a byte, an escape, text that is no pattern, a class, a piece of an extended class's syntax); the
  five walks' own lists are gone.
- **The profile `relaxed`, and why one reading serves a whole pattern.** `relaxed` reads an extended class as the free
  run of release `1.1.108`, where a blank in a nested class is a member, and has accepted `(?[[z - a]])` since
  `1.1.109`. Read that way, `(?[[a- z]])` is a range from `a` down to a space, so a validator that only followed the
  profile would refuse under `relaxed` a pattern the default profile accepts. The oracle gate's rule is that `relaxed`
  refuses nothing the default profile accepts. So when the `relaxed` reading of a pattern's classes refuses, the
  pattern is read once more as the default profile reads it (`class_reading_that_accepts`). A choice per class was
  set aside: it accepts `(?[ [a- z] & [z - b] ])`, whose first class is in order only as PCRE2 reads it and whose
  second only as `relaxed` reads it, and which PCRE2 refuses. The plan in the record of `-0071` did not have this
  rule; RGX is told with the commit.
- **Three things found before the build, each closed in this slice.**
  1. *The CI mirror's audit named the old lines.* `audit_regex_pcre2_compile_oracle_surface`
     (`rust/scripts/ci_workflow_local_gate.sh`) asserts the exact text of the hook's call and of the registry's two
     calls; the release would have passed its own chain and been refused at the mirror. Found by a search of every
     gate script for the lines the source step rewrites. The audit follows the new lines and asserts one more, the
     entry that takes a reading; the battery reads all five in the tree and in the audit.
  2. *The first form named the profile inside the validator*, and the neutrality check passed it
     (`scripts/check_engine_neutrality.sh`, rc 0 on a scratch copy of the tree with `Some("relaxed")` in
     `rust/src/regex_compile_validation.rs`). The check derives its forbidden profile names from the grammars its
     register classes `language`, and the register classes `regex` `meta`, an example grammar: its census prints five
     profiles, none of them regex's. The name went to the family's component by the ladder, not by the guard.
     Logged: `ENGINE-UNIVERSAL-SERVICES.143`, opened here.
  3. *The first form cost 3.75 times the released validator's instructions* on the oracle's 1,823 patterns that the
     parser accepts (1,373 to 5,151 per validation, where a parse of an oracle pattern retires 56,000 to 66,000),
     measured on a scratch binary that holds both validators, before any build. Cause: four walks over the items of every pattern, each judging every class,
     a capture inventory built whether or not a list asks for it, and a reader the compiler had not inlined. Now a
     first pass, `judged_constructs`, tells which of a bracket, a scan-substring list and a judged lookbehind the
     pattern holds, and a walk runs only for a construct that is there; the reader is inlined. A split of the reader
     into a fast and a slow path was built too, measured at -34.9 % against the released file, and set aside for the
     single inlined reader, which is simpler and measured lower. The verdicts of every form were compared over the
     3,531 lines of the population under both readings: none moved.
- **Measured.** At seeds 0, 7 and 42, with no profile named and with each named: `total=336 proof=26 witness=310 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=347 proof=27 witness=320 UNKNOWN=0 fully_certified=true` under `relaxed`, the lines of release `1.1.115`; `sample_parse_failures=0` (spf=0) in each of the nine runs. The release timing probe built from this tree is byte-identical to the kept probe of `1.1.115` (sha256 `07c20d0beac39fa5…`, 11,981,872 bytes): the validator's change does not reach that binary. The generated parser is the one of `1.1.115`, and the release timing probe, which times that parser alone, retires the same instructions per parse against the kept probe of `1.1.115` (`perf_ab/instructions.py`, the lowest of three runs): -0.009 % on the oracle's patterns without a backslash and +0.001 % on those with one, the largest spread between runs of one probe 0.049 %. No timed A/B was run: that probe never calls the validator, so it would have timed an unchanged path. The validator alone, the released file against this one in one binary (`rustc -O`, `/usr/bin/time -l`, the lowest of three runs, instructions retired per validation, the default reading): the oracle's patterns that the parser accepts 1,362.0 → 771.3 (-43.4 %); those of them that hold `(?<=` or `(?<!` 1,858.7 → 2,810.6 (+51.2 %); the eight patterns of `regex_validation_microbench` 1,427.3 → 593.5 (-58.4 %); `a` 140 → 96, `[a-z]` 378 → 416, `(?#a)b` 275 → 183, `(?[ [a-z] ])` 823 → 625, `(?<=a)b` 447 → 537, `(?<=(?=a)b)c` 793 → 1,023, `(a)(*scs:(1)b)` 902 → 1,477, `(?<n>a)\k<n>` 781 → 226. Under the `relaxed` reading the oracle's patterns retire 770.6.
  A pattern that holds a judged lookbehind or a scan-substring list pays more than it did, because the reader knows
  more than the old byte walk; the figures above have both. An engine-neutral speed campaign waits for functionality
  (the director, 2026-12-01), and no regex-only fast path was built.
- **Left as it is, on purpose.** The sign of a relative call in a lookbehind, `(?<=(?+1)a)(b)`: read as a sign it
  would accept line 4615 of the oracle, `(?<=\bABQ(3(?+7)))`, which PCRE2 refuses (`REGEX-0142` stays open for it;
  `ENGINE-UNIVERSAL-SERVICES.135`; way around, the absolute number `(?<=(?1)a)(b)`, read on the pinned `pcre2test` and
  on both probes). RGX reported that case on 2026-12-07 as `PGEN-RGX-0095`, after the mail that told it of the
  release; its repro (14 bytes) and its control (13 bytes) were read here the same hour through `1.1.115` and the
  pinned `pcre2test`, and the report is acknowledged under `REGEX-0142`, with the same call spelled
  `(?<=\g<+1>a)(b)`, refused alike. A call inside a lookbehind is not measured at all (`(?<=(?1)a)(b*)` and
  `(?<=(?R)a)(b)` are accepted where PCRE2 answers 125): the rows of lookbehind length, leaf `.4.9`, as before.
  The seven other spellings of an unbounded lookbehind (`REGEX-0143`): RGX reviews that refusal
  first. No timed A/B was run: the timing probe times the generated parser, which did not move, and never calls the
  validator; the instruction counts above are the reading.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on release `1.1.115` (`parseability_probe --parse regex FILE`, and `--profile relaxed`
    after the file): `(?[[a- z]])`, `(?#[z-a])b` and `(?<=a?+)b` are refused where `pcre2test` 10.47 compiles each;
    `(?C"(")(*scs:(1)a)` and `\(?[a-\ ]` are accepted where it answers errors 115 and 108. `check_145.py --predict`
    asserts the verdict of `1.1.115` and PCRE2's answer for each of the lock list's texts.
  - [x] **ROOT CAUSE (WHY + WHERE)** — the message names its layer (`TOOLBOX.md`, the message-source probe): each
    refusal ends `is not accepted by the regex compile contract`, and the kept release probes, which run the generated
    parser without the validator, accept the same texts. WHERE: `rust/src/regex_compile_validation.rs`. WHY, per
    entry: `find_invalid_char_class_construct` read a class nested in an extended class as an ordinary class, a blank
    included (`REGEX-0138`); each of the five walks stepped through the bytes with its own list of what to step over,
    so a bracket or a parenthesis in a comment, a verb's name or a callout's string was read as pattern, and three
    walks ended a class at its first `]` (`REGEX-0139`); `contains_unbounded_quantifier` read every `*` and `+` in a
    lookbehind's body as an unbounded quantifier (`REGEX-0142`).
  - [x] **ADDRESSED (verified)** — through the generated parser: the lock test's texts through the debug probe (`check_145.py`: read through parseability_probe_r116: texts=114 accepted_now=64 refused_now=8 refused_now_default_only=4 relaxed_keeps=15 still_refused=9 controls=10 still_accepted_invalid=4 not_as_declared=0); every tracked list, 24 lists and 1223 texts, through `pcre2test` 10.47, the interpreter and the generated parser: no text is refused that PCRE2 compiles; the 20 lists of release `1.1.115` (983 texts) read row for row as that release read them; the four new lists: `validator_walks/extended_class_blanks.txt` 28 of 28 as PCRE2 reads them (22 in release `1.1.115`), `validator_walks/lookbehind.txt` 75 of 84 as PCRE2 reads them (57 in release `1.1.115`), `validator_walks/nested_class_by_profile.txt` 30 of 30 as PCRE2 reads them (25 in release `1.1.115`), `validator_walks/text_that_is_no_pattern.txt` 98 of 98 as PCRE2 reads them (51 in release `1.1.115`). The lock test
    `regex_the_compile_contract_reads_a_pattern_as_its_profile_read_it` (64 texts that release `1.1.115` refused under both profiles and PCRE2 compiles, 10 controls accepted before and now, 3 ranges out of order after an escaped parenthesis and 5 scan-substring lists that PCRE2 refuses and release `1.1.115` accepted under both profiles, 4 nested ranges it accepted under the default profile and 15 more of that family, each refused under the default profile and accepted under `relaxed`, 9 that PCRE2 and every release refuse, and 4 that PCRE2 refuses and the release still accepts);
    the validator's own unit tests; the certificate above. 2,974 distinct patterns (the oracle, the 24 tracked lists), each read under both profiles by the probe of `1.1.115` and by the built parser, and each moved one by the probe of `1.1.114` and by `pcre2test` 10.47: a verdict moves for 74, and each built verdict is the one predicted before the build. Under the default profile the release refuses 10 that `1.1.115` accepted (5 scan-substring lists, 5 ranges out of order that `1.1.115` alone accepted) and accepts 64 that it refused; under `relaxed` it refuses 6 (5 and 1) and accepts 64. Against `1.1.114` it refuses the 5 scan-substring lists under each profile and nothing else. PCRE2 compiles none of the texts refused and every text newly accepted.
  - [x] **NO REGRESSION** — over the oracle's 2,309 patterns, the generated parser of `1.1.115` against this one: under
    `pcre2` 1,823 patterns accepted by both, every tree byte-identical, no verdict moved; under `relaxed`
    1,948 patterns accepted by both, every tree byte-identical, no verdict moved.
    `regex_ast_shape_contract_gate` (the manifest keeps its 339 entries), `regex_parser_integration_contract_gate`, `parse_harness_equivalence_gate`, `duality_hunt_gate`, `regex_parser_family_status_gate` and `regex_parser_book_gate` passed; the oracle gate holds `2309/2254/55/0` as before, `REGEX-ORACLE-DIVERGENCES: OK rows=55 false_accept=55 false_reject=0 defect=55 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=486 relaxed_refused=361 refused_by_relaxed_alone=0 optouts=107`. `check_generated_reproducibility.sh`: 11 of 11 generated files re-derive byte-identical from the tree, and none moved against the baseline recorded for release `1.1.115` (22 artifact hashes equal);
    the semantic runtime's tests `test result: ok. 157 passed; 0 failed; 0 ignored; 0 measured; 1356 filtered out; finished in 0.04s`; the regex tests `test result: ok. 159 passed; 0 failed; 19 ignored; 0 measured; 1335 filtered out; finished in 0.06s`; the library suite
    `test result: ok. 1551 passed; 0 failed; 38 ignored; 0 measured; 0 filtered out; finished in 409.43s`; `clippy_on_rust_change` completed; `bash scripts/check_doctrines.sh` on the staged set.
  - [x] **LOCKSTEP** — the regex contract (identity, the open entries, the tuple's sentences, the release section, the
    paragraphs of `REGEX-0137` and `REGEX-0142`, the plan of the Maintenance Update), the ledger (two rows released,
    one in part, one amended), the regex book (changelog, `compile-contract-validator.md`, `rules-char-class.md`), the
    platform book (parser families), the user guide, four reference lists with their README and register rows
    (`docs/tasks/artifacts/regex_pcre2_fidelity/validator_walks/`), one knowledge card, the contract's version file,
    `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`; `ENGINE-UNIVERSAL-SERVICES.143` (opened).
  - [x] **NEUTRALITY TIER** — ENGINE, a neutral hook service (the post-parse hook receives the resolved profile, as
    the pre-parse hook does; no family's name in it), and the regex family's component (it names its own profile; the
    validator names none). Why not the grammar: the three checks are the validator's until their migrations, each
    owned (the order of a range with a whitespace end, `ENGINE-UNIVERSAL-SERVICES.140`; the groups a scan-substring
    list names, `.4.7.c`; the length of a lookbehind, `.4.9`), and a repair of the layer that refuses valid patterns
    today does not wait for them.
- **Left open in part 3.** 55 rows of the oracle: `ENGINE-UNIVERSAL-SERVICES.135` 33, `.4.9` 18, `.136` 1, and 165, 161,
  111. Ledger: `REGEX-0125`; `REGEX-0129` for `\x{…}` and `\o{…}` wider than 32 bits; `REGEX-0133` (a wrong tree,
  `ENGINE-UNIVERSAL-SERVICES.139`); `REGEX-0136` (a wrong tree, a release of its own); `REGEX-0137`
  (`ENGINE-UNIVERSAL-SERVICES.140`); `REGEX-0140` and `REGEX-0141` (the options `x` and `xx`, the next regex release,
  a tree change agreed with RGX); `REGEX-0142` for the sign of a relative call; `REGEX-0143` (after RGX's review);
  `REGEX-0144` (a quantifier after a comment, an option setting or a callout; opened 2026-12-08, below);
  `REGEX-0145` (a quantifier after a quoted run and a stray `\E`; opened 2026-12-08, below);
  `REGEX-0147` (inside a class, a hyphen beside a quoted run of several characters; opened 2026-12-08, below);
  `REGEX-0148` (a lazy or possessive mark after a stray `\E` is refused; opened 2026-12-08, below);
  `REGEX-0149` (the `]` that opens a class never starts a range; opened 2026-12-08, below);
  `REGEX-0150` (a raw control character is refused; opened 2026-12-08 by `ROUTED-IN-6`, below; the next release);
  `REGEX-0151` (any braced property name is accepted; opened the same way; ➕ 2026-12-16: PCRE2's verdict decides, as for
  `REGEX-0154`, and RGX is told before the release; it goes with `1.1.121`, through `ENGINE-UNIVERSAL-SERVICES.158`);
  `REGEX-0152` (any character above U+007F is accepted in a group name; opened the same way;
  through `ENGINE-UNIVERSAL-SERVICES.144`; it goes with `1.1.121`); `REGEX-0142` also for a quantifier after a nested lookahead.
- **Found on 2026-12-08, reading for the eleventh slice (`PGEN-REGEX-PCRE2-0073`; documents only, no parser byte).**
  - *A wrong tree under `x`, added to `REGEX-0140`.* Under `x` PCRE2 ignores white space outside a class, also between
    an item and its quantifier and between a quantifier and its mark. The kept probe of `1.1.116` returns `(?x)a +` as
    the piece `"a"` and then a space that carries the quantifier; `pcre2test` 10.47 reads `a+` (subject `aa`, match
    `aa`), `a+?` for `(?x)a + ?`, and `a+` across the comment of `(?x)a (?#c) +`. A consumer can drop a blank piece of
    the raw tree; it cannot recover a quantifier given to the blank. Not in the ledger, this tree or the contract
    before (searched). Told to RGX by mail the same hour, with the way around.
  - *What it does to the slice.* The slice is no longer a guard on the blank of a class alone: under `x` the rule that
    reads an item and its quantifier must pass over ignored text between the two and before the lazy or possessive
    mark. And the tree question is wider than the class: the effective tree outside a class changes the tree of every
    pattern that holds a blank under `x` (`(?x)a b`: three pieces today, two after). Asked of RGX the same day: the
    effective tree, or a node of its own kind for ignored text.
  - *RGX's answer (mail, 2026-12-08 13:51 UTC), and what is decided.* The effective tree under `x` and `xx`: ignored
    white space and comments omitted, the quantifier and its mark on the right item, the original source offsets kept.
    RGX has a pass of its own that moves a quantifier from ignored white space to the item before; by its own reading
    that pass misses the lazy mark in `(?x)\Aa + ?` and in `\Aa+(?#c)?` (two bytes matched on `aa`, PCRE2 one). It
    will check nested option scopes, escaped spaces, literal spaces with `x` off, and those spans. Decided by the agent:
    the effective tree under BOTH profiles, because it repairs a wrong tree; `relaxed` keeps no older shape.
    Two controls RGX added at 14:06 UTC: under `x` an escaped hash stays a literal, written `\#` or `\x23`
    (`(?x)\Aa\#b\z` and `(?x)\Aa\x23b\z` match all of `a#b`). The kept probe of `1.1.116` already reads both so:
    an escape node with the character `#`, and a hex escape with the digits `23`.
  - *Measured the same day on `pcre2test` 10.47, for the slice's controls.* `(?x)a + +` is the possessive `a++`;
    `(?x)a{2} ?` and `(?x)a ?? ` are lazy; `(?x) +`, `(?x)a+ + +`, `(?x)a{2}+ +`, `(?x)a (?i) +` and `a(?#c)(?i)+` are
    error 109; `(?xx)[a b]+ +` is possessive. A blank inside a quantifier's braces (`a{ 2}`, `a{2 }`, `a{2, 3}`) is
    read with or without `x`; a comment inside braces is not skipped (`a{2(?#c)}` matches the text `a{2}`). The kept
    probe of `1.1.116` accepts `(?x) +` under both profiles: one more acceptance of `REGEX-0140`, refused after the
    repair because the text is then a lone `+`.
  - *The engine already has the service the design note asked to look for.* `latest_fact_attribute_equals(kind,
    attribute, value)` (`ENGINE-UNIVERSAL-SERVICES.108`) reads, for a kind declared `visibility: lexical`, the latest
    fact still visible: a fact of a scope that has closed no longer governs (`.89`). The SystemVerilog grammar uses it
    for the header of an ANSI port list. The grammar's own model is the option `J`: a lookahead and an empty mark
    rule that emits the fact, inside `modifier_spec`. What is NOT measured: the cost of a scope for every group form,
    which a setting that ends at its group's `)` needs; today only the lookarounds, the branch reset and the group of
    an extended class open one. It is measured on the interpreter first, as decision (5) above says.
  - *A second defect, with no option in the pattern: ledger `REGEX-0144`, opened.* The grammar lists a comment, an option
    setting and a callout among the forms of `atom`, so a quantifier may follow each. `a(?#c)+` is returned as `"a"` and
    then the comment carrying the quantifier, where PCRE2 reads `a+`; `a+(?#c)?` as `a+` and an optional comment, where
    PCRE2 reads the lazy `a+?`. `(?#c)+`, `(?i)+`, `a(?i)+`, `(?C1)+` and `a(?C1)+` are accepted, and PCRE2 refuses each
    with its error 109. The kept probes of `1.1.113` to `1.1.116` read alike under both profiles, so release `1.1.116`
    changes nothing here. The oracle's 21 rows that expect error 109 hold none of the three forms; four of its rows
    hold a quantifier after a comment (`L(?#(|++<!(2)?`), where the verdicts agree and the tree does not. Leaf `.4.8.1`
    above names `(?#)?+` among the texts the parser refuses: that text alone is accepted by the four probes.
  - *Scheduled.* With `REGEX-0140` and `REGEX-0141`, by one mechanism: the text PCRE2 ignores between an item and its
    quantifier (a comment always; white space and a `#` comment under `x`). A tree change and a narrowing, both asked
    of RGX on 2026-12-08 before anything is built.
  - *RGX's answer on `REGEX-0144` (mail, 2026-12-08 13:51 UTC), and what is decided.* The effective tree for an ordinary
    comment group too; RGX lowers `(?#…)` to an empty node and repairs some of the transfers itself. It knows of no
    dependency on the seven forms and asks for no `relaxed` opt-out. It asks that the changed verdicts be documented,
    with controls: an option setting and a callout that take no quantifier, and a comment before an ordinary, a lazy
    and a possessive quantifier. Decided by the agent: a comment is no node under either profile. `(?#c)+`, `(?#)?+`
    and `a|(?#c)+` are then refused under both profiles: without the comment the text opens a branch with a quantifier,
    and the kept probe of `1.1.116` refuses `+`, `?+` and `a|+` under both. `(?i)+`, `a(?i)+`, `(?C1)+` and `a(?C1)+`
    are refused under `regex_default` and stay accepted under `relaxed`, with the tree they have today: `relaxed` is
    the opt-out from a refusal taken from PCRE2 (the director's directive of 2026-06-07), and there the node that
    carries the quantifier still exists. RGX confirmed the four by mail at 13:55 UTC: it consumes the default profile
    and asks that the contract state the difference between the profiles; the release's entry will hold one table of
    the changed verdicts with a column for each profile.
  - *Why the comment leaves the tree everywhere, and not only before a quantifier.* The director's rule of 2026-11-23
    allows a tree change for an objective reason and where there is no other choice. Where a quantifier follows a
    comment the tree is wrong and must change, and the comment then stands between an item and that item's own
    quantifier, where a node of its own has no place in source order. A comment kept as a node elsewhere and dropped
    there would be two rules for one construct, and a third for the `#` comment under `x`, which is dropped with the
    blanks. One rule, *text PCRE2 ignores is no node*, is what the consumer asked for. Each affected shape gets its
    before and after in the contract with the release. To read before building: every reader of the comment node in
    this repository (the generator of regex stimuli, the round-trip proof, the book's derived pages).
  - *The repair of `REGEX-0144` read on the interpreter (`PGEN-REGEX-PCRE2-0074`, 2026-12-08; nothing built, no
    tracked grammar byte).* A copy of the grammar is patched by a script and read by `ast_pipeline --interpret-parse`
    (TOOLBOX §1.5b), about a second a pattern. The patch: the comment group leaves `atom`; a run of ignored text is a
    second form of `piece` and of `inner_piece` that returns no piece (the concatenation's spread drops it); the tail of
    a piece reaches its quantifier through ignored text as it does through a stray `\E`; the lazy or possessive mark may
    stand after ignored text. Fifteen patterns read as decided: `a(?#c)+` is `a+`, `a+(?#c)?` the lazy `a+?`, `a(?#c)++`
    the possessive one, `a(?#c)b` two pieces, `(?#c)+`, `(?#)?+` and `a|(?#c)+` refused, `a{2(?#c)}` four literal pieces
    (the brace opens no quantifier there). Not decided yet: an alternative that holds a comment alone returns one
    concatenation with no piece, where the empty alternative returns no concatenation. A variant that makes them equal
    unwraps every alternative of every pattern and is refused for that. Not measured yet: the cost on the generated
    parser (a compile, in the host queue), and the option `x`.
  - *A third defect found by that reading: ledger `REGEX-0145`, opened.* `\Qab\E+` returns the pieces `"a"` and
    `"b"` with the quantifier on the second, as PCRE2 reads it. `\Qab\E\E+` and `\Qab\E\Q\E+` return one piece, the
    quoted literal `ab`, carrying the quantifier: the rule for a quantified run asks for the quantifier directly after
    the closing `\E`, and the general form then takes the whole literal as the item. PCRE2 10.47 reads `ab+` (it
    matches `ab` in `abab`, `abb` in `abb`; `\Qab\E\E{2}` does not match `abab`; `\Qab\E\E*+b` does not match `abb`).
    The kept probes of `1.1.113` to `1.1.116` read alike under both profiles. The oracle holds seven closed quotes of
    two or more characters in its 1,938 distinct patterns and a quantifier follows none, so no row could show it.
    *Repair, in the same release:* the rule for a quantified run lets the same skipped text stand before its
    quantifier. On the candidate grammar the eight forms of the ledger row return the pieces of `\Qab\E+` under both
    profiles, and `\Qab\E(?#c)+` too. A tree change with no change of verdict; RGX was told by mail at 15:31 UTC.
  - *Order of work.* `PARSER-PUBLISH.0` is first in that tree's schedule and needs compiles; the host queue gives
    this session no compile slot for some hours (three peers run first). The reading above needs none, so it was
    made in the wait. The order of what is BUILT does not change: `.0`, then this slice.
  - *The whole slice read on the interpreter against PCRE2's compiled code (`PGEN-REGEX-PCRE2-0075`, 2026-12-08;
    nothing built, no tracked grammar byte).* The copy of the grammar now holds the four entries.
    - *The check.* The interpreter reads a pattern with the candidate grammar. The tree is written back as a
      pattern in which nothing is left to ignore: each literal blank and `#` escaped, each comment and ignored
      blank gone, each quantifier directly after the item the tree gives it to. `pcre2test` 10.47 compiles the
      pattern and the rewritten one and prints the code of both (`/B`, UTF mode). The same code means the tree
      is PCRE2's reading. On 56 chosen rows the released grammar shows its known defects (39 with another code,
      4 with another verdict, 1 more that is the validator's to refuse) and the candidate none: the check tells
      them apart.
    - *What the candidate holds.* Text PCRE2 ignores is no node: a comment group always; under `x` a blank, the
      five characters U+0085, U+200E, U+200F, U+2028 and U+2029, and a `#` comment to the end of its line.
      The option in force is a fact with two attributes (outside a class, inside a class), emitted by an empty
      rule that stands before the option letters, into a scope. One kind of scope: a setting opens one when
      none is on top; a group pushes one when one is on top and pops one when one is on top at its end; the
      branches of a conditional share one and its assertion has its own. A pattern that neither sets nor resets
      `x` opens no scope and emits nothing. Under `xx` a space or a tab inside a class is ignored: after `[`, before
      `^` (still the negation), before an initial `]` (still a member), on both sides of a range's hyphen; a newline
      and `#` stay members (measured on PCRE2, eleven patterns). A `#` comment ends where the newline convention
      says: a start option (`(*CR)`, `(*LF)`, `(*CRLF)`, `(*ANYCRLF)`, `(*ANY)`; the last one wins) emits it as
      a fact. An option setting and a callout take no quantifier under the default profile and keep today's
      reading under `relaxed`. The quoted run of `REGEX-0145` reaches its quantifier through the same text.
    - *Two faults of the candidate that the check found and rows chosen by hand had not.* Both come from one
      fact: a choice in a PGEN grammar takes the LONGEST alternative, and the first only on a tie. (1) With `x`
      in force, `(?x)a| +b` was accepted: the blank read as a literal, with its quantifier, is longer than the
      blank read as ignored text, and PCRE2 refuses the pattern (error 109). Repair: under `x` a blank, a `#`
      and the five characters are refused as literals, and under `xx` a blank is refused as a class member
      (`(?xx)[a-c -z]` had been read as a range from the blank to `z`). (2) The comment form for the default
      convention, which had no condition, ran past a carriage return and won over the form for `(*CR)`.
      Repair: that choice is marked `@branch_policy: ordered`, and so is each choice between empty marker
      rules, which had relied on the tie rule. Before those, a first design with two kinds of scope closed the
      wrong one in `(?x)(?(?=a)(?-x:\Q\E)) {1,2}`; the one-kind rule above replaced it.
    - *Read so far.* Generated patterns, 3,000 over the successive writings (nested groups of every kind,
      settings and resets, quantifiers, comments, quoted runs, classes, start options): the first 300 showed
      the scope fault; the same 300 after it, 134 the same code and 166 refused by both; 800 more showed the
      literal blank once, beside seven references to a group that does not exist; the next 800, after both
      repairs, 330 the same code, 455 refused by both, and 15 rows
      the interpreter cannot judge: 8 where PCRE2 reports a reference to a group that does not exist
      (documented in the contract as still accepted), 5 that belong to the validator (three ranges out of
      order, two lookbehinds of no fixed length) and 2 the check could not write back. The last 800 and the
      chosen rows are in the bullet on `REGEX-0148` below.
    - *The oracle's patterns, the released grammar beside the candidate.* The 1,938 distinct patterns of the
      PCRE2 oracle's 2,309 cases, each read by both grammars on the interpreter under the default profile (the
      writing before the repair of `REGEX-0148`): no verdict moved; 1,931 trees are the same, byte for byte;
      7 moved. Two lose their comment nodes and nothing else (`((?x)(?#))#(?'abc')` and one pattern of 450
      characters with three comments). Five move further: four hold `(?x:` or `(?xx:` with blanks, a comment
      or blanks in a class (lines of PCRE2's own tests of these options), and one is `L(?#(|++<!(2)?`, the
      quantifier after a comment of `REGEX-0144`. The seven asked of PCRE2 with the check above, on the last
      writing: six compile to the code of the candidate's tree, and the seventh, the long one, holds a
      construct the check cannot write back. On the released grammar's trees four of the seven compile to
      other code, and three cannot be asked because of their comment node.
    - *Owed.* One more generated run and the same oracle comparison on the writing that holds the repairs of
      `REGEX-0147` and `REGEX-0148`; the oracle comparison under `relaxed`. The next commit of this tree
      records them.
    - *Decided.* An alternative that holds only ignored text (`a|(?#c)`, `(?x)a| `, the pattern `(?#c)`) is the
      empty alternative: the shape `a|` and the empty pattern have today. This closes the question left open by
      `-0074`, without touching any other alternative. UTF mode is the reference, as elsewhere in the contract,
      so the five characters above are ignored under `x`. An option or a newline convention given to the
      compiler and not written in the pattern is invisible to the parser: the contract will say so. The mode is
      asked after a blank or a `#` was read, never before; a group asks twice whether a scope is on top. What
      that costs on the generated parser is not measured.
    - *An engine item the tracked grammar needs.* The grammar notation has no way to name a code point in a
      quoted literal (`decode_quoted_literal_body` knows `\n \r \t \f \v`, the backslash and the two quotes).
      The five characters and NUL must not stand raw in a grammar source. An escape for a code point is a
      notation service for every grammar, tier ENGINE, built with this slice; `(*NUL)` is not in the candidate
      for that reason and enters with it.
    - *The validator's part is not designed.* The interpreter reads the grammar alone. The released parser is
      the grammar and the validator, and the refusal of `(?xx)[a- z]` in `REGEX-0141` is the validator's, which
      reads bytes and knows no option. Direction chosen, not yet read on the code: the order of a range that
      has a blank end point is judged by the grammar, which knows the option in force, and the validator stops
      judging such a range. A validator that tracked the options itself would be a second implementation of one
      rule and is refused. The grammar's check needs the text of a white-space span inside a predicate (leaf
      `.4.5.c` found it empty) or a constant operand.
    - *Readers of the comment node in this repository, read.* No Rust source reads the kind `comment`. The
      contract's sample `comment_body_counted_quantifier_as_literals` names the rule, which stays. Four pages of
      the parser's book show the node and change with the release: the rule's own section, the carrier table,
      the atom list and its table, the schema history.
  - *The check met `REGEX-0137` again. The entry `REGEX-0146` that `-0075` opened for it was a DUPLICATE and is
    rejected (`PGEN-REGEX-PCRE2-0076`, 2026-12-08).* `REGEX-0137` is in the ledger since 2026-12-07 with `[!- ]`,
    `[~- ]` and `[a- ]`, the same two readers and the owner `ENGINE-UNIVERSAL-SERVICES.140`; the regex book has
    its note on the page of character classes. I opened the second entry from the check's output without
    searching the ledger for the repro or for `dash_is_trailing_literal`, which its cause names: found within
    ten minutes of the commit, while reading that leaf for the validator's part. Corrected in the same hour: the
    row is `Rejected`, its findings are in the row of `REGEX-0137`, the book keeps one note, RGX has the
    correction by mail (16:46 UTC). `REGEX-0147` and `REGEX-0148` were then searched against every row: the
    nearest are `REGEX-0070` (a quote of one character as a range end, released) and `REGEX-0099` (a
    quantifier directly after an empty quote, released). What follows is what the reading added to
    `REGEX-0137`. The generated patterns of the check held
    ranges out of order that the interpreter accepted. The released parser refuses most of them, by its validator.
    It accepts one family: `[b- ]`, a range that ends at an unescaped space or tab standing directly before the
    class's `]`, with a start above it. Eight forms verified on the kept probes of `1.1.113` to `1.1.116`, alike
    under both profiles: `[b- ]`, the same with a tab, `[!- ]`, `[^b- ]`, `[\x62- ]`, `[b-  ]`, `[b- \E]`,
    `[b- \Q\E]`. The tree holds the range, start `b`, end a space. PCRE2 10.47 refuses each (error 108).
    Controls: `[a- b]` refused by both; `[ - ]` and a tab to a space accepted by both; `(?xx)[b- ]` compiled by
    PCRE2. *Cause, read in the code:* the grammar's `descending_class_range` does not form for an unescaped blank
    end point and leaves the range to the validator (`.4.5.c`); the validator's `dash_is_trailing_literal` skips
    spaces and tabs after the hyphen before it looks for the `]`, since the commit of 2026-04-15, and judges no
    range. None of the oracle's 2,309 cases holds a hyphen, blanks and the `]` in a row. *Repair:* in this slice,
    with the validator's part above; `.140` is its engine part. `-0075` said "refused under both profiles": wrong.
    `relaxed` is a superset of the default profile, the opt-out of every narrowing (the director, 2026-06-07:
    `docs/decisions/project_regex_pcre2_faithful_by_default_relaxed_optout.md`), and the plan under `.140`
    already said so: the default profile refuses, `relaxed` keeps accepting with today's tree. RGX was told by
    mail at 16:21 UTC
    and asked whether any of its texts depends on one of the eight forms. Its answer, 16:30 UTC: none does; its
    adapter refuses both forms today. It also refuses `(?xx)[b- ]`, which PCRE2 compiles: that pattern returns
    the members `b` and `-` after the release (`REGEX-0141`).
  - *A fourth defect, found by the same check: ledger `REGEX-0147`, opened.* `[\Qab\E-z]` returns the quoted
    literal `ab`, the member `-` and the member `z`. PCRE2 10.47 compiles `[a-z]`: `a`, and the range from `b` to
    `z` (it matches `m` and not `-`). At a range's end alike: `[a-\Qyz\E]` is the range from `a` to `y` and `z`
    in PCRE2. Also `[\Qab\E-\Qyz\E]`, `[^\Qab\E-z]`, `[\Qab\E\E-z]`. The kept probes of `1.1.113` to
    `1.1.116` return the same body under both profiles. Right today: a quote of one character at either end,
    `[\Qab\E]`, `[\Qab\E-]`; `[\Qzb\E-a]` is refused by both, because the validator reads the range from
    `b` down to `a`. *Cause:* `quoted_class_range_atom` takes a quote of exactly one character; a longer quote is
    a member list. It is the reading of `REGEX-0145` inside a class: PCRE2 reads a quoted run character by
    character. The oracle holds 22 quotes inside a class in its 1,938 distinct patterns, none of two or more
    characters beside a hyphen (a counting script, tried first on six patterns of known answer). *Repair:* in
    this slice, a tree change and no change of verdict; the tree after uses the node shapes of today and goes to
    RGX before anything is built. Not on the candidate yet. Proposed to RGX at 16:27 UTC for `[\Qab\E-z]`: the
    quoted literal `a`, then a range whose start is a `class_quoted_range_atom` of `b` and whose end is `z`. Its
    answer, 16:30 UTC: the shape fits its converter. Its pinned adapter repairs a run on the left by itself; a
    run on the right matches the hyphen, two runs fail its conversion, and the stray end marker matches the
    hyphen. It keeps the three with its release checks.
  - *A fifth defect, found by the same check on the last writing: ledger `REGEX-0148`, opened.* Of 800 generated
    patterns read on the last writing, one differed: `.*\Q\E?`, refused by the candidate and compiled by PCRE2
    as the lazy `.*?`. The released parser refuses it too. Seven forms verified on the kept probes of `1.1.113` to
    `1.1.116`, refused alike under both profiles, each compiled by PCRE2 10.47: `a+\E?`, `.*\Q\E?`, `a+\Q\E+`,
    `a*\E+`, `a{2}\E?`, `a+\E\E?`, `a?\E?`. *Cause:* the grammar's `quantifier` asks for the mark directly
    after the quantifier; a quantifier reaches its item through a stray `\E`, a mark does not reach its
    quantifier through one. *Repair, on the candidate since:* the mark reaches its quantifier through the text a
    quantifier reaches its item through, and that text is read there only when a mark follows, so `a+\E` keeps
    its tree. The seven forms return the tree of the pattern written without the `\E`. A widening under both
    profiles. The other 799 of those 800: 311 the same code, 468 refused by both, 11 references to a group that
    does not exist, 9 the validator's. The chosen rows, 138 now: 118 the same code, 20 refused by both. Under
    `relaxed`, on the 122 rows of before: 103 the same code, 16 refused by both, and 3 accepted that PCRE2
    refuses, each a quantifier after the setting `(?x)`, which `relaxed` keeps as decided. RGX, 16:33 UTC: its
    pinned build refuses four of the forms as this parser does, and it added them to its release checks.
  - *RGX on `REGEX-0145`, 16:30 UTC.* It does not depend on a quantified `quoted_literal` node. The tree by
    character, with the quantifier on the last character, suits it. Its pinned build reads the stray end marker
    and the empty quote as this parser does today, unlike PCRE2.
  - *`REGEX-0142`, the sign of a relative call in a lookbehind (RGX's `PGEN-RGX-0095`): DECIDED 2026-12-08, it is
    repaired in this slice's release.* RGX asked for the plan at 16:30 UTC. Until today the sign waited for
    `ENGINE-UNIVERSAL-SERVICES.135`: read as a sign, the length check accepts the oracle's line 4615,
    `(?<=\bABQ(3(?+7)))`, which PCRE2 refuses for a group that does not exist (error 115), and release
    `1.1.116` kept the refusal to keep that line. Read today on the kept probe of `1.1.116`, both profiles:
    the same calls with an absolute number are accepted, `(?<=\bABQ(3(?7)))`, `(?<=(?2)a)(b)` and
    `(?<=\g<2>a)(b)` where PCRE2 answers 115, and `(?<=(?1)a)(b*)` where it answers 125. The hold kept one
    line that agreed by accident and refused a valid pattern of a consumer: the wrong trade, mine. *After:*
    `(?<=(?+1)a)(b)`, `(?<=\g<+1>a)(b)` and `(?<=\g'+1'a)(b)` are accepted, as PCRE2 compiles them. The
    validator only; no tree moves. *What becomes accepted that PCRE2 refuses,* each as its absolute spelling is
    today: `(?<=(?+2)a)(b)` and line 4615 (error 115, owned by `.135`, parts 1 and 2: the slice that follows
    this release), `(?<=(?+1)a)(b*)` (error 125, the length of a lookbehind through a call, leaf `.4.9`). The
    oracle's table of divergences gains line 4615 under `.135`, and its tuple reads one agreement fewer until
    that slice. RGX, 16:34 UTC: proceed; its own compiler refuses a missing target by number and by distance,
    and it takes a width check for the 125 class on its side. Owed at the release: the validator's comment at
    the sign, the contract's two paragraphs on this refusal, the book's page on the validator.
  - *`REGEX-0147` repaired on the candidate, and wider than recorded (`PGEN-REGEX-PCRE2-0077`, 2026-12-08;
    nothing built).*
    PCRE2 reads a quoted run in a class character by character, and the reading chains: `[a-\Qyz\E-~]` is `a` to
    `y`, `z` to `~`; `[\Qab\E-\Qcd\E-\Qef\E]` is `a`, `b` to `c`, `d` to `e`, `f`; a run of one character that ends
    a range starts none (`[\Qab\E-\Qc\E-k]` is `a`, `b` to `c`, `-`, `k`); an empty quote between is skipped.
    The kept probes of `1.1.113` to `1.1.116` return the hyphen as a member in each of six such forms (both
    profiles, eight readings alike), and `[\Qab\E-\Qc\E-k]` with a range from `c` to `k` that PCRE2 does not
    have. The 39 rows of the family on the candidate: 35 the same code, 2 refused by both, 2 refusals the
    validator owns. *The rules:* a run of two or more characters whose last character starts a range
    (`class_run_range`), an end that is itself a run, and a tail that chains (`class_run_range_tail`); each
    returns a flat list, which the class body splices. The left-over characters of a run stay a
    `class_quoted_literal`, the end points are `class_quoted_range_atom`: the two shapes RGX agreed to at
    16:30 UTC. A class escape, a POSIX class or a bracket token after such a range's hyphen refuses the class
    (PCRE2 error 150), as the grammar already does for a quote of one character.
  - *A new defect, found by a run of generated classes: ledger `REGEX-0149`, opened.* Searched first, this time:
    the ledger for `[]-`, `[^]-` and `initial_close`, the contract, the regex book, every tree, the decisions;
    no record. `[]-a]` returns `initial_close: true` and the body `-`, `a`. PCRE2 compiles the range from `]` to
    `a` (it matches `^`, not `-`). Alike `[^]-a]`, `[\E]-a]`, `[\Q\E]-a]`, `[]\E-a]`, `[]-\Qa\E]`,
    `[]-\Qab\E]`, `[]-\x61]`; `[]-a-z]` returns `-` and the range `a` to `z` where PCRE2 reads `]` to `a`, `-`,
    `z`. The kept probes of `1.1.113` to `1.1.116`, both profiles: eight readings alike for each of 21 patterns.
    Right today: `[]-]`, `[]a-c]`, `[]-\E]`, `[\]-a]`. Refused by both: `[]-A]`, `[]--]`, `[]-\d]`,
    `[]-[:alpha:]]`, by the validator, which reads the bytes PCRE2's way. `[]- ]` is accepted where PCRE2
    answers 108: that one is `REGEX-0137`. *Cause:* `class_initial_close` reads that `]`, returns a flag and
    stands outside the class's items, so no range rule sees it as a start. *Repair, on the candidate:* a class
    alternative whose first item is a range from that `]`, the three run forms included, and the alternative
    with the flag refuses when a range stands there (both would read the same length, and a tie must not decide).
    The tree after is the one `[\]-a]` returns today: `initial_close` empty, one `class_range` from `]` to `a`.
    Proposed to RGX at 16:54 UTC with the other choice named (the flag kept true beside the range); its answer
    is below.
  - *Read on the candidate that holds both repairs* (the check above, PCRE2's compiled code). The chosen rows,
    206 now: 178 the same code, 24 refused by both, 4 refusals the validator owns. Generated classes, a new
    generator (quoted runs of one to three characters beside hyphens, stray end marks, empty quotes, blanks, a
    `]` first, with and without `xx`): seed 11, 300 classes, 271 the same code, 16 refused by both, 13 the
    validator's; seed 12, 300 classes, 265 the same code, 15 refused by both, 20 the validator's. The released
    grammar on the same 600 classes, read the same way, with no validator: seed 11, 227 the same code, 43 with
    another code, 5 with another verdict, 12 refused by both, 13 the validator's; seed 12, 215, 50, 3, 13 and
    19. Owed: the oracle's 1,938 patterns on this writing under both profiles, and one more run of generated
    patterns of every kind.
  - *`ENGINE-UNIVERSAL-SERVICES.140`, its first step done: the cause is one line, read and traced.* The order
    check of a range receives a blank end point as an empty text. Traced on the interpreter with the endpoint
    rule given a blank of its own (`' ' | '\t'`): `value_compare_codepoint("b" > "") → None` for `[b- ]`, the
    same for `[ -a]` and `[ - ]`. Read in the code: a resolved argument passes through
    `coerce_unified_semantic_scalar` (`rust/src/parse_harness_interpreter.rs`, and its emitted twin in
    `ast_based_generator.rs`), which trims the text to classify it as a boolean, a number or an identifier and
    then returns the TRIMMED text as the string. A blank becomes empty; a backslash before a blank becomes a
    lone backslash: the two readings of the leaf, one cause. *Proven without a build:* an end point made to
    read a blank and a letter (` q`, `q ` or ` q `) reaches the check as `"q"`, and the check answers
    (`value_compare_codepoint("b" > "q") → Some(false)`): the letter is kept, the blank is lost. Beside it,
    the merge of a sequence's texts answers "no value" when the merged text is blank (read, not traced). The
    repair itself needs a compile, in my host slot; what to measure first is recorded in the leaf.
  - *Owed on the candidate for `REGEX-0149`:* the order of a range that starts at that `]` is judged by the
    validator alone (`[]-A]`, `[]--]`). The grammar's own order check gains that start as the next step on the
    candidate, a rule of the shape of `descending_class_range`; `[]- ]` follows `REGEX-0137`.
  - *RGX on `REGEX-0149`, 17:07 UTC.* It takes the range with `initial_close` empty: it already ignores an empty
    `initial_close` and lowers a `class_range` directly. Its pinned build matches the hyphen for `[]-a]` and the
    caret for `[^]-a]`, the reverse of PCRE2 (its reading, taken with PCRE2 10.48). It reproduced the quoted end
    and the chained ranges of `REGEX-0147` and adds the examples to its release checks. I confirmed by mail that
    the field stays in the node with the value `[]`, as in every class without that bracket; the candidate's
    tree for `[]-a]` is the tree `1.1.116` returns for `[\]-a]`, compared field by field.
  - *A second route for `REGEX-0137`, measured: the grammar alone can judge a blank end point.* A positional
    argument receives what its rule RETURNS. With one more alternative of the end point that returns the
    constant spelling `\x20` for a blank and for a backslash before a blank, the check decides, on the
    interpreter: `[b- ]` gives `value_compare_codepoint("b" > "\\x20") → Some(true)` and is refused, `[a-\ ]`
    and `[!- ]` alike; `[ -a]`, `[\ -a]`, `[ -!]` and `[ -\ ]` are accepted, as PCRE2 reads them. The variant of
    2026-12-02 is explained: it was written `-> "\\x20"`, and an annotation's string keeps both backslashes
    (traced: the check received `\\x20`, which it cannot decode, and answered nothing); `-> "\x20"` is the
    spelling. Not measured: the generated parser's reading of that constant, which needs a build. *Decided:*
    `REGEX-0137` ships in the release after `1.1.116` by one route or the other. The engine's repair is the
    first choice, the defect being the engine's; the count named in the leaf, taken in my host slot, says
    whether it fits this slice. If it does not, the grammar carries the constants in this release and `.140`
    replaces them by the text read when the engine is repaired. Under `relaxed` the range stays accepted.
  - *The candidate, two more steps (`PGEN-REGEX-PCRE2-0079`, 2026-12-08; nothing built; the interpreter reads the
    grammar alone, without the validator).* (1) The grammar judges the order of a range that starts at the `]` that
    opens a class: `[]-A]`, `[]--]`, `[]-\x41]` and `[^]-A]` are refused by the grammar under both profiles;
    `[]-\QA\E]` is still left to the validator, as every quoted end is. (2) A blank end point is judged with the
    constant spellings of the second route above, under the default profile and outside `xx`. Read again on this
    writing, 33 rows under each profile beside PCRE2: the eleven forms of `REGEX-0137` (`[!- ]`, `[~- ]`, `[a- ]`,
    `[b- ]`, `[b-<TAB>]`, `[^b- ]`, `[\x62- ]`, `[b-  ]`, `[b- \E]`, `[b- \Q\E]`, `[]- ]`) and `[ -<TAB>]`,
    `[a- b]`, `[ -\x1f]` are refused under the default profile, as PCRE2 refuses them (error 108), and accepted
    under `relaxed`; `[ - ]`, `[ -a]`, `[ -!]`, `[<TAB>- ]`, `[\x20- ]` and `[ -\x20]` are accepted; under `xx`,
    `(?xx)[b- ]`, `(?xx)[!- ]`, `(?xx)[a- z]` and `(?xx)[ - ]` are accepted, as PCRE2 compiles them.
  - *A verdict that changes under BOTH profiles, for the mail to RGX before the freeze.* `(?xx)[z - a]`: PCRE2
    refuses it (error 108), release `1.1.116` accepts it under both profiles, the candidate refuses it under both.
    Without its ignored blanks it is `[z-a]`, which both profiles refuse today, and the slice's rule (a pattern
    reads as the same pattern without its ignored text) puts it there. It enters the release's table of changed
    verdicts, which has a column per profile.
  - *Read on that candidate* (PCRE2's compiled code, as above). The chosen rows, 231 now: 188 the same code, 41
    refused by both, 2 the validator's. Generated classes, 300 a seed: seed 11, 271 the same code, 19 refused by
    both, 10 the validator's; seed 12, 265, 20 and 15; seed 13, 271, 17 and 12. Generated patterns of every kind,
    500 (seed 31): 197 the same code, 300 refused by both, 3 references to a group that does not exist
    (`ENGINE-UNIVERSAL-SERVICES.135`). No row with another code or another verdict. The validator's ten rows of seed
    11, read one by one: a newline or a quoted character as an end point, and a backslash before a blank under `xx`;
    those of seeds 12 and 13 are counted and not read.
  - *The oracle's 1,938 patterns, the candidate against the released grammar, under each profile:* 1,931 return the
    same tree and 7 differ, the same 7 under both profiles; no verdict moves. Each of the 7 holds `x`, `xx` or a
    comment, the readings of `REGEX-0140`, `REGEX-0141` and `REGEX-0144`: the slice's subject, and nothing else
    moved.
  - *Two more entries for this slice, found by `ROUTED-IN-6`'s first comparison (below).* `REGEX-0150`: a raw
    control character is refused wherever it would be a literal. Grammar only: one character rule for the 28 codes,
    named in the rules that read a literal outside a class, in a class, in a quote, after a backslash and as an end
    of a range, and not in an extended class, where PCRE2 refuses one (error 216). Its sample needs the code point
    notation that this slice already brings to the grammar notation. `REGEX-0142`, a fourth form: the walk reads a
    quantifier after a nested lookahead as the lookbehind's own; the walk is repaired in this slice for the sign and
    skips that quantifier with it. Neither was on the candidate at that commit; both are since
    `PGEN-REGEX-PCRE2-0080`, the next bullets, and the walk is not repaired: it leaves the validator.
  - *`REGEX-0150` on the candidate (2026-12-08, `PGEN-REGEX-PCRE2-0080`; the interpreter, nothing built).* One rule,
    `raw_control_char = !letter !digit !whitespace !special_char builtin_ascii_char`, named by the rules that read a
    literal outside a class, in a class, in a quote, as an end of a range and after a backslash. It is not in
    `any_char`, so `\c` before a control character stays refused under the default profile, as PCRE2 refuses it (error
    168); it is not in an extended class (error 216) and not in a name (error 162). 48 rows that hold a raw control
    character, read under both profiles beside PCRE2 asked in hex without and with UTF: no verdict differs under the
    default profile, and each accepted tree has the shape of the same pattern written with a printable character
    (`a<01>b` as `a!b`, `[<01>-<05>]` as `[!-%]`, `\<01>` as `\!`). ONE VERDICT MOVES UNDER `relaxed` ALONE: `\c<01>`
    becomes accepted, as `relaxed` accepts `\cé` and a lone `\c` today; it goes into the release's table of changed
    verdicts. Against PCRE2's compiled code: 265 chosen rows (the 231 and 34 with a control character: 219 the same
    code, 44 refused by both, 2 owned by the validator), the 900 generated classes and the 500 generated patterns with
    the counts of the candidate before it (807 the same, 56 refused by both, 37 owned by the validator; 197, 300 and 3
    known references). The oracle's 1,938 patterns against the released grammar, under each profile: the same 1,931
    and the same 7.
  - *The validator under `x` and `xx`: DECIDED (same commit).* The validator reads the pattern's bytes and knows no
    option, and nothing short of a second copy of the grammar's option scopes would teach it. So its checks go where
    the options are known, as the director's card asks (`project_regex_pcre2_faithful_by_default_relaxed_optout.md`:
    the validator's checks move into the grammar):
    1. the length of a lookbehind is written in the grammar in this slice (measured, next bullet);
    2. the class check follows in this slice. It must: once the grammar reads a comment under `x` as PCRE2 does, the
       class walk would still read the comment's text, and `(?x)a # [b⏎ c`, the repro of `REGEX-0140`, would be
       refused for a class that never closes (read from the code, not measured). What the grammar does not judge yet
       is known from the candidate's comparison: the 39 rows "owned by the validator" (37 generated, 2 chosen), each
       a range out of order (error 108) with an end point that is a quoted character, a raw newline, or a backslash
       before a blank. Those end points join the order check; the three seeds are then read again for zero owned rows;
    3. the capture list of a scan-substring group stays with the validator: it needs the number of a group, which
       the grammar does not count before `ENGINE-UNIVERSAL-SERVICES.135`. It is wrong under `x` when a comment holds a
       parenthesis (ledger `REGEX-0153`, its part two), logged and scheduled with `.135`.
    One consequence under `relaxed`, decided with it: where the default profile refuses a text `(*name:…)`, `relaxed`
    reads it as a verb of an unknown name, and the validator then read the verb's text as a pattern and refused some
    (`(?<=a(*plb:b*))c`, `(*foo:[z-a])b`: 11 of the 283 patterns below). With the two checks in the grammar the
    verb's text is text under `relaxed`, and 10 of the 11 would become ACCEPTED under `relaxed` (4 with the lookbehind
    check, 6 with the class check; the eleventh, `(*scs:(0)a)`, is the capture list's): a widening of `relaxed`
    alone, each row in the release's table of changed verdicts, measured at the build. Excluding the known group
    names from that reading would refuse `(*plb:a**)`, which `relaxed` accepts today, and `relaxed` is never
    narrowed.
  - *The length of a lookbehind in the grammar, read on the interpreter (same commit; nothing built).* A fact
    `regex_lookbehind` with one attribute says whether a position stands in the length of a judged lookbehind. `(?<=`
    and `(?<!` say yes, at a pattern's level and as a condition; a lookahead in each of its spellings, a
    scan-substring group and a `DEFINE` group say no; the seven spellings of `REGEX-0143` say nothing, so they are
    judged inside a judged lookbehind and not on their own, as today. `*`, `+` and `{n,}` ask the fact after their own
    first character, so `quantifier` keeps one alternative per first character. A lookahead and a scan-substring group
    are a piece of their own whose quantifier does not ask, as PCRE2 ignores it (`pcre2_compile.c`: "Ignore any
    qualifiers that follow a lookahead assertion", for `META_SCS` too). Scratch: `rust/target/routed_in_5/g15/
    mk_cand4.py` writes `candn.ebnf` from the candidate above. Read on 283 patterns of four lists, tracked in
    `docs/tasks/artifacts/regex_pcre2_fidelity/validator_walks/` with a table per release in its README:

    | List | Patterns | `1.1.116` reads as PCRE2, default | Candidate grammar alone, default | Candidate, `relaxed` |
    |---|---|---|---|---|
    | `lookbehind.txt` | 84 | 75 | 75 | 74 |
    | `lookbehind_wider.txt` | 136 | 97 | 126 | 115 |
    | `lookbehind_extended_mode.txt` | 37 | 15 | 37 | 37 |
    | `scan_substring_references.txt` | 26 | 20 | 18 | 17 |

    - *Refused where PCRE2 compiles:* the candidate 2, the release 60. The 2 are of `REGEX-0154`.
    - *What the one change repairs:* the sign of a relative call and a quantifier after a nested lookahead (`REGEX-0142`,
      forms three and four); two forms found by this reading, braces that hold no quantifier and end in a comma, such
      as `(?<=a{,})b`, and a scan-substring group nested in the lookbehind (forms five and six); and under `x` a
      comment that holds `*` or `+` and a mark after a blank (`REGEX-0153`, new: 13 of the 37, beside 4 that are
      forms three and four written under `x`).
    - *Accepted where PCRE2 refuses, default profile:* 9 of `lookbehind.txt`, the release's own 9; 8 of the wider
      list, the release's 5 and three relative calls as `REGEX-0142` decided; 8 of the scan-substring list, each a
      reference by number that the grammar alone does not judge: the validator, which keeps that check, refuses 7 of
      them today and accepts the one of `REGEX-0153`.
    - *Trees.* The tracked harness (`extended_class/shape_harness.py`) on the two lists without a newline, the
      candidate before the check against the candidate with it: under the default profile 131 patterns are accepted
      by both and all 131 trees are identical. Under `relaxed`, 143 are accepted by both and three trees move,
      `(?<=a(*plb:b*))c`, `(?<=(*atomic:a*))b` and `(?<=(*sr:a*))b`, to the verb reading named above; the released
      parser refuses the three today.
    - *Two shapes of the quantifier rule* (a choice between a bounded and an unbounded form, and the predicate after
      each first character) give the same verdict on every row; the second is kept, for the first-character
      dispatch.
  - *Found on the way (same commit).* (1) Ledger `REGEX-0154`: release `1.1.116` refuses five patterns that
    `1.1.113` to `1.1.115` accepted and PCRE2 compiles, a lookbehind with no bound inside a `DEFINE` group inside a
    lookbehind, and its release note did not say so. The refusal is KEPT, a decided divergence: PCRE2's manual asks
    for a known maximum, and the tool compiles these only because it skips the group, giving the inner lookbehind no
    `Reverse` item. The next release's contract section states the change. (2) That skip is a defect of PCRE2 10.47
    and 10.48 for a BOUNDED lookbehind too: `(?<=(?(DEFINE)(?<n>(?<=c)x))b)c(?&n)` does not match `bcx`; with the
    group before the lookbehind it matches `cx`. PCRE2's maintainers know it, so NO report goes out: their tracker
    holds issue 1072, open, labelled a bug, opened 2026-11-12, whose two reproducers behave on 10.47 and 10.48 as it
    says and whose reporter expects error 125, the verdict kept here. The source at the tracker's head still skips
    the group, and no ChangeLog entry of 10.48 to 10.50 names it. The search, in the order it ran: the ChangeLog of
    10.47 (version 10.35, entries 14 and 20 brought the skip), its test inputs (a `DEFINE` group in a lookbehind,
    none with a lookbehind inside), two web searches that did not find the issue, the tracker's own search for
    `lookbehind DEFINE`, which did. *Learned:* the tracker's own search comes before any web search.
    (3) Ledger `REGEX-0153`, the validator under `x`.
  - *Not done.* The class check (step 2 above). Any build: the generated parser, the validator's functions removed
    with their tests and the acceptance checklist, the lock test over the lists, and the cost of the new piece
    alternative and of the predicate on every `*` and `+`, read in instructions retired on two probes of one build.
    The pre-freeze mail to RGX with every verdict and tree that moves. RGX's answer on `REGEX-0154` (asked by mail at
    18:29 UTC whether it needs `relaxed` to accept those five patterns again).
  - *The class check, first reading, and a defect it found (2026-12-08, `PGEN-REGEX-PCRE2-0081`; nothing built).* 153
    reference classes for the order of a range (tracked: `validator_walks/class_range_order.txt`: a raw newline, CR,
    FF, VT and tab as an end, a backslash before a blank, a quote of one character, the last and the first character
    of a quoted run, chains, the option `xx`, an extended class), each asked of PCRE2 10.47, of release `1.1.116`
    under both profiles and of the candidate grammar alone. Release `1.1.116` reads 120 as PCRE2 does, the candidate
    grammar alone 78: it accepts 72 that PCRE2 refuses, the check's work, and refuses 3 that PCRE2 compiles (the
    new defect below). The 72 sort into what the plan above named (an end that is a control character, a backslash
    before a blank, a quoted character) and one thing it did not: a range that starts at the LAST character of a
    quoted run of two or more. There the validator compares the run's FIRST byte, so every kept release accepts
    `[\Qaz\E-b]` (PCRE2: error 108; 18 such patterns read) and refuses `[\Qza\E-b]` (PCRE2 compiles it; 3 read),
    under both profiles. **MY ERROR, corrected in this commit:** ledger `REGEX-0147`, the contract and the mail to
    RGX of 2026-12-08 said that the validator reads a quoted run PCRE2's way and that the repair changes no
    verdict. I had tested one text, `[\Qzb\E-a]`, whose first and last characters both stand above the other end.
    The repair changes verdicts: under the default profile the 18 become refused and the 3 accepted. *Design
    decided for
    the candidate:* the order is asked of each range the grammar forms, at the character PCRE2 uses; under the
    default profile a quoted run that is followed by a range hyphen has no other reading than the range, so a range
    out of order anywhere in a chain refuses the class; under `relaxed` that other reading stays, which keeps
    today's verdict and today's tree for every text `relaxed` accepts today.
    **A new defect, ledger `REGEX-0155`:** the row `[\Q\\E-a]` was refused by the grammar alone. A backslash inside a
    quote is read with the character after it as one unit, and no unit starts with a backslash before a backslash,
    before the closing `\E` or at the end of the pattern. Outside a class the quote is then returned cut short and
    the rest is read as pattern text: 12 wrong trees on patterns both accept (`\Q\\E` is returned as an empty quote,
    an escaped backslash and the letter `E`), and 2 refusals. Inside a class it is refused: 9 patterns. And where the
    unit stands at an end of a range the tree holds two characters as one end, and `[\Q\b\E-a]` is accepted where
    PCRE2 refuses it. Every kept release, both profiles; 36 patterns tracked in
    `docs/tasks/artifacts/regex_pcre2_fidelity/escapes/backslash_in_a_quote.txt` with a table in the README beside
    it. *Scheduled:* the same release as `REGEX-0147`, grammar only: a backslash that cannot start a unit is a
    character of its own, and an end of a range is one character. *Not done:* the repair on the candidate, and the
    class check itself; both are the next step, on the interpreter.

  - *The class check and `REGEX-0155` on the candidate (2026-12-08, `PGEN-REGEX-PCRE2-0082`; read with the interpreter
    `rust/target/routed_in_5/g5/bin/ast_pipeline_r116`, built 2026-12-07 16:09 UTC; nothing built).* The candidate
    grammar alone, with no validator behind it, now reads the classes under the default profile as PCRE2 10.47 does:

    | List (`docs/tasks/artifacts/regex_pcre2_fidelity/`) | Patterns | PCRE2 compiles | `1.1.116` reads as PCRE2 | the candidate |
    |---|---|---|---|---|
    | `validator_walks/class_range_order.txt` | 153 | 75 | 120 | 153 |
    | `validator_walks/class_range_order_more.txt` (new) | 104 | 47 | 65 | 104 |
    | `validator_walks/nested_class_range_order.txt` (new) | 87 | 55 | 61 | 87 |
    | `validator_walks/kept_reading_under_relaxed.txt` (new) | 66 | 0 | 66 | 66 |
    | `escapes/backslash_in_a_quote.txt` | 36 | 32 | 24 | 36 |
    | `escapes/quote_then_quantifier.txt` (new) | 15 | 15 | 15 | 15 |
    | `validator_walks/extended_class_blanks.txt` | 28 | 16 | 28 | 28 |
    | `validator_walks/nested_class_by_profile.txt` | 30 | 7 | 30 | 30 |
    | `extended_class/depth_cases.txt` | 48 | 35 | 48 | 48 |
    | `validator_walks/text_that_is_no_pattern.txt` | 98 | 66 | 98 | 86 |
    | `extended_class/edge_cases.txt` | 76 | 48 | 75 | 75 |
    | `extended_class/escapes.txt` | 75 | 57 | 67 | 67 |

    The 12 rows of `text_that_is_no_pattern.txt` that the candidate reads otherwise are the capture list of a
    scan-substring group, the one check that stays in the validator; the interpreter runs the grammar alone. The one
    row of `edge_cases.txt` and the 8 of `escapes.txt` are the release's own (a pattern that depends on UTF mode, and
    fragments that are no pattern by themselves); the candidate reads each as the release does.
    Generated texts, with the tracked generator `validator_walks/gen_kept_reading.py`: 400 (seed 31) and 600 (seed
    32, the wider escape alphabet), extended classes that are no PCRE2 expression. The default profile refuses what
    PCRE2 refuses on all 1,000 (PCRE2 compiles 1 of them, accepted).
  - *PCRE2's compiled code and the oracle's trees on that candidate (`PGEN-REGEX-PCRE2-0082`).* The tree of each
    accepted pattern is written back as a pattern with nothing left to ignore and compiled by PCRE2 beside the
    pattern itself. Generated classes, 300 a seed: seed 11, 271 the same code, 29 refused by both; seed 12, 265 the same code, 35 refused by both; seed 13, 271 the same code, 29 refused by both. The chosen rows, 265 lines, 260 distinct patterns: 219 the same code, 46 refused by both.
    The 15 patterns of `escapes/quote_then_quantifier.txt`: the same code on each; the 36 of `escapes/backslash_in_a_quote.txt`: the
    same code on the 32 that PCRE2 compiles, and the 4 it refuses are refused. No row with another code or another verdict.
    The oracle's 1,938 patterns, the candidate grammar against the released grammar, each read alone on the
    interpreter: 1,925 return the same tree, 7 return another tree and 6 are refused by the candidate under the default profile, and the same counts, on the same patterns, under `relaxed`. The 7 trees that differ
    are those of the option `x`, of `xx` and of a comment, as on the candidates before this one. The 6
    refused texts are lookbehinds of no bounded length (`(?<=x+)y`; PCRE2's error 125): the released grammar alone
    accepts them, release `1.1.116` refuses them under both profiles through its validator, and the candidate
    grammar refuses them itself, the check that moved into the grammar in `PGEN-REGEX-PCRE2-0080`.
    The same 1,938 beside release `1.1.116` (its kept probe: grammar and validator) and PCRE2 10.47 on the bare text
    under its default options (not the oracle's own verdict where a case sets options): the candidate grammar gives
    the release's verdict under both profiles on 1,933. Both accept each of the 1,450 texts that PCRE2 compiles; of the
    texts it refuses, both refuse 315 under both profiles, both refuse 115 under the default profile and accept them
    under `relaxed`, and both accept 53 under both (open entries and texts that need an option; not read one by one
    here). Five differ, each refused by PCRE2 with error 115 (a group that does not exist) and by the release under
    both profiles. Four hold a scan-substring group whose capture list names such a group (`(*scs:(1)a|b)`): the
    check that stays with the validator, which the interpreter does not run, so a built parser refuses them as
    today. The fifth is `(?<=\bABQ(3(?+7)))`, accepted by the candidate under both profiles: the row of
    `REGEX-0142` decided in `PGEN-REGEX-PCRE2-0080` (a relative call reads as an absolute one does until the
    references are counted, `ENGINE-UNIVERSAL-SERVICES.135`).
  - *How the class check is written in the grammar (decided, `PGEN-REGEX-PCRE2-0082`).* (1) A plain class: the order
    is asked of each range the grammar forms, at the characters PCRE2 uses, the LAST character of a quoted run that
    starts a range and the FIRST of one that ends it; an end that is a class escape or a POSIX class is refused
    there too; a class that holds nothing but ignored blanks under `xx` is the empty class and is refused. (2) A
    class nested in an extended class, under the default profile: it is read range by range, as a plain class is,
    by a lookahead of its own rules that reads no fact from the store. That closes ledger `REGEX-0156`, opened
    with this commit: release `1.1.116` asks the order at EVERY item of a nested class, at the item that ends a
    range too, so `(?[[a-c-A]])` is refused where PCRE2 reads a range, a hyphen and a letter. (3) The bracket that
    opens a class starts a range (`REGEX-0149`). **MY ERROR, corrected in this commit:** the ledger, the contract and
    a mail to RGX said that entry's repair changes no verdict. Every kept release refuses `[]-a-A]` under both
    profiles, PCRE2 compiles it, and the repair accepts it (nine such forms read; a widening). I had written the
    sentence without a row where a second hyphen follows the range.
  - *Three open entries are wider (`PGEN-REGEX-PCRE2-0082`; the four kept probes, `1.1.113` to `1.1.116`, alike under
    both profiles).* `REGEX-0147`: a range from a quoted run followed by a second hyphen is REFUSED where PCRE2
    compiles it (`[\Qab\E-c-a]`: PCRE2 reads `a`, the range from `b` to `c`, the hyphen, `a`; seven forms read, one
    of them nested), by the cause of `REGEX-0149`'s nine: the first hyphen is read as a member and the release then
    sees `c-a`, a range out of order. The same entry gains two ACCEPTED forms that PCRE2 refuses: a chain that ends
    at a class escape or a POSIX class (`[\Qab\E-\Qcd\E-\d]`, error 150), and its forms inside a nested class
    (`(?[[\Qaz\E-b]])`, error 108). `REGEX-0141`: a class that holds nothing but blanks under `xx` is ACCEPTED
    (`(?xx)[ ]`, `(?xx)[^ ]`; PCRE2: error 106, the `]` stands first and is a member). `REGEX-0155`, a fourth part:
    a quantifier after a quote that ends in a backslash and a character is given to ONE atom of the two characters
    (`\Qa\b\E+` returns `a`, then the atom `["\\","b"]` repeated; PCRE2 compiles `a`, the backslash, and `b`
    repeated). The candidate returns `a`, the backslash, and `b` with the quantifier. Each form is a row of the
    new lists, and the candidate reads each as PCRE2 does.
  - *`relaxed` on that candidate (decided, `PGEN-REGEX-PCRE2-0082`): no pattern that release `1.1.116` accepts under
    `relaxed` becomes refused, outside the `xx` family decided on 2026-12-08.* The requirement was measured with the
    released probe as the reference. Four rules give it.
    (a) *A quoted run beside a hyphen.* A range in order is read as PCRE2 reads it. A range out of order from a
    run's last character is no range: the hyphen and its neighbours stay members, the reading of `1.1.116`. The
    class is refused only where `1.1.116` refuses it, when the run's FIRST character stands above the other end.
    (b) *A blank last.* A hyphen before a blank that only blanks separate from the closing bracket makes no range
    (`[!- ]`, `[\Qa!\E- ]`), the reading of `1.1.116` (`REGEX-0137` keeps its opt-out).
    (c) *An extended class that is no PCRE2 expression* is kept as the free run of release `1.1.108`. The validator
    of `1.1.116` judged the ranges of each class in it, scanning from each `[` to the first `]`. The candidate asks
    the same in a lookahead, from the opening `(?[` to the first `]` that closes no class: each class on the way is
    scanned for a range out of order, once with a blank as a member and once with the blank ignored, and ONE of
    the two readings must hold for all of them. `1.1.116` asked one reading for the whole pattern; the candidate
    asks it per extended class, so a pattern with two extended classes that need different readings,
    `(?[[z - a]x])(?[[a- z]y])`, becomes accepted. PCRE2 refuses it; a widening of `relaxed`, decided.
    (d) *After that first lone `]`* nothing is judged. It exists only where a class holds an opening bracket
    (`(?[[a[b]c][z-a]])`). The grammar reads brackets as balanced pairs there and the validator read each class to
    its first `]`, so past that point the two agree on no position where a class starts; a check there could
    refuse a text `1.1.116` accepts. Such a text with a range out of order after the point becomes accepted. PCRE2
    refuses it (error 216: it is no expression); a widening of `relaxed`, decided.
    *Measured:* on the 1,000 generated texts `1.1.116` accepts 243 under `relaxed` and the candidate
    244: none became refused, 1 became accepted, `(?[[\b[=a=]][\^-Zé\p{Lu}-]])`, a text of rule (d). An escape `\x`
    or `\o` with no digit, at an end of a range, carries the value the validator gave it (the letter): the first
    writing of rule (c) refused `(?[[\x-z]x])`, found by seed 31 and repaired. On the hand-written lists:
    `validator_walks/class_range_order.txt`: 5 become refused, each under `xx` and refused by PCRE2; 6 become accepted that PCRE2 compiles;
    `validator_walks/class_range_order_more.txt`: 5 become refused, each under `xx` and refused by PCRE2; 17 become accepted that PCRE2 compiles;
    `validator_walks/nested_class_range_order.txt`: 7 become accepted that PCRE2 compiles;
    `validator_walks/kept_reading_under_relaxed.txt`: 1 becomes accepted that PCRE2 refuses (`(?[[a[b]c][z-a]])`);
    `escapes/backslash_in_a_quote.txt`: 11 become accepted that PCRE2 compiles;
    `escapes/quote_then_quantifier.txt`: no verdict moves;
    `validator_walks/extended_class_blanks.txt`: no verdict moves;
    `validator_walks/nested_class_by_profile.txt`: no verdict moves;
    `extended_class/depth_cases.txt`, `extended_class/edge_cases.txt`, `extended_class/escapes.txt`: no verdict
    moves; `validator_walks/text_that_is_no_pattern.txt`: no text becomes refused, and 13 rows read as accepted
    where `1.1.116` refuses. 12 of them are the rows of the capture list named above: `1.1.116` refuses them
    under both profiles through the validator, the interpreter runs no validator, and a built parser will
    refuse them as today. The thirteenth, `(*pla:[z-a])b`, is the widening decided in `PGEN-REGEX-PCRE2-0080`:
    a text `(*name:…)` that the default profile refuses is a verb of an unknown name under `relaxed`, and its
    text is text, no longer read by a class check (PCRE2 refuses it, error 108).
  - *A sentence of `PGEN-REGEX-PCRE2-0081` corrected: the trees under `relaxed`.* It said that under `relaxed` every
    text accepted today keeps today's tree. The verdict holds; the tree holds only where no range of the class is
    in order. Read with the tracked harness on `class_range_order.txt` (the released grammar against the candidate,
    `relaxed`): of the 18 rows that PCRE2 refuses and `1.1.116` accepts outside `xx`, 12 return the
    tree of today and 6 return another (the harness reads a line as it is written, so the rows that hold
    one of the list's five symbols for a control character are left out of these figures; their verdicts are in
    the table above, read with the symbols translated). Each of the 6 holds a chain: the range that is in
    order is returned as a range, as the default profile and PCRE2 read it, and the range out of order stays
    members (`[\Qab\E-\Qcz\E-\Qef\E]`: before, three quoted literals and two hyphens; after, `a`, the range from
    `b` to `c`, `z`, `-`, `ef`). One rule serves every class: a range in order is a range. The ledger and the
    contract say it now, and the contract gets each such tree before and after with the release.
  - *The trees that move, by list (`PGEN-REGEX-PCRE2-0082`; the tracked harness, nothing built).* The released
    grammar alone against the candidate, on the interpreter, each line as it is written; a tree is counted where
    both grammars accept:

    | List | Patterns | Both accept, default | Another tree, default | Both accept, `relaxed` | Another tree, `relaxed` |
    |---|---|---|---|---|---|
    | `class_range_order.txt` | 153 | 75 | 33 | 97 | 40 |
    | `class_range_order_more.txt` | 104 | 35 | 20 | 54 | 27 |
    | `nested_class_range_order.txt` | 87 | 36 | 0 | 58 | 0 |
    | `kept_reading_under_relaxed.txt` | 66 | 0 | 0 | 34 | 0 |
    | `backslash_in_a_quote.txt` | 36 | 21 | 15 | 22 | 16 |
    | `quote_then_quantifier.txt` | 15 | 15 | 14 | 15 | 14 |

    Under the default profile a tree moves where an open entry is repaired, and nowhere else on these lists: of
    the moved trees 72 hold a quote, 3 a range from the bracket that opens the class, 7 a blank under `xx` (read row by row: a range beside a quoted run, a backslash in a quote and a
    quantifier after one, `REGEX-0147` and `REGEX-0155`; `REGEX-0149`; and a blank that is no member under `xx`,
    `REGEX-0141`). The lists are read as written, so a row with a symbol for a control character is in the table
    as the class of that symbol. Each moved tree goes to RGX before and after, per profile, in the mail that
    precedes the freeze, and into the contract with the release.
  - *Why the first writing of rule (c) was dropped, and an engine defect it found.* It recorded "a blank means
    nothing" as a fact in a scope inside a lookahead and read the nested class's own rules under it. `(?[[z - a]])`
    was then refused under `relaxed`: a result read under the fact was returned later without it. Cause, isolated
    on six small grammars: a rule that gets a store-dependent result from a memo hit evaluates no predicate, so
    its own result is cached without the stamp that ties it to the store. That is the engine's, not this
    grammar's: leaf `MEMO-STORE-SOUNDNESS.4`, opened with this commit, with the reproducers under
    `docs/tasks/artifacts/memo_store_soundness/hit_taint/`. The candidate no longer reads a fact there (rule (c) is
    a plain lookahead), so this release does not wait for that leaf.
  - ***MY ERROR, the instrument: the interpreter readings of 2026-12-08 before this bullet were made with a binary
    of 2026-11-22.*** `rust/target/debug/ast_pipeline` is the pinned build that the release chains put back
    (the SystemVerilog lanes are measured with it). My scratch readers and the tracked `shape_harness.py` took it
    by default. It predates six commits to the engine's semantic runtime, among them the predicate that counts
    open scopes (`ENGINE-UNIVERSAL-SERVICES.133`, 2026-11-30), and an interpreter that does not know a predicate
    lets it pass: the 13 deepest rows of `extended_class/depth_cases.txt` read as accepted, on the released grammar
    too. I saw it when that list, exact since release `1.1.110`, read 35 of 48. *What was read again:* every tracked
    list of `regex_pcre2_fidelity` and the oracle's 1,938 patterns, on the candidate of `PGEN-REGEX-PCRE2-0081`'s
    commit, under both profiles, verdict and tree, the old binary beside the one of 2026-12-07:
    3,583 distinct patterns. No tree differs. The verdict differs on two kinds of row and no other: a row of an extended class nested 15 levels or deeper, which the old binary accepts (it does not know the predicate that counts open scopes), and a range between two `\N{U+hex}` ends, which the old binary refuses and the current one accepts, as the released probes do (two rows of `escapes/code_point_escape.txt`; the old binary predates `ENGINE-UNIVERSAL-SERVICES.137`, which reads that notation; the cause is not traced further). Rows of the first and of the second kind: on that candidate 16 and 2 under the default profile and 0 and 0 under `relaxed`; on the released grammar 16 and 2 and 0 and 0. So the figures recorded by `PGEN-REGEX-PCRE2-0074` to `-0081` stand: the three deep rows among the oracle's patterns were read alike with the released grammar and with each candidate, accepted by both then and refused by both now, so they stay among the rows that are the same; the 13 deep rows of `depth_cases.txt` and the two code-point rows stand in no figure that those commits recorded for a candidate. The earlier candidates of those commits were not read again one by one.
    *The guard, a change to a tracked tool:* `extended_class/shape_harness.py` prints the interpreter it uses with
    its build time and the newest file under `rust/src`, and stops with exit 2 and the line `SHAPE-HARNESS: NOT
    READ` when the binary is older (`PGEN_AST_PIPELINE_ALLOW_OLD=1` reads anyway and says so).
    - [x] **ROOT CAUSE** (why + where): the harness's default interpreter path is the debug build's, which a
      release chain replaces by a pinned older binary; nothing compared its age with the sources
      (`shape_harness.py`, the `PIPELINE` default and `main`).
    - [x] **ADDRESSED**: the harness compares the binary's time with the newest source file before any read and
      refuses the read; run three ways on 2026-12-08: the pinned binary gives exit 2 and no reading; the binary
      of 2026-12-07 reads, and the depth row is refused as PCRE2 refuses it; with the override it reads and prints
      `OLDER THAN THE SOURCES`.
    - [x] **NO REGRESSION**: with a current binary the harness's readings are byte-identical in form (the one new
      line is its first); the lists, the oracle and the summary line are unchanged; no parser byte, no grammar,
      no gate script is touched.
  - *A count corrected before it was published (`PGEN-REGEX-PCRE2-0082`).* The four new lists were assembled from
    scratch lists and held repeated lines when first read (17, 110, 69 and 97 lines for 15, 104, 66 and 87 distinct
    patterns). The repeats were removed before the commit, and every figure above counts one row per distinct
    pattern. The 153 classes of `class_range_order.txt` are distinct. `escapes/escapes.txt`, of release `1.1.112`,
    holds 102 lines and 99 distinct patterns (three class forms stand in two of its sections); its README says so
    now. *Learned:* `sort -u` under a UTF-8 locale merges lines that differ in their bytes (it reported 138 distinct
    of those 153); distinct patterns are counted byte-wise.
  - *The validator after the slice (decided, read from its code on 2026-12-08; not written).* One check stays, the
    capture list of a scan-substring group. The lookbehind check and the class check go with their functions and
    their tests; each refusal those tests hold becomes a row of the grammar's lock test. The remaining check still
    steps over a class, so that a parenthesis in a class counts as no group. That step becomes a finder of the
    class's closing bracket that gives no verdict: it steps as `scan_char_class` steps today, the reading of a blank
    in a nested class included, and where it finds no closing bracket the `[` is one byte of pattern text. Proof
    owed at the build, before the old function is deleted: over every class of the tracked lists, the finder ends
    where the old walk ended on each class the old walk accepted. Consequence: `(?x)a # [b⏎ c`, the repro of
    `REGEX-0140`, is no longer refused for a class that never closes. What stays wrong, logged: under `x` the
    capture-list check still reads a comment's bracket or parenthesis (`REGEX-0153`, part two, with
    `ENGINE-UNIVERSAL-SERVICES.135`). Prepared in scratch for the engine's part: `rust/target/routed_in_5/g16/
    apply_engine_escape.py` (the code-point escape `\u{h…}` of a grammar's quoted literal: the decoder and two
    tests, anchors checked, nothing applied) and `freeze_grammar.py` (the candidate's two rule lines that hold a
    raw Unicode blank, written with the escape).
  - *Not done (`PGEN-REGEX-PCRE2-0082`):* any build. The candidate is a scratch grammar
    (`rust/target/routed_in_5/g15/candv.ebnf`, written by a script from the candidate of `-0080`); the validator
    still holds its class and lookbehind functions; the generated parser has not read one of these rows; the cost
    of the added rules is not counted (over the whole slice 180 new rules, 69 changed ones and 6 removed, of 354 in the released grammar and 528 in
    the candidate; a rule is compared with its annotations, comments and spacing left out); the
    lock test over the lists is not written; the tree harness reads a line as it is written, so the 45 rows of
    the six class lists that hold a symbol for a control character (40 of them in `class_range_order.txt`) have
    their verdicts read and their trees not: owed before the freeze mail, with a `--symbols` option of the
    harness. All of it is the slice's build, in my host slot. Prepared for it, in
    scratch: the candidate with its comments for the freeze (`rust/target/routed_in_5/g16/annotate_candv.py` writes
    `candw.ebnf`: 29 comment blocks above the groups of new rules, two stale comment lines replaced; the script
    compares both files without their comment lines and they are equal). Still raw in that grammar: the five
    Unicode blanks of the option `x`, which wait for the code-point escape named above (`-0075`); the newline
    convention `(*NUL)` enters with the same escape, as recorded there, and is in no figure of this commit. The
    mail to RGX with every verdict and tree that moves, per profile, goes out before the grammar is frozen; the
    corrections of this commit go out today.

#### `ROUTED-IN-5`, part 3, eleventh slice — the options `x` and `xx` are applied, text that PCRE2 ignores is no node, and the class check and the lookbehind check are rules of the grammar (LANDED 2026-12-14, `PGEN-REGEX-PCRE2-0083`; regex release `1.1.117` / contract `1.1.120`; built and read in a cut-down build of the crate, the whole-crate reruns and the timing OWED before a push; ledger `REGEX-0137`, `REGEX-0140` to `REGEX-0142`, `REGEX-0144`, `REGEX-0145`, `REGEX-0147` to `REGEX-0150`, `REGEX-0154` to `REGEX-0156` released, `REGEX-0153` in part)

- **What the release reads.** The contract's section *Release 1.1.117 / Contract 1.1.120 Highlights* is the
  description, text by text: the trees that change (a comment group, and under `x` a blank or a `#` comment, is no
  piece; under `xx` a blank in a class is no member; a quantifier stands on the item PCRE2 gives it to; a range beside
  a quoted run and a range from the `]` that opens a class are `class_range` nodes; a backslash in a quote is a
  character of the quote), what is accepted now as PCRE2 accepts it, what the default profile refuses now as PCRE2
  refuses it, and what `relaxed` keeps. Measured on the built parser over 6,638 distinct texts, each through the kept
  probe of `1.1.116` and through this release's, under both profiles: 352 change their verdict under at least one
  profile. The default profile accepts 258 that `1.1.116` refused (PCRE2 compiles 254 of them; the four it refuses
  are named in the contract) and refuses 80 that `1.1.116` accepted (PCRE2 compiles none: its errors 106, 108, 115
  and 150); `relaxed` accepts 257 (PCRE2 compiles 240) and refuses 21 (PCRE2 compiles none). No text that PCRE2
  compiles is newly refused under either profile. Over the 33 tracked lists (1,883 patterns) the default profile
  reads 1,775 as PCRE2 does where `1.1.116` read 1,606; it refuses none that PCRE2 compiles, and `relaxed` refuses
  none that the default profile accepts.
- **How it is built.** (1) The grammar, 354 rules in `1.1.116` and 538 now (`grammars/regex.ebnf`): the option in
  force is a fact of the parse, `regex_xmode`, written where an option setting sets or unsets `x` or `xx` and read
  where a blank, a `#` or a class member is met, with PCRE2's scopes; text that PCRE2 ignores (a comment group, and
  under `x` a blank or a `#` comment) is read by rules that return no node; the order of a class range and the
  length of a lookbehind are rules and predicates of the grammar. (2) The validator
  (`rust/src/regex_compile_validation.rs`, 1,278 lines removed and 305 added) keeps two checks: the capture list of a
  scan-substring group, because it counts groups, and the refusal of a braced hex or octal escape of a class whose
  value does not fit 32 bits. (3) ENGINE, two neutral services, each with its own leaf: a quoted literal of a grammar
  names a character by its code point, `\u{h…}` (`ENGINE-UNIVERSAL-SERVICES.146`; the grammar names five Unicode
  blanks and NUL with it), and a grammar declares a witness on a rule, `@witness: "…"`, which the certificate reads
  with the grammar's own parser (`ENGINE-UNIVERSAL-SERVICES.148`; 22 declarations stand in the regex grammar, on
  rules the sample generator does not reach).
- **Five candidates.** The grammar was frozen four times before the build and once more on 2026-12-14: candidate
  five is candidate four and one change, ledger `REGEX-0154`. The decided divergence of 2026-12-08
  (`PGEN-REGEX-PCRE2-0080`: a lookbehind in a `DEFINE` group inside a lookbehind refused where PCRE2 compiles it) is
  WITHDRAWN on RGX's answer of 2026-12-09: the default profile follows PCRE2's verdict, and both profiles accept the
  forms again. Of the 66 measured texts that hold `DEFINE`, exactly 2 move against candidate four, both from refused
  to accepted and both compiled by PCRE2. One form of the class stays apart: `(?<=(?(DEFINE)(?<=a*)|x)b)c`. PCRE2
  answers error 154 (a `DEFINE` group with two branches) and this release accepts it under both profiles, as
  `1.1.113` to `1.1.115` did; `1.1.116` refused it, for the lookbehind. Its owner is `ENGINE-UNIVERSAL-SERVICES.136`,
  which keeps that one row, and the ledger row says so. The director can overrule the reversal.
- **The built parser.** `generated/regex_parser.rs` reads `4b44ab11b4af8a7d…` (79,402,100 bytes) where `1.1.116`'s
  read `6aa245dc1647a2e2…`; the generator built from this tree emits the same bytes twice. The shape manifest
  (`rust/test_data/ast_shape_contract/regex_v1.json`) holds 512 entries where it held 339.
- **Found on the way, each with its owner.**
  1. *The two EBNF front ends differ on 59 rows of this grammar, not 57.* Candidate four read 57; candidate five adds
     the rule `define_open` with a rule-level `@open_scope` line, which the second front end binds to the tail of the
     rule before it and reads as the rule's own first token: 2 rows, the class of `LANG-CAPABILITY-AUDIT.10.14` like
     the other 57 (`ebnf_dual_run_diff --envelope-differential` under `PGEN_ENVELOPE_DUMP_ALL=1`, the grammar of
     `1.1.116` and this one with one tool build, every row of both dumps classed: 37 and 59 rows, no row of another
     class). The gate's ceiling and its comment say 59 (`rust/scripts/ebnf_frontend_dual_run_diff_gate.sh`). Owner:
     `LANG-CAPABILITY-AUDIT.10.14`, whose repair lowers the ceiling.
  2. *One generated sample in 9,000 is refused.* Six closed-loop runs of 1,500 samples each (both profiles, the three seeds) keep the certificate; five have no refused sample, and under `relaxed` at seed 42 one generated sample is refused: the generator writes the escape of the letter `c` (`\c`, which `relaxed` reads at the end of a pattern and before `_`) and then a comment, and the parser reads `\c(` as a control escape, as every release does (a defect of the sample generator's reading of that rule, not of the parser: `1.1.116` refuses the same text under both profiles).
     Owner: this tree, with the next regex slice (the rule that reads a bare `\c` under `relaxed` states for the
     generator what may follow it).
  3. *Seventeen hand-written rule quotes of the regex book were not the grammar's text before this release*, in five
     pages (`rules-groups.md`, `rules-misc.md`, `rules-modifiers.md`, `rules-char-class.md`, `rules-atom.md`), and
     `rules-top-level.md` quoted `entry_alternation` with `alternative` where the grammar has `top_alternative` since
     `1.1.111`. The derived grammar reference page was exact throughout. This release refreshes the quotes it
     touches and notes where a rule's reading changed. Owner: `PARSER-BOOK-LOCKSTEP` (a quote of a rule is derived or
     checked, not typed), scheduled with the next regex slice.
  4. *Tests of the library ask for a family that a cut-down crate leaves out.* 14 of the library's 1382 tests cannot pass in a cut-down crate (11 in `embedding_api`, 2 in `parse_harness_equivalence`, 1 in `parser_registry`): each asks the registry for a family the crate leaves out. See the
     proof state below; owner `OPS-MEMSAFE.14`, whose ninth continuation holds the item. Three gates give no verdict
     there either, for the same reason, and are in the same item: `parse_harness_equivalence_gate`, the three
     SystemVerilog-preprocessor lanes of `duality_hunt_gate`, and `regex_parser_family_status_gate` (read in the
     fourth window: its silent-success sentinel calibrates on SystemVerilog texts).
  5. *A note on the certification status page stages the page, and the page's check then skips its staleness arm.*
     The page's table is derived for all families at once by the whole-crate binary, so its `regex` row still shows
     the certificate of `1.1.116`; this commit adds a dated note under the table that says so. The check
     (`scripts/check_grammar_certification.sh`, tier 1) reads a staged page as a republished table and does not
     measure it. Measured with the check's own switch on this staged set (`PGEN_GCC_MEASURE_STAGED_PAGE=1`): the
     producer and `grammars/regex.ebnf` lead the table by 1 commit each, inside the budget of 10, verdict OK. The
     note therefore hides no refusal; the re-derivation is in the owed list, and the budget counts on at the next
     commit. Owner of the shortcut itself (a staged page whose block did not change is not a republication):
     `GRAMMAR-CERT-STATUS`, scheduled with that re-derivation.
  6. *The generator writes a quote that ends early.* `duality_hunt_gate`, run on its six regex lanes in the cut-down crate: the three lanes of 100 samples read no refused sample; of the three lanes of 2,000 samples, the one at seed 0 reads 1, the one at seed 7 reads 12 and the one at seed 42 none. The two samples the hunter's reports keep are refused by PCRE2 10.47 too (its errors 103 and 109): the parser is right, and the generator wrote a text that is no pattern. The cause is NEW with this release: `quoted_lone_backslash` (ledger `REGEX-0155`) reads a backslash as one character of a quote where another backslash follows; the generator writes the rule without its lookahead, and the character it draws next can be the letter `E`, which reads as the quote's end (`\Q\E\q\E`: an empty quote, then `\q`). Written alone from the rule `quoted_literal` (`--generate-stimuli --count 3000 --seed 0 --entry-rule quoted_literal`, the built generator): 4 of 3,000 samples hold an end of quote before their closing one on this release's grammar, none on the grammar of `1.1.116`. The signature is pinned on the two lanes in `rust/test_data/grammar_quality/duality_hunt_gate_contract_v0.json` with its owner, as the gate asks, and the note of the third lane, which said that the six lanes read no break (true of the candidate before this one), is rewritten to the built release's numbers; the gate's own comparison of the six reports against the contract with the two pins passes (no build).
     Owner: leaf `.4.8.1` of this tree, which keeps the generator's forms that are no pattern. Its repair is the
     generation-side predicate and the declared witness that this release gives the three other forms the generator
     cannot write soundly; it changes the grammar file, so it is scheduled FIRST in the next regex slice, before the
     whole-crate reruns this release owes, which then run once, on the repaired grammar.
  7. *The regex book's render still prints 14 backticks outside code, on five pages.* The count is the one
     `LIVE-DOC-CONTAINMENT.14` recorded on 2026-11-17 (`scripts/book_stray_backticks.py --book docs/regex_parser_book-html`:
     `backticks_outside_code=14 pages_with_one=5`, read on the render built for this commit); each of the five texts
     stands in the pages of the last commit, so this release adds none. That leaf schedules the repair with the next
     commit that touches the book's source. This commit touches it and does not make the repair: it was found while
     the commit was being staged, and three of the five pages are not among the release's files. Owner unchanged,
     `LIVE-DOC-CONTAINMENT.14`; scheduled with the first step of the next regex slice, beside the repair of finding 6.
- **Measured.** At seeds 0, 7 and 42, with no profile named and with each named: `total=512 proof=121 witness=391 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=527 proof=125 witness=402 UNKNOWN=0 fully_certified=true` under `relaxed` (release `1.1.116`: `total=336 proof=26 witness=310` and `total=347 proof=27 witness=320`); `sample_parse_failures=0` (spf=0) in each of the nine runs. The grammar declares 21 witnesses under the default profile and 22 under `relaxed` (`@witness`, `ENGINE-UNIVERSAL-SERVICES.148`); in each of the nine runs every one holds (`refused=0 rule_not_committed=0`), and 36 to 42 rules have a declared text as their only witness. A copy of the grammar with two declarations made false on purpose reads `declared=21 held=19 refused=1 rule_not_committed=1`, names both, and loses its certificate (`UNKNOWN=3`). The oracle tuple reads `2309/2253/56/0` where it read `2309/2254/55/0`: `REGEX-ORACLE-DIVERGENCES: OK rows=56 false_accept=56 false_reject=0 defect=56 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=485 relaxed_refused=360 refused_by_relaxed_alone=0 optouts=107`. Over the oracle's 2,309 cells against the kept probe of `1.1.116`: one verdict moves under each profile, line 4615 of `testinput2` (accepted 1,823 → 1,824 under `pcre2`, 1,948 → 1,949 under `relaxed`), and 10 trees move under each. Four lock tests pass on the built parser, among them `regex_release_1_1_117_reads_the_rows_of_its_ledger_entries`: the 446 rows of this release's fourteen ledger entries read as written (the kept probe of `1.1.116` reads 151 of them so). The contract's 118 samples read as declared (`not_as_declared=0`).
- **Proof state: built and read in a cut-down build of the crate.** On 2026-12-14 the host is scheduled by the
  ReasonBraid host coordinator, which admits a workload when its declared peak fits the room it measures
  (`docs/tasks/OPS-MEMSAFE.md`, leaf `.14`). The largest grant of that day was 7.5 GiB. The whole crate compiles at 9.1 to
  10.8 GB and its optimized build at 9 to 12 GB (measured on 2026-12-07 to 2026-12-09), so no whole-crate step could
  start. The release was built with only the regex parser compiled in beside the annotation pair, the EBNF parser,
  `json` and `scratch` (the five other family parsers pointed at a file that does not exist, as
  `rust/scripts/cold_clone_build_probe.sh` does it; one compiler job; measured 6,329 MB for the binaries and 6,626 to
  6,804 MB for the library's test build). In that build: nine selections of the library's unit tests, 271 passed and 1 failed: `embedding_api::tests::parser_embedding_rejects_regex_profile_grammar_mismatch` asks the registry for the SystemVerilog family, which the cut-down crate leaves out (`unsupported grammar family 'systemverilog'`).
  In the cut-down crate, under host grants: passed: the library suite (on three test threads: 1341 passed, 14 failed, 27 ignored; each of the 14 is a test that cannot pass without a family the cut-down crate leaves out (3 ask for one in a test whose text is the last commit's; 10 fail with a message that states it; 1 walks the register of certified grammars and stops at `rtl_const_expr`), no failure is of another kind, and their verdicts are owed to the whole crate); `regex_formal_exhaustive_closure_gate`; the PCRE2 oracle gate; `regex_ast_shape_contract_gate`; `regex_parser_integration_contract_gate`; the equivalence measurement of every grammar compiled in (the gate's own evaluation, interpreter against generated parser, run by the module's measurement test: the 6 certified grammars compiled in each read CLEAN, `regex` with `samples=82 agree=82 diverge=0`); `check_generated_reproducibility.sh --rebaseline` (11 of 11 generated files re-derive byte-identical from the tree, the parsers of the five families left out among them); `clippy_on_rust_change`; the tests of the `ast_pipeline` binary (`test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`); NOT PASSED: `parse_harness_equivalence_gate` (it cannot pass in a cut-down crate: two of its four tests walk every certified grammar and stop at `rtl_const_expr`, which is left out, before they give a verdict) and `regex_parser_family_status_gate` (it gives no verdict in a cut-down crate: its two compiling parts passed, the family contract gate and the closure gate, and its third instrument, `silent_success_sentinel_gate`, refused as MISCALIBRATED: two of its three calibration facts need the SystemVerilog parser or its preprocessor, and five of the nine families it sweeps are left out; that sweep's own report reads no codegen placeholder in the 11 generated parsers, reproduces its positive control, 10 sentinels of 10, and reads `regex` with 25 samples, 25 parsed, none reaching a sentinel); passed in a fourth window, after this record was first staged: `duality_hunt_gate` on its six regex lanes (with the two pins that this release adds to the gate's contract, finding 6 of the regex leaf's eleventh slice: the observed signatures are the pinned ones in all six lanes; the gate's three lanes of the SystemVerilog preprocessor ask for a parser the cut-down crate leaves out) and `regex_parser_book_gate`, which the commit's own window runs again on the final pages before the commit is made.
- **OWED before this release is pushed or announced to RGX as signed off** (this slice's open frontier; the first
  session in which the host gives 12.5 GiB): the library suite, with its 14 tests that ask for a family left out, `parse_harness_equivalence_gate`, the three SystemVerilog-preprocessor lanes of `duality_hunt_gate`, `regex_parser_family_status_gate` (its silent-success sentinel calibrates on SystemVerilog texts), `clippy_on_rust_change` and the tests of the `ast_pipeline` binary on the WHOLE crate (the five family parsers that the cut-down crate leaves out compiled in), the commit check's doctrines that read those families, and the release's speed against `1.1.116` (the instruction counts and the timed A/B, which need the optimized whole-crate build); and the certification status page of the platform book, whose table is derived for all families at once and still shows the regex certificate of `1.1.116` (its check allows a lead of ten commits). The reruns are the chain's own steps on the
  whole crate (`cycle`, `perf`, `battery`, `finish` in the scratch notes of the release); a failure there is
  corrected forward in a release of its own.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — on the kept probe of release `1.1.116` (`parseability_probe --parse regex FILE`, and
    `--profile relaxed` after the file), against `pcre2test` 10.47: `(?x)a # (b⏎c` is refused where PCRE2 compiles it
    (`REGEX-0140`); `(?xx)[a b]` returns a class with a blank as a member (`REGEX-0141`); `a(?#c)+` returns a
    comment carrying the quantifier (`REGEX-0144`); `[!- ]` is accepted where PCRE2 answers error 108
    (`REGEX-0137`). The lock test's 446 rows hold each of the fourteen entries' texts with the verdict of `1.1.116`
    beside the one written; `1.1.116` reads 151 of them as written.
  - [x] **ROOT CAUSE (WHY + WHERE)** — each entry was root-caused before the build (the records of `-0071` to
    `-0082` in this tree and the ledger's rows), read with `ast_pipeline grammars/regex.ebnf --interpret-parse FILE`
    (its `INTERPRET-PARSE:` line) and `parseability_probe --parse-dump-ast` on release `1.1.116`. WHERE and WHY:
    `grammars/regex.ebnf` had no rule that knew the option `x` or `xx` in force, so a blank and a `#` under them
    were pieces and a blank in a class a member; a comment group was an atom, so it took a quantifier and stood in
    the tree; a quoted run and a range beside it were read apart; and `rust/src/regex_compile_validation.rs` judged
    the order of a class range and the length of a lookbehind from the pattern's bytes, after the parse, knowing no
    option in force at any position.
  - [x] **ADDRESSED (verified)** — through the built parser, before against after: the 6,638 texts of the first
    bullet, 352 moved and each moved verdict the one predicted before the build (`VERIFY-C5-DONE bad=0`, the freeze
    table read row for row); Four lock tests pass on the built parser, among them `regex_release_1_1_117_reads_the_rows_of_its_ledger_entries`: the 446 rows of this release's fourteen ledger entries read as written (the kept probe of `1.1.116` reads 151 of them so). The contract's 118 samples read as declared (`not_as_declared=0`).
  - [x] **NO REGRESSION** — in the cut-down crate, and no further (the owed list above is this box's other half):
    At seeds 0, 7 and 42, with no profile named and with each named: `total=512 proof=121 witness=391 UNKNOWN=0 fully_certified=true` under `pcre2` and `total=527 proof=125 witness=402 UNKNOWN=0 fully_certified=true` under `relaxed` (release `1.1.116`: `total=336 proof=26 witness=310` and `total=347 proof=27 witness=320`); `sample_parse_failures=0` (spf=0) in each of the nine runs.
    The oracle tuple reads `2309/2253/56/0` where it read `2309/2254/55/0`: `REGEX-ORACLE-DIVERGENCES: OK rows=56 false_accept=56 false_reject=0 defect=56 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=485 relaxed_refused=360 refused_by_relaxed_alone=0 optouts=107`. Over the oracle's 2,309 cells against the kept probe of `1.1.116`: one verdict moves under each profile, line 4615 of `testinput2` (accepted 1,823 → 1,824 under `pcre2`, 1,948 → 1,949 under `relaxed`), and 10 trees move under each.
    The generator built from this tree re-emits `generated/regex_parser.rs` byte-identical. In the cut-down crate, under host grants: passed: the library suite (on three test threads: 1341 passed, 14 failed, 27 ignored; each of the 14 is a test that cannot pass without a family the cut-down crate leaves out (3 ask for one in a test whose text is the last commit's; 10 fail with a message that states it; 1 walks the register of certified grammars and stops at `rtl_const_expr`), no failure is of another kind, and their verdicts are owed to the whole crate); `regex_formal_exhaustive_closure_gate`; the PCRE2 oracle gate; `regex_ast_shape_contract_gate`; `regex_parser_integration_contract_gate`; the equivalence measurement of every grammar compiled in (the gate's own evaluation, interpreter against generated parser, run by the module's measurement test: the 6 certified grammars compiled in each read CLEAN, `regex` with `samples=82 agree=82 diverge=0`); `check_generated_reproducibility.sh --rebaseline` (11 of 11 generated files re-derive byte-identical from the tree, the parsers of the five families left out among them); `clippy_on_rust_change`; the tests of the `ast_pipeline` binary (`test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`); NOT PASSED: `parse_harness_equivalence_gate` (it cannot pass in a cut-down crate: two of its four tests walk every certified grammar and stop at `rtl_const_expr`, which is left out, before they give a verdict) and `regex_parser_family_status_gate` (it gives no verdict in a cut-down crate: its two compiling parts passed, the family contract gate and the closure gate, and its third instrument, `silent_success_sentinel_gate`, refused as MISCALIBRATED: two of its three calibration facts need the SystemVerilog parser or its preprocessor, and five of the nine families it sweeps are left out; that sweep's own report reads no codegen placeholder in the 11 generated parsers, reproduces its positive control, 10 sentinels of 10, and reads `regex` with 25 samples, 25 parsed, none reaching a sentinel); passed in a fourth window, after this record was first staged: `duality_hunt_gate` on its six regex lanes (with the two pins that this release adds to the gate's contract, finding 6 of the regex leaf's eleventh slice: the observed signatures are the pinned ones in all six lanes; the gate's three lanes of the SystemVerilog preprocessor ask for a parser the cut-down crate leaves out) and `regex_parser_book_gate`, which the commit's own window runs again on the final pages before the commit is made.
  - [x] **LOCKSTEP** — the regex contract (identity, the release section, the open entries), the ledger, the regex
    book (changelog, the validator's page, nine rule pages, the quoted-literal example), the platform book (parser
    families, the annotation system, the certificate's declared witnesses), the EBNF parser book (terminals), the
    user guide, the family status block, the oracle's divergence table and baseline, the shape manifest, the
    integration contract's samples, the duality-hunt contract, the dual-run ceiling, `CHANGES.md`,
    `docs/TASK_TREE.md`, `MEMORY.md`; `ENGINE-UNIVERSAL-SERVICES.146` and `.148` (landed), `.147`
    (opened), `.145` (a measurement added); `OPS-MEMSAFE.14` (continued).
  - [x] **NEUTRALITY TIER** — the grammar, by directives and annotations that exist (facts, scopes, predicates, an
    ordered choice), for everything the release reads; two ENGINE services where no lower tier exists, each neutral
    and each with its own leaf and its own tier statement (`.146`, the notation's decoder; `.148`, a directive of
    the certificate, keyed on its name alone); the regex family's component and the validator lose code and gain no
    name of the engine.
- **Left open in part 3.** 56 rows of the oracle. Ledger: `REGEX-0125`, `REGEX-0133` and `REGEX-0136` (three wrong
  trees), `REGEX-0129` (a value wider than 32 bits outside a class), `REGEX-0143` (after RGX's review), `REGEX-0151`
  and `REGEX-0152` (two narrowings that wait for a table and for an engine primitive, `ENGINE-UNIVERSAL-SERVICES.144`),
  the second part of `REGEX-0153`, `REGEX-0157` and `REGEX-0158` (`ENGINE-UNIVERSAL-SERVICES.147`). The regex family
  stays `In Progress`. Next: the generator's repair of finding 6 (leaf `.4.8.1`), then the owed whole-crate proof,
  then the full CI mirror and the one push agreed with RGX;
  RGX is mailed the moved rows with this commit and told that the release is not signed off. ➕ 2026-12-14: the repair and the owed proof are the twelfth slice below (`PGEN-REGEX-PCRE2-0084`); its record corrects finding 6 (three writers and a second form, not one writer) and says what of findings 2, 3, 5 and 7 it did.

#### `ROUTED-IN-5`, part 3, twelfth slice — the sample generator no longer writes a quote that ends early, nor the option letter `x`; the whole-crate proof that the eleventh slice owed is run on this build: the release's functionality passes, its speed is refused (LANDED 2026-12-14, `PGEN-REGEX-PCRE2-0084`; leaf `.4.8.1`; regex release `1.1.117` / contract `1.1.120` KEPT, a maintenance update: same language, same trees, other emitted bytes; NOT pushable, the record after this one)

- **What it is.** The repair that the eleventh slice scheduled first (its finding 6), then the proof that slice owed,
  run once, on the repaired grammar. Four rules of `grammars/regex.ebnf` gain a generation-side gate and three of
  them a declared witness; two of the four are new rules that name an alternative which stood inline. The parser
  reads every text as the release as first built reads it, with the same tree. No ledger entry moves.
- **Reproduce (the release as first built, `PGEN-REGEX-PCRE2-0083`; generator and parser of that build).**
  `closed_loop_stress.py --grammar grammars/regex.ebnf --count 4000 --seeds 0,1,2,3,4,5,6,7,8,42`:
  `samples=40016 refused=16 branches_succeeded=665 of 1515 dead_branches=99`. Each of the 16 is refused by PCRE2
  10.47 too, so the parser is right and the generator wrote a text that is no pattern. Classed by a causal test,
  not by reading (a refused sample whose option settings lose the letter `x` and which then parses is the letter's):
  12 are the letter `x`, 4 are a quote that ends early. Written from one rule (`--generate-stimuli --entry-rule R`,
  3,000 samples at each of the seeds 0, 4, 7 and 42): 9 of 12,000 samples of `quoted_literal` and 17 of 12,000 of
  `piece_quoted_run_quantified` hold an end of quote before their own, and 5,315 of 12,000 samples of
  `modifier_spec` hold the letter `x`.
- **Root cause, and a correction of finding 6.** The eleventh slice named one writer of the early end,
  `quoted_lone_backslash`. Gating that rule alone leaves the count as it is (4, 6 and 2 early ends in 3,000 samples
  of `quoted_literal` at seeds 0, 7 and 42, where the release reads 4, 2 and 2). There are THREE writers, each a
  backslash that a lookahead guards, and the generator writes nothing for a lookahead
  (`ASTNode::Lookahead` gives the empty text): `quoted_lone_backslash` (`"\\" &"\\"`), `quoted_final_backslash`
  (`"\\" !builtin_any_char`), and the inline alternative `"\\" &quoted_run_last_ahead` of
  `quoted_run_inner_piece`. After any of them the next character drawn can be the letter `E`. Over the ten seeds the
  release's generator writes the first rule 6,803 times and the second 3,117 times. The second cause is NEW with
  release `1.1.117` and was not in finding 6: the release applies the options `x` and `xx`, and the parser records
  them by a lookahead over the option letters (`xmode_mark`). The generator's store therefore held the option as
  unset while its text set it (its `xmode_mark` took the unset branch 418 times of 418), and it wrote a blank as a
  literal with a quantifier (`(?x) *`), which is no pattern once the blank is ignored.
- **The fix.** `@gen_predicate: { name: fact_count_at_least, args: [KIND, 1], phase: pre }` on a fact kind that
  nothing emits, the idiom release `1.1.117` gave `unterminated_quoted_literal` and the two class ranges: the
  generator never writes the rule, the parser and its tree do not see the gate, and a declared witness certifies the
  rule. On `quoted_lone_backslash` (kind `regex_gen_writes_lookahead_text`, witness `\Q\\E`), on
  `quoted_final_backslash` (`regex_gen_knows_pattern_end`; its witness `a\Qb\` stood already), on the new rule
  `quoted_run_lone_backslash` (`regex_gen_writes_lookahead_text`, witness `\Qa\b\E+`) and on the new rule
  `modifier_extended` (`regex_gen_follows_option_x`, witness `(?xx)a`). A rule-level directive needs a rule, so the
  two inline alternatives became rules: `quoted_run_lone_backslash = "\\" &quoted_run_last_ahead -> $1`, read by
  `quoted_run_inner_piece` with the annotation it had, and `modifier_extended = "xx" -> "xx" | "x" -> "x"`, read by
  `modifier_item` in place of its third and fourth alternatives. Three ways not taken, each measured: the gates on
  the two existing rules alone (16 of 12,000 early ends left from `piece_quoted_run_quantified`, and the letter
  `x` untouched: `samples=40012 refused=12`, 8 of them the letter); a branch probability of zero on the two
  alternatives (it works written before the alternative and then the meta-grammar's parser refuses the grammar:
  finding 3 below); and a first placement of the directive groups after rules with no return annotation, which read
  63 rows in the dual-run envelope where the ceiling is 59 (`LANG-CAPABILITY-AUDIT.10.14`: arm 2 binds such a line
  to the rule before it). The groups stand after rules that end in a return annotation, and the envelope reads 59.
- **Versions.** Release `1.1.117`, contract `1.1.120` and AST-dump schema `1` are KEPT. The emitted parser changes
  (79,402,100 to 79,423,560 bytes, two functions more, `parse_modifier_extended` and
  `parse_quoted_run_lone_backslash`; sha256 `4b44ab11b4af8a7d…` to `653a21d292c7bbe1…`), and nothing a consumer
  reads does: the precedent is the contract's maintenance updates for an emission that keeps language and trees
  (the scan-substring generation fix of 2026-07-08, the speed campaign). Release `1.1.117` was never pushed, so no
  consumer holds the first build. RGX was told on 2026-12-14 (first, wrongly, that the head would be a `1.1.118`;
  corrected the same hour).
- **Measured after, the generator.** From one rule, as above: 0 of 12,000, 0 of 12,000 and 0 of 12,000. From the
  pattern's entry at the ten seeds: `samples=40003 refused=3 branches_succeeded=667 of 1516 dead_branches=101`,
  none of the three a quote or the letter `x`, each refused by PCRE2 10.47 too: a numbered reference to a group the
  pattern does not hold (`\858`, `\9321`; PCRE2's error 115) and a group name used twice (`(?P<_>)…(?P<_>)`, error
  143). The four gated rules are written 0 times. Under `relaxed`, the same ten seeds:
  `samples=40004 refused=4 branches_succeeded=716 of 1570 dead_branches=99`, each refused by PCRE2 too (errors 122,
  107, 164 and 109): two hold an extended class in a form that `relaxed` reads alone and PCRE2 refuses
  (`(?[[]\b])`, `(?[\C[]])`), and the sample is refused at the class; one holds the escape of the letter `o`
  before a brace (`\o{`), one a quantifier after a verb (`(*F:)+?`). The six regex lanes of the duality hunt, by hand on the edited grammar: no break (0 of 100 three
  times, 0 of 2,000 three times); the two pins of the eleventh slice are removed from
  `duality_hunt_gate_contract_v0.json` with a note that corrects theirs.
- **Measured after, the parser (the WHOLE crate, eleven families compiled in).** The regeneration by the cut-down
  build's generator and by the whole-crate build's give the same bytes (`generated/regex_parser.rs`, sha256
  `653a21d292c7bbe1…`; the raw-AST envelope differs in its `generated_at` line alone), and the built probe's
  fingerprint is that hash. On that probe, against the release as first built: the 6,638 texts of the eleventh
  slice's measured population under both profiles, the verdict table byte-identical and the two freeze tables
  byte-identical (352 verdict lines, 490 tree lines, 8,295 trees compared); the oracle's 2,309 cells, accepted
  1,824 and 1,824 by default, 1,949 and 1,949 under `relaxed`, no verdict and no tree moves, both sweep tables
  byte-identical. The certificate at seeds 0, 7 and 42, with no profile named and with each named:
  `total=514 proof=121 witness=393 UNKNOWN=0 fully_certified=true` under `pcre2` and
  `total=529 proof=125 witness=404 UNKNOWN=0 fully_certified=true` under `relaxed`; `sample_parse_failures=0`
  (spf=0) in each of the nine runs; 24 declarations held of 24 and 25 of 25 (`refused=0 rule_not_committed=0`),
  `only_declared` 42 to 46. Without its 25 declarations the grammar reads `witness=351 UNKNOWN=42`. The negative
  control (two declarations made false) reads `declared=24 held=22 refused=1 rule_not_committed=1`, names both and
  loses the certificate (`UNKNOWN=3`). The certificate's stress form, 1,500 samples a run: 1 refused of 4,500
  under the default profile (`\9321`, seed 7) and 2 of 4,500 under `relaxed` (the extended classes at seed 0,
  `\o{` at seed 7), the three classes named above. The dual-run envelope reads `divergence_total=59`, its
  ceiling, with 540 rules in both arms.
- **Speed: the update costs nothing, and the release it updates is refused.** Against the release as first built
  (two optimized whole-crate probes, instructions retired per parse, the lowest of three runs, spread 0.09 %):
  +0.012 % on the oracle's patterns without a backslash and -0.001 % on those with one; between -1.6 % and
  +0.4 % on forty small patterns (`(?i)a` +0.33 %, the new rule's call; `\cA` -1.58 %). Against `1.1.116` the
  release itself reads +104.5 % and +89.3 %. That is the first speed reading of `1.1.117`, it refuses the
  release, and it has the next record to itself. Timed, the update against the first build (`perf_ab/run_ab.sh`, the oracle's 2,309 patterns): `pooled_delta_pct=-0.200`, the two base sweeps 0.25 % apart, GREEN, no verdict flips.
- **The whole-crate proof that `PGEN-REGEX-PCRE2-0083` owed, run on this build.** Before the battery: the contract's 118 samples read as declared (`CONTRACT-SAMPLES: success=92 failure=26 not_as_declared=0`); the dual-run envelope `divergence_total=59` at its ceiling of 59; `duality_hunt_gate` passed on its nine lanes and its determinism rerun (the six regex lanes `rejected 0/100` three times and `rejected 0/2000` three times, the three lanes of the SystemVerilog preprocessor `rejected 0/100`, every lane `signatures 0 observed / 0 pinned`); `regex_formal_exhaustive_closure_gate` passed with `regex_formal_exhaustive_closure_surface_green: true`. The battery, whole crate: the library suite `test result: ok. 1517 passed; 0 failed; 38 ignored` (the cut-down crate read 1341 passed, 14 failed, 27 ignored; each of those 14 tests, 11 of `embedding_api`, 2 of `parse_harness_equivalence` and 1 of `parser_registry`, is `ok` here, checked by name), the release's four lock tests `ok` among them; the PCRE2 oracle gate against the pinned 10.47 tester rc 0 (`PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156 patterns=2311`, `REGEX-ORACLE-DIVERGENCES: OK rows=56 false_accept=56 false_reject=0 defect=56 decided_divergence=0`, `REGEX-ORACLE-RELAXED: OK cells=2309 default_refused=485 relaxed_refused=360 refused_by_relaxed_alone=0 optouts=107`; the tuple `2309/2253/56/0`); `regex_ast_shape_contract_gate` passed on the manifest of 513 entries; `regex_parser_integration_contract_gate` passed; `parse_harness_equivalence_gate` passed, `4 passed; 0 failed`, with the two tests that walk every certified grammar; `check_generated_reproducibility.sh`: the 11 generated files re-derive byte-identically; `regex_parser_family_status_gate` passed, its sentinel sweep calibrated on the whole crate (`regex_silent_success_reached_sentinels: 0`); `regex_parser_book_gate` passed; `clippy_on_rust_change` completed with no warning; the tests of the `ast_pipeline` binary `test result: ok. 45 passed; 0 failed`. The certification status page of the platform book is re-derived from the whole-crate binary: its `regex` row reads `514 rules · 393 witness · 121 proof · 0 unknown` where it read `336 rules · 310 witness · 26 proof · 0 unknown`, one line of nineteen differs, `grammar-certification: OK`, and the derivation's line is appended to `docs/tasks/artifacts/grammar_cert_status/derivations.tsv`. The three books build; `BOOK-STRAY-BACKTICKS` reads 0 in each (32, 33 and 18 pages); `DERIVED-BLOCKS: pages=38 registered_blocks=90 rendered=90 … failures=0`; `parser-book-lockstep: OK`.
- **Host.** No grant and no launcher (ReasonBraid is off): each heavy step under `scripts/run_with_room_guard.sh`
  after a read of Memory Used, one at a time, and the RGX session told before and after over the harness's
  messages. The whole-crate debug build of the three binaries: 166 s, `peak_tree_rss=9005MB`, Memory Used peaking
  at 87 % while an unannounced compile of RGX's ran beside it (RGX reported it and stopped its cargo runs until the
  sequence ended; one announced compile of 46 s was given a gap during the light readings). The eleventh slice
  wrote that this proof waited for a session in which the host gives 12.5 GiB; it ran with Memory Used at 54 %
  before the first step. The optimized build of the timing probe, twice (the first build's parser, then this one): 1,680 s and 1,675 s, `peak_tree_rss` 13,399 MB and 14,273 MB, Memory Used peaking at 90 % and 92 %; the guard printed its note in each and let both finish, because the reading did not keep rising. I had told RGX ten minutes a build; it was twenty-eight. RGX held its cargo runs through both and ran one debug test (5 min 49 s, 1.75 GiB) in a gap before the timed A/B. The battery ran from 20:11 to 21:13 UTC: the largest step was the library suite (`peak_tree_rss` 12,354 MB, Memory Used to 81 %), and the lint read 85 % at its peak with the guard's pressure samples at 25, without a stop.
- **Findings of this slice** (each new, each with what I did; none is left as a note alone):
  0. *Release `1.1.117` costs about twice the parse of `1.1.116`.* The speed the release owed, measured: +104.5 %
     and +89.3 % instructions per parse on the oracle's two populations; a class of 800 items 4.6 times slower, 400
     groups 3 times. The gate's ceiling is +1.0 %. I decided: the release is not pushed as it stands, no ceiling is
     declared for it, RGX is told the figures the same hour, and the repair is the next regex slice, ahead of
     `REGEX-0157` and `REGEX-0158`. The record after this one has the table, what is known of the cause (increments,
     rule entries on small patterns and the dispatch census, which names ten rules that lost their first-byte
     dispatch; no profile yet), the plan and the bar. The slice's own process gap is there too: no optimized build of any
     candidate was made before the commit of `PGEN-REGEX-PCRE2-0083`.
  1. *Finding 6 of the eleventh slice named one cause where there were four.* Three writers of the early end and
     the option letter, as above. Its record and the notes of the two duality pins said `quoted_lone_backslash`
     alone; this record and the contract's rebaseline notes correct them. What misled: the count from the rule
     `quoted_literal` alone was read on one release and one seed, and a count is not a cause. The causal test (gate
     one rule, count again) is what separated them.
  2. *The owner the grammar named did not exist.* The grammar and the duality contract of `PGEN-REGEX-PCRE2-0083`
     name leaf `STIMULI-SIGNOFF.16` four times; that tree ended at `.15`. The leaf is opened by this commit with
     the four capabilities the seven gated rules wait for and with the measurement the grammar's comment promises
     (`class_range` is written 0 times in 40,003 samples at the default depth).
  3. *A branch probability `@N%` is read in two places.* Written before an alternative, the Rust frontend and the
     generator honour it and the meta-grammar's parser refuses the grammar, after which the tool skips its check
     that the two frontends agree, in a warning no gate reads; written after an element, as the meta-grammar has
     it, both accept it and it does nothing. The EBNF parser book said it had no effect. Opened as
     `LANG-CAPABILITY-AUDIT.10.20` with a two-rule reproduction; the book's paragraph is corrected in this commit.
     Not used here.
  4. *The gate on the option letter narrows what the generator writes.* At the default depth an option group now
     holds the letter `a` and its restricted forms alone (`modifier_item` written 9,815 times in 40,003 samples,
     `modifier_char` 0 times: the other letters stand one rule lower and are reached from depth 26,
     `STIMULI-SIGNOFF.15`). The rules that read under the option `x` are certified by declared witnesses, 42 to 43
     rules under the default profile having a declared text as their only witness where the release as first built
     had 36 to 42. I took that trade: a generated sample that the parser reads with another tree than the
     generator meant proves nothing, and 12 samples in 40,016 were refused outright. Recorded in
     `STIMULI-SIGNOFF.16`, which owns the capability that opens the gate.
  5. *The second form the eleventh slice scheduled here is NOT repaired, by my decision.* Its finding 2: under
     `relaxed` the generator writes the escape of the letter `c` and then a comment, and `\c(` reads as a control
     escape (1 sample in 9,000 of that slice's runs). Measured on this build at ten seeds under `relaxed`: 0 of
     40,004 samples are that form; one is its sibling, the letter `o` before a brace. The repair I had written down
     (the rule states for the generator what may follow) has no directive to state it with, and the gate of this
     slice needs a rule per letter in the escape path that every pattern with a backslash takes
     (`simple_escape_letter`, which is laid out so that the parser chooses on the first byte), for one sample in
     tens of thousands under the opt-out profile. I did not make that trade. The form stays with this leaf, listed
     below, and its capability with `STIMULI-SIGNOFF.16` (the family that is not gated).
  6. *Seventeen hand-typed rule quotes (finding 3 of the eleventh slice, owner `PARSER-BOOK-LOCKSTEP`) were
     scheduled with this slice and are not made derived here.* The two quotes this slice touches
     (`quoted_run_inner_piece`, `modifier_item`) are refreshed by hand. Owner and item unchanged; not a blocker of
     the release.
  7. *The regex book's 14 stray backticks (finding 7 of the eleventh slice, `LIVE-DOC-CONTAINMENT.14`) are
     repaired*: ten source lines on five pages, `backticks_outside_code=0` on the rebuilt render.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — with the generator and the parser of the release as first built:
    `python3 rust/scripts/closed_loop_stress.py --grammar grammars/regex.ebnf --count 4000 --seeds 0,1,2,3,4,5,6,7,8,42`
    reads `samples=40016 refused=16`; `ast_pipeline grammars/regex.ebnf --generate-stimuli --entry-rule quoted_literal
    --count 3000 --seed 0` writes 4 samples that hold `\E` before their last two bytes, and the same call on
    `modifier_spec` at the seeds 0, 4, 7 and 42 writes the letter `x` in 5,315 of 12,000; `duality_hunt_gate`'s lanes `regex_scaled_seed0` and
    `regex_scaled_seed7` read 1 and 12 refused samples of 2,000.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `grammars/regex.ebnf`, the three alternatives that read a backslash
    under a lookahead (`quoted_lone_backslash`, `quoted_final_backslash`, the second alternative of
    `quoted_run_inner_piece`) and the third and fourth alternatives of `modifier_item`. WHY: the generator renders a
    lookahead as the empty text (`rust/src/ast_pipeline/stimuli_generator.rs`, the arm
    `ASTNode::Lookahead { .. } => Ok(String::new())` of `generate_node`), so it writes the backslash and then any character, the letter `E` among them; and the parser's
    record of the option `x` is a lookahead over the option letters (`xmode_mark`), so the generator's own store
    reads the option as unset after it wrote it. Shown by a causal test with the toolbox's generator, not by
    reading: each rule gated alone and the samples counted again (one rule gated: 4, 6 and 2 early ends where the
    release reads 4, 2 and 2; all three: 0 of 12,000), and each refused sample re-read with its option settings
    stripped of the letter `x` (12 of 16 then parse).
  - [x] **ADDRESSED (verified)** — on the regenerated grammar: 0 of 12,000 samples of `quoted_literal`, 0 of 12,000
    of `piece_quoted_run_quantified` and 0 of 12,000 of `modifier_spec` hold the form; from the pattern's entry
    `samples=40003 refused=3`, none of the three a quote or the letter `x`; the seven gated rules are written 0
    times; the duality hunt's six regex lanes read no break.
  - [x] **NO REGRESSION** — the parser reads as the release as first built: the verdict table of 6,638 texts and
    the two freeze tables byte-identical, the oracle's two sweep tables (2,309 cells each, verdict and sha256 of
    the AST dump) byte-identical; the certificate `UNKNOWN=0 fully_certified=true` with `sample_parse_failures=0`
    (spf=0) in nine runs and every declaration held; the whole-crate generator re-emits
    `generated/regex_parser.rs` byte-identical; the dual-run envelope at its ceiling of 59; instructions retired
    per parse against the first build +0.012 % and -0.001 %. The whole-crate battery: library suite `1517 passed; 0 failed`, `clippy_on_rust_change` clean, the oracle tuple `2309/2253/56/0`, the 11 generated files byte-identical on re-derivation, `spf=0` in the nine certificate runs. What does NOT pass is the release's
    own speed against `1.1.116`, which this slice measured and did not cause (finding 0).
  - [x] **LOCKSTEP** — the grammar; the regex contract (a maintenance update, the proof state, the figures that
    moved); the regex book (the changelog, the pages of `piece` and of the modifiers, and the ten lines of
    `LIVE-DOC-CONTAINMENT.14`); the platform book (the annotation system: closing a rule to the generator; the
    certificate's declared witnesses; the parser families; the certification status page, re-derived); the EBNF
    parser book (the probability quantifier, corrected); the user guide; the shape manifest and the duality-hunt
    contract; the dual-run ceiling's comment; `STIMULI-SIGNOFF.16`, `LANG-CAPABILITY-AUDIT.10.20`,
    `GRAMMAR-CERT-STATUS.7` and `LIVE-DOC-CONTAINMENT.14`; `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — the grammar alone, by two directives that exist (`@gen_predicate`, `@witness`); no
    engine byte, no generator byte, no family component. The capability that would open the gates is the
    generator's (a neutral engine service, `STIMULI-SIGNOFF.16`), not built here.
- **Leaf `.4.8.1` stays `pending`.** The generator still writes forms that are no pattern, each refused by PCRE2
  too. Measured on this build at ten seeds of 4,000 samples: by default 3 of 40,003 (a numbered reference to a
  group the pattern does not hold, twice; a group name used twice); under `relaxed` 4 of 40,004 (an extended class
  `(?[…])` in a form that `relaxed` reads alone and PCRE2 refuses, twice; the escape of the letter `o` before a
  brace; a quantifier after a verb). Not seen in these runs and still open: the escape of the letter `c` before a
  comment under `relaxed` (finding 5).
- **Left open in part 3.** As after the eleventh slice: 56 rows of the oracle; ledger `REGEX-0125`, `REGEX-0133`,
  `REGEX-0136`, `REGEX-0129`, `REGEX-0143`, `REGEX-0151`, `REGEX-0152`, the second part of `REGEX-0153`,
  `REGEX-0157` and `REGEX-0158`. The regex family stays `In Progress`. Next: the speed of release `1.1.117` (the
  record after this one), which blocks the push; then the full CI mirror and the one push agreed with RGX; then
  `REGEX-0157` and `REGEX-0158`.

#### `ROUTED-IN-5`, part 3 — the speed of release `1.1.117`: about twice the instructions per parse of `1.1.116` (OPEN, found 2026-12-14 by the measurement the release owed, `PGEN-REGEX-PCRE2-0084`; the grammar's part repaired 2026-12-15 by the thirteenth slice, `PGEN-REGEX-PCRE2-0085`, the record after this one: +16.2 % and +21.3 % now; the gate still refuses, ledger `REGEX-0160`; what is left is the engine's, `ENGINE-UNIVERSAL-SERVICES.136`; the push is decided with RGX, after the full CI mirror and with the refusal stated)

- **What was measured.** Release `1.1.117` was committed with its speed owed (the optimized whole-crate build could
  not run that day). The twelfth slice ran it: three optimized probes of the whole crate, `1.1.116` (kept,
  `preserved_probes/regex_perf_probe_r1116_07c20d0b`), `1.1.117` as first built and `1.1.117` after its maintenance
  update (kept, `preserved_probes/regex_perf_probe_r1117_2f559156`). Instructions retired per parse
  (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py`, 300 + 30 parses of each pattern, the lowest
  of three runs, largest spread between runs of one probe 0.06 %; the harness is in every count):

  | patterns | `1.1.116` | `1.1.117` as first built | after the maintenance update |
  |---|---|---|---|
  | the oracle's, no backslash | 55,949.4 | +58,458.1 (+104.5 %) | +58,475.8 (+104.5 %) |
  | the oracle's, with a backslash | 65,639.4 | +58,623.2 (+89.3 %) | +58,633.8 (+89.3 %) |
  | `a` | 8,397.7 | +2,324.9 (+27.7 %) | +2,326.1 |
  | `abcdef` | 16,269.3 | +6,342.1 (+39.0 %) | +6,339.8 |
  | `\d` | 8,947.0 | +2,588.6 (+28.9 %) | +2,588.3 |
  | `[a-z]` | 22,511.8 | +32,736.5 (+145.4 %) | +32,676.0 |
  | `(a)` | 21,071.4 | +11,228.0 (+53.3 %) | +11,234.1 |
  | `(a)(b)(c)` | 47,019.7 | +26,189.2 (+55.7 %) | +26,105.0 |
  | `(a)(b)(c)(d)(e)(f)` | 85,005.5 | +48,809.8 (+57.4 %) | +48,812.6 |
  | `(?<n>a)` | 31,477.7 | +15,836.0 (+50.3 %) | +15,786.2 |
  | `(?i)a` | 14,893.5 | +7,449.0 (+50.0 %) | +7,533.9 |
  | `(a)(?(1)b\|c)` | 33,857.9 | +21,847.5 (+64.5 %) | +21,850.5 |

  The maintenance update is not the cost: against the first build it reads +0.012 % and -0.001 % on the oracle's two
  populations, and between -1.6 % and +0.4 % on forty small patterns.
- **Read from the table, by division** (no profile of the parser was taken yet, so these are increments and not
  causes): a pattern pays about 2,300 instructions more whatever it holds; each further letter about 800 more
  (`1.1.116` reads a further letter in about 1,570); each capture group about 7,800 more (`1.1.116`: about 12,800
  a group); a class `[a-z]` about 30,400 more than a letter does.
- **A first count of rule entries** (TOOLBOX 3.4, `parseability_probe --parse regex FILE
  --dump-rule-entry-counts-json OUT` on the kept probes of `1.1.116` and of this build; a counted parse runs the
  protocol graph, so these are entries and not instructions): `a` 10 entries against 15; `abcdef` 35 against 50,
  where each letter now enters `raw_control_char` once and `letter` twice (`1.1.116`: `letter` once); `[a-z]`
  41 against 104 (`class_literal` 5 against 16, `class_atom` 5 against 15, `letter` 5 against 9,
  `raw_control_char` 0 against 8); `(a)` 20 against 52 (`ignored_run` and `ignored` 3 each, `letter` 1 against 4,
  `literal` 1 against 3, and `digit`, `whitespace` and `special_char` twice each where `1.1.116` entered none).
  It says where to look first: what is read again at each letter, at each class item and around each group.
- **What those counts say about the cost, and one lead read in the grammar (a lead, not an attribution).** The added
  instructions divide by the added entries to a near-constant: `abcdef` +15 entries for +6,342 instructions (about
  420 an entry), `(a)` +32 for +11,228 (about 350), `[a-z]` +63 for +32,737 (about 520). So the cost reads as rules
  entered that `1.1.116` did not enter, not as one slow rule. The letter's two added entries are read in the grammar:
  `literal_char` gained the alternative `raw_control_char = !letter !digit !whitespace !special_char
  builtin_ascii_char -> $5`, whose first character can be any ASCII character, so a choice that takes the longest
  alternative now tries it beside `letter` at every letter, and its first lookahead enters `letter` again. `piece`
  and `inner_piece` gained `ignored_run`, `strict_setting_or_callout` and `lookahead_atom`. The certificate counts
  514 rules under the default profile where release `1.1.116` counted 336 (both lines are in the contract). The
  two shapes are the ones this project has met before: a new alternative that shares a first
  character costs a rule its first-byte dispatch, and a choice is a longest-match tournament unless it is marked
  `ordered`.
- **The dispatch census names ten rules** (TOOLBOX 5.3, `ast_pipeline GRAMMAR --report-fusibility-census
  --fusibility-census-json OUT`, the grammar of `1.1.116` read by its release's binary and this one by this
  build's; a rule whose top-level choice is decided by the first byte is dispatched, any other is a tournament of
  its alternatives). `DEGENERACY-CENSUS: top_level_sites=146 degenerate_dispatch=70` on `1.1.116`,
  `top_level_sites=230 degenerate_dispatch=69` now. Ten rules that were dispatched are tournaments now, none
  went the other way: `literal`, `literal_char`, `class_literal`, `class_literal_nocaret`,
  `class_range_decodable_atom`, `class_range_any_char_no_orphan_quote_end`, `quoted_literal_char`,
  `quoted_literal_escape_tail`, `quoted_class_literal_char` and `simple_escape_tail`. The census gives the reason
  for `literal_char`: its new alternative 24, `raw_control_char`, shares the first byte of every other
  alternative (`first byte 0x21 ('!') shared by branches 3,24`, and so on through the set), because a negative
  lookahead does not narrow a first-byte set and `builtin_ascii_char` is every ASCII byte. `literal` then shares
  `{` between its two alternatives, and `class_literal` shares the control bytes. Of the rules that are new in the
  release, 76 have a tournament at their top-level choice and 11 are dispatched. `alternative` and
  `entry_alternative`, which had no choice, have one whose second alternative can match the empty text.
  This names where the first repair candidate goes (the first-byte sets of `raw_control_char` and of the class
  literals); what each costs is still to be measured, one candidate at a time, in instructions.
- **What `raw_control_char` reads, measured** (the 128 one-byte patterns on this build's debug probe,
  `--dump-rule-outcome-counts-json`, the rule's committed count): it commits at 28 bytes, `0x00` to `0x08`,
  `0x0E` to `0x1F` and `0x7F`, and at no other. The first candidate of the repair writes those 28 as the rule's
  own first bytes (a quoted literal names a character by its code point since `ENGINE-UNIVERSAL-SERVICES.146`),
  so that no letter, digit or punctuation byte reaches it.
- **The scaling table** (`perf_ab/scale.py`, the minimum time of one parse in µs, this build against `1.1.116`):
  a chain of 800 letters 106.3 against 100.0; 800 leaves 169.2 against 105.3; a class of 800 items 546.4 against
  117.6; 400 groups 8,309.2 against 2,784.4. Both releases grow faster than the size on the group family (from
  200 groups to 400 the time grows 3.9 times here and 3.8 times on `1.1.116`), and the gap between them grows
  with the size: `1.1.117` is 2.2 times slower at 20 groups, 2.7 times at 100 and 3.0 times at 400. A class is
  3.5 to 4.6 times slower at every size from 5 items to 800.
- **Timed.** `perf_ab/run_ab.sh` and `adjudicate.py` on the oracle's 2,309 patterns, the kept probe of `1.1.116` against this build's (the generated parser alone, interleaved sweeps, the lower of two a side; the two base sweeps 0.97 % apart, so custody holds): `pooled_base_geomean_ns = 1033.64`, `pooled_cand_geomean_ns = 1872.50`, `pooled_delta_pct = +81.156`; 2,304 patterns more than 5 % slower and 2,302 more than 10 %, 3 more than 5 % faster; by population, the patterns that hold a backslash +79.3 %, those that hold `(?` +74.7 %, those that hold neither +89.2 %. `REGEX-PERF-AB-ADJUDICATION: REFUSE cells=2309 flips=6 over_bound=2 inherited=1 cand_max_other_ns=381667 pooled_delta_pct=+81.156`, for three reasons: the geomean; line 725 of `testinput2` crosses the bound of 425,000 ns that `RGX-0078` settled (375,958 ns to 601,584 ns); and line 1653, over the bound already, is +187.54 % slower (764,333 ns to 2,197,791 ns). The slowest of the other patterns reads 381,667 ns where it read 145,417 ns (line 4674). The six flips are not verdicts of the release: the probe times the generated parser without the checks after it, and lines 192, 285, 287, 397, 2895 and 3265 are patterns that `1.1.116` refused in its validator and `1.1.117` refuses in its grammar (both whole pipelines refuse each; read in the two oracle sweeps); line 4615, the one verdict the release moves, is accepted by both parsers and was refused by the validator of `1.1.116`. My script named 4615 to the adjudicator, the whole pipeline's list given to a probe of the parser alone; with the six named the three refusals above remain. The moved checks do not explain the cost: the validator of `1.1.116` retired 771.3 instructions per validation on these patterns (that release's record), 1.3 % of the 58,458 this release adds. An end-to-end reading on the consumers' entry is owed to the next slice: this build's probe of that entry is kept in the slice's scratch, none of `1.1.116` is. The update against the first build, timed the same way: `pooled_delta_pct=-0.200`, base sweeps 0.25 % apart, GREEN with no flip (a first run was refused for custody alone, its base sweeps 2.52 % apart).
- **What it means.** The release gate holds the geomean's move to +1.0 % unless a release declares another ceiling
  and says why (`perf_ab/adjudicate.py`); candidates of earlier releases were set aside at +3.0 %, +6.7 % and
  +8.4 %. A release that doubles the work of every parse does not pass, and no ceiling is declared for it. Release
  `1.1.117` is therefore NOT pushed as it stands. Its verdicts and trees are right (the twelfth slice's battery);
  accuracy is the floor and stays where the release put it.
- **How it got this far.** The release was built and read in a cut-down crate under a memory grant that the
  whole crate's optimized build did not fit, and its record listed the speed as owed. Nothing read the cost before the commit: the
  instruction count needs an optimized probe, and I built none. An optimized build of the cut-down crate, the
  regex parser alone, was not tried (`rust/target/lean_regex` holds a debug profile only); it would have shown
  this on the first candidate. The candidates of the grammar, the fifth of which was released, were read for
  verdicts and trees only.
- **Not a speed campaign.** The director's order of 2026-12-01 stands: no campaign to bring the parser nearer to
  PCRE2's compile while functional rows are open, and never a regex-only fast path. This is the release's own gate:
  a cost the release added, to be taken back out before it is published, by the means the north star names (a
  capability is compiled away for the pattern that does not use it).
- **The next slice, in this order.** (1) Attribute, with the toolbox and not by reading the grammar: instructions
  per construct on a ladder of small patterns built for the release's new readings (a blank and a `#` with and
  without the option `x`, a class with one item, two items, a range; a group with and without a quantifier; a
  lookbehind), the per-rule attempt and success counts of the parser on those patterns, and a sampled profile of
  the optimized probe on the oracle's patterns. (2) For each increment, the rule that pays it and whether a pattern
  that does not use the release's new reading can be spared it by the grammar's own shape (a choice below a
  literal, a first-byte dispatch, a predicate after the token instead of before it); where the engine must change,
  a neutral service with its own leaf, measured on a grammar that did not ask for it. (3) A candidate grammar,
  frozen; its verdicts and trees against this build over the 6,638 texts and the oracle's 2,309 cells: none may
  move. (4) The optimized probe FIRST this time, before the battery: instruction counts and the timed A/B against
  `1.1.116`. (5) The battery, the full CI mirror, then the push plan with RGX.
- **Done when.** The adjudicator reads green against the kept probe of `1.1.116` at its own ceiling, or at a
  declared one whose every tenth of a point is attributed to a reading the release must make (the option `x` in
  force, a class range's order) on the patterns that use it, with the patterns that do not use it inside +1.0 %;
  the instruction table of this record re-read on the candidate; no verdict and no tree moved; RGX told the
  figures.
- **After the thirteenth slice (2026-12-15, `PGEN-REGEX-PCRE2-0085`, the record after this one): the grammar's part
  is done, the gate is still not met.** On the whole-crate probes the release reads +16.2 % and +21.3 % instructions per parse against `1.1.116` on the oracle's two lists (it read +104.5 % and +89.3 %), and +22.9 % on the timed geomean (it read +81.2 %). The adjudicator still refuses: the pooled geomean moves by +22.92 %, more than the declared ceiling +1.00 %; line 725 crosses the settled bound: 373625 ns on the base, 452667 ns on the candidate. Against the *Done when* above: no verdict and no tree moved
  (held: 6,638 texts and the oracle's 2,309 cells under both profiles, byte-identical tables); the instruction table
  of this record is re-read on the new build (in the slice's record); RGX has the figures (sent at 03:29 UTC on 2026-12-15 by the harness's messages; the figures against the probe kept at its pin followed at 03:39 and 04:22 UTC). NOT
  held: the adjudicator at +1.0 %, and no ceiling is declared, because the patterns that use none of the release's
  new readings are not all inside +1.0 % (a letter +2.4 %, six letters +3.1 %, an alternation `a|b` +2.4 %, on the whole-crate probe). What is left
  is paid in rules that ask (the option's scope at a group's two ends, a quantifier in a lookbehind, a range's
  order) and in the alternative's shape; the asking is the engine's (a question is decoded from its directive's
  text at every evaluation, and a rule that its question refuses has paid its entry and a checkpoint):
  `ENGINE-UNIVERSAL-SERVICES.136`, whose seventh reading has the profile and the two needs, the larger of them
  without an emission change. This record closes when the gate reads green on a build of that leaf: the geomean at
  +1.0 %, or at a declared ceiling that meets the *Done when* above, and line 725 under 425,000 ns again. That bound
  is PGEN's own (decision `docs/decisions/project_rgx_0078_sub_1us_closure_target.md`, the amendment of 2026-07-20).
  RGX holds no such bound: it said so on 2026-12-15, and that it relies on this one for that cell.
- **The push (decided 2026-12-15 with RGX; it reverses one sentence of this record).** This record said the cost is
  taken back out before the release is published. The grammar's part is out. For what is left I reverse that
  sentence: release `1.1.117` is published after this slice's commit and the full CI mirror, with the refusal stated
  where a consumer reads it (the released-parser ledger, `REGEX-0160`, and the contract's section of 2026-12-15).
  The reasons. (1) The published release, `1.1.116`, reads some patterns otherwise than PCRE2 does, among them three
  forms that it refuses and PCRE2 compiles (`REGEX-0154`); `1.1.117` holds the repairs, and correctness comes before
  speed (`docs/decisions/feedback_correctness_before_speed.md`). (2) What is left is the engine's, for every
  grammar, and the director's order of 2026-12-01 places an engine speed-up after the functional rows. (3) RGX, the
  consumer that waits, needs a public commit to replay `REGEX-0154` against PCRE2; it does not take `1.1.116`,
  which refuses those three forms where its pin accepts them; and it adopts a release by its own measurement, its
  end-to-end compile time against its pin (parser `1.1.106`), so publication moves no pin. RGX's answer to the figures (2026-12-15): no objection to a push after this commit, on one condition, that the released-parser ledger state that the adjudicator still refuses, so that no one reads `1.1.117` as cleared for speed. The condition is taken (`REGEX-0160`). RGX also said what its own rule measures: its compile time through its public interface, on eight patterns, against its pin; it proposed 5 % on that geomean, not ratified, with line 725 reported beside it and not gated.
  What the push does not do: it clears nothing. No ceiling is declared, this record stays open and the ledger row
  stays `Fix In Progress`.
- **Owner.** This tree for the gate's reading; `ENGINE-UNIVERSAL-SERVICES.136` for the entry of a rule that asks
  (since the thirteenth slice). `RGX-0078` (the speed tree) keeps the bound of 425,000 ns on the
  slowest cell and the closure target; it is read by the adjudicator, not reopened here.

#### `ROUTED-IN-5`, part 3, thirteenth slice — the speed repair of release `1.1.117` by the grammar's shape: +16.2 % and +21.3 % instructions per parse against `1.1.116`, where the release read +104.5 % and +89.3 %; no verdict and no tree moves; the release's gate still refuses it at +1.0 %, and what is left is attributed and routed to the engine (LANDED 2026-12-15, `PGEN-REGEX-PCRE2-0085`; regex release `1.1.117` / contract `1.1.120` KEPT, its second maintenance update: same language, same trees, other emitted bytes; the record before this one stays OPEN)

- **What it is.** The repair that the record before this one scheduled, in the order it set: attribute with the
  toolbox, one candidate at a time, the optimized probe before the battery. The grammar alone is edited, by its
  shape: no engine byte, no directive that did not exist, no fast path. `grammars/regex.ebnf` has 541 rules where
  it had 540: five are gone (`alternative_end`, `empty_alternative_ahead`, `group_body`, `group_body1`,
  `assert_body`), six are new (`real_piece`, `real_inner_piece`, `class_run_range_rest`, `class_range_start_ahead`,
  `modifier_spec_ahead`, `lookbehind_left`), 39 are rewritten. The parser reads every text as the release reads
  it, with the same tree. No ledger entry moves but one that is added (finding 1). The release was not pushed, so
  the versions are kept and the published `1.1.117` will be this build.
- **How a candidate was read** (the speed first this time). An optimized build of the cut-down crate, the regex
  parser alone: 408 s and 6.4 GB at its peak where the whole crate takes 28 minutes and 14 GB, so a candidate
  could have its own probe. On a probe: its instructions per parse (`perf_ab/instructions.py`'s method on 39
  lists, the scratch ladder `rust/target/routed_in_5/g18/ladder.py`), and its verdicts against the release's
  probe on 2,688 patterns (the oracle's 2,309 and six ladders of small patterns). The first eight candidates were
  compared with the release through the grammar interpreter and timed on that; from candidate ten on the built
  probe's verdicts are compared BEFORE anything is timed (the bullet on the engine's defect says why), and the
  kept probes of the earlier candidates were compared afterwards, for the table below.
  Where a figure had to be explained: rule entry counts on the debug probe (TOOLBOX 3.4,
  `parseability_probe --parse regex FILE --dump-rule-entry-counts-json OUT`), the dispatch census (TOOLBOX 5.3,
  `ast_pipeline GRAMMAR --report-fusibility-census`), a sampled profile of the optimized probe scaled to
  instructions (`sample`, six seconds a pattern), and the emitted function read in `generated/regex_parser.rs`.
- **The steps, each on its own optimized cut-down probe** (instructions retired per parse against the kept probe of
  `1.1.116`, the oracle's patterns without a backslash and with one; the lowest of three runs, largest spread
  between runs of one probe 0.40 %):

  | candidate | what it changes | no backslash | with a backslash | verdicts that differ from the release's, of 2,688 |
  |---|---|---|---|---|
  | the release (its parser, cut-down build) | | +104.5 % | +89.3 % | 0 |
  | one | `raw_control_char` lists its 28 characters | +80.9 % | +56.2 % | 0 |
  | three | an alternative is a sequence: ignored text, then a concatenation that opens with a piece that is not ignored text | +34.0 % | +38.9 % | 0 |
  | four | that sequence returns `$2` over `concatenation{0,1}` in place of `[$2*]` over `concatenation?` | +28.1 % | +33.7 % | 34 |
  | five | a class item is judged by one lookahead; the quoted end of a range is left-factored | +22.9 % | +27.4 % | 34 |
  | six | a group's body is written in the group's own rule; a lookahead before the option letters of `(?…:` | +17.4 % | +23.9 % | 34 |
  | eight | a lookahead leaves a lookbehind only where it is in one; the entry rule no longer closes the option's scope | +15.2 % | +22.2 % | 34 |
  | ten to fourteen, the form released | the order check of a class range is asked only where a hyphen follows; built by the generator after `BOUNDED-QUANT.2` | +16.2 % | +21.3 % | 0 |

  Candidates four to eight are NOT readings of a right parser: each refuses 34 of the 2,688 patterns (27 of the
  oracle's), every one a pattern whose first alternative is empty (the empty pattern, `|a`, `(|)`), which stop
  early and so count low. The cause was the engine's, found here and repaired apart (the next bullet). The
  candidates that are not in the table had no probe of their own; candidates eleven to fourteen differ from ten by comments, by the
  place of one rule and by one declared witness (finding 3), none of which changes what a parse does: eleven's
  emitted parser is byte-identical to ten's, and twelve to fourteen share one other parser (one rule moved).
- **A defect of the engine found on the way, repaired in its own commit before this one (`PGEN-BOUNDED-QUANT-0002`,
  leaf `BOUNDED-QUANT.2`).** The generator's first-set analysis read a counted repetition from zero, `X{0,m}`, as
  "at least one". A rule that opens with it was not nullable, so an optional reference to it got a first-byte guard
  that refused texts the grammar accepts: candidate four's built parser refused the empty pattern where the
  interpreter accepted it. I found it late. The interpreter has no first-byte guard and read every candidate
  right, so four candidates were timed on a parser that refused 34 patterns, and one pair of their figures was
  given to RGX (23:13 UTC on 2026-12-14) and withdrawn at 23:20 UTC, when the reading through the public
  entry showed the empty pattern 52 % slower: it was a refusal. The form `{0,1}` is kept (the next bullet says
  what `?` costs here), on the repaired generator, and a candidate's verdicts are read on a built probe first.
- **What each change is, and why it was a cost** (each is a comment of the grammar at its rule).
  - *`raw_control_char`.* The release wrote it as `!letter !digit !whitespace !special_char builtin_ascii_char`. A
    negative lookahead does not narrow a rule's first bytes, so the rule could open with any ASCII character, and
    ten rules that reach it at their first position lost their dispatch on the first byte (the dispatch census of
    the record before this one names them): at every character each of their alternatives was tried. The 28
    characters are listed, each by its code point. That one rule was 24 of the 104 points and 33 of the 89.
  - *The alternative.* The release chose between `!empty_alternative_ahead concatenation` and `ignored_run?`: every
    alternative of every pattern paid a lookahead to its own end before its first piece, and a choice where
    `1.1.116` had none. It is a sequence now, `ignored_run? concatenation{0,1} -> $2`, and a concatenation opens
    with `real_piece` (or `real_inner_piece`), which is `piece` without its ignored-text alternative, so the ignored
    text at an alternative's start has one reader. The lock test `regex_real_piece_is_piece_without_the_ignored_text`
    reads the four rules from the grammar file and holds each pair to that. `entry_concatenation` keeps its
    start-option branch alone; a first alternative without a start option is read as every later one is.
  - *`{0,1}` and `$2`, not `?` and `[$2*]`.* A spread over an optional takes the rule, and the rules it names, out
    of the engine's direct-value build: the emitted parser holds a direct-value builder for `entry_alternative`,
    `entry_concatenation`, `top_alternative`, `top_concatenation`, `piece` and `real_piece` with `{0,1}` (230
    builders in all) and for none of the six with the spread (224). The two forms give one tree.
  - *The class.* The release gave each of the three class-item rules a second alternative
    `!invalid_class_range class_run_range`, so every member of every class was judged twice; `class_run_range` is
    the last alternative of the three `*_core` rules, behind the one lookahead. Its three forms each read the
    range's lower end, its hyphen and the quote's opening again; they share that prefix now
    (`class_run_range_rest`). And the order check, a rule with a predicate, which the engine enters through the
    wrapper of its semantic runtime (the rule's context pushed and a checkpoint of the store taken before the
    body is tried), is asked only where a hyphen follows the lower end (`&class_range_start_ahead`): a member
    that no hyphen follows paid that entry to learn there is no range.
  - *A group's body.* The release held three rules between a group and `pattern` (`group_body`, `group_body1`,
    `assert_body`). A rule there made `pattern` an inner rule of the engine's fused cycle, which gives it a memo row
    that copies its part of the derivation at every completion. The body is written out in each group's own rule
    (`xmode_push? pattern? xmode_pop?`), and `pattern` is an entry of the cycle as in `1.1.116`. Every group rule
    therefore reads its body one or two positions later (`$3` where it read `$2`), with the same value.
  - *`(?…:`.* Every group that opens with `(?` reaches `scoped_inline_modifiers` by its first two characters, and
    each asked the option's scope question there before the option letters refused it. `&modifier_spec_ahead`, the
    first character an option list can have, stands before the question.
  - *A lookahead inside a lookbehind.* A lookahead emitted the fact "not in a lookbehind's length" at every use. It
    emits it only where the fact says it is in one (`lookbehind_left?` after its opening rule).
  - *The entry rule.* The release closed the option's scope after the pattern's last alternative: one more question
    of the scope stack in every pattern, for a scope nothing reads once the entry rule has ended.
- **Measured on the whole crate** (the three optimized probes of the whole crate: `1.1.116` kept, the release as
  kept after its first maintenance update, this build, kept as `preserved_probes/regex_perf_probe_r1117s_752e3dbd`). `perf_ab/instructions.py` (300 + 30 parses of each pattern, the lowest of three repeats, the harness in every count; largest spread between repeats 0.04 %): **+16.2 % and +21.3 %** on the oracle's patterns without a backslash and with one, where the release as kept reads +104.5 % and +89.4 % in the same run (its record printed +89.3 %: 89.327 in the run of 2026-12-14, 89.360 in this one, the same kept probe). The table has that instrument's twelve lists, then the 27 other lists of the wider ladder (the scratch tool `rust/target/routed_in_5/g18/ladder.py`, the same counting, its own run, largest spread 0.02 %): instructions per parse on `1.1.116`, then the move on the release as kept and on this build.

| Pattern list | `1.1.116`, instructions per parse | The release as kept | This build |
|---|---:|---:|---:|
| the oracle's patterns without a backslash | 55,952 | +104.5 % | +16.2 % |
| the oracle's patterns with a backslash | 65,625 | +89.4 % | +21.3 % |
| `a` | 8,397 | +27.7 % | +2.4 % |
| `abcdef` | 16,264 | +39.0 % | +3.1 % |
| `\d` | 8,947 | +28.9 % | +1.3 % |
| `[a-z]` | 22,514 | +145.1 % | +16.1 % |
| `(a)` | 21,072 | +53.3 % | +12.8 % |
| `(a)(b)(c)` | 47,020 | +55.5 % | +16.1 % |
| `(a)(b)(c)(d)(e)(f)` | 85,008 | +57.4 % | +17.1 % |
| `(?<n>a)` | 31,478 | +50.1 % | +10.0 % |
| `(?i)a` | 14,893 | +50.6 % | +30.7 % |
| `(a)(?(1)b\|c)` | 33,848 | +64.5 % | +21.3 % |
| the empty pattern | 5,846 | +20.2 % | +5.4 % |
| `a\|b` | 11,156 | +42.0 % | +2.4 % |
| `a\|b\|c\|d` | 16,821 | +55.9 % | +2.2 % |
| `a\|` | 8,977 | +37.7 % | +2.0 % |
| `(?:a)` | 17,927 | +54.0 % | +18.1 % |
| `((a))` | 33,949 | +59.5 % | +13.4 % |
| `(a\|b)` | 27,118 | +50.6 % | +9.2 % |
| `(?=a)b` | 27,857 | +72.3 % | +13.4 % |
| `(?<=a)b` | 29,949 | +67.5 % | +32.3 % |
| `[a]` | 13,185 | +177.7 % | +8.7 % |
| `[ab]` | 17,653 | +194.9 % | +11.4 % |
| `[abcdef]` | 34,568 | +228.0 % | +11.7 % |
| `[^a-z]` | 26,034 | +170.9 % | +22.3 % |
| `[a-z0-9]` | 36,232 | +149.8 % | +18.7 % |
| `[\d]` | 14,271 | +173.8 % | +12.0 % |
| `[[:alpha:]]` | 15,032 | +156.3 % | +9.9 % |
| `a+` | 9,340 | +35.7 % | +12.9 % |
| `a{2,3}` | 20,171 | +16.1 % | +5.7 % |
| `^a$` | 10,377 | +46.2 % | +4.3 % |
| `a b` | 11,058 | +68.0 % | +38.2 % |
| `a#b` | 10,972 | +66.5 % | +34.3 % |
| `(?x)a b` | 17,806 | +281.7 % | +221.3 % |
| `a(?#c)b` | 14,231 | +43.2 % | +11.9 % |
| `\Qab\E` | 11,794 | +51.8 % | +13.8 % |
| `(a)\1` | 24,906 | +52.5 % | +12.3 % |
| `\x41` | 9,595 | +27.0 % | +3.3 % |
| `.*` | 9,180 | +33.9 % | +12.8 % |

  Single cells and long forms (the scratch tool `rust/target/routed_in_5/g18/cells.py`, the same counting; *then* is the release as kept, *now* this build, both against `1.1.116`). The three slowest cells of the timed comparison: line 725 of `testinput2`, 270 groups of `\d+(?:\s|$)`, +65.8 % then, +21.6 % now; line 1653, 203 nested groups over seven lines, +178.8 % then, -3.8 % now; line 4674, 80 nested groups and a reference, +163.4 % then, -1.0 % now. Long forms: 100 groups in a row +59.8 % then, +18.7 % now, 400 groups +59.9 % then, +19.1 % now, 100 nested groups +168.6 % then, -2.0 % now, 100 non-capturing groups +71.1 % then, +28.2 % now, 100 lookaheads +74.2 % then, +16.2 % now, 100 classes `[a-z]` +195.6 % then, +23.5 % now, one class of 100 members +260.4 % then, +12.3 % now, 100 starred letters +72.7 % then, +42.9 % now, 100 alternatives +73.9 % then, +3.0 % now, 100 letters +47.3 % then, +2.1 % now.
- **Timed.** `perf_ab/run_ab.sh` and `adjudicate.py` on the oracle's 2,309 patterns (the generated parser alone, interleaved sweeps, the lower of two a side). Against the kept probe of `1.1.116`, the two base sweeps 1.479 % apart: `pooled_base_geomean_ns = 1024.12`, `pooled_cand_geomean_ns = 1258.81`, `pooled_delta_pct = +22.916`, where the release as kept read +81.156; 2,172 patterns more than 5 % slower and 2,006 more than 10 %, 11 more than 5 % faster. The six verdict flips are the ones of the parser alone that the record before this one explains (lines 192, 285, 287, 397, 2895 and 3265), named to the adjudicator this time. Over the bound of 425,000 ns that `RGX-0078` settled: line 725, 373,625 ns on the base and 452,667 ns on this build (+21.16 %); line 1653, 770,458 ns on the base and 745,125 ns on this build (-3.29 %) (1 of them over it on the base already). The slowest of the other patterns reads 146,500 ns (line 4674) where `1.1.116` reads 147,666 ns (line 4674). By population: the 796 patterns that hold a backslash +22.6 %, the 878 that hold `(?` +26.4 %, the 864 that hold neither +20.8 % (a pattern can hold both). The timed figure is a geomean of each pattern's own ratio, where the instruction figure of a list is the list's total: a small pattern weighs as much as a long one in the first, and the forms that pay most are small (`(?i)a`, a blank, a quantifier, a class). Against the release as kept (the same instrument, the two base sweeps 0.034 % apart): `pooled_delta_pct = -32.457`, 2,304 patterns more than 5 % faster and 0 more than 5 % slower, no verdict flip; `REGEX-PERF-AB-ADJUDICATION: GREEN cells=2309 flips=0 over_bound=2 inherited=2 cand_max_other_ns=146833 pooled_delta_pct=-32.457`. Against the probe kept at release `1.1.106`, the parser of RGX's pin (one run of the same instrument, the two base sweeps 0.114 % apart): `pooled_delta_pct = +18.611`, 118 verdicts differing between the two; in instructions per parse +15.0 % and +20.6 % on the oracle's two lists, where `1.1.116` reads -1.0 % and -0.6 % against that probe. The ledger's row `REGEX-0160` carries both.
- **What is left, attributed** (the cut-down probe of candidate ten against `1.1.116`; a sampled profile of each
  optimized probe on one list, six seconds, the shares scaled to that list's instructions; a scratch tool,
  `rust/target/routed_in_5/g18/prof_cmp.py`, so these are shares of a sample and not counts).
  - *The oracle's patterns without a backslash, +9,063 instructions a parse.* About 31 % is the cost of asking: the
    semantic runtime +2,013 (`evaluate_predicate` +875, `SemanticScopeKind::parse` +329, `trim_matches` +264), the
    rule wrapper (`with_semantic_runtime_rule_transaction`) +439, the two rules that ask whether the option `x` is in force, `xmode_push` and `xmode_pop`,
    +370. About 23 % is the alternative's new shape (`cascade_match_alternative` +992,
    `cascade_build_alternative` +482, `top_concatenation` +650). The rest is the arena, the allocator and copies,
    spread over the parse.
  - *Six groups, `(a)(b)(c)(d)(e)(f)`, +14,786.* About 37 % asking (`evaluate_predicate` 1,909, the rule wrapper
    +1,138, `SemanticScopeKind::parse` 927, `trim_matches` 545, `xmode_push` and `xmode_pop` 450 each), about 33 %
    the alternative's shape (`cascade_match_alternative` +1,931, `cascade_build_alternative` +1,528,
    `top_concatenation` 832 and 586), about 7 % the ignored text (`cascade_match_ignored`, `ignored_run`).
  - *Rule entries* (the debug probes of `1.1.116` and of candidate ten): `a` 10 against 9; `(a)` 20 against 23
    (new on its path: `xmode_push`, `xmode_pop`, `ignored_run`, `ignored`, `comment_group`, `top_concatenation`,
    `real_piece`, `real_inner_piece`); `[a-z]` 41 against 45 (the rules of the range's order); `a+` 13 against 14
    (`quant_base_judged`, `in_lookbehind_length`, `in_lookbehind`); `(?i)a` 33 against 50 (the option letters are
    read under lookaheads that record `x`). The release as first built entered 15 rules on `a`, 52 on `(a)` and
    104 on `[a-z]`.
  - *What that says.* What the grammar could spare a pattern that does not use the release's new readings, it now
    spares. What is left is paid where the release must ask: whether the option `x` is in force at a group's two
    ends, whether ignored text stands before a piece, whether a range is in order, whether a quantifier stands in a
    lookbehind. Each question is a rule with a directive, and a rule with a directive is entered through a
    transaction wrapper (`ENGINE-UNIVERSAL-SERVICES.136`, open since 2026-11-30 on exactly this). Read in the code
    after the profile: a rule refused by its pre-phase question makes no transaction (the wrapper asks first), so
    what an ask pays is the decoding of the question and the entry around it. The decoding needs no emission
    change: at every evaluation `evaluate_predicate` trims the predicate's name (`trim_matches`), matches it as
    text against the builtins' names, and the arm `"current_scope_is"`, which `xmode_push` and `xmode_pop` ask,
    builds its scope kind from the argument's text (`predicate.args.first().and_then(SemanticScopeKind::parse)`,
    two allocations). The entry (the rule's prologue, the wrapper's checkpoint before the question) is emitted
    code. Both are logged in that leaf with these figures; neither is built.
- **Through the public entry** (`pgen::embedding_api::parse_grammar_profile_named`, the checks after the parse
  included; two optimized cut-down probes, the sources of `1.1.116` against this tree with candidate ten's parser;
  spread 1.63 %): +12.7 % on the oracle's patterns without a backslash and +16.4 % on those with one. A consumer
  that calls the public entry pays the same instructions more over a larger base.
- **The gate's verdict, as it reads.** `REGEX-PERF-AB-ADJUDICATION: REFUSE cells=2309 flips=6 over_bound=2 inherited=1 cand_max_other_ns=146500 pooled_delta_pct=+22.916`. Refused for: the pooled geomean moves by +22.92 %, more than the declared ceiling +1.00 %; line 725 crosses the settled bound: 373625 ns on the base, 452667 ns on the candidate. The release's own gate (+1.0 % on the timed geomean
  unless a release declares another ceiling and says why) is not met and no ceiling is declared here. The record
  before this one stays OPEN with what is left, its owner, and the decision on the push with its reasons. The
  released-parser ledger states the refusal since this slice (`REGEX-0160`, `Fix In Progress`).
- **Findings, each with what was done.**
  1. *A repetition of more than 10,000 items was refused by regex release `1.1.106` as built at RGX's pin, and the
     ledger never said so for regex* (RGX's question, answered at 00:19 UTC on 2026-12-15: is the cap part of the
     contract?). It is not. It was the engine's loop bound, repaired on 2026-08-28 (`a523b5273`, `ENGINE-UNIVERSAL-SERVICES.66`)
     and recorded then for SystemVerilog (`SV-0073`) and VHDL (`VHDL-0005`) only, though both builds carry the
     number `1.1.106`. Done: ledger `REGEX-0159`, `Released`; the lock test
     `regex_a_repetition_longer_than_ten_thousand_items_parses` (seven shapes of 10,001 items and one of 30,000);
     RGX is told not to document a limit.
  2. *An empty first alternative had no lock.* The patterns the engine's defect refused (the empty pattern, `|a`,
     `(|)`, `(?:|a)`, `(?<n>|a)`, …) were read right by every release and held by no test of their own. Done: the
     lock test `regex_an_empty_first_alternative_parses`, fifteen patterns, each accepted by the probes of
     `1.1.116` and of the release, by this build and by PCRE2 10.47, twelve of them refused by candidate eight.
  3. *A declared witness that is no longer needed is removed, and the dual-run ceiling comes down.* The release
     declared a text for `raw_control_char` because the generator writes nothing for a lookahead. The rule lists
     its characters now, and the certificate reads it from generated samples in each of the nine runs. Its
     declaration is gone (25 in the file where the release has 25 and candidate eleven had 26: `lookbehind_left`
     has one, the next finding). The dual-run envelope reads 57 where it read 59 (`@witness` rows 12 to 10); the
     ceiling is LOWERED to 57 in `ebnf_frontend_dual_run_diff_gate.sh`. A first placement of the new rule
     `modifier_spec_ahead`, which has no return annotation, right before a directive group read 61 and was moved:
     the second front end binds a directive line to the tail of a rule that ends without an annotation
     (`LANG-CAPABILITY-AUDIT.10.14`, open, not repaired here).
  4. *The new rule `lookbehind_left` is committed by no generated sample.* Read on the stored samples of ten seeds
     of 4,000: at the generator's default depth the body of every group it writes is empty or holds bars alone
     (16,239 of 16,239 bodies of eight kinds of group; the same on the release's stored samples for its 629
     lookbehinds), so no sample holds a lookahead inside a lookbehind. The rule carries a declared witness,
     `(?<=(?=a)b)`. The depth is `STIMULI-SIGNOFF.15`'s, where this reading is added; no new leaf.
  5. *Three figures in the candidate's own comments could not be stood behind and were taken out before the commit*
     (two were read between builds that differ by two changes, one on a build by the generator before
     `BOUNDED-QUANT.2`). The comments keep the mechanisms; this record keeps the measurements, each with the probes
     it was read on.
  6. *Twenty-eight hand-written excerpts of rewritten rules in the regex book are left as they are.* They are
     shortened forms for a reader, most of them in the release-by-release index, and none names a rule that is
     gone. The passages that state the rules this slice reshapes (`alternative`, `concatenation`, the entry
     chain, `scan_substring_group`) are rewritten on two pages; the derived Grammar Reference carries every rule exactly
     (`check_parser_book_lockstep.sh`, 541 rules). Owner of the hand-written quotes, unchanged:
     `PARSER-BOOK-LOCKSTEP`.
  7. *The release's speed had no row in the released-parser ledger.* A release that is slower than the one before
     it is a defect of a released parser, and the ledger is where a consumer reads a release's state. RGX asked
     for it as its one condition on the push. Done: ledger `REGEX-0160`, `Fix In Progress`, with the reproducer on
     the kept probes, the adjudicator's line, the figures against `1.1.116` and against the probe kept at RGX's
     pin, and the owner of what is left.
  8. *Two sentences I sent RGX were wrong, and both are corrected with RGX.* I called the bound of 425,000 ns
     "your settled bound": it is in no RGX file, it is PGEN's guardrail (decision
     `docs/decisions/project_rgx_0078_sub_1us_closure_target.md`, the amendment of 2026-07-20). I wrote that the
     push "publishes `1.1.107` to `1.1.117`": `origin/main` holds release `1.1.116` since 2026-12-08, so the push
     publishes `1.1.117` and the engine and maintenance commits around it. The second came from a summary of my
     own session, not from `git`: before a sentence says what a push publishes, read the contract at
     `origin/main` (`git show origin/main:docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md`).
  9. *The sample generator writes a counted quantifier's range with its bounds out of order, and a record of this
     tree said it does not.* This slice's battery: the stimuli gate inside the formal closure gate, which passes,
     counts one generated sample that the parser refuses in 7,850 (`regex_stimuli_parseability_parser_rejections_total: 1`,
     acceptance 99.99 %), where the twelfth slice's battery read 0. The sample holds `(?!|||){65531, 0 }` (with
     blanks and tabs inside the braces). The parser is right and nothing moved: PCRE2 10.47 refuses the sample with
     its error 104 (numbers out of order in a quantifier), the kept probes of `1.1.116`, of the release and of this
     build refuse it alike, and the three accept the same piece with the two numbers exchanged. The generator is not: asked
     for the rule itself (`ast_pipeline GRAMMAR --generate-stimuli --count 2000 --seed 0 --entry-rule
     counted_quantifier_range`), the generators of `1.1.116`, of the release and of this build write 866 ranges of
     2,000 with the first number above the second, the three outputs byte-identical. It draws the two numbers one
     after the other and does not read the rule's `value_compare` predicate. So the defect is not this slice's and
     not the release's: it is as old as the predicate (leaf `.4.3`), whose record read 3,000 plain samples, found 11
     ranges, all in order, and concluded that no generation-side companion was needed. Plain generation rarely
     reaches the rule (no range of two numbers in 20,000 plain samples at each of two seeds, on the release's
     generator and on this one); the gate's gap-priority stage steers to it, and what it draws there is in order
     or not by chance.
     Done: the record of `.4.3` carries a dated correction; the capability is added to the owner of the same
     need for class ranges, `STIMULI-SIGNOFF.16` (the generator orders two values it draws). Not done in this
     slice, because it moves the grammar's directives after the candidate was frozen and proven: the interim gate
     that the class ranges already have (a generation-side predicate on the rule and a declared witness). It is
     the first item of the next regex slice.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — `python3 docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py OUT
    preserved_probes/regex_perf_probe_r1116_07c20d0b preserved_probes/regex_perf_probe_r1117_2f559156`: +104.5 %
    and +89.3 % instructions per parse on the oracle's two populations (the record before this one has the table,
    the timed A/B and the adjudicator's refusal).
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `grammars/regex.ebnf`, the rules named in *What each change is*.
    WHY, each shown with a toolbox instrument and then on a built probe, not by reading the grammar: the dispatch
    census (`ast_pipeline GRAMMAR --report-fusibility-census --fusibility-census-json OUT`) for the ten rules that
    `raw_control_char` cost their first-byte dispatch; rule entry counts
    (`parseability_probe --parse regex FILE --dump-rule-entry-counts-json OUT`) for what is entered again at each
    letter, class item and group; a sampled profile of the optimized probe for the memo row of `pattern` and for
    the cost of asking; and one candidate per cause, each counted against the candidate before it (the table).
    The engine's part of the cause is named, measured and not repaired here (`ENGINE-UNIVERSAL-SERVICES.136`).
  - [x] **ADDRESSED (verified)** — the three whole-crate optimized probes read in one run of `instructions.py`: +16.2 % and +21.3 % instructions per parse against `1.1.116` where the release as kept reads +104.5 % and +89.4 %; a letter +2.4 % where it read +27.7 %, a group `(a)` +12.8 % (+53.3 %), a class `[a-z]` +16.1 % (+145.1 %); timed, `pooled_delta_pct = +22.916` where it read +81.156. This is the grammar's part. The release's gate is NOT met by this slice: the adjudicator refuses (above), and the record before this one stays open for the engine's part.
  - [x] **NO REGRESSION** — on the whole-crate debug probe of this build: the verdict table of 6,638 texts under both profiles is byte-identical to the release's, and so are `verdicts_that_move.tsv` (352 lines) and `trees_that_move.jsonl` (490 lines); the oracle's 2,309 cells, verdict and tree, are byte-identical under both profiles (1,824 and 1,949 accepted). Certificate, 9 runs: `UNKNOWN=0 fully_certified=true` and `sample_parse_failures=0` (spf=0) in each, every declaration held (24 by default, 25 under `relaxed`); six stress runs of 1,500 samples with no refused sample; the negative control names both false declarations; sample parity `defects=0 unjoinable=0`. The whole-crate generator re-emits the parser byte-identically (the fixpoint). Battery on the whole crate: library suite `1522 passed; 0 failed; 38 ignored`, each of the seven regex lock tests ran once; oracle gate `2309/2253/56/0` as before (`REGEX-ORACLE-DIVERGENCES: OK rows=56 false_accept=56 false_reject=0 defect=56 decided_divergence=0`); the shape gate, the integration-contract gate, the equivalence gate, the family-status gate and the book gate passed; the duality hunt, nine lanes, rejected 0 with no signature; the formal closure gate passed; the dual-run envelope reads 57 at its new ceiling of 57; the contract's samples `success=92 failure=26 not_as_declared=0`; reproducibility 11 of 11 byte-identical after its rebaseline (the regex row alone moved: its parser's sha256 and its input's); `clippy_on_rust_change` completed; the `ast_pipeline` binary's tests `45 passed; 0 failed`. No engine byte moved in this commit. One count moved the wrong way, and it is not this slice's doing: the stimuli gate inside the closure gate and the family-status gate counts 1 generated sample that the parser refuses in 7,850, where the twelfth slice's battery read 0, so the family-status gate lists it as an unmet criterion of the family, which stays `In Progress`. The parser refuses that sample rightly, as `1.1.116` and the release do; the generator's defect behind it is finding 9, measured the same on the generators of `1.1.116`, of the release and of this build. Read after the battery, on its own line, because the last full mirror's record owed it to this release's chain (`CI-PARITY-GATE-ROT.125`, run 16, whose copy of the exit gate's log stopped before it): `make -C rust regex_parser_family_status_contract_gate` prints `✅ Regex parser-family status contract gate passed.` (631 s, `peak_tree_rss` 10,915 MB).
  - [x] **LOCKSTEP** — the grammar; the regex contract (a second maintenance update, the proof state, the figures
    that moved); the regex book (the changelog, the top-level rules and the groups page); the platform book (the
    certificate's declared witnesses, the parser families, the certification status page, re-derived); the shape
    manifest; the dual-run ceiling and its comment; the ledger (`REGEX-0159`, `REGEX-0160`); `ENGINE-UNIVERSAL-SERVICES.136`,
    `STIMULI-SIGNOFF.15`; `CHANGES.md`, `docs/TASK_TREE.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — the grammar alone, with forms and directives that exist. No engine byte, no
    generator byte, no family component, no fast path for one grammar. What the grammar's shape cannot take out is
    routed to a neutral engine service that every grammar with a directive would gain from (`.136`).
- **Left open in part 3.** The speed of the release (the record before this one, OPEN: the engine's part). As after
  the twelfth slice: 56 rows of the oracle; ledger `REGEX-0125`, `REGEX-0133`, `REGEX-0136`, `REGEX-0129`,
  `REGEX-0143`, `REGEX-0151`, `REGEX-0152`, the second part of `REGEX-0153`, `REGEX-0157` and `REGEX-0158`; new
  in this slice, `REGEX-0160` (the release's speed, `Fix In Progress`) and the generator's defect of finding 9. The
  regex family stays `In Progress`. Next, in this order: the full CI mirror on this commit and the one push agreed with RGX; the interim generation gate on `counted_quantifier_range` (finding 9), first item of the next regex slice; `ENGINE-UNIVERSAL-SERVICES.136`, the entry of a rule that asks, its runtime-only part first; `REGEX-0157` and `REGEX-0158`.

#### `ROUTED-IN-5`, part 3, read ahead of the fourteenth slice (2026-12-15, `PGEN-REGEX-PCRE2-0086`; documents only, nothing applied to the grammar or to the engine)

Read while mirror run 17 replayed on `84e1d7216` (05:05 to 05:32 UTC; that run was stopped by its memory guard,
`CI-PARITY-GATE-ROT.130`). No tracked file of a parser moved. The scratch directory is
`rust/target/routed_in_5/g19/`; its `README.txt` holds the readings as they were taken.

- **The order of the next slices, decided.** (1) The interim generation gate on `counted_quantifier_range` (finding
  9 of the thirteenth slice; `STIMULI-SIGNOFF.16`). (2) `ENGINE-UNIVERSAL-SERVICES.136`, the part that changes the
  runtime library alone. (3) `REGEX-0157`, then `REGEX-0158` with `ENGINE-UNIVERSAL-SERVICES.147`. (4) `REGEX-0143`.
  Then part 3's 56 oracle rows. All of it after the push of `1.1.117`.
- **(1) read by hand on a candidate grammar**, with the kept generator `g5/bin/ast_pipeline_r117s` (sha256
  `85872619a213e085…`). The candidate is the tree's grammar plus two lines above the rule's `@predicate`: a declared
  witness, `a{2,3}`, and a generation gate on a fact that nothing emits.
  - The emitted parser is byte-identical to the tree's (`1b14f7ae577ff485…`, 77,457,517 bytes).
  - Asked for the rule itself (`--entry-rule counted_quantifier_range --count 2000 --seed 0`), the tree's grammar
    writes 2,000 samples; the candidate stops with `fact_count_at_least predicate unsatisfiable (zero source facts)`.
  - The stimuli gate's four stages, by hand at the gate's seed and its 10,000 target attempts. The tree's grammar:
    12 + 13 + 7,824 + 1 = 7,850 attempts, 1 refused (the sample the battery read), 46 final targets, which are the
    gate's own figures. The candidate: 12 + 12 + 7,778 + 1 = 7,803 attempts, 0 refused, 49 final targets. The three
    new targets are the rule itself, never hit, and branch 0 of `counted_quantifier_body` and of
    `counted_quantifier_body_judged`. No gate bounds the count of final targets beyond its accounting.
  - The certificate: 9 of 9 fully certified, `spf=0`, declared 25 and held 25 under the default profile and under
    `pcre2`, 26 of 26 under `relaxed` (24 of 24 on the tree's grammar). Two negative controls: a false declaration,
    `a{3,2}`, is refused and the rule reads UNKNOWN; the gate without a declaration leaves the rule UNKNOWN.
  - The dual-run envelope reads 57 for both, so its ceiling stays.
  - Owed when it is applied: the tracked edit, the family status gate (its criterion on refused samples back to
    met), the books.
- **The three open rows, replayed on the committed build** (`g5/bin/parseability_probe_r117s`) **and on `pcre2test`
  10.47.** `REGEX-0143`: the seven spellings are accepted under both profiles and PCRE2 refuses each (error 125); the
  three bounded controls are accepted by both. `REGEX-0157`: its two forms read as the row says. `REGEX-0158`: eight
  forms refused that PCRE2 compiles, six accepted that PCRE2 refuses (error 108). Each row stands as written.
- **`REGEX-0143`, RGX's answer.** In the ledger row. The narrowing is made under the default profile and `relaxed` is
  unchanged; the release note will say that RGX's adoption waits on the director's ruling on RGX's own leaf.
- **`REGEX-0157`, the lists do not choose between the two forms of repair.** In the ledger row: one text of 6,638 and
  no oracle cell tells them apart.
- **`ENGINE-UNIVERSAL-SERVICES.147` and `.136`.** The reading on PCRE2 (95 of 95 printable characters) and the
  drafted, unbuilt runtime patch are recorded in that tree.

#### `ROUTED-IN-5`, part 3, read ahead of the fourteenth slice, second note (2026-12-15, `PGEN-REGEX-PCRE2-0088`; documents only, nothing applied to the grammar or to the engine)

Read beside mirror run 18 (started 07:10 UTC on `afbe37500`), between 07:19 and 07:53 UTC. The scratch directory
is `rust/target/routed_in_5/g20/`; the reader is the interpreter of the kept generator
`g5/bin/ast_pipeline_r117s`, and the reference is the pinned `pcre2test` 10.47.

- **`REGEX-0143`: the repair is designed and read on a candidate, `g20/apply_0143.py` (grammar only).** Each of
  the seven openings emits the fact `regex_lookbehind` as `(?<=` does: `non_atomic_lookbehind_pos_open`,
  `alpha_lookbehind_open`, and the conditional's alphabetic assertion through `cond_lb_open`. `relaxed` keeps the
  reading of `1.1.117` as the second alternative of an `ordered` choice, opened by a rule tagged for `relaxed`
  alone that reads a character of the opening and references nothing (`non_atomic_lookbehind_pos_open_kept`,
  `alpha_lookbehind_colon_kept`, `cond_alpha_lb_colon_kept`). Four rules are new, three are rewritten.
  - *Verdicts, 93 forms asked of PCRE2.* Default profile: 29 move to refused and 4 to accepted, each to PCRE2's
    verdict; the candidate differs from PCRE2 on 14 forms where the tree's grammar differs on 47, and the 14 are
    of two families owned elsewhere (`\X`, and a call of a group without a bound, in a lookbehind of any spelling:
    the oracle's class `lookbehind_length`). `relaxed`: 4 move to accepted, none to refused. No tree differs on a
    form both grammars accept (`tree_differs=0` under each profile).
  - *The population.* PCRE2's thirty inputs hold 14 distinct patterns with one of the seven spellings; PCRE2
    compiles the 14, and both grammars accept the 14 under both profiles. No cell of the thirty inputs moves.
  - *The emitted parser.* 77,984,997 bytes where the tree's is 77,457,517; 554 rule functions where 550.
  - *Two candidates before it, and what each taught.* The first put one rule tagged for the default profile after
    the openings: under `relaxed` a `DEFINE` group in such a lookbehind then stayed refused while the default
    profile accepted it, which is `relaxed` narrower than the default profile, the defect of `REGEX-0157`. The
    second gave `relaxed` both readings but ended the conditional's judged reading too early: an ordered choice
    took the judged body up to the quantifier and the `)` then failed outside the rule; the judged alternative
    now ends with `&")"`.
  - *Not read, because it needs a build.* The certificate (it reads a declared witness with the built parser, so
    each new rule reads UNKNOWN on a kept binary; knowledge card
    `a-candidate-grammar-is-read-without-a-build-except-where-a-check-reads-the-built-parser`), the stimuli gate,
    the speed, the lock tests.
- **Two more consequences of `REGEX-0143`'s cause, found by the first candidate and logged in its ledger row.**
  The conditional's alphabetic assertion accepts an unbounded body, four forms; and a `DEFINE` group in the length
  of one of the seven spellings is not skipped, four forms refused that PCRE2 compiles, in every kept release
  from `1.1.113` to `1.1.117`. The contract's snapshot and the regex book's page list them with the way around.
- **`REGEX-0157`: the open question is decided, the whole pattern.** The reasons and the service are the engine
  leaf's, `ENGINE-UNIVERSAL-SERVICES.149`, opened by this commit. It needs a compile; not started.
- **A gap of the generator, recorded in `STIMULI-SIGNOFF`, leaf `.15`.** Asked for a lookbehind rule itself, the
  generator writes a quantifier without a bound in its body (142 of 267 distinct samples of `lookbehind_pos` on
  the tree's grammar) and `\K` in a lookaround; the gate does not see it at its depth.
- **The order of the next slices, restated.** One regex release after the push: the interim generation gate on
  `counted_quantifier_range`; `ENGINE-UNIVERSAL-SERVICES.136`, runtime part; `.149` with `REGEX-0157`; `.147` with
  `REGEX-0158`; `REGEX-0143` by this candidate. Then part 3's 56 oracle rows.

#### `ROUTED-IN-5`, part 3, read ahead of the fourteenth slice, third note (2026-12-15, `PGEN-REGEX-PCRE2-0089`; documents only, nothing applied to the grammar or to the engine)

Read beside mirror run 18, between 08:00 and 08:30 UTC, in `rust/target/routed_in_5/g20/`. Nothing was compiled
and no tracked source was edited.

- **`ENGINE-UNIVERSAL-SERVICES.149` designed from the sources and drafted.** `engine149_draft.py`, 24 anchored
  edits in nine engine files, anchors checked (24 of 24), never compiled. The second reading cannot be in the
  parser's entry (a parser runs one whole parse, `.126`); it is given where a parser is built, in three places,
  one of which the leaf did not name: the scratch probe of the parse harness, which the combinator suite reads a
  generated parser through. The map rides in the compiled annotations, so no uniform emitted surface grows. The
  three open points are decided in the leaf.
- **`REGEX-0158`, the grammar's half.** `apply_0158.py`, third version: under `relaxed` a range that starts with
  `\c` and one of the 37 characters is not ordered. Read with the interpreter of the kept generator (today's
  decoder): default profile, 0 verdicts and 0 trees move on 66 forms and on 300 of the 307 class-range patterns
  of the thirty inputs; `relaxed`, 10 of the 66 to accepted and none of the 300. The first version moved 14
  verdicts under the default profile (a rule gated to `relaxed` under a negative lookahead is read under `pcre2`
  too, `ENGINE-UNIVERSAL-SERVICES.46` (c)); the second exempted both ends and was wider than needed. The counts
  that choose the start alone, and two more forms of the defect, are in the ledger row and in `.147`.
- **A stale knowledge card corrected.** `a-profile-gate-inverts-every-negative-lookahead-on-the-gated-rule`
  described the engine before `.46` as current. It now states what the engine does, measured on three five-rule
  grammars, and how a check is switched per profile under a negative lookahead.
- **The published PCRE2 answers of the second note re-asked.** `pcre2test` skips the lines that follow a failed
  pattern up to a blank line; six patterns asked on six lines today gave one verdict and five silences. The 93
  forms of the second note were asked again, one process per form: 55 refused with the same codes, 38 compile,
  as recorded.
- **RGX, by message.** On its pin `1.1.106` the two lists of `REGEX-0143` read as on `1.1.113` to `1.1.117`. The
  decision of `REGEX-0157` raises no objection: RGX reads no tree of `relaxed`.
- **The order of the next slices is unchanged.** `.147` now has both halves designed; the decoder's half needs
  the compile.

#### `ROUTED-IN-5`, part 3, read ahead of the fourteenth slice, fourth note (2026-12-15, `PGEN-REGEX-PCRE2-0090`; documents only, nothing applied to the grammar or to the engine)

Three facts read at 08:36 to 08:39 UTC, after the third note's commit and beside mirror run 18, in
`rust/target/routed_in_5/g20/`. Nothing was compiled and no tracked source was edited.

- **The draft of `ENGINE-UNIVERSAL-SERVICES.149` parses.** `engine149_draft.py` was applied to scratch copies of the
  nine engine files (`e149/`). `rustfmt --edition 2024`, the crate's edition, parses each of the nine with no syntax
  error. No type is checked: nothing was compiled.
- **The three grammar edits of the next release compose.** `all/regex.ebnf` is the interim generation gate
  (`g19/candy.ebnf`) with `apply_0143.py` and `apply_0158.py`: no anchor collides, and 72 lines differ from the tree's
  grammar. Read with the kept interpreter on the 159 forms of the second and third notes (93 and 66): under the
  default profile 33 verdicts move (accepted 110 to 85, the 29 to refused and the 4 to accepted of `REGEX-0143`) and
  no tree; under `relaxed` 14 move (accepted 113 to 127, 4 of `REGEX-0143` and 10 of `REGEX-0158`) and no tree. The
  sum of the parts.
- **A consequence of `.149` to measure when it is built** is recorded in that leaf (its point 5): under `relaxed` the
  stimuli gate and the certificate will read a sample through both readings.

#### `ROUTED-IN-5`, part 3, read ahead of the fourteenth slice, fifth note (2026-12-15, `PGEN-REGEX-PCRE2-0092`; documents only, nothing applied to the grammar or to the engine)

The repair of ledger `REGEX-0162` and of the open part of `REGEX-0129`, designed and read on a candidate grammar.
Scratch `rust/target/routed_in_5/g20/`: `apply_0162d.py` (the proposed shape: 8 anchored edits, 68 differing lines, 20
rules added), `apply_0162.py` and `apply_0162c.py` (the two shapes before it), `fn_diff.py`, `cand_vs_pcre2.py`,
`interp_cmp2.py`. Read between 12:06 and 13:07 UTC beside mirror run 18, with the kept generator of release `1.1.117`:
its interpreter, its census, a scratch generation. Nothing was compiled.

- **What is repaired.** Under the default profile the braced forms `\x{…}` and `\o{…}` hold a value of at most 32 bits
  (`REGEX-0129`: no PCRE2 library compiles a wider one), and a Unicode scalar value where a start option of the
  pattern states UTF (`REGEX-0162`).
- **The form.** A start option that states UTF records a fact, `regex_utf`, from the rule that records a newline
  convention: one more alternative of that rule's ordered choice, no rule level added. The braced forms leave
  `hex_escape` and `octal_escape` and become rules of their own, `hex_escape_braced` and `octal_escape_braced`, read
  by the four rules that read the two escapes. The value is an ordered choice of three: a scalar value by its form,
  which asks nothing (`codepoint_scalar`, the form `\N{U+…}` reads, and a new `scalar_oct`: at most 4177777, the
  surrogates 154000 to 157777 left out by positive forms); or, under the default profile and where no fact says UTF, a
  value of at most 32 bits by its form; or, under `relaxed`, any run of digits, as before. A scalar value never asks;
  a wider one asks one question.
- **Why that form: read in the generated parser before any build.** `REGEX-0129`'s record says what a strict form
  inside the two rules costs: they lose their encodable form, and the rules that read them lose two encodable
  alternatives of four. The census of the proposed shape (`--report-fusibility-census`): `hex_escape` and
  `octal_escape` are not among the rules named non-encodable; the four rules that read them keep their dispatch on two
  bytes (`escape_unit(8,w6)` to `escape_unit(10,w5)`, `class_escape_unit(7,w5)` to `(9,w5)`,
  `class_range_escape_unit(6,w3)` to `(8,w3)`, `class_range_decodable_escape(5,w5)` to `(7,w7)`); the two braced rules
  are non-encodable, as `codepoint_escape` is beside them. A scratch generation (no cargo, 23 to 28 s, 1.1 GB)
  compared with the tree's function by function (`fn_diff.py`): 21 functions change, 54 are new, 1,569 are the same.
  The 21 are the three emitted forms of the two escapes and of the four rules that read them,
  `parse_newline_option_mark`, the table of rule names in `parse_from`, and the table of annotations.
- **The first shape, and what it moved.** The mark was an optional element of `directive_option_named`, and the forms
  read `octal_digit` and `hex_digit`. 34 functions changed, among them `parse_entry_concatenation` (16,791 bytes to
  50,155) and `parse_entry_alternative` (30,949 to 71,455), which every pattern enters: the start option's rules were
  inlined there and no longer in `parse_start_option_piece` (124,685 to 27,115). And
  `parse_octal_escape_short_payload` (205,789 to 10,834) called `octal_digit` three times where it read it inline. The
  cause of the second, read in the generator (`fusibility_census.rs`, `INLINE_DUPLICATION_CAP`): a rule is inlined at
  its call sites while its weight times its references is at most 192. `octal_digit` has 8 references in the tree's
  grammar and had 56 in that shape, so it was inlined nowhere. The proposed shape gives the forms digit rules of their
  own (`form_oct`, `form_hex`; `octal_digit` keeps 8 references and `hex_digit` 21) and puts the mark in an existing
  choice. Whether the first shape is slower was not measured: nothing was built.
- **Verdicts** (the interpreter of the kept generator; each PCRE2 verdict is eight readings, the pinned 10.47 and the
  host's 10.48 in three widths, with and without `utf`). On 116 forms: the tree's grammar agrees with "a library
  compiles it" on 63 and accepts 53 that none compiles (the released parser 50, its check after the parse refusing
  some in a class); the candidate agrees on 116, and refuses none that a library compiles. `relaxed`: no verdict
  moves. No tree moves on a form both grammars read. On 74 edge forms of the two escapes and of the start options
  (`\x`, `\x{`, `\o8`, a blank inside the braces, a class, a range, an extended class, a quote, two start options):
  one verdict moves under the default profile, `(*UTF)(*UTF)\x{d800}`, none under `relaxed`, no tree. On the 2,411
  distinct texts of the thirty test inputs, alone and with their modifiers inline, that hold `x{`, `o{` or `(*UTF`: 13
  move to refused under the default profile, the 3 texts of `REGEX-0129`'s open part and the 10 of `REGEX-0162` (its
  15 patterns), each refused by the eight readings; none under `relaxed`; no tree.
- **The generator.** Under the default profile the wide value is closed to it by a generation-side gate (a fact of a
  kind nothing emits), and the rule carries a declared witness, `\x{110000}`. The reason: a `@gen_predicate` knows
  `has_fact` and `fact_count_at_least` and no question "no fact of this kind", so the generator cannot be told "only
  where it wrote no UTF option"; left open, it would write `(*UTF)` before a wide value and the parser would rightly
  refuse the sample. 400 samples of each braced rule asked from the rule itself, under both profiles: none refused.
  `escape_unit` and `class_escape_unit`: 1 and 3 refused, where the tree's grammar gives 1 and 4 at the same seed, the
  known lookahead class and none from a new rule. `--lint-grammar`: rc 0, with the notes of the tree's grammar.
- **It composes** with the three other grammar edits of the next release (`all4/regex.ebnf`, 140 differing lines
  against the tree, no anchor collides): on the 349 forms of the notes the fourth edit moves the 54 verdicts it moves
  alone under the default profile, none under `relaxed`, and no tree.
- **Decided** (mine; the director can overrule). (1) `relaxed` keeps reading any run of digits: the repair is the
  default profile's, and the contract says so before it ships. (2) The repair joins the next regex release as its last
  item, built after the others so that its price is read alone: instructions per parse on the oracle's two lists with
  and without it. If a text that holds no braced escape pays for it, it stays out of that release. ➕ WITHDRAWN the
  same day (`PGEN-REGEX-PCRE2-0094`), on the director's instruction of 2026-12-15, functionality first and speed
  second (`docs/decisions/feedback_correctness_before_speed.md`): the repair joins the next release whatever it
  costs a parse; the cost is read once, written in the release's record, and decides nothing. (3) The 32-bit
  bound of `REGEX-0129` no longer waits for `ENGINE-UNIVERSAL-SERVICES.136`: that leaf says so.
- **Not done.** No build: no instruction count, no time, no certificate, no read of the bank on a built probe (the
  interpreter has no first-byte guard). The oracle's rows, the lock tests and the contract's section are the slice's,
  and so is the count of gated rules in `STIMULI-SIGNOFF.16`, which holds from today what the generator lacks for this
  one.

#### `ROUTED-IN-5`, part 3, read ahead of the fourteenth slice, sixth note (2026-12-15, `PGEN-REGEX-PCRE2-0095`; documents only, nothing applied to the grammar or to the engine)

Read after the push of `1.1.117`, with the interpreter of the kept generator on scratch grammars under
`rust/target/routed_in_5/g20/` (`apply_0115.py`, `c115/`, `all6/`). No build, no tracked file of a parser.

- **The next release's list, decided again** after the director's instruction of 2026-12-15 (functionality first,
  speed second; `docs/decisions/feedback_correctness_before_speed.md`). One release, in this order: (1) the interim
  generation gate on `counted_quantifier_range`; (2) `ENGINE-UNIVERSAL-SERVICES.149` with `REGEX-0157`; (3)
  `ENGINE-UNIVERSAL-SERVICES.147` with `REGEX-0158`; (4) `REGEX-0143`; (5) `REGEX-0162` with the open part of
  `REGEX-0129`; (6) a reference by number to a group that does not exist, this note. **The runtime part of
  `ENGINE-UNIVERSAL-SERVICES.136` leaves the list**: it repairs a cost and no reading, and it waits for the task-tree
  that speed will be given. Decided by the agent; the director can overrule it.
- **Why (6) can go now.** PCRE2 refuses a reference to a group the pattern does not hold (error 115); 30 of the
  oracle's 56 open rows are of it. The question was built once, on 2026-11-30 (`PGEN-REGEX-PCRE2-0060`), exact and
  certified, and set aside for its cost alone, 400 to 750 ns per reference; `ENGINE-UNIVERSAL-SERVICES.135` was opened
  to make it cheap. No functional repair waits for its cost any more.
- **The candidate, parser side.** Under the default profile three rules ask the count of groups, with the predicate
  the grammar already uses for `\NN`, `fact_count_at_least(regex_capture_group, N)`: `numeric_backreference_single`
  (`\1` to `\9`) and a new `group_number_existing` (a number without a sign, wherever `group_ref` and
  `group_ref_or_whole` read one: `\g{N}`, `\gN`, `\g<N>`, `\g'N'`, `(?N)`, `(?(N)…)`, `(*scs:(N)…)`) ask it at the end
  of the parse (`phase: final`), since a reference may stand before its group; `group_number_back` (`-N`) asks it
  where it stands (`phase: post`), since it counts the groups opened before it. `relaxed` reads three twins that ask
  nothing (`numeric_backreference_single_any`, `group_number_any`, `group_number_back_any`) and keeps every tree.
- **Read beside eight PCRE2 readings** (the pinned 10.47 and the host's 10.48 in 8, 16 and 32 bits, each with and
  without UTF). Of the oracle's 56 open rows, **24 close**, all of error 115, and the six others of that error stay
  (lines 2161, 2447, 2607, 4615, 5394, 8061); `relaxed` moves none; no tree differs. Of the 357 texts of the tracked
  lists (`docs/tasks/artifacts/regex_pcre2_fidelity/group_references/`), 337 agree with PCRE2 where 300 did, and none
  is refused that a library compiles; under `relaxed` 245 agree before and after. A list of 107 forms written to catch
  a wrong refusal (a group inside a lookaround, an atomic group, a `DEFINE` group, a condition, a branch reset, a
  named group asked by number, a reference inside its own group, before its group, in a class, after a quote;
  `forms_115_tricky.txt`): 105 agree where 70 did, none refused that a library compiles. Of the 814 texts of PCRE2's
  thirty test inputs that hold a back reference, an octal escape or a numbered group form, **29 change to refused, and
  all eight readings refuse each of the 29** (28 with error 115 in all eight; one with error 134 in the two 8-bit
  readings without UTF and 115 in the six others); no tree differs on the 814 in either profile, and `relaxed` moves
  no verdict.
- **What stays open, with `ENGINE-UNIVERSAL-SERVICES.135`.** Twenty of the 357 texts are still accepted where no
  library compiles: a reference ahead by `+N` (8, and 2 more in a list of returned groups, `(?1(1,+2))()` and
  `(a)(?1(+1))`), the shared numbers of a branch reset (4: `(?|(a)|(b))\2`), the option `n` (2: `(?n)(a)\1`), and
  `(?(R` digits `)` (4, which wait for `.139`). Each needs what that leaf describes: a count from a point on,
  alternatives that share their numbers, a region that suspends the count.
- **The generator, and what the first shape showed.** With the parser side alone, 3 of 1,928 distinct samples of whole
  patterns were refused at seed 0 (0 of 1,908 at seed 7; the tree's grammar: 0 of 1,924 and 0 of 1,915). WHY, read in
  the samples and in `stimuli_generator.rs`: (1) two of the three hold `\4` and `\1` in a pattern that holds no group,
  where the count prune keeps the generator from writing a back reference: it writes the digit for the rule of an
  OCTAL escape. Outside a class PCRE2 and the parser read a lone digit 1 to 7 as a back reference unless an 8 or a 9
  follows, so the tree's parser accepts that text as a reference to a group that is not there, and no gate has ever
  seen that the generator and the parser disagree on what the text is. (2) Once one group is written, the generator
  draws a reference's digit freely: the count prune of a `$ref` question only asks for one fact. The third sample
  holds `()\8363`, which is this, on the multi-digit rule: the tree's parser refuses it too (`STIMULI-SIGNOFF.16`).
  The candidate's generator side: (A) the number of each of the three rules is drawn from the groups already written,
  by the grammar's existing means (`@gen_predicate: fact_count_at_least(regex_capture_group, $text)`, a value draw in
  `1..=count`), placed on a rule whose whole text is the number (`backreference_digits_single`, a new
  `group_number_drawn`), because the draw replaces the rule's whole text and would drop a backslash or a minus sign;
  (B) `octal_escape_short_payload` is split into a run that starts with `0` or holds two digits or more, and
  `octal_escape_lone_digit`, which the generator does not write (the gate of kind `regex_gen_writes_lookahead_text`)
  and a declared witness certifies (`\48`). The parser reads the same texts with the same trees. **With it: 0 / 0 / 0
  refused of 1937, 1908 and 1890 distinct samples at seeds 0, 7 and 42 under the default profile, 0 of 1912 under
  `relaxed` at seed 0** (the tree's grammar at seed 42: 0 of 1917).
- **What it changes in the generated parser** (scratch generation, no cargo): `FN-DIFF: fns 1590 -> 1603; gone=4
  new=17 changed=17 same=1569`; the changed and new functions are those of the rules edited (`backreference`,
  `group_ref`, `group_ref_or_whole`, the three numbers, `octal_escape` and its payload), with `parse_from` and the
  annotations table. 78,418,672 bytes where the tree's parser has 77,457,517. `--lint-grammar`: rc 0, no line differs
  from the tree's grammar's.
- **It composes** with the four other grammar edits of the release (`all6/regex.ebnf`, 172 differing lines against the
  tree, no anchor collides): the 107 forms and the 357 texts read as with the candidate alone.
- **RGX was told before any build** (message of 2026-12-15, with the forms that become refused and those that stay
  accepted). Its answer: nothing in RGX relies on a reference to a missing group compiling; its own leaf `.9.18`
  records the same defect on its side for `(a)\2`; the PCRE2 corpus rows concerned are already expected errors in its
  harness. It keeps its own checks for the forms that stay open here.
- **Not done.** No build: no certificate, no read on a built probe, no instruction count. The oracle's table, the lock
  tests, the contract's section, the witness of each new rule and the relaxed opt-out rows are the slice's.

#### `ROUTED-IN-5`, part 3, fourteenth slice — regex release `1.1.118`, contract `1.1.121`: a reference by number names a group that exists, every spelling of a lookbehind is judged, a braced code point has a bound, a control escape has PCRE2's value, and `relaxed` includes the default profile (2026-12-15, `PGEN-REGEX-PCRE2-0096`)

Six items in one release, the list of the sixth note above. Each was designed and read on a scratch candidate before
the build; the notes above hold the designs.

- **What landed.** (1) The interim generation gate on `counted_quantifier_range`. (2) `ENGINE-UNIVERSAL-SERVICES.149`,
  `@profile_includes: { relaxed: pcre2 }`, with ledger `REGEX-0157`. (3) `ENGINE-UNIVERSAL-SERVICES.147`, the value of
  `\cX`, with `REGEX-0158`. (4) `REGEX-0143`: the seven other spellings of a lookbehind and the conditional's
  assertion. (5) `REGEX-0162` and the open part of `REGEX-0129`: the value of `\x{…}` and `\o{…}`. (6) PCRE2's error
  115 for a reference by number: no ledger entry covered it, `REGEX-0163` is opened and released in part.
- **The oracle.** `2309/2253/56/0` → `2309/2277/32/0`. 24 cells close, all of error 115; none opens; `relaxed` keeps the
  24 (opt-out cells 107 → 131). Left: references and names 13, lookbehind length 18, other 1.
- **Found while building, and repaired in the slice.**
  1. *The certificate read 6 rules `UNKNOWN` by default and 2 under `relaxed` on the first build.* The generator lost
     nothing: the rules are new or closed to it. Five declared witnesses were added.
  2. *The dual run read 63 divergences against the ceiling of 57.* The older front end binds a directive that follows a
     rule without a return annotation to that rule (`LANG-CAPABILITY-AUDIT.10.14`). Two rule groups moved to stand
     after a rule with an annotation: 57 again; the ceiling did not move.
  3. *The validator's walk for a class escape wider than 32 bits would have refused nothing by default any more,* the
     grammar bounds the value now. Deleting it would have made `relaxed` accept `[\x{100000000}]`, which no profile
     ever read; it is asked under `relaxed` alone.
  4. *The validator's count of a capture list was to leave with item (6).* On 694 texts the grammar alone accepts 59
     that the validator refuses under the default profile, all of them `+N`. The count stays.
  5. *The library suite did not compile at first:* seven new unit tests called three functions their module did not
     import. No build before it reads test code. Then one older test failed, 1,530 passing: it named the validator as
     the author of five refusals that the grammar makes first now under the default profile. The verdicts were right;
     the test asks each profile for its own author, and three lists with `+N` hold what the validator still does. The
     contract says that this message changes and the diagnostic code does not.
- **Read on the built parser** (`generated/regex_parser.rs`, sha256 `e4e657f041568a09`, 82,865,138 bytes; 1,676
  functions where `1.1.117` has 1,590: 4 gone, 90 new, 49 changed, 1,537 the same). Over 6,638 texts: the default
  profile newly refuses 68 and PCRE2 refuses each; `relaxed` newly accepts 2. Over the 787 distinct texts of the
  entries, beside eight PCRE2 readings: the default profile newly refuses 156 and accepts 17, each PCRE2's verdict;
  `relaxed` newly accepts 44, of which 9 PCRE2 refuses, and refuses none newly. **No text that PCRE2 compiles is newly
  refused under either profile, none is accepted by the default profile and refused by `relaxed`, and no tree of a
  text that both releases accept moved.**
- **Speed, beside the releases before it.** Instructions retired per parse (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py`, three optimized whole-crate
  probes in one run, `preserved_probes/regex_perf_probe_r1116_07c20d0b`, `_r1117s_752e3dbd` and `_r1118_2ec39fec`), on the oracle's
  patterns without a backslash and with one: +22.5 % and +30.7 % against `1.1.116`, where `1.1.117` reads +16.2 % and
  +21.3 %; so +5.4 % and +7.7 % against `1.1.117`. Where: (1) a reference by number asks the store, about 10,000
  instructions each (`(a)\1` +40.7 %, `(a)(?(1)b)` +26.7 %); (2) each member of a character class enters two more rules,
  about 1,300 instructions (`--dump-rule-entry-counts-json` on a class of 100 letters: `class_start_judged` and
  `class_start_any`, 0 entries before and 100 each now, the dispatcher of `REGEX-0158`'s half for `relaxed`). Letters,
  groups, named groups, alternatives and options stay within 1.3 %. The timed A/B with its adjudicator was not run: the
  counts alone put the release above the gate's +1.0 %. **Decided: not repaired in this slice.** (2) is a change of the
  grammar's shape with another optimized build behind it and leaves (1), so it does not bring the release back to the
  bound; the director's order of 2026-12-15 is to postpone such a repair. Both are recorded on `REGEX-0160`, for the
  task-tree that speed will be given.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — `parseability_probe --parse regex FILE` on the kept probe of release `1.1.117`: `\1`,
    `(*plb:a*)b`, `\x{100000000}`, `(*UTF)\x{110000}` and `[\c;-z]` are accepted where `pcre2test` 10.47 answers
    errors 115, 125, 134, 134 and 108; `[a-\c?]` is refused where it compiles; `[\N{U+41}-Z]` is refused under
    `--profile relaxed`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `grammars/regex.ebnf`, the rules the ledger rows name, and the two engine
    leaves. WHY, each read with the interpreter (`ast_pipeline GRAMMAR --interpret-parse FILE --grammar-profile P`) on
    a candidate beside the tree's grammar, before any build: a number asked the store nothing; seven spellings opened no
    lookbehind fact; a braced value was a run of digits; the decoder's arm for `\cX` held another rule than PCRE2's; no
    relation between two profiles was stated.
  - [x] **ADDRESSED (verified)** — the lock test `regex_release_1_1_118_reads_the_rows_of_its_ledger_entries` holds the
    rows of six ledger entries through the generated parser under both profiles; each row was asked of PCRE2 in eight
    readings. The oracle gate: 2277 matches, 32 mismatches, all false accepts, every row of the divergence table and every opt-out cell held.
  - [x] **NO REGRESSION** — the two populations above; certificate, nine runs: `UNKNOWN=0 fully_certified=true` and
    `sample_parse_failures=0` (spf=0) in each, every declaration held (32 by default, 33 under `relaxed`); six stress runs of
    1,500 samples without a refused sample; the fixpoint: the fresh whole-crate generator re-emits the parser
    byte-identically; the other ten generated parsers re-derive byte-identically. Battery on the whole crate: library
    suite `1531 passed; 0 failed; 38 ignored`, each of the eight regex lock tests ran once; oracle gate `2309/2277/32/0`; shape contract, integration contract, equivalence, family status and book gates passed; formal closure green; the duality hunt refused 0 of 6,300 regex samples; `clippy_on_rust_change` clean; the `ast_pipeline` binary's tests `45 passed; 0 failed; 0 ignored`.
  - [x] **LOCKSTEP** — the grammar; the regex contract (a section, the identity, the snapshot, the open entries); the
    regex book (changelog, validator, atoms, escapes, groups, conditions); the platform book (parser families, the
    annotation system, the semantic store, the harness, well-formedness, diagnosing, the certification page); the user
    guide; the ledger (`REGEX-0129`, `REGEX-0143`, `REGEX-0153`, `REGEX-0157`, `REGEX-0158`, `REGEX-0162`,
    `REGEX-0163`); the shape manifest; the oracle's two lists and its baseline; `ENGINE-UNIVERSAL-SERVICES.135`, `.136`,
    `.147`, `.149`; `STIMULI-SIGNOFF.16`; `CHANGES.md`, `docs/TASK_TREE.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — forms and existing predicates in the grammar; two neutral engine services, each with a
    leaf and a checklist of its own. No fast path, no name of a regex rule in the engine.
- **Left open in part 3.** 32 rows of the oracle. Ledger: `REGEX-0125`, `REGEX-0133`, `REGEX-0136`, `REGEX-0151`,
  `REGEX-0152`, `REGEX-0153` for `+N`, `REGEX-0160` (speed), `REGEX-0161`, `REGEX-0163` for four forms: nine entries. The regex
  family stays `In Progress`. Next: `REGEX-0161` (a candidate exists, `g20/apply_0161.py`), then what
  `ENGINE-UNIVERSAL-SERVICES.135` and `.139` build. The release is committed and NOT pushed; the push is agreed with RGX
  after the full CI mirror.

#### `ROUTED-IN-5`, part 3, read ahead of the fifteenth slice (2026-12-15, `PGEN-REGEX-PCRE2-0097`; documents only, nothing applied to the grammar or to the engine)

- **The next release's list**: the rest of `REGEX-0163` (the option `n`, a branch reset, `+N`) and `REGEX-0125`, the wrong tree that
  follows from the same count. RGX asked that `1.1.118` wait for it, so the two are published together (its message of 2026-12-15).
- **The option `n` needs no engine work.** PCRE2 scopes it as it scopes `x`: to the end of the group, unset by `-n`, by `(?^` and by a
  setting that holds both (`(?n-n)`). The candidate follows the rules of `x`: one fact, `regex_nmode`, of a lexically visible kind,
  written into the option scope that `x` opens already; an empty rule `nmode_on`; two openers for a plain parenthesis, `ordered`, of
  which the one for `n` emits no `regex_capture_group`. Its node stays `capturing_group`: the form is a plain parenthesis, and the
  option in the tree says what it does.
- **Read on the interpreter** (the generator kept at `1.1.118`), beside the pinned `pcre2test` 10.47:
  - `option_n.txt`, 46 texts, new with this note: 45 have PCRE2's verdict (the released grammar: 22). The last, `(?n)(a)(?+1)`, is a `+N`.
  - The other lists of `group_references/`, 326 distinct texts: two newly refused, `(?n)(a)\1` and `(?n:(a))\1`, which PCRE2 refuses; no
    text that PCRE2 compiles is refused; `relaxed` refuses nothing it accepted.
  - Two trees move under both profiles, both a two-digit `\NN` after plain parentheses under `n` (the half of `REGEX-0125` that the
    option makes): the octal escape that PCRE2 reads. Its tool says so by matching: `(?n)(a)(b)…(l)\12` matches `abcdefghijkl` and a
    line feed, and not `abcdefghijkll`; without `(?n)` it is the other way.
- **What stays different on those 326 texts: 20.** A branch reset, 4; `+N`, 10; `(?(R` digits `)`, 4, which is
  `ENGINE-UNIVERSAL-SERVICES.139`; `\777` and `\400`, 2, which PCRE2 refuses without UTF mode (its error 151) and the contract reads in
  UTF mode. The engine part for the first two is designed in `ENGINE-UNIVERSAL-SERVICES.135`.
- **Not read yet**: the oracle's rows, the validator's own count of groups (`regex_compile_validation.rs`, the capture list), the certificate.

#### `ROUTED-IN-5`, part 3, fifteenth slice — regex release `1.1.119`, contract `1.1.122`: a group has the number PCRE2 gives it, a reference written `+N` is asked too, and the option `J` ends where PCRE2 ends it (2026-12-15, `PGEN-REGEX-PCRE2-0098`)

The list of the note above, with `REGEX-0153`'s rest and the scope of `J`, which were found to be the same work.

- **What landed.** (1) `ENGINE-UNIVERSAL-SERVICES.135`, parts 2 and 3: the number a thing has among its kind, with regions whose
  alternatives number alike, and N more than the number here. (2) The option `n` in the grammar, with the facts of `x`. (3) Every
  question about a group's number asks the new one: a back reference, a call, a condition, a capture list, and the choice between
  `\NN` and an octal escape. (4) `+N` is asked (`group_number_ahead`). (5) `REGEX-0165`, the scope of `J`. (6) Under the default
  profile the validator judges nothing more (`.4.7.c`); under `relaxed` it runs as before.
- **Ledger.** `REGEX-0125`, `REGEX-0153`, `REGEX-0164` and `REGEX-0165` released; `REGEX-0163` but for the recursion test.
- **The oracle.** `2309/2277/32/0` → `2309/2285/24/0`. Eight cells close: lines 2161, 2447, 2607, 4615, 5394 and 8061 (error 115), 5392
  (161) and 1520 (143); none opens; `relaxed` keeps the eight (opt-out cells 131 → 139). Left: references and names 5, lookbehind length 18,
  other 1. No cell is left of error 115.
- **Found while building, and what was done.**
  1. *The dual run read 60 against the ceiling of 57.* Three directives stood after rules with no return annotation
     (`LANG-CAPABILITY-AUDIT.10.14`, the third slice in a row). The block of the option `n` moved, and one rule's two branches were
     made exclusive instead of `ordered`: 57 again, the ceiling unmoved.
  2. *A sample of the published contract was no valid pattern.* `returned_capture_named_subroutine` names the next group after its
     call and the pattern had none: PCRE2's error 115. Corrected to end in `(z)`. Every other success sample was then asked of PCRE2:
     it compiles each but the six embedded code blocks, a documented extension.
  3. *The validator refused what PCRE2 compiles,* `(?|(a)(b)|(*scs:(+1)x))`, under both profiles since `1.1.104`: opened and
     released here as `REGEX-0164`. No oracle cell shows it.
  4. *A composed question compared with `yes` is false without a word said.* Opened as `ENGINE-UNIVERSAL-SERVICES.150`; the grammar
     says `names: shared` and `names: distinct`, which no reader takes for a truth value. Reading ahead of that leaf showed that
     released parsers are hit by its other half: two groups named `true` are accepted, and `true` and `TRUE` are one name.
     Opened as `REGEX-0166`, with the engine leaf `.151`. Not repaired here: it changes what the generator writes into every
     parser that stores names, and the SystemVerilog parser has to be made and proven again with it.
  5. *Two more rules are closed to the sample generator,* twelve under seven kinds: it writes neither the letter `n`, after which its
     count of groups would not be the parser's, nor a `+N`, because it knows the groups it has written and not those it will write
     (`STIMULI-SIGNOFF.16`).
- **Read on the built parser** (`generated/regex_parser.rs`, sha256 `00452d6cb66855fb`, 84,461,758 bytes), beside the kept probe of `1.1.118`,
  over 6,882 distinct texts under both profiles: the default profile newly refuses 134, PCRE2 each of them, and newly accepts 3, which
  PCRE2 compiles; `relaxed` newly refuses none and newly accepts the same 3. **No text that PCRE2 compiles is newly refused under
  either profile, and none is accepted by the default profile and refused by `relaxed`.** Eight trees move under each profile, all of
  them a two-digit `\NN` (`REGEX-0125`): each is the character that PCRE2's own listing of the compiled pattern shows. The 306 texts of
  the entries read as PCRE2 reads them, in eight readings each.
- **Speed.** Instructions retired per parse (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py`, three optimized whole-crate
  probes in one run, `preserved_probes/regex_perf_probe_r1116_07c20d0b`, `_r1118_2ec39fec` and `_r1119_08adadd9`), on the oracle's patterns
  without a backslash and with one: +26.7 % and +35.3 % against `1.1.116`, where `1.1.118` reads +22.5 % and +30.7 %; +3.5 % and
  +3.5 % against `1.1.118`. Where, against `1.1.118`: `(a)` +5.1 % and six groups +7.1 % (the question of the option `n` at each plain
  parenthesis, about 1,200 instructions); `(?i)a` +9.8 %, `(?J)a` +44.5 % (the marks of `n` and `J` at each setting); `(?|(a)|(b))` +23.1 %;
  `(a)\1` +6.5 %. `a`, `[a-z]`, `(?:a)` and `(?<n>a)` stay within 1.3 %. The timed A/B with its adjudicator was not run: the counts
  alone put the release above the gate's +1.0 %. Not repaired here, by the director's order of 2026-12-15; recorded on `REGEX-0160`.
- **TOOLBOX acceptance checklist:**
  - [x] **REPRODUCE / ISSUE** — `parseability_probe --parse regex FILE` on the kept probe of release `1.1.118`: `(?+1)`, `(?|(a)|(b))\2`,
    `(?n)(a)\1` and `(?J:(?<a>x))(?<a>y)` are accepted where `pcre2test` 10.47 answers errors 115, 115, 115 and 143;
    `(?|(a)(b)|(*scs:(+1)x))` is refused where it compiles; `--parse-dump-ast` of `(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\10` holds a
    back reference where `pcre2test` with the modifier `B` lists `\x08`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `grammars/regex.ebnf`, the rules that ask `fact_count_at_least(regex_capture_group, …)`,
    `modifier_spec`, `branch_reset_group`; `rust/src/regex_compile_validation.rs`, the capture list. WHY, read with the interpreter
    (`ast_pipeline GRAMMAR --interpret-parse FILE --grammar-profile P`) on candidates beside the tree's grammar: the store could answer how
    many facts of a kind there are, and not which number the last one has; nothing could say "N more than here"; the option `J` was a
    fact of the whole text.
  - [x] **ADDRESSED (verified)** — the lock test `regex_release_1_1_119_reads_the_rows_of_its_ledger_entries` holds 306 rows of five ledger
    entries through the generated parser under both profiles, with the node each text of `REGEX-0125` returns. The oracle gate: 2285
    matches, 24 mismatches, all false accepts, every row of the divergence table and every opt-out cell held.
  - [x] **NO REGRESSION** — the two populations above; certificate, nine runs: `UNKNOWN=0 fully_certified=true` and
    `sample_parse_failures=0` (spf=0) in each, each of the 37 declarations held in every run; six stress runs of 1,500 samples
    without a refused sample; the fixpoint: the fresh whole-crate generator re-emits the parser byte-identically; the other ten
    generated parsers re-derive byte-identically. Battery on the whole crate: library
    suite `1539 passed; 0 failed; 38 ignored`, each of the nine regex lock tests ran once; oracle gate `2309/2285/24/0`; shape contract,
    integration contract, equivalence, family status and book gates passed; formal closure green; the duality hunt refused 0 of 6,300
    regex samples; `clippy_on_rust_change` clean; the `ast_pipeline` binary's tests `45 passed; 0 failed; 0 ignored`.
  - [x] **LOCKSTEP** — the grammar; the regex contract (a section, the identity, the snapshot, the open entries, one sample); the regex
    book (changelog, validator, atoms, groups, modifiers, the other rules); the platform book (the semantic store, the harness, the
    annotation system, diagnosing, parser families, well-formedness, the certification page); the EBNF book; the annotation
    specification; the store's API contract; `TOOLBOX.md`; the user guide; the ledger; the shape manifest; the oracle's two lists and its
    baseline; three lists of texts with their READMEs; `ENGINE-UNIVERSAL-SERVICES.135` and `.150`; `STIMULI-SIGNOFF.16`; `CHANGES.md`,
    `docs/TASK_TREE.md`, `DEVELOPMENT_NOTES.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — forms and existing predicates in the grammar; one neutral engine service with its own leaf and checklist. No
    fast path, no name of a regex rule in the engine.
- **Left open in part 3.** 24 rows of the oracle. Ledger: `REGEX-0133`, `REGEX-0136`, `REGEX-0151`, `REGEX-0152`, `REGEX-0160` (speed),
  `REGEX-0161`, `REGEX-0163` for one form, `REGEX-0166` (opened here): eight entries. The regex family stays `In Progress`. Next:
  `ENGINE-UNIVERSAL-SERVICES.150` and `.151`, then `REGEX-0161` (a candidate exists, `g20/apply_0161.py`), the number of a name (`.135`, part 5)
  and `.139`. The release is committed and NOT pushed; it is published with `1.1.118` after the full CI mirror.

### `ROUTED-IN-6` — the PCRE2 oracle reads one of PCRE2's thirty test inputs; RGX asks for all of them, case by case (`in progress`)

- **Status: `in progress`** — opened 2026-12-08 (`PGEN-REGEX-PCRE2-0078`) on RGX's request by mail of 17:21 UTC. The
  inventory, step (1) below, has its first reading, and the released parser has a first comparison on every input
  (`PGEN-REGEX-PCRE2-0079`), repeated on the committed build of `1.1.117` (`PGEN-REGEX-PCRE2-0087`): the two last
  bullets. Steps (1) to (3) are read with a corrected scratch reader (`PGEN-REGEX-PCRE2-0090`, the last bullet):
  the inventory is 9,339 patterns, where the first reading found 9,336. Nothing is gated and no tracked tool is
  changed yet. A record of
  the release in progress (the bullets above this heading) belongs to `ROUTED-IN-5` and is added ABOVE this heading.
- **The request (RGX, 2026-12-08 17:21 UTC, by mail; taken at 17:25 UTC).** Its conformance target is now every
  upstream PCRE2 test input and every case, with no silent omission (it reports its director's decision; its own
  leaves are `.17` and `.18` of its tree `PCRE2-1047-SYNTAX`). It asks PGEN to extend its compile and tree oracle to
  the same corpus and to report its coverage independently: the 30 files `testinput1` to `testinput29` and
  `testinputheap` of PCRE2 10.47 (tag `pcre2-10.47`, commit `f454e231fe5006dd7ff8f4693fd2b8eb94333429`); each
  official reference configuration with its expected transcript; a stable case id (input path, line,
  configuration); file-level directives, pattern modifiers, width, mode and the exact pattern bytes kept; accept or
  reject compared, and the effective tree where the reference can establish it; the default and the `relaxed`
  profile recorded separately; assertions that are runtime-only (DFA, JIT, allocation, serialization) kept visible
  as rows, their parser portion compared; unhandled extraction and a missing reference kept visible. It says its
  own gate reads 24 of the files and counted at least 3,516 DFA and EBCDIC cases as passes without comparing them:
  its figures, not checked here and not used.
- **ROUTING EVIDENCE (searched before the leaf was opened).** `grep -n testinput` over every task tree, the decisions
  and the scripts. (1) The oracle (`ROUTED-IN-5`, above) reads `testinput2` with `testoutput2` and no other file:
  `rust/scripts/regex_pcre2_compile_oracle_gate.sh` and its reader
  `regex_corpus_bundle/scripts/normalize_pcre2_compile_oracle.py`. (2) An older gate,
  `regex_pcre2_textsafe_corpus_gate`, parses a text-safe subset of every `testinput*` and reports an acceptance
  rate. It holds no reference verdict: it is no oracle, and its figures say nothing of agreement with PCRE2. (3) No
  leaf asks for the other 29 inputs. (4) One decision bears on the result:
  `docs/decisions/feedback_rgx_unicode_only_8bit_test_divergence.md` (2026-05-19): a verdict that depends on the
  code unit width or on `#forbid_utf` is a divergence of mode, owned by the consumer that knows the mode; the
  parser reads no width. Such cases stay rows here, with that disposition, and are not counted as defects.
- **What is on disk.** The corpus is vendored in this repository at the tag
  (`regex_corpus_bundle/third_party/upstream/pcre2/pcre2-10.47/testdata`, lock
  `regex_corpus_bundle/manifests/upstreams.lock.json`): the 30 inputs and 46 expected outputs. `git ls-remote` on
  2026-12-08: the tag `pcre2-10.47` peels to `f454e231fe5006dd7ff8f4693fd2b8eb94333429`, RGX's commit. The reference
  build (`rust/target/routed_in_5/pcre2_1047_build/pcre2test -C`) is 10.47, 8-bit, UTF and UCP, no JIT, link size
  2; its source tree, a release archive, holds 75 of the 76 files byte for byte, and the 76th, `testoutput3C`, is
  in the tag's tree alone. No download is needed for inputs or expected outputs.
- **The inventory, first reading (2026-12-08; scratch tool `rust/target/routed_in_5/g16/inv30.py`).** The oracle's own
  reader (`read_verdicts`, which walks an input and its expected output in step) is applied to each input with each
  of its expected outputs. Control: `testinput2` gives the oracle's known figures, 2,311 patterns, 1,820 that
  compile, 482 that fail, 9 that `pcre2test` refuses, 110 with a failure after the compile. "No verdict" is a
  pattern line `pcre2test` refused (`** …`); "later stage" is a failure after the compile, counted beside the
  verdict; "not UTF-8" is a pattern whose bytes are no UTF-8 text.

  | Input | Patterns | Compile | Fail | No verdict | Later stage | Not UTF-8 | Expected outputs (first one counted) |
  |---|---|---|---|---|---|---|---|
  | `testinput1` | 1,379 | 1,379 | 0 | 0 | 0 | 5 | `testoutput1` |
  | `testinput2` | 2,311 | 1,820 | 482 | 9 | 110 | 2 | `testoutput2` |
  | `testinput3` | 26 | 26 | 0 | 0 | 0 | 3 | `testoutput3`, `testoutput3A`, `testoutput3B`, `testoutput3C` |
  | `testinput4` | 650 | 650 | 0 | 0 | 0 | 0 | `testoutput4` |
  | `testinput5` | 814 | 768 | 46 | 0 | 1 | 3 | `testoutput5` |
  | `testinput6` | 969 | 969 | 0 | 0 | 20 | 4 | `testoutput6` |
  | `testinput7` | 547 | 547 | 0 | 0 | 0 | 0 | `testoutput7` |
  | `testinput8` | 80 | 74 | 6 | 0 | 0 | 0 | `testoutput8-16-2`, `testoutput8-16-4`, `testoutput8-32-4`, `testoutput8-8-2`, `testoutput8-8-3`, `testoutput8-8-4` |
  | `testinput9` | 32 | 21 | 11 | 0 | 2 | 0 | `testoutput9` |
  | `testinput10` | 187 | 167 | 20 | 0 | 22 | 5 | `testoutput10` |
  | `testinput11` | 82 | 50 | 29 | 3 | 0 | 3 | `testoutput11-16`, `testoutput11-32` |
  | `testinput12` | 198 | 171 | 25 | 2 | 5 | 4 | `testoutput12-16`, `testoutput12-32` |
  | `testinput13` | 5 | 5 | 0 | 0 | 0 | 0 | `testoutput13` |
  | `testinput14` | 18 | 14 | 4 | 0 | 1 | 0 | `testoutput14-16`, `testoutput14-32`, `testoutput14-8` |
  | `testinput15` | 60 | 58 | 2 | 0 | 24 | 0 | `testoutput15` |
  | `testinput16` | 2 | 2 | 0 | 0 | 0 | 0 | `testoutput16` |
  | `testinput17` | 71 | 68 | 0 | 3 | 24 | 0 | `testoutput17` |
  | `testinput18` | 49 | 36 | 0 | 13 | 0 | 0 | `testoutput18` |
  | `testinput19` | 6 | 6 | 0 | 0 | 0 | 0 | `testoutput19` |
  | `testinput20` | 10 | 6 | 0 | 4 | 0 | 0 | `testoutput20` |
  | `testinput21` | 6 | 4 | 2 | 0 | 0 | 0 | `testoutput21` |
  | `testinput22` | 20 | 19 | 1 | 0 | 0 | 0 | `testoutput22-16`, `testoutput22-32`, `testoutput22-8` |
  | `testinput23` | 2 | 0 | 2 | 0 | 0 | 0 | `testoutput23` |
  | `testinput24` | 118 | 104 | 1 | 13 | 0 | 0 | `testoutput24` |
  | `testinput25` | 2 | 1 | 0 | 1 | 0 | 0 | `testoutput25` |
  | `testinput26` | 761 | 761 | 0 | 0 | 0 | 0 | `testoutput26` |
  | `testinput27` | 902 | 902 | 0 | 0 | 0 | 0 | `testoutput27` |
  | `testinput28` | 19 | 18 | 1 | 0 | 0 | 0 | `testoutput28` |
  | `testinput29` | 2 | 2 | 0 | 0 | 0 | 0 | `testoutput29` |
  | `testinputheap` | 8 | 8 | 0 | 0 | 0 | 0 | `testoutputheap-16`, `testoutputheap-32`, `testoutputheap-8` |
  | **30 inputs** | **9,336** | **8,656** | **632** | **48** | **209** | **29** | 46 expected outputs, 10,186 rows of input and output |

  *Corrected 2026-12-15 (`PGEN-REGEX-PCRE2-0090`, the last bullet of this leaf): four rows of this table and its total
  are a first reading with three gaps. Read correctly, as patterns / compile / fail / no verdict: `testinput17` 71 /
  71 / 0 / 0; `testinput18` 49 / 34 / 15 / 0; `testinput19` 6 / 5 / 1 / 0; `testinput20` 13 / 10 / 0 / 3; the 30
  inputs 9,339 / 8,660 / 648 / 31, with 209 later-stage failures and 10,189 rows over the 46 expected outputs.*

- **What that reading does not hold yet** (counted, not interpreted; each is a visible row or a field before any
  total is called coverage): 56 `#if` with their `#endif` (a block read under one configuration only); 21
  `#pattern` (modifiers given to every pattern after it); 4 `#perltest`; 10 `#forbid_utf`; 11
  `#newline_default`; 5 `#load` and 5 `#save` (serialization, runtime-only); 1 `#loadtables`; 8 `#subject`. The 18
  `#pop` and 3 `#popcopy` are read (the lines after them are subjects). The command-line options that the upstream
  runner gives each input (`RunTest`, in the reference build's source tree, not vendored) are not read yet either.
  *Read 2026-12-15: `#if`, `#pattern` and the runner's command are in the last bullet of this leaf.*
- **Order of work** (mailed to RGX at 17:25 UTC). (1) The inventory per input with its directives and the
  configuration the runner gives it. (2) The extraction: a stable id, the exact pattern bytes, the modifiers of the
  line and of `#pattern`, and a visible row for every pattern the reader cannot extract. (3) The reference verdict
  from the expected output itself, and a run of the pinned `pcre2test` as second witness where the configuration
  exists. (4) The parser's verdict under the default and under the `relaxed` profile, separately, on the released
  parser. (5) The effective tree against PCRE2's compiled code where the tree can be written back as a pattern,
  and a visible row where it cannot. (6) Runtime-only rows kept visible, their parser portion compared.
- **Reference configurations** (the upstream runner's titles: `RunTest`, in the reference build's source tree). The
  present build, 8-bit with UTF and without JIT, is the configuration of tests 1, 2, 4 to 7, 9, 10, 15, 16, 18 to
  21 and 24 to 27, and of the 8-bit outputs of tests 8 (link size 2), 14, 22 and `heap`. Another build or
  environment is needed for the 16-bit and 32-bit libraries (tests 11, 12 and 13, and the other outputs of 8, 14,
  22 and `heap`), for link sizes 3 and 4 (test 8), for the JIT (test 17), for the build without `\C` (test 23)
  and for EBCDIC (tests 28 and 29). Test 3 needs a French locale; the host lists `fr_FR.ISO8859-1`, not tried
  yet. Until a configuration exists here its cases stay in the denominator, with the reference read from the
  expected output and marked as not reproduced locally. A PCRE2 build is a small C build; each is announced on
  the host list first.
- **Decided with the first totals (the first comparison's bullet): a cell asks the pattern's text alone.** The question was how a
  case that carries modifiers is asked of a parser
  that reads no modifier from outside the pattern. `ROUTED-IN-5` asks every cell under PCRE2's default options
  (1,617 of that input's 2,311 patterns carry modifiers). Where PCRE2 has an inline form of the modifier (`(?i)`,
  `(?x)`, `(*UTF)`, a newline convention), the case can also be asked as written; the count of cases each way
  decides.
- **Done when.** Every case of the 30 inputs is a row: its reference verdict or the reason there is none, the
  parser's verdict under each profile, the tree comparison or the reason there is none. The totals per input are
  in the regex parser book. A gate holds them, a gain passes and a loss stops it, and every divergence is a ledger
  entry, a row of a disposition table, or a divergence of mode by the decision above. RGX has the report.
- **Tracked tools.** The reader and the gate are tracked code; their change comes with the acceptance checklist in
  this leaf when it is made. Raw outputs stay in ignored storage on the repository volume
  (`rust/target/routed_in_5/g16/`).
- **First comparison of the released parser on the thirty inputs (2026-12-08, `PGEN-REGEX-PCRE2-0079`; scratch tool
  `rust/target/routed_in_5/g16/run30.py PROBE PCRE2TEST OUT_DIR`, single-pattern reads, nothing built).** The text
  of every readable pattern is asked alone. Of 9,336 patterns 29 are no UTF-8 text and are no cell for a parser that
  reads text: 9,307 cells. Two references come from the pinned `pcre2test` 10.47 (8-bit): the pattern with no
  modifier, and with the one modifier `utf`. A third is read from the expected output: the verdict under the
  pattern's own modifiers. The parser is release `1.1.116` (`parseability_probe_r116 --parse regex`), under the
  default profile and under `relaxed`. *Control:* on `testinput2` the run gives the oracle's table, 55 patterns
  accepted where PCRE2 refuses, the same 55 lines as
  `rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv`, and none refused where PCRE2
  compiles; the two references agree on every pattern of that input, so the oracle's question and the UTF reference
  are one question there. Per input, under the default profile ("both" is the two 8-bit references):

  | Input | Patterns | Cells | Agrees with both | Accepted, one mode refuses | Accepted, both refuse | Refused, both compile | `relaxed` accepts more |
  |---|---|---|---|---|---|---|---|
  | `testinput1` | 1,379 | 1,374 | 1,373 | 0 | 0 | 1 | 9 |
  | `testinput2` | 2,311 | 2,309 | 2,254 | 0 | 55 | 0 | 125 |
  | `testinput3` | 26 | 23 | 23 | 0 | 0 | 0 | 0 |
  | `testinput4` | 650 | 650 | 462 | 188 | 0 | 0 | 0 |
  | `testinput5` | 814 | 811 | 642 | 148 | 21 | 0 | 17 |
  | `testinput6` | 969 | 965 | 964 | 0 | 0 | 1 | 0 |
  | `testinput7` | 547 | 547 | 406 | 141 | 0 | 0 | 0 |
  | `testinput8` | 80 | 80 | 63 | 16 | 1 | 0 | 0 |
  | `testinput9` | 32 | 32 | 25 | 4 | 3 | 0 | 2 |
  | `testinput10` | 187 | 182 | 118 | 60 | 4 | 0 | 2 |
  | `testinput11` | 82 | 79 | 25 | 20 | 34 | 0 | 3 |
  | `testinput12` | 198 | 194 | 113 | 68 | 13 | 0 | 4 |
  | `testinput13` | 5 | 5 | 0 | 5 | 0 | 0 | 0 |
  | `testinput14` | 18 | 18 | 6 | 8 | 4 | 0 | 0 |
  | `testinput15` | 60 | 60 | 60 | 0 | 0 | 0 | 0 |
  | `testinput16` | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
  | `testinput17` | 71 | 71 | 71 | 0 | 0 | 0 | 0 |
  | `testinput18` | 49 | 49 | 48 | 0 | 1 | 0 | 0 |
  | `testinput19` | 6 | 6 | 4 | 2 | 0 | 0 | 0 |
  | `testinput20` | 10 | 10 | 10 | 0 | 0 | 0 | 0 |
  | `testinput21` | 6 | 6 | 5 | 1 | 0 | 0 | 0 |
  | `testinput22` | 20 | 20 | 19 | 1 | 0 | 0 | 0 |
  | `testinput23` | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
  | `testinput24` | 118 | 118 | 117 | 0 | 1 | 0 | 0 |
  | `testinput25` | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
  | `testinput26` | 761 | 761 | 761 | 0 | 0 | 0 | 0 |
  | `testinput27` | 902 | 902 | 902 | 0 | 0 | 0 | 0 |
  | `testinput28` | 19 | 19 | 19 | 0 | 0 | 0 | 0 |
  | `testinput29` | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
  | `testinputheap` | 8 | 8 | 8 | 0 | 0 | 0 | 0 |
  | **30 inputs** | **9,336** | **9,307** | **8,506** | **662** | **137** | **2** | **162** |

  - *The 662 cells that one 8-bit mode refuses.* 660 are refused without UTF and compile with it: 629 code points
    above `0xFF` (error 134), 14 octal values (151), 11 names that hold a letter above U+007F (142, 162), 5
    `\N{U+…}` (193), one `(*TURKISH_CASING)` (204). Two are refused under UTF and compile without it: `\C` in a
    lookbehind (136). The parser reads no mode: these are divergences of mode by the decision of 2026-05-19, and no
    defects.
  - *The 137 cells that both 8-bit modes refuse.* 55 are `testinput2`'s, the oracle's table. Of the 82 others, 66
    compile in a 16-bit or a 32-bit library: 57 code point values, 5 mark names of 256 bytes (the 8-bit limit is 255
    code units), 3 `(*UTF16)` or `(*UTF32)`, 1 name of 128 characters and 129 bytes. They are kept by the rule of
    `PGEN-RGX-0088` (what one mode of one library accepts stays accepted; `REGEX-0129`, `REGEX-0103`). The wide
    readings are the host's `pcre2test` 10.48, which has the three widths; the pinned 10.47 build has the 8-bit one.
    4 are a value above 32 bits (`\x{100000000}` twice, `\o{77777777777}`, `\o{40000000000}`): the open part of
    `REGEX-0129`. 12 are refused by all eight readings (the pin's two, the host's six): 3 references to a group that
    does not exist (error 115; the oracle's class `references_and_names`, `ENGINE-UNIVERSAL-SERVICES.135`); 1 `\X`
    in a lookbehind, `a(?<=A\XB)` (125; the class `lookbehind_length`, leaf `.4.9`; none of the table's rows of that
    class holds `\X`); 3 braced property names (147): new, `REGEX-0151`; 5 group names (142, 144, 162): new,
    `REGEX-0152`.
  - *The 2 cells refused where both references compile.* `testinput6` line 4996 holds a raw control character,
    `0x19`: new, `REGEX-0150`. `testinput1` line 6309 is `(?<=(?=.)*)`: a fourth form of `REGEX-0142`. Their short
    forms, a raw `0x01` between two letters and `(?<=(?=.)*a)b`, compile in the host's six modes as well.
  - *`relaxed`.* Never narrower than the default profile on these cells: no row is accepted by default and refused
    by `relaxed`; 162 rows are the other way.
  - *Against each pattern's own modifiers* (the expected outputs): 8,866 agree, 199 are accepted where the output
    shows a failure, 199 are refused where it shows a compile, 43 are lines without a verdict. The 398 are patterns
    whose verdict is decided by an option the parser does not read (`extended_more`, `alt_bsux`, `literal`,
    `allow_empty_class`, and others). They stay rows, with their modifiers, and are not cells of the question above.
  - *Decided: the question a cell asks.* The pattern's text alone; the parser's verdict is right when it is the
    verdict of one library mode, the rule the contract and `PGEN-RGX-0088` already state. The pinned build gives two
    of the modes. Before a gate calls a row "no library compiles it", the 16-bit and 32-bit libraries are built at
    the pin (a small C build, announced on the host list first); until then that reading is the host's 10.48 and is
    named as such. The modifiers a pattern carries are recorded with its row, and asked beside it where PCRE2 has an
    inline form, in step (5).
  - *A fact about the instrument.* `pcre2test` abandons a run on some errors (`** pcre2test run abandoned`): asked
    without `utf`, `testinput5` line 2535, `(*TURKISH_CASING)(.) \1`, gives error 204 with an offset the tool does
    not expect, and the 199 patterns after it had no verdict in the first run. The scratch tool asks the rest again
    in a new run and prints where it stopped; the tracked reader needs the same before it reads these inputs.
  - *What this found, logged the same day.* Ledger `REGEX-0150`, `REGEX-0151`, `REGEX-0152`, the fourth form of
    `REGEX-0142`; `ENGINE-UNIVERSAL-SERVICES.144` for the primitive that `REGEX-0152` needs. Mailed to RGX at 17:44
    UTC with the totals and with the precision that the older text-safe gate exists and is no oracle; corrected at
    17:45 UTC on two points of my own (an itemization that added two of its groups, 12 where it is 17; and the
    engine does read Unicode classes, in regex terminals, which the regex grammar does not use). RGX was asked
    whether the two narrowings would change a public verdict of its own.
  - *Not done.* A stable id and the reference per case in a tracked file; the tree against PCRE2's compiled code;
    the directives (`#pattern`, `#if`); the configurations other than 8-bit; any gate. Steps (2) to (6) stand as
    written.
- **Second comparison, on the committed build of release `1.1.117` (2026-12-15, `PGEN-REGEX-PCRE2-0087`; the same
  scratch tool and the same pinned `pcre2test`, probe `rust/target/routed_in_5/g5/bin/parseability_probe_r117s`,
  07:15:33 to 07:16:13 UTC, beside mirror run 18; nothing built).** Asked before the push that publishes the release:
  what did `1.1.117` move on the thirty inputs. The same 9,336 patterns and 9,307 cells; the three references read
  as they did on every row.
  - *Three cells moved, of 9,307, and each was already recorded.* `testinput1` line 6309, `(?<=(?=.)*)`, and
    `testinput6` line 4996 (a raw control character `0x19`) were refused where both references compile; both are
    accepted now, under both profiles (`REGEX-0142`, its fourth form, and `REGEX-0150`). `testinput2` line 4615,
    `(?<=\bABQ(3(?+7)))`, was refused as PCRE2 refuses it (error 115) and is accepted now: the row the release
    added to the oracle's table, owned by `ENGINE-UNIVERSAL-SERVICES.135`.
  - *Totals under the default profile.* Agrees with both references 8,507 (8,506); accepted where one 8-bit mode
    refuses 662 (662); accepted where both refuse 138 (137); **refused where both compile 0 (2)**; refused where
    either reference compiles 0. `relaxed` accepts more on 162 cells (162) and is narrower on none.
  - *Control.* On `testinput2` the cells accepted where both references refuse are 56, the same 56 lines as
    `rust/test_data/grammar_quality/regex_pcre2_compile_oracle_divergences_v0.tsv`, and the two references agree on
    every pattern of that input.
  - *What it does not say.* The 82 cells outside `testinput2` that both modes refuse are the rows the first
    comparison logged; none moved. A cell is still the pattern's text alone; steps (2) to (6) stand as written.
- **Steps (1) to (3) read with a corrected scratch reader (2026-12-15, `PGEN-REGEX-PCRE2-0090`; scratch tools in
  `rust/target/routed_in_5/g20/`: `repro30.py`, `reader30.py`, `run30b.py`, `dir30.py`; run between 11:30 and 11:45
  UTC beside mirror run 18; nothing built, no tracked tool changed).** Asked: what the two comparisons above do not
  hold, the runner's configuration and the file-level directives. Reading what stands under each pattern found three
  gaps in the reader those comparisons used.
  - *Step (1), the command the upstream runner gives each input.* `RunTest` (its lines 225 and 566 onward) runs
    `pcre2test -q -8 testdata/testinputN OUT` from a directory that holds `testdata`, and again with `-16`, `-32` and
    `-jit` where the build has them. For test 2 it copies `testbtables` beside it and appends the output of `pcre2test
    -q -8 -error -80,-62,-2,-1,0,100,101,191,300`. Test 3 runs under a French locale. Tests 28 and 29 run on an EBCDIC
    build alone. The `heap` test runs on request alone ("output may vary in different environments").
  - *Step (3), the second witness: the pinned tool run as the runner runs it.* It writes the expected output byte for
    byte for 22 of the 30 inputs: tests 1 to 7, 9, 10, 15, 16, 18 to 21 and 24 to 27, and the 8-bit output of tests 8
    (`testoutput8-8-2`), 14 and 22. Test 3 gives `testoutput3` under the host's `fr_FR`. The 22 inputs hold 8,952 of
    the patterns. Not reproduced: tests 11, 12 and 13 (the 16-bit and 32-bit libraries), 17 (the JIT), 23 (a build
    without `\C`), 28 and 29 (EBCDIC), and `heap` (its expected output is of another environment: other frame sizes,
    and an older wording of one line). Pattern by pattern, against the expected output the comparison reads (the 8-bit
    one where there is one, else the first): of 9,339 patterns 9,243 have the same verdict and code in the tool's own
    run, 29 have no verdict in both, and 67 differ, each in an input of another configuration (30 in `testinput11`, 30
    in `testinput12`, 5 in `testinput13`, 1 in `testinput23`, 1 in `testinput28`). In tests 17, 29 and `heap` the
    files differ and no pattern's verdict does.
  - *Three gaps of the reader.* The comparisons used the oracle's reader, which was written and checked for
    `testinput2`. On the other inputs it misreads three forms. **(G1)** A pattern compiled with `push` takes no
    subject line, so a line under it is a pattern or a command; the reader took it for a subject. Three patterns of
    `testinput20` were no rows: line 16, `^(?:((.)(?1)\2|)|((.)(?3)\4|.))$`; line 23, `(?:(?<n>foo)|(?<n>bar))\k<n>`
    with the modifier `dupnames`; line 51, `xyz`. Eight command lines stand under such patterns too (3 `#pop`, 3
    `#save`, 1 `#load`, 1 `#popcopy`). **(G2)** Four lines that begin with `** ` are warnings after which `pcre2test`
    goes on and compiles (`** Ignored with POSIX interface`, `** Applies only to compile when pattern is stacked with
    'push'`, `** Ignored when compiled pattern is stacked with 'push'`, `** regerror() message truncated`); the reader
    took each for a refusal, and 17 patterns had no verdict (3 in `testinput17`, 13 in `testinput18`, 1 in
    `testinput20`). **(G3)** Under the POSIX interface (`#pattern posix`, tests 18 and 19) a compile failure is
    printed `Failed: POSIX code N: message`, which the reader's `Failed: error N` does not read: 16 failures, of which
    8 were among the 17 and 8 were read as compiled (7 in `testinput18`, 1 in `testinput19`). The tracked oracle is
    touched by none of the three: `testinput2` holds no such line, and the corrected reader gives the oracle's 2,311
    patterns, 1,820 that compile, 482 that fail, 9 without a verdict and 110 later-stage failures on that input.
  - *The corrected reading (`reader30.py`), and its two checks.* Beside the tracked reader on the 46 expected outputs:
    42 are read the same on every pattern; `testoutput17`, 3 patterns from no verdict to compiled; `testoutput18`, 8
    from no verdict to failed, 5 from no verdict to compiled, 7 from compiled to failed; `testoutput19`, 1 from
    compiled to failed; `testoutput20`, 3 new patterns and 1 from no verdict to compiled. No pattern is lost and no
    pattern's text or modifiers move. A count that does not go through the reader: a plain search of the 46 expected
    outputs finds 703 compile-failure lines (`Failed: error N` with N positive and not `in replacement`, or `Failed:
    POSIX code`); the corrected reader's failures are 703, the tracked reader's 687, short by the 16 of (G3). The
    inventory: **9,339** patterns, **8,660** compile, **648** fail, **31** without a verdict, 209 with a later-stage
    failure; 10,189 rows over the 46 expected outputs.
  - *The comparison on `1.1.117`, repeated with it (`run30b.py`, 11:37:15 to 11:37:42 UTC; the same probe and the same
    pinned `pcre2test` as the second comparison).* Against the rows of the second comparison: no row lost, three new,
    and 25 cells of the column "own" moved as listed above (3, 8, 5, 7, 1, 1); no other field of any row moved. 9,339
    patterns, 9,310 cells. Agrees with both references 8,510 (8,507); accepted where one 8-bit mode refuses 662;
    accepted where both refuse 138; refused where both compile 0. `relaxed` accepts more on 163 cells (162) and is
    narrower on none. The three new cells: lines 16 and 51 agree with both references; line 23 is refused as both
    references refuse it (error 143, since `dupnames` is not read), and `relaxed` accepts it.
  - *Step (2), the directives.* 198 command lines: 56 `#if` with 56 `#endif`, 21 `#pattern`, 18 `#pop`, 11
    `#newline_default`, 10 `#forbid_utf`, 8 `#subject`, 5 `#load`, 5 `#save`, 4 `#perltest`, 3 `#popcopy`, 1
    `#loadtables`. Each command is a row (`dir30/commands.jsonl`) and each pattern carries the context in force at its
    line (`dir30/ctx.jsonl`): the defaults set by `#pattern`, the conditions of the `#if` blocks around it, whether
    `#forbid_utf` and `#perltest` precede it, the list of `#newline_default` and the defaults of `#subject`. Every
    `#if` reads `!ebcdic` (55) or `!ebcdic-nl25` (1), true on this build, so every block is read here; 111 patterns
    stand inside one (34 in `testinput1`, 40 in `testinput2`, 24 in `testinput6`, 5 in `testinput9`, 4 in
    `testinput24`, 2 in `testinput28`, 1 each in `testinput15` and `testinput17`). 4,984 patterns stand after
    `#forbid_utf`. 361 stand under a default set by `#pattern`:

    | Input | Patterns under a default | The defaults (patterns under each) |
    |---|---|---|
    | `testinput1` | 12 | `no_start_optimize` |
    | `testinput3` | 12 | `locale=fr_FR` |
    | `testinput8` | 79 | `fullbincode` (79), `memory` (58) |
    | `testinput17` | 71 | `jitverify` |
    | `testinput18` | 49 | `posix` |
    | `testinput19` | 6 | `posix` |
    | `testinput20` | 4 | `push` |
    | `testinput24` | 118 | `convert_glob_separator=/` (118); `convert=glob` (89), `convert=glob:glob_no_wild_separator` (6), `convert=glob:glob_no_starstar` (2), `convert=unset:posix_basic` (12), `convert=unset:posix_extended` (9); a glob escape, a backslash (86) or `0` (32) |
    | `testinput25` | 2 | `convert=glob` with the backslash escape and the separator `/` |
    | `testinputheap` | 8 | `framesize`, `memory` |
    | **10 inputs** | **361** | |

  - *The verdict under a pattern's own conditions, and what decides it.* Of the 9,310 cells, read against the expected
    output: 8,890 agree, 26 have no verdict, 202 are accepted where the output shows a failure and 192 are refused
    where it shows a compile. Each of the 192 is refused by both plain references too, so an option decides it: the
    defaults of `#pattern` alone on 40 (all in `testinput24`, where the text is a glob or a POSIX pattern that
    `pcre2test` converts), a modifier of the line on 145, both on 7. Of the 202, 80 compile under one plain reference
    (an option or the file's configuration refuses them) and 122 are refused by both plain references: they are among
    the 138 above.
  - *Owner and schedule.* The three readings go into the tracked reader with step (2)'s change: a reader of the thirty
    inputs and its gate, tracked code, with this leaf's acceptance checklist, after the push of release `1.1.117`
    (only documents are committed beside a mirror). Until then the figures of this bullet replace those of the first
    inventory and of the two comparisons where they differ; the regex parser book says so. RGX is told by message.
  - *Not done.* The tree against PCRE2's compiled code and a pattern asked as written where PCRE2 has an inline form
    of its modifiers (step (5)); the configurations other than 8-bit; any gate.
- **Step (5), first half: each pattern asked as written, its modifiers inline (2026-12-15, `PGEN-REGEX-PCRE2-0091`;
  scratch `rust/target/routed_in_5/g20/`: `run30c.py`, `wide_ask.py`, `forms_ask.py`; run between 11:50 and 12:00 UTC
  beside mirror run 18; nothing built).** Two ledger entries opened: `REGEX-0161` and `REGEX-0162`.
  - *A convention, stated late.* The corrected inventory of the bullet above (8,660 compile, 648 fail) counts the
    first expected output of each input by name, as the first inventory's table does. By the 8-bit output where there
    is one, which is what the comparisons read, the same 9,339 patterns give 8,652 that compile, 656 that fail and 31
    without a verdict. One input makes the difference, `testinput14` (14 and 4 by its 16-bit output, 6 and 12 by its
    8-bit one). RGX has the per-input table by the second convention (message of 11:56 UTC).
  - *The question.* A cell asks a pattern's text alone, without the options its test gives it from outside. Where
    PCRE2's pattern syntax can state an option at the start of a pattern, the text T′ = the start-of-pattern items,
    then `(?letters)`, then the pattern, is a pattern of its own, and the pinned `pcre2test` on T′ with no modifier is
    its reference. Written inline: the letters `i`, `m`, `s`, `x`, `xx`, `n`, `r`, `a` and their names; `dupnames`
    (`(?J)`), `ungreedy` (`(?U)`), the five `ascii_…` names; `utf`, `ucp`, `no_auto_possess`, `no_start_optimize`,
    `no_dotstar_anchor`, `turkish_casing`, `newline=` and `bsr=` as their `(*…)` items. Left out as neutral, since
    they display or act after the compile: `B`, `I`, `g`, `info`, `aftertext`, `mark`, `replace`, the `substitute_…`
    names, the JIT and stack controls.
  - *The population.* Of the 9,339 patterns, 4,686 are taken (2,614 distinct texts). 3,834 carry no modifier or
    neutral ones alone: their text alone is the cell already. 810 carry a modifier that has no inline form
    (`alt_extended_class` on 201, the conversions of tests 24 and 25, `posix` on 63, `auto_callout` 54,
    `allow_empty_class` 51, `match_invalid_utf` 43, `hex` 38, `match_unset_backref` 33, `alt_bsux` 29, and smaller
    ones). 9 are no UTF-8 text. For 4,649 of the 4,686 the reference on T′ is the expected output's own verdict and
    code, so T′ states the test's conditions. The 37 others: 35 patterns of the 16-bit tests 11, 12 and 13 that the
    8-bit reference refuses (error 134 on 25, error 205 on 10), one line whose modifier string `pcre2test` refuses,
    and one pattern that PCRE2 refuses only when two options are set together from outside (error 206).
  - *The result on release `1.1.117`.* **Refused where a reference compiles: 0.** Agrees with both 8-bit references
    4,597; accepted where one mode refuses 50 (error 134 on 33, 205 on 14, 204 on 3: a divergence of mode); accepted
    where both refuse 39. `relaxed` accepts more on 6 and is narrower on none. The 39 were read in the host's six
    readings too (`pcre2test` 10.48, the three widths, with and without `utf`): 13 compile in a 16-bit or 32-bit
    library and are kept by rule; 26 compile in none of the eight. Of the 26, 10 are patterns whose text alone is a
    recorded row already (`testinput2` lines 1906 and 5095, `testinput5` lines 1733, 2152, 2154, 2156, 2805 and 2885,
    `testinput10` line 507, `testinput12` line 412), and 16 are new by cause.
  - *`REGEX-0162`, 15 of the 16.* The pattern states `(*UTF)` and holds `\x{…}` or `\o{…}` above U+10FFFF (error 134,
    9 patterns) or in the surrogate range (error 173, 6). No library compiles such a text; without the option a 16-bit
    or 32-bit library compiles the same escape, which is why the parser keeps it there (`REGEX-0129`). Measured on 29
    forms in eight readings, with 17 controls; the five kept releases, `1.1.113` to `1.1.117`, alike.
  - *`REGEX-0161`, the sixteenth.* `testinput2` line 5291, `(?<A>[ab])...(?<=\k'A')(?<A>)z` with `dupnames`: a back
    reference in a lookbehind by a name that two groups carry. PCRE2's manual gives the rule and a second condition
    with it, no `(?|` anywhere in the pattern; the oracle's row of line 5278 is that second condition and was a row
    without its rule. Measured on 23 forms in eight readings, with 12 controls; the five releases alike. The grammar's
    fact for a lookbehind's length is asked by the three quantifiers without a bound and by no back reference.
  - *Owner and schedule.* Both entries: `ROUTED-IN-5`, part 3, after the release that follows `1.1.117`; `REGEX-0161`
    with the rows of the class `lookbehind_length` and `ENGINE-UNIVERSAL-SERVICES.135`, `REGEX-0162` with
    `REGEX-0129`'s open part. The regex contract and the regex parser book carry both; RGX is told by message.
  - *What it does not say.* Nothing of the 810 patterns whose option has no inline form, and nothing of a tree: the
    second half of step (5) is the tree against PCRE2's compiled code.
- **`REGEX-0161` read further, the same day (`PGEN-REGEX-PCRE2-0093`; documents only).** The entry was opened on 23
  forms. Its repair needs the rule itself: which references count, where in a lookbehind, and what else the manual's
  paragraph says. Asked beside mirror run 18, between 12:59 and 13:05 UTC: four lists,
  `rust/target/routed_in_5/g20/forms_lb_backref3.txt` to `forms_lb_backref6.txt` (ignored storage), each form in the
  eight PCRE2 readings and on the five kept releases under both profiles (`forms_ask.py`).
  - *Result.* 121 forms: 58 accepted where no library compiles, each with PCRE2's error 125; 63 agree; none refused
    that a library compiles. The five releases and the two profiles are alike on every form.
  - *Where a back reference counts* (22 of the 58, the entry's two conditions). In the lookbehind's body at any depth
    of groups: an alternative, a capturing, atomic or option group, a branch of a condition, a lookbehind nested in it
    or used as a condition's test; with `{0}` after it; and in a group the lookbehind calls,
    `(a)(b\1)(?|c)(?<=(?2))z`. Not in a lookahead inside the lookbehind, not in a `DEFINE` group inside it. Every
    spelling of a back reference counts (`\1`, `\g1`, `\g-1`, `\g{+1}`, `\g{A}`, `\k{A}`, `(?P=A)`); a subroutine call
    and a condition's test are no back references.
  - *A third condition, in the manual's next sentence* (30 of the 58): "Of course, the referenced group must itself
    match a limited length substring." `(a+)(?<=\1)z` is accepted and no library compiles it; the same for a reference
    before its group, for one reference of two, through a call, and for a group that refers to itself. The oracle's
    rows of lines 5283 and 6210 are of this condition, each a loop of references: with the loop cut PCRE2 compiles. A
    group of bounded length compiles (`(a{2,3})`, `(a?)`, `(a|bc)`). The entry's row holds the three conditions now.
  - *Not of the entry* (6 of the 58): a recursion in a lookbehind (5 forms, the row of line 5321) and a call to a
    group without a limit (1 form, the rows of lines 2897, 2899, 2903). Rows of the class already.
  - *What the grammar knows today.* Its fact for a lookbehind has PCRE2's extent: on 9 forms of a quantifier without a
    bound, a lookahead, a `DEFINE` group and a condition's test by lookahead inside a lookbehind suspend it, and a
    nested lookbehind, an atomic group and a condition's branch keep it, as PCRE2 (`forms_lb_extent.txt`, 9 of 9
    agree). So the place where a reference counts is one the grammar can already ask, a call excepted.
  - *The first condition tried on a candidate grammar* (scratch `apply_0161.py`, 10 anchored edits; the interpreter of
    the kept generator of release `1.1.117`, 13:07 to 13:17 UTC; nothing compiled). A branch reset records one more
    fact, of a kind the whole pattern sees. Each back reference is followed by an empty rule that, where the grammar's
    lookbehind fact holds, asks at the end of the parse that no such fact was written (`lacks_fact`, `phase: final`);
    under `relaxed` the question is not asked. On 169 forms, the lists above with the entry's first list and 8 forms
    of the alphabetic spellings of a lookbehind: 28 verdicts move to refused under the default profile, none under
    `relaxed`, no tree moves, and no form is refused that a library compiles. Beside the four grammar edits planned
    for the next release, 32 move: the alphabetic spellings, which `REGEX-0143`'s repair brings under the lookbehind
    fact, join. Of the forms that use a branch reset, the candidate still accepts the reference through a call.
  - *What the candidate changes in a generated parser* (a scratch generation, 22 s, no cargo; compared with the tree's
    by function): 7 functions change, 7 are new, one is renamed, 1,582 are the same. The 7 are the back reference's:
    `parse_backreference` grows from 367,741 to 745,537 bytes, `parse_named_backreference` from 620,292 to 1,019,788,
    `parse_python_named_backreference` from 14,448 to 95,578, the empty rule being written at each of its nine places.
    A pattern without a back reference enters no changed function. What a pattern with one pays is not measured: no
    build.
  - *What the repair still needs.* (1) The second condition: a fact for a name's second group, because the count
    question takes a kind and no name; not tried. (2) The third condition and a reference through a call: a group's
    content by its number, `ENGINE-UNIVERSAL-SERVICES.135`, with the class's rows. (3) The generator: the parser's
    question is about the whole pattern, the text after the reference included, and nothing on the generation side
    keeps a branch reset out of a pattern whose lookbehind holds a back reference. Sampled, it does not show: of 1,500
    samples of the rule `lookaround` asked alone on the candidate, none is refused by the new question alone (the 469
    refused are refused by the tree's grammar too, the gap `STIMULI-SIGNOFF.15` records). A sample is no proof; the
    form owes a generation-side answer before it is kept, and the question it needs, one that holds where no fact of a
    kind was written, is the one `STIMULI-SIGNOFF.16` holds since `PGEN-REGEX-PCRE2-0092`. Owner and schedule
    unchanged: part 3, with its 56 rows.
- **Steps (1) to (4) are tracked and gated, and step (5) has its instrument (2026-12-17, `PGEN-REGEX-PCRE2-0104`; no parser byte).** `regex_corpus_bundle/scripts/pcre2_thirty_inputs.py` reads the
  thirty inputs with the three forms that `testinput2` does not need, and the compile-oracle gate runs it after its own 2,309 cells.
  - *The cells.* 9,339 patterns, 29 of them no UTF-8 text, 9,310 cells with a stable id (`testinput5:2851`). Each text is asked alone; PCRE2's two 8-bit verdicts are the adopted
    record `regex_corpus_bundle/manifests/pcre2_thirty_inputs_verdicts.tsv` (1,453 rows, one for each text that a mode refuses), measured by the pinned 10.47, which first gave the expected
    output's verdict and code on 8,808 of 8,808 patterns of the 18 inputs its build can run; 10.48 gives the same 1,453 rows.
  - *What is held.* A text that one mode compiles and the parser refuses stops the gate, and there is no table of exceptions. An accepted text that both modes refuse is a row of
    `rust/test_data/grammar_quality/regex_pcre2_thirty_inputs_dispositions_v0.tsv`: 67 rows, 66 of which compile in the 16-bit or 32-bit library of 10.48, each asked (42 values of the
    32-bit library alone, 15 surrogates, 5 verb names of more than 255 bytes, 3 start items `(*UTF16)` and `(*UTF32)`, 1 group name), and 1 decided divergence, the code block. A row that
    the parser no longer needs stops the gate too. `relaxed` refuses nothing that the default profile accepts.
  - *Its first catch.* On the candidate of `1.1.121` the check stops on one cell, `testinput5:2851`: `\p{bidiLRI}` was refused (ledger `REGEX-0151`, repaired before that release's commit).
  - *The gate.* `bash rust/scripts/regex_pcre2_compile_oracle_gate.sh` on the tree of release `1.1.121`: passed, its 2,309 cells as before, and `REGEX-THIRTY-INPUTS: OK inputs=30 cells=9310 both_compile=7858 one_compiles=662 both_refuse=790 agrees=9243 disposed=67 refused_wrongly=0 relaxed_accepts_more=237 faults=0`. With the probe built it takes 20 s. Where PCRE2 10.47 is installed it also measures the 1,453 rows of the record again: verified.
  - *Patterns that nobody wrote.* `regex_corpus_bundle/scripts/pcre2_random_patterns.py` (its `self-test` has 23 arms): texts made from the thirty inputs by random edits, from an alphabet of
    the syntax, or from the pieces of one construct (`--kind narrow`, sixteen alphabets in turn) or of two (`--kind paired`), deterministic for a seed, each held against PCRE2's verdict. 800,000 texts on the candidate of `1.1.121` gave the seven faults `REGEX-0175` to `REGEX-0181`, which none of
    PCRE2's patterns shows; they passed over three more that 20,000 texts of a narrow alphabet gave, `REGEX-0184` to `REGEX-0186`, one that pairs of alphabets gave, `REGEX-0187`, and a third form of `REGEX-0181` that came only with the second 100,000 edited texts. On the released parser: 1,600,000 random patterns were asked of `pcre2test` 10.47, with and without UTF, and of both profiles: 400,000 each of PCRE2's own patterns edited, of short strings over the whole syntax, of strings over the pieces of one construct, and of strings over the pieces of two. PCRE2 compiles 517,801 of them. The default profile gives PCRE2's verdict on 1,596,462, and each of the other 3,538 is decided: 3,377 compile in the 16-bit or the 32-bit library or with 10.50, 101 compile only as bytes, 56 hold an embedded code block, 2 are too large for every library (error 120) and 2 hold `\N{U+ }`. `relaxed` refuses none that the default profile accepts. An instrument for before a release, not a gate: it needs two installed `pcre2test` programs.
  - *Step (5), the tree against PCRE2's compiled code.* `regex_corpus_bundle/scripts/pcre2_tree_round_trip.py` (its `self-test` has 27 arms) writes a tree back as a pattern that leaves nothing to a
    reader and compares the code PCRE2 compiles for the two texts. On the candidate of `1.1.121` it found the one wrong tree of the family that no verdict shows, `REGEX-0183`: PCRE2's own patterns
    hold none of it, the random texts 74 in 145,131 trees (400,000 texts), each this one form. On the released parser: Each tree was written back as a pattern that leaves nothing open (every literal as a code point, every quantifier as `{m,n}`, no quote, no comment), and the code PCRE2 compiles for the two texts was compared: 165,395 texts under the default profile and 165,395 under `relaxed`, PCRE2's thirty test inputs among them. Under the default profile all 57,808 trees compared give the same code. Under `relaxed` 57,590 do; PCRE2 refuses the text of 18,024, and 473 keep a reading that this profile documents. A text with an embedded code block, which PCRE2 does not compile, has nothing to compare (7 and 8), and a pattern too large for the 8-bit library was not compared (11 and 7).
  - *A defect of PCRE2 met on the way; a draft for the director, NOT sent.* In UTF mode `\N{U+ }`, a blank and no digit, compiles as U+0000, while `\N{U+}` and `\x{ }` get error 178, whose text names `\N{U+}`. The
    parser refuses it (decided, release `1.1.121`). Search of 2026-12-17: the tracker's own search for `"N{U+"`, `digits missing`, `ERR78` and `hex digits brace space`, issues and pull requests, open and closed: none is about it;
    the change log up to 10.50 names `\N{U+` once, for error offsets (10.48's list, #948); `src/pcre2_compile.c` of the main branch still has the same lines; no test input of 10.47 holds the text.
    > **`\N{U+ }` without a digit compiles as U+0000 instead of error 178.** `/\N{U+ }/utf` compiles (`\x00` with `/B`); `/\N{U+}/utf` and `/\x{ }/` are refused with error 178. In `check_escape()` the blanks behind the `{` are
    > skipped before `U+` is read, and the jump to `COME_FROM_NU` then tests `*ptr == CHAR_RIGHT_CURLY_BRACKET` with no blank skipped behind `U+`. No digit is read, the loop for the blanks before `}` goes on to the brace, and
    > the value is 0. Skipping blanks before that test, or testing that a digit was read, would give error 178. Seen with 10.47, 10.48 and 10.50.
  - *PCRE2 10.50 is the host's default since 2026-12-17* (the director installed it; 10.48 stays in its own Homebrew folder). It reads as 10.48 does: 245,707 patterns (5,395 of the thirty inputs, the 312 rows of `REGEX-0175` to `REGEX-0187`, and 240,000 random ones, 60,000 of each kind) asked of both, in three widths, with and without UTF: 1,474,242 pairs of readings, no verdict and no code differs; `-LP` and `-LS` print the same names. The oracle stays the pinned 10.47, whose default-option record 10.50 verifies (156 rows); `--wide` names 10.50 from now on, by the full path of its folder, because `/opt/homebrew/bin/pcre2test` moves with each install.
  - *What stays open here.* The patterns under their own modifiers (4,686 can be written with inline options: read by a scratch
    tool, not gated); the runtime-only assertions as visible rows; RGX's report.
  - [x] **REPRODUCE / ISSUE** — before this slice no gate read 29 of the 30 inputs: the candidate of `1.1.121` passed every gate and refused a text of `testinput5` that PCRE2 compiles.
  - [x] **TOOLBOX-FIRST (BINDING)** — `run30b.py` on the candidate's probe named the cell; `names.py` against PCRE2's table named the cause.
  - [x] **ROOT CAUSE (proven, not guessed)** — `git ls-files 'regex_corpus_bundle/**testinput*'` lists 31 tracked files, and the gate's reader opens one of them: `normalize_pcre2_compile_oracle.py` line 453 reads `testdata/testinput2` and its output. The comparison of the other files was a scratch tool that no chain ran, so a text of `testinput5` had no reader.
  - [x] **FIX** — the script, the record, the table, one stage of the gate; both data files classified in `scripts/tracked_inventory.py`.
  - [x] **ADDRESSED** — the check on the candidate's verdicts: FAIL with that one cell; on the released parser's: see *The gate*.
  - [x] **NO REGRESSION** — no grammar, no Rust source and no generated parser is touched: every parser is byte-identical; the gate's own 2,309 cells read as before.
  - [x] **NON-VACUITY** — the self-test's arms: a refusal where one mode compiles, an acceptance without a row, a row with another code or class, an idle row, a narrower `relaxed`, a cell without an observation: each is a fault.

### `ROUTED-IN-7` — two reports of RGX on release `1.1.117` (`in progress`, opened 2026-12-16; ledger `REGEX-0167` to `REGEX-0170`)

RGX read the trees of `1.1.117` before its move to it (its message of 2026-12-16, 01:10 UTC): 75 of its 77 controls agree with
`pcre2test` 10.48, the other two being its own check, and of 17,220 patterns it generated one differs because of the parser.

- **Part 1, `REGEX-0167` (`PGEN-RGX-0096`), DONE 2026-12-16, release `1.1.120` (`PGEN-REGEX-PCRE2-0100`): `\Q\E\E+` was accepted, a regression of `1.1.117`.** Reproduced, and wider than the report: ten
  of the 29 texts in `artifacts/regex_pcre2_fidelity/escapes/empty_quote_then_end.txt`, under both profiles, on `1.1.117`, `1.1.118` and
  `1.1.119`; `1.1.116` refuses the ten. *Cause:* `quoted_run_lone_backslash`, added by the repair of `REGEX-0155` part four, takes a
  backslash before one character and an `\E` without asking that the backslash begins no `\E`. *Repair:* `!"E"` in that rule. It
  goes with part 3's sixteenth slice (release `1.1.120`), read on the list above beside `quote_then_quantifier.txt` and
  `backslash_in_a_quote.txt`. *Why our lists missed it:* none held an empty quote before a quantified `\E`.
  *Landed (2026-12-16, `PGEN-REGEX-PCRE2-0100`, release `1.1.120`, contract `1.1.123`; with `REGEX-0169`'s repair, `ENGINE-UNIVERSAL-SERVICES.152`).*
  One condition in one rule. Instructions retired per parse (`docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py`, three optimized
  whole-crate probes in one run, `preserved_probes/regex_perf_probe_r1116_07c20d0b`, `_r1119_08adadd9` and `_r1120_940ef55f`), on the
  oracle's patterns without a backslash and with one: +0.00 % and +0.04 % against `1.1.119`; +26.7 % and +35.4 % against `1.1.116`, as
  before. The ten short forms stay within 0.1 %. The timed A/B was not run; recorded on `REGEX-0160`.
  - [x] **REPRODUCE / ISSUE** — `\Q\E\E+` on the kept probes of `1.1.116` (refused) to `1.1.119` (accepted); `pcre2test` 10.47: error 109.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `quoted_run_lone_backslash` (`grammars/regex.ebnf`), one character and an `\E` ahead. WHY: it did
    not ask that the backslash begins no `\E`, and no list held an empty quote before a quantified `\E`.
  - [x] **ADDRESSED (verified)** — the 29 texts read as PCRE2 reads them under the default profile; lock test
    `regex_release_1_1_120_reads_the_rows_of_its_ledger_entries`, 31 rows.
  - [x] **NO REGRESSION** — 6,939 texts on the kept probe of `1.1.119` and on this release's, both profiles: the ten texts move, no other verdict
    and no tree; certificate, nine runs: `UNKNOWN=0 fully_certified=true` and `sample_parse_failures=0` (spf=0) in each, each of the 37
    declarations held in every run; six stress runs of 1,500 samples without a refused sample; the fresh whole-crate generator
    re-emits the parser byte-identically; all eleven generated parsers re-derive byte-identically. Battery on the whole crate:
    library suite `1548 passed; 0 failed; 38 ignored`, each of the ten regex lock tests ran once; oracle gate `2309/2285/24/0`; shape
    contract, integration contract, equivalence, family status and book gates passed; formal closure green; the duality hunt refused 0
    of 6,300 regex samples; `clippy_on_rust_change` clean; the `ast_pipeline` binary's tests `45 passed; 0 failed; 0 ignored`.
  - [x] **LOCKSTEP** — contract `1.1.123`, the regex book (changelog, *Quoted Literals*), the platform book's *Parser Families*, the user guide, the
    ledger, `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — grammar only; no engine code and no other grammar moves.
- **Part 2, `REGEX-0168` (`PGEN-RGX-0097`): the documents named an API that is gone.** Embedding API `2.0.0` moved the regex calls and
  fields; the regex contract, the API's own contract, the user guide, the reporting protocol, the VHDL contract and four pages
  of the regex book kept the old names, and the CI gate asked for four of them, so it held them in place. Corrected 2026-12-16
  (`PGEN-REGEX-PCRE2-0099`). The contract's example is now code that the family's tests compile and run
  (`rust/src/families/regex.rs`, `published_calls`), a test holds both documents to it, and another refuses the removed names.
  - [x] **REPRODUCE / ISSUE** — the contract's example read beside the code: `embedding_api::parse_regex_default_result` and two contract fields
    do not exist; a grep found the four removed names in nine documents and four asserts of `rust/scripts/ci_workflow_local_gate.sh`.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: the documents' current sections, left as they were by embedding API `2.0.0`
    (`PGEN-ENGINE-UNIVERSAL-SERVICES-0168`). WHY unseen: the gate asserted the old names, and no example was compiled.
  - [x] **ADDRESSED (verified)** — `cargo test --lib published_calls`: 3 passed. Its first run was RED on one name left in the contract's own
    new note, so the check bites; reworded, GREEN.
  - [x] **NO REGRESSION** — `cargo test --lib regex_`: 126 passed, 0 failed; `parser_embedding`: 24 passed, 0 failed. The code added is a test module:
    no parser, grammar or engine byte moves, so every generated parser stays byte-identical. `bash -n` on the gate; its own run is
    part of the mirror before the push.
  - [x] **LOCKSTEP** — the documents above, `CHANGES.md`, the platform book's regex row, `docs/TASK_TREE.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — N/A: no capability added.
- **Part 3, `done` 2026-12-17 (`PGEN-REGEX-PCRE2-0105`): the regex book's Rust is compiled, as the two SystemVerilog books' is** (`SV-CORPUS-GRAD.13c.2v.37`). The book holds 39
  Rust blocks on 21 pages, typed by hand and run by nothing. Read beside the code while part 2 was written, `public-api.md`
  alone is wrong in four things: `RegexParser::new` takes an arena too, `ParseContent::Json` is `Shaped` with another value type,
  `UnexpectedToken`'s `found` is a character, and two variants of `ParseError` are missing. Owed: every block either rendered from a
  file that the tests compile or marked as no code to copy, and each wrong page corrected. After the sixteenth slice: a
  wrong page misleads a consumer, a wrong verdict is worse.
  **Done.** `rust/src/families/regex/book_calls.rs` holds 16 regions and their tests; a page names a region, and the book build writes it there (`scripts/book_snippets.py`). 22 pages changed. Eight blocks of type definitions went: they stood
  beside the code and were wrong, so the page has a table and one program that runs. *Parse-Content Variants*, *Public API Surface* and *Walking the AST* are written anew around the one fact the old pages missed: a pattern's tree is one JSON value under one node.
  - [x] **REPRODUCE / ISSUE** — `git grep -c '```rust' docs/regex_parser_book/src`: 39 blocks on 21 pages; `RegexParser::new(input, logger)` of *Public API Surface* against `pub fn new(input, arena, logger)` of the generated parser.
  - [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: the pages under `docs/regex_parser_book/src`; WHY: code typed into a page has no reader but a person. `git ls-files docs/regex_parser_book rust/src/families/regex.rs` lists no source that a page took its code from, and no gate read a block.
  - [x] **ADDRESSED (verified)** — `python3 -I scripts/book_snippets.py check`: `book-snippets: OK (1 book)`, its self-test refuses a block typed by hand, a marker without its region and a region shown nowhere; `cargo test --lib families::regex::book_calls`: `12 passed; 0 failed`.
  - [x] **NO REGRESSION** — no grammar, no emission source and no generated file is among the files changed, so every generated parser stays byte-identical; the family's other five tests pass with them, and the book gates pass.
  - [x] **LOCKSTEP** — the regex book, the regex contract, the ledger, the user guide, *Parser Families*, `CHANGES.md`.
  - [x] **NEUTRALITY TIER** — N/A: no capability of the engine; the script knows books and regions, no family's rule.
- **Part 4, `REGEX-0169` repaired 2026-12-16 (`PGEN-ENGINE-UNIVERSAL-SERVICES-0222`), released with `1.1.120`; `REGEX-0170` DONE 2026-12-17 with `1.1.121` (`PGEN-REGEX-PCRE2-0103`): the nesting ceiling
  can be passed, and the caller's stack had no bound.**
  RGX asked (01:33 UTC) how much of the calling thread's stack a parse may use. Read in `rust/src/families/regex.rs`: two
  scans of the pattern's text decide before the parse, and both lose count of groups. `([)]` repeated reads as 2 levels at any
  depth, so the parse stays on the caller's stack; `(\Q)\E` repeated, or `(#)` and a line end under `x`, reads as 1 in both
  scans, so it passes the ceiling of 250 too. The other way, 251 comments `(?#\)` are refused as 251 levels. **A model of the
  scans says so (`rust/target/routed_in_5/g24/nest_model.py`); no parser was run, RGX was timing.** The test of `REGEX-0084`
  nests plain groups alone.
  **Run by RGX on `1.1.117` the same night** (debug build at `5b86e2934`, through `Regex::compile`, caller threads of 512 KB, 2 MB and 8 MB; it
  moves a deep parse to a stack of 128 MB, so these are verdicts and no reading of a small stack). Each pattern is the opening
  N times, `a`, N closings, at N = 3, 12, 100, 249, 300, 520, 1500 and 5000; no run ended the process.

  | Opening | Accepted beyond 250 | Refused |
  |---|---|---|
  | `(\Q)\E`; `(?x)` then `(#)` and a line end; `(?<=\Q)\E` | 300 | 520 and more |
  | `(?=\Q)\E`; `(?>\Q)\Ea(?i)b`; `(?(?=a)\Q)\E\|` | 300, 520 | 1500 and more |
  | `([)]`; `(` | none | 300 and more, as intended |
  | `((?#\)` | none | 249 already, where PCRE2 counts 249 groups: a false refusal |

  So the ceiling is passed in fact, a wrong verdict beside the risk; the engine's 4,096 frames end it between 300 and 520
  levels or between 520 and 1500, by the construct. A tenth pattern is refused by RGX's own compiler and says nothing here. RGX runs
  the list again after the repair. *The abort was run by PGEN
  at 02:00 UTC* on `1.1.119`: a scratch program linked to the debug library, the published dump call on a thread of a given stack, one
  child process per text (`rust/target/routed_in_5/g24/stack/small.rs`; levels 4, 12, 30, 100, 250, 300).

  | Opening | 2 MiB | 8 MiB |
  |---|---|---|
  | `([)]` | ends the process at 100 and 250; 300 refused | at 250; 300 refused |
  | `(\Q)\E`, `(#)` and a line end, `(?=\Q)\E`, `(?>\Q)\Ea(?i)b`, `(?(?=a)\Q)\E\|` | from 100 | from 250 |
  | `(?<=\Q)\E` | from 30 | from 250 |
  | `(` | at 250, which the ceiling allows | never |

  The last row is a second cause, and no family's alone: the dump is encoded on the calling thread (`ENGINE-UNIVERSAL-SERVICES.152`).
  **Order changed by this (2026-12-16):** release `1.1.120` is now `REGEX-0167` and `REGEX-0169` alone, before the push that was to carry
  `1.1.118` and `1.1.119`, so that nothing newer is published with either. The engine's emission change, with `REGEX-0166` and the
  rest of the sixteenth slice, becomes `1.1.121`: it owes the SystemVerilog chain, and a crash does not wait for that.
  1. *Run it in release too*, with the bound below; the debug run is the table above.
  2. *The repair's direction:* a second reader of the pattern's text is wrong by construction: it has to follow quotes, classes,
     comments and options as the grammar does. The depth of open groups is a thing the parse knows; PCRE2 counts it there too
     (error 119). The choice of the stack must err to the safe side: an estimate that is never below the real depth, or the
     stack that is really left, asked by the engine for every family.
     *Read for the design (2026-12-16, 02:02 UTC; nothing built):* (a) the recursion guard already refuses cleanly on a thread
     whose extent it knows, and samples from a depth scaled to it; so the inline route needs the calling thread's extent recorded, read
     from the system, and no new guard. (b) The stack is chosen by a need that is never too small: the count of every `(` and `[` in the
     text, closings ignored, times a measured cost per level, against what the calling thread has left; where the system does not say,
     the parse takes its own thread. (c) The limit of 250 is then a verdict alone and belongs to the grammar. PCRE2 counts in
     `parse_regex` and answers error 119 at the next item while more than 250 groups are open: every group counts, an assertion that
     is a condition counts beside its conditional, an option setting `(?i)`, a comment and a class do not. The grammar can ask it with
     `scope_kind_depth_below`, as the extended class does for 15, if one scope per group costs little; `xmode_push` opens one only
     where `x` is in force. Its speed is read before it is chosen.
  3. *Then the bound:* stack used on the calling thread, debug and release, over the widest form at each inline depth; stated
     in `rust/docs/EMBEDDING_API_CONTRACT.md` and held by a test on a thread of that size.
     *From RGX (its message after 01:35 UTC, its own figures):* its scan had the flaw of `[)]` too. It now counts every `(` in the
     text, wherever it stands, at 128 KB each and 384 KB more, and parses on a segment of 128 MB where the calling thread has less
     left. The most it measured on the caller's thread in a debug build is 351 KB, for four nested lookbehinds. The count is never
     below the real depth under the default profile, where every construct that nests opens with a `(`. Under `relaxed` it is:
     `extended_class_nested` reads `[` inside `[` with no bound, all behind one `(?[`. A repair by counting has to count `[` too.
  4. *Beside it:* a deeper pattern starts a thread of 64 MiB for each call since embedding API `2.0.0`, where one worker was kept
     before. RGX measured about 15 microseconds for such a stack on its side. To be read when the repair is designed.
  5. *Repaired (2026-12-16):* the abort and the bound, steps 1 to 3 and (a) and (b) above, as `ENGINE-UNIVERSAL-SERVICES.152` records. *Owed:* (c),
     the limit as the grammar's own count, split off as `REGEX-0170`: it changes every group's rule, the release after does that
     anyway, and no process ends by it. RGX lists both verdicts as known differences until then.
  6. *With (c), from RGX (2026-12-16):* the stack a call names counts groups side by side, so `()` 10,001 times named 156 MiB, which
     it does not need. It is limited to 64 MiB, the thread it would get instead. When the grammar refuses the 251st open group,
     the count can be limited near 250: about 4 MiB in release, and such a pattern stays on a main thread of 8 MiB.
  7. *Design for (c), read in the grammar on 2026-12-16, nothing built:* one scope of one kind for each group, opened at its parenthesis and
     closed at its end, with `scope_kind_depth_below` on the opening. A second scope beside today's would break the option `x`: a
     group pushes and pops the option's scope when one is ON TOP (`current_scope_is`), and a group's own scope would stand there. So the
     two become one: the group's scope holds the facts of `x`, `n` and `J`, and `xmode_push?` and `xmode_pop?` leave some 25 rules. A
     conditional opens one for itself and its assertion another, as PCRE2 counts them; a setting `(?i)`, a comment and a class open none. The
     depth is asked where PCRE2 asks it, at the item AFTER the opening, so `(` 250 times and then `()` is refused although the last
     group is empty. Read before it is chosen: the instructions for each group against `1.1.120`, beside the two attempts that go.
  8. *The baseline and a candidate, 2026-12-16.* `artifacts/regex_pcre2_fidelity/nesting/limit.py PROBE` writes 49 constructs and 34 inner texts
     at the limit, 332 texts, and asks PCRE2 with its library's limit of 250 (`pcre2test` by itself uses 220). Release `1.1.120`: 32 differ, 30
     of them valid patterns refused, because the scan takes nearly every `(` for a group. The candidate of design 7 (a scratch grammar on the
     interpreter; the limit set to 20 on both sides, since the interpreter stops at 2,000 nested rules): first 3 differed, `(?x:`,
     `(?^:` and `(?^x:`, whose groups were not counted. *Cause:* the engine, not the candidate: a remembered reading brought back the scopes of the
     place where it was first read (`MEMO-STORE-SOUNDNESS.5`, opened by this). With that leaf's repair in a scratch copy: 0 of 332. So (c) depends
     on it.
  9. *The whole candidate of `1.1.121` on the interpreter* (design 7, part 6 below, `ENGINE-UNIVERSAL-SERVICES.135` part 5 and the bar of `DEFINE`), beside
     today's grammar: of the oracle's 1,938 distinct patterns five are newly refused under the default profile, each refused by PCRE2; no tree
     moves, and `relaxed` reads all of them as before. Of the 5,001 other texts of the tracked lists 19 are newly refused under the default
     profile and four of those under `relaxed` (a name that reads `true` or `false` asked for in another case), each refused by PCRE2; no
     tree moves. Not built: the parser, the certificate, the speed.
- **Part 6, `REGEX-0171`, DONE 2026-12-17, release `1.1.121` (`PGEN-REGEX-PCRE2-0103`): under `relaxed`, the time to refuse a nested pattern can double with each level.** Found 2026-12-16
  while reading the nesting limit (c): the interpreter did not come back from `(?(DEFINE)` nested 251 times. *Swept* with
  `artifacts/regex_pcre2_fidelity/nesting/growth.py` on the probe of `1.1.119`: 637 refused shapes of 18 levels, both profiles; 35 slow, every
  one under `relaxed`, from four constructs (the ledger has the figures and the releases). *Cause:* a nested group read in two
  alternatives is read 2^n times when the text is refused further in, because the two open different scopes before the group and a
  group reads the options in force from its scope: two different readings, which no memo can share (the repair of the engine leaf
  `MEMO-STORE-SOUNDNESS.6`, found on the way, was tried and changes nothing here). *To do:* one reading for each construct under `relaxed`;
  then the sweep again, at 18 levels and at 30, on the release's own probe, and the sweep joins the release's checks. *A rule for this grammar
  from now on:* no two alternatives of one rule read the same nested pattern. *The candidate, read on the interpreter the same day:* `DEFINE`
  is no name for `relaxed`, the judged lookbehinds belong to the default profile and the kept ones to `relaxed`, and a verb does not begin `(*scs:(`.
  The sweep at 7 and 13 levels finds 35 growing forms in today's grammar, the same as on the built parser, and none in the candidate.
- **RELEASED 2026-12-17: `1.1.121`, contract `1.1.124` (`PGEN-REGEX-PCRE2-0103`).** Twenty-five entries of the ledger closed (`REGEX-0173` with the capstone `.4`; `REGEX-0174`, RGX's report of the last evening; `REGEX-0175` to `REGEX-0187`, part 9): `REGEX-0133`, `0136`, `0151`, `0152`, `0161`, `0163` (its last form), `0166`, `0170`, `0171`, `0172`. Of PCRE2's own 2,309 patterns 2,308 are
  read as PCRE2 reads them; the one left is an embedded code block, a feature of this grammar. Open: `REGEX-0160`, `0168`.
  - [x] **REPRODUCE / ISSUE** — the lists of the entries on the kept probe of `1.1.120`, each text with the answer of `pcre2test` 10.47: 1007 texts of twenty-one entries (21 of them use Unicode 17.0 and have the answer of 10.48), 332 at the nesting limit (32 differ), 637 refused shapes of 18 levels (35 slow).
  - [x] **ROOT CAUSE (WHY + WHERE)** — for each entry in its ledger row, read with `--interpret-parse` and the trace; the engine's share under `ENGINE-UNIVERSAL-SERVICES.154`. In this family: `validate_nesting` read the pattern's text a second time (`rust/src/families/regex.rs`), and two alternatives of `relaxed` read the same nested pattern (`grammars/regex.ebnf`).
  - [x] **ADDRESSED (verified)** — lock test `regex_release_1_1_121_reads_the_rows_of_its_ledger_entries`; `limit.py`: 0 of 332 differ; `growth.py`: 0 of 637 slow.
  - [x] **NO REGRESSION** — The certificate holds in nine runs (no profile named, `pcre2`, `relaxed`; seeds 0, 7 and 42): `total=599 proof=138 witness=461 UNKNOWN=0 fully_certified=true` under the default profile and `total=610 proof=156 witness=454 UNKNOWN=0 fully_certified=true` under `relaxed`, with no refused sample (spf=0). Six closed-loop runs of 1,500 samples keep it. 637 shapes of a nested refusal at 20 levels, under both profiles: none is slow. Stack: Read by painting the stack of the calling thread: 7,771 texts through a debug build of this release, every form of group at up to 64 levels among them, and none uses more than is asked for, at most two thirds of it. A release build of the candidate before the last thirteen repairs used at most 27 % of its own, on 7,427 texts. Speed: Instructions per parse, counted on two probes of one build profile: +28.1 % against `1.1.120` on the oracle's patterns without a backslash and +19.1 % on those with one; against `1.1.116` +62.3 % and +61.1 %. By construct, against `1.1.120`: `a` +9.5 %, `[a-z]` +7.2 %, `(a)` +26 %, `(?<n>a)` +40 %, `(a)\1` +15 %, `(?<n>a)\k<n>` +36 %, `(a)(?(1)b|c)` +24 %, `(a)(?(R1)b)` +120 %, `(?J)a` -8.7 %. The time of a parse still grows in proportion to the length: a class of 800 members takes 8.4 times what one of 100 takes (`1.1.116`: 7.7), an extended class of 800 operands 7.5 times. In nested groups it grows with the square of the depth, as in every release before, up to the limit of 250 levels: 200 groups take 1.2 ms (`1.1.116`: 0.8 ms). The bound of the speed gate, +1.0 %, stays unmet (`REGEX-0160`): functionality comes first, speed is a later step.
  - [x] **LOCKSTEP** — contract `1.1.124` with its table of the trees that change, the regex book, the platform book's *Parser Families*, the user guide, the ledger, the done-bar register, `CHANGES.md`, `docs/TASK_TREE.md`, `MEMORY.md`.
  - [x] **NEUTRALITY TIER** — the grammar asks neutral questions of the engine; the family's scan of the text is gone.
- **The rehearsal of `1.1.121`** (2026-12-16, a scratch copy of the tree with every script of the release applied, `g24/rc`):
  - *The scan of the text goes* (`REGEX-0170`), and with it the hook `pre_check`, which no other family used: a limit belongs to the grammar. `MAX_NESTING_DEPTH` stays as a fact, and a test holds it equal to what the
    parser does, in ten forms under both profiles. PCRE2 draws the line at the same place in all ten; a conditional counts for itself and once more for its assertion.
  - *The stack a pattern names* counts no more than 251 openings (without an extended class), so ten thousand groups side by side name about 4 MiB in release and stay on a main thread. *One message changes:* the refusal of the 251st
    group no longer says "nesting exceeds": it is the parser's own diagnostic, at its position. `PARSE-DIAGNOSTICS.4` and `.6` own the words.
  - *The rows of five entries*, 341 texts, read in eight PCRE2 readings, which agree on each row: `REGEX-0133` (48), `-0136` (36), `-0161` (190), `-0166` (28) and `-0172` (39). Today's grammar gives 126 of them another verdict than PCRE2, the
    candidate none. Three lists are new: the lookbehinds, the ends of a range and the numbers.
  - *The moves the release plans and no other,* read on the interpreter: of the oracle's 1,938 patterns two trees differ under the default profile and three under `relaxed`, each with `(?(R)…)` beside a group named `R`. Of the 5,001 other
    texts the trees that move hold such a condition, or a range that ends in a letter escape; four texts more are refused, `(?(R1)a)` and its kind, the last form of `REGEX-0163`.
  - *The generated parser,* built alone (a debug build, at most 6.8 GB in the compiler): the sweep for growing forms finds none of 637 at 18 and at 120 levels, the sweep at the limit none of 332 apart from PCRE2, and 49
    constructs nested up to 5,000 deep end no process. `relaxed` accepts 251 levels of an alphabetic group, `(*plb:`: it takes the last for a verb whose name it does not know, as it did. 252 are refused.
  - *The library suite on it:* 1,383 tests pass and 18 fail. Seventeen need what this copy does not have, the other families' parsers and this release's version and manifest. One held a wrong value under `relaxed`, a group number of twenty digits
    read as 0 (part 7). Before that run, the 23 rows that older tests kept as "PCRE2 refuses it and this release does not yet" had been found refused, each with PCRE2's reason, and stand now among the refused. No such row is left.
  - *The certificate and the oracle* (the candidate `c10`, the same day, its own debug probe): nine certificate runs of nine fully certified, `UNKNOWN=0`, no refused sample (`total=568` by default, `583` under `relaxed`);
    six stress runs of 1,500 samples with none refused. The oracle reads `2309/2308/1/0`: 23 of the 24 differences close, each with PCRE2's error, and the one left is an embedded code block, a published feature. Of 6,939 stored texts 52 default
    and 5 `relaxed` verdicts move against `1.1.120`, every one to PCRE2's side; the trees that move hold a condition beside a group `R`, or a letter escape at an end of a range.
  - *The refusal of the 251st group names the limit and its place again* (`ENGINE-UNIVERSAL-SERVICES.156`), which the removed scan had done.
  - *Owed:* the same readings on the release's own probe, and the speed.
- **Part 7, `REGEX-0172`, DONE 2026-12-17, release `1.1.121`: a number that does not fit its field becomes 0.** Found 2026-12-16 reading the trees of `(?(R99999999999999999999)a)`. `\19999999999999999999` is a valid
  octal escape and returns a back reference to group 0; `(a)\99999999999999999999` is accepted; a `VERSION` condition has no limit, where PCRE2 reads at most 1000. *Cause:* the grammar's own directive,
  `str::parse::<usize>().unwrap_or(0)`, on three rules that take any run of digits. *The candidate:* at most nine digits for `\NN`, at most nineteen in a field of 64 bits for the long numbers of `relaxed`, and a rule for "at most 1000". (Its first form took nine digits for `relaxed` too, and so moved the trees of `\g6666666666` and `(?(R8000000000)a)` with no reason; read in the stored texts the same day and taken back.)
  39 texts in eight PCRE2 readings: seven verdicts and five trees were wrong, none is. `relaxed` refuses 13 texts that it kept; each held the number 0 for another one, or a version above 1000. *Asked of the other grammars:* only `grammars/return_annotation.ebnf` has the directive
  with a default, and there `-> $99999999999999999999` would mean `$1`: to be read with `ENGINE-UNIVERSAL-SERVICES.155`, which owns arguments that fail without a word.
- **Part 8, `REGEX-0174`, DONE 2026-12-17, release `1.1.121` (`PGEN-REGEX-PCRE2-0103`): nothing behind a direct `(*ACCEPT)`, `(*FAIL)` or `(*F)` counts for the length of a lookbehind.** RGX's report `PGEN-RGX-0099` of the evening of 2026-12-16, read on
  `1.1.117`: `(?<=a(*ACCEPT)b*)c` and twelve more texts are refused and PCRE2 compiles them.
  - *Root cause, read with `--interpret-parse` and the trace:* `quant_base_judged` refuses `*`, `+` and `{n,}` while a lookbehind is open, since `1.1.117`. `1.1.121` judges the finished tree with `@tree_measure`, whose table knew the three
    verbs already, and the early check refused before the table was asked. The check stays, because the sample generator cannot ask the finished tree.
  - *Repair in the grammar:* the rule `lookbehind_ended` behind a verb says that the lookbehind is over for the early check; the next alternative, group or lookbehind sets it again. `@tree_measure` decides alone there.
  - *A second fault, found by asking PCRE2 for quantified verbs, in no release:* `(?<=a(*ACCEPT){1}b*)c` is refused by PCRE2 (125), because a verb with a quantifier stands in a group of its own, and the candidate accepted it. The engine let a
    node of an `ends` row end its sequence even where the node is repeated. Now a repeated one ends nothing outside its repetition (`rust/src/ast_pipeline/tree_measure.rs`, unit rows on the neutral test grammar).
  - *Read:* 234 patterns of `lookbehind_ended_by_a_verb.txt` and 2,709 shapes against PCRE2 10.47 and 10.48, no difference by default; `relaxed` accepts each text that the default accepts.
- **Part 9, `REGEX-0175` to `REGEX-0187`, DONE 2026-12-17, release `1.1.121` (`PGEN-REGEX-PCRE2-0103`): seven faults that random patterns show, an eighth beside them, a wrong tree that PCRE2's compiled code shows, and four faults that narrow alphabets show.** PCRE2's own 2,309 patterns and its thirty test inputs hold none of them. Found before the
  release's commit by editing PCRE2's patterns at random and by writing short strings at random, each text asked of `pcre2test` 10.47 with and without UTF and read by both profiles.
  - *Compared:* 1,600,000 random patterns were asked of `pcre2test` 10.47, with and without UTF, and of both profiles: 400,000 each of PCRE2's own patterns edited, of short strings over the whole syntax, of strings over the pieces of one construct, and of strings over the pieces of two. PCRE2 compiles 517,801 of them. The default profile gives PCRE2's verdict on 1,596,462, and each of the other 3,538 is decided: 3,377 compile in the 16-bit or the 32-bit library or with 10.50, 101 compile only as bytes, 56 hold an embedded code block, 2 are too large for every library (error 120) and 2 hold `\N{U+ }`. `relaxed` refuses none that the default profile accepts.
  - *Refused wrongly, both profiles:* an option setting with nothing behind its hyphen, `(?i-)a` (`0175`); a raw control character in a nested class (`0178`); a quantifier on `[[:<:]]` in a lookbehind (`0180`).
  - *Accepted wrongly, default profile, kept by `relaxed`:* a class range with a class at an end, `[A-[:foo:]]`, `[[:digit:]-\d]` (`0176`, a regression of `1.1.117`: the deleted checker in Rust had refused them); `\K` in a scan-substring
    group and in a condition's assertion (`0177`); `\c` before a raw tab or line end (`0179`); two demands on the mode or the width that no library meets together, `\N{U+41}\x{110000}`,
    `(*UTF8)(*UTF16)`, `(*TURKISH_CASING)(*CASELESS_RESTRICT)`, and `(?<nä>\x{110000})`, which the last run of 100,000 edited patterns showed (`0181`); `\C` in a lookbehind after `(*UTF8)` or `(*UTF16)` (`0182`), found asking PCRE2 what a stated width excludes.
  - *A wrong tree, both profiles, in every release measured:* the full stop of a quoted run that a quantifier follows, `\Qa.b\E+` (`0183`). No verdict shows it. Found by writing each tree back as a pattern that leaves nothing open (every literal as a code point,
    every quantifier as `{m,n}`, no quote, no comment) and comparing the code PCRE2 compiles for the two texts. Each tree was written back as a pattern that leaves nothing open (every literal as a code point, every quantifier as `{m,n}`, no quote, no comment), and the code PCRE2 compiles for the two texts was compared: 165,395 texts under the default profile and 165,395 under `relaxed`, PCRE2's thirty test inputs among them. Under the default profile all 57,808 trees compared give the same code. Under `relaxed` 57,590 do; PCRE2 refuses the text of 18,024, and 473 keep a reading that this profile documents. A text with an embedded code block, which PCRE2 does not compile, has nothing to compare (7 and 8), and a pattern too large for the 8-bit library was not compared (11 and 7).
  - *From narrow alphabets* (five, each of the pieces of one construct: classes, extended classes, quotes, groups, lookbehinds; 20,000 texts a run): `[^-z-a]` accepted, because `^` was read a second time as a member (`0184`, a
    regression of `1.1.117`); a call that returns groups in a lookbehind accepted (`0185`); a lookbehind behind `(*F)` in a lookbehind refused (`0186`, the rest of `0174`). From the pieces of two constructs (210 ordered pairs): a comment in front of a condition's assertion refused (`0187`). The wide random strings hold too few of one construct to show them. With all repairs in: 400,000 texts from one construct and 400,000 from two, no fault.
  - *Root cause:* one for each, in its ledger row; all thirteen in `grammars/regex.ebnf`, read with `--interpret-parse`.
  - *Held by* the lock test: 322 texts, each asked of eight PCRE2 readings, 158 of them with a wrong verdict in `1.1.120`. No tree of an accepted text moves but those of `0183`.
  - *Decided, no defect:* a text that only a byte reading compiles, `[é-ç]`, because the parser reads characters; an extended class in a lookbehind, which 10.47 refuses by a defect that 10.48 repaired (its change log, #961); and `\N{U+ }`, a code point with no digit, which stays refused. PCRE2 (10.47, 10.48, 10.50) refuses `\N{U+}` and `\x{ }` (178) and compiles that one as U+0000: `check_escape` skips the blanks of
    `\x{` before it looks for a missing digit, and those behind `U+` only after it. A pattern whose compiled code is too large, error 120, stays accepted: that limit comes from how the library was built (its link size).
  - *The second table* repeats the rows of the first, because `@tree_measure` has no way to say "that table and one row more". Owed, with the next change of the engine (`ENGINE-UNIVERSAL-SERVICES.163`): a key that names the other table.
  - *The sample generator* does not ask for the facts a pattern lacks, and wrote `(*UTF32)(*UTF16)`. It draws one width and one casing option now; the others have a witness each.
  - *Owed, scheduled with `ROUTED-IN-6`, the next slice (`PGEN-REGEX-PCRE2-0104`):* the two comparisons, of verdicts and of trees, as tracked tools.
- **Part 11, `done` 2026-12-17 (`PGEN-REGEX-PCRE2-0107`; documents only): what a consumer of `1.1.117` meets in `1.1.121`, in one place.** `1.1.117` is the last published release, so RGX takes four releases at once, and the list of rows it was sent held those of `1.1.121` only; RGX asked for the lookbehinds of `1.1.118` (`REGEX-0143`). Both parsers then read 12,957 texts, and the trees and verdicts were compared: 497 are refused now, each refused by `pcre2test` 10.48 in the three readings asked; 18 are accepted now, each compiled by PCRE2; `relaxed` keeps 473 of the 497; four kinds of trees move.
  The contract holds the result (*From release 1.1.117 to 1.1.121 in one step*) and the regex book shows it. RGX's question whether a bare string atom is always one character is answered there as a promise: yes, and `"."` alone has a meaning of its own (392 different atoms, no exception). Two sentences of the book that called every bare string literal text are corrected.
- **Part 10, `todo`, to be ledger `REGEX-0188`: a verb name of more than 65,535 characters is accepted, and no PCRE2 library compiles it.** Found 2026-12-17 while a question of RGX was measured (its corpus rows `testinput9:259`, `:285` and `testinput10:466`). `(*MARK:…)`, `(*:…)`, `(*PRUNE:…)`,
  `(*THEN:…)`, `(*COMMIT:…)`, `(*ACCEPT:…)` and `(*FAIL:…)` with a name of 65,536 characters: `1.1.121` accepts each, and `pcre2test` 10.48 refuses each in its three widths (176). At 65,535 the 32-bit library compiles it. *Cause:* `directive_payload_required` and `directive_payload_simple` repeat without a bound.
  *Repair:* the bound on both, 65,535 characters, with a row on each side of it for every verb; `relaxed` keeps the longer name. *Schedule:* the next regex release. The ledger row is written right after CI mirror run 21, whose status gates read the ledger.
  *Written 2026-12-17, not compiled:* both payload rules are bounded at 65,535, with a lookahead for the closing `)`, and a rule of `relaxed` alone takes any length. Nine verb spellings with names of 0, 1, 255, 256, 65,535 and 65,536 characters under both profiles, 104 questions through the interpreter: no verdict is wrong, and every tree that `1.1.121` gives stays. The generator writes samples for
  both rules, and the parser reads them.
  **Not a fault, and said to RGX:** names of 256 to 65,535 characters. The 8-bit library alone refuses them (its field has 8 bits; in the 16-bit library the whole pattern soon gets too large, 120), and the grammar accepts what one library compiles. The same holds for a group name of 65 to 128 characters that takes
  more than 128 bytes. A consumer that follows the 8-bit library judges both itself.
  *2026-12-18, RGX on `1.1.121`:* four of the eight rows where its corpus still differs from `pcre2test` 10.47 are these readings, measured again on the release probe, all four accepted under both profiles. `testinput9:259` and `:285` and `testinput10:466` are verb names of 256 bytes (256 characters, then 255 and 255). `testinput10:497` is a group name of 128 characters and 129 bytes (RGX counted 129 and 130); the 8-bit library refuses it (148), and the grammar allows 128 code points (`REGEX-0103`, the contract's section of that entry). *Asked of RGX, its answer decides:* whether the default profile should give the 8-bit library's verdict on both limits (the pinned oracle, 10.47, is that library), a narrowing announced in the contract and shipped in the regex release after the engine change; or whether RGX keeps its own checks and nothing changes.
  *Decided 2026-12-18, on RGX's answer* (its patterns are always UTF-8, it has no 16-bit or 32-bit mode, its oracle is the 8-bit library): the default profile gives the 8-bit library's verdict. A group name of more than 128 bytes is refused (148), and so is a verb name of more than 255 bytes (176). `relaxed` keeps today's reading: 128 code points, verb names to any length. This reverses the reading that `REGEX-0103` chose, a narrowing of the default profile, and it rides part 10 (`REGEX-0188`) in the regex release after the engine change. *Owed before it is written:*
  - How the grammar counts the bytes of a name: a predicate on the span's length in bytes, or the run written over UTF-8 classes. Measured first, and no new engine capability unless the grammar cannot say it.
  - The rows on each side: 128 and 129 bytes with one two-byte letter; 255 and 256 bytes for every verb spelling, with and without UTF; PCRE2's own tests `testinput9:259`, `:285`, `testinput10:466`, `:497`.
  - What a reversal of a reading owes: the whole bank, every contract sentence that states the old limit (`REGEX-0103`'s section of the contract), both readers, and a test whose expected value moves.
  - RGX removes its own checks when its pin moves.
- **Part 5, `todo`: the size of the built parser.** RGX reads its release binary at 8.8 MB with `1.1.106` and 23.9 MB with `1.1.117`, machine
  code 7.6 and 21.8 MB, `regex_parser.rs` 43.5 and 77.5 MB. Our records of the source: 79.0 MB at `1.1.116`, 77.5 at `1.1.117`, 82.9 at
  `1.1.118`, 84.5 at `1.1.119`; so what RGX sees came between `1.1.106` and `1.1.116`. Not attributed: owed is the machine code
  per release and per rule, then the construct that adds it. After part 4; no reduction is promised. *2026-12-16:* the source is attributed and an emission that writes 37.5 % less of it is
  tested in a scratch copy, `ENGINE-UNIVERSAL-SERVICES.153`; it goes with `1.1.121`. What it does to the machine code is not measured yet.
- **RGX's timing of `Regex::compile` (its message of 01:33 UTC, its own figures):** with nothing mapped per call, `1.1.117` against `1.1.106`
  reads -0.9 % and -0.6 % over 8 patterns and 12 rounds; its parse phase +0.8 %. The 13.7 % and 15.6 % it reads as shipped come
  from two stacks of 64 MB that RGX maps per compile, which it repairs on its side.
- **RGX adopted `1.1.117`** on 2026-12-16 (its commit `9b55e74`, its message of about 02:55 UTC): its PCRE2 corpus reads 12,881 of 12,890, the rows it
  read before; no wrong match caused by the parser. It skips `1.1.118` and `1.1.119` and waits for `1.1.120`.
- **Asked by RGX, answered the same hour:** the regex grammar declares no refusal clause; `PARSE-DIAGNOSTICS.4` and `.6` own it. RGX
  words its common cases itself and does not read our message text.
- **Tier.** FAMILY.
