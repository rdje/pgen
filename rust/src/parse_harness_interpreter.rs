//! PARSE-HARNESS.4 — the grammar-AST interpreter (approach 1), authoritative BY VERIFICATION.
//!
//! # What this is
//!
//! [`interpret_parse`] takes an **arbitrary** grammar (`grammars/foo.ebnf`) and an input string and
//! parses the input against that grammar **in-process, with no codegen and no compile** — by
//! *dynamically dispatching* over the normalized generation-input AST (the same `ASTNode` IR that
//! `--dump-gen-ast` emits and that codegen consumes) instead of running generated match-arms. It
//! returns the same [`ParseOutcome`](crate::parse_harness::ParseOutcome) the compile-and-run harness
//! ([`crate::parse_harness::compile_and_parse`], approach 2) returns — the accept/reject verdict, the
//! `furthest_position` on reject, and the **typed AST** on accept — so the two are directly diffable
//! (that diff is the `PARSE-HARNESS.5` differential-equivalence gate).
//!
//! # Why it is trustworthy — "authoritative by VERIFICATION" (not by construction)
//!
//! Unlike the scratch slot (approach 3) and the compile-and-run harness (approach 2) — both of which
//! *are* the shipped pipeline and so inherit its correctness — this interpreter is a genuine **second
//! parsing implementation**. Its trust is therefore *earned*, not assumed, by two design legs:
//!
//! 1. **A minimized trusted surface (the shared core).** Two code-mapping passes over the tree
//!    established exactly where the "thin dynamic-dispatch layer" boundary is (`PARSE-HARNESS.md` §13):
//!    a generated parser's *combinator control-flow is fully inlined per-rule as codegen `quote!`
//!    templates* — there is **no shared `impl`** for it — while the *semantic + type layer* survives as
//!    callable runtime. So this interpreter:
//!    - **reuses VERBATIM (Section A)** the shipped [`ParseNode`](crate::ast_pipeline::ParseNode) /
//!      [`ParseContent`](crate::ast_pipeline::ParseContent) types (so the typed AST it serializes is
//!      byte-identical), [`parse_quantifier_bounds`](crate::ast_pipeline::parse_quantifier_bounds),
//!      the [`SemanticRuntimeState`](crate::ast_pipeline::SemanticRuntimeState) checkpoint/rollback
//!      used by speculation, and the [`ASTNode`](crate::ast_pipeline::ASTNode) IR + the in-process
//!      gen-AST loader;
//!    - **re-expresses (Sections B/C)** only the small, parser-AGNOSTIC lexical/speculation primitives
//!      (`match_string`, `match_regex`, the layout consumers, `try_parse`) — mirrored byte-for-byte
//!      from the emitted code in a generated parser, the authoritative behavior — plus the combinator
//!      dispatch (the ordered-choice tournament + `branch_policy`, sequence assembly, the quantifier
//!      loop, lookahead), the return-annotation fold, and the SC-08 value-constraint atom guards
//!      (`@enum`/`@regex`/`@range`/`@len` — `enforce_value_constraints`, STIMULI-SIGNOFF.13.2,
//!      resolved through the same shared registry function codegen compiles the emitted guards
//!      from).
//! 2. **Differential equivalence (the certifying oracle).** The residual — that thin dispatch layer —
//!    is checked against the authoritative generated parser: this module's tests assert the
//!    interpreter is **byte-identical** to the registered `json` parser (via
//!    [`crate::parser_registry::parse_sample_ast_json`]) and to the compile-and-run harness on
//!    synthetic per-combinator grammars. The full-corpus, all-registered-grammars gate is
//!    `PARSE-HARNESS.5`; this module is its subject and `compile_and_parse` is its oracle.
//!
//! # Honest bounds (`PARSE-HARNESS.md` §3.4 / §13.4)
//!
//! This is the interpreter **core**. It is byte-identical to the generated parser on the **structural
//! + return-annotation** surface (ordered choice under the default `longest_match` policy, sequence,
//! the quantifier forms, lookahead, terminals/regex-tokens/layout, rule references, and the full
//! return-annotation fold) plus the accept/reject **verdict** and `furthest_position` — proven on the
//! smoke set. Deferred to `PARSE-HARNESS.5`/`.6` (threaded here so they extend without restructuring,
//! but **not** in the `.4` smoke set): the semantic-directive orchestration that *gates parse outcomes*
//! on the store (`@predicate` branch/pre/post gates, `@emit_fact`/scope effects, the
//! `$reference`-against-content resolution, library import/export), the non-default `branch_policy` /
//! per-branch `@priority` / associativity paths beyond the default, and packrat memoization (a
//! transparent cache — AST-invariant — added in `.5` where the full corpus needs it). No over-claim of
//! a formal all-inputs proof.

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::ast_pipeline::ast_based_generator::{AstBasedGenerator, RegexAtomEmitter};
use crate::ast_pipeline::layout_comments;
use crate::ast_pipeline::semantic_directive_registry::{
    SemanticAssociativity, SemanticBranchPolicy, SemanticValueConstraints,
    effective_rule_value_constraints, parse_semantic_branch_priorities,
};
use crate::ast_pipeline::stimuli_generator::BranchSelectionLogEntry;
use crate::ast_pipeline::unified_return_ast::{ExtractionTarget, NumberValue, UnifiedReturnAST};
use crate::ast_pipeline::pgen_value::insert_object_pair;
use crate::ast_pipeline::{
    late_choice, ASTNode, ASTValue, Annotations, BranchAnnotation, CompiledSemanticRuntimeAnnotations, GroupChild, NodeArena,
    ParseContent, ParseError, ParseNode, ParseResult, PgenValue, SemanticAnnotation, SemanticCloseScopeSpec,
    SemanticFactSpec, SemanticPredicateContentView, SemanticPredicatePhase, SemanticPredicateSpec,
    SemanticRuntimeDelta, SemanticRuntimeDirective, SemanticRuntimeState, SemanticRuntimeTransaction,
    SemanticRuntimeValue, SemanticScopeSpec, Span, TokenValue, UnifiedSemanticAST, UnifiedSemanticProperty,
    UnifiedSemanticValue, compile_semantic_runtime_annotations, parse_canonical_transform_expression,
    parse_quantifier_bounds, parse_semantic_string_list,
};

pub use crate::parse_harness::ParseOutcome;

/// `ENGINE-UNIVERSAL-SERVICES.177`: the interpreter's ceiling of nested rule entries. A reading that meets it ends in
/// [`InterpretError::Resource`]. Not configurable: a later knob keeps this as its default (GRAMORPH, 2026-12-21).
pub const INTERPRETER_DEPTH_LIMIT: usize = 2000;

/// `ENGINE-UNIVERSAL-SERVICES.177`: the resource a reading ran out of. One kind today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    /// The text nests deeper than the reading can follow: the interpreter's ceiling of nested rule entries, or the
    /// generated parser's stack.
    Depth,
}

impl ResourceKind {
    /// The kind's name as the command line and the harness's probe write it.
    pub fn as_str(self) -> &'static str {
        match self {
            ResourceKind::Depth => "depth",
        }
    }
}

/// A structured failure of the interpreter's *setup* plumbing (loading / normalizing the grammar, an
/// unknown entry rule, or a profile the grammar does not declare), or a reading that reached no verdict
/// ([`InterpretError::Resource`]). A *parse rejection* is NOT an error — it is a successful [`ParseOutcome`]
/// with `accepted == false`, exactly as for [`crate::parse_harness::compile_and_parse`].
#[derive(Debug)]
pub enum InterpretError {
    /// The grammar file does not exist / is not readable.
    GrammarNotFound(PathBuf),
    /// The EBNF frontend / normalization pipeline failed to produce a gen-AST for the grammar.
    Load(String),
    /// The requested entry rule is not a rule in the grammar.
    UnknownEntryRule(String),
    /// `ENGINE-UNIVERSAL-SERVICES.176`: the requested profile is not one the grammar declares, after its
    /// `@profile_alias` map. No reading is made: under an undeclared name every `@profiles`-gated rule would be
    /// absent and the reading would look like a verdict on the text. `requested` is the name as asked (trimmed);
    /// `declared` is the grammar's profile universe, sorted. A grammar that declares no profile takes any name.
    UnknownProfile { requested: String, declared: Vec<String> },
    /// The grammar has no rules at all (empty `rule_order`).
    EmptyGrammar,
    /// `ENGINE-UNIVERSAL-SERVICES.177`: the reading met a resource bound and reached NO verdict on the text, neither
    /// an acceptance nor a rejection. Depth: some rule was refused because `limit` rule entries were already open,
    /// and every alternative after it was judged as if that rule did not match, so the whole reading has no answer,
    /// as a generated parse that met the end of its stack has none (`.164`). `position` is the byte offset where the
    /// bound was first met; `limit` is the ceiling in force, 2000 nested rule entries.
    Resource { kind: ResourceKind, position: usize, limit: usize },
}

impl fmt::Display for InterpretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InterpretError::GrammarNotFound(p) => {
                write!(f, "parse-harness interpreter: grammar file not found: {}", p.display())
            }
            InterpretError::Load(msg) => {
                write!(f, "parse-harness interpreter: failed to load/normalize grammar: {msg}")
            }
            InterpretError::UnknownEntryRule(r) => {
                write!(f, "parse-harness interpreter: entry rule '{r}' is not defined in the grammar")
            }
            InterpretError::UnknownProfile { requested, declared } => write!(
                f,
                "parse-harness interpreter: profile '{requested}' is not declared by this grammar, which declares {}",
                declared.join(", ")
            ),
            InterpretError::EmptyGrammar => {
                write!(f, "parse-harness interpreter: grammar defines no rules")
            }
            InterpretError::Resource { kind: ResourceKind::Depth, position, limit } => write!(
                f,
                "parse-harness interpreter: depth limit of {limit} nested rule entries met at byte {position}: no verdict on the text"
            ),
        }
    }
}

impl std::error::Error for InterpretError {}

/// Knobs for [`interpret_parse`]. All optional; [`Default`] mirrors the canonical entry + standard tree.
#[derive(Debug, Clone, Default)]
pub struct InterpretOptions {
    /// Parse from an alternate start symbol; `None` = the grammar's canonical entry: the rule `@entry: true` is attached
    /// to, which the loader puts at `rule_order[0]` (`ENGINE-UNIVERSAL-SERVICES.174`). Entry-rule-agnostic, exactly like the scratch
    /// slot and the compile-and-run harness.
    pub entry_rule: Option<String>,
    /// The requested dialect profile to gate `@profiles` rules against (PARSE-HARNESS.5.1) — e.g.
    /// `Some("pcre2")` for strict regex, `Some("sv_2017")` for SV. A declared `@profile_alias`
    /// SPELLING also resolves here (PROFILE-ALIAS.2 — mirroring the generated
    /// `set_grammar_profile`), so both canonical names and declared aliases are accepted. `None`
    /// (default) = the grammar's declared `@default_profile` if any (DEFAULT-PROFILE.2), else all
    /// rules active. For a REGISTERED grammar you may also pre-normalize with
    /// [`crate::parser_registry::active_grammar_profile`] (idempotent here).
    pub profile: Option<String>,
}

/// Parse `input` against the arbitrary grammar at `grammar_ebnf`, returning the [`ParseOutcome`].
///
/// This is approach 1 of the PARSE-HARNESS tree — an in-process, no-codegen interpreter over the
/// normalized gen-AST, authoritative **by verification** (see the module docs). It reuses the exact
/// shipped `ParseNode`/`ParseContent` types, so `outcome.ast_json` is byte-for-byte what the shipped
/// parser produces.
///
/// # Errors
/// Returns [`InterpretError`] only for *setup* failures (missing grammar file, a normalization
/// failure, an unknown entry rule, a profile the grammar does not declare:
/// [`InterpretError::UnknownProfile`]). A grammar that simply *rejects* the input is a successful
/// `Ok(ParseOutcome { accepted: false, .. })`.
///
/// Requires the `ebnf_dual_run` feature (the EBNF frontend that reads a `.ebnf` directly). To parse
/// from an already-normalized gen-AST without that feature, use [`interpret_parse_gen_ast`].
#[cfg(feature = "ebnf_dual_run")]
pub fn interpret_parse(
    grammar_ebnf: &Path,
    input: &str,
    opts: &InterpretOptions,
) -> Result<ParseOutcome, InterpretError> {
    crate::pgen_trace_low!(
        "parse-harness interpreter: interpret_parse grammar={} entry={:?} input_len={}",
        grammar_ebnf.display(),
        opts.entry_rule,
        input.len()
    );

    let (grammar_tree, rule_order, annotations, grammar_name) =
        load_normalized_gen_ast_for_interpret(grammar_ebnf)?;
    interpret_parse_gen_ast(
        &grammar_name,
        opts.profile.as_deref(),
        &grammar_tree,
        &rule_order,
        annotations.as_ref(),
        opts.entry_rule.as_deref(),
        input,
    )
}

/// STIMULI-SIGNOFF.4.3: like [`interpret_parse`], but with the OR-selection recorder ON — the
/// path-level convenience over [`interpret_parse_gen_ast_with_selections`] (see there for the log
/// semantics). Requires the `ebnf_dual_run` feature exactly like [`interpret_parse`].
#[cfg(feature = "ebnf_dual_run")]
pub fn interpret_parse_with_selections(
    grammar_ebnf: &Path,
    input: &str,
    opts: &InterpretOptions,
) -> Result<(ParseOutcome, Vec<BranchSelectionLogEntry>), InterpretError> {
    crate::pgen_trace_low!(
        "parse-harness interpreter: interpret_parse_with_selections grammar={} entry={:?} input_len={}",
        grammar_ebnf.display(),
        opts.entry_rule,
        input.len()
    );
    let (grammar_tree, rule_order, annotations, grammar_name) =
        load_normalized_gen_ast_for_interpret(grammar_ebnf)?;
    interpret_parse_gen_ast_with_selections(
        &grammar_name,
        opts.profile.as_deref(),
        &grammar_tree,
        &rule_order,
        annotations.as_ref(),
        opts.entry_rule.as_deref(),
        input,
    )
}

/// Shared loading half of the path-level entry points: EBNF frontend → raw AST → the normalized
/// gen-AST triple codegen consumes (LR-elimination on, annotations preserved), plus the grammar
/// name (the `.ebnf` file stem — what codegen normalizes for its layout-policy decision,
/// PARSE-HARNESS.5.1; the empty-string fallback for a nameless path never matches a
/// whitespace-sensitive grammar).
#[cfg(feature = "ebnf_dual_run")]
#[allow(clippy::type_complexity)]
pub(crate) fn load_normalized_gen_ast_for_interpret(
    grammar_ebnf: &Path,
) -> Result<(HashMap<String, ASTNode>, Vec<String>, Option<Annotations>, String), InterpretError> {
    if !grammar_ebnf.is_file() {
        return Err(InterpretError::GrammarNotFound(grammar_ebnf.to_path_buf()));
    }
    let path_str = grammar_ebnf.to_string_lossy().into_owned();
    let envelope = crate::ebnf_frontend::parse_ebnf_file_to_raw_ast_envelope(&path_str)
        .map_err(|e| InterpretError::Load(format!("EBNF frontend: {e}")))?;
    let raw_ast = envelope
        .get("raw_ast")
        .and_then(|v| v.as_array())
        .ok_or_else(|| InterpretError::Load("EBNF envelope has no `raw_ast` array".to_string()))?;
    let pipeline =
        crate::ast_pipeline::RustASTPipeline::new(crate::ast_pipeline::PipelineConfig::default());
    let (grammar_tree, mut rule_order, annotations) = pipeline
        .transform_from_raw_ast(raw_ast)
        .map_err(|e| InterpretError::Load(format!("normalization: {e}")))?;
    let grammar_name = grammar_ebnf
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    // `ENGINE-UNIVERSAL-SERVICES.174`: the declared entry first, as the command line's loader does; a grammar that declares
    // none is refused here as there. Without it a left-recursive entry rule was read from the pass's helper.
    crate::ast_pipeline::semantic_runtime::order_declared_entry_first(
        &grammar_name,
        &mut rule_order,
        annotations.as_ref(),
        crate::ast_pipeline::first_rule_written(raw_ast).as_deref(),
    )
    .map_err(InterpretError::Load)?;
    Ok((grammar_tree, rule_order, annotations, grammar_name))
}

/// Parse `input` against an already-normalized gen-AST (the triple codegen consumes:
/// `grammar_tree` rule-name → body, `rule_order`, and `annotations`). This is the feature-independent
/// core [`interpret_parse`] calls after loading; it is exposed for gates/tests that already hold a
/// gen-AST (e.g. the `PARSE-HARNESS.5` differential gate).
///
/// `entry` selects the start symbol (`None` = `rule_order[0]`).
///
/// `grammar_name` is the grammar's `.ebnf` file stem (e.g. `regex`); it selects the [`LayoutPolicy`]
/// so the interpreter's terminal / regex-token / trailing-layout skipping is byte-identical to the
/// generated parser for whitespace-sensitive grammars (PARSE-HARNESS.5.1). A whitespace-insensitive
/// grammar (the common case) yields the all-`true` policy = the interpreter's prior behavior.
///
/// `active_profile` is the ALREADY-NORMALIZED dialect profile to gate `@profiles` rules against (e.g.
/// `Some("pcre2")` for default regex, `Some("sv_2017")` for SV). `None` resolves to the grammar's
/// declared `@default_profile` if any (DEFAULT-PROFILE.2 — mirroring the generated constructor), else
/// unprofiled → all rules active. Normalize a requested profile via
/// [`crate::parser_registry::active_grammar_profile`] before calling.
pub fn interpret_parse_gen_ast(
    grammar_name: &str,
    active_profile: Option<&str>,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    entry: Option<&str>,
    input: &str,
) -> Result<ParseOutcome, InterpretError> {
    // Recorder OFF — the pre-existing, differential-certified path, byte-identical.
    interpret_parse_gen_ast_core(
        grammar_name,
        active_profile,
        grammar_tree,
        rule_order,
        annotations,
        entry,
        input,
        None,
        false,
    )
    .map(|(outcome, _)| outcome)
}

/// `ENGINE-UNIVERSAL-SERVICES.123`: the interpreter's mirror of a generated parser's `read_refusal`:
/// parse `input` with the grammar's `@refusal` rules live and return the first one that matched. Call
/// it for an input a first pass refused; it never changes that verdict. `None`, at no cost, for a
/// grammar with no `@refusal`.
pub fn interpret_read_refusal(
    grammar_name: &str,
    active_profile: Option<&str>,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    entry: Option<&str>,
    input: &str,
) -> Result<Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal>, InterpretError> {
    let declares = annotations.is_some_and(|annotations| {
        !crate::ast_pipeline::semantic_runtime::compile_refusal_directives(annotations).is_empty()
    });
    if !declares {
        return Ok(None);
    }
    interpret_parse_gen_ast_core(
        grammar_name,
        active_profile,
        grammar_tree,
        rule_order,
        annotations,
        entry,
        input,
        None,
        true,
    )
    .map(|(mut outcome, _)| outcome.refusal.take())
}

/// STIMULI-SIGNOFF.4.3 (design §3.2 front-end (b)): like [`interpret_parse_gen_ast`], but with the
/// OR-selection recorder ON — the parser-agnostic derivation counter for EXTERNAL corpus inputs.
/// On an ACCEPTED parse the second element is the final derivation's OR resolutions, one
/// [`BranchSelectionLogEntry`] per resolved choice point, keyed on the generator's own
/// `"{rule}::{node_path}"` branch-group coordinates — directly foldable by
/// [`crate::ast_pipeline::stimuli_generator::StimuliGenerator::learn_branch_distributions`].
/// Winner-only exact: tournament losers, backtracked speculation, and lookahead probes contribute
/// nothing; memo-replayed subtrees contribute exactly their stored segment. On a REJECTED parse
/// the log is empty (a reject has no derivation to learn from).
pub fn interpret_parse_gen_ast_with_selections(
    grammar_name: &str,
    active_profile: Option<&str>,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    entry: Option<&str>,
    input: &str,
) -> Result<(ParseOutcome, Vec<BranchSelectionLogEntry>), InterpretError> {
    interpret_parse_gen_ast_core(
        grammar_name,
        active_profile,
        grammar_tree,
        rule_order,
        annotations,
        entry,
        input,
        Some(SelectionRecorder::for_grammar(grammar_tree)),
        false,
    )
}

/// `ENGINE-UNIVERSAL-SERVICES.187`: the stack a reading may need to reach [`INTERPRETER_DEPTH_LIMIT`]. The interpreter
/// recurses on Rust's stack, so a reading needs room for its deepest text; measured on a debug build, 2000 entries of
/// `nested := "(" nested ")" | "x"` need 35,707 KiB (about 18 KB an entry). This is that figure with a margin of
/// three and a half for rules whose bodies nest further. A caller with less stack left gets a dedicated parse stack of
/// at least this size: before `.187` such a caller's process ended at 114 levels on 2 MiB, at 458 on 8 MiB (measured).
pub const INTERPRETER_STACK_BYTES: usize = 128 * 1024 * 1024;

/// `ENGINE-UNIVERSAL-SERVICES.149`: mirror the hosts of a generated parser. A text the requested
/// profile's reading refuses is read once more under the profile the grammar says it includes
/// (`@profile_includes`), from a fresh state, as a new generated parser would. The refusal pass
/// reads the requested profile alone, as the generated `read_refusal` does. Since `.187` the readings run where the
/// stack suffices ([`INTERPRETER_STACK_BYTES`]).
#[allow(clippy::too_many_arguments)]
fn interpret_parse_gen_ast_core(
    grammar_name: &str,
    active_profile: Option<&str>,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    entry: Option<&str>,
    input: &str,
    selection_recorder: Option<SelectionRecorder>,
    refusal_pass: bool,
) -> Result<(ParseOutcome, Vec<BranchSelectionLogEntry>), InterpretError> {
    let reservation = crate::dedicated_parse_stack::dedicated_parse_stack_bytes().max(INTERPRETER_STACK_BYTES);
    crate::dedicated_parse_stack::run_scoped_where_the_stack_suffices(
        "pgen-interpret",
        INTERPRETER_STACK_BYTES,
        reservation,
        move || {
            interpret_parse_gen_ast_core_here(
                grammar_name,
                active_profile,
                grammar_tree,
                rule_order,
                annotations,
                entry,
                input,
                selection_recorder,
                refusal_pass,
            )
        },
    )
    .unwrap_or_else(|stopped| match stopped {
        crate::dedicated_parse_stack::DedicatedParseStackError::Panic(payload) => std::panic::resume_unwind(payload),
        crate::dedicated_parse_stack::DedicatedParseStackError::Spawn(err) => {
            Err(InterpretError::Load(format!("no parse stack for the reading: {err}")))
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn interpret_parse_gen_ast_core_here(
    grammar_name: &str,
    active_profile: Option<&str>,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    entry: Option<&str>,
    input: &str,
    selection_recorder: Option<SelectionRecorder>,
    refusal_pass: bool,
) -> Result<(ParseOutcome, Vec<BranchSelectionLogEntry>), InterpretError> {
    // `ENGINE-UNIVERSAL-SERVICES.176`: the one door of every gen-AST entry point refuses a profile the grammar does
    // not declare before any reading, as `ast_pipeline` and the embedding API do (`.171`). The profile a reading
    // includes (`@profile_includes`, below) is the grammar's own, so only the requested one is checked.
    if let (Some(requested), Some(annotations)) = (active_profile, annotations)
        && let Err(declared) = crate::ast_pipeline::resolve_requested_profile(annotations, requested)
            .map_err(|err| InterpretError::Load(format!("profile directives: {err}")))?
    {
        return Err(InterpretError::UnknownProfile { requested: requested.trim().to_string(), declared });
    }
    let record_selections = selection_recorder.is_some();
    let mut included = None;
    let first = interpret_parse_gen_ast_once(
        grammar_name,
        active_profile,
        grammar_tree,
        rule_order,
        annotations,
        entry,
        input,
        selection_recorder,
        refusal_pass,
        &mut included,
    );
    // `ENGINE-UNIVERSAL-SERVICES.177`: as `read_with_profile_inclusion`, the generated parser's door: a first reading
    // that did not accept, a rejection or no verdict (`Resource`), is read again under the included profile; an
    // acceptance there stands, anything else gives back the first reading. A setup error is not read again.
    let first_accepted = match &first {
        Ok(reading) => reading.0.accepted,
        Err(InterpretError::Resource { .. }) => false,
        Err(_) => return first,
    };
    let Some(included) = included.filter(|_| !first_accepted && !refusal_pass) else {
        return first;
    };
    let mut not_read = None;
    let second = interpret_parse_gen_ast_once(
        grammar_name,
        Some(included.as_str()),
        grammar_tree,
        rule_order,
        annotations,
        entry,
        input,
        record_selections.then(|| SelectionRecorder::for_grammar(grammar_tree)),
        false,
        &mut not_read,
    );
    match second {
        Ok(second) if second.0.accepted => Ok(second),
        Ok(_) | Err(InterpretError::Resource { .. }) => first,
        Err(setup) => Err(setup),
    }
}

#[allow(clippy::too_many_arguments)]
fn interpret_parse_gen_ast_once(
    grammar_name: &str,
    active_profile: Option<&str>,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    entry: Option<&str>,
    input: &str,
    selection_recorder: Option<SelectionRecorder>,
    refusal_pass: bool,
    included_profile: &mut Option<String>,
) -> Result<(ParseOutcome, Vec<BranchSelectionLogEntry>), InterpretError> {
    let entry_rule = match entry {
        Some(e) => {
            if !grammar_tree.contains_key(e) {
                return Err(InterpretError::UnknownEntryRule(e.to_string()));
            }
            e.to_string()
        }
        None => rule_order
            .first()
            .filter(|r| grammar_tree.contains_key(*r))
            .cloned()
            .or_else(|| grammar_tree.keys().next().cloned())
            .ok_or(InterpretError::EmptyGrammar)?,
    };

    // Compile the semantic-runtime registry EXACTLY as codegen does at generation time
    // (`compile_semantic_runtime_annotations` is the same function codegen calls at
    // `ast_based_generator.rs:6586` before freezing the literal into the generated parser). A grammar
    // whose annotations fail to compile cannot have a generated-parser oracle either, so surfacing the
    // compile error as a setup failure mirrors the codegen abort.
    let default_annotations = Annotations::default();
    let compiled_sem =
        compile_semantic_runtime_annotations(annotations.unwrap_or(&default_annotations))
            .map_err(|e| InterpretError::Load(format!("semantic-runtime compile: {e}")))?;

    // Mirror the generated constructor: the state starts empty with the compiled `@predicate_def`
    // registry installed (the generated parser does `set_predicate_defs(clone_predicate_defs())`).
    let mut semantic_state = SemanticRuntimeState::new();
    semantic_state.set_predicate_defs(compiled_sem.clone_predicate_defs());
    // `ENGINE-UNIVERSAL-SERVICES.89`: mirror the generated constructor's second seed — the kinds
    // declared `visibility: lexical`, read from the SAME compiled registry codegen burns in.
    semantic_state.set_lexical_fact_kinds(compiled_sem.lexical_fact_kinds());
    // `ENGINE-UNIVERSAL-SERVICES.161`: and its third, for a grammar that declares how its language spells a character.
    semantic_state.set_character_spellings(compiled_sem.character_spellings());

    // `DEFAULT-PROFILE.2` / `PROFILE-ALIAS.2`: mirror the generated setter — an
    // EXPLICIT requested spelling resolves through the grammar's declared
    // `@profile_alias` map (case-insensitive; unmatched spellings pass through,
    // and canonical names are never alias keys so the resolve is idempotent for
    // an already-normalized profile); an UNSPECIFIED profile resolves to the
    // declared `@default_profile`. Both are the same compiled values codegen
    // burns into the generated parser, so the interpreter's `@profiles` gating
    // is byte-identical with no caller cooperation.
    let active_profile = active_profile
        .map(|s| compiled_sem.resolve_profile_alias(s).to_string())
        .or_else(|| compiled_sem.default_profile().map(|s| s.to_string()));
    // `ENGINE-UNIVERSAL-SERVICES.149`: what the caller reads to decide a second reading.
    *included_profile =
        crate::ast_pipeline::profile_included_for(active_profile.as_deref(), &compiled_sem);

    // STIMULI-SIGNOFF.13.2: the per-rule SC-08 value-constraint sets, resolved through the SAME
    // shared function codegen compiles the emitted atom guards from. Rules without constraints
    // (every rule of every shipped grammar today) are simply absent.
    let value_constraints: rustc_hash::FxHashMap<&str, SemanticValueConstraints> = grammar_tree
        .keys()
        .filter_map(|rule| {
            let constraints = effective_rule_value_constraints(annotations, rule);
            (!constraints.is_empty()).then(|| (rule.as_str(), constraints))
        })
        .collect();

    // RGX-0078.5.d.4.i — the node arena is a local created BEFORE the interpreter,
    // so `'i` (the node/borrow lifetime) unifies to this scope; the `input` borrow
    // is reborrowed down to it, and the whole tree is walked to owned JSON before
    // this function returns (the arena drops here = mass free + runs each leaf's
    // String/Value destructor). Nothing carrying `'i` escapes (`ParseOutcome` is
    // fully owned).
    let mut refusal_rules = std::collections::BTreeMap::new();
    if let Some(annotations) = annotations {
        for (rule, payload) in crate::ast_pipeline::semantic_runtime::compile_refusal_directives(annotations) {
            let directive = payload
                .map_err(|e| InterpretError::Load(format!("rule '{rule}': {e}")))?;
            refusal_rules.insert(rule, directive);
        }
    }
    let node_arena = NodeArena::new();
    let mut interp = Interp {
        refusal_rules,
        refusal_pass,
        refusal_hit: None,
        arena: &node_arena,
        grammar: grammar_tree,
        // ENGINE-UNIVERSAL-SERVICES.46 (c) — see the fields' doc comments.
        profile_gate_bypass_depth: 0,
        lookahead_vacuity_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
        annotations,
        layout: grammar_layout_policy(&compiled_sem),
        comment_forms: compiled_sem.comment_forms().to_vec(),
        regex_emitter: RegexAtomEmitter::for_grammar(grammar_name, annotations),
        regex_atom_cache: std::cell::RefCell::new(HashMap::new()),
        active_profile,
        input,
        position: 0,
        furthest_position: 0,
        depth: 0,
        max_depth: INTERPRETER_DEPTH_LIMIT,
        ceiling_position: None,
        rule_frames: Vec::new(),
        frames_start_in_order: true,
        // SV-CORPUS-GRAD.3.12 — see the field's doc comment.
        recursion_block_floor: usize::MAX,
        semantic_state,
        compiled_sem,
        memo: rustc_hash::FxHashMap::default(),
        memo_fail: rustc_hash::FxHashSet::default(),
        memo_fail_tainted: rustc_hash::FxHashMap::default(),
        value_constraints,
        selection_recorder,
    };

    // Mirror `parse_full`: parse the entry rule, consume trailing layout, then require the whole input
    // was consumed. A prefix-only parse is a REJECT (accepted == false), not an error. The trailing
    // consume is gated by the layout policy — a whitespace-sensitive grammar (regex) treats trailing
    // whitespace as significant (`allow_trailing_layout`, ast_based_generator.rs:1144).
    // `ENGINE-UNIVERSAL-SERVICES.139`: as in the generated `parse`, the tree that leaves the parse holds no undecided node.
    let parsed = interp
        .parse_rule(&entry_rule)
        .map(|node| late_choice::settled(node, &interp.semantic_state.late_answers(), interp.arena));
    let mut outcome = match parsed {
        Ok(node) => {
            if interp.layout.allow_trailing_layout {
                interp.consume_layout_for_terminal("");
            }
            if interp.position == interp.input.len() {
                // FINAL-PHASE-PREDICATE.2: discharge whole-input `phase: final`
                // obligations against the now-complete store — the interpreter
                // mirror of the generated parser's `parse_full` discharge. A
                // failing obligation (e.g. a named reference whose definition
                // never appeared) turns the full-consume parse into a REJECT.
                // The `compare` comparator asserts verdict + furthest_position +
                // typed AST only, and discharge leaves `furthest_position`
                // untouched, so a discharge-reject is byte-identical to the
                // oracle's `ContextualError` reject regardless of the free-form
                // error string.
                match interp
                    .semantic_state
                    .discharge_deferred_obligations_on(interp.compiled_sem.tree_measures(), || node.content.to_shaped_value(interp.arena))
                {
                    Ok(()) => {
                        let ast_json = serde_json::to_value(&node).map_err(|e| {
                            InterpretError::Load(format!("failed to serialize typed AST: {e}"))
                        })?;
                        ParseOutcome {
                            accepted: true,
                            furthest_position: interp.furthest_position,
                            error: None,
                            ast_json: Some(ast_json),
                            refusal: None,
                        }
                    }
                    Err((_position, message)) => ParseOutcome {
                        accepted: false,
                        furthest_position: interp.furthest_position,
                        error: Some(message),
                        ast_json: None,
                        refusal: None,
                    },
                }
            } else {
                ParseOutcome {
                    accepted: false,
                    furthest_position: interp.furthest_position,
                    error: Some(format!(
                        "Parser did not consume full input at position {}",
                        interp.position
                    )),
                    ast_json: None,
                    refusal: None,
                }
            }
        }
        Err(e) => ParseOutcome {
            accepted: false,
            furthest_position: interp.furthest_position,
            error: Some(format!("{e:?}")),
            ast_json: None,
            refusal: None,
        },
    };
    // `ENGINE-UNIVERSAL-SERVICES.177`: a reading that met the ceiling anywhere, the trailing layout included, has no
    // outcome of its own, be it a tree or a mismatch, under either kind of choice: as the generated parser's
    // `unless_the_stack_was_spent` (`.164`).
    if let Some(position) = interp.ceiling_position {
        return Err(InterpretError::Resource { kind: ResourceKind::Depth, position, limit: interp.max_depth });
    }
    outcome.refusal = interp.refusal_hit.take();
    // STIMULI-SIGNOFF.4.3: only an ACCEPTED parse yields a derivation — a rejected/prefix parse's
    // residual entries are not a derivation and are dropped.
    let selections = if outcome.accepted {
        interp
            .selection_recorder
            .take()
            .map(|recorder| recorder.log)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    Ok((outcome, selections))
}

/// Intern a grammar-derived string to `&'static str`.
///
/// The shipped `ParseNode.rule_name` and `ParseContent::Quantified(_, label)` are `&'static str` —
/// compile-time literals in a generated parser. An interpreter over an *arbitrary* grammar has runtime
/// `String` rule-names / quantifier-labels / annotation-literals, so to reuse the exact `ParseNode`
/// type (and thus produce a byte-identical serialized AST) it must hand out `&'static str`. The set of
/// such strings is *finite per grammar* (rule names, the handful of quantifier labels, the annotation
/// literals), so a process-global dedup+leak is bounded: each distinct string is leaked at most once,
/// ever. This is the standard "intern to `'static`" pattern; for a probe/gate tool the bounded,
/// one-time-per-string leak is deliberate and acceptable.
fn intern(s: &str) -> &'static str {
    static INTERN: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let map = INTERN.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().expect("intern mutex poisoned");
    if let Some(&existing) = guard.get(s) {
        return existing;
    }
    let leaked: &'static str = Box::leak(s.to_string().into_boxed_str());
    guard.insert(s.to_string(), leaked);
    leaked
}

/// Intern a grammar-derived string to the THIN `&'static &'static str` the
/// slimmed carrier fields hold (RGX-0078.5.j.4 `-0212`): a second-level
/// dedup+leak atop [`intern`], so each distinct string costs exactly one
/// leaked `String` plus one leaked 8-byte reference slot, ever. A generated
/// parser gets this level for free via static promotion of `&"literal"`; the
/// interpreter mirrors it here.
fn intern_ref(s: &str) -> &'static &'static str {
    static INTERN_REF: OnceLock<Mutex<HashMap<String, &'static &'static str>>> = OnceLock::new();
    let map = INTERN_REF.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().expect("intern_ref mutex poisoned");
    if let Some(&existing) = guard.get(s) {
        return existing;
    }
    let leaked: &'static &'static str = Box::leak(Box::new(intern(s)));
    guard.insert(s.to_string(), leaked);
    leaked
}

/// A grammar's layout/whitespace-skipping policy — whether the parser skips leading layout
/// (whitespace + comments) before matching terminals / regex-tokens, and trailing layout at the end
/// of a full parse. Most grammars are whitespace-INSENSITIVE (all three `true`, layout is skipped),
/// but a few are whitespace-SENSITIVE where layout is literal input.
///
/// # PARSE-HARNESS.5.1 — why this exists (the regex fidelity fix)
///
/// The interpreter must reproduce the generated parser **byte-for-byte**. On a regex input like
/// `\Q]\E* ?` an unconditional layout skip would consume the literal space and bind the `?` as a lazy
/// `quant_suffix` (`greediness:"lazy"`) where the generated regex parser leaves the space in place and
/// the suffix empty (`greediness:[]`) — the exact divergence PARSE-HARNESS.5's measurement recorded.
///
/// # WS-DIRECTIVE.2 — one source of truth
///
/// Since `WS-DIRECTIVE.2`, both codegen and this interpreter derive the policy from the grammar's
/// OWN declaration — the grammar-level `@whitespace_sensitive:` directive, compiled by
/// `semantic_runtime::compile_layout_sensitivity` (the historical grammar-NAME gate is retired):
/// - `skip_layout_for_terminals` ⟷ codegen's `allow_layout_skip_for_terminals` = `!terminals`,
/// - `skip_layout_for_regexes`   ⟷ codegen's `allow_layout_skip_for_regexes`   = `!regex_tokens`,
/// - `allow_trailing_layout`     ⟷ codegen's `allow_trailing_layout`           = `!trailing`.
///
/// The differential-equivalence gate (PARSE-HARNESS.5) is the runtime drift guard: once `regex` is
/// CERTIFIED byte-identical, any future codegen change to its whitespace handling that is not mirrored
/// here fails the gate (the un-fakeable oracle leg per `DOCTRINE_ENFORCEMENT.md` §6.1).
#[derive(Debug, Clone, Copy)]
struct LayoutPolicy {
    /// Skip leading layout before a string terminal (`match_string`). `false` ⇒ terminals are
    /// whitespace-sensitive (regex).
    skip_layout_for_terminals: bool,
    /// Skip leading layout before a regex-token (`match_regex`). `false` ⇒ regex-tokens are
    /// whitespace-sensitive (regex, systemverilog_preprocessor).
    skip_layout_for_regexes: bool,
    /// Consume trailing layout after the entry rule before the end-of-input check. `false` ⇒ trailing
    /// whitespace is significant (regex).
    allow_trailing_layout: bool,
    /// `ENGINE-UNIVERSAL-SERVICES.129`: the white space the skipper takes, the grammar's `@whitespace_characters:`
    /// declaration (the engine's four when it declares none): the same value codegen writes its skipper from.
    whitespace: crate::ast_pipeline::LayoutWhitespace,
}

impl LayoutPolicy {
    /// `ENGINE-UNIVERSAL-SERVICES.140`: a captured text as the store and a question receive it. Its outer blanks are
    /// layout, unless neither the terminals nor the regex tokens of the grammar skip layout: then they are content.
    /// Mirror of codegen's `captured_blank_is_content`.
    fn captured_text<'t>(&self, text: &'t str) -> &'t str {
        if self.skip_layout_for_terminals || self.skip_layout_for_regexes {
            text.trim()
        } else {
            text
        }
    }
}

/// Compute a grammar's [`LayoutPolicy`] from its compiled semantic-runtime annotations — the SAME
/// `@whitespace_sensitive:` declaration codegen consumes (`AstBasedGenerator::layout_sensitivity`),
/// so the two implementations cannot drift by construction (see [`LayoutPolicy`]).
fn grammar_layout_policy(
    compiled: &crate::ast_pipeline::CompiledSemanticRuntimeAnnotations,
) -> LayoutPolicy {
    let sensitivity = compiled.layout_sensitivity();
    LayoutPolicy {
        skip_layout_for_terminals: !sensitivity.terminals,
        skip_layout_for_regexes: !sensitivity.regex_tokens,
        allow_trailing_layout: !sensitivity.trailing,
        whitespace: compiled.layout_whitespace(),
    }
}

/// Is `annotation` the rule's `@transform` directive? Mirrors codegen's `semantic_directive_name`
/// (`ast_based_generator.rs:6514/6955`): a named directive matches on its normalized name; an unnamed
/// `TransformExpr` defaults to the `transform` directive. The canonical-parse guard at the call site is
/// the real filter, so this only needs to exclude a differently-named directive.
fn annotation_is_transform_directive(annotation: &SemanticAnnotation) -> bool {
    if let Some(name) = annotation.name() {
        let normalized = name.trim().to_ascii_lowercase();
        if !normalized.is_empty() {
            return normalized == "transform";
        }
    }
    matches!(annotation.ast(), UnifiedSemanticAST::TransformExpr { .. })
}

/// Mirror the generated `span_text.parse::<T>().unwrap_or(D).to_string()` for the canonical `@transform`
/// target types (`ast_based_generator.rs:4116-4119`). On parse failure the default expression is used,
/// parsed as the same type (matching `unwrap_or(D)`); a non-numeric target (`String`/`str`/unknown) is
/// the identity, since codegen's `parse::<String>()` is infallible and yields the text itself.
fn numeric_span_transform(target_type: &str, default_expr: &str, text: &str) -> String {
    fn parse_or_default<T>(text: &str, default_expr: &str) -> String
    where
        T: std::str::FromStr + ToString,
    {
        text.parse::<T>()
            .or_else(|_| default_expr.parse::<T>())
            .map(|v| v.to_string())
            .unwrap_or_else(|_| default_expr.trim().to_string())
    }
    // Codegen interpolates the type verbatim into `parse::<#target_type>()`; take the leaf so a
    // path-qualified type (`std::primitive::usize`) still dispatches.
    let leaf = target_type.rsplit("::").next().unwrap_or(target_type).trim();
    match leaf {
        "usize" => parse_or_default::<usize>(text, default_expr),
        "u8" => parse_or_default::<u8>(text, default_expr),
        "u16" => parse_or_default::<u16>(text, default_expr),
        "u32" => parse_or_default::<u32>(text, default_expr),
        "u64" => parse_or_default::<u64>(text, default_expr),
        "u128" => parse_or_default::<u128>(text, default_expr),
        "isize" => parse_or_default::<isize>(text, default_expr),
        "i8" => parse_or_default::<i8>(text, default_expr),
        "i16" => parse_or_default::<i16>(text, default_expr),
        "i32" => parse_or_default::<i32>(text, default_expr),
        "i64" => parse_or_default::<i64>(text, default_expr),
        "i128" => parse_or_default::<i128>(text, default_expr),
        "f32" => parse_or_default::<f32>(text, default_expr),
        "f64" => parse_or_default::<f64>(text, default_expr),
        "bool" => parse_or_default::<bool>(text, default_expr),
        _ => text.to_string(),
    }
}

/// The dynamic-dispatch interpreter state. `'g` = the borrowed gen-AST; `'i` = the input string.
/// STIMULI-SIGNOFF.4.3 — one `Or` choice point's identity for selection recording: the same
/// `"{rule}::{node_path}"` branch-group key the stimuli generator's coverage record and learned
/// distributions use, so interpreter-attributed derivations and generator-attributed derivations
/// speak identical coordinates (design §3.2 front-end (b)).
struct OrSite {
    group_key: String,
    total_branches: usize,
}

/// STIMULI-SIGNOFF.4.3 — the default-OFF selection recorder (`None` on every pre-existing entry
/// point, so the differential-certified paths are untouched). `sites` maps each `Or` node —
/// addressed by its alternatives-buffer pointer, stable for the lifetime of the borrowed
/// gen-AST — to its structural identity, so no path threading is needed through the certified
/// dispatch signatures. `log` accumulates the FINAL derivation's OR resolutions with
/// winner-only exactness: `parse_or` keeps only the winning branch's segment, `try_parse`
/// truncates on failure, lookahead speculation is always discarded, and memo entries replay
/// their body's segment on hits.
struct SelectionRecorder {
    sites: HashMap<usize, OrSite>,
    log: Vec<BranchSelectionLogEntry>,
}

impl SelectionRecorder {
    /// Build the Or-site map for a normalized gen-AST — the traversal (and therefore the
    /// `node_path` spelling: `root` at each rule body, `/oN` Or alternative, `/sN` sequence
    /// element, `/q` quantified child, `/l` lookahead child, `/a` atom-wrapped node) mirrors the
    /// generator's `collect_branch_groups`, which defines the group-key universe.
    fn for_grammar(grammar_tree: &HashMap<String, ASTNode>) -> Self {
        let mut sites = HashMap::new();
        for (rule_name, body) in grammar_tree {
            Self::collect_or_sites(rule_name, body, "root", &mut sites);
        }
        SelectionRecorder {
            sites,
            log: Vec::new(),
        }
    }

    fn collect_or_sites(
        rule_name: &str,
        node: &ASTNode,
        node_path: &str,
        sites: &mut HashMap<usize, OrSite>,
    ) {
        match node {
            ASTNode::Or { alternatives } => {
                // An empty-alternative `Or` is skipped: it resolves no branch, and an empty
                // `Vec`'s dangling buffer pointer is shared across instances (not a valid key).
                if !alternatives.is_empty() {
                    sites.insert(
                        alternatives.as_ptr() as usize,
                        OrSite {
                            group_key: format!("{}::{}", rule_name, node_path),
                            total_branches: alternatives.len(),
                        },
                    );
                }
                for (idx, alternative) in alternatives.iter().enumerate() {
                    let alt_path = format!("{}/o{}", node_path, idx);
                    Self::collect_or_sites(rule_name, alternative, &alt_path, sites);
                }
            }
            ASTNode::Sequence { elements } => {
                for (idx, element) in elements.iter().enumerate() {
                    let element_path = format!("{}/s{}", node_path, idx);
                    Self::collect_or_sites(rule_name, element, &element_path, sites);
                }
            }
            ASTNode::Quantified { element, .. } => {
                let quantified_path = format!("{}/q", node_path);
                Self::collect_or_sites(rule_name, element, &quantified_path, sites);
            }
            ASTNode::Lookahead { element, .. } => {
                let lookahead_path = format!("{}/l", node_path);
                Self::collect_or_sites(rule_name, element, &lookahead_path, sites);
            }
            ASTNode::Atom { value } => {
                if let ASTValue::Node(node) = value {
                    let atom_path = format!("{}/a", node_path);
                    Self::collect_or_sites(rule_name, node, &atom_path, sites);
                }
            }
        }
    }
}

struct Interp<'g, 'i> {
    /// RGX-0078.5.d.4.i — the per-parse node arena (candidate B). Children built
    /// during interpretation are allocated here and referenced as `&'i` borrows,
    /// mirroring the generated parser's arena so the typed AST is byte-identical.
    /// Created in `interpret_parse_gen_ast_core` and passed by reference, so `'i`
    /// unifies to the arena's scope (input is reborrowed down to it).
    arena: &'i NodeArena<'i>,
    grammar: &'g HashMap<String, ASTNode>,
    /// ⭐⭐⭐ `ENGINE-UNIVERSAL-SERVICES.46` (c) — depth of the profile-gate bypass currently in
    /// effect, mirroring the generated parser's `profile_gate_bypass_depth` field and set under the
    /// SAME emission condition (a NEGATIVE lookahead whose body can reach a `@profiles`-gated rule).
    /// While non-zero the rule-entry `@profiles` guard is skipped AND the packrat memo is suspended.
    ///
    /// A `@profiles` gate does not remove a rule, it makes the rule backtrack unconditionally, and a
    /// negative lookahead fails only when its body MATCHED — so `!X` succeeded VACUOUSLY once `X`
    /// was gated away, and the NARROWER profile accepted strings a wider one rejects. A lookahead is
    /// a CONSTRAINT, not a production; removing its subject from a dialect must not loosen it.
    /// The memo must be suspended with it: the key is `(rule, position)` and carries no profile bit,
    /// so a bypassed success would otherwise be replayed by an ordinary call at the same position.
    profile_gate_bypass_depth: usize,
    /// `ENGINE-UNIVERSAL-SERVICES.46` (c) — memoized `(lookahead-body pointer, active profile) ->
    /// is the guard vacuous here`. `parse_lookahead` is hot and the answer is a pure function of the
    /// grammar and the profile, neither of which moves during a parse.
    lookahead_vacuity_cache: std::cell::RefCell<std::collections::HashMap<(usize, String), bool>>,
    annotations: Option<&'g Annotations>,
    /// The grammar's layout/whitespace-skipping policy (PARSE-HARNESS.5.1) — consulted by
    /// `match_string`, `match_regex`, and the trailing-layout consume so the interpreter is
    /// byte-identical to the generated parser for whitespace-sensitive grammars (regex).
    layout: LayoutPolicy,
    /// The comments the grammar declares with `@comments:` (`ENGINE-UNIVERSAL-SERVICES.161`): what the two layout
    /// skippers (`consume_layout_for_terminal` / `consume_layout_for_regex`) take beside white space. The same
    /// declaration codegen writes the parser's table from, read through the same functions (`layout_comments`).
    comment_forms: Vec<layout_comments::CommentForm<String>>,
    /// GRAMMAR-WELLFORMED.H.22 — codegen's own per-atom regex emission decision (the effective
    /// pattern after `@token_class`/`@charset`/`@pattern` steering, and whether leading layout is
    /// skipped). Built ONCE per parse from codegen's kernel, so the two cannot drift, and memoized per `(rule, raw pattern)` because `parse_atom` is hot.
    regex_emitter: RegexAtomEmitter,
    regex_atom_cache: std::cell::RefCell<HashMap<(String, String), (String, bool)>>,
    /// The active (already-normalized) dialect profile (`Some("pcre2")` for default regex,
    /// `Some("sv_2017")` for SV, `None` = unprofiled). A rule annotated `@profiles` is excluded when the
    /// active profile is not among its allowed profiles (PARSE-HARNESS.5.1) — mirrors codegen's
    /// `rule_profile_is_enabled`. `None` ⇒ all rules active (matches codegen's `None` case).
    active_profile: Option<String>,
    /// `ENGINE-UNIVERSAL-SERVICES.123`: the `@refusal` rules, the second-pass switch, and the first
    /// rule that matched. Mirrors the generated `parse_<rule>` wrapper.
    refusal_rules: std::collections::BTreeMap<String, crate::ast_pipeline::semantic_runtime::RefusalDirective>,
    refusal_pass: bool,
    refusal_hit: Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal>,
    input: &'i str,
    position: usize,
    /// The deepest input byte any branch reached (even after backtracking) — updated monotonically at
    /// each rule entry, exactly as the generated parser does. This is the A2.2/A2.3-grade reject locus.
    furthest_position: usize,
    depth: usize,
    /// The ceiling of nested rule entries ([`INTERPRETER_DEPTH_LIMIT`]).
    max_depth: usize,
    /// `ENGINE-UNIVERSAL-SERVICES.177` — where the ceiling was first met, once and for the whole reading. From then on
    /// every rule entry is refused at once, so the way back costs one refusal for each alternative left and no second
    /// descent, and the reading ends in [`InterpretError::Resource`] whatever its outcome: some rule was refused for
    /// lack of depth, and every alternative after it was judged as if that rule did not match. The generated parser
    /// does the same with its stack (`RecursionGuard::ceiling_position`, `unless_the_stack_was_spent`, `.164`).
    ceiling_position: Option<usize>,
    /// `ENGINE-UNIVERSAL-SERVICES.177` — the live rule entries, `(rule, start byte)`, oldest first: the interpreter's
    /// form of the generated `RecursionGuard::rule_id_stack`, read by the cycle check ([`Self::blocking_frame`]).
    rule_frames: Vec<(&'static str, usize)>,
    /// Mirror of `RecursionGuard::starts_in_order`: every frame began at or after the one below it, so the cycle check
    /// may stop at the first frame that began before the position it asks about. Cleared for the reading once a frame
    /// begins before its parent (a lookbehind), when the whole stack is read.
    frames_start_in_order: bool,
    /// SV-CORPUS-GRAD.3.12 — the RECURSION-TAINT FLOOR, mirror of the generated parser's `recursion_block_floor`
    /// (`ENGINE-UNIVERSAL-SERVICES.177`; a counter of ceiling trips before it). The lowest index into `rule_frames` of
    /// a frame that blocked a cycle while the current body ran, `usize::MAX` for none. A block by a frame below the
    /// memoized rule's own makes the body's FAILURE a fact about its callers, not about `(rule, position)`, so
    /// `memoized_call` does not file it; a block owned by the body's own subtree is harmless. A SUCCESS is filed
    /// either way, as on the generated side, where refusing it regressed four corpus files.
    recursion_block_floor: usize,
    /// Reused VERBATIM (Section A): speculation snapshots/restores it, faithfully. Populated by the
    /// `.6.2` semantic-directive orchestration mirror (`with_rule_transaction` + the branch machinery);
    /// for a grammar with no semantic directives it stays empty, so it never perturbs the typed AST.
    semantic_state: SemanticRuntimeState,
    /// The COMPILED semantic-runtime registry (Section A, reused verbatim): the same
    /// `compile_semantic_runtime_annotations` output codegen freezes into a generated parser
    /// (`ast_based_generator.rs:6586`), compiled here in-process from the identical gen-AST
    /// `Annotations`. Drives the `.6.2` orchestration mirror: pre/branch/post predicates, effect
    /// directives, branch-start inline actions, library phases, and `needs_raw_post_capture_for_rule`.
    compiled_sem: CompiledSemanticRuntimeAnnotations,
    /// The split packrat memo, mirrored from the generated `memoized_call`
    /// (`ast_based_generator.rs:6440`, PARSE-TERMINATION.6): successes carry the BODY's node + the
    /// captured raw content + the semantic delta (replayed on hit); failures live in the lean
    /// `memo_fail` set keyed `(rule, position)` ONLY. The rule transaction WRAPS the memo, so a rule's
    /// own gates/effects are never cached; store-TAINTED bodies (transitively evaluated ≥1 predicate)
    /// are EPOCH-STAMPED and replayable only while the store write epoch is unchanged
    /// (MEMO-STORE-SOUNDNESS.2 taint gate — the `sem_memo_wrapper` / `sem_memo_success_*` sound pins),
    /// so a stale store-dependent entry can never replay.
    memo: rustc_hash::FxHashMap<(&'static str, usize), InterpMemoEntry<'i>>,
    /// The failure half of the split memo (see `memo`).
    memo_fail: rustc_hash::FxHashSet<(&'static str, usize)>,
    /// STIMULI-SIGNOFF.13.2 — the SC-08 value-constraint guard mirror's per-rule constraint sets
    /// (`@enum` / `@regex` / `@range` / `@len`), computed once at construction via the SAME shared
    /// resolution codegen compiles the emitted guards from
    /// (`effective_rule_value_constraints`). Only rules with a non-empty set appear, so the
    /// per-atom lookup in `enforce_value_constraints` is a single hash probe returning `None` for
    /// every unconstrained rule. Empty for every shipped grammar (none declares a value
    /// constraint), so the differential-certified surfaces are untouched.
    value_constraints: rustc_hash::FxHashMap<&'g str, SemanticValueConstraints>,
    /// MEMO-STORE-SOUNDNESS.2 — store-tainted failures, epoch-stamped (mirror of the generated
    /// `memo_fail_tainted`).
    memo_fail_tainted: rustc_hash::FxHashMap<(&'static str, usize), u64>,
    /// STIMULI-SIGNOFF.4.3 — the OR-selection recorder. `None` (every pre-existing entry point) =
    /// OFF: every recorder helper is a no-op, so the differential-certified parse paths are
    /// untouched. `Some` only via `interpret_parse_gen_ast_with_selections` /
    /// `interpret_parse_with_selections` (the external-corpus derivation-counting front-end).
    selection_recorder: Option<SelectionRecorder>,
}

/// One success entry of the interpreter's split memo — the mirror of the generated `MemoEntry` minus
/// the coverage lane (the interpreter has no coverage recording; that is a registry/cert surface).
#[derive(Clone)]
struct InterpMemoEntry<'i> {
    node: ParseNode<'i>,
    raw_semantic_content: Option<ParseContent<'i>>,
    end_pos: usize,
    semantic_delta: Option<SemanticRuntimeDelta>,
    /// MEMO-STORE-SOUNDNESS.2 — `Some(write_epoch_at_insert)` for a store-tainted body (mirror of
    /// the generated `MemoEntry::tainted_at_epoch`); validated on every hit, evicted when stale.
    tainted_at_epoch: Option<u64>,
    /// STIMULI-SIGNOFF.4.3 — the body's OR-selection segment, captured at insert and replayed on
    /// every hit so the selection log stays EXACT across packrat replay (a memo-hit subtree in the
    /// final derivation still contributes its choices). `None` whenever the recorder is OFF.
    selections: Option<Vec<BranchSelectionLogEntry>>,
}

impl<'g, 'i> Interp<'g, 'i> {
    // ── STIMULI-SIGNOFF.4.3: selection-recorder helpers (all no-ops when the recorder is OFF) ──────

    /// Current selection-log length — the checkpoint value for truncate/split. 0 when OFF.
    fn selection_log_len(&self) -> usize {
        self.selection_recorder
            .as_ref()
            .map(|r| r.log.len())
            .unwrap_or(0)
    }

    /// Discard every entry recorded past `len` (a failed/discarded speculation's entries).
    fn truncate_selection_log(&mut self, len: usize) {
        if let Some(recorder) = self.selection_recorder.as_mut() {
            recorder.log.truncate(len);
        }
    }

    /// Remove and return the entries recorded past `len` (one tournament attempt's segment).
    fn split_off_selection_log(&mut self, len: usize) -> Vec<BranchSelectionLogEntry> {
        match self.selection_recorder.as_mut() {
            Some(recorder) => recorder.log.split_off(len),
            None => Vec::new(),
        }
    }

    /// Re-append a previously split-off (or memo-replayed) segment.
    fn extend_selection_log(&mut self, segment: Vec<BranchSelectionLogEntry>) {
        if let Some(recorder) = self.selection_recorder.as_mut() {
            recorder.log.extend(segment);
        }
    }

    /// Copy the entries recorded past `len` (for a memo entry's stored segment). `None` when OFF,
    /// so the memo carries zero recording cost on the certified paths.
    fn selection_log_segment(&self, len: usize) -> Option<Vec<BranchSelectionLogEntry>> {
        self.selection_recorder
            .as_ref()
            .map(|r| r.log[len..].to_vec())
    }

    /// Record one resolved OR choice — the winning `branch_index` at the `Or` node whose
    /// alternatives buffer is `alternatives` — using the site map's structural group key.
    fn note_or_selection(&mut self, alternatives: &'g [ASTNode], branch_index: usize) {
        if let Some(recorder) = self.selection_recorder.as_mut() {
            if let Some(site) = recorder.sites.get(&(alternatives.as_ptr() as usize)) {
                let entry = BranchSelectionLogEntry {
                    group_key: site.group_key.clone(),
                    total_branches: site.total_branches,
                    branch_index,
                };
                recorder.log.push(entry);
            }
        }
    }

    // ── Rule dispatch ────────────────────────────────────────────────────────────────────────────

    /// Parse a named rule, producing its `ParseNode` (`rule_name`, the shaped `content`, and the
    /// `span`). Mirrors a generated `parse_<rule>` method: bump `furthest_position` at entry, run the
    /// body (with its return-annotation transform), wrap in a `ParseNode`.
    fn parse_rule(&mut self, rule_name: &str) -> ParseResult<ParseNode<'i>> {
        if self.depth >= self.max_depth || self.ceiling_position.is_some() {
            return Err(self.at_the_ceiling());
        }
        self.depth += 1;
        let result = self.parse_rule_inner(rule_name);
        self.depth -= 1;
        result
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177` — a rule entry past the ceiling, or any entry once it was met: the first one
    /// records where, for the whole reading ([`Self::ceiling_position`]).
    #[cold]
    #[inline(never)]
    fn at_the_ceiling(&mut self) -> ParseError {
        let position = self.position;
        if self.ceiling_position.is_none() {
            self.ceiling_position = Some(position);
        }
        ParseError::RecursionDepthExceeded { position, depth: self.depth + 1 }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177` — the cycle check, mirror of the generated `RecursionGuard::check_cycle_id`: a
    /// live entry of `rule` that began at `position` or later blocks this one (the OLDEST such frame names the
    /// verdict). Newest frame first; with the starts in order the first frame that began before `position` ends the
    /// search, so what is read is the chain of rules entered here, not the whole stack.
    fn blocking_frame(&self, rule: &'static str, position: usize) -> Option<(usize, usize)> {
        let mut blocking = None;
        for (index, &(frame_rule, start)) in self.rule_frames.iter().enumerate().rev() {
            if start < position {
                if self.frames_start_in_order {
                    break;
                }
            } else if frame_rule == rule {
                blocking = Some((index, start));
            }
        }
        blocking
    }

    fn parse_rule_inner(&mut self, rule_name: &str) -> ParseResult<ParseNode<'i>> {
        let start_pos = self.position;

        // A rule REFERENCED but not DEFINED in the grammar is not an error: codegen synthesizes a
        // native method for a handful of built-in names (`generate_unresolved_reference_method`), so the
        // interpreter mirrors that dispatch instead of hard-erroring (PARSE-HARNESS.5.1). The regex
        // grammar reaches this via `unicode_char = !builtin_ascii_char builtin_any_char`.
        // Dispatched BEFORE the furthest bump / profile gate / transaction: the generated
        // unresolved-reference methods are bare stubs with NO rule preamble at all (no
        // `furthest_position` bump, no memo, no rule context — tool-verified from the emitted
        // `parse_word` stub and `parse_builtin_any_char`, PARSE-HARNESS.6.2).
        let Some(body) = self.grammar.get(rule_name) else {
            return self.parse_unresolved_reference(rule_name, start_pos);
        };

        // `ENGINE-UNIVERSAL-SERVICES.123`: before everything else, as in the generated wrapper, so the
        // first pass cannot tell a `@refusal` rule exists.
        let refusal = if self.refusal_rules.is_empty() {
            None
        } else {
            self.refusal_rules.get(rule_name).cloned()
        };
        if refusal.is_some() && !self.refusal_pass {
            return Err(ParseError::Backtrack { position: start_pos });
        }

        // `ENGINE-UNIVERSAL-SERVICES.177`: the cycle check comes first, as in the generated rule method. Until it the
        // depth ceiling was the interpreter's only way out of a cycle, so a cycle cost 2000 entries and the reading
        // went on after them; now a cycle is refused where it closes, and the ceiling means the text is too deep.
        let interned_rule_ref = intern_ref(rule_name);
        let interned_rule = *interned_rule_ref;
        if let Some((frame, start)) = self.blocking_frame(interned_rule, start_pos) {
            // SV-CORPUS-GRAD.3.12 — record the BLOCKING FRAME, so only the bodies whose outcome depends on a frame
            // outside themselves are kept out of the memo.
            if frame < self.recursion_block_floor {
                self.recursion_block_floor = frame;
            }
            return Err(ParseError::InvalidSyntax {
                message: if start == start_pos { "Infinite recursion detected" } else { "Left recursion detected" },
                position: start_pos,
            });
        }

        // furthest_position is updated at rule entry, monotonically (never decremented on backtrack).
        if self.position > self.furthest_position {
            self.furthest_position = self.position;
        }

        // Profile gate: a rule annotated `@profiles` is EXCLUDED (Backtracks) when the active dialect
        // profile is not among its allowed profiles — mirrors codegen's rule-entry `profile_guard`
        // (ast_based_generator.rs:2692-2704) + `rule_profile_is_enabled` (:4903). Empty (ungated) rule
        // or `None` active profile ⇒ always enabled. This is what makes the interpreter reject a
        // relaxed-only construct (e.g. `directive_name_relaxed`) under strict `pcre2` (PARSE-HARNESS.5.1).
        // ENGINE-UNIVERSAL-SERVICES.46 (c) — inside a NEGATIVE lookahead the gate is not applied:
        // a lookahead is a CONSTRAINT, and removing its subject from a dialect must not loosen the
        // constraint. Mirrors codegen's `rule_profile_is_enabled` early-out.
        if self.active_profile.is_some() && self.profile_gate_bypass_depth == 0 {
            let profiles = self.rule_profiles(rule_name);
            if !profiles.is_empty() && !self.profile_enabled(&profiles) {
                return Err(ParseError::Backtrack { position: start_pos });
            }
        }

        // The generated rule skeleton (tool-verified from the emitted parsers, PARSE-HARNESS.6.2):
        // `with_semantic_runtime_rule_transaction(rule, |p| p.memoized_call(rule_id, body))` — the
        // TRANSACTION (pre gates → body → effects → imports → post gates → exports → commit) WRAPS the
        // memo, so a rule's own gates/effects are re-evaluated fresh on every memo hit; the memo caches
        // only the BODY's `(node, raw, semantic_delta)`.
        // `ENGINE-UNIVERSAL-SERVICES.177`: the frame the cycle check reads, after the profile gate as the generated
        // `enter_id` is, and popped at the one exit below.
        if self.rule_frames.last().is_some_and(|&(_, start)| start > start_pos) {
            self.frames_start_in_order = false;
        }
        self.rule_frames.push((interned_rule, start_pos));
        let outcome = self.with_rule_transaction(interned_rule, |s| {
            s.memoized_call(interned_rule, |s| {
                // FINAL-PHASE-PREDICATE.2: a raw-view `phase: final` predicate
                // resolves against the rule's raw body exactly like a raw-view
                // `post` predicate, so it needs the same raw capture — mirrors
                // the generated `semantic_capture_raw_for_post` gate. Byte-neutral
                // for rules without a raw-view final predicate.
                let capture_raw = s.compiled_sem.needs_raw_post_capture_for_rule(interned_rule)
                    || s.compiled_sem.needs_raw_final_capture_for_rule(interned_rule);
                let mut semantic_raw_content: Option<ParseContent<'i>> = None;
                let content = s.parse_rule_body(
                    body,
                    rule_name,
                    start_pos,
                    capture_raw,
                    &mut semantic_raw_content,
                )?;
                // A rule-level `@transform` applied to the matched SPAN text, for a body that is NOT a
                // single terminal (e.g. `digits = digit+` → `usize`). Codegen splices this AFTER the
                // return-annotation transform and ONLY for a non-`Or` body
                // (`generate_post_body_span_transform`, ast_based_generator.rs:2606-2609/4094).
                let content = if matches!(body, ASTNode::Or { .. }) {
                    content
                } else {
                    s.apply_post_body_span_transform(rule_name, content, start_pos)
                };
                let end_pos = s.position;
                Ok((
                    ParseNode {
                        rule_name: interned_rule_ref,
                        content,
                        span: Span::new(start_pos, end_pos),
                    },
                    semantic_raw_content,
                ))
            })
        });
        if let (Some(directive), Ok(node)) = (refusal, &outcome)
            && self.refusal_hit.is_none()
        {
            self.refusal_hit = Some(crate::ast_pipeline::semantic_runtime::GrammarRefusal {
                code: directive.code,
                clause: directive.clause,
                rule: rule_name.to_string(),
                start: node.span.start as usize,
                end: node.span.end as usize,
            });
        }
        self.rule_frames.pop();
        outcome
    }

    // ── The semantic-directive orchestration mirror (PARSE-HARNESS.6.2) ────────────────────────────
    //
    // Everything below `── ` here mirrors the generated orchestration templates byte-for-byte from the
    // EMITTED code (the authoritative behavior): `with_semantic_runtime_rule_transaction`
    // (`ast_based_generator.rs:1661`), `memoized_call` (`:6440`), the effect/branch-start appliers
    // (`:2010` / `:1225`), the library phases, and the `$reference` resolver family (`:2116` / `:5534`).
    // The queries themselves (predicate evaluation, transactions, checkpoints, deltas) are the SHARED
    // runtime (`semantic_runtime.rs`), reused verbatim — the mirror is only the orchestration glue that
    // exists solely as codegen `quote!` templates.

    /// Mirror of the generated `with_semantic_runtime_rule_transaction`: the rule-level semantic
    /// orchestration skeleton. Fast path for a rule with no compiled directives (push/pop rule context
    /// only); else: checkpoint → PRE predicates → body → effect directives → library imports → POST
    /// predicates → library exports → commit, with a named rollback on any failure and exactly one
    /// rule-context pop per push.
    fn with_rule_transaction(
        &mut self,
        rule_name: &'static str,
        f: impl FnOnce(&mut Self) -> ParseResult<(ParseNode<'i>, Option<ParseContent<'i>>)>,
    ) -> ParseResult<ParseNode<'i>> {
        if self.compiled_sem.is_empty() || !self.compiled_sem.has_rule(rule_name) {
            self.semantic_state.push_rule_context_static(rule_name);
            let result = f(self);
            self.semantic_state.pop_rule_context();
            let (node, _raw) = result?;
            return Ok(node);
        }
        self.semantic_state.push_rule_context_static(rule_name);
        let semantic_checkpoint = self.semantic_state.checkpoint();
        let result: ParseResult<ParseNode<'i>> = (|s: &mut Self| -> ParseResult<ParseNode<'i>> {
            // PRE predicates — evaluated content-free (`evaluate_directive_predicate`), before the body.
            let mut predicate_blocked = false;
            for directive in s.compiled_sem.pre_predicates_for_rule(rule_name) {
                match s.semantic_state.evaluate_directive_predicate(directive) {
                    Some(true) => {}
                    Some(false) => {
                        predicate_blocked = true;
                        break;
                    }
                    None => {}
                }
            }
            if predicate_blocked {
                return Err(ParseError::Backtrack {
                    position: s.position,
                });
            }
            let entry_fact_len: usize = semantic_checkpoint.fact_len();
            let (node, semantic_raw_content) = f(s)?;
            let semantic_raw_content = semantic_raw_content.as_ref().unwrap_or(&node.content);
            // The generated code `mem::take`s the state so the transaction can borrow it mutably while
            // the `&self` resolvers stay callable; restored unconditionally below.
            let mut semantic_state = std::mem::take(&mut s.semantic_state);
            let mut late_question: Option<String> = None;
            let semantic_txn_result: ParseResult<()> = (|| -> ParseResult<()> {
                let mut txn = semantic_state.transaction_named(rule_name);
                for directive in s.compiled_sem.effect_directives_for_rule(rule_name) {
                    let _ = s.apply_effect_directive(&mut txn, directive, &node.content)?;
                }
                for directive in s.compiled_sem.library_imports_for_rule(rule_name) {
                    if let SemanticRuntimeDirective::ImportFromLibrary(spec) = directive {
                        s.apply_library_import_directive(&mut txn, spec, &node.content)?;
                    }
                }
                // POST predicates — resolved against the (raw, shaped) content pair, evaluated on the
                // transaction's state (so this rule's own effects above are visible to its gates).
                let mut post_predicate_blocked = false;
                for directive in s.compiled_sem.post_predicates_for_rule(rule_name) {
                    match directive {
                        SemanticRuntimeDirective::Predicate(spec)
                            if spec.phase == SemanticPredicatePhase::Post =>
                        {
                            let resolved_spec = s.resolve_predicate_spec_against_content(
                                spec,
                                semantic_raw_content,
                                &node.content,
                            )?;
                            match txn.state().evaluate_content_aware_predicate(
                                &resolved_spec,
                                semantic_raw_content,
                                &node.content,
                            ) {
                                Some(true) => {}
                                Some(false) => {
                                    post_predicate_blocked = true;
                                    break;
                                }
                                None => {}
                            }
                        }
                        _ => {}
                    }
                }
                if post_predicate_blocked {
                    return Err(ParseError::Backtrack {
                        position: node.span.start as usize,
                    });
                }
                // FINAL-PHASE-PREDICATE.2: enqueue this rule's `phase: final`
                // obligations — resolved against the rule's captured content
                // EXACTLY like a post predicate, but registered as a DEFERRED
                // OBLIGATION on the transaction's state instead of gating
                // inline. Discharged once at top-level completion against the
                // completed store. Byte-identical mirror of the generated
                // parser's post-body enqueue (`ast_based_generator.rs`).
                for directive in s.compiled_sem.final_predicates_for_rule(rule_name) {
                    if let SemanticRuntimeDirective::Predicate(spec) = directive {
                        let resolved_spec = s.resolve_predicate_spec_against_content(
                            spec,
                            semantic_raw_content,
                            &node.content,
                        )?;
                        txn.state_mut()
                            .enqueue_deferred_obligation(resolved_spec, node.span.start as usize);
                    }
                }
                // `ENGINE-UNIVERSAL-SERVICES.139`: the mirror of the generated parser's `late_choice_enqueue`.
                if let Some(spec) = s.compiled_sem.late_choice_for_rule(rule_name) {
                    let resolved_spec =
                        s.resolve_predicate_spec_against_content(spec, semantic_raw_content, &node.content)?;
                    late_question = Some(txn.state_mut().enqueue_late_choice(resolved_spec, node.span.start as usize));
                }
                for directive in s.compiled_sem.library_exports_for_rule(rule_name) {
                    if let SemanticRuntimeDirective::ExportToLibrary(_spec) = directive {
                        s.apply_library_export_directive(&txn, &node.content, entry_fact_len)?;
                    }
                }
                let _ = txn.commit();
                Ok(())
            })();
            s.semantic_state = semantic_state;
            semantic_txn_result?;
            let node = match late_question {
                Some(question) => ParseNode { content: late_choice::undecided(&node.content, question, s.arena), ..node },
                None => node,
            };
            Ok(node)
        })(self);
        if result.is_err() {
            self.semantic_state
                .rollback_to_named(semantic_checkpoint, Some(rule_name));
        }
        self.semantic_state.pop_rule_context();
        result
    }

    /// Mirror of the generated split-memo `memoized_call` (PARSE-TERMINATION.6 +
    /// `SV-EXH-PROOF.3.3.4.b.6.2.36.4` + MEMO-STORE-SOUNDNESS.2): failures are cached in a lean
    /// position-keyed set; successes replay the cached node + raw content + semantic delta. Keyed on
    /// the CALL position (the rule's entry position — pre predicates are zero-width). The memo key is
    /// store-BLIND, so a STORE-TAINTED outcome (the body transitively evaluated ≥1 predicate) is
    /// EPOCH-STAMPED at insert and replayable only while the store write epoch is unchanged —
    /// mirroring the generated template's taint gate exactly (the `sem_memo_wrapper` /
    /// `sem_memo_success_*` sound re-anchors; outright taint-EXCLUSION measured 117× slower on SV).
    fn memoized_call(
        &mut self,
        rule_name: &'static str,
        f: impl FnOnce(&mut Self) -> ParseResult<(ParseNode<'i>, Option<ParseContent<'i>>)>,
    ) -> ParseResult<(ParseNode<'i>, Option<ParseContent<'i>>)> {
        // ENGINE-UNIVERSAL-SERVICES.46 (c) — a bypassed parse must not share the memo with an
        // ordinary one; the key carries no profile bit. Mirrors the generated `memoized_call`.
        if self.profile_gate_bypass_depth > 0 {
            return f(self);
        }
        let key = (rule_name, self.position);
        if self.memo_fail.contains(&key) {
            return Err(ParseError::Backtrack { position: key.1 });
        }
        // MEMO-STORE-SOUNDNESS.2 — tainted-failure validation: replay only while the store write
        // epoch is unchanged since insert; evict + re-parse once the store has moved.
        if let Some(&epoch) = self.memo_fail_tainted.get(&key) {
            if epoch == self.semantic_state.write_epoch() {
                // MEMO-STORE-SOUNDNESS.4: the caller's result depends on the store through this hit.
                self.semantic_state.note_store_dependence();
                return Err(ParseError::Backtrack { position: key.1 });
            }
            self.memo_fail_tainted.remove(&key);
        }
        // MEMO-STORE-SOUNDNESS.2 — tainted-success validation (mirror of the generated template).
        let stale_tainted_success = matches!(
            self.memo.get(&key),
            Some(entry) if entry.tainted_at_epoch.is_some_and(|epoch| epoch != self.semantic_state.write_epoch())
        );
        if stale_tainted_success {
            self.memo.remove(&key);
        }
        if let Some(entry) = self.memo.get(&key) {
            if entry.tainted_at_epoch.is_some() {
                // MEMO-STORE-SOUNDNESS.4: as for the failure above.
                self.semantic_state.note_store_dependence();
            }
            self.position = entry.end_pos;
            let node = entry.node.clone();
            let raw = entry.raw_semantic_content.clone();
            let delta = entry.semantic_delta.clone();
            let selections = entry.selections.clone();
            if let Some(delta) = delta {
                if !delta.is_empty() {
                    self.semantic_state.apply_delta(delta);
                }
            }
            // STIMULI-SIGNOFF.4.3: replay the body's OR-selection segment so a memo-hit subtree in
            // the final derivation still contributes its choices (exactness across packrat replay).
            if let Some(segment) = selections {
                self.extend_selection_log(segment);
            }
            return Ok((node, raw));
        }
        let memo_entry_checkpoint = self.semantic_state.checkpoint();
        let memo_taint_snapshot = self.semantic_state.store_dependence();
        // SV-CORPUS-GRAD.3.12 — RECURSION-TAINT scope (mirror of the generated template). This rule's own frame is
        // already pushed (`parse_rule_inner` pushes it before the transaction), so `rule_frames.len() - 1` IS its index.
        let memo_recursion_saved_floor = self.recursion_block_floor;
        self.recursion_block_floor = usize::MAX;
        let memo_recursion_entry_depth = self.rule_frames.len();
        let memo_selection_start = self.selection_log_len();
        let result = f(self);
        let memo_store_tainted =
            self.semantic_state.store_dependence() != memo_taint_snapshot;
        // SV-CORPUS-GRAD.3.12 — a body blocked by a frame BELOW its own produced a caller-dependent outcome; caching
        // that FAILURE under the stack-blind key replays a refusal in a context that would have parsed. Failures only,
        // mirroring the generated template: a cached SUCCESS is a derivation that really was found, and replaying it
        // is how a cyclic construct parses at all (measured on the generated side: refusing it regressed 4 corpus
        // files pass→fail). A ceiling trip needs no care here: it ends the reading with no verdict (`.177`).
        let memo_recursion_floor = self.recursion_block_floor;
        self.recursion_block_floor = memo_recursion_saved_floor.min(memo_recursion_floor);
        if result.is_err() && memo_recursion_floor < memo_recursion_entry_depth.saturating_sub(1) {
            return result;
        }
        match &result {
            Ok((node, raw_semantic_content)) => {
                let semantic_delta = self
                    .semantic_state
                    .extract_delta_since(&memo_entry_checkpoint);
                self.memo.insert(
                    key,
                    InterpMemoEntry {
                        node: node.clone(),
                        raw_semantic_content: raw_semantic_content.clone(),
                        end_pos: node.span.end as usize,
                        // MEMO-STORE-SOUNDNESS.6: the stamp names the store the body was read UNDER.
                        tainted_at_epoch: if memo_store_tainted
                            || semantic_delta.closes_an_outer_scope()
                        {
                            Some(memo_entry_checkpoint.write_epoch())
                        } else {
                            None
                        },
                        semantic_delta: Some(semantic_delta),
                        selections: self.selection_log_segment(memo_selection_start),
                    },
                );
            }
            Err(_) if memo_store_tainted => {
                self.memo_fail_tainted
                    .insert(key, memo_entry_checkpoint.write_epoch());
            }
            Err(_) => {
                self.memo_fail.insert(key);
            }
        }
        result
    }

    /// Mirror of the generated `apply_semantic_runtime_effect_directive`: apply one
    /// `@open_scope`/`@close_scope`/`@emit_fact` onto the rule transaction, resolving `$ref`s against
    /// the rule's (shaped) content. Predicates / library / declaration directives are handled by their
    /// own phases and return `Ok(false)` here.
    fn apply_effect_directive(
        &self,
        transaction: &mut SemanticRuntimeTransaction<'_>,
        directive: &SemanticRuntimeDirective,
        root_content: &ParseContent<'i>,
    ) -> ParseResult<bool> {
        match directive {
            SemanticRuntimeDirective::Predicate(_) => Ok(false),
            SemanticRuntimeDirective::ExportToLibrary(_)
            | SemanticRuntimeDirective::ImportFromLibrary(_) => Ok(false),
            SemanticRuntimeDirective::DeclareFactKind(_)
            | SemanticRuntimeDirective::DefinePredicate(_) => Ok(false),
            SemanticRuntimeDirective::OpenScope(spec) => {
                let resolved_name = spec
                    .name
                    .as_ref()
                    .map(|value| {
                        self.resolve_semantic_runtime_value_against_content(value, root_content)
                            .ok_or_else(|| {
                                self.create_contextual_error(
                                    "Semantic runtime could not resolve scope name for directive in current parse result",
                                )
                            })
                    })
                    .transpose()?;
                Ok(transaction.apply_directive(&SemanticRuntimeDirective::OpenScope(
                    SemanticScopeSpec {
                        kind: spec.kind.clone(),
                        name: resolved_name,
                    },
                )))
            }
            SemanticRuntimeDirective::CloseScope(spec) => {
                let resolved_name = spec
                    .name
                    .as_ref()
                    .map(|value| {
                        self.resolve_semantic_runtime_value_against_content(value, root_content)
                            .ok_or_else(|| {
                                self.create_contextual_error(
                                    "Semantic runtime could not resolve close-scope name for directive in current parse result",
                                )
                            })
                    })
                    .transpose()?;
                Ok(transaction.apply_directive(&SemanticRuntimeDirective::CloseScope(
                    SemanticCloseScopeSpec {
                        kind: spec.kind.clone(),
                        name: resolved_name,
                    },
                )))
            }
            SemanticRuntimeDirective::EmitFact(spec) => {
                let resolved_name = self
                    .resolve_semantic_runtime_value_against_content(&spec.name, root_content)
                    .ok_or_else(|| {
                        self.create_contextual_error(
                            "Semantic runtime could not resolve fact name for directive in current parse result",
                        )
                    })?;
                let resolved_attributes = self
                    .resolve_unified_semantic_properties_against_content(
                        &spec.attributes,
                        root_content,
                        // FINAL-PHASE-PREDICATE.3: `@emit_fact` is an effect, not a
                        // predicate — it resolves against the single rule/branch content,
                        // so its own content is the (inert) fallback and behavior is
                        // byte-identical to the pre-fallback single-content resolution.
                        root_content,
                    )?;
                Ok(transaction.apply_directive(&SemanticRuntimeDirective::EmitFact(
                    SemanticFactSpec {
                        kind: spec.kind.clone(),
                        name: resolved_name,
                        attributes: resolved_attributes,
                    },
                )))
            }
        }
    }

    /// Mirror of the generated `apply_branch_start_effect_directive` (INLINE-ACTIONS.2): apply a
    /// WINNING branch's branch-start inline ACTION directly onto the live semantic state (no
    /// transaction wrapper — the enclosing rule transaction and the tournament checkpoint own
    /// rollback), resolving `$ref`s against the selected branch's content.
    fn apply_branch_start_effect_directive(
        &mut self,
        directive: &SemanticRuntimeDirective,
        root_content: &ParseContent<'i>,
    ) -> ParseResult<bool> {
        let resolved: Option<SemanticRuntimeDirective> = match directive {
            SemanticRuntimeDirective::EmitFact(spec) => {
                let resolved_name = self
                    .resolve_semantic_runtime_value_against_content(&spec.name, root_content)
                    .ok_or_else(|| {
                        self.create_contextual_error(
                            "Branch-start @emit_fact could not resolve the fact name against the selected branch content",
                        )
                    })?;
                let resolved_attributes = self
                    .resolve_unified_semantic_properties_against_content(
                        &spec.attributes,
                        root_content,
                        // FINAL-PHASE-PREDICATE.3: `@emit_fact` is an effect, not a
                        // predicate — it resolves against the single rule/branch content,
                        // so its own content is the (inert) fallback and behavior is
                        // byte-identical to the pre-fallback single-content resolution.
                        root_content,
                    )?;
                Some(SemanticRuntimeDirective::EmitFact(SemanticFactSpec {
                    kind: spec.kind.clone(),
                    name: resolved_name,
                    attributes: resolved_attributes,
                }))
            }
            SemanticRuntimeDirective::OpenScope(spec) => {
                let resolved_name = spec
                    .name
                    .as_ref()
                    .map(|value| {
                        self.resolve_semantic_runtime_value_against_content(value, root_content)
                            .ok_or_else(|| {
                                self.create_contextual_error(
                                    "Branch-start @open_scope could not resolve the scope name against the selected branch content",
                                )
                            })
                    })
                    .transpose()?;
                Some(SemanticRuntimeDirective::OpenScope(SemanticScopeSpec {
                    kind: spec.kind.clone(),
                    name: resolved_name,
                }))
            }
            SemanticRuntimeDirective::CloseScope(spec) => {
                let resolved_name = spec
                    .name
                    .as_ref()
                    .map(|value| {
                        self.resolve_semantic_runtime_value_against_content(value, root_content)
                            .ok_or_else(|| {
                                self.create_contextual_error(
                                    "Branch-start @close_scope could not resolve the scope name against the selected branch content",
                                )
                            })
                    })
                    .transpose()?;
                Some(SemanticRuntimeDirective::CloseScope(SemanticCloseScopeSpec {
                    kind: spec.kind.clone(),
                    name: resolved_name,
                }))
            }
            _ => None,
        };
        match resolved {
            Some(resolved) => Ok(self.semantic_state.apply_directive(&resolved)),
            None => Ok(false),
        }
    }

    /// Mirror of the generated `apply_semantic_runtime_library_import_directive`. The interpreter's
    /// harness API has NO library configuration (`library_in_dir` is always unset — exactly like the
    /// compile-and-run oracle's throwaway main), so the generated early-return-on-`None` path is the
    /// whole behavior: a no-op BEFORE any `name_from` resolution (PARSE-HARNESS.md §21.3 honest bound;
    /// the real-I/O lane is registry-owned and proven by the SV gates).
    fn apply_library_import_directive(
        &self,
        _transaction: &mut SemanticRuntimeTransaction<'_>,
        _spec: &crate::ast_pipeline::SemanticLibraryImportSpec,
        _root_content: &ParseContent<'i>,
    ) -> ParseResult<()> {
        // Mirrors: `let Some(lib_in) = self.library_in_dir.as_deref() else { return Ok(()); };`
        Ok(())
    }

    /// Mirror of the generated `apply_semantic_runtime_library_export_directive` — the same
    /// no-library-configured no-op as the import side (early return before resolution).
    fn apply_library_export_directive(
        &self,
        _transaction: &SemanticRuntimeTransaction<'_>,
        _root_content: &ParseContent<'i>,
        _entry_fact_len: usize,
    ) -> ParseResult<()> {
        // Mirrors: `let Some(lib_out) = self.library_out_dir.as_deref() else { return Ok(()); };`
        Ok(())
    }

    /// Mirror of the generated `create_contextual_error`. Only the failure CLASS matters to the
    /// harness differential (verdict + `furthest_position` + typed AST are compared; the error string
    /// is not), so the rule stack / input context are left empty.
    fn create_contextual_error(&self, message: &str) -> ParseError {
        ParseError::ContextualError {
            message: message.to_string(),
            position: self.position,
            rule_stack: Vec::new(),
            input_context: String::new(),
        }
    }

    // ── The `$reference` resolver family (mirrored from the emitted templates, `:2116`/`:5534`) ─────

    /// Mirror of the generated `resolve_semantic_runtime_value_against_content`: resolve one
    /// `SemanticRuntimeValue` (a directive's `name`/`name_from` payload) against the rule content —
    /// `$ref`s go through `resolve_semantic_reference` + the scalar coercion; literals pass through.
    fn resolve_semantic_runtime_value_against_content(
        &self,
        value: &SemanticRuntimeValue,
        root_content: &ParseContent<'i>,
    ) -> Option<SemanticRuntimeValue> {
        match value {
            SemanticRuntimeValue::RuleReference(reference) => self
                .resolve_semantic_reference(root_content, reference)
                .map(|resolved| self.coerce_semantic_runtime_scalar(&resolved)),
            SemanticRuntimeValue::String(text) => Some(SemanticRuntimeValue::String(text.clone())),
            SemanticRuntimeValue::Identifier(text) => {
                Some(SemanticRuntimeValue::Identifier(text.clone()))
            }
            SemanticRuntimeValue::Number(text) => Some(SemanticRuntimeValue::Number(text.clone())),
            SemanticRuntimeValue::Boolean(value) => Some(SemanticRuntimeValue::Boolean(*value)),
            SemanticRuntimeValue::Null => Some(SemanticRuntimeValue::Null),
        }
    }

    /// Mirror of the generated `resolve_unified_semantic_value_against_content` (the HARD-resolving
    /// variant: an unresolvable `$ref` is a `ContextualError`).
    fn resolve_unified_semantic_value_against_content(
        &self,
        value: &UnifiedSemanticValue,
        root_content: &ParseContent<'i>,
        fallback_content: &ParseContent<'i>,
    ) -> ParseResult<UnifiedSemanticValue> {
        match value {
            UnifiedSemanticValue::RuleReference(reference) => self
                .resolve_semantic_reference(root_content, reference)
                .or_else(|| {
                    // FINAL-PHASE-PREDICATE.3: a NAMED / object-key reference absent
                    // from the primary view falls back to the OTHER content view;
                    // positional `$N` walks the raw tree structurally and is never
                    // retried against the other view.
                    if Self::semantic_reference_is_named(reference) {
                        self.resolve_semantic_reference(fallback_content, reference)
                    } else {
                        None
                    }
                })
                .map(|resolved| self.coerce_unified_semantic_scalar(&resolved))
                .ok_or_else(|| {
                    self.create_contextual_error(&format!(
                        "Semantic runtime could not resolve attribute reference '{reference}'"
                    ))
                }),
            UnifiedSemanticValue::String(text) => Ok(UnifiedSemanticValue::String(text.clone())),
            UnifiedSemanticValue::Identifier(text) => {
                Ok(UnifiedSemanticValue::Identifier(text.clone()))
            }
            UnifiedSemanticValue::Number(text) => Ok(UnifiedSemanticValue::Number(text.clone())),
            UnifiedSemanticValue::Boolean(value) => Ok(UnifiedSemanticValue::Boolean(*value)),
            UnifiedSemanticValue::Null => Ok(UnifiedSemanticValue::Null),
            UnifiedSemanticValue::Array(elements) => {
                let mut resolved = Vec::with_capacity(elements.len());
                for element in elements {
                    resolved.push(self.resolve_unified_semantic_value_against_content(
                        element,
                        root_content,
                        fallback_content,
                    )?);
                }
                Ok(UnifiedSemanticValue::Array(resolved))
            }
            UnifiedSemanticValue::Object(properties) => Ok(UnifiedSemanticValue::Object(
                self.resolve_unified_semantic_properties_against_content(
                    properties,
                    root_content,
                    fallback_content,
                )?,
            )),
        }
    }

    /// Mirror of the generated `try_resolve_unified_semantic_value_against_content` (the SOFT variant:
    /// an unresolvable `$ref` yields `Ok(None)` — a BRANCH predicate with an unresolvable arg blocks
    /// that branch instead of erroring).
    fn try_resolve_unified_semantic_value_against_content(
        &self,
        value: &UnifiedSemanticValue,
        root_content: &ParseContent<'i>,
        fallback_content: &ParseContent<'i>,
    ) -> ParseResult<Option<UnifiedSemanticValue>> {
        match value {
            UnifiedSemanticValue::RuleReference(reference) => Ok(self
                .resolve_semantic_reference(root_content, reference)
                .or_else(|| {
                    // FINAL-PHASE-PREDICATE.3: named-reference fallback to the OTHER
                    // content view (see the hard resolver's note); positional `$N` is
                    // never retried.
                    if Self::semantic_reference_is_named(reference) {
                        self.resolve_semantic_reference(fallback_content, reference)
                    } else {
                        None
                    }
                })
                .map(|resolved| self.coerce_unified_semantic_scalar(&resolved))),
            UnifiedSemanticValue::String(text) => {
                Ok(Some(UnifiedSemanticValue::String(text.clone())))
            }
            UnifiedSemanticValue::Identifier(text) => {
                Ok(Some(UnifiedSemanticValue::Identifier(text.clone())))
            }
            UnifiedSemanticValue::Number(text) => {
                Ok(Some(UnifiedSemanticValue::Number(text.clone())))
            }
            UnifiedSemanticValue::Boolean(value) => Ok(Some(UnifiedSemanticValue::Boolean(*value))),
            UnifiedSemanticValue::Null => Ok(Some(UnifiedSemanticValue::Null)),
            UnifiedSemanticValue::Array(elements) => {
                let mut resolved = Vec::with_capacity(elements.len());
                for element in elements {
                    let Some(resolved_element) = self
                        .try_resolve_unified_semantic_value_against_content(
                            element,
                            root_content,
                            fallback_content,
                        )?
                    else {
                        return Ok(None);
                    };
                    resolved.push(resolved_element);
                }
                Ok(Some(UnifiedSemanticValue::Array(resolved)))
            }
            UnifiedSemanticValue::Object(properties) => {
                let mut resolved = Vec::with_capacity(properties.len());
                for property in properties {
                    let Some(resolved_value) = self
                        .try_resolve_unified_semantic_value_against_content(
                            &property.value,
                            root_content,
                            fallback_content,
                        )?
                    else {
                        return Ok(None);
                    };
                    resolved.push(UnifiedSemanticProperty {
                        key: property.key.clone(),
                        value: resolved_value,
                    });
                }
                Ok(Some(UnifiedSemanticValue::Object(resolved)))
            }
        }
    }

    /// Mirror of the generated `resolve_unified_semantic_properties_against_content`.
    fn resolve_unified_semantic_properties_against_content(
        &self,
        properties: &[UnifiedSemanticProperty],
        root_content: &ParseContent<'i>,
        fallback_content: &ParseContent<'i>,
    ) -> ParseResult<Vec<UnifiedSemanticProperty>> {
        let mut resolved = Vec::with_capacity(properties.len());
        for property in properties {
            resolved.push(UnifiedSemanticProperty {
                key: property.key.clone(),
                value: self.resolve_unified_semantic_value_against_content(
                    &property.value,
                    root_content,
                    fallback_content,
                )?,
            });
        }
        Ok(resolved)
    }

    /// Mirror of the generated `resolve_semantic_predicate_spec_against_content`: resolve a POST
    /// predicate's args against the view-selected content (default `Raw`; `view: shaped` selects the
    /// `->`-shaped content). HARD-resolving (unresolvable `$ref` → `ContextualError`).
    fn resolve_predicate_spec_against_content(
        &self,
        spec: &SemanticPredicateSpec,
        raw_content: &ParseContent<'i>,
        shaped_content: &ParseContent<'i>,
    ) -> ParseResult<SemanticPredicateSpec> {
        // FINAL-PHASE-PREDICATE.3 (mirror of the generated resolver): the `view`
        // selects the PRIMARY content; the OTHER view is the named-reference
        // fallback, so a MULTI-BRANCH rule's shaped-key `$name` under the default
        // `view: raw` resolves exactly as a single-branch rule already does.
        let (selected_content, fallback_content) = match spec.view {
            SemanticPredicateContentView::Raw => (raw_content, shaped_content),
            SemanticPredicateContentView::Shaped => (shaped_content, raw_content),
        };
        let mut resolved_args = Vec::with_capacity(spec.args.len());
        for arg in &spec.args {
            resolved_args.push(self.resolve_unified_semantic_value_against_content(
                arg,
                selected_content,
                fallback_content,
            )?);
        }
        Ok(SemanticPredicateSpec {
            name: spec.name.clone(),
            args: resolved_args,
            phase: spec.phase,
            view: spec.view,
        })
    }

    /// Mirror of the generated `try_resolve_semantic_predicate_spec_against_content` (the BRANCH
    /// predicate variant — an unresolvable arg yields `Ok(None)`, blocking the branch).
    fn try_resolve_predicate_spec_against_content(
        &self,
        spec: &SemanticPredicateSpec,
        raw_content: &ParseContent<'i>,
        shaped_content: &ParseContent<'i>,
    ) -> ParseResult<Option<SemanticPredicateSpec>> {
        // FINAL-PHASE-PREDICATE.3: same primary/fallback view split as the hard
        // resolver above (mirror of the generated resolver).
        let (selected_content, fallback_content) = match spec.view {
            SemanticPredicateContentView::Raw => (raw_content, shaped_content),
            SemanticPredicateContentView::Shaped => (shaped_content, raw_content),
        };
        let mut resolved_args = Vec::with_capacity(spec.args.len());
        for arg in &spec.args {
            let Some(resolved_arg) = self.try_resolve_unified_semantic_value_against_content(
                arg,
                selected_content,
                fallback_content,
            )?
            else {
                return Ok(None);
            };
            resolved_args.push(resolved_arg);
        }
        Ok(Some(SemanticPredicateSpec {
            name: spec.name.clone(),
            args: resolved_args,
            phase: spec.phase,
            view: spec.view,
        }))
    }

    /// Mirror of the generated `coerce_semantic_runtime_scalar`: a resolved reference's text is coerced
    /// number → identifier → string, never a truth value (variant-SENSITIVE downstream — the fact-index name match
    /// distinguishes `Identifier("x")` from `String("x")`, which is why grammar predicate args use
    /// unquoted identifiers).
    fn coerce_semantic_runtime_scalar(&self, value: &str) -> SemanticRuntimeValue {
        let normalized = self.layout.captured_text(value);
        if normalized.parse::<f64>().is_ok() {
            return SemanticRuntimeValue::Number(normalized.to_string());
        }
        if Self::semantic_identifier(normalized) {
            return SemanticRuntimeValue::Identifier(normalized.to_string());
        }
        SemanticRuntimeValue::String(normalized.to_string())
    }

    /// Mirror of the generated `coerce_unified_semantic_scalar` (same ladder, unified-value flavor).
    fn coerce_unified_semantic_scalar(&self, value: &str) -> UnifiedSemanticValue {
        let normalized = self.layout.captured_text(value);
        if normalized.parse::<f64>().is_ok() {
            return UnifiedSemanticValue::Number(normalized.to_string());
        }
        if Self::semantic_identifier(normalized) {
            return UnifiedSemanticValue::Identifier(normalized.to_string());
        }
        UnifiedSemanticValue::String(normalized.to_string())
    }

    /// Mirror of the generated `resolve_semantic_reference`: `$N…` positional / named-dotted /
    /// `[N]`-indexed / `.len` reference text → the resolved scalar string.
    fn resolve_semantic_reference(
        &self,
        root_content: &ParseContent<'i>,
        reference: &str,
    ) -> Option<String> {
        let normalized = reference.trim();
        if normalized.is_empty() {
            return None;
        }
        let (core_reference, wants_len) = if let Some(stripped) = normalized.strip_suffix(".len") {
            (stripped, true)
        } else {
            (normalized, false)
        };
        let resolved = if core_reference.starts_with('$') {
            let dollar_reference_body = core_reference[1..].trim();
            let dollar_reference_is_positional = dollar_reference_body
                .as_bytes()
                .first()
                .map(|byte| byte.is_ascii_digit())
                .unwrap_or(false);
            if dollar_reference_is_positional {
                self.resolve_positional_semantic_reference(root_content, core_reference)
            } else {
                self.resolve_named_semantic_reference(root_content, dollar_reference_body)
            }
        } else {
            self.resolve_named_semantic_reference(root_content, core_reference)
        }?;
        if wants_len {
            Some(resolved.chars().count().to_string())
        } else {
            Some(resolved)
        }
    }

    /// FINAL-PHASE-PREDICATE.3 (mirror of the generated `semantic_reference_is_named`):
    /// is this `$reference` a NAMED / object-key reference (eligible for the other-view
    /// fallback) rather than a POSITIONAL `$N` one? `$` followed by a digit is positional
    /// (walks the raw tree by index — never retried against the other view); everything
    /// else (`$name`, dotted `$a.b`, a bare `name`) is named.
    fn semantic_reference_is_named(reference: &str) -> bool {
        let normalized = reference.trim();
        let core = normalized.strip_suffix(".len").unwrap_or(normalized);
        match core.strip_prefix('$') {
            Some(body) => !body
                .trim()
                .as_bytes()
                .first()
                .map(|byte| byte.is_ascii_digit())
                .unwrap_or(false),
            None => !core.trim().is_empty(),
        }
    }

    /// Mirror of the generated `resolve_positional_semantic_reference` (`$N[.path]` over the RAW tree).
    fn resolve_positional_semantic_reference(
        &self,
        root_content: &ParseContent<'i>,
        reference: &str,
    ) -> Option<String> {
        let (index, path_segments) = Self::parse_semantic_reference_segments(reference)?;
        let mut current_node = match root_content {
            ParseContent::Sequence(elements) => *elements.get(index.saturating_sub(1))?,
            ParseContent::Alternative(node) => {
                if index == 1 {
                    *node
                } else {
                    return None;
                }
            }
            ParseContent::Quantified(elements, _) => elements.get(index.saturating_sub(1))?,
            _ => return None,
        };
        for segment in path_segments {
            if let Some(index) = Self::parse_bracketed_index(segment) {
                current_node = Self::find_semantic_indexed_child(&current_node.content, index)?;
            } else {
                current_node =
                    Self::find_semantic_named_descendant(&current_node.content, segment)?;
            }
        }
        self.semantic_node_scalar(current_node)
    }

    /// Mirror of the generated `resolve_named_semantic_reference` (SEMREF-SHAPED: against a
    /// `ParseContent::Shaped` the dotted path walks the shaped object;
    /// otherwise the raw named-descendant walk).
    fn resolve_named_semantic_reference(
        &self,
        root_content: &ParseContent<'i>,
        reference: &str,
    ) -> Option<String> {
        let lexed_segments = Self::lex_semantic_reference_segments_named(reference)?;
        if lexed_segments.is_empty() {
            return None;
        }
        // RGX-0078.5.i.7 (`-0105`) mirror of the generated resolver's Shaped
        // walk: `[N]` indexes only arrays, `.name` binary-searches the sorted
        // pair slice, scalar leaves render through serde's own formatters.
        if let ParseContent::Shaped(shaped_root) = root_content {
            let mut current = *shaped_root;
            for segment in &lexed_segments {
                if let Some(index) = Self::parse_bracketed_index(segment) {
                    current = match current {
                        PgenValue::Array(items) => *items.get(index)?,
                        _ => return None,
                    };
                } else {
                    if !Self::semantic_identifier(segment) {
                        return None;
                    }
                    current = match current {
                        PgenValue::Object(pairs) => match pairs
                            .binary_search_by(|(key, _)| key.as_bytes().cmp(segment.as_bytes()))
                        {
                            Ok(found) => pairs[found].1,
                            Err(_) => return None,
                        },
                        _ => return None,
                    };
                }
            }
            return match current {
                PgenValue::Str(text) => Some(text.to_string()),
                PgenValue::Int(number) => Some(serde_json::Number::from(number).to_string()),
                PgenValue::UInt(number) => Some(serde_json::Number::from(number).to_string()),
                PgenValue::Float(number) => {
                    serde_json::Number::from_f64(number).map(|rendered| rendered.to_string())
                }
                PgenValue::Bool(boolean) => Some(boolean.to_string()),
                _ => None,
            };
        }
        let mut iter = lexed_segments.iter();
        let first = iter.next()?;
        if !Self::semantic_identifier(first) {
            return None;
        }
        let mut current_node = Self::find_semantic_named_descendant(root_content, first)?;
        for segment in iter {
            if let Some(index) = Self::parse_bracketed_index(segment) {
                current_node = Self::find_semantic_indexed_child(&current_node.content, index)?;
            } else {
                if !Self::semantic_identifier(segment) {
                    return None;
                }
                current_node =
                    Self::find_semantic_named_descendant(&current_node.content, segment)?;
            }
        }
        self.semantic_node_scalar(current_node)
    }

    /// Mirror of the generated `parse_semantic_reference_segments` (`$N` + lexed `.name`/`[N]` suffix).
    fn parse_semantic_reference_segments(reference: &str) -> Option<(usize, Vec<&str>)> {
        let normalized = reference.trim();
        if !normalized.starts_with('$') {
            return None;
        }
        let bytes = normalized.as_bytes();
        let mut index_end = 1usize;
        while index_end < bytes.len() && bytes[index_end].is_ascii_digit() {
            index_end += 1;
        }
        if index_end == 1 {
            return None;
        }
        let index = normalized[1..index_end].parse::<usize>().ok()?;
        if index == 0 {
            return None;
        }
        let suffix = normalized[index_end..].trim();
        let segments = Self::lex_semantic_reference_segments_suffix(suffix)?;
        for segment in &segments {
            if Self::parse_bracketed_index(segment).is_none() && !Self::semantic_identifier(segment)
            {
                return None;
            }
        }
        Some((index, segments))
    }

    /// Mirror of the generated `find_semantic_indexed_child`.
    fn find_semantic_indexed_child<'a>(
        content: &'a ParseContent<'i>,
        index: usize,
    ) -> Option<&'a ParseNode<'i>> {
        match content {
            ParseContent::Sequence(elements) | ParseContent::Quantified(elements, _) => {
                elements.get(index).copied()
            }
            ParseContent::Alternative(node) if index == 0 => Some(*node),
            _ => None,
        }
    }

    /// Mirror of the generated `find_semantic_named_descendant` (a raw-tree walk — it does NOT descend
    /// into a shaped `Json` leaf).
    fn find_semantic_named_descendant<'a>(
        content: &'a ParseContent<'i>,
        target_name: &str,
    ) -> Option<&'a ParseNode<'i>> {
        match content {
            ParseContent::Sequence(elements) | ParseContent::Quantified(elements, _) => {
                for node in elements {
                    if *node.rule_name == target_name {
                        return Some(*node);
                    }
                    if let Some(found) =
                        Self::find_semantic_named_descendant(&node.content, target_name)
                    {
                        return Some(found);
                    }
                }
                None
            }
            ParseContent::Alternative(node) => {
                if *node.rule_name == target_name {
                    Some(*node)
                } else {
                    Self::find_semantic_named_descendant(&node.content, target_name)
                }
            }
            _ => None,
        }
    }

    /// Mirror of the generated `semantic_node_scalar` / `semantic_content_scalar`.
    fn semantic_node_scalar(&self, node: &ParseNode<'i>) -> Option<String> {
        self.semantic_content_scalar(&node.content)
    }

    fn semantic_content_scalar(&self, content: &ParseContent<'i>) -> Option<String> {
        match content {
            ParseContent::Terminal(value) => Some((*value).to_string()),
            ParseContent::TransformedTerminal(value) => Some(value.clone()),
            // `to_serde_value().to_string()` renders exactly what the retired
            // owned `Value`'s `Display` rendered for the same logical value.
            ParseContent::Shaped(value) => match value {
                crate::ast_pipeline::PgenValue::Str(s) => Some((*s).to_string()),
                crate::ast_pipeline::PgenValue::Null => None,
                other => Some(other.to_serde_value().to_string()),
            },
            ParseContent::Alternative(node) => self.semantic_node_scalar(node),
            ParseContent::Sequence(elements) | ParseContent::Quantified(elements, _) => {
                let mut merged = String::new();
                for node in elements {
                    if let Some(value) = self.semantic_node_scalar(node) {
                        merged.push_str(&value);
                    }
                }
                if self.layout.captured_text(&merged).is_empty() { None } else { Some(merged) }
            }
        }
    }

    /// Mirror of the generated `semantic_identifier`.
    fn semantic_identifier(segment: &str) -> bool {
        let bytes = segment.as_bytes();
        let Some(first) = bytes.first() else {
            return false;
        };
        if !(*first == b'_' || (*first as char).is_ascii_alphabetic()) {
            return false;
        }
        bytes[1..]
            .iter()
            .all(|b| *b == b'_' || (*b as char).is_ascii_alphanumeric())
    }

    /// Mirror of the generated `lex_semantic_reference_segments_suffix`.
    fn lex_semantic_reference_segments_suffix(suffix: &str) -> Option<Vec<&str>> {
        let mut segments = Vec::new();
        let mut remaining = suffix.trim();
        while !remaining.is_empty() {
            if let Some(rest) = remaining.strip_prefix('.') {
                let bytes = rest.as_bytes();
                let mut end = 0usize;
                if bytes.is_empty() || !(bytes[0] == b'_' || (bytes[0] as char).is_ascii_alphabetic())
                {
                    return None;
                }
                end += 1;
                while end < bytes.len()
                    && (bytes[end] == b'_' || (bytes[end] as char).is_ascii_alphanumeric())
                {
                    end += 1;
                }
                segments.push(&rest[..end]);
                remaining = &rest[end..];
            } else if let Some(rest) = remaining.strip_prefix('[') {
                let bytes = rest.as_bytes();
                let mut end = 0usize;
                while end < bytes.len() && (bytes[end] as char).is_ascii_digit() {
                    end += 1;
                }
                if end == 0 || end >= bytes.len() || bytes[end] != b']' {
                    return None;
                }
                let bracketed_end = 1 + end + 1;
                segments.push(&remaining[..bracketed_end]);
                remaining = &remaining[bracketed_end..];
            } else {
                return None;
            }
        }
        Some(segments)
    }

    /// Mirror of the generated `lex_semantic_reference_segments_named`.
    fn lex_semantic_reference_segments_named(reference: &str) -> Option<Vec<&str>> {
        let normalized = reference.trim();
        let bytes = normalized.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut head_end = 0usize;
        if !(bytes[0] == b'_' || (bytes[0] as char).is_ascii_alphabetic()) {
            return None;
        }
        head_end += 1;
        while head_end < bytes.len()
            && (bytes[head_end] == b'_' || (bytes[head_end] as char).is_ascii_alphanumeric())
        {
            head_end += 1;
        }
        let head = &normalized[..head_end];
        let suffix = &normalized[head_end..];
        let mut segments = Vec::with_capacity(1);
        segments.push(head);
        segments.extend(Self::lex_semantic_reference_segments_suffix(suffix)?);
        Some(segments)
    }

    /// Mirror of the generated `parse_bracketed_index`.
    fn parse_bracketed_index(segment: &str) -> Option<usize> {
        let inner = segment.strip_prefix('[')?.strip_suffix(']')?;
        if inner.is_empty() || !inner.bytes().all(|b| (b as char).is_ascii_digit()) {
            return None;
        }
        inner.parse::<usize>().ok()
    }

    // ── Tournament annotation helpers (mirror codegen's generation-time readers) ────────────────────

    /// Mirror of codegen's `rule_branch_priorities` (`ast_based_generator.rs:7305`): the per-branch
    /// `@priority` (or `@precedence`) list, defaulting to all-zero. Explicit `@priority` wins over
    /// `@precedence`.
    fn rule_branch_priorities(&self, rule_name: &str, branch_count: usize) -> Vec<i64> {
        let default_priorities = vec![0i64; branch_count];
        let Some(entries) = self
            .annotations
            .and_then(|a| a.semantic_annotations.get(rule_name))
        else {
            return default_priorities;
        };
        let mut precedence_priorities: Option<Vec<i64>> = None;
        let mut explicit_priorities: Option<Vec<i64>> = None;
        for annotation in entries {
            let Some(name) = annotation.name() else {
                continue;
            };
            let payload = annotation.ast().payload_text().trim().to_string();
            let Some(parsed) = parse_semantic_branch_priorities(&payload, branch_count) else {
                continue;
            };
            let normalized = name.trim().to_ascii_lowercase();
            match normalized.as_str() {
                "precedence" => precedence_priorities = Some(parsed),
                "priority" => explicit_priorities = Some(parsed),
                _ => {}
            }
        }
        explicit_priorities
            .or(precedence_priorities)
            .unwrap_or(default_priorities)
    }

    /// Mirror of codegen's `rule_associativity` (`ast_based_generator.rs:7282`): the rule's
    /// `@associativity` (default `left`).
    fn rule_associativity(&self, rule_name: &str) -> SemanticAssociativity {
        let Some(entries) = self
            .annotations
            .and_then(|a| a.semantic_annotations.get(rule_name))
        else {
            return SemanticAssociativity::Left;
        };
        let mut associativity = SemanticAssociativity::Left;
        for annotation in entries {
            let Some(name) = annotation.name() else {
                continue;
            };
            if !name.trim().eq_ignore_ascii_case("associativity") {
                continue;
            }
            let payload = annotation.ast().payload_text().trim().to_string();
            if let Some(parsed) = SemanticAssociativity::parse(&payload) {
                associativity = parsed;
            }
        }
        associativity
    }

    /// Mirror codegen's `generate_post_body_span_transform` (`ast_based_generator.rs:4094`): if the
    /// rule carries a canonical `@transform` (`str::parse::<T>().unwrap_or(D)`) and the body result is
    /// NOT already a `TransformedTerminal`, replace it with `TransformedTerminal(matched_span.trim()
    /// .parse::<T>().unwrap_or(D).to_string())`. This lets a self-hosted `digit+` rule carry a typed
    /// numeric result with no `/.../` body; `to_json_value()` then renders the `TransformedTerminal` as
    /// a JSON number (e.g. `{min: 12}` instead of `["1","2"]`).
    fn apply_post_body_span_transform(
        &self,
        rule_name: &str,
        content: ParseContent<'i>,
        start_pos: usize,
    ) -> ParseContent<'i> {
        if matches!(content, ParseContent::TransformedTerminal(_)) {
            return content;
        }
        let Some((target_type, default_expr)) = self.rule_span_transform(rule_name) else {
            return content;
        };
        let span_text = self.input[start_pos..self.position].trim();
        ParseContent::TransformedTerminal(numeric_span_transform(&target_type, &default_expr, span_text))
    }

    /// The rule's canonical `@transform` `(target_type, default_expr)`, if any — mirrors the detection
    /// in `generate_post_body_span_transform`: the first `transform`-named semantic annotation whose AST
    /// is a `TransformExpr` parsing as a canonical `str::parse::<T>().unwrap_or(D)`.
    fn rule_span_transform(&self, rule_name: &str) -> Option<(String, String)> {
        let annotations = self.annotations?;
        let semantic_annotations = annotations.semantic_annotations.get(rule_name)?;
        for annotation in semantic_annotations {
            if !annotation_is_transform_directive(annotation) {
                continue;
            }
            if let UnifiedSemanticAST::TransformExpr { expression } = annotation.ast()
                && let Some(transform) = parse_canonical_transform_expression(expression)
            {
                return Some((transform.target_type, transform.default_expr));
            }
        }
        None
    }

    /// The rule's allowed dialect profiles from its `@profiles` annotation (lowercased, empty = ungated)
    /// — mirrors codegen's `rule_profiles` (`ast_based_generator.rs:7108`).
    /// `ENGINE-UNIVERSAL-SERVICES.46` (c) — is the negative lookahead over `element` VACUOUS under
    /// the ACTIVE profile? The interpreter mirror of codegen's `lookahead_vacuous_profiles` plus its
    /// emitted `profile_gate_bypass_applies` runtime check, collapsed into one call because the
    /// interpreter already knows the active profile.
    ///
    /// ⭐⭐⭐ **SATISFIABILITY, NOT REACHABILITY.** A gate is used either to NARROW (the rule is
    /// simply absent from the dialect, nothing replaces it — gate it out and `!X` has nothing to
    /// match, so the guard is DELETED) or to SELECT (sibling rules, one per dialect, behind a
    /// dispatcher — `reserved_non_keyword_identifier` in `grammars/systemverilog.ebnf`, where one
    /// alternative is always live so the guard is SWITCHED, never deleted). Bypassing the SELECTION
    /// case would make the guard see every dialect's list at once and reject `class` as an
    /// identifier under `verilog_2005` — a regression in the REJECTING direction. Satisfiability
    /// separates them; reachability does not.
    ///
    /// ⚠️ Memoized per lookahead-body pointer + active profile: `parse_lookahead` is hot and the
    /// answer is a pure function of the grammar and the profile, neither of which moves during a
    /// parse.
    fn negative_lookahead_is_vacuous_here(&self, element: &'g ASTNode) -> bool {
        let Some(active) = self.active_profile.as_deref() else {
            // Unset profile = the permissive posture, every rule live, nothing vacuous.
            return false;
        };
        let key = (element as *const ASTNode as usize, active.to_string());
        if let Some(hit) = self.lookahead_vacuity_cache.borrow().get(&key) {
            return *hit;
        }
        let verdict = self.compute_negative_lookahead_vacuity(element, active);
        self.lookahead_vacuity_cache.borrow_mut().insert(key, verdict);
        verdict
    }

    fn compute_negative_lookahead_vacuity(&self, element: &ASTNode, active: &str) -> bool {
        let Some(annotations) = self.annotations else {
            return false;
        };
        let (rule_profiles, mut declared) =
            crate::ast_pipeline::grammar_wellformedness::extract_profile_context(annotations);
        if let Ok(Some(default_profile)) =
            crate::ast_pipeline::semantic_runtime::compile_default_profile(annotations)
        {
            declared.push(default_profile.trim().to_ascii_lowercase());
        }
        declared.sort();
        declared.dedup();
        if declared.is_empty() {
            return false;
        }
        let mut rule_order: Vec<String> = self.grammar.keys().cloned().collect();
        rule_order.sort();
        let vacuous = crate::ast_pipeline::grammar_wellformedness::profiles_making_node_unsatisfiable(
            element,
            self.grammar,
            &rule_order,
            &rule_profiles,
            &declared,
        );
        let sentinel = crate::ast_pipeline::grammar_wellformedness::UNDECLARED_PROFILE_SENTINEL;
        if vacuous
            .iter()
            .any(|p| p != sentinel && p.eq_ignore_ascii_case(active))
        {
            return true;
        }
        vacuous.iter().any(|p| p == sentinel)
            && !declared.iter().any(|p| p.eq_ignore_ascii_case(active))
    }

    fn rule_profiles(&self, rule_name: &str) -> Vec<String> {
        let Some(annotations) = self.annotations else {
            return Vec::new();
        };
        let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
            return Vec::new();
        };
        let mut profiles = Vec::new();
        for annotation in entries {
            // Mirror `semantic_directive_parts` for the NAMED `@profiles` directive: name + list payload.
            let Some(name) = annotation.name() else {
                continue;
            };
            if !name.trim().eq_ignore_ascii_case("profiles") {
                continue;
            }
            let payload = annotation.ast().payload_text().trim().to_string();
            if let Some(parsed) = parse_semantic_string_list(&payload) {
                profiles = parsed
                    .into_iter()
                    .map(|value| value.trim().to_ascii_lowercase())
                    .filter(|value| !value.is_empty())
                    .collect();
            }
        }
        profiles
    }

    /// Is a rule with the given `@profiles` allow-list active under `self.active_profile`? Mirrors
    /// codegen's `rule_profile_is_enabled` (`ast_based_generator.rs:4903`): empty allow-list or a `None`
    /// active profile ⇒ enabled; otherwise the active profile must match one allowed (case-insensitive).
    fn profile_enabled(&self, allowed: &[String]) -> bool {
        if allowed.is_empty() {
            return true;
        }
        match self.active_profile.as_deref() {
            Some(active) => allowed.iter().any(|candidate| active.eq_ignore_ascii_case(candidate)),
            None => true,
        }
    }

    /// Mirror codegen's `generate_unresolved_reference_method` (`ast_based_generator.rs:833-946`) for a
    /// rule that is referenced but not defined in the grammar. Byte-identical to the emitted method:
    /// same `rule_name`, `content`, and `span`. These built-ins let a `/.../`-free grammar express
    /// any-char / negated-class idioms (the regex grammar's `unicode_char` uses `builtin_ascii_char`
    /// and `builtin_any_char`); everything else is codegen's Backtrack stub. The names answered here are
    /// `AstBasedGenerator::NATIVE_UNRESOLVED_REFERENCE_BUILTINS` and no other: until
    /// `ENGINE-UNIVERSAL-SERVICES.159` this kept `true`, `false` and `semantic_annotation`, which the generator
    /// had dropped, and accepted `TT` for `"T" true "T"` where every emitted parser refuses it.
    fn parse_unresolved_reference(
        &mut self,
        rule_name: &str,
        start_pos: usize,
    ) -> ParseResult<ParseNode<'i>> {
        let interned_ref = intern_ref(rule_name);
        let interned = *interned_ref;
        match rule_name {
            // Native any-single-Unicode-scalar matcher (no layout skip) — ast_based_generator.rs:894-912.
            "builtin_any_char" => {
                let matched_char = match self.input[start_pos..].chars().next() {
                    Some(ch) => ch,
                    None => return Err(ParseError::Backtrack { position: start_pos }),
                };
                let end_pos = start_pos + matched_char.len_utf8();
                self.position = end_pos;
                Ok(ParseNode {
                    rule_name: interned_ref,
                    content: ParseContent::Terminal(&self.input[start_pos..end_pos]),
                    span: Span::new(start_pos, end_pos),
                })
            }
            // Native single-ASCII-scalar matcher; Backtracks on a non-ASCII char or EOF — the negation
            // half of `!builtin_ascii_char builtin_any_char` — ast_based_generator.rs:919-937.
            "builtin_ascii_char" => {
                let matched_char = match self.input[start_pos..].chars().next() {
                    Some(ch) if ch.is_ascii() => ch,
                    _ => return Err(ParseError::Backtrack { position: start_pos }),
                };
                let end_pos = start_pos + matched_char.len_utf8();
                self.position = end_pos;
                Ok(ParseNode {
                    rule_name: interned_ref,
                    content: ParseContent::Terminal(&self.input[start_pos..end_pos]),
                    span: Span::new(start_pos, end_pos),
                })
            }
            // ENGINE-UNIVERSAL-SERVICES.144: one character of a Unicode general category.
            name if crate::ast_pipeline::unicode_category::UnicodeCategory::of_reference(name).is_some() => {
                let category = crate::ast_pipeline::unicode_category::UnicodeCategory::of_reference(name)
                    .expect("the guard of this arm asked");
                let matched_char = match self.input[start_pos..].chars().next() {
                    Some(ch) if category.contains(ch) => ch,
                    _ => return Err(ParseError::Backtrack { position: start_pos }),
                };
                let end_pos = start_pos + matched_char.len_utf8();
                self.position = end_pos;
                Ok(ParseNode {
                    rule_name: interned_ref,
                    content: ParseContent::Terminal(&self.input[start_pos..end_pos]),
                    span: Span::new(start_pos, end_pos),
                })
            }
            // Default: the Backtrack stub for a genuinely unknown reference — ast_based_generator.rs:939-944.
            _ => Err(ParseError::Backtrack {
                position: self.position,
            }),
        }
    }

    /// Produce the rule's final (post-transform) `ParseContent`. An `Or` body applies its
    /// return-annotation transform per-branch inside the tournament; a non-`Or` body gets the
    /// rule-level branch-0 transform (explicit annotation, else the synthetic `-> $1` passthrough for a
    /// single-element body, else raw).
    ///
    /// `capture_raw` / `raw_out` mirror the generated rule body's `semantic_capture_raw_for_post` /
    /// `semantic_raw_content` locals (PARSE-HARNESS.6.2): codegen INLINES every nested construct into
    /// the rule method, so ANY `Or` (body-level or nested) writes the same rule-scoped local. The
    /// out-param is threaded through the whole dispatch to reproduce exactly that
    /// mutable-local-with-no-rollback behavior.
    fn parse_rule_body(
        &mut self,
        body: &'g ASTNode,
        rule_name: &str,
        start_pos: usize,
        capture_raw: bool,
        raw_out: &mut Option<ParseContent<'i>>,
    ) -> ParseResult<ParseContent<'i>> {
        match body {
            ASTNode::Or { alternatives } => {
                self.parse_or(alternatives, rule_name, capture_raw, raw_out, true)
            }
            _ => {
                let raw = self.parse_node(body, rule_name, capture_raw, raw_out)?;
                // RAWCAP-TRANSFORM-PATH.2: mirror the generated non-`Or`
                // `#semantic_nonor_positional_raw_capture_tokens` — capture the raw
                // body content before the return-annotation transform shadows it, so
                // a POSITIONAL (`$N`) raw-view post-predicate resolves against the
                // ordered raw captures. Gated to the narrow positional case only
                // (named refs keep resolving against the shaped Json, SEMREF-SHAPED),
                // symmetric with the generated codegen; inert until a positional
                // consumer exists.
                if self
                    .compiled_sem
                    .needs_positional_raw_post_capture_for_rule(rule_name)
                {
                    *raw_out = Some(raw.clone());
                }
                let ann = self.resolve_branch_annotation(rule_name, 0, body, true);
                Ok(match ann {
                    Some(a) => self.apply_return_annotation(&a, &raw, start_pos),
                    None => raw,
                })
            }
        }
    }

    /// Dispatch a single (sub-)node to its raw structural `ParseContent`. This is the codegen's
    /// `generate_node_parsing_logic`: it does NOT apply a rule-level transform (that is the caller's
    /// job); an `Or` sub-node applies its own per-branch transforms inside `parse_or`.
    fn parse_node(
        &mut self,
        node: &'g ASTNode,
        rule_name: &str,
        capture_raw: bool,
        raw_out: &mut Option<ParseContent<'i>>,
    ) -> ParseResult<ParseContent<'i>> {
        match node {
            ASTNode::Or { alternatives } => {
                self.parse_or(alternatives, rule_name, capture_raw, raw_out, false)
            }
            ASTNode::Sequence { elements } => {
                self.parse_sequence(elements, rule_name, capture_raw, raw_out)
            }
            ASTNode::Atom { value } => self.parse_atom(value, rule_name),
            ASTNode::Quantified { element, quantifier } => {
                self.parse_quantified(element, quantifier, rule_name, capture_raw, raw_out)
            }
            ASTNode::Lookahead { element, positive } => {
                self.parse_lookahead(element, *positive, rule_name, capture_raw, raw_out)
            }
        }
    }

    // ── Ordered choice (the tournament) ────────────────────────────────────────────────────────────

    /// Ordered choice honoring `branch_policy` — the full generated tournament, mirrored from the
    /// emitted multi-branch template (PARSE-HARNESS.6.2, tool-verified from the emitted parsers):
    ///
    /// - single-branch: parse + raw capture (before the transform) + branch-0 transform;
    /// - multi-branch: per branch — the `ordered` early-skip, `try_parse` attempt, the branch
    ///   transform computed BEFORE the position rollback (BRANCH-BROADCAST-FIX.3), the BRANCH-phase
    ///   predicates (rule-level ∪ branch-local: `branch_predicates_for_rule` returns RULE-level
    ///   branch predicates only, and `_for_rule_branch` supplies the candidate branch's own — an
    ///   inline branch predicate is branch-LOCAL since BRANCH-PREDICATE-LOCALITY.2),
    ///   the full `should_take` ladder (policy × priority × length × associativity, incl. the
    ///   `nonassoc` tie), then the C3-B semantic-delta extract + rollback (no loser leakage);
    /// - winner: position, the winner's delta replay, the winning branch's branch-start inline
    ///   actions (INLINE-ACTIONS.2), and the raw-capture assignment.
    fn parse_or(
        &mut self,
        alternatives: &'g [ASTNode],
        rule_name: &str,
        capture_raw: bool,
        raw_out: &mut Option<ParseContent<'i>>,
        // ENGINE-UNIVERSAL-SERVICES.189: true for the rule's own Or (from `parse_rule_body`); a
        // nested Or (from `parse_node`) takes none of its rule's templates, as in the codegen.
        top_level: bool,
    ) -> ParseResult<ParseContent<'i>> {
        if alternatives.len() == 1 {
            let branch_start = self.position;
            let raw = self.parse_node(&alternatives[0], rule_name, capture_raw, raw_out)?;
            // STIMULI-SIGNOFF.4.3: a resolved single-branch choice is a derivation choice too —
            // the generator's own log records these sites (total_branches = 1), so parity keeps them.
            self.note_or_selection(alternatives, 0);
            // The generated single-branch template captures the RAW result before the transform
            // (`if semantic_capture_raw_for_post { semantic_raw_content = Some(result.clone()); }`).
            if capture_raw {
                *raw_out = Some(raw.clone());
            }
            let ann = self.resolve_branch_annotation(rule_name, 0, &alternatives[0], top_level);
            return Ok(match ann {
                Some(a) => self.apply_return_annotation(&a, &raw, branch_start),
                None => raw,
            });
        }

        let policy = self.rule_branch_policy(rule_name);
        let priorities = self.rule_branch_priorities(rule_name, alternatives.len());
        let associativity = self.rule_associativity(rule_name);
        let parse_start = self.position;

        let mut best_content: Option<ParseContent<'i>> = None;
        let mut best_raw_content: Option<ParseContent<'i>> = None;
        let mut best_end = parse_start;
        let mut best_priority: i64 = i64::MIN;
        let mut best_branch_index: usize = 0;
        let mut nonassoc_tie = false;
        // C3-B (SV-EXH-PROOF.3.3.4.b.6.2.33): tournament-scope semantic checkpoint; each branch
        // extracts its delta then rolls back; ONLY the winner's delta is replayed at the end.
        let tournament_checkpoint = self.semantic_state.checkpoint();
        let mut best_semantic_delta: Option<SemanticRuntimeDelta> = None;
        // STIMULI-SIGNOFF.4.3: only the WINNING attempt's selection segment survives the
        // tournament — losers' subtree resolutions are not part of the derivation.
        let mut best_selection_segment: Vec<BranchSelectionLogEntry> = Vec::new();

        for (idx, alternative) in alternatives.iter().enumerate() {
            // The emitted arm guard: `if policy == ordered && best_content.is_some() {} else {…}` —
            // under `ordered` later branches are not even attempted once one succeeded.
            if policy == SemanticBranchPolicy::Ordered && best_content.is_some() {
                continue;
            }
            self.position = parse_start;
            let branch_start = self.position;
            let attempt_selection_start = self.selection_log_len();
            let attempt =
                self.try_parse(|p| p.parse_node(alternative, rule_name, capture_raw, raw_out));
            if let Some(raw) = attempt {
                let candidate_end = self.position;
                let candidate_priority: i64 = priorities.get(idx).copied().unwrap_or(0);
                // BRANCH-BROADCAST-FIX.3 — the branch transform runs BEFORE the position rollback
                // ($text/MatchedText slices `input[start..position]`).
                let ann = self.resolve_branch_annotation(rule_name, idx, alternative, top_level);
                let transformed = match ann {
                    Some(a) => self.apply_return_annotation(&a, &raw, branch_start),
                    None => raw.clone(),
                };
                self.position = parse_start;

                // BRANCH-phase predicates: rule-level ∪ branch-local, `try_resolve` semantics (an
                // unresolvable `$ref` BLOCKS the branch), evaluated on the LIVE state (this branch's
                // own emissions are visible), against the (raw, transformed) content pair.
                let mut branch_predicate_blocked = false;
                for directive in self
                    .compiled_sem
                    .branch_predicates_for_rule(rule_name)
                    .chain(self.compiled_sem.branch_predicates_for_rule_branch(rule_name, idx))
                {
                    if let SemanticRuntimeDirective::Predicate(spec) = directive {
                        if spec.phase == SemanticPredicatePhase::Branch {
                            let Some(resolved_spec) = self
                                .try_resolve_predicate_spec_against_content(
                                    spec,
                                    &raw,
                                    &transformed,
                                )?
                            else {
                                branch_predicate_blocked = true;
                                break;
                            };
                            match self.semantic_state.evaluate_content_aware_predicate(
                                &resolved_spec,
                                &raw,
                                &transformed,
                            ) {
                                Some(true) => {}
                                Some(false) => {
                                    branch_predicate_blocked = true;
                                    break;
                                }
                                None => {}
                            }
                        }
                    }
                }

                // The FULL generated `should_take` ladder (policy × priority × length × associativity).
                let should_take = if branch_predicate_blocked {
                    false
                } else if policy == SemanticBranchPolicy::Ordered {
                    best_content.is_none()
                } else if policy == SemanticBranchPolicy::PriorityFirst {
                    if best_content.is_none() {
                        true
                    } else if candidate_priority > best_priority {
                        true
                    } else if candidate_priority < best_priority {
                        false
                    } else if candidate_end > best_end {
                        true
                    } else if candidate_end < best_end {
                        false
                    } else {
                        match associativity {
                            SemanticAssociativity::Right => idx > best_branch_index,
                            SemanticAssociativity::NonAssoc => {
                                if idx != best_branch_index {
                                    nonassoc_tie = true;
                                }
                                false
                            }
                            SemanticAssociativity::Left => false,
                        }
                    }
                } else if best_content.is_none() {
                    true
                } else if candidate_end > best_end {
                    true
                } else if candidate_end < best_end {
                    false
                } else if candidate_priority > best_priority {
                    true
                } else if candidate_priority < best_priority {
                    false
                } else {
                    match associativity {
                        SemanticAssociativity::Right => idx > best_branch_index,
                        SemanticAssociativity::NonAssoc => {
                            if idx != best_branch_index {
                                nonassoc_tie = true;
                            }
                            false
                        }
                        SemanticAssociativity::Left => false,
                    }
                };

                // C3-B: extract this branch's delta, then roll back to the tournament checkpoint so no
                // branch's effects leak into the next; the winner's delta is replayed after the loop.
                let candidate_delta = self
                    .semantic_state
                    .extract_delta_since(&tournament_checkpoint);
                self.semantic_state
                    .rollback_to_named(tournament_checkpoint.clone(), Some(rule_name));

                // STIMULI-SIGNOFF.4.3: split this attempt's selections out of the live log
                // regardless of the verdict — a kept winner is re-appended after the loop, a
                // displaced/losing attempt's segment is dropped with it.
                let attempt_selections = self.split_off_selection_log(attempt_selection_start);

                if should_take {
                    best_end = candidate_end;
                    best_priority = candidate_priority;
                    best_branch_index = idx;
                    if capture_raw {
                        best_raw_content = Some(raw.clone());
                    }
                    best_content = Some(transformed);
                    best_semantic_delta = Some(candidate_delta);
                    best_selection_segment = attempt_selections;
                }
            }
        }

        if nonassoc_tie {
            return Err(ParseError::Backtrack {
                position: parse_start,
            });
        }
        match best_content {
            Some(content) => {
                self.position = best_end;
                // Replay ONLY the winning branch's semantic effects (C3-B).
                if let Some(delta) = best_semantic_delta {
                    if !delta.is_empty() {
                        self.semantic_state.apply_delta(delta);
                    }
                }
                // INLINE-ACTIONS.2: the winning branch's branch-start inline actions fire here — after
                // the winner's body delta is replayed and before the rule-level effect/post phases.
                // Cloned out of the registry first (the generated code does the same, to release the
                // immutable borrow before the `&mut self` apply).
                let branch_start_effects: Vec<SemanticRuntimeDirective> = self
                    .compiled_sem
                    .branch_effect_directives_for_rule_branch(rule_name, best_branch_index)
                    .cloned()
                    .collect();
                for effect in &branch_start_effects {
                    self.apply_branch_start_effect_directive(effect, &content)?;
                }
                // STIMULI-SIGNOFF.4.3: the winner's subtree selections re-enter the log, then the
                // winning choice at THIS site is recorded (post-order, like the generator's log).
                self.extend_selection_log(best_selection_segment);
                self.note_or_selection(alternatives, best_branch_index);
                // The emitted tournament ends with the UNCONDITIONAL rule-local assignment
                // `semantic_raw_content = best_raw_content` (None unless capture_raw).
                *raw_out = best_raw_content;
                Ok(content)
            }
            None => Err(ParseError::Backtrack {
                position: parse_start,
            }),
        }
    }

    // ── Sequence ───────────────────────────────────────────────────────────────────────────────────

    /// Concatenation. Each element is wrapped as `ParseNode { rule_name: "element_{i}", content, span }`;
    /// an optional (`?`) element yields the inner content on success or an empty `Sequence` on absence
    /// (the codegen's `generate_sequence_element` special case). The whole is `Sequence(elements)`.
    fn parse_sequence(
        &mut self,
        elements: &'g [ASTNode],
        rule_name: &str,
        capture_raw: bool,
        raw_out: &mut Option<ParseContent<'i>>,
    ) -> ParseResult<ParseContent<'i>> {
        let mut sequence_elements: Vec<&'i ParseNode<'i>> = Vec::with_capacity(elements.len());
        for (idx, element) in elements.iter().enumerate() {
            let element_start = self.position;
            let element_content = match element {
                ASTNode::Quantified { element: inner, quantifier } if quantifier == "?" => {
                    // Optional sequence element: inner content on match, empty Sequence on absence.
                    match self.try_parse(|p| p.parse_node(inner, rule_name, capture_raw, raw_out)) {
                        Some(content) => content,
                        None => ParseContent::Sequence(Vec::new()),
                    }
                }
                _ => self.parse_node(element, rule_name, capture_raw, raw_out)?,
            };
            let element_end = self.position;
            sequence_elements.push(self.arena.alloc(ParseNode {
                rule_name: intern_ref(&format!("element_{idx}")),
                content: element_content,
                span: Span::new(element_start, element_end),
            }));
        }
        Ok(ParseContent::Sequence(sequence_elements))
    }

    // ── Quantifier ───────────────────────────────────────────────────────────────────────────────────

    /// The unified quantifier engine: `parse_quantifier_bounds` decodes the surface label to `(min,
    /// max)`; each iteration is atomic (via `try_parse`); a zero-length iteration breaks (the
    /// zero-length guard); `max` caps the count; an unmet `min` backtracks. Yields
    /// `Quantified(iterations, label)`.
    fn parse_quantified(
        &mut self,
        element: &'g ASTNode,
        quantifier: &str,
        rule_name: &str,
        capture_raw: bool,
        raw_out: &mut Option<ParseContent<'i>>,
    ) -> ParseResult<ParseContent<'i>> {
        // `ENGINE-UNIVERSAL-SERVICES.66` — input-derived, never a literal. The interpreter
        // is credible only while it stays byte-identical to the generated parsers
        // (`TOOLBOX.md` 1.5), so it retires the 10 000-iteration cap in the same commit
        // they do; leaving it here would make the interpreter reject inputs the shipped
        // parsers now accept, which is exactly the disagreement that rung exists to rule out.
        let iteration_ceiling: usize = self.input.len() + 1;
        let (min, max) = parse_quantifier_bounds(quantifier).unwrap_or((0, None));
        let quantifier_start = self.position;

        let mut results: Vec<&'i ParseNode<'i>> = Vec::new();
        let mut last_position = self.position;
        let mut iteration_count = 0usize;
        loop {
            if iteration_count >= iteration_ceiling {
                break;
            }
            if let Some(m) = max {
                if iteration_count >= m {
                    break;
                }
            }
            match self.try_parse(|p| p.parse_node(element, rule_name, capture_raw, raw_out)) {
                Some(content) => {
                    let current_position = self.position;
                    // Zero-length guard: a matching but non-advancing iteration would loop forever;
                    // it is discarded (not pushed, not counted), exactly as the codegen does.
                    if current_position == last_position {
                        break;
                    }
                    // The generated per-iteration node is rule_name "quantified", span 0..0 (a fixed
                    // synthetic wrapper — the real spans live on the element's own sub-nodes).
                    results.push(self.arena.alloc(ParseNode {
                        rule_name: &"quantified",
                        content,
                        span: Span::new(0, 0),
                    }));
                    last_position = current_position;
                    iteration_count += 1;
                }
                None => break,
            }
        }

        if iteration_count < min {
            self.position = quantifier_start;
            return Err(ParseError::Backtrack { position: quantifier_start });
        }
        Ok(ParseContent::Quantified(results, intern_ref(quantifier)))
    }

    // ── Lookahead ────────────────────────────────────────────────────────────────────────────────────

    /// Zero-width assertion `&e` (positive) / `!e` (negative). Speculatively parses the inner element,
    /// then unconditionally restores the cursor (consumes nothing); positive fails if the inner failed,
    /// negative fails if it succeeded.
    fn parse_lookahead(
        &mut self,
        element: &'g ASTNode,
        positive: bool,
        rule_name: &str,
        capture_raw: bool,
        raw_out: &mut Option<ParseContent<'i>>,
    ) -> ParseResult<ParseContent<'i>> {
        let lookahead_start = self.position;
        let selection_start = self.selection_log_len();
        // ENGINE-UNIVERSAL-SERVICES.46 (c) — evaluate a NEGATIVE lookahead's body with `@profiles`
        // gating IGNORED (and the memo suspended), under the SAME condition codegen uses to decide
        // whether to emit its bypass, so the two engines cannot diverge on this surface.
        let bypass_profile_gate = !positive && self.negative_lookahead_is_vacuous_here(element);
        if bypass_profile_gate {
            self.profile_gate_bypass_depth += 1;
        }
        let matched = self.try_parse(|p| p.parse_node(element, rule_name, capture_raw, raw_out));
        if bypass_profile_gate {
            self.profile_gate_bypass_depth -= 1;
        }
        self.position = lookahead_start;
        // STIMULI-SIGNOFF.4.3: a lookahead is a zero-width PREDICATE — its speculative parse
        // contributes nothing to the derivation even when it matches (parity: the generator is
        // lookahead-generation-blind and never logs there).
        self.truncate_selection_log(selection_start);
        let ok = if positive { matched.is_some() } else { matched.is_none() };
        if ok {
            Ok(ParseContent::Sequence(Vec::new()))
        } else {
            Err(ParseError::Backtrack { position: lookahead_start })
        }
    }

    // ── Atom (terminal / regex / rule reference) ─────────────────────────────────────────────────────

    /// A leaf `Atom`. The token type-tag (`parts[0]`) selects: `rule_reference` → recurse into the named
    /// rule, wrapped `Alternative(Box<node>)`; `regex` → `match_regex` → `Terminal`; `quoted_string` and
    /// the other literal tags → `match_string` → `Terminal`; anything else → an empty terminal
    /// (consumes 0), exactly as the codegen's `generate_atom_logic` — including the SC-08
    /// value-constraint guards codegen splices directly after each guarded match
    /// (`enforce_value_constraints`, STIMULI-SIGNOFF.13.2).
    fn parse_atom(&mut self, value: &'g ASTValue, rule_name: &str) -> ParseResult<ParseContent<'i>> {
        let parts = match value {
            ASTValue::Token(parts) => parts,
            // The normalizer never emits `ASTValue::Node`; codegen treats it as an empty terminal.
            ASTValue::Node(_) => return Ok(ParseContent::Terminal("")),
        };
        if parts.len() < 2 {
            return Ok(ParseContent::Terminal(""));
        }
        let TokenValue::String(tag) = &parts[0];
        let TokenValue::String(val) = &parts[1];
        match tag.as_str() {
            "rule_reference" => {
                let node = self.parse_rule(val)?;
                Ok(ParseContent::Alternative(self.arena.alloc(node)))
            }
            "regex" => {
                // GRAMMAR-WELLFORMED.H.22 — mirror BOTH of codegen's per-atom decisions: the
                // EFFECTIVE pattern (post `@token_class`/`@charset`/`@pattern` steering) and
                // `skip_leading_whitespace` (which folds the `string_content_*` allowlist and
                // H.16.4a's layout-owning terminals). Queried through codegen's own kernel so the
                // two cannot drift; memoized per `(rule, raw pattern)` because this is the hot path.
                let key = (rule_name.to_string(), val.clone());
                let (pattern, skip) = {
                    let hit = self.regex_atom_cache.borrow().get(&key).cloned();
                    match hit {
                        Some(v) => v,
                        None => {
                            let v = (
                                self.regex_emitter.effective_pattern(rule_name, val),
                                self.regex_emitter.skips_leading_layout(rule_name, val),
                            );
                            self.regex_atom_cache.borrow_mut().insert(key, v.clone());
                            v
                        }
                    }
                };
                let matched = self.match_regex(&pattern, skip)?;
                self.enforce_value_constraints(rule_name, matched)?;
                Ok(ParseContent::Terminal(matched))
            }
            "quoted_string" | "number" | "probability" | "include_dir" | "include_file" | "rule" => {
                let matched = self.match_string(val)?;
                self.enforce_value_constraints(rule_name, matched)?;
                Ok(ParseContent::Terminal(matched))
            }
            _ => Ok(ParseContent::Terminal("")),
        }
    }

    /// STIMULI-SIGNOFF.13.2 — the SC-08 value-constraint guard mirror. Codegen splices these
    /// checks on `matched_str` directly after every guarded atom match of a constraint-bearing
    /// rule (`semantic_value_constraint_tokens`, `ast_based_generator.rs`; spliced in
    /// `generate_atom_logic` after `match_string` for the literal tags and after `match_regex`
    /// for regex-tokens — `rule_reference` delegates to the referenced rule's own guards).
    /// Mirrored FAITHFULLY, quirks included:
    ///
    /// - check order is enum membership → `@regex` FULL-match → `@len` on `chars().count()` →
    ///   `@range` on the `f64`-parsed value (first failure wins, exactly as the emitted early
    ///   returns);
    /// - the `@regex` pattern is compiled FRESH per evaluation (`regex::Regex::new`, NOT the
    ///   anchored token-matching cache) and an invalid pattern is the same contextual error the
    ///   emitted guard raises;
    /// - message strings are byte-identical to the emitted ones;
    /// - a rejection is an ordinary `Err` through the tournament/`try_parse` flow — BACKTRACKABLE,
    ///   exactly like the generated parser's early `return Err(create_contextual_error(...))`;
    /// - the guard applies to EVERY guarded atom of the rule (a `@range` rule with a non-numeric
    ///   literal atom always rejects — the emitted behavior, deliberately not sanitized).
    ///
    /// One-sided bound arms mirror the emitted token stream even though the shared extraction
    /// currently always populates bounds in pairs — if `effective_rule_value_constraints` ever
    /// yields one-sided bounds, both consumers stay aligned by construction.
    fn enforce_value_constraints(&self, rule_name: &str, matched_str: &str) -> ParseResult<()> {
        let Some(constraints) = self.value_constraints.get(rule_name) else {
            return Ok(());
        };

        if !constraints.enum_values.is_empty()
            && !constraints
                .enum_values
                .iter()
                .any(|allowed| allowed.as_str() == matched_str)
        {
            return Err(self.create_contextual_error(&format!(
                "Semantic enum constraint failed for rule '{}': value '{}' not in allowed set",
                rule_name, matched_str
            )));
        }

        if let Some(pattern) = &constraints.regex_pattern {
            let semantic_re = regex::Regex::new(pattern).map_err(|e| {
                self.create_contextual_error(&format!(
                    "Invalid semantic regex constraint '{}' for rule '{}': {}",
                    pattern, rule_name, e
                ))
            })?;
            let semantic_regex_full_match = semantic_re
                .find(matched_str)
                .map(|m| m.start() == 0 && m.end() == matched_str.len())
                .unwrap_or(false);
            if !semantic_regex_full_match {
                return Err(self.create_contextual_error(&format!(
                    "Semantic regex constraint '{}' failed for rule '{}': value '{}'",
                    pattern, rule_name, matched_str
                )));
            }
        }

        match (constraints.min_len, constraints.max_len) {
            (Some(min_len), Some(max_len)) => {
                let semantic_len = matched_str.chars().count();
                if semantic_len < min_len || semantic_len > max_len {
                    return Err(self.create_contextual_error(&format!(
                        "Semantic len constraint [{}, {}] failed for rule '{}': value '{}' has length {}",
                        min_len, max_len, rule_name, matched_str, semantic_len
                    )));
                }
            }
            (Some(min_len), None) => {
                let semantic_len = matched_str.chars().count();
                if semantic_len < min_len {
                    return Err(self.create_contextual_error(&format!(
                        "Semantic len minimum {} failed for rule '{}': value '{}' has length {}",
                        min_len, rule_name, matched_str, semantic_len
                    )));
                }
            }
            (None, Some(max_len)) => {
                let semantic_len = matched_str.chars().count();
                if semantic_len > max_len {
                    return Err(self.create_contextual_error(&format!(
                        "Semantic len maximum {} failed for rule '{}': value '{}' has length {}",
                        max_len, rule_name, matched_str, semantic_len
                    )));
                }
            }
            (None, None) => {}
        }

        match (constraints.min_numeric, constraints.max_numeric) {
            (Some(min), Some(max)) => {
                let semantic_numeric = matched_str.parse::<f64>().map_err(|_| {
                    self.create_contextual_error(&format!(
                        "Semantic numeric constraint failed for rule '{}': value '{}' is not numeric",
                        rule_name, matched_str
                    ))
                })?;
                if semantic_numeric < min || semantic_numeric > max {
                    return Err(self.create_contextual_error(&format!(
                        "Semantic numeric range [{}, {}] failed for rule '{}': value {}",
                        min, max, rule_name, semantic_numeric
                    )));
                }
            }
            (Some(min), None) => {
                let semantic_numeric = matched_str.parse::<f64>().map_err(|_| {
                    self.create_contextual_error(&format!(
                        "Semantic numeric constraint failed for rule '{}': value '{}' is not numeric",
                        rule_name, matched_str
                    ))
                })?;
                if semantic_numeric < min {
                    return Err(self.create_contextual_error(&format!(
                        "Semantic numeric min {} failed for rule '{}': value {}",
                        min, rule_name, semantic_numeric
                    )));
                }
            }
            (None, Some(max)) => {
                let semantic_numeric = matched_str.parse::<f64>().map_err(|_| {
                    self.create_contextual_error(&format!(
                        "Semantic numeric constraint failed for rule '{}': value '{}' is not numeric",
                        rule_name, matched_str
                    ))
                })?;
                if semantic_numeric > max {
                    return Err(self.create_contextual_error(&format!(
                        "Semantic numeric max {} failed for rule '{}': value {}",
                        max, rule_name, semantic_numeric
                    )));
                }
            }
            (None, None) => {}
        }

        Ok(())
    }

    // ── Speculation ──────────────────────────────────────────────────────────────────────────────────

    /// Speculative parse with full backtrack: save cursor + depth + a semantic checkpoint; on `Err`,
    /// restore the cursor and depth and roll the semantic state back (mirroring the generated
    /// `try_parse`, which snapshots semantic state too). `furthest_position` is deliberately NOT
    /// restored — it is monotonic, so a failed deeper probe still records how far it reached.
    fn try_parse<T>(&mut self, f: impl FnOnce(&mut Self) -> ParseResult<T>) -> Option<T> {
        let saved_pos = self.position;
        let saved_depth = self.depth;
        let saved_selections = self.selection_log_len();
        let checkpoint = self.semantic_state.checkpoint();
        match f(self) {
            Ok(result) => Some(result),
            Err(_) => {
                self.position = saved_pos;
                self.depth = saved_depth;
                self.semantic_state
                    .rollback_to_named(checkpoint, Some("interpreter try_parse Err"));
                // STIMULI-SIGNOFF.4.3: a failed speculation's OR resolutions are not derivation.
                self.truncate_selection_log(saved_selections);
                None
            }
        }
    }

    // ── Lexical primitives (mirrored byte-for-byte from a generated parser) ───────────────────────────

    fn match_string(&mut self, expected: &str) -> ParseResult<&'i str> {
        // Gated by the layout policy: a whitespace-sensitive grammar (regex) does NOT skip layout
        // before a terminal (`allow_layout_skip_for_terminals`, ast_based_generator.rs:4509/6146).
        if self.layout.skip_layout_for_terminals {
            self.consume_layout_for_terminal(expected);
        }
        let start = self.position;
        let expected_bytes = expected.as_bytes();
        let end = start + expected_bytes.len();
        if self.bytes_match_at(start, expected_bytes) {
            if !self.input.is_char_boundary(start) || !self.input.is_char_boundary(end) {
                return Err(ParseError::InvalidSyntax {
                    message: "interpreter: UTF-8 boundary mismatch matching a terminal",
                    position: start,
                });
            }
            self.position = end;
            return Ok(&self.input[start..end]);
        }
        Err(ParseError::Backtrack { position: start })
    }

    fn match_regex(&mut self, pattern: &str, skip_leading_whitespace: bool) -> ParseResult<&'i str> {
        let can_match_empty = regex_can_match_empty(pattern).map_err(|e| ParseError::ContextualError {
            message: format!("interpreter: invalid regex pattern '{pattern}': {e}"),
            position: self.position,
            rule_stack: Vec::new(),
            input_context: String::new(),
        })?;
        // Gated by the layout policy: a regex-layout-sensitive grammar (regex,
        // systemverilog_preprocessor) forces `can_match_empty=false` AND does not skip layout before a
        // regex-token (`allow_layout_skip_for_regexes`, ast_based_generator.rs:4510/4832-4844). The
        // compile above still runs at the same point, so an invalid pattern still errors identically.
        let can_match_empty = can_match_empty && self.layout.skip_layout_for_regexes;
        if skip_leading_whitespace && self.layout.skip_layout_for_regexes {
            self.consume_layout_for_regex(can_match_empty, pattern);
        }
        let Some(haystack) = self.input.get(self.position..) else {
            return Err(ParseError::ContextualError {
                message: "interpreter: parser position is not on a UTF-8 boundary".to_string(),
                position: self.position,
                rule_stack: Vec::new(),
                input_context: String::new(),
            });
        };
        let match_end = with_anchored_regex(pattern, |re| {
            re.find(haystack).filter(|m| m.start() == 0).map(|m| m.end())
        })
        .map_err(|e| ParseError::ContextualError {
            message: format!("interpreter: invalid regex pattern '{pattern}': {e}"),
            position: self.position,
            rule_stack: Vec::new(),
            input_context: String::new(),
        })?;
        if let Some(end_offset) = match_end {
            let start = self.position;
            self.position += end_offset;
            if let Some(slice) = self.input.get(start..self.position) {
                return Ok(slice);
            }
            return Err(ParseError::ContextualError {
                message: "interpreter: regex matched an invalid UTF-8 span".to_string(),
                position: start,
                rule_stack: Vec::new(),
                input_context: String::new(),
            });
        }
        Err(ParseError::Backtrack { position: self.position })
    }

    fn bytes_match_at(&self, start: usize, expected: &[u8]) -> bool {
        let Some(end) = start.checked_add(expected.len()) else {
            return false;
        };
        if end > self.input.len() {
            return false;
        }
        &self.input.as_bytes()[start..end] == expected
    }

    fn consume_optional_whitespace(&mut self) {
        while self.position < self.input.len() {
            // The grammar's declared white space (`@whitespace_characters:`), one character at a time.
            match self.layout.whitespace.leading_length(&self.input.as_bytes()[self.position..]) {
                Some(length) => self.position += length,
                None => break,
            }
        }
    }

    fn consume_horizontal_whitespace(&mut self) {
        while self.position < self.input.len() {
            let b = self.input.as_bytes()[self.position];
            if matches!(b, b' ' | b'\t') {
                self.position += 1;
            } else {
                break;
            }
        }
    }

    fn consume_layout_for_terminal(&mut self, expected: &str) {
        loop {
            self.consume_optional_whitespace();
            let rest = &self.input.as_bytes()[self.position..];
            let Some(form) = layout_comments::comment_form_at(&self.comment_forms, rest) else {
                break;
            };
            if layout_comments::literal_takes_the_opening(form, expected) {
                break;
            }
            let Some(length) = form.length_at(rest) else {
                break;
            };
            self.position += length;
        }
    }

    fn consume_layout_for_regex(&mut self, can_match_empty: bool, pattern: &str) {
        if can_match_empty {
            self.consume_horizontal_whitespace();
            return;
        }
        loop {
            self.consume_optional_whitespace();
            let rest = &self.input.as_bytes()[self.position..];
            let Some(form) = layout_comments::comment_form_at(&self.comment_forms, rest) else {
                break;
            };
            // A token that reads the comment's whole opening wins over the comment (H.11.3, `.165`).
            if layout_comments::token_takes_the_opening(form, self.regex_token_length_at_cursor(pattern)) {
                break;
            }
            let Some(length) = form.length_at(rest) else {
                break;
            };
            self.position += length;
        }
    }

    fn regex_token_length_at_cursor(&self, pattern: &str) -> Option<usize> {
        let haystack = self.input.get(self.position..)?;
        with_anchored_regex(pattern, |re| re.find(haystack).map(|found| found.end())).ok().flatten()
    }

    // ── Return-annotation fold (a faithful runtime mirror of `AstReturnTransformer`) ─────────────────

    /// Resolve the return annotation that applies to branch `branch_idx` of rule `rule_name`: the
    /// explicit `branch_return_annotations[rule][branch_idx]` if present, else the synthetic `-> $1`
    /// passthrough for a single-element body (`body_has_single_element`), else `None`.
    fn resolve_branch_annotation(
        &self,
        rule_name: &str,
        branch_idx: usize,
        branch_body: &ASTNode,
        top_level: bool,
    ) -> Option<BranchAnnotation> {
        let explicit = self
            .annotations
            .and_then(|a| a.branch_return_annotations.get(rule_name))
            .and_then(|branches| branches.get(branch_idx).cloned())
            .flatten()
            .filter(|_| top_level);
        explicit.or_else(|| synthesize_default_passthrough(branch_body))
    }

    /// Apply a resolved return annotation's `parsed_ast` fold to `base` (the branch's raw structural
    /// content), producing the shaped content. If the annotation failed to parse (`parsed_ast == None`)
    /// the base passes through unchanged.
    fn apply_return_annotation(
        &self,
        annotation: &BranchAnnotation,
        base: &ParseContent<'i>,
        start_pos: usize,
    ) -> ParseContent<'i> {
        match &annotation.parsed_ast {
            Some(ast) => self.fold_return(ast, base, start_pos),
            None => base.clone(),
        }
    }

    /// The runtime equivalent of `AstReturnTransformer::generate_transform` for the single-capture
    /// convention (`captured_vars == ["result"|"content"]`, verified the only convention at every
    /// codegen call site): `$N` resolves against the single `base` content.
    fn fold_return(
        &self,
        ast: &UnifiedReturnAST,
        base: &ParseContent<'i>,
        start_pos: usize,
    ) -> ParseContent<'i> {
        match ast {
            UnifiedReturnAST::PositionalRef { index } => self.resolve_positional(*index, base),
            UnifiedReturnAST::StringLiteral { value } => ParseContent::Terminal(intern(value)),
            UnifiedReturnAST::NumberLiteral { value } => {
                ParseContent::Shaped(number_to_shaped(*value))
            }
            UnifiedReturnAST::BooleanLiteral { value } => {
                ParseContent::Shaped(PgenValue::Bool(*value))
            }
            UnifiedReturnAST::NullLiteral => ParseContent::Shaped(PgenValue::Null),
            UnifiedReturnAST::Identifier { name } => ParseContent::Terminal(intern(name)),
            UnifiedReturnAST::Array { elements } => self.fold_array(elements, base, start_pos),
            UnifiedReturnAST::Object { properties } => {
                // RGX-0078.5.i.7 (`-0105`) mirror of `generate_object_transform`:
                // the shaped object is a key-sorted pair slice on the arena.
                // Template keys are interned (the annotation AST's `String`
                // keys don't carry the arena lifetime); `insert_object_pair`
                // preserves the sorted/last-wins `BTreeMap` mirror invariant.
                let mut sorted: Vec<_> = properties.iter().collect();
                sorted.sort_by(|(l, _), (r, _)| l.cmp(r));
                let mut pairs: Vec<(&'i str, PgenValue<'i>)> = Vec::with_capacity(sorted.len());
                for (key, value_ast) in sorted {
                    insert_object_pair(
                        &mut pairs,
                        intern(key),
                        self.fold_shaped_value(value_ast, base, start_pos),
                    );
                }
                ParseContent::Shaped(PgenValue::Object(self.arena.alloc_shaped_pairs(pairs)))
            }
            UnifiedReturnAST::Spread { base: inner } | UnifiedReturnAST::FlattenSpread { base: inner } => {
                // Outside an array a (flatten-)spread degenerates to the shape-preserving identity.
                match self.fold_return(inner, base, start_pos) {
                    ParseContent::Sequence(elems) => ParseContent::Sequence(elems),
                    ParseContent::Quantified(elems, q) => ParseContent::Quantified(elems, q),
                    other => ParseContent::Sequence(vec![self.arena.alloc(ParseNode {
                        rule_name: &"spread_base",
                        content: other,
                        span: Span::new(0, 0),
                    })]),
                }
            }
            UnifiedReturnAST::PropertyAccess { base: inner, property } => {
                // Mirror of `generate_property_access`: sorted-pair binary
                // search = `serde_json::Map::get`; non-object/missing → Null.
                let value = self.fold_return(inner, base, start_pos).to_shaped_value(self.arena);
                let prop = match value {
                    PgenValue::Object(pairs) => match pairs
                        .binary_search_by(|(key, _)| key.as_bytes().cmp(property.as_bytes()))
                    {
                        Ok(found) => pairs[found].1,
                        Err(_) => PgenValue::Null,
                    },
                    _ => PgenValue::Null,
                };
                ParseContent::Shaped(prop)
            }
            UnifiedReturnAST::ArrayAccess { base: inner, index } => {
                let idx = match index.as_ref() {
                    UnifiedReturnAST::NumberLiteral { value } => value.as_index(),
                    _ => 0usize,
                };
                match self.fold_return(inner, base, start_pos) {
                    ParseContent::Sequence(elems) if elems.len() > idx => elems[idx].content.clone(),
                    ParseContent::Quantified(elems, _) if elems.len() > idx => {
                        elems[idx].content.clone()
                    }
                    ParseContent::Shaped(value) => {
                        let elem = match value {
                            PgenValue::Array(items) if items.len() > idx => items[idx],
                            _ => PgenValue::Null,
                        };
                        ParseContent::Shaped(elem)
                    }
                    _ => ParseContent::Terminal(intern("<invalid_array_access>")),
                }
            }
            UnifiedReturnAST::QuantifiedExtraction { base: inner, target } => {
                self.fold_quantified_extraction(inner, target, base, start_pos)
            }
            UnifiedReturnAST::Passthrough => base.clone(),
            UnifiedReturnAST::MatchedText => {
                ParseContent::Terminal(&self.input[start_pos..self.position])
            }
            // ENGINE-UNIVERSAL-SERVICES.8 — the third caller of the ONE fold.
            // The spec table is interned to `'static` (bounded, one leak per
            // distinct table) exactly as this module interns rule names, so the
            // fold borrows template strings straight into the produced value and
            // costs no per-iteration allocation — matching what the generated
            // parser gets for free from its `OnceLock`.
            UnifiedReturnAST::LrChainFold {
                initial,
                suffixes,
                specs,
            } => {
                let initial_value = self.fold_return(initial, base, start_pos).to_shaped_value(self.arena);
                let suffixes_value =
                    self.fold_return(suffixes, base, start_pos).to_shaped_value(self.arena);
                ParseContent::Shaped(crate::ast_pipeline::lr_chain_fold::fold_lr_chain(
                    self.arena,
                    initial_value,
                    suffixes_value,
                    crate::ast_pipeline::lr_chain_fold::intern_specs(specs),
                ))
            }
        }
    }

    /// The object-field / array-index value extraction: fold, then convert to the typed arena
    /// [`PgenValue`] (`generate_value_extraction` reduces to exactly this — the scalar arms build
    /// the same value the fold's `to_shaped_value()` yields).
    fn fold_shaped_value(
        &self,
        ast: &UnifiedReturnAST,
        base: &ParseContent<'i>,
        start_pos: usize,
    ) -> PgenValue<'i> {
        self.fold_return(ast, base, start_pos).to_shaped_value(self.arena)
    }

    /// `$N` against the single base (the len==1 `generate_positional_ref` rule).
    fn resolve_positional(&self, index: usize, base: &ParseContent<'i>) -> ParseContent<'i> {
        if index == 0 {
            return ParseContent::Terminal(intern("<invalid_positional_ref>"));
        }
        let element_index = index - 1;
        if element_index == 0 {
            // $1: never peel a Quantified (it is "the whole capture group"); peel the artificial
            // Sequence/Alternative packaging.
            match base {
                ParseContent::Sequence(elements) if !elements.is_empty() => {
                    elements[0].content.clone()
                }
                ParseContent::Alternative(node) => node.content.clone(),
                other => other.clone(),
            }
        } else {
            match base {
                ParseContent::Sequence(elements) if elements.len() > element_index => {
                    elements[element_index].content.clone()
                }
                _ => ParseContent::Terminal(intern("<invalid_sequence_access>")),
            }
        }
    }

    /// `[ … ]` array literal → `Sequence(elements)` (matching `generate_array_transform`, which builds
    /// a `ParseContent::Sequence`, not a `Json(Array)`), flattening `Spread`/`FlattenSpread` bases.
    fn fold_array(
        &self,
        elements: &[UnifiedReturnAST],
        base: &ParseContent<'i>,
        start_pos: usize,
    ) -> ParseContent<'i> {
        let mut array_elements: Vec<&'i ParseNode<'i>> = Vec::new();
        for (idx, element) in elements.iter().enumerate() {
            match element {
                UnifiedReturnAST::Spread { base: inner } => {
                    match self.fold_return(inner, base, start_pos) {
                        ParseContent::Sequence(nodes) | ParseContent::Quantified(nodes, _) => {
                            for node in nodes {
                                array_elements.push(node);
                            }
                        }
                        other => array_elements.push(self.arena.alloc(ParseNode {
                            rule_name: &"spread_element",
                            content: other,
                            span: Span::new(0, 0),
                        })),
                    }
                }
                UnifiedReturnAST::FlattenSpread { base: inner } => {
                    match self.fold_return(inner, base, start_pos) {
                        ParseContent::Sequence(nodes) | ParseContent::Quantified(nodes, _) => {
                            for node in nodes {
                                let span_for_inherit = node.span;
                                let rule_name_for_inherit = node.rule_name;
                                let peeled = peel_alternative(node.content.clone());
                                match peeled {
                                    ParseContent::Sequence(inner_nodes)
                                    | ParseContent::Quantified(inner_nodes, _) => {
                                        for inner_node in inner_nodes {
                                            array_elements.push(inner_node);
                                        }
                                    }
                                    ParseContent::Shaped(PgenValue::Array(values)) => {
                                        for value in values {
                                            array_elements.push(self.arena.alloc(ParseNode {
                                                rule_name: rule_name_for_inherit,
                                                content: ParseContent::Shaped(*value),
                                                span: span_for_inherit,
                                            }));
                                        }
                                    }
                                    other_content => array_elements.push(self.arena.alloc(ParseNode {
                                        rule_name: rule_name_for_inherit,
                                        content: other_content,
                                        span: span_for_inherit,
                                    })),
                                }
                            }
                        }
                        other => array_elements.push(self.arena.alloc(ParseNode {
                            rule_name: &"flatten_spread_element",
                            content: other,
                            span: Span::new(0, 0),
                        })),
                    }
                }
                _ => array_elements.push(self.arena.alloc(ParseNode {
                    rule_name: intern_ref(&format!("element_{idx}")),
                    content: self.fold_return(element, base, start_pos),
                    span: Span::new(0, 0),
                })),
            }
        }
        ParseContent::Sequence(array_elements)
    }

    /// `$N::target` quantified extraction (`generate_quantified_extraction`). Only the single-capture
    /// `PositionalRef` base is meaningful here; extract per-iteration `subelems[idx]` (or `first`/`last`).
    fn fold_quantified_extraction(
        &self,
        base_ast: &UnifiedReturnAST,
        target: &ExtractionTarget,
        base: &ParseContent<'i>,
        start_pos: usize,
    ) -> ParseContent<'i> {
        let base_expr = match base_ast {
            UnifiedReturnAST::PositionalRef { index } if *index > 0 => {
                self.resolve_positional(*index, base)
            }
            _ => return ParseContent::Terminal(intern("<invalid_extraction_base>")),
        };
        base_expr.group_child(match target {
            ExtractionTarget::Index(index) => GroupChild::At(*index),
            ExtractionTarget::First => GroupChild::At(0),
            ExtractionTarget::Last => GroupChild::Last,
        })
    }

    // ── Per-rule policy resolution ───────────────────────────────────────────────────────────────────

    /// The rule's ordered-choice policy (`rule_branch_policy`): scan `semantic_annotations[rule]` for a
    /// `branch_policy` directive; default `LongestMatch`. (Per-branch `@priority` / associativity beyond
    /// the defaults are the `.6` extension.)
    fn rule_branch_policy(&self, rule_name: &str) -> SemanticBranchPolicy {
        let Some(entries) = self
            .annotations
            .and_then(|a| a.semantic_annotations.get(rule_name))
        else {
            return SemanticBranchPolicy::LongestMatch;
        };
        let mut policy = SemanticBranchPolicy::LongestMatch;
        for annotation in entries {
            if let Some(name) = annotation.name() {
                if name.trim().eq_ignore_ascii_case("branch_policy") {
                    if let Some(parsed) =
                        SemanticBranchPolicy::parse(annotation.ast().payload_text().trim())
                    {
                        policy = parsed;
                    }
                }
            }
        }
        policy
    }
}

// ── Free helpers ─────────────────────────────────────────────────────────────────────────────────────

/// `body_has_single_element` — a body earns the synthetic `-> $1` passthrough default iff it is a
/// single-element `Sequence` (len ≤ 1) or a non-`Quantified` leaf/choice/lookahead. A `Quantified`
/// body never does (`$1` there means the whole capture group, which raw passthrough already yields).
fn synthesize_default_passthrough(body: &ASTNode) -> Option<BranchAnnotation> {
    let single = match body {
        ASTNode::Sequence { elements } => elements.len() <= 1,
        ASTNode::Quantified { .. } => false,
        _ => true,
    };
    if !single {
        return None;
    }
    Some(BranchAnnotation {
        annotation_type: "_pgen_default_passthrough_synthetic".to_string(),
        annotation_content: String::new(),
        parsed_ast: Some(UnifiedReturnAST::PositionalRef { index: 1 }),
    })
}

/// Peel `Alternative` wrappers one level at a time (the codegen's `__pgen_peel_alternative`).
fn peel_alternative(content: ParseContent<'_>) -> ParseContent<'_> {
    let mut current = content;
    // RGX-0078.5.d.4.i — `node` is now an arena `&` borrow, so its content is
    // cloned out (shallow: the children it holds are `Copy` `&` borrows) rather
    // than moved.
    while let ParseContent::Alternative(node) = current {
        current = node.content.clone();
    }
    current
}

/// Integer-preserving number lowering (matches `AstReturnTransformer`): an integral `f64` becomes a
/// JSON integer, otherwise a JSON float.
fn number_to_json(value: f64) -> serde_json::Value {
    if value.is_finite()
        && value.fract() == 0.0
        && value >= i64::MIN as f64
        && value <= i64::MAX as f64
    {
        serde_json::Value::from(value as i64)
    } else {
        serde_json::Value::from(value)
    }
}

/// The [`number_to_json`] twin on the arena carrier (RGX-0078.5.i.7 `-0105`, matching
/// `AstReturnTransformer`'s Shaped emission): an integral `f64` becomes `Int`, otherwise
/// `from_f64` (whose non-finite → `Null` rule mirrors `serde_json::Value::from(f64)`).
fn number_to_shaped(value: NumberValue) -> PgenValue<'static> {
    match value.emitted_form() {
        NumberValue::Int(i) => PgenValue::Int(i),
        NumberValue::Float(f) => PgenValue::from_f64(f),
    }
}

/// A process-global cache of anchored `\A(?:pattern)` regexes — the interpreter analogue of the
/// generated parser's per-parser `thread_local! REGEX_CACHE`, so a pattern is compiled once.
fn regex_cache() -> &'static Mutex<HashMap<String, regex::Regex>> {
    static CACHE: OnceLock<Mutex<HashMap<String, regex::Regex>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Run `f` with the compiled anchored regex for `pattern` (compiling + caching on first use).
fn with_anchored_regex<T>(
    pattern: &str,
    f: impl FnOnce(&regex::Regex) -> T,
) -> Result<T, regex::Error> {
    let mut cache = regex_cache().lock().expect("regex cache mutex poisoned");
    if !cache.contains_key(pattern) {
        let compiled = regex::Regex::new(&format!(r"\A(?:{pattern})"))?;
        cache.insert(pattern.to_string(), compiled);
    }
    let re = cache.get(pattern).expect("just inserted");
    Ok(f(re))
}

/// GRAMMAR-WELLFORMED.H.16.4a — codegen's per-terminal layout-owning decision, mirrored so the
/// interpreter skips leading layout before a regex token byte-identically to the generated parser.
///
/// Calls codegen's OWN predicate ([`AstBasedGenerator::regex_pattern_owns_its_layout`]), so the two
/// can never drift.
/// ⛔ Codegen decides on the EFFECTIVE pattern (post `@token_class`/`@charset`/`@pattern` steering)
/// while this has only the raw grammar pattern; codegen REFUSES to emit a parser where the two
/// verdicts differ, which is what makes this mirror sound rather than merely usually-right.
///
/// Memoized per pattern: the predicate parses and compiles the pattern, and this sits on the atom
/// path — the same reason `with_anchored_regex` above keeps a thread-local cache.
fn regex_terminal_owns_its_layout(pattern: &str) -> bool {
    use std::cell::RefCell;
    thread_local! {
        static LAYOUT_OWNING_CACHE: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
    }
    LAYOUT_OWNING_CACHE.with(|cache| {
        if let Some(known) = cache.borrow().get(pattern) {
            return *known;
        }
        let owns = AstBasedGenerator::regex_pattern_owns_its_layout(pattern);
        cache.borrow_mut().insert(pattern.to_string(), owns);
        owns
    })
}

/// Whether the anchored `\A(?:pattern)` matches the empty string (the codegen's `can_match_empty`
/// probe that decides whether regex-layout consumes only horizontal whitespace).
fn regex_can_match_empty(pattern: &str) -> Result<bool, regex::Error> {
    with_anchored_regex(pattern, |re| {
        re.find("").map(|m| m.start() == 0 && m.end() == 0).unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intern_dedups_identical_strings_to_one_static() {
        let a = intern("interp_test_rule_alpha");
        let b = intern("interp_test_rule_alpha");
        assert!(std::ptr::eq(a, b), "identical interned strings must share one &'static str");
        assert_eq!(a, "interp_test_rule_alpha");
    }

    #[test]
    fn number_to_json_preserves_integer_typing() {
        assert_eq!(number_to_json(0.0), serde_json::json!(0));
        assert_eq!(number_to_json(42.0), serde_json::json!(42));
        assert_eq!(number_to_json(3.5), serde_json::json!(3.5));
    }

    #[test]
    fn synthesize_default_passthrough_matches_body_has_single_element() {
        // Single atom → synthesized $1.
        let atom = ASTNode::Atom {
            value: ASTValue::Token(vec![
                TokenValue::String("quoted_string".into()),
                TokenValue::String("x".into()),
            ]),
        };
        assert!(synthesize_default_passthrough(&atom).is_some());
        // Multi-element sequence → none.
        let seq = ASTNode::Sequence { elements: vec![atom.clone(), atom.clone()] };
        assert!(synthesize_default_passthrough(&seq).is_none());
        // Quantified → none.
        let quant = ASTNode::Quantified { element: Box::new(atom), quantifier: "+".into() };
        assert!(synthesize_default_passthrough(&quant).is_none());
    }

    #[test]
    fn peel_alternative_unwraps_to_the_core_content() {
        let inner = ParseContent::Terminal("core");
        let node = ParseNode { rule_name: &"r", content: inner, span: Span::new(0, 4) };
        let wrapped = ParseContent::Alternative(&node);
        assert_eq!(peel_alternative(wrapped), ParseContent::Terminal("core"));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.107`: IEEE 1800-2017 §5.4 — *"A block comment shall start with
    /// /* and end with */."* The layout skipper must REWIND to the opener when it reaches the end
    /// of input without a closer, so an unterminated block comment is refused where it stands
    /// rather than swallowed as layout. The four reproducers the leaf pre-registered, driven
    /// through the interpreter's own skipper on a one-rule grammar that declares the comment
    /// (`@comments:`); on the same grammar without the declaration no comment is layout
    /// (`ENGINE-UNIVERSAL-SERVICES.161`).
    #[test]
    fn an_unterminated_block_comment_is_not_layout() {
        fn literal(value: &str) -> ASTNode {
            ASTNode::Atom {
                value: ASTValue::Token(vec![
                    TokenValue::String("quoted_string".to_string()),
                    TokenValue::String(value.to_string()),
                ]),
            }
        }
        let mut tree: HashMap<String, ASTNode> = HashMap::new();
        tree.insert("top".to_string(), literal("a"));
        let order = vec!["top".to_string()];
        let text = |key: &str, value: &str| UnifiedSemanticProperty {
            key: key.to_string(),
            value: UnifiedSemanticValue::String(value.to_string()),
        };
        let mut declaring = Annotations::default();
        declaring.semantic_annotations.insert(
            "top".to_string(),
            vec![SemanticAnnotation::Named {
                name: "comments".to_string(),
                ast: UnifiedSemanticAST::Structured {
                    canonical: String::new(),
                    value: UnifiedSemanticValue::Array(vec![UnifiedSemanticValue::Object(vec![
                        text("open", "/*"),
                        text("close", "*/"),
                    ])]),
                },
            }],
        );
        let read = |annotations: Option<&Annotations>, input: &str| -> (bool, usize) {
            let outcome =
                interpret_parse_gen_ast("bc107", None, &tree, &order, annotations, None, input)
                    .expect("the interpreter runs");
            (outcome.accepted, outcome.furthest_position)
        };
        let verdict = |input: &str| read(Some(&declaring), input);

        // the opener alone, and a file that ends inside a comment, are NOT layout
        assert_eq!(verdict("/*").0, false, "`/*` alone is not a comment");
        assert_eq!(verdict("/* x").0, false, "`/* x` is not a comment");
        assert_eq!(verdict("a /* b").0, false, "trailing unterminated comment");
        assert_eq!(verdict("/* b").0, false, "leading unterminated comment");
        // a TERMINATED comment is still layout, before and after the token
        assert!(verdict("/* ok */ a").0, "a closed comment is layout");
        assert!(verdict("a /* ok */").0, "a trailing closed comment is layout");
        assert!(verdict("a").0, "no comment at all");
        // a grammar that declares no comment has none, in any notation
        assert!(read(None, " a ").0, "white space is layout all the same");
        for input in ["/* ok */ a", "a /* ok */", "// ok\na", "a // ok", "# ok\na"] {
            assert!(!read(None, input).0, "{input:?}: no comment is declared");
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.159`: a reference to a rule nobody defines is refused, whatever its name, as the
    /// emitted parser refuses it; the names the generator answers natively are answered here, each of them.
    #[test]
    fn an_undefined_reference_is_answered_as_the_emitted_parser_answers_it() {
        let verdict = |reference: &str, input: &str| -> bool {
            let mut tree: HashMap<String, ASTNode> = HashMap::new();
            tree.insert(
                "top".to_string(),
                ASTNode::Sequence { elements: vec![sel_terminal("T"), sel_rule_ref(reference), sel_terminal("T")] },
            );
            let order = vec!["top".to_string()];
            interpret_parse_gen_ast("undefined159", None, &tree, &order, None, None, input).expect("the interpreter runs").accepted
        };
        for name in ["true", "false", "semantic_annotation", "no_such_rule"] {
            for input in ["TT", "T T", "T @x\nT", "TxT"] {
                assert!(!verdict(name, input), "`{name}` is defined by nobody: {input:?} must be refused");
            }
        }
        for name in crate::ast_pipeline::ast_based_generator::AstBasedGenerator::NATIVE_UNRESOLVED_REFERENCE_BUILTINS {
            assert!(verdict(name, "TxT"), "`{name}` is native in the emitted parser and must be here");
            assert!(!verdict(name, "TT"), "`{name}` reads one character");
        }
    }

    #[test]
    fn regex_can_match_empty_detects_optional_vs_required() {
        assert!(regex_can_match_empty(r"\s*").unwrap(), r"\s* can match empty");
        assert!(!regex_can_match_empty(r"[0-9]+").unwrap(), "[0-9]+ cannot match empty");
    }

    // ── STIMULI-SIGNOFF.4.3: selection-recording tests (the external-corpus derivation counter) ──────

    fn sel_token(token_type: &str, token_value: &str) -> ASTNode {
        ASTNode::Atom {
            value: ASTValue::Token(vec![
                TokenValue::String(token_type.to_string()),
                TokenValue::String(token_value.to_string()),
            ]),
        }
    }

    fn sel_terminal(value: &str) -> ASTNode {
        sel_token("quoted_string", value)
    }

    fn sel_rule_ref(rule: &str) -> ASTNode {
        sel_token("rule_reference", rule)
    }

    fn sel_parse(
        grammar_tree: &HashMap<String, ASTNode>,
        rule_order: &[String],
        input: &str,
    ) -> (ParseOutcome, HashMap<String, Vec<u64>>) {
        let (outcome, selections) = interpret_parse_gen_ast_with_selections(
            "selection_test",
            None,
            grammar_tree,
            rule_order,
            None,
            Some("start"),
            input,
        )
        .expect("interpreter plumbing must succeed");
        let folded =
            crate::ast_pipeline::stimuli_generator::StimuliGenerator::learn_branch_distributions(
                &[selections],
            );
        (outcome, folded)
    }

    /// The memo-replay pin: `start := item "!" | item "?"` on `"x?"` — branch 0 parses `item`
    /// (memo insert) then fails on `"!"` (its entries truncated by the backtrack); branch 1 hits
    /// the memo for `item` at the same position, so `item`'s choice reaches the final log ONLY via
    /// the stored segment's replay. Winner-only exact: one `item` resolution, one `start` winner.
    #[test]
    fn selection_recording_replays_memo_hits_and_survives_backtracking() {
        let mut grammar = HashMap::new();
        grammar.insert(
            "start".to_string(),
            ASTNode::Or {
                alternatives: vec![
                    ASTNode::Sequence {
                        elements: vec![sel_rule_ref("item"), sel_terminal("!")],
                    },
                    ASTNode::Sequence {
                        elements: vec![sel_rule_ref("item"), sel_terminal("?")],
                    },
                ],
            },
        );
        grammar.insert(
            "item".to_string(),
            ASTNode::Or {
                alternatives: vec![sel_terminal("x"), sel_terminal("yy")],
            },
        );
        let rule_order = vec!["start".to_string(), "item".to_string()];

        let (outcome, folded) = sel_parse(&grammar, &rule_order, "x?");
        assert!(outcome.accepted, "x? parses: {outcome:?}");
        assert_eq!(
            folded.get("item::root"),
            Some(&vec![1, 0]),
            "the memo-replayed item choice must appear exactly once; got {folded:?}"
        );
        assert_eq!(
            folded.get("start::root"),
            Some(&vec![0, 1]),
            "only the winning start branch is recorded; got {folded:?}"
        );
        assert_eq!(folded.len(), 2, "no other groups; got {folded:?}");
    }

    /// The loser-discard pin: `start := inner | inner "!"` on `"x!"` — BOTH branches succeed
    /// under `longest_match` (branch 0 consumes 1 byte, branch 1 consumes 2), so the tournament
    /// keeps branch 1 and must DROP branch 0's whole subtree segment: `inner`'s choice counts
    /// once, not twice.
    #[test]
    fn selection_recording_discards_tournament_losers_subtrees() {
        let mut grammar = HashMap::new();
        grammar.insert(
            "start".to_string(),
            ASTNode::Or {
                alternatives: vec![
                    sel_rule_ref("inner"),
                    ASTNode::Sequence {
                        elements: vec![sel_rule_ref("inner"), sel_terminal("!")],
                    },
                ],
            },
        );
        grammar.insert(
            "inner".to_string(),
            ASTNode::Or {
                alternatives: vec![sel_terminal("x"), sel_terminal("y")],
            },
        );
        let rule_order = vec!["start".to_string(), "inner".to_string()];

        let (outcome, folded) = sel_parse(&grammar, &rule_order, "x!");
        assert!(outcome.accepted, "x! parses: {outcome:?}");
        assert_eq!(
            folded.get("inner::root"),
            Some(&vec![1, 0]),
            "the losing branch-0 attempt's inner resolution must be dropped; got {folded:?}"
        );
        assert_eq!(
            folded.get("start::root"),
            Some(&vec![0, 1]),
            "longest_match keeps branch 1; got {folded:?}"
        );
        assert_eq!(folded.len(), 2, "no other groups; got {folded:?}");
    }

    /// The lookahead pin: a positive lookahead's speculative parse resolves choices but is a
    /// zero-width PREDICATE — its entries never reach the log (parity with the generator, which
    /// is lookahead-generation-blind). `start := &( "a" | "b" ) sym`, `sym := "a" | "b"`.
    #[test]
    fn selection_recording_discards_lookahead_speculation() {
        let mut grammar = HashMap::new();
        grammar.insert(
            "start".to_string(),
            ASTNode::Sequence {
                elements: vec![
                    ASTNode::Lookahead {
                        element: Box::new(ASTNode::Or {
                            alternatives: vec![sel_terminal("a"), sel_terminal("b")],
                        }),
                        positive: true,
                    },
                    sel_rule_ref("sym"),
                ],
            },
        );
        grammar.insert(
            "sym".to_string(),
            ASTNode::Or {
                alternatives: vec![sel_terminal("a"), sel_terminal("b")],
            },
        );
        let rule_order = vec!["start".to_string(), "sym".to_string()];

        let (outcome, folded) = sel_parse(&grammar, &rule_order, "a");
        assert!(outcome.accepted, "a parses: {outcome:?}");
        assert_eq!(
            folded.get("sym::root"),
            Some(&vec![1, 0]),
            "the consuming sym resolution is recorded; got {folded:?}"
        );
        assert_eq!(
            folded.len(),
            1,
            "the lookahead's inline Or (start::root/s0/l) must contribute nothing; got {folded:?}"
        );
    }

    /// A REJECTED input has no derivation: the outcome is `accepted == false` and the selections
    /// are empty, so a corpus learner can filter on acceptance alone.
    #[test]
    fn selection_recording_yields_no_selections_on_reject() {
        let mut grammar = HashMap::new();
        grammar.insert(
            "start".to_string(),
            ASTNode::Or {
                alternatives: vec![sel_terminal("a"), sel_terminal("b")],
            },
        );
        let rule_order = vec!["start".to_string()];

        let (outcome, selections) = interpret_parse_gen_ast_with_selections(
            "selection_test",
            None,
            &grammar,
            &rule_order,
            None,
            Some("start"),
            "z",
        )
        .expect("interpreter plumbing must succeed");
        assert!(!outcome.accepted, "z must be rejected: {outcome:?}");
        assert!(
            selections.is_empty(),
            "a reject yields no derivation log; got {selections:?}"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.189`: an inline group's alternative takes no template of its rule; the rule's own
    /// template reads the group. Through `-0253` the group's alternative 0 applied the rule's template (`{k: $2}`) to the
    /// group as well, so `ax` gave `{"k":{"k":"<invalid_sequence_access>"}}`, while alternative 1 had no template and `ay`
    /// gave `{"k":"y"}`.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn eus189_an_inline_group_alternative_takes_no_template_of_its_rule() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/eus189_inline_group");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let grammar = dir.join("inline_group.ebnf");
        std::fs::write(&grammar, "@entry: true\nitem := \"a\" (\"x\" | \"y\") -> {k: $2}\n").expect("write grammar");
        fn typed_tree(mut node: &serde_json::Value) -> &serde_json::Value {
            loop {
                let content = &node["content"];
                if let Some(json) = content.get("Json") {
                    return json;
                }
                match content.get("Alternative") {
                    Some(inner) => node = inner,
                    None => return node,
                }
            }
        }
        for (input, want) in [("ax", r#"{"k":"x"}"#), ("ay", r#"{"k":"y"}"#)] {
            let outcome = interpret_parse(&grammar, input, &InterpretOptions::default()).expect("interpret");
            assert!(outcome.accepted, "{input}: {outcome:?}");
            let tree = serde_json::to_string(typed_tree(outcome.ast_json.as_ref().expect("a tree"))).expect("serialize");
            assert_eq!(tree, want, "{input}");
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.193`: a grammar the left-recursion rewrite refuses is refused with an error the caller
    /// reads, `InterpretError::Load`, not a panic that unwinds the caller's thread. The template writes no `kind`, so
    /// alternative 0 has no level of `@operator_levels` (one of the rewrite's three refusals; through `-0029` each was a
    /// `panic!`, and the command line exited 101).
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn eus193_a_grammar_the_left_recursion_rewrite_refuses_is_a_load_error_not_a_panic() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/eus193_levels");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let grammar = dir.join("lr_levels.ebnf");
        std::fs::write(
            &grammar,
            concat!(
                "@operator_levels: [\"right: minus\"]\n",
                "@entry: true\n",
                "e := e \"-\" e -> {op: \"minus\", left: $1, right: $3} | num -> $1\n",
                "num := /[0-9]+/ -> $0\n",
            ),
        )
        .expect("write grammar");
        let outcome = std::panic::catch_unwind(|| interpret_parse(&grammar, "1-2", &InterpretOptions::default()));
        let result = outcome.expect("the left-recursion rewrite panicked on a grammar it refuses");
        match result {
            Err(InterpretError::Load(message)) => assert!(
                message.contains("rule 'e' alternative 0 has no level"),
                "the refusal names the rule and the alternative: {message}"
            ),
            Err(other) => panic!("not a load error: {other:?}"),
            Ok(outcome) => panic!("a grammar whose alternative has no level was read: accepted={}", outcome.accepted),
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.176`: a profile the grammar does not declare is a setup error on every gen-AST door
    /// (the plain reading, the reading with selections, the refusal reading) and on the path door, before any
    /// reading; an alias, a declared name and no profile read as before; an unprofiled grammar takes any name.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn eus176_an_undeclared_profile_is_a_setup_error_on_every_door() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/eus176_profiles");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let grammar = dir.join("profiles.ebnf");
        std::fs::write(
            &grammar,
            concat!(
                "@entry: true\n",
                "@profile_alias: { \"old\": modern }\n",
                "start := base | modern_only\n",
                "base := \"b\" bad?\n",
                "@profiles: [\"modern\"]\n",
                "modern_only := \"R\"\n",
                "@refusal: { code: \"no_x\", clause: \"x follows no b\" }\n",
                "bad := \"x\"\n",
            ),
        )
        .expect("write grammar");
        let (tree, order, annotations, name) = load_normalized_gen_ast_for_interpret(&grammar).expect("load");
        let annotations = annotations.as_ref();
        let refused = |err: InterpretError| match err {
            InterpretError::UnknownProfile { requested, declared } => (requested, declared),
            other => panic!("not an undeclared profile: {other:?}"),
        };
        let want = ("unknown".to_string(), vec!["modern".to_string()]);
        assert_eq!(
            refused(interpret_parse_gen_ast(&name, Some("unknown"), &tree, &order, annotations, None, "b").expect_err("plain")),
            want
        );
        assert_eq!(
            refused(
                interpret_parse_gen_ast_with_selections(&name, Some(" unknown "), &tree, &order, annotations, None, "b")
                    .expect_err("with selections")
            ),
            want
        );
        assert_eq!(
            refused(interpret_read_refusal(&name, Some("unknown"), &tree, &order, annotations, None, "bx").expect_err("refusal")),
            want
        );
        let options = |profile: Option<&str>| InterpretOptions { profile: profile.map(str::to_string), ..InterpretOptions::default() };
        let message = interpret_parse(&grammar, "b", &options(Some("unknown"))).expect_err("path").to_string();
        assert_eq!(
            message,
            "parse-harness interpreter: profile 'unknown' is not declared by this grammar, which declares modern"
        );
        // CONTROLS: an alias, the declared name and no profile read as before.
        let accepted = |profile: Option<&str>, input: &str| interpret_parse(&grammar, input, &options(profile)).expect("interpret").accepted;
        assert!(accepted(Some("old"), "R"), "the alias resolves to modern");
        assert!(accepted(Some("modern"), "R"));
        assert!(accepted(None, "R"), "no profile: every rule is live");
        assert!(!accepted(Some("modern"), "x"));
        // CONTROL: a grammar that declares no profile takes any name, as `.171` keeps it.
        let plain = dir.join("plain.ebnf");
        std::fs::write(&plain, "@entry: true\nstart := \"b\"\n").expect("write grammar");
        assert!(interpret_parse(&plain, "b", &options(Some("unknown"))).expect("an unprofiled grammar").accepted);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.170`: a left-recursive rule under `@profiles`, whose step opens with a lookahead, is read
    /// under its profile and is absent under another; the lint finds no orphan and no lookahead bound.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn a_gated_left_recursive_rule_with_a_lookahead_step() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/gated_lr");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let grammar = dir.join("gated.ebnf");
        std::fs::write(
            &grammar,
            concat!(
                "@entry: true\n",
                "start := e -> $1 | n -> $1\n",
                "@profiles: [\"full\"]\n",
                "e := e !arrow op n -> {op: $3, left: $1, right: $4} | n -> $1\n",
                "op := \"-\" -> \"minus\" | \"+\" -> \"plus\"\n",
                "arrow := \"->\"\n",
                "@profiles: [\"full\", \"bare\"]\n",
                "n := /[0-9]+/ -> $1\n",
            ),
        )
        .expect("write grammar");
        // the typed tree inside the node envelope `{content: {Json | Alternative: …}, rule_name, span}`
        fn typed_tree(mut node: &serde_json::Value) -> &serde_json::Value {
            loop {
                let content = &node["content"];
                if let Some(json) = content.get("Json") {
                    return json;
                }
                match content.get("Alternative") {
                    Some(inner) => node = inner,
                    None => return node,
                }
            }
        }
        let read = |profile: &str, input: &str| {
            let options = InterpretOptions { profile: Some(profile.to_string()), ..InterpretOptions::default() };
            interpret_parse(&grammar, input, &options).expect("interpret")
        };
        let full = read("full", "1+2-3");
        assert!(full.accepted, "{full:?}");
        assert_eq!(
            serde_json::to_string(typed_tree(full.ast_json.as_ref().expect("a tree"))).expect("serialize"),
            r#"{"left":{"left":"1","op":"plus","right":"2"},"op":"minus","right":"3"}"#
        );
        assert!(!read("full", "1->2").accepted, "the lookahead keeps `->` out of the step");
        assert!(!read("bare", "1+2").accepted, "the rule and the rules made of it are absent under another profile");
        assert!(read("bare", "1").accepted);
        let (tree, order, annotations, _) = load_normalized_gen_ast_for_interpret(&grammar).expect("load");
        let issues = crate::ast_pipeline::grammar_wellformedness::detect_lookahead_slot_templates(&tree, &order, annotations.as_ref());
        assert!(issues.is_empty(), "{issues:?}");
        let made = annotations.as_ref().and_then(|annotations| annotations.semantic_annotations.get("e_lr_suffix")).map(Vec::len);
        assert_eq!(made, Some(1), "e_lr_suffix carries the gate of e");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.174`: the path-level interpreter starts where the grammar says, as the command line does.
    /// The left-recursion pass puts `expr_lr_base` in front of `expr`; read from it, `8-3-1` was refused. A grammar that
    /// declares no entry is refused, and the refusal suggests a rule the author wrote. `.175` in the same place: a file
    /// whose stem is no Rust identifier generates a parser, and its registered name stays the stem.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn the_interpreter_starts_at_the_declared_entry() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/declared_entry");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let write = |name: &str, text: &str| {
            let path = dir.join(name);
            std::fs::write(&path, text).expect("write the grammar");
            path
        };
        let left = write("repair-base.ebnf", "@entry: true\nexpr := expr \"-\" num | num\nnum := /[0-9]+/\n");
        let later = write("later.ebnf", "num := /[0-9]+/\n@entry: true\nexpr := expr \"-\" num | num\n");
        let none = write("none.ebnf", "expr := expr \"-\" num | num\nnum := /[0-9]+/\n");
        let explicit = InterpretOptions { entry_rule: Some("expr".to_string()), ..InterpretOptions::default() };
        for grammar in [&left, &later] {
            for options in [&InterpretOptions::default(), &explicit] {
                let read = interpret_parse(grammar, "8-3-1", options).expect("interpret");
                assert!(read.accepted, "{} {:?}: {read:?}", grammar.display(), options.entry_rule);
            }
            let (_, order, _, _) = load_normalized_gen_ast_for_interpret(grammar).expect("load");
            assert_eq!(order.first().map(String::as_str), Some("expr"), "{order:?}");
        }
        let refused = interpret_parse(&none, "8-3-1", &InterpretOptions::default()).expect_err("no entry is declared");
        let InterpretError::Load(message) = &refused else { panic!("a setup error: {refused:?}") };
        assert!(message.contains("no entry rule is declared"), "{message}");
        assert!(message.contains("    expr := …") && !message.contains("_lr_"), "the example names a rule the author wrote: {message}");

        let (tree, order, annotations, name) = load_normalized_gen_ast_for_interpret(&left).expect("load");
        assert_eq!(name, "repair-base");
        let source = crate::ast_pipeline::ast_generator_direct::generate_parser_ast_based(
            &name, &tree, &order, annotations.as_ref(), "repair-base_parser.rs", false,
        )
        .expect("a parser is generated for a stem that is no identifier");
        assert!(source.contains("RepairBaseParser"), "the type name");
        assert!(!source.contains("Repair-base"), "no type name holds the hyphen");
        assert!(source.contains("\"repair-base\""), "the registered name stays the stem");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.168`: a rule written as the standard writes its operators, with its levels declared once,
    /// returns the grouped tree; `?:` is one operator of its own level, between `+` and `->`.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn declared_operator_levels_group_the_tree() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/operator_levels");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let grammar = dir.join("calc.ebnf");
        std::fs::write(
            &grammar,
            concat!(
                "@entry: true\n",
                "start := expr -> $1 | \"#\" other -> $2\n",
                "@operator_levels: [\"left: bang\", \"left: power\", \"left: star slash\", \"left: plus minus\", \"right: conditional\", \"right: implies\"]\n",
                "expr := expr op expr -> {kind: \"binary\", op: $2, left: $1, right: $3}\n",
                "      | expr \"?\" expr \":\" expr -> {kind: \"conditional\", condition: $1, then_expr: $3, else_expr: $5}\n",
                "      | expr \"!\" -> {kind: \"bang\", body: $1}\n",
                "      | num -> $1\n",
                "op := \"**\" -> {kind: \"power\"} | \"*\" -> {kind: \"star\"} | \"/\" -> {kind: \"slash\"} | \"+\" -> {kind: \"plus\"} | \"->\" -> {kind: \"implies\"} | \"-\" -> {kind: \"minus\"}\n",
                "num := /[0-9]+/ -> $1\n",
                "@operator_levels: expr\n",
                "other := other op other -> {kind: \"binary\", op: $2, left: $1, right: $3} | num -> $1\n",
            ),
        )
        .expect("write grammar");
        // the tree as an s-expression, to read the grouping: `(op left right)`, `(? c t e)`, `(! e)`
        fn sexp(value: &serde_json::Value) -> String {
            let field = |name: &str| value.get(name).map(sexp).unwrap_or_else(|| format!("<no {name}>"));
            match value.get("kind").and_then(|kind| kind.as_str()) {
                Some("binary") => format!(
                    "({} {} {})",
                    value.get("op").and_then(|op| op.get("kind")).and_then(|kind| kind.as_str()).unwrap_or("<no op>"),
                    field("left"),
                    field("right")
                ),
                Some("conditional") => format!("(? {} {} {})", field("condition"), field("then_expr"), field("else_expr")),
                Some("bang") => format!("(! {})", field("body")),
                _ => match value.as_str() {
                    Some(text) => text.to_string(),
                    None => value.to_string(),
                },
            }
        }
        // the typed tree inside the node envelope `{content: {Json | Alternative: …}, rule_name, span}`
        fn typed_tree(mut node: &serde_json::Value) -> &serde_json::Value {
            loop {
                let content = &node["content"];
                if let Some(json) = content.get("Json") {
                    return json;
                }
                match content.get("Alternative") {
                    Some(inner) => node = inner,
                    None => return node,
                }
            }
        }
        let tree = |input: &str| -> String {
            let outcome = interpret_parse(&grammar, input, &InterpretOptions::default()).expect("interpret");
            assert!(outcome.accepted, "{input} must be accepted: {outcome:?}");
            sexp(typed_tree(outcome.ast_json.as_ref().expect("a tree")))
        };
        let cases = [
            ("1+2*3", "(plus 1 (star 2 3))"),
            ("1-2-3", "(minus (minus 1 2) 3)"),
            ("2**3**2", "(power (power 2 3) 2)"),
            ("1*2+3*4", "(plus (star 1 2) (star 3 4))"),
            ("1?2:3?4:5", "(? 1 2 (? 3 4 5))"),
            ("1->2?3:4", "(implies 1 (? 2 3 4))"),
            ("1?2:3->4", "(implies (? 1 2 3) 4)"),
            ("1->2->3", "(implies 1 (implies 2 3))"),
            ("2*3!", "(star 2 (! 3))"),
            ("7", "7"),
        ];
        // a second chain that names the first one's table, read from its own entry
        let other = tree("#1+2*3");
        assert_eq!(other, "(plus 1 (star 2 3))", "a rule that names another rule's levels groups by them");
        let mut wrong = Vec::new();
        for (input, expected) in cases {
            let got = tree(input);
            if got != expected {
                wrong.push(format!("{input}: {got}"));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    // ── Differential integration tests (the `.4` acceptance oracle) ──────────────────────────────────

    /// The interpreter is byte-identical to the REGISTERED `json` parser (`parse_sample_ast_json`) —
    /// verdict + typed AST — across accept and reject inputs. This exercises the full `.4` core surface:
    /// multi-branch `Or` (longest_match), single-branch rules, `Sequence`, regex tokens, `rule_reference`
    /// recursion, the object/array/spread return-annotation fold, and layout. Fast (no compile).
    #[cfg(all(feature = "generated_parsers", feature = "ebnf_dual_run", has_generated_json_parser))]
    #[test]
    fn interpreter_is_byte_identical_to_the_json_registry_parser() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let grammar = manifest_dir.join("../grammars/json.ebnf");
        assert!(grammar.is_file(), "json grammar must exist at {}", grammar.display());

        let accepts = [
            r#"{"a": 1, "b": [true, null, "x"]}"#,
            r#"[1, 2, 3]"#,
            r#""hello""#,
            r#"true"#,
            r#"{"nested": {"deep": [42]}}"#,
            r#"[]"#,
            r#"{}"#,
        ];
        for input in accepts {
            let outcome = interpret_parse(&grammar, input, &InterpretOptions::default())
                .expect("interpret_parse plumbing must succeed");
            assert!(outcome.accepted, "interpreter must accept {input:?}: {outcome:?}");
            assert_eq!(
                crate::parser_registry::parse_sample("json", input),
                Some(true),
                "registry must agree {input:?} is accepted"
            );
            let registry_ast = crate::parser_registry::parse_sample_ast_json("json", input)
                .expect("json registered")
                .expect("registry AST on accept");
            assert_eq!(
                outcome.ast_json.as_ref(),
                Some(&registry_ast),
                "interpreter typed AST must be byte-identical to the registry's for {input:?}"
            );
        }

        let rejects = [r#"{"a": }"#, r#"[1,,2]"#, r#"{"a" 1}"#, r#"nul"#];
        for input in rejects {
            let outcome = interpret_parse(&grammar, input, &InterpretOptions::default())
                .expect("interpret_parse plumbing must succeed");
            assert!(!outcome.accepted, "interpreter must reject {input:?}: {outcome:?}");
            assert_eq!(outcome.ast_json, None);
            assert_eq!(
                crate::parser_registry::parse_sample("json", input),
                Some(false),
                "registry must agree {input:?} is rejected"
            );
        }
    }

    /// The interpreter agrees with the compile-and-run harness (`compile_and_parse`, approach 2 — the
    /// by-construction oracle) on synthetic per-combinator grammars: the ordered-choice fixed-prefix
    /// shape (the A2.3 case), quantifiers, and lookahead. This is a mini-`PARSE-HARNESS.5`. Slow (the
    /// first probe compiles `pgen`); uses a shared workdir so that cost is paid once.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn interpreter_agrees_with_compile_and_run_on_synthetic_combinators() {
        use crate::parse_harness::{CompileAndParseOptions, compile_and_parse};

        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let ast_pipeline_bin = manifest_dir.join("target/debug/ast_pipeline");
        if !ast_pipeline_bin.is_file() {
            eprintln!(
                "skipping synthetic-combinator differential test: {} not built (needs `cargo build \
                 --features \"generated_parsers ebnf_dual_run\" --bin ast_pipeline`)",
                ast_pipeline_bin.display()
            );
            return;
        }

        let workdir = manifest_dir.join("target/parse_harness_it/interp");
        std::fs::create_dir_all(&workdir).expect("create shared workdir");
        let grammar_dir = workdir.join("grammars");
        std::fs::create_dir_all(&grammar_dir).expect("create grammar dir");

        // (grammar body, [(input, expected-accept-as-a-sanity-anchor)]). The real assertion is
        // interpreter == compile_and_parse, byte-for-byte; the anchors just prove the cases are live.
        let cases: &[(&str, &str, &[(&str, bool)])] = &[
            (
                "fixed_prefix",
                // The A2.3 fixed-terminal-prefix shape: longest_match must pick the LONGER alt on "ab".
                "@entry: true\nstart := \"a\" | \"a\" \"b\"\n",
                &[("ab", true), ("a", true), ("b", false), ("abc", false)],
            ),
            (
                "star_quant",
                "@entry: true\nstart := item*\nitem := \"x\"\n",
                &[("", true), ("x", true), ("xxx", true), ("xy", false)],
            ),
            (
                "plus_opt",
                "@entry: true\nstart := \"a\" item+ tail?\nitem := \"b\"\ntail := \"c\"\n",
                &[("ab", true), ("abbb", true), ("abbc", true), ("a", false)],
            ),
            (
                "neg_lookahead",
                "@entry: true\nstart := !\"x\" any\nany := \"y\" | \"z\"\n",
                &[("y", true), ("z", true), ("x", false)],
            ),
            (
                "pos_lookahead",
                // Positive lookahead `&`: the digit must be followed by `!`, then consumed by `rest`.
                "@entry: true\nstart := &digit rest\ndigit := \"1\" | \"2\"\nrest := digit \"!\"\n",
                &[("1!", true), ("2!", true), ("1", false), ("x!", false)],
            ),
            // NOTE: bounded `{N,M}` quantifiers are covered by the dedicated
            // `parse_harness_combinator_suite` cases (`quant_bounded_*`) rather than duplicated here.
            // They are first-class end-to-end since BOUNDED-QUANT.1 closed the codegen half-wire (the
            // canonical `parse_quantifier_bounds` now decodes the frontend's brace-stripped raw-AST
            // spelling, so the compile-and-run oracle builds them and the differential runs).
        ];

        let opts = CompileAndParseOptions {
            workdir: Some(workdir.clone()),
            keep_workdir: true,
            ..Default::default()
        };

        for (name, body, inputs) in cases {
            let grammar_path = grammar_dir.join(format!("{name}.ebnf"));
            std::fs::write(&grammar_path, body).expect("write synthetic grammar");
            for (input, expected_accept) in *inputs {
                let interp = interpret_parse(&grammar_path, input, &InterpretOptions::default())
                    .unwrap_or_else(|e| panic!("interpreter plumbing failed for {name}/{input:?}: {e}"));
                let oracle = compile_and_parse(&grammar_path, input, &opts)
                    .unwrap_or_else(|e| panic!("compile_and_parse oracle failed for {name}/{input:?}: {e}"));
                assert_eq!(
                    interp.accepted, oracle.accepted,
                    "verdict divergence {name}/{input:?}: interp={} oracle={}",
                    interp.accepted, oracle.accepted
                );
                assert_eq!(
                    interp.accepted, *expected_accept,
                    "sanity anchor wrong for {name}/{input:?} (interp={})",
                    interp.accepted
                );
                assert_eq!(
                    interp.furthest_position, oracle.furthest_position,
                    "furthest_position divergence {name}/{input:?}: interp={} oracle={}",
                    interp.furthest_position, oracle.furthest_position
                );
                assert_eq!(
                    interp.ast_json, oracle.ast_json,
                    "typed AST divergence {name}/{input:?}"
                );
            }
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177`: the readings of this module's depth tests run on a large stack, as the combinator
    /// suite's do: a test thread's default stack may end before 2000 nested rule entries do.
    fn eus177_on_a_large_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new()
            .stack_size(512 * 1024 * 1024)
            .spawn(f)
            .expect("spawn")
            .join()
            .expect("the reading ran to its end")
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177`: `levels` opening parentheses, an `x`, and as many closing ones.
    #[cfg(feature = "ebnf_dual_run")]
    fn eus177_nested(levels: usize) -> String {
        format!("{}x{}", "(".repeat(levels), ")".repeat(levels))
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177`: a grammar of this module's scratch directory, loaded as `interpret_parse` loads it.
    #[cfg(feature = "ebnf_dual_run")]
    fn eus177_load(file: &str, body: &str) -> (HashMap<String, ASTNode>, Vec<String>, Option<Annotations>, String) {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/eus177_depth");
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let grammar = dir.join(file);
        std::fs::write(&grammar, body).expect("write grammar");
        load_normalized_gen_ast_for_interpret(&grammar).expect("load")
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177` (GRAMORPH's `depth-result` report): a text nested past the ceiling is no verdict,
    /// neither an acceptance nor a rejection, and says where the ceiling was met. GRAMORPH's bounded pair keeps its
    /// verdicts. Each level of `nested` is one rule entry, so 1999 levels open 2000 entries and are read, and 2000
    /// levels meet the ceiling at their 2001st entry, at byte 2000.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn eus177_a_text_past_the_ceiling_has_no_verdict() {
        let readings = eus177_on_a_large_stack(|| {
            let (tree, order, annotations, name) =
                eus177_load("nested.ebnf", "@entry: true\nnested := \"(\" nested \")\" | \"x\"\n");
            let read = |input: String| interpret_parse_gen_ast(&name, None, &tree, &order, annotations.as_ref(), None, &input);
            [
                read("((x))".to_string()),
                read("((y))".to_string()),
                read(eus177_nested(INTERPRETER_DEPTH_LIMIT - 1)),
                read(eus177_nested(INTERPRETER_DEPTH_LIMIT)),
                read(eus177_nested(INTERPRETER_DEPTH_LIMIT + 200)),
            ]
            .map(|reading| reading.map(|outcome| outcome.accepted).map_err(|err| format!("{err:?}")))
        });
        let resource = format!(
            "{:?}",
            InterpretError::Resource { kind: ResourceKind::Depth, position: INTERPRETER_DEPTH_LIMIT, limit: INTERPRETER_DEPTH_LIMIT }
        );
        assert_eq!(
            readings,
            [Ok(true), Ok(false), Ok(true), Err(resource.clone()), Err(resource)],
            "((x)), ((y)), 1999, 2000 and 2200 levels"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177` (GRAMORPH's question): under ordered choice an alternative cut by the ceiling
    /// cannot be overtaken by a later one. Through 2026-12-21 the ceiling's refusal was an ordinary failure, so the
    /// regex alternative read the 2200 levels as `parens` where the unbounded reading is `nested`: an acceptance with
    /// another tree. Now the reading has no verdict; a shallow text keeps the first alternative's tree.
    /// `ENGINE-UNIVERSAL-SERVICES.187`: a caller on a small stack gets the interpreter's verdicts, not the end of its
    /// process. A test thread's default stack is 2 MiB, where the interpreter once read 113 levels of `nested` and the
    /// 114th ended the process: the reading now runs on a dedicated parse stack, and the outcome is freed here.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn eus187_a_caller_on_a_small_stack_gets_the_verdicts() {
        let readings = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(|| {
                let (tree, order, annotations, name) =
                    eus177_load("nested_small_stack.ebnf", "@entry: true\nnested := \"(\" nested \")\" | \"x\"\n");
                [1999, 2200]
                    .map(|levels| {
                        match interpret_parse_gen_ast(&name, None, &tree, &order, annotations.as_ref(), None, &eus177_nested(levels)) {
                            Ok(outcome) => Ok(outcome.accepted),
                            Err(InterpretError::Resource { position, limit, .. }) => Err((position, limit)),
                            Err(other) => panic!("{other}"),
                        }
                    })
            })
            .expect("spawn")
            .join()
            .expect("the readings ran to their end");
        assert_eq!(readings, [Ok(true), Err((2000, 2000))]);
    }

    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn eus177_an_ordered_choice_keeps_no_success_after_a_trip() {
        let (shallow, deep) = eus177_on_a_large_stack(|| {
            let (tree, order, annotations, name) = eus177_load(
                "ordered.ebnf",
                concat!(
                    "@entry: true\n",
                    "@branch_policy: ordered\n",
                    "start := nested | parens\n",
                    "nested := \"(\" nested \")\" | \"x\"\n",
                    "parens := /[()x]+/\n",
                ),
            );
            let read = |input: String| interpret_parse_gen_ast(&name, None, &tree, &order, annotations.as_ref(), None, &input);
            (read(eus177_nested(2)), read(eus177_nested(INTERPRETER_DEPTH_LIMIT + 200)))
        });
        let shallow = shallow.expect("a shallow text is read");
        assert!(shallow.accepted, "{shallow:?}");
        let tree = shallow.ast_json.as_ref().expect("an accepted reading has a tree").to_string();
        assert!(tree.contains("\"nested\"") && !tree.contains("\"parens\""), "the first alternative's tree: {tree}");
        match deep {
            Err(InterpretError::Resource { kind: ResourceKind::Depth, position, limit }) => {
                assert_eq!((position, limit), (INTERPRETER_DEPTH_LIMIT - 1, INTERPRETER_DEPTH_LIMIT), "start is the first entry");
            }
            other => panic!("no verdict expected, the regex alternative must not stand in: {other:?}"),
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177`: a cycle is refused where it closes, by the cycle check the generated parser makes
    /// (`RecursionGuard::check_cycle_id`), and costs no depth: no reading of a cyclic grammar ends in a resource stop.
    /// The trees are built by hand, so the left-recursion pass never rewrites them: `a := a "x" | "y"`, and the mutual
    /// `m := n "x" | "y"`, `n := m`. The entry of `a` at byte 0 blocks the entry it makes there, so only `"y"` is read.
    #[test]
    fn eus177_a_cycle_is_refused_where_it_closes() {
        fn literal(value: &str) -> ASTNode {
            ASTNode::Atom {
                value: ASTValue::Token(vec![
                    TokenValue::String("quoted_string".to_string()),
                    TokenValue::String(value.to_string()),
                ]),
            }
        }
        fn rule(name: &str) -> ASTNode {
            ASTNode::Atom {
                value: ASTValue::Token(vec![
                    TokenValue::String("rule_reference".to_string()),
                    TokenValue::String(name.to_string()),
                ]),
            }
        }
        let choice = |head: &str| ASTNode::Or {
            alternatives: vec![ASTNode::Sequence { elements: vec![rule(head), literal("x")] }, literal("y")],
        };
        let mut direct: HashMap<String, ASTNode> = HashMap::new();
        direct.insert("a".to_string(), choice("a"));
        let mut mutual: HashMap<String, ASTNode> = HashMap::new();
        mutual.insert("m".to_string(), choice("n"));
        mutual.insert("n".to_string(), rule("m"));
        let readings = eus177_on_a_large_stack(move || {
            let mut readings = Vec::new();
            for (tree, order) in [(&direct, vec!["a".to_string()]), (&mutual, vec!["m".to_string(), "n".to_string()])] {
                for input in ["y", "x", "yx", "yxx"] {
                    let reading =
                        interpret_parse_gen_ast("eus177_cycle", None, tree, &order, None, Some(order[0].as_str()), input);
                    readings.push(reading.map(|outcome| outcome.accepted).map_err(|err| format!("{err:?}")));
                }
            }
            readings
        });
        assert_eq!(
            readings,
            [Ok(true), Ok(false), Ok(false), Ok(false), Ok(true), Ok(false), Ok(false), Ok(false)],
            "a: y x yx yxx, then m: y x yx yxx"
        );
    }
}
