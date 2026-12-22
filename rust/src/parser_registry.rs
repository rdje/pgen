

use crate::ast_pipeline::{ParseNode, UnifiedSemanticAST, runtime_logger, runtime_logger_box};
use serde_json::Value as JsonValue;
use crate::source_text::SourceEncodings;

// SV-EXH-PROOF.3.3.4.b.6.2.17 — rule-level targeted trace, thread-local set.
// Callers (e.g. parseability_probe) set this before invoking parse_sample_*
// functions; the parser-specific dispatch reads it and calls the parser's
// `set_trace_rules` method after construction. Thread-local because parser
// invocations may run on dedicated worker threads (see the regex parser's
// 64MB worker stack); per-thread state ensures the setting reaches the
// right parser even when off-thread.
std::thread_local! {
    static TRACE_RULES: std::cell::RefCell<Option<std::collections::HashSet<String>>> = const { std::cell::RefCell::new(None) };
    // SV-EXH-PROOF.3.3.4.b.6.2.22 — enable the live per-rule call-count
    // dashboard for parser invocations on the current thread. None
    // (default) = no dashboard. Some(N) = show the top-N rules,
    // refreshing every 250ms. SV has ~1500 rules — N is user-controlled
    // because the meaningful slice depends on the investigation.
    static DUMP_RULE_CALL_COUNTS_TOP_N: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    // SV-EXH-PROOF.3.3.4.b.6.2.22 — exclusion list for the dashboard.
    // Rules in this set are filtered out before the top-N selection,
    // so user-irrelevant always-dominant rules (e.g. `trivia` for
    // whitespace handling) don't steal display slots from the rules
    // the user actually wants to see. None = no filtering.
    static DUMP_RULE_CALL_COUNTS_EXCLUDE: std::cell::RefCell<Option<std::collections::HashSet<String>>> = const { std::cell::RefCell::new(None) };
    // RGX-0078.5.h.1 — machine-readable per-rule ENTRY-COUNT dump. When set, the
    // detail-parse path snapshots the parser's monotone rule-entry counters after the
    // parse and writes them as JSON to this path (the fusibility census's dynamic
    // input; the dashboard above is stderr-only and refresh-based, useless for a
    // sub-millisecond parse). None (default) = no dump, zero overhead.
    static DUMP_RULE_ENTRY_COUNTS_JSON: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
    // RGX-0078.5.h.1b — machine-readable per-rule OUTCOME-COUNT dump (raw entries +
    // COMMITTED entries). When set, the detail-parse path enables the transactional
    // coverage stack before the parse and writes both counters as JSON to this path:
    // `committed` is an OCCURRENCE count over the accepted derivation (C3-B: tournament
    // winners AND successful-but-losing branches survive, and a memo REPLAY contributes its
    // subtree with multiplicity), so it does NOT bound `raw` and `raw − committed` is NOT the
    // failed-speculation count — it can go negative (SV-CORPUS-GRAD.13e.12 measured `dot_star`
    // entered 1 / committed 3). Use `committed ≥ 1` as an occurrence oracle; the choice-site
    // census subtracts with `saturating_sub` and reports the excess as `committed_overshoot`.
    // None (default) = no dump, and the coverage stack stays disabled — zero overhead,
    // byte-identical behavior.
    static DUMP_RULE_OUTCOME_COUNTS_JSON: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// SV-EXH-PROOF.3.3.4.b.6.2.17 — set the rule-level trace filter for parser
/// invocations on the current thread. `None` (default) means full trace
/// (when `--trace` is also set); `Some(set)` restricts trace output to the
/// call-tree of the listed rules.
pub fn set_global_trace_rules(rules: Option<std::collections::HashSet<String>>) {
    TRACE_RULES.with(|r| *r.borrow_mut() = rules);
}

fn current_trace_rules() -> Option<std::collections::HashSet<String>> {
    TRACE_RULES.with(|r| r.borrow().clone())
}

/// SV-EXH-PROOF.3.3.4.b.6.2.22 — enable the live per-rule call-count
/// dashboard for parser invocations on the current thread. `None`
/// disables it; `Some(N)` enables it showing the top-N rules,
/// refreshed every 250ms. N is user-controlled (SV has ~1500 rules,
/// the right top-N depends on investigation).
pub fn set_global_dump_rule_call_counts(top_n: Option<usize>) {
    DUMP_RULE_CALL_COUNTS_TOP_N.with(|c| c.set(top_n));
}

fn current_dump_rule_call_counts_top_n() -> Option<usize> {
    DUMP_RULE_CALL_COUNTS_TOP_N.with(|c| c.get())
}

/// SV-EXH-PROOF.3.3.4.b.6.2.22 — set the dashboard exclusion list for
/// parser invocations on the current thread. `None` = no filtering;
/// `Some(set)` = filter these rules out before computing the top-N.
/// Used to hide always-dominant noise like `trivia` so the
/// diagnostically interesting rules win display slots.
pub fn set_global_dump_rule_call_counts_exclude(
    rules: Option<std::collections::HashSet<String>>,
) {
    DUMP_RULE_CALL_COUNTS_EXCLUDE.with(|c| *c.borrow_mut() = rules);
}

fn current_dump_rule_call_counts_exclude() -> std::collections::HashSet<String> {
    DUMP_RULE_CALL_COUNTS_EXCLUDE.with(|c| c.borrow().clone().unwrap_or_default())
}

/// RGX-0078.5.h.1 — set the per-rule ENTRY-COUNT JSON dump path for detail-parse
/// invocations on the current thread. `None` (default) disables the dump. When set,
/// `parse_sample_detail_with_profile`'s per-grammar detail functions snapshot the
/// parser's monotone rule-entry counters (the always-on `fetch_add` at every rule
/// entry — successful AND backtracked) after the parse and write them as JSON:
/// `{"grammar": …, "accepted": …, "total_entries": N, "rule_entry_counts": {rule: n}}`.
/// This is the machine-readable dual of the live `--dump-rule-call-counts` dashboard,
/// built as the fusibility census's dynamic input (deterministic for a deterministic
/// parser, so it is a re-runnable oracle).
pub fn set_global_dump_rule_entry_counts_json(path: Option<std::path::PathBuf>) {
    DUMP_RULE_ENTRY_COUNTS_JSON.with(|c| *c.borrow_mut() = path);
}

fn current_dump_rule_entry_counts_json() -> Option<std::path::PathBuf> {
    DUMP_RULE_ENTRY_COUNTS_JSON.with(|c| c.borrow().clone())
}

/// RGX-0078.5.h.1b — set the per-rule OUTCOME-COUNT JSON dump path for detail-parse
/// invocations on the current thread. `None` (default) disables the dump. When set,
/// the detail-parse functions enable the parser's transactional coverage stack before
/// the parse and write BOTH counters after it:
/// `{"grammar": …, "accepted": …, "total_entries": N, "total_committed": M,
///   "rule_entry_counts": {rule: n}, "rule_committed_counts": {rule: m},
///   "rule_memo_hit_counts": {rule: h}, "total_memo_hits": H}`.
/// ⛔ `total_entries − total_committed` is NOT the parse's failed-speculation work, and
/// neither total bounds the other: `committed` counts OCCURRENCES in the accepted
/// derivation (C3-B winners + successful-but-losing branches, memo REPLAYS with
/// multiplicity, successful-lookahead pushes kept) while `entries` counts INVOCATIONS, so
/// the difference can be negative — measured corpus-wide at −4 783 319 660
/// (SV-CORPUS-GRAD.13e.12 / ENGINE-UNIVERSAL-SERVICES.22). Read `committed ≥ 1` as an
/// occurrence oracle. This is the choice-site census's dynamic input
/// (`--report-fusibility-census` join), which subtracts per rule with `saturating_sub`
/// and reports the clamped excess as `committed_overshoot`.
/// RGX-0078.5.i.4 (P1 STEP-0): `rule_memo_hit_counts` are the parse's per-rule memo
/// HITS (fail-set + valid tainted-failure + success replays), recorded by
/// `memoized_call` under the same coverage opt-in; `raw − hits` = a rule's body
/// executions — the inline census's P1b lost-hit surface.
pub fn set_global_dump_rule_outcome_counts_json(path: Option<std::path::PathBuf>) {
    DUMP_RULE_OUTCOME_COUNTS_JSON.with(|c| *c.borrow_mut() = path);
}

fn current_dump_rule_outcome_counts_json() -> Option<std::path::PathBuf> {
    DUMP_RULE_OUTCOME_COUNTS_JSON.with(|c| c.borrow().clone())
}

/// RGX-0078.5.h.1 — snapshot a parser's per-rule entry counters (minus a pre-parse
/// baseline, so construction-time work like the SV stdlib preload never pollutes the
/// measured parse) and write them as sorted JSON. Grammar-agnostic: callers pass the
/// generated parser's own index-aligned `rule_call_counts()` / `rule_names()` surfaces.
/// A write failure is a loud unconditional warning (severity doctrine), never a panic —
/// the parse verdict itself is unaffected.
fn dump_rule_entry_counts_json(
    dump_path: &std::path::Path,
    grammar_name: &str,
    rule_names: &'static [&'static str],
    baseline: &[u64],
    counts: &[std::sync::atomic::AtomicU64],
    accepted: bool,
) {
    let mut entries = serde_json::Map::new();
    let mut total: u64 = 0;
    let mut named: Vec<(&str, u64)> = Vec::new();
    for (i, name) in rule_names.iter().enumerate() {
        let end = counts
            .get(i)
            .map(|c| c.load(std::sync::atomic::Ordering::Relaxed))
            .unwrap_or(0);
        let start = baseline.get(i).copied().unwrap_or(0);
        let delta = end.saturating_sub(start);
        if delta > 0 {
            named.push((name, delta));
            total += delta;
        }
    }
    named.sort_by(|a, b| a.0.cmp(b.0));
    for (name, delta) in named {
        entries.insert(name.to_string(), serde_json::Value::from(delta));
    }
    let payload = serde_json::json!({
        "grammar": grammar_name,
        "accepted": accepted,
        "total_entries": total,
        "rule_entry_counts": serde_json::Value::Object(entries),
    });
    let rendered = serde_json::to_string_pretty(&payload)
        .unwrap_or_else(|e| format!("{{\"error\": \"serialization failed: {e}\"}}"));
    if let Err(e) = std::fs::write(dump_path, rendered) {
        eprintln!(
            "WARNING: failed to write rule-entry-count dump '{}': {e}",
            dump_path.display()
        );
    }
}

/// RGX-0078.5.h.1 — the pre-parse counter baseline for `dump_rule_entry_counts_json`.
fn rule_entry_counts_baseline(counts: &[std::sync::atomic::AtomicU64]) -> Vec<u64> {
    counts
        .iter()
        .map(|c| c.load(std::sync::atomic::Ordering::Relaxed))
        .collect()
}

/// RGX-0078.5.h.1b — write the per-rule OUTCOME counts (raw entry delta + committed
/// count) as sorted JSON. Grammar-agnostic like `dump_rule_entry_counts_json`; the
/// committed histogram comes from the generated parser's own
/// `exercised_rule_entry_counts()` (a fold of the transactional coverage stack, so it
/// needs no baseline — `enable_coverage` clears the stack at parse start). A write
/// failure is a loud unconditional warning (severity doctrine), never a panic.
fn dump_rule_outcome_counts_json(
    dump_path: &std::path::Path,
    grammar_name: &str,
    rule_names: &'static [&'static str],
    baseline: &[u64],
    counts: &[std::sync::atomic::AtomicU64],
    committed: &[u64],
    memo_hits: &[u64],
    store_counter_deltas: [u64; 10],
    accepted: bool,
) {
    let mut entry_map = serde_json::Map::new();
    let mut committed_map = serde_json::Map::new();
    let mut memo_hit_map = serde_json::Map::new();
    let mut total_entries: u64 = 0;
    let mut total_committed: u64 = 0;
    let mut total_memo_hits: u64 = 0;
    let mut named: Vec<(&str, u64, u64, u64)> = Vec::new();
    for (i, name) in rule_names.iter().enumerate() {
        let end = counts
            .get(i)
            .map(|c| c.load(std::sync::atomic::Ordering::Relaxed))
            .unwrap_or(0);
        let start = baseline.get(i).copied().unwrap_or(0);
        let entries = end.saturating_sub(start);
        let committed_n = committed.get(i).copied().unwrap_or(0);
        // RGX-0078.5.i.4 (P1 STEP-0) — per-rule memo hits (already delta'd by the
        // caller; the engine Vec is grow-on-demand, so a short slice means zero).
        let hits = memo_hits.get(i).copied().unwrap_or(0);
        if entries > 0 || committed_n > 0 || hits > 0 {
            named.push((name, entries, committed_n, hits));
            total_entries += entries;
            total_committed += committed_n;
            total_memo_hits += hits;
        }
    }
    named.sort_by(|a, b| a.0.cmp(b.0));
    for (name, entries, committed_n, hits) in named {
        if entries > 0 {
            entry_map.insert(name.to_string(), serde_json::Value::from(entries));
        }
        if committed_n > 0 {
            committed_map.insert(name.to_string(), serde_json::Value::from(committed_n));
        }
        if hits > 0 {
            memo_hit_map.insert(name.to_string(), serde_json::Value::from(hits));
        }
    }
    let payload = serde_json::json!({
        "grammar": grammar_name,
        "accepted": accepted,
        "total_entries": total_entries,
        "total_committed": total_committed,
        "total_memo_hits": total_memo_hits,
        "rule_entry_counts": serde_json::Value::Object(entry_map),
        "rule_committed_counts": serde_json::Value::Object(committed_map),
        // RGX-0078.5.i.4 (P1 STEP-0) — per-rule memo HITS (fail-set + valid
        // tainted-failure + success replays), recorded by `memoized_call` under
        // the coverage opt-in. `rule_entry_counts − rule_memo_hit_counts` = the
        // rule's body executions; the inline census's P1b lost-hit input.
        "rule_memo_hit_counts": serde_json::Value::Object(memo_hit_map),
        // RGX-0078.5.i.1 — the parse's semantic-store counter DELTAS (already
        // maintained by the engine; this only reports them). `rollbacks` is the
        // parse's total `rollback_to_named` calls = failed `try_parse`
        // speculations + C3-B tournament branch cleanups — the speculation-count
        // side of the cost-decomposition census that per-rule entry counts
        // cannot see.
        "store_counters": {
            "rollbacks": store_counter_deltas[0],
            "facts_emitted": store_counter_deltas[1],
            "facts_rolled_back": store_counter_deltas[2],
            "scopes_opened": store_counter_deltas[3],
            "scopes_closed": store_counter_deltas[4],
            "predicate_evaluations": store_counter_deltas[5],
            // RGX-0078.5.i.5 (P3c scout) — checkpoint/delta-protocol exposure:
            // `rollbacks_unchanged` = store provably unchanged since checkpoint
            // (epoch-guard false + deferred-obligation length unchanged — the
            // O(1)-fast-path-eligible population); `rollbacks_tournament` =
            // C3-B branch cleanups (1:1 with `extract_delta_since` calls);
            // `..._tournament_unchanged` = empty-delta extractions (each paid
            // two unconditional clones for nothing); `..._nonempty_chain` =
            // rollbacks whose checkpoint paid a real active-chain clone.
            "rollbacks_unchanged": store_counter_deltas[6],
            "rollbacks_tournament": store_counter_deltas[7],
            "rollbacks_tournament_unchanged": store_counter_deltas[8],
            "rollbacks_nonempty_chain": store_counter_deltas[9],
        },
    });
    let rendered = serde_json::to_string_pretty(&payload)
        .unwrap_or_else(|e| format!("{{\"error\": \"serialization failed: {e}\"}}"));
    if let Err(e) = std::fs::write(dump_path, rendered) {
        eprintln!(
            "WARNING: failed to write rule-outcome-count dump '{}': {e}",
            dump_path.display()
        );
    }
}

/// RGX-0078.5.h.1 — run `$parse` on `$parser`, dumping the per-rule entry-count DELTA to
/// the thread-local JSON path when one is set (zero overhead otherwise). Expands at the
/// point where the parser is constructed and ready (post-preload), so the baseline
/// excludes any construction-time parsing. Grammar-agnostic: works for every generated
/// parser type (they all emit index-aligned `rule_call_counts()` / `rule_names()`).
macro_rules! with_rule_entry_count_dump {
    ($grammar:expr, $parser:ident, $parser_ty:ty, $parse:expr) => {{
        let __entry_dump = current_dump_rule_entry_counts_json();
        // RGX-0078.5.h.1b — the OUTCOME dump shares the same expansion point: it
        // additionally enables the transactional coverage stack BEFORE the parse
        // (cleared by `enable_coverage`, so committed counts need no baseline) and
        // writes raw + committed histograms after it. Unset ⇒ coverage stays
        // disabled and behavior is byte-identical.
        let __outcome_dump = current_dump_rule_outcome_counts_json();
        let __entry_baseline = (__entry_dump.is_some() || __outcome_dump.is_some())
            .then(|| rule_entry_counts_baseline(&$parser.rule_call_counts()));
        // RGX-0078.5.i.1 — snapshot the semantic-store counters so the dump can
        // report the parse's DELTAS (baseline-delta discipline, same as the entry
        // counters above: construction/preload work never pollutes the numbers).
        // Uses the emitted `semantic_runtime_state()` accessor every generated
        // parser already has; zero cost when the outcome dump is unset.
        let __store_baseline = __outcome_dump.is_some().then(|| {
            let __c = $parser.semantic_runtime_state().counters();
            [
                __c.rollbacks,
                __c.facts_emitted,
                __c.facts_rolled_back,
                __c.scopes_opened,
                __c.scopes_closed,
                __c.predicate_evaluations.get(),
                // RGX-0078.5.i.5 (P3c scout) — the checkpoint/delta-protocol
                // exposure classification (same delta discipline).
                __c.rollbacks_unchanged,
                __c.rollbacks_tournament,
                __c.rollbacks_tournament_unchanged,
                __c.rollbacks_nonempty_chain,
            ]
        });
        // RGX-0078.5.i.4 (P1 STEP-0) — memo-hit baseline (same delta discipline;
        // hits are only recorded while coverage is enabled, so this is normally
        // all-zero — kept for the same construction/preload-pollution honesty).
        let __memo_hit_baseline = __outcome_dump
            .is_some()
            .then(|| $parser.semantic_runtime_state().memo_hit_counts().to_vec());
        if __outcome_dump.is_some() {
            $parser.enable_coverage();
        }
        let __outcome = $parse;
        if let Some(__path) = __entry_dump {
            dump_rule_entry_counts_json(
                &__path,
                $grammar,
                <$parser_ty>::rule_names(),
                __entry_baseline.as_deref().unwrap_or(&[]),
                &$parser.rule_call_counts(),
                __outcome.is_ok(),
            );
        }
        if let Some(__path) = __outcome_dump {
            let __store_deltas = {
                let __c = $parser.semantic_runtime_state().counters();
                let __b = __store_baseline.unwrap_or([0u64; 10]);
                [
                    __c.rollbacks.saturating_sub(__b[0]),
                    __c.facts_emitted.saturating_sub(__b[1]),
                    __c.facts_rolled_back.saturating_sub(__b[2]),
                    __c.scopes_opened.saturating_sub(__b[3]),
                    __c.scopes_closed.saturating_sub(__b[4]),
                    __c.predicate_evaluations.get().saturating_sub(__b[5]),
                    __c.rollbacks_unchanged.saturating_sub(__b[6]),
                    __c.rollbacks_tournament.saturating_sub(__b[7]),
                    __c.rollbacks_tournament_unchanged.saturating_sub(__b[8]),
                    __c.rollbacks_nonempty_chain.saturating_sub(__b[9]),
                ]
            };
            let __memo_hit_deltas: Vec<u64> = {
                let __b = __memo_hit_baseline.unwrap_or_default();
                $parser
                    .semantic_runtime_state()
                    .memo_hit_counts()
                    .iter()
                    .enumerate()
                    .map(|(i, end)| end.saturating_sub(__b.get(i).copied().unwrap_or(0)))
                    .collect()
            };
            dump_rule_outcome_counts_json(
                &__path,
                $grammar,
                <$parser_ty>::rule_names(),
                __entry_baseline.as_deref().unwrap_or(&[]),
                &$parser.rule_call_counts(),
                &$parser.exercised_rule_entry_counts(),
                &__memo_hit_deltas,
                __store_deltas,
                __outcome.is_ok(),
            );
        }
        __outcome
    }};
}

/// SV-EXH-PROOF.3.3.4.b.6.2.25 — on failure, augment a parse error with the furthest byte the
/// parser reached on ANY branch, including backtracked ones. The surface `position` in the error
/// is the outermost failing rule's START — for a flat item-list entry (`vhdl_file := design_unit*`,
/// `json_file`, `grammar_file`, …) that is the beginning of the failing item, often thousands of
/// bytes shallower than the construct that actually has no rule. `furthest_position` pinpoints the
/// real defect locus in ONE diagnostic run, which is what makes stuck-point CLUSTERING of a corpus
/// rejection population possible at all (`stimuli/sv/cluster_rejects_valid.py` keys on it).
///
/// ⭐ CORPUS-GRAD-ALL.2.0 — this is a SHARED HELPER, deliberately, and that is the whole fix. It was
/// born as an inline `map_err` block in the SV detail path and hand-copied ONCE to `scratch`;
/// because it was a copied block rather than a function, the other **10** detail paths over
/// generated parsers never got it, and `TOOLBOX.md` §3.2 meanwhile called the diagnostic
/// "always on". Every `parse_with_<family>_detail` now routes its error through here, so a new
/// family inherits the diagnostic by construction instead of by remembering to copy 11 lines.
///
/// Honest exclusion: `parse_with_builtin_semantic_annotation_detail` runs the bootstrap
/// `UnifiedSemanticAST::parse_bootstrap` and owns no parser object, so it has no furthest position
/// to report — stated here rather than left as a silent hole.
///
/// A nesting limit that refused a rule is named after it, with the place where the rule would have begun
/// (ENGINE-UNIVERSAL-SERVICES.156). It stands last, so it is also the place of the embedding API's diagnostic.
fn augment_error_with_furthest_position(
    err: String,
    furthest: usize,
    limit: Option<&crate::ast_pipeline::NestingLimitMet>,
) -> String {
    let surface = extract_position_from_message(&err);
    let mut text = format!(
        "{} [furthest_position={}, +{} bytes deeper than surface position]",
        err,
        furthest,
        furthest.saturating_sub(surface),
    );
    if let Some(met) = limit {
        text.push_str(&format!(
            "; nested too deeply: the limit of {} open `{}` was met at position {}",
            met.bound, met.scope_kind, met.position
        ));
    }
    text
}

/// SV-EXH-PROOF.3.3.4.b.6.2.25 — extract the surface position from a
/// ParseError::Display string of the form
/// "... at position N" or "Parser did not consume full input at position N".
/// Best-effort: returns 0 if no `at position N` segment found. Used only
/// for the "+M bytes deeper" delta in the augmented error message.
fn extract_position_from_message(msg: &str) -> usize {
    msg.rsplit_once("at position ")
        .and_then(|(_, tail)| {
            tail.split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|s| s.parse::<usize>().ok())
        })
        .unwrap_or(0)
}

fn parse_node_to_json(node: &ParseNode<'_>) -> Result<JsonValue, String> {
    serde_json::to_value(node).map_err(|err| format!("failed to serialize parse tree: {}", err))
}

/// `SV-EXH-PROOF.3.3.4.a` MVP-0: per-call library configuration for grammars
/// that use `@import_from_library` / `@export_to_library`. Both fields default
/// to `None` (no library plumbing); a grammar with no library directives is
/// unaffected by either field being set.
#[derive(Debug, Clone, Default)]
pub struct LibraryOptions {
    pub in_dir: Option<std::path::PathBuf>,
    pub out_dir: Option<std::path::PathBuf>,
}

impl LibraryOptions {
    pub fn is_empty(&self) -> bool {
        self.in_dir.is_none() && self.out_dir.is_none()
    }
}

// ─────────────────────────────────────────────────────────────────────────────────────────────
// `ENGINE-UNIVERSAL-SERVICES.112` slice 2 — THE ONE TEMPLATE, and the table the build derives.
//
// Every generated parser exposes the same surface (the generator's `GRAMMAR_NAME` /
// `GRAMMAR_PROFILES` / `GRAMMAR_ENTRY_RULE`, `grammar_default_profile` /
// `resolve_grammar_profile_alias`, `new`, `set_grammar_profile`, `set_trace_rules`,
// `set_library_{in,out}_dir`, `enable_coverage`, `parse_full_from`, `exercised_rule_names`,
// `furthest_position`, `rule_call_counts`, `rule_names`, `semantic_runtime_state{,_mut}`), so the
// registry serves every family through ONE code path instantiated per artifact by
// `generated_parser_row!` — and the LIST of artifacts is written by `build.rs` from the directory
// (`$OUT_DIR/generated_parser_table.rs`), never typed here. What is genuinely per-family lives in
// `crate::families::<name>` and is reached only through `FamilyHooks` keyed on the artifact's own
// `GRAMMAR_NAME`. The engine names no language (the `ENGINE-NEUTRALITY` doctrine reads this file).
// ─────────────────────────────────────────────────────────────────────────────────────────────

use crate::families::FamilyHooks;

type DetailFn = fn(&str, Option<&str>, Option<&str>, &LibraryOptions) -> Result<(), String>;
type AstJsonFn = fn(&str, Option<&str>, Option<&str>, bool) -> Result<JsonValue, String>;
/// What a caller does with a tree, on the stack the tree was read on. It ends with the tree freed there.
type AstReader = Box<dyn FnOnce(JsonValue) + Send>;
type ReadAstFn = fn(&str, Option<&str>, AstReader) -> Result<(), String>;
type CoverFn = fn(&str, Option<&str>, Option<&str>) -> (bool, std::collections::HashSet<String>);

/// One registered generated parser: its grammar's own facts (read from the artifact) and the
/// template's entry points instantiated for its type.
#[derive(Clone, Copy)]
pub struct GeneratedParserRegistryEntry {
    pub grammar_name: &'static str,
    /// The grammar's declared profile universe (empty when it declares none).
    pub profiles: &'static [&'static str],
    default_profile: fn() -> Option<&'static str>,
    resolve_alias: fn(&str) -> &str,
    /// `JSON-RFC8259.6`: the encodings a file of the language may have, as the parser carries them.
    source_encodings: fn() -> SourceEncodings,
    detail: DetailFn,
    ast_json: AstJsonFn,
    /// `ENGINE-UNIVERSAL-SERVICES.152`: the same reading, its tree handed to a reader on the parse's own stack.
    read_ast: ReadAstFn,
    /// GRAMMAR-WELLFORMED.H.15 — the witness-verification hook; every derived row carries it.
    cover: Option<CoverFn>,
    hooks: &'static FamilyHooks,
    /// `ENGINE-UNIVERSAL-SERVICES.24` (ii′) / `.113`: the sha256 build.rs computed over the
    /// generated parser this row was compiled against (`PGEN_<NAME>_PARSER_SHA256`); `None` for a
    /// row that is not its own artifact (the bootstrap surface).
    pub fingerprint: Option<&'static str>,
    /// Whether this row's oracle IS the codegen parser of its own grammar (every derived row and
    /// the ebnf seed) — `false` for an alias row and for the hand-written bootstrap surface, which
    /// no differential against "the parser of this grammar" may include.
    pub own_artifact: bool,
}

impl GeneratedParserRegistryEntry {
    /// The grammar's declared default profile, if any.
    pub fn default_profile(&self) -> Option<&'static str> {
        (self.default_profile)()
    }
    /// A requested spelling resolved through the grammar's own alias map (identity when none).
    pub fn resolve_alias<'a>(&self, requested: &'a str) -> &'a str {
        (self.resolve_alias)(requested)
    }
    fn parse(&self, sample: &str, grammar_profile: Option<&str>) -> bool {
        (self.detail)(sample, grammar_profile, None, &LibraryOptions::default()).is_ok()
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.116` — WHICH GRAPH a registry parse runs is decided HERE, by the entry
/// the caller asked for, and it is the one fact about a parse no verdict sweep can see.
///
/// Every generated parser carries two graphs that are twins in verdict and AST: the fused bare-parse
/// cascade graph — `parse()` computes `bare_parse` from the observability consumers and enters it at
/// every plan sub-root; the speed campaign's product (`RGX-0078.5.i.7`) — and the protocol graph,
/// which every diagnostic consumer runs and which `parse_from(entry)` PINS by clearing `bare_parse`
/// (the cascade is compiled for the canonical entry). `.112` slice 2 (`f04f5b807`, 2026-09-28)
/// replaced the hand-typed rows' `None => parse_full_<name>()` with `parse_full_from(GRAMMAR_ENTRY_RULE)`
/// for every parse, on the generator's own doc line that `parse_from` is *behavior-identical to
/// `parse()` for single-entry grammars* — true of the verdict, false of the graph — so for two days
/// every registry parse, the embedding API's included, ran the protocol graph. Measured on the release
/// probe of `72f28a0a1`: a default parse and a `PGEN_REPORT_MEMO_STATS=1` parse (protocol by
/// construction) read the SAME arena node count (`return_annotation` 21 536 / `systemverilog` 342 213
/// at 1 024 nesting levels) and `/usr/bin/sample` showed `parse_*` frames and no `cascade_*` frame.
///
/// The rule, fixed in one place: NO entry requested ⇒ the artifact's own `parse_full()` (the canonical
/// entry, the graph chosen by the observability consumers); an EXPLICIT entry ⇒ `parse_full_from(entry)`
/// (the protocol graph, by the generator's design). `canonical_entry_parse_runs_the_fused_graph_and_an_explicit_entry_the_protocol_graph`
/// holds the behaviour and `registry_lanes_dispatch_through_parse_full_at` holds the template's three
/// lanes on this dispatch. ⛔ The fused graph is a fast path no gate proves is SELECTED: the cost
/// ratchet measures under `PGEN_REPORT_MEMO_STATS` (protocol by construction) and every sweep compares
/// verdicts the two graphs share — which is why the lock lives here, on the choice itself.
pub trait FullParse<'input> {
    /// The artifact's canonical full-input parse (`parse_full()`): begins at `GRAMMAR_ENTRY_RULE`, graph
    /// chosen by the observability consumers (fused when none is armed).
    fn parse_full(&mut self) -> crate::ast_pipeline::ParseResult<ParseNode<'input>>;
    /// The entry-relative full-input parse (`parse_full_from(entry)`): the protocol graph, always.
    fn parse_full_from(&mut self, entry: &str) -> crate::ast_pipeline::ParseResult<ParseNode<'input>>;
}

/// The one dispatch every registry lane uses — see [`FullParse`].
pub fn parse_full_at<'input, P: FullParse<'input>>(
    parser: &mut P,
    entry: Option<&str>,
) -> crate::ast_pipeline::ParseResult<ParseNode<'input>> {
    match entry {
        None => parser.parse_full(),
        Some(rule) => parser.parse_full_from(rule),
    }
}

/// Run `f` where this input's stack need is met: the caller's thread or a thread of its own.
fn run_for_family<T, F>(hooks: &FamilyHooks, sample: &str, f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(String) -> Result<T, String> + Send + 'static,
{
    // The engine's stack service: it records the thread's stack extent for the recursion guard (the
    // host-derived ceiling the Stack-Robustness Contract publishes) and runs INLINE when the caller is
    // already on a dedicated parse stack (the CLI's main is), so a parse never nests a second thread
    // for nothing. A family that names a need stays on the host's thread where that much is left.
    use crate::dedicated_parse_stack::{run_on_dedicated_parse_stack_with_reservation, run_where_the_stack_suffices, DedicatedParseStackError};
    const THREAD: &str = "pgen-generated-parse";
    let need = (hooks.stack_need)(sample);
    let owned_sample = sample.to_string();
    let run = match need.on_the_caller {
        Some(bytes) => run_where_the_stack_suffices(THREAD, bytes, need.reservation, move || f(owned_sample)),
        None => run_on_dedicated_parse_stack_with_reservation(THREAD, need.reservation, move || f(owned_sample)),
    };
    match run {
        Ok(result) => result,
        Err(DedicatedParseStackError::Spawn(err)) => Err(format!("failed to spawn the generated parser's worker thread: {}", err)),
        Err(DedicatedParseStackError::Panic(_)) => Err("the generated parser panicked while processing the input".to_string()),
    }
}

/// Instantiate the template for one generated parser type: `$module` names the instantiation
/// module (the artifact's stem), `$ty` is the parser type's full path (without its lifetime), and
/// `$hooks` the family's hook table (`&crate::families::<name>::HOOKS`, or
/// `&crate::families::FamilyHooks::NONE`).
macro_rules! generated_parser_row {
    ($module:ident, $ty:path, $hooks:expr, $fingerprint_env:literal) => {{
        #[allow(non_snake_case)]
        mod $module {
            use super::*;
            use $ty as Parser;

            impl<'input> crate::families::ParseTarget for Parser<'input> {
                fn semantic_runtime_state_mut(&mut self) -> &mut crate::ast_pipeline::SemanticRuntimeState {
                    Parser::semantic_runtime_state_mut(self)
                }
            }

            // `ENGINE-UNIVERSAL-SERVICES.116` — the two entry points the one dispatch chooses between.
            impl<'input> FullParse<'input> for Parser<'input> {
                fn parse_full(&mut self) -> crate::ast_pipeline::ParseResult<ParseNode<'input>> {
                    Parser::parse_full(self)
                }
                fn parse_full_from(&mut self, entry: &str) -> crate::ast_pipeline::ParseResult<ParseNode<'input>> {
                    Parser::parse_full_from(self, entry)
                }
            }

            pub(super) const fn grammar_name() -> &'static str {
                <Parser<'static>>::GRAMMAR_NAME
            }
            pub(super) const fn grammar_profiles() -> &'static [&'static str] {
                <Parser<'static>>::GRAMMAR_PROFILES
            }
            pub(super) fn default_profile() -> Option<&'static str> {
                Parser::grammar_default_profile()
            }
            pub(super) fn resolve_alias(requested: &str) -> &str {
                Parser::resolve_grammar_profile_alias(requested)
            }

            pub(super) fn source_encodings() -> SourceEncodings {
                let node_arena = crate::ast_pipeline::NodeArena::new();
                let parser = Parser::new("", &node_arena, Box::new(crate::NoOpLogger));
                let encodings = parser.semantic_runtime_annotations().source_encodings();
                encodings
            }

            fn resolved_profile(requested: Option<&str>) -> Option<String> {
                match requested.map(str::trim).filter(|p| !p.is_empty()) {
                    Some(spelling) => Some(Parser::resolve_grammar_profile_alias(spelling).to_string()),
                    None => Parser::grammar_default_profile().map(|p| p.to_string()),
                }
            }

            pub(super) fn detail(
                sample: &str,
                grammar_profile: Option<&str>,
                entry: Option<&str>,
                library_options: &LibraryOptions,
            ) -> Result<(), String> {
                let hooks: &'static FamilyHooks = $hooks;
                let profile = resolved_profile(grammar_profile);
                let entry = entry.map(|e| e.to_string());
                let library = library_options.clone();
                let label = if library.is_empty() {
                    <Parser<'static>>::GRAMMAR_NAME.to_string()
                } else {
                    format!("{}(library)", <Parser<'static>>::GRAMMAR_NAME)
                };
                run_for_family(hooks, sample, move |owned_sample| {
                    // `ENGINE-UNIVERSAL-SERVICES.149`: one reading per parser; a second one, by a new
                    // parser, when the grammar states that the profile includes another.
                    crate::ast_pipeline::read_with_profile_inclusion(profile.as_deref(), |profile: Option<&str>| {
                    let node_arena = crate::ast_pipeline::NodeArena::new();
                    let mut parser = Parser::new(
                        &owned_sample,
                        &node_arena,
                        runtime_logger_box(format!("generated.{}", <Parser<'static>>::GRAMMAR_NAME)),
                    );
                    parser.set_trace_rules(current_trace_rules());
                    parser.set_grammar_profile(profile);
                    parser.set_library_in_dir(library.in_dir.clone());
                    parser.set_library_out_dir(library.out_dir.clone());
                    let included = crate::ast_pipeline::profile_included_for(
                        parser.grammar_profile(),
                        parser.semantic_runtime_annotations(),
                    );
                    let reading = (|| {
                    (hooks.pre_parse)(&mut parser, profile)?;
                    let _dashboard = current_dump_rule_call_counts_top_n().map(|top_n| {
                        crate::ast_pipeline::call_count_dashboard::CallCountDashboard::spawn(
                            parser.rule_call_counts(),
                            Parser::rule_names(),
                            current_dump_rule_call_counts_exclude(),
                            top_n,
                            250,
                        )
                    });
                    // `.116`: the canonical entry goes through `parse_full()` (the fused graph when no
                    // observability consumer is armed); only an explicit entry takes `parse_full_from`.
                    let result = with_rule_entry_count_dump!(
                        <Parser<'static>>::GRAMMAR_NAME,
                        parser,
                        Parser,
                        parse_full_at(&mut parser, entry.as_deref()).map(|_| ())
                    );
                    // ENGINE-UNIVERSAL-SERVICES.67(b) — the arena leg of the parse footprint; must
                    // precede the arena's drop.
                    node_arena.footprint().report(&label);
                    result.map_err(|err| {
                        augment_error_with_furthest_position(
                            err.to_string(),
                            parser.furthest_position(),
                            parser.semantic_runtime_state().nesting_limit_met(),
                        )
                    })
                    })();
                    (reading, included)
                    })
                })
            }

            pub(super) fn ast_json(sample: &str, grammar_profile: Option<&str>, entry: Option<&str>, enable_coverage: bool) -> Result<JsonValue, String> {
                ast_tree(sample, grammar_profile, entry, enable_coverage, |tree| tree)
            }

            pub(super) fn read_ast(sample: &str, grammar_profile: Option<&str>, reader: AstReader) -> Result<(), String> {
                ast_tree(sample, grammar_profile, None, false, reader)
            }

            /// The one reading behind both: `finish` takes the tree on the thread that parsed it.
            pub(super) fn ast_tree<T: Send + 'static>(
                sample: &str,
                grammar_profile: Option<&str>,
                entry: Option<&str>,
                enable_coverage: bool,
                finish: impl FnOnce(JsonValue) -> T + Send + 'static,
            ) -> Result<T, String> {
                let hooks: &'static FamilyHooks = $hooks;
                let profile = resolved_profile(grammar_profile);
                let entry = entry.map(|e| e.to_string());
                run_for_family(hooks, sample, move |owned_sample| {
                    // `ENGINE-UNIVERSAL-SERVICES.149`: one reading per parser; a second one, by a new
                    // parser, when the grammar states that the profile includes another.
                    crate::ast_pipeline::read_with_profile_inclusion(profile.as_deref(), |profile: Option<&str>| {
                    let node_arena = crate::ast_pipeline::NodeArena::new();
                    let mut parser = Parser::new(
                        &owned_sample,
                        &node_arena,
                        runtime_logger_box(format!("generated.{}", <Parser<'static>>::GRAMMAR_NAME)),
                    );
                    parser.set_trace_rules(current_trace_rules());
                    parser.set_grammar_profile(profile);
                    let included = crate::ast_pipeline::profile_included_for(
                        parser.grammar_profile(),
                        parser.semantic_runtime_annotations(),
                    );
                    let reading = (|| {
                    (hooks.pre_parse)(&mut parser, profile)?;
                    let _dashboard = current_dump_rule_call_counts_top_n().map(|top_n| {
                        crate::ast_pipeline::call_count_dashboard::CallCountDashboard::spawn(
                            parser.rule_call_counts(),
                            Parser::rule_names(),
                            current_dump_rule_call_counts_exclude(),
                            top_n,
                            250,
                        )
                    });
                    if enable_coverage {
                        parser.enable_coverage();
                    }
                    // `ENGINE-UNIVERSAL-SERVICES.179` (ledger `REGEX-0189`): a refusal says here what the verdict path says,
                    // the furthest place and a nesting limit that refused; through regex `1.1.121` it said neither.
                    let parsed = match parse_full_at(&mut parser, entry.as_deref()) {
                        Ok(parsed) => parsed,
                        Err(err) => {
                            return Err(augment_error_with_furthest_position(
                                err.to_string(),
                                parser.furthest_position(),
                                parser.semantic_runtime_state().nesting_limit_met(),
                            ))
                        }
                    };
                    if enable_coverage {
                        eprintln!(
                            "COVERAGE-DUMP-AST: enable_coverage=true exercised_rules={}",
                            parser.exercised_rule_names().len()
                        );
                    }
                    parse_node_to_json(&parsed)
                    })();
                    (reading, included)
                    })
                    .map(finish)
                })
            }

            pub(super) fn cover(
                sample: &str,
                grammar_profile: Option<&str>,
                entry: Option<&str>,
            ) -> (bool, std::collections::HashSet<String>) {
                let hooks: &'static FamilyHooks = $hooks;
                let profile = resolved_profile(grammar_profile);
                let entry = entry.map(|e| e.to_string());
                run_for_family(hooks, sample, move |owned_sample| {
                    // `ENGINE-UNIVERSAL-SERVICES.149`: the rules of the reading that accepted.
                    let covered = crate::ast_pipeline::read_with_profile_inclusion(profile.as_deref(), |profile: Option<&str>| {
                    let node_arena = crate::ast_pipeline::NodeArena::new();
                    let mut parser = Parser::new(
                        &owned_sample,
                        &node_arena,
                        runtime_logger_box(format!("generated.{}", <Parser<'static>>::GRAMMAR_NAME)),
                    );
                    parser.set_grammar_profile(profile);
                    let included = crate::ast_pipeline::profile_included_for(
                        parser.grammar_profile(),
                        parser.semantic_runtime_annotations(),
                    );
                    if (hooks.pre_parse)(&mut parser, profile).is_err() {
                        return (Err(()), included);
                    }
                    parser.enable_coverage();
                    let reading = match parse_full_at(&mut parser, entry.as_deref()) {
                        Ok(_) => Ok(parser.exercised_rule_names()),
                        Err(_) => Err(()),
                    };
                    (reading, included)
                    });
                    Ok(match covered {
                        Ok(rules) => (true, rules),
                        Err(()) => (false, std::collections::HashSet::new()),
                    })
                })
                .unwrap_or((false, std::collections::HashSet::new()))
            }
        }
        GeneratedParserRegistryEntry {
            grammar_name: $module::grammar_name(),
            profiles: $module::grammar_profiles(),
            default_profile: $module::default_profile,
            resolve_alias: $module::resolve_alias,
            source_encodings: $module::source_encodings,
            detail: $module::detail,
            ast_json: $module::ast_json,
            read_ast: $module::read_ast,
            cover: Some($module::cover),
            hooks: $hooks,
            fingerprint: option_env!($fingerprint_env),
            own_artifact: true,
        }
    }};
}

// ─────────────────────────────────────────────────────────────────────────────────────────────
// THE TABLE — the engine's two meta languages (the annotation pair, and their `builtin_*` subset
// aliases) plus every artifact the build found, in the order build.rs wrote them.
// ─────────────────────────────────────────────────────────────────────────────────────────────

// ─────────────────────────────────────────────────────────────────────────────────────────────
// `builtin_semantic_annotation` — NOT an alias of the generated semantic_annotation parser: it is
// the engine's hand-written BOOTSTRAP surface for its own annotation language (permissive,
// marker-based — the contract the annotation pair is seeded through), so it keeps its own row.
// `builtin_return_annotation` IS return_annotation's language (its productions without their templates, held by
// `the_bootstrap_grammar_is_the_template_grammar_without_its_templates`) and aliases that row.
// ─────────────────────────────────────────────────────────────────────────────────────────────

fn parse_with_builtin_semantic_annotation_detail(sample: &str) -> Result<(), String> {
    let logger = runtime_logger("bootstrap.semantic_annotation");
    UnifiedSemanticAST::parse_bootstrap(sample, &logger)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

fn parse_with_builtin_semantic_annotation_ast_json(sample: &str) -> Result<JsonValue, String> {
    let logger = runtime_logger("bootstrap.semantic_annotation");
    let parsed =
        UnifiedSemanticAST::parse_bootstrap(sample, &logger).map_err(|err| err.to_string())?;
    serde_json::to_value(parsed)
        .map_err(|err| format!("failed to serialize bootstrap semantic AST: {}", err))
}

fn builtin_semantic_detail(sample: &str, _profile: Option<&str>, _entry: Option<&str>, _library: &LibraryOptions) -> Result<(), String> {
    parse_with_builtin_semantic_annotation_detail(sample)
}
fn builtin_semantic_ast_json(sample: &str, _profile: Option<&str>, _entry: Option<&str>, _coverage: bool) -> Result<JsonValue, String> {
    parse_with_builtin_semantic_annotation_ast_json(sample)
}
fn builtin_semantic_read_ast(sample: &str, _profile: Option<&str>, reader: AstReader) -> Result<(), String> {
    parse_with_builtin_semantic_annotation_ast_json(sample).map(reader)
}
fn no_default_profile() -> Option<&'static str> {
    None
}
fn identity_alias(requested: &str) -> &str {
    requested
}

fn registry() -> &'static [GeneratedParserRegistryEntry] {
    static TABLE: std::sync::OnceLock<Vec<GeneratedParserRegistryEntry>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut rows = derived_rows();
        // The built-in annotation grammars: `builtin_return_annotation` is the language of the
        // generated return_annotation parser (since ANNOTATION-CONTRACT.16 it holds that grammar's
        // productions without their templates; build.rs lists the pair like any other artifact) and
        // aliases its row without a witness-verification hook; `builtin_semantic_annotation` is the
        // engine's bootstrap surface and carries its own row (above). A build without the pair does
        // not get here: build.rs refuses it with the remedy.
        if let Some(row) = rows.iter().find(|row| row.grammar_name == "return_annotation").copied() {
            rows.push(GeneratedParserRegistryEntry { grammar_name: "builtin_return_annotation", cover: None, own_artifact: false, ..row });
        }
        rows.push(GeneratedParserRegistryEntry {
            grammar_name: "builtin_semantic_annotation",
            profiles: &[],
            default_profile: no_default_profile,
            resolve_alias: identity_alias,
            source_encodings: SourceEncodings::default,
            detail: builtin_semantic_detail,
            ast_json: builtin_semantic_ast_json,
            read_ast: builtin_semantic_read_ast,
            cover: None,
            hooks: &crate::families::FamilyHooks::NONE,
            fingerprint: None,
            own_artifact: false,
        });
        rows
    })
}

/// One parser's `@refusal` second pass, for the arm `build.rs` writes in `derived_read_refusal`. A macro
/// because the method exists only on a parser whose grammar declares such a rule, so no row can hold it.
/// The dedicated stack, as every registry parse: an input deep enough to refuse is the one that needs it.
#[allow(unused_macros)]
macro_rules! read_refusal_arm {
    ($ty:path, $profile:ident, $sample:ident) => {{
        use $ty as Parser;
        let owned = $sample.to_string();
        crate::dedicated_parse_stack::run_on_dedicated_parse_stack("pgen-refusal-read", move || {
            let arena = crate::ast_pipeline::NodeArena::new();
            let mut parser = Parser::new(&owned, &arena, Box::new(crate::ast_pipeline::NoOpLogger));
            parser.set_grammar_profile($profile.as_deref());
            parser.read_refusal()
        })
        .ok()
        .flatten()
    }};
}

// The rows build.rs derived from `../generated` — `fn derived_rows()`, one `generated_parser_row!`
// per artifact under its own cfg, written into `$OUT_DIR/generated_parser_table.rs`.
include!(concat!(env!("OUT_DIR"), "/generated_parser_table.rs"));

fn find_entry(grammar_name: &str) -> Option<&'static GeneratedParserRegistryEntry> {
    registry().iter().find(|entry| entry.grammar_name == grammar_name)
}

// ─────────────────────────────────────────────────────────────────────────────────────────────
// THE PUBLIC SURFACE — every signature as before; every answer now comes from the table.
// ─────────────────────────────────────────────────────────────────────────────────────────────

pub fn supports_grammar(grammar_name: &str) -> bool {
    find_entry(grammar_name).is_some()
}

pub fn registered_grammars() -> Vec<&'static str> {
    registry().iter().map(|entry| entry.grammar_name).collect()
}

/// `.113`: every row that is its own generated artifact, with the build-time sha256 of the parser
/// it was compiled against (`None` when build.rs could not hash it) — the operator probe's
/// `--parser-fingerprint` reads this; nothing types the list.
pub fn parser_fingerprints() -> Vec<(&'static str, Option<&'static str>)> {
    registry()
        .iter()
        .filter(|entry| entry.own_artifact)
        .map(|entry| (entry.grammar_name, entry.fingerprint))
        .collect()
}

/// `.113`: whether the registered grammar's oracle IS the codegen parser of its own grammar
/// (`None` for an unregistered grammar) — a differential "interpreter vs the parser of this
/// grammar" applies exactly to the rows that answer `true`.
pub fn is_own_artifact(grammar_name: &str) -> Option<bool> {
    find_entry(grammar_name).map(|entry| entry.own_artifact)
}

/// The family's published downstream contract identity, when its module ships one (`None` for a
/// family without one or an unregistered grammar) — the embedding API derives its per-family
/// contract fields from this.
pub fn family_contract(grammar_name: &str) -> Option<crate::families::FamilyContract> {
    find_entry(grammar_name).and_then(|entry| (entry.hooks.contract)())
}

/// The grammar's declared profile universe (empty for a grammar that declares none, `None` for an
/// unregistered grammar) — read from the artifact, never typed.
pub fn registered_profiles(grammar_name: &str) -> Option<&'static [&'static str]> {
    find_entry(grammar_name).map(|entry| entry.profiles)
}

/// The encodings a file of the grammar's language may have (`@source_encoding`): what a reader of such a file hands to
/// [`crate::source_text::read_source_file_as`]. The whole ladder for a grammar that declares none, `None` for an unregistered one.
pub fn source_encodings_of(grammar_name: &str) -> Option<SourceEncodings> {
    find_entry(grammar_name).map(|entry| (entry.source_encodings)())
}

/// `DEFAULT-PROFILE.2` / `PROFILE-ALIAS.2`: the profile a request resolves to — the requested
/// spelling through the grammar's own alias map, or the grammar's declared default when nothing
/// (or an empty string) was requested. The registry holds NO profile knowledge of its own.
pub fn active_grammar_profile(grammar_name: &str, grammar_profile: Option<&str>) -> Option<String> {
    let entry = find_entry(grammar_name)?;
    match grammar_profile.map(str::trim).filter(|p| !p.is_empty()) {
        Some(spelling) => Some(entry.resolve_alias(spelling).to_string()),
        None => entry.default_profile().map(|p| p.to_string()),
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.123` — the clause `grammar_name` names for `sample`: a second parser with
/// its `@refusal` rules live. `None` when no rule matches, or when the grammar declares no such rule (only
/// a grammar that declares one has the method, and `build.rs` writes an arm for each parser that has it).
/// Call it for a sample a parse refused; it never changes that verdict.
pub fn read_grammar_refusal(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    sample: &str,
) -> Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal> {
    derived_read_refusal(grammar_name, active_grammar_profile(grammar_name, grammar_profile), sample)
}

pub fn parse_sample(grammar_name: &str, sample: &str) -> Option<bool> {
    parse_sample_with_profile(grammar_name, sample, None)
}

pub fn parse_sample_with_profile(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
) -> Option<bool> {
    find_entry(grammar_name).map(|entry| entry.parse(sample, grammar_profile))
}

pub fn parse_sample_detail(grammar_name: &str, sample: &str) -> Option<Result<(), String>> {
    parse_sample_detail_with_profile(grammar_name, sample, None)
}

pub fn parse_sample_detail_with_options(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
    library_options: &LibraryOptions,
) -> Option<Result<(), String>> {
    find_entry(grammar_name).map(|entry| (entry.detail)(sample, grammar_profile, None, library_options))
}

pub fn parse_sample_detail_with_profile(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
) -> Option<Result<(), String>> {
    parse_sample_detail_with_options(grammar_name, sample, grammar_profile, &LibraryOptions::default())
}

/// GRAMMAR-WELLFORMED.H.12.8.4.3.1: entry-aware detail parse (`parseability_probe --entry-rule`) —
/// every registered parser answers it through `parse_full_from`.
pub fn parse_sample_detail_from_entry(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
    entry: &str,
) -> Option<Result<(), String>> {
    find_entry(grammar_name)
        .map(|row| (row.detail)(sample, grammar_profile, Some(entry), &LibraryOptions::default()))
}

/// GRAMMAR-WELLFORMED.G.4.7: parse `sample` and return WHY it failed (a rich error string with
/// `furthest_position`), or `Ok(())` if it parsed; `None` for an unregistered grammar. Delegates
/// to `parse_sample_detail_with_profile` (`H.18`: ONE answer to "is there a detail-capable
/// parser").
pub fn parse_error(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
) -> Option<Result<(), String>> {
    parse_sample_detail_with_profile(grammar_name, sample, grammar_profile)
}

pub fn parse_sample_ast_json(grammar_name: &str, sample: &str) -> Option<Result<JsonValue, String>> {
    parse_sample_ast_json_with_profile(grammar_name, sample, None)
}

pub fn parse_sample_ast_json_with_profile(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
) -> Option<Result<JsonValue, String>> {
    find_entry(grammar_name).map(|entry| (entry.ast_json)(sample, grammar_profile, None, false))
}

/// `ENGINE-UNIVERSAL-SERVICES.152` — read a parse's tree where it was parsed: `read` runs on the stack the parse had, and
/// the tree is freed there before this returns. A tree is as deep as its input, and copying, writing or freeing one
/// recurses to that depth; [`parse_sample_ast_json_with_profile`] hands the tree to the caller's thread, which is for a
/// caller that knows its stack (the CLIs, the tests).
pub fn read_sample_ast_json<T, R>(grammar_name: &str, sample: &str, grammar_profile: Option<&str>, read: R) -> Option<Result<T, String>>
where
    T: Send + 'static,
    R: FnOnce(JsonValue) -> T + Send + 'static,
{
    find_entry(grammar_name).map(|row| {
        let (answer, answered) = std::sync::mpsc::sync_channel(1);
        (row.read_ast)(sample, grammar_profile, Box::new(move |tree| drop(answer.send(read(tree)))))?;
        answered.recv().map_err(|_| "the reader of the parser's tree gave no answer".to_string())
    })
}

pub fn parse_sample_ast_json_with_coverage(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
) -> Option<Result<JsonValue, String>> {
    find_entry(grammar_name).map(|entry| (entry.ast_json)(sample, grammar_profile, None, true))
}

pub fn parse_sample_ast_json_from_entry(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
    entry: &str,
) -> Option<Result<JsonValue, String>> {
    find_entry(grammar_name).map(|row| (row.ast_json)(sample, grammar_profile, Some(entry), false))
}

/// GRAMMAR-WELLFORMED.G.4 (parser-AGNOSTIC dispatch): verify a witness / sample through the
/// grammar's REAL generated parser, returning `(parsed_ok, rules_exercised)` — the parser's OWN
/// transactional record of the committed rules — or `None` when no witness-capable parser is
/// registered for `grammar_name`.
pub fn parse_and_cover(
    grammar_name: &str,
    sample: &str,
    grammar_profile: Option<&str>,
    entry: Option<&str>,
) -> Option<(bool, std::collections::HashSet<String>)> {
    let cover = find_entry(grammar_name)?.cover?;
    Some(cover(sample, grammar_profile, entry))
}

/// Whether a generated parser with `parse_and_cover` support is registered for `grammar_name`.
pub fn supports_parse_and_cover(grammar_name: &str) -> bool {
    find_entry(grammar_name).is_some_and(|entry| entry.cover.is_some())
}

#[cfg(test)]
mod tests {
    #[cfg(has_generated_rtl_frontend_parser)]
    use serde::Deserialize;
    use std::fs;
    use std::path::PathBuf;

    use super::{parse_sample, parse_sample_ast_json, registered_grammars, supports_grammar};

    /// `ENGINE-UNIVERSAL-SERVICES.123` — the second pass is reached through an arm `build.rs` derives from the
    /// parser's own file, so this file names no language (`ENGINE-NEUTRALITY`). Both directions, over every
    /// parser in the tree: a parser with the method has an arm, and a parser without it has none.
    #[test]
    fn refusal_arms_are_derived_from_the_parser_files() {
        use std::io::BufRead;
        let table = include_str!(concat!(env!("OUT_DIR"), "/generated_parser_table.rs"));
        let generated = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../generated");
        let mut read = 0;
        for name in registered_grammars() {
            let Ok(file) = fs::File::open(generated.join(format!("{name}_parser.rs"))) else { continue };
            read += 1;
            let declares = std::io::BufReader::new(file)
                .lines()
                .map_while(Result::ok)
                .any(|line| line.trim_start().starts_with("pub fn read_refusal("));
            let arm = format!("read_refusal_arm!(crate::generated_parsers::{name}::");
            assert_eq!(table.contains(&arm), declares, "`{name}`: the arm and the parser's method disagree");
        }
        assert!(read > 0, "no parser file was read, so the test proved nothing");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) — **every DETAIL parse path that owns an arena
    /// reports its footprint, and the lanes that do not are COUNTED rather than ignored.**
    ///
    /// This test exists because the construction-safe design was refused by the compiler:
    /// a `Drop` impl on `NodeArena` cannot be written — its `'input` is unified to its own
    /// scope, so dropck answers `E0597` (the reasoning is recorded on the type) — which
    /// leaves an EXPLICIT call at each site.
    ///
    /// ⛔ **Hand-placed calls are exactly the shape this file already has a scar from.**
    /// `augment_error_with_furthest_position` was born as an inline block, was hand-copied
    /// ONCE, and the other **10** detail paths silently never got it while `TOOLBOX.md`
    /// called the diagnostic "always on". A comment asking the next author to remember is
    /// prose, and `DOCTRINE_ENFORCEMENT.md` §1 is that a rule nothing checks is a
    /// suggestion — so the census is the rule.
    ///
    /// ⭐ **SCOPE IS DECLARED AND RATCHETED, NOT QUIETLY FITTED TO WHAT WAS DONE.** The
    /// census measures **35** arena-owning `fn parse_with_*` paths in three lanes per
    /// grammar: `_detail*` (the `Result` lane `parseability_probe --parse` runs — the
    /// diagnostic lane this instrument is for), the bare `bool` lane, and the `_ast_json`
    /// lane. The instrument is wired into the **12** detail paths. The remaining **23** are
    /// a NAMED gap held by a count, so a new unwired lane breaks this test and forces a
    /// decision instead of silently widening the blind spot.
    #[test]
    fn parse_paths_all_report_footprint() {
        // `ENGINE-UNIVERSAL-SERVICES.112` slice 2: the registry serves every family through ONE
        // template, so the census scans the template's three lanes instead of thirteen hand-copied
        // helper sets — the property is unchanged: the DETAIL lane (the one an operator's
        // `PGEN_REPORT_PARSE_FOOTPRINT` reads) reports its arena, and the lanes that do not are
        // COUNTED rather than ignored.
        let src = include_str!("parser_registry.rs");
        let template_start = src.find("macro_rules! generated_parser_row").expect("the template exists");
        let template = &src[template_start..];
        let mut detail_missing: Vec<&str> = Vec::new();
        let mut detail_ok = 0usize;
        let mut unwired_other = 0usize;
        for lane in ["detail", "ast_tree", "cover"] {
            let head = format!("pub(super) fn {lane}");
            let start = template.find(&head).unwrap_or_else(|| panic!("the template has a `{lane}` lane"));
            let end = template[start..].find("\n            }\n").map(|i| start + i).unwrap_or(template.len());
            let body = &template[start..end];
            assert!(body.contains("NodeArena::new()"), "the `{lane}` lane owns an arena");
            let reports = body.contains(".footprint().report(");
            if lane == "detail" {
                if reports { detail_ok += 1; } else { detail_missing.push(lane); }
            } else if !reports {
                unwired_other += 1;
            }
        }
        assert!(
            detail_missing.is_empty(),
            "the DETAIL lane constructs a NodeArena but never reports its footprint, so \
             PGEN_REPORT_PARSE_FOOTPRINT is silently blind on it: {detail_missing:?}"
        );
        assert_eq!(detail_ok, 1, "exactly one detail lane, and it reports");
        assert_eq!(
            unwired_other, 2,
            "the DECLARED gap (the ast_tree and cover lanes carry no footprint report) moved from 2 \
             to {unwired_other}; a new unwired parse lane must be a decision, not a drift"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.116` — **the canonical entry runs the FUSED graph, an explicit entry
    /// the PROTOCOL graph, and [`super::parse_full_at`] — the dispatch every registry lane uses — chooses
    /// by the entry alone.** The two graphs are twins in verdict and AST (asserted here), and they differ
    /// in what they allocate: the fused MTB graph builds values once over the derivation tape, the
    /// protocol graph allocates a `ParseNode` per rule frame, so the arena's node count is the graph's
    /// fingerprint. RED control, measured 2026-09-30 on the `.112` slice-2 template (every lane through
    /// `parse_full_from`): `fused == protocol` (21 536 == 21 536 on a 1 024-level input) and this test
    /// fails on its last assertion.
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn canonical_entry_parse_runs_the_fused_graph_and_an_explicit_entry_the_protocol_graph() {
        use crate::ast_pipeline::{runtime_logger_box, NodeArena};
        use crate::generated_parsers::return_annotation::ReturnAnnotationParser as Parser;

        // The parse runs where every registry parse runs — on the engine's dedicated parse stack
        // (`run_for_family`'s default, `FamilyHooks::NONE.stack_need`): a libtest thread's 2 MiB
        // stack is a thread this module did not create, which the guard leaves at the depth the parser
        // asked for (`.79`(b)(c)), and 64 nesting levels of the debug parser overflow it (SIGABRT,
        // measured on this test's first run).
        let measured = crate::dedicated_parse_stack::run_on_dedicated_parse_stack_with_reservation(
            "eus116-graph-fingerprint",
            crate::dedicated_parse_stack::dedicated_parse_stack_bytes(),
            move || {
                let input = format!("-> {}$1{}", "(".repeat(64), ")".repeat(64));
                let parse = |entry: Option<&str>, direct: bool| {
                    let arena = NodeArena::new();
                    let mut parser =
                        Parser::new(&input, &arena, runtime_logger_box("eus116.return_annotation"));
                    let parsed = if direct {
                        parser.parse_full()
                    } else {
                        super::parse_full_at(&mut parser, entry)
                    }
                    .unwrap_or_else(|err| panic!("the nested annotation parses (entry={entry:?}): {err}"));
                    let ast = super::parse_node_to_json(&parsed).expect("the AST serializes");
                    (arena.footprint().census.nodes, ast)
                };
                let fused = parse(None, false);
                let direct = parse(None, true);
                let protocol = parse(Some(<Parser<'static>>::GRAMMAR_ENTRY_RULE), false);
                (fused, direct, protocol)
            },
        )
        .unwrap_or_else(|err| match err {
            crate::dedicated_parse_stack::DedicatedParseStackError::Spawn(io) => {
                panic!("the dedicated parse stack could not be spawned: {io}")
            }
            crate::dedicated_parse_stack::DedicatedParseStackError::Panic(payload) => {
                std::panic::resume_unwind(payload)
            }
        });
        let ((fused, ast_fused), (direct, ast_direct), (protocol, ast_protocol)) = measured;

        assert_eq!(ast_fused, ast_protocol, "the two graphs are twins in AST by contract");
        assert_eq!(ast_fused, ast_direct, "the dispatch with no entry IS the artifact's own parse_full()");
        assert_eq!(fused, direct, "no entry requested ⇒ parse_full(): the same arena census as a direct call");
        assert!(
            fused < protocol,
            "the canonical entry must run the FUSED graph, which allocates fewer arena nodes than the \
             protocol graph on the same input — fused={fused} protocol={protocol}; equal counts are the \
             `.112` slice-2 regression (every lane through parse_full_from)"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.116` — the template's three lanes dispatch through the ONE function
    /// that chooses the graph; a lane calling `parse_full_from` directly is the slice-2 shape restated.
    #[test]
    fn registry_lanes_dispatch_through_parse_full_at() {
        let src = include_str!("parser_registry.rs");
        let template_start = src.find("macro_rules! generated_parser_row").expect("the template exists");
        let template = &src[template_start..];
        for lane in ["detail", "ast_tree", "cover"] {
            let head = format!("pub(super) fn {lane}");
            let start = template.find(&head).unwrap_or_else(|| panic!("the template has a `{lane}` lane"));
            let end = template[start..].find("\n            }\n").map(|i| start + i).unwrap_or(template.len());
            let body = &template[start..end];
            assert!(
                body.contains("parse_full_at(&mut parser, entry.as_deref())"),
                "the `{lane}` lane must dispatch through parse_full_at"
            );
            assert!(
                !body.contains(".parse_full_from("),
                "the `{lane}` lane calls parse_full_from directly — the `.112` slice-2 shape that put the \
                 canonical entry on the protocol graph"
            );
        }
    }

    // PARSE-HARNESS.2 — the scratch-register slot is authoritative BY CONSTRUCTION: this test proves
    // the blessed `grammars/scratch/scratch.ebnf` fixture is driven through the REAL generated parser +
    // runtime (the same register→codegen→drive pipeline every shipped grammar uses) and yields the
    // KNOWN verdict + AST. The expecteds are derived from the fixture grammar's SPEC, not mirrored from
    // the tool output: `scratch := "hello, " name "!"`, `name := "world" | "pgen"` — so "hello, world!"
    // and "hello, pgen!" fully-consume (accept), "hello, mars!" has no matching `name` alternative
    // (reject), and "hello, world" is a partial parse (reject, since `parse_full` requires full input).
    // (Asserts against the committed default fixture — restore it via `git checkout` before committing
    // if you edited the body for a probe; see grammars/scratch/README.md.)
    #[cfg(has_generated_scratch_parser)]
    #[test]
    fn scratch_slot_parses_the_blessed_fixture_to_the_known_verdict_and_ast() {
        assert!(supports_grammar("scratch"), "scratch slot must be registered");
        assert!(
            registered_grammars().contains(&"scratch"),
            "scratch must appear in registered_grammars()"
        );

        assert_eq!(parse_sample("scratch", "hello, world!"), Some(true));
        assert_eq!(parse_sample("scratch", "hello, pgen!"), Some(true));
        assert_eq!(
            parse_sample("scratch", "hello, mars!"),
            Some(false),
            "no `name` alternative matches `mars`"
        );
        assert_eq!(
            parse_sample("scratch", "hello, world"),
            Some(false),
            "partial input must be rejected (parse_full requires full consumption)"
        );

        let ast = parse_sample_ast_json("scratch", "hello, world!")
            .expect("scratch is AST-JSON capable")
            .expect("the fixture input parses");
        let ast_str = serde_json::to_string(&ast).expect("AST serializes");
        assert!(
            ast_str.contains("scratch"),
            "AST must root at the `scratch` rule: {ast_str}"
        );
        assert!(
            ast_str.contains("name"),
            "AST must contain the `name` sub-rule: {ast_str}"
        );
        assert!(
            ast_str.contains("world"),
            "AST must retain the matched `world` text: {ast_str}"
        );
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    #[derive(Debug, Deserialize)]
    struct RtlFrontendGeneratedContract {
        contract_version: String,
        grammar_name: String,
        purpose: String,
        provenance: String,
        samples: Vec<RtlFrontendGeneratedSample>,
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    #[derive(Debug, Deserialize)]
    struct RtlFrontendGeneratedSample {
        label: String,
        expected_parse_ok: bool,
        require_ast_json: bool,
        #[serde(default)]
        required_rule_names: Vec<String>,
        #[serde(default)]
        forbidden_rule_names: Vec<String>,
        #[serde(default)]
        expected_rule_texts: std::collections::BTreeMap<String, Vec<String>>,
        sample: String,
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    fn collect_rule_names(node: &serde_json::Value, names: &mut Vec<String>) {
        match node {
            serde_json::Value::Array(values) => {
                for value in values {
                    collect_rule_names(value, names);
                }
            }
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::String(rule_name)) = map.get("rule_name") {
                    names.push(rule_name.clone());
                }
                for value in map.values() {
                    collect_rule_names(value, names);
                }
            }
            _ => {}
        }
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    fn rtl_frontend_ast_contains_rule(ast_json: &serde_json::Value, rule_name: &str) -> bool {
        let mut names = Vec::new();
        collect_rule_names(ast_json, &mut names);
        names.iter().any(|candidate| candidate == rule_name)
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    fn collect_rule_spans(
        node: &serde_json::Value,
        rule_name: &str,
        spans: &mut Vec<(usize, usize)>,
    ) {
        match node {
            serde_json::Value::Array(values) => {
                for value in values {
                    collect_rule_spans(value, rule_name, spans);
                }
            }
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::String(candidate)) = map.get("rule_name")
                    && candidate == rule_name
                    && let Some(serde_json::Value::Object(span)) = map.get("span")
                    && let (
                        Some(serde_json::Value::Number(start)),
                        Some(serde_json::Value::Number(end)),
                    ) = (span.get("start"), span.get("end"))
                    && let (Some(start), Some(end)) = (start.as_u64(), end.as_u64())
                {
                    spans.push((start as usize, end as usize));
                }
                for value in map.values() {
                    collect_rule_spans(value, rule_name, spans);
                }
            }
            _ => {}
        }
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    fn rtl_frontend_ast_rule_texts(
        sample: &str,
        ast_json: &serde_json::Value,
        rule_name: &str,
    ) -> Vec<String> {
        let mut spans = Vec::new();
        collect_rule_spans(ast_json, rule_name, &mut spans);
        spans
            .into_iter()
            .map(|(start, end)| {
                sample
                    .get(start..end)
                    .unwrap_or_else(|| {
                        panic!("invalid span {}..{} for rule '{}'", start, end, rule_name)
                    })
                    .trim()
                    .to_string()
            })
            .collect()
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    fn rtl_frontend_generated_contract() -> RtlFrontendGeneratedContract {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test_data/grammar_quality/rtl_frontend_generated_parity_contract_v0.json");
        let raw = fs::read_to_string(&path).expect("read rtl_frontend generated contract");
        serde_json::from_str(&raw).expect("parse rtl_frontend generated contract")
    }

    #[test]
    fn registry_exposes_expected_annotation_grammars() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"return_annotation"));
        assert!(grammars.contains(&"semantic_annotation"));
        assert!(grammars.contains(&"builtin_return_annotation"));
        assert!(grammars.contains(&"builtin_semantic_annotation"));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.45` — the `--parser-fingerprint` population is DERIVED from the
    /// registry and TWO-SIDED against `--supports`. A hand-written list of nine calls in `build.rs`
    /// once missed the two annotation parsers while the report read `absent: []`; since `.112`
    /// slice 2 / `.113` the fingerprint rides every derived registry row, and this pins the two
    /// halves that made the omission invisible: (1) every row that is its own artifact carries the
    /// digest build.rs computed over the parser it compiled against, and (2) every SUPPORTED name
    /// without a digest is exactly a row that is not its own artifact — the bootstrap
    /// `builtin_semantic_annotation` surface and the `builtin_return_annotation` alias — never a
    /// generated parser the instrument cannot see.
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn parser_fingerprints_cover_every_own_artifact_row_and_nothing_else() {
        use std::collections::{BTreeMap, BTreeSet};
        let rows = super::registry();
        let fingerprinted: BTreeMap<&str, Option<&str>> =
            super::parser_fingerprints().into_iter().collect();
        for entry in rows {
            if entry.own_artifact {
                assert!(
                    fingerprinted.get(entry.grammar_name).is_some_and(|d| d.is_some()),
                    "own-artifact row `{}` has no fingerprint — build.rs could not hash the parser \
                     this binary compiled against, and the report would say `absent` about it",
                    entry.grammar_name
                );
            } else {
                assert!(
                    !fingerprinted.contains_key(entry.grammar_name),
                    "row `{}` is not its own artifact and must not be reported as fingerprinted",
                    entry.grammar_name
                );
            }
        }
        // The closed population: every fingerprinted name is a registry row that is its own artifact.
        for name in fingerprinted.keys() {
            assert!(
                rows.iter().any(|e| e.grammar_name == *name && e.own_artifact),
                "fingerprinted name `{name}` is not an own-artifact registry row"
            );
        }
        // Two-sided against `--supports`: the supported names WITHOUT a fingerprint are exactly the
        // rows that are not their own artifact, so a supported generated parser can never be missing
        // from the report in the passing direction.
        let supported_unfingerprinted: BTreeSet<&str> = registered_grammars()
            .into_iter()
            .filter(|g| !fingerprinted.contains_key(g))
            .collect();
        let not_own: BTreeSet<&str> = rows
            .iter()
            .filter(|e| !e.own_artifact)
            .map(|e| e.grammar_name)
            .collect();
        assert_eq!(
            supported_unfingerprinted, not_own,
            "the supported-but-unfingerprinted set must be exactly the non-own-artifact rows"
        );
        assert!(!fingerprinted.is_empty(), "a build with generated parsers fingerprints at least one");
    }

    #[cfg(all(feature = "ebnf_dual_run", has_generated_ebnf_parser))]
    #[test]
    fn registry_exposes_ebnf_when_dual_run_enabled() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"ebnf"));
    }

    #[cfg(has_generated_json_parser)]
    #[test]
    fn registry_exposes_json_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"json"));
    }

    #[cfg(has_generated_regex_parser)]
    #[test]
    fn registry_exposes_regex_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"regex"));
    }

    #[cfg(has_generated_rtl_const_expr_parser)]
    #[test]
    fn registry_exposes_rtl_const_expr_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"rtl_const_expr"));
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    #[test]
    fn registry_exposes_rtl_frontend_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"rtl_frontend"));
    }

    #[cfg(has_generated_systemverilog_parser)]
    #[test]
    fn registry_exposes_systemverilog_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"systemverilog"));
    }

    #[cfg(has_generated_systemverilog_preprocessor_parser)]
    #[test]
    fn registry_exposes_systemverilog_preprocessor_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"systemverilog_preprocessor"));
    }

    #[cfg(has_generated_vhdl_parser)]
    #[test]
    fn registry_exposes_vhdl_when_generated_parser_present() {
        let grammars = registered_grammars();
        assert!(grammars.contains(&"vhdl"));
    }

    #[test]
    fn unknown_grammar_is_not_supported() {
        assert!(!supports_grammar("unknown"));
        assert!(parse_sample("unknown", "anything").is_none());
        assert!(parse_sample_ast_json("unknown", "anything").is_none());
    }

    #[test]
    fn builtin_semantic_parseability_adapter_accepts_marker_and_raw_inputs() {
        assert_eq!(
            parse_sample("builtin_semantic_annotation", "@priority: [9, 1]"),
            Some(true)
        );
        let ast_json = parse_sample_ast_json("builtin_semantic_annotation", "@priority: [9, 1]")
            .expect("ast adapter");
        assert!(ast_json.is_ok());
        assert_eq!(
            parse_sample(
                "builtin_semantic_annotation",
                "str::parse::<u32>().unwrap_or(0)"
            ),
            Some(true)
        );
    }

    #[test]
    fn return_annotation_examples_from_grammar_are_parseable() {
        let samples = [
            "->",
            "-> $1",
            "-> \"literal\"",
            "-> 42",
            "-> true",
            "-> [$1, $2]",
            "-> [$1, $2*]",
            "-> []",
            "-> {type: \"node\"}",
            "-> {key: $1, val: $2}",
            "-> {}",
            "-> $2::2",
            "-> $2::first",
            "-> $2::last",
            "-> $2::2*",
            "-> [$1, $2::1*]",
            "-> $1.value",
            "-> $1[0]",
            "-> (($1)).field[($2::first)]",
        ];

        for sample in samples {
            assert_eq!(
                parse_sample("return_annotation", sample),
                Some(true),
                "return_annotation grammar should accept example '{}'",
                sample
            );
            let ast_json = parse_sample_ast_json("return_annotation", sample)
                .expect("return_annotation ast adapter should exist");
            assert!(
                ast_json.is_ok(),
                "return_annotation AST JSON adapter should serialize '{}'",
                sample
            );
        }
    }

    #[cfg(all(feature = "ebnf_dual_run", has_generated_ebnf_parser))]
    #[test]
    fn ebnf_parseability_adapter_accepts_valid_rule_and_rejects_garbage() {
        assert_eq!(
            parse_sample("ebnf", r#"rule_name := /([a-zA-Z_][a-zA-Z0-9_]*)/"#),
            Some(true)
        );
        assert_eq!(parse_sample("ebnf", ":::not-ebnf:::"), Some(false));
    }

    #[cfg(all(feature = "ebnf_dual_run", has_generated_ebnf_parser))]
    #[test]
    fn ebnf_parseability_adapter_accepts_inline_lookahead_in_sequence() {
        let sample = r#"ports := direction item ( "," !direction item )*
direction := "input" | "output"
item := identifier
identifier := /([a-zA-Z_][a-zA-Z0-9_]*)/"#;
        assert_eq!(parse_sample("ebnf", sample), Some(true));
        let ast_json =
            parse_sample_ast_json("ebnf", sample).expect("ebnf ast adapter should exist");
        assert!(
            ast_json.is_ok(),
            "ebnf AST JSON adapter should serialize inline lookahead sample"
        );
    }

    #[cfg(has_generated_json_parser)]
    #[test]
    fn json_parseability_adapter_accepts_valid_json_and_rejects_garbage() {
        assert_eq!(parse_sample("json", r#"{"k":[1,true,null]}"#), Some(true));
        assert_eq!(parse_sample("json", "{]"), Some(false));
    }

    /// REGEX-PCRE2-FIDELITY.3.13: quantified anchors reject at the GRAMMAR layer (the anchor
    /// `piece` branch carries `!quantifier`; `find_invalid_quantified_anchor` was removed from
    /// the compile contract). PCRE2 10.47 oracle (`pcre2test`, 2026-07-07): every direct
    /// quantifier on any of the 9 anchor forms is err 109 "quantifier does not follow a
    /// repeatable item" — including the escape anchors the retired validator missed (it checked
    /// only `^`/`$`) — while grouped anchors, class members, the POSIX word-boundary aliases,
    /// and non-quantifier braces stay accepted.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_quantified_anchors_reject_at_the_grammar_layer_pcre2_faithfully() {
        // Direct quantifier on an anchor: REJECT (PCRE2 err 109).
        for pattern in [
            "^*", "$*", "$?", "^+", "${2}", "${,2}", "a$*", // the pre-3.13 validator's ^/$ set
            "\\A*", "\\A{2}", "\\A{2,}", "\\A{2,3}", "\\A{,2}", // counted forms, oracle-pinned
            "\\b*", "\\B?", "\\G+", "\\z*", "\\Z*", "\\K*", // the divergence set PGEN accepted pre-3.13
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "quantified anchor must reject: {pattern}"
            );
        }
        // Anchor without a following quantifier shape: ACCEPT.
        for pattern in [
            "^", "$", "\\A", "\\Z", "\\z", "\\b", "\\B", "\\G", "\\K", // bare anchors
            "a^b$c", "^abc$", // anchors in concatenation
            "(?:^)*", "(?=\\b)", // grouped anchors ARE quantifiable / assertable
            "[$]*", "[\\b]", // class members, not anchors
            "[[:<:]]*", "[[:>:]]+", // POSIX aliases compile to quantifiable sub-groups (oracle-accepted)
            "${", "\\A{a}", "\\A{2", "\\A{}", "^{a}", // not a quantifier ⇒ literal braces (oracle-accepted)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "non-quantified anchor form must accept: {pattern}"
            );
        }
        // The tightening applies in BOTH profiles (the contract rejected `^*` in relaxed too).
        // (`parse_sample_detail_with_profile` is the profile-routing verdict API for regex;
        // `parse_sample_with_profile` threads profiles only for systemverilog.)
        assert!(
            super::parse_sample_detail_with_profile("regex", "\\b*", Some("relaxed"))
                .expect("regex registered")
                .is_err(),
            "relaxed must also reject a quantified escape-anchor"
        );
        // Relaxed still re-admits the .3.1 fidelity letters (regression guard for the
        // simple_escape positive-enumeration restructure).
        assert!(
            super::parse_sample_detail_with_profile("regex", "\\u", Some("relaxed"))
                .expect("regex registered")
                .is_ok(),
            "relaxed must still re-admit \\u"
        );
        assert_eq!(parse_sample("regex", "\\u"), Some(false));
    }

    /// REGEX-PCRE2-FIDELITY.4.1 (ledger `REGEX-0100`, release 1.1.90): a BARE `\p` / `\P`
    /// Unicode-property escape is grammar-owned — `\p` / `\P` are ALWAYS property introducers
    /// (owned by `property_escape`, tried first in `escape_unit` / `class_escape_unit`), never a
    /// bare shorthand. A bad-letter (`\pA`), underscore (`\P_`), or at-EOF (`\p`) form hard-REJECTS
    /// instead of decomposing into `\p` + literal. Encoded structurally: `p` / `P` dropped from
    /// `simple_escape_letter_strict` (the positive-set / generation-faithful half) and the
    /// `!"p{"` / `!"P{"` guards broadened to whole-letter `!"p"` / `!"P"` on `simple_escape` +
    /// both `class_simple_escape` variants. This MIGRATED `regex_compile_validation.rs::
    /// find_invalid_property_escape` into the EBNF (the grammar is the single source of truth);
    /// behavior-NEUTRAL downstream — the validator rejected these before, the grammar rejects them
    /// now. Oracle: `pcre2test` 10.47 (`regex_pcre2_compile_oracle_gate`).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_bare_property_escape_pcre2_faithfully() {
        // Bare `\p` / `\P` not a valid one-letter category (or at EOF): REJECT — atom, class,
        // and mid-pattern contexts.
        for pattern in [
            "\\pA", "\\P_", "\\p", "\\P", // atom-level bad-letter / at-EOF
            "[\\pA]", "[\\P_]", "[a\\pA]", // class-level bad-letter
            "a\\pAb", "x\\p", // mid-pattern
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "bare non-category property escape must reject: {pattern}"
            );
        }
        // Valid short one-letter category, and the braced `{name}` form: ACCEPT — atom + class.
        for pattern in [
            "\\pL", "\\PN", "\\pl", "\\Pn", "\\pC", "\\pZ", // short one-letter categories
            "[\\pL\\PN]", // short categories inside a class
            "\\p{Lu}", "\\P{Han}", "[\\p{L}]", // braced property names (unchanged)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "valid property escape must accept: {pattern}"
            );
        }
        // The rule is unconditional (the migrated validator ran in BOTH profiles): relaxed also rejects.
        assert!(
            super::parse_sample_detail_with_profile("regex", "\\pA", Some("relaxed"))
                .expect("regex registered")
                .is_err(),
            "relaxed must also reject a bare non-category property escape"
        );
    }

    /// REGEX-PCRE2-FIDELITY.4.6 (ledger `REGEX-0101`, release 1.1.91): POSIX class NAME validity is
    /// grammar-owned — a `[:name:]` token inside a class is a POSIX-class ATTEMPT (PCRE2 err 130 for
    /// an unknown name), never a literal fallback. Encoded structurally: the class-member `[` literal
    /// is guarded by an inline negative lookahead for the `[:…:]` posix-token shape
    /// (`class_member_literal` / `class_member_literal_nocaret`), so `posix_class` (valid 14 names,
    /// optional `^`) wins for a good name and an INVALID name leaves the class unclosable → reject.
    /// BEHAVIOR-NEUTRAL migration: the guard scans to the FIRST `:]` exactly like the deleted validator
    /// `regex_compile_validation.rs::find_invalid_char_class_construct`'s `is_valid_posix_class_name`
    /// (`scan_posix_class`), so the SET of rejected inputs is byte-identical (only the reject source/message
    /// moves validator→grammar); `scan_posix_class` recognition stays for range analysis (`.4.5`). Honest
    /// bound (pre-existing, out of scope): the scan crosses BOTH escaped and unescaped `]`, whereas PCRE2's
    /// posix-name boundary stops at an UNESCAPED `]` — a validator↔PCRE2 divergence left for a follow-up.
    /// Oracle: `pcre2test` 10.47 (`regex_pcre2_compile_oracle_gate`, byte-identical `2189/1858/285/46`).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_posix_class_names_reject_at_the_grammar_layer_pcre2_faithfully() {
        // Unknown / malformed POSIX name (incl. negated, mid-class, empty, spaced, `]`-free extra colon):
        // REJECT — the grammar no longer falls back to literals. All err 130 under pcre2test 10.47.
        for pattern in [
            "[[:foo:]]", "[[:foo:]",   // unknown name (with / without the outer close)
            "[a[:<:]]", "[a[:>:]]",     // word-boundary alias SPELLING inside a larger class (name `<`/`>`)
            "[[::]]", "[[:^:]]",        // empty name (plain / negated)
            "[[:al pha:]]",             // space in name
            "[x[:foo:]y]", "[[:foo:]x]", // posix attempt not at the class start
            "[^[:foo:]]", "[[:^foo:]]", // negated class / negated posix name
            "[[:foo:bar:]]", "[[:al:num:]]", // extra `:` in the (still `]`-free) name
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "unknown POSIX class name must reject at the grammar layer: {pattern}"
            );
        }
        // Valid names / non-posix `[:` shapes / aliases / quoted: ACCEPT (unchanged from the validator era).
        for pattern in [
            "[[:alpha:]]", "[[:^alpha:]]", "[[:word:]]", "[[:xdigit:]]", // valid (plain / negated)
            "[[:alnum:][:digit:]]", "[^[:alpha:]]", "[x[:alpha:]y]",     // valid, multi / negated / embedded
            "[[:<:]]", "[[:>:]]", "[[:<:]]red[[:>:]]", "[[:<:]]+", "red[[:>:]]+", // word-boundary anchor aliases
            "[[:foo]",                     // no `:]` terminator before class end → `[:` is literal
            "[[:]]", "[[:]", "([[:]+)",    // `[:` with no `:]` terminator → literal
            "[a:foo:]", "[]:foo:]",        // no `[:` opener at all (first-`]`-literal in the 2nd)
            "[\\Q[:foo:]\\E]",             // `[:foo:]` quoted inside \Q...\E is literal
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "valid POSIX class / non-posix `[:` shape must accept: {pattern}"
            );
        }
        // The guard is unconditional (the migrated validator ran in BOTH profiles): relaxed also rejects.
        assert!(
            super::parse_sample_detail_with_profile("regex", "[[:foo:]]", Some("relaxed"))
                .expect("regex registered")
                .is_err(),
            "relaxed must also reject an unknown POSIX class name"
        );
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3 (ledger `REGEX-0117`, release 1.1.108): the boundary of a `[:…:]`, `[.….]`
    /// or `[=…=]` token is PCRE2's own scan (`check_posix_syntax`, `src/pcre2_compile.c` of 10.47, line 2506): a backslash
    /// before `]` or before a backslash skips both, and an unescaped `]` or a nested opener with the same terminator means
    /// the `[` begins no token. The honest bound the test above records is closed. Every verdict below is `pcre2test`'s under
    /// default options; the first two accepted patterns are the oracle's lines 3444 and 4736, refused through 1.1.107.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_posix_token_boundary_is_pcre2s_own_scan() {
        for pattern in [
            "[:a[:abc]b:]", r"[[:\\](?'abc')[a:]", // the two oracle cells
            "[x[:foo]bar:]y]",    // an unescaped `]` ends the scan: the class is `[x[:foo]`
            r"[[:a\\]b:]]",       // `\\` is skipped as a pair, then `]` ends the scan
            "[[:al[:alpha:]]",    // a nested `[:` supersedes the outer one
            "[a[:]b:]",           // `]` right after `[:`
            r"[[.a\\].]]", r"[[=a\\]=]]", // the same scan for the collating and equivalence tokens
            "[:a[:digit:]b:]",    // the function's own example
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles this pattern: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "a widening holds under relaxed too: {pattern}"
            );
        }
        for pattern in [
            "[[:foo:]]", r"[[:a\]b:]]", r"[[:a\\b:]]", "[[:al[:pha:]]", // error 130: the scan finds `:]`, the name is unknown
            "[[.a.]]", r"[[.a\].]]", "[[.a[.b.]]", "[[=a=]]", "[.a.]",    // error 113
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses this pattern: {pattern}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3 (ledger `REGEX-0118`, release 1.1.108): PCRE2 error 112, "POSIX named
    /// classes are supported only within a class". Where a class would open, a `[` followed at once by a `:…:]` token is no
    /// class. The default profile refuses it (the oracle's line 913, accepted through 1.1.107); the `relaxed` profile keeps
    /// the reading of 1.1.107, a class of the members `:`, `x`, `:`. This is a narrowing with its opt-out, and the oracle
    /// gate holds the opt-out (`rust/test_data/grammar_quality/regex_pcre2_relaxed_optouts_v0.tsv`).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_posix_token_where_a_class_would_open_is_refused_by_default_and_kept_under_relaxed() {
        for pattern in ["[:x:]", "[:alpha:]", "[:a-z:]", "a[:x:]b"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 error 112 under the default profile: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.107: {pattern}"
            );
        }
        // no token: an ordinary class under both profiles
        for pattern in ["[:x]", "[x:]", "[^:x:]", "[:a[:abc]b:]", "[]:x:]"] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "an ordinary class: {pattern}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3 (ledger `REGEX-0119`, release 1.1.108): PCRE2 skips an empty quote `\Q\E`
    /// and a stray `\E` between a condition's callout and the assertion that must follow it. The first pattern is the
    /// oracle's line 5387, refused through 1.1.107. A quote that holds a character, or a second callout, is error 128.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_condition_reads_invisible_items_between_its_callout_and_its_assertion() {
        for pattern in [
            r"((?(?C'')\Q\E(?!((?(?C'')(?!X=X));=)r*X=X));=)",
            r"(?(?C)\Q\E(?=a)b)", r"(?(?C1)\Q\E(?=a)b)", r"(?(?C'')\E(?=a)b)", r"(?(?C1)\E\Q\E\E(?=a)b)",
            r"(?(?C1)(?=a)b)", // as before
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles this pattern: {pattern}");
        }
        for pattern in [r"(?(?C1)\Qa\E(?=a)b)", r"(?(?C1)(?C2)(?=a)b)", r"(?(?C1)a)"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 error 128: {pattern}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, second slice (ledger `REGEX-0120`, release 1.1.109): the Perl extended
    /// class `(?[ … ])` is PCRE2's expression (pcre2pattern, PERL EXTENDED CHARACTER CLASSES): operands are escapes, POSIX
    /// tokens, nested classes and parenthesised expressions; `+ | - & ^` stand between two operands and `!` before one;
    /// space and tab are skipped. Through 1.1.108 the body was a free run and each refused pattern below was accepted.
    /// A NARROWING of the default profile: `relaxed` reads every one of them as 1.1.108 did.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_extended_class_is_pcre2s_expression_by_default_and_the_free_run_under_relaxed() {
        for (pattern, code) in [
            (r"(?[])", 214), (r"(?[ \n + () ])", 214), // an empty expression
            (r"(?[a])", 216), (r"(?[1])", 216), (r"(?[a-c])", 216), (r"(?[:graph:])", 216), // a literal outside a nested class
            (r"(?[ \n \t ])", 213), (r"(?[ [\n] \t ])", 213), (r"(?[ \n !\t ])", 213), (r"(?[ \n (\t) ])", 213), // no operator
            (r"(?[^\n])", 209), (r"(?[ + \n ])", 209), // an operator with no operand before it
            (r"(?[(])", 114), (r"(?[(\n])", 114), (r"(?[\n)])", 122), // parentheses
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 error {code} under the default profile: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.108: {pattern}"
            );
        }
        for pattern in [
            r"(?[\n])", r"(?[ [a] + \n ])", r"(?[ (\n) & !\d ])", r"(?[ !! \n ])", r"(?[ [:alpha:] - [QW] ])",
            r"(?[ \p{L} ^ [[:digit:]] ])", r"(?[ \b | [\b] ])", r"(?[	\n	])", r"x(?[ \d ])+y",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles this pattern: {pattern}");
        }
    }

    /// The same slice (ledger `REGEX-0121`, a widening under both profiles): what PCRE2 compiles and 1.1.108 refused. A
    /// nested class is an ordinary class, so a `]` right after its opening is a member (the oracle's line 7411) and a `[`
    /// inside it is a literal; PCRE2 skips space and tab inside it too; an empty quote and a stray `\E` are skipped.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_extended_class_reads_a_nested_class_as_pcre2_reads_it() {
        for pattern in [
            r"(?[ []] ])", r"(?[[]]])", r"(?[ []a] ])", r"(?[ [^]] ])", r"(?[ [^]a] ])", r"(?[ []] + [a] ])",
            r"(?[ [a[] ])", r"(?[ [[a] ])", r"(?[ [^ ] ] ])", r"(?[ [\Qa\E] ])", r"(?[ \E \n ])", r"(?[ \Q\E \n ])",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles this pattern: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed accepts what the default profile accepts: {pattern}"
            );
        }
        // the blank PCRE2 skips makes these two what they are: a class of `]` and then an unmatched parenthesis
        for pattern in [r"(?[ [] ])", r"(?[ [ ] ])", r"(?[ [z - a] ])", r"(?[ [[:foo:]] ])"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses this pattern: {pattern}");
        }
    }

    /// The same slice: the expression is read in one pass. A first form passed the rest of the class down a chain of
    /// continuations and copied it at every step; 800 operands took 5.4 ms. This holds the two long shapes as accepted
    /// (their time is the performance guardrail's matter, not this test's).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_extended_class_reads_a_long_expression_and_a_long_nested_class() {
        let chain = format!("(?[{}\\n])", "\\n+".repeat(799));
        let leaf = format!("(?[[{}]])", "a".repeat(800));
        let nest = format!("(?[{}\\n{}])", "(".repeat(12), ")".repeat(12));
        for pattern in [&chain, &leaf, &nest] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles this pattern ({} bytes)", pattern.len());
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, tenth slice (ledger `REGEX-0138`, `REGEX-0139`, `REGEX-0142`, release
    /// 1.1.116): the compile-contract validator reads a pattern through one reader of items, as the active profile's
    /// grammar read it. The first list is what release 1.1.115 refused under both profiles and PCRE2 compiles. The
    /// third and the fourth are what PCRE2 refuses and release 1.1.115 accepted under both profiles: a range out of
    /// order to an escaped space in a class after an escaped parenthesis and a question mark (accepted by 1.1.115
    /// alone), and a scan-substring list that names a missing group in a pattern whose parentheses the walks
    /// miscounted (accepted by 1.1.114 too). The fifth is refused under the default profile and accepted under
    /// `relaxed`, which reads a blank in a class nested in an extended class as a member and has accepted these since
    /// release 1.1.109; its first four texts are the second place of 1.1.115's window, closed here for the default
    /// profile. The last list is three spellings of an unbounded lookbehind (`REGEX-0143`): accepted up to 1.1.117,
    /// refused since 1.1.118, and kept by `relaxed`.
    /// Release 1.1.117: the class check and the lookbehind check are the grammar's, so a refusal of the third and of
    /// the fifth list is no longer the validator's message, and the bare whitespace end left the last list (it is
    /// refused under the default profile; `regex_a_backslash_before_an_underscore_or_a_space_is_that_character`).
    /// Release 1.1.121: the validator is gone. That a group named by a number in a scan-substring list exists is asked by
    /// the default profile's grammar (the fourth and the fifth list), and `relaxed`, which has no such rule, reads the list.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_the_compile_contract_reads_a_pattern_as_its_profile_read_it() {
        fn verdict(pattern: &str, profile: Option<&str>) -> Result<(), String> {
            super::parse_sample_detail_with_profile("regex", pattern, profile).expect("regex registered")
        }
        for pattern in [
            r"(?[[a- z]])", "(?[[a-\tz]])", r"(?[ [a- z] + [b - d] ])", r"(?[ ( [a- z] ) ])", r"(?[ \w - [a- z] ])", r"(?#[z-a])b", r"(?#[)b",
            r"(?#[a)b", r"(*MARK:[z-a])b", r"(*MARK:[)b", r"(*PRUNE:[z-a])b", r"(*THEN:[)b", r"(*SKIP:[)b", r#"(?C"[z-a]")b"#, r"(?C'[')b",
            r"(?C{[z-a]})b", r"(?C`[`)b", r"(?C^[^)b", r"(?C%[%)b", r"(?C#[#)b", r"(?C$[$)b", r#"(?C"a""[")b"#, r"(*:[)b", r"(*:[z-a])b", r"(*F:[)b",
            r"(*ACCEPT:[)b", r"(*COMMIT:[z-a])b", r"(*UTF)(?#[)a", r"(*atomic:(?#[)a)b", r#"(*sr:(?C"[")a)b"#, r"(?C{[})c", r"(?C{a}}[})c",
            r"(?C'[''')c", r#"(?C"["")")c"#, r#"(?C"(?<=a*)""")b"#, r"(*MARK:(?<=a*)b", r#"(?C"(?<=a*)")b"#, r"[(?<=a*)]b", r"(?<=a(?#*))b",
            r#"(?<=(?C"*")a)b"#, r"[](?<=a*)]b", r"[^](?<=a*)]b", r"(?<=[]*]a)b", r"(?<=a[]*])b", r"(?<=[^]*]a)b", r"(?[[a- z]])(?<=a?+)b",
            r"(?<=a?+)b", r"(?<=a{1,3}+)b", r"(?<=a{2}+)b", r"(?<=a?+b)c", r"(?<!a?+)b", r"(?<=a(?=b*))c", r"(?<=a(?!b+))c", r"(?<=a(*pla:b*))c",
            r"(?<=a(*nla:b+))c", r"(?<=a(?*b*))c", r"(?<=(?(?=b*)c|d))e", r"(?<=a(?#+))b", r"(?<=a?b?+c{0,2}+)d", r"(?<=(?:a|b){2}+c)d",
            r"(?<=a{ 1 , 3 }+)b", r"(?<=a{,3}+)b", r"(?<=(a?+){2})b", r"(?<=a(?=b*)c?+)d",
        ] {
            for profile in [None, Some("pcre2"), Some("relaxed")] {
                assert!(verdict(pattern, profile).is_ok(), "PCRE2 compiles it: {pattern} under {profile:?}: {:?}", verdict(pattern, profile));
            }
        }
        for pattern in [
            r"[a - z]", r"(?[[a - z]])", r"\(?[\ -a]", r"(?[[\ - a]])", r"(?<=a{1,3})b", r"(*plb:a{1,2})b", r"(a)(*scs:(1)b)",
            r#"(?C"x")(a)(*scs:(1)b)"#, r"(?#x)(?<=a)b", r"[]a]b",
        ] {
            for profile in [None, Some("relaxed")] {
                assert!(verdict(pattern, profile).is_ok(), "accepted before and now: {pattern} under {profile:?}: {:?}", verdict(pattern, profile));
            }
        }
        for pattern in [
            r"\(?[a-\ ]", r"\(?[!-\ ]", r"a\(?[a-\ ]",
        ] {
            for profile in [None, Some("relaxed")] {
                assert!(verdict(pattern, profile).is_err(), "PCRE2 answers its error 108: {pattern} under {profile:?}");
            }
        }
        for pattern in [
            r#"(?C"(")(*scs:(1)a)"#, r#"(?C"()")(a)(*scs:(2)b)"#, r"[]()](*scs:(1)a)", r"(?[ ( [a] ) ])(*scs:(1)a)", r"(a)(?[ ( [b] ) ])(*scs:(2)a)",
        ] {
            // Release 1.1.118 (`REGEX-0163`): the default profile's grammar asks that a group named by a number exists.
            let refusal = verdict(pattern, None).expect_err("PCRE2 answers its error 115");
            assert!(refusal.contains("fact_number_at_least"), "the refusal of {pattern} names its question: {refusal}");
            assert!(verdict(pattern, Some("relaxed")).is_ok(), "relaxed does not ask: {pattern}: {:?}", verdict(pattern, Some("relaxed")));
        }
        for pattern in [
            r#"(?C"(")(*scs:(+1)a)"#, r"(*scs:(+1)a)", r"(a)(*scs:(+1)b)",
        ] {
            // Release 1.1.119 (`REGEX-0163`): the default profile's grammar asks `+N` too, the number where it stands plus N.
            let refusal = verdict(pattern, None).expect_err("PCRE2 answers its error 115");
            assert!(refusal.contains("fact_number_at_least"), "the refusal of {pattern} names its question: {refusal}");
            assert!(verdict(pattern, Some("relaxed")).is_ok(), "relaxed does not ask: {pattern}: {:?}", verdict(pattern, Some("relaxed")));
        }
        for pattern in [
            r"(?[[a - \ ]])", r"(?[[a -\ ]])", r"(?[[! - \ ]])", r"(?[ [a - \ ] ])", r"(?[ [z - a] ])", r"(?[[z - a]])", r"(?[[z -a]])",
            r"(?[[a - !]])", r"(?[[a - \x21]])", r"(?[[a - \-]])", r"(?[[a - \_]])", r"(?[[z - a] + [b]])", r"(?[[^z - a]])", "(?[[z\t-\ta]])",
            r"(?[[9 - 0]])", r"(?[[\x7a - \x61]])", r"(?[[z - \d]])", r"(?[[\d - a]])", r"(?[[# - !]])",
        ] {
            assert!(verdict(pattern, None).is_err(), "the default profile reads the range as PCRE2 does: {pattern}");
            assert!(verdict(pattern, Some("relaxed")).is_ok(), "relaxed keeps its reading of {pattern}: {:?}", verdict(pattern, Some("relaxed")));
        }
        for pattern in [
            r"[z-a]", r"(?[[z-a]])", r"(?[[a- \ ]])", r"(?[[a-\ ]])", r"\(?[z-a]", r"(?<=a*)b", r"(?<=a+)b",
            r"(?[ [a- z] & [z - b] ])",
        ] {
            for profile in [None, Some("relaxed")] {
                assert!(verdict(pattern, profile).is_err(), "PCRE2 refuses it and so does every release: {pattern} under {profile:?}");
            }
        }
        for pattern in [
            r"(*plb:a*)b", r"(*nlb:a+)b", r"(?<*a*)b",
        ] {
            // Release 1.1.118 (`REGEX-0143`): these spellings are judged for their length as `(?<=` is.
            assert!(verdict(pattern, None).is_err(), "PCRE2 answers its error 125: {pattern}");
            assert!(verdict(pattern, Some("relaxed")).is_ok(), "relaxed keeps its reading of {pattern}: {:?}", verdict(pattern, Some("relaxed")));
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, eleventh slice (release 1.1.117): the order and the ends of a class
    /// range, a quote in a class and the blanks of a class nested in an extended class are judged by the grammar; the
    /// check that ran after the parse is gone. Ten tracked lists of `docs/tasks/artifacts/regex_pcre2_fidelity/`,
    /// 665 patterns, each with the verdict of PCRE2 10.47: what PCRE2 compiles is read under both profiles; what it
    /// refuses is refused under the default profile, and under `relaxed` it is either read as an earlier release read
    /// it (the second array of a list) or refused too (the third). Every wrong row is collected before the test fails.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_class_lists_are_read_as_pcre2_reads_them() {
        const CLASS_RANGE_ORDER_PCRE2_COMPILES: &[&str] = &[
            "[\n-a]", "[\n-\n]", "[\\x01-\n]", "[\n- ]", "[\r-a]", "[\n-\r]", "[\u{c}-a]", "[\u{b}-a]", "[\t-a]", "[\t-\n]", "[\n-]]", r"[\ -a]", r"[\ -!]",
            r"[\ -\ ]", "[\\\t-a]", "[\\\n-a]", "[\\\n-\\ ]", r"(?xx)[\ -a]", r"(?xx)[ \  -  a ]", r"[\Qa\E-z]", r"[a-\Qz\E]", r"[\Qa\E-\Qz\E]", r"[\Q \E-a]",
            r"[\Q]\E-a]", r"[\Q-\E-a]", r"[\Q\\E-a]", r"[A-\Q\\E]", "[\\Q\n\\E-a]", r"[\Q^\E-a]", r"[\Qza\E-b]", r"[\Qab\E-c]", r"[\Qza\E\E-\Q\Eb]",
            r"[\Qa \E-!]", r"[\Qa]\E-a]", r"[\Qa-\E-a]", r"[\Qa\\E-a]", r"[\Qa\b\E-c]", "[\\Qa\n\\E-a]", r"[a-\Qzb\E]", r"[ -\Q!a\E]", r"[A-\Q\b\E]",
            r"[A-\Q]b\E]", r"[!-\Q-b\E]", "[\n-\\Qab\\E]", r"[\Qa\E-\Qzb\E]", r"[\Qab\E-\Qcd\E-\Qef\E]", r"[\Qab\E-\Qcd\E-e]", r"[a-\Qyz\E-~]", r"[]-\Qa\E]",
            r"[]-\Qab\E-c]", r"[\Qab\E-\Qc\E-a]", r"[\Qab\E-\Qc\E-\Qa\E]", r"[\Qab\E-]", r"[\Qab\E-\E]", r"[\Qab\E-\Q\E]", r"[a-c-e]", r"[a-c-A]",
            r"[\Qa\E-\Qc\E-a]", r"[a-\Qc\E-a]", r"[\Qab\E\Qcd\E-e]", r"[\Qab\E\Qca\E-e]", r"[x\Qab\E-c]", r"[x-\Qyz\E]", r"[\Qab\E]", r"[\Q-\E]",
            r"[a\Q-\Ez]", r"(?xx)[\Qab\E - c]", r"(?xx)[a - z]", "(?xx)[ \n - a]", r"(?xx)[\Qz \E - !]", r"(?xx)[\Qz \E -  z ]", r"(?x)[z - a]",
            "(?[[\n-a]])", r"(?[[\Qa\E-z]])", r"(?[[\ -a]])",
        ];

        const CLASS_RANGE_ORDER_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            "[a-\t]", "[\n-\t]", r"[\Qab\E-a]", r"[\Qaz\E-b]", r"[\Qaz\E\E-b]", r"[\Qaz\E\Q\E-b]", r"[\Qaz\E-\Q\Eb]", r"[\Qaz\E-\Eb]", r"[\Qa!\E- ]",
            r"[\Qa\b\E-a]", r"[^\Qaz\E-b]", r"[\Qaz\E-\x62]", r"[\Qab\E-\Qcz\E-\Qef\E]", r"[\Qaz\E-\Qcd\E-\Qef\E]", r"[\Qab\E-\Qcd\E-\Qaf\E]",
            r"[\Qab\E-\Qcd\E-a]", r"[a-\Qyz\E-b]", r"[]-\Qaz\E-c]", r"[\Qab\E\Qcz\E-e]", r"[x\Qaz\E-c]", r"(?xx)[\Qaz\E - b]", r"(?x)[a- ]",
        ];

        const CLASS_RANGE_ORDER_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            "[a-\n]", "[!-\n]", "[\n-\\x01]", "[ -\n]", "[a-\r]", "[\r-\n]", "[a-\u{c}]", "[a-\u{b}]", "[\u{b}-\n]", "[^a-\n]", "[]-\n]", r"[a-\ ]",
            r"[!-\ ]", "[a-\\\t]", "[a-\\\n]", "[\\ -\\\n]", r"(?xx)[a-\ ]", r"(?xx)[ a  -  \  ]", r"[\Qz\E-a]", r"[z-\Qa\E]", r"[\Qz\E-\Qa\E]", r"[a-\Q \E]",
            r"[\Q]\E-A]", r"[a-\Q-\E]", r"[a-\Q\\E]", "[a-\\Q\n\\E]", r"[a-\Q^\E]", r"[\Qzz\E-a]", r"[\Qa!\E- x]", r"[\Qa]\E-A]", r"[\Qa-\E-!]",
            r"[\Qa\\E-A]", "[\\Qaa\\E-\n]", r"[\Qaz\E-\d]", r"[\Qaz\E-[:alpha:]]", r"[z-\Qab\E]", r"[b-\Qab\E]", r"[!-\Q a\E]", r"[a-\Q\b\E]", r"[a-\Q]b\E]",
            r"[a-\Q-b\E]", "[a-\\Q\nb\\E]", r"[\x7a-\Qab\E]", r"[\Qz\E-\Qab\E]", r"[z-\Qyz\E-~]", r"[]-\QA\E]", r"[]-\QAb\E]", r"[^]-\QA\E]", r"[\E]-\QA\E]",
            r"(?xx)[z - a]", "(?xx)[a - \n]", r"(?xx)[a - \Q z\E]", r"(?xx)[ ! - \Q z\E]", "(?[[a-\n]])", r"(?[[\Qz\E-a]])", r"(?[[a-\ ]])",
        ];

        const CLASS_RANGE_ORDER_MORE_PCRE2_COMPILES: &[&str] = &[
            r"(?xx)[ ]]", r"(?xx)[ a]", r"[ -a]", r"[A-\Q\bc\E-d]", r"[A-\Q\\E]", r"[\Qab\\E-a]", r"[\Qab\E-\Qcd\E-]", r"[\Q+,\E--]", r"[\Qab\E-\Q\E]",
            r"[\Q\E-z]", r"[a\Q\E-z]", r"[\Qa\E-]", r"[\Qab\E-c-e]", r"[\Qab\E-\Qcd\E]", r"[\Qab\E-\Qc\E-k]", r"[\Qab\E-\x63]", r"[\Qab\E-c-a]",
            r"[\Qa \E-!]", r"[\Qa!\E-~]", r"(?xx)[\Qa!\E - ]", r"(?xx)[\Qz \E - !]", r"[\Qza\E-b]", r"[a-c--e]", r"[a-c-e]", r"[--a]", r"[+--]", r"[!--]",
            r"[a-c-A]", r"[]-a-A]", r"[^]-a-A]", r"[]-a-z]", r"[]-a-]", r"[]-a--]", r"[]-\Qa\E-A]", r"[]-a-\d]", r"[]-z-a]", r"[]-a-[:alpha:]]",
            r"[\Q\E]-a-A]", r"[\]-a-A]", r"[\Qab\E-c-A]", r"[\Qab\E-c--]", r"[\Qab\E-c-\d]", r"[x\Qab\E-c-a]", r"[\Qab\E-z-a]", r"[\Qab\E-c-z]",
            r"[\Qa\Eb-c-a]", r"[\8-z]",
        ];

        const CLASS_RANGE_ORDER_MORE_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"[b- ]", r"[b-  ]", r"[b- \E]", r"[!- ]", r"[\Qab\E-\Qcd\E-\d]", r"[\Qab\E-\Qcd\E-[:alpha:]]", r"[a-\Qcd\E-\d]", r"[]-\Qcd\E-\d]",
            r"[\Qab\E-a-c]", r"[a-\Qzb\E-a]", r"[\Qa!\E- ]", r"[\Qa!\E-  ]", r"[\Qa!\E- \E]", r"[\Q!\E- ]", r"[a-\Qb!\E- ]", r"[\Qab\E-\Qc!\E- ]",
            r"[\Qab\E-a]", r"[\x]", r"[\xg-z]",
        ];

        const CLASS_RANGE_ORDER_MORE_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"(?xx)[ ]", r"(?xx)[^ ]", "(?xx)[\t ]+", "(?xx)[^\t ]+", r"[]", r"[^]", r"[z- a]", r"[ -\x01]", r"[a- z]", "[z-\ta]", "[\t-\\x01]",
            r"[]-\Q\b\E]", r"[\Qa\\E-A]", r"[\Qab\E\Qcd\E-\d]", r"[a-[:foo:]]", r"[\Qab\E-[:foo:]]", r"[\Qab\E-[.a.]]", r"[\Qab\E--]", r"[\Qab\E-[]",
            r"[\Qab\E-\d]", r"[\Qab\E-[:alpha:]]", r"[\Qaz\E-[:alpha:]]", r"[\Qaz\E-b-a]", r"[\Qzb\E-a]", r"[\Qa!\E- x]", r"(?xx)[\Qa!\E - \ ]",
            r"[\Qzz\E-a]", r"[a-c--!]", r"[a--]", r"[]-ab-A]", r"[]-A-a]", r"[]--a]", r"[]a-A]", r"[\x-z]", r"[a-\x]", r"[\x-\x]", r"[z-\x]", r"[a-\8]",
        ];

        const NESTED_CLASS_RANGE_ORDER_PCRE2_COMPILES: &[&str] = &[
            r"(?[[a-c-A]])", r"(?[[a-c-a]])", r"(?[[a-\Qc\E-a]])", r"(?[[a-c--e]])", r"(?[[a-c-]])", r"(?[[0-9-/]])", r"(?[[a-c]-[b]])", r"(?[[a-c\-A]])",
            r"(?[[-a-cA]])", r"(?[[a-cA-]])", r"(?[[a-c-z]])", r"(?[[a-c-d]])", r"(?[[a-c - A]])", r"(?[[\Qa\E-c-A]])", r"(?[[a-\Qc\E-A]])",
            r"(?[[a-\x63-A]])", r"(?[[^a-c-A]])", r"(?[[a-c-A] + [b]])", r"(?[[a-c-\d]])", r"(?[[a-c-[:alpha:]]])", r"(?[ [a-c-A] & [b-d-B] ])",
            r"(?[ ( [a-c-A] ) ])", r"(?xx)(?[[a-c-A]])", r"(?xx)(?[[a - c - A]])", r"(?[[^]-a-A]])", r"(?[[ -\x01]])", r"(?[[a -z]])", r"(?[[a- ]])",
            r"(?[[a- z]])", r"(?[[ -a]])", r"(?[[]-a]])", r"(?[[]-~]])", r"(?[[^]-a]])", r"(?[[^]-~]])", r"(?[[]-\Qa\E-b]])", r"(?[[]-a-A]])",
            r"(?[[\Qab\E-c]])", r"(?[[a-\Qzb\E-c]])", r"(?[[a-\Qz\E]])", r"(?[[\Qab\E-]])", r"(?[[\Q\b\E-c]])", r"(?[[A-\Q\b\E]])", r"(?[[a-\Qbc\E]])",
            r"(?[[\Qza\E-b]])", r"(?[[\Q\\E-a]])", r"(?[[\Q\\E]])", r"(?[[\Qa!\E- ]])", r"(?[[\Qab\E-c-a]])", r"(?[[a-]])", r"(?[[-a]])", r"(?[[--a]])",
            r"(?[[+--]])", r"(?[[\n-a]])", r"(?[[-]])", r"(?[[]+[a]])",
        ];

        const NESTED_CLASS_RANGE_ORDER_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"(?[[z - a]])", r"(?[[z -a]])", r"(?[[\Qaz\E-b]])", r"(?[[a-\Qzb\E-a]])", r"(?[[\Qab\E-\Qcd\E-\d]])", r"(?[[a]+[\Qaz\E-b]])", r"(?[[\Q\b\E-a]])",
            r"(?[[x[]-a]])",
        ];

        const NESTED_CLASS_RANGE_ORDER_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"(?[[a-c--!]])", r"(?[[z- a]])", r"(?[[\Qab\E-\d]])", r"(?[[\Qz\E-a]])", r"(?[[b-\Qa\E]])", r"(?[[\Qa\\E-A]])", r"(?[[b-\Qaz\E]])",
            r"(?[[\Qzz\E-a]])", r"(?[[\d-a]])", r"(?[[a-\d]])", r"(?[[[:alpha:]-a]])", r"(?[[a-[:alpha:]]])", r"(?[[a-[:foo:]]])", r"(?[[[:alpha:]-z]])",
            r"(?[[a--]])", r"(?[[\x61-\x41]])", r"(?[[a-\n]])", "(?[[a-\n]])", r"(?[[z-a]])", r"(?[ [z-a] ])", r"(?[ ![z-a] ])", r"(?[[a[z-a]]])",
            r"(?[[]-[a]])", r"(?[[a]+[z-a]])",
        ];

        const KEPT_READING_UNDER_RELAXED_PCRE2_COMPILES: &[&str] = &[];

        const KEPT_READING_UNDER_RELAXED_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"(?[[[:foo:]]])", r"(?[[a- z]x])", r"(?[[z - a]x])", r"(?[[\N{U+7A}-a]x])", r"(?[[z - \d]])", r"(?[[\d - a]])", r"(?[[a-]x])", r"(?[[a- ]x])",
            r"(?[[\x61-\x7a]x])", r"(?[[a-é]x])", r"(?[[ё-é]x])", r"(?[[a]b[z - a]])", r"(?[[a- z]b])", r"(?[[a[b]c][z-a]])", r"(?[[x[]-A]])", r"(?[a[b]c])",
            r"(?[[\N{U+61}\[m\b z][\x{7A}y\x-z]])", r"(?[[\x-z]x])", r"(?[[\x{7A}y\x-z]x])", r"(?[[\N{U+61}\[m\b z]x])", r"(?[[\N{U+61}]x])", r"(?[[\[m]x])",
            r"(?[[\b z]x])", r"(?[[a][\x-z]])", r"(?[[y\x-z]x])", r"(?[[\x{7A}-z]x])", r"(?[[\x{7A}\x-z]x])", r"(?[[a-\x]x])", r"(?[[\x-\x]x])",
            r"(?[[\x]x])", r"(?[[\c?-a]x])", r"(?[[a-\c?]x])", r"(?[[\o-z]x])", r"(?[[\u-z]x])", r"(?[[\g-z]x])",
        ];

        const KEPT_READING_UNDER_RELAXED_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"(?[ [a- z] & [z - b] ])", r"(?[[z - a]b[a- z]])", r"(?[[\d-a]x])", r"(?[[a-\d]x])", r"(?[[a-[:alpha:]]x])", r"(?[[[:alpha:]-a]x])",
            r"(?[[z-a]x])", r"(?[[\Qza\E-b]x])", r"(?[[\Qaz\E-b]x])", r"(?[[a-\Qzb\E]x])", r"(?[[a-\Qbz\E]x])", r"(?[[]-a]x])", r"(?[[]-A]x])",
            r"(?[[^]-A]x])", r"(?[[a--]x])", r"(?[[a- \E]x])", r"(?[[\x7a-\x61]x])", r"(?[[\cz-\ca]x])", r"(?[[é-a]x])", r"(?[[a\]-A]x])", r"(?[[a]b[z-a]])",
            r"(?[[a[b][z-a]]])", r"(?[[a]\Q]\E[z-a])", r"(?[[x][]-A])", r"(?[[\8-z]x])", r"(?[[a-\8]x])", r"(?[[\p-z]x])", r"(?[[a-\p]x])",
            r"(?[[\k-z]x])", r"(?[[a-\z]x])", r"(?[[\z-a]x])",
        ];

        const BACKSLASH_IN_A_QUOTE_PCRE2_COMPILES: &[&str] = &[
            r"\Q\\E", r"\Qa\\E", r"\Q\\\E", r"\Q\\\\E", r"\Qa\\b\E", r"\Q\\a\E", r"\Q\\E+\Qx\E", r"\Q\\E+", r"\Q\\", r"\Qa\\", r"\Q\", r"\Qa\", r"\Q\\Eb",
            r"a\Q\\Eb|c", r"\Q\$\E", r"\Qa\b\E", r"\Qa\Eb\E", r"\Q\E\\E", r"[\Q\\E]", r"[\Qa\\E]", r"[\Q\\Ea]", r"[\Q\\\\E]", r"[\Qa\\b\E]", r"[\Q\\\E]",
            r"[\Q\\a\E]", r"[\Q\\E-a]", r"[a\Q\\E]", r"[\Q\$\E]", r"[\Qa\b\E]", r"[\Q\b\E-c]", r"[\Q\a\E-b]", r"[A-\Q\b\E]",
        ];

        const BACKSLASH_IN_A_QUOTE_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"[\Q\b\E-a]",
        ];

        const BACKSLASH_IN_A_QUOTE_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"[a-\Q\\Eb]", r"[b-\Q\a\E]", r"[\Qb\E-a]",
        ];

        const QUOTE_THEN_QUANTIFIER_PCRE2_COMPILES: &[&str] = &[
            r"\Qa\b\E+", r"\Q\b\E+", r"\Qa\b\E{2}", r"\Qab\E+", r"\Q\b\E*c", r"\Qa\\E+", r"\Q\\\E+", r"\Qa\$\E+", r"\Q\b\E?x", r"x\Qa\b\E+?y", r"\Q\$\E+",
            r"\Q\b\E{2}", r"\Qa\b\E\E+", r"\Q\\E{2}", r"\Qa\\E?",
        ];

        const QUOTE_THEN_QUANTIFIER_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[];

        const QUOTE_THEN_QUANTIFIER_REFUSED_BY_BOTH_PROFILES: &[&str] = &[];

        const EXTENDED_CLASS_BLANKS_PCRE2_COMPILES: &[&str] = &[
            r"(?[[a- z]])", "(?[[a-\tz]])", r"(?[[a -z]])", r"(?[[a - z]])", r"(?[ [a-z] ])", r"(?[[ ]a]])", r"(?[[ ^a]])", r"(?[[a- ]])", r"(?[[!- ]])",
            r"(?[[ -a]])", r"(?[[\ -a]])", r"(?[ [a- z] + [b - d] ])", r"(?[ ( [a- z] ) ])", r"(?[ [:alpha:] ])", r"(?[ \w - [a- z] ])", r"(?[[\ - a]])",
        ];

        const EXTENDED_CLASS_BLANKS_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"(?[[z - a]])", r"(?[[z -a]])", r"(?[[a - \ ]])",
        ];

        const EXTENDED_CLASS_BLANKS_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"(?[[z- a]])", r"(?[[z-a]])", r"(?[[a-\ z]])", r"(?[[a-\ ]])", r"(?[ [a- z] & [z - b] ])", r"(?[[a- z]])[a- z]", r"(?[[a- z]])[z-a]",
            r"[z-a](?[[a- z]])", r"(?[ [[:alpha:]- z] ])",
        ];

        const NESTED_CLASS_BY_PROFILE_PCRE2_COMPILES: &[&str] = &[
            r"[a - z]", r"(?[[a - z]])", r"(?[[a - a]])", r"(?[[ - a]])", r"(?[[a - ]])", r"(?[[! - #]])", r"(?[[a- z]])",
        ];

        const NESTED_CLASS_BY_PROFILE_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"(?[[z - a]])", r"(?[[z -a]])", r"(?[[a - !]])", r"(?[[a - \x21]])", r"(?[[a - \-]])", r"(?[[a - \_]])", r"(?[[a - \ ]])", r"(?[[a -\ ]])",
            r"(?[ [z - a] ])", r"(?[[z - a] + [b]])", r"(?[[^z - a]])", "(?[[z\t-\ta]])", r"(?[[9 - 0]])", r"(?[[\x7a - \x61]])", r"(?[[z - \d]])",
            r"(?[[\d - a]])", r"(?[[# - !]])", r"(?[[! - \ ]])", r"(?[ [a - \ ] ])",
        ];

        const NESTED_CLASS_BY_PROFILE_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"[z-a]", r"(?[[z- a]])", r"(?[[z-a]])", r"(?[ [a- z] & [z - b] ])",
        ];

        const DEPTH_CASES_PCRE2_COMPILES: &[&str] = &[
            r"(?[\n])", r"(?[[a]])", r"(?[[:alpha:]])", r"(?[ \n + \d ])", r"(?[\n+\d])", r"(?[\d+\n])", r"(?[(\n)])", r"(?[([a])])", r"(?[([:alpha:])])",
            r"(?[ ( \n + \d ) ])", r"(?[(\n)+\d])", r"(?[\d+(\n)])", r"(?[((\n))])", r"(?[(([a]))])", r"(?[(([:alpha:]))])", r"(?[ ( ( \n + \d ) ) ])",
            r"(?[((\n))+\d])", r"(?[\d+((\n))])", r"(?[((((((((((((\n))))))))))))])", r"(?[(((((((((((([a]))))))))))))])",
            r"(?[(((((((((((([:alpha:]))))))))))))])", r"(?[ ( ( ( ( ( ( ( ( ( ( ( ( \n + \d ) ) ) ) ) ) ) ) ) ) ) ) ])",
            r"(?[((((((((((((\n))))))))))))+\d])", r"(?[\d+((((((((((((\n))))))))))))])", r"(?[(((((((((((((\n)))))))))))))])",
            r"(?[((((((((((((([a])))))))))))))])", r"(?[((((((((((((([:alpha:])))))))))))))])",
            r"(?[ ( ( ( ( ( ( ( ( ( ( ( ( ( \n + \d ) ) ) ) ) ) ) ) ) ) ) ) ) ])", r"(?[(((((((((((((\n)))))))))))))+\d])",
            r"(?[\d+(((((((((((((\n)))))))))))))])", r"(?[((((((((((((((\n))))))))))))))])", r"(?[(((((((((((((([:alpha:]))))))))))))))])",
            r"(?[ ( ( ( ( ( ( ( ( ( ( ( ( ( ( \n + \d ) ) ) ) ) ) ) ) ) ) ) ) ) ) ])", r"(?[((((((((((((((\n))))))))))))))+\d])",
            r"(?[\d+((((((((((((((\n))))))))))))))])",
        ];

        const DEPTH_CASES_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"(?[(((((((((((((([a]))))))))))))))])", r"(?[(((((((((((((((\n)))))))))))))))])", r"(?[((((((((((((((([a])))))))))))))))])",
            r"(?[((((((((((((((([:alpha:])))))))))))))))])", r"(?[ ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( \n + \d ) ) ) ) ) ) ) ) ) ) ) ) ) ) ) ])",
            r"(?[(((((((((((((((\n)))))))))))))))+\d])", r"(?[\d+(((((((((((((((\n)))))))))))))))])", r"(?[((((((((((((((((\n))))))))))))))))])",
            r"(?[(((((((((((((((([a]))))))))))))))))])", r"(?[(((((((((((((((([:alpha:]))))))))))))))))])",
            r"(?[ ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( \n + \d ) ) ) ) ) ) ) ) ) ) ) ) ) ) ) ) ])", r"(?[((((((((((((((((\n))))))))))))))))+\d])",
            r"(?[\d+((((((((((((((((\n))))))))))))))))])",
        ];

        const DEPTH_CASES_REFUSED_BY_BOTH_PROFILES: &[&str] = &[];

        const TEXT_THAT_IS_NO_PATTERN_PCRE2_COMPILES: &[&str] = &[
            r"(?#[z-a])b", r"(?#[)b", r"(?#[a)b", r"(*MARK:[z-a])b", r"(*MARK:[)b", r"(*PRUNE:[z-a])b", r"(*THEN:[)b", r"(*SKIP:[)b", r#"(?C"[z-a]")b"#,
            r"(?C'[')b", r"(?C{[z-a]})b", r"(?C`[`)b", r"(?C^[^)b", r"(?C%[%)b", r"(?C#[#)b", r"(?C$[$)b", r#"(?C"a""[")b"#, r"(?#a\)b", r"(*MARK:a[)[a-z]",
            r"(*:[)b", r"(*:[z-a])b", r"(*F:[)b", r"(*ACCEPT:[)b", r"(*COMMIT:[z-a])b", r"(*UTF)(?#[)a", r"(*pla:[a-z])b", r"(*atomic:(?#[)a)b",
            r#"(*sr:(?C"[")a)b"#, r#"(?C"a""b")c"#, r"(?C{a}}b})c", r"(?C{[})c", r"(?C{a}}[})c", r"(?C'[''')c", r#"(?C"["")")c"#, r"(?C255)[a-z]",
            r#"(?C"(?<=a*)""")b"#, r"(*MARK:(?<=a*)b", r#"(?C"(?<=a*)")b"#, r"[(?<=a*)]b", r"\Q(?<=a*)\Eb", r"(?<=[*])b", r"(?<=a(?#*))b", r"(?<=a\Q*\E)b",
            r"(?<=(*MARK:+)a)b", r#"(?<=(?C"*")a)b"#, r"(?<=a{1,3})b", r"(?<=[{1,}])b", r"[](?<=a*)]b", r"[]](?<=a{1,3})b", r"[^](?<=a*)]b", r"(?<=[]*]a)b",
            r"(?<=a[]*])b", r"(?<=[^]*]a)b", r"\(?[\ -a]", r"\\(?[[\ -a]])", r"(?[ ( [a] ) + [b] ])", r"(?[ [\Q]\E-z] ])", r"(?[ [a]])[\ -z]",
            r"(a)(*scs:(1)a)", r"(?<n>a)(*scs:(1)a)", r#"(?C"()")(a)(*scs:(1)b)"#, r"[]()](a)(*scs:(1)b)", r"(?#x)[a-z]", r#"(?C"x")[a-z]"#,
            r"(?[[a- z]])(?<=a?+)b", r"(?[ [)] ])(a)(*scs:(1)b)",
        ];

        const TEXT_THAT_IS_NO_PATTERN_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"(*pla:[z-a])b", r"(?[ (?[ [a] ]) ])", r"(?[ ( [a] ) ])(*scs:(1)a)", r"(?[ [a] ])(*scs:(1)a)", r"(a)(?[ ( [b] ) ])(*scs:(2)a)",
            r"(?#()(*scs:(1)a)", r#"(?C"(")(*scs:(1)a)"#, r"[(](*scs:(1)a)", r"\Q(\E(*scs:(1)a)", r"(*MARK:x)(*scs:(1)a)", r"(?:a)(*scs:(1)a)",
            r#"(?C"()")(a)(*scs:(2)b)"#, r"[]()](*scs:(1)a)", r"(?[ [(] ])(*scs:(1)b)",
        ];

        const TEXT_THAT_IS_NO_PATTERN_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"(*COMMIT)[z-a]", r"(?C1)[z-a]", r"(?C)[z-a]", r#"(?C"x")[z-a]"#, r"(?#a[)b[z-a]", r"(*UTF)[z-a]", r"(?#(?<=a*))b", r"(?<=a*)b",
            r"(?<=a{1,})b", r"(?<=[]]*)b", r"\(?[a-\ ]", r"\(?[z-a]", r"[(]?[a-\ ]", r"\\(?[[a-\ ]])", r"(?[ \Q[z-a]\E ])", r"(?[ [a] ]) [z-\ ]",
            r"(?[[a] ] )", r"(?[ [a] ])(?<=b*)c",
        ];

        fn default_reads(pattern: &str) -> bool {
            parse_sample("regex", pattern) == Some(true)
        }
        fn relaxed_reads(pattern: &str) -> bool {
            super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok()
        }
        let lists: [(&str, &[&str], &[&str], &[&str]); 10] = [
            ("validator_walks/class_range_order.txt", CLASS_RANGE_ORDER_PCRE2_COMPILES, CLASS_RANGE_ORDER_REFUSED_AND_KEPT_BY_RELAXED, CLASS_RANGE_ORDER_REFUSED_BY_BOTH_PROFILES),
            ("validator_walks/class_range_order_more.txt", CLASS_RANGE_ORDER_MORE_PCRE2_COMPILES, CLASS_RANGE_ORDER_MORE_REFUSED_AND_KEPT_BY_RELAXED, CLASS_RANGE_ORDER_MORE_REFUSED_BY_BOTH_PROFILES),
            ("validator_walks/nested_class_range_order.txt", NESTED_CLASS_RANGE_ORDER_PCRE2_COMPILES, NESTED_CLASS_RANGE_ORDER_REFUSED_AND_KEPT_BY_RELAXED, NESTED_CLASS_RANGE_ORDER_REFUSED_BY_BOTH_PROFILES),
            ("validator_walks/kept_reading_under_relaxed.txt", KEPT_READING_UNDER_RELAXED_PCRE2_COMPILES, KEPT_READING_UNDER_RELAXED_REFUSED_AND_KEPT_BY_RELAXED, KEPT_READING_UNDER_RELAXED_REFUSED_BY_BOTH_PROFILES),
            ("escapes/backslash_in_a_quote.txt", BACKSLASH_IN_A_QUOTE_PCRE2_COMPILES, BACKSLASH_IN_A_QUOTE_REFUSED_AND_KEPT_BY_RELAXED, BACKSLASH_IN_A_QUOTE_REFUSED_BY_BOTH_PROFILES),
            ("escapes/quote_then_quantifier.txt", QUOTE_THEN_QUANTIFIER_PCRE2_COMPILES, QUOTE_THEN_QUANTIFIER_REFUSED_AND_KEPT_BY_RELAXED, QUOTE_THEN_QUANTIFIER_REFUSED_BY_BOTH_PROFILES),
            ("validator_walks/extended_class_blanks.txt", EXTENDED_CLASS_BLANKS_PCRE2_COMPILES, EXTENDED_CLASS_BLANKS_REFUSED_AND_KEPT_BY_RELAXED, EXTENDED_CLASS_BLANKS_REFUSED_BY_BOTH_PROFILES),
            ("validator_walks/nested_class_by_profile.txt", NESTED_CLASS_BY_PROFILE_PCRE2_COMPILES, NESTED_CLASS_BY_PROFILE_REFUSED_AND_KEPT_BY_RELAXED, NESTED_CLASS_BY_PROFILE_REFUSED_BY_BOTH_PROFILES),
            ("extended_class/depth_cases.txt", DEPTH_CASES_PCRE2_COMPILES, DEPTH_CASES_REFUSED_AND_KEPT_BY_RELAXED, DEPTH_CASES_REFUSED_BY_BOTH_PROFILES),
            ("validator_walks/text_that_is_no_pattern.txt", TEXT_THAT_IS_NO_PATTERN_PCRE2_COMPILES, TEXT_THAT_IS_NO_PATTERN_REFUSED_AND_KEPT_BY_RELAXED, TEXT_THAT_IS_NO_PATTERN_REFUSED_BY_BOTH_PROFILES),
        ];
        let mut wrong: Vec<String> = Vec::new();
        let mut patterns = 0usize;
        for (list, compiles, kept_by_relaxed, refused) in lists {
            patterns += compiles.len() + kept_by_relaxed.len() + refused.len();
            for (rows, default_wanted, relaxed_wanted) in [(compiles, true, true), (kept_by_relaxed, false, true), (refused, false, false)] {
                for pattern in rows {
                    if default_reads(pattern) != default_wanted {
                        wrong.push(format!("{list}: default profile, wanted accepted={default_wanted}: {pattern:?}"));
                    }
                    if relaxed_reads(pattern) != relaxed_wanted {
                        wrong.push(format!("{list}: relaxed, wanted accepted={relaxed_wanted}: {pattern:?}"));
                    }
                }
            }
        }
        assert_eq!(patterns, 665, "the ten lists hold 665 patterns");
        assert!(wrong.is_empty(), "{} wrong verdicts:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, eleventh slice (release 1.1.117): the patterns of the fifty unit tests
    /// that left `rust/src/regex_compile_validation.rs` with its class check and its lookbehind check, 309 distinct
    /// patterns, read by the built parser. PCRE2 10.47's verdict is its verdict under default options, and in UTF mode
    /// where the default options refuse a code point above 255 or `\N{U+…}` (errors 134 and 193). The first array is what
    /// PCRE2 compiles: read under both profiles. The second is what it refuses and `relaxed` reads as an earlier release
    /// did; the third is refused under both profiles. The fourth is what PCRE2 refuses and this release accepts under
    /// the default profile: two start options of another code-unit width, which the 8-bit library does not know (a
    /// relative call in a lookbehind to a group that does not exist left it for the second with release 1.1.119,
    /// `ENGINE-UNIVERSAL-SERVICES.135`). The fifth is what the default profile accepts and `relaxed` refuses: empty
    /// since release 1.1.118, which closed ledger `REGEX-0157`. The day a text of the fourth is refused, this test says
    /// so.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_patterns_of_the_removed_validator_checks_are_judged_by_the_grammar() {
        const REMOVED_CHECKS_PCRE2_COMPILES: &[&str] = &[
            r"[!-[]", r"[+-[]", r"[Z-[]", r"[[-a]", r"[--[]", r"[a-||b]", r"[|-||]", r"^[\Qa\E-\Qz\E]+",
            r"[\x{7f}-\x{ff}]", r"[z-\x{100}]", r"[z-\x{200}]", r"[Qz-\x{200}]", r"[\x{7a}-\x{100}]",
            r"[\x7a-\x{100}]", r"[\000-\037]", r"[\000-\017]", r"[\010-\037]", r"[\000-\047]", r"[\000-\057]",
            r"[a-\377]", r"[A-\377]", r"[4-\377]", r"[\001-\x1f]", r"[\001-\x{1f}]", r"[\001-z]", r"[a-\N{U+7A}]",
            r"[\N{U+41}-\N{U+5A}]", r"[\N{U+41}]", r"[\N{U+41}-A]", r"\Qabc\$xyz\E", r"[a\Q\E]AAA", r"[z\Qa-d]\E]",
            r"[ab\Q^$.|?*+(){}\E]+", r"^[\Eabc]", r"^[a-\Ec]", r"^[a\E\E-\Ec]", r"^[\E\Qa\E-\Qz\E]+",
            r"abc\Q(*+|\Eabc", r"[[:alpha:]]", r"[[:<:]]red[[:>:]]", r"[[:<:]]+red", r"red[[:>:]]+",
            r"(*MARK:pear)apple", r"(*:pear)apple", r"(*PRUNE)apple", r"(*CRLF)(*LIMIT_MATCH=123)abc",
            r"(*UTF8)\x{1234}", r"(?<=X(?(DEFINE)(.*))Y).", r"(?<!X(?(DEFINE)(.*))Y).",
            r"{input} must reject as an invalid (nonliteral) range, got: {}", r"[\v]", r"[\V]", r"[a\vb]",
            r"[\x0b-\x0c]", r"[\013-\014]", r"(?<=a{1,3})b", r"(?<=ab?c)d", r"(?<=a(*ACCEPT)b)c",
            r"(?<=a(*COMMIT)b)c", r"(?<=a(*FAIL)b)c", r"(?<=a(*PRUNE)b)c", r"(?<=a(*SKIP)b)c", r"(?<=a(*THEN)b)c",
            r"(?<=a(*:MARK)b)c", r"(?<=a{2})b", r"\o{65536}", r"a{1,2,3}b", r"a{65536", r"X{", r"X{A", r"X{}",
            r"X{1234", r"X{12ABC}", r"X{1,", r"X{,9", r"X{,9]", r"a{(?#XYZ),2}", r"^\ca\cA\c[;\c:", r"([[:]+)",
            r"(?[[a- z]])", "(?[[a-\tz]])", r"(?[[a -z]])", r"(?[[a - z]])", r"(?[ [a- z] + [b - d] ])",
            r"(?[ ( [a- z] ) ])", r"(?[ \w - [a- z] ])", r"(?[[ ]a]])", r"(?[[!- ]])", r"(?[[\ -a]])",
            r"(?[[\ - a]])", r"(?#[z-a])b", r"(?#[)b", r"(?#[a)b", r"(*MARK:[z-a])b", r"(*MARK:[)b",
            r"(*PRUNE:[z-a])b", r"(*THEN:[)b", r"(*SKIP:[)b", r"(*:[)b", r"(*F:[)b", r"(*ACCEPT:[)b",
            r"(*COMMIT:[z-a])b", r"(*UTF)(?#[)a", r#"(?C"[z-a]")b"#, r"(?C'[')b", r"(?C{[z-a]})b", r"(?C`[`)b",
            r"(?C^[^)b", r"(?C%[%)b", r"(?C#[#)b", r"(?C$[$)b", r#"(?C"a""[")b"#, r"(?C{a}}[})c", r"(?C'[''')c",
            r#"(?C"["")")c"#, r"(*atomic:(?#[)a)b", r#"(*sr:(?C"[")a)b"#, r"(*MARK:(?<=a*)b", r#"(?C"(?<=a*)")b"#,
            r#"(?C"(?<=a*)""")b"#, r"[(?<=a*)]b", r"(?<=a(?#*))b", r"(?<=a(?#+))b", r#"(?<=(?C"*")a)b"#,
            r"(?<=a(*MARK:*))b", r"\Q(?<=a*)\Eb", r"[](?<=a*)]b", r"[^](?<=a*)]b", r"(?<=[]*]a)b", r"(?<=a[]*])b",
            r"(?<=[^]*]a)b", r"[]()](a)(*scs:(1)b)", r"\(?[\ -a]", r"\\(?[[\ -a]])", r"(?<=a?+)b", r"(?<=a??)b",
            r"(?<=a{1,3}+)b", r"(?<=a{1,3}?)b", r"(?<=a{2}+)b", r"(?<=a?+b)c", r"(?<!a?+)b", r"(?<=a?b?+c{0,2}+)d",
            r"(?<=(?:a|b){2}+c)d", r"(?<=(a?+){2})b", r"(?<=a{ 1 , 3 }+)b", r"(?<=a{,3}+)b", r"(?<=a{,3}?)b",
            r"(?<=a{x}?)b", r"(?<=a(?=b*))c", r"(?<=a(?!b+))c", r"(?<=a(*pla:b*))c", r"(?<=a(*nla:b+))c",
            r"(?<=a(?*b*))c", r"(?<=(?(?=b*)c|d))e", r"(?<=a(?<=b{1,3}))c", r"(?<=a(?=b*)c?+)d", r"(*plb:a{1,2})b",
            r"(*plb:a{1,3})b", r"(*plb:a?+)b", r"(*nlb:a{2})b", r"(?<*a{1,3})b", r"(*plb:a(?=b*))c", r"(?<*a(?=b+))c",
            r"(?[[a- z]])(?<=a?+)b", r"", r"a", r"\[", r"\(?<=a*\)", r"[a-z]", r"(?#[z-a])", r"(*MARK:[z-a])",
            r"[(?<=a*)]", r"(a)(*scs:(1)b)", r"[(*scs:(9)a)]", r"(?<=(?=a*)b)c", r"a(b)c", r"[a]", r"(?[ [a] ])",
            r"(?#[)", r"(?<=a)", r"(?<!a)", r"(?<a>b)", r"(?=a)",
        ];

        const REMOVED_CHECKS_REFUSED_AND_KEPT_BY_RELAXED: &[&str] = &[
            r"[\N{U+5A}-\N{U+41}]", r"(?[[z - a]])", r"(?[[a - \ ]])", r"(?<=a(*plb:b*))c", r"(?[[z -a]])", r"(?[ [z - a] ])", r"(?[[z - a] + [b]])",
            r"(?[[^z - a]])", "(?[[z\t-\ta]])", r"(?[[9 - 0]])", r"(?[[# - !]])", r"(?[[a -\ ]])", r"(?[[a - \x21]])", r"(?[[\x7a - \x61]])",
            r"(?[[z - \d]])", r"(?[[\d - a]])", r"(*scs:a)", r"(?<=\bABQ(3(?+7)))", r"[]()](*scs:(1)a)", r#"(?C"(")(*scs:(1)a)"#,
            r"(?[ ( [a] ) ])(*scs:(1)a)", r"(*scs:(2)b)", r"(a)(*scan_substring:(2)b)", r"(*scs:(1)a)", r"(*scan_substring:(1)a)",
        ];

        const REMOVED_CHECKS_REFUSED_BY_BOTH_PROFILES: &[&str] = &[
            r"z{65536}", r"a{4294967296}", r"a{0,65536}", r"[\d-x]", r"[\D-x]", r"[\h-x]", r"[\H-x]", r"[\s-x]", r"[\S-x]", r"[\w-x]", r"[\W-x]",
            r"[\pL-x]", r"[\PN-x]", r"[a-\d]", r"[a-\p{Lu}]", r"[x-[:alpha:]]", r"[a-[:digit:]]", r"[a-[.-.]]", r"[!-[:alpha:]]", r"[!-[.a.]]",
            r"[!-[=a=]]", r"[a-[=a=]]", r"[\d-[z]]", r"[\d-||z]", r"[\w-[a]]", r"[a-[b]]", r"[z-[a]]", r"[a-[]", r"[~-||]", r"[}-||]",
            r"[\x{5A}-\x{41}]", r"[z-a]", r"[\x{100}-z]", r"[A-\x40]", r"[\037-\000]", r"[\x1f-\0]", r"[\377-a]", r"[\x{100}-\377]", r"[\cZ-\cA]",
            r"[\e-\a]", r"[\j\x{z}\o\gAb\g]", r"[\Q\E]AAA", r"[^\Q\E]AAA", r"[\Q\E^]AAA", r"[[:digit:]\Q\E-H]+", r"[\E]AAA", r"a(*FAIL)+b", r"[\v-x]",
            r"[\V-x]", r"[a-\v]", r"[a-\V]", r"[\v-\v]", r"[\d-\v]", r"[\v-\d]", r"^*", r"(?<=a+)b", r"(?<=a*)b", r"(?<=a{2,})b", r"(?<=ab(c+)d)ef",
            r"(?<=ab(?<=c+)d)ef", r"(?[[z- a]])", "(?[[a-\nz]])", r"(?[[a-\ z]])", r"(?[[a-\ ]])", r"[a- z]", r"(?[[a- z]])[a- z]", r"(?#a[)b[z-a]",
            r"(*COMMIT)[z-a]", r"(?C1)[z-a]", r"(?C)[z-a]", r#"(?C"x")[z-a]"#, r"(?[ [a] ])(?<=b*)c", r"(?<=a(*COMMIT)b*)c", r"(?<=[]]*)b",
            r"\(?[a-\ ]", r"[(]?[a-\ ]", r"\\(?[[a-\ ]])", r"(?<=a*+)b", r"(?<=a+?)b", r"(?<=a{1,}+)b", r"(?<=a{ 1 , })b", r"(?<=a{x}+)b",
            r"(?<=(a?+)+)b", r"(?<=a(?<=b*))c", r"(?<=a(?<!b+))c", r"(?=a(?<=b*))c", r"(?<=(?(?<=b*)c|d))e", r"(?<=(?(1)c|d*))(e)",
            r"(?<=a(?=b*)c*)d", r"(*plb:a(?<=b*))c", r"(?[ [a- z] & [z - b] ])", r"(?[[z-a]])", r"(?[[a- \ ]])", r"(?#(?<=a*))", r"(?<!a+)b",
            r"(?#(*scs:(9)a))", r"\(*scs:(9)a)", r"(?<=[z-a])", r"(*sc:(1)a)",
        ];

        const REMOVED_CHECKS_PCRE2_REFUSES_AND_THIS_RELEASE_ACCEPTS: &[&str] = &[
            r"(*UTF16)\x{1234}", r"(*UTF32)\x{1234}",
        ];

        // Empty since release 1.1.118 (`REGEX-0157`): `relaxed` refuses nothing the default profile accepts.
        const REMOVED_CHECKS_DEFAULT_ACCEPTS_AND_RELAXED_REFUSES: &[&str] = &[];

        fn default_reads(pattern: &str) -> bool {
            parse_sample("regex", pattern) == Some(true)
        }
        fn relaxed_reads(pattern: &str) -> bool {
            super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok()
        }
        let mut wrong: Vec<String> = Vec::new();
        for (rows, default_wanted, relaxed_wanted) in [
            (REMOVED_CHECKS_PCRE2_COMPILES, true, Some(true)),
            (REMOVED_CHECKS_REFUSED_AND_KEPT_BY_RELAXED, false, Some(true)),
            (REMOVED_CHECKS_REFUSED_BY_BOTH_PROFILES, false, Some(false)),
            (REMOVED_CHECKS_PCRE2_REFUSES_AND_THIS_RELEASE_ACCEPTS, true, None),
            (REMOVED_CHECKS_DEFAULT_ACCEPTS_AND_RELAXED_REFUSES, true, Some(false)),
        ] {
            for pattern in rows {
                if default_reads(pattern) != default_wanted {
                    wrong.push(format!("default profile, wanted accepted={default_wanted}: {pattern:?}"));
                }
                if let Some(wanted) = relaxed_wanted
                    && relaxed_reads(pattern) != wanted
                {
                    wrong.push(format!("relaxed, wanted accepted={wanted}: {pattern:?}"));
                }
            }
        }
        let patterns = REMOVED_CHECKS_PCRE2_COMPILES.len()
            + REMOVED_CHECKS_REFUSED_AND_KEPT_BY_RELAXED.len()
            + REMOVED_CHECKS_REFUSED_BY_BOTH_PROFILES.len()
            + REMOVED_CHECKS_PCRE2_REFUSES_AND_THIS_RELEASE_ACCEPTS.len()
            + REMOVED_CHECKS_DEFAULT_ACCEPTS_AND_RELAXED_REFUSES.len();
        assert_eq!(patterns, 309, "the removed tests hold 309 distinct patterns");
        assert!(wrong.is_empty(), "{} wrong verdicts:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// The rows of one ledger entry that a release closes or moves, each list by what it claims: PCRE2 compiles the text
    /// and both profiles read it; no reader takes it; `relaxed` alone keeps it; PCRE2 refuses it and the default profile
    /// still reads it; PCRE2 compiles it and it is still refused; two texts of one tree; a text and its tree.
    #[cfg(has_generated_regex_parser)]
    struct Rows {
        entry: &'static str,
        compiles: &'static [&'static str],
        refused: &'static [&'static str],
        refused_and_kept_by_relaxed: &'static [&'static str],
        accepted_where_pcre2_refuses: &'static [&'static str],
        refused_where_pcre2_compiles: &'static [&'static str],
        same_tree: &'static [(&'static str, &'static str)],
        tree: &'static [(&'static str, &'static str)],
    }

    /// Reads every row of `entries` under both profiles: how many rows there are, and one line for each that is not read
    /// as its list claims. The lock tests of the releases since 1.1.117 share it.
    #[cfg(has_generated_regex_parser)]
    fn wrong_rows(entries: &[Rows]) -> (usize, Vec<String>) {
        fn default_reads(pattern: &str) -> bool {
            parse_sample("regex", pattern) == Some(true)
        }
        fn relaxed_reads(pattern: &str) -> bool {
            super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok()
        }
        fn pattern_value(value: &serde_json::Value) -> Option<&serde_json::Value> {
            match value {
                serde_json::Value::Object(map) => map.get("pattern").or_else(|| map.values().find_map(pattern_value)),
                serde_json::Value::Array(items) => items.iter().find_map(pattern_value),
                _ => None,
            }
        }
        fn tree(pattern: &str, profile: Option<&str>) -> Option<serde_json::Value> {
            let ast = super::parse_sample_ast_json_with_profile("regex", pattern, profile).expect("regex registered").ok()?;
            pattern_value(&ast).cloned()
        }
        let mut wrong: Vec<String> = Vec::new();
        let mut rows = 0usize;
        for e in entries {
            let entry = e.entry;
            rows += e.compiles.len() + e.refused.len() + e.refused_and_kept_by_relaxed.len() + e.accepted_where_pcre2_refuses.len();
            rows += e.refused_where_pcre2_compiles.len() + e.same_tree.len() + e.tree.len();
            for (list, default_wanted, relaxed_wanted) in [
                (e.compiles, true, Some(true)),
                (e.refused, false, Some(false)),
                (e.refused_and_kept_by_relaxed, false, Some(true)),
                (e.accepted_where_pcre2_refuses, true, None),
                (e.refused_where_pcre2_compiles, false, Some(false)),
            ] {
                for pattern in list {
                    if default_reads(pattern) != default_wanted {
                        wrong.push(format!("{entry}: default profile, wanted accepted={default_wanted}: {pattern:?}"));
                    }
                    if let Some(wanted) = relaxed_wanted
                        && relaxed_reads(pattern) != wanted
                    {
                        wrong.push(format!("{entry}: relaxed, wanted accepted={wanted}: {pattern:?}"));
                    }
                }
            }
            for profile in [None, Some("relaxed")] {
                for (pattern, twin) in e.same_tree {
                    let (got, want) = (tree(pattern, profile), tree(twin, profile));
                    if got.is_none() || got != want {
                        wrong.push(format!("{entry}: under {profile:?} {pattern:?} returns {got:?} and {twin:?} returns {want:?}"));
                    }
                }
                for (pattern, want) in e.tree {
                    let want: serde_json::Value = serde_json::from_str(want).expect("the expectation is JSON");
                    let got = tree(pattern, profile);
                    if got.as_ref() != Some(&want) {
                        wrong.push(format!("{entry}: under {profile:?} {pattern:?} returns {got:?}"));
                    }
                }
            }
        }
        (rows, wrong)
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, eleventh slice (release 1.1.117): the rows of the fourteen ledger
    /// entries the release closes or moves (`REGEX-0137`, `-0140` to `-0142`, `-0144`, `-0145`, `-0147` to `-0150`,
    /// `-0153` to `-0156`), 446 rows transcribed from the entries' own cells, each asked of `pcre2test` 10.47 (default
    /// options, and UTF mode where the default options refuse a wide value). Per entry: what PCRE2 compiles and both
    /// profiles read; what PCRE2 refuses and both profiles refuse; what PCRE2 refuses, the default profile refuses and
    /// `relaxed` reads; what PCRE2 refuses and the default profile accepts (no row since release 1.1.121); what PCRE2 compiles and both profiles refuse (no
    /// row: `REGEX-0154` held five and the release reads them); pairs of patterns that return one tree under each profile (a pattern and
    /// the same pattern without the text PCRE2 ignores, or with its quoted run written out); and patterns with the
    /// tree they return under both profiles. Release 1.1.116 reads 151 of the rows as written here. Every wrong row
    /// is collected before the test fails.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_release_1_1_117_reads_the_rows_of_its_ledger_entries() {
        let entries = [
            Rows {
                entry: "REGEX-0137",
                compiles: &[
                    "[ - ]", "(?xx)[b- ]",
                ],
                refused: &[
                    "[z-a]", "[a-\\x20]", "[\\x21-\\x20]", "[a-\\ ]", "[!-\\ ]", "[\\ -\\t]", "[\\x21-\\ ]", "\\(?[a-\\ ]", "\\(?[!-\\ ]",
                    "a\\(?[a-\\ ]", "[a- b]",
                ],
                refused_and_kept_by_relaxed: &[
                    "[!- ]", "[~- ]", "[a- ]", "[b- ]", "[b-\t]", "[^b- ]", "[\\x62- ]", "[b-  ]", "[b- \\E]", "[b- \\Q\\E]", "[]- ]",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("(?xx)[b- ]", "(?xx)[b-]"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0140",
                compiles: &[
                    "(?x)a # (b\n c", "(?x)a # b)\n c", "(?x)a # [b\n c", "(?x)a # [z-a]\n b", "(?xx)a # [z-a]\n b", "(?x:a # [z-a]\n)b",
                    "(?x)a # plain words\n c",
                ],
                refused: &[
                    "a # [z-a]\n b", "(?x)[#]\n[z-a]", "(?x)a\\# [z-a]", "(?x)a| +", "(?x)( +)", "(?x)^ +", "+", "a|+",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?x) +", "(?x)+", "(?x) *", "(?x) ?", "(?x) {2}", "(?x) # c\n+", "(?x)(?#c) +",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("(?x)a +", "(?x)a+"), ("(?x)a + ?", "(?x)a+?"), ("(?x)a (?#c) +", "(?x)a+"), ("(?x)a b", "(?x)ab"),
                    ("(?x)a # plain words\n c", "(?x)ac"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0141",
                compiles: &[
                    "(?xx)[a- z]", "(?xx)[a-\tz]", "(?xx)[a\\ b]", "(?xx)[ ]]", "(?xx)[ a]",
                ],
                refused: &[
                    "[a- z]", "(?x)[a- z]", "(?xx)[z- a]", "(?xx)[ ]", "(?xx)[^ ]", "(?xx)[\t ]+", "(?xx)[^\t ]+", "(?xx)[z - a]",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("(?xx)[a b]", "(?xx)[ab]"), ("(?xx)[a -z]", "(?xx)[a-z]"), ("(?xx)[a- z]", "(?xx)[a-z]"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0142",
                compiles: &[
                    "(?<=(?+1)a)(b)", "(?<=\\g<+1>a)(b)", "(?<=\\g'+1'a)(b)", "(?<=(?=.)*a)b", "(?<=(?=.)+a)b", "(?<=(?!.)*a)b", "(?<=(?=.){2,}a)b",
                    "(?<=(?=.)*+a)b", "(?<=(?=.)*?a)b", "(?<=(*pla:.)*a)b", "(?<=(?*.)*a)b", "(?<=a(?=.)?)b", "(?<=(?=.){2}a)b", "(?<=a{,})b",
                    "(?<=a{x,})b", "(?<=a{ , })b", "(?<=a{,}?)b", "(?<=a{x,}{2})b", "(?<=[a]{,})b", "(?<=(a){,})b", "(?<!a{,})b", "(?<=a{})b",
                    "(?<=a{1,2,})b", "(?<=a{,2})b", "(?<=(*scs:(1)a*))(b)", "(?<=(*scan_substring:(1)a+))(b)", "(?<!(*scs:(1)a*))(b)",
                    "(?<=(*scs:(1)a)*b)(c)", "(?<=(*scs:(1)a){2,}b)(c)", "(?<=(*scs:(1)a))(b)", "(?<=a?+)b", "(?<=a{1,3}+)b", "(?<=a{2}+)b",
                    "(?<!a?+)b", "(?<=a(?=b*))c", "(?<=a(?!b+))c", "(?<=a(*pla:b*))c", "(?<=a(?*b*))c", "(?<=(?(?=b*)c|d))e", "(?<=a??)b",
                    "(?<=a{1,3}?)b",
                ],
                refused: &[
                    "(?<=(?<=a)*b)c", "(?<=(?(DEFINE)a)*b)c", "(?<=(?=a)b*)c", "(?<=a{,}+)b", "(?<=a{,}*)b", "(?<=(*scs:(1)a)b*)(c)",
                    "(?<=(*scs:(1)(?<=a*)))(b)", "(?<=a*+)b", "(?<=a+?)b", "(?<=a{1,}+)b", "(?<=a(?<=b*))c",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?<=(?+2)a)(b)", "(?<=\\bABQ(3(?+7)))", "(?<=(?+1)a)(b*)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0144",
                compiles: &[
                    "a(*ACCEPT)+", "(?=a)+",
                ],
                refused: &[
                    "(?#c)+", "(?#)?+", "a|(?#c)+", "^+", "\\b+", "$+", "\\A+", "\\K+", "\\G+", "(*FAIL)+",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?i)+", "a(?i)+", "(?C1)+", "a(?C1)+",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("a(?#c)+", "a+"), ("a(?#c){2}", "a{2}"), ("a+(?#c)?", "a+?"), ("(a)(?#c)*", "(a)*"), ("a(?#c)(?#d)+", "a+"), ("a(?#c)++", "a++"),
                    ("L(?#(|++<!(2)?", "L?"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0145",
                compiles: &[
                    "\\Qab\\E+", "ab\\E+", "\\Qab\\E\\Qcd\\E+", "\\Qab\\E\\Q\\E\\Qcd\\E+",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("\\Qab\\E\\E+", "\\Qab\\E+"), ("\\Qab\\E\\Q\\E+", "\\Qab\\E+"), ("\\Qab\\E\\E{2}", "\\Qab\\E{2}"),
                    ("\\Qab\\E\\E+?", "\\Qab\\E+?"), ("\\Qab\\E\\E*+", "\\Qab\\E*+"), ("\\Qab\\E\\E\\E?", "\\Qab\\E?"),
                    ("(\\Qab\\E\\E+)", "(\\Qab\\E+)"), ("\\Qa\\E\\E+", "\\Qa\\E+"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0147",
                compiles: &[
                    "[\\Qza\\E-b]", "[\\Qza\\E\\E-\\Q\\Eb]", "[\\Qa \\E-!]", "[\\Qab\\E-c-a]", "[\\Qab\\E-c-A]", "[\\Qab\\E-z-a]", "[\\Qab\\E-c--]",
                    "[\\Qab\\E-c-\\d]", "[x\\Qab\\E-c-a]", "(?[[\\Qab\\E-c-a]])", "[\\Qab\\E-c-z]", "[\\Qa\\Eb-c-a]", "[\\Qb\\E-z]",
                    "[\\Qa\\E-\\Qz\\E]", "[\\Qab\\E]", "[\\Qab\\E-]",
                ],
                refused: &[
                    "[\\Qzb\\E-a]",
                ],
                refused_and_kept_by_relaxed: &[
                    "[\\Qaz\\E-b]", "[\\Qab\\E-a]", "[^\\Qaz\\E-b]", "[\\Qaz\\E\\E-b]", "[\\Qaz\\E-\\x62]", "[x\\Qaz\\E-c]", "[\\Qab\\E\\Qcz\\E-e]",
                    "[]-\\Qaz\\E-c]", "[a-\\Qyz\\E-b]", "[\\Qab\\E-\\Qcz\\E-\\Qef\\E]", "[\\Qab\\E-\\Qcd\\E-a]",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("[\\Qab\\E-z]", "[\\Qa\\E\\Qb\\E-z]"), ("[a-\\Qyz\\E]", "[a-\\Qy\\E\\Qz\\E]"),
                    ("[\\Qab\\E-\\Qyz\\E]", "[\\Qa\\E\\Qb\\E-\\Qy\\E\\Qz\\E]"), ("[^\\Qab\\E-z]", "[^\\Qa\\E\\Qb\\E-z]"),
                    ("[\\Qab\\E\\E-z]", "[\\Qa\\E\\Qb\\E-z]"), ("[a-\\Qyz\\E-~]", "[a-\\Qy\\E\\Qz\\E-~]"),
                    ("[\\Qab\\E-\\Qcd\\E-\\Qef\\E]", "[\\Qa\\E\\Qb\\E-\\Qc\\E\\Qd\\E-\\Qe\\E\\Qf\\E]"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0148",
                compiles: &[
                    "a+?", "a\\E+", "a+\\E",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("a+\\E?", "a+?"), (".*\\Q\\E?", ".*?"), ("a+\\Q\\E+", "a++"), ("a*\\E+", "a*+"), ("a{2}\\E?", "a{2}?"), ("a+\\E\\E?", "a+?"),
                    ("a?\\E?", "a??"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0149",
                compiles: &[
                    "[\\E]-a]", "[\\Q\\E]-a]", "[]\\E-a]", "[]-\\Qa\\E]", "[]-\\Qab\\E]", "[]-]", "[]a-c]", "[]-\\E]", "[\\]-a]", "[]-a-A]",
                    "[^]-a-A]", "[\\Q\\E]-a-A]", "[]-z-a]", "[]-a--]", "[]-a-\\d]", "[]-a-[:alpha:]]", "(?[[]-a-A]])", "(?[[^]-a-A]])", "[]-a-z]",
                    "[]-a-]", "[\\]-a-A]", "[]a]",
                ],
                refused: &[
                    "[]-A]", "[]--]", "[]-\\d]", "[]-[:alpha:]]",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("[]-a]", "[\\]-a]"), ("[^]-a]", "[^\\]-a]"), ("[]-a-z]", "[\\]-a-z]"), ("[]-\\]]", "[\\]-\\]]"), ("[]-\\x61]", "[\\]-\\x61]"),
                ],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0150",
                compiles: &[
                    "a\u{0}b", "a\u{1}b", "a\u{2}b", "a\u{3}b", "a\u{4}b", "a\u{5}b", "a\u{6}b", "a\u{7}b", "a\u{8}b", "a\u{e}b", "a\u{f}b",
                    "a\u{10}b", "a\u{11}b", "a\u{12}b", "a\u{13}b", "a\u{14}b", "a\u{15}b", "a\u{16}b", "a\u{17}b", "a\u{18}b", "a\u{19}b",
                    "a\u{1a}b", "a\u{1b}b", "a\u{1c}b", "a\u{1d}b", "a\u{1e}b", "a\u{1f}b", "a\u{7f}b", "[a\u{0}b]", "[a\u{1}b]", "[a\u{2}b]",
                    "[a\u{3}b]", "[a\u{4}b]", "[a\u{5}b]", "[a\u{6}b]", "[a\u{7}b]", "[a\u{8}b]", "[a\u{e}b]", "[a\u{f}b]", "[a\u{10}b]",
                    "[a\u{11}b]", "[a\u{12}b]", "[a\u{13}b]", "[a\u{14}b]", "[a\u{15}b]", "[a\u{16}b]", "[a\u{17}b]", "[a\u{18}b]", "[a\u{19}b]",
                    "[a\u{1a}b]", "[a\u{1b}b]", "[a\u{1c}b]", "[a\u{1d}b]", "[a\u{1e}b]", "[a\u{1f}b]", "[a\u{7f}b]", "\\Qa\u{0}b\\E",
                    "\\Qa\u{1}b\\E", "\\Qa\u{2}b\\E", "\\Qa\u{3}b\\E", "\\Qa\u{4}b\\E", "\\Qa\u{5}b\\E", "\\Qa\u{6}b\\E", "\\Qa\u{7}b\\E",
                    "\\Qa\u{8}b\\E", "\\Qa\u{e}b\\E", "\\Qa\u{f}b\\E", "\\Qa\u{10}b\\E", "\\Qa\u{11}b\\E", "\\Qa\u{12}b\\E", "\\Qa\u{13}b\\E",
                    "\\Qa\u{14}b\\E", "\\Qa\u{15}b\\E", "\\Qa\u{16}b\\E", "\\Qa\u{17}b\\E", "\\Qa\u{18}b\\E", "\\Qa\u{19}b\\E", "\\Qa\u{1a}b\\E",
                    "\\Qa\u{1b}b\\E", "\\Qa\u{1c}b\\E", "\\Qa\u{1d}b\\E", "\\Qa\u{1e}b\\E", "\\Qa\u{1f}b\\E", "\\Qa\u{7f}b\\E", "\u{1}", "a\u{1}*",
                    "a\u{1}{2}", "[\u{1}-\u{5}]", "[\\Q\u{1}\\E]", "\\\u{1}", "[\\\u{1}]", "(?<n>\u{1})", "(?#\u{1})a", "(*MARK:\u{1})a",
                    "(?C'\u{1}')a", "a\tb", "a\nb", "a\u{b}b", "a\u{c}b", "a\rb", "a b",
                ],
                refused: &[
                    "(?<\u{1}>a)", "[\u{5}-\u{1}]", "(?[\u{1}])",
                ],
                refused_and_kept_by_relaxed: &[
                    "\\c\u{1}",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0153",
                compiles: &[
                    "(?x)(?<=a #*\n)b", "(?x)(?<=a # b+\n)c", "(?x)(?<=a{2,3}#+\n)b", "(?x:(?<=a #*\n))b", "(?<=(?x)a #*\n)b", "(?<=(?x:a #*\n))b",
                    "(?x)(?<= a # {2,}\n )b", "(?x)(?<=a\\ #*\n)b", "(?x)(?<=a) # (?<=a*)\nb", "(?x)(?<= a ? + )b", "(?x)(?<= a ? #c\n + )b",
                    "(?x)(?<= a {2} #c\n + )b", "(?x)(?<=a) #*\nb", "(?x)(?<=a ?? )b", "(?xx)(?<=[a #*\n])b",
                ],
                refused: &[
                    "(?x)(?<= a \\# * )b", "(?x)(?<=a#\n*)b", "(?x)(?<=(?-x)a #*)b", "(?x)(?<=a\\ *)b",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?x) # (x) \n (b)(*scs:(2)a)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0154",
                compiles: &[
                    "(?<=(?(DEFINE)(?<=a*))b)c", "(?<=(?(DEFINE)(?<n>(?<=a*)))b)c(?&n)", "(?<=(?(DEFINE)(?=(?<=a*)))b)c",
                    "(?<=(?(DEFINE)(?(DEFINE)(?<=a*)))b)c", "(?<!(?(DEFINE)(?<!a+))b)c", "(?<=(?(DEFINE)(?<=a))b)c", "(?<!(?(DEFINE)(?<=a*))b)c",
                    "(?<=a(?(DEFINE)(?<=b+)))x", "(?<=(?:(?(DEFINE)(?<=a*)))b)c", "(?<=(?<=(?(DEFINE)(?<=a*))b)c)d", "(?=(?<=(?(DEFINE)(?<=a*))b))c",
                    "(?(DEFINE)(?<=(?(DEFINE)(?<=a*))b))c", "(?<=(?(DEFINE)(?<=a{2,}))b)c", "(?<=(?(DEFINE)(?<=a+))b)c+",
                    "(?<=(?(DEFINE)(?<=a*))(?(DEFINE)(?<!b+))c)d", "(?(?<=x(?(DEFINE)(?<=a*)))b|d)", "(?<=x|(?(DEFINE)(?<=a*))y)c",
                    "(?x)(?<=(?(DEFINE) (?<= a * ) ) b)c",
                ],
                refused: &[
                    "(?(DEFINE)(?<=a*))b", "(?=(?(DEFINE)(?<=a*))b)c", "(?<=(?=(?(DEFINE)(?<=a*)))b)c", "(?<=(?!(?(DEFINE)(?<=a*)))b)c",
                    "(?<=(?(DEFINE)x)(?<=a*)b)c", "(?<=(?(DEFINE)(?<=a*))b)(?<=c*)d", "(?<=(?(DEFINE)(?<=a+))b+)c", "(?(?<=x)(?(DEFINE)(?<=a*))b|d)",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0155",
                compiles: &[
                    "\\Q\\\\E", "\\Qa\\\\E", "\\Q\\\\\\E", "\\Q\\\\\\\\E", "\\Qa\\\\b\\E", "\\Q\\\\a\\E", "\\Q\\\\Eb", "a\\Q\\\\Eb|c", "\\Q\\\\E+",
                    "\\Q\\\\E+\\Qx\\E", "\\Q\\\\", "\\Qa\\\\", "\\Q\\", "\\Qa\\", "[\\Q\\\\E]", "[\\Qa\\\\E]", "[\\Q\\\\Ea]", "[\\Q\\\\\\\\E]",
                    "[\\Qa\\\\b\\E]", "[\\Q\\\\\\E]", "[\\Q\\\\a\\E]", "[\\Q\\\\E-a]", "[a\\Q\\\\E]", "[\\Q\\b\\E-c]", "[A-\\Q\\b\\E]",
                    "[\\Q\\a\\E-b]", "\\Q\\$\\E", "\\Qa\\b\\E", "\\Qa\\Eb\\E", "[\\Q\\$\\E]", "[\\Qa\\b\\E]", "\\Qa\\b\\E+", "\\Q\\$\\E+",
                ],
                refused: &[
                    "[b-\\Q\\a\\E]",
                ],
                refused_and_kept_by_relaxed: &[
                    "[\\Q\\b\\E-a]",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("\\Q\\\\E", "\\Q\\"), ("\\Qa\\\\E", "\\Qa\\"), ("[\\Q\\b\\E-c]", "[\\Q\\\\E\\Qb\\E-c]"),
                    ("[A-\\Q\\b\\E]", "[A-\\Q\\\\E\\Qb\\E]"),
                ],
                tree: &[
                    ("\\Qa\\b\\E+", "[[[{\"atom\":\"a\",\"quantifier\":[],\"type\":\"piece\"},{\"atom\":\"\\\\\",\"quantifier\":[],\"type\":\"piece\"},{\"atom\":\"b\",\"quantifier\":{\"greediness\":[],\"max\":null,\"min\":1,\"type\":\"quantifier\"},\"type\":\"piece\"}]],[]]"),
                    ("\\Q\\\\E+", "[[[{\"atom\":\"\\\\\",\"quantifier\":{\"greediness\":[],\"max\":null,\"min\":1,\"type\":\"quantifier\"},\"type\":\"piece\"}]],[]]"),
                ],
            },
            Rows {
                entry: "REGEX-0156",
                compiles: &[
                    "(?[[a-c-A]])", "(?[[a-c-a]])", "(?[[a-c - A]])", "(?[[a-\\x63-A]])", "(?[[^a-c-A]])", "(?[[a-c--e]])", "(?[[0-9-/]])",
                    "(?[[a-c-A] + [b]])", "(?[ [a-c-A] & [b-d-B] ])", "(?[ ( [a-c-A] ) ])", "(?xx)(?[[a-c-A]])", "(?[[a-c-\\d]])",
                    "(?[[a-c-[:alpha:]]])", "(?[[\\Qa\\E-c-A]])", "(?[[a-c-z]])", "(?[[a-c-d]])", "(?[[a-c-]])", "(?[[a-c]-[b]])",
                    "(?[[a-\\Qc\\E-A]])", "[a-c-A]",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
        ];
        let (rows, wrong) = wrong_rows(&entries);
        assert_eq!(entries.len(), 14, "fourteen ledger entries");
        assert_eq!(rows, 446, "the entries hold 446 rows");
        assert!(wrong.is_empty(), "{} wrong rows:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, fourteenth slice (release 1.1.118): the rows of the six ledger entries
    /// the release closes or moves, 787 texts. `REGEX-0157`: `relaxed` reads a pattern its own reading refuses as the
    /// default profile does. `REGEX-0158`: the value of `\c` before a character that is no letter. `REGEX-0143`: the seven
    /// other spellings of a lookbehind are judged for their length. `REGEX-0129` and `REGEX-0162`: the value of `\x{…}`
    /// and `\o{…}`. `REGEX-0163`: a reference by number to a group that does not exist (PCRE2's error 115). PCRE2
    /// compiles a text when one of eight readings does (8, 16 and 32 bits, each with and without UTF, read on
    /// 2026-12-15). The lists are those of the test above. Accepted until release 1.1.121: `\X` and
    /// a call of a group without a bound in a lookbehind (`REGEX-0143`), and the recursion test `(?(R1)…)` of a group that
    /// does not exist (`REGEX-0163`).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_release_1_1_118_reads_the_rows_of_its_ledger_entries() {
        let entries = [
            Rows {
                entry: "REGEX-0157",
                compiles: &[
                    "[\\N{U+41}-A]", "[\\N{U+41}-B]", "[\\N{U+41}-Z]", "[\\N{U+41}-a]", "[\\N{U+61}-z]", "[\\N{U+30}-9]", "[\\N{U+41}-{]",
                    "[\\N{U+41}-|]", "[x\\N{U+41}-Z]", "[\\N{U+41}-Zx]", "[^\\N{U+41}-Z]", "[\\N{U+41}-\\x5A]", "[\\N{U+41}-\\x{5A}]",
                    "[\\N{ U+41 }-Z]", "[\\N{U+41}-~]", "[\\N{U+41}-}]", "[\\N{U+41}-\\N{U+5A}]", "[A-\\N{U+41}]", "[\\N{U+41}Z]",
                    "(?[[\\N{U+41}-Z]])", "[\\c_-\\x1f]", "[\\c_-A]", "[\\c_-^]", "[a\\c_-A]", "[\\c_]", "[\\c_-_]", "[\\c_-a]", "[\\x00-\\c_]",
                    "(?[[\\c_-A]])",
                ],
                refused: &[
                    "[\\N{U+7E}-A]", "[\\N{U+41}-@]", "[\\N{U+41}-A][\\N{U+7F}-~]",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0158",
                compiles: &[
                    "[a-\\c?]", "[\\x20-\\c?]", "[\\x7f-\\c?]", "[ -\\c0]", "[\\x21-\\c~]", "[\\x21-\\c;]", "[\\x3b-\\c{]", "[\\x20-\\c`]",
                    "[\\cA-\\x01]", "[\\ca-\\x01]", "[\\c[-\\x1b]", "[\\x1b-\\c[]", "[\\c@-\\x00]", "[\\x00-\\c@]", "[\\c?-\\x7f]", "[\\c{-\\x3b]",
                    "[\\c`-\\x20]", "[z-\\c;]", "[\\cA-\\cZ]", "[\\c;-\\c?]", "[]-\\c?]", "[\\Qa\\E-\\c?]", "(?[[a-\\c?]])", "[a-z\\c;]", "[\\c;]",
                    "\\c;", "[\\cA-Z]", "[\\x01-\\cB]", "[\\x1f-\\c_]", "[\\c{-\\c0]",
                ],
                refused: &[
                    "[\\x7e-\\c0]", "[\\cZ-\\cA]", "[\\cB-\\x01]", "[\\c_-\\x1e]", "(?[[\\x7e-\\c0]])", "[\\cZ-\\x01]", "[\\c[-\\x01]", "[b-a]",
                    "[\\x7f-\\x01]", "(?[[b-a]])",
                ],
                refused_and_kept_by_relaxed: &[
                    "[\\c?-\\x20]", "[\\c0-\\x20]", "[\\c~-\\x20]", "[\\c;-z]", "[\\c;-\\x20]", "[\\c{-\\x1b]", "[\\c?-\\c;]", "[\\c?-\\Qa\\E]",
                    "[^\\c;-z]", "[x\\c;-zy]", "(?[[\\c;-z]])", "(?[[\\c?-\\x20]])", "(?[ [\\c{-\\x1b] + [a] ])", "(?x)[\\c;-z]", "(?xx)[\\c; - z]",
                    "[\\c;-z]+a", "[\\c?-\\x01]", "[^\\c?-\\x01]", "[ab\\c?-\\x01]", "[\\c;-\\x1a]", "[\\c0-\\c{]", "(?[[\\c?-\\x01]])",
                    "(?[ [\\c?-\\x01] ])", "(?[ [ \\c? - \\x01 ] ])", "(?[[a\\c?-\\x01]])", "(?[ [a\\c?-\\x01] + [b] ])",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0143",
                compiles: &[
                    "(*plb:a{1,3})b", "(*plb:a?+)b", "(?<*a{1,3})b", "(*plb:a)b", "(*nlb:ab|c)d", "(*naplb:a|bc)d", "(?<*a|bc)d", "(*plb:)b",
                    "(*plb:a{,3})b", "(?<=(*plb:a)b)c", "(*plb:(?<=a)b)c", "(*plb:(?=a*)b)c", "(*plb:(?!a+)b)c", "(*plb:(*pla:a*)b)c",
                    "(*plb:(?*a*)b)c", "(*plb:(?(DEFINE)(?<=a*))b)c", "(*plb:(?(DEFINE)(a*))b)c", "(?<*(?(DEFINE)(?<=a*))b)c",
                    "(*plb:(*scs:(1)a*)b)(c)", "(?<*(*scs:(1)a*)b)(c)", "(?(*plb:a)b)", "(?(*plb:a{1,3})b)", "(*plb:(?(*pla:a*)b)c)d",
                    "(*plb:(?(?=a*)b)c)d", "(*plb:\\R)b", "(*plb:(?1)a)(b)", "(*plb:a)*b", "(*plb:a)+b", "(?<*a)+b", "(?<=\\R)b", "(?<=(?1)a)(b)",
                    "(?<=\\C)b", "(?<=\\N)b", "(?<=.)b", "(?<=\\p{L})b", "(*nlb:(?(DEFINE)(?<=a*))b)c", "(*naplb:(?(DEFINE)(?<!a+))b)c",
                    "(*plb:(?(DEFINE)(?<=a))b)c",
                ],
                refused: &[
                    "(*plb:(?<=a*)b)c", "(?(?<=a*)b)", "(?(?<!a+)b|c)", "(?<=(?(*plb:a*)b)c)d", "(*naplb:(?<=b*)a)c", "(?<=\\h+)b", "(?(*naplb:a)b)",
                    "(?(*naplb:a*)b)", "(?(?<*a*)b)", "(?(?<*a)b)",
                ],
                refused_and_kept_by_relaxed: &[
                    "(*plb:a*)b", "(*nlb:a+)b", "(*positive_lookbehind:a*)b", "(*negative_lookbehind:a{2,})b", "(*naplb:a*)b",
                    "(*non_atomic_positive_lookbehind:a+)b", "(?<*a*)b", "(*plb:a{2,})b", "(*plb:(a)*)b", "(*plb:(?:a|b)+)c", "(*plb:a*?)b",
                    "(*plb:a*+)b", "(?<*a+)b", "(?<*a{2,})b", "(?<*(a)*)b", "(?<=(*plb:a*)b)c", "(*pla:(*plb:a*)b)c", "(?=(*plb:a*)b)c",
                    "(?=(?<*a*)b)c", "(?(DEFINE)(*plb:a*))b", "(?(DEFINE)(?<*a*))b", "(?(*plb:a*)b)", "(?(*nlb:a+)b|c)",
                    "(?(*positive_lookbehind:a*)b)", "(?(*negative_lookbehind:a{2,})b|c)", "(*plb:a\\K*)b", "(*plb:(?i)a*)b", "(*plb:a(?#c)*)b",
                    "(*plb:a|b*)c", "(?<*(?<*a*)b)c", "(*plb:\\h+)b", "(*plb:\\X)b", "(*nlb:(?1)a)(b*)", "(?<=\\X)b", "(?<!\\X)b", "(?<=(?1)a)(b*)",
                    "(?<!(?1)a)(b*)", "(?<=(?&n)a)(?<n>b*)", "(*plb:(?&n)a)(?<n>b+)", "(?<*(?1)a)(b*)", "(?<*\\X)b", "(?<=a(?R)?)b",
                    "(?<=(?1))(a|b*)", "(?(?<=\\X)b)", "(?(*plb:\\X)b)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0129",
                compiles: &[],
                refused: &[
                    "[a-\\x{100000000}]",
                ],
                refused_and_kept_by_relaxed: &[
                    "\\x{100000000}", "\\o{40000000000}", "\\x{0100000000}", "\\x{fffffffff}", "\\o{040000000000}", "\\o{77777777777}",
                    "\\x{ 100000000 }", "[\\x{100000000}]", "[\\o{40000000000}]", "(?[[\\x{100000000}]])",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0162",
                compiles: &[
                    "(*UTF)\\x{10ffff}", "(*UTF)\\x{d7ff}", "(*UTF)\\x{e000}", "(*UTF)\\o{4177777}", "(*UTF)[\\x{d7ff}-\\x{e000}]", "\\x{110000}",
                    "\\x{d800}", "\\o{154000}", "[\\x{d800}]", "(*UCP)\\x{110000}", "(*UCP)\\x{d800}", "(*LF)\\x{d800}", "(*UTF8)a", "(*UTF16)a",
                    "(*UTF32)a", "(*UTF)\\Q\\x{d800}\\E", "(*UTF)(?#\\x{d800})a", "(*UTF)\\o{153777}", "(*UTF)\\o{160000}", "(*UTF)\\o{0004177777}",
                    "(*UTF)\\x{0000041}", "(*UTF)\\x{0010ffff}", "(*UTF)\\x{ 41 }", "(*UTF)\\x{D7FF}\\x{E000}", "\\x{ffffffff}", "\\o{37777777777}",
                    "\\x{dfff}", "[\\x{d800}-\\x{dfff}]", "(*UTF8)\\x{41}", "(*UTF)\\x41\\x{41}\\o{101}\\101", "\\x{41}", "\\o{101}",
                    "[\\x{41}-\\x{5a}]", "[\\o{101}-\\o{132}]", "(*UTF)[\\x{41}-\\x{5a}]", "(*UTF)[\\o{101}-\\o{132}]", "(*UTF)(?[[\\x{41}]])",
                    "\\x{000000000041}", "\\x{0ffffffff}", "\\x{00000000ffffffff}", "\\x{80000000}", "\\x{7fffffff}", "\\o{000000000000101}",
                    "\\o{037777777777}", "\\o{0000037777777777}", "\\o{20000000000}", "\\o{17777777777}", "(*UTF)\\x{000000000041}",
                    "(*UTF)\\o{000000000000101}", "[\\x{0ffffffff}]", "[\\o{037777777777}]", "[a-\\x{ffffffff}]", "(?[[\\x{ffffffff}]])",
                    "\\x{ ffffffff }", "\\x1", "\\x12", "\\x123", "\\0", "\\01", "\\012", "\\0123", "(a)\\1", "\\101", "\\777", "\\400", "[\\x{41}]",
                    "[\\x41]", "[\\o{101}]", "[\\101]", "[\\x{41}-\\x{5A}]", "[\\x41-\\x5A]", "[\\101-\\132]", "\\x{41}+", "\\x{41}{2}", "\\o{101}?",
                    "\\x41*", "(?x)\\x{ 41 } a", "\\x{41 }", "\\o{ 101 }", "\\N{U+41}", "A", "(?[[\\x{41}]])", "(?[[\\o{101}]])", "(?[[\\x41]])",
                    "(?[[\\x{41}-\\x{5a}]])", "\\Q\\x{41}\\E", "\\\\x{41}", "\\\\o{101}", "(*UTF)", "(*CRLF)(*UTF)a",
                ],
                refused: &[
                    "(*UTF)[\\x{5a}-\\x{41}]", "(*UTF)\\x{}", "\\x{}", "(*UTF)\\o{}", "(*UTF)\\x{g}", "(*UTF)\\o{8}", "(*UTF)\\x{d800", "\\x{",
                    "\\x{ }", "\\x{g}", "\\x{1g}", "\\x{1", "\\o{", "\\o{}", "\\o{8}", "\\o{1", "\\o{18}", "[\\x{}]", "[a-\\x{41}]",
                    "[\\x{5A}-\\x{41}]", "(?x)\\x{4 1}", "\\x{\\t41}", "\\x{ 41", "(*UTF", "a(*UTF)\\x{d800}", "(?:(*UTF))\\x{d800}",
                ],
                refused_and_kept_by_relaxed: &[
                    "(*UTF)\\x{110000}", "(*UTF)\\x{ffffffff}", "(*UTF)\\o{4200000}", "(*UTF)\\o{37777777777}", "(*UTF)\\x{d800}", "(*UTF)\\x{dfff}",
                    "(*UTF)\\x{DBFF}", "(*UTF)\\o{154000}", "(*UTF)\\o{157777}", "(*UTF)[\\x{110000}]", "(*UTF)[\\x{d800}]", "(*UTF)[a-\\x{110000}]",
                    "(*UTF)[\\x{d7ff}-\\x{d800}]", "(*UTF)[\\o{154000}]", "(*UTF)(?[[\\x{d800}]])", "(*UTF)(*UCP)\\x{d800}", "(*LF)(*UTF)\\x{110000}",
                    "(*UTF)(?i)\\x{d800}", "(*UTF)a|\\x{110000}", "(*UTF)(?<=\\x{d800})a", "(*UTF8)\\x{d800}", "(*UTF16)\\x{d800}",
                    "(*UTF32)\\x{d800}", "(*UTF8)\\x{110000}", "(*UTF16)\\x{110000}", "(*UTF32)\\x{110000}", "(*UTF)\\x{d800}{0}",
                    "(*UTF)(?(DEFINE)\\x{d800})a", "(*UTF)[^\\x{d800}]", "(*UTF)\\N{U+d800}", "(*UTF)\\o{000154000}", "(*UTF)\\o{5000000}",
                    "(*UTF)\\o{10000000}", "(*UTF)\\x{00d800}", "(*UTF)\\x{00110000}", "(*UTF)\\x{ d800 }", "(*UTF)\\x{dc00}",
                    "(*UTF)[a-\\o{154000}]", "(*UTF)a|\\x{d800}", "(*UTF)(?:\\x{d800})", "(*UTF)(?<=\\x{d800})", "(*UCP)(*UTF)\\o{154000}",
                    "(*UTF)(?[[\\o{154000}]])", "(*UTF)\\N{U+41}\\x{d800}", "\\x", "\\xg", "\\o", "\\o8", "\\o1", "\\1", "[\\x]", "[\\o]",
                    "\\N{U+d800}", "\\u{41}", "(*UTFx)a", "(*UTF)(*UTF)\\x{d800}",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0163",
                compiles: &[
                    "(?=(a))\\1", "(?!(a))\\1", "(?<=(a))\\1", "(?<!(a))\\1", "(?>(a))\\1", "(?:(a))\\1", "(?i:(a))\\1", "(?|(a)|(b))\\1",
                    "(?(DEFINE)(a))\\1", "(?(DEFINE)(a))(?1)", "(?(?=a)(b)|c)\\1", "(?(1)a|b)(c)", "(?<n>a)\\1", "(?'n'a)\\1", "(?P<n>a)\\1",
                    "(?P<n>a)(?1)", "(?n)(?<x>a)\\1", "(?n)(a)(?<x>b)\\1", "(*pla:(a))\\1", "(*atomic:(a))\\1", "(*sr:(a))\\1", "(*asr:(a))\\1",
                    "(*scs:(1)(a))", "(*scs:(1)a)(b)", "(a){0}\\1", "(a)?\\1", "(\\1)", "(a\\1)", "(?:\\1(a))", "\\1(?:(a))", "(a)|\\1", "\\1|(a)",
                    "(?x) ( a ) \\1", "(a)[\\1]", "[\\1]", "(a)\\01", "(a)(b)\\2\\1", "((a))\\2", "(a)(b)(?2)(?1)", "(?1)(a)", "(a)(?-1)", "((?-1))",
                    "(a(?-1))", "(a)(?(1)b|c)", "(a)(?(-1)b)", "((?(-1)a))", "(a)\\g1", "(a)\\g{1}", "(a)\\g<1>", "(a)\\g'1'", "(a)\\g{-1}",
                    "(a)\\g-1", "(a)(?C1)\\1", "(?<n>a)\\k<n>\\1", "(?J)(?<n>a)(?<n>b)\\2", "(a)(b)(c)(d)(e)(f)(g)(h)(i)\\9",
                    "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10", "(a)(b)(c)(d)(e)(f)(g)(h)(i)\\10", "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\g{10}", "(a)(?1)\\1",
                    "(a)(?R)\\1", "(?<a>x)(?&a)\\1", "(a)(*ACCEPT)\\1", "(a)|(b)\\2", "(?:(a)|(b))\\2", "(?=(a))(?!(b))\\2", "(a)\\1{2}",
                    "(a)(?<=\\1)", "(?<R1x>b)(?(R1x)a)", "(?<DEFINE>b)(?(DEFINE)a)", "(?(DEFINE)a)", "(?<R1>b)(?(R1)a)", "(?<R>b)(?(R)a)", "(?(R)a)",
                    "(?<VERSION>b)(?(VERSION)a)", "(?(VERSION>=10.4)a)", "(?<Rx>b)(?(R&Rx)a)", "(?<n>b)(?(R&n)a)", "(?<n1>b)(?(n1)a)",
                    "(?<_n>b)(?(_n)a)", "(?<n>b)(?('n')a|c)", "(?<n>b)(?(<n>)a|c)", "(?<n>b)(?(n)a|c)(?(n)d)", "(?(n)a)(?<n>b)", "(a)\\g1x",
                    "(a)\\g{1}x", "(?<n>a)\\g{n}", "(?<n>a)\\g<n>", "[\\g]", "[a\\g]", "(a)\\g{+1}(b)", "(a)\\g+1(b)", "(a)\\g{ +1 }(b)",
                    "(a)\\g{1 }", "\\Qa\\g\\E", "(?x) \\g{1} (a)", "(?|(a))\\1", "(a|(b))\\2", "(?(?=a)(a)|b)\\1", "(*nlb:(a))\\1", "(?<n>(a))\\2",
                    "(a)*\\1", "(a){2}\\1", "(a)(?1)", "[(](a)\\1", "\\((a)\\1", "\\Q(\\E(a)\\1", "(?C1)(a)\\1", "(a)(?C\"x\")\\1",
                    "(?x) (?# c ) ( a ) \\1", "(a)(?i)\\1", "(?i)(a)\\1", "(*UTF)(a)\\1", "(*NO_START_OPT)(a)\\1", "(a)\\K\\1", "^(a)$\\1",
                    "(?s)(.)\\1", "(?<a>x)(?<b>y)\\2", "(?<n>a)(?(n)b)", "(a)(*scs:(1)b)", "(?n)(?<n>a)\\1", "\\1(a)", "(a)\\2(b)", "\\10", "(a)\\10",
                    "\\08", "[\\8]", "(?|(a)|(b))(c)\\2", "(?|(a)(b)|(c))\\2", "(?|(a)|(b)(c))(d)\\3", "\\g{1}(a)", "(a)(\\g{-2})", "(\\g{-1})",
                    "\\g{+1}(a)", "(\\g{+1})(b)", "(?R)", "(?0)", "(?+1)(a)", "(a)(?+1)(b)", "\\g<1>(a)", "\\g'1'(a)", "(a)\\g<-1>", "\\g<+1>(a)",
                    "\\g<0>", "(?&n)(?<n>a)", "(?P>n)(?P<n>a)", "\\g<n>(?<n>a)", "(a)(?(1)b)", "(?(1)a)(b)", "(?(+1)a)(b)", "(?(<n>)a)(?<n>b)",
                    "(?<n>b)(?(<n>)a)", "(?<n>b)(?('n')a)", "(?<n>b)(?(n)a)", "(a)(?(R1)b)", "(?(R1)b)(a)", "(?(R&n)a)(?<n>b)", "(?<Rx>b)(?(Rx)a)",
                    "(?1(1))()", "(?1(+1))()()", "(?R(1))()", "\\00", "\\12", "(a)\\12", "\\18", "\\19", "(a)\\18", "\\78", "\\79", "\\123", "\\1234",
                    "\\09", "\\58x", "[\\5]", "[\\58]", "\\0a", "a\\07b", "\\11(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)",
                    "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)\\11", "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)\\12", "\\Q", "\\Qab", "a\\Qb", "a\\Qb|c", "a|\\Qb|c",
                    "a|b\\Q", "\\Qab\\E", "\\Qab\\Ec", "\\Qab\\E\\Qcd", "a\\Q\\E", "a\\Q\\Eb", "\\Q\\E", "\\Q(", "\\Q)", "\\Q[", "\\Q|",
                    "(*UTF)\\Qab", "(*UTF)a\\Qb", "(*UTF)\\Q", "a\\Qb\\E|c\\Q", "\\Qa\\E+\\Qb", "\\Qa\\E+", "x\\Q\\E*", "(?(R&R)a)(?<R>b)",
                    "(?<R>b)(?(R&R)a)", "(?(R&R1)a)(?<R1>b)", "(?<R1>b)(?(R&R1)a)", "(?<R12>b)(?(R&R12)a)", "(?<DEFINE>b)(?(R&DEFINE)a)",
                    "(?<VERSION>b)(?(R&VERSION)a)", "(?<R100000>b)(?(R&R100000)a)", "(?(R)a)(?<R>b)", "(b)(?(R)a)", "(?(R1)a)(?<R1>b)", "(b)(?(R1)a)",
                    "(?<R2>b)(?(R2)a)", "(?<R00>b)(?(R00)a)", "(?<R65535>b)(?(R65535)a)", "(?<R065535>b)(?(R065535)a)", "(?<R100000>b)(?(R100000)a)",
                    "(?(R100000)a)(?<R100000>b)", "(?<R0100000>b)(?(R0100000)a)", "(?<R4294967296>b)(?(R4294967296)a)",
                    "(?<R99999999999999999999>b)(?(R99999999999999999999)a)", "(?<R100000x>b)(?(R100000x)a)", "(?<R>b)(?(<R>)a)", "(?<R>b)(?('R')a)",
                    "(?<R100000>b)(?(<R100000>)a)", "(?<VERSION>b)(?(VERSION>=10)a)", "(?<R>b)(?&R)", "(?<R>b)\\k<R>", "((?(R1)a+|(?1)b))",
                    "((?(R1)a+|(?1)b))(?<R1>)", "(?J)(?<R>a)(?<R>b)(?(R)c)", "(?|(?<R>a)|(?<R>b))(?(R)c)", "(?|(a)|(b))(c)(d)(e)(f)(g)(h)(i)(j)\\10",
                    "(?|(a)|(b)|(c))(d)(e)(f)(g)(h)(i)(j)(k)\\10", "(?|(a)(b)|(c)(d))(e)(f)(g)(h)(i)(j)(k)\\11",
                    "(?:(?|(a)|(b)))(c)(d)(e)(f)(g)(h)(i)(j)\\10", "(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10", "(a)(?(R0)b)", "(?(R0)b)", "(a)(?1(-1))",
                    "(a)(?1(+1))(b)", "(a)(?1(<n>))(?<n>b)", "(?<n>b)(?1('n'))", "\\g{01}(a)", "(a)\\g{-01}", "(?01)(a)", "(?(01)a)(b)", "\\01(a)",
                    "(a)\\g{ 1 }", "(a)\\g{ -1 }", "(a)(?(R1)b|c)", "(?(DEFINE)(?<n>a))(?&n)",
                ],
                refused: &[
                    "(?#(fake))\\1", "(a)\\k<n>", "(?#(c))(a)\\1", "(?#(a))\\1", "\\81", "(?&n)", "(?P>n)", "\\g<n>", "\\88", "\\89", "(\\Qab",
                    "(\\Qab)", "(a\\Q)", "(?:\\Q)b", "(?=\\Q)", "(?(DEFINE)\\Q)\\Q||", "(?(1)\\Q|a)(b)", "(a|\\Qb)", "(?(R&)a)", "(?<R>b)(?(R&)a)",
                    "(?(VERSION>=x)a)", "(a)(?1(<n>))", "(?(R )a)",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?x) ( a ) \\2", "\\Q(a)\\E\\1", "[(a)]\\1", "\\(a\\)\\1", "(a)\\1\\2", "((a))\\3", "(a)(?1)(?2)", "(?2)(a)", "(?-1)(a)",
                    "(a)(?-2)", "((?-2))", "(a)(?(2)b|c)", "(?(1)b|c)", "(a)(?(-2)b)", "((?(-2)a))", "(a)\\g{2}", "(a)\\g'2'", "(a)\\g-2", "\\g1",
                    "\\g{1}", "\\g<1>", "(a)(?C\"x\")\\2", "(?<n>a)\\k<n>\\2", "(?J)(?<n>a)(?<n>b)\\3", "(a)(b)(c)(d)(e)(f)(g)(h)\\9", "(a)\\g{10}",
                    "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\g{11}", "(?:(a)|(b))\\3", "(?=(a))(?!(b))\\3", "(a)\\2{0}", "(a)(?:\\2)?", "(a)(?=\\2)",
                    "(a)(?<=\\2)", "(a)(?2)?", "(?(R1x)a)", "(?(VERSION)a)", "(?(R&Rx)a)", "(?(n1)a)", "(?(<n>)a|c)", "(?<n>b)(?(m)a)",
                    "(?<abc>b)(?(ab)a)", "(?<ab>b)(?(abc)a)", "^(a)\\g", "^(a)\\g{3", "\\g{A", "(^(a|b\\g<-1'c))", "\\g{4df}", "\\g'3gh'", "\\g<5fg>",
                    ".>*?\\g'0", "\\g{3", "(?(DEFINE)(?<fn>(?<ret>Sat)urday))\\g<fn('ret')>,\\k<ret>", "\\g", "a\\gb", "\\g{}", "\\g{ }", "\\g<>",
                    "\\g''", "(a)\\g{1", "(a)\\g<1", "(a)\\g'1", "(a)\\g<1'", "(?<n>a)\\g{n", "(?<n>a)\\g<n", "(?<n>a)\\gn", "(a)\\g{- 1}",
                    "(?:a)\\1", "(?>a)\\1", "(?=a)\\1", "(?i:a)\\1", "(*atomic:a)\\1", "(?|a)\\1", "(?C1)\\1", "(a)\\2", "\\9", "\\8", "\\g{0}",
                    "\\g0", "(a)\\g{0}", "\\g{-1}", "(a)\\g{-2}", "(?1)", "(a)(?2)", "(?-1)", "\\g<2>(a)", "\\g<-1>", "(?(1)a)", "(?(2)a)(b)",
                    "(?(0)a)", "(?(-1)a)", "(?(<n>)a)", "(?('n')a)", "(?(n)a)", "(?(R&n)a)", "(?(Rx)a)", "(?1(1,0))()", "(?1(2))()", "(?2(1))()",
                    "(b)(?(R100000)a)", "(b)(?(R99999999999999999999)a)", "(?(R100000x)a)", "(a)\\g{-0}", "(a)\\g{+0}(b)", "(a)(?-0)", "(a)(?+0)(b)",
                    "(a)(?(-0)b)", "(a)(?(+0)b)(c)", "(a)\\g<-0>", "(a)\\g<+0>(b)", "(a)(?1(0))", "(a)(?1(-0))", "(a)(?1(-2))", "(a)\\g{ 2 }",
                    "(?(DEFINE)(a))\\2", "(?|(a)|(b))\\2", "(?n)(a)\\1", "(?n:(a))\\1", "(?|(a)|(b))(c)\\3", "(?|(a)(b)|(c))\\3",
                    "(?|(a)|(b)(c))(d)\\4", "\\g{+1}", "(a)\\g{+1}", "(a)\\g{+2}(b)", "(?+1)", "(a)(?+1)", "\\g<+1>", "(?(+1)a)", "(a)(?(+1)b)",
                    "(?1(1,+2))()", "(a)(?1(+1))", "(?(R1)a)", "(?(R2)b)(a)", "(b)(?(R2)a)", "(b)(?(R65535)a)", "(*scs:(1)a)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
        ];
        let (rows, wrong) = wrong_rows(&entries);
        assert_eq!(entries.len(), 6, "six ledger entries");
        assert_eq!(rows, 787, "the entries hold 787 rows");
        assert!(wrong.is_empty(), "{} wrong rows:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, fifteenth slice (release 1.1.119): the rows of the five ledger entries
    /// the release closes or moves, 306 texts. `REGEX-0163`: a reference by number is judged against the numbers PCRE2
    /// gives: the alternatives of a branch reset share theirs, a plain group has none under the option `n`, and `+N`
    /// counts from where it stands. `REGEX-0125`: `\NN` with two digits reads the same count to choose between a
    /// reference and an octal escape. `REGEX-0153`, `REGEX-0164`: the capture list of `(*scs:…)` beside a `#` comment and
    /// in a branch reset. `REGEX-0165`: the option `J` ends with its group and with `(?-J)`. PCRE2 compiles a text when one of eight readings does (8, 16 and 32 bits, each
    /// with and without UTF, read on 2026-12-15).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_release_1_1_119_reads_the_rows_of_its_ledger_entries() {
        let entries = [
            Rows {
                entry: "REGEX-0125",
                compiles: &[
                    "(?|(a)(b)(c)(d)(e)|(f))(g)(h)(i)(j)(k)\\11", "(?|(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)|\\10)",
                    "(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)\\12", "(?|(a)|(b))(c)(d)(e)(f)(g)(h)(i)(j)\\10",
                    "(?|(a)|(b)|(c))(d)(e)(f)(g)(h)(i)(j)(k)\\10", "(?|(a)(b)|(c)(d))(e)(f)(g)(h)(i)(j)(k)\\11",
                    "(?:(?|(a)|(b)))(c)(d)(e)(f)(g)(h)(i)(j)\\10", "(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10",
                    "(?|(a)(b)(c)(d)(e)|(f))(g)(h)(i)(j)(k)\\10", "(?|(a)|(b))(c)(d)(e)(f)(g)(h)(i)(j)(k)\\10",
                    "(?|(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)|(k))\\10",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0153",
                compiles: &[
                    "(?x)(*scs:(+1)a) (b) # (x)", "(?x:(*scs:(+1)a) )# (x)", "(*scs:(+1)a) # (x)", "(?x)(?-x)(*scs:(+1)a) # (x)",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[
                    "(?x)(*scs:(+1)a) # (x)", "(?x)(b)(*scs:(+1)a) # (x)", "(?x)(*scs:(+2)a) (b) # (x)", "(?x)(*scs:(1)a) # (b)",
                    "(?x)(b)(*scs:(2)a) # (x)", "(?x)(*scs:(+1)a) # x",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0163",
                compiles: &[
                    "(?|(a)|(b))\\1", "(?|(a)(b)|(c))\\2", "(?|(a)|(b)(c))\\2", "(?|(a)|(b))(c)\\2", "(?|(a)(b)|(c))(d)\\3", "(?||(a))\\1",
                    "(?|(a)||)\\1", "(?|)(a)\\1", "(?|a|b)(c)\\1", "(x)(?|(a)|(b))\\2", "(?|(?|(a)|(b))|(c)(d))\\2", "(?|(a)(?|(b)|(c)(d))|(e))\\3",
                    "(?|(a)(?|(b)|(c)(d))|(e))(f)\\4", "(?|(a)(?:(b)|(c))|(d))\\3", "(?|((a)|(b))|(c))\\3", "(?:(?|(a)|(b))|(c))\\2",
                    "(?|(?<n>a)|(?<n>b))\\1", "(?|(?:(a)|b)|(c))\\1", "(?|(a)|(b))(?|(c)|(d))\\2", "(?|(a)|(b)(?-1))", "(x)(?|(a)(b)|(?-1))",
                    "(?|(a)(b)|(c))(?-2)", "(?|(a)(b)|(c))\\g{-1}", "(?|(a)(b)|(c)\\g{-1})", "(?|(a)|(b))(?(1)c|d)", "(?|(a)|(b))(?(-1)c|d)",
                    "(?|(a)|(b))(?1)", "(?1)(?|(a)|(b))", "\\2(?|(a)|(b)(c))", "(?|(a)(?#|)(b)|(c))\\2", "(?|(?=(a))|(?!(b)(c)))\\2",
                    "(?|(?>(a)|(b))|(c))\\2", "(?|(?i:(a)|(b))|(c))\\2", "(?|(?(1)(a)|(b))|(c))\\2", "(?|(*atomic:(a)|(b))|(c))\\2",
                    "(?n)(?|(?<n>a)|(?<n>b))\\1", "(?|(?n:(a))|(b))\\1", "((?|(a)|(b)))\\2", "(?|(a)|(b)){2}\\1", "(?+1)(a)", "(?+2)(a)(b)",
                    "(a)(?+1)(b)", "(a)(?+2)(b)(c)", "((?+1)(a))", "((?+1))(a)", "\\g<+1>(a)", "\\g'+1'(a)", "\\g{+1}(a)", "\\g+1(a)",
                    "(a)\\g{+1}(b)", "(?(+1)a)(b)", "(a)(?(+1)b)(c)", "(?(+1)(a)|b)", "(?1(+1))(a)", "(?1(+1))(a)(b)", "(a)(?1(+1,+2))(b)(c)",
                    "(?R(+1))(a)", "(*scs:(+1)a)(b)", "(*scs:(+1)(a))", "(a)(*scs:(+1)b)(c)", "(*scan_substring:(+1,+2)a)(b)(c)", "(?+1)(?|(a)|(b))",
                    "(?+2)(?|(a)|(b)(c))", "(?|(?+1)(a)|(b))", "(?|(a)(b)|(?+1))", "(?|(a)(b)|(?+2))", "(?|(a)(b)|(?+3))(c)", "(?|(a)(b)|(c)(?+1))",
                    "(?|(a)|(b))(?+1)(c)", "(?n)(?+1)(?<n>a)", "(?n)(a)(?+1)(?<n>b)", "(?n)(*scs:(+1)a)(?<n>b)", "(?n)(a)(?<n>b)(*scs:(1)x)",
                    "(?+1)(?<n>a)", "(?+1)(?=(a))", "(?:(?+1)|(a))", "(?=(?+1))(a)", "(?!(?+1))(a)", "(?<=(?+1))(a)", "(?>(?+1))(a)", "(?i:(?+1))(a)",
                    "(?x)(?+1) (a)", "(?+01)(a)", "(?+1)(?+1)(a)", "(?+1)(a)(?+1)(b)", "(?:a(?+1))*(b)", "(?n)(?<x>a)\\1", "(?n)(a)(?-n)(b)\\1",
                    "(?n:(a)(?-n:(b)))\\1", "((?n)(a))(b)\\2", "(?n)(?^)(a)\\1", "(?i-n)(a)\\1", "(a)(?n)(b)\\1", "(?n-n)(a)\\1",
                    "(?n)(?P<q>a)(b)\\1", "(?n)(a)\\12", "(?n)(a)(?<x>b)\\1", "(?n)((?<x>a)\\1)", "(?x-n)(a)\\1", "(?n)((?-n)(a)|(b)\\1)",
                    "(?xn)(a) # c", "(?n)(?|(a)|(?<q>b))\\1", "(?n)(?1)(?<z>a)", "(?n)((a)(?^)(b))\\1", "(?:(?n)(a))(b)\\1",
                    "(?|(a)|(?|(b)(c)|(d))(?-2))",
                ],
                refused: &[
                    "(?+1)(?#(a))",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?|(a)|(b))\\2", "(?|(a)(b)|(c))\\3", "(?|(a)|(b)(c))\\3", "(?|(a)|(b))(c)\\3", "(?|(a)(b)|(c))(d)\\4", "(?|(a)||)\\2",
                    "(?|)\\1", "(?|a|b)(c)\\2", "(x)(?|(a)|(b))\\3", "(?|(?|(a)|(b))|(c)(d))\\3", "(?|(a)(?|(b)|(c)(d))|(e))\\4",
                    "(?|(a)(?|(b)|(c)(d))|(e))(f)\\5", "(?|(a)(?:(b)|(c))|(d))\\4", "(?|((a)|(b))|(c))\\4", "(?:(?|(a)|(b))|(c))\\3",
                    "(?|(?<n>a)|(?<n>b))\\2", "(?|(?:(a)|b)|(c))\\2", "(?|(a)|(b))(?|(c)|(d))\\3", "(?|(a)|(b)(?-2))", "(?|(a)(b)|(c)(?-2))",
                    "(?|(a)(b)|(?-1))", "(x)(?|(a)(b)|(?-2))", "(?|(a)(b)|(c))(?-3)", "(?|(a)(b)|(c)\\g{-2})", "(?|(a)|(b))(?(2)c|d)",
                    "(?|(a)|(b))(?(-2)c|d)", "(?|(a)|(b))(?2)", "(?2)(?|(a)|(b))", "\\3(?|(a)|(b)(c))", "(?x)(?| (a) | (b) ) \\2", "(?|(a)#|(b))\\2",
                    "(?|[|](a)|(b))\\2", "(?|\\|(a)|(b))\\2", "(?|\\Q|\\E(a)|(b))\\2", "(?|(?=(a))|(?!(b)(c)))\\3", "(?|(?>(a)|(b))|(c))\\3",
                    "(?|(?i:(a)|(b))|(c))\\3", "(?|(?(1)(a)|(b))|(c))\\3", "(?|(*atomic:(a)|(b))|(c))\\3", "(?n)(?|(a)|(b))\\1",
                    "(?n)(?|(?<n>a)|(?<n>b))\\2", "(?|(?n)(a)|(b))\\1", "(?|(?n:(a))|(b))\\2", "((?|(a)|(b)))\\3", "(?|(a)|(b)){2}\\2", "(?+1)",
                    "(?+2)(a)", "(a)(?+1)", "(a)(?+2)(b)", "((?+1))", "((?+2))(a)", "\\g<+1>", "(a)\\g<+2>(b)", "\\g'+1'", "\\g{+1}", "\\g+1",
                    "(a)\\g{+1}", "(a)\\g{+2}(b)", "(?(+1)a)", "(a)(?(+1)b)", "(?(+2)(a)|b)", "(?1(+2))(a)", "(a)(?1(+1))", "(a)(?1(+1,+2))(b)",
                    "(?R(+1))", "(?+2)(?|(a)|(b))", "(?|(a)(b)|(?+3))", "(?|(a)(b)|(c)(?+2))", "(?|(a)|(b))(?+1)", "(?|(a)|(b))(?+2)(c)",
                    "(?n)(?+1)(a)", "(?n)(*scs:(+1)a)(b)", "(?n)(a)(*scs:(1)x)", "(?n)(a)(?<n>b)(*scs:(2)x)", "(?+1)(?:a)", "(?+1)\\Q(a)\\E",
                    "(?+1)[(a)]", "(?+1)\\(a\\)", "(?x)(?+1) # (a)", "(?+65535)", "(a)(?+65534)", "(a)(?+65535)", "(?+100000)", "(?+1)(a)(?+1)",
                    "(?:a(?+1)(b)|a(?+1))", "(?n)(a)\\1", "(?n:(a))\\1", "(?n)(a)(?-n)(b)\\2", "((?n)(a))(b)\\3", "(?^n)(a)\\1", "(?in-x)(a)\\1",
                    "(?n)a|(b)\\1", "(?n)(?=(a))\\1", "(a)(?n)(b)\\2", "(?n)(?1)(a)", "(?n)(?(1)a)(b)", "(?nx) (a) \\1", "(?n)(a)(?:(?-n))(b)\\1",
                    "(?n)(?'q'a)(b)\\2", "(?n)(?(?=(a))b|c)\\1", "(?aDn)(a)\\1", "(?naD)(a)\\1", "(?^in)(a)\\1", "(?^-n)(a)", "(?n)(*scs:(1)a)(b)",
                    "(?n)(a)(?-1)", "(?n)(a)(?+1)", "(?n)\\g{-1}(a)", "(?n)(a)\\g{-1}", "(?:(?n)(a))(b)\\2", "x(?+1)y", "(?(+10))",
                    "^X(?5)(a)(?|(b)|(q))(c)(d)Y", "(?<=\\bABQ(3(?+7)))", "()(\\g+65534)", "()(\\g+65533)", "(?1(1,+2))()",
                    "(?|(a)|(b)(?-1)|(c)(?-2))", "(?|(?+1)(a)|(b)(c))(?3)", "(*scs:(+1)a)", "(a)(*scs:(+1)b)", "(a)(*scs:(+2)b)(c)",
                    "(*scan_substring:(+1,+2)a)(b)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0164",
                compiles: &[
                    "(?|(a)(b)|(*scs:(+1)x))", "(?|(a)(b)|(*scs:(+2)x))", "(?|(a)(b)|(*scs:(+1)x)(c))", "(?|(a)(b)|(*scs:(+2)x)(c))",
                    "(?|(a)(b)|(*scs:(1)x))", "(?|(a)(b)|(*scs:(2)x))", "(?|(a)(b)|(c)(*scs:(-1)x))", "(?|(a)|(b))(*scs:(1)x)",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[
                    "(?|(a)(b)|(*scs:(-1)x))", "(?|(a)|(b))(*scs:(2)x)", "(?|(a)(b)|(*scs:(+3)x))", "(?|(a)(b)|(*scs:(3)x))",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0165",
                compiles: &[
                    "(?J)(?<a>x)(?<a>y)", "(?<a>x)(?J)(?<a>y)", "(?<a>x)(?J:(?<a>y))", "(?J:(?<a>x)(?<a>y))", "((?J)(?<a>x)(?<a>y))",
                    "(?J)(?-J:(?<a>x))(?<a>y)", "(?J)(?^)(?<a>x)(?<a>y)", "(?J)(?^i)(?<a>x)(?<a>y)", "(?J)(?^:(?<a>x)(?<a>y))", "(?^J)(?<a>x)(?<a>y)",
                    "(?^J:(?<a>x)(?<a>y))", "(?iJ)(?<a>x)(?<a>y)", "(?-J)(?<a>x)", "(?Jx-i)(?<a>x) (?<a>y)", "(?x)(?J)(?<a>x) (?<a>y)",
                    "(?:(?J)(?<a>x)|(?<a>y))", "(?J)(?:(?<a>x))|(?<a>y)", "(?=(?J)(?<a>x)(?<a>y))", "(?(1)(?J)(?<a>x)|(?<a>y))()",
                    "(?|(?J)(?<a>x)|(?<a>y))", "(?nJ)(?<a>x)(?<a>y)(z)\\2", "(?aDJ)(?<a>x)(?<a>y)", "(?J)(?'a'x)(?P<a>y)",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[
                    "^(?P<A>a) (?J:(?P<B>b)(?P<B>c)) (?P<A>d)", "(?J:(?<a>x))(?<a>y)", "(?J:(?<a>x)(?<a>y))(?<a>z)", "((?J)(?<a>x))(?<a>y)",
                    "(?J)(?-J)(?<a>x)(?<a>y)", "(?J)(?<a>x)(?-J)(?<a>y)", "(?J)(?<a>x)(?-J:(?<a>y))", "(?J-J)(?<a>x)(?<a>y)", "(?^J:(?<a>x))(?<a>y)",
                    "(?i-J)(?<a>x)(?<a>y)", "(?-iJ)(?<a>x)(?<a>y)", "(?x)((?J)(?<a>x) )(?<a>y)", "(?:(?J)(?<a>x))|(?<a>y)", "(?=(?J)(?<a>x))(?<a>y)",
                    "(?(?=(?J)a)(?<a>x)|(?<a>y))", "(?>(?J)(?<a>x))(?<a>y)", "(?|(?J)(?<a>x)(?<b>y))(?<a>y)", "(*atomic:(?J)(?<a>x))(?<a>y)",
                    "(?nJ)(?<a>x)(?<a>y)(z)\\3", "(?J)(?n-J)(?<a>x)(?<a>y)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
        ];
        let (rows, wrong) = wrong_rows(&entries);
        assert_eq!(entries.len(), 5, "five ledger entries");
        assert_eq!(rows, 306, "the entries hold 306 rows");
        assert!(wrong.is_empty(), "{} wrong rows:\n{}", wrong.len(), wrong.join("\n"));

        // REGEX-0125, the trees: what `\NN` is at the end of each text. PCRE2's side is `pcre2test`'s listing of the
        // compiled pattern: `\x08` and the like for the first list, `\g{10}` for the second.
        fn number_escapes(value: &serde_json::Value, found: &mut Vec<String>) {
            match value {
                serde_json::Value::Object(map) => {
                    let field = |name: &str| map.get(name).map(|v| v.to_string().replace('"', "")).unwrap_or_default();
                    if field("type") == "backreference" || field("kind") == "octal" {
                        found.push(format!("{}:{}{}", field("kind"), field("digits"), field("index")));
                    }
                    map.values().for_each(|v| number_escapes(v, found));
                }
                serde_json::Value::Array(items) => items.iter().for_each(|v| number_escapes(v, found)),
                _ => {}
            }
        }
        let octal = [
            ("(?|(a)(b)(c)(d)(e)|(f))(g)(h)(i)(j)(k)\\11", "octal:11"),
            ("(?|(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)|\\10)", "octal:10"),
            ("(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)\\12", "octal:12"),
            ("(?|(a)|(b))(c)(d)(e)(f)(g)(h)(i)(j)\\10", "octal:10"),
            ("(?|(a)|(b)|(c))(d)(e)(f)(g)(h)(i)(j)(k)\\10", "octal:10"),
            ("(?|(a)(b)|(c)(d))(e)(f)(g)(h)(i)(j)(k)\\11", "octal:11"),
            ("(?:(?|(a)|(b)))(c)(d)(e)(f)(g)(h)(i)(j)\\10", "octal:10"),
            ("(?n)(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10", "octal:10"),
        ];
        let reference = [
            ("(?|(a)(b)(c)(d)(e)|(f))(g)(h)(i)(j)(k)\\10", "numeric:10"),
            ("(?|(a)|(b))(c)(d)(e)(f)(g)(h)(i)(j)(k)\\10", "numeric:10"),
            ("(?|(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)|(k))\\10", "numeric:10"),
        ];
        for (pattern, want) in octal.into_iter().chain(reference) {
            for profile in [None, Some("relaxed")] {
                let ast = super::parse_sample_ast_json_with_profile("regex", pattern, profile).expect("regex registered");
                let mut found = Vec::new();
                number_escapes(&ast.expect("the text is read"), &mut found);
                assert_eq!(found, [want], "{profile:?}: {pattern}");
            }
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-7`, part 1 (release 1.1.120): the rows of ledger entry REGEX-0167, RGX's report.
    /// An `\E` ends a quote and is never a character of one, so a quantifier after an empty quote and a stray `\E` has
    /// nothing to repeat. Releases 1.1.117 to 1.1.119 read ten of the refused rows as a backslash and a repeated `E`.
    /// The three that `relaxed` keeps have an option setting before the quantifier, its reading since 1.1.116.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_release_1_1_120_reads_the_rows_of_its_ledger_entries() {
        let entries = [Rows {
            entry: "REGEX-0167",
            compiles: &["a\\Q\\E\\E+", "a\\E\\E+", "\\Q\\E\\E", "\\Q\\E\\Ea", "\\Qa\\E\\E+", "(?=a)\\Q\\E\\E+"],
            refused: &[
                "\\Q\\E\\E+", "^\\Q\\E\\E+", "a+\\Q\\E\\E{2}", "a{1,2}\\Q\\E\\E{ 1, 2 }", "\\Q\\E+", "\\E+", "\\E\\E+", "^\\E+", "^\\Q\\E+",
                "a+\\E{2}", "a+\\Q\\E{2}", "a+\\Q\\E\\Q\\E{2}", "(\\Q\\E\\E+)", "(?:\\Q\\E\\E*)", "a|\\Q\\E\\E+", "(a|\\E+)", "\\Q\\E\\E\\E+",
                "\\E\\Q\\E+", "\\Q\\E\\Q\\E\\E+", "(?=\\Q\\E\\E+)",
            ],
            refused_and_kept_by_relaxed: &["(?i)\\Q\\E\\E+", "(?i)\\E+", "(?x) \\Q\\E\\E+"],
            accepted_where_pcre2_refuses: &[],
            refused_where_pcre2_compiles: &[],
            same_tree: &[("a\\Q\\E\\E+", "a+"), ("\\Qa\\E\\E+", "a+")],
            tree: &[],
        }];
        let (rows, wrong) = wrong_rows(&entries);
        assert_eq!(rows, 31, "the entry holds 31 rows");
        assert!(wrong.is_empty(), "{} wrong rows:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3 (release 1.1.121): the rows of twenty-one ledger entries, 1027 rows, each text asked of
    /// PCRE2 in eight readings (8, 16 and 32 bits, each with and without UTF, and the pinned 10.47; 2026-12-16), which agree on
    /// every row but 21 that use Unicode 17.0 and follow 10.48; `REGEX-0152` in the four with UTF. `REGEX-0151`: the name of a property. `REGEX-0152`: the characters of a
    /// group's name. `REGEX-0161`: the length of a lookbehind goes through a group called by number or by name. `REGEX-0166`: two
    /// groups named `true` or `false`, and a name asked for in another case. `REGEX-0172`: a number that its field cannot hold,
    /// and a `VERSION` above 1000. `REGEX-0133`, `REGEX-0136`: two trees, below, and the octal escape of `REGEX-0172`.
    /// `REGEX-0175` to `REGEX-0181` (2026-12-17) came from random patterns: options missing after the hyphen, a class range with
    /// a class at an end, `\K` in two more groups, a raw control character in a nested class and after `\c`, a quantifier on
    /// `[[:<:]]` in a lookbehind, and two demands on the mode or the width that no library meets together; for that entry and the next a
    /// text compiles where one of the eight readings compiles it. `REGEX-0182`: `\C` in a lookbehind after `(*UTF8)` or `(*UTF16)`.
    /// `REGEX-0183` came from asking PCRE2 for the code of each tree: the full stop of a quoted run that a quantifier follows.
    /// `REGEX-0184` to `REGEX-0186` came from narrow alphabets: a `^` read again as a member, a call that returns groups in a
    /// lookbehind, and a lookbehind behind `(*F)` in a lookbehind. `REGEX-0187` came from pairs of them: a comment in front of a
    /// condition's assertion.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_release_1_1_121_reads_the_rows_of_its_ledger_entries() {
        let entries = [
            Rows {
                entry: "REGEX-0133",
                compiles: &[
                    "(?(R&R)a)(?<R>b)", "(?<R>b)(?(R&R)a)", "(?(R&R1)a)(?<R1>b)", "(?<R1>b)(?(R&R1)a)", "(?<R12>b)(?(R&R12)a)",
                    "(?<DEFINE>b)(?(R&DEFINE)a)", "(?<VERSION>b)(?(R&VERSION)a)", "(?<Rx>b)(?(R&Rx)a)", "(?<R100000>b)(?(R&R100000)a)",
                    "(?<R>b)(?(R)a)", "(?(R)a)(?<R>b)", "(b)(?(R)a)", "(?(R)a)", "(?<R1>b)(?(R1)a)", "(?(R1)a)(?<R1>b)", "(b)(?(R1)a)", "(a)(?(R1)b)",
                    "(?<R2>b)(?(R2)a)", "(?<R00>b)(?(R00)a)", "(?<R65535>b)(?(R65535)a)", "(?<R065535>b)(?(R065535)a)", "(?<R100000>b)(?(R100000)a)",
                    "(?(R100000)a)(?<R100000>b)", "(?<R0100000>b)(?(R0100000)a)", "(?<R4294967296>b)(?(R4294967296)a)",
                    "(?<R99999999999999999999>b)(?(R99999999999999999999)a)", "(?<R100000x>b)(?(R100000x)a)", "(?<R>b)(?(<R>)a)", "(?<R>b)(?('R')a)",
                    "(?<R100000>b)(?(<R100000>)a)", "(?<DEFINE>b)(?(DEFINE)a)", "(?<VERSION>b)(?(VERSION)a)", "(?<VERSION>b)(?(VERSION>=10)a)",
                    "(?<R>b)(?&R)", "(?<R>b)\\k<R>", "((?(R1)a+|(?1)b))", "((?(R1)a+|(?1)b))(?<R1>)", "(?J)(?<R>a)(?<R>b)(?(R)c)",
                    "(?|(?<R>a)|(?<R>b))(?(R)c)",
                ],
                refused: &[
                    "(?(R&)a)", "(?<R>b)(?(R&)a)", "(?(VERSION>=x)a)",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?(R1)a)", "(b)(?(R2)a)", "(b)(?(R65535)a)", "(b)(?(R100000)a)", "(b)(?(R99999999999999999999)a)", "(?(R100000x)a)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0136",
                compiles: &[
                    "[\\t-z]", "[t-z]", "[\\t-\\r]", "[\\n-\\r]", "[\\a-\\e]", "[\\b-\\x20]", "[\\f- ]", "[\\r-\\e]", "[\\e-~]", "[a-z\\t-\\r]",
                    "[\\w\\n-\\r]", "[^\\t-\\r]", "[\\x09-\\r]", "[\\t-\\x0d]", "[\\cI-\\r]", "[\\011-\\r]", "[\\Q\t\\E-\\r]", "(?i)[\\f-\\x20]",
                    "(?x)[\\t-z]", "(?xx)[\\t - z]", "(?[[\\t-z]])", "(?[[\\a-\\e] - [\\t-\\r]])", "[\\!-a]", "[\\--a]", "[\\\\-z]", "[\\[-\\]]",
                    "[\\^-z]", "[\\ -a]", "[\\t]", "[\\t\\n\\r]", "[\\t-]", "[-\\t]",
                ],
                refused: &[
                    "[a-\\t]", "[z-\\r]", "[\\r-\\t]", "[\\e-\\a]",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0174",
                compiles: &[
                    "(?<=a(*ACCEPT)b*)c", "(?<!a(*ACCEPT)b*)c", "(?<=a(*ACCEPT:n)b*)c", "(?<=a(*ACCEPT)b+)c", "(?<=a(*ACCEPT)b{2,})c",
                    "(?<=a(*ACCEPT)\\R*)c", "(?<=a(*ACCEPT)\\X)c", "(?<=a(*FAIL)b*)c", "(?<=a(*F)b*)c", "(?<=a(*FAIL)b+|x)c",
                    "(?<=(a(*ACCEPT)b*)d)c", "(?<=a((*ACCEPT)b*))c", "(?<=a(?>(*ACCEPT)b*))c", "(?(?<=a(*ACCEPT)b*)c|d)",
                    "(?<*a(*ACCEPT)b*)c", "(*plb:a(*ACCEPT)b*)c", "(a(*ACCEPT)b*)(?<=(?1))c", "(?<=a(*ACCEPT))b*",
                    "(?<=a(*ACCEPT){1}b)c", "(?<=a(*ACCEPT)?b)c", "(?<=a(*ACCEPT){0,3}b{254})c",
                ],
                refused: &[
                    "(?<=a*(*ACCEPT)b)c", "(?<=a(*ACCEPT)b*|d*)c", "(?<=a(?:(*ACCEPT))b*)c", "(?<=a((*ACCEPT)b*)d*)c",
                    "(?<=a(*COMMIT)b*)c", "(?<=a(?!)b*)c", "(?<=a(*ACCEPT)+b)c", "(?<=a(*ACCEPT){1}b*)c", "(?<=a(*ACCEPT)?b+)c",
                ],
                refused_and_kept_by_relaxed: &["(?<=a(*ACCEPT){1}\\X)c", "(?<=a(*ACCEPT){1}b{0,300})c"],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0151",
                compiles: &[
                    "\\p{^Lu}", "\\p{ ^Lu}", "\\p{_^Lu}", "\\p{^ Lu}", "\\p{^sc:Latin}", "\\p{s-c = la_tin}", "\\p{sc=Latin}", "\\p{scx=Latin}",
                    "\\p{script extensions:Latin}", "\\p{bc:L}", "\\p{bidi_class=al}", "\\p{bidi class:al}", "\\p{L&}", "\\p{L & }", "\\p{^L&}",
                    "\\p{LC}", "\\p{Any}", "\\p{^Any}", "\\p{Xan}", "\\p{Xuc}", "\\p{Bidi_Control}", "\\p{sc:Zzzz}", "\\p{Cs}", "\\p{bc:LRE}",
                    "\\P{^Lu}", "[\\p{^Lu}]", "[\\P{sc:Greek}x]", "(?[ \\p{Lu} & \\p{Latin} ])", "\\pL\\PN", "\\p{Latin}+(?<=\\p{Greek})",
                    "\\p{^idsunaryoperator}", "\\p{^imperialaramaic}", "\\p{^ital}", "\\p{^nbat}", "\\p{^pf}", "\\p{^sinh}", "\\p{^sora}",
                    "\\p{^tagb}", "\\p{^tale}", "\\p{^tirhuta}", "\\p{^xwd}", "\\p{c}", "\\p{dogr}", "\\p{l}", "\\p{m}", "\\p{n}", "\\p{pd}",
                    "\\p{sc:khitansmallscript}", "\\p{sc=hira}", "\\p{script:tibetan}", "\\p{scx=malayalam}", "\\p{takr}", "\\p{Sidetic}",
                    "\\p{Tolong_Siki}", "\\p{Beria_Erfe}", "\\p{Tai_Yo}", "\\p{sidt}", "\\p{Tols}", "\\p{BERF}", "\\p{tayo}", "\\p{sc:Sidt}",
                    "\\p{scx=Tai Yo}", "\\P{^Script Extensions = beria-erfe}", "\\p{  ^ Lu }", "\\p{b_c=al}", "\\p{bidi class=al}",
                    "\\p{bidiLRI}", "\\p{Bidi_AL}", "\\p{ bidi - al }", "\\p{^bidiBN}", "\\P{bidiB}", "[\\p{bidiLRI}]", "[^\\P{bidi ws}a]",
                    "(?[ \\p{bidiL} & \\p{Latin} ])", "\\p{b i d i b n}",
                    "\\p{bidial}\\p{bidian}\\p{bidib}\\p{bidibn}\\p{bidics}\\p{bidien}\\p{bidies}\\p{bidiet}\\p{bidifsi}\\p{bidil}\\p{bidilre}\\p{bidilri}\\p{bidilro}\\p{bidinsm}\\p{bidion}\\p{bidipdf}\\p{bidipdi}\\p{bidir}\\p{bidirle}\\p{bidirli}\\p{bidirlo}\\p{bidis}\\p{bidiws}",
                ],
                refused: &[
                    "\\p{}", "\\pX",
                ],
                refused_and_kept_by_relaxed: &[
                    "\\p{^^Lu}", "\\p{Lu^}", "\\p{sc:^Latin}", "\\p{sc:}", "\\p{:Latin}", "\\p{sc:Latin:}", "\\p{sc:alpha}", "\\p{sc:Lu}",
                    "\\p{sc:L}", "\\p{sc:Any}", "\\p{bidi:al}", "\\p{&}", "\\p{L&L}", "\\p{Lu&}", "\\p{^}", "\\p{ }", "\\p{Foo}", "\\P{Foo}",
                    "[\\p{Foo}]", "[^\\P{Foo}a]", "\\p{bc:left_to_right}", "\\p{gc=Lu}", "(?[ \\p{Foo} & \\p{Latin} ])", "\\p{alpha=yes}",
                    "a\\p{Foo}?", "\\p{:deseret}", "\\p{:hangul}", "\\p{^^ahom}", "\\p{^^alphabetic}", "\\p{^^anatolianhieroglyphs}",
                    "\\p{^^armenian}", "\\p{^^armn}", "\\p{^^batak}", "\\p{^^b}", "\\p{^^changeswhentitlecased}", "\\p{^^emojicomponent}",
                    "\\p{^^georgian}", "\\p{^^limb}", "\\p{^^mcm}", "\\p{^^mend}", "\\p{^^mro}", "\\p{^^nd}", "\\p{^^rohg}", "\\p{^^saur}",
                    "\\p{^^siddham}", "\\p{^^wara}", "\\p{a0natolianhieroglyphs}", "\\p{alpha:saurashtra}", "\\p{alpha=xsux}", "\\p{alphabetici}",
                    "\\p{aves=tan}", "\\p{bali&}", "\\p{bas&savah}", "\\p{bc=patsyn}", "\\p{bidi:takri}", "\\p{bidi=diacritic}",
                    "\\p{bidiclass=kali}", "\\p{bidiclass=ll}", "\\p{bpdi}", "\\p{buhid&}", "\\p{cak=m}", "\\p{cd}", "\\p{changeswhenlowerc^ased}",
                    "\\p{cpa}", "\\p{cwlu}", "\\p{cyezi}", "\\p{cypriota}", "\\p{cyr&l}", "\\p{dd}", "\\p{diai}", "\\p{diu}", "\\p{dograa}",
                    "\\p{dogri}", "\\p{d}", "\\p{elbasa}", "\\p{elym^aic}", "\\p{elymaico}", "\\p{emobjipresentation}", "\\p{emojimodi=fierbase}",
                    "\\p{emojimodifi0er}", "\\p{gc=olonal}", "\\p{gc=vs}", "\\p{georgia}", "\\p{greeke}", "\\p{grlin}", "\\p{gurmukh}",
                    "\\p{gurungkhema&}", "\\p{idebo}", "\\p{ide}", "\\p{imperial:aramaic}", "\\p{inher^ited}", "\\p{jav}", "\\p{kraiu}", "\\p{lo=e}",
                    "\\p{logicalorderexceptio}", "\\p{mahajan}", "\\p{mah}", "\\p{mb}", "\\p{md}", "\\p{mero^itichieroglyphs}", "\\p{myanmara}",
                    "\\p{nabataean&}", "\\p{nagmundario}", "\\p{nushcu}", "\\p{nuu}", "\\p{olchik}", "\\p{oldpermicu}", "\\p{olduyghure}",
                    "\\p{oug:r}", "\\p{patternwhitespac}", "\\p{pco}", "\\p{pdiu}", "\\p{phn}", "\\p{phoenician&}", "\\p{qmar}", "\\p{radica0l}",
                    "\\p{saure}", "\\p{sau}", "\\p{sc:logicalorderexception}", "\\p{scx=nl}", "\\p{shr}", "\\p{so&gd}", "\\p{stermi}", "\\p{su=nu}",
                    "\\p{sunda}", "\\p{sun}", "\\p{syloi}", "\\p{sylotinagriu}", "\\p{szamr}", "\\p{te=lugu}", "\\p{tel}", "\\p{tha}",
                    "\\p{tulutig^alari}", "\\p{uu}", "\\p{u}", "\\p{wsp0ace}", "\\p{xp}", "\\p{zcari}", "\\p{zcp}", "\\p{zids}", "\\p{zolonal}",
                    "\\p{bc:Sidetic}", "\\p{Tolong}",
                    "\\p{bidi:LRI}", "\\p{bidiXX}", "\\p{bidi}", "\\p{bcLRI}", "\\p{bc:bidiLRI}", "\\p{bidiclassLRI}", "\\p{scLatin}",
                    "\\p{sc:bidial}", "\\p{bidial:al}", "\\p{^^bidial}",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0152",
                compiles: &[
                    "(?<\u{e9}>a)", "(?<x\u{e9}>a)", "(?<\u{3a9}>a)", "(?<x\u{3a9}>a)", "(?<\u{1c5}>a)", "(?<x\u{1c5}>a)", "(?<\u{2b0}>a)",
                    "(?<x\u{2b0}>a)", "(?<\u{65e5}>a)", "(?<x\u{65e5}>a)", "(?<\u{1d49c}>a)", "(?<x\u{1d49c}>a)", "(?<\u{aa}>a)", "(?<x\u{aa}>a)",
                    "(?<x\u{663}>a)", "(?<x\u{1d7d8}>a)", "(?<x\u{e59}>a)", "(?'\u{e9}1'a)\\k'\u{e9}1'", "(?P<\u{f1}>a)(?P=\u{f1})",
                    "(?<\u{3a9}>a)(?&\u{3a9})", "(?<\u{3a9}>a)(?P>\u{3a9})", "(?<\u{65e5}\u{672c}>a)(?(<\u{65e5}\u{672c}>)b)",
                    "(?<\u{e9}>a)\\g{\u{e9}}", "(?<\u{e9}>a)\\g<\u{e9}>", "(?<\u{e9}>a)\\g'\u{e9}'", "(?<\u{e9}>a)(?(\u{e9})b)",
                    "(?<\u{e9}>a)(?(R&\u{e9})b)", "(?<\u{e9}>a)(?<\u{c9}>b)", "(?J)(?<\u{e9}>a)(?<\u{e9}>b)", "(?<a\u{663}b>x)\\k{a\u{663}b}",
                    "(?<\u{88f}>a)", "(?<x\u{88f}>a)", "(?<\u{10940}>a)", "(?<x\u{10940}>a)", "(?<\u{16ea0}>a)", "(?<x\u{16ea0}>a)",
                    "(?<\u{323b0}>a)", "(?<x\u{323b0}>a)", "(?<x\u{11de0}>a)", "(?<\u{295}>a)", "(?<x\u{295}>a)", "(?<x\u{10940}>a)\\k<x\u{10940}>",
                ],
                refused: &[
                    "(?<\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}>a)",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?<\u{663}>a)", "(?<\u{1d7d8}>a)", "(?<\u{e59}>a)", "(?<\u{2167}>a)", "(?<x\u{2167}>a)", "(?<\u{b2}>a)", "(?<x\u{b2}>a)",
                    "(?<\u{bd}>a)", "(?<x\u{bd}>a)", "(?<\u{301}>a)", "(?<x\u{301}>a)", "(?<\u{903}>a)", "(?<x\u{903}>a)", "(?<\u{20dd}>a)",
                    "(?<x\u{20dd}>a)", "(?<\u{203f}>a)", "(?<x\u{203f}>a)", "(?<\u{2013}>a)", "(?<x\u{2013}>a)", "(?<\u{ab}>a)", "(?<x\u{ab}>a)",
                    "(?<\u{20ac}>a)", "(?<x\u{20ac}>a)", "(?<\u{d7}>a)", "(?<x\u{d7}>a)", "(?<\u{1f600}>a)", "(?<x\u{1f600}>a)", "(?<\u{a0}>a)",
                    "(?<x\u{a0}>a)", "(?<\u{200d}>a)", "(?<x\u{200d}>a)", "(?<\u{e000}>a)", "(?<x\u{e000}>a)", "(?<\u{378}>a)", "(?<x\u{378}>a)",
                    "(?<\u{10ffff}>a)", "(?<x\u{10ffff}>a)", "(?<a\u{d7}>x)", "(?'\u{b2}ABC'x)", "(?<\u{e9}>a)(?<\u{e9}>b)", "(?<\u{11de0}>a)",
                    "(?<\u{1acf}>a)", "(?<x\u{1acf}>a)", "(?<\u{1e6e3}>a)", "(?<x\u{1e6e3}>a)", "(?<\u{16ff4}>a)", "(?<x\u{16ff4}>a)",
                    "(?<\u{11de0}x>a)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0161",
                compiles: &[
                    "(?J)(?<A>a)(?<A>b)(*napla:\\k<A>)z", "(?J)(?<A>a)(?<=\\k<A>)z", "(?<A>a)(?<=\\k<A>)z", "(?J)(?<A>a)(?<A>b)(?<=\\1)z",
                    "(?J)(?<A>a)(?<A>b)(?<=(?&A))z", "(?J)(?<A>a)(?<A>b)\\k<A>z", "(?J)(?<A>a)(?<A>b)(?=\\k<A>)z",
                    "(?J)(?<A>a)(?<A>b)(?<=\\k<B>)(?<B>c)z", "(a)(?<=\\1)(?:b)z", "(a)(?|b)\\1z", "(a)(?|b)(?=\\1)z", "(a)(?|b)(?<=(?1))z",
                    "(*plb:a)b", "(a)(?|b)(?<=\\g<1>)z", "(a)(?|b)(?<=\\g'1')z", "(a)(?|b)(?<=(?-1))z", "(?<A>a)(?|b)(?<=\\g<A>)z",
                    "(?<A>a)(?|b)(?<=\\g'A')z", "(?<A>a)(?|b)(?<=(?&A))z", "(?<A>a)(?|b)(?<=(?P>A))z", "(a)(?<=\\g1)z", "(a)(?<=\\g-1)z",
                    "(a)(?<=\\g<1>)z", "(?J)(?<A>a)(?<A>b)(?<=\\g<A>)z", "(?J)(?<A>a)(?<A>b)(?<=(?P>A))z", "(?J)(?<A>a)(?<A>b)(?<=\\g{1})z",
                    "(a)(?|b)(?<=(?(1)a|b))z", "(?<A>a)(?|b)(?<=(?(<A>)a|b))z", "(?J)(?<A>a)(?<A>b)(?<=(?(<A>)a|b))z", "(a)(?|b)(?<=(?=\\1))z",
                    "(a)(?|b)(?<=(?!\\1))z", "(a)(?|b)(?<=(?(DEFINE)\\1)a)z", "(a)(?|b)(*scs:(1)\\1)z", "(?|b)(?<=a)(a)\\1z", "(a)(?<=\\1)z",
                    "(a)(?<=\\1{2})z", "(a)(?<=\\1?)z", "(a|bc)(?<=\\1)z", "(a)(?i)(?<=\\1)z", "(a)(?=(?R))z", "(a{2,3})(?<=\\1)z", "(a?)(?<=\\1)z",
                    "(a)(?<=(?1))z", "(a+)(?=\\1)z", "(a+)(?<=(?=\\1))z", "(a+)(?<=(?(DEFINE)\\1)a)z", "(?<=\\1)(a)z", "(a+)(b)(?<=\\2)z",
                    "(a+)\\1(?<=b)z", "(a+)(?<=(?(1)a|b))z", "(a\\K)(?<=\\1)z", "(a$)(?<=\\1)z", "(a\\b)(?<=\\1)z", "(a)(b\\1)(?<=(?2))z",
                    "(a)(?|b)(?<=(?#\\1)a)z", "(a)(?|b)(?<=\\Q\\1\\E)z", "(a)(?|b)(?<=[\\1])z", "(a)(?|b)(?<=(*pla:\\1))z",
                    "(a)(?|b)(?<=(*nla:\\1))z", "(a)(?|b)(?<=(?(?=\\1)a|b))z", "(a+)(?<=(?(?=\\1)a|b))z", "(a{2,3})(?<=\\1{2})z",
                    "(a)(b\\1)(?<=\\2)z", "(a\\2)(b)(?<=\\1)z", "(a\\2)(b)(?<=\\2)z", "(\\2)(b)(?<=\\1)z", "(a)(?<=\\1\\1)z", "(?<=(?=a*)b)c",
                    "(?<=(?!a*)b)c", "(?<=(*pla:a*)b)c", "(?<=(?(?=a*)b|c))d", "(?<=(?(DEFINE)a*)b)c",
                ],
                refused: &[
                    "(a)(?<=(a+)\\1)z", "(a{2,3})(?<=\\1+)z", "(a)(?<=\\1+)z", "(a)(?<=\\1*)z", "(a)(?<=\\1{2,})z", "(?<=(?<=a*)b)c",
                    "(?<=(?=(?<=a*))b)c", "(?<=(?>a*)b)c", "(?<=(?(1)a*|b))(c)d",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?J)(?<A>a)(?<=\\k<A>)(?<A>b)z", "(?J)(?<A>a)(?<A>b)(?<=\\k<A>)z", "(?J)(?<A>a)(?<=\\k'A')(?<A>b)z",
                    "(?J)(?<A>a)(?<=\\k{A})(?<A>b)z", "(?J)(?<A>a)(?<=\\g{A})(?<A>b)z", "(?J)(?<A>a)(?<=(?P=A))(?<A>b)z",
                    "(?J)(?<A>a)(?<!\\k<A>)(?<A>b)z", "(?J)(?<A>a)(?<A>b)(*plb:\\k<A>)z", "(?J)(?<A>a)(?<A>b)(*nlb:\\k<A>)z",
                    "(?J)(?<A>a)(?<A>b)(*positive_lookbehind:\\k<A>)z", "(?J)(?<A>a)(?<A>b)(?<=x\\k<A>|y)z", "(?J)(?<A>a)(?<A>b)(?<=(?:\\k<A>))z",
                    "(?J)(?<A>a)(?<A>b)(?=(?<=\\k<A>))z", "(?|(?<A>a)|(?<A>b))(?<=\\k<A>)z", "(?|(a))(?<=\\1)z", "(a)(?<=\\1)(?|b)z",
                    "(?|x)(a)(?<=\\1)z", "(a)(?<=\\1)z(?|(b)|(c))", "(?<A>a)(?<=\\k<A>)(?|b)z", "(a)(?|b)(?<=\\g{1})z", "(a)(?|b)(?<=\\g{-1})z",
                    "(a)(?|b)(*plb:\\1)z", "(a)(?|b)(?<!\\1)z", "(*plb:a*)b", "(*nlb:a+)b", "(*positive_lookbehind:a*)b",
                    "(*negative_lookbehind:a{2,})b", "(a)(?|b)(*nlb:\\1)z", "(a)(?|b)(*positive_lookbehind:\\1)z",
                    "(a)(?|b)(*negative_lookbehind:\\1)z", "(a)(?|b)(?<=(?R))z", "(?<A>a)(?|b)(?<=(?P=A))z", "(?<A>a)(?|b)(?<=\\k{A})z",
                    "(?<A>a)(?|b)(?<=\\g{A})z", "(a)(?|b)(?<=\\g1)z", "(a)(?|b)(?<=\\g-1)z", "(a)(?|b)(?<=\\g{+1})(c)z",
                    "(?J)(?<A>a)(?<A>b)(?<=\\g{A})z", "(?J)(?<A>a)(?<A>b)(?<=\\k{A})z", "(?J)(?<A>a)(?<A>b)(?<=(?P=A))z", "(a)(?|b)(?<=(?<=\\1))z",
                    "(a)(?|b)(?<=a(?<!\\1))z", "(a+)(?<=\\1)z", "(a)(?<=(?R))z", "(?<=(?R))z", "(?<=(?R)a)z", "(a)(?<=(?0))z", "(a*)(?<=\\1)z",
                    "(a{2,})(?<=\\1)z", "((a+))(?<=\\2)z", "((a+)b)(?<=\\1)z", "(?<A>a+)(?<=\\k<A>)z", "(?<A>a+)(?<=\\k{A})z", "(?<A>a+)(?<=(?P=A))z",
                    "(a+)(?<=\\g1)z", "(a+)(?<=\\g{-1})z", "(a+)(?<=(?1))z", "(a+)(?<!\\1)z", "(a+)(*plb:\\1)z", "(a+)(?<=\\1{0})z", "(a++)(?<=\\1)z",
                    "(a+?)(?<=\\1)z", "(.*)(?<=\\1)z", "(\\d+)(?<=\\1)z", "(a(?:b+)c)(?<=\\1)z", "(a(?1)?)(?<=\\1)z", "(?<=\\1)(a+)z",
                    "(?<=\\2)(a)(b+)z", "(a+)(b)(?<=\\1\\2)z", "(?|(a+)|(b))(?<=\\1)z", "(a)(b\\1)(?|c)(?<=(?2))z", "(a+)(b\\1)(?<=(?2))z",
                    "(a)(?|b)(?<=(?(1)\\1|b))z", "(a)(?|b)(?<=\\1{0})z", "(a)(?|b)(?<=(?=(?<=\\1)))z", "(a)(?|b)(?<=(?>\\1))z",
                    "(a)(?|b)(?<=(x\\1))z", "(a)(?|b)(?<=x|\\1)z", "(a)(?|b)(?<=(?i:\\1))z", "(a)(?|b)(*atomic:(?<=\\1))z",
                    "(a)(?|b)(?<=(*atomic:\\1))z", "(a)(?|b)(?<=(?(?<=\\1)a|b))z", "(a+)(?<=(?(1)\\1|b))z", "(a+)(?<=(?>\\1))z", "(a+)(?<=x|\\1)z",
                    "(a\\2)(b\\1)(?<=\\2)", "(\\2)((?=(?<=\\1)))", "(a\\1)(?<=\\1)z", "( {32742} {42})(?<!\\1{65481})", "(?<=X(?(DEFINE)(.*))(?1)).",
                    "(?=!((?2)(?))({8(?<=(?1){29}8bbbb\\x16\\xd\\xc6^($(\\xa9H4){4}h}?1)B))\\x15')", "(?|([ab]))...(?<=\\1)z", "(a+)(?<=b(?1))",
                    "12345(?<=\\d{1,256})X", "()(?<=(?0))", "(?<!( {65054}){0,44965})", "(?<!a{65535}a{5})x", "(?<=b(?1))xyz(b+)pqrstuvew",
                    "(X{65535})(?<=\\1{32770})", "(a(?<=b(?1)))", ";(?<=()((?3))((?2)))", "(?<!( {65054}){9,44965})", "(?<=(\\d{1,256}))X",
                    "(?<=(?1)a)(b*)", "(?<=\\X)b", "(?<=(?+1)a)(b*)", "(?<=(?R))a", "(?<=(?1))(a*)", "(?<=\\1)(a*)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0166",
                compiles: &[
                    "(?<true>a)(?<false>b)", "(?J)(?<true>a)(?<true>b)", "(?|(?<true>a)|(?<true>b))", "(?<true>a)\\k<true>", "(?<true>a)(?&true)",
                    "(?<true>a)(?(<true>)b)", "(?<false>a)(*scs:(<false>)b)", "(?<true>a)\\g{true}", "(?<true>a)(?<TRUE>b)",
                ],
                refused: &[
                    "\\k<true>", "(?&false)", "(*scs:(<false>)b)", "\\g{false}", "(?<true>a)\\k<TRUE>", "(?<True>a)(?&true)", "(?<FALSE>a)\\g{False}",
                    "(?<true>a)(*scs:(<TRUE>)b)", "(?<true>a)\\k<false>",
                ],
                refused_and_kept_by_relaxed: &[
                    "(?<true>a)(?<true>b)", "(?<false>a)(?<false>b)", "(?P<true>a)(?P<true>b)", "(?'false'a)(?'false'b)", "(?<True>a)(?<True>b)",
                    "(?<TRUE>a)(?<TRUE>b)", "(?<null>a)(?<null>b)", "(?<yes>a)(?<yes>b)", "(?(<true>)b)", "(?<FALSE>a)(?(<false>)b)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0172",
                compiles: &[
                    "\\19999999999999999999", "(a)\\19999999999999999999", "(a)\\29999999999999999999999", "(a)\\100000000000000000000",
                    "(a)\\1999999999", "(a)\\199999999", "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10",
                    "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\1000000000000000000000", "(?(00000000000000000000001)a)(b)", "(?00000000000000000000001)(a)",
                    "(?(VERSION>=1000)a)", "(?(VERSION>=10.1000)a)", "(?(VERSION=0010)a)", "(?(VERSION=00001000)a)", "(?(VERSION>=10.0001)a)",
                    "(?(VERSION=0)a)", "(?(VERSION=0.0)a)", "(?(VERSION=10.47)a|b)", "(?(VERSION>=999.999)a)",
                ],
                refused: &[
                    "(a)\\99999999999999999999", "\\99999999999999999999", "(a)\\999999999", "(a)\\9999999999", "(a)\\g{99999999999999999999}",
                    "(?99999999999999999999)(a)", "(?+99999999999999999999)(a)", "(?1(99999999999999999999))(a)", "(*scs:(99999999999999999999)a)(b)",
                    "(?(99999999999999999999)a)", "(?(VERSION>=99999999999999999999)a)", "(?(VERSION>=1001)a)", "(?(VERSION>=10000)a)",
                    "(?(VERSION>=10.1001)a)", "(?(VERSION>=10.99999999999999999999)a)", "(?(VERSION=10.)a)", "(?(VERSION=)a)",
                ],
                refused_and_kept_by_relaxed: &[
                    "(a)\\g{-99999999999999999999}", "(a)\\g<99999999999999999999>", "(?(R99999999999999999999)a)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0175",
                compiles: &[
                    "(?-)a", "a(?-)b", "(?i-)a", "(?-:a)", "(?i-:a)", "(?x)(?-) a", "(?x-)a b", "(?x)(?x-)a b", "(?xx-)a b", "(?J-)a", "(?n-)(a)",
                    "(?a-)a", "(?aD-)a", "(?(1)(?-)a)(b)", "(?|(?-)a|b)", "(?-)", "(?i-m)a", "(?-i)a", "(?)a",
                ],
                refused: &["(?--)a", "(?i--)a", "(?i-m-)a", "(?- )a"],
                refused_and_kept_by_relaxed: &["(?-)*", "a(?-)+", "(?^-)a", "(?^i-)a", "(?^i-:a)"],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[("(?i-)a", "(?i)a"), ("(?i-:a)", "(?i:a)")],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0176",
                compiles: &[
                    "[A-[:]]", "[A-[:foo]", "[A-[:]b]", "[[:digit:]-]", "[[:digit:]-\\E]", "[[:digit:]a-z]", "[[:digit:]\\-\\d]",
                ],
                refused: &[
                    "[A-[:digit:]]", "[x-[:foo:]]", "[[:foo:]-z]", "[[:digit:]-z]", "[[:digit:]-[:alpha:]]", "[\\d-[:foo:]]", "[A-[.foo.]]",
                ],
                refused_and_kept_by_relaxed: &[
                    "[A-[:foo:]]", "[A-[:^foo:]]", "[^A-[:foo:]]", "[A-[:foo:]", "[A-[::]]", "[A-[:a\\]b:]]", "[A-[:d\\pLigit:]]", "[A\\E-[:foo:]]",
                    "[A-\\E[:foo:]]", "[\\QA\\E-[:foo:]]", "[\\QAB\\E-[:foo:]]", "(?xx)[A - [:foo:]]", "[[:digit:]-\\d]", "[[:digit:]-\\p{L}]",
                    "[[:digit:]-\\p{L}z]", "[^[:digit:]-\\w]", "[[:digit:]\\E-\\d]",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0177",
                compiles: &[
                    "(a)(*scs:(1)b)\\K", "(a\\K)(*scs:(1)(?1))", "(a)(*scs:(1)\\Q\\K\\E)", "(?(?=a)b\\K)", "(?(?=a)b|\\K)", "(*sr:a\\K)", "(?>a\\K)",
                ],
                refused: &["(a)(*scs:(1)(?=\\K))", "(?=a\\K)"],
                refused_and_kept_by_relaxed: &[
                    "(a)(*scs:(1)\\Kb)", "(a)(*scs:(1)a\\K)", "(a)(*scan_substring:(1)\\Kb)", "(a)(*scs:(1)(?:\\Kb))", "(a)(*scs:(1)(b|\\K))",
                    "(?(?=a\\K)b)", "(?(?!a\\K)b)", "(?(?<=a\\K)b)", "(?(?<!a\\K)b)", "(?(*pla:a\\K)b)", "(?(*plb:a\\K)b)", "(?(?C1)(?=a\\K)b)",
                    "(?(?=a(?:b\\K))c)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0178",
                compiles: &[
                    "(?[[\x01]])", "(?[[\x01a]])", "(?[[a\x1f]])", "(?[[^\x7f]])", "(?[ [\x01a-z] & \\p{Lu} ])", "(?[[\x01-\x1f]])", "(?[[a\x11]])",
                ],
                refused: &["(?[[a][\x11]])", "(?[\x01])", "(?[ \x7f ])"],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0179",
                compiles: &["\\c ", "\\cA", "\\c~", "\\c_", "[\\c ]", "\\c\\"],
                refused: &[],
                refused_and_kept_by_relaxed: &[
                    "\\c", "\\c\t", "\\c\n", "\\c\x0b", "\\c\x0c", "\\c\r", "a\\c\tb", "[\\c\t]", "[\\c\n]",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0180",
                compiles: &[
                    "(?<=[[:<:]]*)a", "(?<=a[[:<:]]*+)", "(?<=a[[:<:]]+)", "(?<=a[[:<:]]{2,})", "(?<=a[[:<:]]{300})", "(?<=a[[:<:]]?)",
                    "(?<![[:<:]]*)", "(*plb:a[[:<:]]*)", "(?<=a[[:>:]]?)", "(?<=a[[:>:]]{3})", "[[:<:]]*a", "[[:>:]]+a", "[[:<:]]", "a[[:>:]]",
                    "(?<=(?:[[:<:]]a)?)b",
                ],
                refused: &[
                    "(?<=a[[:>:]]+)", "(?<=a[[:>:]]*)b", "(?<=[[:<:]]a*)", "(?<=(?:[[:<:]]a)*)b",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0181",
                compiles: &[
                    "\\N{U+41}", "\\x{110000}", "\\x{d800}", "\\N{U+41}\\x{10ffff}", "\\x{10ffff}\\N{U+1}", "\\N{U+41}\\x{d7ff}\\x{e000}",
                    "\\x{d800}(?#\\N{U+41})", "\\Q\\N{U+41}\\E\\x{d800}", "(*UCP)\\x{110000}", "(*TURKISH_CASING)a", "(*TURKISH_CASING)\\N{U+41}",
                    "(*TURKISH_CASING)(*UCP)\\x{110000}", "(*NO_JIT)(*UCP)(*TURKISH_CASING)[\\x{110000}]", "(*CASELESS_RESTRICT)\\x{110000}",
                    "(*UTF)(*CASELESS_RESTRICT)a", "(*TURKISH_CASING)(*TURKISH_CASING)a", "(*UTF8)(*UTF8)a", "(*UTF16)(*UTF)a", "(*UTF)(*UTF32)a",
                    "(*UTF8)(*TURKISH_CASING)\\N{U+41}", "(?<n\u{e4}>a)", "(?<n\u{e4}>\\N{U+41})", "(?<n>\u{e4})\\x{110000}",
                    "(?'\u{e9}1'a)\\k'\u{e9}1'",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[
                    "\\N{U+41}\\x{110000}", "\\x{110000}\\N{U+41}", "\\N{U+41}[\\x{d800}]", "[\\x{d800}\\N{U+41}]", "[\\N{U+41}-\\x{110000}]",
                    "\\N{ U+41 }\\o{4177777777}", "(a\\N{U+41}|\\x{d800})", "(?[[\\N{U+41}]+[\\x{d800}]])", "(*TURKISH_CASING)\\x{110000}",
                    "(*TURKISH_CASING)[\\o{20000000000}]", "(*CASELESS_RESTRICT)(*TURKISH_CASING)a", "(*TURKISH_CASING)(*CASELESS_RESTRICT)a",
                    "(*UCP)(*TURKISH_CASING)(*CASELESS_RESTRICT)a", "(*UTF)(*TURKISH_CASING)(*CASELESS_RESTRICT)a", "(*UTF8)(*UTF16)a",
                    "(*UTF32)(*UTF8)a", "(*UTF16)(*ANY)(*UTF32)a", "(?<n\u{e4}>\\x{110000})", "\\x{110000}(?<n\u{e4}>a)", "(?<n\u{e4}>\\x{d800})",
                    "(?P<\u{e9}>a)(?P=\u{e9})\\o{4177777777}", "(?(DEFINE)(?<n\u{e4}>a))\\x{110000}", "(?'n\u{663}'a)[\\x{d800}]",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0182",
                compiles: &[
                    "(*UTF8)\\C", "(*UTF16)\\C", "(*UTF8)(?=\\C)a", "(*UTF8)(?<=a)\\C", "(*UTF8)(?<=(?=\\C)b)a", "(*UTF8)(?<=(?!\\C)b)a",
                    "(*UTF8)(?<=(?*\\C)b)a", "(*UTF8)(?<=a(*ACCEPT)\\C)b", "(*UTF16)(?<=a(*ACCEPT)\\C)b", "(*UTF8)(?<=(?(?=\\C)a|b))c",
                    "(*UTF8)(?<=(?(DEFINE)\\C)a)c", "(*UTF8)(?<=(*scs:(1)\\C)a)(c)", "(*UTF8)(?<=\\Q\\C\\E)c", "(*UTF8)(?<=(?#\\C)a)b",
                    "(*UTF)(?<=\\C)b", "(*UTF32)(?<=a\\C)b", "(*UTF32)(?<=a|\\C\\C)b", "(?<=a\\C)b", "(*UCP)(?<=\\C{3})b",
                ],
                refused: &["(*UTF8)(?<=[\\C])c", "(*UTF8)(?<=\\C+)b", "(?<=\\C*)b"],
                refused_and_kept_by_relaxed: &[
                    "(*UTF8)(?<=a\\C)b", "(*UTF16)(?<=a\\C)b", "(*UTF8)(?<!\\C)b", "(*UTF8)(?<=\\C{0})b", "(*UTF8)(?<=a|\\C)b",
                    "(*UTF8)(?<=(?<=\\C)b)a", "(*UTF8)(?<=(?1))(\\C)", "(*UTF8)(?<=(?1))(a\\C|b)", "(*UTF8)(?<=(?&n))(?<n>\\C)",
                    "(*UTF8)(?<=\\1)(\\C)", "(*UTF8)(?<=(a)(?(1)\\C|b))c", "(*UTF8)(?<=(?>\\C))c", "(*UTF8)(?<=(?|\\C|a))c",
                    "(*UTF8)(?<=(*sr:\\C))c", "(*UTF8)(?<=(?1){0})(\\C)", "(*UTF8)(?<=(?(DEFINE)(\\C))a(?1))c", "(*UTF8)(*UTF)(?<=\\C)b",
                    "(*NO_JIT)(*UTF8)(*UCP)(?<=a\\C)b", "(*UTF8)(*plb:\\C)b", "(*UTF8)(*naplb:\\C)b", "(*UTF8)(?<*\\C)b", "(*UTF16)(?<=(?i)\\C)b",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0183",
                compiles: &[
                    "\\Q.\\E+", "\\Q.\\E{2}", "\\Qa.b\\E+", "\\Q...\\E{2,}?", "\\Q.\\E++", "\\Q.a\\E{1,3}", "\\Q\\.\\E*", "\\Q.\\E\\E+",
                    "\\Q.\\E(?#x)+", "(?x)\\Q.\\E +", "(?<=\\Q.\\E?)b", "(?:\\Qa.\\E|b)*", "\\Q.\\E", "[\\Q.\\E]+", ".+",
                ],
                refused: &["\\Q.\\E+*", "(?<=\\Q.\\E+)b"],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[
                    ("\\Q.\\E+", "\\.+"),
                    ("\\Qa.b\\E+", "a\\.b+"),
                    ("\\Q..\\E{2}", "\\.\\.{2}"),
                    ("\\Q.\\E\\E*?", "\\.*?"),
                    ("\\Qa.\\E(?#x)+", "a\\.+"),
                    ("(\\Q.b\\E*)", "(\\.b*)"),
                ],
                tree: &[
                    ("\\Q.\\E+", "[[[{\"type\":\"piece\",\"atom\":{\"type\":\"escape\",\"kind\":\"shorthand\",\"char\":\".\"},\"quantifier\":{\"type\":\"quantifier\",\"min\":1,\"max\":null,\"greediness\":[]}}]],[]]"),
                    (".+", "[[[{\"type\":\"piece\",\"atom\":\".\",\"quantifier\":{\"type\":\"quantifier\",\"min\":1,\"max\":null,\"greediness\":[]}}]],[]]"),
                ],
            },
            Rows {
                entry: "REGEX-0184",
                compiles: &[
                    "[^]-a-Z]", "[^^-z]", "[\\Q^\\E-z]", "[\\^-z]", "[\\E^a]", "[^^]", "[^]]", "[^-]", "[^-a]", "[^-a-z]", "[^\\E-a-z]",
                    "[^\\Qa\\E-z]",
                ],
                refused: &[
                    "[^-z-a]", "[^-a--]", "[^\\E-a--]", "[^\\Q\\E-z-a]", "[^-\\Qa\\E--]", "[^-\\Qz\\E-a]", "[^-a-\\Q-\\E]", "[^-\\x61--]",
                    "[^-z-\\d]", "[^]", "[^z-a]",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0185",
                compiles: &[
                    "(?<=(?1))(a)", "(?<=(?=(?1(1))))(a)", "(?<=(?(DEFINE)(?1(1)))b)(a)", "(?<=(*ACCEPT)(?1(1)))(a)", "(?1(1))(a)", "(?=(?1(1)))(a)",
                    "(?<=\\g<1>)(a)",
                ],
                refused: &[],
                refused_and_kept_by_relaxed: &[
                    "(?<=(?1(1)))(a)", "(?<!(?1(1)))(a)", "(?<=a(?1(1)))(a)", "(?<=(?R(1)))(a)", "(?<=(?&n(1)))(?<n>a)", "(?<=(?P>n(1)))(?<n>a)",
                    "(?<=(?1(1,1)))(a)", "(?<=b(?1(1)){0})(a)", "(?<=(?2))(a)(b(?1(1)))", "(*plb:(?1(1)))(a)", "(?<*(?1(1)))(a)",
                ],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0186",
                compiles: &[
                    "(?<=(*F)(?<=b+))", "(?<=a(*ACCEPT)(?<=b+))c", "(?<=(*FAIL)(?<!b*))", "(?<=(*F)(?=(?<=b+)))", "(?<=(?:(*F)(?<=b+)))",
                    "(?<=(*F)(?(?<=a*)b))", "(?<=(*F)(?(?<!a*)b|c))", "(?<!(*F)(*plb:b{2,}))", "(?<*(*F)(?<*b+))", "(?<=(*F)(b(?<=c+)))(?1)",
                    "(?<=(*F)(?<=b))", "(?<=(*F)b+)",
                ],
                refused: &[
                    "(*F)(?<=b+)", "(?<=(*F)|(?<=b+))", "(?<=(?:(*F))(?<=b+))", "(?<=(?=(*F)(?<=b+)))", "(?<=(*F)(b(?<=c+)))(?<=(?1))",
                    "(?<=(*COMMIT)(?<=b+))", "(?<=(*F))(?<=b+)", "(?<=(*F)|b+)",
                ],
                refused_and_kept_by_relaxed: &[],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
            Rows {
                entry: "REGEX-0187",
                compiles: &[
                    "(?(?#c)(?<=b))", "(?(?#c)(?=b)a|c)", "(?(?#)(?!b)a)", "(?(?#c)(?#d)(?<!b)a)", "(?(?#c)(?C1)(?=b)a)", "(?(?C1)(?#c)(?=b)a)",
                    "(?(?C1)(?#c)(*plb:b)a)", "(?(?#c)(*pla:b)a)", "(?(?#c)\\E(?=b)a)", "(?(?#c)\\Q\\E(?=b)a)", "(?x)(?(?#c) (?=b)a)",
                    "(?x)(?(?C1) (?=b)a)", "(?x)(?(?C1)#z\n(?=b)a)", "(?<=(?(?#c)(?=a)b))c", "(?(?#c)(?=b)a){2}", "(?(?C1)\\E(?=b)a)",
                ],
                refused: &[
                    "(?(?#c)1)(a)", "(?(?#c)a)", "(?(?#c))", "(?(?#c)", "(?(?#c)(?i)a)", "(?(?#c) (?=b)a)", "(?(?C1) (?=b)a)", "(?(?#c)(?*b)a)",
                    "(?(?#c)(?<=b+)a)", "(?(?#c)DEFINE)a)", "(?(?#c)(?=b)|c|d)",
                ],
                refused_and_kept_by_relaxed: &["(?(?#c)(?=a\\K)b)"],
                accepted_where_pcre2_refuses: &[],
                refused_where_pcre2_compiles: &[],
                same_tree: &[],
                tree: &[],
            },
        ];
        let (rows, wrong) = wrong_rows(&entries);
        assert_eq!(rows, 1027, "the entries hold 1027 rows");
        assert!(wrong.is_empty(), "{} wrong rows:\n{}", wrong.len(), wrong.join("\n"));

        /// The first value under `key`, anywhere in a tree.
        fn first<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
            match value {
                serde_json::Value::Object(map) => map.get(key).or_else(|| map.values().find_map(|v| first(v, key))),
                serde_json::Value::Array(items) => items.iter().find_map(|v| first(v, key)),
                _ => None,
            }
        }
        fn range_of(value: &serde_json::Value) -> Option<&serde_json::Value> {
            match value {
                serde_json::Value::Object(map) if map.get("type").is_some_and(|t| t == "class_range") => Some(value),
                serde_json::Value::Object(map) => map.values().find_map(range_of),
                serde_json::Value::Array(items) => items.iter().find_map(range_of),
                _ => None,
            }
        }
        let trees = |pattern: &str| {
            [None, Some("relaxed")].map(|profile| {
                super::parse_sample_ast_json_with_profile("regex", pattern, profile).expect("regex registered").expect("the text is read")
            })
        };
        // REGEX-0136: an end of a range written as a letter escape is the node the same escape has outside a range.
        for (pattern, start, end) in [
            ("[\\t-z]", serde_json::json!({ "char": "t", "kind": "shorthand", "type": "escape" }), serde_json::json!("z")),
            ("[t-z]", serde_json::json!("t"), serde_json::json!("z")),
            ("[\\a-\\e]", serde_json::json!({ "char": "a", "kind": "shorthand", "type": "escape" }), serde_json::json!({ "char": "e", "kind": "shorthand", "type": "escape" })),
            ("[\\b-\\x20]", serde_json::json!({ "char": "b", "kind": "shorthand", "type": "escape" }), serde_json::json!({ "digits": "20", "kind": "hex", "type": "escape" })),
            ("[\\x09-\\r]", serde_json::json!({ "digits": "09", "kind": "hex", "type": "escape" }), serde_json::json!({ "char": "r", "kind": "shorthand", "type": "escape" })),
            ("[\\!-a]", serde_json::json!("!"), serde_json::json!("a")),
        ] {
            for tree in trees(pattern) {
                let range = range_of(&tree).expect("a range");
                assert_eq!([&range["start"], &range["end"]], [&start, &end], "{pattern}");
            }
        }
        // REGEX-0172: `\19999999999999999999` is the octal escape `\1` and nineteen times `9`, and no reference to a group 0.
        for (pattern, octal) in [("\\19999999999999999999", "1"), ("(a)\\29999999999999999999999", "2"), ("(a)\\100000000000000000000", "100")] {
            for tree in trees(pattern) {
                assert_eq!((first(&tree, "digits"), first(&tree, "index")), (Some(&serde_json::json!(octal)), None), "{pattern}");
            }
        }
        // REGEX-0133: `(?(R)…)` and `(?(R1)…)` test a group of that name where the pattern has one, wherever it stands.
        for (pattern, want) in [
            ("(?<R>b)(?(R&R)a)", serde_json::json!({ "kind": "recursion_named", "name": "R" })),
            ("(?<R>b)(?(R)a)", serde_json::json!("R")),
            ("(?(R)a)(?<R>b)", serde_json::json!("R")),
            ("(b)(?(R)a)", serde_json::json!({ "group": [], "kind": "recursion" })),
            ("(?<R1>b)(?(R1)a)", serde_json::json!("R1")),
            ("(b)(?(R1)a)", serde_json::json!({ "group": 1, "kind": "recursion" })),
            ("(a)(?(R1)b)", serde_json::json!({ "group": 1, "kind": "recursion" })),
            ("(?<R2>b)(?(R2)a)", serde_json::json!("R2")),
            ("(?<R65535>b)(?(R65535)a)", serde_json::json!("R65535")),
            ("((?(R1)a+|(?1)b))", serde_json::json!({ "group": 1, "kind": "recursion" })),
            ("((?(R1)a+|(?1)b))(?<R1>)", serde_json::json!("R1")),
            ("(?|(?<R>a)|(?<R>b))(?(R)c)", serde_json::json!("R")),
        ] {
            for tree in trees(pattern) {
                assert_eq!(first(&tree, "condition"), Some(&want), "{pattern}");
            }
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, ninth slice (ledger `REGEX-0131` and `REGEX-0132`, release 1.1.115): a
    /// group named like a word a condition reads for itself (`R`, `R` with digits, `DEFINE`) is tested by a condition
    /// as PCRE2 tests it. After `R&` every name is a name, and a bare `R` with six or more significant digits is a
    /// name. The first list is what releases 1.1.111 to 1.1.114 refused. The fourth is a recursion test into a numbered
    /// group that does not exist, accepted until release 1.1.121. The last list held a wrong tree until then
    /// (`REGEX-0133`): PCRE2 tests the group named `R` or `R1`, and the parser returned a recursion test.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_a_condition_reads_a_group_named_like_its_own_words() {
        fn condition(value: &serde_json::Value) -> Option<&serde_json::Value> {
            match value {
                serde_json::Value::Object(map) => map.get("condition").or_else(|| map.values().find_map(condition)),
                serde_json::Value::Array(items) => items.iter().find_map(condition),
                _ => None,
            }
        }
        for pattern in [
            r"(?(R&R)a)(?<R>b)", r"(?<R>b)(?(R&R)a)", r"(?(R&R1)a)(?<R1>b)", r"(?<R1>b)(?(R&R1)a)", r"(?<R12>b)(?(R&R12)a)",
            r"(?<DEFINE>b)(?(R&DEFINE)a)", r"(?<R100000>b)(?(R&R100000)a)", r"(?<R100000>b)(?(R100000)a)", r"(?(R100000)a)(?<R100000>b)",
            r"(?<R0100000>b)(?(R0100000)a)", r"(?<R4294967296>b)(?(R4294967296)a)", r"(?<R99999999999999999999>b)(?(R99999999999999999999)a)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it; releases 1.1.111 to 1.1.114 refused it: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed reads it too: {pattern}"
            );
        }
        for pattern in [
            r"(?<VERSION>b)(?(R&VERSION)a)", r"(?<Rx>b)(?(R&Rx)a)", r"(?<R>b)(?(R)a)", r"(?(R)a)(?<R>b)", r"(b)(?(R)a)", r"(?(R)a)",
            r"(?<R1>b)(?(R1)a)", r"(?(R1)a)(?<R1>b)", r"(b)(?(R1)a)", r"(a)(?(R1)b)", r"(?<R2>b)(?(R2)a)", r"(?<R00>b)(?(R00)a)",
            r"(?<R65535>b)(?(R65535)a)", r"(?<R065535>b)(?(R065535)a)", r"(?<R100000x>b)(?(R100000x)a)", r"(?<R>b)(?(<R>)a)", r"(?<R>b)(?('R')a)",
            r"(?<R100000>b)(?(<R100000>)a)", r"(?<DEFINE>b)(?(DEFINE)a)", r"(?<VERSION>b)(?(VERSION)a)", r"(?<VERSION>b)(?(VERSION>=10)a)",
            r"(?<R>b)(?&R)", r"(?<R>b)\k<R>", r"((?(R1)a+|(?1)b))", r"((?(R1)a+|(?1)b))(?<R1>)", r"(?J)(?<R>a)(?<R>b)(?(R)c)",
            r"(?|(?<R>a)|(?<R>b))(?(R)c)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed reads it too: {pattern}"
            );
        }
        for pattern in [
            r"(?(R&)a)", r"(?<R>b)(?(R&)a)", r"(?(R&nope)a)", r"(b)(?(R100000)a)", r"(b)(?(R99999999999999999999)a)", r"(?(R100000x)a)",
            r"(?(VERSION>=x)a)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it: {pattern}");
        }
        for pattern in [
            r"(?(R1)a)", r"(b)(?(R2)a)", r"(b)(?(R65535)a)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (error 115), and so does the parser since 1.1.121: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps its reading: {pattern}"
            );
        }
        for (pattern, want) in [
            (r"(?<R>b)(?(R&R)a)", r#"{"kind":"recursion_named","name":"R"}"#),
            (r"(?<DEFINE>b)(?(R&DEFINE)a)", r#"{"kind":"recursion_named","name":"DEFINE"}"#),
            (r"(?<R1>b)(?(R&R1)a)", r#"{"kind":"recursion_named","name":"R1"}"#), (r"(?<R100000>b)(?(R100000)a)", r#""R100000""#),
            (r"(?(R100000)a)(?<R100000>b)", r#""R100000""#), (r"(?<Rx>b)(?(Rx)a)", r#""Rx""#), (r"(b)(?(R)a)", r#"{"group":[],"kind":"recursion"}"#),
            (r"(b)(?(R1)a)", r#"{"group":1,"kind":"recursion"}"#),
        ] {
            let ast = super::parse_sample_ast_json("regex", pattern).expect("regex registered").unwrap_or_else(|e| panic!("{pattern} parses: {e}"));
            let want: serde_json::Value = serde_json::from_str(want).expect("the expectation is JSON");
            assert_eq!(condition(&ast), Some(&want), "the condition of {pattern}");
        }
        for (pattern, want) in [
            (r"(?<R>b)(?(R)a)", r#""R""#), (r"(?(R)a)(?<R>b)", r#""R""#), (r"(?<R1>b)(?(R1)a)", r#""R1""#),
            (r"((?(R1)a+|(?1)b))(?<R1>)", r#""R1""#),
        ] {
            let ast = super::parse_sample_ast_json("regex", pattern).expect("regex registered").unwrap_or_else(|e| panic!("{pattern} parses: {e}"));
            let want: serde_json::Value = serde_json::from_str(want).expect("the expectation is JSON");
            assert_eq!(condition(&ast), Some(&want), "PCRE2 tests the group of that name, before or after the condition (ledger REGEX-0133, since 1.1.121): {pattern}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, ninth slice (ledger `REGEX-0134` and `REGEX-0135`, release 1.1.115): a
    /// backslash before an underscore is the underscore (the punctuation set lacked that one character, in every
    /// release), and a class range may start or end with a backslash before a whitespace character (the order check
    /// read that endpoint as a lone backslash and refused the range). The first list is what release 1.1.114 refused
    /// under both profiles. The second it refused under the default profile alone: `relaxed` read `\\c_` as the escape
    /// of the letter `c` and an underscore, and keeps that tree. The fifth list is four ranges out of order with an
    /// escaped whitespace end (PCRE2's error 108): the grammar reads them since this release, because its order check
    /// does not read a whitespace endpoint, and the compile-contract validator behind the generated parser refuses
    /// them, so the parser's verdict is PCRE2's, as it was in 1.1.114. The sixth list is what PCRE2 refuses (error 108)
    /// and this release accepts, as 1.1.114 did: a bare whitespace end, which neither the grammar's check nor the
    /// validator reads (ledger `REGEX-0137`). The day one of them does, this test says so.
    /// Release 1.1.117 is that day: the order of a class range is the grammar's whatever its ends, the validator
    /// judges no range, the fifth list is refused by the grammar under both profiles, and the sixth is refused under
    /// the default profile (`REGEX-0137` closed) and read under `relaxed` as before.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_a_backslash_before_an_underscore_or_a_space_is_that_character() {
        fn pattern_value(value: &serde_json::Value) -> Option<&serde_json::Value> {
            match value {
                serde_json::Value::Object(map) => map.get("pattern").or_else(|| map.values().find_map(pattern_value)),
                serde_json::Value::Array(items) => items.iter().find_map(pattern_value),
                _ => None,
            }
        }
        for pattern in [
            r"\_", r"a\_b", r"\_+", r"\_{2}", r"(\_)", r"a|\_", r"[\_]", r"[a\_b]", r"[^\_]", r"[\_-a]", r"[!-\_]", r"[\_-\_]", r"[[:alpha:]\_]",
            r"(?[ [\_] ])", r"(?<=\_)a", r"(?(?=\_)a)", r"\p{L}\_", r"[\ -a]", r"[\ -\ ]", r"[\ -!]", r"[\ -\x21]", r"[\t-\ ]", r"[\x20-\ ]",
            r"[a\ -z]", r"[\ -\ a]", r"(?x)[\ -\ ]", r"(?xx)[\ -a]", r"[\ -~]", r"[\ -\~]", "[\\\t-a]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it; release 1.1.114 refused it: {pattern:?}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed reads it too since release 1.1.115: {pattern:?}"
            );
        }
        for pattern in [
            r"\c_", r"[\c_]", r"\c_a",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it; release 1.1.114 refused it under the default profile: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed reads it too: {pattern}"
            );
        }
        for pattern in [
            r"_", r"[_]", r"\-", r"[\-]", r"\~", r"\x5f", r"\Q\_\E", r"[ -\ ]", r"[\ - ]", r"[ - ]", r"[\ ]", r"[ -a]", r"[\!-a]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed reads it too: {pattern}"
            );
        }
        for pattern in [
            r"[a-\x20]", r"[z-a]", r"[\x21-\x20]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (error 108): {pattern}");
        }
        for pattern in [
            r"[a-\ ]", r"[!-\ ]", r"[\ -\t]", r"[\x21-\ ]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (error 108): {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_err(),
                "relaxed refuses it too, as every release did: {pattern}"
            );
        }
        for pattern in [
            r"[!- ]", r"[~- ]", r"[a- ]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (error 108), and this release does since 1.1.117: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.116: {pattern}"
            );
        }
        for (pattern, profile, want) in [
            (r"\_", None, r#"[[[{"atom":{"char":"_","kind":"shorthand","type":"escape"},"quantifier":[],"type":"piece"}]],[]]"#),
            (r"[\_]", None, r#"[[[{"atom":{"body":[{"char":"_","kind":"shorthand","type":"escape"}],"initial_close":[],"kind":"char_class","negated":[],"type":"atom"},"quantifier":[],"type":"piece"}]],[]]"#),
            (r"\c_", None, r#"[[[{"atom":{"char":"_","kind":"control","type":"escape"},"quantifier":[],"type":"piece"}]],[]]"#),
            (r"\c_", Some("relaxed"), r#"[[[{"atom":{"char":"c","kind":"shorthand","type":"escape"},"quantifier":[],"type":"piece"},{"atom":"_","quantifier":[],"type":"piece"}]],[]]"#),
            (r"[\ -a]", None, r#"[[[{"atom":{"body":[{"end":"a","start":" ","type":"class_range"}],"initial_close":[],"kind":"char_class","negated":[],"type":"atom"},"quantifier":[],"type":"piece"}]],[]]"#),
            (r"[ -a]", None, r#"[[[{"atom":{"body":[{"end":"a","start":" ","type":"class_range"}],"initial_close":[],"kind":"char_class","negated":[],"type":"atom"},"quantifier":[],"type":"piece"}]],[]]"#),
        ] {
            let ast = super::parse_sample_ast_json_with_profile("regex", pattern, profile)
                .expect("regex registered")
                .unwrap_or_else(|e| panic!("{pattern} parses: {e}"));
            let want: serde_json::Value = serde_json::from_str(want).expect("the expectation is JSON");
            assert_eq!(pattern_value(&ast), Some(&want), "the tree of {pattern} under {profile:?}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, eighth slice (ledger `REGEX-0130`, release 1.1.114): two groups of one
    /// name are refused as PCRE2 refuses them (its error 143), unless a branch reset is open around the second or the
    /// option `J` was written before it. A NARROWING of the default profile: `relaxed` reads each as release 1.1.113
    /// did. Since release 1.1.119 the option `J` ends with its group and with `(?-J)` (`REGEX-0165`). The third list, the
    /// number a name stands for under a branch reset and two names for one number, was accepted until release 1.1.121.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_two_groups_of_one_name_are_refused_as_pcre2_refuses_them() {
        for pattern in [
            r"(?<a>x)(?<A>y)", r"(?J)(?<a>x)(?<a>y)", r"(?<a>x)(?J)(?<a>y)", r"(?<a>x)(?J:(?<a>y))", r"(?J:(?<a>x)(?<a>y))", r"((?J)(?<a>x)(?<a>y))",
            r"(?iJ)(?<a>x)(?<a>y)", r"(?J-i)(?<a>x)(?<a>y)", r"(?:(?J)(?<a>x)|(?<a>y))", r"(?|(?<a>x)|(?<a>y))",
            r"(?|(?<a>x)(?<b>y)|(?<a>z)(?<b>w))", r"(?|(?<a>x)|(y))", r"(?|(?<a>x)|(?<a>y)|(?<a>z))", r"(?|(?|(?<a>x)|(?<a>y))|(?<a>z))",
            r"(?|((?<a>x))|((?<a>y)))", r"(?<a>x)(*scs:(<a>)y)", r"(?<a>x)\k<a>", r"(?^J)(?<a>x)(?<a>y)", r"(?xJ)(?<a>x)(?<a>y)",
            r"(?aDJ)(?<a>x)(?<a>y)", r"(?xxJi)(?<a>x)(?<a>y)", r"(?Ji-x:(?<a>x)(?<a>y))", r"(?P<a>x)(?J)(?P<a>y)", r"(?J)(?<a>x)(?-J)(?<b>y)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed reads it too: {pattern}"
            );
        }
        for pattern in [
            r"(?<a>x)(?<a>y)", r"(?<a>x)(?P<a>y)", r"(?<a>x)(?'a'y)", r"(?<a>x)(?(DEFINE)(?<a>y))", r"(?<a>(?<a>x))", r"(?<a>x)|(?<a>y)",
            r"(?<a>x)(?<b>y)(?<a>z)", r"(?<n0>)(?<n1>)(?<n0>)", r"(?n)(?<a>x)(?<a>y)", r"(?|(?<a>x)|(?<a>y))(?<a>z)", r"(?P<x>eks)(?P<x>eccs)",
            r"^(?P<A>a)(?P<A>b)|cd", r"(?<a>abc)(?<a>z)\k<a>()", r"(?|(?'a'aaa)|(?'a'b))(?'a'cccc)\k'a'", r"(?-J)(?<a>x)(?<a>y)",
            r"(?i-J)(?<a>x)(?<a>y)", r"(?i-xJ)(?<a>x)(?<a>y)", r"(?^)(?<a>x)(?<a>y)", r"(?i)(?<a>x)(?<a>y)", r"(?i:(?<a>x)(?<a>y))",
            r"(?J:(?<a>x))(?<a>y)", r"((?J)(?<a>x))(?<a>y)", r"(?J)(?<a>x)(?-J)(?<a>y)", r"(?=(?J))(?<a>x)(?<a>y)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (error 143): {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.113: {pattern}"
            );
        }
        for pattern in [
            r"(?|(?<a>x)|(b)(?<a>y))", r"(?|(?<a>x)(?<a>y)|z)", r"(?|(?<a>x)|(?<b>y))",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (143, 165), and so does the parser since 1.1.121: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps its reading: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3 (ledger `REGEX-0128`, and `REGEX-0129` in part; release 1.1.113):
    /// `\N{U+hex}` is read whole, in a pattern, a class, a range and an extended class, with a blank allowed after `{`
    /// and before `}`; its value is at most 10FFFF and no surrogate. Each accepted text compiles in some mode of some
    /// PCRE2 library (`\N{U+…}` in UTF mode; `\x{110000}` in the 32-bit library without it); each refused text
    /// compiles in none, and `relaxed` reads it as release 1.1.112 did. The third list is a braced hex or octal value
    /// wider than 32 bits outside a class, which releases up to 1.1.117 accepted (`REGEX-0129`, closed by 1.1.118):
    /// refused, and kept by `relaxed`.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_code_point_escape_is_read_whole_and_its_value_is_bounded() {
        for pattern in [
            r"\N{U+41}", r"(*UTF)\N{U+41}", r"\N{ U+41 }", r"\N{U+41 }", "\\N{\tU+41\t}", r"\N{U+0}", r"\N{U+0041}", r"\N{U+10FFFF}", r"\N{U+D7FF}",
            r"\N{U+E000}", r"\N{U+D8000}", r"\N{U+41}+", r"\N{U+41}{2}", r"a\N{U+41}b", r"[\N{U+41}]", r"[\N{ U+41 }]", r"[a\N{U+41}b]",
            r"[^\N{U+41}]", r"[\N{U+41}-\N{U+5A}]", r"[a-\N{U+7A}]", r"[\N{U+41}-z]", r"(?[\N{U+41}])", r"(?[ \N{U+41} | [b] ])",
            r"(?[ [\N{U+41}] + [b] ])", r"\N", r"\N{3}", r"\N{3,}", r"\x{110000}", r"\x{D800}", r"\x{FFFFFFFF}", r"\o{37777777777}", r"[\N{U+41}-A]",
            r"[A-\N{U+5A}]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "a PCRE2 library compiles it: {pattern}");
        }
        for pattern in [
            r"\N{U+110000}", r"\N{U+20FFFF}", r"\N{U+D800}", r"\N{U+DFFF}", r"\N{U+0000D800}", r"[\N{U+110000}]", r"[\N{U+D800}]",
            r"[\N{U+5A}-\N{U+41}]", r"\N{U+}", r"\N{U+zz}", r"\N{U+ 41}", r"\N{U+4 1}", r"\N{u+41}", r"\N{U+41", r"\N{U+41,}", r"\N{name}",
            r"[\N{name}]", r"[\N{4}]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "no PCRE2 library compiles it: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.112: {pattern}"
            );
        }
        for pattern in [r"\x{100000000}", r"\o{40000000000}"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "no PCRE2 library compiles it (error 134): {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.117: {pattern}"
            );
        }
        // The same value as a member of a bracket class was refused under both profiles from release 1.1.113 to
        // 1.1.120: by the class walk of the validator until 1.1.116, by the one refusal of that walk that stayed
        // (`find_class_escape_wider_than_32_bits`) in 1.1.117, and since 1.1.118 by the grammar under the default
        // profile and by that refusal under `relaxed`. Release 1.1.121: that refusal went with the validator, so
        // `relaxed` keeps the value as a member of a class as it keeps it outside one.
        for pattern in [
            r"[\x{100000000}]", r"[\o{40000000000}]", r"[\o{77777777777}]", r"[a\o{77777777777}]", r"[^\x{100000000}]", r"[\x{ 100000000 }]",
            r"(?[[\x{100000000}]])", r"[[:alpha:]\x{100000000}]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "no PCRE2 library compiles it (error 134): {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the value: {pattern}"
            );
        }
        for pattern in [r"[\x{0000000041}]", r"[\o{00000000000101}]", r"[\Q\x{100000000}\E]"] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
        }
        // The range check after the parse read `\N{U+7A}` as the letter N and refused these as descending, under both
        // profiles. It no longer judges a range by such an endpoint (the grammar does), so `relaxed` reads them as well.
        for pattern in [r"[a-\N{U+7A}]", r"[z-\N{U+7A}]"] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it in UTF mode: {pattern}");
            assert!(super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(), "relaxed reads it too: {pattern}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, sixth slice (ledger `REGEX-0126` and `REGEX-0127`, release 1.1.112):
    /// the escapes PCRE2 refuses (ten letters after a backslash; a bare `\o` and `\x`; `\c` at the end or before a
    /// character outside ASCII; `\N{` that opens no quantifier), in an atom and in a class, and a `-` after `(?^`.
    /// Each refused text is PCRE2's error 103, 155, 178, 102, 168, 137 or 194. A NARROWING of the default profile:
    /// `relaxed` reads each as release 1.1.111 did. The third list is what PCRE2 refuses and this release still
    /// accepts: `\N{U+41}` (valid in UTF mode) and a `DEFINE` group with two branches (measured and set aside): the
    /// day one is refused, this test says so.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_escapes_and_option_reset_pcre2_refuses_are_refused_and_kept_under_relaxed() {
        for pattern in [
            r"\cA", r"\c[", r"\x41", r"\x4", r"\x{41}", r"\o{101}", r"\N", r"\N{4}", r"\N{2,3}", r"\N{,3}", r"(*UTF)\N{U+41}", r"[\x41]", r"[\cA]",
            r"[\o{101}]", r"(?[\x41])", r"(?^)a", r"(?^i)a", r"(?^x:a)", r"(?i-x)a", r"(?(DEFINE)a)", r"(?(DEFINE)(?<n>a))(?&n)",
            r"(?(DEFINE)a(b|c))", r"(a)(?(1)b|c)", r"\d", r"[\d]", r"\e", r"(?[\d])", r"(*UTF)[\N{U+00E9}]", r"(*UTF)[\N{U+41}-\N{U+5A}]",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
        }
        for pattern in [
            r"\j", r"\m", r"\q", r"\y", r"\I", r"\J", r"\M", r"\O", r"\T", r"\Y", r"[\j]", r"[\I]", r"[ \j ]", r"\o", r"\oB", r"[\oB]", r"\x",
            r"\xZ", r"[\x]", r"\c", r"a\c", r"\cģ", r"\N{name}", r"\N{,}", r"[\N{4}]", r"(?^-i)a", r"(?^x-i)a", r"[\N{name}]", r"[\N{U+}]",
            r"\N{U+zz}",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.111: {pattern}"
            );
        }
        for pattern in [r"\N{U+41}", r"[\N{U+00E9}]"] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it in UTF mode: {pattern}");
        }
        let two_branches = r"(?(DEFINE)a|b)";
        assert_eq!(parse_sample("regex", two_branches), Some(false), "PCRE2 refuses it (error 154), and so does the parser since 1.1.121");
        assert!(super::parse_sample_detail_with_profile("regex", two_branches, Some("relaxed")).expect("regex registered").is_ok(), "relaxed keeps it");
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, fourth slice (ledger `REGEX-0123` and `REGEX-0124`, release 1.1.111):
    /// the syntax of a group number (no signed zero; zero is the whole pattern in a call and in `(?(R0)` and no group
    /// elsewhere; five significant digits at most), a name in a condition names a group that exists, and `\g` is no
    /// escape of its own. Each refused text is PCRE2's error 115, 126, 161, 157, 219, 142 or 162. A NARROWING of the
    /// default profile: `relaxed` reads each as release 1.1.110 did. That a NUMBERED group exists is not asked yet
    /// (`ENGINE-UNIVERSAL-SERVICES.135`): no text here depends on it.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_group_numbers_and_condition_names_read_as_pcre2_reads_them() {
        for pattern in [
            r"(a)\g{1}", r"\g{1}(a)", r"(a)\g{-1}", r"(a)(\g{-2})", r"\g{+1}(a)", r"\g{01}(a)", r"(a)\g{ 1 }", r"(a)\g1", r"(?0)", r"\g<0>",
            r"\g'0'", r"(?1)(a)", r"(a)(?-1)", r"(?+1)(a)", r"\g<1>(a)", r"(?(1)a)(b)", r"(a)(?(-1)b)", r"(?(+1)a)(b)", r"(?(R)a)", r"(?(R0)b)",
            r"(?(R1)b)(a)", r"(?(DEFINE)a)", r"(?(VERSION>=10.4)a)", r"(?<n>b)(?(n)a)", r"(?(n)a)(?<n>b)", r"(?(<n>)a)(?<n>b)", r"(?<n>b)(?('n')a)",
            r"(?<n>b)(?(R&n)a)", r"(?<R>b)(?(R)a)", r"(?<R1x>b)(?(R1x)a)", r"(?<DEFINE>b)(?(DEFINE)a)", r"(?<VERSION>b)(?(VERSION)a)", r"(?1(1))()",
            r"(a)(?1(-1))", r"[\g]", r"\Qa\g\E", r"(?<n>a)\g{n}", r"(?<n>a)\g<n>",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
        }
        for (pattern, what) in [
            (r"\g{0}", "zero names no group in `\\g{…}`"),
            (r"\g0", "nor in `\\g0`"),
            (r"(a)\g{0}", "nor beside a group"),
            (r"(?(0)a)", "zero names no group in a condition"),
            (r"(?1(1,0))()", "zero in a list of groups to return"),
            (r"(a)\g{-0}", "a relative zero"),
            (r"(a)\g{+0}(b)", "a relative zero"),
            (r"x(?-0)y", "a relative zero"),
            (r"x(?+0)y", "a relative zero"),
            (r"(a)(?(-0)b)", "a relative zero"),
            (r"(a)\g<-0>", "a relative zero"),
            (r"(a)(?1(-0))", "a relative zero in a list"),
            (r"\g6666666666", "above 65535"),
            (r"(?7359162044900582881)", "above 65535"),
            (r"((?(R8000000000)))", "above 65535"),
            (r"(a)\g{123456}", "six significant digits"),
            (r"(?(n)a)", "no group of that name"),
            (r"(?(<n>)a)", "no group of that name"),
            (r"(?('n')a)", "no group of that name"),
            (r"(?(R&n)a)", "no group of that name"),
            (r"(?<n>b)(?(m)a)", "another name"),
            (r"(?<abc>b)(?(ab)a)", "a prefix of a name"),
            (r"(?(Rx)a)", "`Rx` is a name, and no group has it"),
            (r"(?(R1x)a)", "`R1x` is a name"),
            (r"(?(VERSION)a)", "`VERSION` with no operator is a name"),
            (r"^(a)\g", "`\\g` alone"),
            (r"a\gb", "`\\g` before a letter"),
            (r"\g{3", "no closing brace"),
            (r"\g{4df}", "digits, then letters"),
            (r"\g<5fg>", "digits, then letters"),
            (r"\g{A", "no closing brace"),
            (r"\g{}", "nothing in the braces"),
            (r"(a)\g{- 1}", "a blank after the sign"),
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it, {what}: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.110, {what}: {pattern}"
            );
        }
    }

    /// Release 1.1.111: `inner_piece`, the piece of every nested pattern, is `piece` without the unterminated quote
    /// (which runs to the end of the pattern and is a piece of the top level alone). The two rules are written out
    /// in `grammars/regex.ebnf`; this test reads them there and holds them in step, alternative by alternative.
    /// Release 1.1.117: nine alternatives where there were six (a quoted run with its quantifier, a run that means
    /// nothing under the option `x`, and a lookahead with its own tail stand before the atom).
    #[test]
    fn regex_inner_piece_is_piece_without_the_unterminated_quote() {
        let alternatives = regex_rule_alternatives();
        let piece = alternatives("piece");
        let inner = alternatives("inner_piece");
        let expected: Vec<String> = piece.iter().filter(|alternative| !alternative.starts_with("unterminated_quoted_literal")).cloned().collect();
        assert_eq!(piece.len(), 9, "`piece` has nine alternatives: {piece:?}");
        assert_eq!(expected.len(), 8, "one alternative of `piece` is the unterminated quote: {piece:?}");
        assert_eq!(inner, expected, "`inner_piece` is `piece` without the unterminated quote, in the same order");
    }

    /// The alternatives of a rule of `grammars/regex.ebnf`, as its lines write them: the text after `=` on the
    /// rule's own line, then the text after `|` on each line that follows and opens with one.
    fn regex_rule_alternatives() -> impl Fn(&str) -> Vec<String> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../grammars/regex.ebnf");
        let grammar = std::fs::read_to_string(&path).expect("grammars/regex.ebnf is readable");
        move |rule: &str| -> Vec<String> {
            let mut lines = grammar.lines().skip_while(|line| {
                !(line.starts_with(rule) && line[rule.len()..].trim_start().starts_with('='))
            });
            let head = lines.next().unwrap_or_else(|| panic!("the grammar holds no rule `{rule}`"));
            let first = head.split_once('=').expect("a rule line holds `=`").1.trim().to_string();
            std::iter::once(first)
                .chain(lines.take_while(|line| line.trim_start().starts_with('|')).map(|line| line.trim_start()[1..].trim().to_string()))
                .collect()
        }
    }

    /// Release 1.1.117, the speed repair: `real_piece` and `real_inner_piece`, the FIRST piece of a concatenation,
    /// are `piece` and `inner_piece` without the ignored text (an alternative of ignored text alone holds no
    /// concatenation, and the ignored text at an alternative's start has one reader). The four rules are written
    /// out in `grammars/regex.ebnf`; this test reads them there and holds each pair in step.
    #[test]
    fn regex_real_piece_is_piece_without_the_ignored_text() {
        let alternatives = regex_rule_alternatives();
        for (real, whole) in [("real_piece", "piece"), ("real_inner_piece", "inner_piece")] {
            let of_whole = alternatives(whole);
            let expected: Vec<String> = of_whole.iter().filter(|alternative| !alternative.starts_with("ignored_run")).cloned().collect();
            assert_eq!(expected.len() + 1, of_whole.len(), "one alternative of `{whole}` is the ignored text: {of_whole:?}");
            assert_eq!(alternatives(real), expected, "`{real}` is `{whole}` without the ignored text, in the same order");
        }
    }

    /// The same, by what is read: an unterminated `\Q` is accepted at the top level and refused in a group (PCRE2's
    /// error 114), and each other kind of piece reads alike in both places.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_an_unterminated_quote_is_a_piece_of_the_top_level_alone() {
        for pattern in [r"\Q", r"\Qab", r"a\Qb", r"a\Qb|c", r"a|\Qb|c", r"(*UTF)a\Qb", r"\Q(", r"\Qab\E", r"(\Qab\E)", r"(?:\Qa\E+)", r"(?(1)\Qa\E|b)(c)"] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "PCRE2 compiles it: {pattern}");
        }
        for pattern in [r"(\Qab", r"(\Qab)", r"(a\Q)", r"(?:\Q)b", r"(?=\Q)", r"(?(DEFINE)\Q)\Q||", r"(a|\Qb)"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (the group never closes): {pattern}");
        }
        for (top, nested) in [(r"\Qab\E+", r"(?:\Qab\E+)"), ("^", "(?:^)"), (r"\Q\E", r"(?:\Q\E)"), ("(*COMMIT)", "(?:(*COMMIT))"), ("a*", "(?:a*)")] {
            assert_eq!(parse_sample("regex", top), Some(true), "a piece at the top level: {top}");
            assert_eq!(parse_sample("regex", nested), Some(true), "the same piece in a group: {nested}");
        }
        for (top, nested) in [("^*", "(?:^*)"), ("(*COMMIT)+", "(?:(*COMMIT)+)"), (r"\Q\E*", r"(?:\Q\E*)")] {
            assert_eq!(parse_sample("regex", top), Some(false), "refused at the top level: {top}");
            assert_eq!(parse_sample("regex", nested), Some(false), "and in a group: {nested}");
        }
    }

    /// REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, part 3, third slice (ledger `REGEX-0122`, release 1.1.110): PCRE2 nests no
    /// more than 15 levels inside an extended class (its error 207): 14 parentheses may be open around an escape or a
    /// POSIX token, 13 around a nested class. Groups side by side do not count, and neither do the groups and
    /// lookarounds the class stands in. A NARROWING of the default profile: `relaxed` reads a deeper class as 1.1.109 did.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_extended_class_nests_no_deeper_than_pcre2_allows() {
        let around = |open: usize, operand: &str| format!("(?[{}{}{}])", "(".repeat(open), operand, ")".repeat(open));
        for (pattern, what) in [
            (around(14, r"\n"), "14 parentheses around an escape"),
            (around(14, "[:alpha:]"), "14 parentheses around a POSIX token"),
            (around(13, "[a]"), "13 parentheses around a nested class"),
            (around(13, r"\n+[a]"), "13 parentheses around an escape and a nested class"),
            (format!("(?[{}\\n])", "(\\n)+".repeat(40)), "40 groups side by side"),
            (format!("(?=(?={}))", around(14, r"\n")), "the bound's count starts inside the class, not at the lookarounds around it"),
            (format!("{}{}{}", "(".repeat(16), around(14, r"\n"), ")".repeat(16)), "nor at the groups around it"),
            (format!("{}{}", around(14, r"\n"), around(14, r"\n")), "a class that has ended counts for nothing"),
        ] {
            assert_eq!(parse_sample("regex", &pattern), Some(true), "PCRE2 compiles {what}: {pattern}");
        }
        for (pattern, what) in [
            (around(15, r"\n"), "15 parentheses around an escape"),
            (around(15, "[:alpha:]"), "15 parentheses around a POSIX token"),
            (around(14, "[a]"), "14 parentheses around a nested class"),
            (around(14, r"\n+[a]"), "14 parentheses around an escape and a nested class"),
            (around(40, r"\n"), "40 parentheses"),
            (format!("(?={})", around(15, r"\n")), "15 parentheses in a class inside a lookaround"),
        ] {
            assert_eq!(parse_sample("regex", &pattern), Some(false), "PCRE2 error 207 under the default profile, {what}: {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", &pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.109, {what}: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.4.4 (ledger `REGEX-0102`, release 1.1.92): the escape letters PCRE2
    /// forbids as a class member — `\A \B \C \G \K \R \X \Z \z` (unconditional) and `\N` UNLESS
    /// braced (`\N{…}` stays a valid member) — now hard-REJECT at the grammar layer. Encoded three
    /// ways in `grammars/regex.ebnf`: `class_escape_unit` drops `single_byte_escape` (`\C`);
    /// `class_simple_escape_{strict,relaxed}` carry the guards
    /// `!"A" !"B" !"C" !"G" !"K" !"R" !"X" !"Z" !"z" !( "N" !"{" )`; and `A`/`G`/`z` are dropped
    /// from `class_range_literal_escape_letter_strict` (they were reachable as a range ENDPOINT —
    /// e.g. `[\A-x]` / `[\z-\x{FFFF}]` parse via the RANGE path, which the member guards do not
    /// cover). BEHAVIOR-NEUTRAL migration of the escape-in-class half of
    /// `regex_compile_validation.rs::find_invalid_char_class_construct` (the `\N`-unbraced +
    /// `A|B|C|G|K|Q|R|X|Z|z` `read_class_atom` rejects, now deleted): the accept/reject SET is
    /// byte-identical, only the reject source/message moves validator→grammar. Oracle: `pcre2test`
    /// 10.47 (`regex_pcre2_compile_oracle_gate`, byte-identical `2189/1858/285/46`).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_class_escapes_reject_at_the_grammar_layer_pcre2_faithfully() {
        // Escape-in-class the grammar now rejects — member, mid-pattern, and range-endpoint forms.
        // Every one was VALIDATOR-reject (load-bearing) before this slice; pcre2test 10.47 rejects all.
        for pattern in [
            r"[\A]", r"[\B]", r"[\C]", r"[\G]", r"[\K]", r"[\N]", r"[\R]", r"[\X]", r"[\Z]", r"[\z]",
            r"a[\NB]c", r"[a\Kb]", // mid-pattern / mid-class
            r"[\B-x]", r"[a-\B]", r"[\K-x]", // reject letter that is NOT a range-letter → member path
            r"[\A-x]", r"[\G-x]", // reject letter that WAS a range-letter (upper)
            r"[\z-\x{FFFF}]", r"[\A-\x{FFFF}]", // ascending range via the range path (past @validate)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "escape-in-class must reject at the grammar layer: {pattern}"
            );
        }
        // Controls that MUST stay valid: legal class shorthands / c-escapes, braced `\N{…}`, the
        // lowercase / non-reject letters kept as literal transport, and ascending literal ranges.
        for pattern in [
            r"[\b]", r"[\d]", r"[\D]", r"[\w]", r"[\s]", r"[\n]", r"[\t]", r"[\a]", r"[\e]",
            r"[\g]", r"[\k]", r"[\r]", r"[\x41]", // lowercase non-reject letters + hex escape
            r"[\N{U+00E9}]",                      // `\N{U+hex}` stays valid (PCRE2 compiles it in UTF mode)
            r"(*UTF)[\N{U+00E9}]",
            r"[\pL]",                             // property escape
            r"[\a-x]", r"[\g-x]", r"[abc]",       // ascending ranges + a plain class
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a valid class member / range must accept: {pattern}"
            );
        }
        // Release 1.1.112 (ledger `REGEX-0126`): this list of controls held `[\j]` and `[\I-x]` as valid. PCRE2
        // refuses both (its error 103: `j` and `I` are no escape), and so does the default profile now; `relaxed`
        // reads them as before. The same list held `[\N{U+00E9}]`, which is what caught a candidate of that
        // release refusing `\N{U+hex}` in a class.
        for pattern in [r"[\j]", r"[\I-x]"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "PCRE2 refuses it (error 103): {pattern}");
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered").is_ok(),
                "relaxed keeps the reading of 1.1.111: {pattern}"
            );
        }
        // Pattern-BODY context is untouched — these escapes are valid OUTSIDE a class and must
        // still accept (the migration only guards the class-member / class-range paths).
        for pattern in [r"\C", r"\B", r"\K", r"\N", r"\Nx", r"\A", r"\Z", r"\z"] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "escape must stay valid in pattern-body context: {pattern}"
            );
        }
        // The rejects are PCRE2-invalid in BOTH profiles (not a relaxed opt-out): relaxed rejects too.
        for pattern in [r"[\B]", r"[\C]", r"[\K]", r"[\N]", r"[\z]", r"[\A-x]"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject escape-in-class: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.4.2 (ledger `REGEX-0103`, release 1.1.93): `\k` shape + `\k`/capture-group
    /// NAME charset + NAME length ≤ 128 are grammar-owned. Encoded three ways in `grammars/regex.ebnf`:
    /// (1) `name` (`:528`) bounds the continue run `{0,127}` ⇒ ≤ 128 code-points (RGX is Unicode-only, so
    /// the faithful unit is CODE POINTS — PCRE2's 32-bit code-unit err 148 "subpattern name is too long
    /// (maximum 128 code units)"; the deleted validator used 8-bit BYTE `name.len()`); (2) `\k` is ALWAYS
    /// a named-backreference introducer — `!"k"` on `simple_escape` + `'k'` dropped from
    /// `simple_escape_letter_strict` (the `.4.1` `\p`/`\P` precedent), so a bare `\k`/`\kabc` (err 169) or
    /// empty `\k''`/`\k<>`/`\k{}` (err 162) has no rule ⇒ hard-REJECT; (3) the missing `\k'name'` quote
    /// branch was added to `backreference`, so all three delimited forms are proper backreferences.
    /// MIGRATED `regex_compile_validation.rs::find_invalid_named_escape_or_group_name` (+ its 5 exclusive
    /// helpers + `PCRE2_MAX_NAME_SIZE`, now deleted) into the EBNF (single source of truth). Oracle:
    /// `pcre2test` 10.47.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_named_names_reject_at_the_grammar_layer_pcre2_faithfully() {
        let n129 = "a".repeat(129); // 129-char name: PCRE2 err 148 in EVERY name position
        let n128 = "a".repeat(128); // 128-char name: the accepted boundary
        // Malformed `\k` (shape) + over-length names the grammar now rejects. Every one was
        // VALIDATOR-reject (load-bearing) before this slice; `pcre2test` 10.47 rejects all.
        let rejects = [
            // `\k` shape: bare / no-delimiter / empty-name (err 169 / 162)
            r"\k".to_string(),
            r"\kabc".to_string(),
            r"\k''".to_string(),
            r"\k<>".to_string(),
            r"\k{}".to_string(),
            // over-length capture DEFINITIONS (err 148) — all three delimiter forms
            format!("(?<{n129}>x)"),
            format!("(?'{n129}'x)"),
            format!("(?P<{n129}>x)"),
            // over-length `\k` REFERENCES (err 148) — all three delimiter forms, group defined
            format!("(?<n>a)\\k<{n129}>"),
            format!("(?<n>a)\\k'{n129}'"),
            format!("(?<n>a)\\k{{{n129}}}"),
        ];
        for pattern in &rejects {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "malformed/over-length name must reject at the grammar layer: {pattern:?}"
            );
        }
        // Controls that MUST stay valid (grammar-accept AND `pcre2test` 10.47-accept): the three valid
        // `\k` delimiter forms over a defined group, valid capture definitions, and the 128-char boundary.
        let accepts = [
            r"(?<n>a)\k<n>".to_string(),
            r"(?<n>a)\k'n'".to_string(),
            r"(?<n>a)\k{n}".to_string(),
            r"(?<name>x)".to_string(),
            r"(?'name'x)".to_string(),
            r"(?P<name>x)".to_string(),
            format!("(?<{n128}>x)"),
            format!("(?<n>a)\\k<{}>", "n".repeat(1)),
        ];
        for pattern in &accepts {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a valid `\\k` reference / capture name must accept: {pattern:?}"
            );
        }
        // The malformed-`\k` rejects are PCRE2-invalid in BOTH profiles (not a relaxed opt-out).
        for pattern in [r"\k", r"\kabc", r"\k''", r"\k<>", r"\k{}"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject malformed `\\k`: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.4.7 (`.4.7.a`): a NAMED scan-substring capture reference
    /// (`(*scs:(<name>))` / `(*scs:('name'))`) that references a name defined NOWHERE in the
    /// pattern now rejects at the GRAMMAR (a whole-input `phase: final` gate on
    /// `scs_capture_name` against the `regex_defined_capture_name` inventory — the second
    /// consumer of the FINAL-PHASE-PREDICATE primitive). Every reject here was
    /// `validate_scan_substring_capture_refs`'s NAMED branch (load-bearing) before this slice;
    /// its named handling is DELETED (behavior-neutral migration). Forward references are LEGAL
    /// (definition may appear later). Oracle: `pcre2test` 10.47 (err 115 only when undefined).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_scan_substring_named_refs_reject_at_the_grammar_layer_pcre2_faithfully() {
        // Undefined named scs references — PCRE2 err 115. Both delimiter forms (`<>` / `''`),
        // alone and mixed into a multi-item list with valid numeric refs (the whole list rejects
        // on the undefined name). `()()` supplies the two groups that make `1,2` numeric-valid,
        // isolating the rejection to the named `'XYZ'` item.
        let rejects = [
            "(*scs:(<name>)a)",
            "(*scs:('name')a)",
            "(*scs:(<name>)a|b)",
            "()()(*scs:(1,2,'XYZ'))",
        ];
        for pattern in rejects {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "undefined named scan_substring reference must reject at the grammar layer: {pattern:?}"
            );
        }
        // Valid: a named reference to a group defined LATER (forward, err-115-free), a named
        // reference to a prior group, all three definition delimiters (`(?<>`, `(?'`, `(?P<`),
        // and a mixed numeric+named list where both are defined.
        let accepts = [
            "(*scs:(<name>)a)(?<name>a)",
            "(*scs:('name')a)(?<name>a)",
            "(?<name>a)(*scs:(<name>)b)",
            "(?'name'a)(*scs:(<name>)b)",
            "(?P<name>a)(*scs:(<name>)b)",
            "(?<name>a)(*scs:(1,<name>)b)",
        ];
        for pattern in accepts {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a defined (forward or backward) named scan_substring reference must accept: {pattern:?}"
            );
        }
        // The undefined-name rejects are PCRE2-invalid in BOTH profiles (not a relaxed opt-out).
        for pattern in ["(*scs:(<name>)a)", "(*scs:('name')a)"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject an undefined named scan_substring reference: {pattern}"
            );
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.161` (ledgers `VHDL-0010`, `RTL-CE-0002`, `JSON-0001`): a comment between two tokens, or as
    /// the last thing of the text, is read exactly where the grammar declares it. Through regex release 1.1.120 every
    /// generated parser skipped `#`, `//` and `/* */`, whatever its language.
    #[test]
    fn each_parser_skips_the_comments_of_its_grammar_and_no_other() {
        // A comment's text is no expression: `1 -- x` is one, with two signs, in a language without that comment.
        const MARKS: [(&str, &str); 4] = [("#", "# @ ?\n"), ("//", "// @ ?\n"), ("/*", "/* @ ? */"), ("--", "-- @ ?\n")];
        // Per grammar: a text in two halves, and the marks that start a comment in it.
        let table: &[(&str, &str, &str, &[&str])] = &[
            ("json", "[1, ", "2]", &[]),
            ("vhdl", "entity e is ", "end entity;", &["/*", "--"]),
            ("systemverilog", "module m ", "; endmodule", &["//", "/*"]),
            ("rtl_frontend", "module m ", "; endmodule", &["//", "/*"]),
            ("rtl_const_expr", "(1 ", "+ a)", &["//", "/*"]),
            ("return_annotation", "-> {a ", ": $1}", &["#", "//", "/*"]),
            ("semantic_annotation", "@x: {a ", ": 1}", &[]),
        ];
        let mut read = 0;
        for (grammar, before, after, own) in table {
            let Some(plain) = parse_sample(grammar, &format!("{before}{after}")) else {
                continue; // this build has no such parser
            };
            assert!(plain, "{grammar}: the text without a comment");
            for (mark, comment) in MARKS {
                let wanted = own.contains(&mark);
                let last = comment.trim_end();
                for text in [
                    format!("{before}{comment}{after}"),
                    format!("{before}{after} {comment}"),
                    format!("{before}{after} {last}"),
                ] {
                    assert_eq!(parse_sample(grammar, &text), Some(wanted), "{grammar}: {text:?}");
                    read += 1;
                }
            }
            assert_eq!(parse_sample(grammar, &format!("{before}{after} /* x")), Some(false), "{grammar}: a comment without its end");
        }
        assert!(read > 0 || !cfg!(has_generated_vhdl_parser), "no parser was read");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.165` (ledgers `RTL-CE-0003`, `VHDL-0013`): where a comment opens and a rule asks for a token,
    /// the token takes the bytes only if it reads the comment's whole opening. `/` does not read `/*` or `//`, so a comment in
    /// front of the division is skipped; through `rtl_const_expr` 1.0.3 and VHDL 1.0.10 those texts were refused at the comment.
    #[test]
    fn a_comment_in_front_of_a_token_that_begins_like_it_is_skipped() {
        let table: &[(&str, &str, bool)] = &[
            ("rtl_const_expr", "1 /* c */ + 2", true),
            ("rtl_const_expr", "1 /* c */ / 2", true),
            ("rtl_const_expr", "1 // c\n/ 2", true),
            ("rtl_const_expr", "1 / /* c */ 2", true),
            ("rtl_const_expr", "1 /* c", false),
            ("rtl_const_expr", "1 /* c */ /", false),
            ("vhdl", "package p is constant c : t := a /* x */ / b; end;", true),
            ("vhdl", "package p is constant c : t := a /* x */ + b; end;", true),
            ("vhdl", "package p is constant c : t := a / /* x */ b; end;", true),
        ];
        let mut read = 0;
        for (grammar, text, wanted) in table {
            let Some(verdict) = parse_sample(grammar, text) else {
                continue; // this build has no such parser
            };
            assert_eq!(verdict, *wanted, "{grammar}: {text:?}");
            read += 1;
        }
        assert!(read > 0 || !cfg!(has_generated_vhdl_parser), "no parser was read");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.161`: the code points that `@character_spellings` of `grammars/regex.ebnf` gives to the ends of a
    /// class range, read through the order check, whose verdict shows them. Each spelling stands against its own value
    /// and the one below it.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_range_ends_have_the_value_that_the_grammar_spells() {
        for (spelling, value) in [
            ("\\x{41}", 0x41), ("\\x{ 41 }", 0x41), ("\\o{101}", 0x41), ("\\N{U+41}", 0x41), ("\\x41", 0x41), ("\\101", 0x41),
            ("\\cA", 1), ("\\ca", 1), ("\\c?", 0x7f), ("\\a", 7), ("\\b", 8), ("\\t", 9), ("\\n", 10), ("\\f", 12), ("\\r", 13),
            ("\\e", 27), ("\\\\", 0x5c), ("\\]", 0x5d), ("\\.", 0x2e), ("A", 0x41), ("\u{e9}", 0xe9), ("\u{1F600}", 0x1F600),
        ] {
            let at = format!("[\\x{{{value:x}}}-{spelling}]");
            assert_eq!(parse_sample("regex", &at), Some(true), "{at}");
            let above = format!("[\\x{{{:x}}}-{spelling}]", value + 1);
            assert_eq!(parse_sample("regex", &above), Some(false), "{above}");
        }
        // A bare `\o` is refused by PCRE2 and is the letter `o` under `relaxed`, at the end of a range as anywhere else.
        for (pattern, relaxed) in [("[a-\\o]", true), ("[\\o-z]", true), ("[\\o-\\o]", true), ("[p-\\o]", false), ("[\\o-n]", false)] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "{pattern}");
            let verdict = super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")).expect("regex registered");
            assert_eq!(verdict.is_ok(), relaxed, "{pattern} under relaxed");
        }
    }

    /// REGEX-PCRE2-FIDELITY.4.7.b (ledger `REGEX-0113`, release bump): a RELATIVE scan-substring
    /// capture reference of value zero (`(*scs:(+0))` / `(*scs:(-0))`, including leading-zero forms)
    /// is PCRE2 err 126 ("a relative value of zero is not allowed") and now REJECTS through the full
    /// pipeline. This FIXES a pre-existing accepts-invalid: the released validator resolved `+0` to
    /// `prior_count` and `-0` to `prior_count + 1` (both in range) and ACCEPTED them (confirmed on
    /// the live pipeline via `parseability_probe`). Since release 1.1.119 the default profile's grammar reads
    /// the numbers of the list, zeros included. Oracle: `pcre2test` 10.47 err 126.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_scan_substring_relative_zero_refs_reject_pcre2_faithfully() {
        // `+0` needs 1 prior group (resolved = prior_count, in range pre-fix); `-0` needs a trailing
        // group too (resolved = prior_count+1). These ACCEPTED before the fix — they now reject.
        let rejects = [
            "()(*scs:(+0)a)",
            "()(*scs:(-0)a)()",
            "()(*scs:(+00)a)",
            "()(*scs:(1,+0)a)",
        ];
        for pattern in rejects {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "a relative-zero scan_substring reference must reject: {pattern:?}"
            );
        }
        // Regression guard: valid relative/absolute numeric refs (nonzero) still ACCEPT.
        let accepts = [
            "(*scs:(+1)a)(b)", // forward +1, one group AT-OR-AFTER (resolved = prior+1 = 1 = full)
            "(a)(*scs:(-1)x)", // backward -1, prior=1
            "(a)(*scs:(1)x)",  // absolute 1
            "(a)(*scs:(01)x)", // leading-zero absolute => 1
        ];
        for pattern in accepts {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a valid nonzero numeric scan_substring reference must still accept: {pattern:?}"
            );
        }
        // `relaxed` checks a group NAME and no group NUMBER, in every construct alike. Through release 1.1.120 a checker
        // outside the grammar refused the number in `(*scs:…)` alone.
        for pattern in ["()(*scs:(+0)a)", "(*scs:(5)a)", "(?+0)", "(?5)", "\\g{5}", "(?(5)a)", "()(?1(5))"] {
            assert_eq!(parse_sample("regex", pattern), Some(false), "the default profile checks the number: {pattern}");
            assert_eq!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed")),
                Some(Ok(())),
                "relaxed checks no group number: {pattern}"
            );
        }
        for pattern in ["(*scs:(<x>)a)", "(?&x)", "\\k<x>", "()(?1(<x>))"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed checks a group name: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.4.3 (ledger `REGEX-0104`, release 1.1.94): the counted-quantifier
    /// `{n,m}` min>max ORDER reject (PCRE2 err 104 "numbers out of order in {} quantifier") is now
    /// grammar-owned. The `{n,m}` range form is a dedicated `counted_quantifier_range` rule
    /// (`grammars/regex.ebnf`) gated by the general RULE-SPAN `value_compare` `@predicate`
    /// (`[$1, le, $5]` phase:post — a cross-capture value comparison of the two bound captures,
    /// decimal-integer numeric via `compare_values` so `{05,4}` = 5>4 rejects while `{05,5}` = 5≤5
    /// accepts). A `post` rejection is BACKTRACKABLE, so a min>max range loses its branch, no other
    /// body branch fully-consumes the brace, and the `literal_open_brace` guard blocks the literal
    /// fallback ⇒ whole-pattern REJECT. MIGRATED `regex_compile_validation.rs::find_invalid_counted_quantifier`
    /// + `validate_counted_quantifier_body` (both deleted) into the EBNF (single source of truth).
    /// Oracle: `pcre2test` 10.47.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_counted_quantifier_order_rejects_at_the_grammar_layer_pcre2_faithfully() {
        // min>max out-of-order forms the grammar now rejects. Every one was VALIDATOR-reject
        // (load-bearing) before this slice; `pcre2test` 10.47 rejects all with err 104. Includes the
        // tab-spaced form (tab is quantifier whitespace) and a leading-zero operand (numeric, not
        // lexical — `{05,4}` = 5>4 rejects where a lexical compare of "05" < "4" would spuriously pass).
        let rejects = ["x{5,4}", "a{5,2}", "a{\t5\t,\t2\t}", "a{ 5 , 2 }", "a{05,4}", "a{10,2}"];
        for pattern in rejects {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "min>max counted quantifier must reject at the grammar layer: {pattern:?}"
            );
        }
        // Controls that MUST stay valid (grammar-accept AND `pcre2test` 10.47-accept): min≤max ranges
        // (incl. equal bounds and a leading-zero operand), the open-max `{n,}` and no-min `{,m}` forms,
        // the single `{n}` form, and the newline-brace LITERAL (`\n` makes the brace a literal, not a
        // quantifier, so no order check applies — PCRE2 compiles it clean).
        let accepts = [
            "a{4,5}", "a{5,5}", "a{05,5}", "a{0,65535}", "a{5,}", "a{,5}", "a{5}", "a{\n5,2\n}",
        ];
        for pattern in accepts {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a valid (min≤max / open / literal-brace) counted quantifier must accept: {pattern:?}"
            );
        }
        // The min>max rejects are PCRE2-invalid in BOTH profiles (not a relaxed opt-out).
        for pattern in ["x{5,4}", "a{\t5\t,\t2\t}", "a{05,4}"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject min>max counted quantifier: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.4.5.a (`PGEN-REGEX-PCRE2-0031`): a class RANGE whose right endpoint begins
    /// with `[` (or `||`) inside a NORMAL class was accepts-invalid. `scan_char_class`'s two range
    /// branches gated range detection on `!dash_starts_alt_extended_class_operator`, which suppressed the
    /// range whenever the char after `-` was `[` or `||` — a guard for PCRE2's ALTERNATE extended-class
    /// syntax `(?[...])`, but `scan_char_class` runs ONLY on normal classes, where `-[` / `-||` is always
    /// a range. The guard is removed from both branches and `read_substantive_class_atom` now classifies a
    /// `[:..:]` / `[...]` / `[=..=]` right endpoint NON-LITERAL. Grammar unchanged (the class-range family
    /// stays validator-owned pending the `.4.5.b`/`.4.5.c` migration); this fixes an existing mis-scoped
    /// check. Oracle: `pcre2test` 10.47 (err 150 nonliteral endpoint / err 108 descending).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_class_range_bracket_endpoint_rejects_pcre2_faithfully() {
        // Right endpoint is a NON-LITERAL bracket token (posix/collating/equivalence): reject err 150,
        // regardless of order (`[!-[:alpha:]]` is ascending `!` < `[` but the endpoint is nonliteral).
        // Plus literal `[`/`|` descending ranges: reject err 108. All were accepts-invalid before.
        let rejects = [
            "[x-[:alpha:]]",
            "[a-[:digit:]]",
            "[a-[.-.]]",
            "[!-[:alpha:]]",
            "[!-[.a.]]",
            "[!-[=a=]]",
            "[a-[b]]",
            "[z-[a]]",
            "[a-[]",
            "[~-||]",
            "[}-||]",
            "[\\d-[z]]", // NON-LITERAL left endpoint to a `[` right — the guard formerly hid this reject.
            "[\\d-||z]",
        ];
        for pattern in rejects {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "invalid `-[`/`-||` class range must reject: {pattern:?}"
            );
        }
        // Controls that MUST stay valid (grammar-accept AND `pcre2test` 10.47-accept): ascending literal
        // `-[` / `-||` ranges (`[` = 0x5B, `|` = 0x7C), leading-dash carve-outs, and a plain range. `[!-[]`
        // is the case that MASKED the bug (both endpoints ascending literals, always accepted).
        let accepts = [
            "[!-[]", "[+-[]", "[Z-[]", "[[-a]", "[--[]", "[a-||b]", "[|-||]", "[a-z]", "[a-]", "[-a]",
        ];
        for pattern in accepts {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a valid ascending / literal-dash class range must accept: {pattern:?}"
            );
        }
        // The class-range validity check is structural (not profile-gated), so relaxed rejects too.
        for pattern in ["[x-[:alpha:]]", "[a-[b]]", "[~-||]"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject invalid `-[`/`-||` class range: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.3.19: a stray `\E` (an unmatched end-of-quote) is PCRE2 zero-width
    /// and — unlike an anchor (opaque, `.3.13`) — TRANSPARENT to a quantifier. A quantifier
    /// binds THROUGH the stray `\E` to the preceding repeatable atom (`a\E*` = `a*`), but is
    /// err 109 "quantifier does not follow a repeatable item" when no repeatable predecessor is
    /// reachable through elision — nothing before it, or an anchor / group-open / alternation
    /// edge blocks it. Encoded structurally: stray `\E` is a non-quantifiable `zero_width`
    /// piece (dropped from `simple_escape_letter_strict`); the `piece` ABSORPTION branch
    /// `atom zero_width+ quantifier` lets a quantifier reach through it, the `\E`s elided.
    /// Oracle: `pcre2test` 10.47 (44-cell map). Empty-`\Q\E`-quantified is spun out to `.3.23`
    /// (the `\Q`-as-`simple_escape` / unterminated-`\Q...\E` entanglement).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_stray_end_quote_quantifier_binds_through_pcre2_faithfully() {
        // Quantifier with NO repeatable predecessor reachable through elision: REJECT (err 109).
        for pattern in [
            "\\E*", "\\E+", "\\E?", "\\E{2}", "\\E{2,}", "\\E{2,3}", "\\E{,2}", // bare stray \E + quantifier
            "\\E\\E*",              // two stray \E — still no repeatable predecessor
            "^\\E*", "\\A\\E*",     // an anchor precedes: non-repeatable, blocks the bind
            "a^\\E*",              // `a` precedes but the immediate predecessor after eliding \E is `^`
            "(\\E*)",              // group-open edge resets the predecessor
            "|\\E*", "a|\\E*", "(a|\\E*)", // alternation edge resets the predecessor
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "stray-\\E quantifier with no repeatable predecessor must reject: {pattern}"
            );
        }
        // Quantifier binds THROUGH the transparent stray \E to the preceding repeatable atom: ACCEPT.
        for pattern in [
            "a\\E*", "a\\E\\E*", "ab\\E*", "\\Qa\\E\\E*", // <atom> \E+ <quantifier>
            "\\Ea*", "\\E\\Ea*",                          // leading stray \E then a quantified real atom
            "()\\E*", "(a)\\E*", "(?:)\\E*", "(a|b)\\E*", // a group is a repeatable atom
            "^\\Ea*", "\\E|a*",                          // anchor / alternation-left then a quantified atom
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "stray-\\E-transparent quantifier binding must accept: {pattern}"
            );
        }
        // Bare stray \E and non-quantifier braces (not a bound quantifier): ACCEPT (unchanged).
        for pattern in ["\\E", "\\Ea", "a\\E", "\\E{a}", "\\E{", "(\\E)*", "(\\E\\E)*"] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "stray \\E without a bound quantifier must accept: {pattern}"
            );
        }
        // REGEX-PCRE2-FIDELITY.3.23 CLOSED the empty-`\Q\E`-quantified divergence: `\Q\E*` now
        // REJECTS err-109-faithfully (empty `\Q\E` joined `zero_width`). The full family is pinned
        // by `regex_quoted_literal_model_pcre2_faithfully` below.
        assert_eq!(parse_sample("regex", "\\Q\\E*"), Some(false));
        // The tightening applies in BOTH profiles (quantifier-target validity is not a relaxed
        // concern — the `.3.13` precedent). `parse_sample_detail_with_profile` is the
        // profile-routing verdict API for regex.
        assert!(
            super::parse_sample_detail_with_profile("regex", "\\E*", Some("relaxed"))
                .expect("regex registered")
                .is_err(),
            "relaxed must also reject a quantified stray \\E"
        );
        // Relaxed still re-admits the .3.1 fidelity letters (regression guard for the
        // simple_escape strict-set edit that dropped `E`).
        assert!(
            super::parse_sample_detail_with_profile("regex", "\\u", Some("relaxed"))
                .expect("regex registered")
                .is_ok(),
            "relaxed must still re-admit \\u"
        );
    }

    /// REGEX-PCRE2-FIDELITY.3.14: verb/start-option argument SHAPES reject at the GRAMMAR layer
    /// (name-class-conditional `directive_named` branches; the matching
    /// `find_invalid_verb_construct` shape checks were removed from the compile contract).
    /// PCRE2 10.47 oracle (`pcre2test`, 2026-07-07): MARK — named or `(*:...)` shorthand —
    /// REQUIRES a non-empty `:`-payload (err 166); the other 7 verbs take an OPTIONAL
    /// `:`-payload only (`=` is err 160); the 4 LIMIT_* start options REQUIRE `=digits`
    /// (bare/empty/non-digit forms are err 160 — ledger REGEX-0089: PGEN wrongly accepted
    /// bare `(*LIMIT_HEAP)` and `=digits` on non-LIMIT options like `(*UTF=5)`); every other
    /// start option is BARE-only (err 160 otherwise).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_verb_argument_shapes_reject_at_the_grammar_layer_pcre2_faithfully() {
        // Invalid argument shapes: REJECT (PCRE2 err 166 / err 160).
        for pattern in [
            "(*:)", "(*MARK)", "(*MARK:)", // MARK without its required non-empty argument
            "(*MARK=x)", "(*MARK=)", // MARK never takes `=`
            "(*PRUNE=)", "(*PRUNE=x)", "(*SKIP=)", "(*SKIP=x)", "(*THEN=x)", "(*COMMIT=x)",
            "(*ACCEPT=x)", "(*FAIL=x)", // verbs are `:`-suffix only
            "(*UTF:x)", "(*UTF=5)", "(*UTF=)", "(*CR=5)",
            "(*TURKISH_CASING=5)", // non-LIMIT start options are bare-only (REGEX-0089)
            "(*LIMIT_HEAP)", // LIMIT_* requires `=digits` (REGEX-0089)
            "(*LIMIT_HEAP=)", "(*LIMIT_HEAP=abc)", "(*LIMIT_HEAP=5x)", "(*LIMIT_HEAP:5)",
            "a(*LIMIT_HEAP=500)", "(*FAIL)(*LIMIT_HEAP=5)a", // `=`-form position (REGEX-0090)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "invalid verb/start-option argument shape must reject: {pattern}"
            );
        }
        // Valid shapes: ACCEPT (all oracle-verified).
        for pattern in [
            "(*:x)", "(*:name)", "(*MARK:x)", // MARK with a non-empty argument
            "(*PRUNE)", "(*PRUNE:)", "(*PRUNE:x)", "(*SKIP)", "(*SKIP:)", "(*SKIP:x)",
            "(*THEN)", "(*THEN:x)", "(*COMMIT)", "(*COMMIT:x)", "(*ACCEPT)", "(*ACCEPT:x)",
            "(*F)", "(*F:x)", "(*FAIL)", "(*FAIL:x)", // verbs: optional `:`-payload, empty OK
            "(*UTF)", "(*UCP)", "(*NOTEMPTY_ATSTART)", "(*BSR_ANYCRLF)", "(*NUL)",
            "(*NO_DOTSTAR_ANCHOR)", "(*CASELESS_RESTRICT)", // bare start options
            "(*LIMIT_HEAP=500)", "(*LIMIT_MATCH=1000)", "(*LIMIT_DEPTH=10)",
            "(*LIMIT_RECURSION=10)", "(*LIMIT_HEAP=0)", // LIMIT_* with the required digits
            "(*LIMIT_HEAP=500)a", "(*LIMIT_MATCH=10)(*UCP)a", // start-option prefix then pattern
            "(*UTF)(*UCP)a", "a(*PRUNE:x)b", "(*MARK:x)(*FAIL)a", // verbs are position-free
            "(*ACCEPT)+", "(*ACCEPT:x)+", // only ACCEPT quantifies (grammar-owned since .3.20)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "valid verb/start-option argument shape must accept: {pattern}"
            );
        }
        // The tightening applies in BOTH profiles: the relaxed catch-all's recognized-name
        // exclusion guard keeps the strict shapes authoritative under `relaxed` too.
        // (`parse_sample_detail_with_profile` is the profile-routing verdict API for regex;
        // `parse_sample_with_profile` threads profiles only for systemverilog.)
        for pattern in ["(*:)", "(*MARK)", "(*SKIP=)", "(*UTF=5)", "(*LIMIT_HEAP)", "(*F=x)"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject the invalid recognized-name shape: {pattern}"
            );
        }
        // Relaxed still re-admits UNRECOGNIZED names with any suffix shape (the catch-all
        // surface is unchanged for extended spellings, including strict-name extensions).
        for pattern in ["(*FOO)", "(*FOO=x)", "(*FOO:x)", "(*SKIPX)", "(*LIMIT_HEAPX=5)"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_ok(),
                "relaxed must still re-admit the unrecognized directive name: {pattern}"
            );
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "the default profile must keep rejecting the unrecognized name: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.3.20 (ledger REGEX-0096): only `(*ACCEPT)` may take a quantifier —
    /// every OTHER `(*...)` directive (the 6 non-ACCEPT verbs, MARK, the `(*:x)` shorthand, LIMIT,
    /// and the bare start options) rejects a following quantifier at the GRAMMAR layer (the
    /// non-quantifiable `directive_verb_nonquant !quantifier` piece branch; the two quantified-verb
    /// arms of `find_invalid_verb_construct` were removed). PCRE2 10.47 oracle (`pcre2test`,
    /// 2026-07-08): `(*ACCEPT)+` `(*ACCEPT:x)+` `(*ACCEPT){2,3}` ACCEPT; `(*PRUNE)+` `(*:x)+`
    /// `(*MARK:x)+` err 109; and — the NEW `REGEX-0096` close — `(*UTF)+` / `(*LIMIT_HEAP=5)+`
    /// (start-options quantified) also err 109, where the pre-`.3.20` validator only checked
    /// start-option POSITION and latently accepted them.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_quantified_verb_rejects_at_the_grammar_layer_pcre2_faithfully() {
        // Quantified non-ACCEPT directives: REJECT (PCRE2 err 109).
        for pattern in [
            "(*PRUNE)+", "(*FAIL)*", "(*F)+", "(*SKIP)+", "(*COMMIT)+", "(*THEN)+", // verbs
            "(*PRUNE){2}", "(*PRUNE){2,3}", "(*PRUNE){,2}", // counted forms
            "(*:x)+", "(*:x){2}",   // the `(*:x)` shorthand
            "(*MARK:x)+", "(*MARK:x){2}", // MARK
            "(*UTF)+", "(*UCP)+",   // bare start options (REGEX-0096)
            "(*LIMIT_HEAP=5)+",     // LIMIT start option (REGEX-0096)
            "a(*PRUNE)+b",          // mid-pattern, real atoms around it
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "a quantified non-ACCEPT directive must reject (err 109): {pattern}"
            );
        }
        // Only `(*ACCEPT)` quantifies: ACCEPT (every quantifier form). Bare non-ACCEPT directives
        // (no quantifier) still accept — the split changed quantifiability only, not acceptance.
        for pattern in [
            "(*ACCEPT)+", "(*ACCEPT)*", "(*ACCEPT)?", "(*ACCEPT){2,3}", "(*ACCEPT){2,}",
            "(*ACCEPT:x)+", "a(*ACCEPT)+b", // ACCEPT quantified, oracle-verified
            "(*ACCEPT)", "(*PRUNE)", "(*:x)", "(*MARK:x)", "(*UTF)", "(*LIMIT_HEAP=5)", // bare
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "an ACCEPT-quantified or non-quantified directive must accept: {pattern}"
            );
        }
        // The tightening applies in BOTH profiles for KNOWN names (the relaxed catch-all's
        // recognized-name exclusion keeps them on their non-quantifiable strict shapes).
        for pattern in ["(*PRUNE)+", "(*:x)+", "(*UTF)+", "(*LIMIT_HEAP=5)+", "(*MARK:x)+"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject a quantified KNOWN directive: {pattern}"
            );
        }
        // RELAXED-SEMANTICS DECISION (REGEX-PCRE2-FIDELITY.3.20): a quantified UNKNOWN-name verb
        // stays relaxed-ACCEPTED (relaxed = a strict superset that never newly rejects — the
        // unknown-name catch-all is quantifiable), while the default profile keeps rejecting it.
        for pattern in ["(*foo)+", "(*bar)*", "(*baz){2}"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_ok(),
                "relaxed must keep accepting a quantified unknown-name verb: {pattern}"
            );
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "the default profile must reject a quantified unknown-name verb: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.3.23 (ledger REGEX-0099): the PCRE2 `\Q` QUOTING model is grammar-encoded
    /// as first-class quoting — `\Q` is no longer a bare `simple_escape` (`Q` dropped from
    /// `simple_escape_letter_strict`). Closes two divergence classes at once:
    ///   - ACCEPTS-INVALID (tightening): empty `\Q\E` is now a non-quantifiable `zero_width`, so a
    ///     quantifier on it is err 109 (`\Q\E*` `\Q\E{2}` REJECT) — the `.3.19`-deferred family.
    ///   - REJECTS-VALID (widening): unterminated `\Q…` quotes to END-OF-PATTERN as literal
    ///     (`unterminated_quoted_literal`), so a structural metachar tail (`\Q)` `\Q(` `\Q[` `\Q^`
    ///     `\Q|`) is one literal run, not live regex.
    /// Oracle `pcre2test` 10.47 (85-cell matrix in the task leaf); validated pre-rebuild by the
    /// regex-CERTIFIED interpreter (`parse_harness_interpreter::interpret_parse`, 0 divergences).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_quoted_literal_model_pcre2_faithfully() {
        // Empty `\Q\E` + quantifier: REJECT (err 109 — an empty quote is zero-width, unrepeatable).
        for pattern in [
            "\\Q\\E*", "\\Q\\E+", "\\Q\\E?", "\\Q\\E{2}", "\\Q\\E{2,}", "\\Q\\E{2,3}", "\\Q\\E{,2}",
            "\\Q\\E\\Q\\E*", // two empty quotes then a quantifier — still no repeatable predecessor
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "a quantifier on an empty \\Q\\E must reject (err 109): {pattern}"
            );
        }
        // Unterminated `\Q…` (no closing `\E`): quote-to-end, so a structural metachar tail is
        // literal — ACCEPT (was REJECTS-VALID before `.3.23`).
        for pattern in [
            "\\Q", "\\Qa", "\\Qabc", "\\Qa*b", "\\Q*", "\\Q**", "\\Qa**", "\\Q)", "\\Q(", "\\Q[",
            "\\Q]", "\\Q^", "\\Q$", "\\Q|", "\\Q(?:", "\\Qa)b", "\\Q++b", "\\Q*b*c",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "an unterminated \\Q… quote-to-end must accept (literal tail): {pattern}"
            );
        }
        // Terminated `\Q…\E` (unchanged), the quantifier-binds-last-char form, absorption, and a
        // bare empty `\Q\E` (no quantifier): all ACCEPT.
        for pattern in [
            "\\Qa\\E", "\\Qabc\\E", "\\Q)\\E", "\\Q(?:\\E", "\\Q**\\E", // terminated (metachars literal)
            "\\Qa\\E*", "\\Qab\\E{2,3}",                                 // quantifier binds last char
            "a\\Q\\E*", "a\\Q\\E\\E*",                                   // absorption: `a*`
            "\\Q\\E", "a\\Q\\E", "\\Q\\Eb", "\\Q\\E\\E",                 // bare empty quote (no quantifier)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "a terminated / bound / absorbed / bare \\Q form must accept: {pattern}"
            );
        }
        // The empty-quantified tightening applies in BOTH profiles (quantifier-target validity is
        // not a relaxed concern — the `.3.13`/`.3.19`/`.3.20` precedent).
        for pattern in ["\\Q\\E*", "\\Q\\E{2}"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_err(),
                "relaxed must also reject an empty-\\Q\\E-quantified form: {pattern}"
            );
        }
        // First-class quoting pin: unterminated `\Q)` is ONE `quoted_literal` atom whose body is the
        // literal tail — not `\Q`-as-escape + a live `)` (which rejected pre-`.3.23`).
        let ast = super::parse_sample_ast_json("regex", "\\Q)")
            .expect("regex registered")
            .expect("\\Q) parses");
        let atom = &ast["content"]["Json"]["pattern"][0][0][0]["atom"];
        assert_eq!(
            atom["kind"].as_str(),
            Some("quoted_literal"),
            "\\Q) must be a quoted_literal atom, got {atom}"
        );
        assert_eq!(
            atom["body"][0].as_str(),
            Some(")"),
            "\\Q) body must be the literal `)`, got {atom}"
        );
    }

    /// REGEX-PCRE2-FIDELITY.3.15 (ledger REGEX-0091): the PCRE2 CLASS-OPEN model is
    /// grammar-encoded — class NON-EMPTINESS counts only VISIBLE members (stray `\E` and the
    /// empty `\Q\E` are PCRE2-invisible), the negation caret is recognized THROUGH invisibles
    /// (and a caret after it is an ordinary member), and a `]` seen before any visible member
    /// is a LITERAL member. `\Q` inside a class is always the quote-opener (never a shorthand
    /// escape), so unterminated in-class quotes reject at the grammar. PCRE2 10.47 oracle
    /// (`pcre2test`, 2026-07-08): the 80-pattern matrix in the task leaf; rejects are err 106.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_class_member_visibility_rejects_at_the_grammar_layer_pcre2_faithfully() {
        // Invisible-only / caret-negated-empty / unterminated-quote classes: REJECT (err 106).
        for pattern in [
            "[\\E]", "[\\Q\\E]", "[\\E\\E]", "[\\E\\Q\\E]", "[\\Q\\E\\E]",
            "[\\Q\\E\\Q\\E]", // invisible-only bodies
            "[^\\E]", "[^\\Q\\E]", "[^\\E\\E]", // negated invisible-only bodies
            "[\\E^]", "[\\Q\\E^]", // the caret THROUGH invisibles is the negation (then empty)
            "[\\Q]", "[\\Qa]", "[\\Q]x]", "[a\\Q]", "[\\Qab]",
            "[\\Qa\\E", // in-class `\Q` quotes the `]` ⇒ unterminated
            "[]", "[^]", // the .3.7 pins (the first `]` is a literal member, so these are empty)
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "invisible-only / unterminated class must reject: {pattern}"
            );
        }
        // The 17 REGEX-0091 rejects-valid flips + key stays: ACCEPT (all oracle-verified).
        for pattern in [
            "[\\E]x]", "[\\Q\\E]x]", "[\\E\\E]x]", "[\\E\\Q\\E]x]", "[\\E]]",
            "[\\Q\\E]]", // invisible prefix ⇒ the `]` is a literal member
            "[^\\E]x]", "[^\\Q\\E]x]", "[^\\E]]", // ... after the negation caret too
            "[^^]", "[^^]x]", "[^\\E^]", "[^\\Q\\E^]", // a caret after the negation is a MEMBER
            "[\\E^]x]", "[\\E^\\E]x]", "[\\E^^]", "[\\E\\E^]y]", // negation through invisibles
            "[a\\E]", "[\\Ea]", "[\\Qa\\E]", "[\\E\\Qa\\E]", "[\\Q\\Ea]",
            "[a\\Q\\E]", "[\\Q\\E\\Qa\\E]", // visible member + invisibles: unchanged accepts
            "[\\Q^\\E]", "[\\^]", // a QUOTED/ESCAPED caret first is a member, not negation
            "[\\E^a]", "[\\Q\\E^a]", "[\\E^-z]", // the negated-class semantic corrections
            "[]]", "[^]]", "[]a]", "[^]a]", "[]\\E]", // the .3.7 initial-close pins
            "[\\E-x]", "[a-\\E]", "[a\\E-z]", "[a-\\Ez]", "[\\Qa\\E-z]", // range/dash + invisibles
            "\\E", "a\\E", "\\Q\\E", "\\Qab\\E", // pattern-level quote surface unchanged
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "visible-member class form must accept: {pattern}"
            );
        }
        // The negation caret recognized through invisibles is a SEMANTIC correction: `[\E^a]`
        // is a NEGATED class of `a` (PGEN previously parsed a non-negated 3-member class).
        let ast = super::parse_sample_ast_json("regex", "[\\E^a]")
            .expect("regex registered")
            .expect("accepts [\\E^a]")
            .to_string();
        assert!(
            ast.contains("\"negated\":true"),
            "[\\E^a] must parse as a NEGATED class: {ast}"
        );
        // The tightening applies in BOTH profiles (the `\Q`/`\E` guards + visibility rules are
        // profile-shared; relaxed differs only on the .3.1 escape letters).
        // (`parse_sample_detail_with_profile` is the profile-routing verdict API for regex.)
        for pattern in ["[\\E]", "[\\Q]", "[\\Q\\E^]", "[^^]x]"] {
            let verdict = super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                .expect("regex registered");
            assert_eq!(
                verdict.is_ok(),
                parse_sample("regex", pattern) == Some(true),
                "relaxed must agree with the default profile on the class-open surface: {pattern}"
            );
        }
        // Relaxed still re-admits the .3.1 fidelity letters in CLASS context (regression guard
        // for the class_simple_escape_relaxed catch-all renumbering).
        for pattern in ["[\\u]", "[\\F]", "[\\l]", "[\\i]"] {
            assert!(
                super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                    .expect("regex registered")
                    .is_ok(),
                "relaxed must still re-admit the class-context escape letter: {pattern}"
            );
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "the default profile must keep rejecting the class-context escape letter: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.3.16: the numeric callout argument is VALUE-bounded to [0, 255]
    /// at the GRAMMAR layer (`callout_number`), replacing the migrated
    /// `find_invalid_numeric_callout` validator check. All verdicts oracle-verified
    /// (`pcre2test` 10.47: in-range and leading-zero forms accept; any value > 255 is err 138).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_numeric_callout_range_rejects_at_the_grammar_layer_pcre2_faithfully() {
        // Out-of-range numeric callouts: REJECT (err 138 — the VALUE exceeds 255; leading
        // zeros do not save an out-of-range value; the digit count alone decides nothing).
        for pattern in [
            "(?C256)",
            "(?C262)",
            "(?C260)",
            "(?C999)",
            "(?C1000)",
            "(?C2555)",
            "(?C0256)",
            "(?C000000000256)",
            "(?C999999999999999999999)",
            "(?(?C262)(?=y)x|z)", // the condition-callout site shares callout_arg
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "out-of-range numeric callout must reject: {pattern}"
            );
        }
        // In-range numeric callouts (VALUE ≤ 255, arbitrary leading zeros) and string
        // callout-args (not value-bounded): ACCEPT.
        for pattern in [
            "(?C)",
            "(?C0)",
            "(?C1)",
            "(?C25)",
            "(?C99)",
            "(?C199)",
            "(?C249)",
            "(?C250)",
            "(?C255)",
            "(?C0255)",
            "(?C00)",
            "(?C000000000255)",
            "(?C010)",
            "(?C255)x",
            "(?(?C255)(?=y)x|z)",
            "(?(?C0255)(?=y)x|z)",
            "(?C`ab`)",
            "(?C'cd')",
            "(?C{ef})",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "in-range / string callout must accept: {pattern}"
            );
        }
        // The typed-int carrier is preserved: leading zeros collapse to the VALUE (the
        // `@transform` span parse on `callout_number`), exactly as the former `digits`
        // branch surfaced it.
        let ast = super::parse_sample_ast_json("regex", "(?C0255)")
            .expect("regex registered")
            .expect("accepts (?C0255)")
            .to_string();
        assert!(
            ast.contains("\"arg\":255"),
            "(?C0255) must carry the typed int value 255: {ast}"
        );
        // The bound applies in BOTH profiles (callout_number is profile-shared).
        for pattern in ["(?C256)", "(?C0256)", "(?C255)", "(?C0255)"] {
            let verdict = super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                .expect("regex registered");
            assert_eq!(
                verdict.is_ok(),
                parse_sample("regex", pattern) == Some(true),
                "relaxed must agree with the default profile on the callout range: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.3.21 (ledger REGEX-0097): the LIMIT `=value` is VALUE-bounded to
    /// [0, 4294967289] at the GRAMMAR layer (the structural `directive_limit_value_body` /
    /// `directive_limit_value_core` ladder on `directive_payload_digits`; no validator check ever
    /// bounded the LIMIT value — this closed a latent released accepts-invalid hole). PCRE2 10.47
    /// oracle (`pcre2test`, 2026-07-08, blank-line-separated + binary search): `(*LIMIT_HEAP=4294967289)`
    /// accepts, `(*LIMIT_HEAP=4294967290)` rejects (err 160). The bound is PCRE2's Horner overflow
    /// guard `n > UINT32_MAX/10 - 1` (max accepted = 429496728*10 + 9 = 4294967289, NOT u32 max
    /// 4294967295, which itself rejects). Uniform across all 4 LIMIT names, purely value-based
    /// (arbitrary leading zeros neither save an out-of-range value nor doom an in-range one).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_limit_value_range_rejects_at_the_grammar_layer_pcre2_faithfully() {
        // Out-of-range LIMIT values: REJECT (err 160). u32 max (4294967295) itself is out of range;
        // leading zeros do not save an out-of-range value; all 4 LIMIT names share the bound.
        for pattern in [
            "(*LIMIT_HEAP=4294967290)a",           // boundary + 1
            "(*LIMIT_HEAP=4294967295)a",           // u32 max — still rejects
            "(*LIMIT_HEAP=4294967296)a",           // u32 max + 1
            "(*LIMIT_HEAP=99999999999999999999)a", // gross overflow
            "(*LIMIT_HEAP=00000000004294967290)a", // leading zeros do not save it
            "(*LIMIT_MATCH=4294967290)a",
            "(*LIMIT_DEPTH=4294967290)a",
            "(*LIMIT_RECURSION=4294967290)a",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "out-of-range LIMIT value must reject: {pattern}"
            );
        }
        // In-range LIMIT values (VALUE <= 4294967289, arbitrary leading zeros, all-zeros = 0): ACCEPT.
        for pattern in [
            "(*LIMIT_HEAP=0)a",
            "(*LIMIT_HEAP=500)a",
            "(*LIMIT_HEAP=500)", // empty body after the start option
            "(*LIMIT_HEAP=65535)a",
            "(*LIMIT_HEAP=4294967289)a",           // boundary — last accepted value
            "(*LIMIT_HEAP=00000000004294967289)a", // leading zeros, in range
            "(*LIMIT_HEAP=00000000000000000000)a", // all zeros = value 0
            "(*LIMIT_MATCH=4294967289)a",
            "(*LIMIT_DEPTH=4294967289)a",
            "(*LIMIT_RECURSION=4294967289)a",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "in-range LIMIT value must accept: {pattern}"
            );
        }
        // The released `{separator:"=", value:"<digits>"}` STRING carrier is byte-identical: the
        // value is the raw digit text (leading zeros preserved), captured via `$text` over the
        // wrapper `directive_limit_value_body`.
        let ast = super::parse_sample_ast_json("regex", "(*LIMIT_HEAP=00700)a")
            .expect("regex registered")
            .expect("accepts (*LIMIT_HEAP=00700)a")
            .to_string();
        assert!(
            ast.contains("\"value\":\"00700\""),
            "(*LIMIT_HEAP=00700) must carry the raw digit string \"00700\": {ast}"
        );
        // The bound applies in BOTH profiles (directive_limit_value_body is profile-shared — the
        // `.3.14`/`.3.20` known-name-shape precedent; relaxed re-admits only UNKNOWN names).
        for pattern in ["(*LIMIT_HEAP=4294967290)a", "(*LIMIT_HEAP=4294967289)a"] {
            let verdict = super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                .expect("regex registered");
            assert_eq!(
                verdict.is_ok(),
                parse_sample("regex", pattern) == Some(true),
                "relaxed must agree with the default profile on the LIMIT range: {pattern}"
            );
        }
    }

    /// REGEX-PCRE2-FIDELITY.3.18 (ledger REGEX-0092/0093/0094): the PCRE2 counted-quantifier
    /// BRACE TOKENIZATION model is grammar-encoded. Oracle (`pcre2test` 10.47, 2026-07-08,
    /// blank-line-separated + hex-pattern cells): a syntactically-valid quantifier brace —
    /// digits with SPACES/TABS anywhere inside, forms `{n}` `{n,}` `{n,m}` `{,m}` — is ALWAYS
    /// a quantifier, then (1) any bound VALUE > 65535 is err 105, (2) min > max is err 104,
    /// (3) a non-repeatable position is err 109; only a NON-quantifier-shaped brace (`{}`,
    /// `{,}`, `{a}`, a \n/\f/\r/\v inside, unterminated) is a literal `{`. Encoded via the
    /// value-structural `quant_bound_number` (≤ 65535 by construction) + the
    /// `literal_open_brace` negative-lookahead guard; the min>max ORDER rule stays
    /// validator-owned (space+tab-exact since `.3.18`).
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_counted_quantifier_brace_model_rejects_at_the_grammar_layer_pcre2_faithfully() {
        // Value class (err 105): the bound VALUE exceeds 65535 — including the former
        // u32-overflow hole (REGEX-0092: `a{4294967296}` skipped every check) and
        // quantifier-whitespace spellings.
        for pattern in [
            "a{65536}",
            "a{4294967296}",
            "a{99999999999999999999}",
            "a{065536}",
            "a{ 65536 }",
            "a{\t65536\t}",
            "a{0,65536}",
            "a{65536,}",
            "a{,65536}",
            "a{ ,65536}",
            "a{, 65536}",
            "a{65536,65537}",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "out-of-range quantifier bound must reject: {pattern}"
            );
        }
        // Order class (err 104): min > max — validator-owned, now tab-aware (REGEX-0094).
        for pattern in ["a{5,2}", "a{ 5 , 2 }", "a{\t5\t,\t2\t}", "(){5,2}", "^{5,2}$"] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "out-of-order quantifier bounds must reject: {pattern}"
            );
        }
        // Position class (err 109, REGEX-0093): a valid-syntax brace at a non-repeatable
        // position can neither quantify (nothing precedes) nor fall back to literal.
        for pattern in ["{2,5}", "x|{2,5}", "a{2}{3}", "{2}", "({2,5})", "a|{0}"] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(false),
                "non-repeatable-position quantifier brace must reject: {pattern}"
            );
        }
        // Quantifier accepts: in-range values, leading zeros (the VALUE decides, not the
        // digit count), space/tab whitespace anywhere inside (all oracle-verified).
        for pattern in [
            "a{2,5}",
            "a{ 2 , 5 }",
            "a{\t2\t,\t5\t}",
            "a{0}",
            "a{65535}",
            "a{0000000000065535}",
            "a{065535}",
            "a{0,65535}",
            "a{65535,}",
            "a{,65535}",
            "a{,5}",
            "a{2, }",
            "a{ 3 }",
            "(a){2,5}",
            "a{2,5}?",
            "a{2,5}+",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "valid counted quantifier must accept: {pattern}"
            );
        }
        // Literal-brace accepts: NON-quantifier-shaped braces stay literal — including a
        // \n inside the brace (REGEX-0094 rejects-valid: `a{\n5,2\n}` was wrongly
        // order-rejected; PCRE2 compiles it clean as literals).
        for pattern in [
            "a{}",
            "a{,}",
            "a{ }",
            "{a}",
            "{}",
            "a{1,2,3}b",
            "a{65536",
            "a{2,",
            "a{\n2\n}",
            "a{\n5,2\n}",
            "a{\n65536\n}",
            "X{12ABC}",
            "a{(?#XYZ),2}",
        ] {
            assert_eq!(
                parse_sample("regex", pattern),
                Some(true),
                "non-quantifier-shaped brace must stay literal: {pattern}"
            );
        }
        // The typed-int carrier is preserved: leading zeros collapse to the VALUE (the
        // `@transform` span parse on `quant_bound_number`), exactly as `digits` surfaced it.
        let ast = super::parse_sample_ast_json("regex", "a{065535}")
            .expect("regex registered")
            .expect("accepts a{065535}")
            .to_string();
        assert!(
            ast.contains("\"min\":65535") && ast.contains("\"max\":65535"),
            "a{{065535}} must carry the typed int bounds 65535: {ast}"
        );
        // The brace model applies in BOTH profiles (the quantifier rules and the guard are
        // profile-shared; the validator's order rule runs unconditionally).
        for pattern in ["a{65536}", "{2,5}", "a{2}{3}", "a{5,2}", "a{2,5}", "a{}"] {
            let verdict = super::parse_sample_detail_with_profile("regex", pattern, Some("relaxed"))
                .expect("regex registered");
            assert_eq!(
                verdict.is_ok(),
                parse_sample("regex", pattern) == Some(true),
                "relaxed must agree with the default profile on the brace model: {pattern}"
            );
        }
    }

    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_parseability_adapter_accepts_valid_regex_and_rejects_garbage() {
        assert_eq!(parse_sample("regex", ""), Some(true));
        assert_eq!(parse_sample("regex", "\""), Some(true));
        assert_eq!(parse_sample("regex", " *"), Some(true));
        assert_eq!(parse_sample("regex", "\t*"), Some(true));
        assert_eq!(parse_sample("regex", "(foo|bar)+"), Some(true));
        assert_eq!(parse_sample("regex", "(a|)\\1*b"), Some(true));
        assert_eq!(parse_sample("regex", "()2(3)"), Some(true));
        assert_eq!(parse_sample("regex", "(?#)"), Some(true));
        assert_eq!(parse_sample("regex", "a(?)b"), Some(true));
        assert_eq!(parse_sample("regex", "(?s)a.b"), Some(true));
        assert_eq!(parse_sample("regex", "a(?-i)b"), Some(true));
        assert_eq!(parse_sample("regex", "(?^)AB"), Some(true));
        // Release 1.1.112 (ledger `REGEX-0127`): PCRE2 refuses a `-` after `(?^` (its error 194), and so does the default
        // profile; this test held the text as valid. `relaxed` reads it as before.
        assert_eq!(parse_sample("regex", "(?^-i)AB"), Some(false));
        assert!(super::parse_sample_detail_with_profile("regex", "(?^-i)AB", Some("relaxed")).expect("regex registered").is_ok());
        assert_eq!(parse_sample("regex", "(?^x:C D)"), Some(true));
        assert_eq!(parse_sample("regex", "(?:(?-i)a)b"), Some(true));
        assert_eq!(
            parse_sample(
                "regex",
                "(?x)   ^    a   (?# begins with a)  b\\sc (?# then b c) $ (?# then end)"
            ),
            Some(true)
        );
        assert_eq!(
            parse_sample("regex", "^(?(?=abc)\\w{3}:|\\d\\d)"),
            Some(true)
        );
        assert_eq!(parse_sample("regex", "(?(DEFINE)(a))"), Some(true));
        assert_eq!(parse_sample("regex", "x{,2}(x|b)"), Some(true));
        assert_eq!(parse_sample("regex", "([ab]{,}c|xy)"), Some(true));
        assert_eq!(parse_sample("regex", "a{1,2,3}b"), Some(true));
        assert_eq!(parse_sample("regex", "a{65536"), Some(true));
        assert_eq!(parse_sample("regex", "X{"), Some(true));
        assert_eq!(parse_sample("regex", "X{A"), Some(true));
        assert_eq!(parse_sample("regex", "X{}"), Some(true));
        assert_eq!(parse_sample("regex", "X{1234"), Some(true));
        assert_eq!(parse_sample("regex", "X{12ABC}"), Some(true));
        assert_eq!(parse_sample("regex", "X{1,"), Some(true));
        assert_eq!(parse_sample("regex", "X{,9"), Some(true));
        assert_eq!(parse_sample("regex", "X{,9]"), Some(true));
        assert_eq!(parse_sample("regex", "a{(?#XYZ),2}"), Some(true));
        assert_eq!(parse_sample("regex", r"^\ca\cA\c[;\c:"), Some(true));
        assert_eq!(parse_sample("regex", "([[:]+)"), Some(true));
        assert_eq!(parse_sample("regex", "([[=]+)"), Some(true));
        assert_eq!(parse_sample("regex", "([[.]+)"), Some(true));
        assert_eq!(parse_sample("regex", "[[,abc,]+]"), Some(true));
        assert_eq!(parse_sample("regex", "[[:abcd:xyz]]"), Some(true));
        assert_eq!(parse_sample("regex", r"[abc[:x\]pqr]"), Some(true));
        assert_eq!(parse_sample("regex", "[[:space:]]+"), Some(true));
        assert_eq!(parse_sample("regex", "[[:blank:]]+"), Some(true));
        assert_eq!(parse_sample("regex", "^[:a[:digit:]]+"), Some(true));
        assert_eq!(parse_sample("regex", "^[:a[:digit:]:b]+"), Some(true));
        assert_eq!(parse_sample("regex", "[[:digit:]-]+"), Some(true));
        assert_eq!(parse_sample("regex", r"abc\Q(*+|\Eabc"), Some(true));
        assert_eq!(
            parse_sample("regex", "(*:m(m)(?&y)(?(DEFINE)(?<y>b))"),
            Some(true)
        );
        assert_eq!(
            parse_sample("regex", "(*PRUNE:m(m)(?&y)(?(DEFINE)(?<y>b))"),
            Some(true)
        );
        assert_eq!(parse_sample("regex", "^\\p{sc=Latin}"), Some(true));
        assert_eq!(parse_sample("regex", "^\\p{L&}X"), Some(true));
        assert_eq!(parse_sample("regex", "^[[:^alnum:]]"), Some(true));
        assert_eq!(parse_sample("regex", "a]"), Some(true));
        assert_eq!(parse_sample("regex", "(?|a|b)"), Some(true));
        assert_eq!(parse_sample("regex", "(?P<name>a)"), Some(true));
        // REGEX-PCRE2-FIDELITY.4.11 (REGEX-0098) made an UNDEFINED named reference reject
        // (PCRE2 err 115); this standalone `(?P=name)` / `(?&name)` never defines `name`. The
        // stale `Some(true)` (pre-`.4.11` accepts-invalid) was surfaced when the `.4.7` regen
        // brought the local generated parser current with `.4.11`. `pcre2test` 10.47: err 115.
        assert_eq!(parse_sample("regex", "(?P=name)"), Some(false));
        assert_eq!(parse_sample("regex", "^(?P<A>a)?(?(A)a|b)"), Some(true));
        assert_eq!(parse_sample("regex", "^(?(+1)X|Y)(.)"), Some(true));
        assert_eq!(parse_sample("regex", "(?<A>tom|bon)-\\k{A}"), Some(true));
        // Undefined named subroutine call — PCRE2 err 115 (see the `(?P=name)` note above).
        assert_eq!(parse_sample("regex", "(?&name)"), Some(false));
        assert_eq!(parse_sample("regex", "(?R)"), Some(true));
        assert_eq!(parse_sample("regex", "(?R1)"), Some(false));
        // A reference by number to a group that does not exist: PCRE2 err 115, refused since release 1.1.118.
        assert_eq!(parse_sample("regex", "\\g{1}"), Some(false));
        assert_eq!(parse_sample("regex", "(a)\\g{1}"), Some(true));
        assert_eq!(parse_sample("regex", "(A)(\\g{ -2 }B)"), Some(true));
        assert_eq!(
            parse_sample("regex", "(?'name'ab)\\k{ name }(?P=name)"),
            Some(true)
        );
        assert_eq!(parse_sample("regex", "(?C1)"), Some(true));
        assert_eq!(parse_sample("regex", "(?C\"alpha\"\"beta\")"), Some(true));
        assert_eq!(parse_sample("regex", "(?C{left}}right})"), Some(true));
        assert_eq!(parse_sample("regex", "(*UTF)abc"), Some(true));
        assert_eq!(parse_sample("regex", "(*MARK:A)(*SKIP:B)(C|X)"), Some(true));
        assert_eq!(
            parse_sample("regex", "(*SKIP:m(m)(?&y)(?(DEFINE)(?<y>b))"),
            Some(true)
        );
        assert_eq!(
            parse_sample("regex", "(*THEN:m(m)(?&y)(?(DEFINE)(?<y>b))"),
            Some(true)
        );
        for sample in [
            "(?(*pla:foo).{6}|a..)",
            "(?(*positive_lookahead:foo).{6}|a..)",
            "(?(*nla:foo)bar|baz)",
            "(?(*negative_lookahead:foo)bar|baz)",
            "(?(*plb:foo)bar|baz)",
            "(?(*positive_lookbehind:foo)bar|baz)",
            "(?(*nlb:foo)bar|baz)",
            "(?(*negative_lookbehind:foo)bar|baz)",
        ] {
            assert_eq!(parse_sample("regex", sample), Some(true));
        }
        for sample in [
            "(?*foo)",
            "(?<*foo)",
            "(*napla:foo)",
            "(*non_atomic_positive_lookahead:foo)",
            "(*naplb:foo)",
            "(*non_atomic_positive_lookbehind:foo)",
            "(*atomic:foo)",
            "(*sr:foo)",
            "(*script_run:foo)",
            "(*asr:foo)",
            "(*atomic_script_run:foo)",
            "(.)(*scs:(1)foo)",
            "(?<cap>.)(*scan_substring:(1,<cap>)foo)",
        ] {
            assert_eq!(parse_sample("regex", sample), Some(true));
        }
        assert_eq!(parse_sample("regex", r"\Kword"), Some(true));
        assert_eq!(parse_sample("regex", r"\xA"), Some(true));
        assert_eq!(parse_sample("regex", r"\x{ 41 }"), Some(true));
        assert_eq!(parse_sample("regex", r"\o{ 101 }"), Some(true));
        assert_eq!(parse_sample("regex", "a{,}b"), Some(true));
        assert_eq!(parse_sample("regex", "(?aD)\\d"), Some(true));
        assert_eq!(parse_sample("regex", "(?xx:a b)"), Some(true));
        assert_eq!(
            parse_sample("regex", "(?(VERSION >= 10)cat|dog)"),
            Some(false)
        );
        assert_eq!(parse_sample("regex", "(?(VERSION<10)cat|dog)"), Some(false));
        assert_eq!(parse_sample("regex", "(?[\\p{L} - \\p{Lu}])"), Some(true));
        assert_eq!(parse_sample("regex", "^[]cde]"), Some(true));
        assert_eq!(parse_sample("regex", "^[^]cde]"), Some(true));
        assert_eq!(parse_sample("regex", r"\d"), Some(true));
        assert_eq!(parse_sample("regex", r"\bword\b"), Some(true));
        assert_eq!(parse_sample("regex", r"\\"), Some(true));
        assert_eq!(parse_sample("regex", r"^\+?[1-9]\d{1,14}$"), Some(true));
        assert_eq!(
            parse_sample("regex", r"^https?://[^\s/$.?#].[^\s]*$"),
            Some(true)
        );
        assert_eq!(parse_sample("regex", r"ab\idef"), Some(false));
        assert_eq!(parse_sample("regex", r"x{5,4}"), Some(false));
        assert_eq!(parse_sample("regex", r"z{65536}"), Some(false));
        assert_eq!(parse_sample("regex", r"[\B]"), Some(false));
        assert_eq!(parse_sample("regex", r"[z-a]"), Some(false));
        assert_eq!(parse_sample("regex", r"^*"), Some(false));
        assert_eq!(parse_sample("regex", r"(?<=a+)b"), Some(false));
        assert_eq!(parse_sample("regex", "("), Some(false));
    }

    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_parseability_adapter_accepts_embedded_code_block_structural_forms() {
        assert_eq!(parse_sample("regex", "(?{payload})"), Some(true));
        assert_eq!(parse_sample("regex", "(?{lua:return x + 1})"), Some(true));
        assert_eq!(
            parse_sample("regex", "(?{javascript:return x + 1;})"),
            Some(true)
        );
        assert_eq!(
            parse_sample("regex", "(?{{ nested { braces } }})"),
            Some(true)
        );
        assert_eq!(
            parse_sample("regex", "(?{\"} close brace inside double quotes\"})"),
            Some(true)
        );
        assert_eq!(
            parse_sample("regex", "(?{'} close brace inside single quotes'})"),
            Some(true)
        );
        assert_eq!(parse_sample("regex", "(?{{ unterminated })"), Some(false));
        assert_eq!(parse_sample("regex", "(?{\"unterminated})"), Some(false));
    }

    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_parseability_adapter_accepts_unicode_literals_and_deep_nested_groups() {
        let deep_nested = format!("{}a{}", "(".repeat(50), ")".repeat(50));

        assert_eq!(parse_sample("regex", "🎉"), Some(true));
        assert_eq!(parse_sample("regex", "café"), Some(true));
        assert_eq!(parse_sample("regex", &deep_nested), Some(true));
    }

    /// Ledger `REGEX-0159`: a repetition of more than 10,000 items parses. Until 2026-08-28 every repetition loop of
    /// every generated parser stopped at 10,000 iterations without refusing (the engine's former `SAFETY_LIMIT`,
    /// removed by `ENGINE-UNIVERSAL-SERVICES.66`; `SV-0073` and `VHDL-0005` are the same defect in the two other
    /// families), so a pattern of 10,001 items failed one level up as "did not consume full input". RGX met it on
    /// its pin of 2026-07-21. The count is of the items of ONE repetition: the pieces of a concatenation, the
    /// alternatives of a pattern, the items of a class.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_a_repetition_longer_than_ten_thousand_items_parses() {
        for (name, text) in [
            ("10,001 letters", "a".repeat(10_001)),
            ("30,000 letters", "a".repeat(30_000)),
            ("10,001 empty groups", "()".repeat(10_001)),
            ("10,001 non-capturing groups", "(?:)".repeat(10_001)),
            ("10,001 classes", "[ab]".repeat(10_001)),
            ("10,001 quantified letters", "a*".repeat(10_001)),
            ("10,001 alternatives", "a|".repeat(10_001)),
            ("one class of 10,001 letters", format!("[{}]", "a".repeat(10_001))),
        ] {
            assert_eq!(parse_sample("regex", &text), Some(true), "{name}");
        }
    }

    /// The speed repair of release 1.1.117 writes an alternative as `ignored_run? concatenation{0,1}`. A counted
    /// repetition from zero at the head of a rule needs the engine's repair `BOUNDED-QUANT.2`: before it the
    /// generator's first-set analysis read `X{0,1}` as "at least one", gave the alternative a first-byte guard, and
    /// the BUILT parser refused an empty first alternative that the grammar interpreter accepted. Each pattern here
    /// was refused by the candidate built on the generator before that repair, and is accepted by release 1.1.116,
    /// by release 1.1.117 as first built and by PCRE2. The last three are rows of the PCRE2 oracle.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_an_empty_first_alternative_parses() {
        for pattern in [
            "", "|", "|a", "||", "(|)", "(|a)", "(?:|a)", "(?<n>|a)", "(?>|a)", "(?|(|a))", "(a|(|b))", "(?i:|a)", "|-",
            "(|ab)*?d", "(?<=abc)(|def)",
        ] {
            assert_eq!(parse_sample("regex", pattern), Some(true), "`{pattern}`");
        }
    }

    /// GRAMMAR-WELLFORMED.H.10.2.2 — the memoization × coverage-record
    /// composition gap: a rule subtree first parsed inside a rolled-back
    /// speculation and then memo-HIT on the committed path must still appear
    /// in the witness record. `\Q\A\E*` routes through
    /// `piece_quoted_run_quantified`, whose `quoted_run_inner_piece*`
    /// speculation parses `quoted_literal_char` at the `\A` position and
    /// fails on the `!"\E"` lookahead (the rollback truncates the coverage
    /// stack while the memo keeps the success); the trailing
    /// `quoted_literal_char` slot then memo-hits at the same position.
    /// Pre-fix, the accepted parse's record lacked the whole subtree
    /// (`letter_no_upper_e` stayed UNKNOWN in regex cert-coverage); post-fix
    /// the cached coverage delta is replayed on the hit.
    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_parse_and_cover_replays_coverage_on_memo_hits() {
        let (parsed, covered) = super::parse_and_cover("regex", "\\Q\\A\\E*", None, None).expect("the regex parser is registered");
        assert!(parsed, "\\Q\\A\\E* must parse");
        for rule in [
            "quoted_literal_char",
            "quoted_literal_escaped_char",
            "quoted_literal_escape_tail",
            "letter_no_upper_e",
        ] {
            assert!(
                covered.contains(rule),
                "accepted parse of \\Q\\A\\E* must witness '{}' (memo-hit coverage replay)",
                rule
            );
        }

        // The class-context analogue: `class_item`'s first-tried `class_range`
        // parses `quoted_class_range_atom → quoted_class_literal_char` at the
        // `\A` position, fails on the missing `-`, and rolls back; the
        // `quoted_class_literal` alternative then memo-hits at that position.
        let (parsed, covered) = super::parse_and_cover("regex", "[]\\Q\\A\\E]", None, None).expect("the regex parser is registered");
        assert!(parsed, "[]\\Q\\A\\E] must parse");
        assert!(
            covered.contains("quoted_class_literal_escaped_char"),
            "accepted parse of []\\Q\\A\\E] must witness 'quoted_class_literal_escaped_char' (memo-hit coverage replay)"
        );
    }

    #[cfg(has_generated_regex_parser)]
    #[test]
    fn regex_ast_json_adapter_handles_unicode_literals_and_deep_nested_groups() {
        let deep_nested = format!("{}a{}", "(".repeat(50), ")".repeat(50));

        let unicode_ast = parse_sample_ast_json("regex", "🎉").expect("regex ast adapter");
        assert!(
            unicode_ast.is_ok(),
            "regex AST JSON adapter should serialize emoji literal"
        );

        let mixed_ast = parse_sample_ast_json("regex", "café").expect("regex ast adapter");
        assert!(
            mixed_ast.is_ok(),
            "regex AST JSON adapter should serialize mixed ASCII/Unicode literal runs"
        );

        let deep_ast = parse_sample_ast_json("regex", &deep_nested).expect("regex ast adapter");
        assert!(
            deep_ast.is_ok(),
            "regex AST JSON adapter should serialize 50-level nested capturing groups"
        );
    }

    #[test]
    fn tracked_grammars_expose_parseable_standalone_return_annotations() {
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("repo root")
            .to_path_buf();
        let grammar_dir = repo_root.join("grammars");
        // `builtin_return_annotation.ebnf` is the template grammar's productions without their templates
        // (ANNOTATION-CONTRACT.16, held by `the_bootstrap_grammar_is_the_template_grammar_without_its_templates`),
        // so it has no template to read.
        let excluded = [
            "return_annotation.ebnf",
            "semantic_annotation.ebnf",
            "builtin_return_annotation.ebnf",
        ];
        let mut missing = Vec::new();
        let mut invalid = Vec::new();

        for entry in fs::read_dir(&grammar_dir).expect("read grammars directory") {
            let entry = entry.expect("grammar entry");
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("ebnf") {
                continue;
            }

            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .expect("grammar file name");
            if excluded.contains(&file_name) {
                continue;
            }

            // EBNF-FRONTEND-SILENT-TRUNCATION.5: grammars are user-authored text; decode like the frontend.
            let contents = crate::source_text::read_source_file(&path)
                .expect("read grammar file")
                .text;
            let mut found_standalone_annotation = false;

            for (line_number, line) in contents.lines().enumerate() {
                let trimmed = line.trim_start();
                if let Some(payload) = trimmed.strip_prefix("->") {
                    found_standalone_annotation = true;
                    let payload = payload.trim();
                    if payload.is_empty() {
                        continue;
                    }
                    if parse_sample("return_annotation", payload) != Some(true) {
                        invalid.push(format!("{}:{} -> {}", file_name, line_number + 1, payload));
                    }
                }
            }

            if !found_standalone_annotation {
                missing.push(file_name.to_string());
            }
        }

        assert!(
            missing.is_empty(),
            "grammars missing standalone return annotations: {:?}",
            missing
        );
        assert!(
            invalid.is_empty(),
            "standalone return annotations that do not parse with return_annotation grammar: {:?}",
            invalid
        );
    }

    #[cfg(has_generated_rtl_const_expr_parser)]
    #[test]
    fn rtl_const_expr_parseability_adapter_accepts_valid_expression_and_rejects_garbage() {
        assert_eq!(
            parse_sample("rtl_const_expr", "SEL ? cfg_pkg::A + 1 : cfg.width << 2"),
            Some(true)
        );
        assert_eq!(parse_sample("rtl_const_expr", "A ? : B"), Some(false));
        let ast_json = parse_sample_ast_json("rtl_const_expr", "WIDTH + 4")
            .expect("rtl_const_expr adapter should exist");
        assert!(ast_json.is_ok());
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    #[test]
    fn rtl_frontend_parseability_adapter_accepts_valid_module_and_rejects_garbage() {
        assert_eq!(
            parse_sample(
                "rtl_frontend",
                "module m(input logic clk); assign clk = clk; endmodule"
            ),
            Some(true)
        );
        assert_eq!(parse_sample("rtl_frontend", "module m("), Some(false));
        let ast_json =
            parse_sample_ast_json("rtl_frontend", "module m(input logic clk); endmodule")
                .expect("rtl_frontend adapter should exist");
        assert!(ast_json.is_ok());
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    #[test]
    fn rtl_frontend_generated_contract_metadata_is_stable() {
        let contract = rtl_frontend_generated_contract();
        // Contract migrated to the typed-AST era in RTL-FE-CLOSURE.3 (0.1.0 -> 0.2.0);
        // this stale lib-side assertion (the gate's probe binary already asserts 0.2.0)
        // is realigned to reality here, in the RTL-FE-CLOSURE.10 contract-surface wave.
        assert_eq!(contract.contract_version, "0.2.0");
        assert_eq!(contract.grammar_name, "rtl_frontend");
        assert!(
            contract
                .purpose
                .contains("Curated generated rtl_frontend syntax contract"),
            "unexpected contract purpose: {}",
            contract.purpose
        );
        assert!(
            contract
                .provenance
                .contains("local handwritten rtl_frontend::parse_design replay"),
            "unexpected contract provenance: {}",
            contract.provenance
        );
        assert!(
            !contract.samples.is_empty(),
            "rtl_frontend generated contract must contain samples"
        );
    }

    #[cfg(has_generated_rtl_frontend_parser)]
    #[test]
    #[ignore = "trace-of-parse-path test: walks post-parse JSON for inner rule_names (e.g. backreference, octal_escape) which are erased by the codegen-fix's ParseContent::to_json_value() flattening. Reformulate onto typed-AST shape or enrich the grammar with annotations on those rules; tracked separately from the auto-gate generator."]
    fn rtl_frontend_generated_contract_samples_hold() {
        let contract = rtl_frontend_generated_contract();

        for sample in contract.samples {
            assert_eq!(
                parse_sample("rtl_frontend", &sample.sample),
                Some(sample.expected_parse_ok),
                "generated rtl_frontend parseability drifted for curated sample '{}'",
                sample.label
            );

            if sample.require_ast_json {
                let ast_json = parse_sample_ast_json("rtl_frontend", &sample.sample)
                    .expect("rtl_frontend ast adapter should exist");
                let ast_json = ast_json
                    .expect("rtl_frontend AST JSON adapter should serialize curated sample");
                for rule_name in &sample.required_rule_names {
                    assert!(
                        rtl_frontend_ast_contains_rule(&ast_json, rule_name),
                        "generated rtl_frontend AST JSON for sample '{}' is missing required rule '{}'",
                        sample.label,
                        rule_name
                    );
                }
                for rule_name in &sample.forbidden_rule_names {
                    assert!(
                        !rtl_frontend_ast_contains_rule(&ast_json, rule_name),
                        "generated rtl_frontend AST JSON for sample '{}' unexpectedly contains forbidden rule '{}'",
                        sample.label,
                        rule_name
                    );
                }
                for (rule_name, expected_texts) in &sample.expected_rule_texts {
                    assert_eq!(
                        rtl_frontend_ast_rule_texts(&sample.sample, &ast_json, rule_name),
                        *expected_texts,
                        "generated rtl_frontend AST JSON for sample '{}' preserved unexpected texts for rule '{}'",
                        sample.label,
                        rule_name
                    );
                }
            }
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.129` (ledger `SV-0139`, `VHDL-0008`): the white space between tokens is the grammar's
    /// own declaration (`@whitespace_characters:`), read from its standard. IEEE 1800 5.3 and 1364-2005 3.2: "White space
    /// shall contain the characters for spaces, tabs, newlines, and formfeeds", so a form feed separates tokens under
    /// every profile and a vertical tab does not. IEEE 1076-2019 15.3: "A separator is either a space character (SPACE or
    /// NBSP), a format effector, or the end of a line." Through SystemVerilog `1.0.253` and VHDL `1.0.8` the layout skipper
    /// took four bytes for every grammar. The texts are built here from explicit characters, so no editor and no text
    /// filter can turn a form feed into a space while the test goes on passing.
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn the_declared_white_space_separates_tokens_and_no_other_character_does() {
        const FORM_FEED: char = '\u{000C}';
        const VERTICAL_TAB: char = '\u{000B}';
        const NO_BREAK_SPACE: char = '\u{00A0}';
        const EM_SPACE: char = '\u{2003}';
        let systemverilog = |separator: char| {
            format!(
                "module m;{separator}wire{separator}a;{separator}assign{separator}a{separator}={separator}1;{separator}\nendmodule\n"
            )
        };
        for profile in ["verilog_2005", "sv_2017", "sv_2023"] {
            let read = |text: &str| super::parse_sample_with_profile("systemverilog", text, Some(profile));
            assert_eq!(read(&systemverilog(' ')), Some(true), "{profile}: spaces");
            assert_eq!(read(&systemverilog(FORM_FEED)), Some(true), "{profile}: a form feed is white space (5.3)");
            assert_eq!(read(&systemverilog(VERTICAL_TAB)), Some(false), "{profile}: 5.3 names no vertical tab");
            assert_eq!(read(&systemverilog(NO_BREAK_SPACE)), Some(false), "{profile}: 5.3 names no no-break space");
            // An escaped identifier ends with white space (5.6.1), so the form feed ends it.
            let escaped = format!("module m;\nwire \\abc{FORM_FEED}, d;\nendmodule\n");
            assert_eq!(read(&escaped), Some(true), "{profile}: an escaped identifier ends at a form feed");
        }
        let vhdl = |separator: char| format!("entity{separator}e{separator}is{separator}\nend{separator}entity;\n");
        for (separator, name) in [
            (' ', "space"),
            (FORM_FEED, "form feed"),
            (VERTICAL_TAB, "vertical tab"),
            (NO_BREAK_SPACE, "no-break space"),
        ] {
            assert_eq!(parse_sample("vhdl", &vhdl(separator)), Some(true), "vhdl: a {name} is a separator (15.3)");
        }
        // A character neither standard names separates nothing in either language.
        assert_eq!(parse_sample("vhdl", &vhdl(EM_SPACE)), Some(false), "vhdl: an em space is no separator");
        assert_eq!(
            super::parse_sample_with_profile("systemverilog", &systemverilog(EM_SPACE), Some("sv_2017")),
            Some(false),
            "systemverilog: an em space is no white space"
        );
        // A grammar that declares nothing keeps the engine's four characters.
        assert_eq!(parse_sample("rtl_const_expr", "1 + 2"), Some(true), "rtl_const_expr: the control");
        assert_eq!(
            parse_sample("rtl_const_expr", &format!("1{FORM_FEED}+ 2")),
            Some(false),
            "rtl_const_expr declares no white space, so a form feed separates nothing there"
        );
    }
}
