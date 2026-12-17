//! PARSE-HARNESS.6.2 — the semantic-directive orchestration isolating suite.
//!
//! # What this is
//!
//! The structural sibling (`PARSE-HARNESS.6.1`, [`crate::parse_harness_combinator_suite`]) proves the
//! grammar-AST interpreter byte-identical to the compile-and-run oracle **per structural combinator**.
//! This module is the second half of the `.6` per-construct coverage: the **semantic-directive
//! orchestration** surface — everything that gates or mutates a parse *outcome* through the semantic
//! store — exercised per construct on small isolating grammars:
//!
//! - `@predicate` gates in every phase (`pre` / `branch` / `post`) that CHANGE the verdict (hit AND miss);
//! - `@emit_fact` + the builtin query vocabulary (`has_fact`, `lacks_fact`, `fact_attribute_equals`,
//!   `fact_count_at_least`, `has_fact_in_current_scope`, `current_scope_is`);
//! - the scope tree (`@open_scope` / `@close_scope`) with verdict-observable scope-local queries;
//! - store rollback under speculation (a losing tournament branch's emissions must not leak — the C3-B
//!   discipline; a failed quantifier iteration's emissions must not leak);
//! - `$reference`-against-content resolution (positional `$N.path`, named/dotted, `.len`, `view: raw`
//!   vs `view: shaped`) in both `@emit_fact` payloads and `@predicate` args;
//! - branch-start inline actions (INLINE-ACTIONS.2 — the WINNING branch's `@emit_fact` fires, the
//!   loser's does not);
//! - `@export_to_library` / `@import_from_library` orchestration (the no-library-configured no-op
//!   parity — the compile-and-run oracle sets no library dirs, so both sides must skip identically);
//! - memoization × store composition (the generated parser's transaction-wraps-memo design re-evaluates
//!   a rule's own gates on every memo hit; since MEMO-STORE-SOUNDNESS.2 the memo is TAINT-GATED with
//!   write-epoch VALIDATION — a store-consulting body's outcome is epoch-stamped and replayable only
//!   while the store is unchanged, so same-position retries after a store change honestly re-parse —
//!   all compositions pinned differentially).
//!
//! For every `(grammar, input)` pair it runs **both** the interpreter
//! ([`interpret_parse`](crate::parse_harness_interpreter::interpret_parse)) and the compile-and-run
//! harness ([`compile_and_parse`] — the real codegen + real runtime, authoritative *by construction*)
//! and asserts byte-identical verdict + `furthest_position` + typed AST, exactly as `.6.1` does (the
//! comparator is shared — one source of truth for "byte-identical").
//!
//! # Report-first, never-panic; deterministic by construction
//!
//! Same architecture as `.6.1`: [`run_semantic_case`] / [`evaluate_all_semantic_cases`] collect
//! divergences into reports (the scouting use); the gate tests assert every report `is_clean()` (the
//! enforcement use). The corpus is a fixed curated input set — no randomness, so determinism is by
//! construction.
//!
//! # Honest scope (`PARSE-HARNESS.md` §21.3)
//!
//! - **Bootstrap facts** (`push_fact_record`, the cross-file veer surface) are out of scope: the
//!   harness `ParseOutcome` API has no bootstrap-facts input on either side.
//! - **Real library I/O** is out of scope: the compile-and-run throwaway main configures no
//!   `library_in_dir`/`library_out_dir`, so the generated helpers return early; the suite pins that
//!   no-op parity (real I/O stays proven by the registry-path SV gates).
//! - **Coverage-delta replay** is a registry/cert surface the interpreter does not implement.
//! - **`@define_predicate` composition** beyond the builtin vocabulary is not exercised (no shipped
//!   grammar uses it); a follow-up case is cheap if it becomes load-bearing.

use std::path::{Path, PathBuf};

use crate::parse_harness::{CompileAndParseOptions, compile_and_parse};
#[cfg(feature = "ebnf_dual_run")]
use crate::parse_harness_combinator_suite::compare;
use crate::parse_harness_combinator_suite::{SampleOutcome, run_on_large_stack};
#[cfg(test)]
use crate::parse_harness_combinator_suite::default_ast_pipeline_bin;

/// The semantic-orchestration construct an isolating grammar exercises. One variant per construct the
/// `.6.2` interpreter orchestration mirror dispatches; the completeness gate test asserts every variant
/// is present in [`SEMANTIC_CASES`], so a construct cannot be silently unmeasured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticConstruct {
    /// A `phase: post` `has_fact` gate — the canonical declare-before-use store gate (hit AND miss).
    PostGate,
    /// A `phase: pre` gate — blocks rule entry before the body runs.
    PreGate,
    /// A `phase: branch` inline predicate — branch-LOCAL: it gates ONLY the alternative it is
    /// attached to (`branch_predicates_for_rule_branch`). HISTORY: until `BRANCH-PREDICATE-LOCALITY.2`
    /// (2026-07-06, session #48) the registry fn `branch_predicates_for_rule` flat-mapped every branch
    /// bucket, FLATTENING an inline branch predicate rule-wide (tool-established, session #47,
    /// scratch-slot trace; the SV `net_declaration` comment documented the workaround). That was a
    /// day-one bug contradicting its introducing commit's (`43bbc43c`) "candidate branch only"
    /// semantics; this case now pins the restored branch-LOCAL semantics differentially.
    BranchGate,
    /// The branch-LOCAL gating idiom (the SV `.b.6.2.2` pattern): each alternative delegates to a
    /// helper rule carrying a `phase: post` gate, so the store flips WHICH branch wins — AST-changing
    /// on the same input.
    BranchSelectionViaGate,
    /// `fact_attribute_equals` — the attribute-refined query (hit + attribute-mismatch miss).
    AttributeGate,
    /// ENGINE-UNIVERSAL-SERVICES.108: a post-gate on the LATEST fact of a kind — the nearest
    /// governing header, re-emitted by every header, decides.
    LatestAttributeGate,
    /// `lacks_fact` — the negative query (accept-when-absent, reject-when-present).
    LacksGate,
    /// `fact_count_at_least` — the counting query (the SV wildcard-import pattern).
    CountGate,
    /// `@open_scope`/`@close_scope` + `has_fact_in_current_scope` — a fact emitted inside a closed
    /// scope is invisible to a same-depth query outside it (verdict-observable scope tree).
    ScopeVisibility,
    /// ENGINE-UNIVERSAL-SERVICES.89: `@fact_kind: { …, visibility: lexical }` — the existence
    /// family reads only the OPEN scopes for such a kind: a `has_fact` post gate outside a closed
    /// region no longer finds the region's fact (the store-wide default would), a sibling region
    /// at the same depth cannot see it either, and a root-level fact stays visible everywhere.
    /// `has_fact_in_current_scope` on a lexical kind is the innermost OPEN scope by identity, so a
    /// closed sibling at the same depth no longer answers it (the depth-keyed reading is the
    /// `store` kind's).
    LexicalScopeVisibility,
    /// ENGINE-UNIVERSAL-SERVICES.133: a NESTING BOUND stated with a count of lexical facts behind
    /// a composed predicate. The opener opens a scope and emits one fact of a
    /// `visibility: lexical` kind into it; the closer closes the scope; a `@predicate_def` that
    /// negates `fact_count_at_least` gates the opener at `phase: pre`. This is the case that
    /// found the generated parser carrying no `@predicate_def` at all. (The cheap way to state
    /// the same bound is [`SemanticConstruct::ScopeKindDepth`].)
    NestingBound,
    /// ENGINE-UNIVERSAL-SERVICES.133: the counting pair over the open scopes,
    /// `scope_kind_depth_at_least` / `scope_kind_depth_below` — how many scopes of one kind are
    /// open. A nesting bound is the second on the construct's opener; scopes side by side do not
    /// count, because a closed scope is not on the chain.
    ScopeKindDepth,
    /// ENGINE-UNIVERSAL-SERVICES.135: `fact_number_at_least`, the number a thing has among its kind, where the
    /// alternatives of a region number alike (facts `open`, `next`, `close` of the region kind).
    FactNumber,
    /// ENGINE-UNIVERSAL-SERVICES.135: `fact_number_from_here_at_least` at `phase: final`: N more than the number where
    /// the rule stands, judged at the end. Registering it reads the store, so it stamps the memo entries around it.
    FactNumberFromHere,
    /// ENGINE-UNIVERSAL-SERVICES.154: `@tree_measure` and `tree_measure_holds` at `phase: final`: a bound on the length
    /// of what a node can stand for, read over the finished tree and through references.
    TreeMeasure,
    /// ENGINE-UNIVERSAL-SERVICES.139: a `@predicate` of `phase: choose`: which of two nodes a rule returns is settled by
    /// the facts of the whole text.
    LateChoice,
    /// ENGINE-UNIVERSAL-SERVICES.133: a COMPOSED PREDICATE with arguments — a `@predicate_def`
    /// whose body joins two primitive calls with `&&` and `!` and reads its two arguments
    /// (`$low`, `$high`), attached as a `post` gate. The generated parser must carry the
    /// definition and bind the call's arguments as the interpreter does.
    ComposedPredicate,
    /// ENGINE-UNIVERSAL-SERVICES.158: `loosely(text, ignored) in [words]`, a name compared without case and without the
    /// characters its language ignores.
    LooseWordList,
    /// ENGINE-UNIVERSAL-SERVICES.144: `builtin_unicode_<CATEGORY>`, one character of a Unicode general category.
    UnicodeCategory,
    /// ENGINE-UNIVERSAL-SERVICES.150: a bare truth word (`yes`, `no`) in the body of a `@predicate_def` and as an
    /// argument of one means what it means in a directive's value.
    ComposedTruthWord,
    /// ENGINE-UNIVERSAL-SERVICES.151: a captured text is never a truth value: a name that reads `True` keeps its spelling.
    CapturedTruthWord,
    /// ENGINE-UNIVERSAL-SERVICES.140: where white space is significant, a captured blank reaches a question as it was read.
    CapturedBlank,
    /// `current_scope_is` — the open-scope kind/name is verdict-observable at rule entry.
    ScopeIs,
    /// C3-B: a successful-but-losing tournament branch's nested `@emit_fact` must NOT persist; the
    /// winning branch's must.
    RollbackLoserBranch,
    /// The zero-length-guard × store composition: a zero-length rule success inside a `*` loop fires
    /// its rule-level effects even though the iteration is structurally discarded.
    ZeroLengthEmit,
    /// Named `$ref` resolution over RAW (un-shaped) rule content — the recursive named-descendant
    /// tree walk (`find_semantic_named_descendant`), on rules WITHOUT a `->`.
    RefRawNamedWalk,
    /// Positional-`$N` resolution in directive payloads — plain `$N`, dotted `$N.name`, and indexed
    /// `$N[M]` — over RAW rule content. HISTORY: until `POSITIONAL-PAYLOAD-REFS.2` (2026-07-06,
    /// session #50) the annotation compiler STRIPPED the `$` sigil (`name: $2` froze as
    /// `RuleReference("2")`), the resolver routed the digit-headed text to the NAMED path, whose
    /// lexer rejects a digit head — positional payload refs could NEVER resolve (tool-established,
    /// session #47; pinned then as the `sem_ref_positional_unresolvable` hard-error parity case).
    /// The fix preserves the sigil for digit-headed refs in the ONE shared payload parser
    /// (`parse_rule_reference`), so the deliberately-built `resolve_positional_semantic_reference`
    /// machinery (SV-EXH-PROOF.3.3.4.a.2) is finally reachable; this case pins the WORKING
    /// semantics differentially.
    RefPositional,
    /// The residual positional hard-error parity pin (the successor of the pre-fix
    /// `sem_ref_positional_unresolvable` case): a dotted segment that walks INTO a
    /// terminal-content element (`$3.word` where position 3 is the literal `"]"` — a `Terminal`
    /// node has no children and the named-descendant walk has nothing to match) still fails
    /// resolution → the directive hard-errors → the rule fails, identically on both
    /// implementations. NOTE (tool-established while re-anchoring, session #50): a positional
    /// element that binds a RULE wraps that rule node in `Alternative` content, and the named walk
    /// SELF-MATCHES the wrapped node's rule name — so `$2.word` on `use := "[" word "]"` RESOLVES
    /// (position 2 is the wrapped `word` itself); only a walk into literal/terminal content is
    /// genuinely dead.
    RefPositionalDeepUnresolvable,
    /// Named/dotted resolution with `view: shaped` against the `->` Json (SEMREF-SHAPED).
    RefShaped,
    /// The `.len` suffix on a resolved reference.
    RefLen,
    /// INLINE-ACTIONS.2: a branch-START `@emit_fact` fires for the WINNING branch only.
    BranchStartEmit,
    /// `@emit_fact` attributes resolved from `$ref`s + `fact_attribute_equals` over them.
    EmitAttributesFromRefs,
    /// `@export_to_library`/`@import_from_library` with no configured library dirs — no-op parity.
    LibraryNoop,
    /// Transaction-wraps-memo: a gated rule re-tried at the same position after a store change must
    /// re-evaluate its own gates fresh (the memo caches the BODY, never the rule's gates).
    MemoGateRetry,
    /// The split-memo failure cache keyed on `(rule, position)` only: an UNANNOTATED wrapper rule over
    /// a store-gated rule fails store-dependently; a same-position retry after a store change must
    /// re-parse fresh. HISTORY: until `MEMO-STORE-SOUNDNESS.2` the failure cache was store-blind and
    /// replayed the STALE failure (valid input rejected — the original pin); the taint gate now
    /// epoch-stamps store-tainted failures and evicts them once the store moves, and this case pins
    /// the SOUND behavior differentially.
    MemoWrapperStaleness,
    /// The SUCCESS-side sibling (`MEMO-STORE-SOUNDNESS.1` finding, `.2` fix): a memo-HIT replays the
    /// cached BODY, whose nested tournament choices were made under the store as it was on FIRST
    /// evaluation — gates re-evaluate fresh, but body CONTENT used to be store-frozen (stale
    /// end-position flipping the verdict; stale tree at equal length). The taint gate epoch-stamps
    /// store-tainted successes too (evicted once the store moves); these cases pin the sound
    /// behavior on both observables.
    MemoSuccessStaleness,
    /// Quoted (String) name args match `$ref`-emitted (Identifier-coerced) fact/scope names
    /// TEXTUALLY. HISTORY: until `FACT-NAME-MATCHING.2` (2026-07-06, session #50) fact-NAME
    /// matching was variant-STRICT (the index keyed on the raw `SemanticRuntimeValue` enum;
    /// `current_scope_is` compared with `==`), so the natural `args: [mode, "special"]` was a
    /// silently dead gate (`has_fact(..., String("special")) → false` WITH the fact present —
    /// the F2 finding) and grammars had to use the unquoted-identifier workaround convention.
    /// Names now normalize to their scalar text ([`FactNameKey`] in the shared index +
    /// `semantic_runtime_values_match` in `current_scope_is`) — the same textual semantics
    /// attribute values always had (`semantic_values_match`); this case pins BOTH unified sites.
    QuotedNameArgTextualMatch,
    /// An `@enum` value-constraint guard (SC-08): codegen splices a membership check on the matched
    /// string directly after the guarded atom's `match_string`/`match_regex`
    /// (`semantic_value_constraint_tokens`, `ast_based_generator.rs`); an out-of-set value REJECTS.
    /// HISTORY: until `STIMULI-SIGNOFF.13.2` (2026-07-08, session #63) the interpreter had NO
    /// value-constraint mirror at all — every SC-08 guard was interpreter-invisible (ACCEPT where
    /// the generated parser REJECTs), the latent divergence class that blocked `@range` grammar
    /// work (`REGEX-PCRE2-FIDELITY.3.16`/`.3.21`). These five cases pin the mirror differentially.
    ValueEnumGuard,
    /// The `@regex` value-constraint guard: the emitted check compiles the payload pattern fresh
    /// per evaluation and requires a FULL match (`find` starting at 0 AND ending at the value's
    /// len) — a prefix or offset match must reject.
    ValueRegexGuard,
    /// The `@range` numeric guard: the matched text must parse as `f64` and lie within the
    /// inclusive bounds — boundary values accept; out-of-range and non-numeric matches reject.
    ValueRangeGuard,
    /// The `@len` guard: the matched text's `chars().count()` must lie within the inclusive bounds.
    ValueLenGuard,
    /// A value-guard rejection is BACKTRACKABLE (an ordinary `Err` through the tournament /
    /// `try_parse` flow, exactly like the emitted guard's early `return Err(create_contextual_error)`):
    /// a guarded alternative that fails its constraint loses to a sibling instead of killing the
    /// parse — and WHICH branch wins is tree-observable via the byte-identical AST comparison.
    ValueGuardBacktrack,
    /// RULE-SPAN-VALUE-CONSTRAINT.2: the general `value_compare` `@predicate` builtin — a value
    /// comparison between two of a rule's RESOLVED captures (`args:[$lhs, <op>, $rhs]`, `<op>` one of
    /// `lt`/`le`/`gt`/`ge`/`eq`/`ne`), uniformly value-oriented via `compare_values`: numeric for all
    /// six ops when both operands parse as `i64` (leading-zeros coerced: `05`==`5`, `05`<`4` false),
    /// deterministic lexical/textual fallback otherwise. A RULE-SPAN (cross-capture) constraint,
    /// distinct from the ATOM-scoped `@range`/`@len`/`@enum`/`@regex` guards above. `post`-phase
    /// failure rejects the rule.
    ValueCompare,
    /// RULE-SPAN-VALUE-CONSTRAINT.2 sibling: a `value_compare` `post`-predicate rejection is
    /// BACKTRACKABLE (the same tournament-`Err` flow as `ValueGuardBacktrack`) — a `value_compare`-
    /// gated alternative that fails its comparison loses to a sibling (verdict still ACCEPT); WHICH
    /// branch wins is pinned by the byte-identical AST comparison.
    ValueCompareBacktrack,
    /// RAWCAP-TRANSFORM-PATH.2: a POSITIONAL (`$N`) raw-view post-predicate on a non-`Or` rule that
    /// ALSO carries a `->` return transform. The transform shadows the rule's `result` with the
    /// shaped Json, so the positional `$N` (which has no slot in a Json object) can ONLY resolve if
    /// codegen captured the RAW body content before the transform. The `Or` path always captured it;
    /// the non-`Or` transform path did NOT until this fix (`needs_positional_raw_post_capture_for_rule`
    /// now gates a non-`Or` raw capture). The sibling `ValueCompare` case proves the SAME positional
    /// `value_compare` WITHOUT a `->` (raw never shadowed — POSITIONAL-PAYLOAD-REFS.2); this case adds
    /// the `->` that used to make it hard-error. Pre-fix: `$N` unresolvable → hard error → REJECT on
    /// both implementations (the un-worked-around `REGEX-PCRE2-FIDELITY.4.3` shape). Post-fix: raw
    /// captured → the comparison decides the verdict, byte-identical interpreter vs oracle.
    ValueCompareUnderTransform,
    /// RULE-SPAN-VALUE-CONSTRAINT.3: the CODE-POINT-coercion sibling builtin
    /// `value_compare_codepoint` — decodes each operand as a single CHARACTER
    /// LITERAL (a bare Unicode scalar or a standard C/Perl char escape: hex
    /// `\xHH`/`\x{H..}`, octal `\o{O..}`/`\NNN`, control `\cX`, named
    /// `\a \b \e \f \n \r \t`, escaped literal `\X`) to its Unicode code point,
    /// then compares the two code points NUMERICALLY. The enabler for
    /// `REGEX-PCRE2-FIDELITY.4.5.c` class-range order (`[z-a]`/`[\x{100}-z]`),
    /// whose raw endpoint spellings a textual/`i64` `value_compare` mis-orders.
    /// An operand that is not a single decodable character literal → `None`
    /// (INAPPLICABLE / non-blocking). `post`-phase failure rejects the rule.
    ValueCompareCodepoint,
    /// FINAL-PHASE-PREDICATE.2: the whole-input `phase: final` gate on a LEGAL
    /// FORWARD REFERENCE — a `has_fact` obligation enqueued at the reference's
    /// rule commit and discharged ONCE at parse completion against the complete
    /// store, so it sees a definition that appears LATER than the reference
    /// (`use a; decl a;`). This is the capability a `post` gate provably cannot
    /// express (a `post has_fact` would fire before the later `decl` and reject
    /// the legal forward reference). The undefined-reference input proves the
    /// obligation genuinely fails the whole parse at completion.
    FinalForwardGate,
    /// FINAL-PHASE-PREDICATE.2: a `phase: final` obligation enqueued inside a
    /// SUCCESSFUL-BUT-LOSING tournament branch must NOT survive to discharge
    /// (the C3-B rollback discipline extended to obligations), while the WINNING
    /// branch's obligation must. Proven by a longest-match tie where the short
    /// branch (which enqueues the obligation) loses to the longer branch (which
    /// does not): the parse ACCEPTs (loser's obligation discarded) — and would
    /// REJECT if the obligation leaked. The shorter-only input pins the winning
    /// branch's obligation actually discharging (REJECT: the name is undefined).
    FinalRollbackSpeculation,
    /// FINAL-PHASE-PREDICATE.3: a `phase: final` predicate whose arg is a SHAPED
    /// object-key `$name` on a MULTI-BRANCH (`Or`) rule under the DEFAULT
    /// `view: raw` (no explicit `view: shaped`). A multi-branch tournament
    /// captures the winner's RAW `Sequence` as the raw-view content, so the
    /// shaped key `$r` (produced by each branch's `-> { r: … }`) cannot resolve
    /// in the raw view — it resolves only via the FINAL-PHASE-PREDICATE.3
    /// other-view fallback (a single-branch rule resolves the same key by the
    /// `semantic_raw_content == None` accident, which is precisely why the `.2`
    /// single-branch `FinalForwardGate`/`FinalRollbackSpeculation` cases could
    /// not exercise this path). Forward-ACCEPT (both branches) vs
    /// undefined-REJECT pins the fallback resolving the defined name.
    FinalMultiBranchShapedRef,
}

impl SemanticConstruct {
    /// Every construct the suite must cover — the completeness universe.
    pub const ALL: &'static [SemanticConstruct] = &[
        SemanticConstruct::PostGate,
        SemanticConstruct::PreGate,
        SemanticConstruct::BranchGate,
        SemanticConstruct::BranchSelectionViaGate,
        SemanticConstruct::AttributeGate,
        SemanticConstruct::LatestAttributeGate,
        SemanticConstruct::LacksGate,
        SemanticConstruct::CountGate,
        SemanticConstruct::ScopeVisibility,
        SemanticConstruct::LexicalScopeVisibility,
        SemanticConstruct::NestingBound,
        SemanticConstruct::ScopeKindDepth,
        SemanticConstruct::FactNumber,
        SemanticConstruct::FactNumberFromHere,
        SemanticConstruct::TreeMeasure,
        SemanticConstruct::LateChoice,
        SemanticConstruct::ComposedPredicate,
        SemanticConstruct::LooseWordList,
        SemanticConstruct::UnicodeCategory,
        SemanticConstruct::ComposedTruthWord,
        SemanticConstruct::CapturedTruthWord,
        SemanticConstruct::CapturedBlank,
        SemanticConstruct::ScopeIs,
        SemanticConstruct::RollbackLoserBranch,
        SemanticConstruct::ZeroLengthEmit,
        SemanticConstruct::RefRawNamedWalk,
        SemanticConstruct::RefPositional,
        SemanticConstruct::RefPositionalDeepUnresolvable,
        SemanticConstruct::RefShaped,
        SemanticConstruct::RefLen,
        SemanticConstruct::BranchStartEmit,
        SemanticConstruct::EmitAttributesFromRefs,
        SemanticConstruct::LibraryNoop,
        SemanticConstruct::MemoGateRetry,
        SemanticConstruct::MemoWrapperStaleness,
        SemanticConstruct::MemoSuccessStaleness,
        SemanticConstruct::QuotedNameArgTextualMatch,
        SemanticConstruct::ValueEnumGuard,
        SemanticConstruct::ValueRegexGuard,
        SemanticConstruct::ValueRangeGuard,
        SemanticConstruct::ValueLenGuard,
        SemanticConstruct::ValueGuardBacktrack,
        SemanticConstruct::ValueCompare,
        SemanticConstruct::ValueCompareBacktrack,
        SemanticConstruct::ValueCompareUnderTransform,
        SemanticConstruct::ValueCompareCodepoint,
        SemanticConstruct::FinalForwardGate,
        SemanticConstruct::FinalRollbackSpeculation,
        SemanticConstruct::FinalMultiBranchShapedRef,
    ];
}

/// One isolating grammar + its targeted inputs. Field semantics identical to the `.6.1`
/// `CombinatorCase`: `inputs` carry an INDEPENDENT `expected_accept` anchor reasoned from the
/// directive's documented semantics (NOT the oracle) proving the case is live/discriminating; the
/// load-bearing certification is `interpreter == oracle`.
#[derive(Debug, Clone, Copy)]
pub struct SemanticCase {
    /// A stable, filesystem-safe name (the synthetic `.ebnf` stem).
    pub name: &'static str,
    /// The construct this case isolates.
    pub construct: SemanticConstruct,
    /// The full grammar body (entry rule first).
    pub grammar_body: &'static str,
    /// `(input, expected_accept)` anchors.
    pub inputs: &'static [(&'static str, bool)],
    /// The start symbol, applied identically to both sides; `None` = the canonical entry.
    pub entry_rule: Option<&'static str>,
    /// A short note on what the case proves.
    pub note: &'static str,
}

/// The systematic per-construct table. Every [`SemanticConstruct::ALL`] variant appears at least once.
///
/// Every `grammar_body` was tool-validated to compile through `ast_pipeline --generate-parser` before
/// being locked here, and every `expected_accept` anchor was reasoned from the directive semantics in
/// `semantic_runtime.rs` (the predicate vocabulary at `:2031-2230`, the orchestration skeleton emitted
/// by `ast_based_generator.rs:1661`), then confirmed against the oracle (measure-then-lock).
pub const SEMANTIC_CASES: &[SemanticCase] = &[
    // ── The canonical post gate: declare-before-use ────────────────────────────────────────────────
    SemanticCase {
        name: "sem_post_gate",
        construct: SemanticConstruct::PostGate,
        grammar_body: "@entry: true\n@fact_kind: { name: name_decl, attributes: [family], description: \"A declared name.\" }\n\
                       program := decl use\n\
                       @emit_fact: { kind: name_decl, name: $body, family: var }\n\
                       decl := \"decl \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: has_fact, args: [name_decl, $body], phase: post }\n\
                       use := \"use \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("decl a;use a;", true),
            ("decl a;use b;", false),
            ("use a;", false),
            ("decl a;", false),
        ],
        entry_rule: None,
        note: "post has_fact gate: use-of-declared ACCEPTs, use-of-undeclared REJECTs (verdict-changing)",
    },
    // ── The pre gate ────────────────────────────────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_pre_gate",
        construct: SemanticConstruct::PreGate,
        grammar_body: "@entry: true\n@fact_kind: { name: flag, attributes: [family], description: \"A flag.\" }\n\
                       program := arm? gated\n\
                       @emit_fact: { kind: flag, name: \"on\", family: f }\n\
                       arm := \"arm;\"\n\
                       @predicate: { name: has_fact, args: [flag, \"on\"], phase: pre }\n\
                       gated := \"go\"\n",
        inputs: &[("arm;go", true), ("go", false), ("arm;", false)],
        entry_rule: None,
        note: "pre gate blocks `gated` entry unless `arm;` emitted the flag first",
    },
    // ── The inline branch gate (branch-LOCAL pin — re-anchored by BRANCH-PREDICATE-LOCALITY.2) ────
    SemanticCase {
        name: "sem_branch_gate",
        construct: SemanticConstruct::BranchGate,
        // NOTE the predicate arg is the UNQUOTED identifier `special`: the stored fact name is coerced
        // from the `$body` resolution to `Identifier("special")` (`coerce_semantic_runtime_scalar`),
        // and the fact-index name match is VARIANT-SENSITIVE — a quoted "special" stays
        // `String("special")` and never matches (tool-established, session #47 scratch-slot trace:
        // `has_fact(kind=mode, name=String("special")) → false` with the fact present). SV's grammars
        // use unquoted identifiers in predicate args throughout, for exactly this reason.
        grammar_body: "@entry: true\n@fact_kind: { name: mode, attributes: [family], description: \"A mode.\" }\n\
                       program := setmode pick\n\
                       @emit_fact: { kind: mode, name: $body, family: m }\n\
                       setmode := \"mode:\" word \";\" -> { body: $2.body }\n\
                       pick := @predicate: { name: has_fact, args: [mode, special], phase: branch }\n\
                               word \";\" -> { kind: \"special_pick\", w: $1.body }\n\
                             | word \";\" -> { kind: \"normal_pick\", w: $1.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            // The gate passes on its own branch → branch 1 wins the equal-length tie → special_pick.
            ("mode:special;x;", true),
            // The BRANCH-LOCAL pin (re-anchored, BRANCH-PREDICATE-LOCALITY.2): the inline predicate
            // gates ONLY branch 1 — with the gate failing, branch 2 survives and the parse ACCEPTS as
            // "normal_pick". (Pre-fix flattening semantics: the predicate gated BOTH branches and this
            // input REJECTED — the documented old pin, deliberately flipped with the engine fix.)
            ("mode:other;x;", true),
            ("mode:special;x", false),
        ],
        entry_rule: None,
        note: "an INLINE branch-phase predicate is branch-LOCAL (gates only its own alternative; \
               restored by BRANCH-PREDICATE-LOCALITY.2) — the store flips WHICH branch wins, pinned \
               differentially",
    },
    // ── Branch-LOCAL selection via helper post gates (the SV idiom) ────────────────────────────────
    SemanticCase {
        name: "sem_branch_select",
        construct: SemanticConstruct::BranchSelectionViaGate,
        grammar_body: "@entry: true\n@fact_kind: { name: mode, attributes: [family], description: \"A mode.\" }\n\
                       program := setmode pick\n\
                       @emit_fact: { kind: mode, name: $body, family: m }\n\
                       setmode := \"mode:\" word \";\" -> { body: $2.body }\n\
                       pick := special_word | normal_word\n\
                       @predicate: { name: has_fact, args: [mode, special], phase: post }\n\
                       special_word := word \";\" -> { kind: \"special_pick\", w: $1.body }\n\
                       normal_word := word \";\" -> { kind: \"normal_pick\", w: $1.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            // Gate passes → both helper branches match the same length → tie keeps branch 1 →
            // `special_pick`.
            ("mode:special;x;", true),
            // Gate rejects `special_word` (branch-LOCAL, on the helper) → `normal_word` wins →
            // `normal_pick`. Same verdict, DIFFERENT AST — the store selects the branch.
            ("mode:other;x;", true),
            ("mode:special;x", false),
        ],
        entry_rule: None,
        note: "branch-LOCAL gating via helper rules with post gates (the SV idiom): the store flips \
               which branch wins — AST-changing on the same accept verdict",
    },
    // ── The attribute-refined query ─────────────────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_attr_gate",
        construct: SemanticConstruct::AttributeGate,
        grammar_body: "@entry: true\n@fact_kind: { name: sym, attributes: [family], description: \"A symbol.\" }\n\
                       program := intro use\n\
                       intro := cdecl | fdecl\n\
                       @emit_fact: { kind: sym, name: $body, family: cls }\n\
                       cdecl := \"class \" word \";\" -> { body: $2.body }\n\
                       @emit_fact: { kind: sym, name: $body, family: fn }\n\
                       fdecl := \"func \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: fact_attribute_equals, args: [sym, $body, family, cls], phase: post }\n\
                       use := \"new \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("class a;new a;", true),
            ("func a;new a;", false),
            ("class a;new b;", false),
        ],
        entry_rule: None,
        note: "fact_attribute_equals: same-name fact with the WRONG family attribute still rejects",
    },
    SemanticCase {
        name: "sem_latest_attr_gate",
        construct: SemanticConstruct::LatestAttributeGate,
        grammar_body: "@entry: true\n@fact_kind: { name: hdr, attributes: [defaults], description: \"A port header; defaults says whether a header-less item may carry one.\" }\n\
                       program := item+\n\
                       item := reg | wire | bare\n\
                       @emit_fact: { kind: hdr, name: header, defaults: yes }\n\
                       reg := \"reg \" word \";\" -> { body: $2.body }\n\
                       @emit_fact: { kind: hdr, name: header, defaults: no }\n\
                       wire := \"wire \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [hdr, defaults, yes], phase: post }\n\
                       bare := word \"=1;\" -> { body: $1.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("reg a;b=1;", true),
            ("wire a;b=1;", false),
            ("wire a;reg c;b=1;", true),
            ("reg a;wire c;b=1;", false),
            ("b=1;", false),
            ("reg a;b=1;wire c;d=1;", false),
        ],
        entry_rule: None,
        note: "latest_fact_attribute_equals: the NEAREST header of the kind governs; every header re-emits the same kind and name",
    },
    // ── The negative query ──────────────────────────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_lacks_gate",
        construct: SemanticConstruct::LacksGate,
        grammar_body: "@entry: true\n@fact_kind: { name: taken, attributes: [family], description: \"Taken.\" }\n\
                       program := decl fresh\n\
                       @emit_fact: { kind: taken, name: $body, family: t }\n\
                       decl := \"take \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: lacks_fact, args: [taken, $body], phase: post }\n\
                       fresh := \"new \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[("take a;new b;", true), ("take a;new a;", false)],
        entry_rule: None,
        note: "lacks_fact: re-taking a taken name rejects; a fresh name accepts",
    },
    // ── The counting query ──────────────────────────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_count_gate",
        construct: SemanticConstruct::CountGate,
        grammar_body: "@entry: true\n@fact_kind: { name: item, attributes: [family], description: \"Item.\" }\n\
                       program := decl+ gated\n\
                       @emit_fact: { kind: item, name: $body, family: i }\n\
                       decl := \"item \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: fact_count_at_least, args: [item, 2], phase: post }\n\
                       gated := \"go\"\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("item a;item b;go", true),
            ("item a;go", false),
            ("item a;item b;item c;go", true),
        ],
        entry_rule: None,
        note: "fact_count_at_least(item, 2): fewer than 2 declared items rejects `go`",
    },
    // ── Scope tree: emitted-inside-a-closed-scope is invisible at the outer depth ───────────────────
    SemanticCase {
        name: "sem_scope",
        construct: SemanticConstruct::ScopeVisibility,
        grammar_body: "@entry: true\n@fact_kind: { name: localv, attributes: [family], description: \"A block-local name.\" }\n\
                       program := blk use | decl use\n\
                       blk := opener decl closer\n\
                       @open_scope: { kind: block, name: \"b1\" }\n\
                       opener := \"{\"\n\
                       @close_scope: { kind: block }\n\
                       closer := \"}\"\n\
                       @emit_fact: { kind: localv, name: $body, family: l }\n\
                       decl := \"let \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: has_fact_in_current_scope, args: [localv, $body], phase: post }\n\
                       use := \"use \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("let a;use a;", true),
            ("{let a;}use a;", false),
            ("let a;use b;", false),
        ],
        entry_rule: None,
        note: "has_fact_in_current_scope: a fact emitted at block depth is invisible to the same query \
               at file depth after `}` closes the scope",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.89: `visibility: lexical` — `has_fact` reads the OPEN scopes only ──
    SemanticCase {
        name: "sem_scope_lexical",
        construct: SemanticConstruct::LexicalScopeVisibility,
        grammar_body: "@entry: true\n@fact_kind: { name: localv, attributes: [family], visibility: lexical, description: \"A region-local name.\" }\n\
                       program := item+\n\
                       item := blk | decl | use\n\
                       blk := opener item* closer\n\
                       @open_scope: { kind: region }\n\
                       opener := \"{\"\n\
                       @close_scope: { kind: region }\n\
                       closer := \"}\"\n\
                       @emit_fact: { kind: localv, name: $body, family: l }\n\
                       decl := \"let \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: has_fact, args: [localv, $body], phase: post }\n\
                       use := \"use \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("let a;use a;", true),
            ("{let a;use a;}", true),
            ("let a;{use a;}", true),
            ("{let a;}use a;", false),
            ("{let a;}{use a;}", false),
            ("use a;", false),
        ],
        entry_rule: None,
        note: "visibility: lexical — a `has_fact` post gate finds a root-level fact from any depth and a \
               region's fact only while the region is open; after `}` the fact is gone from outside it \
               and from a sibling region (the store-wide default would accept both rejecting inputs)",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.89: `visibility: lexical` — current scope is the OPEN scope by id ──
    SemanticCase {
        name: "sem_scope_lexical_current",
        construct: SemanticConstruct::LexicalScopeVisibility,
        grammar_body: "@entry: true\n@fact_kind: { name: localv, attributes: [family], visibility: lexical, description: \"A region-local name.\" }\n\
                       program := item+\n\
                       item := blk | decl | use\n\
                       blk := opener item* closer\n\
                       @open_scope: { kind: region }\n\
                       opener := \"{\"\n\
                       @close_scope: { kind: region }\n\
                       closer := \"}\"\n\
                       @emit_fact: { kind: localv, name: $body, family: l }\n\
                       decl := \"let \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: has_fact_in_current_scope, args: [localv, $body], phase: post }\n\
                       use := \"use \" word \";\" -> { body: $2.body }\n\
                       word := \"a\" -> { body: $1 }\n",
        inputs: &[
            ("{let a;use a;}", true),
            ("{let a;}{use a;}", false),
            ("let a;{use a;}", false),
        ],
        entry_rule: None,
        note: "visibility: lexical — `has_fact_in_current_scope` is the innermost OPEN scope by identity: \
               a closed sibling region at the same depth no longer answers it (the depth-keyed `store` \
               reading would accept `{let a;}{use a;}`), and a root-level fact is not in the region",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.133: a nesting bound, stated with a lexical count ─────────────────
    SemanticCase {
        name: "sem_nesting_bound",
        construct: SemanticConstruct::NestingBound,
        grammar_body: "@entry: true\n@fact_kind: { name: level, attributes: [what], visibility: lexical, description: \"One per open group.\" }\n\
                       @predicate_def: { name: may_open, args: [], body: \"!fact_count_at_least(level, 3)\" }\n\
                       program := item+\n\
                       item := \"a\" | opener item+ closer\n\
                       @predicate: { name: may_open, args: [], phase: pre }\n\
                       @open_scope: { kind: group }\n\
                       @emit_fact: { kind: level, name: open, what: group }\n\
                       opener := \"(\"\n\
                       @close_scope: { kind: group }\n\
                       closer := \")\"\n",
        inputs: &[
            ("a", true),
            ("(((a)))", true),
            ("((((a))))", false),
            ("(a)(a)(a)(a)(a)", true),
            ("((a))((a))((a))((a))", true),
            ("(((a)(a)(a)))", true),
            ("(((a)((a))))", false),
        ],
        entry_rule: None,
        note: "a nesting bound — the opener is a `pre` gate on a composed predicate that negates \
               `fact_count_at_least` over a `visibility: lexical` kind; it opens a scope and emits one fact \
               into it, the closer closes the scope: three levels nest, a fourth is refused at its opener, \
               and groups side by side never count (their facts left with their scopes)",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.133: the counting pair over the open scopes of one kind ───────────
    SemanticCase {
        name: "sem_scope_kind_depth",
        construct: SemanticConstruct::ScopeKindDepth,
        grammar_body: "@entry: true\n\
                       program := item+\n\
                       item := \"a\" | deep | opener item+ closer\n\
                       @predicate: { name: scope_kind_depth_at_least, args: [group, 2], phase: pre }\n\
                       deep := \"!\"\n\
                       @predicate: { name: scope_kind_depth_below, args: [group, 3], phase: pre }\n\
                       @open_scope: { kind: group }\n\
                       opener := \"(\"\n\
                       @close_scope: { kind: group }\n\
                       closer := \")\"\n",
        inputs: &[
            ("a", true),
            ("!", false),
            ("(!)", false),
            ("((!))", true),
            ("(((!)))", true),
            ("(((a)))", true),
            ("((((a))))", false),
            ("(a)(a)(a)(a)", true),
            ("((a))(!)", false),
            ("((a))((!))", true),
        ],
        entry_rule: None,
        note: "scope_kind_depth_at_least / scope_kind_depth_below — `!` is read only with two groups \
               open around it, and a group opens only while fewer than three are open: three levels \
               nest, a fourth is refused at its opener, and groups side by side never add up (a closed \
               scope is not on the chain)",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.135: the number a thing has, with regions that restart it ─────────
    SemanticCase {
        name: "sem_fact_number",
        construct: SemanticConstruct::FactNumber,
        grammar_body: "@entry: true\n\
                       program := item+\n\
                       item := thing | marked | region | back\n\
                       marked := region \"!\"\n\
                       region := region_open item* ( region_bar item* )* region_close\n\
                       @emit_fact: { kind: thing, name: t }\n\
                       thing := \"a\"\n\
                       @emit_fact: { kind: numbering, name: open }\n\
                       region_open := \"[\"\n\
                       @emit_fact: { kind: numbering, name: next }\n\
                       region_bar := \"|\"\n\
                       @emit_fact: { kind: numbering, name: close }\n\
                       region_close := \"]\"\n\
                       @predicate: { name: fact_number_at_least, args: [thing, $2, numbering], phase: post }\n\
                       back := \"<\" digit\n\
                       digit := /[0-9]/\n",
        inputs: &[
            ("a<1", true),
            ("a<2", false),
            ("<1a", false),
            ("[a|a]<1", true),
            ("[a|a]<2", false),
            ("[aa|a]<2", true),
            ("[aa|<1]", false),
            ("a[aa|<1]", true),
            ("a[aa|<2]", false),
            ("[a[a|aa]|a]<3", true),
            ("[a[a|aa]|a]<4", false),
            ("[a[a|aa]|a<2]", false),
            ("[a|a]![a|a]<2", true),
            ("[a|a]![a|a]<3", false),
        ],
        entry_rule: None,
        note: "fact_number_at_least(thing, N, numbering) — the things of a region's alternatives number alike, and what \
               follows goes on from the highest. `marked` and `region` both read a region, so each region is read, \
               abandoned (its markers with it) and read again from its memo entry",
    },
    SemanticCase {
        name: "sem_late_choice",
        construct: SemanticConstruct::LateChoice,
        grammar_body: "@entry: true\n\
                       program := item ( \";\" item )* -> {first: $1, rest: $2}\n\
                       item := sum | define\n\
                       sum := use \"+\" sum -> {left: $1, right: $3} | use \"!\" -> {shout: $1} | use\n\
                       use := number | apply | named\n\
                       @predicate: { name: has_fact, args: [def, $if_so.name], phase: choose }\n\
                       named := word -> {if_so: {kind: use, name: $1}, if_not: {kind: text, text: $1}}\n\
                       @predicate: { name: fact_count_at_least, args: [def, $if_not], phase: choose }\n\
                       number := digit -> {if_so: {kind: nth, of: $1}, if_not: $1}\n\
                       @predicate: { name: has_fact, args: [def, f], phase: choose }\n\
                       apply := \"f(\" use \")\" -> {if_so: {kind: call, of: $2}, if_not: [$2]}\n\
                       define := \"=\" defined -> $2\n\
                       @emit_fact: { kind: def, name: $name }\n\
                       defined := word -> {kind: def, name: $1}\n\
                       word := /[a-z]/\n\
                       digit := /[0-9]/\n",
        inputs: &[
            ("a", true),
            ("a;=a", true),
            ("=a;a", true),
            ("a;=b", true),
            ("a!;=a", true),
            ("a+b+a;=b", true),
            ("1;2;=a", true),
            ("f(a)", true),
            ("f(a);=a", true),
            ("f(a);=f", true),
            ("f(f(2))+a;=f;=a", true),
            ("a+", false),
        ],
        entry_rule: None,
        note: "`phase: choose`: a letter is a use where the text defines it, before or after, and a text where it does \
               not; the node is chosen at the end of the parse, also when the memo replayed it, inside another choice, \
               and when a longer alternative gave up the reading that asked",
    },
    SemanticCase {
        name: "sem_tree_measure",
        construct: SemanticConstruct::TreeMeasure,
        grammar_body: "@entry: true\n\
                       @tree_measure: { name: width, at: body, otherwise: 1, longest: 6, longest_if_varies: 3, alternatives_read: 20, numbered_by: grp, unnumbered_by: plain, rows: [ { when: { kind: times }, repeat: of, least: least, most: most }, { when: { kind: group }, alternatives: body, target: true }, { when: { kind: region }, alternatives: body, renumbers: true }, { when: { kind: bounded }, alternatives: body, bounded: true }, { when: { kind: ahead }, alternatives: body, apart: true }, { when: { kind: ref }, refers_to_number: number, one_target: true } ] }\n\
                       program := alts -> {body: $1}\n\
                       alts := seq ( \"|\" seq )*\n\
                       seq := piece*\n\
                       piece := atom many -> {kind: times, of: $1, least: $2.least, most: $2.most} | atom -> $1\n\
                       atom := one | group | plain | region | bounded | ahead | ref\n\
                       one := \"a\" -> {kind: one}\n\
                       many := \"*\" -> {least: 0, most: null} | \"?\" -> {least: 0, most: 1} | \"{\" digit \"}\" -> {least: $2, most: $2}\n\
                       group := group_open alts \")\" -> {kind: group, body: $2}\n\
                       @emit_fact: { kind: grp, name: g }\n\
                       group_open := \"(\"\n\
                       plain := plain_open alts \")\" -> {kind: group, body: $2}\n\
                       @emit_fact: { kind: plain, name: p }\n\
                       plain_open := \"_(\"\n\
                       region := \"[\" alts \"]\" -> {kind: region, body: $2}\n\
                       bounded := bounded_open alts \">\" -> {kind: bounded, body: $2}\n\
                       @predicate: { name: tree_measure_holds, args: [width], phase: final }\n\
                       bounded_open := \"<\"\n\
                       ahead := \"!(\" alts \")\" -> {kind: ahead, body: $2}\n\
                       ref := \"#\" digit -> {kind: ref, number: $2}\n\
                       digit := /[0-9]/\n",
        inputs: &[
            ("a*<a>", true),
            ("<a*>", false),
            ("<aaaaaa>", true),
            ("<aaaaaaa>", false),
            ("<a|aaaa>", true),
            ("<(a|aaaa)>", false),
            ("<a?aaa>", false),
            ("<a?aa>", true),
            ("<(a|aa){2}>", false),
            ("(aaa)<#1>", true),
            ("(a*)<#1>", false),
            ("<#1>(aa)", true),
            ("<#1>(a*)", false),
            ("<#2>(a)", false),
            ("(<#1>)", false),
            ("<(#1)>", false),
            ("<!(a*)a>", true),
            ("<!(<a*>)>", false),
            ("_(a)(a*)<#1>", false),
            ("_(a*)(a)<#1>", true),
            ("_(a*)<a>", true),
            ("([(a)|(a*)])<a>", true),
            ("[(a)|(a)]<#1>", false),
            ("<(#2)>(#1)", false),
            ("<(#2)>(a)", true),
            ("<(a|a|a|a|a|a|a|a|a|a|a|a|a|a|a|a|a|a|a|a|a)>", false),
        ],
        entry_rule: None,
        note: "@tree_measure + tree_measure_holds at phase final: a bracket `<…>` may stand for at most 6 letters, or 3 \
               where one of its alternatives varies; the length goes through repetitions, groups and references to \
               groups by number, also ahead, and not through a group that has no number",
    },
    SemanticCase {
        name: "sem_fact_number_from_here",
        construct: SemanticConstruct::FactNumberFromHere,
        grammar_body: "@entry: true\n\
                       program := item+\n\
                       item := thing | unnumbered | region | ahead\n\
                       unnumbered := \"a\" item \".\"\n\
                       region := region_open item* ( region_bar item* )* region_close\n\
                       @emit_fact: { kind: thing, name: t }\n\
                       thing := \"a\"\n\
                       @emit_fact: { kind: numbering, name: open }\n\
                       region_open := \"[\"\n\
                       @emit_fact: { kind: numbering, name: next }\n\
                       region_bar := \"|\"\n\
                       @emit_fact: { kind: numbering, name: close }\n\
                       region_close := \"]\"\n\
                       @predicate: { name: fact_number_from_here_at_least, args: [thing, $2, numbering], phase: final }\n\
                       ahead := \">\" digit\n\
                       digit := /[0-9]/\n",
        inputs: &[
            (">1a", true),
            (">1", false),
            ("a>1", false),
            ("a>1a", true),
            ("a>2a", false),
            (">1[a|a]", true),
            (">2[a|a]", false),
            ("[aa|>2]", true),
            ("[aa|>3]", false),
            ("[aa|>3]a", true),
            ("a>1.", false),
            ("a>1.a", true),
        ],
        entry_rule: None,
        note: "fact_number_from_here_at_least(thing, N, numbering) at phase final — N more than the number where the \
               rule stands. `unnumbered` reads `a` without numbering it and then an item: on `a>1` that item is read \
               first with the number 0 and, after the reading fails at `.`, again with the number 1; a memo entry \
               replayed across the two would accept the text",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.133: a composed predicate with arguments, as a post gate ──────────
    SemanticCase {
        name: "sem_composed_predicate",
        construct: SemanticConstruct::ComposedPredicate,
        grammar_body: "@entry: true\n@fact_kind: { name: item, attributes: [family], description: \"Item.\" }\n\
                       @predicate_def: { name: between, args: [low, high], body: \"fact_count_at_least(item, $low) && !fact_count_at_least(item, $high)\" }\n\
                       program := decl+ gated\n\
                       @emit_fact: { kind: item, name: $body, family: i }\n\
                       decl := \"item \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: between, args: [2, 4], phase: post }\n\
                       gated := \"go\"\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("item a;go", false),
            ("item a;item b;go", true),
            ("item a;item b;item c;go", true),
            ("item a;item b;item c;item d;go", false),
        ],
        entry_rule: None,
        note: "a composed predicate with arguments — `between(2, 4)` is `fact_count_at_least(item, $low) && \
               !fact_count_at_least(item, $high)` as a `post` gate: two and three items pass, one and four \
               do not; a generated parser that lost the definition, or did not bind `$low` and `$high`, \
               would accept all four",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.158: a name compared loosely with a list of words ──────────────────
    SemanticCase {
        name: "sem_loose_word_list",
        construct: SemanticConstruct::LooseWordList,
        grammar_body: "@entry: true\n@whitespace_sensitive: true\n\
                       @predicate_def: { name: is_script, args: [n], body: \"loosely($n, ' _-\\t\\f') in ['oldpersian', 'latin', 'greek']\" }\n\
                       @predicate_def: { name: is_word, args: [n], body: \"$n in ['on', 'off']\" }\n\
                       program := script | switch\n\
                       script := \"s:\" script_name\n\
                       switch := \"w:\" word_name\n\
                       @predicate: { name: is_script, args: [$1], phase: post }\n\
                       script_name := text -> $1\n\
                       @predicate: { name: is_word, args: [$1], phase: post }\n\
                       word_name := text -> $1\n\
                       text := ( 'a' | 'd' | 'e' | 'f' | 'g' | 'i' | 'k' | 'l' | 'n' | 'o' | 'p' | 'r' | 's' | 't' | 'G' | 'L' | 'O' | ' ' | '_' | '-' | '\\f' )+ -> $text\n",
        inputs: &[
            ("s:latin", true),
            ("s:La-ti n", true),
            ("s:Old_per sian", true),
            ("s:\u{c}Greek\u{c}", true),
            ("s:latinf", false),
            ("s:lati", false),
            ("s:_", false),
            ("w:on", true),
            ("w:off", true),
            ("w:On", false),
            ("w:o_n", false),
        ],
        entry_rule: None,
        note: "the left side is compared in lower case without the characters named; the plain list stays exact; a form feed \
               written as an escape in the directive's string is the character (.160)",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.144: a character by its Unicode general category ───────────────────
    SemanticCase {
        name: "sem_unicode_category",
        construct: SemanticConstruct::UnicodeCategory,
        grammar_body: "@entry: true\n@whitespace_sensitive: true\n\
                       program := name | \"#\" upper\n\
                       name := ( builtin_unicode_L | '_' ) ( builtin_unicode_L | builtin_unicode_Nd | '_' )* -> $text\n\
                       upper := builtin_unicode_Lu\n",
        inputs: &[
            ("ab1", true),
            ("\u{e9}t\u{e9}_2", true),
            ("\u{65e5}\u{672c}", true),
            ("\u{1d49c}\u{1d7d8}", true),
            ("x\u{663}", true),
            ("\u{663}x", false),
            ("1x", false),
            ("x\u{b2}", false),
            ("x\u{301}", false),
            ("\u{20ac}", false),
            ("#\u{3a9}", true),
            ("#Z", true),
            ("#z", false),
            ("#\u{3c9}", false),
        ],
        entry_rule: None,
        note: "the category is read from the Unicode tables of the build, above and below U+007F, in one to four bytes",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.150: a bare truth word in a composed question ──────────────────────
    SemanticCase {
        name: "sem_composed_truth_word",
        construct: SemanticConstruct::ComposedTruthWord,
        grammar_body: "@entry: true\n@fact_kind: { name: hdr, attributes: [defaults], description: \"A header.\" }\n\
                       @predicate_def: { name: may_default, args: [k], body: \"latest_fact_attribute_equals($k, defaults, yes)\" }\n\
                       @predicate_def: { name: defaults_says, args: [k, w], body: \"latest_fact_attribute_equals($k, defaults, $w)\" }\n\
                       program := item+\n\
                       item := reg | wire | bare | shut\n\
                       @emit_fact: { kind: hdr, name: header, defaults: yes }\n\
                       reg := \"reg \" word \";\" -> { body: $2.body }\n\
                       @emit_fact: { kind: hdr, name: header, defaults: no }\n\
                       wire := \"wire \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: may_default, args: [hdr], phase: post }\n\
                       bare := word \"=1;\" -> { body: $1.body }\n\
                       @predicate: { name: defaults_says, args: [hdr, no], phase: post }\n\
                       shut := word \"=0;\" -> { body: $1.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("reg a;b=1;", true),
            ("wire a;b=1;", false),
            ("wire a;b=0;", true),
            ("reg a;b=0;", false),
            ("reg a;b=1;wire c;d=0;", true),
        ],
        entry_rule: None,
        note: "a bare `yes` in a composed body and a bare `no` passed as an argument compare with the truth value a fact \
               was written with; before .150 the first never held and the second always did",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.151: a captured name is a text, whatever it reads ──────────────────
    SemanticCase {
        name: "sem_captured_truth_word",
        construct: SemanticConstruct::CapturedTruthWord,
        grammar_body: "@entry: true\n@fact_kind: { name: sym, attributes: [family], description: \"S.\" }\n\
                       program := decl use\n\
                       @emit_fact: { kind: sym, name: $body, family: s }\n\
                       decl := \"def \" word \";\" -> { body: $2.body }\n\
                       @predicate: { name: has_fact, args: [sym, $body], phase: post, view: shaped }\n\
                       use := word -> { body: $1.body }\n\
                       word := /[A-Za-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("def True;True", true),
            ("def True;true", false),
            ("def false;FALSE", false),
            ("def false;false", true),
            ("def Tru;tru", false),
            ("def yes;yes", true),
        ],
        entry_rule: None,
        note: "a name that reads `true` or `false` is stored and asked by its spelling, as `Tru` is",
    },
    // ── ENGINE-UNIVERSAL-SERVICES.140: a captured blank is content where white space is significant ──
    SemanticCase {
        name: "sem_captured_blank",
        construct: SemanticConstruct::CapturedBlank,
        grammar_body: "@entry: true\n@whitespace_sensitive: true\nprogram := range\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, le, $4], phase: post }\n\
                       range := \"[\" atom \"-\" atom \"]\"\n\
                       atom := /[^\\]-]/\n",
        inputs: &[
            ("[ -a]", true),
            ("[a- ]", false),
            ("[ - ]", true),
            ("[a-b]", true),
            ("[b-a]", false),
        ],
        entry_rule: None,
        note: "the end of a range that is a blank is compared as the blank it is; before .140 it arrived empty, the \
               question had no answer, and `[a- ]` was accepted",
    },
    // ── Scope kind/name observable at rule entry ────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_scope_is",
        construct: SemanticConstruct::ScopeIs,
        grammar_body: "@entry: true\nprogram := opener inner | inner\n\
                       @open_scope: { kind: class, name: \"c\" }\n\
                       opener := \"class{\"\n\
                       @predicate: { name: current_scope_is, args: [class, \"c\"], phase: pre }\n\
                       inner := \"body\"\n",
        inputs: &[("class{body", true), ("body", false)],
        entry_rule: None,
        note: "current_scope_is: `inner` is enterable only inside the class scope `opener` opened",
    },
    // ── FACT-NAME-MATCHING.2: quoted name args match $ref-emitted names TEXTUALLY ──────────────────
    SemanticCase {
        name: "sem_quoted_name_args",
        construct: SemanticConstruct::QuotedNameArgTextualMatch,
        // BOTH unified sites in one grammar: `use`'s post gate queries the `$2`-emitted fact
        // (Identifier("special") via `coerce_semantic_runtime_scalar`) with a QUOTED
        // `"special"` (String); `inner`'s pre gate queries the `$2`-named scope
        // (Identifier via the same coercion) with a QUOTED `"sc"`. Pre-fix both were
        // variant-strict misses (the F2 dead gate); post-fix both match textually.
        grammar_body: "@entry: true\n@fact_kind: { name: mode, attributes: [family], description: \"M.\" }\n\
                       program := mk use opener inner\n\
                       @emit_fact: { kind: mode, name: $2, family: m }\n\
                       mk := \"(\" word \")\"\n\
                       @predicate: { name: has_fact, args: [mode, \"special\"], phase: post }\n\
                       use := \"!\"\n\
                       @open_scope: { kind: block, name: $2 }\n\
                       opener := \"{\" word \"}\"\n\
                       @predicate: { name: current_scope_is, args: [block, \"sc\"], phase: pre }\n\
                       inner := \"end\"\n\
                       word := /[a-z]+/\n",
        inputs: &[
            // mk emits mode:Identifier("special"); use's quoted "special" matches textually;
            // opener opens block:Identifier("sc"); inner's quoted "sc" matches textually.
            ("(special)!{sc}end", true),
            // The emitted fact is named "other" → has_fact(mode, "special") false → REJECT.
            ("(other)!{sc}end", false),
            // The scope is named "xx" → current_scope_is(block, "sc") false → REJECT.
            ("(special)!{xx}end", false),
        ],
        entry_rule: None,
        note: "quoted String name args match Identifier-coerced $ref names TEXTUALLY (fact index + \
               current_scope_is) since FACT-NAME-MATCHING.2 — the F2 dead-gate class closed",
    },
    // ── C3-B: loser-branch emissions must not leak; winner's must persist ──────────────────────────
    SemanticCase {
        name: "sem_rollback_loser",
        construct: SemanticConstruct::RollbackLoserBranch,
        grammar_body: "@entry: true\n@fact_kind: { name: mark, attributes: [family], description: \"Mark.\" }\n\
                       program := choice check\n\
                       choice := emitter \"y\" | \"e\" \"y\" \"z\" | \"e\" \"x\"\n\
                       @emit_fact: { kind: mark, name: \"m\", family: k }\n\
                       emitter := \"e\"\n\
                       @predicate: { name: lacks_fact, args: [mark, \"m\"], phase: post }\n\
                       check := \"!\"\n",
        inputs: &[
            // Branch 1 (emits) SUCCEEDS with len 2 but branch 2 (no emit) wins at len 3 → C3-B must
            // discard the successful loser's emission → `check` (lacks_fact) ACCEPTs.
            ("eyz!", true),
            // Branch 1 (emits) WINS → the emission persists → `check` REJECTs.
            ("ey!", false),
            // Branch 1 fails mid-branch after `emitter` emitted (needs "y", input has "x") → the
            // branch speculation rolls the emission back → branch 3 wins → `check` ACCEPTs.
            ("ex!", true),
        ],
        entry_rule: None,
        note: "C3-B: only the WINNING branch's semantic delta survives the tournament (successful-loser \
               and failed-branch emissions both roll back)",
    },
    // ── Zero-length-guard × store composition ───────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_zero_len_emit",
        construct: SemanticConstruct::ZeroLengthEmit,
        grammar_body: "@entry: true\n@fact_kind: { name: z, attributes: [family], description: \"Z.\" }\n\
                       program := maybe* check\n\
                       @emit_fact: { kind: z, name: \"zz\", family: f }\n\
                       maybe := \"x\"?\n\
                       @predicate: { name: lacks_fact, args: [z, \"zz\"], phase: post }\n\
                       check := \"end\"\n",
        inputs: &[
            // `maybe` matches zero-length (a SUCCESS — its rule-level @emit_fact fires) and the
            // guard then discards the iteration STRUCTURALLY; the emission's fate is exactly what
            // this case pins differentially (anchor set from the oracle, measure-then-lock).
            ("end", false),
            ("xend", false),
        ],
        entry_rule: None,
        note: "zero-length guard × store: a discarded zero-length iteration's rule-level emission — \
               pinned to whatever the generated parser does (measured: the emission persists)",
    },
    // ── $reference resolution: NAMED walk over RAW content ─────────────────────────────────────────
    SemanticCase {
        name: "sem_ref_raw_named",
        construct: SemanticConstruct::RefRawNamedWalk,
        // `mk`/`use`/`word` deliberately carry NO `->`: `$word` resolves through the RAW-tree
        // named-descendant walk (`find_semantic_named_descendant` recursing Sequence/Alternative
        // nodes to the node whose rule_name is `word`), not the shaped-Json path.
        grammar_body: "@entry: true\n@fact_kind: { name: pf, attributes: [family], description: \"PF.\" }\n\
                       program := mk use\n\
                       @emit_fact: { kind: pf, name: $word, family: p }\n\
                       mk := \"(\" word \")\"\n\
                       @predicate: { name: has_fact, args: [pf, $word], phase: post }\n\
                       use := \"[\" word \"]\"\n\
                       word := /[a-z]+/\n",
        inputs: &[("(a)[a]", true), ("(a)[b]", false)],
        entry_rule: None,
        note: "named `$word` resolution over RAW (no `->`) content — the recursive named-descendant \
               tree walk, in both the emit payload and the predicate args",
    },
    // ── $reference resolution: WORKING positional $N / $N.name / $N[M] over RAW content ────────────
    SemanticCase {
        name: "sem_ref_positional",
        construct: SemanticConstruct::RefPositional,
        // POSITIONAL-PAYLOAD-REFS.2 re-anchor: the pre-fix `sem_ref_positional_unresolvable` pin
        // (`"(a)[a]"` REJECT — the compiler stripped `$`, resolution always hard-errored) becomes
        // the WORKING positional case. `mk`'s emit uses plain `$2` (position 2 = the wrapped
        // `word`); `use`'s gate uses dotted `$2.word` (position 2 = the wrapped `pair`, then the
        // named-descendant walk to its FIRST `word`); `idx`'s gate uses chained-indexed `$2[0][2]`
        // — the SV-EXH-PROOF.3.3.4.a.2 bracket machinery's FIRST live coverage, exercising BOTH
        // `find_semantic_indexed_child` arms: a positional element wraps its rule node in
        // `Alternative` content (AST-dump-established, session #50), so `[0]` unwraps the wrapper
        // to the `pair` node and `[2]` then picks its 0-based sequence child 2 (the second `word`;
        // child 1 is the `","` literal).
        grammar_body: "@entry: true\n@fact_kind: { name: pf, attributes: [family], description: \"PF.\" }\n\
                       program := mk use idx\n\
                       @emit_fact: { kind: pf, name: $2, family: p }\n\
                       mk := \"(\" word \")\"\n\
                       @predicate: { name: has_fact, args: [pf, $2.word], phase: post }\n\
                       use := \"[\" pair \"]\"\n\
                       @predicate: { name: has_fact, args: [pf, $2[0][2]], phase: post }\n\
                       idx := \"{\" pair \"}\"\n\
                       pair := word \",\" word\n\
                       word := /[a-z]+/\n",
        inputs: &[
            // All three resolve to "a": mk emits pf:"a" ($2), use's $2.word finds the FIRST word
            // descendant of `pair` ("a"), idx's $2[0][2] unwraps to `pair` then picks its 0-based
            // child 2 = the SECOND word ("a").
            ("(a)[a,z]{z,a}", true),
            // use's dotted $2.word resolves "b" → has_fact(pf,"b") false → REJECT.
            ("(a)[b,z]{z,a}", false),
            // idx's chained-indexed $2[0][2] resolves "b" → has_fact(pf,"b") false → REJECT.
            ("(a)[a,z]{z,b}", false),
        ],
        entry_rule: None,
        note: "positional payload refs RESOLVE since POSITIONAL-PAYLOAD-REFS.2 (the compiler keeps \
               the `$` for digit-headed refs): plain `$N`, dotted `$N.name`, and chained-indexed \
               `$N[0][M]` (Alternative-unwrap + sequence-index) all live-covered over RAW content",
    },
    // ── $reference resolution: the residual positional hard-error parity pin ───────────────────────
    SemanticCase {
        name: "sem_ref_positional_deep_unresolvable",
        construct: SemanticConstruct::RefPositionalDeepUnresolvable,
        // The successor of the RETIRED pre-fix `sem_ref_positional_unresolvable` case (same grammar
        // shape and inputs; the predicate ref changed `$2.word` → `$3.word`). Pre-fix the stripped
        // `"2"` literal could never even dispatch positionally; post-fix `$2.word` RESOLVES
        // (position 2 is the Alternative-wrapped `word` node and the named walk SELF-matches it —
        // the session #50 AST-dump finding), so the residual hard-error pin moves to `$3.word`:
        // position 3 is the literal `"]"` (Terminal content, no children, nothing named to match)
        // → resolution fails → the predicate hard-errors → `use` fails → REJECT on both sides.
        grammar_body: "@entry: true\n@fact_kind: { name: pf, attributes: [family], description: \"PF.\" }\n\
                       program := mk use\n\
                       @emit_fact: { kind: pf, name: $2, family: p }\n\
                       mk := \"(\" word \")\"\n\
                       @predicate: { name: has_fact, args: [pf, $3.word], phase: post }\n\
                       use := \"[\" word \"]\"\n\
                       word := /[a-z]+/\n",
        inputs: &[
            ("(a)[a]", false),
            ("(a)[b]", false),
        ],
        entry_rule: None,
        note: "a positional dotted segment walking INTO a terminal-content (literal) element stays \
               unresolvable → hard-error parity (the successor of the pre-fix strip pin)",
    },
    // ── $reference resolution: named/dotted with view: shaped ───────────────────────────────────────
    SemanticCase {
        name: "sem_ref_shaped",
        construct: SemanticConstruct::RefShaped,
        grammar_body: "@entry: true\n@fact_kind: { name: pf, attributes: [family], description: \"PF.\" }\n\
                       program := mk use\n\
                       @emit_fact: { kind: pf, name: $inner.body, family: p }\n\
                       mk := \"(\" word \")\" -> { inner: { body: $2.body } }\n\
                       @predicate: { name: has_fact, args: [pf, $w.body], phase: post, view: shaped }\n\
                       use := \"[\" word \"]\" -> { w: { body: $2.body } }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[("(a)[a]", true), ("(a)[b]", false)],
        entry_rule: None,
        note: "SEMREF-SHAPED: dotted `$inner.body` / `$w.body` walk the `->` Json object (view: shaped)",
    },
    // ── $reference resolution: the .len suffix ──────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_ref_len",
        construct: SemanticConstruct::RefLen,
        grammar_body: "@entry: true\n@fact_kind: { name: lf, attributes: [family], description: \"LF.\" }\n\
                       program := mk use\n\
                       @emit_fact: { kind: lf, name: $body.len, family: p }\n\
                       mk := \"(\" word \")\" -> { body: $2.body }\n\
                       @predicate: { name: has_fact, args: [lf, $body.len], phase: post }\n\
                       use := \"[\" word \"]\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[("(ab)[xy]", true), ("(ab)[x]", false)],
        entry_rule: None,
        note: "`.len`: the fact name is the CHARACTER COUNT of the resolved text (len 2 == len 2 accepts; \
               2 vs 1 rejects)",
    },
    // ── INLINE-ACTIONS.2: winning-branch branch-start @emit_fact ────────────────────────────────────
    SemanticCase {
        name: "sem_branch_start_emit",
        construct: SemanticConstruct::BranchStartEmit,
        grammar_body: "@entry: true\n@fact_kind: { name: bmark, attributes: [family], description: \"BM.\" }\n\
                       program := tag gated\n\
                       tag := @emit_fact: { kind: bmark, name: \"one\", family: b }\n\
                              \"t1\"\n\
                            | @emit_fact: { kind: bmark, name: \"two\", family: b }\n\
                              \"t2\"\n\
                       @predicate: { name: has_fact, args: [bmark, \"one\"], phase: post }\n\
                       gated := \"!\"\n",
        inputs: &[("t1!", true), ("t2!", false)],
        entry_rule: None,
        note: "INLINE-ACTIONS.2: the WINNING branch's branch-start @emit_fact fires (branch 1 emits \
               \"one\"), the unselected branch's does not (branch 2 would emit \"two\")",
    },
    // ── @emit_fact attributes resolved from $refs ───────────────────────────────────────────────────
    SemanticCase {
        name: "sem_emit_attrs",
        construct: SemanticConstruct::EmitAttributesFromRefs,
        grammar_body: "@entry: true\n@fact_kind: { name: typed, attributes: [kindattr], description: \"Typed.\" }\n\
                       program := decl use\n\
                       @emit_fact: { kind: typed, name: $name.body, kindattr: $kind.body }\n\
                       decl := word \":\" word \";\" -> { name: { body: $1.body }, kind: { body: $3.body } }\n\
                       @predicate: { name: fact_attribute_equals, args: [typed, $name.body, kindattr, cls], phase: post, view: shaped }\n\
                       use := \"use \" word \";\" -> { name: { body: $2.body } }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            ("a:cls;use a;", true),
            ("a:fn;use a;", false),
            ("a:cls;use b;", false),
        ],
        entry_rule: None,
        note: "@emit_fact attributes from $refs: `kindattr` carries the parsed `$kind.body`; the gate \
               matches it against the literal `cls`",
    },
    // ── Library import/export: the no-dirs no-op parity ────────────────────────────────────────────
    SemanticCase {
        name: "sem_library_noop",
        construct: SemanticConstruct::LibraryNoop,
        grammar_body: "@entry: true\n@fact_kind: { name: pkg, attributes: [family], exportable: true, description: \"Pkg.\" }\n\
                       program := ex im\n\
                       @export_to_library: { kind: package, name_from: $body }\n\
                       @emit_fact: { kind: pkg, name: $body, family: p }\n\
                       ex := \"pkg \" word \";\" -> { body: $2.body }\n\
                       @import_from_library: { kind: package, name_from: $body }\n\
                       im := \"imp \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[("pkg a;imp b;", true), ("pkg a;", false)],
        entry_rule: None,
        note: "@export_to_library/@import_from_library with NO configured library dirs: both sides \
               must no-op identically (the real-I/O lane is registry-owned, out of harness scope)",
    },
    // ── Transaction-wraps-memo: gates re-evaluate fresh on a memo hit ──────────────────────────────
    SemanticCase {
        name: "sem_memo_gate_retry",
        construct: SemanticConstruct::MemoGateRetry,
        grammar_body: "@entry: true\n@fact_kind: { name: g, attributes: [family], description: \"G.\" }\n\
                       program := gated \"?\" | en gated \"!\"\n\
                       @predicate: { name: has_fact, args: [g, \"on\"], phase: post }\n\
                       gated := \"go\"\n\
                       @emit_fact: { kind: g, name: \"on\", family: f }\n\
                       en := \"on\"?\n",
        inputs: &[
            // Branch 1: `gated`'s body parses "go" (memoized) but the post gate MISSes (no fact) →
            // branch fails. Branch 2: `en` matches zero-length AND emits the fact; `gated` at the
            // SAME position memo-HITs the body — and the post gate must re-evaluate FRESH against
            // the changed store → PASS → "!" → ACCEPT. (The gate lives in the rule transaction,
            // which wraps the memo — a rule's own gates are never cached.)
            ("go!", true),
            // Same shape, but branch 2 then fails on "!" vs "?" → the branch rollback also rolls the
            // `en` emission back → REJECT.
            ("go?", false),
            ("ongo!", true),
        ],
        entry_rule: None,
        note: "transaction-wraps-memo: a memo hit on the body still re-evaluates the rule's own post \
               gate against the CURRENT store",
    },
    // ── Split-memo failure cache × store ────────────────────────────────────────────────────────────
    SemanticCase {
        name: "sem_memo_wrapper",
        construct: SemanticConstruct::MemoWrapperStaleness,
        grammar_body: "@entry: true\n@fact_kind: { name: g, attributes: [family], description: \"G.\" }\n\
                       program := wrap \"?\" | en wrap \"!\"\n\
                       wrap := gated\n\
                       @predicate: { name: has_fact, args: [g, \"on\"], phase: post }\n\
                       gated := \"go\"\n\
                       @emit_fact: { kind: g, name: \"on\", family: f }\n\
                       en := \"on\"?\n",
        inputs: &[
            // The SOUND re-anchor (MEMO-STORE-SOUNDNESS.2 — deliberate, documented): `wrap`
            // (UNANNOTATED) wraps `gated`. Branch 1: `gated`'s post gate rejects → `wrap`'s BODY
            // fails STORE-TAINTEDLY (the gate evaluation bumped the taint counter inside `wrap`'s
            // body) → the failure is cached EPOCH-STAMPED. Branch 2: `en` emits the fact
            // zero-length (bumping the store write epoch), `wrap` retries at position 0 → the
            // stale stamped failure is EVICTED, the body honestly RE-PARSES, `gated`'s gate now
            // passes → ACCEPT. HISTORY: the pre-fix store-blind failure cache replayed the stale
            // failure and this input was pinned `("go!", false)` (tool-established, session #47) —
            // that stale-REJECT pin flipped to the sound ACCEPT with the `.2` taint gate, both
            // pins recorded.
            ("go!", true),
            // Branch 1 rejects (no fact); branch 2's re-parse now ACCEPTS `wrap` (fact emitted) but
            // then fails on "!" vs "?" — the branch rollback discards the emission → REJECT.
            ("go?", false),
            ("ongo!", true),
        ],
        entry_rule: None,
        note: "taint-gated failure cache (MEMO-STORE-SOUNDNESS.2): a store-tainted body failure is \
               not cached, so a same-position retry after a zero-width store change re-parses fresh \
               and ACCEPTs — the sound composition, pinned differentially",
    },
    // ── What a remembered reading may answer (`.4`, `.5`, `.6`: `docs/tasks/artifacts/memo_store_soundness/`) ─
    SemanticCase {
        name: "sem_memo_hit_value",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@grammar_name: hit_taint_value\n\
                       @entry: true\n\
                       s = t -> $1\n\
                       t = first_try -> [\"first\", $1] | second_try -> [\"second\", $1]\n\
                       first_try = open_s emit_on body \"!\" close_s -> $3\n\
                       second_try = open_s emit_off body close_s -> $3\n\
                       body = &mid mid2 -> $2\n\
                       mid2 = mid -> [\"mid2\", $1]\n\
                       mid = leaf -> [\"mid\", $1]\n\
                       leaf = \"a\" is_on -> \"ON\" | \"a\" is_off -> \"OFF\"\n\
                       @fact_kind: { name: m, attributes: [flag], visibility: lexical, description: \"probe\" }\n\
                       @open_scope: { kind: probe_scope }\n\
                       open_s = \"\" -> \"o\"\n\
                       @close_scope: { kind: probe_scope }\n\
                       close_s = \"\" -> \"c\"\n\
                       @emit_fact: { kind: m, name: mode, flag: yes }\n\
                       emit_on = \"\" -> \"e1\"\n\
                       @emit_fact: { kind: m, name: mode, flag: no }\n\
                       emit_off = \"\" -> \"e0\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, yes], phase: pre }\n\
                       is_on = \"\" -> \"y\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, no], phase: pre }\n\
                       is_off = \"\" -> \"n\"\n",
        inputs: &[
            ("a", true),
            ("a!", true),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.4: a rule whose body gets a store-dependent result from a memo hit is stamped as well; the value is the second alternative's",
    },
    SemanticCase {
        name: "sem_memo_hit_verdict",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@grammar_name: hit_taint_verdict\n\
                       @entry: true\n\
                       s = t -> $1\n\
                       t = first_try -> [\"first\", $1] | second_try -> [\"second\", $1]\n\
                       first_try = open_s emit_on body \"!\" close_s -> $3\n\
                       second_try = open_s emit_off body close_s -> $3\n\
                       body = &mid mid2 -> $2\n\
                       mid2 = mid -> [\"mid2\", $1]\n\
                       mid = leaf -> [\"mid\", $1]\n\
                       leaf = \"a\" \"b\" is_on -> \"AB-ON\" | \"a\" is_off -> \"A-OFF\"\n\
                       @fact_kind: { name: m, attributes: [flag], visibility: lexical, description: \"probe\" }\n\
                       @open_scope: { kind: probe_scope }\n\
                       open_s = \"\" -> \"o\"\n\
                       @close_scope: { kind: probe_scope }\n\
                       close_s = \"\" -> \"c\"\n\
                       @emit_fact: { kind: m, name: mode, flag: yes }\n\
                       emit_on = \"\" -> \"e1\"\n\
                       @emit_fact: { kind: m, name: mode, flag: no }\n\
                       emit_off = \"\" -> \"e0\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, yes], phase: pre }\n\
                       is_on = \"\" -> \"y\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, no], phase: pre }\n\
                       is_off = \"\" -> \"n\"\n",
        inputs: &[
            ("a", true),
            ("ab!", true),
            ("ab", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.4: the same shape where the stale answer accepted `ab`, a text outside the language",
    },
    SemanticCase {
        name: "sem_memo_hit_failure",
        construct: SemanticConstruct::MemoWrapperStaleness,
        grammar_body: "@grammar_name: hit_taint_failure\n\
                       @entry: true\n\
                       s = t -> $1\n\
                       t = first_try -> [\"first\", $1] | second_try -> [\"second\", $1]\n\
                       first_try = open_s emit_off pre \"?\" close_s -> $3\n\
                       second_try = open_s emit_on mid2 close_s -> $3\n\
                       pre = !mid !mid2 \"a\" -> $3\n\
                       mid2 = mid -> [\"mid2\", $1]\n\
                       mid = leaf -> [\"mid\", $1]\n\
                       leaf = \"a\" is_on -> \"ON\"\n\
                       @fact_kind: { name: m, attributes: [flag], visibility: lexical, description: \"probe\" }\n\
                       @open_scope: { kind: probe_scope }\n\
                       open_s = \"\" -> \"o\"\n\
                       @close_scope: { kind: probe_scope }\n\
                       close_s = \"\" -> \"c\"\n\
                       @emit_fact: { kind: m, name: mode, flag: yes }\n\
                       emit_on = \"\" -> \"e1\"\n\
                       @emit_fact: { kind: m, name: mode, flag: no }\n\
                       emit_off = \"\" -> \"e0\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, yes], phase: pre }\n\
                       is_on = \"\" -> \"y\"\n",
        inputs: &[
            ("a", true),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.4: the same shape where the stale answer is a failure and `a` was refused",
    },
    SemanticCase {
        name: "sem_memo_scope_chain",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n\
                       s = item+ -> $1\n\
                       item = plain | group | asks | \"a\"\n\
                       plain = \"(\" word \".\" -> {k: \"plain\"}\n\
                       group = \"(\" g_open word \":\" item* g_close \")\" -> {k: \"group\"}\n\
                       word = \"n\" on -> {k: \"word\"}\n\
                       word_again = \"n\" on -> {k: \"word\"}\n\
                       @fact_kind: { name: opt, attributes: [v], visibility: lexical, description: \"an option\" }\n\
                       @emit_fact: { kind: opt, name: mode, v: on }\n\
                       on = \"\" -> {k: \"on\"}\n\
                       @predicate: { name: has_fact, args: [opt, mode], phase: pre }\n\
                       asks = \"?\" -> {k: \"asks\"}\n\
                       @predicate: { name: scope_kind_depth_below, args: [grp, 3], phase: pre }\n\
                       @open_scope: { kind: grp }\n\
                       g_open = \"\" -> {k: \"open\"}\n\
                       @close_scope: { kind: grp }\n\
                       g_close = \"\" -> {k: \"close\"}\n",
        inputs: &[
            ("(n:a)", true),
            ("(n:?)", true),
            ("(n.a", true),
            ("(n:a)?", false),
            ("(n:(n:(n:a)))", true),
            ("(n:(n:(n:(n:a))))", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.5: `word` is read first with no scope open and its effects are replayed inside the scope of `g_open`: the fact ends with the group and the open groups are counted",
    },
    SemanticCase {
        name: "sem_memo_hit_verdict_recursive",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@grammar_name: hit_taint_verdict\n\
                       @entry: true\n\
                       s = t -> $1\n\
                       t = first_try -> [\"first\", $1] | second_try -> [\"second\", $1]\n\
                       first_try = open_s emit_on body \"!\" close_s -> $3\n\
                       second_try = open_s emit_off body close_s -> $3\n\
                       body = &mid mid2 -> $2\n\
                       mid2 = mid -> [\"mid2\", $1] | \"[\" mid2 \"]\" -> $2\n\
                       mid = leaf -> [\"mid\", $1] | \"{\" mid \"}\" -> $2\n\
                       leaf = \"a\" \"b\" is_on -> \"AB-ON\" | \"a\" is_off -> \"A-OFF\"\n\
                       @fact_kind: { name: m, attributes: [flag], visibility: lexical, description: \"probe\" }\n\
                       @open_scope: { kind: probe_scope }\n\
                       open_s = \"\" -> \"o\"\n\
                       @close_scope: { kind: probe_scope }\n\
                       close_s = \"\" -> \"c\"\n\
                       @emit_fact: { kind: m, name: mode, flag: yes }\n\
                       emit_on = \"\" -> \"e1\"\n\
                       @emit_fact: { kind: m, name: mode, flag: no }\n\
                       emit_off = \"\" -> \"e0\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, yes], phase: pre }\n\
                       is_on = \"\" -> \"y\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, no], phase: pre }\n\
                       is_off = \"\" -> \"n\"\n",
        inputs: &[
            ("a", true),
            ("ab!", true),
            ("ab", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.4: with `mid` and `mid2` recursive the generated parser keeps their memo, and answered `ab` wrong as well",
    },
    SemanticCase {
        name: "sem_memo_hit_failure_recursive",
        construct: SemanticConstruct::MemoWrapperStaleness,
        grammar_body: "@grammar_name: hit_taint_failure\n\
                       @entry: true\n\
                       s = t -> $1\n\
                       t = first_try -> [\"first\", $1] | second_try -> [\"second\", $1]\n\
                       first_try = open_s emit_off pre \"?\" close_s -> $3\n\
                       second_try = open_s emit_on mid2 close_s -> $3\n\
                       pre = !mid !mid2 \"a\" -> $3\n\
                       mid2 = mid -> [\"mid2\", $1] | \"[\" mid2 \"]\" -> $2\n\
                       mid = leaf -> [\"mid\", $1] | \"{\" mid \"}\" -> $2\n\
                       leaf = \"a\" is_on -> \"ON\"\n\
                       @fact_kind: { name: m, attributes: [flag], visibility: lexical, description: \"probe\" }\n\
                       @open_scope: { kind: probe_scope }\n\
                       open_s = \"\" -> \"o\"\n\
                       @close_scope: { kind: probe_scope }\n\
                       close_s = \"\" -> \"c\"\n\
                       @emit_fact: { kind: m, name: mode, flag: yes }\n\
                       emit_on = \"\" -> \"e1\"\n\
                       @emit_fact: { kind: m, name: mode, flag: no }\n\
                       emit_off = \"\" -> \"e0\"\n\
                       @predicate: { name: latest_fact_attribute_equals, args: [m, flag, yes], phase: pre }\n\
                       is_on = \"\" -> \"y\"\n",
        inputs: &[
            ("a", true),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.4: the failure form that a generated parser answered wrong as well",
    },
    SemanticCase {
        name: "sem_memo_scope_chain_directive",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n\
                       s = item+ -> $1\n\
                       item = plain | group | asks | \"a\"\n\
                       plain = \"(\" word \".\" -> {k: \"plain\"}\n\
                       group = \"(\" g_open word \":\" item* g_close \")\" -> {k: \"group\"}\n\
                       @fact_kind: { name: noted, attributes: [v], visibility: lexical, description: \"a word\" }\n\
                       @emit_fact: { kind: noted, name: w, v: yes }\n\
                       word = \"n\" on -> {k: \"word\"}\n\
                       word_again = \"n\" on -> {k: \"word\"}\n\
                       @fact_kind: { name: opt, attributes: [v], visibility: lexical, description: \"an option\" }\n\
                       @emit_fact: { kind: opt, name: mode, v: on }\n\
                       on = \"\" -> {k: \"on\"}\n\
                       @predicate: { name: has_fact, args: [opt, mode], phase: pre }\n\
                       asks = \"?\" -> {k: \"asks\"}\n\
                       @predicate: { name: scope_kind_depth_below, args: [grp, 3], phase: pre }\n\
                       @open_scope: { kind: grp }\n\
                       g_open = \"\" -> {k: \"open\"}\n\
                       @close_scope: { kind: grp }\n\
                       g_close = \"\" -> {k: \"close\"}\n",
        inputs: &[
            ("(n:a)", true),
            ("(n:?)", true),
            ("(n.a", true),
            ("(n:a)?", false),
            ("(n:(n:(n:a)))", true),
            ("(n:(n:(n:(n:a))))", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.5: a directive on `word` keeps its memo in the generated parser, which answered wrong as well",
    },
    SemanticCase {
        name: "sem_memo_entry_stamp_recursive",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n\
                       s = t -> $1\n\
                       @fact_kind: { name: noted, attributes: [v], visibility: lexical, description: \"n\" }\n\
                       @emit_fact: { kind: noted, name: w, v: yes }\n\
                       t = once once \"a\" -> {k: \"s\"}\n\
                       once = first -> $1 | \"m\" once -> $2\n\
                       once_again = first -> $1\n\
                       @fact_kind: { name: seen, attributes: [v], visibility: lexical, description: \"first was read\" }\n\
                       @predicate: { name: lacks_fact, args: [seen, it], phase: pre }\n\
                       @emit_fact: { kind: seen, name: it, v: yes }\n\
                       first = \"\" -> {k: \"first\"}\n",
        inputs: &[
            ("a", false),
            ("ma", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.6: the form that a generated parser answered wrong as well",
    },
    SemanticCase {
        name: "sem_memo_lost_answer",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n\
                       s = t -> $1\n\
                       @fact_kind: { name: noted, attributes: [v], visibility: lexical, description: \"n\" }\n\
                       @emit_fact: { kind: noted, name: w, v: yes }\n\
                       t = group \"x\" -> {k: \"x\"} | group \"y\" -> {k: \"y\"}\n\
                       @emit_fact: { kind: noted, name: i, v: yes }\n\
                       item = group \"x\" -> {k: \"x\"} | group \"y\" -> {k: \"y\"} | \"a\" -> {k: \"a\"}\n\
                       group = g_open item g_close -> $2\n\
                       @predicate: { name: scope_kind_depth_below, args: [grp, 100], phase: pre }\n\
                       @open_scope: { kind: grp }\n\
                       g_open = \"(\" -> {k: \"open\"}\n\
                       @close_scope: { kind: grp }\n\
                       g_close = \")\" -> {k: \"close\"}\n",
        inputs: &[
            ("((((((((a)y)y)y)y)y)y)y)y", true),
            ("((((((((a)y)y)y)y)y)y)y", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.6: two alternatives begin with one nested group; the second finds the reading of the first",
    },
    SemanticCase {
        name: "sem_memo_entry_stamp",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n\
                       s = once once \"a\" -> {k: \"s\"}\n\
                       once = first -> $1\n\
                       once_again = first -> $1\n\
                       @fact_kind: { name: seen, attributes: [v], visibility: lexical, description: \"first was read\" }\n\
                       @predicate: { name: lacks_fact, args: [seen, it], phase: pre }\n\
                       @emit_fact: { kind: seen, name: it, v: yes }\n\
                       first = \"\" -> {k: \"first\"}\n",
        inputs: &[
            ("a", false),
        ],
        entry_rule: None,
        note: "MEMO-STORE-SOUNDNESS.6: `first` asks and writes; asked again in the store it left, it must be read again and fail",
    },
    // ── Split-memo SUCCESS cache × store (the `.1`-confirmed sibling, promoted probe grammars) ─────
    SemanticCase {
        name: "sem_memo_success_verdict",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n@fact_kind: { name: g, attributes: [family], description: \"G.\" }\n\
                       program := pick \"?\" | en pick \"!\"\n\
                       pick := wide | narrow\n\
                       @predicate: { name: has_fact, args: [g, \"on\"], phase: post }\n\
                       wide := \"gox\"\n\
                       narrow := \"go\"\n\
                       @emit_fact: { kind: g, name: \"on\", family: f }\n\
                       en := \"on\"?\n",
        inputs: &[
            // THE verdict pin (MEMO-STORE-SOUNDNESS.1 probe → .2 sound anchor): branch 1 — `wide`'s
            // gate misses (no fact) so `narrow` wins `pick` store-TAINTEDLY (end 2, cached
            // epoch-stamped); `"?"` misses at byte 2. Branch 2 — `en` emits zero-width (epoch
            // bump), the stale stamped win is EVICTED and `pick` re-parses fresh at position 0:
            // `wide` now passes its gate, wins the tournament at end 3, `"!"` matches → ACCEPT.
            // HISTORY: pre-fix the stale cached narrow win replayed (end 2) and this input
            // REJECTED — the `.1`-measured staleness, deliberately flipped by the taint gate.
            ("gox!", true),
            // Store-free accept control: branch 1 wins directly via `narrow` + `"?"`.
            ("go?", true),
            // Both-reject control: stale or fresh, no branch aligns.
            ("gox?", false),
            // Fresh-position control: `en` consumes "on", `pick` runs at a NEW position — no
            // same-position retry involved.
            ("ongo!", true),
        ],
        entry_rule: None,
        note: "taint-gated SUCCESS cache (MEMO-STORE-SOUNDNESS.2): a store-tainted tournament win is \
               not cached, so the same-position retry after a zero-width emission re-runs the \
               tournament and the LONGER gated branch wins — verdict-observable soundness pin",
    },
    SemanticCase {
        name: "sem_memo_success_ast",
        construct: SemanticConstruct::MemoSuccessStaleness,
        grammar_body: "@entry: true\n@fact_kind: { name: g, attributes: [family], description: \"G.\" }\n\
                       program := pick \"?\" | en pick \"!\"\n\
                       pick := special | normal\n\
                       @predicate: { name: has_fact, args: [g, \"on\"], phase: post }\n\
                       special := \"go\" -> { kind: \"special_pick\" }\n\
                       normal := \"go\" -> { kind: \"normal_pick\" }\n\
                       @emit_fact: { kind: g, name: \"on\", family: f }\n\
                       en := \"on\"?\n",
        inputs: &[
            // The tree pin (equal-length branches, shaped `kind` markers): branch 2's fresh re-parse
            // (taint gate — the branch-1 `normal` win was cached epoch-stamped and EVICTED after
            // `en`'s zero-width emission bumped the epoch) lets `special` pass its gate and win the
            // tie → ACCEPT shaped `special_pick`. Pre-fix the stale `normal_pick` tree replayed
            // (same verdict, WRONG tree — the `.1` AST-observable staleness). The verdict anchor
            // alone cannot see the marker; the interpreter-vs-oracle BYTE-IDENTICAL AST comparison
            // is what pins the tree (plus the `--ignored` probe's marker check).
            ("go!", true),
            // Store-free control: accepts as `normal_pick` via branch 1 (gate off, tie → but
            // `special`'s gate rejects, so `normal` wins legitimately).
            ("go?", true),
            // Fresh-position control: `en` consumes "on", the gate passes at the new position →
            // `special_pick` wins the tie.
            ("ongo!", true),
        ],
        entry_rule: None,
        note: "taint-gated SUCCESS cache, tree-observable twin: the same-position retry re-runs the \
               equal-length tournament under the NEW store — byte-identical AST comparison pins the \
               special_pick/normal_pick winner on both implementations",
    },
    // ── SC-08 value-constraint guards (STIMULI-SIGNOFF.13.2 — the interpreter mirror pins) ─────────
    SemanticCase {
        name: "sem_value_enum_guard",
        construct: SemanticConstruct::ValueEnumGuard,
        grammar_body: "@entry: true\nprogram := token\n\
                       @enum: [\"aa\", \"bb\"]\n\
                       token := /[a-z]+/\n",
        inputs: &[
            ("aa", true),
            ("bb", true),
            // Structurally matches /[a-z]+/; the emitted enum membership guard rejects it.
            ("cc", false),
            // A superstring of an allowed value is NOT in the set — membership is exact.
            ("aab", false),
        ],
        entry_rule: None,
        note: "@enum membership guard on a regex atom: in-set values ACCEPT, any other structurally \
               valid match REJECTs (the emitted guard runs right after match_regex)",
    },
    SemanticCase {
        name: "sem_value_regex_guard",
        construct: SemanticConstruct::ValueRegexGuard,
        grammar_body: "@entry: true\nprogram := token\n\
                       @regex: \"[A-Z]{2}\"\n\
                       token := /[A-Za-z]+/\n",
        inputs: &[
            ("AB", true),
            // The payload pattern matches only a PREFIX (0..2 of 3) — the full-match discipline
            // (`m.start() == 0 && m.end() == matched_str.len()`) must reject.
            ("ABC", false),
            // First `find` hit starts at offset 1 — start != 0 must reject.
            ("xAB", false),
            ("Ab", false),
        ],
        entry_rule: None,
        note: "@regex guard is FULL-match: a prefix-only or offset match of the constraint pattern \
               rejects even though the atom's own token regex matched",
    },
    SemanticCase {
        name: "sem_value_range_guard",
        construct: SemanticConstruct::ValueRangeGuard,
        grammar_body: "@entry: true\nprogram := token\n\
                       @range: [0, 255]\n\
                       token := /[0-9a-z]+/\n",
        inputs: &[
            // Inclusive boundary anchors (the PCRE2-callout-bound shape `.3.16` will declare).
            ("0", true),
            ("255", true),
            ("256", false),
            // Structurally valid match that does not parse as f64 — the emitted guard's
            // "is not numeric" arm.
            ("zz", false),
        ],
        entry_rule: None,
        note: "@range numeric guard: inclusive [0, 255] boundaries accept, max+1 rejects, and a \
               non-numeric match rejects through the f64-parse arm",
    },
    SemanticCase {
        name: "sem_value_len_guard",
        construct: SemanticConstruct::ValueLenGuard,
        grammar_body: "@entry: true\nprogram := token\n\
                       @len: [2, 3]\n\
                       token := /[a-z]+/\n",
        inputs: &[
            ("ab", true),
            ("abc", true),
            ("a", false),
            ("abcd", false),
        ],
        entry_rule: None,
        note: "@len guard on chars().count(): inclusive [2, 3] boundaries accept, one-off lengths \
               on both sides reject",
    },
    SemanticCase {
        name: "sem_value_guard_backtrack",
        construct: SemanticConstruct::ValueGuardBacktrack,
        grammar_body: "@entry: true\nprogram := small \"!\" | wide \"!\"\n\
                       @range: [0, 9]\n\
                       small := /[0-9]+/ -> { kind: \"small_pick\" }\n\
                       wide := /[0-9]+/ -> { kind: \"wide_pick\" }\n",
        inputs: &[
            // small's guard rejects 42 (> 9) — an ordinary backtrackable Err — so branch 2 wins
            // and the parse ACCEPTs as wide_pick. Pre-mirror the interpreter accepted this via
            // branch 1 (guard-blind small_pick): SAME verdict, WRONG tree — the byte-identical
            // AST comparison is what pins the divergence, like sem_memo_success_ast.
            ("42!", true),
            // In-range: small's guard passes and branch 1 wins the equal-length tie → small_pick.
            ("7!", true),
            // Both branches fail structurally — reject control.
            ("x!", false),
        ],
        entry_rule: None,
        note: "a value-guard rejection is BACKTRACKABLE: the guarded alternative loses the \
               tournament to its sibling (verdict still ACCEPT); which branch wins is pinned by \
               the byte-identical AST comparison",
    },
    // ── RULE-SPAN-VALUE-CONSTRAINT.2: the general value_compare builtin ──────────────────────────────
    SemanticCase {
        name: "sem_value_compare",
        construct: SemanticConstruct::ValueCompare,
        // Six `value_compare` post-gates, one per op, over two positional captures ($2, $4) of each
        // pair rule (`<letter> num "," num`). The whole `program` sequence requires all six pairs, so
        // flipping ONE pair to violate its op yields a whole-program REJECT — a live, per-op
        // discriminating anchor. `num := /[0-9]+/`; the leading letters delimit the pairs (no layout
        // needed). The comparison is the shared `compare_predicate_values` (decimal-integer when both
        // parse, lexical fallback otherwise; eq/ne textual).
        grammar_body: "@entry: true\nprogram := lt_p le_p gt_p ge_p eq_p ne_p\n\
                       @predicate: { name: value_compare, args: [$2, lt, $4], phase: post }\n\
                       lt_p := \"a\" num \",\" num\n\
                       @predicate: { name: value_compare, args: [$2, le, $4], phase: post }\n\
                       le_p := \"b\" num \",\" num\n\
                       @predicate: { name: value_compare, args: [$2, gt, $4], phase: post }\n\
                       gt_p := \"c\" num \",\" num\n\
                       @predicate: { name: value_compare, args: [$2, ge, $4], phase: post }\n\
                       ge_p := \"d\" num \",\" num\n\
                       @predicate: { name: value_compare, args: [$2, eq, $4], phase: post }\n\
                       eq_p := \"e\" num \",\" num\n\
                       @predicate: { name: value_compare, args: [$2, ne, $4], phase: post }\n\
                       ne_p := \"f\" num \",\" num\n\
                       num := /[0-9]+/\n",
        inputs: &[
            // All six ops satisfied → ACCEPT. a:1<2 b:2<=2 c:3>1 d:2>=2 e:5==5 f:1!=2.
            ("a1,2b2,2c3,1d2,2e5,5f1,2", true),
            // One op violated at a time (rest satisfied) → whole-program REJECT (per-op discriminating).
            ("a2,1b2,2c3,1d2,2e5,5f1,2", false), // lt: 2<1 false
            ("a1,2b3,2c3,1d2,2e5,5f1,2", false), // le: 3<=2 false
            ("a1,2b2,2c1,3d2,2e5,5f1,2", false), // gt: 1>3 false
            ("a1,2b2,2c3,1d1,2e5,5f1,2", false), // ge: 1>=2 false
            ("a1,2b2,2c3,1d2,2e5,6f1,2", false), // eq: 5==6 false
            ("a1,2b2,2c3,1d2,2e5,5f2,2", false), // ne: 2!=2 false
            // NUMERIC coercion, not lexical: lt on "05" vs "4" is 5<4=false → REJECT (lexical
            // "05"<"4" would be TRUE, so a REJECT here proves the i64 numeric path).
            ("a05,4b2,2c3,1d2,2e5,5f1,2", false),
            // NUMERIC eq: "05"=="5" is 5==5=true → ACCEPT (lexical "05"=="5" is false, so an ACCEPT
            // here proves numeric equality of the eq op with a leading-zero operand).
            ("a1,2b2,2c3,1d2,2e05,5f1,2", true),
        ],
        entry_rule: None,
        note: "value_compare over positional captures: all six ops (lt/le/gt/ge/eq/ne) each \
               verdict-changing, plus leading-zero anchors proving decimal-integer (not lexical) \
               coercion — the proving shape for REGEX-PCRE2-FIDELITY.4.3 counted-quantifier order",
    },
    SemanticCase {
        name: "sem_value_compare_backtrack",
        construct: SemanticConstruct::ValueCompareBacktrack,
        // Mirrors sem_value_guard_backtrack with a value_compare gate: `ordered` is post-gated on
        // $1 lt $3; `any_pair` is the ungated same-shape sibling. When the gate fails the parse
        // does NOT die — `ordered` loses the tournament to `any_pair` (backtrackable Err).
        grammar_body: "@entry: true\nprogram := ordered \"!\" | any_pair \"!\"\n\
                       @predicate: { name: value_compare, args: [$1, lt, $3], phase: post }\n\
                       ordered := num \"-\" num -> { kind: \"ordered_pick\" }\n\
                       any_pair := num \"-\" num -> { kind: \"any_pick\" }\n\
                       num := /[0-9]+/\n",
        inputs: &[
            // ordered's gate 2<1 fails → branch 1 loses → any_pair wins → any_pick. SAME verdict
            // (ACCEPT), the winning branch (tree) is what the byte-identical AST comparison pins.
            ("2-1!", true),
            // ordered's gate 1<2 passes → branch 1 wins the equal-length tie → ordered_pick.
            ("1-2!", true),
            // Both branches fail structurally (num needs digits) → reject control.
            ("x-y!", false),
        ],
        entry_rule: None,
        note: "a value_compare post-rejection is BACKTRACKABLE: the gated `ordered` alternative loses \
               the tournament to its ungated sibling `any_pair` (verdict still ACCEPT); which branch \
               wins is pinned by the byte-identical AST comparison",
    },
    // ── RAWCAP-TRANSFORM-PATH.2: positional raw-view predicate on a non-`Or` `->` rule ──────────────
    SemanticCase {
        name: "sem_value_compare_under_transform",
        construct: SemanticConstruct::ValueCompareUnderTransform,
        // The un-worked-around REGEX-PCRE2-FIDELITY.4.3 shape: a POSITIONAL value_compare on a non-`Or`
        // Sequence rule that ALSO carries a `->` return transform. `checked_pair` is the TOP-LEVEL
        // entry (no recovering sibling `Or`), so the pre-fix positional hard-error is FATAL → REJECT.
        // The `->` shadows `result` with the shaped Json `{min,max}`; a positional `$N` has no slot in
        // a Json object, so pre-fix `resolve_positional_semantic_reference` returns None on the Json
        // (`ast_based_generator.rs` `_ => None`) → `resolve_semantic_predicate_spec_against_content`
        // hard-errors ("could not resolve attribute reference '$1'") → REJECT for EVERY input. The
        // RAWCAP-TRANSFORM-PATH.2 fix captures the raw body content before the transform (gated to the
        // narrow positional case by `needs_positional_raw_post_capture_for_rule`), so post-fix `$1`/`$3`
        // resolve against the ordered raw captures and the comparison decides the verdict. The sibling
        // `sem_value_compare` proves the SAME positional value_compare WITHOUT a `->` already works
        // (POSITIONAL-PAYLOAD-REFS.2 — raw never shadowed); this case adds the `->` that used to break
        // it. Byte-identical interpreter vs oracle by construction (both carry the fix).
        grammar_body: "@entry: true\n@predicate: { name: value_compare, args: [$1, le, $3], phase: post }\n\
                       checked_pair := num \",\" num -> { min: $1, max: $3 }\n\
                       num := /[0-9]+/\n",
        inputs: &[
            // Post-fix: $1=1 le $3=2 → accept; the `->` still shapes the AST to {min,max}.
            ("1,2", true),
            // Post-fix: boundary $1=2 le $3=2 → accept.
            ("2,2", true),
            // Post-fix: $1=2 le $3=1 false → post-predicate rejects the top-level rule → REJECT.
            ("2,1", false),
            // NUMERIC (not lexical) coercion: 05 le 4 is 5<=4 false → REJECT (lexical "05"<="4" true).
            ("05,4", false),
            // Structural reject control (num needs digits).
            ("a,b", false),
        ],
        entry_rule: None,
        note: "RAWCAP-TRANSFORM-PATH.2: a POSITIONAL ($N) raw-view value_compare on a non-`Or` rule \
               that ALSO carries a `->` transform resolves against the raw body content captured before \
               the transform shadows it (pre-fix it hard-errored → REJECT; the un-worked-around \
               REGEX-PCRE2-FIDELITY.4.3 shape). Named refs on `->` rules keep resolving against the \
               shaped Json (SEMREF-SHAPED), so this narrow positional capture cannot regress them",
    },
    // ── RULE-SPAN-VALUE-CONSTRAINT.3: the value_compare_codepoint builtin ────────────────────────────
    SemanticCase {
        name: "sem_value_compare_codepoint",
        construct: SemanticConstruct::ValueCompareCodepoint,
        // Six `value_compare_codepoint` post-gates, one per op, over two positional captures ($2, $4)
        // of each pair rule (`<letter> catom "-" catom ";"`). The whole `program` requires all six
        // pairs, so flipping ONE pair to violate its op yields a whole-program REJECT — a live, per-op
        // discriminating anchor. `catom := /[^-;]+/` captures each raw endpoint SPELLING (the leading
        // letters + `-`/`;` delimiters bound the pairs; no layout needed). Each op decodes both
        // operands as a CODE POINT before comparing: bare char (`a`/`z`), hex `\x30`/`\x{100}`/`\x{FF}`,
        // octal `\101`/`\102`, control `\cA`/`\cB`, named `\a`. Several inputs discriminate code-point
        // from textual/`i64` ordering (a plain `value_compare` would give the OPPOSITE verdict).
        // Which text names which character is the grammar's `@character_spellings` (`ENGINE-UNIVERSAL-SERVICES.161`).
        grammar_body: "@character_spellings: [ { open: \"\\\\x{\", close: \"}\", base: 16 }, { open: \"\\\\x\", base: 16, most: 2 }, \
                       { open: \"\\\\c\", upper: true, xor: 64 }, { open: \"\\\\\", base: 8, most: 3 }, { open: \"\\\\a\", value: 7 } ]\n\
                       @entry: true\nprogram := lt_p le_p gt_p ge_p eq_p ne_p\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, lt, $4], phase: post }\n\
                       lt_p := \"a\" catom \"-\" catom \";\"\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, le, $4], phase: post }\n\
                       le_p := \"b\" catom \"-\" catom \";\"\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, gt, $4], phase: post }\n\
                       gt_p := \"c\" catom \"-\" catom \";\"\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, ge, $4], phase: post }\n\
                       ge_p := \"d\" catom \"-\" catom \";\"\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, eq, $4], phase: post }\n\
                       eq_p := \"e\" catom \"-\" catom \";\"\n\
                       @predicate: { name: value_compare_codepoint, args: [$2, ne, $4], phase: post }\n\
                       ne_p := \"f\" catom \"-\" catom \";\"\n\
                       catom := /[^-;]+/\n",
        inputs: &[
            // All six ops satisfied → ACCEPT. lt 48<57 (\x30,\x39); le 97<=122 (a,z); gt 256>255
            // (\x{100},\x{FF}) — the gt pair ALSO discriminates code-point from textual ("\x{100}"
            // sorts BEFORE "\x{FF}", so textual gt would be FALSE); ge 2>=1 (\cB,\cA control decode);
            // eq 65==65 (\101 octal == bare A — textual "\101"!="A", so an ACCEPT proves cross-form
            // code-point equality); ne 7!=98 (\a named escape != b).
            ("a\\x30-\\x39;ba-z;c\\x{100}-\\x{FF};d\\cB-\\cA;e\\101-A;f\\a-b;", true),
            // One op violated at a time (rest satisfied) → whole-program REJECT (per-op discriminating).
            ("a\\x39-\\x30;ba-z;c\\x{100}-\\x{FF};d\\cB-\\cA;e\\101-A;f\\a-b;", false), // lt: 57<48 false
            ("a\\x30-\\x39;bz-a;c\\x{100}-\\x{FF};d\\cB-\\cA;e\\101-A;f\\a-b;", false), // le: 122<=97 false (DESCENDING literal, the .4.5.c headline)
            ("a\\x30-\\x39;ba-z;c\\x{FF}-\\x{100};d\\cB-\\cA;e\\101-A;f\\a-b;", false), // gt: 255>256 false (textual "\x{FF}">"\x{100}" TRUE — proves code-point)
            ("a\\x30-\\x39;ba-z;c\\x{100}-\\x{FF};d\\cA-\\cB;e\\101-A;f\\a-b;", false), // ge: 1>=2 false
            ("a\\x30-\\x39;ba-z;c\\x{100}-\\x{FF};d\\cB-\\cA;e\\102-A;f\\a-b;", false), // eq: 66==65 false (\102 octal)
            ("a\\x30-\\x39;ba-z;c\\x{100}-\\x{FF};d\\cB-\\cA;e\\101-A;f\\a-\\x07;", false), // ne: 7!=7 false (\a==\x07, textual "\a"!="\x07" TRUE — proves code-point)
            // Undecodable operand (`\x{}` empty braces) → decode None → the gt gate is INAPPLICABLE
            // (non-blocking), so the pair is NOT rejected and, with the rest satisfied, the program
            // ACCEPTS — proving the `?`-on-malformed / None-non-blocking convention.
            ("a\\x30-\\x39;ba-z;c\\x{}-\\x{FF};d\\cB-\\cA;e\\101-A;f\\a-b;", true),
        ],
        entry_rule: None,
        note: "value_compare_codepoint over positional captures: all six ops each verdict-changing with \
               hex/octal/control/named-escape endpoints, code-point-vs-textual discriminators \
               (\\x{FF} vs \\x{100}; \\a vs \\x07; descending literal z-a), and a None-non-blocking \
               anchor — the proving shape for REGEX-PCRE2-FIDELITY.4.5.c class-range order",
    },
    // ── FINAL-PHASE-PREDICATE.2: the whole-input forward-reference gate ──────────────────────────────
    SemanticCase {
        name: "sem_final_forward_gate",
        construct: SemanticConstruct::FinalForwardGate,
        // The reference `use` parses and COMMITS (enqueuing a `has_fact` obligation resolved to the
        // concrete name) BEFORE `decl` — so a `post` gate on `use` would fire against a store that does
        // not yet hold the definition and REJECT the legal forward reference. `phase: final` defers the
        // check to parse completion, when `decl`'s `@emit_fact` is already in the store.
        grammar_body: "@entry: true\n@fact_kind: { name: name_decl, attributes: [family], description: \"A declared name.\" }\n\
                       program := use decl\n\
                       @predicate: { name: has_fact, args: [name_decl, $body], phase: final }\n\
                       use := \"use \" word \";\" -> { body: $2.body }\n\
                       @emit_fact: { kind: name_decl, name: $body, family: var }\n\
                       decl := \"decl \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            // Forward reference: `use a` references `a`, whose `decl a` appears LATER — the whole-input
            // obligation holds at completion → ACCEPT. A `post` gate could NOT accept this.
            ("use a;decl a;", true),
            // The referenced name (`a`) is never declared anywhere (only `b` is) → the obligation fails
            // at completion → whole-parse REJECT.
            ("use a;decl b;", false),
        ],
        entry_rule: None,
        note: "phase:final has_fact over a LEGAL FORWARD REFERENCE: definition-appears-later ACCEPTs \
               (post cannot), name-never-defined REJECTs at parse completion",
    },
    // ── FINAL-PHASE-PREDICATE.2: obligation rollback under speculation (C3-B for obligations) ────────
    SemanticCase {
        name: "sem_final_rollback_speculation",
        construct: SemanticConstruct::FinalRollbackSpeculation,
        // `choice` is a longest-match tournament. `shortref` carries the `phase: final` obligation and
        // commits (enqueuing it); `longref` is longer and carries none. When `longref` wins, `shortref`'s
        // obligation must be DISCARDED with its losing branch — otherwise discharge would check an
        // undefined name and wrongly reject the valid parse.
        grammar_body: "@entry: true\n@fact_kind: { name: name_decl, attributes: [family], description: \"A declared name.\" }\n\
                       program := choice\n\
                       @predicate: { name: has_fact, args: [name_decl, $body], phase: final }\n\
                       shortref := \"use \" word \";\" -> { body: $2.body }\n\
                       longref := \"use \" word \";more\"\n\
                       choice := shortref | longref\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            // `longref` (10 chars) beats `shortref` (6 chars) on longest-match. `shortref` committed and
            // enqueued a `has_fact(name_decl, a)` obligation, but LOST — it must not survive. With no
            // obligation left, discharge is empty → ACCEPT. A LEAKED obligation would REJECT (a undefined).
            ("use a;more", true),
            // `longref` needs a trailing `more`; on `use a;` it fails, so `shortref` WINS and its
            // obligation persists to discharge: `has_fact(name_decl, a)` with `a` never declared →
            // whole-parse REJECT. Pins the winning branch's obligation actually firing.
            ("use a;", false),
        ],
        entry_rule: None,
        note: "a phase:final obligation enqueued by a LOSING tournament branch is discarded (ACCEPT), \
               the WINNING branch's obligation discharges (REJECT) — the C3-B rollback discipline \
               extended to deferred obligations",
    },
    // ── FINAL-PHASE-PREDICATE.3: multi-branch shaped-key final predicate under the DEFAULT view ──────
    SemanticCase {
        name: "sem_final_multibranch_shaped_ref",
        construct: SemanticConstruct::FinalMultiBranchShapedRef,
        // `ref` is a MULTI-BRANCH (`Or`) rule; each branch produces a shaped `-> { r: … }`. The
        // `phase: final has_fact(name_decl, $r)` uses the DEFAULT `view: raw` (no explicit
        // `view: shaped`). A multi-branch tournament captures the winner's RAW `Sequence` as the
        // raw-view content, so `$r` (a shaped object key) MISSES the raw view and resolves ONLY via
        // the FINAL-PHASE-PREDICATE.3 other-view fallback. A single-branch rule resolved the same
        // key by the `semantic_raw_content == None` accident — which is exactly why the `.2`
        // single-branch final cases could not exercise this path.
        grammar_body: "@entry: true\n@fact_kind: { name: name_decl, attributes: [family], description: \"A declared name.\" }\n\
                       program := ref decl\n\
                       @predicate: { name: has_fact, args: [name_decl, $r], phase: final }\n\
                       ref := \"k<\" word \">\" -> { r: $2.body } | \"g<\" word \">\" -> { r: $2.body }\n\
                       @emit_fact: { kind: name_decl, name: $body, family: var }\n\
                       decl := \"decl \" word \";\" -> { body: $2.body }\n\
                       word := /[a-z]+/ -> { body: $1 }\n",
        inputs: &[
            // Branch 1 (`k<a>`) wins and enqueues `has_fact(name_decl, a)` — its shaped `$r` resolves
            // only via the other-view fallback. `decl a;` declares `a` LATER → obligation holds at
            // completion → ACCEPT. Before FINAL-PHASE-PREDICATE.3 this REJECTed even the defined name.
            ("k<a>decl a;", true),
            // Branch 2 (`g<a>`) wins — exercises the OTHER branch through the same fallback → ACCEPT.
            ("g<a>decl a;", true),
            // The referenced name (`a`) is never declared (only `b` is) → obligation fails → REJECT,
            // proving the fallback resolves the concrete name (not a blanket accept).
            ("k<a>decl b;", false),
        ],
        entry_rule: None,
        note: "phase:final shaped-key $r on a MULTI-BRANCH rule under the DEFAULT view: the shaped key \
               misses the raw-view winner Sequence and resolves via the .3 other-view fallback — \
               forward-ACCEPT on both branches, undefined-REJECT",
    },
];

/// The result of running the differential over one semantic case's isolating grammar. Mirrors the
/// `.6.1` report shape (the samples reuse the shared [`SampleOutcome`]).
#[derive(Debug, Clone)]
pub struct SemanticCaseReport {
    /// The case name.
    pub name: String,
    /// The construct isolated.
    pub construct: SemanticConstruct,
    /// A setup failure (grammar write / oracle tool missing) that stopped the run entirely.
    pub load_error: Option<String>,
    /// One entry per input.
    pub samples: Vec<SampleOutcome>,
}

impl SemanticCaseReport {
    /// A case is clean iff it loaded, compared ≥1 sample, every sample was byte-identical
    /// interpreter-vs-oracle, AND every independent anchor held.
    pub fn is_clean(&self) -> bool {
        self.load_error.is_none()
            && !self.samples.is_empty()
            && self.samples.iter().all(|s| s.agreed && s.anchor_ok)
    }

    /// A one-line human summary for the scouting report.
    pub fn summary_line(&self) -> String {
        if let Some(err) = &self.load_error {
            return format!("{:<24} LOAD-ERROR  {}", self.name, err);
        }
        let diverged = self.samples.iter().filter(|s| !s.agreed).count();
        let anchor_miss = self.samples.iter().filter(|s| !s.anchor_ok).count();
        let verdict = if self.is_clean() { "CLEAN " } else { "FAIL  " };
        let first = self
            .samples
            .iter()
            .find(|s| !s.agreed || !s.anchor_ok)
            .and_then(|s| s.divergence.clone())
            .map(|d| format!("  first: {d}"))
            .unwrap_or_default();
        format!(
            "{:<24} {} samples={} diverge={} anchor_miss={}{}",
            self.name,
            verdict,
            self.samples.len(),
            diverged,
            anchor_miss,
            first,
        )
    }
}

/// Run the interpreter and the compile-and-run oracle over one semantic case, collecting divergences.
/// Never panics — a plumbing failure becomes a `load_error` (setup) or a recorded divergence (per
/// input). Identical driver shape to the `.6.1` [`run_combinator_case`]; the comparator is shared.
#[cfg(feature = "ebnf_dual_run")]
pub fn run_semantic_case(
    case: &SemanticCase,
    grammars_dir: &Path,
    opts: &CompileAndParseOptions,
) -> SemanticCaseReport {
    use crate::parse_harness_interpreter::{InterpretOptions, interpret_parse};

    let mut report = SemanticCaseReport {
        name: case.name.to_string(),
        construct: case.construct,
        load_error: None,
        samples: Vec::new(),
    };

    let grammar_path = grammars_dir.join(format!("{}.ebnf", case.name));
    if let Err(e) = std::fs::write(&grammar_path, case.grammar_body) {
        report.load_error = Some(format!("could not write synthetic grammar: {e}"));
        return report;
    }

    let interp_opts = InterpretOptions {
        entry_rule: case.entry_rule.map(str::to_string),
        ..Default::default()
    };
    let case_opts = CompileAndParseOptions {
        entry_rule: case.entry_rule.map(str::to_string),
        ..opts.clone()
    };

    for (input, expected_accept) in case.inputs {
        let interp = interpret_parse(&grammar_path, input, &interp_opts);
        let oracle = compile_and_parse(&grammar_path, input, &case_opts);
        report.samples.push(compare(input, *expected_accept, interp, oracle));
    }

    report
}

/// Run every [`SEMANTIC_CASES`] entry through [`run_semantic_case`] in a shared oracle workdir (one
/// `pgen` dependency compile for the whole suite). Same contract as the `.6.1` driver.
#[cfg(feature = "ebnf_dual_run")]
pub fn evaluate_all_semantic_cases(
    ast_pipeline_bin: &Path,
    workdir: &Path,
) -> std::io::Result<Vec<SemanticCaseReport>> {
    let grammars_dir = workdir.join("grammars");
    std::fs::create_dir_all(&grammars_dir)?;

    let opts = CompileAndParseOptions {
        ast_pipeline_bin: Some(ast_pipeline_bin.to_path_buf()),
        workdir: Some(workdir.to_path_buf()),
        keep_workdir: true,
        ..Default::default()
    };

    Ok(SEMANTIC_CASES
        .iter()
        .map(|case| run_semantic_case(case, &grammars_dir, &opts))
        .collect())
}

/// [`evaluate_all_semantic_cases`] on a large-stack worker (the shared `.6.1` worker — the interpreter
/// side needs the bigger stack; the oracle runs in its own subprocess).
#[cfg(feature = "ebnf_dual_run")]
pub fn evaluate_all_semantic_cases_on_large_stack(
    ast_pipeline_bin: PathBuf,
    workdir: PathBuf,
) -> std::io::Result<Vec<SemanticCaseReport>> {
    run_on_large_stack(move || evaluate_all_semantic_cases(&ast_pipeline_bin, &workdir))
}

#[cfg(all(test, feature = "ebnf_dual_run"))]
mod gate {
    use super::*;

    /// The shared oracle workdir for the whole suite (one `pgen` compile). Distinct from the `.6.1`
    /// workdir so the two gates never race each other's `compile_and_parse` scratch crates.
    fn suite_workdir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/parse_harness_semantic")
    }

    /// Skip (with a clear message) if the oracle codegen binary is not built.
    fn oracle_bin_or_skip() -> Option<PathBuf> {
        let bin = default_ast_pipeline_bin();
        if bin.is_file() {
            Some(bin)
        } else {
            eprintln!(
                "skipping PARSE-HARNESS.6.2 semantic suite: {} not built (needs `cargo build \
                 --features \"generated_parsers ebnf_dual_run\" --bin ast_pipeline`)",
                bin.display()
            );
            None
        }
    }

    /// THE certification: every semantic-orchestration construct's interpreter dispatch is
    /// **byte-identical** to the compile-and-run oracle (verdict + `furthest_position` + typed AST)
    /// across its curated inputs, AND every independent anchor holds.
    #[test]
    fn every_semantic_construct_is_byte_identical() {
        let Some(bin) = oracle_bin_or_skip() else { return };
        let workdir = suite_workdir();

        let reports = evaluate_all_semantic_cases_on_large_stack(bin, workdir)
            .expect("semantic suite plumbing must succeed");

        let mut failures = Vec::new();
        for report in &reports {
            eprintln!("{}", report.summary_line());
            if !report.is_clean() {
                for s in &report.samples {
                    if !s.agreed || !s.anchor_ok {
                        failures.push(format!(
                            "  {}/{:?}: agreed={} anchor_ok={} {}",
                            report.name,
                            s.input,
                            s.agreed,
                            s.anchor_ok,
                            s.divergence.clone().unwrap_or_default(),
                        ));
                    }
                }
            }
        }

        assert!(
            failures.is_empty(),
            "PARSE-HARNESS.6.2 semantic-orchestration divergences (interpreter != compile-and-run \
             oracle, or anchor miss):\n{}",
            failures.join("\n")
        );
        assert_eq!(
            reports.len(),
            SEMANTIC_CASES.len(),
            "every semantic case must produce a report"
        );
    }

    /// No silent gap: every [`SemanticConstruct::ALL`] variant is exercised by ≥1 case, and every case
    /// name is unique.
    #[test]
    fn semantic_construct_coverage_is_complete() {
        for &c in SemanticConstruct::ALL {
            assert!(
                SEMANTIC_CASES.iter().any(|k| k.construct == c),
                "semantic construct {c:?} has no isolating case — coverage gap"
            );
        }
        let mut names: Vec<&str> = SEMANTIC_CASES.iter().map(|k| k.name).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(before, names.len(), "duplicate semantic case name(s)");
    }
}

#[cfg(all(test, feature = "ebnf_dual_run"))]
mod measurement {
    use super::*;

    /// Scouting (`--ignored`): print the full per-case, per-input interpreter-vs-oracle map — used to
    /// establish the honest divergence baseline BEFORE the orchestration mirror lands, and the true
    /// oracle verdicts before locking the anchors (measure-then-lock). Run:
    /// `cargo test --features "generated_parsers ebnf_dual_run" --lib
    ///  parse_harness_semantic_suite::measurement -- --ignored --nocapture`.
    #[test]
    #[ignore = "scouting probe: prints the per-construct semantic differential map; run with --ignored --nocapture"]
    fn measure_semantic_suite() {
        let bin = default_ast_pipeline_bin();
        if !bin.is_file() {
            eprintln!("ast_pipeline not built at {} — cannot measure", bin.display());
            return;
        }
        let workdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/parse_harness_semantic");
        let reports = evaluate_all_semantic_cases_on_large_stack(bin, workdir).expect("plumbing");

        eprintln!("\n=== PARSE-HARNESS.6.2 semantic-orchestration differential map ===");
        for r in &reports {
            eprintln!("{}", r.summary_line());
            for s in &r.samples {
                eprintln!(
                    "    {:<18} interp={:?} oracle={:?} agreed={} anchor_ok={}{}",
                    format!("{:?}", s.input),
                    s.interp_accepted,
                    s.oracle_accepted,
                    s.agreed,
                    s.anchor_ok,
                    s.divergence.as_ref().map(|d| format!("  [{d}]")).unwrap_or_default(),
                );
            }
        }
        let clean = reports.iter().filter(|r| r.is_clean()).count();
        eprintln!("\n{clean}/{} semantic cases CLEAN", reports.len());
    }

    /// Scouting probe (`MEMO-STORE-SOUNDNESS.1`): does the SUCCESS side of the split memo have the
    /// same store-blindness as the failure side (`sem_memo_wrapper`)? A memo-HIT replays the cached
    /// BODY — the node whose nested tournament choices were made under the store AS IT WAS on first
    /// evaluation. Gates re-evaluate fresh (`sem_memo_gate_retry`), but the body CONTENT is
    /// store-frozen. Two isolating variants, both built on the `sem_memo_*` skeleton (an unannotated
    /// rule `pick` whose nested tournament depends on a post gate; a zero-width `@emit_fact` between
    /// the first and second same-position evaluations):
    ///
    /// - **verdict-observable** (`probe_memo_success_verdict`): the gated branch consumes MORE bytes
    ///   (`wide := "gox"` vs `narrow := "go"`), so a stale replay of the narrow win leaves the parse
    ///   misaligned and REJECTS where a fresh evaluation would pick `wide` and ACCEPT `"gox!"`.
    /// - **AST-observable** (`probe_memo_success_ast`): both branches consume the same bytes but shape
    ///   different `kind` markers — a stale replay ACCEPTs with `normal_pick` where a fresh
    ///   evaluation would ACCEPT with `special_pick` (same verdict, wrong tree).
    ///
    /// Prints the per-input interpreter/oracle verdicts + the winning-branch marker, then an explicit
    /// CONFIRMED/ABSENT summary for each side. Run:
    /// `cargo test --features "generated_parsers ebnf_dual_run" --lib
    ///  parse_harness_semantic_suite::measurement::measure_memo_success_side_staleness -- --ignored --nocapture`.
    #[test]
    #[ignore = "scouting probe (MEMO-STORE-SOUNDNESS.1): measures the SUCCESS-side memo-staleness shape; run with --ignored --nocapture"]
    fn measure_memo_success_side_staleness() {
        use crate::parse_harness::ParseOutcome;
        use crate::parse_harness_interpreter::{InterpretOptions, interpret_parse};

        // Variant A — the stale replay flips the VERDICT. First evaluation of `pick` (no fact):
        // `wide`'s body parses but its post gate rejects → `narrow` wins → memo success
        // `(pick, 0) = narrow, end 2`. Branch 2 emits the fact zero-width and retries `pick` at
        // position 0: a stale memo hit replays the narrow win (end 2) so `"!"` misses at byte 2 of
        // `"gox!"` → REJECT; a fresh evaluation would let `wide` pass its gate, win the tournament
        // at end 3, and ACCEPT.
        const VERDICT_GRAMMAR: &str = r#"@fact_kind: { name: g, attributes: [family], description: "G." }
program := pick "?" | en pick "!"
pick := wide | narrow
@predicate: { name: has_fact, args: [g, "on"], phase: post }
wide := "gox"
narrow := "go"
@emit_fact: { kind: g, name: "on", family: f }
en := "on"?
"#;
        // Variant B — same skeleton, equal-length branches with distinct shaped `kind` markers: the
        // stale replay keeps the SAME verdict but the WRONG tree (`normal_pick` instead of
        // `special_pick`) on `"go!"`. `"ongo!"` is the fresh-position control: `en` consumes bytes,
        // so `pick` runs at a new position and the gate steers the tournament to `special_pick`.
        const AST_GRAMMAR: &str = r#"@fact_kind: { name: g, attributes: [family], description: "G." }
program := pick "?" | en pick "!"
pick := special | normal
@predicate: { name: has_fact, args: [g, "on"], phase: post }
special := "go" -> { kind: "special_pick" }
normal := "go" -> { kind: "normal_pick" }
@emit_fact: { kind: g, name: "on", family: f }
en := "on"?
"#;

        let bin = default_ast_pipeline_bin();
        if !bin.is_file() {
            eprintln!("ast_pipeline not built at {} — cannot measure", bin.display());
            return;
        }
        let workdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/parse_harness_semantic");

        /// Which shaped `kind` marker the winning `pick` branch left in the typed AST (the losing
        /// branch's marker never appears in the tree).
        fn winner_marker(outcome: &Result<ParseOutcome, impl std::fmt::Display>) -> &'static str {
            let Ok(o) = outcome else { return "<error>" };
            let Some(ast) = &o.ast_json else { return "-" };
            let rendered = ast.to_string();
            match (rendered.contains("special_pick"), rendered.contains("normal_pick")) {
                (true, false) => "special_pick",
                (false, true) => "normal_pick",
                (true, true) => "BOTH-MARKERS?!",
                (false, false) => "no-marker",
            }
        }
        fn verdict(outcome: &Result<ParseOutcome, impl std::fmt::Display>) -> String {
            match outcome {
                Ok(o) => format!("accepted={} furthest_position={}", o.accepted, o.furthest_position),
                Err(e) => format!("ERROR: {e}"),
            }
        }

        run_on_large_stack(move || {
            let grammars_dir = workdir.join("grammars");
            std::fs::create_dir_all(&grammars_dir).expect("create probe grammars dir");
            let opts = CompileAndParseOptions {
                ast_pipeline_bin: Some(bin),
                workdir: Some(workdir.clone()),
                keep_workdir: true,
                ..Default::default()
            };
            let interp_opts = InterpretOptions::default();

            let variants: [(&str, &str, &[&str]); 2] = [
                // "gox!" = the verdict discriminator; "go?"/"ongo!" = store-free / fresh-position
                // accept controls; "gox?" rejects under either semantics (both-reject control).
                ("probe_memo_success_verdict", VERDICT_GRAMMAR, &["gox!", "go?", "gox?", "ongo!"][..]),
                // "go!" = the AST discriminator; "go?" accepts store-free as normal_pick; "ongo!"
                // proves the gate steers the tournament to special_pick at a fresh position.
                ("probe_memo_success_ast", AST_GRAMMAR, &["go!", "go?", "ongo!"][..]),
            ];

            let mut oracle_verdict_stale = false;
            let mut interp_verdict_stale = false;
            let mut oracle_ast_stale = false;
            let mut interp_ast_stale = false;

            eprintln!("\n=== MEMO-STORE-SOUNDNESS.1 success-side staleness probe ===");
            for (name, grammar, inputs) in variants {
                let grammar_path = grammars_dir.join(format!("{name}.ebnf"));
                std::fs::write(&grammar_path, grammar).expect("write probe grammar");
                eprintln!("\n--- {name} ---");
                for input in inputs {
                    let interp = interpret_parse(&grammar_path, input, &interp_opts);
                    let oracle = compile_and_parse(&grammar_path, input, &opts);
                    eprintln!(
                        "  {:<9} interp[{} kind={}]  oracle[{} kind={}]",
                        format!("{input:?}"),
                        verdict(&interp),
                        winner_marker(&interp),
                        verdict(&oracle),
                        winner_marker(&oracle),
                    );
                    // The discriminators: a SOUND (store-aware) memo would ACCEPT "gox!" under the
                    // verdict grammar and shape special_pick on "go!" under the AST grammar.
                    if name == "probe_memo_success_verdict" && *input == "gox!" {
                        oracle_verdict_stale = matches!(&oracle, Ok(o) if !o.accepted);
                        interp_verdict_stale = matches!(&interp, Ok(o) if !o.accepted);
                    }
                    if name == "probe_memo_success_ast" && *input == "go!" {
                        oracle_ast_stale = matches!(&oracle, Ok(o) if o.accepted)
                            && winner_marker(&oracle) == "normal_pick";
                        interp_ast_stale = matches!(&interp, Ok(o) if o.accepted)
                            && winner_marker(&interp) == "normal_pick";
                    }
                }
            }

            eprintln!("\n=== summary (sound store-aware memo ⇒ all four read ABSENT) ===");
            eprintln!(
                "  verdict-observable staleness: oracle={} interp={}",
                if oracle_verdict_stale { "CONFIRMED (stale REJECT of \"gox!\")" } else { "ABSENT" },
                if interp_verdict_stale { "CONFIRMED" } else { "ABSENT" },
            );
            eprintln!(
                "  AST-observable staleness:     oracle={} interp={}",
                if oracle_ast_stale { "CONFIRMED (stale normal_pick on \"go!\")" } else { "ABSENT" },
                if interp_ast_stale { "CONFIRMED" } else { "ABSENT" },
            );
        });
    }
}
