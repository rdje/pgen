# Embedding API Contract (Rust)

## Purpose
Provide a stable, versioned surface for external projects embedding PGEN annotation parsing and selected grammar parsing (for example, HDL frontends and regex tooling) without depending on internal parser/AST implementation details.

Root-level parser-family handoff docs (`PGEN_*_PARSER_INTEGRATION_CONTRACT.md`) layer family-specific integration guidance on top of this general API contract.

## Stable Module
- Rust module: `pgen::embedding_api`
- Contract metadata API:
  - `embedding_api_contract() -> EmbeddingApiContract`
  - `parser_embedding_api_contract() -> ParserEmbeddingApiContract`
- Parse API:
  - host-oriented convenience grammar entry points — since `2.0.0` they live beside the family
    that owns them, under `pgen::families::<family>::embed` (the neutral API names no language):
    - `pgen::families::systemverilog::embed::parse_systemverilog_2017(...)` / `_2023(...)`
    - `pgen::families::vhdl::embed::parse_vhdl_1076_2019(...)`
    - `pgen::families::regex::embed::parse_regex_default(...)`
    - `pgen::families::json::embed::parse_json_rfc_8259(...)` / `parse_json_rfc_4627(...)`, and the two `*_ast_dump` forms
    - plus `*_with_limits`, `*_result`, `*_with_limits_result` variants
  - host-oriented convenience grammar AST-dump entry points (same modules):
    - `parse_systemverilog_2017_ast_dump(...)` / `_2023_ast_dump(...)`
    - `parse_vhdl_1076_2019_ast_dump(...)`
    - `parse_regex_default_ast_dump(...)`
    - plus `*_ast_dump_with_limits` variants
  - idiomatic Rust `Result` surface:
    - `parse_annotation_result(family, backend, input) -> Result<(), ParseDiagnostic>`
    - `parse_annotation_with_limits_result(family, backend, input, limits) -> Result<(), ParseDiagnostic>`
    - `parse_grammar_profile_result(grammar, profile, input) -> Result<(), ParseDiagnostic>`
    - `parse_grammar_profile_with_limits_result(grammar, profile, input, limits) -> Result<(), ParseDiagnostic>`
    - `parse_grammar_profile_ast_dump_result(grammar, profile, input, options) -> Result<AstDumpPayload, ParseDiagnostic>`
    - `parse_grammar_profile_ast_dump_with_limits_result(grammar, profile, input, limits, options) -> Result<AstDumpPayload, ParseDiagnostic>`
  - deterministic structured outcome surface:
  - `parse_annotation(family, backend, input) -> ParseOutcome`
  - `parse_annotation_with_limits(family, backend, input, limits) -> ParseOutcome`
  - `parse_grammar_profile(grammar, profile, input) -> GrammarParseOutcome`
  - `parse_grammar_profile_with_limits(grammar, profile, input, limits) -> GrammarParseOutcome`
  - `parse_grammar_profile_ast_dump(grammar, profile, input, options) -> GrammarAstDumpOutcome`
  - `parse_grammar_profile_ast_dump_with_limits(grammar, profile, input, limits, options) -> GrammarAstDumpOutcome`
  - language-neutral named string surface:
    - `parse_annotation_named(family_name, backend_name, input) -> NamedAnnotationParseOutcome`
    - `parse_annotation_named_with_limits(...) -> NamedAnnotationParseOutcome`
    - `parse_grammar_profile_named(grammar_name, profile_name, input) -> NamedGrammarParseOutcome`
    - `parse_grammar_profile_named_with_limits(...) -> NamedGrammarParseOutcome`
    - `parse_grammar_profile_ast_dump_named(grammar_name, profile_name, input, options) -> NamedGrammarAstDumpOutcome`
    - `parse_grammar_profile_ast_dump_named_with_limits(...) -> NamedGrammarAstDumpOutcome`
- Parse limits type:
  - `ParseLimits { max_input_bytes }`
  - default via `ParseLimits::default()`
  - default bound constant: `EMBEDDING_API_DEFAULT_MAX_INPUT_BYTES` (`1_048_576`)
- AST dump options type:
  - `AstDumpOptions { pretty, max_ast_bytes }`
  - default via `AstDumpOptions::default()`

## Versioning
- Contract version constant: `EMBEDDING_API_VERSION = "2.4.3"` (this line read `2.0.0` through `2.1.0` — corrected
  forward 2026-10-18)
  - `2.4.3` (2026-12-22, `ANNOTATION-CONTRACT.16`): a defect fix of the bootstrap backend, which now gives the generated
    backend's verdict on every return template, measured on 2,393 templates of the tracked grammars and a corpus of
    the language's edges. `parse_annotation` on `AnnotationFamily::Return` with `ParserBackend::Bootstrap` refuses
    (`E_PARSE_FAILURE`) what `grammars/return_annotation.ebnf` refuses: a key that is neither an identifier nor a
    string (`{a-b: 1}`, `{1: 2}`), an accessor after an extraction or a spread (`$2::first.x`, `$1**.a`), an extraction
    after an accessor or a parenthesis (`$1.a::2`, `($1)::2`), a `\` before a quote (`"a\"b"`; the grammar's strings
    have no escapes), a spread of a literal (`[1*]`, `[{a: 1}*]`), `$1::01`. It accepts what the grammar accepts: white
    space and comments between the tokens of a reference (`$1 . a`, `$ 1`, `$ text`, `$1 /* c */`), `$1::2***`, and a
    string whose last character is `\` (`["a\", $1]`). The generated backend is unchanged; no signature or dump byte
    changes.
  - `2.4.2` (2026-12-22, `ANNOTATION-CONTRACT.15`): a defect fix, the same on both backends. `parse_annotation` on
    `AnnotationFamily::Return` refuses (`E_PARSE_FAILURE`) a template whose number literal or index does not fit:
    `{n: 9223372036854775808}`, `{n: 1.0e400}`, `$99999999999999999999`, `$1::99999999999999999999*`. The generated
    backend now reads the tree it parsed, as the pipeline's template loader does; until `2.4.1` it only parsed, and
    accepted these. The bootstrap backend reads the template grammar's two number shapes only: `1e3` is refused and
    `inf` is an identifier, as on the generated backend. Every template whose numbers fit keeps its verdict. No
    signature, tree or dump byte changes.
  - `2.4.1` (2026-12-16, `ENGINE-UNIVERSAL-SERVICES.152`): a deep AST dump no longer ends the host process (ledger
    `SV-0141`, `SVPP-0076`, `VHDL-0009`, `REGEX-0169`). The dump is encoded on the stack the parse ran on; until `2.4.0` the
    tree was handed to the calling thread and copied, written and freed there by recursion. No signature, verdict, tree or
    dump byte changes.
  - `2.4.0` (2026-11-11, `SV-CORPUS-GRAD.13c.2v.39`): additive. `systemverilog` and `systemverilog_preprocessor` publish
    their contract identity in `parser_embedding_api_contract().family_contracts`, as `regex` has since `2.0.0`: the
    integration contract version, the parser release, the AST-dump schema, the generated artifact and its environment
    override. A consumer compares the schema its walker was written for with
    `family_contracts["<family>"].ast_dump_schema_version` and refuses a mismatch; through `2.3.0` that comparison had
    nothing to read for these two families. Each family's values are constants of its own component, held equal to
    its contract document's Contract Identity block by a test and by `SVPP-CONTRACT-REFERENCE`. No parse, verdict or
    AST changes.
  - `2.3.0` (2026-11-05, `SV-CORPUS-GRAD.13c.2v.23`, with `systemverilog_preprocessor` release `1.0.12`): additive,
    `read_grammar_refusal_named(grammar, profile, input) -> Result<Option<GrammarRefusal>, ParseDiagnostic>`: the clause a
    grammar's `@refusal` rules name for an input it refused, read in a second pass over the same bytes. An unknown
    grammar or profile is the same `ParseDiagnostic` as a parse's; `Ok(None)` when no rule matches or the grammar declares
    none. It costs one more parse and never changes a verdict. No parse, verdict or AST changes.
  - `2.2.0` (2026-10-18, `SV-CORPUS-GRAD.13c.2v.16`, with `systemverilog_preprocessor` release `1.0.9`): TWO families
    now declare the same profile spellings — the SystemVerilog preprocessor reads the SystemVerilog family's editions
    (`sv_2017`, `sv_2023`, `sv_2023_tolerant`, `verilog_2005` and their aliases). (1) `GrammarParseOutcome` and
    `GrammarAstDumpOutcome` read their `profile` back WITHIN their own `grammar`; the wire shape is unchanged, and an
    unprofiled family's outcome now round-trips (its `null` profile had no family to resolve in). Without this an SV
    outcome naming `"sv_2023"` would not read back. (2) The family-less `GrammarProfile::from_str` keeps its rule — a
    spelling must resolve in exactly one family — so a SystemVerilog edition's spelling is AMBIGUOUS there, the
    diagnostic naming both families; resolve within the family (`GrammarFamily::from_str("systemverilog")?
    .profile("sv_2023")?`), the documented form since `2.0.0`. ⚠️ A behaviour change for a caller of the family-less
    form with one of those spellings; no parse, verdict or AST changes, and every named entry point is unaffected
    (it takes the grammar with the profile).
  - `2.1.0` (2026-09-30, `ENGINE-UNIVERSAL-SERVICES.73`): the SystemVerilog standard-library bundle is embedded in
    the binary; `PGEN_PARSER_LIBS_DIR` is the one override and refuses by name (additive, and a corrected behaviour —
    a missing bundle had been a silent `Ok`).
  - `2.0.0` (2026-09-28, `ENGINE-UNIVERSAL-SERVICES.112` slice 3): **the API is DERIVED from the
    registry and names no language** — a BREAKING Rust-surface change, wire-compatible for JSON
    consumers. `GrammarFamily` and `GrammarProfile` are resolved values, not enums: obtain them with
    `GrammarFamily::from_str("systemverilog")` / `GrammarFamily::registered()` and
    `family.profile("sv_2017")` / `family.default_profile()`; the enum variants
    (`GrammarFamily::SystemVerilog`, `GrammarProfile::Sv2017`, …) are gone, and so is the
    undocumented `sv` family spelling. Every profile spelling comes from the grammar's own
    `@profiles` / `@profile_alias` / `@default_profile` (the VHDL and regex grammars now declare
    `vhdl_1076_2019` and `regex_default` themselves); a spelling the grammar does not declare is
    `E_UNSUPPORTED_PROFILE`. `ParserEmbeddingApiContract` (schema `2` → `3`): `supported_grammars` /
    `supported_profiles` / `profile_matrix` are every registered downstream family and its declared
    profiles; the three `supports_<family>_generated_backend` flags are `generated_backends`
    (family → `true`, registration IS the backend); the eight `regex_*` fields are
    `family_contracts["regex"]` (a `FamilyContract` the regex family module publishes). The
    per-family convenience entry points moved to `pgen::families::<family>::embed` (one line each
    over the generic API). A family whose artifact is not compiled in is UNREGISTERED — it does not
    resolve (`E_INVALID_ARGUMENT`), where `1.x` reported `E_BACKEND_UNAVAILABLE` for a known family.
    Every parse still runs on a dedicated parse thread with the host-derived stack reservation
    (the Stack-Robustness Contract), now as the registry's neutral default for every family.
    On the wire nothing moved for a declared profile: `"grammar": "systemverilog"`, `"profile": "sv_2017"`;
    the one visible difference is that a RESOLVED profile carries its grammar's canonical spelling, so a
    typed regex outcome reads `"profile": "pcre2"` where 1.x wrote the API's own `regex_default`
    (the string-named outcomes still echo the requested spelling).
  - `1.3.6` (2026-09-0x, `ENGINE-UNIVERSAL-SERVICES.87`(d)): the dedicated stack reservation derived in both directions (see the SV contract).
  - `1.3.5` (2026-08-31, `ENGINE-UNIVERSAL-SERVICES.69`(a)): backward-compatible change to how the
    dedicated parse thread's stack reservation DEFAULT is chosen. It was a compiled-in 256 MiB —
    the last literal `.65` left standing, and the one the recursion ceiling is derived FROM. It is
    now derived from the host:

    ```text
    reservation = min( 256 MiB , max( 96 MiB , physical_memory / 64 ) )
    ```

    ⭐ **The share is chosen so `256 MiB × 64 = 16 GiB`**, i.e. the law returns the historic
    literal EXACTLY on a 16 GiB host. ⇒ **no host at or above 16 GiB sees any change to its accept
    set** (measured on a 24 GiB host: `reservation_bytes=268435456`, byte-identical to before); a
    host in the 6–16 GiB band is no longer handed a per-parse stack it may not be able to afford;
    below ~6 GiB the 96 MiB usability floor dominates as it always did.

    ⛔⛔ **THE OTHER HALF OF THAT SENTENCE, STATED PLAINLY — ON A HOST BELOW 16 GiB THE ACCEPT SET
    NARROWS, PROPORTIONALLY.** The first draft of this entry described the effect only as a
    benefit, which was one-sided. The accept boundary is LINEAR in the reservation (measured,
    18.82 nesting levels per MiB, flat to 0.14 %), so an 8 GiB host resolving 128 MiB accepts
    **≈2 410** nested casts where a 16 GiB host accepts **4 813**. ⇒ **the same input can parse on
    one host and be refused on a smaller one** — as a bounded `E_PARSE_FAILURE` with the ceiling
    label, never a crash. That is the capability mandate working as specified (the limit is the
    host's RAM), but if you need a host-independent accept set, pin `PGEN_PARSE_STACK_BYTES` to
    one value across your fleet and CI. ⚠️ Scale context: no file in the 16 336-file tracked
    corpus approaches the boundary (p99.9 bracket nesting is 8).

    `PGEN_PARSE_STACK_BYTES` still overrides and is still honoured down to the floor and up without
    limit. New: `parseability_probe --stack-reservation` prints the resolved reservation and its
    PROVENANCE — `operator_override`, `host_memory_derived`, or `reference_fallback` (the host's
    memory could not be read, so the fixed reference stands; an unreadable `sysctl` is never
    allowed to become an outage). Three provenances that a single integer used to hide.

    ⚠️ **The derivation is PER-PARSE.** This API spawns one dedicated thread per call, so `N`
    concurrent maximally-deep parses can commit up to `N/64` of host memory. Set
    `PGEN_PARSE_STACK_BYTES` smaller if you run high parse concurrency.

    ⚠️ **Only the DOWNWARD half of the capability mandate has landed.** A host LARGER than 16 GiB
    is capped at the reference rather than accepting deeper input, because raising the reservation
    moves the depth at which the recursion ceiling is crossed and crossing cost was then quadratic in
    depth (`ENGINE-UNIVERSAL-SERVICES.68`, lifted in December 2026); `ENGINE-UNIVERSAL-SERVICES.87` owns lifting the cap.
    ⚠️ **And the `1/64` share is a POLICY, not a proof** — deriving it needs the total process
    footprint at full stack spend, which `ENGINE-UNIVERSAL-SERVICES.84` records as not yet
    attributed. A bound with an unmeasured term is not a bound, so none is claimed.

    ⛔ No API surface, schema or accept-set change on a 16 GiB-or-larger host, and the generated
    artifacts are byte-identical — the derivation lives in `dedicated_parse_stack`, not in codegen.
  - `1.3.4` (2026-08-30, `ENGINE-UNIVERSAL-SERVICES.79`): backward-compatible fix that RESTORES
    `1.3.1`'s own guarantee at every reservation. The Stack-Robustness Contract below promises
    the host process is **never** aborted by a parser stack overflow, in either build mode.
    That held at the 256 MiB default and stopped holding the moment a host used the documented
    `PGEN_PARSE_STACK_BYTES` knob: the guard took its FIRST stack sample at a compiled-in
    **4 096 frames** whatever the reservation, while `MIN_DEDICATED_PARSE_STACK_BYTES` (96 MiB,
    the value every smaller request is clamped UP to) makes only 90 MiB spendable and reaching
    4 096 frames costs **99–113 MiB** in debug. Measured before the fix, debug probe at the
    floor: a **642-byte** SystemVerilog file (300 nested parens) gave
    `fatal runtime error: stack overflow, aborting`, **rc 134**, in 0.5 s — 7 of 9 ladder rungs
    aborted. After: every one is a clean `rc 1` refusal naming its cause and depth.
    ⛔ **Backward-compatible in three specific senses.** (i) **No API surface change** — no type,
    function, code or field moves, and `EMBEDDING_API_SCHEMA_VERSION` stays `2`. (ii) **No
    accept-set change at the shipped default** — the fix scales the first-sample depth by the
    reservation's share of the 256 MiB default, so at the default the factor is exactly 1 and
    every parse samples at precisely the depth it did before; the generated artifacts are
    byte-identical, because the scaling lives in the engine's `RecursionGuard` and not in
    codegen. (iii) **Strictly safer off the default** — at a smaller reservation the guard now
    refuses where it previously aborted, and the hard ceiling kept by a thread of unknown extent
    moves DOWN with the reservation, never up.
    ⚠️ **What is NOT closed** — updated 2026-08-30, because the census below SUPERSEDED the single
    number this paragraph used to quote. The safety margin is INVARIANT in the reservation, and the DEBUG census is now MEASURED for **9 of 11** cells (`ENGINE-UNIVERSAL-SERVICES.79`(a) slice 1, `-0145`): per-frame cost spans **1 961 B** (`rtl_const_expr`) to **29 046 B** (`verilog_2005`), a **≈15×** spread across families.
    The margin at the default is `budget ÷ (4 096 × B/frame)`: **2.12× at its tightest**
    (`verilog_2005`), 2.4–2.5× for the other two SystemVerilog profiles, and **11.7×–31.3× for every
    non-SystemVerilog family measured** — SystemVerilog is the binding case by a factor of ~5.5.
    ⚠️ Read the per-frame numbers at ±5 %: four independent `sv_2017` readings span 24 559–25 878
    depending on the depth the refusal lands at.
    ✅ **The RELEASE half is measured too** (`ENGINE-UNIVERSAL-SERVICES.79`(a) slice 2b, `-0151`, same
    96 MiB floor so the halves compare directly): `verilog_2005` **3 709 B/frame** ⇒ margin
    **16.57×**, `sv_2023` 3 051 ⇒ 20.14×, `sv_2017` 3 043 ⇒ 20.19×, `systemverilog_preprocessor`
    507 ⇒ 121.18×. ⇒ **the DEBUG build is the binding case by 7.83×** (2.12× against 16.57× at the
    binding cell), **SystemVerilog is the binding family in BOTH build modes**, and ⛔ **the
    build-mode ratio is NOT one constant** — the three SystemVerilog profiles agree to 1.042×
    (7.83–8.16×) while `systemverilog_preprocessor` reads 10.33×, so a release figure cannot be
    derived from a debug one. ⭐ Release `sv_2017` lands **0.9–1.3 %** from the 3 071–3 083
    `ENGINE-UNIVERSAL-SERVICES.69`(d) measured on a different harness, shape and reservation.
    ⚠️ Nine of twenty-two cells stay unmeasured and each names its reason: `vhdl` and the five
    cheap-frame families in release are bounded by cost — a cell is reached at
    `budget ÷ bytes_per_frame` frames and crossing is Θ(depth²)
    (`ENGINE-UNIVERSAL-SERVICES.68`), with one release attempt costing 1.17 GB of peak RSS on an
    8 KB input (`ENGINE-UNIVERSAL-SERVICES.84`) — and `regex` by
    `ENGINE-UNIVERSAL-SERVICES.82`. ⭐ Those are the cells with the WIDEST margins: cheap frames
    make a cell expensive to measure and safe to run, so the instrument is cheapest exactly where
    the risk is highest.
  - `1.3.3` (2026-08-28, `ENGINE-UNIVERSAL-SERVICES.61`(a)): backward-compatible DIAGNOSTIC fix.
    A rejection from a parse that contacted the 4096-frame recursion ceiling now **says so**.
    `1.3.1` made crossing the ceiling clean and `1.3.2` made it bounded; both left the message
    itself naming the wrong cause — the ceiling refusal is backtracked away like any other
    failing alternative, so an embedder received `Parser did not consume full input at position
    0` about input that is **syntactically well-formed** (neither IEEE 1800 nor IEEE 1076 bounds
    expression nesting depth). Censused on both released families, that message contained **0 of
    the 5** terms a consumer would search for (`depth`, `ceiling`, `limit`, `nest`,
    `recursion`); it now contains **5 of 5**. Engine-level and grammar-agnostic — every family's
    `parse_full`/`parse_full_from` inherits it.
    ⛔ **Backward-compatible in three specific senses, all of them deliberate:**
    (i) the published diagnostic **code set is unchanged** — an over-ceiling rejection is still
    `E_PARSE_FAILURE`, because a new code would silently stop matching every embedder arm that
    branches on that one today (the more legible design, priced and declined);
    (ii) the label **wraps** the original diagnostic rather than replacing it, so the reported
    surface position is byte-identical and anything parsing `at position N` out of the message
    keeps working;
    (iii) **no accept-set change** — the label is composed on the failure path only, and the
    accept boundary is unmoved (SystemVerilog 322 accept / 323 reject; VHDL 681 / 682, both
    identical to the pre-change measurement).
    A new `ParseError::RecursionCeilingContacted` variant carries the frame `ceiling` and the
    refusal `events` as typed fields for embedders who want the distinction without string
    matching. Schema stays `2`; struct shapes unchanged.
    ⚠️ It is a **contact** report, not a causal proof — the guard can refuse a branch that was
    going to be abandoned anyway — and the wording is conditional for that reason. The ceiling
    still rejects conforming source; whether 4096 frames is the right location for it is
    `ENGINE-UNIVERSAL-SERVICES.61`(b).
  - `1.3.2` (2026-08-21, `ENGINE-UNIVERSAL-SERVICES.43`): backward-compatible fix completing
    `1.3.1` — crossing the 4096-frame recursion ceiling now returns its clean `E_PARSE_FAILURE`
    diagnostic in **bounded time**. `1.3.1` guaranteed the host's stack; it did not bound the
    parse, and crossing the ceiling had come to mean an unbounded search rather than a
    rejection (measured on the shipped SV parser: 315 nested parens accepted in 0.16 s, 320
    returned no result in 30 s). Root cause and fix are engine-level and grammar-agnostic —
    see the Stack-Robustness Contract section below. No API surface, struct-shape or schema
    change (schema stays `2`); no accept-set change — a sub-ceiling control is accepted at
    exactly the same depth as before.
  - `1.3.1` (2026-07-22, `SV-CORPUS-GRAD.8c.3`): backward-compatible stack-robustness fix —
    SystemVerilog and VHDL grammar-family parses now run on a dedicated 256 MiB-stack thread,
    so over-deep recursion surfaces as a clean `E_PARSE_FAILURE` diagnostic (the engine's
    4096-frame recursion ceiling) instead of a host-process stack-overflow SIGABRT (measured:
    a ~400-deep parenthesized SV expression — ≈4 KB of text — hard-aborted a release embedder
    at the default 8 MB main stack). See the Stack-Robustness Contract section below. The regex
    path is unchanged (it keeps its own RGX-0085 dedicated worker + nesting pre-check). Schema
    version unchanged at `2`; struct shapes unchanged.
  - `1.3.0` (2026-07-02, `VERILOG-2005-PROFILE.2`): backward-compatible addition of the
    `verilog_2005` SystemVerilog profile to `GrammarProfile` / `supported_profiles` / `profile_matrix`
    (schema version unchanged at `2`; struct shape unchanged). The profile is registered and
    selectable; its strict IEEE-1364-2005 subset enforcement on the SV grammar is being hardened
    incrementally (tracked by the `VERILOG-2005-PROFILE` task tree).
- Schema version constant: `EMBEDDING_API_SCHEMA_VERSION = 2`
- Compatibility rules:
  - Major version bump: breaking API or behavioral contract change.
  - Minor/Patch bump: backward-compatible additions/fixes.

## Stable Types
Annotation API:
- `AnnotationFamily`: `return | semantic`
- `ParserBackend`: `bootstrap | generated`
- `ParseStatus`: `success | failure`
- `ParseOutcome`: includes API version, parser family, backend, status, optional diagnostic.
- `ParseDiagnostic`: stable `code` + human-readable `message` + optional `location`.
  - `location.byte_offset`
  - `location.line`
  - `location.column`

Grammar parser API:
- `GrammarFamily`: a resolved registered family (`GrammarFamily::registered()` lists them; every
  downstream parser the build compiled in — today `systemverilog`, `vhdl`, `regex`, `json`,
  `rtl_const_expr`, `rtl_frontend`, `systemverilog_preprocessor`, and `scratch` when built).
- `GrammarProfile`: a resolved profile of a family — its grammar's declared `@profiles` value,
  reached through `@profile_alias` and `@default_profile` (`sv_2017 | sv_2023 | verilog_2005` for
  SystemVerilog, `vhdl_1076_2019` for VHDL, `pcre2 | relaxed` for regex with `regex_default` an
  alias of `pcre2`; a family declaring no profiles has one unprofiled dialect, serialised as `null`).
  Since `2.2.0` `systemverilog_preprocessor` declares the SystemVerilog editions too (`sv_2017` default, `sv_2023`,
  `sv_2023_tolerant`, `verilog_2005`, the same aliases), so a profile is resolved WITHIN its family.
  A grammar may state that one profile includes another (`@profile_includes`,
  `ENGINE-UNIVERSAL-SERVICES.149`; today `relaxed` includes `pcre2` for regex). The API then reads a text
  that the requested profile refuses once more under the included one: an accepting second reading is the
  outcome, and when both refuse the diagnostics are those of the requested profile. No signature and no
  type changes; a refused text costs two parses under such a profile and an accepted one costs one.
- `FamilyContract`: a family's published downstream contract identity (`family_contracts`).
  - `verilog_2005` (aliases `1364-2005` / `ieee1364-2005` / `ieee_1364_2005`) is a strict IEEE
    1364-2005 (Verilog) parsing profile on the SystemVerilog grammar: it rides the `sv_2017` baseline
    of shared core constructs and rejects SV-only constructs. Subset enforcement is being completed
    incrementally (see the `VERILOG-2005-PROFILE` task tree); today it gates `class_declaration`.
  - `PROFILE-ALIAS.2` (2026-07-07, SURFACE-NEUTRAL maintenance note): the SystemVerilog alias
    spellings this enum's `FromStr` accepts (`2017` / `ieee1800-2017` / `ieee_1800_2017`, the
    `2023` group, the `1364-2005` group) are now DECLARED BY THE GRAMMAR (`@profile_alias` in
    `grammars/systemverilog.ebnf`) and carried by the generated parser itself (a sorted
    `GRAMMAR_PROFILE_ALIASES` constant + case-insensitive resolution inside `set_grammar_profile`).
    The typed `FromStr` spellings remain part of THIS contract and are drift-gated: a features-on
    test (`grammar_profile_from_str_matches_the_artifact_declared_alias_map`) asserts the enum
    resolves every grammar-declared spelling to the declared canonical profile, so the two
    surfaces cannot silently diverge. No accepted spelling changed; no version bump.
- `InputOwnershipModel`: `borrowed_str`
- `ParseSessionModel`: `stateless_per_call`
- `GrammarParseOutcome`: includes API version, grammar, profile, status, optional diagnostic.
- `GrammarAstDumpOutcome`: includes API version, grammar, profile, status, optional diagnostic, optional `ast_dump`.
- `NamedAnnotationParseOutcome`: structured result preserving caller-provided family/backend strings.
- `NamedGrammarParseOutcome`: structured result preserving caller-provided grammar/profile strings.
- `NamedGrammarAstDumpOutcome`: structured AST-dump result preserving caller-provided grammar/profile strings.
- `AstDumpPayload`: canonical JSON payload string + truncation metadata:
  - `dump_json`
  - `truncated`
  - `full_bytes`
  - `emitted_bytes`
- `ParserEmbeddingApiContract`: stable profile matrix + backend availability flags + integration invariants.
  - includes `profile_matrix` for per-grammar profile lookup.
  - includes stable machine-localizable diagnostic field names via `stable_diagnostic_location_fields`.
  - includes zero-copy/session invariants:
    - `input_ownership_model=borrowed_str`
    - `parse_session_model=stateless_per_call`
      - this is a host-API/session guarantee, not a claim that the generated parser implementation is internally stateless
      - generated parser instances remain stateful during a call and may carry mutable per-instance state such as parse cursor, memoization, recursion guards, and semantic-runtime state
      - callers should still treat every public parse entrypoint invocation as an independent parse session
    - `zero_copy_input_boundary=true`
  - publishes stable parser diagnostic code set via `stable_diagnostic_codes`.
  - `generated_backends`: `true` for every registered family; a family that is not compiled in has no entry.
  - `family_contracts`: the contract identity of each family that publishes one (`regex`, `systemverilog`,
    `systemverilog_preprocessor`), by family name. The fields of a `FamilyContract`:
    - `integration_contract_version`
    - `parser_release_version`
    - `ast_dump_schema_version`
    - `generated_backend_required_feature`
    - `generated_backend_required_artifact`
    - `generated_backend_env_override`
    - `frontend_json_artifact`
    - `frontend_json_role`
  - **The regex fields before `2.0.0`.** This list named them until 2026-12-16, and no release note of the regex parser
    said that they had moved (RGX's report `PGEN-RGX-0097`, ledger `REGEX-0168`):

    | before `2.0.0` | since `2.0.0` |
    |---|---|
    | `supports_regex_generated_backend` | `generated_backends["regex"]` |
    | `regex_integration_contract_version` | `family_contracts["regex"].integration_contract_version` |
    | `regex_parser_release_version` | `family_contracts["regex"].parser_release_version` |
    | `regex_ast_dump_schema_version` | `family_contracts["regex"].ast_dump_schema_version` |
    | `regex_generated_backend_…` and `regex_frontend_json_…` | the fields of the same name without `regex_` |
    | `pgen::embedding_api::parse_regex_default…` | `pgen::families::regex::embed::parse_regex_default…` |

## Diagnostic Code Contract
- `E_BACKEND_UNAVAILABLE`: generated backend requested without `generated_parsers` feature.
- `E_PARSE_FAILURE`: selected backend failed to parse the provided input.
- `E_INPUT_TOO_LARGE`: input exceeds `max_input_bytes` parse limit.
- `E_INVALID_LIMITS`: invalid limit configuration (for example `max_input_bytes == 0`).
- `E_INVALID_ARGUMENT`: unknown family/backend/grammar/profile value in named string APIs.
- `E_UNSUPPORTED_PROFILE`: grammar/profile mismatch (for example `vhdl_1076_2019` used with `systemverilog` grammar entry point).
- When the selected backend can localize a parse failure precisely, `ParseDiagnostic.location` is part of the stable diagnostic payload.
- Generated regex parse failures are expected to populate that location object.

## Determinism Contract
- `embedding_api_contract().deterministic_by_default` is `true`.
- Parsing uses deterministic execution paths and no random sampling.
- AST dump payloads are recursively canonicalized by JSON key order before encoding.

## Input-Bound Contract
- `parse_annotation(...)` uses `ParseLimits::default()` and enforces bounded input size.
- Embedders can override the bound per call via `parse_annotation_with_limits(...)`.
- `parse_grammar_profile(...)` uses the same default bounded input behavior.
- Embedders can override the bound per call via `parse_grammar_profile_with_limits(...)`.
- The bound is measured in raw input bytes.

## Stack-Robustness Contract (`SV-CORPUS-GRAD.8c.3`)
- The generated parsers ask the host stack a question at a compiled-in **4 096 frames**; a
  ceiling only protects the host if the thread it runs on has enough real stack to REACH that
  question (measured for SystemVerilog: **≈3.08 KB/frame release, 25.3–28.4 KB/frame debug**
  ⇒ ≈12 MB / ≈99–113 MB of stack needed — more than the 8 MB default main stack, far more than
  typical host worker threads).
  ⛔ **THE ≈2 KB / ≈17 KB PAIR THIS LINE USED TO QUOTE IS A 2026-07 READING AND IT MOVED**
  (`ENGINE-UNIVERSAL-SERVICES.78`/`.79`, re-measured with the depth probe's own instrument). It
  is quoted here only as the figure the original `1.3.1` argument was built on. ⚠️ The costs
  above are SystemVerilog's; VHDL and the other eight families are unmeasured.
- ⭐ **Since `ENGINE-UNIVERSAL-SERVICES.79` (`1.3.4`) the depth of that first question is DERIVED
  from the reservation** — `4 096` scaled by the reservation's share of the 256 MiB default,
  never scaled up. Per-frame cost does not depend on the reservation, so the depth the stack can
  carry and the depth of the first sample are both linear in it and their RATIO is invariant:
  a first sample reachable at the default is reachable at every smaller reservation, for every
  family and both build modes, with no per-frame constant in the derivation. Before it, an
  operator who set `PGEN_PARSE_STACK_BYTES` low enough got the SIGABRT this section promises
  cannot happen.
- Therefore every SystemVerilog and VHDL grammar-family parse (`parse_grammar_profile*`,
  the convenience/`_result`/`_ast_dump` wrappers) runs its generated-parser work on a
  dedicated thread with a **256 MiB stack** (virtual reservation, lazily committed;
  spawn-per-call, so concurrent host threads never serialize on a shared worker).
- Guarantee: pathologically deep input (e.g. a ~400-level-nested expression) yields a clean
  `E_PARSE_FAILURE` diagnostic — the host process is **never** aborted by a parser stack
  overflow, in either build mode, **and since `1.3.4` at every reservation rather than only at
  the 256 MiB default**. A worker panic likewise maps to `E_PARSE_FAILURE`
  (`generated <family> parser worker panicked while processing input`).
- ⭐ **And that diagnostic arrives in BOUNDED TIME** (`ENGINE-UNIVERSAL-SERVICES.43`, `1.3.2`).
  A bound that converts into a search is not a bound: for a host parsing machine-generated or
  untrusted input, a few KB of legal-looking text that never returns is a denial of service, and
  it is *harder* to diagnose than the abort `1.3.1` replaced — a crash fails fast and loud, a hang
  holds the caller's thread. The engine's ceiling now behaves as the resource bound it is:
  - a cycle-guard verdict (`Infinite` / `LeftRecursive`) names a blocking FRAME and its failures
    stay out of the packrat cache, because replaying one from a different stack would refuse a
    parse the guard would have allowed;
  - the whole-stack DEPTH ceiling names no frame, and its failures ARE cached, under a **depth
    stamp**: re-entering the same rule at the same position from a deeper stack prunes everything
    the first attempt pruned and possibly more, so a failure at depth `D` holds at every depth
    `>= D`, and that is a condition the cache entry can carry.
  Locked by `parser_embedding_systemverilog_over_ceiling_nesting_fails_in_bounded_time` and its
  VHDL twin (over the ceiling: clean diagnostic within a wall-clock budget) plus
  `parser_embedding_systemverilog_under_ceiling_nesting_still_parses` (under it: still accepted,
  so bounded time cannot be bought by lowering the ceiling).
- **An AST dump has the same guarantee since `2.4.1`** (`ENGINE-UNIVERSAL-SERVICES.152`): it is encoded, and the tree is freed,
  where the parse ran. Only text crosses to the calling thread.
- **The regex family may use the CALLER's stack, and states how much** (since `2.4.1`). A thread for every call costs more than
  a small parse. So a parse and its dump run on the calling thread when that thread has at least

  ```text
  need = min(64 MiB, base + openings x step)        release: base 64 KiB, step 16 KiB      debug: base 256 KiB, step 128 KiB
  ```

  left, and on a new thread of 64 MiB otherwise. `openings` counts every `(` of the pattern, wherever it stands, and at most 251:
  the grammar refuses the 251st open group (since regex release `1.1.121`). When the pattern holds `(?[`, every `[` counts too and
  there is no such limit. The number is never below the real nesting. The limit of 64 MiB is the thread that the
  parse would get instead, so many groups side by side do not name more than that. What is left is the system's own answer (macOS and
  Linux); elsewhere the parse takes its own thread. `need` is the most that is ever used on the calling thread, and a thread
  with less loses nothing but the time of starting one.
  - The constants are `pgen::families::regex::CALLER_STACK_BASE_BYTES` and `CALLER_STACK_BYTES_PER_OPENING`; debug means a
    build with `debug_assertions`. The outcome does not say which way a parse went; the formula does.
  - Measured 2026-12-16 over 6,879 pattern texts and 421 nested forms, the dump included (macOS, arm64, rustc 1.95.0): a
    pattern without `(` uses at most 28 KB in release and 170 KB in debug, each further `(` at most 9 KB and 84 KB. The test
    `a_parse_stays_within_the_stack_it_names` runs the widest forms on a thread that has little more than the stated need. The length of a
    pattern does not matter: 30,000 items in a row use what ten use.
  - "Release" here is an optimised build without `debug_assertions`. A build that has neither optimisation nor `debug_assertions`
    has large frames and the release constants: give its calling thread 8 MiB.
  - While a parse runs there, the recursion guard measures the caller's stack as it measures its own: a pattern beyond
    it is refused with `E_PARSE_FAILURE`, never by the end of the process.

## AST Dump Contract
- AST dump options are provided by `AstDumpOptions`.
  - `pretty=false` emits compact canonical JSON.
  - `pretty=true` emits canonical pretty JSON.
  - `max_ast_bytes=None` is unbounded.
  - `max_ast_bytes=Some(N)` enforces bounded AST dump output (`N >= 1`).
- **The dump is as deep as the tree, and the tree as deep as the input.** A JSON reader with a depth limit refuses a deep one:
  `serde_json::from_str` stops at 128 levels, which a regex reaches at 24 nested groups and a SystemVerilog expression at 18 nested
  parentheses. Read it with `serde_json::Deserializer::disable_recursion_limit` (feature `unbounded_depth`); the book's chapter
  on embedding has the code and each family's number.
- If encoded AST payload exceeds `max_ast_bytes`, AST payload is replaced by deterministic truncation diagnostics JSON envelope:
  - `kind = "pgen_ast_dump_truncation"`
  - `dump_kind = "parser_return_ast"`
  - `max_bytes`
  - `full_bytes`
  - `reason`
- If `max_ast_bytes` is too small to fit truncation diagnostics envelope itself, API returns `E_INVALID_LIMITS`.
- Family-specific AST schema promises are defined in the matching family integration contract.
  - The schema NUMBER a linked parser writes is `family_contracts["<family>"].ast_dump_schema_version` for a family
    that publishes its identity (`regex`; `systemverilog` and `systemverilog_preprocessor` since `2.4.0`). It is not a
    field of `AstDumpPayload`.
  - For regex specifically:
    - schema version is exposed as `parser_embedding_api_contract().family_contracts["regex"].ast_dump_schema_version`
    - the stable schema definition lives in `docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md`

## Grammar Profile Contract (Host-Oriented)
- Stable profile-aware parser entry points exist for host integration:
  - SystemVerilog: `sv_2017`, `sv_2023`
  - VHDL: `vhdl_1076_2019`
  - regex: `regex_default`
- The API enforces grammar/profile compatibility deterministically (`E_UNSUPPORTED_PROFILE` on mismatch).
- Published downstream regex integrations should also use `parser_embedding_api_contract()` to discover:
  - generated-backend availability: `generated_backends["regex"]`
  - regex parser release version: `family_contracts["regex"].parser_release_version`
  - regex integration contract version: `family_contracts["regex"].integration_contract_version`
  - regex generated-backend requirements: `family_contracts["regex"].generated_backend_required_feature`, `…_artifact`
- Downstream bug reports should copy those exact version values from `parser_embedding_api_contract()` rather than inferring them from stale docs or memory.
- Since `2.4.0` the same map carries `systemverilog` and `systemverilog_preprocessor`:
  `parser_embedding_api_contract().family_contracts["systemverilog"]` holds `integration_contract_version`,
  `parser_release_version` and `ast_dump_schema_version`. A family that publishes no identity has no entry; read the
  map with `get`.
- Input is accepted as `&str` and consumed without ownership transfer (zero-copy call boundary).
- Session model is intentionally stateless per-call for deterministic embedding behavior:
  - one input payload per call,
  - structured outcome per call,
  - no hidden mutable global parser session state.

## Gate
- Local/CI gate command:
  - `make -C rust embedding_api_gate`
  - `make -C rust nexsim_parser_embedding_contract_gate`
  - `make -C rust regex_parser_integration_contract_gate`
- Gate runs:
  - bootstrap build tests: `cargo test --lib embedding_api`
  - generated build tests: `cargo test --features generated_parsers --lib embedding_api`
  - Nexsim parser-profile contract subset:
    - `cargo test --lib parser_embedding_`
    - `cargo test --features generated_parsers --lib parser_embedding_`
- Scope note:
  - `embedding_api_gate` now covers the public regex parser/profile surface too.
  - `nexsim_parser_embedding_contract_gate` remains the stricter SV/VHDL host-profile contract slice.
  - `regex_parser_integration_contract_gate` is the downstream-facing regex consumer slice layered on top of the generic embedding API contract.

## Scope Note
- This contract intentionally returns structured parse outcomes instead of exposing internal AST node types. Internal AST representations may evolve as long as contract behavior, versions, and diagnostic codes remain stable.
