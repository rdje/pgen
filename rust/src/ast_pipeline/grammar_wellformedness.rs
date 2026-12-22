//! PARSE-SOTA.8 / adoption A1 (PGEN-PARSE-SOTA-0005): static grammar well-formedness.
//!
//! Ford's PEG well-formedness condition (Bryan Ford, "Parsing Expression Grammars", POPL
//! 2004, §3.5–3.6; see docs/book/src/academic-foundations.md): a **left-recursive** rule —
//! one reachable from itself through only nullable left-edge positions, so it can recurse
//! WITHOUT consuming input — loops forever / stack-overflows at runtime. PGEN grammars
//! deliberately avoid left recursion via the iterative `next (OP next)*` idiom, so this is
//! a guard: detect a left-recursive rule from the compiled grammar IR up front and let the
//! generator REJECT it (via the DIAG-SEVERITY always-on `pgen_error!` channel) instead of
//! hanging. PARSER-AGNOSTIC; PURE analysis (no I/O, no generation, mutates nothing).
//!
//! Soundness for a *rejection* check = NO false positives: we are conservative about
//! nullability (terminals are treated as never-nullable) so we never over-report a
//! well-formed grammar as left-recursive.

use super::predicate_expr::{
    PredicateExpr, PredicateValue, PrimitiveCall, parse_predicate_expression,
};
use super::semantic_directive_registry::{
    SemanticAssociativity, SemanticBranchPolicy, effective_rule_associativity,
    effective_rule_branch_policy, effective_rule_branch_priorities,
    effective_rule_deterministic_partition_policy, parse_semantic_string_list,
};
use super::semantic_runtime::{
    FACT_NUMBER_AT_LEAST, FACT_NUMBER_FROM_HERE_AT_LEAST, NAME_STANDS_AT_ANOTHER_NUMBER, NEXT_NUMBER_BEARS_ANOTHER_NAME,
    SemanticPredicatePhase, SemanticRuntimeDirective, parse_semantic_runtime_directive,
};
use super::{ASTNode, ASTValue, Annotations, SemanticAnnotation, TokenValue, parse_quantifier_bounds};
use super::unified_return_ast::{ExtractionTarget, UnifiedReturnAST};
use std::collections::{HashMap, HashSet};

/// A detected grammar well-formedness issue.
///
/// IMPORTANT SCOPE NOTE — ⛔ **CORRECTED BY GRAMMAR-WELLFORMED.A2.6 (2026-08-12), because the
/// original was measurably false.** It read: *"PGEN handles left recursion … so `LeftRecursive` is
/// INFORMATIONAL only (28 rules in the shipped SV grammar are left-recursive by design and parse
/// fine)"*. What PGEN actually eliminates is the **wrapper** shape and — since `A2.5` — the inline
/// **direct** shape. An **indirect** cycle is eliminated by nothing, and the runtime
/// `mutual_recursion_handler` does not *handle* one: it REJECTS re-entry at the same input position,
/// so the derivations that need it are unreachable. Measured on the shipped SV grammar: the pass
/// rewrote **2** rules and **30** cycles survived it — one of which (`casting_type -> …
/// -> constant_cast -> casting_type`) makes the LRM-legal cast chain `int'(2)'(3)` unparseable
/// (`ENGINE-UNIVERSAL-SERVICES.13`).
///
/// So: `LeftRecursive` states a CYCLE and nothing more; the handling verdict belongs to
/// [`classify_left_recursion`], which derives it from the pass's own outcome and emits
/// [`WellformednessIssue::LeftRecursionUnhandled`] (a warning) for a survivor. Neither is used to
/// reject a grammar. The genuine, reject-worthy well-formedness defect remains `NonTerminating` —
/// a rule with NO finite terminal derivation, which neither LR elimination nor cycle-breaking can
/// rescue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WellformednessIssue {
    /// INFORMATIONAL, and STRUCTURAL ONLY (GRAMMAR-WELLFORMED.A2.6): `rule` is directly/indirectly
    /// left-recursive; `cycle` is one recursion path for the diagnostic. ⛔ This variant makes NO
    /// claim about whether PGEN's LR-elimination pass handles the cycle — that verdict is DERIVED
    /// from the pass's own outcome by [`classify_left_recursion`], never asserted here. It used to
    /// be asserted here, and it was false for 30 of the 30 findings the shipped SystemVerilog lint
    /// printed.
    LeftRecursive { rule: String, cycle: Vec<String> },
    /// WARNING (GRAMMAR-WELLFORMED.A2.6): `rule`'s left-recursive `cycle` SURVIVED the LR-elimination
    /// pass — the pass ran on this grammar and did not rewrite it. Only the runtime cycle guard
    /// stands, and the guard does not *handle* the recursion: it REJECTS re-entry at the same input
    /// position, so every derivation needing the recursion at the seed position is unreachable and
    /// the grammar declares strictly more than the parser accepts.
    ///
    /// ⛔ Deliberately NOT a `dead_branch` error. A surviving INDIRECT cycle does not prove any one
    /// alternative is dead — the intermediate rules may still have non-recursive paths, so the
    /// alternative can still parse something. Claiming deadness there would repeat the unsound
    /// verdict `A2.2` retired ([[project_earlier_always_matches_unsound_backtracking]]), in the
    /// failing direction. What is sound, and what this states, is that the cycle's *left-recursive
    /// derivations* are unreachable.
    LeftRecursionUnhandled { rule: String, cycle: Vec<String> },
    /// ERROR: `rule` has NO finite terminal derivation (every path recurses without ever
    /// bottoming out at terminals) — it can never produce/parse a complete string. This is
    /// genuinely ill-formed and IS reject-worthy.
    NonTerminating { rule: String },
    /// WARNING (PARSE-TERMINATION.2): an UNBOUNDED quantifier (`*`/`+`/`{N,}`) at `node_path`
    /// in `rule` has a NULLABLE body — it can iterate without consuming input ("loop without
    /// consuming", Ford PEG well-formedness, POPL 2004 §3.6). PGEN's runtime zero-length guard
    /// prevents an actual hang, but the grammar is ill-formed (the repetition is meaningless)
    /// and it is almost always a grammar bug.
    NullableRepetition { rule: String, node_path: String },
    /// NOTE — a NON-VERDICT informational grammar smell (GRAMMAR-WELLFORMED.A2.2): in `rule`'s
    /// ordered choice at `node_path`, the alternative at `always_index` ALWAYS SUCCEEDS (it is
    /// nullable-or-total — `e?`/`e*`/an all-optional sequence/a ref to such a rule), and there is
    /// at least one LATER alternative. This is DELIBERATELY NOT a deadness/unreachability verdict:
    /// PGEN's engine is NOT PEG-commit (it backtracks / longest-matches), so after the always-
    /// succeeding alternative matches (often by matching EMPTY) and then fails downstream, the engine
    /// re-enters a later alternative — a later alternative is therefore reachable, not dead. (This is
    /// exactly why the old A2 `EarlierAlwaysMatches` *shadowing verdict* was RETIRED as unsound —
    /// [[project_earlier_always_matches_unsound_backtracking]] — while the underlying observation is
    /// kept here as a non-verdict hint.) The smell is still worth surfacing: a nullable earlier
    /// alternative is very often a DROPPED-DELIMITER extraction artifact (a lost `[ ]`/`{ }` that
    /// made a wrapper nullable — the A2.1.1–A2.1.6 fix family). Sound + decidable (it states only the
    /// always-succeeds fact, never a reachability claim); never gates.
    AlwaysSucceedsAlternative {
        rule: String,
        node_path: String,
        always_index: usize,
    },
    /// WARNING (ANNOTATION-COMPOSITION.2): `rule` is PRESENT under grammar profile `profile`
    /// (its `@profiles` set is universal/empty OR contains `profile`) but is NOT SATISFIABLE
    /// under it — every production has a required element that references a rule absent under
    /// `profile` (a "profile orphan": the profile filter removed what this rule needs, leaving
    /// a dangling reference). This is the canary class found via `binary_module_path_operator`.
    /// See [[project_semantic_annotation_composition_doctrine]]. Composition algebra: a
    /// sequence needs ALL required parts satisfiable (∩), an alternation needs ANY (∪), and an
    /// optional/star element is absorbing (⊤, never makes its container an orphan).
    /// `suggested_profiles` (ANNOTATION-COMPOSITION.4 — derive-by-default RESOLUTION) = the DERIVED
    /// set of profiles under which `rule` IS satisfiable (the minimal `@profiles` tag that makes the
    /// orphan disappear). Empty = satisfiable under none of the declared profiles (a deeper defect).
    ProfileOrphan {
        rule: String,
        profile: String,
        suggested_profiles: Vec<String>,
    },
    /// ERROR (GRAMMAR-WELLFORMED.A1b): `rule` is DEFINED but UNREACHABLE — not reachable, by
    /// transitive reference, from any ROOT (the canonical entry `rule_order[0]` OR any rule that
    /// nothing references, i.e. a secondary entry such as a `*_multi_entry_root`). A dead rule;
    /// a well-formed grammar has none (Hopcroft–Ullman "no useless symbols" — the reachable half).
    UnreachableRule { rule: String },
    /// ERROR (ENGINE-UNIVERSAL-SERVICES.91): two or more rules whose names are EQUAL under the
    /// generator's rule-constant key ([`rule_constant_key`], `to_uppercase()`) — they collapse onto
    /// ONE `RULE_<KEY>` identifier and the generated parser does not compile
    /// (`error[E0592]: duplicate definitions`). Measured 2026-09-03 (`SV-CORPUS-GRAD.3.30`): fourteen
    /// UDP table-symbol terminals spelled as IEEE 1800-2017 A.5.3 spells them (`udp_sym_x` /
    /// `udp_sym_X`, …) linted green and failed six times at rustc; the grammar's convention since is
    /// `<name>_upper`. `rules` are in grammar order; `key` is the shared constant key.
    CaseCollidingRuleNames { key: String, rules: Vec<String> },
    /// ERROR (UNDEFINED-REF-DIAGNOSTICS.2, the F6 residual): `rule` REFERENCES `referenced`,
    /// which is neither DEFINED in the grammar nor one of codegen's native builtins
    /// (`NATIVE_UNRESOLVED_REFERENCE_BUILTINS`). Codegen silently synthesizes a never-matching
    /// bare `Err(Backtrack)` stub for it — every path through the reference ALWAYS fails, making
    /// each referencing production dead (strictly stronger than an unreachable rule, which merely
    /// never runs). The structural DUAL of `UnreachableRule`: defined-but-unreferenced vs
    /// referenced-but-undefined (Hopcroft–Ullman "no useless symbols" — the defined half).
    UndefinedReference { rule: String, referenced: String },
    /// ERROR (GRAMMAR-WELLFORMED.H.17.2): the regex terminal at `node_path` in `rule` does NOT
    /// COMPILE, so the rule can never match anything on any input. `pattern` is the terminal as
    /// written; `error` is the regex crate's own message.
    ///
    /// ⛔ This is a STATIC, UNCONDITIONAL defect and it belongs here rather than at parse time,
    /// which is where it used to be discovered — or rather, where it used to be UNdiscoverable. The
    /// engine already reports the failure, at `[PGEN][LOW]`, through the ordinary SPECULATIVE-PARSE
    /// failure path that a backtracking parser exists to swallow: an input-dependent, expected,
    /// transient "this alternative did not match" and a permanent "this pattern can never compile"
    /// travel the same wire, and nothing downstream can separate them (measured: 0 occurrences at
    /// default verbosity). The structural DUAL of [`WellformednessIssue::UndefinedReference`] —
    /// both describe a rule that can never match — and decidable from the grammar text alone, with
    /// no input, no parse and no generated parser.
    ///
    /// The founding population (`H.17`, 2026-08-22) was 6 uses across 3 grammars, all of them
    /// look-around (`(?!…)` / `(?=…)`), which Rust's `regex` crate does not support. SystemVerilog
    /// had already been repaired for the identical construct in `SV-EXH-PROOF.3.3.4.b.6.2.15` —
    /// where it was the dominant source of catastrophic backtracking behind a >180 s hang — but the
    /// fix landed as an EDIT rather than as a CHECK, so five live rules in two other shipped
    /// grammars survived it, including the one that made the `ebnf` META-grammar unable to parse
    /// any block comment at all.
    UncompilableRegexTerminal {
        rule: String,
        node_path: String,
        pattern: String,
        error: String,
    },
    /// ERROR (GRAMMAR-WELLFORMED.F1, data-dependent binding-before-use — Jim/Mandelbaum/Walker,
    /// POPL 2010): `rule`'s `@predicate` consults a fact `kind` (via `primitive`, one of
    /// `has_fact`/`lacks_fact`/`fact_attribute_equals`/`fact_count_at_least`) that NO `@emit_fact`
    /// anywhere in the grammar ever emits. `has_fact` & co. query exactly the store `@emit_fact`
    /// populates, so the consulted fact can never be established — the predicate is degenerate
    /// (`has_fact` always false → the rule is dead; `lacks_fact` always true → the gate is a no-op).
    /// The SOUND, decidable core of binding-before-use: a fact-kind used but with no producing
    /// source. (Per-name / parse-ORDER reachability is undecidable and deliberately not attempted.)
    UnboundFactKind {
        rule: String,
        kind: String,
        primitive: String,
    },
    /// NOTE, never gating (`ENGINE-UNIVERSAL-SERVICES.46`): `rule` is LIVE under grammar profile
    /// `profile` and contains a lookahead at `node_path` whose body references `target`, which
    /// `@profiles` (`target_profiles`) gates OUT of `profile`.
    ///
    /// ⭐⭐⭐ **THIS CLASS WAS FOUNDED ON A SOUNDNESS INVERSION THAT IS NOW REPAIRED, AND THE ARM
    /// SURVIVES ITS OWN FIX AS DOCUMENTATION.** Gating does not REMOVE a rule; it makes the rule's
    /// parse method return `Backtrack` unconditionally (emitted at `ast_based_generator.rs:4181`,
    /// mirrored by `parse_harness_interpreter.rs:944`), and a negative lookahead fails ONLY when its
    /// body MATCHED (`:4484`). Composed, `!target` used to succeed **vacuously** under `profile` —
    /// the constraint deleted, the NARROWER profile accepting strings the wider one rejects, in
    /// breach of the invariant every dialect-profile system depends on: **gating may remove a
    /// PRODUCTION from a dialect, but it must never DELETE a CONSTRAINT.** `.46` (c) fixed it: a
    /// negative lookahead's body is evaluated with gating IGNORED, because a lookahead is a
    /// CONSTRAINT rather than a production.
    ///
    /// ⛔⛔ **THE BLUNTER FORM OF THAT INVARIANT — *"gating may only ever REMOVE strings from the
    /// language, never ADD them"*, which is how `.46` (a)-(c) published it — IS FALSE OF THIS
    /// GRAMMAR, BY MEASUREMENT.** `.46` (d) ran the SELECTION site under every runtime profile
    /// state: `module m; reg class; endmodule` is REJECTED with no profile requested (nothing is
    /// gated, so the IEEE 1800 keyword list is live) and ACCEPTED under `verilog_2005` (that list
    /// is gated away). Applying the gate ADDED the string. That is not a defect — a SELECTION
    /// dispatcher trades one dialect's alternative for another's, and two dialects' languages are
    /// incomparable by construction — but the unqualified sentence says otherwise, and the repair
    /// this arm documents deliberately does NOT enforce it at a SELECTION site. Read the narrow
    /// form; it is the one the engine implements.
    ///
    /// ⇒ **The negative case is now CORRECT, and is reported only because the reading is
    /// non-obvious** — a grammar author looking at `!target` with `target` gated out will assume the
    /// guard vanishes under `profile`. It does not, and per the invariant it must not.
    ///
    /// ⚠️ **THE POSITIVE CASE (`positive == true`) IS NOT BYPASSED AND IS NOT A DEFECT.** `&target`
    /// on a gated `target` always FAILS, so every path through it dies and the profile gets strictly
    /// NARROWER. Both that behaviour and a bypassed one are monotonic, so there is no invariant to
    /// repair; the dead path is the more conservative reading and was deliberately left alone. It is
    /// counted so the decision stays visible rather than implicit.
    ///
    /// ⚠️ **HONEST BOUND — AND IT IS NOW PER-POLARITY, WHICH THIS COMMENT DID NOT SAY.** The two
    /// polarities stopped sharing a reach model when `.46` (c) landed, and the wording here still
    /// described the old shared one until `.46` (d) corrected it:
    ///
    /// * **NEGATIVE** — TRANSITIVE, and keyed on SATISFIABILITY rather than reachability
    ///   ([`profiles_making_node_unsatisfiable`]). It has to be: the runtime bypass is dynamically
    ///   scoped, so every rule entered beneath the lookahead is in play. The direct-only version
    ///   shipped in `.46` (b) and its own regeneration refuted it — `grammars/regex.ebnf` has nine
    ///   sites whose gated rules sit one or more hops down, and the arm reported regex CLEAN.
    /// * **POSITIVE** — DIRECT references only, deliberately. "Is this path dead?" is not
    ///   established by a transitive reach (the reachable gated rule may sit behind an alternation
    ///   or a `?`), and transitive here measured 586 SystemVerilog notes against 6 negatives — noise
    ///   that would bury the arm. ⛔ Even direct over-approximates (`&( a | gated_b )` is not dead),
    ///   which is one reason this polarity never gates.
    ProfileGatedLookahead {
        rule: String,
        node_path: String,
        target: String,
        profile: String,
        positive: bool,
        target_profiles: Vec<String>,
    },
    /// ERROR (ENGINE-UNIVERSAL-SERVICES.106) — a RETURN TEMPLATE binds a LOOKAHEAD child.
    ///
    /// ⛔ A lookahead (`!x`, `&x`, `!( … )`) is a CHILD of the sequence it stands in: it occupies a
    /// positional slot and binds an EMPTY node, so `$N` counts it and a guard at the head of a
    /// repeated group shifts every later child by one. The accept set never moves — the parse is
    /// identical — so every gate this repository had stayed green while the emitted TREE was wrong.
    /// MEASURED (`SV-CORPUS-GRAD.3.61`, 2026-09-10): ten such sites shipped in
    /// `grammars/systemverilog.ebnf`, one of them since release `1.0.79`, and `--lint-grammar` read
    /// rc 0 on that grammar exactly as on the corrected one, because nothing compared a template's
    /// indices with its own alternative's child list.
    ///
    /// ⚠️ **STRUCTURAL ONLY, and the bound is stated rather than discovered.** Every kind below is
    /// decidable from the engine's own child numbering. The textual auditor
    /// `scripts/lookahead_slot_audit.py` additionally reports an extraction that lands on a
    /// SEPARATOR terminal (`comma`/`semi`/`colon`) after a guard shifted the numbering — that is an
    /// INTENT inference, not a structural fact, and it cannot be lifted here: the corrected
    /// `list_of_type_assignments` writes `$2::3*` over a group that still OPENS with a lookahead,
    /// so a rule "any extraction on a guard-opened group is suspect" would fire on the SHIPPED
    /// grammar. Two of the ten founding sites are that kind and are named as out of this arm's
    /// reach rather than silently missed.
    TemplateBindsLookaheadChild {
        rule: String,
        /// 1-based branch index within the rule's top-level ordered choice.
        branch_index: usize,
        /// The structural kind: `la_slot`, `slice_child`, `slice_arity`, `slice_base` or `raw_guarded`.
        kind: &'static str,
        /// The template as the author wrote it.
        annotation: String,
        /// What the engine's own child numbering says about the referenced slot.
        detail: String,
    },
}

impl WellformednessIssue {
    pub fn message(&self) -> String {
        match self {
            WellformednessIssue::LeftRecursive { rule, cycle } => format!(
                "grammar info: rule '{}' is left-recursive (cycle: {}) — STRUCTURAL finding only. Whether PGEN's LR-elimination pass handles THIS cycle is a separate DERIVED verdict (the lint's left_recursion_eliminated / left_recursion_unhandled counters, taken from the pass's own outcome); this detector reports the cycle, never the handling.",
                rule,
                cycle.join(" -> ")
            ),
            WellformednessIssue::LeftRecursionUnhandled { rule, cycle } => format!(
                "grammar well-formedness WARNING: rule '{}' is left-recursive (cycle: {}) and PGEN's LR-elimination pass did NOT eliminate it — the pass RAN on this grammar and this cycle survived it. The pass rewrites the wrapper shape ('{}' := <wrapper> | <seed>) and, since A2.5, the inline DIRECT shape ('{}' := '{}' <op> <y> | <seed>); an INDIRECT cycle through intermediate rules is eliminated by nothing. Only the runtime cycle guard is left, and it does not handle the recursion — it REJECTS re-entry at the same input position ('Infinite recursion detected in rule ...'), so every derivation that needs the recursion at the seed position is UNREACHABLE and this grammar declares strictly more than its parser accepts. Fix: break the cycle at its source (seed + suffix rule), or route it through the wrapper shape the eliminator recognizes.",
                rule,
                cycle.join(" -> "),
                rule,
                rule,
                rule
            ),
            WellformednessIssue::NonTerminating { rule } => format!(
                "grammar well-formedness ERROR: rule '{}' has no finite terminal derivation (it can never produce a complete string) — it is ill-formed; add a terminating alternative",
                rule
            ),
            WellformednessIssue::NullableRepetition { rule, node_path } => format!(
                "grammar well-formedness WARNING: rule '{}' has an unbounded repetition at '{}' over a NULLABLE body (can loop without consuming input — Ford PEG well-formedness POPL 2004 §3.6); the runtime is zero-length-guarded but the grammar is ill-formed (likely a bug — the body should consume, or use a bounded quantifier)",
                rule, node_path
            ),
            WellformednessIssue::AlwaysSucceedsAlternative { rule, node_path, always_index } => format!(
                "grammar NOTE (not a deadness verdict): rule '{}' (ordered choice at '{}') has an earlier alternative #{} that ALWAYS SUCCEEDS (nullable/total — e.g. `e?`/`e*`/all-optional); later alternatives are reachable ONLY when the engine's non-PEG-commit branch policy (backtracking / longest-match) rejects #{} — confirm the ordering is intended (a nullable earlier alternative is often a dropped-delimiter extraction artifact, e.g. a lost `[ ]`/`{{ }}`). This is informational only; it makes NO unreachability claim and never gates.",
                rule, node_path, always_index, always_index
            ),
            WellformednessIssue::ProfileOrphan { rule, profile, suggested_profiles } => {
                let fix = if suggested_profiles.is_empty() {
                    " — but it is satisfiable under NO declared profile, so the real fix is a production valid under some profile (or remove the rule; it may be globally dead)".to_string()
                } else {
                    format!(
                        " — DERIVED minimal fix (ANNOTATION-COMPOSITION.4): tag '{}' with @profiles: [{}] (the profiles where it IS satisfiable)",
                        rule,
                        suggested_profiles.join(", ")
                    )
                };
                format!(
                    "grammar well-formedness ERROR: rule '{}' is present under profile '{}' but is NOT satisfiable there — every production references a rule absent under '{}' (a @profiles ORPHAN){}",
                    rule, profile, profile, fix
                )
            }
            WellformednessIssue::CaseCollidingRuleNames { key, rules } => format!(
                "grammar well-formedness ERROR: rules {} differ only by case — the generator names every rule's RuleId constant `RULE_{}` (the name uppercased), so they collapse onto ONE identifier and the parser cannot compile (`error[E0592]: duplicate definitions with name RULE_{}`). Rename one; the convention is `<name>_upper` (e.g. `udp_sym_x` / `udp_sym_x_upper`).",
                rules.iter().map(|r| format!("'{}'", r)).collect::<Vec<_>>().join(" / "),
                key,
                key
            ),
            WellformednessIssue::UnreachableRule { rule } => format!(
                "grammar well-formedness ERROR: rule '{}' is DEFINED but UNREACHABLE from any entry/root by transitive reference — a dead rule (a well-formed grammar has no useless symbols). Remove it, or reference it from a reachable rule, or make it a top-level entry.",
                rule
            ),
            WellformednessIssue::UndefinedReference { rule, referenced } => format!(
                "grammar well-formedness ERROR: rule '{}' references UNDEFINED rule '{}' — codegen emits a never-matching stub for it, so every path through the reference ALWAYS fails (the referencing production is dead). Define '{}', or fix the reference (likely a typo), or — if a native primitive was intended — use one of codegen's builtins (`builtin_any_char`, `builtin_ascii_char`, or `builtin_unicode_<CATEGORY>` with the short name of a Unicode general category, such as `L` or `Nd`).",
                rule, referenced, referenced
            ),
            WellformednessIssue::UncompilableRegexTerminal {
                rule,
                node_path,
                pattern,
                error,
            } => format!(
                "grammar well-formedness ERROR: rule '{}' has a regex terminal at {} that does NOT COMPILE — the rule can never match anything, on any input. Pattern: /{}/ — {}. At parse time this surfaces only as an ordinary speculative-parse failure, indistinguishable from a branch that simply did not match, so it is caught here instead. (Look-around — `(?!…)`, `(?=…)`, `(?<=…)`, `(?<!…)` — is unsupported by design; move the assertion to a grammar-level `!rule`/`&rule` lookahead, which IS supported as a zero-width assertion.)",
                rule, node_path, pattern, error
            ),
            WellformednessIssue::UnboundFactKind { rule, kind, primitive } => format!(
                "grammar well-formedness ERROR: rule '{}' consults fact-kind '{}' via {}(...), but NO @emit_fact in the grammar emits kind '{}' — the fact can never be established (binding-before-use, Jim et al. POPL 2010). The predicate is degenerate (has_fact always-false / lacks_fact always-true). Fix: emit '{}' somewhere with @emit_fact, or correct the consulted kind (likely a typo).",
                rule, kind, primitive, kind, kind
            ),
            WellformednessIssue::ProfileGatedLookahead {
                rule,
                node_path,
                target,
                profile,
                positive,
                target_profiles,
            } => {
                if *positive {
                    format!(
                        "grammar NOTE (informational, never gates): rule '{rule}' is LIVE under profile '{profile}' and its POSITIVE lookahead at '{node_path}' requires '{target}', which @profiles gates out of '{profile}' (declared: {target_profiles:?}). A gated rule's parse method returns Backtrack unconditionally, so `&{target}` always FAILS here and every path through it is dead under '{profile}' — the profile gets strictly NARROWER, which is what a gate is for. ⚠️ Unlike the negative polarity this is NOT bypassed by ENGINE-UNIVERSAL-SERVICES.46 (c): both behaviours are monotonic here, so there is no invariant to repair, and the dead path is the more conservative of the two. Confirm the deadness is intended."
                    )
                } else {
                    format!(
                        "grammar NOTE (informational, never gates): rule '{rule}' is LIVE under profile '{profile}' and its NEGATIVE lookahead at '{node_path}' guards against '{target}', which @profiles gates out of '{profile}' (those rules are declared under: {target_profiles:?}). ⭐ THE CONSTRAINT IS STILL ENFORCED under '{profile}': since ENGINE-UNIVERSAL-SERVICES.46 (c) a negative lookahead's body is evaluated with @profiles gating IGNORED, because a lookahead is a CONSTRAINT rather than a production — it derives nothing, so removing its subject from a dialect must not loosen it. This is reported because the reading is non-obvious: before that repair `!{target}` succeeded VACUOUSLY here, deleting the constraint and letting '{profile}' accept strings a WIDER profile rejects. ⚠️ If you expected the guard to disappear under '{profile}', it does not — and it must not: gating may remove a PRODUCTION from a dialect, but it must never DELETE a CONSTRAINT, and a lookahead body emptied by a gate is a deleted constraint. ⛔ The blunter form of that invariant — *gating may only ever REMOVE strings from the language, never ADD them* — is FALSE of a SELECTION dispatcher, which swaps one dialect's alternative for another's so the two dialect languages are incomparable by construction; ENGINE-UNIVERSAL-SERVICES.46 (d) measured it on a language grammar with two dialects: a construct that only one dialect admits REJECTS with no profile requested and ACCEPTS under that dialect's profile."
                    )
                }
            }
            WellformednessIssue::TemplateBindsLookaheadChild {
                rule,
                branch_index,
                kind,
                annotation,
                detail,
            } => format!(
                "grammar well-formedness ERROR [{kind}]: rule '{rule}' branch {branch_index} binds a LOOKAHEAD child. {detail} A lookahead is a CHILD of the sequence it stands in — it occupies a positional slot and binds an EMPTY node — so `$N` counts it and a guard at the head of a repeated group shifts every later child by one. ⛔ The accept set does NOT move, so no parse-verdict gate can see this: the parser is right and the TREE is wrong. Template: {annotation}. Fix: renumber the template against the alternative's real child list (the guard included), or lift the guard out of the numbered sequence."
            ),
        }
    }
}

/// ENGINE-UNIVERSAL-SERVICES.106 — does any RETURN TEMPLATE bind a LOOKAHEAD child?
///
/// ⛔ **THE ENGINE'S OWN CHILD NUMBERING, NOT A RE-TOKENIZATION.** This reads the loaded
/// `grammar_tree` (the view codegen compiles) beside `annotations.branch_return_annotations`, so
/// every grammar the frontend can read is covered and the slot numbers are the ones the emitted
/// parser will use. The textual auditor `scripts/lookahead_slot_audit.py` (doctrine
/// `LOOKAHEAD-SLOT-TEMPLATES`) re-tokenizes the grammar's SPELLING and therefore declares a
/// twelve-grammar scope, excluding the bootstrap chain whose `'('` token style its tokenizer
/// misreads; this arm has no such blind spot.
///
/// FIVE STRUCTURAL KINDS, each decidable without inferring intent:
///   * `la_slot`     — `$N` and child N of the alternative is a lookahead: it binds an EMPTY node.
///   * `slice_child` — `$N::K*` and child K of the repeated group at slot N is a lookahead.
///   * `slice_arity` — `$N::K*` and the repeated group at slot N has fewer than K children.
///   * `slice_base`  — `$N::K` and slot N is no group of several parts without alternatives: there
///     is no child K to read (`ENGINE-UNIVERSAL-SERVICES.167`).
///   * `raw_guarded` — `$N` with no extraction on a group that OPENS with a lookahead: the
///     envelope carries the guard's empty node beside every item.
///
/// ⚠️ **THE BOUND IS STATED RATHER THAN DISCOVERED**: the textual auditor also reports an
/// extraction landing on a SEPARATOR terminal after a guard shifted the numbering. That is an
/// INTENT inference and it cannot be lifted here — the CORRECTED `list_of_type_assignments` writes
/// `$2::3*` over a group that still opens with a lookahead, so any rule of the form "an extraction
/// on a guard-opened group is suspect" would fire on the SHIPPED grammar. Measured on the founding
/// population (`git show 9646dc98:grammars/systemverilog.ebnf`): this arm reads 8 of the 10 sites
/// and the 2 it cannot reach are exactly that kind.
pub fn detect_lookahead_slot_templates(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
) -> Vec<WellformednessIssue> {
    let Some(annotations) = annotations else {
        return Vec::new();
    };
    let mut out = Vec::new();
    // Deterministic order: the grammar's own rule order, then any annotated rule the order omits.
    let mut names: Vec<&String> = rule_order.iter().collect();
    let mut extra: Vec<&String> = annotations
        .branch_return_annotations
        .keys()
        .filter(|name| !rule_order.iter().any(|r| r == *name))
        .collect();
    extra.sort();
    names.extend(extra);
    for rule_name in names {
        let Some(branch_annotations) = annotations.branch_return_annotations.get(rule_name) else {
            continue;
        };
        let Some(rule_ast) = grammar.get(rule_name) else {
            continue;
        };
        let branches: Vec<&ASTNode> = match rule_ast {
            ASTNode::Or { alternatives } => alternatives.iter().collect(),
            other => vec![other],
        };
        for (idx, branch_annotation) in branch_annotations.iter().enumerate() {
            let Some(annotation) = branch_annotation else {
                continue;
            };
            // `ENGINE-UNIVERSAL-SERVICES.170`: the engine's record of a left-recursive step binds every position, a lookahead
            // too, so that `$N` stays the grammar's; it is no template an author wrote.
            if annotation.annotation_type == "_pgen_lr_chain_synthetic" {
                continue;
            }
            let Some(template) = annotation.parsed_ast.as_ref() else {
                continue;
            };
            let Some(branch_ast) = branches.get(idx) else {
                continue; // the OOB case is already W_RET_BRANCH_INDEX_OOB's
            };
            let ASTNode::Sequence { elements } = branch_ast else {
                continue; // only a sequence exposes positional slots (positional_capture_bound)
            };
            let mut refs = Vec::new();
            collect_template_slot_refs(template, false, &mut refs);
            for (index, extraction) in refs {
                if index == 0 || index > elements.len() {
                    continue; // W_RET_POS_RULE_BOUND's population, not this arm's
                }
                let child = &elements[index - 1];
                match extraction {
                    None => match child {
                        ASTNode::Lookahead { positive, .. } => out.push(
                            WellformednessIssue::TemplateBindsLookaheadChild {
                                rule: rule_name.clone(),
                                branch_index: idx + 1,
                                kind: "la_slot",
                                annotation: annotation.annotation_content.clone(),
                                detail: format!(
                                    "${index} is child {index} of {} and that child is a {} lookahead, so it binds [].",
                                    elements.len(),
                                    if *positive { "POSITIVE" } else { "NEGATIVE" }
                                ),
                            },
                        ),
                        _ => {
                            if let Some(group) = repeated_group_children(child)
                                && matches!(group.first(), Some(ASTNode::Lookahead { .. }))
                            {
                                out.push(WellformednessIssue::TemplateBindsLookaheadChild {
                                    rule: rule_name.clone(),
                                    branch_index: idx + 1,
                                    kind: "raw_guarded",
                                    annotation: annotation.annotation_content.clone(),
                                    detail: format!(
                                        "${index} binds the repeated group at slot {index} RAW, and that group OPENS with a lookahead, so every repetition's envelope carries the guard's empty node."
                                    ),
                                });
                            }
                        }
                    },
                    // ⛔ `k` is ZERO-BASED: the frontend stores `$N::K*` as
                    // `ExtractionTarget::Index(K - 1)` (`unified_return_ast.rs`, `user_idx - 1`).
                    // The first cut of this arm read it as 1-based and reported
                    // `list_of_type_assignments` as `$2::1*` taking the guard — the right VERDICT
                    // by the wrong ARITHMETIC, which is the worst kind of green. Messages print the
                    // author's own spelling (`k + 1`).
                    Some(k) => {
                        let spelled = k + 1;
                        let group = match child {
                            ASTNode::Sequence { elements } => elements.as_slice(),
                            other => repeated_group_children(other).unwrap_or(&[]),
                        };
                        if group.is_empty() || matches!(group, [ASTNode::Or { .. }]) {
                            out.push(WellformednessIssue::TemplateBindsLookaheadChild {
                                rule: rule_name.clone(),
                                branch_index: idx + 1,
                                kind: "slice_base",
                                annotation: annotation.annotation_content.clone(),
                                detail: format!(
                                    "${index}::{spelled} reads child {spelled} of slot {index}, and slot {index} is no group of several parts without alternatives. Write ${index}, or put the group into a rule of its own."
                                ),
                            });
                        } else if k >= group.len() {
                            out.push(WellformednessIssue::TemplateBindsLookaheadChild {
                                rule: rule_name.clone(),
                                branch_index: idx + 1,
                                kind: "slice_arity",
                                annotation: annotation.annotation_content.clone(),
                                detail: format!(
                                    "${index}::{spelled}* extracts child {spelled} of the repeated group at slot {index}, which has only {} child(ren).",
                                    group.len()
                                ),
                            });
                        } else if let ASTNode::Lookahead { positive, .. } = &group[k] {
                            out.push(WellformednessIssue::TemplateBindsLookaheadChild {
                                rule: rule_name.clone(),
                                branch_index: idx + 1,
                                kind: "slice_child",
                                annotation: annotation.annotation_content.clone(),
                                detail: format!(
                                    "${index}::{spelled}* extracts child {spelled} of the repeated group at slot {index}, and that child is a {} lookahead, so it binds [].",
                                    if *positive { "POSITIVE" } else { "NEGATIVE" }
                                ),
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

/// `ANNOTATION-CONTRACT.15`, slice 2: every return template that names a part its alternative does not have,
/// one message each, in the grammar's rule order. The loader (`RustASTPipeline::transform_from_raw_ast`)
/// refuses the grammar when this is not empty, so both backends refuse it alike. Two readings:
///
/// - **`$N` past the alternative.** An alternative that is a sequence has one part per element; any other
///   alternative is one part, which `$1` names (`r := "a" -> $1`). A template whose largest `$N`
///   ([`max_positional_ref`], the number the validator's `W_RET_POS_RULE_BOUND` reads) is past that count
///   read `"<invalid_sequence_access>"` until now.
/// - **`$N::K*` past the group.** `K` past the parts of the repeated group at `$N`: the `slice_arity` kind of
///   [`detect_lookahead_slot_templates`], which ran under `--lint-grammar` alone.
///
/// The engine's own record of a left-recursive step (`_pgen_lr_chain_synthetic`) is skipped, as that lint skips
/// it: it is no template an author wrote. The lint's other kinds (`la_slot`, `slice_child`, `slice_base`,
/// `raw_guarded`) stay lint findings.
pub fn template_slot_overreach(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: &Annotations,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut names: Vec<&String> = rule_order.iter().collect();
    let mut extra: Vec<&String> = annotations
        .branch_return_annotations
        .keys()
        .filter(|name| !rule_order.iter().any(|r| r == *name))
        .collect();
    extra.sort();
    names.extend(extra);
    for rule_name in names {
        let Some(branch_annotations) = annotations.branch_return_annotations.get(rule_name) else {
            continue;
        };
        let Some(rule_ast) = grammar.get(rule_name) else {
            continue;
        };
        let branches: Vec<&ASTNode> = match rule_ast {
            ASTNode::Or { alternatives } => alternatives.iter().collect(),
            other => vec![other],
        };
        for (idx, branch_annotation) in branch_annotations.iter().enumerate() {
            let Some(annotation) = branch_annotation else {
                continue;
            };
            if annotation.annotation_type == "_pgen_lr_chain_synthetic" {
                continue;
            }
            let Some(template) = annotation.parsed_ast.as_ref() else {
                continue;
            };
            let Some(branch_ast) = branches.get(idx) else {
                continue; // W_RET_BRANCH_INDEX_OOB's population
            };
            let slots: &[ASTNode] = match branch_ast {
                ASTNode::Sequence { elements } => elements.as_slice(),
                other => std::slice::from_ref(*other),
            };
            let alternative = idx + 1;
            let text = annotation.annotation_content.trim();
            let max_ref = super::annotation_validator::max_positional_ref(template);
            if max_ref > slots.len() {
                let parts = match slots.len() {
                    1 => "one part, which `$1` names".to_string(),
                    n => format!("{n} parts, `$1` to `${n}`"),
                };
                out.push(format!(
                    "the return template `{text}` of rule '{rule_name}', alternative {alternative}, reads ${max_ref}, and that alternative has {parts}"
                ));
                continue;
            }
            let mut refs = Vec::new();
            collect_template_slot_refs(template, false, &mut refs);
            for (index, extraction) in refs {
                let Some(k) = extraction else {
                    continue;
                };
                if index == 0 || index > slots.len() {
                    continue;
                }
                let group = match &slots[index - 1] {
                    ASTNode::Sequence { elements } => elements.as_slice(),
                    other => repeated_group_children(other).unwrap_or(&[]),
                };
                if group.is_empty() || matches!(group, [ASTNode::Or { .. }]) {
                    continue; // `slice_base`, a lint finding
                }
                if k >= group.len() {
                    let spelled = k + 1;
                    out.push(format!(
                        "the return template `{text}` of rule '{rule_name}', alternative {alternative}, reads `${index}::{spelled}*`, part {spelled} of the repeated group at ${index}, and that group has {} part(s)",
                        group.len()
                    ));
                }
            }
        }
    }
    out
}

/// The children of a repeated group, when `node` IS one: a `Quantified` whose element is a
/// `Sequence`. A quantified single element has one child and is returned as such, so
/// `$N::1*` on it is in range and `$N::2*` is an arity finding.
fn repeated_group_children(node: &ASTNode) -> Option<&[ASTNode]> {
    let ASTNode::Quantified { element, .. } = node else {
        return None;
    };
    match element.as_ref() {
        ASTNode::Sequence { elements } => Some(elements.as_slice()),
        other => Some(std::slice::from_ref(other)),
    }
}

/// Every `(slot, extraction)` a template reads off the CURRENT rule's child list: `$N` yields
/// `(N, None)` and `$N::K*` yields `(N, Some(K))`. `::first` / `::last` are deliberately NOT
/// reported — their index is not fixed by the template, so a structural verdict about which child
/// they land on is not available. `in_extraction` stops a `QuantifiedExtraction`'s own base from
/// also being reported as a raw reference.
fn collect_template_slot_refs(
    template: &UnifiedReturnAST,
    in_extraction: bool,
    out: &mut Vec<(usize, Option<usize>)>,
) {
    match template {
        UnifiedReturnAST::PositionalRef { index } => {
            if !in_extraction {
                out.push((*index, None));
            }
        }
        UnifiedReturnAST::QuantifiedExtraction { base, target } => {
            if let UnifiedReturnAST::PositionalRef { index } = base.as_ref() {
                if let ExtractionTarget::Index(k) = target {
                    out.push((*index, Some(*k)));
                }
            }
            collect_template_slot_refs(base, true, out);
        }
        UnifiedReturnAST::Spread { base } | UnifiedReturnAST::FlattenSpread { base } => {
            collect_template_slot_refs(base, in_extraction, out);
        }
        UnifiedReturnAST::PropertyAccess { base, .. } => {
            collect_template_slot_refs(base, true, out);
        }
        UnifiedReturnAST::ArrayAccess { base, index } => {
            collect_template_slot_refs(base, true, out);
            collect_template_slot_refs(index, in_extraction, out);
        }
        UnifiedReturnAST::Object { properties } => {
            let mut keys: Vec<&String> = properties.keys().collect();
            keys.sort();
            for key in keys {
                collect_template_slot_refs(&properties[key], false, out);
            }
        }
        UnifiedReturnAST::Array { elements } => {
            for element in elements {
                collect_template_slot_refs(element, false, out);
            }
        }
        UnifiedReturnAST::LrChainFold {
            initial, suffixes, ..
        } => {
            collect_template_slot_refs(initial, false, out);
            collect_template_slot_refs(suffixes, false, out);
        }
        UnifiedReturnAST::StringLiteral { .. }
        | UnifiedReturnAST::NumberLiteral { .. }
        | UnifiedReturnAST::BooleanLiteral { .. }
        | UnifiedReturnAST::NullLiteral
        | UnifiedReturnAST::Identifier { .. }
        | UnifiedReturnAST::Passthrough
        | UnifiedReturnAST::MatchedText => {}
    }
}

/// Minimum terminal-atom count of a node given the current per-rule estimates (Purdom
/// phase-1 / `.7.4.2` logic, standalone). `None` while undeterminable. A rule that stays
/// `None` after the fixpoint has no finite derivation = non-terminating.
///
/// `defined` = the set of rules actually defined in THIS grammar. A reference to a rule
/// NOT in `defined` is an EXTERNAL / include reference (PGEN's `include(...)` system
/// resolves it elsewhere) — it is treated as a terminating atom (length 1), NOT a dead
/// end, so a rule that merely references an included rule is never mis-flagged as
/// non-terminating. Without this, standalone analysis of a grammar with includes
/// false-positives — e.g. `grammars/systemverilog_lrm_profiled_wrapper.ebnf`, whose
/// body is `include("systemverilog_lrm_profiled_generated")`. (The example that used
/// to stand here — ebnf.ebnf's `annotation_list := semantic_annotation+` — was NOT
/// one: that reference was dangling, not included, which is exactly the defect
/// `LANG-CAPABILITY-AUDIT.10.2` fixed by defining the rule locally.)
fn node_min_terminal_length(
    node: &ASTNode,
    min_len: &HashMap<String, usize>,
    defined: &HashSet<&str>,
) -> Option<usize> {
    match node {
        ASTNode::Or { alternatives } => alternatives
            .iter()
            .filter_map(|a| node_min_terminal_length(a, min_len, defined))
            .min(),
        ASTNode::Sequence { elements } => {
            let mut sum = 0usize;
            for e in elements {
                sum = sum.saturating_add(node_min_terminal_length(e, min_len, defined)?);
            }
            Some(sum)
        }
        ASTNode::Quantified { element, quantifier } => {
            let (min, _) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
            if min == 0 {
                Some(0)
            } else {
                Some(min.saturating_mul(node_min_terminal_length(element, min_len, defined)?))
            }
        }
        ASTNode::Lookahead { .. } => Some(0),
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => node_min_terminal_length(inner, min_len, defined),
            ASTValue::Token(parts) => match referenced_rule(parts) {
                // A reference to a rule defined HERE: its current estimate (None until
                // resolved). A reference to an UNDEFINED rule (external / include): treat
                // as a terminating atom so it never causes a false non-terminating flag.
                Some(rule) if defined.contains(rule) => min_len.get(rule).copied(),
                Some(_) => Some(1),
                None => Some(1),
            },
        },
    }
}

/// Detect rules with NO finite terminal derivation (non-terminating / ill-formed). PURE
/// analysis: a min-terminal-length fixpoint; any rule absent from the converged table can
/// never bottom out at terminals. NOTE: a left-recursive rule WITH a terminating
/// alternative (e.g. `expr := expr "+" t | t`) has a finite min via the base alternative,
/// so it is correctly NOT reported here — only genuinely-stuck rules are.
pub fn detect_nonterminating_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let defined: HashSet<&str> = grammar.keys().map(|s| s.as_str()).collect();
    let mut min_len: HashMap<String, usize> = HashMap::new();
    loop {
        let mut changed = false;
        for rule in rule_order {
            let Some(body) = grammar.get(rule) else { continue };
            if let Some(candidate) = node_min_terminal_length(body, &min_len, &defined) {
                match min_len.get(rule.as_str()) {
                    Some(&existing) if existing <= candidate => {}
                    _ => {
                        min_len.insert(rule.clone(), candidate);
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    rule_order
        .iter()
        .filter(|r| grammar.contains_key(r.as_str()) && !min_len.contains_key(r.as_str()))
        .map(|r| WellformednessIssue::NonTerminating { rule: r.clone() })
        .collect()
}

/// Extract the referenced rule name from a token atom that is a `rule_reference`, else None.
fn referenced_rule(parts: &[TokenValue]) -> Option<&str> {
    if parts.len() < 2 {
        return None;
    }
    let TokenValue::String(token_type) = &parts[0] else {
        return None;
    };
    let TokenValue::String(token_value) = &parts[1] else {
        return None;
    };
    if token_type == "rule_reference" {
        Some(token_value.as_str())
    } else {
        None
    }
}

/// Collect every rule referenced ANYWHERE in `node` (all positions, including inside
/// lookaheads) into `out`. Building block for structural reachability (GRAMMAR-WELLFORMED.A1b).
/// Collect every rule name `node` references, transitively through its structure.
///
/// `pub(crate)` so the LR-elimination pre-pass in `ast_pipeline::mod` can ask the same question this
/// module's reachability analysis asks, rather than growing a second copy of the traversal that
/// could drift from it (`GRAMMAR-WELLFORMED.A2.5`).
pub(crate) fn collect_node_rule_refs(node: &ASTNode, out: &mut HashSet<String>) {
    match node {
        ASTNode::Or { alternatives } => {
            for a in alternatives {
                collect_node_rule_refs(a, out);
            }
        }
        ASTNode::Sequence { elements } => {
            for e in elements {
                collect_node_rule_refs(e, out);
            }
        }
        ASTNode::Quantified { element, .. } => collect_node_rule_refs(element, out),
        ASTNode::Lookahead { element, .. } => collect_node_rule_refs(element, out),
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => collect_node_rule_refs(inner, out),
            ASTValue::Token(parts) => {
                if let Some(r) = referenced_rule(parts) {
                    out.insert(r.to_string());
                }
            }
        },
    }
}

/// GRAMMAR-WELLFORMED.A1b: rules DEFINED but UNREACHABLE from any root. Roots = the canonical
/// entry (`rule_order[0]`) PLUS every rule that NOTHING references (a secondary entry, e.g. a
/// `*_multi_entry_root` that unions in the alternative start symbols). Reachability = transitive
/// closure of rule references from the roots. Multi-entry-SAFE (an unreferenced top is a root,
/// never a false "unreachable") and conservative (an unreferenced dead orphan is treated as a
/// root → not flagged; only referenced-but-unreachable dead ISLANDS are caught — false negatives
/// are safe, false positives would wrongly reject a good grammar). References to undefined
/// (external/include) rules are ignored. Deterministic (iterates `rule_order`).
/// `ENGINE-UNIVERSAL-SERVICES.91` — THE ONE DEFINITION of the key the generator names a rule's
/// `RuleId` constant by (`RULE_<KEY>`). The lint's collision arm and the generator's own refusal
/// both read it, so the two cannot disagree about what collides.
pub fn rule_constant_key(rule_name: &str) -> String {
    rule_name.to_uppercase()
}

/// `ENGINE-UNIVERSAL-SERVICES.91` — every group of two or more rules that share a
/// [`rule_constant_key`] (differ only by case). ERROR class: the generated parser cannot compile.
/// Runs on the UNFILTERED rule order — codegen emits the FULL grammar, so a rule gated out of the
/// requested profile still gets its constant. PURE; parser-agnostic.
pub fn detect_case_colliding_rule_names(rule_order: &[String]) -> Vec<WellformednessIssue> {
    let mut by_key: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for rule in rule_order {
        by_key.entry(rule_constant_key(rule)).or_default().push(rule.clone());
    }
    by_key
        .into_iter()
        .filter(|(_, rules)| rules.len() >= 2)
        .map(|(key, rules)| WellformednessIssue::CaseCollidingRuleNames { key, rules })
        .collect()
}

/// `ENGINE-UNIVERSAL-SERVICES.123` — the rules that exist only to name a refusal: every `@refusal`
/// rule, and whatever only those rules reach. They derive nothing in the language, so generation and
/// the certificate read the grammar without them (`apply_grammar_profile_filter`). Empty, at no cost,
/// for a grammar with no `@refusal`.
pub fn refusal_surface_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&crate::ast_pipeline::Annotations>,
) -> HashSet<String> {
    let Some(annotations) = annotations else {
        return HashSet::new();
    };
    let refused: HashSet<String> =
        crate::ast_pipeline::semantic_runtime::compile_refusal_directives(annotations)
            .into_keys()
            .filter(|rule| grammar.contains_key(rule))
            .collect();
    if refused.is_empty() {
        return HashSet::new();
    }
    let mut refs_of: HashMap<&str, HashSet<String>> = HashMap::new();
    let mut referenced: HashSet<String> = HashSet::new();
    for (rule, body) in grammar {
        let mut refs = HashSet::new();
        collect_node_rule_refs(body, &mut refs);
        refs.retain(|r| grammar.contains_key(r));
        referenced.extend(refs.iter().cloned());
        refs_of.insert(rule.as_str(), refs);
    }
    let walk = |roots: Vec<String>, blocked: &HashSet<String>| -> HashSet<String> {
        let mut seen: HashSet<String> = roots.iter().cloned().collect();
        let mut stack = roots;
        while let Some(rule) = stack.pop() {
            for next in refs_of.get(rule.as_str()).into_iter().flatten() {
                if !blocked.contains(next) && seen.insert(next.clone()) {
                    stack.push(next.clone());
                }
            }
        }
        seen
    };
    // the language's roots are the entry and every rule nothing references, as `reachable_rules` reads them
    let roots: Vec<String> = rule_order
        .iter()
        .enumerate()
        .filter(|(index, rule)| {
            grammar.contains_key(rule.as_str())
                && !refused.contains(rule.as_str())
                && (*index == 0 || !referenced.contains(rule.as_str()))
        })
        .map(|(_, rule)| rule.clone())
        .collect();
    let live = walk(roots, &refused);
    walk(refused.iter().cloned().collect(), &HashSet::new())
        .into_iter()
        .filter(|rule| !live.contains(rule))
        .collect()
}

/// `ENGINE-UNIVERSAL-SERVICES.123` — what makes a `@refusal` rule able to do its one job, refused at
/// codegen by rule name: a well-formed payload; not the entry (the first pass could then accept
/// nothing); referenced (a rule nothing reaches can never name anything); not nullable (an empty
/// match names no input and would loop inside a repetition); and, in a rule that offers one as an
/// alternative, `@branch_policy: ordered`. A longest-match choice evaluates every alternative and keeps
/// the longest, so a refusal alternative would run, and be read as the answer, on input a real
/// alternative takes (measured on the svpp grammar: an `` `endif `` named as a missing one).
pub fn check_refusal_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&crate::ast_pipeline::Annotations>,
    entry_rule: &str,
) -> Result<(), String> {
    let Some(annotations) = annotations else {
        return Ok(());
    };
    let compiled = crate::ast_pipeline::semantic_runtime::compile_refusal_directives(annotations);
    if compiled.is_empty() {
        return Ok(());
    }
    let nullable = compute_nullable(grammar, rule_order);
    let mut referenced: HashSet<String> = HashSet::new();
    for (rule, body) in grammar {
        let mut refs = HashSet::new();
        collect_node_rule_refs(body, &mut refs);
        refs.remove(rule);
        referenced.extend(refs);
    }
    for (rule, payload) in &compiled {
        payload.as_ref().map_err(|err| format!("rule '{rule}': {err}"))?;
        if !grammar.contains_key(rule) {
            return Err(format!("rule '{rule}': @refusal on a rule the grammar does not define"));
        }
        if rule == entry_rule {
            return Err(format!("rule '{rule}': @refusal on the entry rule"));
        }
        if !referenced.contains(rule) {
            return Err(format!(
                "rule '{rule}': @refusal on a rule nothing references, so no parse can reach it"
            ));
        }
        if nullable.get(rule).copied().unwrap_or(false) {
            return Err(format!("rule '{rule}': @refusal on a rule that can match nothing"));
        }
    }
    // a rule only refusal rules reach runs in the second pass alone, where the first match is the answer
    let surface = refusal_surface_rules(grammar, rule_order, Some(annotations));
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else { continue };
        if surface.contains(rule) {
            continue;
        }
        let policy = crate::ast_pipeline::semantic_directive_registry::effective_rule_branch_policy(
            Some(annotations),
            rule,
        );
        if policy != crate::ast_pipeline::semantic_directive_registry::SemanticBranchPolicy::Ordered
            && let Some(refused) = refusal_in_a_choice(body, &compiled)
        {
            return Err(format!(
                "rule '{rule}': offers the @refusal rule '{refused}' as an alternative without @branch_policy: ordered"
            ));
        }
    }
    Ok(())
}

/// The first `@refusal` rule `node` offers inside a choice, if any.
fn refusal_in_a_choice<V>(
    node: &ASTNode,
    refusals: &std::collections::BTreeMap<String, V>,
) -> Option<String> {
    match node {
        ASTNode::Or { alternatives } => alternatives.iter().find_map(|alternative| {
            let mut refs = HashSet::new();
            collect_node_rule_refs(alternative, &mut refs);
            let mut named: Vec<String> =
                refs.into_iter().filter(|rule| refusals.contains_key(rule)).collect();
            named.sort_unstable();
            named.into_iter().next()
        }),
        ASTNode::Sequence { elements } => {
            elements.iter().find_map(|element| refusal_in_a_choice(element, refusals))
        }
        ASTNode::Quantified { element, .. } | ASTNode::Lookahead { element, .. } => {
            refusal_in_a_choice(element, refusals)
        }
        ASTNode::Atom { value: ASTValue::Node(inner) } => refusal_in_a_choice(inner, refusals),
        ASTNode::Atom { .. } => None,
    }
}

pub fn detect_unreachable_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let reachable = reachable_rules(grammar, rule_order);
    rule_order
        .iter()
        .filter(|r| grammar.contains_key(r.as_str()) && !reachable.contains(r.as_str()))
        .map(|r| WellformednessIssue::UnreachableRule { rule: r.clone() })
        .collect()
}

/// UNDEFINED-REF-DIAGNOSTICS.2 (the F6 residual): every reference to a rule that is neither
/// DEFINED in the grammar nor one of codegen's native builtins
/// (`AstBasedGenerator::NATIVE_UNRESOLVED_REFERENCE_BUILTINS` — the single source of truth, so
/// this detector can never drift from what codegen actually synthesizes). Codegen emits a
/// never-matching bare `Err(Backtrack)` stub for such a reference, silently killing every
/// referencing production — the structural DUAL of `detect_unreachable_rules`. Deterministic:
/// iterates `rule_order`, references within a rule sorted; one issue per distinct
/// `(rule, referenced)` pair.
pub fn detect_undefined_references(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let native = crate::ast_pipeline::ast_based_generator::AstBasedGenerator::is_native_unresolved_reference;
    let mut issues = Vec::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else {
            continue;
        };
        let mut refs = HashSet::new();
        collect_node_rule_refs(body, &mut refs);
        let mut undefined: Vec<&String> = refs
            .iter()
            .filter(|r| !grammar.contains_key(r.as_str()) && !native(r))
            .collect();
        undefined.sort();
        for referenced in undefined {
            issues.push(WellformednessIssue::UndefinedReference {
                rule: rule.clone(),
                referenced: referenced.clone(),
            });
        }
    }
    issues
}

/// GRAMMAR-WELLFORMED.H.17.2: every regex terminal that does NOT COMPILE. Such a terminal makes its
/// rule match nothing on any input, forever — the structural DUAL of an undefined reference, and
/// equally static: no input, no parse and no generated parser are needed to decide it.
///
/// ⛔ FAITHFULNESS IS THE WHOLE POINT, so this compiles the terminal in the EXACT form the runtime
/// does — `\A(?:{pattern})` (see `ast_based_generator`'s two compile sites). A bare
/// `Regex::new(pattern)` would be a re-implementation of the thing being checked, and could pass a
/// pattern the parser then rejects (or vice versa) — the same class of error as a freshness check
/// that re-implements `make`'s timestamp comparison.
///
/// Deterministic: iterates `rule_order`, and within a rule walks the body in structural order,
/// reporting one issue per failing terminal with a `node_path` locating it.
pub fn detect_uncompilable_regex_terminals(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let mut issues = Vec::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else {
            continue;
        };
        collect_uncompilable_regex_terminals(body, rule, "root", &mut issues);
    }
    issues
}

/// Walker for [`detect_uncompilable_regex_terminals`]. `path` mirrors the `node_path` spelling the
/// other detectors use (`root`, `root/s0`, `root/o1`, `root/q`, `root/la`) so a reader can locate the
/// terminal the same way in every lint class.
fn collect_uncompilable_regex_terminals(
    node: &ASTNode,
    rule: &str,
    path: &str,
    out: &mut Vec<WellformednessIssue>,
) {
    match node {
        ASTNode::Or { alternatives } => {
            for (i, alt) in alternatives.iter().enumerate() {
                collect_uncompilable_regex_terminals(alt, rule, &format!("{path}/o{i}"), out);
            }
        }
        ASTNode::Sequence { elements } => {
            for (i, e) in elements.iter().enumerate() {
                collect_uncompilable_regex_terminals(e, rule, &format!("{path}/s{i}"), out);
            }
        }
        ASTNode::Quantified { element, .. } => {
            collect_uncompilable_regex_terminals(element, rule, &format!("{path}/q"), out)
        }
        ASTNode::Lookahead { element, .. } => {
            collect_uncompilable_regex_terminals(element, rule, &format!("{path}/la"), out)
        }
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => collect_uncompilable_regex_terminals(inner, rule, path, out),
            ASTValue::Token(parts) => {
                let Some(pattern) = regex_terminal_pattern(parts) else {
                    return;
                };
                // The runtime's own wrapping — anchored, non-capturing. Keep these in lockstep.
                if let Err(err) = regex::Regex::new(&format!(r"\A(?:{pattern})")) {
                    out.push(WellformednessIssue::UncompilableRegexTerminal {
                        rule: rule.to_string(),
                        node_path: path.to_string(),
                        pattern: pattern.to_string(),
                        error: first_line(&err.to_string()),
                    });
                }
            }
        },
    }
}

/// The pattern of a `["regex", <pattern>]` token, or `None` for any other token kind.
fn regex_terminal_pattern(parts: &[TokenValue]) -> Option<&str> {
    if parts.len() < 2 {
        return None;
    }
    let TokenValue::String(token_type) = &parts[0] else {
        return None;
    };
    let TokenValue::String(token_value) = &parts[1] else {
        return None;
    };
    if token_type == "regex" {
        Some(token_value.as_str())
    } else {
        None
    }
}

/// The regex crate's error is a multi-line rendering (pattern, caret, explanation). The lint prints
/// one finding per line, so collapse it to the explanatory clause — the pattern is already reported
/// beside it, and repeating it doubles the line for no information.
fn first_line(msg: &str) -> String {
    msg.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('^') && !l.starts_with("regex parse error"))
        .last()
        .unwrap_or(msg)
        .trim_start_matches("error: ")
        .to_string()
}

/// The set of rules REACHABLE from the roots (the canonical entry `rule_order[0]` PLUS every rule
/// nothing references — a secondary entry), by transitive reference. Shared core of A1b
/// (`detect_unreachable_rules`) and the certifying CHECKER (`verify_wellformedness_certificate`).
/// Deterministic; references to undefined (external/include) rules are ignored.
pub fn reachable_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> HashSet<String> {
    let mut refs_of: HashMap<&str, HashSet<String>> = HashMap::new();
    let mut referenced: HashSet<String> = HashSet::new();
    for (rule, body) in grammar {
        let mut refs = HashSet::new();
        collect_node_rule_refs(body, &mut refs);
        refs.retain(|r| grammar.contains_key(r));
        for r in &refs {
            referenced.insert(r.clone());
        }
        refs_of.insert(rule.as_str(), refs);
    }
    let mut reachable: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = Vec::new();
    if let Some(entry) = rule_order.first() {
        if grammar.contains_key(entry) && reachable.insert(entry.clone()) {
            stack.push(entry.clone());
        }
    }
    for rule in rule_order {
        if grammar.contains_key(rule)
            && !referenced.contains(rule)
            && reachable.insert(rule.clone())
        {
            stack.push(rule.clone());
        }
    }
    while let Some(rule) = stack.pop() {
        if let Some(refs) = refs_of.get(rule.as_str()) {
            for r in refs {
                if reachable.insert(r.clone()) {
                    stack.push(r.clone());
                }
            }
        }
    }
    reachable
}

/// Like `collect_node_rule_refs` but counts a reference as POSITIVE only — it does NOT descend into
/// `!`/`&` lookahead sub-expressions. A lookahead is a parser ASSERTION that consumes no input and
/// emits nothing, so a rule referenced ONLY inside a lookahead is never POSITIVELY entered during a
/// parse. The transactional witness primitive records positive rule ENTRY (not assertion), so such a
/// rule can never be witnessed — this collector is the building block for that distinction at the
/// proof layer (the same reach-honesty principle the stimuli reach search uses, lifted here to the
/// linter's reachability analysis). Used by `positively_reachable_rules` / `detect_lookahead_only_rules`.
fn collect_node_positive_rule_refs(node: &ASTNode, out: &mut HashSet<String>) {
    match node {
        ASTNode::Or { alternatives } => {
            for a in alternatives {
                collect_node_positive_rule_refs(a, out);
            }
        }
        ASTNode::Sequence { elements } => {
            for e in elements {
                collect_node_positive_rule_refs(e, out);
            }
        }
        ASTNode::Quantified { element, .. } => collect_node_positive_rule_refs(element, out),
        // The crux: a lookahead emits nothing positively — do NOT follow references inside it.
        ASTNode::Lookahead { .. } => {}
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => collect_node_positive_rule_refs(inner, out),
            ASTValue::Token(parts) => {
                if let Some(r) = referenced_rule(parts) {
                    out.insert(r.to_string());
                }
            }
        },
    }
}

/// GRAMMAR-WELLFORMED (lookahead-honesty at the proof layer): the set of rules POSITIVELY reachable
/// from the roots — reachable by a chain of POSITIVELY-EMITTED references, never descending into
/// `!`/`&` lookahead sub-expressions. Mirrors `reachable_rules` EXACTLY except the transitive
/// closure follows only positive edges (`collect_node_positive_rule_refs`); the ROOT set is computed
/// from references-ANYWHERE (`collect_node_rule_refs`) so a rule referenced only inside a lookahead
/// is NOT mistaken for an unreferenced top-level entry (which would make it a spurious positive
/// root). A rule that is in `reachable_rules` but NOT here is POSITIVELY-UNREACHABLE: structurally
/// referenced, but reachable only through a lookahead edge, so the parser never positively enters it
/// and the transactional witness primitive (which records positive entry) correctly never witnesses
/// it. Deterministic; references to undefined (external/include) rules are ignored.
pub fn positively_reachable_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> HashSet<String> {
    let mut pos_refs_of: HashMap<&str, HashSet<String>> = HashMap::new();
    let mut referenced: HashSet<String> = HashSet::new();
    for (rule, body) in grammar {
        // ROOTS use references-ANYWHERE so a lookahead-only rule is NOT a spurious top-level entry.
        let mut all_refs = HashSet::new();
        collect_node_rule_refs(body, &mut all_refs);
        for r in &all_refs {
            if grammar.contains_key(r) {
                referenced.insert(r.clone());
            }
        }
        // The CLOSURE follows only POSITIVELY-emitted edges.
        let mut pos_refs = HashSet::new();
        collect_node_positive_rule_refs(body, &mut pos_refs);
        pos_refs.retain(|r| grammar.contains_key(r));
        pos_refs_of.insert(rule.as_str(), pos_refs);
    }
    let mut reachable: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = Vec::new();
    if let Some(entry) = rule_order.first() {
        if grammar.contains_key(entry) && reachable.insert(entry.clone()) {
            stack.push(entry.clone());
        }
    }
    for rule in rule_order {
        if grammar.contains_key(rule)
            && !referenced.contains(rule)
            && reachable.insert(rule.clone())
        {
            stack.push(rule.clone());
        }
    }
    while let Some(rule) = stack.pop() {
        if let Some(refs) = pos_refs_of.get(rule.as_str()) {
            for r in refs {
                if reachable.insert(r.clone()) {
                    stack.push(r.clone());
                }
            }
        }
    }
    reachable
}

/// GRAMMAR-WELLFORMED (the lookahead-only PROOF detector): rules that are structurally REACHABLE
/// (`reachable_rules`) but POSITIVELY-UNREACHABLE (`positively_reachable_rules`) — i.e. reachable
/// only through `!`/`&` lookahead edges. Such a rule can NEVER be positively entered, so the
/// transactional coverage primitive can never witness it — and that non-witnessing is SOUND, a
/// verified PROOF (the certifying dual of the constructive WITNESS), NOT an attribution-rule UNKNOWN
/// ticket. The canonical case is a guard token used only in a negative lookahead (rtl_frontend's
/// `port_direction_token`, referenced only inside `( comma !port_direction_token port_item )*`).
/// Returns the rule names in `rule_order` order (deterministic). Parser-agnostic (keyed purely on
/// the `Lookahead` node shape, never a rule name).
pub fn detect_lookahead_only_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<String> {
    let reachable = reachable_rules(grammar, rule_order);
    let positively = positively_reachable_rules(grammar, rule_order);
    rule_order
        .iter()
        .filter(|r| {
            grammar.contains_key(r.as_str())
                && reachable.contains(r.as_str())
                && !positively.contains(r.as_str())
        })
        .cloned()
        .collect()
}

/// Can `node` match the empty string (succeed without consuming input)? Uses the current
/// per-rule `nullable` estimates (fixpoint). Conservative: a terminal token is treated as
/// never-nullable (consumes input), so we never over-report nullability.
fn node_nullable(node: &ASTNode, nullable: &HashMap<String, bool>) -> bool {
    match node {
        ASTNode::Or { alternatives } => {
            alternatives.iter().any(|a| node_nullable(a, nullable))
        }
        ASTNode::Sequence { elements } => {
            elements.iter().all(|e| node_nullable(e, nullable))
        }
        ASTNode::Quantified { element, quantifier } => {
            let (min, _) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
            min == 0 || node_nullable(element, nullable)
        }
        // A syntactic predicate consumes no input.
        ASTNode::Lookahead { .. } => true,
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => node_nullable(inner, nullable),
            ASTValue::Token(parts) => match referenced_rule(parts) {
                Some(rule) => nullable.get(rule).copied().unwrap_or(false),
                None => false, // a terminal lexeme consumes input
            },
        },
    }
}

/// Fixpoint over the grammar: which rules are nullable.
fn compute_nullable(grammar: &HashMap<String, ASTNode>, rule_order: &[String]) -> HashMap<String, bool> {
    let mut nullable: HashMap<String, bool> = HashMap::new();
    loop {
        let mut changed = false;
        for rule in rule_order {
            let Some(body) = grammar.get(rule) else { continue };
            let value = node_nullable(body, &nullable);
            if nullable.get(rule).copied().unwrap_or(false) != value {
                nullable.insert(rule.clone(), value);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    nullable
}

/// Does `node` ALWAYS SUCCEED — i.e. match (possibly empty) on EVERY input, never failing?
/// This is the dual of nullability. It powers the NON-VERDICT `AlwaysSucceedsAlternative` note
/// (GRAMMAR-WELLFORMED.A2.2): in `a | b`, if `a` always succeeds, `b` is reachable ONLY via the
/// engine's non-PEG-commit branch policy (backtracking / longest-match) — a genuine grammar smell,
/// but NOT a deadness claim. (The old `EarlierAlwaysMatches` *shadowing verdict* built on this was
/// RETIRED as unsound for PGEN's backtracking engine — see
/// [[project_earlier_always_matches_unsound_backtracking]].) It DIFFERS from `node_nullable` on
/// syntactic predicates: a lookahead `&e`/`!e` consumes no input (so it is *nullable*) but it can
/// FAIL, so it does NOT always succeed. CONSERVATIVE: anything we cannot PROVE always-succeeds is
/// `false` — so the note only ever UNDER-reports, never over-claims.
fn node_always_succeeds(node: &ASTNode, always: &HashMap<String, bool>) -> bool {
    match node {
        // ordered choice succeeds if ANY alternative always succeeds.
        ASTNode::Or { alternatives } => alternatives.iter().any(|a| node_always_succeeds(a, always)),
        // sequence succeeds only if EVERY element always succeeds.
        ASTNode::Sequence { elements } => elements.iter().all(|e| node_always_succeeds(e, always)),
        ASTNode::Quantified { element, quantifier } => {
            let (min, _) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
            // `?` / `*` / `{0,M}` always succeed (zero matches is a match); `+` / `{N,}` need
            // the body to always succeed.
            min == 0 || node_always_succeeds(element, always)
        }
        // A syntactic predicate is consume-free but CAN FAIL — never "always succeeds".
        ASTNode::Lookahead { .. } => false,
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => node_always_succeeds(inner, always),
            ASTValue::Token(parts) => match referenced_rule(parts) {
                Some(rule) => always.get(rule).copied().unwrap_or(false),
                None => false, // a terminal lexeme can fail (input may differ)
            },
        },
    }
}

/// Fixpoint over the grammar: which rules ALWAYS SUCCEED. Same monotone-upward shape as
/// `compute_nullable`; an undefined/unknown rule stays `false` (conservative).
fn compute_always_succeeds(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> HashMap<String, bool> {
    let mut always: HashMap<String, bool> = HashMap::new();
    loop {
        let mut changed = false;
        for rule in rule_order {
            let Some(body) = grammar.get(rule) else { continue };
            let value = node_always_succeeds(body, &always);
            if always.get(rule).copied().unwrap_or(false) != value {
                always.insert(rule.clone(), value);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    always
}

/// PARSE-TERMINATION.2 (static no-hang surface): detect UNBOUNDED repetitions over a
/// NULLABLE body — `e*` / `e+` / `e{N,}` where `e` can match the empty string. Such a
/// repetition can iterate without consuming input (Ford PEG well-formedness, POPL 2004 §3.6,
/// "loop without consuming") — the classic PEG infinite-loop hazard. PGEN's runtime is
/// zero-length-guarded so this does not actually hang, but the grammar is ill-formed; this
/// surfaces it as a lint WARNING. Reuses the `compute_nullable` fixpoint. Deterministic,
/// parser-agnostic (keyed only on ASTNode structure + nullability). Returns
/// `WellformednessIssue::NullableRepetition` for each site.
pub fn detect_nullable_repetition(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let nullable = compute_nullable(grammar, rule_order);
    let mut out = Vec::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else { continue };
        collect_nullable_repetition(rule, body, "root", &nullable, &mut out);
    }
    out
}

fn collect_nullable_repetition(
    rule: &str,
    node: &ASTNode,
    path: &str,
    nullable: &HashMap<String, bool>,
    out: &mut Vec<WellformednessIssue>,
) {
    match node {
        ASTNode::Or { alternatives } => {
            for (i, a) in alternatives.iter().enumerate() {
                collect_nullable_repetition(rule, a, &format!("{path}/o{i}"), nullable, out);
            }
        }
        ASTNode::Sequence { elements } => {
            for (i, e) in elements.iter().enumerate() {
                collect_nullable_repetition(rule, e, &format!("{path}/s{i}"), nullable, out);
            }
        }
        ASTNode::Quantified { element, quantifier } => {
            let (_, max) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
            // Unbounded (max == None: `*`, `+`, `{N,}`) over a nullable body = the hazard.
            if max.is_none() && node_nullable(element, nullable) {
                out.push(WellformednessIssue::NullableRepetition {
                    rule: rule.to_string(),
                    node_path: path.to_string(),
                });
            }
            collect_nullable_repetition(rule, element, &format!("{path}/q"), nullable, out);
        }
        ASTNode::Lookahead { element, .. } => {
            collect_nullable_repetition(rule, element, &format!("{path}/l"), nullable, out);
        }
        ASTNode::Atom { value } => {
            if let ASTValue::Node(inner) = value {
                collect_nullable_repetition(rule, inner, &format!("{path}/a"), nullable, out);
            }
        }
    }
}

// ── ANNOTATION-COMPOSITION.2: @profiles consistency (profile-orphan detection) ───────────
// Doctrine: [[project_semantic_annotation_composition_doctrine]]. A semantic-annotation tag
// (here @profiles) composes across rule references; a rule PRESENT under a profile must be
// SATISFIABLE under it. Computed as a per-profile SATISFIABILITY fixpoint mirroring
// compute_nullable. Pure + parser-agnostic: keyed only on ASTNode structure + a plain
// rule->profiles map + the profile universe (the caller extracts the map from @profiles).

/// PRESENT under `profile` = the rule's @profiles set is universal (untagged / empty) OR
/// explicitly contains `profile`. This mirrors the generator's profile filter.
fn rule_present_under_profile(
    rule: &str,
    rule_profiles: &HashMap<String, Vec<String>>,
    profile: &str,
) -> bool {
    match rule_profiles.get(rule) {
        None => true,
        Some(profiles) => profiles.is_empty() || profiles.iter().any(|p| p == profile),
    }
}

/// Is `node` SATISFIABLE under `profile` given the current per-rule estimates (fixpoint)?
/// Composition algebra: terminal/lexeme = ⊤; rule ref = present-under-profile AND satisfiable;
/// sequence = AND (every required part, ∩); alternation = OR (∪); optional/`*` = ⊤ (skippable,
/// so a star-guarded reference NEVER makes its container an orphan); `+`/`{N,}` (min≥1) = inner;
/// lookahead = ⊤ (a syntactic predicate produces nothing). Conservative like `node_nullable`.
fn node_satisfiable(
    node: &ASTNode,
    sat: &HashMap<String, bool>,
    rule_profiles: &HashMap<String, Vec<String>>,
    defined: &HashSet<String>,
    profile: &str,
) -> bool {
    match node {
        ASTNode::Or { alternatives } => alternatives
            .iter()
            .any(|a| node_satisfiable(a, sat, rule_profiles, defined, profile)),
        ASTNode::Sequence { elements } => elements
            .iter()
            .all(|e| node_satisfiable(e, sat, rule_profiles, defined, profile)),
        ASTNode::Quantified { element, quantifier } => {
            let (min, _) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
            min == 0 || node_satisfiable(element, sat, rule_profiles, defined, profile)
        }
        ASTNode::Lookahead { .. } => true,
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => {
                node_satisfiable(inner, sat, rule_profiles, defined, profile)
            }
            ASTValue::Token(parts) => match referenced_rule(parts) {
                // A reference to a rule NOT defined in THIS grammar is an external/include
                // reference (PGEN's include(...) system) — treat as ⊤ (no false positives),
                // exactly as detect_nonterminating_rules treats undefined references.
                Some(r) if !defined.contains(r) => true,
                Some(r) => {
                    rule_present_under_profile(r, rule_profiles, profile)
                        && sat.get(r).copied().unwrap_or(false)
                }
                None => true, // a terminal lexeme is profile-neutral
            },
        },
    }
}

/// The per-profile satisfiability fixpoint (shared by `detect_profile_orphans` +
/// `derive_rule_profiles`): `result[profile][rule]` = is `rule` satisfiable under `profile`.
fn compute_sat_by_profile(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    all_profiles: &[String],
) -> HashMap<String, HashMap<String, bool>> {
    let defined: HashSet<String> = grammar.keys().cloned().collect();
    let mut sat_by_profile: HashMap<String, HashMap<String, bool>> = HashMap::new();
    for profile in all_profiles {
        let mut sat: HashMap<String, bool> = HashMap::new();
        loop {
            let mut changed = false;
            for rule in rule_order {
                if !rule_present_under_profile(rule, rule_profiles, profile) {
                    continue;
                }
                let Some(body) = grammar.get(rule) else { continue };
                let value = node_satisfiable(body, &sat, rule_profiles, &defined, profile);
                if sat.get(rule).copied().unwrap_or(false) != value {
                    sat.insert(rule.clone(), value);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        sat_by_profile.insert(profile.clone(), sat);
    }
    sat_by_profile
}

/// ANNOTATION-COMPOSITION.4 (derive-by-default — the doctrine's R1): the DERIVED `@profiles` set
/// per rule = the profiles under which the rule is SATISFIABLE (the composition-algebra fixpoint).
/// A rule's effective profiles can thus be COMPUTED from its productions rather than hand-declared;
/// an explicit `@profiles` then reads as a *verified assertion* (declared ⊆ derived — a
/// declared-but-unsatisfiable profile is exactly a `ProfileOrphan`). Consumed today as the orphan
/// fix-suggestion (`suggested_profiles`); a future option is the generator consuming it to
/// auto-eliminate manual tags (deferred — the lint already makes inconsistency a hard-gate, so that
/// is a no-op-behaviour convenience, not a correctness need). PURE; deterministic; parser-agnostic.
pub fn derive_rule_profiles(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    all_profiles: &[String],
) -> HashMap<String, Vec<String>> {
    let sat_by_profile = compute_sat_by_profile(grammar, rule_order, rule_profiles, all_profiles);
    let mut derived: HashMap<String, Vec<String>> = HashMap::new();
    for rule in rule_order {
        if !grammar.contains_key(rule) {
            continue;
        }
        let profiles: Vec<String> = all_profiles
            .iter()
            .filter(|p| {
                sat_by_profile
                    .get(*p)
                    .and_then(|s| s.get(rule))
                    .copied()
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        derived.insert(rule.clone(), profiles);
    }
    derived
}

/// SV-CORPUS-GRAD.13e.11 (a): BRANCH-level profile satisfiability — the same composition-algebra
/// fixpoint as [`derive_rule_profiles`], read off ONE TOP-LEVEL ALTERNATIVE AT A TIME. For each
/// rule, `result[rule][i]` is the sorted set of profiles under which top-level alternative `i` is
/// satisfiable; a rule whose body is not an `Or` has exactly one entry (the whole body).
///
/// ⛔ **WHY THIS EXISTS AND WHY THE RULE-LEVEL SET CANNOT SUBSTITUTE FOR IT.** `@profiles` is a
/// RULE-level annotation, so a rule stays live under a profile as long as *some* alternative
/// survives the profile filter — while the other alternatives are dead there. Any consumer that
/// joins a per-BRANCH fact (a branch-level `@sample`, a branch-level obligation) against the
/// rule-level `satisfiable_under` therefore over-reports BY CONSTRUCTION. Measured on
/// `systemverilog` at the time this was written: 43 of the 52 `@sample` annotations are
/// branch-level, and the rule-level join reports 8 `verilog_2005` "failures" of which 0 are
/// defects — every one is an alternative that is honestly dead under that profile.
///
/// ⭐ **THE CROSS-CHECK IS AN INVARIANT, NOT A CONVENTION**: because `node_satisfiable` on an `Or`
/// is exactly "any alternative is satisfiable", the UNION of a rule's per-branch sets equals its
/// `derive_rule_profiles` set, always. Consumers can assert that, and
/// `derive_branch_profiles_unions_to_the_rule_level_set` pins it.
///
/// PURE; deterministic (profile order follows `all_profiles`); parser-agnostic — keyed only on
/// `@profiles` and the body shape, exactly like the profile-orphan lint it shares its fixpoint with.
pub fn derive_branch_profiles(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    all_profiles: &[String],
) -> HashMap<String, Vec<Vec<String>>> {
    let defined: HashSet<String> = grammar.keys().cloned().collect();
    let sat_by_profile = compute_sat_by_profile(grammar, rule_order, rule_profiles, all_profiles);
    let mut derived: HashMap<String, Vec<Vec<String>>> = HashMap::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else {
            continue;
        };
        // A non-`Or` body is a single branch. This mirrors how branch-indexed annotations
        // (`branch_semantic_annotations`) are laid out, so index `i` means the same thing to both.
        let branches: Vec<&ASTNode> = match body {
            ASTNode::Or { alternatives } => alternatives.iter().collect(),
            single => vec![single],
        };
        let per_branch: Vec<Vec<String>> = branches
            .iter()
            .map(|branch| {
                all_profiles
                    .iter()
                    .filter(|profile| {
                        // The rule itself must survive the profile filter: a branch of a rule the
                        // filter removed is not live no matter how satisfiable its own body is.
                        rule_present_under_profile(rule, rule_profiles, profile)
                            && sat_by_profile.get(*profile).is_some_and(|sat| {
                                node_satisfiable(branch, sat, rule_profiles, &defined, profile)
                            })
                    })
                    .cloned()
                    .collect()
            })
            .collect();
        derived.insert(rule.clone(), per_branch);
    }
    derived
}

/// SV-CORPUS-GRAD.13e.11 (b): one `@sample` annotation, tagged with the branch it belongs to.
///
/// `branch` is `None` for a rule-level sample and `Some(i)` for a sample on top-level alternative
/// `i` — the SAME index space [`derive_branch_profiles`] uses, which is what makes the join total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSampleSite {
    pub rule: String,
    pub branch: Option<usize>,
    pub sample: String,
}

/// The `@sample` payload of one annotation list, or `None`.
///
/// ⛔ `probe_sample` is a DIFFERENT annotation and is deliberately not read here — the parity
/// census asks whether the sample a HUMAN wrote still parses under every profile its branch is
/// live in, and a probe sample is machinery.
fn profile_sample_text(entries: &[SemanticAnnotation]) -> Option<String> {
    for annotation in entries {
        if annotation.name().map(str::trim) != Some("sample") {
            continue;
        }
        if let super::unified_semantic_ast::UnifiedSemanticAST::Structured { value, .. } =
            annotation.ast()
        {
            if let super::unified_semantic_ast::UnifiedSemanticValue::String(text) = value {
                return Some(text.clone());
            }
        }
    }
    None
}

/// SV-CORPUS-GRAD.13e.11 (b): every `@sample` in the grammar, plus the rules whose branch-annotation
/// vector no longer indexes their body.
///
/// ⛔ **A MIS-INDEXED RULE IS REFUSED, NEVER JOINED ON A GUESSED INDEX.** Left-recursion elimination
/// rewrites a rule's top-level `Or`, and the engine's own `pre_lr_elim_branch_return_annotations`
/// exists because it does. When `branch_semantic_annotations[rule].len()` disagrees with the body's
/// top-level alternative count, the rule is returned in `unjoinable` — but ONLY if it actually
/// carries a `@sample`, so a re-indexed rule with nothing to check is not reported as a problem.
/// Measured on `systemverilog`: 2 such rules (`block_event_expression`, `select_expression`),
/// neither carrying a `@sample`, so the join is total today and guarded for when it is not.
///
/// Deterministic: both maps are walked in sorted key order. Parser-agnostic — keyed only on the
/// annotation name and the body shape.
pub fn collect_profile_samples(
    grammar: &HashMap<String, ASTNode>,
    annotations: &Annotations,
) -> (Vec<ProfileSampleSite>, Vec<String>) {
    let branch_count = |rule: &str| -> usize {
        match grammar.get(rule) {
            Some(ASTNode::Or { alternatives }) => alternatives.len(),
            Some(_) => 1,
            None => 0,
        }
    };

    let mut samples: Vec<ProfileSampleSite> = Vec::new();
    let mut unjoinable: Vec<String> = Vec::new();

    let mut rule_level: Vec<&String> = annotations.semantic_annotations.keys().collect();
    rule_level.sort();
    for rule in rule_level {
        if !grammar.contains_key(rule.as_str()) {
            continue;
        }
        if let Some(text) = profile_sample_text(&annotations.semantic_annotations[rule]) {
            samples.push(ProfileSampleSite {
                rule: rule.clone(),
                branch: None,
                sample: text,
            });
        }
    }

    let mut branch_level: Vec<&String> = annotations.branch_semantic_annotations.keys().collect();
    branch_level.sort();
    for rule in branch_level {
        if !grammar.contains_key(rule.as_str()) {
            continue;
        }
        let per_branch = &annotations.branch_semantic_annotations[rule];
        if per_branch.len() != branch_count(rule.as_str()) {
            if per_branch
                .iter()
                .any(|entries| profile_sample_text(entries).is_some())
            {
                unjoinable.push(rule.clone());
            }
            continue;
        }
        for (index, entries) in per_branch.iter().enumerate() {
            if let Some(text) = profile_sample_text(entries) {
                samples.push(ProfileSampleSite {
                    rule: rule.clone(),
                    branch: Some(index),
                    sample: text,
                });
            }
        }
    }

    samples.sort_by(|a, b| (&a.rule, a.branch).cmp(&(&b.rule, b.branch)));
    unjoinable.sort();
    (samples, unjoinable)
}

/// `ENGINE-UNIVERSAL-SERVICES.148`: one `@witness` declaration, a text of the grammar's language written on the rule
/// its parse is to commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredWitness {
    pub rule: String,
    pub text: String,
}

/// What the grammar's real parser made of the declared witnesses.
///
/// A declaration HOLDS when the parser reads its text from the entry and the rule that declares it is among the
/// rules the parse committed. Only then do the rules of that parse count as witnessed. A text the parser refuses, and
/// a text it reads without committing the declaring rule, give nothing and are named: a declaration that no longer
/// holds is a defect of the grammar file, never a silent loss.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclaredWitnessOutcome {
    /// The declarations read.
    pub declared: usize,
    /// The declarations that hold.
    pub held: usize,
    /// Every rule committed by a parse of a declaration that holds.
    pub covered: HashSet<String>,
    /// Declarations whose text the parser refuses.
    pub refused: Vec<DeclaredWitness>,
    /// Declarations whose text is read while the declaring rule is not committed.
    pub rule_not_committed: Vec<DeclaredWitness>,
}

/// The `@witness` texts of one annotation list, in the order written.
fn declared_witness_texts(entries: &[SemanticAnnotation]) -> Vec<String> {
    let mut texts = Vec::new();
    for annotation in entries {
        if annotation.name().map(str::trim)
            != Some(super::semantic_runtime::DECLARED_WITNESS_DIRECTIVE_NAME)
        {
            continue;
        }
        if let super::unified_semantic_ast::UnifiedSemanticAST::Structured {
            value: super::unified_semantic_ast::UnifiedSemanticValue::String(text),
            ..
        } = annotation.ast()
        {
            texts.push(text.clone());
        }
    }
    texts
}

/// `ENGINE-UNIVERSAL-SERVICES.148`: every `@witness` of the rules in `rule_order`, in that order; within a rule the
/// rule-level declarations first, then those written on its alternatives. A rule that is not in `rule_order` (one a
/// profile prunes) contributes nothing: its declaration is not asked of a parser that does not hold the rule.
///
/// Parser-agnostic: keyed on the directive's name alone.
pub fn collect_declared_witnesses(
    rule_order: &[String],
    annotations: &Annotations,
) -> Vec<DeclaredWitness> {
    let mut declared = Vec::new();
    for rule in rule_order {
        let mut texts = annotations
            .semantic_annotations
            .get(rule)
            .map(|entries| declared_witness_texts(entries))
            .unwrap_or_default();
        if let Some(branches) = annotations.branch_semantic_annotations.get(rule) {
            for entries in branches {
                texts.extend(declared_witness_texts(entries));
            }
        }
        for text in texts {
            declared.push(DeclaredWitness {
                rule: rule.clone(),
                text,
            });
        }
    }
    declared
}

/// `ENGINE-UNIVERSAL-SERVICES.148`: read each declared witness with the grammar's REAL parser. `parse_and_cover` is
/// that parser from the grammar's entry: whether it read the whole text, and the rules the parse committed (the
/// parser's own record, `parser_registry::parse_and_cover`). `None` means no such parser is registered, and the
/// declaration is then neither held nor named.
pub fn read_declared_witnesses(
    declared: &[DeclaredWitness],
    mut parse_and_cover: impl FnMut(&str) -> Option<(bool, HashSet<String>)>,
) -> DeclaredWitnessOutcome {
    let mut outcome = DeclaredWitnessOutcome {
        declared: declared.len(),
        ..Default::default()
    };
    for witness in declared {
        let Some((parsed, committed)) = parse_and_cover(&witness.text) else {
            continue;
        };
        if !parsed {
            outcome.refused.push(witness.clone());
        } else if !committed.contains(&witness.rule) {
            outcome.rule_not_committed.push(witness.clone());
        } else {
            outcome.held += 1;
            outcome.covered.extend(committed);
        }
    }
    outcome
}

/// SV-CORPUS-GRAD.13e.11 (b): the profiles a sample is REQUIRED to parse under.
///
/// A rule-level sample is required wherever its RULE is satisfiable; a branch-level sample only
/// where ITS BRANCH is. ⛔ That distinction is the whole design: measured on `systemverilog`, the
/// rule-level join reports 8 `verilog_2005` "failures" of which **0** are defects.
pub fn profiles_requiring_sample(
    site: &ProfileSampleSite,
    rule_satisfiable: &HashMap<String, Vec<String>>,
    branch_satisfiable: &HashMap<String, Vec<Vec<String>>>,
) -> Vec<String> {
    match site.branch {
        None => rule_satisfiable.get(&site.rule).cloned().unwrap_or_default(),
        Some(index) => branch_satisfiable
            .get(&site.rule)
            .and_then(|branches| branches.get(index))
            .cloned()
            .unwrap_or_default(),
    }
}

/// Extract each rule's `@profiles` set + the profile universe from the annotations (the same shape
/// the generator filters by, and `run_grammar_lint` computes inline). Shared by the profile-orphan
/// certificate checker (G.2.1b). A rule absent from the map is universal (present under all profiles).
pub fn extract_profile_context(
    annotations: &Annotations,
) -> (HashMap<String, Vec<String>>, Vec<String>) {
    let mut rule_profiles: HashMap<String, Vec<String>> = HashMap::new();
    let mut universe: std::collections::BTreeSet<String> = Default::default();
    for (rule, entries) in &annotations.semantic_annotations {
        for annotation in entries {
            if annotation.name().map(|n| n.trim().to_ascii_lowercase()).as_deref() != Some("profiles")
            {
                continue;
            }
            if let Some(list) = parse_semantic_string_list(annotation.ast().payload_text()) {
                let profs: Vec<String> = list
                    .into_iter()
                    .map(|v| v.trim().to_ascii_lowercase())
                    .filter(|v| !v.is_empty())
                    .collect();
                if !profs.is_empty() {
                    for p in &profs {
                        universe.insert(p.clone());
                    }
                    rule_profiles.insert(rule.clone(), profs);
                }
            }
        }
    }
    (rule_profiles, universe.into_iter().collect())
}

/// `ENGINE-UNIVERSAL-SERVICES.47` — [`extract_profile_context`] widened by the grammar's
/// `@default_profile`: the ONE context every cross-profile reader uses (the lint's orphan and
/// lookahead arms, `--report-sample-parity`, `--dump-rule-profiles`). A gated rule's `@profiles`
/// list names the profiles it is PRESENT in, never the one it is absent from, so a universe built
/// from the lists alone omits exactly the profile every parse runs under when none is requested —
/// regex's `pcre2` — and an arm evaluated over `{relaxed}` alone never tests the profile that
/// ships. ⛔ Call it on the UNFILTERED annotations: the load-time profile filter deletes the gated
/// rules together with their lists, and the orphan arm read that emptied context for a month
/// (`profile_orphans=0 (error; profiles=[])` on `grammars/regex.ebnf`, an unevaluated arm reading
/// as a clean grammar). A malformed `@default_profile` is the frontend's error to raise; here it is
/// simply not added.
pub fn extract_profile_context_with_default(
    annotations: &Annotations,
) -> (HashMap<String, Vec<String>>, Vec<String>) {
    let (declared, universe) = extract_profile_context(annotations);
    let mut set: std::collections::BTreeSet<String> = universe.into_iter().collect();
    if let Ok(Some(default_profile)) =
        crate::ast_pipeline::semantic_runtime::compile_default_profile(annotations)
    {
        set.insert(default_profile.trim().to_ascii_lowercase());
    }
    (declared, set.into_iter().collect())
}

/// ANNOTATION-COMPOSITION.2: detect @profiles ORPHANS — a rule PRESENT under a profile but NOT
/// satisfiable there (every production references a rule the profile filter removed → dangling).
/// A rule is reported under `profile` only if it IS satisfiable under some OTHER profile, so a
/// genuinely non-terminating rule (unsatisfiable everywhere) is NOT mis-reported here (that is
/// `detect_nonterminating_rules`' job) — this isolates the *profile-specific* breakage.
/// `rule_profiles`: rule -> its @profiles list (absent/empty = universal). `all_profiles`: the
/// profile universe (union of declared profiles). PURE; parser-agnostic.
pub fn detect_profile_orphans(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    all_profiles: &[String],
) -> Vec<WellformednessIssue> {
    // Rules actually defined in THIS grammar (a reference outside this set is external/include).
    let sat_by_profile = compute_sat_by_profile(grammar, rule_order, rule_profiles, all_profiles);

    let mut out = Vec::new();
    for profile in all_profiles {
        let sat = &sat_by_profile[profile];
        for rule in rule_order {
            if !grammar.contains_key(rule)
                || !rule_present_under_profile(rule, rule_profiles, profile)
                || sat.get(rule).copied().unwrap_or(false)
            {
                continue;
            }
            // Profile-specific orphan ONLY: satisfiable under some other profile (else it is
            // globally non-terminating, reported elsewhere).
            let satisfiable_elsewhere = all_profiles.iter().any(|q| {
                q != profile
                    && sat_by_profile
                        .get(q)
                        .and_then(|s| s.get(rule))
                        .copied()
                        .unwrap_or(false)
            });
            if satisfiable_elsewhere {
                // ANNOTATION-COMPOSITION.4: the DERIVED minimal fix = the profiles where the rule
                // IS satisfiable; tagging it with these makes the orphan disappear.
                let suggested_profiles: Vec<String> = all_profiles
                    .iter()
                    .filter(|q| {
                        sat_by_profile
                            .get(*q)
                            .and_then(|s| s.get(rule))
                            .copied()
                            .unwrap_or(false)
                    })
                    .cloned()
                    .collect();
                out.push(WellformednessIssue::ProfileOrphan {
                    rule: rule.clone(),
                    profile: profile.clone(),
                    suggested_profiles,
                });
            }
        }
    }
    out
}

/// `ENGINE-UNIVERSAL-SERVICES.46` (b) — every LOOKAHEAD whose subject `@profiles` gates out of a
/// profile the REFERRING rule is still live in.
///
/// ⛔ **WHY THIS ARM EXISTS AND WHY NOTHING ELSE FINDS IT.** A `@profiles` gate does not delete a
/// rule; it makes the rule's parse method return `Backtrack` unconditionally. A negative lookahead
/// fails only when its body MATCHED. Compose them and `!X` succeeds **vacuously** the moment `X` is
/// gated away — so the *narrower* profile accepts strings the wider one rejects, silently, in the
/// ACCEPTING direction. Measured on the shipped engine (`.46` slice 1, 8/8 through
/// `compile_and_parse`), and `--lint-grammar` on the reproducing grammar reported EVERY counter at
/// zero — `profile_orphans=0`, `unreachable_rules=0`, `ordered_choice_shadowing=0` — because no
/// existing arm models a *constraint* whose subject was gated away. They all ask whether a rule can
/// still be DERIVED; a lookahead derives nothing.
///
/// **WHAT IS REPORTED.** One issue per `(rule, node_path, target, profile)` where the referring
/// `rule` is present under `profile`, the lookahead's body directly references `target`, `target` is
/// defined in this grammar, and `target`'s `@profiles` list excludes `profile`. The NEGATIVE
/// polarity is the ERROR class (the soundness inversion); the POSITIVE polarity is reported as a
/// NOTE and never gates — `&X` on a gated `X` always fails, which makes the profile NARROWER, i.e.
/// monotonic. Both are counted so the population is sized on both sides.
///
/// ⚠️ **Bound: DIRECT references only** — see [`WellformednessIssue::ProfileGatedLookahead`] for why
/// the one-hop case is `ProfileOrphan`'s and `NonTerminating`'s, not this arm's.
///
/// PURE and parser-agnostic; deterministic (iterates `rule_order`, then structural node order, then
/// `target` sorted, then `all_profiles` in the caller's order).
/// The synthetic profile standing for **a requested profile the grammar never declared**.
///
/// `set_grammar_profile` accepts an undeclared spelling and passes it through un-coerced — the book
/// states this as designed behaviour — so there is always a reachable runtime profile under which
/// EVERY `@profiles`-gated rule is absent and every ungated rule is live. No enumeration of declared
/// profiles contains it, which is why it is added explicitly rather than assumed away. The name is
/// deliberately unspellable in a grammar: `@profiles` payload entries are trimmed and lower-cased,
/// and this contains characters no identifier survives.
pub const UNDECLARED_PROFILE_SENTINEL: &str = "<pgen:undeclared-profile>";

/// `ENGINE-UNIVERSAL-SERVICES.46` (c) — the profiles under which `node` is **UNSATISFIABLE**, i.e.
/// the profiles in which a negative lookahead over `node` is VACUOUS.
///
/// ⭐⭐⭐ **THIS, NOT "the body reaches a gated rule", IS THE DEFECT CONDITION — AND THE DIFFERENCE
/// IS LOAD-BEARING.** A `@profiles` gate is used two ways in real grammars:
///
/// * **NARROWING** — a rule exists in the wide dialect and not the narrow one, with nothing taking
///   its place. Gate it out and `!X` has nothing to match, so the guard is DELETED and the narrow
///   profile accepts strings the wide one rejects. That is the soundness inversion.
/// * **SELECTION** — sibling rules, one per dialect, behind a dispatcher.
///   `grammars/systemverilog.ebnf` does exactly this:
///   `reserved_non_keyword_identifier := reserved_non_keyword_identifier_sv | reserved_non_keyword_identifier_v2005`,
///   the two alternatives gated to `["sv_2017","sv_2023"]` and `["verilog_2005"]`. Under any profile
///   ONE of them is live, so `!reserved_non_keyword_identifier` is never vacuous — it is *switched*,
///   which is the whole point of the construct.
///
/// ⛔ A repair keyed on "reaches a gated rule" cannot tell those apart, and applying it to the
/// SELECTION case is actively WRONG: it would make the guard see BOTH dialects' keyword lists at
/// once, so `class` — a legal `verilog_2005` identifier — would stop parsing as an identifier under
/// `verilog_2005`. A regression in the REJECTING direction, introduced by a fix for one in the
/// accepting direction. Satisfiability separates them exactly: SELECTION stays satisfiable,
/// NARROWING does not.
///
/// The returned list is sorted and may contain [`UNDECLARED_PROFILE_SENTINEL`].
pub fn profiles_making_node_unsatisfiable(
    node: &ASTNode,
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    declared_profiles: &[String],
) -> Vec<String> {
    let mut universe: Vec<String> = declared_profiles.to_vec();
    universe.push(UNDECLARED_PROFILE_SENTINEL.to_string());
    universe.sort();
    universe.dedup();
    let sat_by_profile = compute_sat_by_profile(grammar, rule_order, rule_profiles, &universe);
    let defined: HashSet<String> = grammar.keys().cloned().collect();
    let mut out: Vec<String> = universe
        .into_iter()
        .filter(|profile| {
            let sat = match sat_by_profile.get(profile) {
                Some(s) => s,
                None => return false,
            };
            !node_satisfiable(node, sat, rule_profiles, &defined, profile)
        })
        .collect();
    out.sort();
    out
}

/// The `@profiles`-gated rules TRANSITIVELY reachable from `node`, over `grammar`. Deterministic
/// (sorted, deduplicated). The engine mirror is `AstBasedGenerator::gated_rules_reachable_from`,
/// which decides where the runtime bypass is emitted — the two must answer the same question, or
/// the lint would name sites the engine does not repair (or, worse, stay silent about ones it does).
fn gated_rules_reachable_from(
    node: &ASTNode,
    grammar: &HashMap<String, ASTNode>,
    rule_profiles: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut direct: HashSet<String> = HashSet::new();
    collect_node_rule_refs(node, &mut direct);
    if direct.is_empty() {
        return Vec::new();
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut frontier: Vec<String> = direct.into_iter().collect();
    frontier.sort();
    let mut gated: Vec<String> = Vec::new();
    while let Some(rule) = frontier.pop() {
        if !seen.insert(rule.clone()) {
            continue;
        }
        // Only a rule DEFINED here can be gated; an external/include reference is not ours to judge,
        // and an undefined one is already `detect_undefined_references`' finding.
        if !grammar.contains_key(&rule) {
            continue;
        }
        if rule_profiles.get(&rule).is_some_and(|p| !p.is_empty()) {
            gated.push(rule.clone());
        }
        if let Some(body) = grammar.get(&rule) {
            let mut next: HashSet<String> = HashSet::new();
            collect_node_rule_refs(body, &mut next);
            let mut next: Vec<String> = next.into_iter().filter(|r| !seen.contains(r)).collect();
            next.sort();
            frontier.extend(next);
        }
    }
    gated.sort();
    gated.dedup();
    gated
}

pub fn detect_profile_gated_lookaheads(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    all_profiles: &[String],
) -> Vec<WellformednessIssue> {
    let mut out = Vec::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else { continue };
        collect_profile_gated_lookaheads(
            rule,
            body,
            "root",
            grammar,
            rule_order,
            rule_profiles,
            all_profiles,
            &mut out,
        );
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn collect_profile_gated_lookaheads(
    rule: &str,
    node: &ASTNode,
    path: &str,
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    rule_profiles: &HashMap<String, Vec<String>>,
    all_profiles: &[String],
    out: &mut Vec<WellformednessIssue>,
) {
    match node {
        ASTNode::Or { alternatives } => {
            for (i, a) in alternatives.iter().enumerate() {
                collect_profile_gated_lookaheads(
                    rule,
                    a,
                    &format!("{path}/o{i}"),
                    grammar,
                    rule_order,
                    rule_profiles,
                    all_profiles,
                    out,
                );
            }
        }
        ASTNode::Sequence { elements } => {
            for (i, e) in elements.iter().enumerate() {
                collect_profile_gated_lookaheads(
                    rule,
                    e,
                    &format!("{path}/s{i}"),
                    grammar,
                    rule_order,
                    rule_profiles,
                    all_profiles,
                    out,
                );
            }
        }
        ASTNode::Quantified { element, .. } => collect_profile_gated_lookaheads(
            rule,
            element,
            &format!("{path}/q"),
            grammar,
            rule_order,
            rule_profiles,
            all_profiles,
            out,
        ),
        ASTNode::Lookahead { element, positive } => {
            // Every `@profiles`-gated rule the lookahead body can reach, TRANSITIVELY. Sorted so
            // the report is stable.
            //
            // ⛔⛔ TRANSITIVE, AND THE DIRECT-ONLY VERSION WAS MEASURED WRONG. `.46` slice 2 shipped
            // this arm direct-only and argued the one-hop case belonged to `ProfileOrphan`. The
            // repair's own regeneration refuted it: `grammars/regex.ebnf` has NINE sites of the
            // shape `class_item_visible = !invalid_class_range …`, where `invalid_class_range` is
            // UNGATED and the `["relaxed"]`-gated rules sit one or more hops beneath it. Under
            // `pcre2` — regex's own `@default_profile`, the profile every unqualified parse uses —
            // those are exactly the vacuous-`!X` defect, and this arm reported regex CLEAN. Nor did
            // `ProfileOrphan` cover them: it is skipped entirely below two profiles, and regex's
            // universe measures one (`ENGINE-UNIVERSAL-SERVICES.47`).
            //
            // ⚠️ THE TWO POLARITIES ASK DIFFERENT QUESTIONS.
            // NEGATIVE: "could this guard become vacuous?" — the runtime bypass is dynamically
            //   scoped, so every rule entered beneath the lookahead is in play ⇒ TRANSITIVE, and it
            //   is exactly the set the engine bypasses.
            // POSITIVE: "is this path dead under the gating profile?" — a path dies only when a
            //   REQUIRED element is gated away, which a transitive reach does not establish (the
            //   reachable gated rule may sit behind an alternation or a `?`). Transitive here
            //   measured 586 SystemVerilog notes against 6 negatives, i.e. noise that would bury the
            //   arm's actual content ⇒ DIRECT references only. ⛔ Even direct over-approximates
            //   (`&( a | gated_b )` is not dead), which is one reason this polarity never gates.
            // NEGATIVE: "is this guard VACUOUS under some profile?" — which is true exactly when the
            //   lookahead BODY is UNSATISFIABLE there, not merely when it can reach a gated rule.
            //   The difference is the SELECTION-vs-NARROWING distinction documented on
            //   `profiles_making_node_unsatisfiable`; keying on reachability flags SystemVerilog's
            //   dialect-switching keyword guard, which is correct code.
            // POSITIVE: "is this path dead under the gating profile?" — reported from DIRECT gated
            //   references only. ⛔ Even that over-approximates (`&( a | gated_b )` is not dead),
            //   which is one reason this polarity never gates and is worded as a note.
            if *positive {
                let mut refs: HashSet<String> = HashSet::new();
                collect_node_rule_refs(element, &mut refs);
                let mut refs: Vec<String> = refs
                    .into_iter()
                    .filter(|r| {
                        grammar.contains_key(r)
                            && rule_profiles.get(r).is_some_and(|p| !p.is_empty())
                    })
                    .collect();
                refs.sort();
                for target in refs {
                    let Some(target_profiles) = rule_profiles.get(&target) else {
                        continue;
                    };
                    for profile in all_profiles {
                        if !rule_present_under_profile(rule, rule_profiles, profile)
                            || rule_present_under_profile(&target, rule_profiles, profile)
                        {
                            continue;
                        }
                        out.push(WellformednessIssue::ProfileGatedLookahead {
                            rule: rule.to_string(),
                            node_path: path.to_string(),
                            target: target.clone(),
                            profile: profile.clone(),
                            positive: true,
                            target_profiles: target_profiles.clone(),
                        });
                    }
                }
            } else {
                let vacuous = profiles_making_node_unsatisfiable(
                    element,
                    grammar,
                    rule_order,
                    rule_profiles,
                    all_profiles,
                );
                // The gated rules the body reaches, named in the message so the reader is not sent
                // hunting for which one went away.
                let reached = gated_rules_reachable_from(element, grammar, rule_profiles);
                // ⛔ `ENGINE-UNIVERSAL-SERVICES.46` (d): this was `Vec::new()`, so EVERY negative
                // note rendered `(declared: [])` — telling a reader auditing "which profiles is
                // this gated out of?" that the guarded rules are declared under NO profile. False
                // for all seven live SystemVerilog notes (`scope_resolution` is declared under
                // `["sv_2017","sv_2023"]`), and false in the direction that defeats the audit. The
                // detector's own unit test has asserted the populated value since `.46` (b); (c)
                // left it RED and nothing in any gate runs it.
                // The value is the UNION over the guarded rules — the only honest single answer
                // when `target` names more than one, which the SELECTION site does.
                let mut declared_union: Vec<String> = reached
                    .iter()
                    .filter_map(|r| rule_profiles.get(r))
                    .flatten()
                    .cloned()
                    .collect();
                declared_union.sort();
                declared_union.dedup();
                for profile in vacuous {
                    // Only profiles in which the REFERRING rule still runs can exhibit the vacuity.
                    // The undeclared-profile sentinel keeps every UNGATED rule live by construction.
                    if !rule_present_under_profile(rule, rule_profiles, &profile) {
                        continue;
                    }
                    out.push(WellformednessIssue::ProfileGatedLookahead {
                        rule: rule.to_string(),
                        node_path: path.to_string(),
                        target: reached.join(", "),
                        profile: profile.clone(),
                        positive: false,
                        target_profiles: declared_union.clone(),
                    });
                }
            }
            // A lookahead can nest another lookahead; keep walking.
            collect_profile_gated_lookaheads(
                rule,
                element,
                &format!("{path}/l"),
                grammar,
                rule_order,
                rule_profiles,
                all_profiles,
                out,
            );
        }
        ASTNode::Atom { value } => {
            if let ASTValue::Node(inner) = value {
                collect_profile_gated_lookaheads(
                    rule,
                    inner,
                    &format!("{path}/a"),
                    grammar,
                    rule_order,
                    rule_profiles,
                    all_profiles,
                    out,
                );
            }
        }
    }
}

/// The fact-query primitives whose FIRST argument is a fact-KIND and which read the store that
/// `@emit_fact` populates (`semantic_runtime.rs`: each does `self.fact_index...(args[0])`). A kind
/// consulted via any of these but emitted by nothing can never be established.
const FACT_QUERY_PRIMITIVES: [&str; 9] = [
    "has_fact",
    "lacks_fact",
    "fact_attribute_equals",
    "latest_fact_attribute_equals",
    "fact_count_at_least",
    FACT_NUMBER_AT_LEAST,
    FACT_NUMBER_FROM_HERE_AT_LEAST,
    NAME_STANDS_AT_ANOTHER_NUMBER,
    NEXT_NUMBER_BEARS_ANOTHER_NAME,
];

/// A literal (statically-known) fact-kind value, or `None` for a dynamic/arg-ref value (which we
/// conservatively skip — under-report, never false-accuse).
fn literal_fact_kind(value: &PredicateValue) -> Option<String> {
    match value {
        PredicateValue::StringLit(s) | PredicateValue::IdentLit(s) | PredicateValue::TruthLit { word: s, .. } => {
            Some(s.clone())
        }
        _ => None,
    }
}

fn collect_consulted_kinds_in_call(call: &PrimitiveCall, out: &mut Vec<(String, String)>) {
    if FACT_QUERY_PRIMITIVES.contains(&call.name.as_str()) {
        if let Some(kind) = call.args.first().and_then(literal_fact_kind) {
            out.push((kind, call.name.clone()));
        }
    }
    // The kind that is numbered and the kind of its regions are consulted too.
    if matches!(call.name.as_str(), FACT_NUMBER_AT_LEAST | NAME_STANDS_AT_ANOTHER_NUMBER | NEXT_NUMBER_BEARS_ANOTHER_NAME) {
        for kind in call.args.iter().skip(2).filter_map(literal_fact_kind) {
            out.push((kind, call.name.clone()));
        }
    }
}

fn collect_consulted_kinds_in_value(value: &PredicateValue, out: &mut Vec<(String, String)>) {
    match value {
        PredicateValue::AttributeOf { call, .. } => collect_consulted_kinds_in_call(call, out),
        PredicateValue::Loosely { value, .. } => collect_consulted_kinds_in_value(value, out),
        _ => {}
    }
}

/// Walk a parsed predicate expression collecting `(kind, primitive)` for every literal fact-kind
/// consulted by a fact-query primitive anywhere in the boolean/comparison tree.
fn collect_consulted_kinds(expr: &PredicateExpr, out: &mut Vec<(String, String)>) {
    match expr {
        PredicateExpr::Call(call) => collect_consulted_kinds_in_call(call, out),
        PredicateExpr::Not(inner) => collect_consulted_kinds(inner, out),
        PredicateExpr::And(a, b) | PredicateExpr::Or(a, b) => {
            collect_consulted_kinds(a, out);
            collect_consulted_kinds(b, out);
        }
        PredicateExpr::Compare { lhs, op: _, rhs } => {
            collect_consulted_kinds_in_value(lhs, out);
            collect_consulted_kinds_in_value(rhs, out);
        }
        PredicateExpr::In { lhs, set } => {
            collect_consulted_kinds_in_value(lhs, out);
            for v in set {
                collect_consulted_kinds_in_value(v, out);
            }
        }
        PredicateExpr::InWords { lhs, .. } => collect_consulted_kinds_in_value(lhs, out),
    }
}

/// Extract `(kind, primitive)` consulted by a single `@predicate` spec — handling BOTH the inline
/// expression form (`@predicate: has_fact(type_name, $1)`, where the whole expression text is in
/// `spec.name`) AND the structured form (`@predicate: {name: has_fact, args: [type_name, $1]}`).
fn consulted_kinds_in_predicate(spec_name: &str, args: &[super::UnifiedSemanticValue]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    // Inline expression form: the text parses into a PredicateExpr tree.
    if let Ok(expr) = parse_predicate_expression(spec_name) {
        collect_consulted_kinds(&expr, &mut out);
    }
    // Structured form: the directive IS a bare fact-query primitive named in `spec_name` with the
    // kind in args[0]. (Covers payloads where the expression isn't a parseable inline string.)
    if FACT_QUERY_PRIMITIVES.contains(&spec_name) {
        let kind_of = |argument: &super::UnifiedSemanticValue| match argument {
            super::UnifiedSemanticValue::String(s) | super::UnifiedSemanticValue::Identifier(s) => {
                Some(s.clone())
            }
            _ => None,
        };
        if let Some(kind) = args.first().and_then(kind_of) {
            out.push((kind, spec_name.to_string()));
        }
        // ENGINE-UNIVERSAL-SERVICES.135: the number questions read a second kind, the markers of the regions that
        // restart the numbering. A region kind nothing emits (a misspelt one) would turn the number into a plain count.
        if matches!(spec_name, FACT_NUMBER_AT_LEAST | FACT_NUMBER_FROM_HERE_AT_LEAST) {
            if let Some(region_kind) = args.get(2).and_then(kind_of) {
                out.push((region_kind, spec_name.to_string()));
            }
        }
        if matches!(spec_name, NAME_STANDS_AT_ANOTHER_NUMBER | NEXT_NUMBER_BEARS_ANOTHER_NAME) {
            for kind in args.iter().skip(2).filter_map(kind_of) {
                out.push((kind, spec_name.to_string()));
            }
        }
    }
    out
}

/// GRAMMAR-WELLFORMED.F1 — data-dependent BINDING-BEFORE-USE (Jim/Mandelbaum/Walker, POPL 2010),
/// sound decidable core. A `@predicate` may only consult a fact-KIND that some `@emit_fact` can
/// establish. `has_fact`/`lacks_fact`/`fact_attribute_equals`/`fact_count_at_least` all query the
/// exact store `@emit_fact` populates (`fact_index`), so a consulted kind that NOTHING emits can
/// never be true — the predicate is degenerate and the rule effectively dead.
///
/// SOUNDNESS: the emitted-kind set is COMPLETE — every `@emit_fact` carries a literal `kind`
/// (`parse_emit_fact` requires a non-empty scalar) and `fact_index` is populated only from emitted
/// facts. We enumerate emit_facts across ALL annotation surfaces (rule-level, per-branch, and
/// mid-sequence) so no emitter is missed. On the CONSULTED side we only flag LITERAL kinds; a
/// dynamic/arg-ref kind is skipped (under-report, never false-accuse). PURE; parser-agnostic.
/// Collect every fact-KIND emitted by an `@emit_fact` across ALL annotation surfaces (rule-level,
/// per-branch, mid-sequence). The COMPLETE emitter enumeration — the soundness basis for F1
/// (`detect_unbound_fact_kinds`) and the G.2.1 unbound-fact certificate checker. Every `@emit_fact`
/// carries a literal `kind` (`parse_emit_fact` requires a non-empty scalar).
pub fn collect_emitted_fact_kinds(annotations: &Annotations) -> HashSet<String> {
    let mut emitted: HashSet<String> = HashSet::new();
    let mut visit = |ann: &SemanticAnnotation| {
        if let Ok(Some(SemanticRuntimeDirective::EmitFact(spec))) =
            parse_semantic_runtime_directive(ann)
        {
            emitted.insert(spec.kind);
        }
    };
    for anns in annotations.semantic_annotations.values() {
        for ann in anns {
            visit(ann);
        }
    }
    for branches in annotations.branch_semantic_annotations.values() {
        for branch in branches {
            for ann in branch {
                visit(ann);
            }
        }
    }
    for branches in annotations.branch_mid_sequence_semantic_annotations.values() {
        for branch in branches {
            for mid in branch {
                visit(&mid.annotation);
            }
        }
    }
    emitted
}

pub fn detect_unbound_fact_kinds(annotations: &Annotations) -> Vec<WellformednessIssue> {
    let emitted = collect_emitted_fact_kinds(annotations);
    // (rule, kind, primitive) consulted via a fact-query primitive.
    let mut consulted: Vec<(String, String, String)> = Vec::new();
    let mut visit = |rule: &str, ann: &SemanticAnnotation| {
        if let Ok(Some(SemanticRuntimeDirective::Predicate(spec))) =
            parse_semantic_runtime_directive(ann)
        {
            for (kind, primitive) in consulted_kinds_in_predicate(&spec.name, &spec.args) {
                consulted.push((rule.to_string(), kind, primitive));
            }
        }
    };
    for (rule, anns) in &annotations.semantic_annotations {
        for ann in anns {
            visit(rule, ann);
        }
    }
    for (rule, branches) in &annotations.branch_semantic_annotations {
        for branch in branches {
            for ann in branch {
                visit(rule, ann);
            }
        }
    }
    for (rule, branches) in &annotations.branch_mid_sequence_semantic_annotations {
        for branch in branches {
            for mid in branch {
                visit(rule, &mid.annotation);
            }
        }
    }

    // Deterministic order: sort the findings (HashMap iteration order is non-deterministic).
    let mut out: Vec<WellformednessIssue> = consulted
        .into_iter()
        .filter(|(_, kind, _)| !emitted.contains(kind))
        .map(|(rule, kind, primitive)| WellformednessIssue::UnboundFactKind { rule, kind, primitive })
        .collect();
    out.sort_by(|a, b| match (a, b) {
        (
            WellformednessIssue::UnboundFactKind { rule: r1, kind: k1, primitive: p1 },
            WellformednessIssue::UnboundFactKind { rule: r2, kind: k2, primitive: p2 },
        ) => (r1, k1, p1).cmp(&(r2, k2, p2)),
        _ => std::cmp::Ordering::Equal,
    });
    out.dedup();
    out
}

/// Rules referenced at the LEFT EDGE of `node` — i.e. reachable before any input is
/// necessarily consumed. A `Sequence` extends past a leading element only while that
/// element is nullable; a quantifier/lookahead exposes its element at the left edge.
fn leftmost_refs(node: &ASTNode, nullable: &HashMap<String, bool>, out: &mut HashSet<String>) {
    match node {
        ASTNode::Or { alternatives } => {
            for a in alternatives {
                leftmost_refs(a, nullable, out);
            }
        }
        ASTNode::Sequence { elements } => {
            for e in elements {
                leftmost_refs(e, nullable, out);
                if !node_nullable(e, nullable) {
                    break; // this element must consume → later elements are not left-edge
                }
            }
        }
        ASTNode::Quantified { element, .. } => leftmost_refs(element, nullable, out),
        ASTNode::Lookahead { element, .. } => leftmost_refs(element, nullable, out),
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => leftmost_refs(inner, nullable, out),
            ASTValue::Token(parts) => {
                if let Some(rule) = referenced_rule(parts) {
                    out.insert(rule.to_string());
                }
            }
        },
    }
}

/// Detect every left-recursive rule in the grammar (direct or indirect). PURE analysis.
/// Returns one `LeftRecursive` issue per offending rule (deterministic order via
/// `rule_order`), each with a concrete recursion cycle for the diagnostic.
pub fn detect_left_recursion(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let nullable = compute_nullable(grammar, rule_order);

    // Left-edge call graph: rule -> rules it can reach at the left edge.
    let mut left_edge: HashMap<String, HashSet<String>> = HashMap::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else { continue };
        let mut refs = HashSet::new();
        leftmost_refs(body, &nullable, &mut refs);
        // Keep only references to defined rules.
        refs.retain(|r| grammar.contains_key(r));
        left_edge.insert(rule.clone(), refs);
    }

    let mut issues = Vec::new();
    for start in rule_order {
        if !grammar.contains_key(start.as_str()) {
            continue;
        }
        // DFS from `start`; report if we return to `start` along left edges.
        if let Some(cycle) = find_left_cycle(start, &left_edge) {
            issues.push(WellformednessIssue::LeftRecursive {
                rule: start.clone(),
                cycle,
            });
        }
    }
    issues
}

/// GRAMMAR-WELLFORMED.A2.6 — the left-recursion verdict, DERIVED from what the elimination pass
/// actually did rather than from a belief about what it can do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftRecursionReport {
    /// Did the LR-elimination pass run on the grammar being linted? When false, no handling claim
    /// is made in either direction and every cycle stays a structural [`WellformednessIssue::LeftRecursive`].
    pub elimination_ran: bool,
    /// Base rules the DIRECT pass actually rewrote (from its own outcome record), in pass order.
    pub eliminated_rules: Vec<String>,
    /// `ENGINE-UNIVERSAL-SERVICES.27` — base rules the INDIRECT pass absorbed a chain at.
    /// ⛔ DISJOINT from [`Self::eliminated_rules`] by construction (the direct planner matches a
    /// one-hop wrapper, the indirect one a multi-hop route, and the indirect pass runs on what the
    /// direct pass left behind) — which is exactly why omitting it UNDER-REPORTED elimination
    /// rather than double-counting it. Measured 2026-08-16: `grammars/ebnf.ebnf` linted
    /// `left_recursion_eliminated=0` while `generated/ebnf.rs` declared **6** `_lr_*` rule names,
    /// because its single elimination is purely indirect. Of the eleven grammars with a generated
    /// parser, `ebnf` is the only one where that reads as *"nothing was eliminated"* — SystemVerilog
    /// also has indirect eliminations (3) but a non-zero direct count (2) masked the omission.
    pub indirect_eliminated_rules: Vec<String>,
    /// Cycles still present in the linted grammar. When `elimination_ran`, each is a
    /// [`WellformednessIssue::LeftRecursionUnhandled`] warning: the pass declined it and only the
    /// runtime guard — which rejects rather than handles — remains.
    pub surviving: Vec<WellformednessIssue>,
}

/// Classify a grammar's left recursion against the elimination pass's OUTCOME.
///
/// ⛔ WHY THE OUTCOME AND NOT THE PLANNER. The obvious derivation — "ask
/// `detect_left_recursive_chain_plan` whether it covers this rule" — is both weaker and wrong here:
/// the lint sees the grammar AFTER the pass, where a rewritten base rule no longer holds the wrapper
/// alternatives the planner matches, so that call returns `None` for every rule including the ones
/// it just eliminated. The pass has already run; its RESULT is the ground truth, and survival in the
/// post-pass grammar is itself the verdict. If the eliminator ever regresses, the rule it used to fix
/// reappears in `surviving` and the message flips with no second opinion to keep in sync.
///
/// ⭐ A rule may legitimately appear in BOTH lists: the pass can eliminate one shape on a rule while
/// a different cycle through that same rule survives.
pub fn classify_left_recursion(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    elimination_ran: bool,
    eliminated_rules: &[String],
    indirect_eliminated_rules: &[String],
) -> LeftRecursionReport {
    let surviving = detect_left_recursion(grammar, rule_order)
        .into_iter()
        .map(|issue| match issue {
            WellformednessIssue::LeftRecursive { rule, cycle } if elimination_ran => {
                WellformednessIssue::LeftRecursionUnhandled { rule, cycle }
            }
            other => other,
        })
        .collect();
    LeftRecursionReport {
        elimination_ran,
        eliminated_rules: eliminated_rules.to_vec(),
        indirect_eliminated_rules: indirect_eliminated_rules.to_vec(),
        surviving,
    }
}

/// DFS that returns a cycle path `start -> … -> start` if `start` is left-recursive.
fn find_left_cycle(start: &str, left_edge: &HashMap<String, HashSet<String>>) -> Option<Vec<String>> {
    let mut stack: Vec<String> = vec![start.to_string()];
    let mut visited: HashSet<String> = HashSet::new();
    if dfs(start, start, left_edge, &mut stack, &mut visited) {
        Some(stack)
    } else {
        None
    }
}

fn dfs(
    start: &str,
    current: &str,
    left_edge: &HashMap<String, HashSet<String>>,
    stack: &mut Vec<String>,
    visited: &mut HashSet<String>,
) -> bool {
    let Some(next_set) = left_edge.get(current) else {
        return false;
    };
    // Deterministic neighbour order.
    let mut neighbours: Vec<&String> = next_set.iter().collect();
    neighbours.sort();
    for next in neighbours {
        if next == start {
            stack.push(start.to_string());
            return true; // closed the cycle back to start
        }
        if visited.insert(next.clone()) {
            stack.push(next.clone());
            if dfs(start, next, left_edge, stack, visited) {
                return true;
            }
            stack.pop();
        }
    }
    false
}

// ---------------------------------------------------------------------------
// PARSE-SOTA.9 / adoption A2 (⭐): static ordered-choice SHADOWING lint.
//
// In an ordered choice `a / b`, a later alternative can be UNREACHABLE (dead). A general
// subsumption check risks false positives, so this lint is deliberately SOUND-ONLY — it flags
// just the two unambiguous structural cases:
//   (1) a DUPLICATE alternative (an exact structural copy of an earlier one), and
//   (2) an earlier alternative that is a FIXED-TERMINAL prefix of a later one
//       (`a` before `a b` → `a b` is dead, because PEG commits to `a`).
// Both are HARD-gated (every authored grammar is at 0). A THIRD form once lived here — an earlier
// alternative that always-succeeds — but it was RETIRED at A2.2 as UNSOUND for PGEN's backtracking /
// longest-match engine (it declared proven-LIVE branches dead;
// [[project_earlier_always_matches_unsound_backtracking]]). The always-succeeds observation survives
// only as the NON-VERDICT `WellformednessIssue::AlwaysSucceedsAlternative` note
// (`detect_always_succeeds_alternatives`), which makes no reachability claim. Pure analysis.
// ---------------------------------------------------------------------------

/// An ordered-choice alternative shadowed (made unreachable) by an earlier one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowingIssue {
    pub rule: String,
    pub node_path: String,
    /// Index of the unreachable alternative.
    pub shadowed_index: usize,
    /// Index of the earlier alternative that shadows it.
    pub by_index: usize,
    pub reason: ShadowingReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShadowingReason {
    /// Exact structural duplicate of the earlier alternative AND the rule's selection semantics
    /// guarantee the earlier twin beats it (GRAMMAR-WELLFORMED.A2.4): `@branch_policy: ordered`
    /// (first-success commit), or a tournament policy where the earlier twin's effective
    /// `@priority` wins outright, or ties break its way (`left`, the default) — with no
    /// branch-phase `@predicate` able to block the earlier twin and no `@deterministic_group`
    /// partition rotation able to reorder the tournament.
    DuplicateAlternative,
    /// Exact structural duplicate of the earlier alternative under `@associativity: nonassoc`
    /// with equal effective priorities (GRAMMAR-WELLFORMED.A2.4): the twins ALWAYS tie, the
    /// engine's `nonassoc_tie` fails the WHOLE choice whenever they match, so NEITHER twin can
    /// ever be selected. The unreachability claim for the later twin holds, but the remedy
    /// differs — removing just one duplicate would CHANGE acceptance (the survivor then wins),
    /// so the message says restructure deliberately, not merge-or-remove.
    DuplicateAlternativeNonassocTie,
    /// The earlier alternative is a fixed-terminal prefix of this one AND the owning rule's
    /// effective `@branch_policy` is `ordered` (first-success commit) with no branch-phase
    /// `@predicate` able to block the earlier alternative — the ONLY selection semantics under
    /// which the classical PEG prefix-shadowing argument holds (GRAMMAR-WELLFORMED.A2.3).
    FixedTerminalPrefix,
    // NOTE (GRAMMAR-WELLFORMED.A2.2): a former `EarlierAlwaysMatches` reason was RETIRED here.
    // "an earlier alternative always-succeeds ⇒ later alternatives are unreachable" holds only under
    // PEG-commit; PGEN backtracks / longest-matches, so it declared PROVEN-LIVE branches dead (a false
    // positive — [[project_earlier_always_matches_unsound_backtracking]]). The sound observation lives
    // on as the non-verdict `WellformednessIssue::AlwaysSucceedsAlternative` note, which makes no
    // reachability claim.
    // NOTE (GRAMMAR-WELLFORMED.A2.3): `FixedTerminalPrefix` was made POLICY-CONDITIONAL here. Under
    // the DEFAULT `longest_match` policy (and `priority_first`) the engine runs the FULL tournament
    // and a longer/higher-priority LATER alternative wins — live-proven by PARSE-HARNESS.8 (the
    // engine's own `🏁 selected branch 2/2 (branch_policy=longest_match)` trace on `a | ab` over
    // "ab", the very branch the old unconditional verdict branded dead). The verdict now fires ONLY
    // where its premise holds: `@branch_policy: ordered`, no branch-phase predicates.
}

// NOTE (GRAMMAR-WELLFORMED.A2.2): the former `ShadowingReason::is_hard_gate()` was removed. Every
// surviving shadowing reason (exact-duplicate + fixed-terminal-prefix) is a SOUND, hard-gated
// unreachability verdict, so the warning/hard split it encoded is vacuous — the only non-gated
// observation (always-succeeds) is no longer a `ShadowingReason` (it is the non-verdict
// `WellformednessIssue::AlwaysSucceedsAlternative` note). Every `ShadowingIssue` now gates.

impl ShadowingIssue {
    pub fn message(&self) -> String {
        match self.reason {
            // A2.3: each reason states ITS OWN (true) selection-semantics premise — the old shared
            // "(PEG commits to the earlier alternative)" trailer asserted a commit semantics PGEN's
            // default longest_match tournament does not have.
            ShadowingReason::DuplicateAlternative => format!(
                "grammar shadowing: in rule '{}' (ordered choice at {}), alternative #{} is unreachable — it is an exact structural duplicate of alternative #{}; merge or remove the duplicate",
                self.rule, self.node_path, self.shadowed_index, self.by_index
            ),
            ShadowingReason::DuplicateAlternativeNonassocTie => format!(
                "grammar shadowing: in rule '{}' (ordered choice at {}), alternatives #{} and #{} are exact structural duplicates under @associativity: nonassoc — they always tie, the tie fails the whole choice, and NEITHER can ever be selected; note that removing just one duplicate would CHANGE acceptance (the survivor then wins the choice), so restructure the alternatives deliberately",
                self.rule, self.node_path, self.by_index, self.shadowed_index
            ),
            ShadowingReason::FixedTerminalPrefix => format!(
                "grammar shadowing: in rule '{}' (ordered choice at {}), alternative #{} is unreachable — alternative #{} is a fixed-terminal prefix of it and the rule's effective @branch_policy is 'ordered' (the choice commits to the first successful alternative, and whenever #{} could match, #{} succeeds first); reorder (specific before general) or merge",
                self.rule,
                self.node_path,
                self.shadowed_index,
                self.by_index,
                self.shadowed_index,
                self.by_index
            ),
        }
    }
}

/// If `node` is composed ENTIRELY of fixed terminals (a terminal atom, or a sequence of
/// fixed-terminal pieces), return that ordered list of lexemes; else None (a rule
/// reference, alternation, quantifier, lookahead, or any non-fixed structure → not a
/// guaranteed fixed match, so unsound to treat as a prefix).
fn fixed_terminal_seq(node: &ASTNode) -> Option<Vec<String>> {
    match node {
        ASTNode::Atom { value } => match value {
            ASTValue::Token(parts) => {
                if referenced_rule(parts).is_some() {
                    None // a rule reference can fail → not a guaranteed fixed match
                } else if let (Some(TokenValue::String(_)), Some(TokenValue::String(v))) =
                    (parts.first(), parts.get(1))
                {
                    Some(vec![v.clone()])
                } else {
                    None
                }
            }
            ASTValue::Node(inner) => fixed_terminal_seq(inner),
        },
        ASTNode::Sequence { elements } => {
            let mut seq = Vec::new();
            for e in elements {
                seq.extend(fixed_terminal_seq(e)?); // any non-fixed element → not fixed
            }
            Some(seq)
        }
        _ => None,
    }
}

/// The leading fixed-terminal lexemes of `node` (a possibly-empty prefix). Used to test
/// whether an earlier fixed sequence prefixes a later alternative.
fn leading_fixed_terminals(node: &ASTNode) -> Vec<String> {
    match node {
        ASTNode::Sequence { elements } => {
            let mut seq = Vec::new();
            for e in elements {
                match fixed_terminal_seq(e) {
                    Some(part) => seq.extend(part),
                    None => break, // stop at the first non-fixed element
                }
            }
            seq
        }
        other => fixed_terminal_seq(other).unwrap_or_default(),
    }
}

fn ast_eq(a: &ASTNode, b: &ASTNode) -> bool {
    // ASTNode derives Serialize; compare structurally via the serialized value.
    match (serde_json::to_value(a), serde_json::to_value(b)) {
        (Ok(va), Ok(vb)) => va == vb,
        _ => false,
    }
}

/// GRAMMAR-WELLFORMED.A2.3: does `rule` carry ANY branch-phase `@predicate` (on any annotation
/// surface — rule-level, per-branch, or mid-sequence)? A branch-phase predicate can BLOCK an
/// individual alternative AFTER it matches (`branch_predicate_blocked` → `should_take = false` in
/// the generated tournament), letting a later alternative win even under `ordered` first-success
/// commit — so its presence makes every inter-alternative deadness verdict for that rule unsound.
/// Conservative on purpose: ANY branch-phase predicate anywhere on the rule suppresses the verdict.
fn rule_has_branch_phase_predicates(annotations: Option<&Annotations>, rule: &str) -> bool {
    let Some(annotations) = annotations else {
        return false;
    };
    let mut any = false;
    let mut check = |ann: &SemanticAnnotation| {
        if let Ok(Some(SemanticRuntimeDirective::Predicate(spec))) =
            parse_semantic_runtime_directive(ann)
        {
            if spec.phase == SemanticPredicatePhase::Branch {
                any = true;
            }
        }
    };
    for ann in annotations.semantic_annotations.get(rule).into_iter().flatten() {
        check(ann);
    }
    for branch in annotations.branch_semantic_annotations.get(rule).into_iter().flatten() {
        for ann in branch {
            check(ann);
        }
    }
    for branch in
        annotations.branch_mid_sequence_semantic_annotations.get(rule).into_iter().flatten()
    {
        for mid in branch {
            check(&mid.annotation);
        }
    }
    any
}

/// GRAMMAR-WELLFORMED.A2.4: the selection semantics the generated engine ACTUALLY resolves for a
/// rule's branch tournaments — every input an inter-alternative deadness verdict must be
/// conditioned on. Resolved once per rule through the SAME shared registry functions codegen
/// delegates to (`effective_rule_branch_policy` / `_associativity` / `_branch_priorities` /
/// `_deterministic_partition_policy`), so detector, certificate checker, and codegen can never
/// drift. Priorities are re-normalized per choice (the same `@priority`/`@precedence` payload is
/// applied by codegen to EVERY Or in the rule at that Or's arity), hence the arity-taking method
/// rather than a stored vector.
struct RuleSelectionSemantics<'a> {
    annotations: Option<&'a Annotations>,
    rule: &'a str,
    policy: SemanticBranchPolicy,
    associativity: SemanticAssociativity,
    partition_enabled: bool,
    has_branch_phase_predicates: bool,
}

impl<'a> RuleSelectionSemantics<'a> {
    fn resolve(annotations: Option<&'a Annotations>, rule: &'a str) -> Self {
        RuleSelectionSemantics {
            annotations,
            rule,
            policy: effective_rule_branch_policy(annotations, rule),
            associativity: effective_rule_associativity(annotations, rule),
            partition_enabled: effective_rule_deterministic_partition_policy(annotations, rule)
                .enabled,
            has_branch_phase_predicates: rule_has_branch_phase_predicates(annotations, rule),
        }
    }

    /// Is the fixed-terminal-prefix deadness argument sound for this rule? A2.3: only under
    /// `@branch_policy: ordered` (first-success commit) with no branch-phase predicates. A2.4
    /// probe D adds: and no `@deterministic_group` partition — rotation reorders the evaluation
    /// order, so "the earlier alternative commits first" no longer holds.
    fn fixed_prefix_verdict_applies(&self) -> bool {
        self.policy == SemanticBranchPolicy::Ordered
            && !self.has_branch_phase_predicates
            && !self.partition_enabled
    }

    /// The sound duplicate verdict (if any) for an exact-twin pair — `by` earlier, `dead` later —
    /// in an `arity`-branch choice. `None` means the engine CAN select the later twin, so no
    /// deadness verdict may be emitted. Live-proven condition table (A2.4 probes R/N/P/D):
    ///   - branch-phase predicates or partition rotation anywhere on the rule → None
    ///     (a predicate can block the earlier twin; rotation reorders the tournament);
    ///   - `ordered` → the earlier twin commits first (priority/associativity never consulted);
    ///   - tournament policies (`longest_match`/`priority_first` — twins always tie on length, so
    ///     priority then associativity decide):
    ///       * earlier priority strictly higher → earlier wins outright;
    ///       * equal priority: `left` keeps the earlier (verdict), `right` selects the LATER
    ///         (probe R — no verdict), `nonassoc` fails the whole choice whenever the twins match
    ///         (probe N — the nonassoc-tie verdict: the later twin is never selected, but the
    ///         remedy differs);
    ///       * later priority strictly higher → the later twin WINS (probe P — no verdict).
    fn duplicate_verdict(
        &self,
        arity: usize,
        by: usize,
        dead: usize,
    ) -> Option<ShadowingReason> {
        if self.has_branch_phase_predicates || self.partition_enabled {
            return None;
        }
        if self.policy == SemanticBranchPolicy::Ordered {
            return Some(ShadowingReason::DuplicateAlternative);
        }
        let priorities = effective_rule_branch_priorities(self.annotations, self.rule, arity);
        let (p_by, p_dead) = (priorities[by], priorities[dead]);
        match self.associativity {
            SemanticAssociativity::Left => {
                (p_by >= p_dead).then_some(ShadowingReason::DuplicateAlternative)
            }
            SemanticAssociativity::Right => {
                (p_by > p_dead).then_some(ShadowingReason::DuplicateAlternative)
            }
            SemanticAssociativity::NonAssoc => {
                if p_by > p_dead {
                    Some(ShadowingReason::DuplicateAlternative)
                } else if p_by == p_dead {
                    Some(ShadowingReason::DuplicateAlternativeNonassocTie)
                } else {
                    None
                }
            }
        }
    }
}

/// Detect shadowed (UNREACHABLE) alternatives in every ordered choice of every rule. SOUND-ONLY —
/// every verdict is conditioned on the rule's ACTUAL selection semantics (A2.3 + A2.4):
/// exact-duplicate fires only where the engine provably never selects the later twin (see
/// `RuleSelectionSemantics::duplicate_verdict` — under `@associativity: right`, a later-higher
/// `@priority`, or `@deterministic_group` rotation the engine SELECTS the "duplicate", live-proven
/// by the A2.4 probes); fixed-terminal-prefix stays RESTRICTED to its sound sub-case — effective
/// `@branch_policy: ordered` with no branch-phase `@predicate` and no partition rotation (A2.3:
/// under the default `longest_match` and under `priority_first` the engine runs the full
/// tournament and the later alternative is LIVE — tool-proven by PARSE-HARNESS.8). The non-verdict
/// always-succeeds SMELL is a SEPARATE, non-gating report (`detect_always_succeeds_alternatives`),
/// deliberately NOT a shadowing verdict (A2.2). PURE analysis; deterministic order via
/// `rule_order` + source order of Or nodes. `annotations` feeds the per-rule conditions; `None`
/// means no annotations → every rule is at the default `longest_match`/`left`/no-partition →
/// duplicate verdicts fire, fixed-prefix verdicts do not.
pub fn detect_ordered_choice_shadowing(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
) -> Vec<ShadowingIssue> {
    let mut issues = Vec::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else { continue };
        // Selection semantics are RULE-level properties (codegen keys every Or in the rule's
        // body — nested ones included — on the rule-name-resolved directives), so resolve once
        // per rule; only priorities re-normalize per Or arity.
        let semantics = RuleSelectionSemantics::resolve(annotations, rule);
        collect_shadowing(rule, body, "root", &semantics, &mut issues);
    }
    issues
}

fn collect_shadowing(
    rule: &str,
    node: &ASTNode,
    path: &str,
    semantics: &RuleSelectionSemantics<'_>,
    out: &mut Vec<ShadowingIssue>,
) {
    match node {
        ASTNode::Or { alternatives } => {
            for (j, alt_j) in alternatives.iter().enumerate() {
                for (i, alt_i) in alternatives.iter().enumerate().take(j) {
                    let reason = if ast_eq(alt_i, alt_j) {
                        semantics.duplicate_verdict(alternatives.len(), i, j)
                    } else if !semantics.fixed_prefix_verdict_applies() {
                        // A2.3: under `longest_match` (default) / `priority_first` the later
                        // alternative is reachable (the tournament tries every branch and a
                        // longer/higher-priority match wins) — no deadness verdict to make.
                        None
                    } else if let Some(prefix) = fixed_terminal_seq(alt_i) {
                        // alt_i is a guaranteed fixed match; under `ordered` (first-success
                        // commit, no branch predicates) if it prefixes alt_j's leading fixed
                        // terminals, the choice commits to alt_i whenever alt_j could match,
                        // so alt_j is unreachable.
                        let later = leading_fixed_terminals(alt_j);
                        if !prefix.is_empty()
                            && later.len() >= prefix.len()
                            && later[..prefix.len()] == prefix[..]
                        {
                            Some(ShadowingReason::FixedTerminalPrefix)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if let Some(reason) = reason {
                        out.push(ShadowingIssue {
                            rule: rule.to_string(),
                            node_path: path.to_string(),
                            shadowed_index: j,
                            by_index: i,
                            reason,
                        });
                        break; // one shadower per alternative is enough
                    }
                }
            }
            for (idx, alt) in alternatives.iter().enumerate() {
                collect_shadowing(rule, alt, &format!("{}/o{}", path, idx), semantics, out);
            }
        }
        ASTNode::Sequence { elements } => {
            for (idx, e) in elements.iter().enumerate() {
                collect_shadowing(rule, e, &format!("{}/s{}", path, idx), semantics, out);
            }
        }
        ASTNode::Quantified { element, .. } => {
            collect_shadowing(rule, element, &format!("{}/q", path), semantics, out);
        }
        ASTNode::Lookahead { element, .. } => {
            collect_shadowing(rule, element, &format!("{}/l", path), semantics, out);
        }
        ASTNode::Atom { value } => {
            if let ASTValue::Node(inner) = value {
                collect_shadowing(rule, inner, &format!("{}/a", path), semantics, out);
            }
        }
    }
}

/// GRAMMAR-WELLFORMED.A2.2 — the NON-VERDICT always-succeeds smell. For every ordered choice, flag
/// each earlier alternative that ALWAYS SUCCEEDS (nullable/total) and is followed by at least one
/// later alternative. This is NOT a shadowing/deadness verdict: PGEN's engine is not PEG-commit, so
/// a later alternative is reachable via backtracking / longest-match after the always-succeeding one
/// fails downstream (the unsound `EarlierAlwaysMatches` verdict this replaces declared such branches
/// dead — [[project_earlier_always_matches_unsound_backtracking]]). It IS a useful grammar smell (a
/// nullable earlier alternative is often a dropped-delimiter extraction artifact). Emits ONE
/// `WellformednessIssue::AlwaysSucceedsAlternative` per (ordered choice, always-succeeding earlier
/// index). PURE analysis; reuses the `compute_always_succeeds` fixpoint; deterministic. Parser-agnostic.
pub fn detect_always_succeeds_alternatives(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> Vec<WellformednessIssue> {
    let always = compute_always_succeeds(grammar, rule_order);
    let mut out = Vec::new();
    for rule in rule_order {
        let Some(body) = grammar.get(rule) else { continue };
        collect_always_succeeds_alternatives(rule, body, "root", &always, &mut out);
    }
    out
}

fn collect_always_succeeds_alternatives(
    rule: &str,
    node: &ASTNode,
    path: &str,
    always: &HashMap<String, bool>,
    out: &mut Vec<WellformednessIssue>,
) {
    match node {
        ASTNode::Or { alternatives } => {
            // Every alternative EXCEPT the last that always-succeeds is a smell (there is a later
            // alternative reachable only via backtracking). One note per such earlier index.
            let last = alternatives.len().saturating_sub(1);
            for (i, alt_i) in alternatives.iter().enumerate().take(last) {
                if node_always_succeeds(alt_i, always) {
                    out.push(WellformednessIssue::AlwaysSucceedsAlternative {
                        rule: rule.to_string(),
                        node_path: path.to_string(),
                        always_index: i,
                    });
                }
            }
            for (idx, alt) in alternatives.iter().enumerate() {
                collect_always_succeeds_alternatives(rule, alt, &format!("{}/o{}", path, idx), always, out);
            }
        }
        ASTNode::Sequence { elements } => {
            for (idx, e) in elements.iter().enumerate() {
                collect_always_succeeds_alternatives(rule, e, &format!("{}/s{}", path, idx), always, out);
            }
        }
        ASTNode::Quantified { element, .. } => {
            collect_always_succeeds_alternatives(rule, element, &format!("{}/q", path), always, out);
        }
        ASTNode::Lookahead { element, .. } => {
            collect_always_succeeds_alternatives(rule, element, &format!("{}/l", path), always, out);
        }
        ASTNode::Atom { value } => {
            if let ASTValue::Node(inner) = value {
                collect_always_succeeds_alternatives(rule, inner, &format!("{}/a", path), always, out);
            }
        }
    }
}

// =============================================================================
// GRAMMAR-WELLFORMED.G — the CERTIFYING LINTER (G.1: certificate model + the
// independent re-checker for UNREACHABILITY verdicts).
//
// Every `dead` (unreachable) verdict ships a structured, self-contained CERTIFICATE.
// `verify_unreachability_certificate` is the INDEPENDENT CHECKER: it re-navigates to
// the cited node from the grammar and re-derives the claim directly — it does NOT
// trust the detector's output. A certificate that fails to verify is a linter bug (or
// a tampered certificate). The exact-duplicate re-check is trivial + fully independent;
// the fixed-terminal-prefix re-check is POLICY-CONDITIONAL (A2.3): it re-derives BOTH the
// structural prefix AND the selection-semantics condition (`@branch_policy: ordered`, no
// branch-phase predicates) — an unconditional prefix certificate would be re-verifiable yet
// FALSE under the default longest_match tournament. (A former always-succeeds certificate
// reason was RETIRED at A2.2: always-succeeds does NOT prove unreachability under a
// backtracking / longest-match engine, so it cannot honestly ship an unreachability PROOF —
// [[project_earlier_always_matches_unsound_backtracking]].) Reachability certificates
// (WITNESSES, generator-produced) are G.3.
// =============================================================================

/// The structured, checkable reason an ordered-choice alternative is unreachable. Only the two
/// SOUND reasons — anything that cannot ship a genuine unreachability PROOF (e.g. the retired
/// always-succeeds heuristic, A2.2) is deliberately absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnreachabilityReason {
    /// Alternative `by` is an exact structural duplicate of the dead one.
    DuplicateOf { by: usize },
    /// Alternative `by` is a fixed-terminal prefix of the dead one AND the owning rule's effective
    /// `@branch_policy` is `ordered` with no branch-phase predicates (A2.3) — the certificate's
    /// deadness claim is POLICY-CONDITIONAL, and the checker re-derives the condition, not just the
    /// structural prefix.
    FixedTerminalPrefixBy { by: usize },
}

/// A certificate that one ordered-choice alternative is UNREACHABLE — the proof half of the
/// certifying linter. Self-contained: `rule` + `node_path` locate the `Or` node, `dead_index`
/// names the dead alternative, `reason` names the earlier alternative that kills it. An
/// independent checker (`verify_unreachability_certificate`) re-derives this from the grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreachabilityCertificate {
    pub rule: String,
    pub node_path: String,
    pub dead_index: usize,
    pub reason: UnreachabilityReason,
}

impl ShadowingIssue {
    /// Emit the structured unreachability certificate for this shadowing finding (G.1).
    pub fn certificate(&self) -> UnreachabilityCertificate {
        let reason = match self.reason {
            // Both duplicate flavors certify the same claim — the later twin is never selected
            // (under nonassoc, the tie fails the choice, so it is never selected either); the
            // checker re-derives the selection-semantics disjunction (A2.4).
            ShadowingReason::DuplicateAlternative
            | ShadowingReason::DuplicateAlternativeNonassocTie => {
                UnreachabilityReason::DuplicateOf { by: self.by_index }
            }
            ShadowingReason::FixedTerminalPrefix => {
                UnreachabilityReason::FixedTerminalPrefixBy { by: self.by_index }
            }
        };
        UnreachabilityCertificate {
            rule: self.rule.clone(),
            node_path: self.node_path.clone(),
            dead_index: self.shadowed_index,
            reason,
        }
    }
}

/// Navigate the `node_path` (as produced by `collect_shadowing`: `root` then `/o{i}` ordered-choice
/// alternative, `/s{i}` sequence element, `/q` quantifier element, `/l` lookahead element, `/a` atom
/// inner) from a rule body to the cited node. Returns `None` if the path does not resolve (a
/// structurally invalid certificate). Independent of the detector — pure navigation.
fn navigate_node_path<'a>(body: &'a ASTNode, node_path: &str) -> Option<&'a ASTNode> {
    let mut cur = body;
    let mut segs = node_path.split('/');
    if segs.next() != Some("root") {
        return None;
    }
    for seg in segs {
        if seg.is_empty() {
            continue;
        }
        let (tag, idx) = seg.split_at(1);
        match (tag, cur) {
            ("o", ASTNode::Or { alternatives }) => {
                cur = alternatives.get(idx.parse::<usize>().ok()?)?;
            }
            ("s", ASTNode::Sequence { elements }) => {
                cur = elements.get(idx.parse::<usize>().ok()?)?;
            }
            ("q", ASTNode::Quantified { element, .. }) => cur = element,
            ("l", ASTNode::Lookahead { element, .. }) => cur = element,
            ("a", ASTNode::Atom { value: ASTValue::Node(inner) }) => cur = inner,
            _ => return None,
        }
    }
    Some(cur)
}

/// THE CHECKER (G.1/G.2 seed): independently re-validate an unreachability certificate against the
/// grammar. Re-navigates to the cited `Or` node and re-derives the deadness claim DIRECTLY from the
/// AST — it never trusts the detector. BOTH reasons are selection-semantics-conditional and the
/// checker re-derives their conditions (A2.3 + A2.4): `DuplicateOf` re-derives the structural
/// twin-ship AND the tournament condition (`annotations` supplies the rule's effective
/// `@branch_policy` / `@associativity` / `@priority` / `@deterministic_group` / branch-predicate
/// surface — a duplicate certificate under `@associativity: right`, a later-higher `@priority`, or
/// partition rotation is FALSE: the engine SELECTS the "dead" twin, live-proven by the A2.4
/// probes); `FixedTerminalPrefixBy` re-derives the structural prefix AND the ordered-commit
/// condition. `None` annotations means every rule is at the defaults, so duplicate certificates
/// verify and fixed-prefix certificates are honestly REJECTED. Returns `Ok(())` iff the
/// certificate genuinely holds; `Err` (with the reason) means the certificate is invalid — a
/// linter bug or a tampered/stale certificate.
pub fn verify_unreachability_certificate(
    grammar: &HashMap<String, ASTNode>,
    annotations: Option<&Annotations>,
    cert: &UnreachabilityCertificate,
) -> Result<(), String> {
    let body = grammar
        .get(&cert.rule)
        .ok_or_else(|| format!("certificate cites unknown rule '{}'", cert.rule))?;
    let node = navigate_node_path(body, &cert.node_path)
        .ok_or_else(|| format!("certificate path '{}' does not resolve in rule '{}'", cert.node_path, cert.rule))?;
    let ASTNode::Or { alternatives } = node else {
        return Err(format!("certificate path '{}' is not an ordered choice", cert.node_path));
    };
    let by = match &cert.reason {
        UnreachabilityReason::DuplicateOf { by }
        | UnreachabilityReason::FixedTerminalPrefixBy { by } => *by,
    };
    if by >= cert.dead_index {
        return Err(format!(
            "certificate shadower #{by} is not earlier than the dead alternative #{}",
            cert.dead_index
        ));
    }
    let by_alt = alternatives
        .get(by)
        .ok_or_else(|| format!("certificate shadower index #{by} out of range"))?;
    let dead_alt = alternatives
        .get(cert.dead_index)
        .ok_or_else(|| format!("certificate dead index #{} out of range", cert.dead_index))?;
    let semantics = RuleSelectionSemantics::resolve(annotations, &cert.rule);
    let holds = match &cert.reason {
        UnreachabilityReason::DuplicateOf { .. } => {
            // A2.4: the deadness claim is selection-semantics-conditional — a certificate is a
            // PROOF, so the checker re-derives the CONDITION (via the SAME
            // `RuleSelectionSemantics::duplicate_verdict` the detector uses), not just the
            // structural twin-ship. A duplicate certificate for a rule whose tie-break or
            // priority resolution can SELECT the later twin (`right` associativity, later-higher
            // `@priority`, `@deterministic_group` rotation, a branch-phase predicate) is FALSE
            // and rejected regardless of the structural relation holding.
            ast_eq(by_alt, dead_alt)
                && semantics
                    .duplicate_verdict(alternatives.len(), by, cert.dead_index)
                    .is_some()
        }
        UnreachabilityReason::FixedTerminalPrefixBy { .. } => {
            // A2.3: the deadness claim is policy-conditional — the checker re-derives the
            // CONDITION (ordered first-success commit, no branch-phase predicates; A2.4 probe D
            // adds no-partition-rotation), not just the structural prefix. A fixed-prefix
            // certificate for a longest_match/priority_first rule is FALSE (the later
            // alternative is live) and is rejected here regardless of the structural relation
            // holding.
            semantics.fixed_prefix_verdict_applies()
                && match fixed_terminal_seq(by_alt) {
                    Some(prefix) => {
                        let later = leading_fixed_terminals(dead_alt);
                        !prefix.is_empty()
                            && later.len() >= prefix.len()
                            && later[..prefix.len()] == prefix[..]
                    }
                    None => false,
                }
        }
    };
    if holds {
        Ok(())
    } else {
        Err(format!(
            "certificate for rule '{}' at '{}' does NOT hold: alternative #{by} does not shadow #{} ({:?})",
            cert.rule, cert.node_path, cert.dead_index, cert.reason
        ))
    }
}

/// GRAMMAR-WELLFORMED.G.2: a certificate for ANY decidable unreachability verdict (generalizes the
/// shadowing `UnreachabilityCertificate`). Each variant carries enough to be re-derived from the
/// grammar by the independent checker. (Profile-orphan + unbound-fact certificates — which need the
/// annotations/profiles context — are the planned G.2.1 extension; witnesses for REACHABLE fragments
/// are G.3.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WellformednessCertificate {
    /// An ordered-choice alternative is dead (shadowing) — see `UnreachabilityCertificate`.
    DeadAlternative(UnreachabilityCertificate),
    /// A rule is unreachable from every root (A1b).
    UnreachableRule { rule: String },
    /// A `@predicate` in `rule` consults a fact-`kind` no `@emit_fact` establishes (F1).
    UnboundFactKind { rule: String, kind: String },
    /// `rule` is present under `profile` but not satisfiable there (a @profiles orphan).
    ProfileOrphan { rule: String, profile: String },
    /// `rule` is structurally reachable but POSITIVELY-UNREACHABLE — reachable only through `!`/`&`
    /// lookahead edges, so the parser never positively enters it and the transactional witness
    /// primitive (which records positive entry) correctly never records it. The non-witnessing is a
    /// SOUND, decidable PROOF (re-derived as `reachable ∖ positively_reachable`), not a coverage gap.
    LookaheadOnlyRule { rule: String },
    /// VERILOG-2005-PROFILE.6.7 (P1): `rule` SURVIVES the `profile` filter but is NOT positively
    /// reachable from any entry in the DECLARED ENTRY UNIVERSE `entries` over the active
    /// (profile-filtered) tree with satisfiability-honest edges — no accepted parse from any declared
    /// entry under `profile` can positively enter it, so the transactional witness primitive can never
    /// record it. A SOUND, decidable PER-PROFILE PROOF (the profile-scoped generalization of
    /// `LookaheadOnlyRule`), re-derived from scratch by `verify_profile_certificate`. Verified only
    /// through the dedicated verifier (it needs the pre-filter rule set + the entry universe, which the
    /// generic `verify_wellformedness_certificate` signature does not carry).
    ProfileEntryUnreachable { rule: String, profile: String, entries: Vec<String> },
    /// VERILOG-2005-PROFILE.6.7 (P2): `rule` is P1-live under `profile` but dead under the
    /// profile-unproducible-store-gate FIXPOINT (`classify_profile_residual`) — its mandatory descent
    /// forces a positive store-gate (or a rule that forces one) on a fact-kind no P1-live rule can
    /// emit, with NO live `@import_from_library` degrading the analysis. `reason` is the machine
    /// attribution (`gate kind 'K' unproducible` / `mandatory descent forces 'R'` / `stranded by the
    /// store fixpoint`). A SOUND per-profile PROOF re-derived from scratch by `verify_profile_certificate`.
    ProfileUnproducibleGate { rule: String, profile: String, reason: String },
}

/// THE CHECKER (G.2): independently re-validate ANY wellformedness certificate against the grammar.
/// Dispatches per variant; each re-derives the claim directly (never trusts the detector). `Ok(())`
/// iff the certificate genuinely holds. `annotations` is needed only for the annotation-derived
/// variants (`UnboundFactKind`); pass `None` for the pure-structural ones.
pub fn verify_wellformedness_certificate(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    cert: &WellformednessCertificate,
) -> Result<(), String> {
    match cert {
        WellformednessCertificate::DeadAlternative(c) => {
            verify_unreachability_certificate(grammar, annotations, c)
        }
        WellformednessCertificate::UnreachableRule { rule } => {
            if !grammar.contains_key(rule) {
                return Err(format!("certificate cites unknown rule '{rule}'"));
            }
            // Re-derive reachability from the roots, independently.
            if reachable_rules(grammar, rule_order).contains(rule) {
                Err(format!(
                    "certificate claims rule '{rule}' UNREACHABLE, but it IS reachable from a root"
                ))
            } else {
                Ok(())
            }
        }
        WellformednessCertificate::UnboundFactKind { rule, kind } => {
            let Some(ann) = annotations else {
                return Err(format!(
                    "unbound-fact certificate for rule '{rule}' kind '{kind}' needs the annotations to re-check"
                ));
            };
            // Re-collect every emitted kind independently; the claim holds iff none emits `kind`.
            if collect_emitted_fact_kinds(ann).contains(kind) {
                Err(format!(
                    "certificate claims fact-kind '{kind}' (consulted in '{rule}') is unemitted, but an @emit_fact DOES emit it"
                ))
            } else {
                Ok(())
            }
        }
        WellformednessCertificate::ProfileOrphan { rule, profile } => {
            let Some(ann) = annotations else {
                return Err(format!(
                    "profile-orphan certificate for rule '{rule}' under '{profile}' needs the annotations to re-check"
                ));
            };
            if !grammar.contains_key(rule) {
                return Err(format!("certificate cites unknown rule '{rule}'"));
            }
            // Re-derive per-profile satisfiability independently; the claim holds iff `rule` is
            // PRESENT under `profile` yet NOT satisfiable there.
            let (rule_profiles, all_profiles) = extract_profile_context(ann);
            let sat_by_profile =
                compute_sat_by_profile(grammar, rule_order, &rule_profiles, &all_profiles);
            let present = rule_present_under_profile(rule, &rule_profiles, profile);
            let sat_here = sat_by_profile
                .get(profile)
                .and_then(|s| s.get(rule))
                .copied()
                .unwrap_or(false);
            // Mirror detect_profile_orphans: a profile-SPECIFIC orphan is satisfiable under some
            // OTHER profile (else it is globally non-terminating, not a profile orphan).
            let sat_elsewhere = all_profiles.iter().any(|q| {
                q != profile
                    && sat_by_profile.get(q).and_then(|s| s.get(rule)).copied().unwrap_or(false)
            });
            if present && !sat_here && sat_elsewhere {
                Ok(())
            } else {
                Err(format!(
                    "certificate claims '{rule}' is a @profiles orphan under '{profile}', but present={present} sat_here={sat_here} sat_elsewhere={sat_elsewhere} (not a profile orphan)"
                ))
            }
        }
        WellformednessCertificate::LookaheadOnlyRule { rule } => {
            if !grammar.contains_key(rule) {
                return Err(format!("certificate cites unknown rule '{rule}'"));
            }
            // Re-derive BOTH reachability sets independently; the claim holds iff the rule is
            // structurally reachable but NOT positively reachable (reachable only via a `!`/`&` edge).
            let reachable = reachable_rules(grammar, rule_order).contains(rule);
            let positively = positively_reachable_rules(grammar, rule_order).contains(rule);
            if reachable && !positively {
                Ok(())
            } else {
                Err(format!(
                    "certificate claims rule '{rule}' is LOOKAHEAD-ONLY (positively-unreachable), but reachable={reachable} positively_reachable={positively} (not a lookahead-only rule)"
                ))
            }
        }
        WellformednessCertificate::ProfileEntryUnreachable { rule, .. }
        | WellformednessCertificate::ProfileUnproducibleGate { rule, .. } => Err(format!(
            "profile certificate for rule '{rule}' must be re-verified through \
             `verify_profile_certificate` (it needs the pre-filter rule set + the declared entry \
             universe, which this generic verifier does not carry)"
        )),
    }
}

/// VERILOG-2005-PROFILE.6.7 — THE CHECKER for the per-profile proof certificates
/// (`ProfileEntryUnreachable` / `ProfileUnproducibleGate`). Independently re-derives the claim from
/// the active (profile-filtered) tree + the pre-filter rule set (`full_defined`, so profile-PRUNED
/// vs external/include references are distinguished) + the declared entry universe (`entries`), via
/// the SAME pure `.6.6` analyses the detector uses — recomputing, never trusting a passed-in flag
/// (the `LookaheadOnlyRule` re-derivation pattern). Non-profile variants delegate to the generic
/// `verify_wellformedness_certificate`. `Ok(())` iff the certificate genuinely holds.
pub fn verify_profile_certificate(
    active: &HashMap<String, ASTNode>,
    rule_order: &[String],
    full_defined: &HashSet<String>,
    entries: &[String],
    annotations: Option<&Annotations>,
    cert: &WellformednessCertificate,
) -> Result<(), String> {
    match cert {
        WellformednessCertificate::ProfileEntryUnreachable {
            rule,
            profile: _,
            entries: cert_entries,
        } => {
            if !active.contains_key(rule) {
                return Err(format!(
                    "profile-entry-unreachable certificate cites rule '{rule}' absent from the active (profile-filtered) tree"
                ));
            }
            if cert_entries != entries {
                return Err(format!(
                    "profile-entry-unreachable certificate for '{rule}' carries entry universe {cert_entries:?} but the run's universe is {entries:?}"
                ));
            }
            // Re-derive P1 (positive reachability from the declared entry universe, no store-dead
            // set) independently; the claim holds iff `rule` is NOT positively reachable.
            let live0 =
                profile_entry_positively_live(active, rule_order, full_defined, entries, &HashSet::new());
            if live0.contains(rule) {
                Err(format!(
                    "certificate claims '{rule}' is PROFILE-ENTRY-UNREACHABLE, but it IS positively reachable from the declared entry universe"
                ))
            } else {
                Ok(())
            }
        }
        WellformednessCertificate::ProfileUnproducibleGate { rule, profile: _, reason: _ } => {
            if !active.contains_key(rule) {
                return Err(format!(
                    "profile-unproducible-gate certificate cites rule '{rule}' absent from the active (profile-filtered) tree"
                ));
            }
            // Re-derive the P1+P2 store fixpoint from scratch (grammar-global; the `unknown` argument
            // only selects which rules are bucketed, so classifying just `[rule]` yields the same
            // verdict) and confirm `rule` lands in `store_unproducible`.
            let classification = classify_profile_residual(
                active,
                rule_order,
                full_defined,
                entries,
                annotations,
                std::slice::from_ref(rule),
            );
            if classification.store_unproducible.iter().any(|(r, _)| r == rule) {
                Ok(())
            } else {
                Err(format!(
                    "certificate claims '{rule}' is STORE-UNPRODUCIBLE under the profile, but the re-derived classification does not place it there (degraded_inert={})",
                    classification.degraded_inert
                ))
            }
        }
        other => verify_wellformedness_certificate(active, rule_order, annotations, other),
    }
}

/// GRAMMAR-WELLFORMED.G.3 — a reachability WITNESS certificate: proof-BY-CONSTRUCTION that
/// `fragment` is reachable. `input` is a string that, when parsed, EXERCISES the fragment. This is
/// the constructive dual of the unreachability PROOF (`WellformednessCertificate`): the linter says
/// "reachable", the stimuli generator DEMONSTRATES it. Verified by replaying `input` through the real
/// parser — so trust rests on the (tiny) replay, not on the generator's internals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReachabilityWitness {
    /// The rule or branch the witness exercises (e.g. `"my_rule"` or `"my_rule#2"`).
    pub fragment: String,
    /// The witness input string (a generator-produced sample that reaches `fragment`).
    pub input: String,
}

/// THE WITNESS CHECKER (G.3): independently re-validate a reachability witness. The caller supplies
/// `parse_and_cover` — it replays `input` through the REAL grammar parser and returns
/// `(parsed_ok, fragments_exercised)`. The witness holds iff the input parses AND the parse genuinely
/// exercises the claimed fragment. Parser-AGNOSTIC: the closure carries the grammar's parser, so this
/// works for every PGEN grammar (Phase H). A witness that does not parse, or parses but misses its
/// fragment, is REJECTED — exactly as the proof checker rejects a bogus proof.
pub fn verify_reachability_witness<F>(
    parse_and_cover: F,
    witness: &ReachabilityWitness,
) -> Result<(), String>
where
    F: Fn(&str) -> (bool, HashSet<String>),
{
    let (parsed, covered) = parse_and_cover(&witness.input);
    if !parsed {
        return Err(format!(
            "reachability witness for '{}' does NOT parse — not a valid witness",
            witness.fragment
        ));
    }
    if !covered.contains(&witness.fragment) {
        return Err(format!(
            "reachability witness for '{}' parses but does NOT exercise that fragment",
            witness.fragment
        ));
    }
    Ok(())
}

/// GRAMMAR-WELLFORMED.G.3.3: the rule names PRESENT in a parse tree — a sound AST walk over the
/// STRUCTURAL `ParseNode` content.
///
/// ⚠️ NOT a valid parse-coverage source for ANNOTATED grammars (G.4.6 finding). A rule carrying a
/// `-> {…}` return annotation folds its whole subtree into the typed carrier
/// (`ParseContent::Shaped`, serialized as `"Json"`), which has no child
/// `ParseNode`s — so this walk stops at the first annotated rule and never sees the rules folded
/// beneath it. On heavily-annotated grammars (e.g. SystemVerilog) it collapses to ~one rule. The
/// production witness-coverage path is the PARSER'S OWN transactional record
/// (`enable_coverage` + `exercised_rule_names` on the generated parser), exposed grammar-agnostically
/// via `parser_registry::parse_and_cover`. This walk is retained only for structural (annotation-free)
/// trees in unit tests, where it is exact.
pub fn parse_node_covered_rules(node: &super::ParseNode<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    collect_covered_rules(node, &mut out);
    out
}

fn collect_covered_rules(node: &super::ParseNode<'_>, out: &mut HashSet<String>) {
    out.insert(node.rule_name.to_string());
    match &node.content {
        super::ParseContent::Sequence(children) | super::ParseContent::Quantified(children, _) => {
            for c in children {
                collect_covered_rules(c, out);
            }
        }
        super::ParseContent::Alternative(child) => collect_covered_rules(child, out),
        super::ParseContent::Terminal(_)
        | super::ParseContent::TransformedTerminal(_)
        | super::ParseContent::Shaped(_) => {}
    }
}

/// GRAMMAR-WELLFORMED.G.4: the certificate-COVERAGE report — the capstone that unifies the two
/// duality sides. For every grammar fragment, is it covered by a verified unreachability PROOF (the
/// linter proved it dead) or a verified reachability WITNESS (the generator demonstrated it
/// reachable)? `unknown` = fragments with NEITHER — the attribution-rule TICKETS, never silently
/// accepted. The caller supplies the ALREADY-VERIFIED proof/witness fragment sets (each fragment in
/// them passed its independent checker — `verify_wellformedness_certificate` /
/// `verify_reachability_witness`). PURE + deterministic (iterates `all_fragments`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificateCoverageReport {
    pub total: usize,
    pub covered_by_proof: Vec<String>,
    pub covered_by_witness: Vec<String>,
    /// Fragments with no verified proof AND no verified witness — the UNKNOWN tickets.
    pub unknown: Vec<String>,
}

impl CertificateCoverageReport {
    /// FULLY CERTIFIED ⟺ no UNKNOWN fragment — every fragment carries a verified PROOF or WITNESS.
    /// This is the objective "the linter is trustworthy on this grammar" number (`unknown.len()==0`).
    pub fn is_fully_certified(&self) -> bool {
        self.unknown.is_empty()
    }
}

pub fn certificate_coverage(
    all_fragments: &[String],
    proof_covered: &HashSet<String>,
    witness_covered: &HashSet<String>,
) -> CertificateCoverageReport {
    let mut covered_by_proof = Vec::new();
    let mut covered_by_witness = Vec::new();
    let mut unknown = Vec::new();
    for f in all_fragments {
        if proof_covered.contains(f) {
            covered_by_proof.push(f.clone());
        } else if witness_covered.contains(f) {
            covered_by_witness.push(f.clone());
        } else {
            unknown.push(f.clone());
        }
    }
    CertificateCoverageReport {
        total: all_fragments.len(),
        covered_by_proof,
        covered_by_witness,
        unknown,
    }
}

/// GRAMMAR-WELLFORMED.G.4.2 (proof gathering): the set of rules covered by a VERIFIED whole-rule
/// PROOF — each flagged by a detector AND independently re-confirmed by
/// `verify_wellformedness_certificate`. Two sound, disjoint whole-rule proof classes:
///   1. **Structurally unreachable** (`detect_unreachable_rules`) — not reachable from any root at
///      all (a genuinely dead rule, Hopcroft–Ullman "useless symbol").
///   2. **Lookahead-only / positively-unreachable** (`detect_lookahead_only_rules`) — structurally
///      reachable but reachable only through `!`/`&` lookahead edges, so it is never positively
///      entered and the transactional witness primitive can never record it. The non-witnessing is
///      SOUND (a proof), not an attribution-rule UNKNOWN ticket; the reach pass independently flags
///      such rules "dead-rule candidate — adjudicate via the linter", and this IS that adjudication.
/// (Rule-level: shadowing/orphan/unbound proofs concern branches/predicates WITHIN a reachable rule,
/// not whole-rule deadness, so they do not make a RULE proof-covered.) A detector finding whose
/// certificate fails to re-verify is a LINTER BUG — returned in `failures`, never silently covered.
pub fn gather_verified_proof_covered_rules(
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
) -> (HashSet<String>, Vec<String>) {
    let mut covered = HashSet::new();
    let mut failures = Vec::new();
    for issue in detect_unreachable_rules(grammar, rule_order) {
        if let WellformednessIssue::UnreachableRule { rule } = issue {
            let cert = WellformednessCertificate::UnreachableRule { rule: rule.clone() };
            match verify_wellformedness_certificate(grammar, rule_order, None, &cert) {
                Ok(()) => {
                    covered.insert(rule);
                }
                Err(e) => failures.push(format!("unreachable-rule proof for '{rule}' failed re-verify: {e}")),
            }
        }
    }
    // Lookahead-only / positively-unreachable rules (disjoint from the structurally-unreachable set
    // above — those are not reachable at all; these are reachable, only via a lookahead edge).
    for rule in detect_lookahead_only_rules(grammar, rule_order) {
        let cert = WellformednessCertificate::LookaheadOnlyRule { rule: rule.clone() };
        match verify_wellformedness_certificate(grammar, rule_order, None, &cert) {
            Ok(()) => {
                covered.insert(rule);
            }
            Err(e) => {
                failures.push(format!("lookahead-only proof for '{rule}' failed re-verify: {e}"))
            }
        }
    }
    (covered, failures)
}

/// GRAMMAR-WELLFORMED.G.4.2 (witness gathering): the set of fragments covered by a VERIFIED
/// reachability witness — each witness replayed through the real parser (`parse_and_cover`) and
/// confirmed to parse AND exercise its fragment. A witness that fails to re-verify (doesn't parse, or
/// parses but misses its fragment) is a GENERATOR/witness bug — returned in `failures`, NOT counted.
/// Parser-AGNOSTIC (the closure carries the grammar's parser) → works for every grammar (Phase H).
pub fn gather_verified_witness_covered<F>(
    witnesses: &[ReachabilityWitness],
    parse_and_cover: F,
) -> (HashSet<String>, Vec<String>)
where
    F: Fn(&str) -> (bool, HashSet<String>),
{
    let mut covered = HashSet::new();
    let mut failures = Vec::new();
    for w in witnesses {
        match verify_reachability_witness(&parse_and_cover, w) {
            Ok(()) => {
                covered.insert(w.fragment.clone());
            }
            Err(e) => failures.push(e),
        }
    }
    (covered, failures)
}

// ============================================================================================
// VERILOG-2005-PROFILE.6.6 — per-profile residual classification (READ-ONLY; staged toward the
// `.6.7` per-profile `proof` promotion).
//
// Under a dialect profile the cert-coverage residual contains rules that are UNKNOWN not because
// anything is missing, but BECAUSE the profile excludes them — and today's whole-rule proofs
// cannot say so: `apply_grammar_profile_filter` prunes only rules whose OWN `@profiles` tag
// excludes the profile, so an untagged rule stranded by the pruning of every referencing rule
// SURVIVES, and `reachable_rules`' unreferenced→secondary-root promotion then makes it its own
// root (never "unreachable" → no proof → UNKNOWN). Two pure analyses close that gap:
//
//   P1 — profile-entry-universe unreachability. Over the ACTIVE (profile-filtered) tree, the
//   positively-reachable set from the DECLARED ENTRY UNIVERSE (the cert entry + every
//   `--cert-union-config` entry present in the active tree — NEVER the unreferenced-root
//   heuristic, which is exactly what a stranded rule defeats), with SATISFIABILITY-HONEST edges:
//   a reference site contributes an edge only if its enclosing derivation within the referencing
//   rule is satisfiable over the active tree (Or = any alternative, Sequence = all elements,
//   min-0 quantifier = skippable, lookahead = no positive edge, and — the `mandatory_node_gated`
//   missing-rule half lifted to the proof layer — a reference to a rule PRUNED from the active
//   tree is unsatisfiable, while a reference to a rule defined in NO tree stays external/⊤).
//   A rule outside that set can never be positively entered by a parse from any declared entry.
//
//   P2 — profile-unproducible mandatory store-gate, a fixpoint composed with P1. Fact-kind K is
//   producible iff SOME P1-live rule carries an `@emit_fact` of kind K; a live rule whose
//   RULE-LEVEL `@predicate` REQUIRES a positive fact-query (`has_fact` / `fact_attribute_equals`
//   / `fact_count_at_least` with a literal count ≥ 1 — NEVER `lacks_fact`/negations: an
//   unsatisfiable NEGATIVE gate makes a rule always-live, not dead) on an unproducible K is dead.
//   Deadness then CASCADES through the satisfiability composition itself (a mandatory reference
//   to a dead rule makes the referencer unsatisfiable — the `mandatory_node_gated` algebra is the
//   satisfiability algebra's dual), and a dead rule's emissions vanish, so the analysis iterates
//   P1+P2 to a fixpoint; the mandatory-descent walk is used at CLASSIFICATION time to attribute
//   each cascade casualty to its forcing rule. Sound-core boundaries: KIND-level only
//   (attribute-level refinement deliberately out); branch-level predicates are ignored (a branch
//   gate kills only its branch — flattening it rule-wide would falsely brand escape-carrying
//   rules dead); and if ANY P1-live rule carries `@import_from_library` the store analysis is
//   DEGRADED TO INERT (external artifacts can inject facts without an in-parse emitter, and the
//   artifact contents are not statically known — so no `store_unproducible` claim is safe).
//
// Both analyses are PURE, deterministic, parser-agnostic, and independently re-derivable — the
// `.6.7` certificate variants re-derive them from scratch. Design record: the `.6.5` Findings in
// `docs/tasks/VERILOG-2005-PROFILE.md`.
// ============================================================================================

/// The read-only classification of a profile run's residual `UNKNOWN` set (printed by the cert
/// report only under `PGEN_CERT_RESIDUAL_CLASSIFICATION=1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileResidualClassification {
    /// The declared entry universe the analysis quantified over.
    pub entries: Vec<String>,
    /// `true` iff some P1-live rule carries `@import_from_library` — P2 then makes NO
    /// `store_unproducible` claims (P1 entry-unreachability is unaffected: reachability is
    /// structural, facts cannot re-wire references).
    pub degraded_inert: bool,
    /// Residual rules NOT positively reachable from any declared entry (P1).
    pub profile_entry_unreachable: Vec<String>,
    /// Residual rules that are P1-live but dead under the store fixpoint (P2): `(rule, reason)`.
    pub store_unproducible: Vec<(String, String)>,
    /// Residual rules the analysis cannot prove dead — the honest remainder.
    pub genuine: Vec<String>,
}

/// Is `node` satisfiable over the ACTIVE (profile-filtered) tree, given the current per-rule
/// estimates (fixpoint) and the store-dead set? Same composition algebra as `node_satisfiable`,
/// with the profile question already resolved by the filter: a reference to a rule missing from
/// the active tree is PRUNED = ⊥ when the full (pre-filter) tree defines it, and external/include
/// = ⊤ when nothing defines it (never false-accuse).
fn node_satisfiable_active(
    node: &ASTNode,
    sat: &HashMap<String, bool>,
    active: &HashMap<String, ASTNode>,
    full_defined: &HashSet<String>,
    dead: &HashSet<String>,
) -> bool {
    match node {
        ASTNode::Or { alternatives } => alternatives
            .iter()
            .any(|a| node_satisfiable_active(a, sat, active, full_defined, dead)),
        ASTNode::Sequence { elements } => elements
            .iter()
            .all(|e| node_satisfiable_active(e, sat, active, full_defined, dead)),
        ASTNode::Quantified { element, quantifier } => {
            let (min, _) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
            min == 0 || node_satisfiable_active(element, sat, active, full_defined, dead)
        }
        ASTNode::Lookahead { .. } => true,
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => node_satisfiable_active(inner, sat, active, full_defined, dead),
            ASTValue::Token(parts) => match referenced_rule(parts) {
                Some(r) if !active.contains_key(r) => !full_defined.contains(r),
                Some(r) => !dead.contains(r) && sat.get(r).copied().unwrap_or(false),
                None => true,
            },
        },
    }
}

/// The satisfiability fixpoint over the active tree (the `compute_sat_by_profile` shape, with the
/// profile dimension already resolved by the filter and the store-dead set treated as ⊥).
fn active_tree_satisfiability(
    active: &HashMap<String, ASTNode>,
    rule_order: &[String],
    full_defined: &HashSet<String>,
    dead: &HashSet<String>,
) -> HashMap<String, bool> {
    let mut sat: HashMap<String, bool> = HashMap::new();
    loop {
        let mut changed = false;
        for rule in rule_order {
            if dead.contains(rule) {
                continue;
            }
            let Some(body) = active.get(rule) else { continue };
            let value = node_satisfiable_active(body, &sat, active, full_defined, dead);
            if sat.get(rule).copied().unwrap_or(false) != value {
                sat.insert(rule.clone(), value);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    sat
}

/// Collect the POSITIVE, SATISFIABLE-context rule-reference edges of `node`: a reference
/// contributes only when some derivation of the enclosing structure can positively render it —
/// an unsatisfiable Or-alternative contributes nothing, a Sequence with ANY unsatisfiable element
/// contributes nothing (the whole sequence can never derive), a quantifier body contributes only
/// if the body itself is satisfiable (rendering it at least once is the only way it emits), and a
/// lookahead contributes nothing (an assertion renders no input). The edge target must itself be
/// active, satisfiable, and not store-dead — an accepted parse can never contain a rule that
/// cannot complete.
fn collect_satisfiable_positive_edges(
    node: &ASTNode,
    sat: &HashMap<String, bool>,
    active: &HashMap<String, ASTNode>,
    full_defined: &HashSet<String>,
    dead: &HashSet<String>,
    out: &mut HashSet<String>,
) {
    match node {
        ASTNode::Or { alternatives } => {
            for a in alternatives {
                if node_satisfiable_active(a, sat, active, full_defined, dead) {
                    collect_satisfiable_positive_edges(a, sat, active, full_defined, dead, out);
                }
            }
        }
        ASTNode::Sequence { elements } => {
            if elements
                .iter()
                .all(|e| node_satisfiable_active(e, sat, active, full_defined, dead))
            {
                for e in elements {
                    collect_satisfiable_positive_edges(e, sat, active, full_defined, dead, out);
                }
            }
        }
        ASTNode::Quantified { element, .. } => {
            if node_satisfiable_active(element, sat, active, full_defined, dead) {
                collect_satisfiable_positive_edges(element, sat, active, full_defined, dead, out);
            }
        }
        ASTNode::Lookahead { .. } => {}
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => {
                collect_satisfiable_positive_edges(inner, sat, active, full_defined, dead, out)
            }
            ASTValue::Token(parts) => {
                if let Some(r) = referenced_rule(parts) {
                    if active.contains_key(r)
                        && !dead.contains(r)
                        && sat.get(r).copied().unwrap_or(false)
                    {
                        out.insert(r.to_string());
                    }
                }
            }
        },
    }
}

/// P1: the set of rules POSITIVELY reachable from the DECLARED ENTRY UNIVERSE over the active
/// (profile-filtered) tree with satisfiability-honest edges, with `dead` rules treated as removed
/// (⊥ satisfiability, no edges in or out). Entries not present in the active tree (or themselves
/// unsatisfiable/dead) seed nothing. PURE; deterministic (set membership only — callers order
/// output by `rule_order`/input order).
pub fn profile_entry_positively_live(
    active: &HashMap<String, ASTNode>,
    rule_order: &[String],
    full_defined: &HashSet<String>,
    entries: &[String],
    dead: &HashSet<String>,
) -> HashSet<String> {
    let sat = active_tree_satisfiability(active, rule_order, full_defined, dead);
    let mut live: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = Vec::new();
    for entry in entries {
        if active.contains_key(entry)
            && !dead.contains(entry)
            && sat.get(entry).copied().unwrap_or(false)
            && live.insert(entry.clone())
        {
            stack.push(entry.clone());
        }
    }
    while let Some(rule) = stack.pop() {
        let Some(body) = active.get(&rule) else { continue };
        let mut edges = HashSet::new();
        collect_satisfiable_positive_edges(body, &sat, active, full_defined, dead, &mut edges);
        for r in edges {
            if live.insert(r.clone()) {
                stack.push(r);
            }
        }
    }
    live
}

/// Per-rule `@emit_fact` kinds across ALL annotation surfaces (rule-level, per-branch,
/// mid-sequence) — the per-rule refinement of `collect_emitted_fact_kinds`, same complete
/// enumeration. Counting a BRANCH emission toward its whole rule is deliberate and sound in P2's
/// direction: it can only make MORE kinds producible (fewer deadness claims), never fewer.
fn emitted_fact_kinds_by_rule(annotations: &Annotations) -> HashMap<String, HashSet<String>> {
    let mut emitted: HashMap<String, HashSet<String>> = HashMap::new();
    let visit = |rule: &str, ann: &SemanticAnnotation, out: &mut HashMap<String, HashSet<String>>| {
        if let Ok(Some(SemanticRuntimeDirective::EmitFact(spec))) =
            parse_semantic_runtime_directive(ann)
        {
            out.entry(rule.to_string()).or_default().insert(spec.kind);
        }
    };
    for (rule, anns) in &annotations.semantic_annotations {
        for ann in anns {
            visit(rule, ann, &mut emitted);
        }
    }
    for (rule, branches) in &annotations.branch_semantic_annotations {
        for branch in branches {
            for ann in branch {
                visit(rule, ann, &mut emitted);
            }
        }
    }
    for (rule, branches) in &annotations.branch_mid_sequence_semantic_annotations {
        for branch in branches {
            for mid in branch {
                visit(rule, &mid.annotation, &mut emitted);
            }
        }
    }
    emitted
}

/// The rules carrying an `@import_from_library` directive on ANY annotation surface — the P2
/// degradation trigger (a live import can inject facts with no in-parse emitter).
fn library_import_rules(annotations: &Annotations) -> HashSet<String> {
    let mut rules: HashSet<String> = HashSet::new();
    let visit = |rule: &str, ann: &SemanticAnnotation, out: &mut HashSet<String>| {
        if let Ok(Some(SemanticRuntimeDirective::ImportFromLibrary(_))) =
            parse_semantic_runtime_directive(ann)
        {
            out.insert(rule.to_string());
        }
    };
    for (rule, anns) in &annotations.semantic_annotations {
        for ann in anns {
            visit(rule, ann, &mut rules);
        }
    }
    for (rule, branches) in &annotations.branch_semantic_annotations {
        for branch in branches {
            for ann in branch {
                visit(rule, ann, &mut rules);
            }
        }
    }
    for (rule, branches) in &annotations.branch_mid_sequence_semantic_annotations {
        for branch in branches {
            for mid in branch {
                visit(rule, &mid.annotation, &mut rules);
            }
        }
    }
    rules
}

/// The fact-kind a primitive call REQUIRES to be positively present for the call to be true —
/// `has_fact`/`fact_attribute_equals` always; `fact_count_at_least` only with a LITERAL count ≥ 1
/// (a dynamic or zero count requires nothing). Everything else (incl. `lacks_fact` and the
/// negative duals) requires nothing.
fn positive_call_required_kind(call: &PrimitiveCall) -> Option<String> {
    match call.name.as_str() {
        "has_fact" | "fact_attribute_equals" | "latest_fact_attribute_equals" => call.args.first().and_then(literal_fact_kind),
        // A number of a kind is at least 1 only where a fact of the kind stands (`.135`), as a count is.
        "fact_count_at_least" | FACT_NUMBER_AT_LEAST => match call.args.get(1) {
            Some(PredicateValue::IntLit(n)) if *n >= 1 => {
                call.args.first().and_then(literal_fact_kind)
            }
            _ => None,
        },
        _ => None,
    }
}

/// The fact-kinds a predicate expression REQUIRES positively present for the WHOLE expression to
/// be true — the sound propositional core: And = union, Or = INTERSECTION (a kind is required
/// only if every disjunct requires it), Not/Compare/In = nothing (negation flips truth, and a
/// comparison's semantics are not modelled — never false-accuse).
fn required_positive_kinds_in_expr(expr: &PredicateExpr) -> std::collections::BTreeSet<String> {
    match expr {
        PredicateExpr::Call(call) => positive_call_required_kind(call).into_iter().collect(),
        PredicateExpr::Not(_) => Default::default(),
        PredicateExpr::And(a, b) => {
            let mut out = required_positive_kinds_in_expr(a);
            out.extend(required_positive_kinds_in_expr(b));
            out
        }
        PredicateExpr::Or(a, b) => {
            let a = required_positive_kinds_in_expr(a);
            let b = required_positive_kinds_in_expr(b);
            a.intersection(&b).cloned().collect()
        }
        PredicateExpr::Compare { .. } | PredicateExpr::In { .. } | PredicateExpr::InWords { .. } => Default::default(),
    }
}

/// Per-rule REQUIRED positive gate kinds from RULE-LEVEL `@predicate`s only (every derivation of
/// the rule must pass a rule-level predicate; a branch-level predicate kills only its branch, so
/// counting it rule-wide would falsely brand an escape-carrying rule dead — deliberately
/// excluded). Handles both the inline-expression form and the structured
/// `{name: has_fact, args: [...]}` form, mirroring `consulted_kinds_in_predicate`.
fn rule_level_required_positive_gate_kinds(
    annotations: &Annotations,
) -> HashMap<String, std::collections::BTreeSet<String>> {
    let mut gates: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
    for (rule, anns) in &annotations.semantic_annotations {
        for ann in anns {
            let Ok(Some(SemanticRuntimeDirective::Predicate(spec))) =
                parse_semantic_runtime_directive(ann)
            else {
                continue;
            };
            if !spec.is_gate() {
                continue;
            }
            let mut kinds: std::collections::BTreeSet<String> = Default::default();
            if let Ok(expr) = parse_predicate_expression(&spec.name) {
                kinds.extend(required_positive_kinds_in_expr(&expr));
            }
            let scalar_arg = |v: &super::UnifiedSemanticValue| match v {
                super::UnifiedSemanticValue::String(s)
                | super::UnifiedSemanticValue::Identifier(s) => Some(s.clone()),
                _ => None,
            };
            match spec.name.trim() {
                "has_fact" | "fact_attribute_equals" | "latest_fact_attribute_equals" => {
                    kinds.extend(spec.args.first().and_then(scalar_arg));
                }
                "fact_count_at_least" | FACT_NUMBER_AT_LEAST => {
                    let literal_min_one = matches!(
                        spec.args.get(1),
                        Some(super::UnifiedSemanticValue::Number(n))
                            if n.trim().parse::<i64>().is_ok_and(|v| v >= 1)
                    );
                    if literal_min_one {
                        kinds.extend(spec.args.first().and_then(scalar_arg));
                    }
                }
                _ => {}
            }
            if !kinds.is_empty() {
                gates.entry(rule.clone()).or_default().extend(kinds);
            }
        }
    }
    gates
}

/// Does a MANDATORY descent of `node` force a rule outside `live_now` (dead, pruned, or
/// entry-unreachable — no derivation can render it)? The `mandatory_node_gated` algebra: Or is
/// forced iff EVERY alternative is (any clean alternative is an escape), Sequence iff ANY element
/// is, a min-0 quantifier never (skippable), a lookahead never (renders nothing). References to
/// rules defined in NO tree are external/include — never forcing. Returns the first forcing
/// referenced rule (deterministic: body walk order) for the reason string.
fn mandatory_forces_non_live(
    node: &ASTNode,
    live_now: &HashSet<String>,
    full_defined: &HashSet<String>,
) -> Option<String> {
    match node {
        ASTNode::Or { alternatives } => {
            let mut first: Option<String> = None;
            for alt in alternatives {
                match mandatory_forces_non_live(alt, live_now, full_defined) {
                    Some(r) => {
                        if first.is_none() {
                            first = Some(r);
                        }
                    }
                    None => return None,
                }
            }
            first
        }
        ASTNode::Sequence { elements } => elements
            .iter()
            .find_map(|e| mandatory_forces_non_live(e, live_now, full_defined)),
        ASTNode::Quantified { element, quantifier } => {
            if parse_quantifier_bounds(quantifier).is_some_and(|(min, _)| min >= 1) {
                mandatory_forces_non_live(element, live_now, full_defined)
            } else {
                None
            }
        }
        ASTNode::Lookahead { .. } => None,
        ASTNode::Atom { value } => match value {
            ASTValue::Node(inner) => mandatory_forces_non_live(inner, live_now, full_defined),
            ASTValue::Token(parts) => match referenced_rule(parts) {
                Some(r) if full_defined.contains(r) && !live_now.contains(r) => Some(r.to_string()),
                _ => None,
            },
        },
    }
}

/// P2 composed with P1, then the classification of a residual `UNKNOWN` set. See the section
/// comment above for the design + soundness boundaries. `active`/`rule_order` = the
/// profile-filtered tree; `full_defined` = the PRE-filter rule names (so pruned vs external
/// references are distinguished); `entries` = the declared entry universe; `unknown` = the cert
/// report's residual (classified in its given order). PURE; deterministic.
pub fn classify_profile_residual(
    active: &HashMap<String, ASTNode>,
    rule_order: &[String],
    full_defined: &HashSet<String>,
    entries: &[String],
    annotations: Option<&Annotations>,
    unknown: &[String],
) -> ProfileResidualClassification {
    let no_dead: HashSet<String> = HashSet::new();
    let live0 = profile_entry_positively_live(active, rule_order, full_defined, entries, &no_dead);

    let degraded_inert = annotations
        .map(|ann| library_import_rules(ann).iter().any(|r| live0.contains(r)))
        .unwrap_or(false);

    // The composed P1+P2 fixpoint (skipped entirely when degraded or annotation-free — P2 then
    // claims nothing and `live_final == live0`).
    let mut dead_reason: std::collections::BTreeMap<String, String> = Default::default();
    let mut live_final = live0.clone();
    if !degraded_inert {
        if let Some(annotations) = annotations {
            let gate_kinds = rule_level_required_positive_gate_kinds(annotations);
            let emitted_by_rule = emitted_fact_kinds_by_rule(annotations);
            if !gate_kinds.is_empty() {
                loop {
                    let dead_set: HashSet<String> = dead_reason.keys().cloned().collect();
                    let live_now = profile_entry_positively_live(
                        active,
                        rule_order,
                        full_defined,
                        entries,
                        &dead_set,
                    );
                    let producible: HashSet<&String> = live_now
                        .iter()
                        .filter_map(|r| emitted_by_rule.get(r))
                        .flatten()
                        .collect();
                    // Only the DIRECT gate check is needed here: a rule whose mandatory descent
                    // forces a dead rule is unsatisfiable once the dead rule is ⊥, so the next
                    // live recomputation drops it (and everything reachable only through it)
                    // automatically — the satisfiability composition IS the mandatory algebra's
                    // dual. The mandatory-descent walk is used for ATTRIBUTION at classification
                    // time (naming the forcing rule), never as a second deadness mechanism.
                    let mut changed = false;
                    for rule in rule_order {
                        if !live_now.contains(rule) || dead_reason.contains_key(rule) {
                            continue;
                        }
                        if let Some(kind) = gate_kinds
                            .get(rule)
                            .and_then(|ks| ks.iter().find(|k| !producible.contains(k)))
                        {
                            dead_reason
                                .insert(rule.clone(), format!("gate kind '{kind}' unproducible"));
                            changed = true;
                        }
                    }
                    if !changed {
                        live_final = live_now;
                        break;
                    }
                }
            }
        }
    }

    let mut profile_entry_unreachable = Vec::new();
    let mut store_unproducible = Vec::new();
    let mut genuine = Vec::new();
    for rule in unknown {
        if !live0.contains(rule) {
            profile_entry_unreachable.push(rule.clone());
        } else if let Some(reason) = dead_reason.get(rule) {
            store_unproducible.push((rule.clone(), reason.clone()));
        } else if !live_final.contains(rule) {
            // Dead by the store fixpoint's cascade — attribute the mechanism: name the mandatory
            // reference that forces a non-live rule when there is one (the
            // `known_unscoped_block_type_identifier := checked_type_identifier …` shape), else the
            // rule lost its only reach path through a dead carrier (stranded).
            let reason = active
                .get(rule)
                .and_then(|body| mandatory_forces_non_live(body, &live_final, full_defined))
                .map(|via| format!("mandatory descent forces '{via}'"))
                .unwrap_or_else(|| "stranded by the store fixpoint".to_string());
            store_unproducible.push((rule.clone(), reason));
        } else {
            genuine.push(rule.clone());
        }
    }
    ProfileResidualClassification {
        entries: entries.to_vec(),
        degraded_inert,
        profile_entry_unreachable,
        store_unproducible,
        genuine,
    }
}

/// VERILOG-2005-PROFILE.6.7 (proof gathering, per-profile): the set of active rules covered by a
/// VERIFIED PER-PROFILE proof — each proposed by `classify_profile_residual` (P1 profile-entry
/// unreachability + P2 unproducible-store-gate fixpoint) AND independently re-confirmed by
/// `verify_profile_certificate`. This is the profile-scoped analogue of
/// `gather_verified_proof_covered_rules`: under a dialect profile, a rule stranded by the pruning of
/// every context that could reach it (or dead under the store fixpoint) is provably never-witnessed,
/// but the profile-agnostic whole-rule proofs cannot say so (`reachable_rules` promotes such a
/// stranded rule to its own secondary root). SOUND because a rule NOT positively reachable from any
/// declared entry — or dead under the store fixpoint — can never be exercised by an accepted parse,
/// so the transactional witness primitive correctly never records it. The classification quantifies
/// over the DECLARED ENTRY UNIVERSE `entries`, so the entry-relative cohort (`library_text`, …) is
/// NEVER falsely branded dead. PURE + deterministic (set membership; the caller need not order). A
/// proposed rule whose certificate fails re-verify is a LINTER BUG — returned in `failures`, never
/// silently covered.
pub fn gather_verified_profile_proof_covered_rules(
    active: &HashMap<String, ASTNode>,
    rule_order: &[String],
    full_defined: &HashSet<String>,
    entries: &[String],
    annotations: Option<&Annotations>,
    profile: &str,
) -> (HashSet<String>, Vec<String>) {
    let mut covered = HashSet::new();
    let mut failures = Vec::new();
    // Classify the WHOLE active rule set (pass `rule_order` as the candidate universe): P1-dead rules
    // land in `profile_entry_unreachable`, store-fixpoint-dead in `store_unproducible`, the rest in
    // `genuine` (never covered here). The store fixpoint itself is grammar-global — independent of
    // this candidate list.
    let classification =
        classify_profile_residual(active, rule_order, full_defined, entries, annotations, rule_order);
    for rule in &classification.profile_entry_unreachable {
        let cert = WellformednessCertificate::ProfileEntryUnreachable {
            rule: rule.clone(),
            profile: profile.to_string(),
            entries: entries.to_vec(),
        };
        match verify_profile_certificate(active, rule_order, full_defined, entries, annotations, &cert)
        {
            Ok(()) => {
                covered.insert(rule.clone());
            }
            Err(e) => failures
                .push(format!("profile-entry-unreachable proof for '{rule}' failed re-verify: {e}")),
        }
    }
    for (rule, reason) in &classification.store_unproducible {
        let cert = WellformednessCertificate::ProfileUnproducibleGate {
            rule: rule.clone(),
            profile: profile.to_string(),
            reason: reason.clone(),
        };
        match verify_profile_certificate(active, rule_order, full_defined, entries, annotations, &cert)
        {
            Ok(()) => {
                covered.insert(rule.clone());
            }
            Err(e) => failures
                .push(format!("profile-unproducible-gate proof for '{rule}' failed re-verify: {e}")),
        }
    }
    (covered, failures)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_ref(name: &str) -> ASTNode {
        ASTNode::Atom {
            value: ASTValue::Token(vec![
                TokenValue::String("rule_reference".into()),
                TokenValue::String(name.into()),
            ]),
        }
    }
    fn token(kind: &str, value: &str) -> ASTNode {
        ASTNode::Atom {
            value: ASTValue::Token(vec![
                TokenValue::String(kind.into()),
                TokenValue::String(value.into()),
            ]),
        }
    }
    fn seq(elems: Vec<ASTNode>) -> ASTNode {
        ASTNode::Sequence { elements: elems }
    }
    fn or(alts: Vec<ASTNode>) -> ASTNode {
        ASTNode::Or { alternatives: alts }
    }
    fn quant(element: ASTNode, q: &str) -> ASTNode {
        ASTNode::Quantified { element: Box::new(element), quantifier: q.to_string() }
    }
    fn look(element: ASTNode, positive: bool) -> ASTNode {
        ASTNode::Lookahead { element: Box::new(element), positive }
    }
    fn sem_named(name: &str, value: crate::ast_pipeline::UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: name.to_string(),
            ast: crate::ast_pipeline::UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value,
            },
        }
    }
    fn emit_fact_ann(kind: &str) -> SemanticAnnotation {
        use crate::ast_pipeline::{UnifiedSemanticProperty as P, UnifiedSemanticValue as V};
        sem_named(
            "emit_fact",
            V::Object(vec![
                P { key: "kind".into(), value: V::Identifier(kind.into()) },
                P { key: "name".into(), value: V::RuleReference("$1".into()) },
            ]),
        )
    }
    fn predicate_ann(expr: &str) -> SemanticAnnotation {
        sem_named("predicate", crate::ast_pipeline::UnifiedSemanticValue::String(expr.into()))
    }
    fn profiles_ann(list: &str) -> SemanticAnnotation {
        // payload_text() returns the `canonical` string for a Structured AST; parse_semantic_string_list
        // parses `[a, b]`-style lists from it.
        SemanticAnnotation::Named {
            name: "profiles".to_string(),
            ast: crate::ast_pipeline::UnifiedSemanticAST::Structured {
                canonical: list.to_string(),
                value: crate::ast_pipeline::UnifiedSemanticValue::String(list.to_string()),
            },
        }
    }

    #[test]
    fn profile_orphan_certificate_verifies_and_rejects() {
        // GRAMMAR-WELLFORMED.G.2.1b: a profile-orphan certificate re-verifies; a bogus one is REJECTED.
        // base := variant (untagged → present under all profiles); variant @profiles [sv_2023];
        // dummy @profiles [sv_2017] (puts sv_2017 in the universe). Under sv_2017 base references the
        // absent variant → base is a profile orphan under sv_2017; under sv_2023 it is satisfiable.
        let mut g = HashMap::new();
        g.insert("base".into(), rule_ref("variant"));
        g.insert("variant".into(), token("string", "=="));
        g.insert("dummy".into(), token("string", "d"));
        let order: Vec<String> = vec!["base".into(), "variant".into(), "dummy".into()];
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("variant".into(), vec![profiles_ann("[sv_2023]")]);
        ann.semantic_annotations.insert("dummy".into(), vec![profiles_ann("[sv_2017]")]);
        let cert =
            WellformednessCertificate::ProfileOrphan { rule: "base".into(), profile: "sv_2017".into() };
        assert!(
            verify_wellformedness_certificate(&g, &order, Some(&ann), &cert).is_ok(),
            "valid profile-orphan certificate must verify: {:?}",
            verify_wellformedness_certificate(&g, &order, Some(&ann), &cert)
        );
        // bogus: base is satisfiable under sv_2023 (variant present) → not an orphan there → rejected.
        let bogus = WellformednessCertificate::ProfileOrphan {
            rule: "base".into(),
            profile: "sv_2023".into(),
        };
        assert!(
            verify_wellformedness_certificate(&g, &order, Some(&ann), &bogus).is_err(),
            "claiming an orphan under a profile where the rule IS satisfiable must be rejected"
        );
    }

    // ── ENGINE-UNIVERSAL-SERVICES.46 (b) — the profile-gated lookahead arm ────────────────────────
    //
    // Every arm below is a ONE-DIFFERENCE pair against the finding case, so a green verdict cannot
    // come from a detector that says "found" (or "clean") to everything. The RED direction is the
    // finding; the GREEN direction changes exactly one thing and must go silent.

    /// Build the founding shape: `referrer := lit !gated` with `gated` restricted to `["wide"]`,
    /// in a two-profile universe. `referrer` is universal, so it is live under BOTH profiles while
    /// `gated` is absent under `narrow` — which is the whole defect.
    /// `gated_profiles = None` leaves `gated` genuinely UNGATED — the honest spelling of "the gate
    /// removed". `.46` (d): the control below used to spell that as `[wide, narrow]`, i.e. a gate
    /// admitting every DECLARED profile, which stopped being gate-free the moment (c) added the
    /// undeclared-profile sentinel to the universe. Under an undeclared spelling a rule gated to
    /// every declared profile is still ABSENT, so the arm fired and the control went RED.
    fn gated_lookahead_fixture(
        positive: bool,
        gated_profiles: Option<&str>,
        referrer_profiles: Option<&str>,
    ) -> (HashMap<String, ASTNode>, Vec<String>, Annotations) {
        let mut g = HashMap::new();
        g.insert(
            "referrer".into(),
            seq(vec![token("string", "x"), look(rule_ref("gated"), positive)]),
        );
        g.insert("gated".into(), token("string", "'"));
        g.insert("other".into(), token("string", "o"));
        let order: Vec<String> = vec!["referrer".into(), "gated".into(), "other".into()];
        let mut ann = Annotations::default();
        if let Some(gp) = gated_profiles {
            ann.semantic_annotations
                .insert("gated".into(), vec![profiles_ann(gp)]);
        }
        // Puts `narrow` in the declared universe without gating anything the fixture depends on.
        ann.semantic_annotations
            .insert("other".into(), vec![profiles_ann("[narrow]")]);
        if let Some(p) = referrer_profiles {
            ann.semantic_annotations
                .insert("referrer".into(), vec![profiles_ann(p)]);
        }
        (g, order, ann)
    }

    fn run_gated_lookahead_detector(
        g: &HashMap<String, ASTNode>,
        order: &[String],
        ann: &Annotations,
    ) -> Vec<WellformednessIssue> {
        let (rule_profiles, all_profiles) = extract_profile_context(ann);
        detect_profile_gated_lookaheads(g, order, &rule_profiles, &all_profiles)
    }

    #[test]
    fn a_negative_lookahead_on_a_gated_rule_is_reported_under_the_profile_that_gates_it() {
        // RED — the founding case. `referrer` is live under `narrow`; `gated` is not; `!gated` is
        // therefore vacuous there, so the NARROWER profile accepts more.
        let (g, order, ann) = gated_lookahead_fixture(false, Some("[wide]"), None);
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        // ⭐ TWO findings, and the SECOND is the point of `.46` (d). `.46` (c) added the
        // undeclared-profile sentinel to the universe, so a rule gated to `[wide]` is vacuous BOTH
        // under `narrow` AND under an undeclared spelling — a real runtime state that no
        // enumeration of declared profiles contains. This arm asserted `1` until (d); it was RED on
        // HEAD for a whole commit, because no gate in this repository runs the crate's unit tests.
        assert_eq!(issues.len(), 2, "expected the declared AND the sentinel finding, got: {issues:?}");
        let profiles: Vec<&str> = issues
            .iter()
            .map(|i| match i {
                WellformednessIssue::ProfileGatedLookahead { profile, .. } => profile.as_str(),
                other => panic!("wrong issue variant: {other:?}"),
            })
            .collect();
        assert!(profiles.contains(&"narrow"), "the declared gating profile must report: {profiles:?}");
        assert!(
            profiles.contains(&UNDECLARED_PROFILE_SENTINEL),
            "the undeclared-profile state must report — it is where EVERY gated rule vanishes at              once: {profiles:?}"
        );
        // Reported under the profile that GATES the target, never under the one that keeps it.
        assert!(!profiles.contains(&"wide"), "must NOT report where the target is live: {profiles:?}");
        let declared = issues
            .iter()
            .find(|i| matches!(i, WellformednessIssue::ProfileGatedLookahead { profile, .. } if profile == "narrow"))
            .expect("the declared-profile finding");
        match declared {
            WellformednessIssue::ProfileGatedLookahead {
                rule,
                target,
                positive,
                target_profiles,
                ..
            } => {
                assert_eq!(rule, "referrer");
                assert_eq!(target, "gated");
                assert!(!positive, "the founding case is the NEGATIVE polarity");
                // ⛔ `.46` (d): (c) set this to `Vec::new()` for the negative polarity, so every
                // note rendered `(declared: [])` — the guarded rule declared under NO profile,
                // which is exactly the fact an auditor is reading the note to learn.
                assert_eq!(target_profiles, &vec!["wide".to_string()]);
            }
            other => panic!("wrong issue variant: {other:?}"),
        }
        // The message must NAME the inversion, since the message is the whole product for a
        // report-only arm — a finding a reader cannot act on is a finding that gets ignored.
        let msg = declared.message();
        assert!(msg.contains("VACUOUSLY"), "message must name the mechanism: {msg}");
        assert!(
            msg.contains("never DELETE a CONSTRAINT"),
            "message must name the invariant IN ITS TRUE FORM — the blunter 'never ADD strings'              version is false of a SELECTION dispatcher, measured by `.46` (d): {msg}"
        );
        assert!(
            msg.contains("declared under: [\"wide\"]"),
            "the note must say which profiles DO declare the guarded rule: {msg}"
        );
    }

    #[test]
    fn the_same_shape_with_the_gate_removed_is_silent() {
        // GREEN control, ONE difference: `gated` carries NO `@profiles` at all. If this still
        // reported, the detector would be keying on "there is a lookahead" rather than on the gate.
        //
        // ⛔⛔ `.46` (d) — THIS CONTROL SPELLED "GATE REMOVED" AS `[wide, narrow]`, i.e. A GATE
        // ADMITTING EVERY DECLARED PROFILE, AND THAT STOPPED BEING GATE-FREE WHEN (c) LANDED.
        // (c) added the undeclared-profile sentinel to the universe; a rule gated to every
        // DECLARED profile is still ABSENT under an UNDECLARED spelling, so the arm fired and the
        // control went RED. The finding was correct and the control's premise was wrong — the
        // cheapest remedy would have been to relax the assertion to "1 finding", which would have
        // retired the only arm proving the detector keys on the gate. The intended remedy is to
        // spell gate-free as gate-free, and the `[wide, narrow]` case is pinned on its own below.
        let (g, order, ann) = gated_lookahead_fixture(false, None, None);
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        assert!(issues.is_empty(), "gate removed ⇒ nothing to report, got: {issues:?}");
    }

    #[test]
    fn a_gate_admitting_every_declared_profile_still_fires_under_the_undeclared_sentinel() {
        // `.46` (d) — the case the "gate removed" control used to occupy, now pinned for what it
        // actually is rather than mistaken for gate-free. `gated` is admitted to BOTH declared
        // profiles, so no DECLARED profile can exhibit the vacuity — and an UNDECLARED spelling
        // still can, because `@profiles` is a set of positive declarations and no such set can
        // name its own complement. Exactly one finding, and it is the sentinel's.
        let (g, order, ann) = gated_lookahead_fixture(false, Some("[wide, narrow]"), None);
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        assert_eq!(issues.len(), 1, "only the undeclared state can be vacuous here, got: {issues:?}");
        match &issues[0] {
            WellformednessIssue::ProfileGatedLookahead { profile, target_profiles, .. } => {
                assert_eq!(profile, UNDECLARED_PROFILE_SENTINEL);
                assert_eq!(target_profiles, &vec!["narrow".to_string(), "wide".to_string()]);
            }
            other => panic!("wrong issue variant: {other:?}"),
        }
    }

    #[test]
    fn a_referrer_gated_to_the_same_profiles_as_its_subject_is_silent() {
        // GREEN control, ONE difference: the REFERRER is restricted to the profiles where the
        // subject is live. Then there is no profile in which the referrer runs and the subject is
        // absent — which is exactly the "restrict the referring rule" half of the fix the message
        // suggests, so this arm proves the suggested fix actually works.
        let (g, order, ann) = gated_lookahead_fixture(false, Some("[wide]"), Some("[wide]"));
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        assert!(issues.is_empty(), "referrer confined to the subject's profiles ⇒ silent, got: {issues:?}");
    }

    #[test]
    fn a_positive_lookahead_on_a_gated_rule_is_a_note_not_an_error() {
        // The other polarity. `&gated` on a gated subject always FAILS ⇒ the path is dead ⇒ the
        // profile gets NARROWER, which is monotonic. Counted (it is the same conflation seen from
        // the other side) but worded as a NOTE, and it must NOT claim the inversion.
        let (g, order, ann) = gated_lookahead_fixture(true, Some("[wide]"), None);
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        assert_eq!(issues.len(), 1, "expected exactly one finding, got: {issues:?}");
        assert!(
            matches!(&issues[0], WellformednessIssue::ProfileGatedLookahead { positive: true, .. }),
            "polarity must be carried through: {:?}",
            issues[0]
        );
        let msg = issues[0].message();
        assert!(msg.contains("NOTE"), "the positive polarity is a NOTE: {msg}");
        assert!(
            !msg.contains("well-formedness ERROR"),
            "a monotonic finding must not be worded as the soundness inversion: {msg}"
        );
    }

    #[test]
    fn an_ungated_grammar_produces_nothing_even_with_negative_lookaheads() {
        // GREEN control for the whole class: no `@profiles` anywhere ⇒ an empty profile universe ⇒
        // the arm cannot fire. Guards against a detector that reports on lookaheads alone.
        let mut g = HashMap::new();
        g.insert(
            "referrer".into(),
            seq(vec![token("string", "x"), look(rule_ref("gated"), false)]),
        );
        g.insert("gated".into(), token("string", "'"));
        let order: Vec<String> = vec!["referrer".into(), "gated".into()];
        let ann = Annotations::default();
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        assert!(issues.is_empty(), "no @profiles ⇒ no finding, got: {issues:?}");
    }

    #[test]
    fn a_lookahead_nested_under_a_quantifier_is_still_found() {
        // The SV population is not flat: the positive site this arm found in `class_scope_type`
        // sits at `root/s2/q/s3`, i.e. under a quantifier. A walker that only looked at a rule's
        // top-level sequence would have missed it, and the hand count did.
        let mut g = HashMap::new();
        g.insert(
            "referrer".into(),
            quant(seq(vec![token("string", "x"), look(rule_ref("gated"), false)]), "*"),
        );
        g.insert("gated".into(), token("string", "'"));
        g.insert("other".into(), token("string", "o"));
        let order: Vec<String> = vec!["referrer".into(), "gated".into(), "other".into()];
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("gated".into(), vec![profiles_ann("[wide]")]);
        ann.semantic_annotations.insert("other".into(), vec![profiles_ann("[narrow]")]);
        let issues = run_gated_lookahead_detector(&g, &order, &ann);
        // Two, for the same reason as the founding arm: `narrow` plus the undeclared sentinel.
        // What this arm is actually about is the PATH, and both findings must carry it.
        assert_eq!(issues.len(), 2, "a nested lookahead must be found, got: {issues:?}");
        for issue in &issues {
            match issue {
                WellformednessIssue::ProfileGatedLookahead { node_path, .. } => {
                    assert_eq!(node_path, "root/q/s1", "the path must locate the lookahead: {node_path}")
                }
                other => panic!("wrong issue variant: {other:?}"),
            }
        }
    }

    #[test]
    fn lookahead_only_rule_is_proof_covered_and_checker_rejects_bogus() {
        // RTL-FE-CLOSURE.5.1.1: a rule referenced ONLY inside a negative lookahead is structurally
        // reachable but POSITIVELY-UNREACHABLE — it can never be positively entered, so the witness
        // primitive can never record it; its non-witnessing is a SOUND proof (covered_by_proof),
        // mirroring rtl_frontend's `port_direction_token`. Shape:
        //   list := item ( sep !stop item )*    (stop appears ONLY under `!`)
        let mut g = HashMap::new();
        g.insert(
            "list".into(),
            seq(vec![
                rule_ref("item"),
                quant(
                    seq(vec![rule_ref("sep"), look(rule_ref("stop"), false), rule_ref("item")]),
                    "*",
                ),
            ]),
        );
        g.insert("item".into(), token("string", "id"));
        g.insert("sep".into(), token("string", ","));
        g.insert("stop".into(), token("string", "X"));
        let order: Vec<String> =
            vec!["list".into(), "item".into(), "sep".into(), "stop".into()];

        // `stop` is structurally reachable (via the lookahead edge) but NOT positively reachable.
        assert!(reachable_rules(&g, &order).contains("stop"));
        assert!(!positively_reachable_rules(&g, &order).contains("stop"));
        // ...while every positively-used rule IS positively reachable.
        for r in ["list", "item", "sep"] {
            assert!(
                positively_reachable_rules(&g, &order).contains(r),
                "{r} is used positively and must be positively reachable"
            );
        }

        // The detector surfaces exactly `stop`; the proof-gather puts it (and only it) in the proof set.
        assert_eq!(detect_lookahead_only_rules(&g, &order), vec!["stop".to_string()]);
        let (proof, fails) = gather_verified_proof_covered_rules(&g, &order);
        assert!(fails.is_empty(), "no proof should fail re-verify: {fails:?}");
        assert!(proof.contains("stop"), "lookahead-only `stop` must be proof-covered");
        assert!(!proof.contains("item"), "a positively-used rule is NOT proof-covered");

        // The checker re-verifies a valid certificate and REJECTS a bogus one (a positively-reachable
        // rule claimed lookahead-only) — soundness: the proof bucket can never be gamed.
        let cert = WellformednessCertificate::LookaheadOnlyRule { rule: "stop".into() };
        assert!(verify_wellformedness_certificate(&g, &order, None, &cert).is_ok());
        let bogus = WellformednessCertificate::LookaheadOnlyRule { rule: "item".into() };
        assert!(
            verify_wellformedness_certificate(&g, &order, None, &bogus).is_err(),
            "claiming a positively-reachable rule is lookahead-only must be rejected"
        );
    }

    #[test]
    fn rule_used_both_positively_and_in_lookahead_is_not_lookahead_only() {
        // SOUNDNESS guard: a rule used BOTH positively AND inside a lookahead is positively
        // reachable, so it must NOT be proof-classified (it can and must still be witnessed). This
        // is what stops the proof bucket from ever masking a real witness. Shape:
        //   r := dir ( sep !dir item )*   (`dir` is the first positive element AND the guard)
        let mut g = HashMap::new();
        g.insert(
            "r".into(),
            seq(vec![
                rule_ref("dir"),
                quant(
                    seq(vec![rule_ref("sep"), look(rule_ref("dir"), false), rule_ref("item")]),
                    "*",
                ),
            ]),
        );
        g.insert("dir".into(), token("string", "in"));
        g.insert("sep".into(), token("string", ","));
        g.insert("item".into(), token("string", "id"));
        let order: Vec<String> = vec!["r".into(), "dir".into(), "sep".into(), "item".into()];
        assert!(positively_reachable_rules(&g, &order).contains("dir"));
        assert!(detect_lookahead_only_rules(&g, &order).is_empty());
        let (proof, _) = gather_verified_proof_covered_rules(&g, &order);
        assert!(
            !proof.contains("dir"),
            "a rule used both positively and in a lookahead must NOT be proof-covered"
        );
    }

    #[test]
    fn detects_unbound_fact_kind_but_not_bound_one() {
        // GRAMMAR-WELLFORMED.F1: a @predicate consulting a fact-kind no @emit_fact emits is a
        // binding-before-use defect; one whose kind IS emitted is clean.
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("producer".into(), vec![emit_fact_ann("type_name")]);
        ann.semantic_annotations
            .insert("good".into(), vec![predicate_ann("has_fact(type_name, head)")]);
        ann.semantic_annotations
            .insert("bad".into(), vec![predicate_ann("has_fact(nonexistent_kind, head)")]);
        let issues = detect_unbound_fact_kinds(&ann);
        assert!(
            issues.iter().any(|i| matches!(i,
                WellformednessIssue::UnboundFactKind { rule, kind, .. }
                if rule == "bad" && kind == "nonexistent_kind")),
            "must flag the consulted-but-never-emitted fact-kind: {issues:?}"
        );
        assert!(
            !issues.iter().any(|i| matches!(i,
                WellformednessIssue::UnboundFactKind { kind, .. } if kind == "type_name")),
            "must NOT flag a kind that IS emitted by some @emit_fact: {issues:?}"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: a number question reads two kinds, and a region kind that nothing emits is as
    /// unbound as a fact kind that nothing emits: the number would silently be a plain count.
    #[test]
    fn a_number_question_consults_its_region_kind_too() {
        use crate::ast_pipeline::{UnifiedSemanticProperty as P, UnifiedSemanticValue as V};
        let question = |name: &str, region: &str, phase: &str| {
            sem_named(
                "predicate",
                V::Object(vec![
                    P { key: "name".into(), value: V::Identifier(name.into()) },
                    P {
                        key: "args".into(),
                        value: V::Array(vec![
                            V::Identifier("thing".into()),
                            V::RuleReference("value".into()),
                            V::Identifier(region.into()),
                        ]),
                    },
                    P { key: "phase".into(), value: V::Identifier(phase.into()) },
                ]),
            )
        };
        let mut ann = Annotations::default();
        ann.semantic_annotations
            .insert("producer".into(), vec![emit_fact_ann("thing"), emit_fact_ann("other")]);
        ann.semantic_annotations
            .insert("good".into(), vec![question("fact_number_at_least", "other", "post")]);
        ann.semantic_annotations
            .insert("bad".into(), vec![question("fact_number_at_least", "numbring", "post")]);
        ann.semantic_annotations
            .insert("bad_ahead".into(), vec![question("fact_number_from_here_at_least", "numbring", "final")]);
        let flagged: Vec<(String, String)> = detect_unbound_fact_kinds(&ann)
            .into_iter()
            .filter_map(|issue| match issue {
                WellformednessIssue::UnboundFactKind { rule, kind, .. } => Some((rule, kind)),
                _ => None,
            })
            .collect();
        assert_eq!(
            flagged,
            vec![
                ("bad".to_string(), "numbring".to_string()),
                ("bad_ahead".to_string(), "numbring".to_string()),
            ]
        );
    }

    #[test]
    fn unbound_fact_kind_skips_dynamic_kinds_and_finds_branch_emitters() {
        // (a) a dynamic (arg-ref) kind is conservatively skipped — never false-accused.
        // (b) an emitter living in a BRANCH-level annotation still counts (complete enumeration).
        let mut ann = Annotations::default();
        ann.branch_semantic_annotations
            .insert("producer".into(), vec![vec![emit_fact_ann("class_name")]]);
        ann.semantic_annotations.insert(
            "consumer".into(),
            vec![
                predicate_ann("has_fact(class_name, head)"), // bound by the branch emitter -> clean
                predicate_ann("has_fact($k, head)"),         // dynamic kind -> skipped
            ],
        );
        let issues = detect_unbound_fact_kinds(&ann);
        assert!(
            issues.is_empty(),
            "branch-level emitter must satisfy the consult; dynamic kind must be skipped: {issues:?}"
        );
    }

    #[test]
    fn detects_profile_orphan_dangling_under_profile() {
        // base := variant ; `variant` is @profiles ["sv_2023"] only. Under sv_2017 `base`
        // (untagged → present) references the removed `variant` → present-but-unsatisfiable =
        // a @profiles orphan (the binary_module_path_operator canary, reduced).
        let mut g = HashMap::new();
        g.insert("base".into(), rule_ref("variant"));
        g.insert("variant".into(), token("string", "=="));
        let order: Vec<String> = vec!["base".into(), "variant".into()];
        let mut profiles: HashMap<String, Vec<String>> = HashMap::new();
        profiles.insert("variant".into(), vec!["sv_2023".into()]);
        let all = vec!["sv_2017".into(), "sv_2023".into()];
        let issues = detect_profile_orphans(&g, &order, &profiles, &all);
        assert!(
            issues.iter().any(|i| matches!(i, WellformednessIssue::ProfileOrphan { rule, profile, suggested_profiles }
                if rule == "base" && profile == "sv_2017" && suggested_profiles == &vec!["sv_2023".to_string()])),
            "base must be flagged a profile orphan under sv_2017 WITH the derived fix-suggestion @profiles:[sv_2023] (ANNOTATION-COMPOSITION.4): {issues:?}"
        );
        assert!(
            !issues.iter().any(|i| matches!(i, WellformednessIssue::ProfileOrphan { profile, .. } if profile == "sv_2023")),
            "no orphan under sv_2023 (variant is present there): {issues:?}"
        );
    }

    #[test]
    fn derive_rule_profiles_computes_satisfiable_set_per_rule() {
        // base := variant ; variant @profiles [sv_2023] ; universal := <terminal> (untagged).
        let mut g = HashMap::new();
        g.insert("base".into(), rule_ref("variant"));
        g.insert("variant".into(), token("string", "=="));
        g.insert("universal".into(), token("string", "x"));
        let order: Vec<String> = vec!["base".into(), "variant".into(), "universal".into()];
        let mut profiles: HashMap<String, Vec<String>> = HashMap::new();
        profiles.insert("variant".into(), vec!["sv_2023".into()]);
        let all = vec!["sv_2017".into(), "sv_2023".into()];
        let derived = derive_rule_profiles(&g, &order, &profiles, &all);
        // variant is tagged sv_2023 → satisfiable only there; base references it → likewise only sv_2023.
        assert_eq!(derived.get("variant"), Some(&vec!["sv_2023".to_string()]));
        assert_eq!(derived.get("base"), Some(&vec!["sv_2023".to_string()]));
        // a plain-terminal untagged rule is satisfiable under both profiles.
        assert_eq!(
            derived.get("universal"),
            Some(&vec!["sv_2017".to_string(), "sv_2023".to_string()])
        );
    }

    // SV-CORPUS-GRAD.13e.11 (a) — BRANCH-level profile satisfiability. Two-sided by design: the
    // founding defect is that the RULE-level set says "live" for a rule whose branch is dead, so the
    // tests pin BOTH that a dead branch reads dead AND that its live siblings still read live.

    #[test]
    fn derive_branch_profiles_separates_a_dead_branch_from_its_live_siblings() {
        // The `module_declaration_sv_2017` shape, reduced: an untagged rule with three top-level
        // alternatives, exactly ONE of which references a profile-gated rule as a MANDATORY element.
        //   host := plain | seq( plain , gated ) | plain
        //   gated @profiles ["sv_2017"]
        let mut g = HashMap::new();
        g.insert("gated".into(), token("string", ".*"));
        g.insert("plain".into(), token("string", "m"));
        g.insert(
            "host".into(),
            or(vec![
                rule_ref("plain"),
                seq(vec![rule_ref("plain"), rule_ref("gated")]),
                rule_ref("plain"),
            ]),
        );
        let order: Vec<String> = vec!["host".into(), "plain".into(), "gated".into()];
        let mut profiles: HashMap<String, Vec<String>> = HashMap::new();
        profiles.insert("gated".into(), vec!["sv_2017".into()]);
        let all = vec!["sv_2017".into(), "verilog_2005".into()];

        let branch = derive_branch_profiles(&g, &order, &profiles, &all);
        let host = branch.get("host").expect("host must be derived");
        assert_eq!(host.len(), 3, "one entry per top-level alternative: {host:?}");
        // Branches 0 and 2 are profile-neutral; branch 1 is dead wherever `gated` is filtered out.
        assert_eq!(host[0], vec!["sv_2017".to_string(), "verilog_2005".to_string()]);
        assert_eq!(
            host[1],
            vec!["sv_2017".to_string()],
            "the branch with the mandatory gated element must be DEAD under verilog_2005: {host:?}"
        );
        assert_eq!(host[2], vec!["sv_2017".to_string(), "verilog_2005".to_string()]);

        // ⛔ The whole point: the RULE-level set cannot see this — it still reads BOTH profiles,
        // which is exactly the over-report a branch-level consumer must not inherit.
        let rule_level = derive_rule_profiles(&g, &order, &profiles, &all);
        assert_eq!(
            rule_level.get("host"),
            Some(&vec!["sv_2017".to_string(), "verilog_2005".to_string()]),
            "the founding defect: the rule-level set is blind to the dead branch"
        );
    }

    #[test]
    fn derive_branch_profiles_unions_to_the_rule_level_set() {
        // The invariant the doc-comment promises, pinned over a body mixing every node shape a
        // branch can carry: an optional gated element (skippable ⇒ never kills a branch), a
        // mandatory gated element (kills it), a lookahead (produces nothing ⇒ neutral), and a rule
        // whose EVERY branch is dead under one profile (so the union is a proper subset there).
        let mut g = HashMap::new();
        g.insert("gated".into(), token("string", ".*"));
        g.insert("plain".into(), token("string", "m"));
        g.insert(
            "mixed".into(),
            or(vec![
                seq(vec![rule_ref("plain"), quant(rule_ref("gated"), "?")]),
                seq(vec![rule_ref("plain"), rule_ref("gated")]),
                seq(vec![look(rule_ref("gated"), true), rule_ref("plain")]),
            ]),
        );
        g.insert(
            "all_dead".into(),
            or(vec![rule_ref("gated"), seq(vec![rule_ref("plain"), rule_ref("gated")])]),
        );
        let order: Vec<String> =
            vec!["mixed".into(), "all_dead".into(), "plain".into(), "gated".into()];
        let mut profiles: HashMap<String, Vec<String>> = HashMap::new();
        profiles.insert("gated".into(), vec!["sv_2017".into()]);
        let all = vec!["sv_2017".into(), "verilog_2005".into()];

        let branch = derive_branch_profiles(&g, &order, &profiles, &all);
        let rule_level = derive_rule_profiles(&g, &order, &profiles, &all);
        for rule in &order {
            let mut union: Vec<String> = branch[rule].iter().flatten().cloned().collect();
            union.sort();
            union.dedup();
            let mut expected = rule_level[rule].clone();
            expected.sort();
            assert_eq!(
                union, expected,
                "branch-set union must equal the rule-level set for '{rule}'"
            );
        }
        // And the union is a PROPER subset somewhere, so the assertion above is not vacuous:
        // `all_dead` has no live branch under verilog_2005 at all.
        assert_eq!(rule_level.get("all_dead"), Some(&vec!["sv_2017".to_string()]));
        // `mixed` branch 0 survives on the OPTIONAL gated element; branch 1 does not.
        let mixed = &branch["mixed"];
        assert_eq!(mixed[0], vec!["sv_2017".to_string(), "verilog_2005".to_string()]);
        assert_eq!(mixed[1], vec!["sv_2017".to_string()]);
        assert_eq!(mixed[2], vec!["sv_2017".to_string(), "verilog_2005".to_string()]);
    }

    #[test]
    fn derive_branch_profiles_is_inert_for_a_grammar_with_no_profiles() {
        // ⭐ The safety property every consumer relies on: with no `@profiles` anywhere the profile
        // universe is EMPTY, so every branch set is empty and no consumer can conclude "dead".
        let mut g = HashMap::new();
        g.insert("plain".into(), token("string", "m"));
        g.insert("host".into(), or(vec![rule_ref("plain"), token("string", "x")]));
        let order: Vec<String> = vec!["host".into(), "plain".into()];
        let branch = derive_branch_profiles(&g, &order, &HashMap::new(), &[]);
        assert_eq!(branch["host"], vec![Vec::<String>::new(), Vec::<String>::new()]);
        assert_eq!(branch["plain"], vec![Vec::<String>::new()]);
    }

    // ENGINE-UNIVERSAL-SERVICES.148: the declared witness. The collector follows the rule order and reads both
    // placements; the reader counts a parse only when the declaring rule is among the rules it committed.

    fn witness_annotation(text: &str) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "witness".to_string(),
            ast: super::super::unified_semantic_ast::UnifiedSemanticAST::Structured {
                canonical: format!("{text:?}"),
                value: super::super::unified_semantic_ast::UnifiedSemanticValue::String(
                    text.to_string(),
                ),
            },
        }
    }

    #[test]
    fn declared_witnesses_follow_the_rule_order_and_skip_a_pruned_rule() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "late".into(),
            vec![
                witness_annotation("x y"),
                sample_annotation("not a witness"),
                witness_annotation("z"),
            ],
        );
        annotations
            .semantic_annotations
            .insert("early".into(), vec![witness_annotation("a")]);
        annotations
            .branch_semantic_annotations
            .insert("early".into(), vec![vec![], vec![witness_annotation("b")]]);
        annotations
            .semantic_annotations
            .insert("pruned".into(), vec![witness_annotation("p")]);
        let order: Vec<String> = vec!["early".into(), "plain".into(), "late".into()];
        let declared = collect_declared_witnesses(&order, &annotations);
        let pairs: Vec<(&str, &str)> = declared
            .iter()
            .map(|w| (w.rule.as_str(), w.text.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("early", "a"),
                ("early", "b"),
                ("late", "x y"),
                ("late", "z")
            ]
        );
        assert!(collect_declared_witnesses(&order, &Annotations::default()).is_empty());
    }

    #[test]
    fn a_declared_witness_counts_only_when_its_rule_is_committed() {
        let declared = vec![
            DeclaredWitness {
                rule: "gated".into(),
                text: "holds".into(),
            },
            DeclaredWitness {
                rule: "gated".into(),
                text: "refused".into(),
            },
            DeclaredWitness {
                rule: "other".into(),
                text: "elsewhere".into(),
            },
        ];
        let committed = |names: &[&str]| {
            names
                .iter()
                .map(|n| n.to_string())
                .collect::<HashSet<String>>()
        };
        let outcome = read_declared_witnesses(&declared, |text| match text {
            "holds" => Some((true, committed(&["entry", "gated", "below"]))),
            "refused" => Some((false, committed(&["entry", "gated"]))),
            // The parser reads this text, by rules that do not include the one that declares it.
            "elsewhere" => Some((true, committed(&["entry", "unrelated"]))),
            _ => None,
        });
        assert_eq!(outcome.declared, 3);
        assert_eq!(outcome.held, 1);
        assert_eq!(outcome.covered, committed(&["entry", "gated", "below"]));
        assert_eq!(outcome.refused, vec![declared[1].clone()]);
        assert_eq!(outcome.rule_not_committed, vec![declared[2].clone()]);
        // With no parser registered nothing is held and nothing is named.
        let unread = read_declared_witnesses(&declared, |_| None);
        assert_eq!((unread.declared, unread.held), (3, 0));
        assert!(
            unread.covered.is_empty()
                && unread.refused.is_empty()
                && unread.rule_not_committed.is_empty()
        );
    }

    // SV-CORPUS-GRAD.13e.11 (b) — the `@sample` COLLECTOR and its join. Two-sided by design: the
    // whole value of the census is that a sample on a DEAD branch is not required to parse, so the
    // tests pin both that a live branch demands its sample and that a dead one does not.

    fn sample_annotation(text: &str) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "sample".to_string(),
            ast: super::super::unified_semantic_ast::UnifiedSemanticAST::Structured {
                canonical: format!("{text:?}"),
                value: super::super::unified_semantic_ast::UnifiedSemanticValue::String(
                    text.to_string(),
                ),
            },
        }
    }

    #[test]
    fn collect_profile_samples_tags_each_sample_with_its_own_branch() {
        // host := plain | seq(plain, gated) — a sample on EACH branch, plus a rule-level sample on
        // `plain`, so both collection paths are exercised in one fixture.
        let mut g = HashMap::new();
        g.insert("gated".into(), token("string", ".*"));
        g.insert("plain".into(), token("string", "m"));
        g.insert(
            "host".into(),
            or(vec![rule_ref("plain"), seq(vec![rule_ref("plain"), rule_ref("gated")])]),
        );
        let mut annotations = Annotations::default();
        annotations
            .semantic_annotations
            .insert("plain".into(), vec![sample_annotation("m")]);
        annotations.branch_semantic_annotations.insert(
            "host".into(),
            vec![
                vec![sample_annotation("m")],
                vec![sample_annotation("m.*")],
            ],
        );

        let (samples, unjoinable) = collect_profile_samples(&g, &annotations);
        assert!(unjoinable.is_empty(), "the vector indexes the body: {unjoinable:?}");
        assert_eq!(
            samples,
            vec![
                ProfileSampleSite { rule: "host".into(), branch: Some(0), sample: "m".into() },
                ProfileSampleSite { rule: "host".into(), branch: Some(1), sample: "m.*".into() },
                ProfileSampleSite { rule: "plain".into(), branch: None, sample: "m".into() },
            ],
            "a rule-level sample carries branch=None; a branch sample carries its own index"
        );
    }

    #[test]
    fn a_dead_branch_does_not_require_its_sample_but_its_live_siblings_do() {
        // ⛔ THE FOUNDING DISTINCTION, pinned in both directions. `host` stays satisfiable under
        // BOTH profiles (branch 0 is neutral), so the rule-level join would demand that branch 1's
        // `.*` sample parse under `verilog_2005` — where its own branch is dead. Measured on the
        // real grammar this is the difference between 8 reported "defects" and 0.
        let mut g = HashMap::new();
        g.insert("gated".into(), token("string", ".*"));
        g.insert("plain".into(), token("string", "m"));
        g.insert(
            "host".into(),
            or(vec![rule_ref("plain"), seq(vec![rule_ref("plain"), rule_ref("gated")])]),
        );
        let order: Vec<String> = vec!["host".into(), "plain".into(), "gated".into()];
        let mut profiles: HashMap<String, Vec<String>> = HashMap::new();
        profiles.insert("gated".into(), vec!["sv_2017".into()]);
        let all = vec!["sv_2017".into(), "verilog_2005".into()];

        let rule_level = derive_rule_profiles(&g, &order, &profiles, &all);
        let branch_level = derive_branch_profiles(&g, &order, &profiles, &all);

        let live = ProfileSampleSite { rule: "host".into(), branch: Some(0), sample: "m".into() };
        let dead = ProfileSampleSite { rule: "host".into(), branch: Some(1), sample: "m.*".into() };
        assert_eq!(
            profiles_requiring_sample(&live, &rule_level, &branch_level),
            vec!["sv_2017".to_string(), "verilog_2005".to_string()],
            "a live branch's sample is required under every profile the branch survives in"
        );
        assert_eq!(
            profiles_requiring_sample(&dead, &rule_level, &branch_level),
            vec!["sv_2017".to_string()],
            "a DEAD branch's sample must not be demanded under the profile that killed it"
        );

        // ⛔ THE RED CONTROL FOR THE JOIN ITSELF: the rule-level set the wrong join would use still
        // reads BOTH profiles, so without this distinction the dead branch's sample IS demanded.
        assert_eq!(
            rule_level.get("host"),
            Some(&vec!["sv_2017".to_string(), "verilog_2005".to_string()])
        );
    }

    #[test]
    fn a_mis_indexed_branch_vector_is_refused_only_when_it_carries_a_sample() {
        // Left-recursion elimination rewrites a top-level `Or`, so the annotation vector can stop
        // indexing the body. Refusing to guess is right — but refusing a rule with NOTHING to check
        // would report a problem where there is none, so the refusal is conditioned on a `@sample`.
        let mut g = HashMap::new();
        g.insert("two".into(), or(vec![token("string", "a"), token("string", "b")]));
        g.insert("also_two".into(), or(vec![token("string", "a"), token("string", "b")]));
        let mut annotations = Annotations::default();
        // Three entries against a two-alternative body, WITH a sample -> refused.
        annotations.branch_semantic_annotations.insert(
            "two".into(),
            vec![vec![sample_annotation("a")], vec![], vec![]],
        );
        // Same mis-index, no sample -> silent, because there is nothing to join.
        annotations
            .branch_semantic_annotations
            .insert("also_two".into(), vec![vec![], vec![], vec![]]);

        let (samples, unjoinable) = collect_profile_samples(&g, &annotations);
        assert!(samples.is_empty(), "a refused rule contributes no checks: {samples:?}");
        assert_eq!(unjoinable, vec!["two".to_string()]);
    }

    // GRAMMAR-WELLFORMED.H.17.2 — the uncompilable-regex-terminal class. Two-sided by design: the
    // founding defect is that a broken terminal was INVISIBLE, and the opposite failure (a valid but
    // unusual regex being condemned) would make the class unusable, so both directions are pinned.

    #[test]
    fn detects_uncompilable_regex_terminal_and_names_the_rule() {
        // The exact shape that made `ebnf`'s block_comment_content inert: look-around, which Rust's
        // `regex` crate does not support, so the terminal never compiles and the rule matches
        // nothing on any input.
        let mut g = HashMap::new();
        g.insert(
            "block_comment_content".into(),
            token("regex", r"((?:[^*]|\*(?!\/))*)"),
        );
        let order: Vec<String> = vec!["block_comment_content".into()];
        let issues = detect_uncompilable_regex_terminals(&g, &order);
        assert_eq!(issues.len(), 1, "exactly one finding expected: {issues:?}");
        assert!(
            matches!(
                &issues[0],
                WellformednessIssue::UncompilableRegexTerminal { rule, error, .. }
                    if rule == "block_comment_content" && error.contains("look-around")
            ),
            "must name the rule and carry the regex crate's own reason: {issues:?}"
        );
    }

    #[test]
    fn uncompilable_regex_class_is_not_a_lookaround_heuristic() {
        // ⛔ The check is "does this terminal COMPILE", not "does it contain `(?`". A heuristic on
        // the spelling would both miss backreferences and condemn inline flags / non-capturing
        // groups, which are valid and used widely across the shipped grammars.
        let mut g = HashMap::new();
        g.insert("inline_flags".into(), token("regex", "(?i)[a-z]+"));
        g.insert("group_flags".into(), token("regex", "(?s:.)*"));
        g.insert("noncapturing".into(), token("regex", "(?:ab)+"));
        g.insert("posix_class".into(), token("regex", "[[:alpha:]]+"));
        g.insert("backreference".into(), token("regex", r"(a)\1"));
        g.insert("lookbehind".into(), token("regex", "a(?<=b)"));
        let order: Vec<String> = [
            "inline_flags",
            "group_flags",
            "noncapturing",
            "posix_class",
            "backreference",
            "lookbehind",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let issues = detect_uncompilable_regex_terminals(&g, &order);
        let flagged: Vec<&str> = issues
            .iter()
            .filter_map(|i| match i {
                WellformednessIssue::UncompilableRegexTerminal { rule, .. } => Some(rule.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            flagged,
            vec!["backreference", "lookbehind"],
            "only the terminals that genuinely fail to compile may be flagged, in rule_order: {issues:?}"
        );
    }

    #[test]
    fn uncompilable_regex_detector_locates_nested_terminals_and_skips_other_tokens() {
        // The terminal is rarely at the root, and only `["regex", …]` tokens are candidates — a
        // string terminal that happens to look like a pattern must not be compiled.
        let mut g = HashMap::new();
        g.insert(
            "nested".into(),
            seq(vec![
                token("string", "/*"),
                token("regex", "a(?=b)"),
                token("string", "(?!literal)"),
            ]),
        );
        let order: Vec<String> = vec!["nested".into()];
        let issues = detect_uncompilable_regex_terminals(&g, &order);
        assert_eq!(
            issues.len(),
            1,
            "the quoted-string element must NOT be compiled: {issues:?}"
        );
        assert!(
            matches!(
                &issues[0],
                WellformednessIssue::UncompilableRegexTerminal { node_path, .. } if node_path == "root/s1"
            ),
            "the finding must locate the terminal it flagged: {issues:?}"
        );
    }

    #[test]
    fn uncompilable_regex_detector_uses_the_runtimes_own_wrapping() {
        // ⛔ FAITHFULNESS: the runtime compiles `\A(?:{pattern})`, so a pattern that is only valid
        // BARE would be a false GREEN here if the detector re-implemented the compile step. A
        // trailing unescaped `|` is legal bare (an empty alternative) and stays legal wrapped — what
        // this pins is that the detector agrees with the wrapped form, not with a bare one.
        let mut g = HashMap::new();
        g.insert("wrapped_ok".into(), token("regex", "a|"));
        let order: Vec<String> = vec!["wrapped_ok".into()];
        assert!(
            detect_uncompilable_regex_terminals(&g, &order).is_empty(),
            "the detector must compile the pattern the way the runtime does"
        );
        assert!(
            regex::Regex::new(r"\A(?:a|)").is_ok(),
            "control: the runtime's wrapping is what was checked"
        );
    }

    #[test]
    fn detects_unreachable_rule_but_respects_multi_entry_roots() {
        // entry (rule_order[0]) -> main_body ; multi_entry (unreferenced root) -> alt_entry ;
        // dead_a <-> dead_b (mutual cycle, referenced only by each other → no root reaches them).
        let mut g = HashMap::new();
        g.insert("entry".into(), rule_ref("main_body"));
        g.insert("main_body".into(), token("string", "x"));
        g.insert("multi_entry".into(), rule_ref("alt_entry")); // unreferenced → a root
        g.insert("alt_entry".into(), token("string", "y")); // reachable via the multi_entry root
        g.insert("dead_a".into(), rule_ref("dead_b")); // dead island
        g.insert("dead_b".into(), rule_ref("dead_a")); // dead island
        let order: Vec<String> = ["entry", "main_body", "multi_entry", "alt_entry", "dead_a", "dead_b"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let issues = detect_unreachable_rules(&g, &order);
        for dead in ["dead_a", "dead_b"] {
            assert!(
                issues.iter().any(|i| matches!(i, WellformednessIssue::UnreachableRule { rule } if rule == dead)),
                "{dead} must be flagged unreachable (dead island): {issues:?}"
            );
        }
        // entry/main_body reachable from the canonical entry; multi_entry is an unreferenced ROOT
        // and alt_entry is reachable via it — none may be false-flagged (multi-entry safety).
        for keep in ["entry", "main_body", "multi_entry", "alt_entry"] {
            assert!(
                !issues.iter().any(|i| matches!(i, WellformednessIssue::UnreachableRule { rule } if rule == keep)),
                "{keep} must NOT be flagged (reachable or a root): {issues:?}"
            );
        }
    }

    #[test]
    fn detects_undefined_reference_fires_on_missing_rule() {
        // UNDEFINED-REF-DIAGNOSTICS.2 (F6): `item` references `word`, which is never defined —
        // codegen would emit the never-matching stub; the linter must flag it as an error.
        let mut g = HashMap::new();
        g.insert(
            "program".into(),
            ASTNode::Quantified {
                element: Box::new(rule_ref("item")),
                quantifier: "+".into(),
            },
        );
        g.insert(
            "item".into(),
            seq(vec![token("string", "("), rule_ref("word"), token("string", ")")]),
        );
        let order: Vec<String> = vec!["program".into(), "item".into()];
        let issues = detect_undefined_references(&g, &order);
        assert_eq!(issues.len(), 1, "exactly the one undefined ref: {issues:?}");
        assert!(
            issues.iter().any(|i| matches!(
                i,
                WellformednessIssue::UndefinedReference { rule, referenced }
                    if rule == "item" && referenced == "word"
            )),
            "item -> word must be flagged: {issues:?}"
        );
    }

    #[test]
    fn detects_undefined_reference_silent_when_all_defined() {
        let mut g = HashMap::new();
        g.insert("program".into(), rule_ref("item"));
        g.insert("item".into(), token("string", "x"));
        let order: Vec<String> = vec!["program".into(), "item".into()];
        let issues = detect_undefined_references(&g, &order);
        assert!(issues.is_empty(), "no undefined refs → no issues: {issues:?}");
    }

    #[test]
    fn detects_undefined_reference_silent_on_native_builtins() {
        // Every codegen-native builtin is allowlisted straight from the codegen const — the
        // single source of truth — so intentional native references (regex's
        // `builtin_any_char` / `builtin_ascii_char`) never fire the diagnostic. The list is
        // deliberately short: `LANG-CAPABILITY-AUDIT.10.3`/`.10.4` retired the three
        // non-primitives that were on it, each of which had been hiding a real defect.
        let natives = crate::ast_pipeline::ast_based_generator::AstBasedGenerator::NATIVE_UNRESOLVED_REFERENCE_BUILTINS;
        let mut elements: Vec<ASTNode> = natives.iter().map(|n| rule_ref(n)).collect();
        elements.push(rule_ref("builtin_unicode_Nd"));
        elements.push(token("string", "x"));
        let mut g = HashMap::new();
        g.insert("program".into(), seq(elements));
        let order: Vec<String> = vec!["program".into()];
        let issues = detect_undefined_references(&g, &order);
        assert!(
            issues.is_empty(),
            "native builtins must never be flagged: {issues:?}"
        );
    }

    #[test]
    fn star_guarded_profile_reference_is_not_an_orphan() {
        // base := "x" (variant)* ; `variant` is sv_2023-only. Under sv_2017 the (variant)* is
        // skippable (zero reps) so `base` stays satisfiable → NOT an orphan (the algebra's ⊤ for
        // optional/star — this is why module_path_expression is not flagged, only the standalone rule).
        let mut g = HashMap::new();
        g.insert(
            "base".into(),
            seq(vec![
                token("string", "x"),
                ASTNode::Quantified { element: Box::new(rule_ref("variant")), quantifier: "*".into() },
            ]),
        );
        g.insert("variant".into(), token("string", "=="));
        let order: Vec<String> = vec!["base".into(), "variant".into()];
        let mut profiles: HashMap<String, Vec<String>> = HashMap::new();
        profiles.insert("variant".into(), vec!["sv_2023".into()]);
        let all = vec!["sv_2017".into(), "sv_2023".into()];
        let issues = detect_profile_orphans(&g, &order, &profiles, &all);
        assert!(
            !issues.iter().any(|i| matches!(i, WellformednessIssue::ProfileOrphan { rule, .. } if rule == "base")),
            "a star-guarded profile reference must NOT make base an orphan: {issues:?}"
        );
    }

    #[test]
    fn detects_direct_left_recursion() {
        // expr := expr "+" term | term ; term := "n"
        let mut g = HashMap::new();
        g.insert("expr".into(), or(vec![seq(vec![rule_ref("expr"), token("op", "+"), rule_ref("term")]), rule_ref("term")]));
        g.insert("term".into(), token("string", "n"));
        let order: Vec<String> = vec!["expr".into(), "term".into()];
        let issues = detect_left_recursion(&g, &order);
        assert!(
            issues.iter().any(|i| matches!(i, WellformednessIssue::LeftRecursive { rule, .. } if rule == "expr")),
            "direct left recursion in expr must be detected: {issues:?}"
        );
        assert!(
            !issues.iter().any(|i| matches!(i, WellformednessIssue::LeftRecursive { rule, .. } if rule == "term")),
            "term is not left-recursive"
        );
    }

    #[test]
    fn detects_indirect_left_recursion() {
        // a := b ; b := a "z" | "w"
        let mut g = HashMap::new();
        g.insert("a".into(), rule_ref("b"));
        g.insert("b".into(), or(vec![seq(vec![rule_ref("a"), token("string", "z")]), token("string", "w")]));
        let order: Vec<String> = vec!["a".into(), "b".into()];
        let issues = detect_left_recursion(&g, &order);
        assert!(!issues.is_empty(), "indirect a->b->a left recursion must be detected: {issues:?}");
    }

    /// GRAMMAR-WELLFORMED.A2.6 — the verdict must be DERIVED from the elimination pass's outcome,
    /// and it must never re-acquire the claim that made it wrong.
    ///
    /// The defect this pins: the linter told all 30 of SystemVerilog's surviving cycles they were
    /// *"handled by PGEN's LR elimination + runtime cycle-breaking"* while the pass had rewritten
    /// exactly 2 rules — a false statement in the PASSING direction, inside an `[info]`.
    #[test]
    fn left_recursion_verdict_is_derived_from_the_elimination_outcome() {
        // a := b "x" | "y" ; b := a "z"  — an INDIRECT cycle: neither the wrapper shape the planner
        // matches nor the inline-direct shape A2.5 normalizes, so nothing eliminates it.
        let mut g = HashMap::new();
        g.insert(
            "a".into(),
            or(vec![
                seq(vec![rule_ref("b"), token("string", "x")]),
                token("string", "y"),
            ]),
        );
        g.insert("b".into(), seq(vec![rule_ref("a"), token("string", "z")]));
        let order: Vec<String> = vec!["a".into(), "b".into()];

        // 1. The pass RAN and eliminated nothing ⇒ every survivor is UNHANDLED, and says so.
        let ran = classify_left_recursion(&g, &order, true, &[], &[]);
        assert!(ran.elimination_ran);
        assert!(
            !ran.surviving.is_empty(),
            "the indirect a->b->a cycle must survive: {ran:?}"
        );
        assert!(
            ran.surviving.iter().all(|i| matches!(
                i,
                WellformednessIssue::LeftRecursionUnhandled { .. }
            )),
            "a cycle the pass declined must be classified UNHANDLED: {ran:?}"
        );
        for issue in &ran.surviving {
            let message = issue.message();
            assert!(
                !message.contains("handled by PGEN"),
                "the false handling claim must never come back: {message}"
            );
            assert!(
                message.contains("did NOT eliminate it"),
                "an unhandled cycle must say the pass declined it: {message}"
            );
        }

        // 2. The pass did NOT run ⇒ no claim in either direction; the finding stays structural.
        let not_run = classify_left_recursion(&g, &order, false, &[], &[]);
        assert!(!not_run.elimination_ran);
        assert!(
            not_run
                .surviving
                .iter()
                .all(|i| matches!(i, WellformednessIssue::LeftRecursive { .. })),
            "without a pass outcome no handling verdict may be issued: {not_run:?}"
        );
        for issue in &not_run.surviving {
            let message = issue.message();
            assert!(
                !message.contains("handled by PGEN"),
                "the structural message must not claim handling either: {message}"
            );
            assert!(
                message.contains("STRUCTURAL finding only"),
                "the structural message must say what it is: {message}"
            );
        }

        // 3. The eliminated half is carried through verbatim — it is the pass's record, not a
        //    recomputation, so a regressed pass shows up here as an empty list rather than a lie.
        let with_eliminated =
            classify_left_recursion(&g, &order, true, &["select_expression".to_string()], &[]);
        assert_eq!(
            with_eliminated.eliminated_rules,
            vec!["select_expression".to_string()]
        );

        // 4. ENGINE-UNIVERSAL-SERVICES.27 — the INDIRECT half is carried through as its own list,
        //    and the two are DISJOINT. This is the case that was silently dropped: a grammar whose
        //    ONLY elimination is indirect reported `left_recursion_eliminated=0` while its
        //    generated parser carried the eliminator's `_lr_*` rules. Measured on `grammars/ebnf.ebnf`
        //    (direct 0, indirect 1, six emitted `_lr_*` names) — the only one of the eleven grammars
        //    with a generated parser where the omission reads as "nothing was eliminated", because
        //    SystemVerilog's non-zero direct count (2) masked its own three indirect ones.
        let indirect_only =
            classify_left_recursion(&g, &order, true, &[], &["return_expression".to_string()]);
        assert!(
            indirect_only.eliminated_rules.is_empty(),
            "the direct list must stay empty: {indirect_only:?}"
        );
        assert_eq!(
            indirect_only.indirect_eliminated_rules,
            vec!["return_expression".to_string()],
            "the indirect list must be carried verbatim, not folded into the direct one"
        );
        // The headline count the lint prints is the SUM of the two, which is 1 here and was 0
        // before this leaf — the regression that made two instruments contradict each other.
        assert_eq!(
            indirect_only.eliminated_rules.len() + indirect_only.indirect_eliminated_rules.len(),
            1
        );
    }

    #[test]
    fn detects_left_recursion_through_nullable_prefix() {
        // a := opt a | "x" ; opt := "p"?   (opt is nullable, so `a` sits at the left edge)
        let mut g = HashMap::new();
        g.insert("a".into(), or(vec![seq(vec![rule_ref("opt"), rule_ref("a")]), token("string", "x")]));
        g.insert("opt".into(), ASTNode::Quantified { element: Box::new(token("string", "p")), quantifier: "?".into() });
        let order: Vec<String> = vec!["a".into(), "opt".into()];
        let issues = detect_left_recursion(&g, &order);
        assert!(
            issues.iter().any(|i| matches!(i, WellformednessIssue::LeftRecursive { rule, .. } if rule == "a")),
            "left recursion through a nullable prefix must be detected: {issues:?}"
        );
    }

    #[test]
    fn no_false_positive_on_well_formed_grammar() {
        // The iterative idiom PGEN uses: expr := term (op term)* ; term := "n" ; op := "+"
        let mut g = HashMap::new();
        g.insert(
            "expr".into(),
            seq(vec![
                rule_ref("term"),
                ASTNode::Quantified {
                    element: Box::new(seq(vec![rule_ref("op"), rule_ref("term")])),
                    quantifier: "*".into(),
                },
            ]),
        );
        g.insert("term".into(), token("string", "n"));
        g.insert("op".into(), token("op", "+"));
        let order: Vec<String> = vec!["expr".into(), "term".into(), "op".into()];
        let issues = detect_left_recursion(&g, &order);
        assert!(issues.is_empty(), "the iterative idiom must NOT be flagged: {issues:?}");
    }

    #[test]
    fn non_left_recursive_chain_is_clean() {
        // a := "k" b ; b := "m" a   (each consumes before recursing → not left-recursive)
        let mut g = HashMap::new();
        g.insert("a".into(), seq(vec![token("string", "k"), rule_ref("b")]));
        g.insert("b".into(), seq(vec![token("string", "m"), rule_ref("a")]));
        let order: Vec<String> = vec!["a".into(), "b".into()];
        let issues = detect_left_recursion(&g, &order);
        assert!(issues.is_empty(), "a consuming prefix breaks left recursion: {issues:?}");
    }

    #[test]
    fn detects_nonterminating_rule_but_not_left_recursion_with_base() {
        // bad := bad "z"            → no terminating alternative → NON-TERMINATING.
        // lr  := lr "+" t | t ; t := "n"   → left-recursive BUT has a base alt → finite
        //                                     min via `t` → NOT reported as non-terminating.
        let mut g = HashMap::new();
        g.insert("bad".into(), seq(vec![rule_ref("bad"), token("string", "z")]));
        g.insert(
            "lr".into(),
            or(vec![seq(vec![rule_ref("lr"), token("op", "+"), rule_ref("t")]), rule_ref("t")]),
        );
        g.insert("t".into(), token("string", "n"));
        let order: Vec<String> = vec!["bad".into(), "lr".into(), "t".into()];
        let nonterm = detect_nonterminating_rules(&g, &order);
        assert!(
            nonterm.iter().any(|i| matches!(i, WellformednessIssue::NonTerminating { rule } if rule == "bad")),
            "a rule with no terminating alternative must be flagged: {nonterm:?}"
        );
        assert!(
            !nonterm.iter().any(|i| matches!(i, WellformednessIssue::NonTerminating { rule } if rule == "lr" || rule == "t")),
            "a left-recursive rule WITH a base alternative is NOT non-terminating: {nonterm:?}"
        );
    }

    #[test]
    fn reference_to_undefined_include_rule_is_not_nonterminating() {
        // Mirrors ebnf.ebnf's `annotation_list := semantic_annotation+` where
        // semantic_annotation is defined via include(...) — i.e. NOT in this grammar.
        // It must NOT be flagged non-terminating (the include resolves it elsewhere).
        let mut g = HashMap::new();
        g.insert(
            "annotation_list".into(),
            ASTNode::Quantified {
                element: Box::new(rule_ref("semantic_annotation")), // undefined here
                quantifier: "+".into(),
            },
        );
        let order: Vec<String> = vec!["annotation_list".into()];
        let nonterm = detect_nonterminating_rules(&g, &order);
        assert!(
            nonterm.is_empty(),
            "a rule referencing an undefined (included) rule must NOT be flagged non-terminating: {nonterm:?}"
        );
    }

    // ---- PARSE-SOTA.9 / A2: ordered-choice shadowing lint ----

    #[test]
    fn detects_duplicate_alternative() {
        // r := "a" | "a"   → the 2nd alternative is a dead duplicate at the DEFAULTS
        // (left/longest_match/no-priority/no-partition — the sound sub-case; A2.4 conditions
        // the verdict on the selection semantics).
        let mut g = HashMap::new();
        g.insert("r".into(), or(vec![token("string", "a"), token("string", "a")]));
        let order: Vec<String> = vec!["r".into()];
        let issues = detect_ordered_choice_shadowing(&g, &order, None);
        assert_eq!(issues.len(), 1, "exactly one shadowed alt: {issues:?}");
        assert_eq!(issues[0].shadowed_index, 1);
        assert_eq!(issues[0].by_index, 0);
        assert_eq!(issues[0].reason, ShadowingReason::DuplicateAlternative);
    }

    /// Test-only: annotations giving `rule` a `@branch_policy: <policy>` directive (the exact
    /// `SemanticAnnotation::Named` + `Raw` shape the EBNF frontend produces for the directive).
    fn policy_annotations(rule: &str, policy: &str) -> Annotations {
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert(
            rule.to_string(),
            vec![SemanticAnnotation::Named {
                name: "branch_policy".to_string(),
                ast: crate::ast_pipeline::UnifiedSemanticAST::Raw { content: policy.to_string() },
            }],
        );
        ann
    }

    /// Test-only: a branch-phase `@predicate` annotation (the structured object form with an
    /// explicit `phase: branch`).
    fn branch_phase_predicate_ann() -> SemanticAnnotation {
        use crate::ast_pipeline::{UnifiedSemanticProperty as P, UnifiedSemanticValue as V};
        sem_named(
            "predicate",
            V::Object(vec![
                P { key: "name".into(), value: V::Identifier("has_fact".into()) },
                P {
                    key: "args".into(),
                    value: V::Array(vec![
                        V::Identifier("some_kind".into()),
                        V::RuleReference("$1".into()),
                    ]),
                },
                P { key: "phase".into(), value: V::Identifier("branch".into()) },
            ]),
        )
    }

    /// The `a | ab` grammar the A2.3 policy matrix runs on.
    fn fixed_prefix_grammar() -> (HashMap<String, ASTNode>, Vec<String>) {
        let mut g = HashMap::new();
        g.insert(
            "r".into(),
            or(vec![token("string", "a"), seq(vec![token("string", "a"), token("string", "b")])]),
        );
        (g, vec!["r".into()])
    }

    #[test]
    fn fixed_terminal_prefix_is_not_a_verdict_under_default_longest_match() {
        // GRAMMAR-WELLFORMED.A2.3: `r := "a" | "a" "b"` with NO annotations = the DEFAULT
        // `longest_match` tournament — the later alternative WINS on "ab" (live-proven by
        // PARSE-HARNESS.8: the engine's own `🏁 selected branch 2/2` trace), so a deadness
        // verdict here would be FALSE. No finding.
        let (g, order) = fixed_prefix_grammar();
        let issues = detect_ordered_choice_shadowing(&g, &order, None);
        assert!(
            issues.is_empty(),
            "a|ab under default longest_match is a LIVE idiom — no verdict: {issues:?}"
        );
        // Explicit `longest_match` and `priority_first` are equally live — the tournament tries
        // every branch and a longer/higher-priority later match wins.
        for policy in ["longest_match", "priority_first"] {
            let ann = policy_annotations("r", policy);
            let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ann));
            assert!(
                issues.is_empty(),
                "a|ab under {policy} is a LIVE idiom — no verdict: {issues:?}"
            );
        }
    }

    #[test]
    fn detects_fixed_terminal_prefix_shadowing_under_ordered_policy() {
        // GRAMMAR-WELLFORMED.A2.3: under `@branch_policy: ordered` the choice commits to the
        // first successful alternative ("ordered REJECTS \"ab\"" — the PARSE-HARNESS.8 /.6.1
        // discrimination proof), so `a b` after `a` IS unreachable — the sound sub-case keeps
        // its hard verdict.
        let (g, order) = fixed_prefix_grammar();
        let ann = policy_annotations("r", "ordered");
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ann));
        assert_eq!(issues.len(), 1, "ordered-policy a|ab must flag `ab`: {issues:?}");
        assert_eq!(issues[0].shadowed_index, 1);
        assert_eq!(issues[0].reason, ShadowingReason::FixedTerminalPrefix);
        // The message states the TRUE premise (ordered first-success commit), not "PEG commits".
        let m = issues[0].message();
        assert!(
            m.contains("@branch_policy is 'ordered'") && !m.contains("PEG commits"),
            "the verdict message must state the ordered-policy premise: {m}"
        );
    }

    #[test]
    fn fixed_terminal_prefix_is_suppressed_by_branch_phase_predicates() {
        // GRAMMAR-WELLFORMED.A2.3: a branch-phase predicate can BLOCK the earlier alternative
        // after it matches (`should_take = false`), letting the later one win even under
        // `ordered` — so its presence suppresses the verdict (conservative, any surface).
        let (g, order) = fixed_prefix_grammar();
        let mut ann = policy_annotations("r", "ordered");
        ann.semantic_annotations
            .get_mut("r")
            .unwrap()
            .push(branch_phase_predicate_ann());
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ann));
        assert!(
            issues.is_empty(),
            "a branch-phase predicate makes the earlier alt blockable — no verdict: {issues:?}"
        );
        // …and on the per-branch annotation surface too.
        let mut ann2 = policy_annotations("r", "ordered");
        ann2.branch_semantic_annotations
            .insert("r".into(), vec![vec![branch_phase_predicate_ann()], vec![]]);
        let issues2 = detect_ordered_choice_shadowing(&g, &order, Some(&ann2));
        assert!(
            issues2.is_empty(),
            "a per-branch branch-phase predicate must also suppress the verdict: {issues2:?}"
        );
        // A NON-branch-phase predicate (default phase = pre) does NOT suppress: it gates rule
        // ENTRY, not an individual alternative.
        let mut ann3 = policy_annotations("r", "ordered");
        ann3.semantic_annotations
            .get_mut("r")
            .unwrap()
            .push(predicate_ann("has_fact(some_kind, head)"));
        let issues3 = detect_ordered_choice_shadowing(&g, &order, Some(&ann3));
        assert_eq!(
            issues3.len(),
            1,
            "a pre-phase predicate gates the whole rule, not a branch — verdict stands: {issues3:?}"
        );
    }

    /// Test-only: annotations giving `rule` a list of named directives with raw payloads (the
    /// exact `SemanticAnnotation::Named` + `Raw` shape the EBNF frontend produces).
    fn named_raw_annotations(rule: &str, directives: &[(&str, &str)]) -> Annotations {
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert(
            rule.to_string(),
            directives
                .iter()
                .map(|(name, payload)| SemanticAnnotation::Named {
                    name: (*name).to_string(),
                    ast: crate::ast_pipeline::UnifiedSemanticAST::Raw {
                        content: (*payload).to_string(),
                    },
                })
                .collect(),
        );
        ann
    }

    /// The exact-twin grammar every A2.4 case probes: `r := "a" | "a"`.
    fn duplicate_twin_grammar() -> (HashMap<String, ASTNode>, Vec<String>) {
        let mut g = HashMap::new();
        g.insert("r".into(), or(vec![token("string", "a"), token("string", "a")]));
        (g, vec!["r".into()])
    }

    #[test]
    fn duplicate_verdict_is_selection_semantics_aware() {
        // GRAMMAR-WELLFORMED.A2.4 (probes R/P/D): an exact-duplicate deadness verdict is only as
        // sound as the rule's selection semantics — where the engine can SELECT the later twin,
        // no verdict may fire. Each suppressed case below was live-proven on the parse harness
        // (the engine's own `🏁 selected branch 2/2` trace on `"a" | "a"` over "a").
        let (g, order) = duplicate_twin_grammar();
        // (R) `@associativity: right` — the equal-length/equal-priority tie selects the LATER twin.
        let right = named_raw_annotations("r", &[("associativity", "right")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&right));
        assert!(issues.is_empty(), "right-assoc ties select the later twin — no verdict: {issues:?}");
        // (P) a later-higher `@priority` wins before the associativity tie-break — default policy/assoc.
        let later_p = named_raw_annotations("r", &[("priority", "[0, 5]")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&later_p));
        assert!(issues.is_empty(), "the higher-priority later twin wins — no verdict: {issues:?}");
        // (P under priority_first) the same priority resolution is primary there.
        let pf_later =
            named_raw_annotations("r", &[("branch_policy", "priority_first"), ("priority", "[0, 5]")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&pf_later));
        assert!(issues.is_empty(), "priority_first later-higher twin wins — no verdict: {issues:?}");
        // (D) `@deterministic_group` rotates the evaluation order — under `left` a tie keeps the
        // INCUMBENT, so a rotated-first later twin wins; rotation also reorders `ordered`
        // first-success. Conservatively suppressed whenever enabled.
        let partition = named_raw_annotations("r", &[("deterministic_group", "true")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&partition));
        assert!(issues.is_empty(), "partition rotation reorders the tournament — no verdict: {issues:?}");
        // An EARLIER-higher priority keeps the verdict (the earlier twin wins outright) — under
        // the default `left` AND under `right` (priority is compared before the tie-break).
        for extra in [vec![("priority", "[5, 0]")], vec![("associativity", "right"), ("priority", "[5, 0]")]] {
            let ann = named_raw_annotations("r", &extra);
            let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ann));
            assert_eq!(issues.len(), 1, "earlier-higher priority keeps the verdict ({extra:?}): {issues:?}");
            assert_eq!(issues[0].reason, ShadowingReason::DuplicateAlternative);
            assert_eq!(issues[0].shadowed_index, 1);
        }
        // `@branch_policy: ordered` commits to the FIRST success in source order — priorities and
        // associativity are never consulted, so the verdict stands even under `right`.
        let ordered =
            named_raw_annotations("r", &[("branch_policy", "ordered"), ("associativity", "right")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ordered));
        assert_eq!(issues.len(), 1, "ordered first-success keeps the verdict: {issues:?}");
        // A branch-phase predicate can BLOCK the earlier twin, reviving the later one — suppress
        // (same conservative condition as the A2.3 fixed-prefix verdict).
        let mut pred = Annotations::default();
        pred.semantic_annotations.insert("r".into(), vec![branch_phase_predicate_ann()]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&pred));
        assert!(issues.is_empty(), "a branch-phase predicate suppresses the duplicate verdict: {issues:?}");
    }

    #[test]
    fn duplicate_nonassoc_tie_is_its_own_truthful_verdict() {
        // GRAMMAR-WELLFORMED.A2.4 (probe N): equal-priority exact twins under
        // `@associativity: nonassoc` ALWAYS tie, the engine's `nonassoc_tie` fails the whole
        // choice (live-proven: the twins REJECT the very input their body matches while the
        // deduplicated control ACCEPTS it), so NEITHER twin is ever selected. The unreachability
        // claim holds, but the remedy differs — the message must say so instead of advising a
        // behavior-CHANGING merge-or-remove.
        let (g, order) = duplicate_twin_grammar();
        let nonassoc = named_raw_annotations("r", &[("associativity", "nonassoc")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&nonassoc));
        assert_eq!(issues.len(), 1, "nonassoc equal-priority twins are a (tie) verdict: {issues:?}");
        assert_eq!(issues[0].reason, ShadowingReason::DuplicateAlternativeNonassocTie);
        let m = issues[0].message();
        assert!(
            m.contains("nonassoc") && m.contains("CHANGE acceptance"),
            "the nonassoc-tie message must state the tie semantics and the removal caveat: {m}"
        );
        // A later-higher priority resolves the tie BEFORE associativity — the later twin simply
        // wins: no verdict at all.
        let later_p =
            named_raw_annotations("r", &[("associativity", "nonassoc"), ("priority", "[0, 5]")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&later_p));
        assert!(issues.is_empty(), "nonassoc + later-higher priority selects the later twin: {issues:?}");
        // An earlier-higher priority also never ties — the earlier twin wins outright: the
        // STANDARD duplicate verdict.
        let earlier_p =
            named_raw_annotations("r", &[("associativity", "nonassoc"), ("priority", "[5, 0]")]);
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&earlier_p));
        assert_eq!(issues.len(), 1, "nonassoc + earlier-higher priority: standard verdict: {issues:?}");
        assert_eq!(issues[0].reason, ShadowingReason::DuplicateAlternative);
    }

    #[test]
    fn duplicate_certificates_are_selection_semantics_conditional() {
        // GRAMMAR-WELLFORMED.A2.4: a `DuplicateOf` certificate is a PROOF — the checker re-derives
        // the selection-semantics condition (the same `duplicate_verdict` the detector uses), so a
        // certificate presented under semantics where the engine can SELECT the later twin is
        // REJECTED regardless of the structural twin-ship holding.
        let (g, _order) = duplicate_twin_grammar();
        let cert = UnreachabilityCertificate {
            rule: "r".into(),
            node_path: "root".into(),
            dead_index: 1,
            reason: UnreachabilityReason::DuplicateOf { by: 0 },
        };
        // Sound at the defaults (no annotations at all).
        assert!(verify_unreachability_certificate(&g, None, &cert).is_ok());
        // FALSE under each engine-can-select-the-twin semantics (probes R/P/D + the predicate lane).
        let mut pred = Annotations::default();
        pred.semantic_annotations.insert("r".into(), vec![branch_phase_predicate_ann()]);
        for (label, ann) in [
            ("right associativity", named_raw_annotations("r", &[("associativity", "right")])),
            ("later-higher priority", named_raw_annotations("r", &[("priority", "[0, 5]")])),
            ("partition rotation", named_raw_annotations("r", &[("deterministic_group", "true")])),
            ("branch-phase predicate", pred),
        ] {
            assert!(
                verify_unreachability_certificate(&g, Some(&ann), &cert).is_err(),
                "a duplicate certificate under {label} must be rejected"
            );
        }
        // Still TRUE under nonassoc equal-priority (the tie fails the choice — the later twin is
        // never selected) and under ordered (first-success commit).
        for (label, ann) in [
            ("nonassoc tie", named_raw_annotations("r", &[("associativity", "nonassoc")])),
            ("ordered commit", named_raw_annotations("r", &[("branch_policy", "ordered"), ("associativity", "right")])),
        ] {
            assert!(
                verify_unreachability_certificate(&g, Some(&ann), &cert).is_ok(),
                "a duplicate certificate under {label} genuinely holds"
            );
        }
        // A2.4-D also tightens the A2.3 fixed-prefix condition: ordered + partition rotation
        // reorders first-success, so that certificate is rejected too.
        let (pg, _porder) = fixed_prefix_grammar();
        let prefix_cert = UnreachabilityCertificate {
            rule: "r".into(),
            node_path: "root".into(),
            dead_index: 1,
            reason: UnreachabilityReason::FixedTerminalPrefixBy { by: 0 },
        };
        let ordered = named_raw_annotations("r", &[("branch_policy", "ordered")]);
        assert!(
            verify_unreachability_certificate(&pg, Some(&ordered), &prefix_cert).is_ok(),
            "the ordered fixed-prefix certificate holds without rotation"
        );
        let rotated = named_raw_annotations(
            "r",
            &[("branch_policy", "ordered"), ("deterministic_group", "true")],
        );
        assert!(
            verify_unreachability_certificate(&pg, Some(&rotated), &prefix_cert).is_err(),
            "ordered + partition rotation reorders first-success — the certificate must be rejected"
        );
    }

    #[test]
    fn g4_2_gatherers_compose_into_full_certification() {
        // GRAMMAR-WELLFORMED.G.4.2: the proof gatherer (verified unreachable rules) + the witness
        // gatherer (verified witnesses) compose into certificate_coverage → full certification.
        // entry->keep reachable; island<->other a dead island.
        let mut g = HashMap::new();
        g.insert("entry".into(), rule_ref("keep"));
        g.insert("keep".into(), token("string", "k"));
        g.insert("island".into(), rule_ref("other"));
        g.insert("other".into(), rule_ref("island"));
        let order: Vec<String> =
            vec!["entry".into(), "keep".into(), "island".into(), "other".into()];
        let (proof_covered, pf) = gather_verified_proof_covered_rules(&g, &order);
        assert!(pf.is_empty(), "no proof should fail re-verify: {pf:?}");
        assert!(proof_covered.contains("island") && proof_covered.contains("other"));
        // witnesses for the reachable rules; a deliberately-bad one must be rejected (not counted).
        let witnesses = vec![
            ReachabilityWitness { fragment: "entry".into(), input: "k".into() },
            ReachabilityWitness { fragment: "keep".into(), input: "k".into() },
            ReachabilityWitness { fragment: "keep".into(), input: "BAD".into() },
        ];
        let parse_and_cover = |input: &str| -> (bool, std::collections::HashSet<String>) {
            if input == "k" {
                (true, ["entry".to_string(), "keep".to_string()].into_iter().collect())
            } else {
                (false, std::collections::HashSet::new())
            }
        };
        let (witness_covered, wf) = gather_verified_witness_covered(&witnesses, parse_and_cover);
        assert!(witness_covered.contains("entry") && witness_covered.contains("keep"));
        assert_eq!(wf.len(), 1, "the non-parsing witness must be a recorded failure: {wf:?}");
        // capstone: entry/keep witnessed + island/other proven ⇒ every rule covered ⇒ fully certified.
        let report = certificate_coverage(&order, &proof_covered, &witness_covered);
        assert!(report.is_fully_certified(), "all 4 rules proof- or witness-covered: {report:?}");
    }

    #[test]
    fn certificate_coverage_classifies_proof_witness_unknown() {
        // GRAMMAR-WELLFORMED.G.4: every fragment is proof-covered, witness-covered, or UNKNOWN;
        // fully-certified iff UNKNOWN is empty.
        let fragments: Vec<String> =
            ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
        let proof: HashSet<String> = ["a".to_string()].into_iter().collect(); // a proven dead
        let witness: HashSet<String> = ["b".to_string(), "c".to_string()].into_iter().collect(); // b,c witnessed
        let report = certificate_coverage(&fragments, &proof, &witness);
        assert_eq!(report.total, 4);
        assert_eq!(report.covered_by_proof, vec!["a".to_string()]);
        assert_eq!(report.covered_by_witness, vec!["b".to_string(), "c".to_string()]);
        assert_eq!(report.unknown, vec!["d".to_string()]); // d = neither -> ticket
        assert!(!report.is_fully_certified(), "an UNKNOWN fragment means NOT fully certified");
        // Once d is witnessed, the grammar is fully certified.
        let witness2: HashSet<String> =
            ["b", "c", "d"].iter().map(|s| s.to_string()).collect();
        let report2 = certificate_coverage(&fragments, &proof, &witness2);
        assert!(report2.unknown.is_empty() && report2.is_fully_certified());
    }

    #[test]
    fn certificate_coverage_union_is_over_positively_covered_sets() {
        // GRAMMAR-WELLFORMED.H.12.8.1.1 — the load-bearing SOUNDNESS rule for the opt-in multi-config
        // cert-coverage union (`--cert-union-config`): a rule is CERTIFIED iff it is POSITIVELY
        // covered (proof OR witness) in SOME config; UNKNOWN iff covered in NONE. The union must be
        // over the COVERED sets, NEVER over "not-UNKNOWN-in-some-config" — otherwise a rule that is
        // covered by NO config (e.g. a profile FILTERS it out of its `rule_order`, so it is neither
        // covered nor UNKNOWN there) would be falsely certified. `profile_rule` models an
        // IEEE-1800-2023 rule that witnesses under `sv_2023` (sound to certify); `entry_only_rule`
        // models a library/parseable-fragment rule that NO supported config covers (it must stay
        // UNKNOWN — the union does not invent a certificate for it).
        let canonical_fragments: Vec<String> = ["base_rule", "profile_rule", "entry_only_rule"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        // Canonical (sv_2017-like) config: only `base_rule` witnesses.
        let canonical_witness: HashSet<String> = ["base_rule".to_string()].into_iter().collect();
        let canonical_proof: HashSet<String> = HashSet::new();
        let canonical =
            certificate_coverage(&canonical_fragments, &canonical_proof, &canonical_witness);
        assert_eq!(
            canonical.unknown,
            vec!["profile_rule".to_string(), "entry_only_rule".to_string()],
            "canonically, both the profile rule and the uncovered entry-only rule are UNKNOWN"
        );

        // Alt config (sv_2023-like): witnesses {base_rule, profile_rule}; it does NOT cover
        // `entry_only_rule` (whether the profile filters it out of its universe or simply never
        // witnesses it, the effect is the same — it is absent from this config's covered set).
        let alt_witness: HashSet<String> =
            ["base_rule", "profile_rule"].iter().map(|s| s.to_string()).collect();

        // The SOUND union: union the POSITIVELY-covered sets, classify the CANONICAL fragment set.
        let mut witness_union = canonical_witness.clone();
        witness_union.extend(alt_witness.iter().cloned());
        let proof_union = canonical_proof.clone();
        let union = certificate_coverage(&canonical_fragments, &proof_union, &witness_union);
        assert_eq!(
            union.covered_by_witness,
            vec!["base_rule".to_string(), "profile_rule".to_string()],
            "the union credits the profile rule that witnesses under the alt config"
        );
        assert_eq!(
            union.unknown,
            vec!["entry_only_rule".to_string()],
            "a rule covered by NO config is NOT leaked into the certified set"
        );
        assert!(!union.is_fully_certified());

        // Guard the TRAP this rule exists to prevent: a naïve "not-UNKNOWN-in-some-config" union would
        // wrongly certify `entry_only_rule`. The alt config's UNKNOWN set is EMPTY (everything in its
        // own universe witnesses), so `canonical.unknown − alt.unknown` would still contain
        // `entry_only_rule` and a "subtract per-config UNKNOWN" scheme would falsely drop it. The
        // covered-set union never adds it, which is exactly the soundness invariant.
        let alt_fragments: Vec<String> =
            ["base_rule", "profile_rule"].iter().map(|s| s.to_string()).collect();
        let alt = certificate_coverage(&alt_fragments, &HashSet::new(), &alt_witness);
        assert!(
            alt.unknown.is_empty(),
            "the alt config has no UNKNOWN in its own universe — the trap source"
        );
        assert!(
            !witness_union.contains("entry_only_rule") && !proof_union.contains("entry_only_rule"),
            "soundness invariant: a rule covered by no config never enters the covered union"
        );
    }

    #[test]
    fn parse_node_covered_rules_walks_the_ast() {
        // GRAMMAR-WELLFORMED.G.3.3: the covered set = rule names PRESENT in the parse tree.
        use crate::ast_pipeline::{ParseContent, ParseNode};
        let leaf = ParseNode { rule_name: &"leaf", content: ParseContent::Terminal("x"), span: crate::ast_pipeline::Span::new(0, 1) };
        let inner =
            ParseNode { rule_name: &"inner", content: ParseContent::Sequence(vec![&leaf]), span: crate::ast_pipeline::Span::new(0, 1) };
        let root = ParseNode {
            rule_name: &"root",
            content: ParseContent::Alternative(&inner),
            span: crate::ast_pipeline::Span::new(0, 1),
        };
        let covered = parse_node_covered_rules(&root);
        assert!(covered.contains("root") && covered.contains("inner") && covered.contains("leaf"));
        // And it composes with the witness checker: a witness for "inner" verifies via a real walk.
        let parse_and_cover = |_input: &str| (true, parse_node_covered_rules(&root));
        let w = ReachabilityWitness { fragment: "inner".into(), input: "x".into() };
        assert!(verify_reachability_witness(parse_and_cover, &w).is_ok());
        let miss = ReachabilityWitness { fragment: "absent".into(), input: "x".into() };
        assert!(verify_reachability_witness(parse_and_cover, &miss).is_err());
    }

    #[test]
    fn reachability_witness_verifies_parses_and_covers_else_rejects() {
        // GRAMMAR-WELLFORMED.G.3: a witness holds iff its input parses AND exercises the fragment.
        // Mock parse_and_cover: input "ab" parses and covers {entry, branch_a}; anything else fails.
        let parse_and_cover = |input: &str| -> (bool, std::collections::HashSet<String>) {
            if input == "ab" {
                (true, ["entry".to_string(), "branch_a".to_string()].into_iter().collect())
            } else {
                (false, std::collections::HashSet::new())
            }
        };
        // valid witness: "ab" exercises branch_a.
        let good = ReachabilityWitness { fragment: "branch_a".into(), input: "ab".into() };
        assert!(verify_reachability_witness(parse_and_cover, &good).is_ok());
        // rejected: input does not parse.
        let no_parse = ReachabilityWitness { fragment: "branch_a".into(), input: "zz".into() };
        assert!(verify_reachability_witness(parse_and_cover, &no_parse).is_err());
        // rejected: parses but does not exercise the claimed fragment.
        let wrong_fragment = ReachabilityWitness { fragment: "branch_b".into(), input: "ab".into() };
        assert!(verify_reachability_witness(parse_and_cover, &wrong_fragment).is_err());
    }

    #[test]
    fn unreachable_rule_certificate_verifies_and_rejects() {
        // GRAMMAR-WELLFORMED.G.2: a rule-level unreachability certificate re-verifies; a bogus one
        // (a reachable rule claimed unreachable) is REJECTED.
        // entry -> keep (reachable). island <-> other reference each other but nothing reachable
        // references them and neither is unreferenced (so neither is a root) -> dead island.
        let mut g = HashMap::new();
        g.insert("entry".into(), rule_ref("keep"));
        g.insert("keep".into(), token("string", "k"));
        g.insert("island".into(), rule_ref("other"));
        g.insert("other".into(), rule_ref("island"));
        let order: Vec<String> =
            vec!["entry".into(), "keep".into(), "island".into(), "other".into()];
        let issues = detect_unreachable_rules(&g, &order);
        assert!(
            issues.iter().any(|i| matches!(i, WellformednessIssue::UnreachableRule { rule } if rule == "island")),
            "island must be flagged unreachable: {issues:?}"
        );
        let cert = WellformednessCertificate::UnreachableRule { rule: "island".into() };
        assert!(
            verify_wellformedness_certificate(&g, &order, None, &cert).is_ok(),
            "valid unreachable-rule certificate must verify"
        );
        let bogus = WellformednessCertificate::UnreachableRule { rule: "keep".into() };
        assert!(
            verify_wellformedness_certificate(&g, &order, None, &bogus).is_err(),
            "claiming the reachable rule 'keep' unreachable must be rejected"
        );
        // the generalized checker also dispatches DeadAlternative correctly (exact-duplicate = a
        // SOUND shadowing verdict; the retired always-succeeds heuristic no longer shadows).
        let mut g2 = HashMap::new();
        g2.insert("o".into(), or(vec![token("string", "a"), token("string", "a")]));
        let order2: Vec<String> = vec!["o".into()];
        let sh = detect_ordered_choice_shadowing(&g2, &order2, None);
        let wrapped = WellformednessCertificate::DeadAlternative(sh[0].certificate());
        assert!(verify_wellformedness_certificate(&g2, &order2, None, &wrapped).is_ok());
    }

    #[test]
    fn unbound_fact_kind_certificate_verifies_and_rejects() {
        // GRAMMAR-WELLFORMED.G.2.1: an unbound-fact certificate re-verifies; a bogus one (a kind that
        // IS emitted, claimed unbound) is REJECTED.
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("producer".into(), vec![emit_fact_ann("type_name")]);
        ann.semantic_annotations
            .insert("bad".into(), vec![predicate_ann("has_fact(nonexistent_kind, head)")]);
        let order: Vec<String> = vec![];
        let g: HashMap<String, ASTNode> = HashMap::new();
        let cert = WellformednessCertificate::UnboundFactKind {
            rule: "bad".into(),
            kind: "nonexistent_kind".into(),
        };
        assert!(
            verify_wellformedness_certificate(&g, &order, Some(&ann), &cert).is_ok(),
            "valid unbound-fact certificate must verify"
        );
        // bogus: 'type_name' IS emitted -> claiming it unbound must be rejected.
        let bogus = WellformednessCertificate::UnboundFactKind {
            rule: "x".into(),
            kind: "type_name".into(),
        };
        assert!(
            verify_wellformedness_certificate(&g, &order, Some(&ann), &bogus).is_err(),
            "claiming an emitted kind unbound must be rejected"
        );
        // without annotations the checker honestly refuses.
        assert!(verify_wellformedness_certificate(&g, &order, None, &cert).is_err());
    }

    #[test]
    fn unreachability_certificates_verify_and_reject_tampering() {
        // GRAMMAR-WELLFORMED.G.1: every dead-verdict certificate must independently re-verify, and a
        // tampered/bogus certificate must be REJECTED by the checker (the trust comes from the checker).
        // Only the SOUND unreachability reasons remain (the unsound always-succeeds verdict was
        // retired at A2.2; fixed-terminal-prefix is policy-conditional since A2.3; exact-duplicate
        // is selection-semantics-conditional since A2.4 — sound here at rule `r`'s defaults):
        //   r := "a" | "a"           exact duplicate (defaults: left/longest_match)
        //   p := "a" | "a" "b"       fixed-terminal prefix — requires @branch_policy: ordered
        let mut g = HashMap::new();
        g.insert("r".into(), or(vec![token("string", "a"), token("string", "a")]));
        g.insert(
            "p".into(),
            or(vec![token("string", "a"), seq(vec![token("string", "a"), token("string", "b")])]),
        );
        let order: Vec<String> = vec!["r".into(), "p".into()];
        let ann = policy_annotations("p", "ordered");
        let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ann));
        assert_eq!(issues.len(), 2, "expected the duplicate + the ordered fixed-prefix findings");
        // (1) every real certificate independently re-verifies (under the same annotations).
        for iss in &issues {
            let cert = iss.certificate();
            assert!(
                verify_unreachability_certificate(&g, Some(&ann), &cert).is_ok(),
                "valid certificate must verify: {cert:?} -> {:?}",
                verify_unreachability_certificate(&g, Some(&ann), &cert)
            );
        }
        // (2) tamper: point the dead alternative at the shadower itself (by not < dead) -> rejected.
        let mut tampered = issues.iter().find(|i| i.rule == "r").unwrap().certificate();
        tampered.dead_index = 0;
        assert!(
            verify_unreachability_certificate(&g, Some(&ann), &tampered).is_err(),
            "tampered certificate (dead_index == shadower) must be rejected"
        );
        // (3) bogus: claim an exact-duplicate relation where the alternatives are NOT identical.
        let bogus = UnreachabilityCertificate {
            rule: "p".into(),
            node_path: "root".into(),
            dead_index: 1,
            reason: UnreachabilityReason::DuplicateOf { by: 0 },
        };
        assert!(
            verify_unreachability_certificate(&g, Some(&ann), &bogus).is_err(),
            "bogus duplicate claim must be rejected (the alternatives are not identical)"
        );
        // (4) a path that does not resolve is rejected.
        let bad_path = UnreachabilityCertificate {
            rule: "p".into(),
            node_path: "root/s9".into(),
            dead_index: 1,
            reason: UnreachabilityReason::FixedTerminalPrefixBy { by: 0 },
        };
        assert!(
            verify_unreachability_certificate(&g, Some(&ann), &bad_path).is_err(),
            "unresolvable path must be rejected"
        );
        // (5) A2.3 — a STALE/POLICY-FALSE fixed-prefix certificate is rejected: the same structural
        // relation, presented for a rule at the DEFAULT longest_match policy (annotations absent or
        // policy non-ordered), where the later alternative is LIVE (PARSE-HARNESS.8).
        let stale = UnreachabilityCertificate {
            rule: "p".into(),
            node_path: "root".into(),
            dead_index: 1,
            reason: UnreachabilityReason::FixedTerminalPrefixBy { by: 0 },
        };
        assert!(
            verify_unreachability_certificate(&g, None, &stale).is_err(),
            "a fixed-prefix certificate without an ordered policy must be rejected"
        );
        let lm = policy_annotations("p", "longest_match");
        assert!(
            verify_unreachability_certificate(&g, Some(&lm), &stale).is_err(),
            "a fixed-prefix certificate for a longest_match rule must be rejected"
        );
        // (6) A2.3 — a branch-phase predicate on the rule likewise invalidates the certificate.
        let mut blocked = policy_annotations("p", "ordered");
        blocked.semantic_annotations.get_mut("p").unwrap().push(branch_phase_predicate_ann());
        assert!(
            verify_unreachability_certificate(&g, Some(&blocked), &stale).is_err(),
            "a fixed-prefix certificate for a rule with branch-phase predicates must be rejected"
        );
    }

    #[test]
    fn always_succeeds_is_a_non_verdict_note_not_a_shadowing_finding() {
        // GRAMMAR-WELLFORMED.A2.2: an earlier alternative that ALWAYS SUCCEEDS is a NON-VERDICT smell
        // (`detect_always_succeeds_alternatives`), NOT a shadowing/deadness verdict — PGEN backtracks /
        // longest-matches, so the later branch is reachable (the old `EarlierAlwaysMatches` verdict that
        // called it dead was retired as unsound).
        //   opt    := "x"? | "y"           `"x"?` always succeeds, `"y"` later
        //   star   := "z"* | "w"           `"z"*` always succeeds, `"w"` later
        //   allopt := ("a"? "b"?) | "c"    an all-optional sequence always succeeds, `"c"` later
        //   nref   := nullable_rule | "d"  a ref to an always-succeeding rule, `"d"` later
        let mut g = HashMap::new();
        g.insert("opt".into(), or(vec![quant(token("string", "x"), "?"), token("string", "y")]));
        g.insert("star".into(), or(vec![quant(token("string", "z"), "*"), token("string", "w")]));
        g.insert(
            "allopt".into(),
            or(vec![
                seq(vec![quant(token("string", "a"), "?"), quant(token("string", "b"), "?")]),
                token("string", "c"),
            ]),
        );
        g.insert("nref".into(), or(vec![rule_ref("nullable_rule"), token("string", "d")]));
        g.insert("nullable_rule".into(), quant(token("string", "n"), "?"));
        let order: Vec<String> = vec![
            "opt".into(),
            "star".into(),
            "allopt".into(),
            "nref".into(),
            "nullable_rule".into(),
        ];
        // (1) NONE of these is a shadowing (unreachability) verdict anymore.
        let shadow = detect_ordered_choice_shadowing(&g, &order, None);
        assert!(
            shadow.is_empty(),
            "always-succeeds must NOT be flagged as a shadowing/deadness verdict: {shadow:?}"
        );
        // (2) each IS surfaced as a non-verdict always-succeeds note on the earlier (index-0) alternative.
        let notes = detect_always_succeeds_alternatives(&g, &order);
        for rule in ["opt", "star", "allopt", "nref"] {
            assert!(
                notes.iter().any(|n| matches!(n,
                    WellformednessIssue::AlwaysSucceedsAlternative { rule: r, always_index, .. }
                    if r == rule && *always_index == 0)),
                "rule '{rule}' must carry an AlwaysSucceedsAlternative note on alt #0: {notes:?}"
            );
        }
        // (3) the note wording makes NO unreachability claim (soundness of the message). The precise
        // wrong phrasings are the retired verdict's — "is unreachable" and "PEG commits to". (The word
        // "deadness" appears only in the DISCLAIMER "not a deadness verdict", which is intended.)
        for n in &notes {
            let m = n.message();
            assert!(
                !m.contains("is unreachable") && !m.contains("PEG commits to"),
                "note must make no deadness verdict: {m}"
            );
        }
    }

    #[test]
    fn lookahead_earlier_branch_does_not_shadow() {
        // A syntactic predicate is nullable (consumes nothing) but CAN FAIL — so it does NOT
        // always succeed and must NOT shadow a later branch (the soundness line that separates
        // `always_succeeds` from `nullable`).
        //   pos := &"a" | "b"     (&"a" fails on input not starting "a" → "b" reachable)
        //   neg := !"a" | "a"     (!"a" fails on input starting "a" → "a" reachable)
        let mut g = HashMap::new();
        g.insert("pos".into(), or(vec![look(token("string", "a"), true), token("string", "b")]));
        g.insert("neg".into(), or(vec![look(token("string", "a"), false), token("string", "a")]));
        let order: Vec<String> = vec!["pos".into(), "neg".into()];
        let issues = detect_ordered_choice_shadowing(&g, &order, None);
        assert!(
            issues.is_empty(),
            "a lookahead earlier branch can fail, so it must not shadow a later branch: {issues:?}"
        );
        // The same soundness line for the non-verdict note: a lookahead does NOT always-succeed, so it
        // must NOT produce an AlwaysSucceedsAlternative note either.
        let notes = detect_always_succeeds_alternatives(&g, &order);
        assert!(
            notes.is_empty(),
            "a lookahead earlier branch can fail → no always-succeeds note: {notes:?}"
        );
    }

    #[test]
    fn no_false_positive_distinct_or_longer_first() {
        // (a) distinct terminals; (b) longer-before-shorter (`ab | a`: `a` IS reachable on
        // input "a" alone, so NOT shadowed); (c) rule-reference alternatives (a rule can
        // fail, so it is unsound to treat as a guaranteed prefix).
        let mut g = HashMap::new();
        g.insert("distinct".into(), or(vec![token("string", "a"), token("string", "b")]));
        g.insert(
            "longer_first".into(),
            or(vec![seq(vec![token("string", "a"), token("string", "b")]), token("string", "a")]),
        );
        g.insert("rule_alts".into(), or(vec![rule_ref("x"), rule_ref("y")]));
        g.insert("x".into(), token("string", "x"));
        g.insert("y".into(), token("string", "y"));
        let order: Vec<String> = vec![
            "distinct".into(),
            "longer_first".into(),
            "rule_alts".into(),
            "x".into(),
            "y".into(),
        ];
        let issues = detect_ordered_choice_shadowing(&g, &order, None);
        assert!(
            issues.is_empty(),
            "no false positives on distinct/longer-first/rule-ref alternatives: {issues:?}"
        );
        // The same inputs stay clean under an ordered policy too (distinct terminals don't prefix;
        // longer-first means the earlier alt is not a prefix of the later; rule-refs can fail).
        for rule in ["distinct", "longer_first", "rule_alts"] {
            let ann = policy_annotations(rule, "ordered");
            let issues = detect_ordered_choice_shadowing(&g, &order, Some(&ann));
            assert!(
                issues.is_empty(),
                "no ordered-policy false positives on '{rule}': {issues:?}"
            );
        }
    }

    /// PARSE-SOTA.8.1 prerequisite — verify the analyses on a REAL shipped grammar:
    /// NO left-recursion (a hard error if found — would block wiring the reject) and
    /// REPORT shadowing findings for review. Env-gated (skips when the compiled-grammar
    /// artifact is absent, e.g. fresh CI). Run with:
    ///   PGEN_WELLFORMEDNESS_GEN_AST=<…/systemverilog_gen_ast.json> cargo test --lib \
    ///     shipped_grammar_is_well_formed -- --nocapture
    #[test]
    fn detects_nullable_repetition() {
        // r := nullable_body*     (unbounded `*` over a nullable body -> WARN)
        // nullable_body := "x"?   (nullable: min 0)
        let mut g = HashMap::new();
        g.insert(
            "r".to_string(),
            ASTNode::Quantified {
                element: Box::new(rule_ref("nullable_body")),
                quantifier: "*".to_string(),
            },
        );
        g.insert(
            "nullable_body".to_string(),
            ASTNode::Quantified {
                element: Box::new(token("string", "x")),
                quantifier: "?".to_string(),
            },
        );
        let order = vec!["r".to_string(), "nullable_body".to_string()];
        let issues = detect_nullable_repetition(&g, &order);
        assert_eq!(
            issues.len(),
            1,
            "exactly one nullable-repetition site (`r := nullable_body*`); got {:?}",
            issues
        );
        assert!(
            matches!(&issues[0], WellformednessIssue::NullableRepetition { rule, .. } if rule == "r"),
            "the flagged rule must be `r`; got {:?}",
            issues[0]
        );
    }

    #[test]
    fn no_false_positive_nonnullable_or_bounded_repetition() {
        // r := a*   (unbounded but `a` is NON-nullable -> fine)
        // s := a?   (bounded -> never flagged regardless of nullability)
        // a := "x"  (consumes input -> non-nullable)
        let mut g = HashMap::new();
        g.insert(
            "r".to_string(),
            ASTNode::Quantified {
                element: Box::new(rule_ref("a")),
                quantifier: "*".to_string(),
            },
        );
        g.insert(
            "s".to_string(),
            ASTNode::Quantified {
                element: Box::new(rule_ref("a")),
                quantifier: "?".to_string(),
            },
        );
        g.insert("a".to_string(), token("string", "x"));
        let order = vec!["r".to_string(), "s".to_string(), "a".to_string()];
        let issues = detect_nullable_repetition(&g, &order);
        assert!(
            issues.is_empty(),
            "non-nullable `a*` and bounded `a?` must NOT be flagged; got {:?}",
            issues
        );
    }

    #[test]
    fn shipped_grammar_is_well_formed() {
        let Ok(path) = std::env::var("PGEN_WELLFORMEDNESS_GEN_AST") else {
            eprintln!("skip: set PGEN_WELLFORMEDNESS_GEN_AST to a gen_ast.json to run");
            return;
        };
        let data = std::fs::read_to_string(&path).expect("read gen_ast.json");
        let v: serde_json::Value = serde_json::from_str(&data).expect("parse gen_ast.json");
        let grammar: HashMap<String, ASTNode> =
            serde_json::from_value(v["grammar_tree"].clone()).expect("grammar_tree");
        let rule_order: Vec<String> =
            serde_json::from_value(v["rule_order"].clone()).expect("rule_order");
        eprintln!("loaded grammar: {} rules", grammar.len());

        // Left recursion is INFORMATIONAL for PGEN (handled by LR elimination + the
        // runtime mutual-recursion handler) — report, do NOT fail. Verified on the SV
        // grammar: 28 left-recursive rules, all parse fine.
        let lr = detect_left_recursion(&grammar, &rule_order);
        eprintln!("left-recursive rules (informational — PGEN handles these): {}", lr.len());
        for i in lr.iter().take(5) {
            eprintln!("  {}", i.message());
        }

        // NON-TERMINATING rules are the genuine, reject-worthy defect — assert NONE.
        let nonterm = detect_nonterminating_rules(&grammar, &rule_order);
        for i in &nonterm {
            eprintln!("NON-TERMINATING: {}", i.message());
        }
        assert!(
            nonterm.is_empty(),
            "shipped grammar has {} non-terminating rule(s) — genuinely ill-formed",
            nonterm.len()
        );

        let shadow = detect_ordered_choice_shadowing(&grammar, &rule_order, None);
        eprintln!("shadowing findings: {} (soft — review for false positives)", shadow.len());
        for s in shadow.iter().take(15) {
            eprintln!("  {}", s.message());
        }
    }

    #[test]
    fn shadowing_reports_nested_or_node_path() {
        // r := "p" ("a" | "a")   → the dup is in a NESTED Or; path must point at it.
        let mut g = HashMap::new();
        g.insert(
            "r".into(),
            seq(vec![
                token("string", "p"),
                or(vec![token("string", "a"), token("string", "a")]),
            ]),
        );
        let order: Vec<String> = vec!["r".into()];
        let issues = detect_ordered_choice_shadowing(&g, &order, None);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].node_path, "root/s1", "path must locate the nested Or");
    }

    // ---- VERILOG-2005-PROFILE.6.6: per-profile residual classification (P1 + P2) ----

    /// The pre-filter rule universe for the P1/P2 tests: the ACTIVE tree's rules plus the rules
    /// the "profile" pruned (so pruned references read as unsatisfiable, not external).
    fn full_with(active: &HashMap<String, ASTNode>, pruned: &[&str]) -> HashSet<String> {
        let mut full: HashSet<String> = active.keys().cloned().collect();
        full.extend(pruned.iter().map(|s| s.to_string()));
        full
    }

    #[test]
    fn p1_stranded_rule_is_not_live_and_second_entry_rescues_its_cohort() {
        // ACTIVE tree (post profile filter): the filter pruned `host` (the only referencer of
        // `stranded`), so `stranded` survives UNREFERENCED — the exact shape the
        // unreferenced→secondary-root heuristic mis-promotes. P1 must NOT treat it as a root.
        // `lib_root` is a second DECLARED entry whose cohort must stay live.
        let mut g = HashMap::new();
        g.insert("entry".into(), rule_ref("a"));
        g.insert("a".into(), token("string", "x"));
        g.insert("stranded".into(), token("string", "y"));
        g.insert("lib_root".into(), rule_ref("lib_item"));
        g.insert("lib_item".into(), token("string", "z"));
        let order: Vec<String> =
            vec!["entry".into(), "a".into(), "stranded".into(), "lib_root".into(), "lib_item".into()];
        let full = full_with(&g, &["host"]);
        let no_dead = HashSet::new();

        // Single-entry universe: the stranded rule AND the other entry's cohort are not live.
        let live = profile_entry_positively_live(&g, &order, &full, &["entry".into()], &no_dead);
        assert!(live.contains("entry") && live.contains("a"));
        assert!(!live.contains("stranded"), "an unreferenced stranded rule must NOT self-root");
        assert!(!live.contains("lib_item"), "another entry's cohort is not live under one entry");

        // Declaring the second entry rescues exactly its cohort — never the stranded rule.
        let live2 = profile_entry_positively_live(
            &g,
            &order,
            &full,
            &["entry".into(), "lib_root".into()],
            &no_dead,
        );
        assert!(live2.contains("lib_root") && live2.contains("lib_item"));
        assert!(!live2.contains("stranded"));
    }

    #[test]
    fn p1_edges_are_satisfiability_honest_and_lookaheads_emit_none() {
        // entry := ( pruned_ref target ) | b        — alternative 1 mandatorily crosses a PRUNED
        // rule, so `target` gets NO edge from it (class B: a spurious reach path through a gated
        // mandatory sibling). guard := !target b     — a lookahead reference is no positive edge.
        let mut g = HashMap::new();
        g.insert(
            "entry".into(),
            or(vec![seq(vec![rule_ref("pruned"), rule_ref("target")]), rule_ref("b")]),
        );
        g.insert("target".into(), token("string", "t"));
        g.insert("b".into(), seq(vec![look(rule_ref("target"), false), token("string", "b")]));
        let order: Vec<String> = vec!["entry".into(), "target".into(), "b".into()];
        let full = full_with(&g, &["pruned"]);
        let live =
            profile_entry_positively_live(&g, &order, &full, &["entry".into()], &HashSet::new());
        assert!(live.contains("b"), "the satisfiable alternative stays live");
        assert!(
            !live.contains("target"),
            "no positive edge through an unsatisfiable alternative or a lookahead"
        );
    }

    #[test]
    fn p2_unproducible_gate_and_cascade_are_classified_and_escapes_stay_genuine() {
        // The v2005 class-A shape in miniature:
        //   entry     := use_site | cascade | escape | negative | plain
        //   producer  := "decl"        @emit_fact(type_name)   — but its ONLY referencer is
        //                                                        PRUNED, so it is NOT live
        //   use_site  := "id"          @predicate has_fact(type_name, x)   → gate-dead
        //   cascade   := use_site "!"                                       → dead via use_site
        //   escape    := use_site | "ok"                                    → has an escape: live
        //   negative  := "id2"         @predicate lacks_fact(type_name, x)  → negative gate: live
        let mut g = HashMap::new();
        g.insert(
            "entry".into(),
            or(vec![
                rule_ref("use_site"),
                rule_ref("cascade"),
                rule_ref("escape"),
                rule_ref("negative"),
                rule_ref("plain"),
            ]),
        );
        g.insert("producer".into(), token("string", "decl"));
        g.insert("use_site".into(), token("string", "id"));
        g.insert("cascade".into(), seq(vec![rule_ref("use_site"), token("string", "!")]));
        g.insert("escape".into(), or(vec![rule_ref("use_site"), token("string", "ok")]));
        g.insert("negative".into(), token("string", "id2"));
        g.insert("plain".into(), token("string", "p"));
        let order: Vec<String> = vec![
            "entry".into(),
            "producer".into(),
            "use_site".into(),
            "cascade".into(),
            "escape".into(),
            "negative".into(),
            "plain".into(),
        ];
        let full = full_with(&g, &["pruned_host"]);
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("producer".into(), vec![emit_fact_ann("type_name")]);
        ann.semantic_annotations
            .insert("use_site".into(), vec![predicate_ann("has_fact(type_name, x)")]);
        ann.semantic_annotations
            .insert("negative".into(), vec![predicate_ann("lacks_fact(type_name, x)")]);
        let unknown: Vec<String> = vec![
            "producer".into(),
            "use_site".into(),
            "cascade".into(),
            "escape".into(),
            "negative".into(),
            "plain".into(),
        ];
        let c = classify_profile_residual(
            &g,
            &order,
            &full,
            &["entry".into()],
            Some(&ann),
            &unknown,
        );
        assert!(!c.degraded_inert);
        // The producer is entry-unreachable (its referencer was pruned) — class (i).
        assert_eq!(c.profile_entry_unreachable, vec!["producer".to_string()]);
        // The use-site's kind has no LIVE emitter → gate-dead; the cascade follows — class (ii).
        assert_eq!(
            c.store_unproducible,
            vec![
                ("use_site".to_string(), "gate kind 'type_name' unproducible".to_string()),
                ("cascade".to_string(), "mandatory descent forces 'use_site'".to_string()),
            ]
        );
        // The escape-carrying rule, the negative-gated rule, and the plain rule stay honest.
        assert_eq!(
            c.genuine,
            vec!["escape".to_string(), "negative".to_string(), "plain".to_string()]
        );
    }

    #[test]
    fn profile_proof_gathering_covers_p1_and_p2_and_checker_rejects_live_and_genuine_rules() {
        // VERILOG-2005-PROFILE.6.7: the class-A miniature — `producer` is P1 (its ONLY referencer is
        // pruned, so it survives unreferenced but is entry-unreachable), `use_site` is P2 (its
        // store-gate kind has no LIVE emitter), `escape`/`plain`/`entry` are genuine/live.
        let mut g = HashMap::new();
        g.insert(
            "entry".into(),
            or(vec![rule_ref("use_site"), rule_ref("escape"), rule_ref("plain")]),
        );
        g.insert("producer".into(), token("string", "decl"));
        g.insert("use_site".into(), token("string", "id"));
        g.insert("escape".into(), or(vec![rule_ref("use_site"), token("string", "ok")]));
        g.insert("plain".into(), token("string", "p"));
        let order: Vec<String> = vec![
            "entry".into(),
            "producer".into(),
            "use_site".into(),
            "escape".into(),
            "plain".into(),
        ];
        let full = full_with(&g, &["pruned_host"]);
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("producer".into(), vec![emit_fact_ann("type_name")]);
        ann.semantic_annotations
            .insert("use_site".into(), vec![predicate_ann("has_fact(type_name, x)")]);
        let entries = vec!["entry".to_string()];

        // The gatherer covers exactly the P1∪P2 set, and EVERY proposed proof re-verifies.
        let (covered, failures) = gather_verified_profile_proof_covered_rules(
            &g,
            &order,
            &full,
            &entries,
            Some(&ann),
            "test_profile",
        );
        assert!(failures.is_empty(), "every proposed per-profile proof must re-verify: {failures:?}");
        assert!(covered.contains("producer"), "P1 entry-unreachable rule is proof-covered");
        assert!(covered.contains("use_site"), "P2 store-unproducible rule is proof-covered");
        assert!(
            !covered.contains("escape") && !covered.contains("plain") && !covered.contains("entry"),
            "a genuine/live rule is NEVER covered by a per-profile proof"
        );

        // The checker independently ACCEPTS a valid P1 cert, REJECTS one for a LIVE rule, and
        // REJECTS a cert whose carried entry universe differs from the run's.
        let good_p1 = WellformednessCertificate::ProfileEntryUnreachable {
            rule: "producer".into(),
            profile: "test_profile".into(),
            entries: entries.clone(),
        };
        assert!(verify_profile_certificate(&g, &order, &full, &entries, Some(&ann), &good_p1).is_ok());
        let bad_p1 = WellformednessCertificate::ProfileEntryUnreachable {
            rule: "plain".into(),
            profile: "test_profile".into(),
            entries: entries.clone(),
        };
        assert!(
            verify_profile_certificate(&g, &order, &full, &entries, Some(&ann), &bad_p1).is_err(),
            "a live rule is NOT profile-entry-unreachable"
        );
        let mismatched = WellformednessCertificate::ProfileEntryUnreachable {
            rule: "producer".into(),
            profile: "test_profile".into(),
            entries: vec!["entry".into(), "other".into()],
        };
        assert!(
            verify_profile_certificate(&g, &order, &full, &entries, Some(&ann), &mismatched).is_err(),
            "a cert whose entry universe differs from the run's must be rejected"
        );

        // The checker ACCEPTS a valid P2 cert and REJECTS one for a genuine (live, ungated) rule.
        let good_p2 = WellformednessCertificate::ProfileUnproducibleGate {
            rule: "use_site".into(),
            profile: "test_profile".into(),
            reason: "gate kind 'type_name' unproducible".into(),
        };
        assert!(verify_profile_certificate(&g, &order, &full, &entries, Some(&ann), &good_p2).is_ok());
        let bad_p2 = WellformednessCertificate::ProfileUnproducibleGate {
            rule: "plain".into(),
            profile: "test_profile".into(),
            reason: "irrelevant".into(),
        };
        assert!(
            verify_profile_certificate(&g, &order, &full, &entries, Some(&ann), &bad_p2).is_err(),
            "a genuine rule is NOT store-unproducible"
        );

        // The GENERIC verifier refuses the profile variants (it lacks the entry universe / pre-filter
        // set) — routing them here is mandatory, not optional.
        assert!(verify_wellformedness_certificate(&g, &order, Some(&ann), &good_p1).is_err());
    }

    #[test]
    fn p2_live_emitter_keeps_gate_satisfiable_and_import_degrades_inert() {
        // (a) With the producer LIVE (referenced from the entry), the same gate is satisfiable —
        // the gated rule is genuine. (b) With `@import_from_library` on a live rule, P2 makes NO
        // store claims at all (degraded inert), while P1 still classifies entry-unreachability.
        let mut g = HashMap::new();
        g.insert("entry".into(), or(vec![rule_ref("producer"), rule_ref("use_site")]));
        g.insert("producer".into(), token("string", "decl"));
        g.insert("use_site".into(), token("string", "id"));
        g.insert("stranded".into(), token("string", "s"));
        let order: Vec<String> =
            vec!["entry".into(), "producer".into(), "use_site".into(), "stranded".into()];
        let full = full_with(&g, &["pruned_host"]);
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("producer".into(), vec![emit_fact_ann("type_name")]);
        ann.semantic_annotations
            .insert("use_site".into(), vec![predicate_ann("has_fact(type_name, x)")]);
        let unknown: Vec<String> = vec!["use_site".into(), "stranded".into()];
        let c = classify_profile_residual(
            &g,
            &order,
            &full,
            &["entry".into()],
            Some(&ann),
            &unknown,
        );
        assert!(!c.degraded_inert);
        assert!(c.store_unproducible.is_empty(), "a live emitter satisfies the gate: {c:?}");
        assert_eq!(c.genuine, vec!["use_site".to_string()]);
        assert_eq!(c.profile_entry_unreachable, vec!["stranded".to_string()]);

        // (b) the degradation trigger: an @import_from_library on a LIVE rule. Rebuild with the
        // producer NOT live (so the gate WOULD be dead) — the import must suppress the claim.
        let mut g2 = g.clone();
        g2.insert("entry".into(), rule_ref("use_site"));
        let mut ann2 = Annotations::default();
        ann2.semantic_annotations.insert("producer".into(), vec![emit_fact_ann("type_name")]);
        ann2.semantic_annotations.insert(
            "use_site".into(),
            vec![
                predicate_ann("has_fact(type_name, x)"),
                sem_named(
                    "import_from_library",
                    crate::ast_pipeline::UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".into(),
                            value: crate::ast_pipeline::UnifiedSemanticValue::Identifier(
                                "package".into(),
                            ),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name_from".into(),
                            value: crate::ast_pipeline::UnifiedSemanticValue::RuleReference(
                                "$1".into(),
                            ),
                        },
                    ]),
                ),
            ],
        );
        let unknown2: Vec<String> = vec!["use_site".into()];
        let c2 = classify_profile_residual(
            &g2,
            &order,
            &full,
            &["entry".into()],
            Some(&ann2),
            &unknown2,
        );
        assert!(c2.degraded_inert, "a live @import_from_library must degrade P2 to inert");
        assert!(c2.store_unproducible.is_empty(), "no store claim under degradation: {c2:?}");
        assert_eq!(c2.genuine, vec!["use_site".to_string()]);
    }

    #[test]
    fn p2_or_required_kinds_intersect_and_count_gate_needs_literal_min_one() {
        // (a) `has_fact(a, x) || has_fact(b, x)` REQUIRES neither kind alone (intersection) —
        // with only `a` unproducible the rule stays live. (b) `fact_count_at_least` gates only
        // with a literal count ≥ 1: a dynamic count claims nothing.
        let mut g = HashMap::new();
        g.insert("entry".into(), or(vec![rule_ref("either"), rule_ref("counted"), rule_ref("emit_b")]));
        g.insert("either".into(), token("string", "e"));
        g.insert("counted".into(), token("string", "c"));
        g.insert("emit_b".into(), token("string", "b"));
        let order: Vec<String> =
            vec!["entry".into(), "either".into(), "counted".into(), "emit_b".into()];
        let full = full_with(&g, &[]);
        let mut ann = Annotations::default();
        ann.semantic_annotations.insert("emit_b".into(), vec![emit_fact_ann("b")]);
        ann.semantic_annotations
            .insert("either".into(), vec![predicate_ann("has_fact(a, x) || has_fact(b, x)")]);
        ann.semantic_annotations
            .insert("counted".into(), vec![predicate_ann("fact_count_at_least(a, $n)")]);
        let unknown: Vec<String> = vec!["either".into(), "counted".into()];
        let c = classify_profile_residual(
            &g,
            &order,
            &full,
            &["entry".into()],
            Some(&ann),
            &unknown,
        );
        assert!(
            c.store_unproducible.is_empty(),
            "an Or-escape kind and a dynamic count must claim nothing: {c:?}"
        );
        assert_eq!(c.genuine, vec!["either".to_string(), "counted".to_string()]);

        // The AND form DOES require the unproducible kind — the claim fires.
        let mut ann2 = Annotations::default();
        ann2.semantic_annotations.insert("emit_b".into(), vec![emit_fact_ann("b")]);
        ann2.semantic_annotations
            .insert("either".into(), vec![predicate_ann("has_fact(a, x) && has_fact(b, x)")]);
        let unknown2: Vec<String> = vec!["either".into()];
        let c2 = classify_profile_residual(
            &g,
            &order,
            &full,
            &["entry".into()],
            Some(&ann2),
            &unknown2,
        );
        assert_eq!(
            c2.store_unproducible,
            vec![("either".to_string(), "gate kind 'a' unproducible".to_string())]
        );
    }

    #[test]
    fn p2_stranding_through_a_store_dead_rule_is_reported() {
        // `inner` is reachable ONLY through the gate-dead `use_site` — the fixpoint removes the
        // dead rule's edges, so `inner` leaves the live set and is reported as stranded.
        let mut g = HashMap::new();
        g.insert("entry".into(), rule_ref("use_site"));
        g.insert("use_site".into(), rule_ref("inner"));
        g.insert("inner".into(), token("string", "i"));
        let order: Vec<String> = vec!["entry".into(), "use_site".into(), "inner".into()];
        let full = full_with(&g, &[]);
        let mut ann = Annotations::default();
        ann.semantic_annotations
            .insert("use_site".into(), vec![predicate_ann("has_fact(type_name, x)")]);
        let unknown: Vec<String> = vec!["use_site".into(), "inner".into()];
        let c = classify_profile_residual(
            &g,
            &order,
            &full,
            &["entry".into()],
            Some(&ann),
            &unknown,
        );
        assert_eq!(
            c.store_unproducible,
            vec![
                ("use_site".to_string(), "gate kind 'type_name' unproducible".to_string()),
                ("inner".to_string(), "stranded by the store fixpoint".to_string()),
            ]
        );
        assert!(c.genuine.is_empty());
    }

    // ---- ENGINE-UNIVERSAL-SERVICES.106: a return template binding a LOOKAHEAD child ----------

    /// One helper so every arm below is a statement about the DETECTOR and not about scaffolding.
    fn lookahead_slot_case(
        branch: ASTNode,
        template: UnifiedReturnAST,
        spelling: &str,
    ) -> Vec<WellformednessIssue> {
        use crate::ast_pipeline::BranchAnnotation;
        let grammar: HashMap<String, ASTNode> = HashMap::from([("s".to_string(), branch)]);
        let mut annotations = Annotations::default();
        annotations.branch_return_annotations.insert(
            "s".to_string(),
            vec![Some(BranchAnnotation {
                annotation_type: "return_object".to_string(),
                annotation_content: spelling.to_string(),
                parsed_ast: Some(template),
            })],
        );
        detect_lookahead_slot_templates(&grammar, &["s".to_string()], Some(&annotations))
    }

    fn la(name: &str) -> ASTNode {
        ASTNode::Lookahead {
            element: Box::new(rule_ref(name)),
            positive: false,
        }
    }

    fn star(elements: Vec<ASTNode>) -> ASTNode {
        ASTNode::Quantified {
            element: Box::new(ASTNode::Sequence { elements }),
            quantifier: "*".to_string(),
        }
    }

    #[test]
    fn la_slot_a_positional_ref_on_a_lookahead_child_is_reported() {
        // `s := !kw_type ident assign data_type -> {name: $1, value: $2}` — the SHIPPED shape of
        // `type_assignment_sv_2017` from release 1.0.79 to 1.0.229: `$1` is the GUARD, so every
        // `parameter type T = int` read `name: []` and lost its default type for 150 releases.
        let issues = lookahead_slot_case(
            ASTNode::Sequence {
                elements: vec![la("kw_type"), rule_ref("ident"), rule_ref("data_type")],
            },
            UnifiedReturnAST::Object {
                properties: HashMap::from([
                    (
                        "name".to_string(),
                        Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
                    ),
                    (
                        "value".to_string(),
                        Box::new(UnifiedReturnAST::PositionalRef { index: 2 }),
                    ),
                ]),
            },
            "{name: $1, value: $2}",
        );
        assert_eq!(issues.len(), 1, "expected exactly the $1 finding: {issues:?}");
        assert!(
            matches!(&issues[0], WellformednessIssue::TemplateBindsLookaheadChild { kind, .. } if *kind == "la_slot"),
            "{issues:?}"
        );
    }

    #[test]
    fn slice_child_an_extraction_landing_on_the_guard_is_reported() {
        // `s := item ( !dot comma item )* -> [$1, $2::2*]` — the `.13c.2s` argument lists: the
        // guard is child 1, so `::2*` takes the COMMA and `::1*` would take the guard itself.
        // ⛔ The index is stored ZERO-BASED (`$2::2*` is `Index(1)`), which is the arithmetic the
        // first cut of this detector got wrong while still printing a finding.
        let branch = ASTNode::Sequence {
            elements: vec![
                rule_ref("item"),
                star(vec![la("dot"), rule_ref("comma"), rule_ref("item")]),
            ],
        };
        let guard_slice = UnifiedReturnAST::Array {
            elements: vec![UnifiedReturnAST::QuantifiedExtraction {
                base: Box::new(UnifiedReturnAST::PositionalRef { index: 2 }),
                target: ExtractionTarget::Index(0),
            }],
        };
        let issues = lookahead_slot_case(branch.clone(), guard_slice, "[$2::1*]");
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(
            matches!(&issues[0], WellformednessIssue::TemplateBindsLookaheadChild { kind, .. } if *kind == "slice_child"),
            "{issues:?}"
        );

        // ⭐ THE TWO-SIDED HALF: `::3*` on the SAME group is the CORRECTED spelling and must be
        // silent. `list_of_type_assignments` ships exactly that over a guard-opened group, so a
        // rule "any extraction on a guard-opened group is suspect" would fire on the shipped
        // grammar — which is why the separator-shift kind is left to the textual auditor.
        let corrected = UnifiedReturnAST::Array {
            elements: vec![UnifiedReturnAST::QuantifiedExtraction {
                base: Box::new(UnifiedReturnAST::PositionalRef { index: 2 }),
                target: ExtractionTarget::Index(2),
            }],
        };
        assert!(
            lookahead_slot_case(branch, corrected, "[$2::3*]").is_empty(),
            "the correctly renumbered extraction must be silent"
        );
    }

    #[test]
    fn slice_arity_an_extraction_past_the_group_is_reported() {
        let issues = lookahead_slot_case(
            ASTNode::Sequence {
                elements: vec![
                    rule_ref("item"),
                    star(vec![la("dot"), rule_ref("comma"), rule_ref("item")]),
                ],
            },
            UnifiedReturnAST::QuantifiedExtraction {
                base: Box::new(UnifiedReturnAST::PositionalRef { index: 2 }),
                target: ExtractionTarget::Index(8),
            },
            "$2::9*",
        );
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(
            matches!(&issues[0], WellformednessIssue::TemplateBindsLookaheadChild { kind, .. } if *kind == "slice_arity"),
            "{issues:?}"
        );
    }

    #[test]
    fn slice_base_an_extraction_from_no_group_is_reported_and_one_from_any_group_of_parts_is_not() {
        let take = |slot: ASTNode| {
            lookahead_slot_case(
                ASTNode::Sequence { elements: vec![rule_ref("item"), slot] },
                UnifiedReturnAST::QuantifiedExtraction {
                    base: Box::new(UnifiedReturnAST::PositionalRef { index: 2 }),
                    target: ExtractionTarget::Index(1),
                },
                "$2::2",
            )
        };
        let quantified = |element: ASTNode, quantifier: &str| ASTNode::Quantified {
            element: Box::new(element),
            quantifier: quantifier.to_string(),
        };
        let pair = || ASTNode::Sequence { elements: vec![rule_ref("assign"), rule_ref("value")] };
        for quantifier in ["?", "*", "+"] {
            assert!(take(quantified(pair(), quantifier)).is_empty(), "{quantifier}");
        }
        assert!(take(pair()).is_empty(), "a group that stands once");
        let choice = ASTNode::Or { alternatives: vec![pair(), pair()] };
        for slot in [rule_ref("value"), choice.clone(), quantified(choice, "?")] {
            let issues = take(slot);
            assert!(
                matches!(&issues[..], [WellformednessIssue::TemplateBindsLookaheadChild { kind, .. }] if *kind == "slice_base"),
                "{issues:?}"
            );
        }
    }

    #[test]
    fn raw_guarded_a_group_opening_with_a_lookahead_bound_raw_is_reported() {
        // `mixed_string_parameter_port_list`'s shape: the envelope carries the guard's empty node
        // beside every item. ⛔ A group that does NOT open with a lookahead is silent, which is the
        // control that keeps this from being "any raw group bind".
        let guarded = ASTNode::Sequence {
            elements: vec![
                rule_ref("item"),
                star(vec![la("dot"), rule_ref("comma"), rule_ref("item")]),
            ],
        };
        let issues = lookahead_slot_case(
            guarded,
            UnifiedReturnAST::PositionalRef { index: 2 },
            "$2",
        );
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(
            matches!(&issues[0], WellformednessIssue::TemplateBindsLookaheadChild { kind, .. } if *kind == "raw_guarded"),
            "{issues:?}"
        );

        let unguarded = ASTNode::Sequence {
            elements: vec![
                rule_ref("item"),
                star(vec![rule_ref("comma"), rule_ref("item")]),
            ],
        };
        assert!(
            lookahead_slot_case(unguarded, UnifiedReturnAST::PositionalRef { index: 2 }, "$2")
                .is_empty(),
            "a group that does not open with a lookahead is not raw_guarded"
        );
    }

    #[test]
    fn a_lookahead_the_template_never_references_is_silent() {
        // The population is TEMPLATES, not lookaheads: a guard nothing binds is correct grammar.
        assert!(
            lookahead_slot_case(
                ASTNode::Sequence {
                    elements: vec![la("kw_type"), rule_ref("ident")],
                },
                UnifiedReturnAST::PositionalRef { index: 2 },
                "$2",
            )
            .is_empty()
        );
    }

    #[test]
    fn no_annotations_and_a_non_sequence_branch_are_both_silent() {
        let grammar: HashMap<String, ASTNode> =
            HashMap::from([("s".to_string(), rule_ref("item"))]);
        assert!(detect_lookahead_slot_templates(&grammar, &["s".to_string()], None).is_empty());
        // A branch that is not a Sequence exposes no positional slots — `positional_capture_bound`
        // returns 0 there and `W_RET_BRANCH_NOT_SEQUENCE` owns that population, not this arm.
        assert!(
            lookahead_slot_case(la("kw_type"), UnifiedReturnAST::PositionalRef { index: 1 }, "$1")
                .is_empty()
        );
    }

}
