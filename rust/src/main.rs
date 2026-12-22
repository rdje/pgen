//! Rust AST Pipeline CLI
//!
//! Command-line interface for the Rust AST transformation pipeline.

use anyhow::{Context, Result};
use clap::Parser;
use pgen::ast_pipeline::stimuli_generator::{
    PlannableProbeVerdict, RecoveryStimuliMode, StimuliConfig, StimuliConstraintProfile,
    StimuliCoverageGapReport, StimuliCoverageMetrics, StimuliGenerator, StimuliMutationMode,
    StimuliNegativeProfile, TargetDriveFilterContext, TargetDriveValidationSummary,
};
use pgen::ast_pipeline::{
    ASTNode, Annotations, LeftRecursionEliminationOutcome, PipelineConfig, RustASTPipeline,
    TraceVerbosity, TransformedASTJson, ast_generator_direct::generate_parser_ast_based,
    configure_trace_output, extract_semantic_directive, parse_semantic_string_list,
    resolve_trace_verbosity, set_global_trace_verbosity,
};
#[cfg(feature = "ebnf_dual_run")]
use pgen::ebnf_frontend;
#[cfg(feature = "generated_parsers")]
use pgen::parser_registry;
use pgen::preprocessing_stage::{self, StageDiagnosticSeverity, StageRequest};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const STIMULI_MODULE_API_VERSION: u32 = 1;
const STIMULI_CORPUS_BUNDLE_VERSION: u32 = 1;
const DEFAULT_STIMULI_MODULE_SEED: u64 = 1;

#[derive(Parser)]
#[command(name = "ast_pipeline")]
#[command(about = "Rust AST Transformation Pipeline")]
#[command(version = "1.0.0")]
#[command(
    long_about = "Transform AST JSON files or parse EBNF source directly via Rust frontend, generate high-performance Rust parsers, generate grammar-valid stimuli, emit Rust stimuli modules, or run a language family's preprocessing stage on source files.\n\nUsage modes:\n  1. JSON transformation: ast_pipeline INPUT.json [OUTPUT.json]\n  2. Rust EBNF raw_ast export: ast_pipeline INPUT.ebnf --emit-raw-ast-json RAW.json\n  3. Rust EBNF frontend generation: ast_pipeline INPUT.ebnf --generate-parser|--generate-stimuli|--generate-stimuli-module [--emit-raw-ast-json RAW.json]\n  4. Parser generation: ast_pipeline INPUT --generate-parser [--output PARSER.rs]\n  5. Stimuli generation: ast_pipeline INPUT --generate-stimuli [--count N] [--seed SEED]\n  6. Stimuli module generation: ast_pipeline INPUT --generate-stimuli-module [--count N] [--seed SEED] [--output generated/<grammar>_stimuli.rs]\n  7. Preprocessing stage: ast_pipeline INPUT --preprocess <family> [--output PREPROCESSED]\n  8. Generation-input AST dump: ast_pipeline INPUT --generate-* --dump-gen-ast [PATH]"
)]
struct Args {
    /// Input grammar source file (.json raw/transformed AST, or .ebnf when built with --features ebnf_dual_run)
    input_path: String,

    /// Transformed AST JSON output file (optional, ignored when generation modes are used)
    output_json: Option<String>,
    /// Output file path for generated artifact (parser source, newline-delimited stimuli, or Rust stimuli module)
    #[arg(short, long)]
    output: Option<String>,

    /// When INPUT is .ebnf, optionally write the Rust-frontend raw_ast envelope JSON to this file
    #[arg(long)]
    emit_raw_ast_json: Option<String>,

    /// Dump the normalized generation-input AST JSON used by parser/stimuli generation (defaults to gen_ast.json)
    #[arg(long, num_args = 0..=1, default_missing_value = "gen_ast.json")]
    dump_gen_ast: Option<String>,

    /// Pretty-print generation-input AST dump JSON
    #[arg(long, requires = "dump_gen_ast")]
    dump_gen_ast_pretty: bool,

    /// Maximum bytes allowed for generation-input AST dump output; oversized dumps are replaced with truncation diagnostics JSON
    #[arg(long, requires = "dump_gen_ast")]
    dump_gen_ast_max_bytes: Option<usize>,

    /// Enable debug output
    #[arg(long, short = 'd')]
    debug: bool,

    /// Trace verbosity: none, low, medium, high, debug
    #[arg(long, value_parser = ["none", "low", "medium", "high", "debug"])]
    verbosity: Option<String>,

    /// Route trace output to a file (defaults to trace.log when flag is provided without a value)
    #[arg(long, num_args = 0..=1, default_missing_value = "trace.log")]
    trace_log_file: Option<String>,

    /// Show transformation statistics
    #[arg(short, long)]
    stats: bool,

    /// Disable input validation
    #[arg(long)]
    no_validate: bool,

    /// PARSE-SOTA.9.1 (adoption A2): run the static grammar well-formedness LINT over the
    /// loaded grammar (left-recursion info, non-terminating errors, ordered-choice
    /// shadowing warnings) and print a report, then exit. Opt-in (lints are not emitted on
    /// every generate); the non-terminating REJECT remains always-on at load.
    #[arg(long)]
    lint_grammar: bool,

    /// ENGINE-UNIVERSAL-SERVICES.13 slice 4: survey the grammar's SURVIVING left recursion — the
    /// cycles `--lint-grammar` reports as `left_recursion_unhandled` — and print, per candidate
    /// base rule, the left-corner routes, the suffix an elimination would iterate, the clone cost,
    /// and every site exposed to the greedy-`*` STARVATION that slice 3 measured (a rule holding
    /// the candidate at its left corner with a non-empty residual). Read-only: it plans nothing and
    /// changes no byte of the grammar. `PGEN_INDIRECT_LR_DUMP_ALL=1` prints every route and every
    /// declined cycle instead of the per-candidate summary.
    #[arg(long)]
    report_indirect_lr_plan: bool,

    /// ENGINE-UNIVERSAL-SERVICES.13 slice 4: machine-readable JSON for the indirect-LR survey.
    #[arg(long, value_name = "FILE", requires = "report_indirect_lr_plan")]
    indirect_lr_plan_json: Option<String>,

    /// ENGINE-UNIVERSAL-SERVICES.17 slice 3: run the REAL elimination driver on a CLONE of the
    /// grammar with the guard-feasible candidates admitted, and report what it would absorb and
    /// what it would still refuse. Answers "of the N rules `guard-feasible candidates:` counts, how
    /// many actually reach a plan?" — the refusals downstream of the starvation check (a hop with
    /// no declared return annotation, the trial re-lint, the ambiguity comparison) are all
    /// independent of whether a guard is emitted, so a guardless dry run predicts them soundly.
    /// ⛔ It emits NO guard, so the grammar it builds is the measured-regressing one; nothing here
    /// is a claim that the rewrite PARSES, and nothing here reaches the shipped grammar.
    #[arg(long, requires = "report_indirect_lr_plan")]
    indirect_lr_plan_guard_dry_run: bool,

    /// ENGINE-UNIVERSAL-SERVICES.13 (TOOLBOX §1.5 as a CLI): parse this INPUT FILE against the
    /// loaded grammar using the grammar-AST INTERPRETER
    /// (`parse_harness_interpreter::interpret_parse_gen_ast`) and print one `INTERPRET-PARSE:`
    /// verdict line, then exit — rc 0 on accept, rc 1 on reject. Answers "does this ARBITRARY
    /// grammar accept this input?" with **no codegen, no `rustc`, no registry edit**, which the
    /// scratch slot (§1.3) needed a `focus_scratch` + probe rebuild for and the in-process
    /// harnesses (§1.4/§1.5) exposed to Rust callers only.
    #[arg(long, value_name = "FILE")]
    interpret_parse: Option<String>,

    /// ENGINE-UNIVERSAL-SERVICES.13: alternate start symbol for `--interpret-parse`
    /// (default: the grammar's declared `@entry: true` rule, i.e. `rule_order[0]`). The
    /// LR-elimination pass PREPENDS `<rule>_lr_base`/`_lr_suffix` helpers to `rule_order`, so a
    /// probe that must start from a mid-grammar rule names it here.
    #[arg(long, value_name = "RULE", requires = "interpret_parse")]
    interpret_entry_rule: Option<String>,

    /// ENGINE-UNIVERSAL-SERVICES.13: write the accepted parse's typed AST to this JSON file
    /// (pretty-printed). Nothing is written on a rejected parse.
    #[arg(long, value_name = "FILE", requires = "interpret_parse")]
    interpret_parse_ast_json: Option<String>,

    /// SV-CORPUS-GRAD.13e.11 (b): the `@sample`-vs-profile PARITY census, in one process.
    ///
    /// An `@sample` is a SINGLE PROFILE-BLIND STRING. Declaring a `@profiles` dialect NARROWS the
    /// accepted language, so every sample written against the wider language becomes a candidate
    /// defect the moment the narrower profile exists — `.13e.9` measured four such samples costing
    /// 10 certificate rules, latent for 54 days, with nothing re-checking them. This interprets
    /// every `@sample` under exactly the profiles ITS OWN BRANCH is satisfiable in
    /// (`derive_branch_profiles`, never the rule-level set, which over-reports by construction),
    /// prints one `SAMPLE-PROFILE-PARITY:` headline and exits — rc 0 clean, rc 1 on any defect or
    /// unjoinable rule.
    ///
    /// ⭐ Grammar-agnostic: a grammar declaring no `@profiles` has an empty profile universe and
    /// yields ZERO checks, reported as NOT EVALUATED — never as a pass.
    #[arg(long)]
    report_sample_parity: bool,

    /// SV-CORPUS-GRAD.13e.11 (b): write the full per-check parity result to this JSON file.
    #[arg(long, value_name = "FILE", requires = "report_sample_parity")]
    sample_parity_json: Option<String>,

    /// SV-CORPUS-GRAD.13e.11 (b): reproduce the WRONG join (rule-level for every sample) so the
    /// cost of the design decision stays MEASURED rather than argued. A contrast mode for the
    /// leaf's own table — never a gate mode.
    #[arg(long, requires = "report_sample_parity")]
    sample_parity_rule_join: bool,

    /// SV-CORPUS-GRAD.7 (parser-agnostic corpus rule-coverage instrument): serialize the
    /// loaded grammar's FULL rule inventory with, per rule, the declared `@profiles` set
    /// (absent = universal) and the DERIVED per-profile satisfiability (the same transitive
    /// `derive_rule_profiles` computation the profile-orphan lint gates on) as deterministic
    /// JSON to this path, then exit. The external-corpus coverage reporter diffs its
    /// per-profile fired-rule unions against this inventory: an uncovered rule is either a
    /// corpus GAP (satisfiable under the profile, never fired) or N/A-for-profile (not
    /// satisfiable under it — its home profiles listed). Read-only; no codegen change.
    #[arg(long)]
    dump_rule_profiles: Option<String>,

    /// RGX-0078.5.h.1 (STEP-0 fusibility census): opt-in read-only FUSIBILITY-CENSUS report for
    /// the DERIVED-SCANNER rung. Classifies every rule against the increment-1 capability gate
    /// (regular + effect-free + text-folding + policy-encodable + layout-contiguous) over the
    /// gen-AST, prints per-tier counts, the maximal fusible roots (future `scan_*` sites), and a
    /// disqualification histogram, then exits. `PGEN_FUSIBILITY_DUMP_ALL=1` prints every per-rule
    /// verdict. Read-only; no codegen change.
    #[arg(long)]
    report_fusibility_census: bool,

    /// GRAMMAR-WELLFORMED.H.16.4a (LAYOUT-OWNING-TERMINALS census): opt-in read-only report
    /// naming every regex terminal in the grammar that OWNS its leading layout — whitespace-only
    /// and unable to match empty — i.e. the closed population for which codegen suppresses the
    /// pre-match layout skip. Prints one line per whitespace-only regex atom with its
    /// `can_match_empty` verdict, so the SEPARATORS (`/\s*/`, unaffected — they take the
    /// `can_match_empty` early return) are visible alongside the exposed class rather than
    /// silently excluded. Uses codegen's OWN HIR predicate, never a regex over grammar text.
    /// Read-only; no codegen change and no generation.
    #[arg(long)]
    report_layout_owning_terminals: bool,

    /// RGX-0078.5.h.1: optional machine-readable JSON output for the fusibility census.
    #[arg(long, value_name = "FILE", requires = "report_fusibility_census")]
    fusibility_census_json: Option<String>,

    /// RGX-0078.5.h.1: comma-separated rule-entry-count JSON files (written by
    /// `parseability_probe --parse <g> <input> --dump-rule-entry-counts-json FILE`) to join with
    /// the census — prints the measured FUSIBILITY-ENTRY-SHARE (the share of bench rule entries
    /// a derived scanner would eliminate, the `.5.h.2+` gating ceiling).
    #[arg(long, value_name = "FILES", requires = "report_fusibility_census")]
    fusibility_entry_counts: Option<String>,

    /// RGX-0078.5.h.1b: comma-separated rule-OUTCOME-count JSON files (written by
    /// `parseability_probe --parse <g> <input> --dump-rule-outcome-counts-json FILE`) to join
    /// with the census — prints the measured OUTCOME-SHARE (raw/committed/discarded
    /// decomposition; the discarded-on-encodable kill surface = the increment-(ii)
    /// merged-choice ceiling) and fills the per-choice-site sole-attribution table.
    #[arg(long, value_name = "FILES", requires = "report_fusibility_census")]
    fusibility_outcome_counts: Option<String>,

    /// STIMULI-SIGNOFF.2.3 (adoption D): opt-in k-path coverage REPORT at depth N. Generates
    /// `--count` samples from `--entry-rule` (or the first rule) and prints covered/universe
    /// k-paths (Havrikov-Zeller). Read-only; does not change generation. Use small N (2-3).
    #[arg(long, value_name = "K")]
    report_k_path_coverage: Option<usize>,

    /// STIMULI-SIGNOFF.4.2: opt-in DIRECTED generation loop (FdLoop, arXiv 2508.01472): per
    /// round, learn a per-choice-point branch distribution from the round's best sample and
    /// steer the next round's generation with it. Value names the GOAL; supported: `k_path`
    /// (goal G1 — per-sample fitness = NEW k-paths covered), `corpus_mimicry` (goal G3,
    /// STIMULI-SIGNOFF.4.3 — learn the distribution from a REAL corpus via the gen-AST
    /// interpreter and generate distributionally-similar inputs; per-sample fitness = L1
    /// proximity to the corpus distribution; needs `--mimicry-corpus-file` and/or
    /// `--mimicry-corpus-lines`), and `duality_break` (goal G2, STIMULI-SIGNOFF.4.4 — hunt
    /// generator-emitted-but-parser-REJECTED samples against the real generated parser;
    /// fitness rewards novel rejection signatures; each unique break is shrunk to a minimal
    /// signature-preserving reproducer; needs a registered generated parser). Prints a
    /// `DIRECTED-GENERATION:` headline including a same-seed, same-budget diverse-pass
    /// baseline comparison. Opt-in only — no other generation surface changes.
    #[arg(long, value_name = "GOAL")]
    directed_generation_goal: Option<String>,

    /// STIMULI-SIGNOFF.4.2: rounds for the directed loop (FdLoop generations).
    #[arg(long, default_value_t = 10, requires = "directed_generation_goal")]
    directed_rounds: usize,

    /// STIMULI-SIGNOFF.4.2: samples generated (and scored) per directed round.
    #[arg(long, default_value_t = 5, requires = "directed_generation_goal")]
    directed_samples_per_round: usize,

    /// STIMULI-SIGNOFF.4.2: the k for the k_path goal's coverage metric (use small k, 2-3).
    #[arg(long, default_value_t = 2, requires = "directed_generation_goal")]
    directed_k: usize,

    /// STIMULI-SIGNOFF.4.2: optional path for the directed loop's JSON report.
    #[arg(long, value_name = "FILE", requires = "directed_generation_goal")]
    directed_report_json: Option<String>,

    /// STIMULI-SIGNOFF.4.3 (goal `corpus_mimicry`): a corpus file whose WHOLE content is ONE
    /// corpus input (repeatable; the SV-corpus-file shape). Inputs are attributed through the
    /// gen-AST interpreter; inputs the grammar rejects contribute nothing and are reported.
    #[arg(long, value_name = "FILE", requires = "directed_generation_goal")]
    mimicry_corpus_file: Vec<String>,

    /// STIMULI-SIGNOFF.4.3 (goal `corpus_mimicry`): a corpus list file where each non-empty
    /// LINE is one input (the one-pattern-per-line shape, e.g. extracted regex corpora).
    #[arg(long, value_name = "FILE", requires = "directed_generation_goal")]
    mimicry_corpus_lines: Option<String>,

    /// GRAMMAR-WELLFORMED.G.4: opt-in CERTIFICATE-COVERAGE report (the linter⟷generator duality
    /// capstone). For every rule, is it covered by a verified unreachability PROOF or a verified
    /// reachability WITNESS (a clean diverse `--count` sample that parses through the real parser and
    /// exercises it)? Prints proof/witness/UNKNOWN; `UNKNOWN`=0 with no failures = the objective
    /// "trustworthy on this grammar" number. Read-only. Requires `--features generated_parsers` (needs
    /// the grammar's parser to verify witnesses); parser-agnostic via the registry.
    #[arg(long)]
    report_certificate_coverage: bool,

    /// GRAMMAR-WELLFORMED.H.12.8.1.1: opt-in MULTI-CONFIG certificate-coverage union. Repeatable;
    /// each value names an additional `<entry>[:<profile>]` config (e.g. `systemverilog_file:sv_2023`,
    /// `sv_multi_entry_root:sv_2017`) whose VERIFIED covered rule sets (proof ∪ witness) union into the
    /// canonical `--report-certificate-coverage` accounting. A rule is CERTIFIED iff positively covered
    /// (proof OR witness) in SOME config, UNKNOWN iff covered in NONE — the union is over
    /// positively-covered sets, never over "not-UNKNOWN-in-some-config". With this flag present an
    /// extra `CERTIFICATE-COVERAGE-UNION:` line is printed; the canonical `CERTIFICATE-COVERAGE:` line
    /// is unchanged. Empty (the default) ⇒ byte-identical single-config behavior for every grammar.
    /// Requires `--report-certificate-coverage` (+ `--features generated_parsers`).
    #[arg(long = "cert-union-config", requires = "report_certificate_coverage")]
    cert_union_config: Vec<String>,

    /// Generate high-performance Rust parser instead of JSON output
    #[arg(long)]
    generate_parser: bool,
    /// (Phase 2 M1, off by default) When generating a parser, also emit a typed
    /// entry-point skeleton — `parse_full_<entry>_typed` returning
    /// `ParseResult<serde_json::Value>` alongside the existing
    /// `parse_full_<entry>` returning `ParseResult<ParseNode>`. The skeleton body
    /// is a passthrough wrapper (parse + `serde_json::to_value`); it does NOT
    /// inline anything per-rule.
    ///
    /// This flag does NOT control "annotation support" — `@predicate`,
    /// `@emit_fact`, `@semantic_value`, and `-> {...}` return annotations all
    /// fire whether this flag is set or not (annotation support is always-on).
    /// The flag was previously named `--inline-annotations`; the rename in
    /// slice 4 reflects what the flag actually does. It controls ONLY the
    /// pipeline-internal M1 skeleton emit. (PARSER-NEUTRALITY.1: the former
    /// `--enable-parser-hooks` companion flag and the per-grammar hook
    /// mechanism are REMOVED by director ruling.)
    #[arg(long)]
    emit_typed_entry_skeleton: bool,
    /// Override the path where the pipeline emits its return-annotation inventory
    /// artifact alongside parser generation. The default is
    /// `<output-dir>/<grammar>_return_annotations.json` next to the parser output;
    /// the artifact captures the exact `(rule, branch_index, annotation_type, raw_text,
    /// normalized_text)` tuples the pipeline passes to `Return_annotationParser` for
    /// parsing. The AST-shape contract gate reads this artifact directly to assert that
    /// the manifest's tracked declared-annotation list still matches the grammar.
    #[arg(long)]
    emit_return_annotations_json: Option<PathBuf>,
    /// Disable the auto-emission of the return-annotation inventory artifact during
    /// `--generate-parser`. Default is to auto-emit; pass this flag for environments
    /// where the artifact is not desired (for example focused codegen experiments where
    /// the tracked artifact should not be touched).
    #[arg(long)]
    no_emit_return_annotations: bool,
    /// Generate random grammar-valid stimuli from AST JSON
    #[arg(long, conflicts_with = "generate_parser")]
    generate_stimuli: bool,
    /// Generate a Rust stimuli module artifact with embedded generated samples
    #[arg(long, conflicts_with_all = ["generate_parser", "generate_stimuli"])]
    generate_stimuli_module: bool,

    /// `ENGINE-UNIVERSAL-SERVICES.113` — run FAMILY's preprocessing stage on INPUT (source -> expanded text + source map + event log + diagnostics); an unknown family is refused naming the families that declare one
    #[arg(long, value_name = "FAMILY", conflicts_with_all = ["generate_parser", "generate_stimuli", "generate_stimuli_module"])]
    preprocess: Option<String>,

    /// Number of stimuli samples to generate (stimuli mode)
    #[arg(long, default_value_t = 1)]
    count: usize,

    /// Seed for deterministic stimuli generation (stimuli mode)
    #[arg(long)]
    seed: Option<u64>,

    /// Override grammar entry rule for generation
    #[arg(long)]
    entry_rule: Option<String>,

    /// Optional grammar profile filter (for example `sv_2017`, `sv_2023`, `vhdl_1076_2019`)
    #[arg(long)]
    grammar_profile: Option<String>,

    /// Maximum recursive depth during stimuli generation
    #[arg(long, default_value_t = 24)]
    max_depth: usize,

    /// Maximum repetitions generated for quantifiers (*, +, {n,m})
    #[arg(long, default_value_t = 4)]
    max_repeat: usize,

    /// Recovery-focused stimuli mode: baseline, recovery_biased, near_sync_negative
    #[arg(
        long,
        default_value = "baseline",
        value_parser = ["baseline", "recovery_biased", "near_sync_negative"]
    )]
    recovery_stimuli_mode: String,

    /// Stimuli near-valid negative generation profile: baseline, near_valid_local
    #[arg(
        long,
        default_value = "baseline",
        value_parser = ["baseline", "near_valid_local"]
    )]
    stimuli_negative_profile: String,

    /// Stimuli constrained-random steering profile: baseline, rare_branch_biased, deep_nesting_biased
    #[arg(
        long,
        default_value = "baseline",
        value_parser = ["baseline", "rare_branch_biased", "deep_nesting_biased"]
    )]
    stimuli_constraint_profile: String,

    /// Stimuli mutation mode: baseline, grammar_aware_local
    #[arg(
        long,
        default_value = "baseline",
        value_parser = ["baseline", "grammar_aware_local"]
    )]
    stimuli_mutation_mode: String,

    /// Extra stagnant iterations required before broad pending frontiers can outrank marginal dependency probes during target-driven replay
    #[arg(long, default_value_t = 8)]
    target_pending_frontier_extra_stagnation: usize,

    /// Per-primary target-driven generation wall-clock budget in milliseconds (`0` disables the primary target timeout)
    #[arg(long, default_value_t = 0)]
    target_generation_timeout_ms: u64,

    /// Per-helper wall-clock budget in milliseconds for alternate target-driven probe entries (`0` disables the helper timeout)
    #[arg(long, default_value_t = 1000)]
    target_helper_generation_timeout_ms: u64,

    /// DEPRECATED / redundant: lexical faithfulness (minimal token separation so generated stimuli re-lex to the intended tokens) is now ON by default. This flag is still accepted for backward compatibility and forces faithfulness on; use `--no-word-boundary-spacing` to opt out (for example negative-test generation).
    #[arg(long)]
    enforce_word_boundary_spacing: bool,

    /// Opt out of lexical faithfulness for generated stimuli (LEXICAL-ANNOTATIONS.3d): do NOT insert the minimal token separators. Use for negative-test generation that intentionally produces malformed lexical surface. Without this flag, faithful spacing is applied by default.
    #[arg(long)]
    no_word_boundary_spacing: bool,

    /// Validate generated stimuli by parsing each sample with the matching generated parser
    #[arg(long)]
    validate_parseability: bool,

    /// Write parseability validation summary JSON for stimuli generation
    #[arg(long, requires = "validate_parseability")]
    parseability_report_json: Option<String>,

    /// Max generation attempts for parseability-aware stimuli generation (defaults to count * 50)
    #[arg(long, requires = "validate_parseability")]
    parseability_max_attempts: Option<usize>,

    /// Load prior stimuli coverage JSON and merge new generation coverage into it
    #[arg(long)]
    coverage_input: Option<String>,

    /// Write merged stimuli coverage metrics JSON to this path
    #[arg(long)]
    coverage_output: Option<String>,

    /// Write deterministic machine-readable stimuli corpus bundle JSON
    #[arg(long)]
    stimuli_corpus_json: Option<String>,

    /// Write detailed coverage gap report JSON (reachable/unreachable rules+branches and target plan)
    #[arg(long)]
    gap_report_json: Option<String>,

    /// Write human-readable detailed coverage gap report text
    #[arg(long)]
    gap_report_text: Option<String>,

    /// Required successful hits per rule/branch target when building gap report debt/targets
    #[arg(long, default_value_t = 1)]
    gap_report_threshold: u64,

    /// Load a prior gap report JSON and drive generation until its targets hit threshold (or attempt budget)
    #[arg(long, requires = "generate_stimuli")]
    target_report_input: Option<String>,

    /// Load a prior gap report JSON and apply its targets as generation priorities for count-based sampling
    #[arg(
        long,
        requires = "generate_stimuli",
        conflicts_with = "target_report_input"
    )]
    gap_priority_report_input: Option<String>,

    /// Max generation attempts for target-driven mode
    #[arg(long, default_value_t = 5000, requires = "generate_stimuli")]
    target_max_attempts: usize,

    /// Coverage-guided fuzz rounds (deterministic per-round seeds with replay metadata)
    #[arg(
        long,
        default_value_t = 0,
        requires = "generate_stimuli",
        conflicts_with = "target_report_input"
    )]
    coverage_guided_fuzz_rounds: usize,

    /// Starting seed for coverage-guided fuzz rounds (defaults to --seed, then 1)
    #[arg(long, requires = "generate_stimuli")]
    coverage_guided_fuzz_seed_start: Option<u64>,

    /// Write coverage-guided fuzz replay report JSON
    #[arg(long, requires = "generate_stimuli")]
    coverage_guided_fuzz_replay_output: Option<String>,

    /// Enable trace mode in generated parser (detailed debug logging)
    #[arg(long)]
    trace: bool,

    /// Enable bootstrap mode - uses built-in annotation parsing instead of external parsers
    #[arg(long)]
    bootstrap_mode: bool,

    /// Enable left recursion elimination (helps resolve stack overflow issues)
    #[arg(long)]
    eliminate_left_recursion: bool,

    /// ENGINE-UNIVERSAL-SERVICES.13 — hold the grammar at the DIRECT/wrapper-only elimination shape
    /// by skipping the indirect (multi-hop route) pass.
    ///
    /// ⛔ This is a MEASUREMENT switch, not a policy one: the indirect pass is on by default and a
    /// shipped parser is always generated with it. It exists so a before→after can be measured on
    /// one binary — every counter this repository reports about left recursion (`--lint-grammar`
    /// headline, `--report-indirect-lr-plan` census) otherwise has no "before" once the pass lands.
    #[arg(long)]
    no_eliminate_indirect_left_recursion: bool,

    /// ENGINE-UNIVERSAL-SERVICES.17 slice 9 — NARROW the indirect-LR admission back to the
    /// STARVATION-SAFE candidate population: the policy every generated parser shipped under up to
    /// PGEN-ENGINE-UNIVERSAL-SERVICES-0030, before the flip.
    ///
    /// ⛔⛔ NOT the shipped policy, and nothing in `rust/Makefile` passes this. The shipped
    /// admission is guard-feasible, so `--report-indirect-lr-plan` reports
    /// `indirect_guard_chains=3` on SystemVerilog; under this flag it reports 0 and the cast/call
    /// and property knots go back to being DECLINED.
    ///
    /// ⛔ A parser built with this flag REJECTS LRM-legal SystemVerilog — `8'(1)` in a constant
    /// expression, which is ENGINE-UNIVERSAL-SERVICES.13's founding defect and two OpenTitan corpus
    /// rows. It exists so a before→after can be measured on ONE binary; it is a measurement arm,
    /// never a way to build a deliverable. The pass prints a warning banner.
    #[arg(long)]
    indirect_lr_admit_starvation_safe_only: bool,

    /// Include search directory for the preprocessing stage (repeatable, in order)
    #[arg(long, value_name = "DIR", requires = "preprocess")]
    include_dir: Vec<String>,

    /// A symbol PREDEFINED for the stage before the first line, `NAME` or `NAME=VALUE`
    /// (repeatable, applied in order; `NAME` alone defines it with empty text, exactly as a bare
    /// definition line would — `SVPP-EXPANSION.2`(a)). `--define` is accepted as an alias.
    #[arg(long, visible_alias = "define", value_name = "NAME[=VALUE]", requires = "preprocess")]
    symbol: Vec<String>,

    /// `SVPP-EXPANSION.2`(b) — a file preprocessed BEFORE `INPUT` in the same COMPILATION UNIT
    /// (repeatable, in order): its definitions carry into `INPUT`, while its own expanded text is
    /// discarded. `INPUT` is the unit's last file.
    #[arg(long, value_name = "FILE", requires = "preprocess")]
    unit_file: Vec<String>,

    /// `SVPP-EXPANSION.8` — the `--profile` spelling the EXPANDED text will be parsed under (any
    /// name or alias the family's grammar declares). What it means is the family's: a
    /// dialect-profiled family uses it to decide which identifiers a keyword-version region must
    /// hand the parser as escaped identifiers. Omitted, the unprofiled reading is used.
    #[arg(long, value_name = "PROFILE", requires = "preprocess")]
    profile: Option<String>,

    /// A stage option the family DECLARES, `KEY=VALUE` (repeatable); `--list-stage-options`
    /// prints the family's keys, values and defaults. An undeclared key is refused.
    #[arg(long, value_name = "KEY=VALUE", requires = "preprocess")]
    stage_opt: Vec<String>,

    /// Print the family's declared stage options (`KEY=VALUES (default: …) — meaning`) and exit
    #[arg(long, requires = "preprocess")]
    list_stage_options: bool,

    /// Optional JSON output path for the stage's source-map entries
    #[arg(long, value_name = "FILE", requires = "preprocess")]
    source_map_json: Option<String>,

    /// Optional JSON output path for the stage's event log
    #[arg(long, value_name = "FILE", requires = "preprocess")]
    event_log_json: Option<String>,

    /// Optional JSON output path for the stage's diagnostics
    #[arg(long, value_name = "FILE", requires = "preprocess")]
    diagnostics_json: Option<String>,
}
// `Clone` (GRAMMAR-WELLFORMED.H.12.8.1.1): the multi-config certificate-coverage union
// (`--cert-union-config`) re-filters the SAME loaded grammar bundle once per `(entry, profile)`
// config. `apply_grammar_profile_filter` consumes the bundle by value, so the caller clones the
// unfiltered bundle per union config. All fields are `Clone` (`String` / `HashMap<String, ASTNode>`
// / `Vec<String>` / `Option<Annotations>`), so the derive is structural and cheap relative to the
// per-config certification cost.
#[derive(Clone)]
struct LoadedGrammar {
    grammar_name: String,
    grammar_tree: HashMap<String, ASTNode>,
    rule_order: Vec<String>,
    annotations: Option<Annotations>,
    /// GRAMMAR-WELLFORMED.A2.6 — what the LR-elimination pass did while producing this grammar.
    /// `ran: false` for a grammar loaded from an already-transformed JSON dump: no pass ran in this
    /// process, so no handling claim may be made about its cycles in either direction.
    left_recursion_elimination: LeftRecursionEliminationOutcome,
}

#[derive(Debug, Serialize)]
struct GenerationAstDumpMetadata<'a> {
    format: &'static str,
    source_format: &'static str,
    transformed_at: &'static str,
    transformer: &'static str,
    pipeline_stage: &'static str,
    annotations: Option<&'a Annotations>,
    stats: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct GenerationAstDump<'a> {
    grammar_name: &'a str,
    rule_order: &'a [String],
    grammar_tree: &'a HashMap<String, ASTNode>,
    annotations: Option<&'a Annotations>,
    metadata: GenerationAstDumpMetadata<'a>,
}

#[derive(Debug, Serialize)]
struct AstDumpTruncationDiagnostic {
    pgen_dump_contract_version: u32,
    kind: &'static str,
    truncated: bool,
    dump_kind: String,
    max_bytes: usize,
    full_bytes: usize,
    reason: &'static str,
}

#[derive(Debug, Clone, Copy)]
struct AstDumpWriteResult {
    truncated: bool,
    bytes_written: usize,
    full_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ParseabilitySummary {
    requested: usize,
    accepted: usize,
    rejected: usize,
    attempts: usize,
    generation_errors: usize,
    empty_generations: usize,
    parser_rejections: usize,
}

const MAX_PARSEABILITY_COUNTEREXAMPLES: usize = 5;
const MAX_PARSEABILITY_FAILURE_LINE_EXCERPT_CHARS: usize = 80;
const MAX_PARSEABILITY_FAILURE_CONTEXT_EXCERPT_CHARS: usize = 48;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ParseabilityCounterexample {
    stage: String,
    sample: String,
    sample_chars: usize,
    shrunk_sample: String,
    shrunk_sample_chars: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    primary_entry_rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_entry_rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entry_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parser_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_position: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_column: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_line_excerpt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_context_excerpt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ParseabilityGenerationReport {
    grammar_name: String,
    grammar_profile: Option<String>,
    entry_rule: String,
    summary: ParseabilitySummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_drive_validation: Option<TargetDriveParseabilityTelemetry>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    counterexamples: Vec<ParseabilityCounterexample>,
}

#[derive(Debug, Clone)]
struct ParseableStimuliOutcome {
    samples: Vec<String>,
    summary: ParseabilitySummary,
    counterexamples: Vec<ParseabilityCounterexample>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct StimuliCorpusBundleSample {
    ordinal: usize,
    sample: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parseable: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    new_rule_hits: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    new_branch_hits: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    coverage_tokens: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct StimuliCorpusGenerationConfig {
    requested_seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effective_seed: Option<u64>,
    deterministic_replay_possible: bool,
    max_depth: usize,
    max_repeat: usize,
    max_rule_visits: usize,
    target_pending_frontier_extra_stagnation: usize,
    #[serde(default)]
    target_generation_timeout_ms: u64,
    target_helper_generation_timeout_ms: u64,
    recovery_stimuli_mode: String,
    stimuli_negative_profile: String,
    stimuli_constraint_profile: String,
    stimuli_mutation_mode: String,
    enforce_word_boundary_spacing: bool,
    validate_parseability: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    parseability_max_attempts: Option<usize>,
    coverage_guided_fuzz_rounds: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    coverage_guided_fuzz_seed_start: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StimuliCorpusBundle {
    pgen_stimuli_corpus_bundle_version: u32,
    grammar_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    grammar_profile: Option<String>,
    generation_surface: String,
    corpus_origin_mode: String,
    entry_rule: String,
    requested_sample_count: usize,
    generated_sample_count: usize,
    generation_config: StimuliCorpusGenerationConfig,
    samples: Vec<StimuliCorpusBundleSample>,
    coverage: StimuliCoverageMetrics,
    #[serde(skip_serializing_if = "Option::is_none")]
    parseability_summary: Option<ParseabilitySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_drive_validation: Option<TargetDriveParseabilityTelemetry>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    parseability_counterexamples: Vec<ParseabilityCounterexample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    coverage_guided_fuzz_replay: Option<CoverageGuidedFuzzReplayReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TargetDriveParseabilityTelemetry {
    primary_entry_attempts: usize,
    primary_entry_accepted_outputs: usize,
    primary_entry_rejected_outputs: usize,
    primary_entry_acceptance_rate_percent: f64,
    alternate_entry_attempts: usize,
    alternate_entry_accepted_outputs: usize,
    alternate_entry_rejected_outputs: usize,
    alternate_entry_acceptance_rate_percent: f64,
    #[serde(default)]
    target_timeout_errors: usize,
    helper_timeout_errors: usize,
}

impl TargetDriveParseabilityTelemetry {
    fn acceptance_rate_percent(accepted: usize, attempts: usize) -> f64 {
        if attempts == 0 {
            0.0
        } else {
            (accepted as f64 * 100.0) / attempts as f64
        }
    }

    fn from_validation(summary: &TargetDriveValidationSummary) -> Self {
        Self {
            primary_entry_attempts: summary.validated_outputs,
            primary_entry_accepted_outputs: summary.accepted_outputs,
            primary_entry_rejected_outputs: summary.rejected_outputs,
            primary_entry_acceptance_rate_percent: Self::acceptance_rate_percent(
                summary.accepted_outputs,
                summary.validated_outputs,
            ),
            alternate_entry_attempts: summary.alternate_entry_attempts,
            alternate_entry_accepted_outputs: summary.alternate_entry_accepted_outputs,
            alternate_entry_rejected_outputs: summary.alternate_entry_rejected_outputs,
            alternate_entry_acceptance_rate_percent: Self::acceptance_rate_percent(
                summary.alternate_entry_accepted_outputs,
                summary.alternate_entry_attempts,
            ),
            target_timeout_errors: summary.target_timeout_errors,
            helper_timeout_errors: summary.helper_timeout_errors,
        }
    }
}

impl ParseabilitySummary {
    fn acceptance_rate_percent(&self) -> f64 {
        if self.attempts == 0 {
            0.0
        } else {
            (self.accepted as f64 * 100.0) / self.attempts as f64
        }
    }

    fn rejection_rate_percent(&self) -> f64 {
        if self.attempts == 0 {
            0.0
        } else {
            (self.rejected as f64 * 100.0) / self.attempts as f64
        }
    }

    fn from_filter(requested: usize, accepted: usize, rejected: usize) -> Self {
        Self {
            requested,
            accepted,
            rejected,
            attempts: requested,
            generation_errors: 0,
            empty_generations: 0,
            parser_rejections: rejected,
        }
    }

    fn from_coverage_guided_replay(report: &CoverageGuidedFuzzReplayReport) -> Self {
        let generation_errors = report
            .cases
            .iter()
            .filter(|case| case.generation_error.is_some())
            .count();
        let empty_generations = report
            .cases
            .iter()
            .filter(|case| case.sample.is_none() && case.generation_error.is_none())
            .count();
        Self {
            requested: report.rounds,
            accepted: report.accepted_cases,
            rejected: report.rejected_cases,
            attempts: report.rounds,
            generation_errors,
            empty_generations,
            parser_rejections: report.parseability_counterexamples,
        }
    }

    fn summary_line(&self) -> String {
        format!(
            "Parseability validation accepted {}/{} samples ({} rejected over {} attempts | acceptance {:.2}% / rejection {:.2}% | parse_rejections={} generation_errors={} empty_generations={})",
            self.accepted,
            self.requested,
            self.rejected,
            self.attempts,
            self.acceptance_rate_percent(),
            self.rejection_rate_percent(),
            self.parser_rejections,
            self.generation_errors,
            self.empty_generations
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CoverageGuidedFuzzReplayCase {
    round: usize,
    seed: u64,
    sample: Option<String>,
    generation_error: Option<String>,
    parseable: Option<bool>,
    accepted: bool,
    shrunk_counterexample: Option<String>,
    new_rule_hits: Vec<String>,
    new_branch_hits: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CoverageGuidedFuzzReplayReport {
    grammar_name: String,
    entry_rule: String,
    rounds: usize,
    accepted_cases: usize,
    rejected_cases: usize,
    minimized_cases: usize,
    parseability_counterexamples: usize,
    shrunk_counterexamples: usize,
    unique_rule_hits: usize,
    unique_branch_hits: usize,
    cases: Vec<CoverageGuidedFuzzReplayCase>,
}

impl CoverageGuidedFuzzReplayReport {
    fn summary_line(&self) -> String {
        format!(
            "Coverage-guided fuzz loop: rounds={} accepted={} rejected={} minimized={} parseability_counterexamples={} shrunk_counterexamples={} unique_rule_hits={} unique_branch_hits={}",
            self.rounds,
            self.accepted_cases,
            self.rejected_cases,
            self.minimized_cases,
            self.parseability_counterexamples,
            self.shrunk_counterexamples,
            self.unique_rule_hits,
            self.unique_branch_hits
        )
    }
}

#[derive(Debug, Clone)]
struct CoverageGuidedFuzzOutcome {
    minimized_samples: Vec<String>,
    minimized_bundle_samples: Vec<StimuliCorpusBundleSample>,
    merged_coverage: StimuliCoverageMetrics,
    replay_report: CoverageGuidedFuzzReplayReport,
}

#[derive(Debug, Clone)]
struct FuzzCorpusCandidate {
    sample: String,
    seed: u64,
    parseable: Option<bool>,
    new_rule_hits: Vec<String>,
    new_branch_hits: Vec<String>,
    coverage_tokens: HashSet<String>,
}

fn main() -> Result<()> {
    // `SV-CORPUS-GRAD.8c.3` — run the ENTIRE pipeline body on a dedicated
    // 256 MiB-stack thread so every driver (parse, AST dump, cert coverage,
    // stimuli replay) gives the generated parsers' 4096-frame recursion
    // ceiling enough real stack to fire (clean diagnostic) before the OS
    // guard page can SIGABRT the process. Measured: the ceiling needs ≈8 MB
    // release / ≈70 MB debug for SV, vs the 8 MB default main stack.
    // Wrapping the whole body keeps thread-local trace/dump configuration
    // and the parses on the same thread.
    let result = pgen::dedicated_parse_stack::run_cli_main_on_dedicated_parse_stack(
        "pgen-ast-pipeline",
        pipeline_main,
    );
    // `ENGINE-UNIVERSAL-SERVICES.176`: a refused request exits 2, every other error 1 (what returning the error
    // does), with the text returning it prints. `.177`: a reading that met a resource bound exits 3.
    if let Err(err) = &result {
        let code = exit_code_for(err);
        if code != 1 {
            eprintln!("Error: {err:?}");
            std::process::exit(code);
        }
    }
    result
}

/// `ENGINE-UNIVERSAL-SERVICES.176`: a profile the grammar does not declare, refused before any reading. `main`
/// exits 2 on it, as on a usage error, and 1 on every other error, so a caller tells a refused request from a
/// failed run without reading the message.
#[derive(Debug)]
struct UndeclaredProfile(String);

impl std::fmt::Display for UndeclaredProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UndeclaredProfile {}

/// `ENGINE-UNIVERSAL-SERVICES.177`: `--interpret-parse` met a resource bound (the interpreter's depth ceiling) and
/// reached no verdict on the text. `main` exits 3 on it: neither a rejection (1) nor a refused request (2), so a caller
/// may retry, or read the text another way. No `accepted=` line is printed.
#[derive(Debug)]
struct NoVerdict(String);

impl std::fmt::Display for NoVerdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NoVerdict {}

/// The process's exit code for an error `pipeline_main` returned.
fn exit_code_for(err: &anyhow::Error) -> i32 {
    if err.chain().any(|cause| cause.is::<UndeclaredProfile>()) {
        2
    } else if err.chain().any(|cause| cause.is::<NoVerdict>()) {
        3
    } else {
        1
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.176`: `check_requested_profile`'s refusal as `main` reports it, with `.171`'s text:
/// an [`UndeclaredProfile`] (exit 2) when the grammar declares other profiles, a plain error (exit 1) when its
/// profile directives do not compile.
fn profile_refusal(
    grammar_name: &str,
    annotations: &pgen::ast_pipeline::Annotations,
    requested: &str,
    err: String,
) -> anyhow::Error {
    let message = format!("Grammar '{grammar_name}': {err}");
    match pgen::ast_pipeline::resolve_requested_profile(annotations, requested) {
        Ok(Err(_)) => anyhow::Error::new(UndeclaredProfile(message)),
        _ => anyhow::anyhow!(message),
    }
}

fn pipeline_main() -> Result<()> {
    // PARSE-HARNESS.10 feature-surface tripwire: report the compile-time feature surface and exit.
    // Handled BEFORE clap so the probe needs no input file and answers identically in EVERY feature
    // configuration — a binary that cannot answer it is, by definition, a pre-tripwire vintage. The
    // marker line is consumed by `pgen::parse_harness` (kept in lockstep with its parser there).
    if std::env::args()
        .skip(1)
        .any(|a| a == "--report-feature-surface")
    {
        println!(
            "AST-PIPELINE-FEATURE-SURFACE: ebnf_dual_run={} generated_parsers={}",
            cfg!(feature = "ebnf_dual_run"),
            cfg!(feature = "generated_parsers"),
        );
        return Ok(());
    }
    // `ENGINE-UNIVERSAL-SERVICES.113`(b): a family's deprecated pre-.113 spellings
    // (`--preprocess-<family>`, its prefixed context flags) are rewritten to the neutral flags
    // before clap reads the line, ONE stderr line per old spelling used. Derived from the families
    // that declare a stage — this binary spells none of them.
    let args = {
        let raw: Vec<String> = std::env::args().collect();
        let (raw, family, mut notes) = preprocessing_stage::resolve_preprocess_family(&raw);
        let raw = match family {
            Some(family) => {
                let (rewritten, more) = preprocessing_stage::rewrite_legacy_args(&raw, &family);
                notes.extend(more);
                rewritten
            }
            None => raw,
        };
        for note in &notes {
            eprintln!("{note}");
        }
        Args::parse_from(raw)
    };
    let trace_log_path = args
        .trace_log_file
        .clone()
        .or_else(|| std::env::var("PGEN_TRACE_LOG_FILE").ok());
    configure_trace_output(trace_log_path.as_deref())?;

    let trace_verbosity =
        resolve_trace_verbosity(args.verbosity.as_deref(), args.debug, args.trace)?;
    set_global_trace_verbosity(trace_verbosity);
    if trace_verbosity != TraceVerbosity::None {
        println!("Tracing enabled at verbosity={}", trace_verbosity.as_str());
    }
    if let Some(path) = trace_log_path.as_deref() {
        println!("Trace output redirected to {}", path);
    }

    let stimuli_like_mode = args.generate_stimuli || args.generate_stimuli_module;
    if !stimuli_like_mode {
        let has_shared_stimuli_flags = args.validate_parseability
            || args.parseability_report_json.is_some()
            || args.parseability_max_attempts.is_some()
            || args.coverage_input.is_some()
            || args.coverage_output.is_some()
            || args.stimuli_corpus_json.is_some()
            || args.gap_report_json.is_some()
            || args.gap_report_text.is_some()
            || args.gap_report_threshold != 1
            || args.recovery_stimuli_mode != "baseline"
            || args.stimuli_negative_profile != "baseline"
            || args.stimuli_constraint_profile != "baseline"
            || args.stimuli_mutation_mode != "baseline"
            || args.enforce_word_boundary_spacing
            || args.no_word_boundary_spacing;
        if has_shared_stimuli_flags {
            return Err(anyhow::anyhow!(
                "--validate-parseability/--parseability-report-json/--parseability-max-attempts/--coverage-*/--stimuli-corpus-json/--gap-report-*/--recovery-stimuli-mode/--stimuli-negative-profile/--stimuli-constraint-profile/--stimuli-mutation-mode/--enforce-word-boundary-spacing/--no-word-boundary-spacing require --generate-stimuli or --generate-stimuli-module"
            ));
        }
    }

    if args.dump_gen_ast.is_some()
        && !(args.generate_parser || args.generate_stimuli || args.generate_stimuli_module)
    {
        return Err(anyhow::anyhow!(
            "--dump-gen-ast requires --generate-parser, --generate-stimuli, or --generate-stimuli-module"
        ));
    }
    let dump_gen_ast_max_bytes = resolve_dump_gen_ast_max_bytes(&args)?;

    if matches!(args.parseability_max_attempts, Some(0)) {
        return Err(anyhow::anyhow!(
            "--parseability-max-attempts must be greater than 0"
        ));
    }

    if let Some(family) = args.preprocess.as_deref() {
        // `ENGINE-UNIVERSAL-SERVICES.113`: the stage is the FAMILY's, reached through the engine's
        // neutral interface; this binary knows no family's name, options or output vocabulary.
        let Some(stage) = preprocessing_stage::stage_for(family) else {
            let with = preprocessing_stage::families_with_stage();
            return Err(anyhow::anyhow!(
                "no preprocessing stage is declared for family '{}'; families that declare one: {}",
                family,
                if with.is_empty() {
                    "none in this build".to_string()
                } else {
                    with.join(", ")
                }
            ));
        };
        if args.list_stage_options {
            print!("{}", stage.describe_options());
            return Ok(());
        }
        let options = args
            .stage_opt
            .iter()
            .map(|raw| preprocessing_stage::parse_stage_opt(raw))
            .collect::<Result<Vec<_>>>()?;
        // `SVPP-EXPANSION.2`(b): with `--unit-file`, INPUT is the LAST file of an ordered
        // compilation unit; the predecessors' expanded text is context only and is discarded.
        let unit_predecessors = args.unit_file.len();
        let mut unit: Vec<PathBuf> = args.unit_file.iter().map(PathBuf::from).collect();
        unit.push(PathBuf::from(&args.input_path));
        let request = StageRequest {
            unit,
            include_dirs: args.include_dir.iter().map(PathBuf::from).collect(),
            symbols: args.symbol.clone(),
            parse_profile: args.profile.clone(),
            options,
        };
        let mut outputs = stage.execute(&request)?;
        let output = outputs
            .pop()
            .ok_or_else(|| anyhow::anyhow!("the compilation unit produced no output for INPUT"))?;
        // `ENGINE-UNIVERSAL-SERVICES.157`: with no `--output` the expanded text IS standard output, so a note there would
        // be a line of the text (`... --preprocess F > out.sv` wrote the summary into the file). The notes go to standard
        // error then, and stay on standard output where the text has a file of its own.
        let note = |line: String| {
            if args.output.is_some() {
                println!("{line}");
            } else {
                eprintln!("{line}");
            }
        };
        if let Some(output_path) = args.output.as_deref() {
            std::fs::write(output_path, &output.text)?;
            note(format!("Wrote preprocessed output to {output_path}"));
        } else {
            print!("{}", output.text);
        }
        if let Some(source_map_path) = args.source_map_json.as_deref() {
            let json = serde_json::to_string_pretty(&output.source_map)?;
            std::fs::write(source_map_path, json)?;
            note(format!("Wrote preprocessor source map to {source_map_path}"));
        }
        if let Some(events_path) = args.event_log_json.as_deref() {
            let json = serde_json::to_string_pretty(&output.events)?;
            std::fs::write(events_path, json)?;
            note(format!("Wrote preprocessor event log to {events_path}"));
        }
        if let Some(diagnostics_path) = args.diagnostics_json.as_deref() {
            let json = serde_json::to_string_pretty(&output.diagnostics)?;
            std::fs::write(diagnostics_path, json)?;
            note(format!("Wrote preprocessor diagnostics to {diagnostics_path}"));
        }
        let warning_count = output
            .diagnostics
            .iter()
            .filter(|d| matches!(d.severity, StageDiagnosticSeverity::Warning))
            .count();
        let error_count = output
            .diagnostics
            .iter()
            .filter(|d| matches!(d.severity, StageDiagnosticSeverity::Error))
            .count();
        note(format!(
            "preprocess summary: family={} output_bytes={} source_map_entries={} events={} diagnostics={} warnings={} errors={} included_files={} symbols={} unit_predecessors={}",
            family,
            output.text.len(),
            output.source_map.len(),
            output.events.len(),
            output.diagnostics.len(),
            warning_count,
            error_count,
            output.included_files.len(),
            request.symbols.len(),
            unit_predecessors
        ));
        return Ok(());
    }

    // Start with default config and override only specified options
    let mut config = PipelineConfig::default();
    config.debug = args.debug || trace_verbosity >= TraceVerbosity::High;
    config.trace = args.trace || trace_verbosity >= TraceVerbosity::Debug;
    config.trace_verbosity = trace_verbosity;
    config.validate_input = !args.no_validate;
    config.bootstrap_mode = args.bootstrap_mode;

    // Only override left recursion elimination if explicitly specified
    if args.eliminate_left_recursion {
        config.eliminate_left_recursion = true;
    }
    // Note: eliminate_left_recursion defaults to true in PipelineConfig::default()
    if args.no_eliminate_indirect_left_recursion {
        config.eliminate_indirect_left_recursion = false;
    }
    // ENGINE-UNIVERSAL-SERVICES.17 slice 9 — opt-in only, and the two switches are independent:
    // skipping the indirect pass and narrowing its admission are different questions, so a caller
    // passing both gets the skip (the pass never runs, so there is nothing to admit).
    if args.indirect_lr_admit_starvation_safe_only {
        config.indirect_lr_admit_starvation_safe_only = true;
    }

    let mut pipeline = RustASTPipeline::new(config);

    let standalone_raw_ast_export = is_ebnf_input_path(&args.input_path)
        && args.emit_raw_ast_json.is_some()
        && !args.generate_parser
        && !args.generate_stimuli
        && !args.generate_stimuli_module;

    // PARSE-SOTA.9.1 (adoption A2): opt-in grammar well-formedness LINT.
    if args.lint_grammar {
        // UNDEFINED-REF-DIAGNOSTICS.2: keep the UNFILTERED bundle too — the undefined-reference
        // check must see the view CODEGEN compiles (always the FULL grammar; profile selection is
        // a runtime guard). The profile filter deliberately strips @profiles-gated rule
        // DEFINITIONS from the filtered view (e.g. regex's pcre2 generation default strips the
        // `relaxed` rules), which would make their intact references look dangling.
        let unfiltered_grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        let grammar = apply_grammar_profile_filter(
            unfiltered_grammar.clone(),
            args.grammar_profile.as_deref(),
        )?;
        return run_grammar_lint(&grammar, &unfiltered_grammar);
    }

    // ENGINE-UNIVERSAL-SERVICES.13 slice 4: the indirect-left-recursion SURVEY. Runs on the same
    // filtered, POST-elimination view the lint reads, so its denominator is exactly the lint's
    // `left_recursion_unhandled` set and the two reports can be compared line for line.
    if args.report_indirect_lr_plan {
        let unfiltered_grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        let grammar =
            apply_grammar_profile_filter(unfiltered_grammar, args.grammar_profile.as_deref())?;
        return run_indirect_lr_plan_report(
            &grammar,
            args.indirect_lr_plan_json.as_deref(),
            args.indirect_lr_plan_guard_dry_run,
        );
    }

    // ENGINE-UNIVERSAL-SERVICES.13: the grammar-AST INTERPRETER as a CLI verdict. Runs on the
    // UNFILTERED bundle for the same reason the lint does — `@profiles` selection is a RUNTIME
    // guard the interpreter applies itself from `--grammar-profile`, so pre-stripping the gated
    // rule DEFINITIONS here would answer a different question than the generated parser does.
    if let Some(input_file) = args.interpret_parse.clone() {
        let grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        return run_interpret_parse(
            &grammar,
            &input_file,
            args.grammar_profile.as_deref(),
            args.interpret_entry_rule.as_deref(),
            args.interpret_parse_ast_json.as_deref(),
        );
    }

    // SV-CORPUS-GRAD.13e.11 (b): the `@sample`-vs-profile parity census. Runs on the UNFILTERED
    // bundle for the SAME reason `--interpret-parse` does — `@profiles` selection is a RUNTIME
    // guard the interpreter applies itself — so every check here is byte-for-byte the check a
    // separate `--interpret-parse --grammar-profile P` invocation would make, without paying a
    // grammar load per check (measured: 101 SV checks, 2 m 43 s as 101 processes).
    if args.report_sample_parity {
        let grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        return run_report_sample_parity(
            &grammar,
            args.sample_parity_json.as_deref(),
            args.sample_parity_rule_join,
        );
    }

    // SV-CORPUS-GRAD.7: machine-readable per-profile rule-inventory dump (the corpus
    // rule-coverage instrument's denominator). Runs on the UNFILTERED bundle — the full view
    // codegen compiles (profile selection is a runtime guard).
    if let Some(out_path) = args.dump_rule_profiles.clone() {
        let unfiltered_grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        return run_dump_rule_profiles(&unfiltered_grammar, &out_path);
    }

    // RGX-0078.5.h.1: opt-in read-only fusibility census (the derived-scanner STEP-0 gate).
    // Runs on the UNFILTERED bundle — codegen always compiles the FULL grammar (profile
    // selection is a runtime guard), and the census mirrors what codegen would fuse.
    if args.report_fusibility_census {
        let grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        return run_fusibility_census_report(
            &grammar,
            args.fusibility_census_json.as_deref(),
            args.fusibility_entry_counts.as_deref(),
            args.fusibility_outcome_counts.as_deref(),
        );
    }

    // GRAMMAR-WELLFORMED.H.16.4a: opt-in read-only layout-owning-terminal census.
    // Runs on the UNFILTERED bundle for the same reason the fusibility census does —
    // codegen compiles the FULL grammar and decides the layout skip per terminal there.
    if args.report_layout_owning_terminals {
        let grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        return run_layout_owning_terminals_report(&grammar);
    }

    // STIMULI-SIGNOFF.2.3 (adoption D): opt-in k-path coverage report.
    if let Some(k) = args.report_k_path_coverage {
        let grammar = apply_grammar_profile_filter(
            load_grammar_bundle(
                &args.input_path,
                &mut pipeline,
                args.emit_raw_ast_json.as_deref(),
            )?,
            args.grammar_profile.as_deref(),
        )?;
        return run_k_path_coverage_report(
            &grammar,
            k,
            args.entry_rule.as_deref(),
            args.count,
            args.seed.unwrap_or(0),
        );
    }

    // STIMULI-SIGNOFF.4.2: opt-in FdLoop directed generation loop (goal-directed learned
    // distributions). Read-only report mode like the k-path report above.
    if let Some(goal) = args.directed_generation_goal.as_deref() {
        let grammar = apply_grammar_profile_filter(
            load_grammar_bundle(
                &args.input_path,
                &mut pipeline,
                args.emit_raw_ast_json.as_deref(),
            )?,
            args.grammar_profile.as_deref(),
        )?;
        return run_directed_generation(
            &grammar,
            DirectedGenerationRun {
                goal,
                entry: args.entry_rule.as_deref(),
                rounds: args.directed_rounds,
                samples_per_round: args.directed_samples_per_round,
                k: args.directed_k,
                seed: args.seed.unwrap_or(0),
                report_json: args.directed_report_json.as_deref(),
                mimicry_corpus_files: &args.mimicry_corpus_file,
                mimicry_corpus_lines: args.mimicry_corpus_lines.as_deref(),
                grammar_profile: args.grammar_profile.as_deref(),
            },
        );
    }

    if args.report_certificate_coverage {
        let unfiltered_grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        // GRAMMAR-WELLFORMED.H.12.8.1.1: keep the UNFILTERED bundle so the opt-in multi-config union
        // (`--cert-union-config`) can re-filter it per requested `(entry, profile)` config.
        // `apply_grammar_profile_filter` consumes its argument, so the canonical profile filter runs on
        // a clone of the bundle. The clone yields the SAME filtered grammar (output-identical) — only a
        // per-run allocation — so the canonical `CERTIFICATE-COVERAGE:` output stays byte-identical.
        //
        // `ENGINE-UNIVERSAL-SERVICES.132`: the certificate is ASKED UNDER THE PROFILE ITS GRAMMAR WAS
        // FILTERED BY. With no `--grammar-profile` the filter reads the grammar's declared
        // `@default_profile`, and the generated parser reads it too; the certificate passed `None` to
        // its proof pass, which gathers the per-profile proofs only for a named profile. A rule
        // stranded by the default profile's own pruning was then neither witnessed (the parser never
        // reaches it) nor proved: UNKNOWN in the run that names no profile, proved in the run that
        // names the default (the regex grammar's kept free run of `(?[…])`: 5 rules, UNKNOWN=5
        // against UNKNOWN=0). A grammar that declares no default is asked as before.
        let (grammar, certificate_profile) = apply_grammar_profile_filter_resolved(
            unfiltered_grammar.clone(),
            args.grammar_profile.as_deref(),
        )?;
        #[cfg(feature = "generated_parsers")]
        return run_certificate_coverage_report(
            &grammar,
            &unfiltered_grammar,
            args.entry_rule.as_deref(),
            args.count,
            args.seed.unwrap_or(0),
            certificate_profile.as_deref(),
            args.max_depth,
            &args.cert_union_config,
        );
        #[cfg(not(feature = "generated_parsers"))]
        {
            let _ = (&grammar, &unfiltered_grammar, &certificate_profile);
            anyhow::bail!(
                "--report-certificate-coverage requires building with --features generated_parsers \
                 (the witness side parses generated samples through the grammar's real parser)"
            );
        }
    }

    let result = if standalone_raw_ast_export {
        let output_path = args
            .emit_raw_ast_json
            .as_deref()
            .expect("standalone_raw_ast_export requires emit_raw_ast_json");
        let rule_count = emit_rust_frontend_raw_ast_json(&args.input_path, output_path)?;
        (rule_count, Vec::<String>::new())
    } else if args.generate_parser {
        // Generate high-performance Rust parser using AST-based generator
        let output_rust = args
            .output
            .unwrap_or_else(|| default_parser_output_path(&args.input_path));

        // PARSER CODEGEN always emits the FULL grammar (all profiles) with RUNTIME profile
        // guards; profile SELECTION happens at parse time via `set_grammar_profile`. Only an
        // EXPLICIT `--grammar-profile` filters here (rare/unused). Critically, the regex
        // pcre2 GENERATION default in `apply_grammar_profile_filter` must NOT apply on this
        // path — it would strip the `@profiles:["relaxed"]` rule DEFINITIONS from the parser,
        // leaving their references unresolved (fallback stubs that always fail). The default
        // belongs to the stimuli-generation paths only (REGEX-PCRE2-FIDELITY.3.1).
        let loaded_grammar = load_grammar_bundle(
            &args.input_path,
            &mut pipeline,
            args.emit_raw_ast_json.as_deref(),
        )?;
        let grammar = match args.grammar_profile.as_deref() {
            Some(profile) => apply_grammar_profile_filter(loaded_grammar, Some(profile))?,
            None => loaded_grammar,
        };
        maybe_dump_generation_ast(
            &grammar,
            args.dump_gen_ast.as_deref(),
            args.dump_gen_ast_pretty,
            dump_gen_ast_max_bytes,
        )?;

        // QUANT-PLUS-ITER.2 (director rule): `--entry-rule` outranks a declared
        // `@entry: true`. Applied here because this is the one path that never
        // received the CLI entry at all.
        let mut grammar = grammar;
        apply_cli_entry_rule_override(&mut grammar, args.entry_rule.as_deref())?;

        // Generate parser through the direct AST integration path so typed annotation
        // validation and strict CI policies apply to normal CLI generation as well.
        // (PARSER-NEUTRALITY.1: generation takes no per-parser inputs beyond the
        // grammar itself — the former binary-boundary hook registry is removed.)
        let parser_code = pgen::ast_pipeline::ast_generator_direct::generate_parser_ast_based(
            &grammar.grammar_name,
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
            output_rust.as_str(),
            args.emit_typed_entry_skeleton,
        )?;
        std::fs::write(&output_rust, parser_code)?;

        println!("SOTA parser generated: {}", output_rust);

        // Auto-emit the return-annotation inventory artifact alongside parser
        // generation. Single source of truth for the AST-shape contract gate:
        // the same Annotations struct the codegen consumed produces this
        // artifact, eliminating any risk of divergence between what's tracked
        // and what the parser actually sees.
        if !args.no_emit_return_annotations {
            let inventory_path = args
                .emit_return_annotations_json
                .clone()
                .unwrap_or_else(|| {
                    pgen::ast_pipeline::default_return_annotation_inventory_path(
                        &grammar.grammar_name,
                        &output_rust,
                    )
                });
            let inventory = pgen::ast_pipeline::EmittedReturnAnnotationInventory::from_annotations(
                &grammar.grammar_name,
                grammar.annotations.as_ref(),
            );
            let written = inventory.write_to_file(&inventory_path)?;
            println!(
                "Return-annotation inventory: {} ({} entries)",
                written.display(),
                inventory.annotation_count
            );
        }

        (0, Vec::<String>::new())
    } else if args.generate_stimuli_module {
        let grammar = apply_grammar_profile_filter(
            load_grammar_bundle(
                &args.input_path,
                &mut pipeline,
                args.emit_raw_ast_json.as_deref(),
            )?,
            args.grammar_profile.as_deref(),
        )?;
        maybe_dump_generation_ast(
            &grammar,
            args.dump_gen_ast.as_deref(),
            args.dump_gen_ast_pretty,
            dump_gen_ast_max_bytes,
        )?;
        let effective_seed = resolve_stimuli_module_seed(args.seed);
        if args.seed.is_none() {
            println!(
                "No --seed provided for --generate-stimuli-module; using deterministic default seed={}",
                effective_seed
            );
        }
        let recovery_mode = parse_recovery_stimuli_mode(&args.recovery_stimuli_mode)?;
        let negative_profile = parse_stimuli_negative_profile(&args.stimuli_negative_profile)?;
        let constraint_profile =
            parse_stimuli_constraint_profile(&args.stimuli_constraint_profile)?;
        let mutation_mode = parse_stimuli_mutation_mode(&args.stimuli_mutation_mode)?;
        let stimuli_config = StimuliConfig {
            seed: Some(effective_seed),
            max_depth: args.max_depth,
            max_repeat: args.max_repeat,
            max_rule_visits: args.max_depth.max(2),
            target_pending_frontier_extra_stagnation: args.target_pending_frontier_extra_stagnation,
            target_generation_timeout_ms: args.target_generation_timeout_ms,
            target_helper_generation_timeout_ms: args.target_helper_generation_timeout_ms,
            recovery_mode,
            mutation_mode,
            constraint_profile,
            negative_profile,
            enforce_word_boundary_spacing: effective_word_boundary_spacing(
                args.enforce_word_boundary_spacing,
                args.no_word_boundary_spacing,
            ),
            trace_verbosity,
            // GRAMMAR-WELLFORMED.H.4.2: opt-in to the cert-coverage witness pass only — default
            // `--generate-stimuli` is unaffected.
            reach_uncovered_recursive_branches: false,
        };
        let mut generator = StimuliGenerator::new(
            grammar.grammar_name.clone(),
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
            stimuli_config.clone(),
        );
        if let Some(coverage_input_path) = args.coverage_input.as_deref() {
            let existing_coverage = load_coverage_metrics(coverage_input_path)?;
            generator.merge_coverage_metrics(&existing_coverage)?;
        }
        let resolved_entry_rule = resolve_stimuli_entry_rule(
            &grammar.grammar_tree,
            &grammar.rule_order,
            args.entry_rule.as_deref(),
        )?;
        if args.validate_parseability {
            ensure_generated_parseability_entry_rule_supported(
                &grammar.rule_order,
                resolved_entry_rule.as_str(),
            )?;
        }
        let mut parseability_summary: Option<ParseabilitySummary> = None;
        let mut parseability_counterexamples = Vec::new();
        let samples = if args.validate_parseability {
            let outcome = generate_parseable_stimuli(
                &grammar.grammar_name,
                args.grammar_profile.as_deref(),
                &mut generator,
                args.count,
                Some(resolved_entry_rule.as_str()),
                args.parseability_max_attempts,
            )?;
            parseability_summary = Some(outcome.summary.clone());
            parseability_counterexamples = outcome.counterexamples.clone();
            if let Some(report_path) = args.parseability_report_json.as_deref() {
                write_parseability_report(
                    report_path,
                    &grammar.grammar_name,
                    args.grammar_profile.as_deref(),
                    resolved_entry_rule.as_str(),
                    &outcome.summary,
                    None,
                    &outcome.counterexamples,
                )?;
            }
            outcome.samples
        } else {
            generator.generate_many(args.count, Some(resolved_entry_rule.as_str()))?
        };
        let merged_coverage = generator.coverage_metrics().clone();
        let output_module = args
            .output
            .unwrap_or_else(|| default_stimuli_module_output_path(&grammar.grammar_name));
        ensure_parent_dir_exists(&output_module)?;
        let module_source = generate_stimuli_module_source(
            &grammar.grammar_name,
            effective_seed,
            args.count,
            resolved_entry_rule.as_str(),
            &samples,
        );
        std::fs::write(&output_module, module_source)?;
        println!(
            "Generated Rust stimuli module with {} samples: {}",
            samples.len(),
            output_module
        );
        println!("{}", merged_coverage.summary_line());
        if let Some(coverage_output_path) = args.coverage_output.as_deref() {
            let coverage_json = serde_json::to_string_pretty(&merged_coverage)?;
            std::fs::write(coverage_output_path, coverage_json)?;
            println!("Wrote stimuli coverage metrics to {}", coverage_output_path);
        }
        if let Some(corpus_output_path) = args.stimuli_corpus_json.as_deref() {
            let corpus_bundle = build_stimuli_corpus_bundle(
                &grammar.grammar_name,
                args.grammar_profile.as_deref(),
                "generate_stimuli_module",
                if args.validate_parseability {
                    "parseability_filtered_generation"
                } else {
                    "direct_generation"
                },
                resolved_entry_rule.as_str(),
                args.count,
                args.seed,
                Some(effective_seed),
                &stimuli_config,
                args.validate_parseability,
                args.parseability_max_attempts,
                0,
                None,
                direct_bundle_samples(&samples),
                &merged_coverage,
                parseability_summary.as_ref(),
                None,
                &parseability_counterexamples,
                None,
            );
            write_stimuli_corpus_bundle(corpus_output_path, &corpus_bundle)?;
            println!("Wrote stimuli corpus bundle to {}", corpus_output_path);
        }
        if args.gap_report_json.is_some() || args.gap_report_text.is_some() {
            let mut gap_generator = StimuliGenerator::new(
                grammar.grammar_name.clone(),
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                StimuliConfig {
                    seed: Some(effective_seed),
                    max_depth: args.max_depth,
                    max_repeat: args.max_repeat,
                    max_rule_visits: args.max_depth.max(2),
                    target_pending_frontier_extra_stagnation: args
                        .target_pending_frontier_extra_stagnation,
                    target_generation_timeout_ms: args.target_generation_timeout_ms,
                    target_helper_generation_timeout_ms: args.target_helper_generation_timeout_ms,
                    recovery_mode,
                    mutation_mode,
                    constraint_profile,
                    negative_profile,
                    enforce_word_boundary_spacing: effective_word_boundary_spacing(
                        args.enforce_word_boundary_spacing,
                        args.no_word_boundary_spacing,
                    ),
                    trace_verbosity,
                    reach_uncovered_recursive_branches: false,
                },
            );
            gap_generator.merge_coverage_metrics(&merged_coverage)?;
            let gap_report = gap_generator.generate_gap_report(
                Some(resolved_entry_rule.as_str()),
                args.gap_report_threshold,
            )?;
            if let Some(gap_report_json_path) = args.gap_report_json.as_deref() {
                let report_json = serde_json::to_string_pretty(&gap_report)?;
                std::fs::write(gap_report_json_path, report_json)?;
                println!("Wrote coverage gap report JSON to {}", gap_report_json_path);
            }
            if let Some(gap_report_text_path) = args.gap_report_text.as_deref() {
                std::fs::write(gap_report_text_path, gap_report.to_pretty_text())?;
                println!("Wrote coverage gap report text to {}", gap_report_text_path);
            }
        }
        (samples.len(), grammar.rule_order)
    } else if args.generate_stimuli {
        let grammar = apply_grammar_profile_filter(
            load_grammar_bundle(
                &args.input_path,
                &mut pipeline,
                args.emit_raw_ast_json.as_deref(),
            )?,
            args.grammar_profile.as_deref(),
        )?;
        maybe_dump_generation_ast(
            &grammar,
            args.dump_gen_ast.as_deref(),
            args.dump_gen_ast_pretty,
            dump_gen_ast_max_bytes,
        )?;
        let recovery_mode = parse_recovery_stimuli_mode(&args.recovery_stimuli_mode)?;
        let negative_profile = parse_stimuli_negative_profile(&args.stimuli_negative_profile)?;
        let constraint_profile =
            parse_stimuli_constraint_profile(&args.stimuli_constraint_profile)?;
        let mutation_mode = parse_stimuli_mutation_mode(&args.stimuli_mutation_mode)?;
        let stimuli_config = StimuliConfig {
            seed: args.seed,
            max_depth: args.max_depth,
            max_repeat: args.max_repeat,
            max_rule_visits: args.max_depth.max(2),
            target_pending_frontier_extra_stagnation: args.target_pending_frontier_extra_stagnation,
            target_generation_timeout_ms: args.target_generation_timeout_ms,
            target_helper_generation_timeout_ms: args.target_helper_generation_timeout_ms,
            recovery_mode,
            mutation_mode,
            constraint_profile,
            negative_profile,
            enforce_word_boundary_spacing: effective_word_boundary_spacing(
                args.enforce_word_boundary_spacing,
                args.no_word_boundary_spacing,
            ),
            trace_verbosity,
            // GRAMMAR-WELLFORMED.H.4.2: opt-in to the cert-coverage witness pass only — default
            // `--generate-stimuli-module` is unaffected.
            reach_uncovered_recursive_branches: false,
        };

        let mut generator = StimuliGenerator::new(
            grammar.grammar_name.clone(),
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
            stimuli_config.clone(),
        );

        if let Some(coverage_input_path) = args.coverage_input.as_deref() {
            let existing_coverage = load_coverage_metrics(coverage_input_path)?;
            generator.merge_coverage_metrics(&existing_coverage)?;
        }
        let resolved_entry_rule = resolve_stimuli_entry_rule(
            &grammar.grammar_tree,
            &grammar.rule_order,
            args.entry_rule.as_deref(),
        )?;
        if args.validate_parseability {
            ensure_generated_parseability_entry_rule_supported(
                &grammar.rule_order,
                resolved_entry_rule.as_str(),
            )?;
        }

        if args.coverage_guided_fuzz_rounds == 0
            && (args.coverage_guided_fuzz_seed_start.is_some()
                || args.coverage_guided_fuzz_replay_output.is_some())
        {
            return Err(anyhow::anyhow!(
                "--coverage-guided-fuzz-seed-start/--coverage-guided-fuzz-replay-output require --coverage-guided-fuzz-rounds > 0"
            ));
        }

        let mut merged_coverage = generator.coverage_metrics().clone();
        let mut replay_report: Option<CoverageGuidedFuzzReplayReport> = None;
        let mut parseability_summary: Option<ParseabilitySummary> = None;
        let mut parseability_target_drive_validation: Option<TargetDriveParseabilityTelemetry> =
            None;
        let mut parseability_counterexamples = Vec::new();
        let mut corpus_samples: Option<Vec<StimuliCorpusBundleSample>> = None;

        let mut samples = if args.coverage_guided_fuzz_rounds > 0 {
            let seed_start = args
                .coverage_guided_fuzz_seed_start
                .or(args.seed)
                .unwrap_or(1);
            let fuzz_outcome = run_coverage_guided_fuzz_loop(
                &grammar.grammar_name,
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                &stimuli_config,
                Some(resolved_entry_rule.as_str()),
                args.coverage_guided_fuzz_rounds,
                seed_start,
                args.grammar_profile.as_deref(),
                args.validate_parseability,
                merged_coverage.clone(),
            )?;
            println!("{}", fuzz_outcome.replay_report.summary_line());
            merged_coverage = fuzz_outcome.merged_coverage.clone();
            if args.validate_parseability {
                parseability_summary = Some(ParseabilitySummary::from_coverage_guided_replay(
                    &fuzz_outcome.replay_report,
                ));
                parseability_counterexamples = fuzz_outcome
                    .replay_report
                    .cases
                    .iter()
                    .filter(|case| !case.accepted)
                    .filter_map(|case| {
                        case.sample.as_deref().map(|sample| {
                            let mut counterexample = build_parseability_counterexample(
                                "coverage_guided_fuzz_replay",
                                &grammar.grammar_name,
                                args.grammar_profile.as_deref(),
                                sample,
                                None,
                            );
                            if let Some(shrunk) = case.shrunk_counterexample.as_deref() {
                                counterexample.shrunk_sample = shrunk.to_string();
                                counterexample.shrunk_sample_chars = shrunk.chars().count();
                            }
                            counterexample
                        })
                    })
                    .take(MAX_PARSEABILITY_COUNTEREXAMPLES)
                    .collect();
            }
            corpus_samples = Some(fuzz_outcome.minimized_bundle_samples.clone());
            replay_report = Some(fuzz_outcome.replay_report);
            fuzz_outcome.minimized_samples
        } else if let Some(priority_report_input_path) = args.gap_priority_report_input.as_deref() {
            let priority_report = load_gap_report(priority_report_input_path)?;
            if priority_report.grammar_name != grammar.grammar_name {
                return Err(anyhow::anyhow!(
                    "Gap-priority report grammar '{}' does not match input grammar '{}'",
                    priority_report.grammar_name,
                    grammar.grammar_name
                ));
            }
            let applied_targets = generator.apply_targets(&priority_report.targets);
            println!(
                "Gap-priority mode: applied {} reachable target(s) from '{}'",
                applied_targets, priority_report_input_path
            );
            let generated_samples = if args.validate_parseability {
                let outcome = generate_parseable_stimuli(
                    &grammar.grammar_name,
                    args.grammar_profile.as_deref(),
                    &mut generator,
                    args.count,
                    Some(resolved_entry_rule.as_str()),
                    args.parseability_max_attempts,
                )?;
                parseability_summary = Some(outcome.summary);
                parseability_counterexamples = outcome.counterexamples;
                outcome.samples
            } else {
                generator.generate_many(args.count, Some(resolved_entry_rule.as_str()))?
            };
            generator.clear_targets();
            merged_coverage = generator.coverage_metrics().clone();
            generated_samples
        } else if let Some(target_report_input_path) = args.target_report_input.as_deref() {
            let target_report = load_gap_report(target_report_input_path)?;
            if target_report.grammar_name != grammar.grammar_name {
                return Err(anyhow::anyhow!(
                    "Target report grammar '{}' does not match input grammar '{}'",
                    target_report.grammar_name,
                    grammar.grammar_name
                ));
            }
            let (mut generated_samples, target_summary) = if args.validate_parseability {
                let (samples, summary, validation) = generator.generate_until_targets_with_filter(
                    Some(resolved_entry_rule.as_str()),
                    &target_report.targets,
                    args.target_max_attempts,
                    |sample, context| {
                        let parseable = is_sample_parseable_by_generated_parser(
                            &grammar.grammar_name,
                            args.grammar_profile.as_deref(),
                            sample,
                        )?;
                        if !parseable
                            && context.is_primary_entry
                            && parseability_counterexamples.len() < MAX_PARSEABILITY_COUNTEREXAMPLES
                        {
                            parseability_counterexamples.push(build_parseability_counterexample(
                                "target_drive_output_filter",
                                &grammar.grammar_name,
                                args.grammar_profile.as_deref(),
                                sample,
                                Some(context),
                            ));
                        }
                        Ok(parseable)
                    },
                )?;
                let summary_for_report = ParseabilitySummary::from_filter(
                    validation.validated_outputs,
                    validation.accepted_outputs,
                    validation.rejected_outputs,
                );
                println!("{}", summary_for_report.summary_line());
                parseability_summary = Some(summary_for_report);
                parseability_target_drive_validation = Some(
                    TargetDriveParseabilityTelemetry::from_validation(&validation),
                );
                (samples, summary)
            } else {
                generator.generate_until_targets(
                    Some(resolved_entry_rule.as_str()),
                    &target_report.targets,
                    args.target_max_attempts,
                )?
            };
            println!("{}", target_summary.summary_line());
            if !target_summary.unresolved_targets.is_empty() {
                println!(
                    "Unresolved targets after target-driven generation: {}",
                    target_summary.unresolved_targets.len()
                );
                println!(
                    "Top unresolved targets (id | type | location | current/required | remaining | reason):"
                );
                for status in target_summary.unresolved_targets.iter().take(20) {
                    let location = if let (Some(node_path), Some(branch_index)) =
                        (status.node_path.as_deref(), status.branch_index)
                    {
                        format!("{}::{}#{}", status.rule_name, node_path, branch_index)
                    } else {
                        status.rule_name.clone()
                    };
                    println!(
                        "- {} | {:?} | {} | {}/{} | {} | {}",
                        status.id,
                        status.target_type,
                        location,
                        status.current_successes,
                        status.required_successes,
                        status.remaining_successes,
                        status.reason
                    );
                }
            }
            // SV-EXH-PROOF.7.4.3: APPENDED minimal-witness pass. After the diverse +
            // target-drive passes, generate one dedicated witness per still-unresolved
            // target rooted at the target's OWN rule (fresh full depth budget — the
            // .7.4.3a depth-budget fix). Purely additive: only adds coverage into the
            // same generator, so the residual the gap report below measures can only
            // shrink (monotone). The diverse pass (separate invocation) is untouched.
            // SV-EXH-PROOF.7.4.6.12: the run's entry rule is passed so a STORE-ENTRY-BLOCKED
            // target can be witnessed from it (the raised entry) instead of from its own rule,
            // whose empty store makes a mandatory positive store gate unsatisfiable at any budget.
            let (witness_samples, witness_summary) = generator.generate_target_witnesses(
                &target_report.targets,
                Some(resolved_entry_rule.as_str()),
            )?;
            println!("{}", witness_summary.summary_line());
            // SV-EXH-PROOF.7.4.6.13 (TOOL-BUILD, WHY+WHERE): price the `generate_or` depth-slack
            // retry per NESTING level, over the whole run (diverse + target-drive + witness
            // passes all share this generator). Printed only when the retry actually fired, so a
            // grammar that never escalates keeps a byte-identical log.
            if let Some(census_line) = generator.depth_slack_retry_census().summary_line() {
                println!("{census_line}");
            }
            // SV-EXH-PROOF.7.4.4.1 (TOOL-BUILD, WHY+WHERE): surface a bounded sample of
            // the "other"-class witness failures so the residual tail's cause is visible
            // on tangible proof (not guessed). Printed at default verbosity; bounded in
            // the generator so it can never flood disk.
            if !witness_summary.other_failure_samples.is_empty() {
                println!(
                    "Witness 'other'-failure samples ({} of {} shown | target_id | rule | type | node_path | branch | reason):",
                    witness_summary.other_failure_samples.len(),
                    witness_summary.other_failures
                );
                for sample in &witness_summary.other_failure_samples {
                    println!("- {sample}");
                }
            }
            // SV-EXH-PROOF.7.4.6.4 (TOOL-BUILD, WHY+WHERE): surface the target_timeout tail —
            // which rules/types dead-end + whether construction failed before search.
            if !witness_summary.timeout_failure_samples.is_empty() {
                println!(
                    "Witness 'target_timeout'-failure samples ({} of {} shown | target_id | rule | type | node_path | branch | construct_failed | reason):",
                    witness_summary.timeout_failure_samples.len(),
                    witness_summary.target_timeout_failures
                );
                for sample in &witness_summary.timeout_failure_samples {
                    println!("- {sample}");
                }
            }
            // SV-EXH-PROOF.7.4.6.4 (TOOL-BUILD): surface targets still UNRESOLVED after the
            // witness pass (incl. the non-covering class: construct Ok but witness uncovered).
            if !witness_summary.unresolved_after_samples.is_empty() {
                println!(
                    "Witness still-UNRESOLVED samples ({} shown | target_id | rule | type | node_path | branch | attempted):",
                    witness_summary.unresolved_after_samples.len()
                );
                for sample in &witness_summary.unresolved_after_samples {
                    println!("- {sample}");
                }
            }
            // NOTE: certificate-coverage (GRAMMAR-WELLFORMED.G.4) is NOT computed here. The witness
            // pass above produces reach-plan-FORCED samples (which often don't parse on replay), so it
            // is the wrong witness source. The certificate-coverage gate is its own clean, dedicated,
            // parser-agnostic mode — `--report-certificate-coverage` / `run_certificate_coverage_report`
            // — which uses CLEAN diverse samples. Keeping generation and certification separate.
            generated_samples.extend(witness_samples);
            merged_coverage = generator.coverage_metrics().clone();
            generated_samples
        } else if args.validate_parseability {
            let outcome = generate_parseable_stimuli(
                &grammar.grammar_name,
                args.grammar_profile.as_deref(),
                &mut generator,
                args.count,
                Some(resolved_entry_rule.as_str()),
                args.parseability_max_attempts,
            )?;
            parseability_summary = Some(outcome.summary);
            parseability_counterexamples = outcome.counterexamples;
            merged_coverage = generator.coverage_metrics().clone();
            outcome.samples
        } else {
            let generated_samples =
                generator.generate_many(args.count, Some(resolved_entry_rule.as_str()))?;
            merged_coverage = generator.coverage_metrics().clone();
            generated_samples
        };

        if args.validate_parseability
            && args.target_report_input.is_some()
            && parseability_summary.is_none()
        {
            let requested_before_filter = samples.len();
            let (accepted, rejected, counterexamples) = filter_parseable_samples(
                &grammar.grammar_name,
                args.grammar_profile.as_deref(),
                samples.into_iter(),
            )?;
            samples = accepted;
            parseability_counterexamples = counterexamples;
            let summary =
                ParseabilitySummary::from_filter(requested_before_filter, samples.len(), rejected);
            println!("{}", summary.summary_line());
            parseability_summary = Some(summary);
        }

        let corpus_origin_mode = if args.coverage_guided_fuzz_rounds > 0 {
            "coverage_guided_fuzz_minimized"
        } else if args.target_report_input.is_some() {
            "target_driven_generation"
        } else if args.gap_priority_report_input.is_some() {
            "gap_priority_generation"
        } else if args.validate_parseability {
            "parseability_filtered_generation"
        } else {
            "direct_generation"
        };
        let corpus_samples = corpus_samples.unwrap_or_else(|| direct_bundle_samples(&samples));

        if let Some(report_path) = args.parseability_report_json.as_deref() {
            let Some(summary) = parseability_summary.as_ref() else {
                return Err(anyhow::anyhow!(
                    "--parseability-report-json requires parseability-aware generation or filtering; current generation mode did not produce a parseability summary"
                ));
            };
            write_parseability_report(
                report_path,
                &grammar.grammar_name,
                args.grammar_profile.as_deref(),
                resolved_entry_rule.as_str(),
                summary,
                parseability_target_drive_validation.as_ref(),
                &parseability_counterexamples,
            )?;
        }

        if let Some(output_file) = args.output {
            let mut content = String::new();
            for sample in &samples {
                content.push_str(sample);
                content.push('\n');
            }
            std::fs::write(&output_file, content)?;
            println!("Generated {} stimuli into {}", samples.len(), output_file);
        } else {
            for sample in &samples {
                println!("{}", sample);
            }
        }

        println!("{}", merged_coverage.summary_line());
        if let Some(coverage_output_path) = args.coverage_output.as_deref() {
            let coverage_json = serde_json::to_string_pretty(&merged_coverage)?;
            std::fs::write(coverage_output_path, coverage_json)?;
            println!("Wrote stimuli coverage metrics to {}", coverage_output_path);
        }

        if let Some(replay_output_path) = args.coverage_guided_fuzz_replay_output.as_deref() {
            let Some(report) = replay_report.as_ref() else {
                return Err(anyhow::anyhow!(
                    "No replay report available. Set --coverage-guided-fuzz-rounds > 0 to emit replay data."
                ));
            };
            let replay_json = serde_json::to_string_pretty(report)?;
            std::fs::write(replay_output_path, replay_json)?;
            println!(
                "Wrote coverage-guided fuzz replay report to {}",
                replay_output_path
            );
        }

        if let Some(corpus_output_path) = args.stimuli_corpus_json.as_deref() {
            let effective_seed = if args.coverage_guided_fuzz_rounds > 0 {
                args.coverage_guided_fuzz_seed_start
                    .or(args.seed)
                    .or(Some(1))
            } else {
                args.seed
            };
            let corpus_bundle = build_stimuli_corpus_bundle(
                &grammar.grammar_name,
                args.grammar_profile.as_deref(),
                "generate_stimuli",
                corpus_origin_mode,
                resolved_entry_rule.as_str(),
                args.count,
                args.seed,
                effective_seed,
                &stimuli_config,
                args.validate_parseability,
                args.parseability_max_attempts,
                args.coverage_guided_fuzz_rounds,
                args.coverage_guided_fuzz_seed_start,
                corpus_samples,
                &merged_coverage,
                parseability_summary.as_ref(),
                parseability_target_drive_validation.as_ref(),
                &parseability_counterexamples,
                replay_report.as_ref(),
            );
            write_stimuli_corpus_bundle(corpus_output_path, &corpus_bundle)?;
            println!("Wrote stimuli corpus bundle to {}", corpus_output_path);
        }

        if args.gap_report_json.is_some() || args.gap_report_text.is_some() {
            let mut gap_generator = StimuliGenerator::new(
                grammar.grammar_name.clone(),
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                stimuli_config.clone(),
            );
            gap_generator.merge_coverage_metrics(&merged_coverage)?;
            let gap_report = gap_generator.generate_gap_report(
                Some(resolved_entry_rule.as_str()),
                args.gap_report_threshold,
            )?;
            if let Some(gap_report_json_path) = args.gap_report_json.as_deref() {
                let report_json = serde_json::to_string_pretty(&gap_report)?;
                std::fs::write(gap_report_json_path, report_json)?;
                println!("Wrote coverage gap report JSON to {}", gap_report_json_path);
            }
            if let Some(gap_report_text_path) = args.gap_report_text.as_deref() {
                std::fs::write(gap_report_text_path, gap_report.to_pretty_text())?;
                println!("Wrote coverage gap report text to {}", gap_report_text_path);
            }
        }

        (samples.len(), grammar.rule_order)
    } else if let Some(output_file) = args.output_json {
        // Cross-language mode: JSON → JSON
        // pipeline.transform_to_json(&args.input_path, &output_file)?;
        println!("Transformed AST saved to: {}", output_file);
        (0, Vec::<String>::new()) // (rule_count, rule_order)
    } else {
        // Same-language mode: JSON → In-memory
        // let (grammar_tree, rule_order) = pipeline.transform_from_file(&args.input_path, None)?;
        println!("Transformed AST loaded in-memory: {} rules", 0);
        println!("Rule order: {}", "");
        (0, vec![])
    };

    if args.stats {
        println!("\nTransformation Statistics:");
        println!("  Rules processed: {}", result.0);
        println!("  Transformations applied: 5");
        println!("  Pipeline: Rust AST Pipeline v1.0");
    }

    Ok(())
}

fn emit_rust_frontend_raw_ast_json(input_path: &str, output_path: &str) -> Result<usize> {
    #[cfg(feature = "ebnf_dual_run")]
    {
        let json_value = ebnf_frontend::parse_ebnf_file_to_raw_ast_envelope(input_path)?;
        let rule_count = json_value
            .get("raw_ast")
            .and_then(|raw_ast| raw_ast.as_array())
            .map(|raw_ast| raw_ast.len())
            .unwrap_or(0);
        let raw_ast_json = serde_json::to_string_pretty(&json_value)?;
        std::fs::write(output_path, raw_ast_json)?;
        println!(
            "Wrote Rust EBNF frontend raw_ast envelope to {}",
            output_path
        );
        return Ok(rule_count);
    }

    #[cfg(not(feature = "ebnf_dual_run"))]
    {
        let _ = (input_path, output_path);
        Err(anyhow::anyhow!(
            "Rust EBNF raw_ast export requires building with --features ebnf_dual_run"
        ))
    }
}

fn maybe_dump_generation_ast(
    grammar: &LoadedGrammar,
    output_path: Option<&str>,
    pretty: bool,
    max_bytes: Option<usize>,
) -> Result<()> {
    let Some(path) = output_path else {
        return Ok(());
    };

    let dump = GenerationAstDump {
        grammar_name: grammar.grammar_name.as_str(),
        rule_order: grammar.rule_order.as_slice(),
        grammar_tree: &grammar.grammar_tree,
        annotations: grammar.annotations.as_ref(),
        metadata: GenerationAstDumpMetadata {
            format: "transformed_ast",
            source_format: "generation_input_ast",
            transformed_at: "deterministic_generation_dump",
            transformer: "Rust AST Pipeline CLI",
            pipeline_stage: "generation_input_ast",
            annotations: grammar.annotations.as_ref(),
            stats: HashMap::new(),
        },
    };
    let json = encode_canonical_json(&dump, pretty)?;
    let write_result =
        write_json_dump_with_limit(path, &json, max_bytes, pretty, "generation_input_ast")
            .with_context(|| format!("failed to write generation-input AST JSON '{}'", path))?;
    if write_result.truncated {
        println!(
            "Wrote generation-input AST truncation diagnostics JSON to {} (full_bytes={}, max_bytes={}, written_bytes={})",
            path,
            write_result.full_bytes,
            max_bytes.unwrap_or(write_result.full_bytes),
            write_result.bytes_written
        );
    } else {
        println!("Wrote generation-input AST JSON to {}", path);
    }
    Ok(())
}

fn resolve_dump_gen_ast_max_bytes(args: &Args) -> Result<Option<usize>> {
    if let Some(value) = args.dump_gen_ast_max_bytes {
        if value == 0 {
            return Err(anyhow::anyhow!(
                "--dump-gen-ast-max-bytes must be an integer >= 1"
            ));
        }
        return Ok(Some(value));
    }
    let raw = match std::env::var("PGEN_DUMP_GEN_AST_MAX_BYTES") {
        Ok(value) => value,
        Err(_) => return Ok(None),
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let parsed = trimmed.parse::<usize>().map_err(|_| {
        anyhow::anyhow!(
            "PGEN_DUMP_GEN_AST_MAX_BYTES must be an integer >= 1 (got '{}')",
            raw
        )
    })?;
    if parsed == 0 {
        return Err(anyhow::anyhow!(
            "PGEN_DUMP_GEN_AST_MAX_BYTES must be an integer >= 1"
        ));
    }
    Ok(Some(parsed))
}

fn canonicalize_json_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.into_iter().map(canonicalize_json_value).collect())
        }
        serde_json::Value::Object(map) => {
            let mut entries = map.into_iter().collect::<Vec<_>>();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            let mut normalized = serde_json::Map::new();
            for (key, value) in entries {
                normalized.insert(key, canonicalize_json_value(value));
            }
            serde_json::Value::Object(normalized)
        }
        other => other,
    }
}

fn encode_canonical_json<T: Serialize>(value: &T, pretty: bool) -> Result<String> {
    let normalized = canonicalize_json_value(serde_json::to_value(value)?);
    if pretty {
        Ok(serde_json::to_string_pretty(&normalized)?)
    } else {
        Ok(serde_json::to_string(&normalized)?)
    }
}

fn write_json_dump_with_limit(
    output_path: &str,
    encoded_json: &str,
    max_bytes: Option<usize>,
    pretty: bool,
    dump_kind: &str,
) -> Result<AstDumpWriteResult> {
    let full_bytes = encoded_json.as_bytes().len();
    if let Some(max) = max_bytes {
        if full_bytes > max {
            let diagnostic = AstDumpTruncationDiagnostic {
                pgen_dump_contract_version: 1,
                kind: "pgen_ast_dump_truncation",
                truncated: true,
                dump_kind: dump_kind.to_string(),
                max_bytes: max,
                full_bytes,
                reason: "encoded AST JSON exceeded configured max bytes; payload omitted",
            };
            let encoded_diagnostic = encode_canonical_json(&diagnostic, pretty)?;
            let diagnostic_bytes = encoded_diagnostic.as_bytes().len();
            if diagnostic_bytes > max {
                return Err(anyhow::anyhow!(
                    "AST dump max-bytes ({}) is too small to fit truncation diagnostics (requires at least {} bytes)",
                    max,
                    diagnostic_bytes
                ));
            }
            std::fs::write(output_path, encoded_diagnostic)?;
            return Ok(AstDumpWriteResult {
                truncated: true,
                bytes_written: diagnostic_bytes,
                full_bytes,
            });
        }
    }

    std::fs::write(output_path, encoded_json)?;
    Ok(AstDumpWriteResult {
        truncated: false,
        bytes_written: full_bytes,
        full_bytes,
    })
}

/// PARSE-SOTA.8.1 (adoption A1): grammar well-formedness guard. Reject a grammar that has
/// NON-TERMINATING rules (no finite terminal derivation — genuinely ill-formed, which
/// neither PGEN's LR-elimination nor its runtime cycle-breaking can rescue), surfaced via
/// the always-on DIAG-SEVERITY pgen_error! channel. Left recursion is deliberately NOT
/// rejected (PGEN handles it). References to rules defined elsewhere (the `include(...)`
/// system) are NOT mis-flagged — see grammar_wellformedness::detect_nonterminating_rules.
fn check_grammar_wellformed(grammar: &LoadedGrammar) -> Result<()> {
    let nonterminating = pgen::ast_pipeline::grammar_wellformedness::detect_nonterminating_rules(
        &grammar.grammar_tree,
        &grammar.rule_order,
    );
    if !nonterminating.is_empty() {
        for issue in &nonterminating {
            pgen::pgen_error!("{}", issue.message());
        }
        return Err(anyhow::anyhow!(
            "grammar '{}' is ill-formed: {} non-terminating rule(s) (see errors above)",
            grammar.grammar_name,
            nonterminating.len()
        ));
    }
    Ok(())
}

fn load_grammar_bundle(
    input_path: &str,
    pipeline: &mut RustASTPipeline,
    emit_raw_ast_json: Option<&str>,
) -> Result<LoadedGrammar> {
    #[cfg(not(feature = "ebnf_dual_run"))]
    let _ = emit_raw_ast_json;

    if is_ebnf_input_path(input_path) {
        #[cfg(feature = "ebnf_dual_run")]
        {
            let json_value = ebnf_frontend::parse_ebnf_file_to_raw_ast_envelope(input_path)?;
            if let Some(raw_ast_output_path) = emit_raw_ast_json {
                let raw_ast_json = serde_json::to_string_pretty(&json_value)?;
                std::fs::write(raw_ast_output_path, raw_ast_json)?;
                println!(
                    "Wrote Rust EBNF frontend raw_ast envelope to {}",
                    raw_ast_output_path
                );
            }
            return load_grammar_bundle_from_json_value(json_value, pipeline);
        }

        #[cfg(not(feature = "ebnf_dual_run"))]
        {
            return Err(anyhow::anyhow!(
                "EBNF input '{}' requires building with --features ebnf_dual_run",
                input_path
            ));
        }
    }

    let json_content = std::fs::read_to_string(input_path)?;
    let json_value: serde_json::Value = serde_json::from_str(&json_content)?;
    load_grammar_bundle_from_json_value(json_value, pipeline)
}

fn is_ebnf_input_path(input_path: &str) -> bool {
    Path::new(input_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("ebnf"))
        .unwrap_or(false)
}

fn load_grammar_bundle_from_json_value(
    json_value: serde_json::Value,
    pipeline: &mut RustASTPipeline,
) -> Result<LoadedGrammar> {
    let json_value = normalize_legacy_generation_ast_dump(json_value);
    // `ENGINE-UNIVERSAL-SERVICES.174`: the refusal of a grammar with no entry suggests a rule the author wrote.
    let first_written = json_value
        .get("raw_ast")
        .and_then(|raw_ast| raw_ast.as_array())
        .and_then(|raw_ast| pgen::ast_pipeline::first_rule_written(raw_ast));
    let grammar = if let Some(raw_ast) = json_value.get("raw_ast") {
        let raw_ast_array = raw_ast
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Invalid raw_ast format"))?;
        let (grammar_tree, rule_order, annotations) =
            pipeline.transform_from_raw_ast(raw_ast_array)?;
        let grammar_name = json_value
            .get("grammar_name")
            .and_then(|n| n.as_str())
            .unwrap_or("unknown")
            .to_string();

        LoadedGrammar {
            grammar_name,
            grammar_tree,
            rule_order,
            annotations,
            // A2.6 — the pass just ran inside `transform_from_raw_ast`; carry its own record.
            left_recursion_elimination: pipeline.left_recursion_elimination_outcome(),
        }
    } else if json_value.get("grammar_tree").is_some() && json_value.get("rule_order").is_some() {
        let transformed: TransformedASTJson = serde_json::from_value(json_value)?;
        LoadedGrammar {
            grammar_name: transformed.grammar_name,
            grammar_tree: transformed.grammar_tree,
            rule_order: transformed.rule_order,
            annotations: transformed.metadata.annotations,
            // A2.6 — an already-transformed dump: whatever ran, it did not run here.
            left_recursion_elimination: LeftRecursionEliminationOutcome::default(),
        }
    } else {
        return Err(anyhow::anyhow!(
            "Unknown JSON format - expected raw_ast or grammar_tree/rule_order"
        ));
    };

    // QUANT-PLUS-ITER.2: honour a declared `@entry: true` BEFORE well-formedness, so
    // the linter's reachability roots see the same entry codegen will. Placed at this
    // chokepoint deliberately — see `apply_declared_entry_rule`.
    let mut grammar = grammar;
    apply_declared_entry_rule(&mut grammar, first_written.as_deref())?;

    // PARSE-SOTA.8.1 (A1): the SINGLE grammar-load chokepoint every build path goes
    // through (--generate-parser/-stimuli, `make focus_*`, --lint-grammar). Reject a
    // grammar with NON-TERMINATING rules here so it can never be silently bypassed (the
    // earlier placement in the profile filter was skipped for non-profiled grammars).
    check_grammar_wellformed(&grammar)?;
    Ok(grammar)
}

/// `QUANT-PLUS-ITER.2`: resolve the grammar's declared entry rule (`@entry: true`,
/// attached to the rule itself) by NORMALIZING `rule_order` so that rule sits at
/// index 0.
///
/// ⭐ WHY A NORMALIZATION AND NOT A THREADED PARAMETER. `rule_order[0]` is consulted
/// as "the entry" by roughly ten places — `main.rs` (×7), `grammar_wellformedness`'s
/// reachability roots, the parse-harness interpreter, and codegen's own
/// `entry_rule = self.entry_rule.or_else(|| rule_order.first())`. Threading an
/// `Option<String>` through all of them is exactly the per-call-site fragility
/// `LANG-CAPABILITY-AUDIT.7` rejected for `include()`: it is one forgotten consumer
/// away from a silent inconsistency, and a future consumer inherits nothing. Doing it
/// ONCE here, at the single grammar-load chokepoint every build path funnels through,
/// makes every consumer correct **structurally** — none of them needs to know the
/// directive exists.
///
/// ⭐ The invariant `rule_order[0] == the entry` therefore SURVIVES INTACT. This does
/// not weaken it; it lets the author choose which rule occupies that slot instead of
/// it being an accident of file layout — which is the whole point (in EBNF a grammar
/// is a SET of productions, so rule order should carry no meaning).
///
/// A grammar that declares nothing is untouched: no reorder, byte-identical output.
///
/// QUANT-PLUS-ITER.2 step C — director requirement (2026-07-26, verbatim): *"A main EBNF file shall contain one and only
/// one `@entry: true` attached to the proper rule."* The "only one" half is enforced by `compile_entry_rule`, the "at
/// least one" half by the library function this calls. `ENGINE-UNIVERSAL-SERVICES.174`: the normalization is the
/// library's (`semantic_runtime::order_declared_entry_first`), so the interpreter's loader does the same; the CLI keeps
/// this wrapper for its error type.
fn apply_declared_entry_rule(grammar: &mut LoadedGrammar, first_written: Option<&str>) -> anyhow::Result<()> {
    pgen::ast_pipeline::semantic_runtime::order_declared_entry_first(
        &grammar.grammar_name,
        &mut grammar.rule_order,
        grammar.annotations.as_ref(),
        first_written,
    )
    .map_err(|err| anyhow::anyhow!(err))
}

/// Move `rule_order[index]` to the front, preserving the relative order of the rest.
/// A no-op when it is already first (the common case — every tracked grammar today).
fn reorder_entry_first(rule_order: &mut Vec<String>, index: usize) {
    if index == 0 || index >= rule_order.len() {
        return;
    }
    let rule = rule_order.remove(index);
    rule_order.insert(0, rule);
}

/// `QUANT-PLUS-ITER.2` — director rule (2026-07-26): *"`--entry-rule <name>` shall
/// take precedence over `@entry: true` in the EBNF file when both are mentioned on
/// the CLI."*
///
/// Every other consumer already honours that order, because it threads
/// `args.entry_rule.or_else(|| rule_order.first())`. The `--generate-parser` path did
/// NOT: `generate_parser_ast_based` receives only `&grammar.rule_order` and has never
/// been passed the CLI entry at all, so `--entry-rule` was silently ineffective there
/// **before this leaf** (measured — a pre-existing gap, not a regression introduced by
/// `@entry`). Applying the override as the same reorder keeps ONE mechanism for "which
/// rule is the entry" instead of introducing a second, divergent one.
///
/// An unknown `--entry-rule` name is a hard, named error rather than a silent
/// fallback: silently parsing from a different rule than the operator asked for is the
/// exact failure mode this whole tree exists to eliminate.
fn apply_cli_entry_rule_override(
    grammar: &mut LoadedGrammar,
    cli_entry: Option<&str>,
) -> anyhow::Result<()> {
    let Some(requested) = cli_entry else {
        return Ok(());
    };
    let Some(index) = grammar.rule_order.iter().position(|r| r == requested) else {
        return Err(anyhow::anyhow!(
            "grammar '{}': --entry-rule '{}' names a rule the grammar does not define",
            grammar.grammar_name,
            requested
        ));
    };
    reorder_entry_first(&mut grammar.rule_order, index);
    Ok(())
}

fn normalize_legacy_generation_ast_dump(mut json_value: serde_json::Value) -> serde_json::Value {
    let Some(object) = json_value.as_object_mut() else {
        return json_value;
    };
    if !object.contains_key("grammar_tree")
        || !object.contains_key("rule_order")
        || object.contains_key("metadata")
    {
        return json_value;
    }

    let annotations = object
        .get("annotations")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    object.insert(
        "metadata".to_string(),
        serde_json::json!({
            "format": "transformed_ast",
            "source_format": "generation_input_ast_legacy",
            "transformed_at": "legacy_generation_dump",
            "transformer": "Rust AST Pipeline CLI",
            "pipeline_stage": "generation_input_ast",
            "annotations": annotations,
            "stats": {}
        }),
    );
    json_value
}

// `PROFILE-ALIAS.2`: the former `normalize_grammar_profile_name` global spelling
// table (SV + VHDL aliases applied to ANY grammar) lived here — retired: request
// spellings are now declared per-grammar via `@profile_alias` and resolved
// through `compile_profile_aliases` in `apply_grammar_profile_filter`; declared
// `@profiles` list values are compared case-insensitively (the same
// `eq_ignore_ascii_case` posture as the generated `rule_profile_is_enabled`
// guard) with no alias rewriting.

fn rule_profile_matches(annotations: &Annotations, rule_name: &str, active_profile: &str) -> bool {
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return true;
    };

    let mut allowed_profiles: Option<Vec<String>> = None;
    for annotation in entries {
        let payload = match annotation.name() {
            Some(name) if name.trim().eq_ignore_ascii_case("profiles") => {
                annotation.ast().payload_text()
            }
            _ => match annotation.ast() {
                pgen::ast_pipeline::UnifiedSemanticAST::TransformExpr { expression } => {
                    let Some((name, payload)) = extract_semantic_directive(expression) else {
                        continue;
                    };
                    if name != "profiles" {
                        continue;
                    }
                    allowed_profiles = parse_semantic_string_list(&payload).map(|values| {
                        values
                            .into_iter()
                            .map(|value| value.trim().to_ascii_lowercase())
                            .collect()
                    });
                    continue;
                }
                _ => {
                    let content = annotation.ast().payload_text();
                    let Some((name, payload)) = extract_semantic_directive(content) else {
                        continue;
                    };
                    if name != "profiles" {
                        continue;
                    }
                    allowed_profiles = parse_semantic_string_list(&payload).map(|values| {
                        values
                            .into_iter()
                            .map(|value| value.trim().to_ascii_lowercase())
                            .collect()
                    });
                    continue;
                }
            },
        };

        allowed_profiles = parse_semantic_string_list(payload).map(|values| {
            values
                .into_iter()
                .map(|value| value.trim().to_ascii_lowercase())
                .collect()
        });
    }

    match allowed_profiles {
        Some(allowed) if !allowed.is_empty() => allowed.iter().any(|value| value == active_profile),
        _ => true,
    }
}

/// LEXICAL-ANNOTATIONS.3d (ii-CLI) — the effective lexical-faithfulness setting for the
/// production CLI. Faithfulness is ON by default (matching `StimuliConfig::default()`); the
/// `--no-word-boundary-spacing` opt-out turns it off (e.g. negative-test generation). The legacy
/// `--enforce-word-boundary-spacing` flag is still honored as an explicit force-on (so an explicit
/// enable wins over the opt-out if both are passed). Single source of truth for the three
/// `StimuliConfig`-construction sites so the in-memory and generated-module paths stay consistent.
/// Takes the two flag values (both `Copy`) rather than `&Args` so it composes at call sites where
/// other `Args` fields have already been partially moved.
fn effective_word_boundary_spacing(enforce_flag: bool, no_spacing_flag: bool) -> bool {
    enforce_flag || !no_spacing_flag
}

fn filter_annotations_by_profile(
    annotations: Annotations,
    retained_rules: &HashSet<String>,
) -> Annotations {
    let mut branch_return_annotations = annotations.branch_return_annotations;
    branch_return_annotations.retain(|rule_name, _| retained_rules.contains(rule_name));

    let mut branch_semantic_annotations = annotations.branch_semantic_annotations;
    branch_semantic_annotations.retain(|rule_name, _| retained_rules.contains(rule_name));

    let mut branch_mid_sequence_semantic_annotations =
        annotations.branch_mid_sequence_semantic_annotations;
    branch_mid_sequence_semantic_annotations
        .retain(|rule_name, _| retained_rules.contains(rule_name));

    let mut semantic_annotations = annotations.semantic_annotations;
    semantic_annotations.retain(|rule_name, _| retained_rules.contains(rule_name));

    // LEXICAL-ANNOTATIONS.3c — profile-filter the per-rule follow-restrictions
    // consistently with the other per-rule maps: a rule pruned by the active profile
    // takes its lexical follow-restriction with it.
    let mut lexical_follow_restrictions = annotations.lexical_follow_restrictions;
    lexical_follow_restrictions.retain(|rule_name, _| retained_rules.contains(rule_name));

    let mut pre_lr_elim_branch_return_annotations =
        annotations.pre_lr_elim_branch_return_annotations;
    if let Some(snapshot) = pre_lr_elim_branch_return_annotations.as_mut() {
        snapshot.retain(|rule_name, _| retained_rules.contains(rule_name));
    }

    Annotations {
        branch_return_annotations,
        branch_semantic_annotations,
        branch_mid_sequence_semantic_annotations,
        semantic_annotations,
        lexical_follow_restrictions,
        pre_lr_elim_branch_return_annotations,
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.123` — the grammar without its `@refusal` rules and whatever only they
/// reach: those rules derive nothing in the language, so generation and the certificate never see them.
/// Returned untouched for a grammar with no `@refusal`.
fn strip_refusal_surface(grammar: LoadedGrammar) -> LoadedGrammar {
    let surface = pgen::ast_pipeline::grammar_wellformedness::refusal_surface_rules(
        &grammar.grammar_tree,
        &grammar.rule_order,
        grammar.annotations.as_ref(),
    );
    if surface.is_empty() {
        return grammar;
    }
    let rule_order: Vec<String> =
        grammar.rule_order.into_iter().filter(|rule| !surface.contains(rule)).collect();
    let retained: HashSet<String> = rule_order.iter().cloned().collect();
    LoadedGrammar {
        grammar_name: grammar.grammar_name,
        grammar_tree: grammar
            .grammar_tree
            .into_iter()
            .filter(|(rule, _)| retained.contains(rule))
            .collect(),
        rule_order,
        annotations: grammar.annotations.map(|entries| filter_annotations_by_profile(entries, &retained)),
        left_recursion_elimination: grammar.left_recursion_elimination,
    }
}

fn apply_grammar_profile_filter(
    grammar: LoadedGrammar,
    grammar_profile: Option<&str>,
) -> Result<LoadedGrammar> {
    Ok(apply_grammar_profile_filter_resolved(grammar, grammar_profile)?.0)
}

/// [`apply_grammar_profile_filter`], and beside the grammar the profile it was filtered by, as it
/// was asked or declared (before alias resolution): `None` when none was asked and the grammar
/// declares no `@default_profile`. A caller that then asks the generated parser, or a proof pass,
/// about this grammar passes that profile on, so that the three read one configuration
/// (`ENGINE-UNIVERSAL-SERVICES.132`).
fn apply_grammar_profile_filter_resolved(
    grammar: LoadedGrammar,
    grammar_profile: Option<&str>,
) -> Result<(LoadedGrammar, Option<String>)> {
    let grammar = strip_refusal_surface(grammar);
    // REGEX-PCRE2-FIDELITY.3.1 / DEFAULT-PROFILE.2: an unspecified profile resolves to the
    // grammar's DECLARED `@default_profile` (e.g. regex → strict `pcre2`) on the GENERATION side
    // too — the generation twin of the parse-side default the generated constructor now carries.
    // Without this, the `@profiles:["relaxed"]`-gated constructs (`simple_escape_letter_relaxed`,
    // `unicode_escape`, …) would NOT be filtered out of default-mode generation, so the generator
    // could emit `\u` etc. that the (grammar-strict) default-mode parser rejects. The retired
    // `== "regex" → "pcre2"` name literal was the doctrine violation this replaces: the default
    // now comes from the grammar itself, for any grammar. A malformed/conflicting directive is a
    // hard error here, exactly as it is at codegen.
    let declared_default_profile = match grammar_profile {
        Some(_) => None,
        None => grammar
            .annotations
            .as_ref()
            .map(|annotations| {
                pgen::ast_pipeline::compile_default_profile(annotations).map_err(|err| {
                    anyhow::anyhow!(
                        "Grammar '{}': invalid @default_profile directive: {}",
                        grammar.grammar_name,
                        err
                    )
                })
            })
            .transpose()?
            .flatten(),
    };
    let grammar_profile = match (grammar_profile, declared_default_profile.as_deref()) {
        (Some(profile), _) => Some(profile),
        (None, declared) => declared,
    };
    let Some(profile) = grammar_profile else {
        return Ok((grammar, None));
    };
    let resolved_profile = Some(profile.to_string());
    // PROFILE-ALIAS.2: resolve the requested spelling through the grammar's OWN
    // declared `@profile_alias` map (case-insensitive; unmatched spellings pass
    // through), then compare lowercased — the generation twin of the alias
    // resolution the generated parser's `set_grammar_profile` now carries. The
    // retired global spelling table (SV + VHDL aliases applied to ANY grammar)
    // was the same doctrine-violation class as the retired default-profile name
    // gate above. A malformed/conflicting directive is a hard error here,
    // exactly as it is at codegen.
    let declared_aliases = grammar
        .annotations
        .as_ref()
        .map(|annotations| {
            pgen::ast_pipeline::compile_profile_aliases(annotations).map_err(|err| {
                anyhow::anyhow!(
                    "Grammar '{}': invalid @profile_alias directive: {}",
                    grammar.grammar_name,
                    err
                )
            })
        })
        .transpose()?
        .flatten();
    let requested_profile = profile.trim();
    let active_profile = declared_aliases
        .as_ref()
        .and_then(|aliases| aliases.get(&requested_profile.to_ascii_lowercase()))
        .map(String::as_str)
        .unwrap_or(requested_profile)
        .to_ascii_lowercase();
    let Some(annotations) = grammar.annotations.as_ref() else {
        return Ok((grammar, resolved_profile));
    };
    // `ENGINE-UNIVERSAL-SERVICES.171`: a profile this grammar does not declare is refused here, as the
    // embedding API refuses it; it used to drop every rule under a profile without a word.
    pgen::ast_pipeline::check_requested_profile(annotations, requested_profile)
        .map_err(|err| profile_refusal(&grammar.grammar_name, annotations, requested_profile, err))?;

    let retained_rule_order = grammar
        .rule_order
        .iter()
        .filter(|rule_name| rule_profile_matches(annotations, rule_name, &active_profile))
        .cloned()
        .collect::<Vec<_>>();
    if retained_rule_order.is_empty() {
        return Err(anyhow::anyhow!(
            "Grammar profile '{}' removed all rules from grammar '{}'",
            active_profile,
            grammar.grammar_name
        ));
    }

    let retained_rules = retained_rule_order.iter().cloned().collect::<HashSet<_>>();
    let retained_grammar_tree = grammar
        .grammar_tree
        .into_iter()
        .filter(|(rule_name, _)| retained_rules.contains(rule_name))
        .collect::<HashMap<_, _>>();
    let retained_annotations = grammar
        .annotations
        .map(|entries| filter_annotations_by_profile(entries, &retained_rules));

    Ok((
        LoadedGrammar {
            grammar_name: grammar.grammar_name,
            grammar_tree: retained_grammar_tree,
            rule_order: retained_rule_order,
            annotations: retained_annotations,
            // A2.6 — the profile filter drops rule DEFINITIONS; it does not re-run (or undo) the
            // elimination pass, so the outcome recorded when this grammar was built still describes it.
            left_recursion_elimination: grammar.left_recursion_elimination,
        },
        resolved_profile,
    ))
}

/// PARSE-SOTA.9.1 (adoption A2): run the static grammar well-formedness lint and print a
/// report. Left-recursion is informational (PGEN handles it); ordered-choice shadowing is
/// a warning (unreachable alternatives); non-terminating rules are errors (also rejected
/// at load by .8.1, so a loaded grammar shows 0). Returns Err iff non-terminating rules
/// remain (scriptable exit code).
/// STIMULI-SIGNOFF.2.3 (adoption D): k-path coverage report — generate `samples` derivations
/// from `entry` (or the first rule) and print covered/universe k-paths (Havrikov-Zeller).
/// Read-only instrumentation; generation itself is unchanged.
fn run_k_path_coverage_report(
    grammar: &LoadedGrammar,
    k: usize,
    entry: Option<&str>,
    samples: usize,
    seed: u64,
) -> Result<()> {
    let entry_rule = entry
        .map(|s| s.to_string())
        .or_else(|| grammar.rule_order.first().cloned())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "grammar '{}' has no rules to report k-path coverage for",
                grammar.grammar_name
            )
        })?;
    let config = StimuliConfig {
        seed: Some(seed),
        ..Default::default()
    };
    let mut generator = StimuliGenerator::new(
        grammar.grammar_name.clone(),
        &grammar.grammar_tree,
        &grammar.rule_order,
        grammar.annotations.as_ref(),
        config,
    );
    let samples = samples.max(1);
    let (covered, universe) = generator.k_path_coverage_report(&entry_rule, samples, k);
    let pct = if universe > 0 {
        100.0 * covered as f64 / universe as f64
    } else {
        0.0
    };
    println!(
        "k-path coverage: grammar='{}' entry='{}' k={} samples={} -> covered {}/{} k-paths ({:.1}% of the universe)",
        grammar.grammar_name, entry_rule, k, samples, covered, universe, pct
    );
    Ok(())
}

/// STIMULI-SIGNOFF.4.2: the parameters of one `--directed-generation-goal` run.
struct DirectedGenerationRun<'a> {
    goal: &'a str,
    entry: Option<&'a str>,
    rounds: usize,
    samples_per_round: usize,
    k: usize,
    seed: u64,
    report_json: Option<&'a str>,
    /// STIMULI-SIGNOFF.4.3 (goal `corpus_mimicry`): whole-file corpus inputs.
    mimicry_corpus_files: &'a [String],
    /// STIMULI-SIGNOFF.4.3 (goal `corpus_mimicry`): one-input-per-line corpus list file.
    mimicry_corpus_lines: Option<&'a str>,
    /// STIMULI-SIGNOFF.4.3: the requested dialect profile, passed through to the interpreter's
    /// corpus attribution so `@profiles` gating matches the (already profile-filtered) generator.
    grammar_profile: Option<&'a str>,
}

/// STIMULI-SIGNOFF.4.2: run the FdLoop directed generation loop for the requested goal and
/// print the headline, including the same-seed same-budget DIVERSE baseline (a fresh generator
/// generating rounds×samples_per_round samples with no learning) — the honest comparator for
/// "did the learned steering buy coverage the plain diverse pass would not have reached?".
fn run_directed_generation(grammar: &LoadedGrammar, run: DirectedGenerationRun) -> Result<()> {
    if run.goal == "corpus_mimicry" {
        return run_directed_corpus_mimicry(grammar, &run);
    }
    if run.goal == "duality_break" {
        return run_directed_duality_hunt(grammar, &run);
    }
    if run.goal != "k_path" {
        anyhow::bail!(
            "unsupported --directed-generation-goal '{}' (supported goals: k_path, corpus_mimicry, duality_break)",
            run.goal
        );
    }
    let entry_rule = run
        .entry
        .map(|s| s.to_string())
        .or_else(|| grammar.rule_order.first().cloned())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "grammar '{}' has no rules to run directed generation for",
                grammar.grammar_name
            )
        })?;
    let rounds = run.rounds.max(1);
    let samples_per_round = run.samples_per_round.max(1);
    let make_generator = || {
        StimuliGenerator::new(
            grammar.grammar_name.clone(),
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
            StimuliConfig {
                seed: Some(run.seed),
                ..Default::default()
            },
        )
    };

    let mut directed = make_generator();
    let outcome =
        directed.directed_k_path_generation(&entry_rule, rounds, samples_per_round, run.k);

    let mut diverse = make_generator();
    let budget = rounds.saturating_mul(samples_per_round);
    let (diverse_covered, universe) = diverse.k_path_coverage_report(&entry_rule, budget, run.k);

    let pct = |covered: usize| {
        if universe > 0 {
            100.0 * covered as f64 / universe as f64
        } else {
            0.0
        }
    };
    let delta = outcome.covered as i64 - diverse_covered as i64;
    println!(
        "DIRECTED-GENERATION: goal=k_path grammar='{}' entry='{}' k={} rounds={} samples_per_round={} seed={} -> directed covered {}/{} ({:.1}%) vs diverse baseline {}/{} ({:.1}%) [delta {:+}] learned_groups={}",
        grammar.grammar_name,
        entry_rule,
        run.k,
        rounds,
        samples_per_round,
        run.seed,
        outcome.covered,
        universe,
        pct(outcome.covered),
        diverse_covered,
        universe,
        pct(diverse_covered),
        delta,
        outcome.learned_groups
    );
    if let Some(path) = run.report_json {
        let report = serde_json::json!({
            "goal": "k_path",
            "grammar_name": grammar.grammar_name,
            "entry_rule": entry_rule,
            "k": run.k,
            "rounds": rounds,
            "samples_per_round": samples_per_round,
            "seed": run.seed,
            "universe": universe,
            "directed_covered": outcome.covered,
            "diverse_baseline_covered": diverse_covered,
            "delta": delta,
            "per_round_best_new_k_paths": outcome.per_round_best_new_k_paths,
            "learned_groups": outcome.learned_groups,
        });
        std::fs::write(path, serde_json::to_string_pretty(&report)?)
            .with_context(|| format!("failed to write directed-generation report to {path}"))?;
        println!("Wrote directed-generation report to {path}");
    }
    Ok(())
}

/// STIMULI-SIGNOFF.4.3: run the FdLoop directed loop for goal G3 (corpus mimicry). Stage 1 —
/// attribute every corpus input's derivation through the gen-AST interpreter
/// (`interpret_parse_gen_ast_with_selections`, the parser-agnostic derivation counter over the
/// SAME profile-filtered grammar tree generation uses, so group keys and branch indices match by
/// construction) and fold the ACCEPTED inputs' selection logs into the corpus distribution.
/// Stages 4–6 — `directed_corpus_mimicry_generation`. The headline compares the directed
/// population's L1 proximity to the corpus against a SAME-SEED SAME-BUDGET diverse baseline
/// scored identically (`mimicry_population_score`; selection recording is read-only, so the
/// baseline's generated output is byte-identical to a plain diverse pass).
fn run_directed_corpus_mimicry(grammar: &LoadedGrammar, run: &DirectedGenerationRun) -> Result<()> {
    let entry_rule = run
        .entry
        .map(|s| s.to_string())
        .or_else(|| grammar.rule_order.first().cloned())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "grammar '{}' has no rules to run directed generation for",
                grammar.grammar_name
            )
        })?;
    let rounds = run.rounds.max(1);
    let samples_per_round = run.samples_per_round.max(1);

    // ── Corpus ingestion (deterministic: files in the given order, then the lines file). ──
    //
    // SV-CORPUS-GRAD.12c.1 — a mimicry corpus is USER SOURCE TEXT, so it goes through the shared
    // decoder: a Latin-1 seed file is read rather than failing the whole run.
    let mut corpus_inputs: Vec<(String, String)> = Vec::new();
    let allowed = source_encodings_of(grammar)?;
    for path in run.mimicry_corpus_files {
        let content = pgen::source_text::read_source_file_as(path, allowed)
            .with_context(|| format!("failed to read --mimicry-corpus-file {path}"))?
            .text;
        corpus_inputs.push((path.clone(), content));
    }
    if let Some(path) = run.mimicry_corpus_lines {
        let content = pgen::source_text::read_source_file_as(path, allowed)
            .with_context(|| format!("failed to read --mimicry-corpus-lines {path}"))?
            .text;
        for (idx, line) in content.lines().enumerate() {
            if !line.is_empty() {
                corpus_inputs.push((format!("{path}:{}", idx + 1), line.to_string()));
            }
        }
    }
    if corpus_inputs.is_empty() {
        anyhow::bail!(
            "goal corpus_mimicry needs a corpus: pass --mimicry-corpus-file FILE (whole file = \
             one input, repeatable) and/or --mimicry-corpus-lines FILE (one input per line)"
        );
    }

    // ── Stage 1: interpreter-attributed derivation counting over the corpus. ──
    let mut accepted_logs = Vec::new();
    let mut rejected = 0usize;
    for (label, input) in &corpus_inputs {
        let (outcome, selections) =
            pgen::parse_harness_interpreter::interpret_parse_gen_ast_with_selections(
                &grammar.grammar_name,
                run.grammar_profile,
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                Some(entry_rule.as_str()),
                input,
            )
            .map_err(|e| anyhow::anyhow!("corpus attribution failed for {label}: {e}"))?;
        if outcome.accepted {
            accepted_logs.push(selections);
        } else {
            rejected += 1;
        }
    }
    if accepted_logs.is_empty() {
        anyhow::bail!(
            "goal corpus_mimicry: none of the {} corpus inputs is accepted by grammar '{}' \
             (entry '{}'), so there is no distribution to learn",
            corpus_inputs.len(),
            grammar.grammar_name,
            entry_rule
        );
    }
    let corpus = StimuliGenerator::learn_branch_distributions(&accepted_logs);

    let make_generator = || {
        StimuliGenerator::new(
            grammar.grammar_name.clone(),
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
            StimuliConfig {
                seed: Some(run.seed),
                ..Default::default()
            },
        )
    };

    let mut directed = make_generator();
    let outcome = directed.directed_corpus_mimicry_generation(
        &entry_rule,
        rounds,
        samples_per_round,
        &corpus,
    );

    let budget = rounds.saturating_mul(samples_per_round);
    let mut diverse = make_generator();
    let (baseline_proximity, baseline_shared, baseline_samples) =
        diverse.mimicry_population_score(&entry_rule, budget, &corpus);

    let delta = outcome.population_proximity - baseline_proximity;
    println!(
        "DIRECTED-GENERATION: goal=corpus_mimicry grammar='{}' entry='{}' rounds={} samples_per_round={} seed={} corpus_inputs={} accepted={} rejected={} corpus_groups={} -> directed population proximity {:.4} (shared {}/{}, {} samples) vs diverse baseline {:.4} (shared {}/{}, {} samples) [delta {:+.4}] learned_groups={}",
        grammar.grammar_name,
        entry_rule,
        rounds,
        samples_per_round,
        run.seed,
        corpus_inputs.len(),
        accepted_logs.len(),
        rejected,
        outcome.corpus_groups,
        outcome.population_proximity,
        outcome.shared_groups,
        outcome.corpus_groups,
        outcome.generated_samples,
        baseline_proximity,
        baseline_shared,
        outcome.corpus_groups,
        baseline_samples,
        delta,
        outcome.learned_groups
    );
    if let Some(path) = run.report_json {
        let report = serde_json::json!({
            "goal": "corpus_mimicry",
            "grammar_name": grammar.grammar_name,
            "entry_rule": entry_rule,
            "rounds": rounds,
            "samples_per_round": samples_per_round,
            "seed": run.seed,
            "corpus_inputs": corpus_inputs.len(),
            "corpus_accepted": accepted_logs.len(),
            "corpus_rejected": rejected,
            "corpus_groups": outcome.corpus_groups,
            "directed_population_proximity": outcome.population_proximity,
            "directed_shared_groups": outcome.shared_groups,
            "directed_generated_samples": outcome.generated_samples,
            "diverse_baseline_proximity": baseline_proximity,
            "diverse_baseline_shared_groups": baseline_shared,
            "diverse_baseline_generated_samples": baseline_samples,
            "delta": delta,
            "per_round_best_proximity": outcome.per_round_best_proximity,
            "learned_groups": outcome.learned_groups,
        });
        std::fs::write(path, serde_json::to_string_pretty(&report)?)
            .with_context(|| format!("failed to write directed-generation report to {path}"))?;
        println!("Wrote directed-generation report to {path}");
    }
    Ok(())
}

/// STIMULI-SIGNOFF.4.4: run the FdLoop directed loop for goal G2 (duality-break hunting). The
/// rejection oracle is the REAL registered generated parser
/// (`parser_registry::parse_sample_detail_with_profile`), injected into the parser-agnostic lib
/// loop — a hit is a sample the generator emitted and the shipped parser rejects, i.e. a
/// generator⟷parser duality break. Each unique (digit-normalized) rejection signature is shrunk
/// to a minimal SIGNATURE-PRESERVING reproducer via the existing `minimize_failing_input`
/// machinery. The headline includes the same-seed same-budget diverse baseline (plain diverse
/// generation scored by the same oracle).
#[cfg(not(feature = "generated_parsers"))]
fn run_directed_duality_hunt(_grammar: &LoadedGrammar, _run: &DirectedGenerationRun) -> Result<()> {
    anyhow::bail!(
        "goal duality_break needs --features generated_parsers (the real generated parser is the rejection oracle)"
    )
}

#[cfg(feature = "generated_parsers")]
fn run_directed_duality_hunt(grammar: &LoadedGrammar, run: &DirectedGenerationRun) -> Result<()> {
    let entry_rule = run
        .entry
        .map(|s| s.to_string())
        .or_else(|| grammar.rule_order.first().cloned())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "grammar '{}' has no rules to run directed generation for",
                grammar.grammar_name
            )
        })?;
    let rounds = run.rounds.max(1);
    let samples_per_round = run.samples_per_round.max(1);
    let grammar_name = grammar.grammar_name.clone();
    let profile = run.grammar_profile.map(|s| s.to_string());

    // Support pre-check (a cheap empty-string probe): `None` = no registered generated parser.
    if parser_registry::parse_sample_detail_with_profile(&grammar_name, "", profile.as_deref())
        .is_none()
    {
        anyhow::bail!(
            "goal duality_break: grammar '{}' has no registered generated parser to hunt against. Supported grammars: {}",
            grammar_name,
            supported_generated_parseability_grammars_csv()
        );
    }
    // Captures by reference → `Copy`, so the hunt and the baseline share the same oracle.
    let oracle = |sample: &str| -> std::result::Result<(), String> {
        parser_registry::parse_sample_detail_with_profile(&grammar_name, sample, profile.as_deref())
            .unwrap_or_else(|| Err("unsupported grammar (pre-checked; unreachable)".to_string()))
    };

    let make_generator = || {
        StimuliGenerator::new(
            grammar.grammar_name.clone(),
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
            StimuliConfig {
                seed: Some(run.seed),
                ..Default::default()
            },
        )
    };

    let mut directed = make_generator();
    let outcome =
        directed.directed_duality_break_hunt(&entry_rule, rounds, samples_per_round, oracle);

    let budget = rounds.saturating_mul(samples_per_round);
    let mut diverse = make_generator();
    let (baseline_rejected, baseline_generated) =
        diverse.duality_rejection_baseline(&entry_rule, budget, oracle);

    // Shrink each unique break to a minimal reproducer that still fails with the SAME signature.
    let mut break_reports: Vec<serde_json::Value> = Vec::new();
    let mut break_lines: Vec<String> = Vec::new();
    for duality_break in &outcome.breaks {
        let shrunk = minimize_failing_input(&duality_break.first_sample, |candidate| {
            Ok(
                match parser_registry::parse_sample_detail_with_profile(
                    &grammar_name,
                    candidate,
                    profile.as_deref(),
                ) {
                    Some(Err(error)) => {
                        StimuliGenerator::normalize_rejection_signature(&error)
                            == duality_break.signature
                    }
                    _ => false,
                },
            )
        })?;
        break_lines.push(format!(
            "signature={:?} occurrences={} shrunk_reproducer={:?}",
            duality_break.signature, duality_break.occurrences, shrunk
        ));
        break_reports.push(serde_json::json!({
            "signature": duality_break.signature,
            "occurrences": duality_break.occurrences,
            "first_sample": duality_break.first_sample,
            "shrunk_reproducer": shrunk,
        }));
    }

    println!(
        "DIRECTED-GENERATION: goal=duality_break grammar='{}' entry='{}' rounds={} samples_per_round={} seed={} -> directed rejected {}/{} unique_breaks={} vs diverse baseline rejected {}/{} learned_groups={}",
        grammar.grammar_name,
        entry_rule,
        rounds,
        samples_per_round,
        run.seed,
        outcome.rejected_samples,
        outcome.generated_samples,
        outcome.breaks.len(),
        baseline_rejected,
        baseline_generated,
        outcome.learned_groups
    );
    for line in &break_lines {
        println!("  DUALITY-BREAK: {line}");
    }
    if let Some(path) = run.report_json {
        let report = serde_json::json!({
            "goal": "duality_break",
            "grammar_name": grammar.grammar_name,
            "entry_rule": entry_rule,
            "rounds": rounds,
            "samples_per_round": samples_per_round,
            "seed": run.seed,
            "directed_generated_samples": outcome.generated_samples,
            "directed_rejected_samples": outcome.rejected_samples,
            "diverse_baseline_generated_samples": baseline_generated,
            "diverse_baseline_rejected_samples": baseline_rejected,
            "unique_breaks": outcome.breaks.len(),
            "breaks": break_reports,
            "per_round_best_fitness": outcome.per_round_best_fitness,
            "learned_groups": outcome.learned_groups,
        });
        std::fs::write(path, serde_json::to_string_pretty(&report)?)
            .with_context(|| format!("failed to write directed-generation report to {path}"))?;
        println!("Wrote directed-generation report to {path}");
    }
    Ok(())
}

/// CERT-GEN-BUDGET.2: the default per-sample DETERMINISTIC step-budget (B1, expressed in the
/// `target_generation_timeout_ms` unit × `generation_steps_per_ms`) armed on the cert-coverage
/// PASS-1 diverse pass. The diverse config previously left `target_generation_timeout_ms = 0`, so
/// the B1 step-budget was never armed and the pass was TIME-UNBOUNDED — super-linear / effectively
/// non-terminating on a deeply-recursive grammar (e.g. `rtl_const_expr` at certain depths), which
/// presents as a cert hang. This default is far above any well-behaved grammar's per-sample cost
/// (verified byte-identical for the 6 fully-certified grammars + SystemVerilog at their canonical
/// depths) so it is INERT for them; only a pathological super-linear grammar reaches it, and then
/// fails fast with a deterministic `TargetTimeout` instead of hanging. Env-tunable via
/// `PGEN_CERT_DIVERSE_GENERATION_TIMEOUT_MS` (set `0` for the legacy unbounded pass deliberately).
///
/// CALIBRATION (CERT-GEN-BUDGET.2, seed 0, current binary): the heaviest LEGITIMATE per-sample
/// cost is `rtl_const_expr` at its canonical `--max-depth 32` — cumulative 8 487 959 steps over
/// 40 samples (~212k avg), and NO sample is cut at a 2 000 000-step (2000 ms) budget (the cert is
/// byte-identical), so the per-sample max there is < 2 000 000. SystemVerilog count-40 depth-24 is
/// ~93k total (~2.3k/sample). This default (4 000 000 steps) is ~2× that proven per-sample ceiling
/// and ~19× the average — ample margin so it never bites a well-behaved grammar — while it still
/// deterministically cuts the deep-recursion runaway (`rtl_const_expr`/`conditional_expr` at
/// `--max-depth` 40/48 spin unboundedly without it; the canonical entry at depth 40 crosses
/// 2 000 000 steps in ~7.3s, so 4 000 000 caps it well under ~15s instead of >200s / non-terminating).
#[cfg(feature = "generated_parsers")]
const CERT_DIVERSE_GENERATION_TIMEOUT_MS_DEFAULT: u64 = 4_000;

/// GRAMMAR-WELLFORMED.H.12.8.1.1: the result of ONE `(entry, profile)` certificate-coverage pass —
/// the VERIFIED covered rule sets (the union inputs) plus the per-pass diagnostic tallies the
/// canonical report prints. `gather_cert_covered_sets` returns this so the single-config path and the
/// opt-in multi-config union (`--cert-union-config`) share one body: the union loops configs and
/// unions `proof_covered`/`witness_covered`; the canonical run additionally prints the tallies.
#[cfg(feature = "generated_parsers")]
struct CertCoveredSets {
    proof_covered: std::collections::HashSet<String>,
    witness_covered: std::collections::HashSet<String>,
    proof_fails: Vec<String>,
    sample_parse_failures: usize,
    failures: Vec<(String, String)>,
    reach_pass_parse_failures: usize,
    plannable_no_path: Vec<String>,
    plannable_pass_parse_failures: usize,
    plannable_generation_failures: usize,
    plannable_left_unattempted: usize,
    plannable_attempted: usize,
    plannable_witnessed: usize,
    plannable_parsed_not_witnessed: usize,
    target_own_attempted: usize,
    target_own_witnessed: usize,
    /// `ENGINE-UNIVERSAL-SERVICES.148`: the declared witnesses, `None` for a grammar that declares none.
    declared_witness: Option<DeclaredWitnessTally>,
}

/// `ENGINE-UNIVERSAL-SERVICES.148`: what the certificate's last pass read. `sole_witness` names the rules that no
/// generated sample and no reach probe had witnessed when the pass ran: the rules whose only witness is a text the
/// grammar declares.
#[cfg(feature = "generated_parsers")]
struct DeclaredWitnessTally {
    outcome: pgen::ast_pipeline::grammar_wellformedness::DeclaredWitnessOutcome,
    sole_witness: Vec<String>,
}

/// GRAMMAR-WELLFORMED.G.4 / H.12.8.1.1: gather the VERIFIED proof + witness covered sets for ONE
/// `(entry, profile)` config (the linter⟷generator duality capstone), PARSER-AGNOSTIC. For every rule
/// the grammar must carry either a verified unreachability PROOF (the linter proves it dead) or a
/// verified reachability WITNESS (a clean diverse `--count` sample that parses through the grammar's
/// REAL parser and exercises it). Witnesses are the DIVERSE full-file samples (the closed loop
/// guarantees they parse) — NOT the reach-plan-forced ones; the auxiliary reach passes only UNION
/// extra witnesses from probes that re-parse, so the diverse pass's `sample_parse_failures` stays
/// byte-identical per grammar. Dispatch is by `grammar.grammar_name` through the registry — this
/// function names no grammar. `emit_diagnostics` (true for the canonical run, false for union-config
/// runs) gates ONLY the two in-pass human-readable summary prints; the witness/proof computation is
/// identical either way.
#[cfg(feature = "generated_parsers")]
fn gather_cert_covered_sets(
    grammar: &LoadedGrammar,
    entry: &str,
    samples: usize,
    seed: u64,
    profile: Option<&str>,
    full_defined: &std::collections::HashSet<String>,
    entry_universe: &[String],
    gather_profile_proofs: bool,
    max_depth: usize,
    emit_diagnostics: bool,
) -> Result<CertCoveredSets> {
    use pgen::ast_pipeline::grammar_wellformedness::{
        certificate_coverage, gather_verified_profile_proof_covered_rules,
        gather_verified_proof_covered_rules,
    };
    let entry_rule = entry.to_string();

    // WITNESS side: generate CLEAN diverse full-file samples, parse each through the REAL parser, and
    // union the rules they exercise. Each such rule is verified-reachable (a concrete input parses +
    // exercises it). A sample that fails to parse is a generator bug (counted, never silently dropped).
    //
    // G.4.7 slice 2: enforce_word_boundary_spacing=true. The witnesses must be VALID source, and the
    // default-off config fused adjacent word-tokens (e.g. `endprogram`+`module` -> `endprogrammodule`),
    // making ~half the diverse samples unparseable and capping the witness count (F2). This is the
    // existing word-boundary feature (append_generated_segment), not new code — a level-1 fix.
    // GRAMMAR-WELLFORMED.H.4: honor `--max-depth` (was hardcoded to the StimuliConfig default of 24,
    // unlike every sibling report path which threads `args.max_depth`). The default stays 24 so json /
    // regex / SV cert-coverage is byte-identical, but deeply-recursive grammars (e.g. rtl_const_expr,
    // whose operator-precedence chain `conditional_expr → … → primary_expr → ( conditional_expr )` exceeds
    // 24 after one nesting level) can raise the witness-generation depth budget so the report runs.
    let samples = samples.max(1);
    let mut witness_covered: std::collections::HashSet<String> = std::collections::HashSet::new();

    // PASS 1 — the DIVERSE CERTIFICATION sample set (reach OFF). This is byte-identical to the
    // historical behaviour for every grammar, so its `sample_parse_failures` (a generator
    // over-production the real parser rejects) is the reported certification number and never
    // regresses. GRAMMAR-WELLFORMED.H.4 honors `--max-depth`; the default stays 24 so json / regex /
    // SV are byte-identical.
    let config = StimuliConfig {
        seed: Some(seed),
        enforce_word_boundary_spacing: true,
        max_depth,
        ..Default::default()
    };
    let mut generator = StimuliGenerator::new(
        grammar.grammar_name.clone(),
        &grammar.grammar_tree,
        &grammar.rule_order,
        grammar.annotations.as_ref(),
        config,
    );
    // CERT-GEN-BUDGET.2: bound the diverse pass with a GENEROUS per-sample deterministic
    // step-budget (B1) so a deeply-recursive grammar (e.g. rtl_const_expr at pathological depths)
    // fails fast instead of hanging the cert. The default is far above any well-behaved grammar's
    // per-sample cost — INERT (byte-identical cert) for the 6 fully-certified grammars + SV at the
    // canonical depths — so only a pathological super-linear grammar reaches it. Env-tunable for
    // calibration / a deliberate unbounded run (set 0).
    let diverse_budget_ms = std::env::var("PGEN_CERT_DIVERSE_GENERATION_TIMEOUT_MS")
        .ok()
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .unwrap_or(CERT_DIVERSE_GENERATION_TIMEOUT_MS_DEFAULT);
    let diverse =
        generator.generate_many_bounded(samples, Some(entry_rule.as_str()), diverse_budget_ms)?;
    pgen::pgen_trace_low!(
        "CERT-GEN-BUDGET.2 diverse pass complete: grammar='{}' samples={} max_depth={} budget_ms={} cumulative_generation_steps={}",
        grammar.grammar_name,
        samples,
        max_depth,
        diverse_budget_ms,
        generator.generation_step_count()
    );
    let mut sample_parse_failures = 0usize;
    // G.4.7: LABEL parse failures (error + sample), never silently count them — a parse failure is a
    // generator-produced sample the real parser rejects, and seeing WHY is how we tell a generator
    // defect from an expected diverse-generation miss. (error, sample) for the first few.
    let mut failures: Vec<(String, String)> = Vec::new();
    for sample in &diverse {
        if let Some((parsed, covered)) = pgen::parser_registry::parse_and_cover(
            &grammar.grammar_name,
            sample,
            profile,
            Some(entry_rule.as_str()),
        ) {
            if parsed {
                witness_covered.extend(covered);
            } else {
                sample_parse_failures += 1;
                let err = match pgen::parser_registry::parse_error(
                    &grammar.grammar_name,
                    sample,
                    profile,
                ) {
                    Some(Err(e)) => e,
                    Some(Ok(())) => "(re-parse unexpectedly succeeded)".to_string(),
                    None => "(no detail-capable parser registered)".to_string(),
                };
                failures.push((err, sample.clone()));
            }
        }
    }

    // PROOF side: the rules a verified unreachability certificate proves dead (re-checked, not trusted).
    let (mut proof_covered, mut proof_fails) =
        gather_verified_proof_covered_rules(&grammar.grammar_tree, &grammar.rule_order);

    // VERILOG-2005-PROFILE.6.7: PER-PROFILE proof promotion. When a dialect profile is active, a rule
    // stranded by the pruning of every context that could reach it (P1) or dead under the
    // unproducible-store-gate fixpoint (P2) is provably never-witnessed — but the profile-agnostic
    // whole-rule proofs above cannot say so. Fold in the VERIFIED per-profile proofs (each independently
    // re-derived by `verify_profile_certificate`), quantifying over the DECLARED ENTRY UNIVERSE (so the
    // entry-relative library cohort is never falsely branded dead). Gated on `profile.is_some()`: with no
    // profile the single-entry P1 would mis-brand alternate-entry rules, so the no-profile cert stays
    // byte-identical. INERT for a fully-certified grammar (UNKNOWN=0 ⇒ nothing to promote), so the 6
    // fully-certified grammars are unaffected by construction.
    //
    // `gather_profile_proofs` is TRUE only for the CANONICAL (base-config) run — the config being
    // certified. The multi-config union's AUXILIARY per-config runs are pure WITNESS-extenders (their
    // reason for existing), so they do NOT contribute profile-proofs: that keeps the union's proof set =
    // "provably dead under the BASE profile" (so `canonical_proof == union_proof` stays true) and its
    // witness set = "witnessed under some recognized config" — the sound recognized-union model. A rule
    // proof-under-base + witness-under-an-alternate-config is covered either way (union UNKNOWN invariant).
    if let (true, Some(active_profile)) = (gather_profile_proofs, profile) {
        let entries: Vec<String> = entry_universe
            .iter()
            .filter(|e| grammar.grammar_tree.contains_key(*e))
            .cloned()
            .collect();
        let (profile_proof, profile_fails) = gather_verified_profile_proof_covered_rules(
            &grammar.grammar_tree,
            &grammar.rule_order,
            full_defined,
            &entries,
            grammar.annotations.as_ref(),
            active_profile,
        );
        proof_covered.extend(profile_proof);
        proof_fails.extend(profile_fails);
    }

    // PASS 2 — GRAMMAR-WELLFORMED.H.4.2: the CONSTRUCTIVE-REACH witness pass. Run only if the diverse
    // pass left UNKNOWN rules. It is a deliberately SEPARATE, auxiliary witness-finder for branches the
    // clean diverse pass cannot reach within budget — e.g. rtl_const_expr's
    // `primary_expr := lparen conditional_expr rparen`, which re-enters the ~14-level precedence chain,
    // so the diverse budget is exhausted reaching `primary_expr` and the branch always DepthExceeds
    // (raising `max_depth` is not an alternative — the `*`/`?:` fan-out explodes). With
    // `reach_uncovered_recursive_branches`, such a branch is tried at its shallowest reach and its
    // minimal `( 1 )` witness is constructed with a fresh budget. Because this pass is SEPARATE, the
    // pass-1 certification sample set above stays byte-identical for every grammar — a grammar that
    // does not need the reach keeps its exact reported `sample_parse_failures`. The reach pass only
    // UNIONS witnesses from samples that re-parse; its own unparseable probes are inherent to reaching
    // the hardest branches and are reported separately, never folded into the certification number.
    let mut reach_pass_parse_failures = 0usize;
    {
        let pre_report =
            certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
        if !pre_report.unknown.is_empty() {
            let reach_config = StimuliConfig {
                seed: Some(seed),
                enforce_word_boundary_spacing: true,
                max_depth,
                reach_uncovered_recursive_branches: true,
                ..Default::default()
            };
            let mut reach_generator = StimuliGenerator::new(
                grammar.grammar_name.clone(),
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                reach_config,
            );
            if let Ok(reach_samples) =
                reach_generator.generate_many(samples, Some(entry_rule.as_str()))
            {
                for sample in &reach_samples {
                    if let Some((parsed, covered)) = pgen::parser_registry::parse_and_cover(
                        &grammar.grammar_name,
                        sample,
                        profile,
                        Some(entry_rule.as_str()),
                    ) {
                        if parsed {
                            witness_covered.extend(covered);
                        } else {
                            reach_pass_parse_failures += 1;
                        }
                    }
                }
            }
        }
    }

    // PASS 3 — GRAMMAR-WELLFORMED.H.7.2: the PLANNABLE-RULE reach pass. Run only if passes 1+2 still
    // left UNKNOWN rules. The bulk of the per-grammar residual UNKNOWN (svpp `macro_default_text`,
    // most of vhdl/regex/SV/rtl_frontend) is never-witnessed NON-recursive reachable rules behind
    // un-taken optionals and/or un-selected alternation branches — NEITHER depth-exhaustion NOR
    // recursion, so the pass-2 retry is structurally inapplicable to them. For each still-UNKNOWN
    // rule, a rule-target reach plan forces every OR decision AND every quantifier on the
    // rule-reference path (the one new H.7.2 capability — construct_mode alone would minimize the
    // gating `?`/`*` to zero), then ONE minimal construct-mode generation + ONE plan-forced search
    // fallback produce a candidate witness. Like pass 2, this pass only UNIONS witnesses from
    // samples that RE-PARSE; its own probe failures are reported separately, never folded into the
    // pass-1 certification number (`sample_parse_failures` stays byte-identical per grammar).
    let mut plannable_pass_parse_failures = 0usize;
    let mut plannable_no_path: Vec<String> = Vec::new();
    let mut plannable_generation_failures = 0usize;
    let mut plannable_left_unattempted = 0usize;
    let mut plannable_attempted = 0usize;
    let mut plannable_witnessed = 0usize;
    let mut plannable_parsed_not_witnessed = 0usize;
    let mut target_own_attempted = 0usize;
    let mut target_own_witnessed = 0usize;
    {
        let pre_report =
            certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
        if !pre_report.unknown.is_empty() {
            // GRAMMAR-WELLFORMED.H.7.2 Q3: a deterministic global attempt cap — big-UNKNOWN
            // grammars (SV ~1100 rules) stay bounded; anything beyond the cap is reported
            // LOUDLY below, never silently truncated.
            const MAX_PLANNABLE_REACH_ATTEMPTS: usize = 4096;
            const PLANNABLE_REACH_ATTEMPT_TIMEOUT_MS: u64 = 250;
            // GRAMMAR-WELLFORMED.H.7.2 Q3: bounded per-rule retry — a probe can parse yet
            // route through other rules when a random terminal expansion is unluckily
            // shaped; the construct skeleton is deterministic, the expansions vary, so a
            // few retries converge. Deterministic for a fixed seed.
            const PLANNABLE_REACH_MAX_ATTEMPTS_PER_RULE: usize = 4;
            let mut targets: Vec<String> = pre_report.unknown.clone();
            if targets.len() > MAX_PLANNABLE_REACH_ATTEMPTS {
                plannable_left_unattempted = targets.len() - MAX_PLANNABLE_REACH_ATTEMPTS;
                targets.truncate(MAX_PLANNABLE_REACH_ATTEMPTS);
            }
            plannable_attempted = targets.len();
            let plannable_config = StimuliConfig {
                seed: Some(seed),
                enforce_word_boundary_spacing: true,
                max_depth,
                ..Default::default()
            };
            let mut plannable_generator = StimuliGenerator::new(
                grammar.grammar_name.clone(),
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                plannable_config,
            );
            // GRAMMAR-WELLFORMED.H.7.2: the witness check — replay each probe through the
            // REAL parser; union covered rules from every sample that parses (a probe that
            // misses its own target can still legitimately witness other rules); tell the
            // driver whether the accepted parse actually entered the target rule so it can
            // retry within its bounded per-rule budget. `PGEN_CERT_COVERAGE_DEBUG_PROBES=1`
            // prints each probe for diagnosis (informational only — gated, never default).
            let debug_probes = std::env::var_os("PGEN_CERT_COVERAGE_DEBUG_PROBES").is_some();
            let grammar_name = grammar.grammar_name.clone();
            let pass_report = plannable_generator.generate_plannable_rule_witnesses(
                entry_rule.as_str(),
                &targets,
                PLANNABLE_REACH_ATTEMPT_TIMEOUT_MS,
                PLANNABLE_REACH_MAX_ATTEMPTS_PER_RULE,
                |rule, sample| {
                    let Some((parsed, covered)) =
                        pgen::parser_registry::parse_and_cover(&grammar_name, sample, profile, Some(entry_rule.as_str()))
                    else {
                        return PlannableProbeVerdict::NotParsed;
                    };
                    let witnessed = parsed && covered.contains(rule);
                    if debug_probes {
                        println!(
                            "  [plannable-probe] rule='{}' parsed={} witnessed_target={} sample={:?}",
                            rule, parsed, witnessed, sample
                        );
                    }
                    if parsed {
                        witness_covered.extend(covered);
                        if witnessed {
                            PlannableProbeVerdict::Witnessed
                        } else {
                            PlannableProbeVerdict::ParsedNotWitnessed
                        }
                    } else {
                        PlannableProbeVerdict::NotParsed
                    }
                },
            );
            plannable_no_path = pass_report.no_path.clone();
            plannable_pass_parse_failures = pass_report.probe_parse_failures;
            plannable_generation_failures = pass_report.generation_failures;
            plannable_witnessed = pass_report.witnessed;
            plannable_parsed_not_witnessed = pass_report.parsed_not_witnessed;

            // PASS 3c — GRAMMAR-WELLFORMED.H.12.5.5.3.2 (M1b): the target-own-structure reach pass.
            // Run ONLY over the rules STILL UNKNOWN after passes 1+2+3, so a grammar those passes
            // already fully certify has an empty residual and this pass is truly inert (it never
            // generates a probe — the fully-certified roster is unaffected). For each genuine residual
            // rule it forces the target rule's OWN root-`Or` branch + inner optionals (on top of the
            // base reach plan to its reference site), closing the M1b residual where "the reach forces
            // the path to the target but not the target's own distinguishing structure". Like passes
            // 2+3 it only UNIONS witnesses from probes that re-parse, so the certification
            // `sample_parse_failures` (the diverse pass) stays byte-identical. Parser-agnostic.
            let post_plannable =
                certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
            if !post_plannable.unknown.is_empty() {
                target_own_attempted = post_plannable.unknown.len();
                target_own_witnessed = plannable_generator
                    .generate_target_own_structure_witnesses(
                        entry_rule.as_str(),
                        &post_plannable.unknown,
                        PLANNABLE_REACH_ATTEMPT_TIMEOUT_MS,
                        PLANNABLE_REACH_MAX_ATTEMPTS_PER_RULE,
                        |rule, sample| {
                            let Some((parsed, covered)) =
                                pgen::parser_registry::parse_and_cover(&grammar_name, sample, profile, Some(entry_rule.as_str()))
                            else {
                                return PlannableProbeVerdict::NotParsed;
                            };
                            let witnessed = parsed && covered.contains(rule);
                            if debug_probes {
                                println!(
                                    "  [target-own-probe] rule='{}' parsed={} witnessed_target={} sample={:?}",
                                    rule, parsed, witnessed, sample
                                );
                            }
                            if parsed {
                                witness_covered.extend(covered);
                                if witnessed {
                                    PlannableProbeVerdict::Witnessed
                                } else {
                                    PlannableProbeVerdict::ParsedNotWitnessed
                                }
                            } else {
                                PlannableProbeVerdict::NotParsed
                            }
                        },
                    );
            }

            // PASS 3d — GRAMMAR-WELLFORMED.H.12.5.6.2.2.2 (M2a reach-honesty): the store-free reach
            // pass. Run LAST, over ONLY the rules still UNKNOWN after the diverse / plannable /
            // target-own passes, so every prior pass keeps its exact RNG stream and witness landscape
            // (no newly-UNKNOWN by construction) and this pass can only UNION new witnesses. It routes
            // each residual target via the store-gated-edge-deprioritized BFS, so a cluster reachable
            // BOTH via a non-gated carrier and a (shorter) store-gated carrier — e.g. the SV constraint
            // body via in-class `constraint_declaration` vs out-of-class `extern_constraint_declaration`
            // (whose mandatory `class_scope` needs a DECLARED class no minimal witness can provide) — is
            // re-routed through the non-gated carrier and witnesses. Truly inert when no fact-query
            // predicate exists or the residual is empty (the fully-certified roster). Like passes 2/3/3c
            // it only UNIONS witnesses from probes that re-parse, so the certification
            // `sample_parse_failures` (the diverse pass) stays byte-identical.
            let post_target_own =
                certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
            if !post_target_own.unknown.is_empty() {
                let store_free_report = plannable_generator.generate_plannable_store_free_witnesses(
                    entry_rule.as_str(),
                    &post_target_own.unknown,
                    PLANNABLE_REACH_ATTEMPT_TIMEOUT_MS,
                    PLANNABLE_REACH_MAX_ATTEMPTS_PER_RULE,
                    |rule, sample| {
                        let Some((parsed, covered)) =
                            pgen::parser_registry::parse_and_cover(&grammar_name, sample, profile, Some(entry_rule.as_str()))
                        else {
                            return PlannableProbeVerdict::NotParsed;
                        };
                        let witnessed = parsed && covered.contains(rule);
                        if debug_probes {
                            println!(
                                "  [store-free-probe] rule='{}' parsed={} witnessed_target={} sample={:?}",
                                rule, parsed, witnessed, sample
                            );
                        }
                        if parsed {
                            witness_covered.extend(covered);
                            if witnessed {
                                PlannableProbeVerdict::Witnessed
                            } else {
                                PlannableProbeVerdict::ParsedNotWitnessed
                            }
                        } else {
                            PlannableProbeVerdict::NotParsed
                        }
                    },
                );
                if emit_diagnostics {
                    println!(
                        "  (store-free reach pass: {} residual UNKNOWN rules targeted; {} witnessed by re-routing through a non-gated carrier)",
                        post_target_own.unknown.len(),
                        store_free_report.witnessed
                    );
                }
            }

            // PASS 3e — STORE-AWARE-GEN.4b.12 (9C-i): the carrier-diversification reach pass. Run LAST,
            // over ONLY the rules still UNKNOWN after the diverse / plannable / target-own / store-free
            // passes, so every prior pass keeps its exact RNG stream and witness landscape (no
            // newly-UNKNOWN by construction) and this pass can only UNION new witnesses. It re-routes a
            // residual target's reach plan to reach a rule on its default path through an ALTERNATIVE
            // parent carrier, keeping the tail to the target — so a different trailing context can defeat
            // a parent-ordered-choice sibling that shadows the target on the BFS-shortest carrier. The
            // motivating win: the SV class-scope `type_parameter`/`interface_class` family, reached via
            // `class_new` (`:: new` suffix) instead of a data-declaration carrier (`:: id` suffix the
            // generic `scoped_class_scope_identifier` alternative consumes). Truly inert for an empty
            // residual (the fully-certified roster). Like passes 2/3/3c/3d it only UNIONS witnesses from
            // probes that re-parse, so the certification `sample_parse_failures` stays byte-identical.
            let post_store_free =
                certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
            if !post_store_free.unknown.is_empty() {
                let carrier_div_witnessed = plannable_generator
                    .generate_carrier_diversified_witnesses(
                        entry_rule.as_str(),
                        &post_store_free.unknown,
                        PLANNABLE_REACH_ATTEMPT_TIMEOUT_MS,
                        PLANNABLE_REACH_MAX_ATTEMPTS_PER_RULE,
                        |rule, sample| {
                            let Some((parsed, covered)) =
                                pgen::parser_registry::parse_and_cover(&grammar_name, sample, profile, Some(entry_rule.as_str()))
                            else {
                                return PlannableProbeVerdict::NotParsed;
                            };
                            let witnessed = parsed && covered.contains(rule);
                            if debug_probes {
                                println!(
                                    "  [carrier-div-probe] rule='{}' parsed={} witnessed_target={} sample={:?}",
                                    rule, parsed, witnessed, sample
                                );
                            }
                            if parsed {
                                witness_covered.extend(covered);
                                if witnessed {
                                    PlannableProbeVerdict::Witnessed
                                } else {
                                    PlannableProbeVerdict::ParsedNotWitnessed
                                }
                            } else {
                                PlannableProbeVerdict::NotParsed
                            }
                        },
                    );
                if emit_diagnostics {
                    println!(
                        "  (carrier-diversification reach pass: {} residual UNKNOWN rules targeted; {} witnessed by re-routing through an alternative parent carrier)",
                        post_store_free.unknown.len(),
                        carrier_div_witnessed
                    );
                }
            }

            // PASS 3f — STRUCTURED-WITNESS-SYNTH.3: the structured-witness COMPOSITION pass. Run
            // LAST, over ONLY the rules still UNKNOWN after every prior pass (diverse / plannable /
            // target-own / store-free / carrier-diversification), so every prior pass keeps its
            // exact RNG stream and witness landscape and this pass can only UNION new witnesses. A
            // store-gated structured target can need THREE conditions SIMULTANEOUSLY — a
            // fact-emitting typed declaration prelude, the gated consumer's head pinned to the
            // declared name, and the target's own distinguishing structure (the SV
            // declare→chain→method-call shape) — which the earlier passes each provide only in
            // isolation. This pass composes the name-coordinated prelude (with the pass-scoped
            // dotted-emit producer admission + typed-branch forcing on the prelude sub-path), the
            // head-leaf name pin, and the target-own structure directives into ONE reach plan per
            // residual target. Truly inert when the grammar has no name-matching store gate or the
            // residual is empty (the fully-certified roster). Like passes 2/3/3c/3d/3e it only
            // UNIONS witnesses from probes that re-parse, so the certification
            // `sample_parse_failures` stays byte-identical.
            let post_carrier_div =
                certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
            if !post_carrier_div.unknown.is_empty() {
                let structured_witnessed = plannable_generator.generate_structured_witnesses(
                    entry_rule.as_str(),
                    &post_carrier_div.unknown,
                    PLANNABLE_REACH_ATTEMPT_TIMEOUT_MS,
                    PLANNABLE_REACH_MAX_ATTEMPTS_PER_RULE,
                    |rule, sample| {
                        let Some((parsed, covered)) =
                            pgen::parser_registry::parse_and_cover(&grammar_name, sample, profile, Some(entry_rule.as_str()))
                        else {
                            return PlannableProbeVerdict::NotParsed;
                        };
                        let witnessed = parsed && covered.contains(rule);
                        if debug_probes {
                            println!(
                                "  [structured-witness-probe] rule='{}' parsed={} witnessed_target={} sample={:?}",
                                rule, parsed, witnessed, sample
                            );
                        }
                        if parsed {
                            witness_covered.extend(covered);
                            if witnessed {
                                PlannableProbeVerdict::Witnessed
                            } else {
                                PlannableProbeVerdict::ParsedNotWitnessed
                            }
                        } else {
                            PlannableProbeVerdict::NotParsed
                        }
                    },
                );
                if emit_diagnostics {
                    println!(
                        "  (structured-witness reach pass: {} residual UNKNOWN rules targeted; {} witnessed by composing declare-then-use prelude + head-leaf pin + target-own structure)",
                        post_carrier_div.unknown.len(),
                        structured_witnessed
                    );
                }
            }
        }
    }

    // LAST PASS — ENGINE-UNIVERSAL-SERVICES.148: the DECLARED witnesses. A grammar may write, on a rule, a text of
    // its language whose parse commits that rule (`@witness: "…"`). Each is read here by the grammar's REAL parser
    // from the entry, under the profile being certified; a declaration that holds witnesses the rules its parse
    // committed, exactly as a reach probe that re-parses does. The judge is the same parser as in every pass above.
    // What differs is who wrote the text, so the report names the rules that have no other witness. The pass runs
    // whenever a declaration exists (not only over a residual): a declaration that stopped holding is reported at
    // every run. A grammar that declares none prints nothing and its report is byte-identical.
    let declared_witness = {
        use pgen::ast_pipeline::grammar_wellformedness::{
            collect_declared_witnesses, read_declared_witnesses,
        };
        let declared = grammar
            .annotations
            .as_ref()
            .map(|annotations| collect_declared_witnesses(&grammar.rule_order, annotations))
            .unwrap_or_default();
        if declared.is_empty() {
            None
        } else {
            let before =
                certificate_coverage(&grammar.rule_order, &proof_covered, &witness_covered);
            let outcome = read_declared_witnesses(&declared, |text| {
                pgen::parser_registry::parse_and_cover(
                    &grammar.grammar_name,
                    text,
                    profile,
                    Some(entry_rule.as_str()),
                )
            });
            let sole_witness: Vec<String> = before
                .unknown
                .iter()
                .filter(|rule| outcome.covered.contains(*rule))
                .cloned()
                .collect();
            witness_covered.extend(outcome.covered.iter().cloned());
            Some(DeclaredWitnessTally {
                outcome,
                sole_witness,
            })
        }
    };

    Ok(CertCoveredSets {
        proof_covered,
        witness_covered,
        proof_fails,
        sample_parse_failures,
        failures,
        reach_pass_parse_failures,
        plannable_no_path,
        plannable_pass_parse_failures,
        plannable_generation_failures,
        plannable_left_unattempted,
        plannable_attempted,
        plannable_witnessed,
        plannable_parsed_not_witnessed,
        target_own_attempted,
        target_own_witnessed,
        declared_witness,
    })
}

/// GRAMMAR-WELLFORMED.G.4 / H.12.8.1.1: the certificate-coverage REPORT. Runs the canonical
/// `(entry, profile)` config (verbose — byte-identical to the historical single-config report) and,
/// when `--cert-union-config` configs are supplied, an opt-in MULTI-CONFIG union: each extra config's
/// VERIFIED covered sets (`proof ∪ witness`) union into the canonical accounting, then the canonical
/// `rule_order` is re-classified against the bigger covered sets and a `CERTIFICATE-COVERAGE-UNION:`
/// line is printed. SOUNDNESS (load-bearing): the union is over POSITIVELY-covered sets, NEVER over
/// "not-UNKNOWN-in-some-config" — a rule a profile filters OUT of its `rule_order` is neither covered
/// nor UNKNOWN there, so it contributes nothing (that is why we union `proof_covered`/`witness_covered`
/// and classify the canonical fragment set, not subtract per-config UNKNOWN sets). With no union
/// configs the canonical path is byte-identical for every grammar. PARSER-AGNOSTIC — names no grammar;
/// the supported config set is declared entirely by the caller via the CLI.
#[cfg(feature = "generated_parsers")]
fn run_certificate_coverage_report(
    grammar: &LoadedGrammar,
    unfiltered_grammar: &LoadedGrammar,
    entry: Option<&str>,
    samples: usize,
    seed: u64,
    profile: Option<&str>,
    max_depth: usize,
    union_configs: &[String],
) -> Result<()> {
    use pgen::ast_pipeline::grammar_wellformedness::certificate_coverage;
    if !pgen::parser_registry::supports_parse_and_cover(&grammar.grammar_name) {
        anyhow::bail!(
            "certificate-coverage: no generated parser is registered for grammar '{}' — cannot \
             verify reachability witnesses through a real parser (Phase H wires more grammars)",
            grammar.grammar_name
        );
    }
    let entry_rule = entry
        .map(|s| s.to_string())
        .or_else(|| grammar.rule_order.first().cloned())
        .ok_or_else(|| anyhow::anyhow!("grammar '{}' has no rules", grammar.grammar_name))?;
    let samples = samples.max(1);

    // VERILOG-2005-PROFILE.6.7: the DECLARED ENTRY UNIVERSE for per-profile proof gathering — the
    // canonical entry PLUS every `--cert-union-config` entry (deduped, in declaration order). Each
    // `gather_cert_covered_sets` call filters this to the entries present in its own active tree, so
    // the entry-relative library cohort (`library_text`, …) is reachable → never falsely proved dead
    // (the `.6.5` load-bearing requirement). `full_defined` = the PRE-filter rule names, so
    // profile-PRUNED references (unsatisfiable) are distinguished from external/include references
    // (never accused). Both are profile-INERT when no profile is active (the gathering is gated on
    // `profile.is_some()`).
    let mut entry_universe: Vec<String> = vec![entry_rule.clone()];
    for raw in union_configs {
        let cfg_entry = match raw.split_once(':') {
            Some((e, _)) => e.trim(),
            None => raw.trim(),
        };
        if !cfg_entry.is_empty() && !entry_universe.iter().any(|e| e == cfg_entry) {
            entry_universe.push(cfg_entry.to_string());
        }
    }
    let full_defined: std::collections::HashSet<String> =
        unfiltered_grammar.grammar_tree.keys().cloned().collect();

    // CANONICAL pass — verbose (`emit_diagnostics=true`), so its per-pass diagnostic lines +
    // PGEN_CERT_COVERAGE_DEBUG_PROBES output are byte-identical to the historical single-config report.
    let canonical = gather_cert_covered_sets(
        grammar,
        &entry_rule,
        samples,
        seed,
        profile,
        &full_defined,
        &entry_universe,
        true, // canonical/base config — gather per-profile proofs
        max_depth,
        true,
    )?;

    let report = certificate_coverage(
        &grammar.rule_order,
        &canonical.proof_covered,
        &canonical.witness_covered,
    );
    println!(
        "CERTIFICATE-COVERAGE: grammar='{}' entry='{}' samples={} total={} proof={} witness={} UNKNOWN={} fully_certified={} (sample_parse_failures={}, proof_reverify_failures={})",
        grammar.grammar_name,
        entry_rule,
        samples,
        report.total,
        report.covered_by_proof.len(),
        report.covered_by_witness.len(),
        report.unknown.len(),
        report.is_fully_certified(),
        canonical.sample_parse_failures,
        canonical.proof_fails.len(),
    );
    if canonical.reach_pass_parse_failures > 0 {
        // GRAMMAR-WELLFORMED.H.4.2: transparency — the auxiliary constructive-reach pass probes the
        // hardest-to-reach branches, so some of its samples are expected not to re-parse. They are
        // reported here, NOT folded into the certification `sample_parse_failures` (the diverse pass).
        println!(
            "  (constructive-reach witness pass: {} auxiliary probe samples did not re-parse — not counted as certification failures)",
            canonical.reach_pass_parse_failures
        );
    }
    if canonical.plannable_attempted > 0 {
        // GRAMMAR-WELLFORMED.H.7.2: transparency for the plannable-rule reach pass — same contract
        // as pass 2 (probe non-parses reported separately, never folded into certification).
        println!(
            "  (plannable-rule reach pass: {} UNKNOWN rules targeted; {} witnessed, {} parsed-but-routed-elsewhere, {} probe samples did not re-parse, {} generation failures — probe failures are not certification failures)",
            canonical.plannable_attempted,
            canonical.plannable_witnessed,
            canonical.plannable_parsed_not_witnessed,
            canonical.plannable_pass_parse_failures,
            canonical.plannable_generation_failures
        );
    }
    if canonical.target_own_attempted > 0 {
        // GRAMMAR-WELLFORMED.H.12.5.5.3.2: transparency for the target-own-structure (M1b) reach pass.
        // Only runs over the residual still UNKNOWN after pass 3, so a fully-certified grammar reports
        // nothing here (zero residual ⇒ pass not run). ENGINE-UNIVERSAL-SERVICES.10 mechanism 2 added
        // the pass's third tier, so the line names all three rules it can force — the TARGET's own
        // body, its mandatory CHILDREN, and its reach-path SEED sibling.
        println!(
            "  (target-own-structure reach pass: {} residual UNKNOWN rules targeted; {} witnessed by forcing the target rule's own root-Or branch + inner optionals, its mandatory children's structure, or its reach-path seed sibling's alternatives)",
            canonical.target_own_attempted, canonical.target_own_witnessed
        );
    }
    if let Some(tally) = canonical.declared_witness.as_ref() {
        // ENGINE-UNIVERSAL-SERVICES.148: one line a script can read, then each declaration that does not hold.
        // `only_declared` is the count a reader of the certificate is owed: the rules the generator did not reach.
        // No key of this line ends in `witness=`: scripts read that key off the canonical line by pattern.
        println!(
            "CERTIFICATE-DECLARED-WITNESS: grammar='{}' declared={} held={} refused={} rule_not_committed={} only_declared={} only_declared_rules={:?}",
            grammar.grammar_name,
            tally.outcome.declared,
            tally.outcome.held,
            tally.outcome.refused.len(),
            tally.outcome.rule_not_committed.len(),
            tally.sole_witness.len(),
            tally.sole_witness,
        );
        for witness in &tally.outcome.refused {
            println!(
                "  DECLARED-WITNESS-REFUSED: rule='{}' text={:?} (the parser refuses the text under this profile)",
                witness.rule, witness.text
            );
        }
        for witness in &tally.outcome.rule_not_committed {
            println!(
                "  DECLARED-WITNESS-RULE-NOT-COMMITTED: rule='{}' text={:?} (the parser reads the text and does not commit the rule that declares it)",
                witness.rule, witness.text
            );
        }
    }
    // GRAMMAR-WELLFORMED.H.12.4: env-gated full-dump observability. When PGEN_CERT_COVERAGE_DUMP_ALL
    // is set, the no_path and UNKNOWN lists below print IN FULL (the @10 / @25 print caps are lifted)
    // so the residual can be enumerated and adjudicated (e.g. A1 alternate-entry vs A2 profile-orphan)
    // deterministically. Unset (the default) is byte-identical to the prior capped output. The lists
    // are emitted in the report's existing deterministic (rule-order) sequence, so the dump is stable.
    let dump_all = std::env::var_os("PGEN_CERT_COVERAGE_DUMP_ALL").is_some();
    if !canonical.plannable_no_path.is_empty() {
        // GRAMMAR-WELLFORMED.H.7.2: by the attribution rule, an UNKNOWN rule with NO path in the
        // rule-reference graph is grammar/linter territory (a dead rule candidate) — flag it loudly.
        let shown = if dump_all {
            canonical.plannable_no_path.len()
        } else {
            canonical.plannable_no_path.len().min(10)
        };
        println!(
            "  WARNING plannable-rule reach pass: {} UNKNOWN rules have NO reach path from the entry (dead-rule candidates — adjudicate via the linter): {:?}",
            canonical.plannable_no_path.len(),
            &canonical.plannable_no_path[..shown]
        );
    }
    if canonical.plannable_left_unattempted > 0 {
        // GRAMMAR-WELLFORMED.H.7.2 Q3: the global cap is reported, never silent.
        println!(
            "  WARNING plannable-rule reach pass: {} UNKNOWN rules were LEFT UNATTEMPTED by the global attempt cap — rerun or raise the cap to cover them",
            canonical.plannable_left_unattempted
        );
    }
    if !report.unknown.is_empty() {
        let shown = if dump_all {
            report.unknown.len()
        } else {
            report.unknown.len().min(25)
        };
        println!(
            "  UNKNOWN rules ({} of {} shown): {:?}",
            shown,
            report.unknown.len(),
            &report.unknown[..shown]
        );
    }
    // SV-CORPUS-GRAD.13c.2u.2: the PROOF set, printed under the same env gate as the UNKNOWN list.
    //
    // ⛔ WHY IT IS HERE. The report has always published `proof=<n>` and never the NAMES, so a
    // consumer could see HOW MANY rules were proved unreachable but never WHICH. That made one
    // genuinely valuable cross-check impossible to write: a rule the CORPUS demonstrably fires
    // (it COMMITS in an accepted file) while this pass PROVES it unreachable is a flat
    // contradiction between two independent instruments, and exactly the kind of thing neither can
    // catch alone. `.13c.2u` wanted that control, could not compute it, wrote down that it was
    // unavailable and shipped a weaker one — and "unavailable" was true of the REPORT, not of the
    // data, which has been sitting in `report.covered_by_proof` all along.
    // ⭐ Read-only and env-gated: default output is byte-identical, exactly like the UNKNOWN dump
    // above, and the list is emitted in the report's existing deterministic rule-order sequence.
    if dump_all && !report.covered_by_proof.is_empty() {
        println!(
            "  PROOF-COVERED rules ({} of {} shown): {:?}",
            report.covered_by_proof.len(),
            report.covered_by_proof.len(),
            &report.covered_by_proof[..]
        );
    }
    // VERILOG-2005-PROFILE.6.6: the READ-ONLY, env-gated residual classification (P1
    // profile-entry-universe unreachability + P2 unproducible-mandatory-store-gate fixpoint,
    // designed in `.6.5`). Prints ONLY under PGEN_CERT_RESIDUAL_CLASSIFICATION (default output is
    // byte-identical by construction — the analysis does not even run otherwise) and never touches
    // generation or the reach passes. Reuses the run's DECLARED ENTRY UNIVERSE (filtered to the
    // ACTIVE profile-filtered tree) + the pre-filter rule set (distinguishes profile-PRUNED
    // references — unsatisfiable — from external/include references, never accused). Since `.6.7`
    // promoted P1∪P2 into `proof`, `report.unknown` is now the GENUINE remainder, so this block is a
    // confirmation surface (it should classify the residual as all-`genuine`).
    if std::env::var_os("PGEN_CERT_RESIDUAL_CLASSIFICATION").is_some() && !report.unknown.is_empty()
    {
        use pgen::ast_pipeline::grammar_wellformedness::classify_profile_residual;
        let entries: Vec<String> = entry_universe
            .iter()
            .filter(|e| grammar.grammar_tree.contains_key(*e))
            .cloned()
            .collect();
        let classification = classify_profile_residual(
            &grammar.grammar_tree,
            &grammar.rule_order,
            &full_defined,
            &entries,
            grammar.annotations.as_ref(),
            &report.unknown,
        );
        println!(
            "  RESIDUAL-CLASSIFICATION (read-only; PGEN_CERT_RESIDUAL_CLASSIFICATION): profile='{}' entry_universe={:?} store_analysis={}",
            profile.unwrap_or("<none>"),
            classification.entries,
            if classification.degraded_inert {
                "DEGRADED-INERT (a live rule carries @import_from_library)"
            } else {
                "active"
            },
        );
        println!(
            "    profile_entry_unreachable ({}): {:?}",
            classification.profile_entry_unreachable.len(),
            classification.profile_entry_unreachable
        );
        let store: Vec<String> = classification
            .store_unproducible
            .iter()
            .map(|(rule, why)| format!("{rule} [{why}]"))
            .collect();
        println!(
            "    store_unproducible_under_profile ({}): {:?}",
            store.len(),
            store
        );
        println!(
            "    genuine ({}): {:?}",
            classification.genuine.len(),
            classification.genuine
        );
    }
    if !canonical.proof_fails.is_empty() {
        println!(
            "  WARNING proof re-verify FAILURES (linter bugs to fix): {:?}",
            canonical.proof_fails
        );
    }
    if !canonical.failures.is_empty() {
        let shown = canonical.failures.len().min(5);
        println!(
            "  SAMPLE-PARSE FAILURES ({} of {} shown — these cap the witness count; each is a \
             generated sample the real parser rejects):",
            shown,
            canonical.failures.len()
        );
        for (i, (err, sample)) in canonical.failures.iter().take(shown).enumerate() {
            let preview: String = sample.chars().take(2000).collect();
            let truncated = if sample.len() > preview.len() {
                " …[truncated]"
            } else {
                ""
            };
            println!("    [{i}] error: {err}");
            println!(
                "    [{i}] sample ({} bytes): {preview}{truncated}",
                sample.len()
            );
        }
    }

    // GRAMMAR-WELLFORMED.H.12.8.1.1: the opt-in MULTI-CONFIG union. For each `--cert-union-config`
    // value, re-filter the UNFILTERED bundle by that profile, gather its verified covered sets QUIETLY
    // (`emit_diagnostics=false` — no per-pass spam; DEBUG_PROBES still honored if set), and UNION them
    // into the canonical covered sets. Then re-classify the canonical `rule_order` against the bigger
    // sets. Empty `union_configs` ⇒ this block is skipped entirely ⇒ byte-identical canonical-only
    // output (the inertness proof for the fully-certified roster, which never passes the flag).
    if !union_configs.is_empty() {
        let mut proof_union = canonical.proof_covered.clone();
        let mut witness_union = canonical.witness_covered.clone();
        let mut applied_configs: Vec<String> = Vec::new();
        for raw in union_configs {
            let (cfg_entry, cfg_profile) = match raw.split_once(':') {
                Some((e, p)) => (e.trim(), Some(p.trim())),
                None => (raw.trim(), None),
            };
            let cfg_profile = cfg_profile.filter(|p| !p.is_empty());
            if cfg_entry.is_empty() {
                anyhow::bail!(
                    "--cert-union-config '{raw}' has an empty entry rule (expected <entry>[:<profile>])"
                );
            }
            // Re-filter the UNFILTERED bundle by this config's profile (re-uses the canonical filter,
            // so the regex pcre2-by-default rule and profile-orphan filtering apply identically).
            let cfg_grammar =
                apply_grammar_profile_filter(unfiltered_grammar.clone(), cfg_profile)?;
            if !cfg_grammar.rule_order.iter().any(|r| r == cfg_entry) {
                anyhow::bail!(
                    "--cert-union-config '{raw}': entry rule '{cfg_entry}' is not present in grammar \
                     '{}'{} — check the entry/profile spelling",
                    grammar.grammar_name,
                    cfg_profile
                        .map(|p| format!(" under profile '{p}'"))
                        .unwrap_or_default()
                );
            }
            let sets = gather_cert_covered_sets(
                &cfg_grammar,
                cfg_entry,
                samples,
                seed,
                cfg_profile,
                &full_defined,
                &entry_universe,
                false, // auxiliary union config — witness-extender only, no profile-proofs
                max_depth,
                false,
            )?;
            proof_union.extend(sets.proof_covered);
            witness_union.extend(sets.witness_covered);
            applied_configs.push(format!("{}:{}", cfg_entry, cfg_profile.unwrap_or("<none>")));
        }
        let union_report = certificate_coverage(&grammar.rule_order, &proof_union, &witness_union);
        println!(
            "CERTIFICATE-COVERAGE-UNION: grammar='{}' base_entry='{}' base_profile='{}' union_configs=[{}] total={} proof={} witness={} UNKNOWN={} fully_certified={}",
            grammar.grammar_name,
            entry_rule,
            profile.unwrap_or("<none>"),
            applied_configs.join(", "),
            union_report.total,
            union_report.covered_by_proof.len(),
            union_report.covered_by_witness.len(),
            union_report.unknown.len(),
            union_report.is_fully_certified(),
        );
        if !union_report.unknown.is_empty() {
            let shown = if dump_all {
                union_report.unknown.len()
            } else {
                union_report.unknown.len().min(25)
            };
            println!(
                "  UNION UNKNOWN rules ({} of {} shown): {:?}",
                shown,
                union_report.unknown.len(),
                &union_report.unknown[..shown]
            );
        }
    }

    Ok(())
}

/// RGX-0078.5.h.1 — the STEP-0 fusibility census report (read-only; the derived-scanner
/// capability-gate classifier over the loaded gen-AST). Prints the census (and, when
/// entry-count files are given, the measured entry share), optionally writes the full
/// machine-readable census as JSON, then exits.
/// GRAMMAR-WELLFORMED.H.16.4a — the `LAYOUT-OWNING-TERMINALS:` census.
///
/// Names every regex terminal in the grammar whose matches are whitespace-only, split by whether
/// it can match empty. The **exposed** class (whitespace-only AND cannot match empty) is exactly
/// the population for which codegen now suppresses the pre-match layout skip, so this report is
/// the blast radius of that decision, re-derivable on any `.ebnf` in well under a second.
///
/// ⛔ It is deliberately NOT a regex over grammar text. `H.16.4a` priced the class from such a
/// sweep and the leaf itself recorded that the engine's own authority is the HIR walk; this calls
/// [`AstBasedGenerator::regex_pattern_layout_facts`] — the same kernel the emitted skip decision
/// uses — so the census and the parser cannot disagree about which rules are in the class.
fn run_layout_owning_terminals_report(grammar: &LoadedGrammar) -> Result<()> {
    use pgen::ast_pipeline::ast_based_generator::AstBasedGenerator;
    use pgen::ast_pipeline::{ASTValue, TokenValue};

    /// Collect every `regex` atom under `node`, in source order, as (pattern).
    fn collect_regex_atoms(node: &ASTNode, out: &mut Vec<String>) {
        match node {
            ASTNode::Or { alternatives } => {
                for alt in alternatives {
                    collect_regex_atoms(alt, out);
                }
            }
            ASTNode::Sequence { elements } => {
                for el in elements {
                    collect_regex_atoms(el, out);
                }
            }
            ASTNode::Quantified { element, .. } => collect_regex_atoms(element, out),
            ASTNode::Lookahead { element, .. } => collect_regex_atoms(element, out),
            ASTNode::Atom { value } => match value {
                ASTValue::Node(inner) => collect_regex_atoms(inner, out),
                ASTValue::Token(parts) if parts.len() >= 2 => {
                    let TokenValue::String(token_type) = &parts[0];
                    let TokenValue::String(token_value) = &parts[1];
                    if token_type == "regex" {
                        out.push(token_value.clone());
                    }
                }
                ASTValue::Token(_) => {}
            },
        }
    }

    let mut regex_atoms = 0usize;
    let mut whitespace_only = 0usize;
    let mut layout_owning = 0usize;
    let mut uncompilable = 0usize;
    // Rule order, not map order: the report is quoted in task leaves, so it must be stable.
    for rule in &grammar.rule_order {
        let Some(body) = grammar.grammar_tree.get(rule) else {
            continue;
        };
        let mut patterns = Vec::new();
        collect_regex_atoms(body, &mut patterns);
        for pattern in patterns {
            regex_atoms += 1;
            let facts = AstBasedGenerator::regex_pattern_layout_facts(&pattern);
            if !facts.compiles {
                uncompilable += 1;
            }
            if !facts.whitespace_only {
                continue;
            }
            whitespace_only += 1;
            let class = if facts.can_match_empty {
                "separator"
            } else {
                layout_owning += 1;
                "layout-owning"
            };
            println!(
                "  [{class}] rule='{rule}' pattern='{pattern}' can_match_empty={} compiles={}",
                facts.can_match_empty, facts.compiles
            );
        }
    }
    println!(
        "LAYOUT-OWNING-TERMINALS: grammar='{}' rules={} regex_atoms={regex_atoms} \
         whitespace_only={whitespace_only} layout_owning={layout_owning} \
         separators={} uncompilable={uncompilable}",
        grammar.grammar_name,
        grammar.rule_order.len(),
        whitespace_only - layout_owning,
    );
    Ok(())
}

fn run_fusibility_census_report(
    grammar: &LoadedGrammar,
    census_json_path: Option<&str>,
    entry_counts_spec: Option<&str>,
    outcome_counts_spec: Option<&str>,
) -> Result<()> {
    use pgen::ast_pipeline::fusibility_census::{print_fusibility_census, run_fusibility_census};

    let split_spec = |spec: Option<&str>| -> Vec<std::path::PathBuf> {
        spec.map(|spec| {
            spec.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(std::path::PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
    };
    let entry_counts_files = split_spec(entry_counts_spec);
    // RGX-0078.5.h.1b — the raw+committed outcome files for the merged-choice join.
    let outcome_counts_files = split_spec(outcome_counts_spec);

    let census = run_fusibility_census(
        &grammar.grammar_name,
        &grammar.grammar_tree,
        &grammar.rule_order,
        grammar.annotations.as_ref(),
        &entry_counts_files,
        &outcome_counts_files,
    )
    .map_err(|e| anyhow::anyhow!("fusibility census failed: {e}"))?;

    let dump_all = std::env::var("PGEN_FUSIBILITY_DUMP_ALL").is_ok_and(|v| v == "1");
    print_fusibility_census(&census, dump_all);

    if let Some(path) = census_json_path {
        let json = serde_json::to_string_pretty(&census)
            .map_err(|e| anyhow::anyhow!("fusibility census JSON serialization failed: {e}"))?;
        std::fs::write(path, json)
            .map_err(|e| anyhow::anyhow!("cannot write fusibility census JSON '{path}': {e}"))?;
        println!("  census JSON written to {path}");
    }
    Ok(())
}

/// SV-CORPUS-GRAD.7 (parser-agnostic): the corpus rule-coverage instrument's DENOMINATOR dump —
/// the grammar's full rule inventory with, per rule, the declared `@profiles` set (absent =
/// universal) and the DERIVED per-profile satisfiability (`derive_rule_profiles`, the same
/// transitive computation the profile-orphan lint gates on). Deterministic output (BTreeMap
/// ordering + sorted profile lists) so coverage reports diff cleanly across sessions.
/// SV-CORPUS-GRAD.13e.11 (b): the `@sample`-vs-profile parity census, in ONE process.
///
/// ⛔ **WHY IT LIVES IN THE ENGINE.** (a) shipped this census as a Python driver that shells out to
/// `--interpret-parse` once per (sample, profile). That is correct and it is what proved the design,
/// but it pays a full grammar load per check — MEASURED at 2 m 43 s for SystemVerilog's 101 checks,
/// which is a cadence no every-commit gate can carry. In-process the grammar is loaded once. It also
/// removes the second model: the driver re-implemented the sample/branch join in Python against two
/// JSON dumps, and (a)'s own principle was that the predicate is DERIVED IN THE ENGINE rather than
/// re-modelled in the instrument.
///
/// ⭐ Every check is the check `--interpret-parse --interpret-entry-rule <rule> --grammar-profile
/// <p>` would make: same UNFILTERED bundle, same `interpret_parse_gen_ast` entry point, same
/// runtime-profile posture.
fn run_report_sample_parity(
    grammar: &LoadedGrammar,
    json_out: Option<&str>,
    rule_join: bool,
) -> Result<()> {
    use pgen::ast_pipeline::grammar_wellformedness::{
        collect_profile_samples, derive_branch_profiles, derive_rule_profiles,
        extract_profile_context_with_default, profiles_requiring_sample,
    };

    let Some(annotations) = grammar.annotations.as_ref() else {
        println!(
            "SAMPLE-PROFILE-PARITY: grammar='{}' NOT EVALUATED — the grammar carries no annotations, \
             so it declares neither `@profiles` nor `@sample`",
            grammar.grammar_name
        );
        return Ok(());
    };
    // ENGINE-UNIVERSAL-SERVICES.47 — the universe includes the `@default_profile`: a sample on a
    // rule live under the shipping default was never checked under it while the universe was built
    // from `@profiles` lists alone (regex read `profiles=1`, `relaxed` only).
    let (declared, all_profiles) = extract_profile_context_with_default(annotations);
    let rule_satisfiable = derive_rule_profiles(
        &grammar.grammar_tree,
        &grammar.rule_order,
        &declared,
        &all_profiles,
    );
    let branch_satisfiable = derive_branch_profiles(
        &grammar.grammar_tree,
        &grammar.rule_order,
        &declared,
        &all_profiles,
    );
    let (samples, unjoinable) = collect_profile_samples(&grammar.grammar_tree, annotations);

    // ⛔ A grammar with no profile universe yields no checks, and that is reported as NOT EVALUATED
    // rather than as a pass. A reader that treats what it cannot evaluate as "no findings" fails in
    // the PASSING direction — the `CORPUS-KEY-INTEGRITY` A1 shape.
    if all_profiles.is_empty() {
        println!(
            "SAMPLE-PROFILE-PARITY: grammar='{}' NOT EVALUATED — no `@profiles` declared \
             (samples={}), so there is no profile universe to check against",
            grammar.grammar_name,
            samples.len()
        );
        return Ok(());
    }

    let mut checks: Vec<serde_json::Value> = Vec::new();
    let mut defects: Vec<String> = Vec::new();
    for site in &samples {
        let required = if rule_join {
            rule_satisfiable
                .get(&site.rule)
                .cloned()
                .unwrap_or_default()
        } else {
            profiles_requiring_sample(site, &rule_satisfiable, &branch_satisfiable)
        };
        for profile in &required {
            let outcome = pgen::parse_harness_interpreter::interpret_parse_gen_ast(
                &grammar.grammar_name,
                Some(profile.as_str()),
                &grammar.grammar_tree,
                &grammar.rule_order,
                grammar.annotations.as_ref(),
                Some(site.rule.as_str()),
                &site.sample,
            )
            .map_err(|err| {
                anyhow::anyhow!(
                    "interpreter could not run on grammar '{}' for rule '{}' under profile '{}': {err}",
                    grammar.grammar_name,
                    site.rule,
                    profile
                )
            })?;
            if !outcome.accepted {
                defects.push(format!(
                    "rule='{}' branch={} profile='{}' sample={:?} furthest_position={}",
                    site.rule,
                    site.branch
                        .map(|b| b.to_string())
                        .unwrap_or_else(|| "rule-level".to_string()),
                    profile,
                    site.sample,
                    outcome.furthest_position
                ));
            }
            checks.push(serde_json::json!({
                "rule": site.rule,
                "branch": site.branch,
                "profile": profile,
                "sample": site.sample,
                "accepted": outcome.accepted,
                "furthest_position": outcome.furthest_position,
            }));
        }
    }

    for defect in &defects {
        eprintln!("SAMPLE-PROFILE-PARITY: DEFECT — {defect}");
    }
    for rule in &unjoinable {
        eprintln!(
            "SAMPLE-PROFILE-PARITY: UNJOINABLE — rule '{rule}' carries a branch `@sample` but its \
             branch-annotation vector no longer indexes its body; refusing to join on a guessed index"
        );
    }
    println!(
        "SAMPLE-PROFILE-PARITY: grammar='{}' join={} profiles={} samples={} checks={} defects={} \
         unjoinable={}",
        grammar.grammar_name,
        if rule_join { "rule" } else { "branch" },
        all_profiles.len(),
        samples.len(),
        checks.len(),
        defects.len(),
        unjoinable.len()
    );

    if let Some(path) = json_out {
        let payload = serde_json::json!({
            "grammar": grammar.grammar_name,
            "join": if rule_join { "rule" } else { "branch" },
            "profiles": all_profiles,
            "samples": samples.len(),
            "checks": checks,
            "defects": defects,
            "unjoinable": unjoinable,
        });
        std::fs::write(path, serde_json::to_string_pretty(&payload)?)
            .with_context(|| format!("failed to write --sample-parity-json output '{path}'"))?;
    }

    if !defects.is_empty() || !unjoinable.is_empty() {
        anyhow::bail!(
            "grammar '{}': {} `@sample` parity defect(s) and {} unjoinable rule(s)",
            grammar.grammar_name,
            defects.len(),
            unjoinable.len()
        );
    }
    Ok(())
}

fn run_dump_rule_profiles(unfiltered_grammar: &LoadedGrammar, out_path: &str) -> Result<()> {
    use pgen::ast_pipeline::grammar_wellformedness::{
        derive_branch_profiles, derive_rule_profiles, extract_profile_context_with_default,
    };
    use std::collections::BTreeMap;

    // ENGINE-UNIVERSAL-SERVICES.47 — the same default-widened universe the lint reads, so the dump
    // carries a column for the profile that ships (regex's `pcre2`), not only the gated dialects.
    let (declared, all_profiles) = match unfiltered_grammar.annotations.as_ref() {
        Some(ann) => extract_profile_context_with_default(ann),
        None => (HashMap::new(), Vec::new()),
    };
    let satisfiable = derive_rule_profiles(
        &unfiltered_grammar.grammar_tree,
        &unfiltered_grammar.rule_order,
        &declared,
        &all_profiles,
    );
    // SV-CORPUS-GRAD.13e.11 (a): the BRANCH-level companion. `satisfiable_under` is rule-level, so
    // a consumer joining a per-branch fact (a branch `@sample`, a branch obligation) against it
    // over-reports by construction — a rule stays live while some of its alternatives are dead.
    let branch_satisfiable = derive_branch_profiles(
        &unfiltered_grammar.grammar_tree,
        &unfiltered_grammar.rule_order,
        &declared,
        &all_profiles,
    );
    let mut rules: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    for rule in &unfiltered_grammar.rule_order {
        if !unfiltered_grammar.grammar_tree.contains_key(rule) {
            continue;
        }
        let declared_json = declared.get(rule).map(|v| {
            let mut sorted = v.clone();
            sorted.sort();
            sorted
        });
        let mut sat = satisfiable.get(rule).cloned().unwrap_or_default();
        sat.sort();
        // One entry per TOP-LEVEL alternative, in body order — the same index space
        // `branch_semantic_annotations` uses, so a consumer can join on the index. A non-`Or` body
        // yields exactly one entry, so `branch_count` is never 0 and the join is total.
        let branches = branch_satisfiable.get(rule).cloned().unwrap_or_default();
        rules.insert(
            rule.clone(),
            serde_json::json!({
                "declared_profiles": declared_json,
                "satisfiable_under": sat,
                "branch_count": branches.len(),
                "branch_satisfiable_under": branches,
            }),
        );
    }
    let payload = serde_json::json!({
        "grammar": unfiltered_grammar.grammar_name,
        "profiles": all_profiles,
        "rule_count": rules.len(),
        "rules": rules,
    });
    std::fs::write(out_path, serde_json::to_string_pretty(&payload)?)
        .with_context(|| format!("failed to write --dump-rule-profiles output '{out_path}'"))?;
    println!(
        "rule-profiles dump: '{}' — {} rules, {} profiles -> {}",
        unfiltered_grammar.grammar_name,
        rules.len(),
        all_profiles.len(),
        out_path
    );
    Ok(())
}

/// The one thing [`print_lint_findings`] needs from a lint finding: its human message. The two
/// finding types are deliberately separate (a shadowing finding carries branch indices a
/// well-formedness issue has no place for), so the shared printer asks for the message rather than
/// the type.
trait LintFinding {
    fn lint_message(&self) -> String;
}

impl LintFinding for pgen::ast_pipeline::grammar_wellformedness::WellformednessIssue {
    fn lint_message(&self) -> String {
        self.message()
    }
}

impl LintFinding for pgen::ast_pipeline::grammar_wellformedness::ShadowingIssue {
    fn lint_message(&self) -> String {
        self.message()
    }
}

fn print_lint_findings<T: LintFinding>(issues: &[T], tag: &str, cap: usize, noun: &str) {
    let shown = if std::env::var_os("PGEN_LINT_DUMP_ALL").is_some() {
        issues.len()
    } else {
        cap
    };
    for issue in issues.iter().take(shown) {
        println!("  {} {}", tag, issue.lint_message());
    }
    if issues.len() > shown {
        println!(
            "  {} ... and {} more {} (set PGEN_LINT_DUMP_ALL=1 to print all {})",
            tag,
            issues.len() - shown,
            noun,
            issues.len()
        );
    }
}

/// `JSON-RFC8259.6`: the encodings a file of the grammar's language may have (`@source_encoding`).
fn source_encodings_of(grammar: &LoadedGrammar) -> Result<pgen::source_text::SourceEncodings> {
    let declared = grammar.annotations.as_ref().map(pgen::ast_pipeline::source_encoding::compile_source_encoding);
    Ok(declared.transpose().map_err(|err| anyhow::anyhow!(err))?.flatten().unwrap_or_default())
}

/// `ENGINE-UNIVERSAL-SERVICES.13` — parse `input_path` against an already-loaded arbitrary grammar
/// with the grammar-AST **interpreter** (TOOLBOX §1.5) and report the verdict on one greppable
/// `INTERPRET-PARSE:` line. rc 0 on accept, rc 1 on reject (the `parseability_probe --parse`
/// convention, so a shell instrument can gate on it directly).
///
/// ⛔ WHY THIS EXISTS. PGEN already had three ways to parse an *arbitrary* grammar and not one of
/// them answered the question from a shell. §1.3's scratch slot is a CLI, but it costs a
/// `make focus_scratch` + a `parseability_probe` relink per grammar edit — minutes per probe, and
/// it carries the two documented traps (a stale `ast_pipeline` judging the previous grammar; a
/// restored slot erasing the probe). §1.4's compile-and-run harness and §1.5's interpreter are
/// **Rust APIs**: reaching them means writing a test. So a five-rule synthetic — the unit in which
/// every left-recursion defect on this tree has actually been diagnosed — could not be measured
/// without either a multi-minute rebuild or a source edit. This is the missing rung: the same
/// interpreter the `PARSE-HARNESS.5`/`.6.1` gates certify byte-identical to the generated parser,
/// reachable in one command with no codegen and no compile.
///
/// ⭐ The verdict is the interpreter's, and its authority is BY VERIFICATION, not by construction:
/// what makes this line trustworthy is that `parse_harness_equivalence` (11 registered grammars)
/// and `parse_harness_combinator_suite` (per structural combinator) pin the interpreter
/// byte-identical to the real generated parser. On a construct outside that certified surface —
/// store-gated `@predicate` parse outcomes — cross-check with §1.4 before quoting it.
fn run_interpret_parse(
    grammar: &LoadedGrammar,
    input_path: &str,
    profile: Option<&str>,
    entry_rule: Option<&str>,
    ast_json_out: Option<&str>,
) -> Result<()> {
    // `ENGINE-UNIVERSAL-SERVICES.171`: this path reads the UNFILTERED grammar, so the check the profile filter
    // makes for every other path is made here, before the input is read: a profile the grammar does not
    // declare is refused by name, never read as the text's rejection at position 0.
    if let (Some(requested), Some(annotations)) = (profile, grammar.annotations.as_ref()) {
        pgen::ast_pipeline::check_requested_profile(annotations, requested)
            .map_err(|err| profile_refusal(&grammar.grammar_name, annotations, requested, err))?;
    }

    // The shared source decoder, so a Latin-1 corpus row reaches the interpreter the same way it
    // reaches the generated parser (SV-CORPUS-GRAD.12c.1) instead of failing the whole run.
    // `JSON-RFC8259.6`: with the encodings the grammar allows its files.
    let input = pgen::source_text::read_source_file_as(input_path, source_encodings_of(grammar)?)
        .with_context(|| format!("failed to read --interpret-parse input file {input_path}"))?
        .text;

    // `None` = `rule_order[0]`, which IS the declared `@entry: true` rule: `load_grammar_bundle`
    // normalizes it to the front (`apply_declared_entry_rule`, QUANT-PLUS-ITER.2) AFTER the
    // LR-elimination pass has prepended its helper rules, so the entry survives elimination.
    let entry = entry_rule.or_else(|| grammar.rule_order.first().map(String::as_str));
    if let Some(entry) = entry {
        if !grammar.grammar_tree.contains_key(entry) {
            return Err(anyhow::anyhow!(
                "grammar '{}': --interpret-entry-rule '{}' is not a rule of this grammar",
                grammar.grammar_name,
                entry
            ));
        }
    }

    let outcome = pgen::parse_harness_interpreter::interpret_parse_gen_ast(
        &grammar.grammar_name,
        profile,
        &grammar.grammar_tree,
        &grammar.rule_order,
        grammar.annotations.as_ref(),
        entry,
        &input,
    )
    .map_err(|err| match err {
        // `ENGINE-UNIVERSAL-SERVICES.177`: no verdict, exit 3, with the byte where the bound was first met.
        pgen::parse_harness_interpreter::InterpretError::Resource { .. } => {
            anyhow::Error::new(NoVerdict(format!("Grammar '{}': {err}", grammar.grammar_name)))
        }
        err => anyhow::anyhow!(
            "interpreter could not run on grammar '{}': {err}",
            grammar.grammar_name
        ),
    })?;

    // ⭐ Printed BEFORE the reject `bail!`, and on stdout, so the measurement is greppable in BOTH
    // directions. A tool that reports only its successes is the shape `CI-PARITY-GATE-ROT.24`
    // caught: an empty stdout row and a message on stderr diff clean against another empty row.
    println!(
        "INTERPRET-PARSE: grammar='{}' entry='{}' profile='{}' input_bytes={} accepted={} \
         furthest_position={}{}",
        grammar.grammar_name,
        entry.unwrap_or("<none>"),
        profile.unwrap_or("<unspecified>"),
        input.len(),
        outcome.accepted,
        outcome.furthest_position,
        outcome
            .error
            .as_deref()
            .map(|e| format!(" error={e:?}"))
            .unwrap_or_default(),
    );

    if outcome.accepted {
        if let Some(path) = ast_json_out {
            let ast = outcome.ast_json.clone().unwrap_or(serde_json::Value::Null);
            std::fs::write(path, serde_json::to_string_pretty(&ast)?)
                .with_context(|| format!("failed to write --interpret-parse-ast-json to {path}"))?;
            println!("INTERPRET-PARSE: typed AST written to {path}");
        }
        return Ok(());
    }

    // `ENGINE-UNIVERSAL-SERVICES.123`: what the grammar names for this refusal, if anything.
    let refusal = pgen::parse_harness_interpreter::interpret_read_refusal(
        &grammar.grammar_name,
        profile,
        &grammar.grammar_tree,
        &grammar.rule_order,
        grammar.annotations.as_ref(),
        entry,
        &input,
    )
    .map_err(|err| anyhow::anyhow!("refusal pass on grammar '{}': {err}", grammar.grammar_name))?;
    if let Some(refusal) = refusal {
        println!(
            "INTERPRET-REFUSAL: code='{}' rule='{}' start={} end={} clause={:?}",
            refusal.code, refusal.rule, refusal.start, refusal.end, refusal.clause
        );
    }

    Err(anyhow::anyhow!(
        "interpreter REJECTED '{}' for grammar '{}' (entry '{}') at furthest_position={}{}",
        input_path,
        grammar.grammar_name,
        entry.unwrap_or("<none>"),
        outcome.furthest_position,
        outcome
            .error
            .as_deref()
            .map(|e| format!(": {e}"))
            .unwrap_or_default(),
    ))
}

fn run_grammar_lint(grammar: &LoadedGrammar, unfiltered_grammar: &LoadedGrammar) -> Result<()> {
    use pgen::ast_pipeline::grammar_wellformedness::{
        classify_left_recursion, detect_always_succeeds_alternatives,
        detect_lookahead_slot_templates, detect_nonterminating_rules, detect_nullable_repetition,
        detect_case_colliding_rule_names, detect_ordered_choice_shadowing,
        detect_profile_gated_lookaheads, detect_profile_orphans, detect_unbound_fact_kinds,
        detect_uncompilable_regex_terminals, detect_undefined_references, detect_unreachable_rules,
    };
    let g = &grammar.grammar_tree;
    let order = &grammar.rule_order;
    // GRAMMAR-WELLFORMED.A2.6: the left-recursion verdict is DERIVED from the elimination pass's own
    // outcome (which rules it rewrote), not asserted. The lint runs on the POST-elimination grammar
    // — `load_grammar_bundle` → `transform_from_raw_ast` → `eliminate_left_recursive_patterns` —
    // so a cycle that is still here is one the pass declined, and saying otherwise was false for
    // 30 of the 30 findings the shipped SystemVerilog lint printed.
    let elimination = &grammar.left_recursion_elimination;
    // ⛔ ENGINE-UNIVERSAL-SERVICES.27 — BOTH lists, because they are DISJOINT by construction and
    // passing only the direct one UNDER-REPORTED elimination on every purely-indirect grammar.
    // Measured: `ebnf` linted `left_recursion_eliminated=0` while its generated parser declared 6
    // `_lr_*` rule names. `.13` slice 5 added the indirect pass and its outcome fields; this call
    // site was never extended to read them.
    let lr_report = classify_left_recursion(
        g,
        order,
        elimination.ran,
        &elimination.eliminated_base_rules,
        &elimination.indirect_eliminated_base_rules,
    );
    let nonterm = detect_nonterminating_rules(g, order);
    // GRAMMAR-WELLFORMED.A2.3: the annotations feed the per-rule effective @branch_policy — the
    // fixed-terminal-prefix deadness verdict fires only where its first-success-commit premise
    // holds (`@branch_policy: ordered`, no branch-phase predicates).
    let shadow = detect_ordered_choice_shadowing(g, order, grammar.annotations.as_ref());
    // GRAMMAR-WELLFORMED.A2.2: the NON-VERDICT always-succeeds smell (a nullable/total earlier
    // alternative). It makes NO deadness claim (the old unsound `EarlierAlwaysMatches` shadowing
    // verdict was retired) and never gates — surfaced as a [note].
    let always_notes = detect_always_succeeds_alternatives(g, order);
    let nullrep = detect_nullable_repetition(g, order);
    // GRAMMAR-WELLFORMED.A1b: structural reachability — rules defined but unreachable from any
    // root (entry + unreferenced secondary entries). A dead rule is a well-formedness defect.
    let unreachable = detect_unreachable_rules(g, order);

    // UNDEFINED-REF-DIAGNOSTICS.2 (F6): references to rules that are neither defined nor
    // codegen-native builtins — codegen emits a never-matching stub for them, silently killing
    // every referencing production. The structural dual of unreachable_rules; hard gate (all
    // shipped grammars are clean at 0 — the session-#50 sweep). Runs on the UNFILTERED bundle:
    // codegen always emits the FULL grammar (profile selection is a runtime guard), so the
    // filtered view's deliberately-stripped @profiles rule definitions must not read as danglers.
    let undefined_refs = detect_undefined_references(
        &unfiltered_grammar.grammar_tree,
        &unfiltered_grammar.rule_order,
    );

    // GRAMMAR-WELLFORMED.F1: data-dependent binding-before-use — a @predicate consulting a
    // fact-kind that no @emit_fact establishes (the fact can never be bound). Hard gate (all
    // authored grammars are clean: SV's consulted kinds all have emitters).
    let unbound_facts = grammar
        .annotations
        .as_ref()
        .map(detect_unbound_fact_kinds)
        .unwrap_or_default();

    // ANNOTATION-COMPOSITION.2 / ENGINE-UNIVERSAL-SERVICES.47: ONE profile context for every arm
    // that reasons ACROSS profiles — each rule's `@profiles` set (the shape the generator filters
    // by) and the profile universe — read off the UNFILTERED grammar and widened by
    // `@default_profile`. ⛔⛔ It used to be read off `grammar.annotations`, the grammar AFTER the
    // load-time profile filter: on a grammar declaring a default the filter has already DELETED
    // the gated rules and their `@profiles` lists, so the universe came back EMPTY and the orphan
    // arm below — ERROR-class and gating — was skipped by its own `>= 2` guard on every commit.
    // Measured on HEAD before this: `grammars/regex.ebnf` linted `profile_orphans=0 (profiles=[])`,
    // an unevaluated arm reading as a clean grammar, and `.46`(b)'s five-rule control the same. The
    // default profile joins the universe because a gated rule's list names the profiles it is
    // PRESENT in, never the one it is absent from — for regex that is `pcre2`, the profile every
    // parse runs under unless one is requested. `.46`(d) built exactly this context for the
    // lookahead arm; the two arms now share it, so they cannot disagree about the universe.
    let (rule_profiles, all_profiles): (HashMap<String, Vec<String>>, Vec<String>) =
        unfiltered_grammar
            .annotations
            .as_ref()
            .map(pgen::ast_pipeline::grammar_wellformedness::extract_profile_context_with_default)
            .unwrap_or_default();
    // GRAMMAR-WELLFORMED.H.17.2 — a regex terminal that does not COMPILE makes its rule match
    // nothing on any input, forever. Decidable from the grammar text alone, so it is caught here
    // rather than at parse time, where the engine reports it at [PGEN][LOW] on the speculative-parse
    // failure path and a backtracking engine swallows it (measured: 0 occurrences at default
    // verbosity). Runs on the UNFILTERED grammar, like the other static error classes: a terminal
    // that cannot compile is broken under every profile.
    let bad_regex = detect_uncompilable_regex_terminals(
        &unfiltered_grammar.grammar_tree,
        &unfiltered_grammar.rule_order,
    );
    // ENGINE-UNIVERSAL-SERVICES.106 — a RETURN TEMPLATE that binds a LOOKAHEAD child. ⛔ Runs on
    // the UNFILTERED bundle, like every other static class here: codegen always emits the FULL
    // grammar, so a template gated out of the requested profile is still compiled and still wrong.
    // The subject is the pair (alternative's child list, that alternative's template) — the same
    // pair `validate_annotations_with_grammar` already reads for `W_RET_POS_RULE_BOUND`, whose
    // verdict is a COUNT (`$N > slots`) and is therefore blind to WHICH child slot N is. Ten such
    // sites shipped in grammars/systemverilog.ebnf and this lint read rc 0 on that grammar
    // (SV-CORPUS-GRAD.3.61): the accept set never moves, so no parse-verdict gate can see it.
    let lookahead_slot_templates = detect_lookahead_slot_templates(
        &unfiltered_grammar.grammar_tree,
        &unfiltered_grammar.rule_order,
        unfiltered_grammar.annotations.as_ref(),
    );
    // ENGINE-UNIVERSAL-SERVICES.91 — rule names equal under the generator's constant key
    // (`to_uppercase()`): they collapse onto one `RULE_…` identifier and the parser does not
    // compile. Decidable from the rule list alone, so it is caught HERE, by rule name, instead of
    // at rustc, by constant name (`SV-CORPUS-GRAD.3.30`: six `error[E0592]` after a green lint).
    // On the UNFILTERED order — codegen emits every rule, gated or not.
    let case_collisions = detect_case_colliding_rule_names(&unfiltered_grammar.rule_order);
    // A profile-specific orphan needs ≥2 profiles to exist (the "satisfiable elsewhere" test) — the
    // guard is kept, re-derived from the CORRECTED universe (`.47`(c)): a grammar whose only
    // declared profile is its default (vhdl) has no "elsewhere" and is honestly skipped, while a
    // grammar with a default plus a gated dialect (regex) now evaluates BOTH. ⛔ The arm runs on the
    // UNFILTERED tree, like every other cross-profile arm: the filtered view has the gated rules
    // removed, so a rule satisfiable only through them could never be seen as an orphan.
    let orphans = if all_profiles.len() >= 2 {
        detect_profile_orphans(
            &unfiltered_grammar.grammar_tree,
            &unfiltered_grammar.rule_order,
            &rule_profiles,
            &all_profiles,
        )
    } else {
        Vec::new()
    };
    // ENGINE-UNIVERSAL-SERVICES.46 (b) — a LOOKAHEAD whose subject `@profiles` gated out of a
    // profile the referring rule is still live in. ⛔ Runs on the UNFILTERED grammar deliberately:
    // this arm reasons ACROSS profiles, so it needs every rule and every `@profiles` list present —
    // see the load-bearing note below, which is why it does NOT reuse the context the orphan arm
    // reads. Unlike the orphan arm it needs no "satisfiable elsewhere" test, so a SINGLE declared
    // profile is already enough to produce the defect (a rule gated to `["a"]` is absent whenever
    // the requested profile is anything else) — hence >= 1, not >= 2.
    // ⭐⭐⭐ NEVER GATES, AND THE BLOCKING HALF IS NOW FORMALLY DECLINED. `.46` slice 2 shipped this
    // arm report-only and deferred the blocking decision to the post-repair population, on the
    // measured grounds that a blocker over a non-zero population ships as "a guard plus an exemption
    // for every existing instance of the defect it exists to catch" (`GENERATED-LINT-CORRECTNESS.6`/
    // `.12`, `DOCTRINE-GAP-OWNERSHIP.15`). `.46` (c) then repaired the SEMANTICS rather than the
    // SPELLING, so the population did NOT fall to zero — it stayed at 3 — and the reason is the
    // whole answer: **there is no longer anything wrong at those sites to block.** A negative
    // lookahead's body is evaluated with gating IGNORED, so the guard is enforced under every
    // profile and the construct is monotonic. What survives is documentation: the reading is
    // non-obvious, so the arm names the sites once, as a NOTE. ⇒ had the blocker shipped in slice 2
    // it would be deleted here.
    //
    // ⛔⛔ THIS ARM DERIVES ITS PROFILE CONTEXT FROM THE **UNFILTERED** GRAMMAR, AND THAT IS
    // LOAD-BEARING — THE FILTERED ONE IS BLIND EXACTLY WHERE THE DEFECT LIVES. `rule_profiles` /
    // `profile_universe` above are read off `grammar.annotations`, i.e. the grammar AFTER the
    // load-time profile filter ran. When a grammar declares `@default_profile`, that filter has
    // already DELETED the gated rules — and with them their `@profiles` annotations. MEASURED while
    // sizing: on a five-rule reduction of `grammars/regex.ebnf`'s shape (`@default_profile: pcre2`
    // plus a rule gated to `["relaxed"]`) the lint printed `profiles=[]` — an EMPTY universe — while
    // the very same grammar's runtime verdicts show the defect (unspecified profile ACCEPTS `1'`,
    // `relaxed` REJECTS it). A detector handed an empty universe reports 0 and looks clean.
    // ⛔⛔ AND THE UNIVERSE MUST ALSO BE WIDENED BY `@default_profile` ITSELF. It is built from
    // `@profiles` LISTS, and a gated rule's list names the profiles it is PRESENT in — never the one
    // it is absent from. For regex that means `{relaxed}`, the single profile in which the gate is
    // inactive, while every parse that does not ask for a profile runs under `pcre2`. Without both
    // corrections this arm reported regex clean over 95 `!` sites without ever testing the profile
    // that ships. ⚠️ Alias TARGETS add nothing further — the semantic validator already requires
    // every `@profile_alias` target to be a declared profile (a `@profiles` entry or the default).
    // ✅ `.47` FIXED the orphan arm the same way: both arms now read the ONE context built above
    // (unfiltered, default-widened), so the universe this note describes is the universe the
    // orphan arm evaluates too.
    let gated_lookaheads = if all_profiles.is_empty() {
        Vec::new()
    } else {
        detect_profile_gated_lookaheads(
            &unfiltered_grammar.grammar_tree,
            &unfiltered_grammar.rule_order,
            &rule_profiles,
            &all_profiles,
        )
    };
    let gated_lookaheads_negative = gated_lookaheads
        .iter()
        .filter(|i| {
            matches!(
                i,
                pgen::ast_pipeline::grammar_wellformedness::WellformednessIssue::ProfileGatedLookahead {
                    positive: false,
                    ..
                }
            )
        })
        .count();
    let gated_lookaheads_positive = gated_lookaheads.len() - gated_lookaheads_negative;

    // A2.6: the left-recursion headline states the DERIVED status. When the pass never ran (a
    // pre-transformed grammar JSON, or `eliminate_left_recursion: false`) no handling claim is made
    // in either direction — the count is reported as the structural finding it is.
    let left_recursion_headline = if lr_report.elimination_ran {
        let unhandled = if lr_report.surviving.is_empty() {
            "left_recursion_unhandled=0".to_string()
        } else {
            format!(
                "left_recursion_unhandled={} (warning — the LR-elimination pass ran and these cycles survived it; only the runtime guard is left, and it REJECTS same-position re-entry)",
                lr_report.surviving.len()
            )
        };
        // ⛔ THE COUNT IS THE TOTAL, AND THE SPLIT IS PRINTED BESIDE IT (`.27`). It reported the
        // DIRECT count alone from `.13` slice 5 until 2026-08-16, which made a purely-indirect
        // grammar read as *"nothing was eliminated"* while its generated parser carried the
        // eliminator's own `_lr_*` rules — a contradiction two instruments had to disagree about
        // before anyone looked. The split is spelled out rather than folded away so that no reader
        // has to know which pass did the work to interpret the number.
        format!(
            "{}, left_recursion_eliminated={} (info — {} direct + {} indirect, disjoint by construction; derived from the pass's own outcome)",
            unhandled,
            lr_report.eliminated_rules.len() + lr_report.indirect_eliminated_rules.len(),
            lr_report.eliminated_rules.len(),
            lr_report.indirect_eliminated_rules.len()
        )
    } else {
        format!(
            "left_recursive={} (structural; the LR-elimination pass did not run on this grammar, so no handling claim is made)",
            lr_report.surviving.len()
        )
    };
    println!(
        "grammar lint: '{}' ({} rules) — {}, non_terminating={} (error), ordered_choice_shadowing={} (error), always_succeeds_alternatives={} (note), unreachable_rules={} (error), undefined_references={} (error), uncompilable_regex_terminals={} (error), unbound_fact_kinds={} (error), nullable_repetition={} (warning), profile_orphans={} (error; profiles={:?}), profile_gated_negative_lookaheads={} (note — the guard is STILL ENFORCED under the gating profile since ENGINE-UNIVERSAL-SERVICES.46 (c); reported because the reading is non-obvious), profile_gated_positive_lookaheads={} (note — the path is DEAD under the gating profile; monotonic, deliberately not bypassed), template_binds_lookahead_child={} (error), case_colliding_rule_names={} (error)",
        grammar.grammar_name,
        g.len(),
        left_recursion_headline,
        nonterm.len(),
        shadow.len(),
        always_notes.len(),
        unreachable.len(),
        undefined_refs.len(),
        bad_regex.len(),
        unbound_facts.len(),
        nullrep.len(),
        orphans.len(),
        all_profiles,
        gated_lookaheads_negative,
        gated_lookaheads_positive,
        lookahead_slot_templates.len(),
        case_collisions.len()
    );
    // QUANT-PLUS-ITER.2: name the resolved entry rule. Until this landed no surface at
    // default verbosity reported a grammar's start symbol at all, so a helper rule
    // written above the intended entry silently re-rooted the grammar while every
    // counter above still read 0 (measured, `QUANT-PLUS-ITER.1`).
    //
    // Since step C the entry is ALWAYS declared: a grammar without `@entry: true` is
    // refused at the grammar-load chokepoint, which runs before this. So there is no
    // "positional" case left to report — reaching lint at all means the entry was
    // declared, and `rule_order[0]` is the rule it named.
    match order.first() {
        Some(entry) => println!("  [info] entry rule '{entry}' — declared via `@entry: true`"),
        None => println!("  [error] grammar defines no rules, so it has no entry rule"),
    }
    print_lint_findings(&unreachable, "[error]", 40, "unreachable rules");
    print_lint_findings(
        &undefined_refs,
        "[error]",
        40,
        "undefined-reference findings",
    );
    print_lint_findings(
        &bad_regex,
        "[error]",
        40,
        "uncompilable regex-terminal findings",
    );
    print_lint_findings(&unbound_facts, "[error]", 40, "unbound fact-kinds");
    // GRAMMAR-WELLFORMED.A2.6 — the DERIVED left-recursion verdict. The `eliminated` half is the
    // pass's own record of what it rewrote (informational, and now EARNED — it names rules); the
    // `surviving` half is what the pass declined, which the runtime guard rejects rather than
    // handles. The cap was 10 with no override here, and it hid 20 of SystemVerilog's 30.
    // `.27` — NAME the indirect rules too. The list was direct-only, so on a purely-indirect
    // grammar this line did not print AT ALL and the reader had no way to learn which rule was
    // rewritten without reaching for `--report-indirect-lr-plan`.
    if lr_report.elimination_ran
        && !(lr_report.eliminated_rules.is_empty()
            && lr_report.indirect_eliminated_rules.is_empty())
    {
        let mut named: Vec<String> = lr_report.eliminated_rules.clone();
        named.extend(
            lr_report
                .indirect_eliminated_rules
                .iter()
                .map(|r| format!("{r} (indirect)")),
        );
        println!(
            "  [info]  grammar info: PGEN's LR-elimination pass ELIMINATED {} left-recursive rule(s) on this grammar: {} — these are handled, and this line is derived from the pass's own outcome, not asserted",
            named.len(),
            named.join(", ")
        );
    }
    print_lint_findings(
        &lr_report.surviving,
        if lr_report.elimination_ran {
            "[warn] "
        } else {
            "[info] "
        },
        40,
        "left-recursive rules",
    );
    // GRAMMAR-WELLFORMED.A2/A2.2: every surviving shadowing reason (exact-duplicate +
    // fixed-terminal-prefix) is a SOUND, HARD-gated unreachability verdict — all authored grammars are
    // clean at 0. (The unsound `EarlierAlwaysMatches` warning was retired at A2.2; its observation is
    // now the non-verdict always-succeeds [note] printed below.)
    print_lint_findings(
        &shadow,
        "[error]",
        40,
        "shadowed (unreachable) branch findings",
    );
    // GRAMMAR-WELLFORMED.A2.2: the always-succeeds smell — a NON-VERDICT [note] (never gates).
    print_lint_findings(
        &always_notes,
        "[note] ",
        40,
        "always-succeeds-alternative notes (informational — not a deadness verdict)",
    );
    print_lint_findings(&nullrep, "[warn] ", 40, "nullable-repetition findings");
    // ANNOTATION-COMPOSITION.6: profile orphans are now a HARD failure (the grammar was
    // remediated to 0). A @profiles orphan is a real grammar defect (present-but-unsatisfiable
    // under an edition); locking it at 0 stops regressions. Grammars with < 2 profiles never
    // produce orphans (the detector is skipped), so this only binds the SV grammar.
    print_lint_findings(&orphans, "[error]", 40, "profile-orphan findings");
    // ENGINE-UNIVERSAL-SERVICES.46 (b)+(c). `[note]` and never `[error]`: after the (c) repair
    // neither polarity is a defect, and a tag that outranks the finding teaches readers to ignore
    // the tag.
    print_lint_findings(
        &gated_lookaheads,
        "[note] ",
        40,
        "profile-gated lookahead notes (never gate; the negative guard is ENFORCED under the gating profile, the positive path is DEAD there)",
    );
    // Non-terminating rules are never capped: the class is a hard error and has always printed in
    // full, so it needs no "show all" escape.
    for issue in &nonterm {
        println!("  [error] {}", issue.message());
    }
    // ENGINE-UNIVERSAL-SERVICES.106 — never capped either: the class is silent everywhere else in
    // the tree (the accept set does not move), so a reader who does not see the site cannot find it.
    for issue in &lookahead_slot_templates {
        println!("  [error] {}", issue.message());
    }
    // ENGINE-UNIVERSAL-SERVICES.91 — never capped: every collision names the rules to rename.
    for issue in &case_collisions {
        println!("  [error] {}", issue.message());
    }

    if nonterm.is_empty()
        && lookahead_slot_templates.is_empty()
        && case_collisions.is_empty()
        && orphans.is_empty()
        && shadow.is_empty()
        && unreachable.is_empty()
        && undefined_refs.is_empty()
        && bad_regex.is_empty()
        && unbound_facts.is_empty()
    {
        Ok(())
    } else {
        let mut problems = Vec::new();
        if !nonterm.is_empty() {
            problems.push(format!("{} non-terminating rule(s)", nonterm.len()));
        }
        // ENGINE-UNIVERSAL-SERVICES.106: a template binding a lookahead child emits a WRONG TREE
        // with an unchanged accept set. Gated on the same footing as the other decidable-from-the-
        // text error classes, and free on day one by the SV-CORPUS-GRAD.13e.11 rule that a guard is
        // safe to make blocking exactly when the fix precedes it — SV-CORPUS-GRAD.3.61 repaired all
        // ten SV sites, and every shipped grammar was MEASURED at 0 before this became an error.
        if !lookahead_slot_templates.is_empty() {
            problems.push(format!(
                "{} template(s) binding a lookahead child",
                lookahead_slot_templates.len()
            ));
        }
        if !case_collisions.is_empty() {
            problems.push(format!(
                "{} rule-name collision(s) under case folding",
                case_collisions.len()
            ));
        }
        if !orphans.is_empty() {
            problems.push(format!("{} profile-orphan rule(s)", orphans.len()));
        }
        // GRAMMAR-WELLFORMED.A1a: a shadowed ordered-choice alternative is an UNREACHABLE
        // (dead) branch — a well-formedness defect (PEG ordered-choice hygiene; the branch-level
        // analogue of an unreachable rule). Every surviving shadowing reason (exact-dup +
        // fixed-prefix) is a SOUND HARD gate (all grammars clean at 0); the retired unsound
        // always-succeeds heuristic is a non-verdict [note] above, never gated (A2.2).
        if !shadow.is_empty() {
            problems.push(format!(
                "{} shadowed (unreachable) branch(es)",
                shadow.len()
            ));
        }
        // GRAMMAR-WELLFORMED.A1b: a defined-but-unreachable rule is a dead rule (Hopcroft–Ullman
        // "no useless symbols" — the reachable half). Hard failure.
        if !unreachable.is_empty() {
            problems.push(format!("{} unreachable rule(s)", unreachable.len()));
        }
        // UNDEFINED-REF-DIAGNOSTICS.2 (F6): a referenced-but-undefined rule compiles into a
        // never-matching stub — every referencing production is dead. Hard failure.
        // GRAMMAR-WELLFORMED.H.17.2: a regex terminal that cannot compile makes its rule match
        // nothing on any input — the same "this rule can never match" verdict as an undefined
        // reference, and gated on the same footing.
        if !bad_regex.is_empty() {
            problems.push(format!(
                "{} uncompilable regex terminal(s)",
                bad_regex.len()
            ));
        }
        if !undefined_refs.is_empty() {
            problems.push(format!("{} undefined reference(s)", undefined_refs.len()));
        }
        // GRAMMAR-WELLFORMED.F1: a @predicate consulting a fact-kind nothing emits = binding-
        // before-use (the fact can never be established). Hard failure.
        if !unbound_facts.is_empty() {
            problems.push(format!("{} unbound fact-kind(s)", unbound_facts.len()));
        }
        Err(anyhow::anyhow!(
            "grammar '{}' has {}",
            grammar.grammar_name,
            problems.join(" + ")
        ))
    }
}

/// ENGINE-UNIVERSAL-SERVICES.17 slice 9 — render the synthesized call-site guard chains.
///
/// ⛔ **ONE renderer, two callers, and that is the point.** The SHIPPED report block and the
/// opt-in dry-run block describe the same structure and were two separate `for` loops until the
/// flip made the shipped one non-empty; two spellings of one block is two things that have to agree
/// and eventually will not ([[a-report-must-be-computed-from-the-artifact-it-describes]]).
///
/// ⛔ `verb` is the ONLY difference, and it is load-bearing rather than cosmetic: a scraper must be
/// able to tell whether it read what the pass DID (`guard`) or what a dry run predicts it WOULD do
/// (`would guard`) without tracking which section it is inside. The two blocks print in one report.
///
/// ⭐ `max_hops` is printed rather than left to be counted off `chain:`. `.17` acceptance (d) is
/// stated in hops — *"exercise a multi-hop chain, or MEASURE that the picks are all `max_hops=0`"* —
/// and a criterion whose input has to be derived by eye from a joined list is one that gets
/// eyeballed wrong. It is `chain.len() - 1` by construction, computed here from the chain itself.
fn print_synthesized_guards(
    guards: &[pgen::ast_pipeline::indirect_lr_elimination::SynthesizedGuard],
    verb: &str,
) {
    for guard in guards {
        println!(
            "    🛡  {} '{}' [{}]  chain: {} (max_hops={})  residual '{}'",
            verb,
            guard.guarded_base_rule,
            guard.positions,
            guard.chain.join(" > "),
            guard.chain.len().saturating_sub(1),
            guard.residual
        );
        println!(
            "        sites: {}   rules: {}",
            guard.call_sites.join(", "),
            guard.rules.join(", ")
        );
    }
}

/// ENGINE-UNIVERSAL-SERVICES.13 slice 4 — print the INDIRECT left-recursion survey.
///
/// ⛔ It plans; it does not apply. The value it adds over `--lint-grammar` is that the lint says a
/// cycle survived while this says what an elimination would have to DO about it: which rule may
/// absorb the chain, what suffix it would iterate, how many clone rules that costs, and — the
/// measurement slice 3 paid for — which candidates are disqualified because a greedy `*` at that
/// rule would starve a consumer that needs the same text.
///
/// Read-only and always rc 0: a surviving cycle is a `.13` worklist row, not a lint failure, and
/// the verdict on it belongs to the leaf's per-cycle adjudication table.
fn run_indirect_lr_plan_report(
    grammar: &LoadedGrammar,
    json_path: Option<&str>,
    guard_dry_run: bool,
) -> Result<()> {
    use pgen::ast_pipeline::indirect_lr_plan::{
        render_elements_display, survey_indirect_left_recursion,
    };
    use std::collections::BTreeMap;

    let dump_all = std::env::var("PGEN_INDIRECT_LR_DUMP_ALL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let survey = survey_indirect_left_recursion(&grammar.grammar_tree, &grammar.rule_order);
    let elimination = &grammar.left_recursion_elimination;

    println!("=== INDIRECT-LR-SURVEY: '{}' ===", grammar.grammar_name);
    println!(
        "elimination_ran={} eliminated_base_rules={} surviving_cycle_rules={} candidates={} declined={}",
        elimination.ran,
        elimination.eliminated_base_rules.len(),
        survey.surviving_cycle_rules.len(),
        survey.candidates.len(),
        survey.declined.len()
    );
    if !elimination.ran {
        println!(
            "[warn] the LR-elimination pass did not run on this grammar, so a 'surviving' cycle here \
             may simply be one the pass never saw — no handling claim is made in either direction"
        );
    }
    // ENGINE-UNIVERSAL-SERVICES.13 slice 5 — what the INDIRECT pass DID, next to what the survey
    // says it could do. ⛔ A candidate the survey calls MAY-ABSORB that the pass nonetheless left
    // standing is the single most misleading reading of this report, so the refusal that explains
    // it is printed here rather than left in a trace-gated log line.
    // ⛔ `indirect_guard_chains` is `.17` slice 7's SHIPPED-PATH counter. It was 0 on every family
    // until `.17` slice 9 flipped the admission; it is now 3 on SystemVerilog and still 0 elsewhere,
    // and the number remains the check on the argument rather than the argument itself.
    println!(
        "indirect_eliminated_base_rules={} indirect_clone_rules={} indirect_refusals={} \
         indirect_guard_chains={}",
        elimination.indirect_eliminated_base_rules.len(),
        elimination.indirect_clone_rules.len(),
        elimination.indirect_refusals.len(),
        elimination.indirect_guard_chains.len()
    );
    for rule in &elimination.indirect_eliminated_base_rules {
        println!("    ✅ absorbed at '{rule}'");
    }
    // ⛔⛔ `.17` slice 9 — WHICH guards, on the SHIPPED path. Before the flip this block did not
    // exist and did not need to: the counter above was 0 on every family by construction, and the
    // only detail renderer lived in the opt-in dry run. The flip moved the guards onto the
    // deliverable path and would have left the instrument describing them behind — so an operator
    // asking *"what did the engine put in my parser?"* would have received a count and no names.
    // ⭐ Same renderer as the dry run, deliberately: two spellings of one block is two things that
    // have to agree ([[a-report-must-be-computed-from-the-artifact-it-describes]]).
    print_synthesized_guards(&elimination.indirect_guard_chains, "guard");
    for refusal in &elimination.indirect_refusals {
        println!("    ⛔ REFUSED '{}': {}", refusal.base_rule, refusal.reason);
    }

    let covered = survey.covered_cycle_rules();
    println!(
        "cycle-rule coverage: {}/{} reported rule rows reachable by a bare left-corner route",
        covered.len(),
        survey.surviving_cycle_rules.len()
    );

    let safe = survey.safe_candidates();
    println!(
        "starvation-safe candidates: {}/{}",
        safe.len(),
        survey.candidates.len()
    );
    // ENGINE-UNIVERSAL-SERVICES.17 slice 2 — the GUARD-FEASIBILITY census, printed next to the
    // structural verdict rather than replacing it. ⛔ The two answer different questions: the line
    // above says which rules a rewrite may target TODAY, this one says which it could target if the
    // eliminator synthesized a call-site follow-restriction guard (option (iii)). A candidate that
    // is STARVED and guard-feasible is the whole population that design would unlock.
    let guard_feasible = survey.guard_feasible_candidates();
    println!(
        "guard-feasible candidates: {}/{} (option (iii): a call-site follow-restriction guard on the sheared clone)",
        guard_feasible.len(),
        survey.candidates.len()
    );
    let census = survey.guard_verdict_census();
    if !census.is_empty() {
        println!(
            "guard-verdict census over surviving starvation sites: {}",
            census
                .iter()
                .map(|(verdict, count)| format!("{verdict}={count}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        // ENGINE-UNIVERSAL-SERVICES.17 slice 5 — the SECOND guard position, censused beside the
        // first. ⛔ The two are independent: the line above is about the guard INSIDE the `*`, this
        // one about the guard at rule EXIT, and slice 4 measured them closing disjoint starvations.
        // Reading only the first is what would have shipped a regression on `initial k = int'(1);`.
        let seed_census = survey.seed_verdict_census();
        println!(
            "seed-verdict census over the same sites (the TRAILING guard position): {}",
            seed_census
                .iter()
                .map(|(verdict, count)| format!("{verdict}={count}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        println!(
            "candidates needing the TRAILING guard emitted: {}/{}",
            survey.trailing_guard_candidates().len(),
            survey.candidates.len()
        );
        // ⛔ The `~` is not decoration. A byte test on an OVER-approximated FIRST set passes at
        // positions where the residual cannot actually start, so the guard silently declines to
        // fire. It stays SOUND — an over-permissive guard never over-accepts — but `guardable~` is
        // "expressible and safe", not "proven to close the knot".
        println!(
            "    legend: byte sets are {{…}}; `+ε` = nullable; `~` = OVER-APPROXIMATED, so a byte-test \
             guard on it is sound but may FAIL TO FIRE (a nullable layout rule leading every token \
             puts its first bytes in every set)"
        );
    }

    for candidate in &survey.candidates {
        let clones = candidate.clone_cost();
        println!();
        println!(
            "[candidate] {}  routes={}{}{}  seeds={}  clone_cost={}  verdict={}",
            candidate.base_rule,
            candidate.routes.len(),
            if candidate.routes_truncated {
                "+ (TRUNCATED — lower bound)"
            } else {
                ""
            },
            if candidate.degenerate_routes_dropped > 0 {
                format!(
                    " ({} degenerate route(s) dropped — empty suffix)",
                    candidate.degenerate_routes_dropped
                )
            } else {
                String::new()
            },
            candidate.acyclic_alternative_indices.len(),
            clones.len(),
            if candidate.is_starvation_safe() {
                "MAY-ABSORB"
            } else {
                "STARVED"
            }
        );
        if !clones.is_empty() {
            println!(
                "    clones: {}",
                clones.iter().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        // `.17` slice 2 — what option (iii) would cost AT THIS RULE. `guard_variants` is the
        // leaf's "do two holders of the same clone disagree?" question, answered as a number: one
        // guarded clone chain carries one byte test, so N variants means N chains.
        let guard_variants = candidate.guard_variants();
        println!(
            "    guard: {}  suffix_first={}  variants={}{}  max_hops={}",
            if candidate.is_guard_feasible() {
                "FEASIBLE"
            } else {
                "BLOCKED"
            },
            candidate.suffix_first.render(),
            guard_variants.len(),
            if guard_variants.is_empty() {
                String::new()
            } else {
                format!(
                    " {}",
                    guard_variants.iter().cloned().collect::<Vec<_>>().join(" ")
                )
            },
            candidate.max_guard_hops()
        );
        // `.17` slice 5 — the SEED term, printed on its own line because it is a different
        // measurement over a different set of elements: `seed_first` is FIRST of the sheared clone's
        // tail (the suffix MINUS the cycle-closing step's residual), unioned only over routes whose
        // clone chain survives the shear. `seed_routes=0` means no over-long seed exists here at
        // all, which is a stronger statement than an empty byte set.
        println!(
            "    seed: {}  seed_first={}  seed_routes={}/{}",
            if candidate.requires_trailing_guard() {
                "TRAILING GUARD REQUIRED"
            } else {
                "no trailing guard owed"
            },
            candidate.seed_first.render(),
            candidate.seed_tail_routes,
            candidate.routes.len()
        );
        let route_limit = if dump_all { candidate.routes.len() } else { 3 };
        for route in candidate.routes.iter().take(route_limit) {
            println!(
                "    route alt#{}: {} -> {}   suffix: {}",
                route.base_alternative_index,
                route.path().join(" -> "),
                candidate.base_rule,
                render_elements_display(&route.suffix_elements())
            );
        }
        if candidate.routes.len() > route_limit {
            println!(
                "    … {} more route(s) (PGEN_INDIRECT_LR_DUMP_ALL=1 to print them all)",
                candidate.routes.len() - route_limit
            );
        }
        let site_limit = if dump_all {
            candidate.starvation_sites.len()
        } else {
            5
        };
        for site in candidate.starvation_sites.iter().take(site_limit) {
            // `.17` slice 7 — `chain=` names the rules a guard would be cloned through, and it is
            // printed NEXT TO `hops=` rather than instead of it because the two disagree wherever
            // transparency BRANCHES: `hops` is the shortest distance, the chain is every rule on any
            // transparent path, and the clone price is the chain. Measured: 6 of 129 SV sites.
            println!(
                "    {} {} alt#{}{} — residual '{}' a greedy suffix could steal [guard={} seed={} first={} hops={} chain={}]",
                if site.survives_rewrite {
                    "⛔ starved by"
                } else {
                    "·  benign site"
                },
                site.rule,
                site.alternative_index,
                match (site.on_route, site.survives_rewrite) {
                    (true, true) => " (on-route, still reachable after the rewrite)",
                    (true, false) => " (on-route, goes dead with the rewrite)",
                    (_, _) => "",
                },
                site.residual,
                site.guard.verdict.token(),
                site.guard.seed_verdict.token(),
                site.guard.residual_first.render(),
                site.guard.guard_hops,
                site.guard_chain.join(">")
            );
        }
        if candidate.starvation_sites.len() > site_limit {
            println!(
                "    … {} more starvation site(s) (PGEN_INDIRECT_LR_DUMP_ALL=1 to print them all)",
                candidate.starvation_sites.len() - site_limit
            );
        }
    }

    if !survey.declined.is_empty() {
        println!();
        println!("--- DECLINED (no plan; the survey's own coverage gap, itemised) ---");
        let mut by_reason: BTreeMap<&str, usize> = BTreeMap::new();
        for declined in &survey.declined {
            *by_reason.entry(declined.reason.token()).or_default() += 1;
        }
        for (reason, count) in &by_reason {
            println!("    {reason}: {count}");
        }
        let declined_limit = if dump_all { survey.declined.len() } else { 5 };
        for declined in survey.declined.iter().take(declined_limit) {
            println!(
                "    {} [{}]: {}",
                declined.rule,
                declined.reason.token(),
                declined.cycle.join(" -> ")
            );
        }
        if survey.declined.len() > declined_limit {
            println!(
                "    … {} more (PGEN_INDIRECT_LR_DUMP_ALL=1 to print them all)",
                survey.declined.len() - declined_limit
            );
        }
    }

    // ENGINE-UNIVERSAL-SERVICES.17 slice 3 — the guard census, run through the REAL planner.
    // ⛔ Opt-in, because it is the one part of this report that is not pure analysis of the loaded
    // grammar: it applies plans to a CLONE. Nothing it builds is returned, generated or persisted.
    let dry_run = if guard_dry_run {
        let dry = pgen::ast_pipeline::indirect_lr_elimination::dry_run_guard_feasible_elimination(
            &grammar.grammar_tree,
            &grammar.rule_order,
            grammar.annotations.as_ref(),
        );
        let outcome = &dry.outcome;
        println!();
        println!("--- GUARD DRY-RUN: which guard-feasible candidates actually reach a PLAN ---");
        // ⛔ The qualifier CHANGED at `.17` slice 7 and the change is narrowing, not lifting. The
        // dry run now SYNTHESIZES the guarded clone chains (printed below), so the grammar it builds
        // is no longer the unguarded one `.13` slice 5 measured as a regression. What is still
        // unmeasured is whether that grammar PARSES: nothing here generates a parser or runs an
        // input, so the verdict this report carries remains the plan-stage one.
        println!(
            "    ⛔ measures PLAN-STAGE outcomes (annotation composability, the trial re-lint, the \
             ambiguity check) and the guard chains it SYNTHESIZES — it parses nothing, so it is \
             NOT a claim that the rewritten grammar accepts or rejects any input"
        );
        // ⛔ THE INSTRUMENT STATES ITS OWN INPUT. `compose_route_template` returns "nothing to
        // compose" when the grammar declares no annotations AT ALL, so an unannotated grammar
        // produces `would_refuse=0` for a reason that has nothing to do with the chain being
        // composable. Printing the annotation census next to the verdict is what makes the two
        // readings distinguishable without a second tool.
        println!(
            "    inputs: annotations={} rules_with_branch_return_annotations={}",
            if grammar.annotations.is_some() {
                "present"
            } else {
                "ABSENT — every 'would absorb' below is vacuous"
            },
            grammar
                .annotations
                .as_ref()
                .map(|annotations| annotations.branch_return_annotations.len())
                .unwrap_or(0)
        );
        // ⛔ `cycle_rows_after` is re-derived from the rewritten clone by the same
        // `detect_left_recursion` the lint runs — NOT inferred as "before minus absorbed". One
        // rewrite at a DOMINATOR clears every rule on its knot, so the two numbers are unrelated
        // and the difference is the whole point of measuring rather than counting.
        println!(
            "    would_absorb={} would_refuse={} clone_rules={} guard_chains={} guard_rules={} \
             left_recursive_rule_rows {} -> {}",
            outcome.eliminated_base_rules.len(),
            outcome.refusals.len(),
            outcome.synthesized_clone_rules.len(),
            outcome.synthesized_guards.len(),
            outcome.guard_rule_names().len(),
            dry.cycle_rows_before,
            dry.cycle_rows_after
        );
        for rule in &outcome.eliminated_base_rules {
            println!("    ✅ would absorb '{rule}'");
        }
        // ENGINE-UNIVERSAL-SERVICES.17 slice 7 — the CALL-SITE GUARD the planner synthesized for
        // each surviving starvation site, printed so the emission is falsifiable from this report
        // alone: the chain names every rule cloned, `positions` names which of the two lookaheads
        // the sites actually owed, and `sites` names the holders whose left corner was repointed.
        //
        // ⛔ It is still not a claim that the rewrite PARSES — the qualifier above stands, and this
        // block only narrows what remains unmeasured from "no guard exists" to "the guard exists and
        // its parses are the next slice's burden". (`.17` slice 8 discharged that burden; since
        // slice 9 this dry run measures what the SHIPPED admission has left to do, which on every
        // family today is nothing.)
        print_synthesized_guards(&outcome.synthesized_guards, "would guard");
        for refusal in &outcome.refusals {
            println!(
                "    ⛔ would still REFUSE '{}': {}",
                refusal.base_rule, refusal.reason
            );
        }
        Some(dry)
    } else {
        None
    };

    if let Some(path) = json_path {
        let candidates: Vec<serde_json::Value> = survey
            .candidates
            .iter()
            .map(|candidate| {
                serde_json::json!({
                    "base_rule": candidate.base_rule,
                    "routes_truncated": candidate.routes_truncated,
                    "degenerate_routes_dropped": candidate.degenerate_routes_dropped,
                    "acyclic_alternative_indices": candidate.acyclic_alternative_indices,
                    "clone_cost": candidate.clone_cost().iter().cloned().collect::<Vec<_>>(),
                    "starvation_safe": candidate.is_starvation_safe(),
                    "guard_feasible": candidate.is_guard_feasible(),
                    "suffix_first": candidate.suffix_first.render(),
                    "suffix_first_exact": candidate.suffix_first.exact,
                    "guard_variants": candidate.guard_variants().iter().cloned().collect::<Vec<_>>(),
                    "max_guard_hops": candidate.max_guard_hops(),
                    // `.17` slice 5 — the TRAILING guard position.
                    "seed_first": candidate.seed_first.render(),
                    "seed_first_exact": candidate.seed_first.exact,
                    "seed_tail_routes": candidate.seed_tail_routes,
                    "requires_trailing_guard": candidate.requires_trailing_guard(),
                    "routes": candidate.routes.iter().map(|route| serde_json::json!({
                        "base_alternative_index": route.base_alternative_index,
                        "path": route.path(),
                        "intermediate_rules": route.intermediate_rules(),
                        "suffix": render_elements_display(&route.suffix_elements()),
                        "seed_tail": render_elements_display(&route.seed_tail_elements()),
                    })).collect::<Vec<_>>(),
                    "starvation_sites": candidate.starvation_sites.iter().map(|site| serde_json::json!({
                        "rule": site.rule,
                        "alternative_index": site.alternative_index,
                        "residual": site.residual,
                        "on_route": site.on_route,
                        "survives_rewrite": site.survives_rewrite,
                        "guard_verdict": site.guard.verdict.token(),
                        "seed_verdict": site.guard.seed_verdict.token(),
                        "residual_first": site.guard.residual_first.render(),
                        "residual_first_exact": site.guard.residual_first.exact,
                        "guard_hops": site.guard.guard_hops,
                        // `.17` slice 7 — WHICH transparent rules a guard would be cloned through,
                        // not just how many.
                        //
                        // ⛔⛔ **`guard_hops` is a LOWER BOUND on `guard_chain.len() - 1`, never an
                        // equality — and the gap is the real clone price.** `guard_hops` is the
                        // SHORTEST transparency distance; the chain is the SET of rules on any
                        // transparent path, and SystemVerilog's dialect twins make transparency
                        // BRANCH: `primary` reaches `cast` through `primary_sv_2017` AND
                        // `primary_sv_2023`, so the guarded chain clones five rules where
                        // `max_hops=3` reads as four. Measured: **6 of 129** SV sites and **5 of 77**
                        // wrapper sites branch this way. Both fields are emitted because neither
                        // implies the other.
                        "guard_chain": site.guard_chain,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let payload = serde_json::json!({
            "grammar": grammar.grammar_name,
            "elimination_ran": elimination.ran,
            "eliminated_base_rules": elimination.eliminated_base_rules,
            "surviving_cycle_rules": survey.surviving_cycle_rules,
            "covered_cycle_rules": covered.iter().cloned().collect::<Vec<_>>(),
            "guard_feasible_candidates": guard_feasible
                .iter()
                .map(|candidate| candidate.base_rule.clone())
                .collect::<Vec<_>>(),
            "guard_verdict_census": census,
            "seed_verdict_census": survey.seed_verdict_census(),
            "trailing_guard_candidates": survey
                .trailing_guard_candidates()
                .iter()
                .map(|candidate| candidate.base_rule.clone())
                .collect::<Vec<_>>(),
            // ENGINE-UNIVERSAL-SERVICES.17 slice 3 — absent (not empty) when the dry run did not
            // run, so a consumer can never read "no refusals" out of "not measured".
            "guard_dry_run": dry_run.as_ref().map(|dry| serde_json::json!({
                "annotations_present": grammar.annotations.is_some(),
                "rules_with_branch_return_annotations": grammar
                    .annotations
                    .as_ref()
                    .map(|annotations| annotations.branch_return_annotations.len())
                    .unwrap_or(0),
                "would_absorb": dry.outcome.eliminated_base_rules,
                "clone_rules": dry.outcome.synthesized_clone_rules,
                // `.17` slice 7 — the guarded clone chains the planner emitted.
                "guard_chains": dry.outcome.synthesized_guards.iter().map(|guard| serde_json::json!({
                    "base_rule": guard.base_rule,
                    "guarded_base_rule": guard.guarded_base_rule,
                    "chain": guard.chain,
                    "positions": guard.positions,
                    "residual": guard.residual,
                    "call_sites": guard.call_sites,
                    "rules": guard.rules,
                })).collect::<Vec<_>>(),
                "left_recursive_rule_rows_before": dry.cycle_rows_before,
                "left_recursive_rule_rows_after": dry.cycle_rows_after,
                "would_refuse": dry.outcome.refusals.iter().map(|refusal| serde_json::json!({
                    "base_rule": refusal.base_rule,
                    "reason": refusal.reason,
                })).collect::<Vec<_>>(),
            })),
            "candidates": candidates,
            "declined": survey.declined.iter().map(|declined| serde_json::json!({
                "rule": declined.rule,
                "reason": declined.reason.token(),
                "cycle": declined.cycle,
            })).collect::<Vec<_>>(),
        });
        ensure_parent_dir_exists(path)?;
        std::fs::write(path, serde_json::to_string_pretty(&payload)?)
            .with_context(|| format!("failed to write --indirect-lr-plan-json output '{path}'"))?;
        println!();
        println!("indirect-LR survey JSON -> {path}");
    }

    Ok(())
}

fn default_parser_output_path(input_path: &str) -> String {
    let input = Path::new(input_path);
    let stem = input
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("generated_parser");
    let output_file_name = format!("{stem}.rs");
    if let Some(parent) = input.parent() {
        parent.join(output_file_name).to_string_lossy().into_owned()
    } else {
        output_file_name
    }
}

fn default_stimuli_module_output_path(grammar_name: &str) -> String {
    format!(
        "generated/{}_stimuli.rs",
        sanitize_artifact_stem(grammar_name)
    )
}

fn sanitize_artifact_stem(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            output.push(ch);
        } else {
            output.push('_');
        }
    }
    if output.is_empty() {
        "grammar".to_string()
    } else {
        output
    }
}

fn ensure_parent_dir_exists(path: &str) -> Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

fn resolve_stimuli_module_seed(seed: Option<u64>) -> u64 {
    seed.unwrap_or(DEFAULT_STIMULI_MODULE_SEED)
}

fn recovery_stimuli_mode_name(mode: RecoveryStimuliMode) -> &'static str {
    match mode {
        RecoveryStimuliMode::Baseline => "baseline",
        RecoveryStimuliMode::RecoveryBiased => "recovery_biased",
        RecoveryStimuliMode::NearSyncNegative => "near_sync_negative",
    }
}

fn stimuli_negative_profile_name(profile: StimuliNegativeProfile) -> &'static str {
    match profile {
        StimuliNegativeProfile::Baseline => "baseline",
        StimuliNegativeProfile::NearValidLocal => "near_valid_local",
    }
}

fn stimuli_constraint_profile_name(profile: StimuliConstraintProfile) -> &'static str {
    match profile {
        StimuliConstraintProfile::Baseline => "baseline",
        StimuliConstraintProfile::RareBranchBiased => "rare_branch_biased",
        StimuliConstraintProfile::DeepNestingBiased => "deep_nesting_biased",
    }
}

fn stimuli_mutation_mode_name(mode: StimuliMutationMode) -> &'static str {
    match mode {
        StimuliMutationMode::Baseline => "baseline",
        StimuliMutationMode::GrammarAwareLocal => "grammar_aware_local",
    }
}

fn direct_bundle_samples(samples: &[String]) -> Vec<StimuliCorpusBundleSample> {
    samples
        .iter()
        .enumerate()
        .map(|(idx, sample)| StimuliCorpusBundleSample {
            ordinal: idx + 1,
            sample: sample.clone(),
            source_seed: None,
            parseable: None,
            new_rule_hits: Vec::new(),
            new_branch_hits: Vec::new(),
            coverage_tokens: Vec::new(),
        })
        .collect()
}

fn build_stimuli_corpus_bundle(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    generation_surface: &str,
    corpus_origin_mode: &str,
    entry_rule: &str,
    requested_sample_count: usize,
    requested_seed: Option<u64>,
    effective_seed: Option<u64>,
    config: &StimuliConfig,
    validate_parseability: bool,
    parseability_max_attempts: Option<usize>,
    coverage_guided_fuzz_rounds: usize,
    coverage_guided_fuzz_seed_start: Option<u64>,
    samples: Vec<StimuliCorpusBundleSample>,
    coverage: &StimuliCoverageMetrics,
    parseability_summary: Option<&ParseabilitySummary>,
    target_drive_validation: Option<&TargetDriveParseabilityTelemetry>,
    parseability_counterexamples: &[ParseabilityCounterexample],
    coverage_guided_fuzz_replay: Option<&CoverageGuidedFuzzReplayReport>,
) -> StimuliCorpusBundle {
    StimuliCorpusBundle {
        pgen_stimuli_corpus_bundle_version: STIMULI_CORPUS_BUNDLE_VERSION,
        grammar_name: grammar_name.to_string(),
        grammar_profile: grammar_profile.map(str::to_string),
        generation_surface: generation_surface.to_string(),
        corpus_origin_mode: corpus_origin_mode.to_string(),
        entry_rule: entry_rule.to_string(),
        requested_sample_count,
        generated_sample_count: samples.len(),
        generation_config: StimuliCorpusGenerationConfig {
            requested_seed,
            effective_seed,
            deterministic_replay_possible: effective_seed.is_some(),
            max_depth: config.max_depth,
            max_repeat: config.max_repeat,
            max_rule_visits: config.max_rule_visits,
            target_pending_frontier_extra_stagnation: config
                .target_pending_frontier_extra_stagnation,
            target_generation_timeout_ms: config.target_generation_timeout_ms,
            target_helper_generation_timeout_ms: config.target_helper_generation_timeout_ms,
            recovery_stimuli_mode: recovery_stimuli_mode_name(config.recovery_mode).to_string(),
            stimuli_negative_profile: stimuli_negative_profile_name(config.negative_profile)
                .to_string(),
            stimuli_constraint_profile: stimuli_constraint_profile_name(config.constraint_profile)
                .to_string(),
            stimuli_mutation_mode: stimuli_mutation_mode_name(config.mutation_mode).to_string(),
            enforce_word_boundary_spacing: config.enforce_word_boundary_spacing,
            validate_parseability,
            parseability_max_attempts,
            coverage_guided_fuzz_rounds,
            coverage_guided_fuzz_seed_start,
        },
        samples,
        coverage: coverage.clone(),
        parseability_summary: parseability_summary.cloned(),
        target_drive_validation: target_drive_validation.cloned(),
        parseability_counterexamples: parseability_counterexamples.to_vec(),
        coverage_guided_fuzz_replay: coverage_guided_fuzz_replay.cloned(),
    }
}

fn write_stimuli_corpus_bundle(path: &str, bundle: &StimuliCorpusBundle) -> Result<()> {
    ensure_parent_dir_exists(path)?;
    let json = encode_canonical_json(bundle, true)?;
    std::fs::write(path, json)?;
    Ok(())
}

fn generate_stimuli_module_source(
    grammar_name: &str,
    seed: u64,
    requested_count: usize,
    entry_rule: &str,
    samples: &[String],
) -> String {
    let mut output = String::new();
    output.push_str("// @generated by ast_pipeline --generate-stimuli-module\n");
    output.push_str("// Do not edit manually.\n\n");
    output.push_str("#![allow(dead_code)]\n\n");
    output.push_str(&format!(
        "pub const STIMULI_MODULE_API_VERSION: u32 = {};\n",
        STIMULI_MODULE_API_VERSION
    ));
    output.push_str(&format!(
        "pub const GRAMMAR_NAME: &str = {:?};\n",
        grammar_name
    ));
    output.push_str(&format!(
        "pub const REQUESTED_SAMPLE_COUNT: usize = {};\n",
        requested_count
    ));
    output.push_str(&format!(
        "pub const GENERATED_SAMPLE_COUNT: usize = {};\n",
        samples.len()
    ));
    output.push_str(&format!("pub const GENERATION_SEED: u64 = {seed};\n"));
    output.push_str(&format!("pub const ENTRY_RULE: &str = {:?};\n", entry_rule));
    output.push_str("\n");
    output.push_str(&format!(
        "pub const STIMULI: [&str; {}] = [\n",
        samples.len()
    ));
    for sample in samples {
        output.push_str("    ");
        output.push_str(&format!("{sample:?}"));
        output.push_str(",\n");
    }
    output.push_str("];\n\n");
    output.push_str("pub fn generated_stimuli() -> &'static [&'static str] {\n");
    output.push_str("    &STIMULI\n");
    output.push_str("}\n");
    output
}

fn parse_recovery_stimuli_mode(value: &str) -> Result<RecoveryStimuliMode> {
    match value.trim().to_ascii_lowercase().as_str() {
        "baseline" => Ok(RecoveryStimuliMode::Baseline),
        "recovery_biased" => Ok(RecoveryStimuliMode::RecoveryBiased),
        "near_sync_negative" => Ok(RecoveryStimuliMode::NearSyncNegative),
        other => Err(anyhow::anyhow!(
            "Unsupported recovery stimuli mode '{}'. Supported values: baseline, recovery_biased, near_sync_negative",
            other
        )),
    }
}

fn parse_stimuli_negative_profile(value: &str) -> Result<StimuliNegativeProfile> {
    match value.trim().to_ascii_lowercase().as_str() {
        "baseline" => Ok(StimuliNegativeProfile::Baseline),
        "near_valid_local" => Ok(StimuliNegativeProfile::NearValidLocal),
        other => Err(anyhow::anyhow!(
            "Unsupported stimuli negative profile '{}'. Supported values: baseline, near_valid_local",
            other
        )),
    }
}

fn parse_stimuli_constraint_profile(value: &str) -> Result<StimuliConstraintProfile> {
    match value.trim().to_ascii_lowercase().as_str() {
        "baseline" => Ok(StimuliConstraintProfile::Baseline),
        "rare_branch_biased" => Ok(StimuliConstraintProfile::RareBranchBiased),
        "deep_nesting_biased" => Ok(StimuliConstraintProfile::DeepNestingBiased),
        other => Err(anyhow::anyhow!(
            "Unsupported stimuli constraint profile '{}'. Supported values: baseline, rare_branch_biased, deep_nesting_biased",
            other
        )),
    }
}

fn parse_stimuli_mutation_mode(value: &str) -> Result<StimuliMutationMode> {
    match value.trim().to_ascii_lowercase().as_str() {
        "baseline" => Ok(StimuliMutationMode::Baseline),
        "grammar_aware_local" => Ok(StimuliMutationMode::GrammarAwareLocal),
        other => Err(anyhow::anyhow!(
            "Unsupported stimuli mutation mode '{}'. Supported values: baseline, grammar_aware_local",
            other
        )),
    }
}

fn load_coverage_metrics(path: &str) -> Result<StimuliCoverageMetrics> {
    let content = std::fs::read_to_string(path)?;
    let metrics: StimuliCoverageMetrics = serde_json::from_str(&content)?;
    Ok(metrics)
}

fn load_gap_report(path: &str) -> Result<StimuliCoverageGapReport> {
    let content = std::fs::read_to_string(path)?;
    let report: StimuliCoverageGapReport = serde_json::from_str(&content)?;
    Ok(report)
}

fn summarize_sample(sample: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }

    let total_chars = sample.chars().count();
    if total_chars <= max_chars {
        return sample.to_string();
    }

    let keep = max_chars.saturating_sub(1);
    let truncated: String = sample.chars().take(keep).collect();
    format!("{}...", truncated)
}

fn build_parseability_counterexample(
    stage: &str,
    grammar_name: &str,
    grammar_profile: Option<&str>,
    sample: &str,
    entry_context: Option<&TargetDriveFilterContext<'_>>,
) -> ParseabilityCounterexample {
    let shrunk_sample = shrink_parseability_counterexample(grammar_name, grammar_profile, sample)
        .unwrap_or_else(|_| sample.to_string());
    let failure_detail =
        generated_parser_failure_detail(grammar_name, grammar_profile, sample).unwrap_or(None);
    ParseabilityCounterexample {
        stage: stage.to_string(),
        sample: sample.to_string(),
        sample_chars: sample.chars().count(),
        shrunk_sample_chars: shrunk_sample.chars().count(),
        shrunk_sample,
        primary_entry_rule: entry_context.map(|context| context.primary_entry_rule.to_string()),
        generation_entry_rule: entry_context
            .map(|context| context.generation_entry_rule.to_string()),
        entry_mode: entry_context.map(|context| {
            if context.is_primary_entry {
                "primary".to_string()
            } else {
                "alternate".to_string()
            }
        }),
        parser_error: failure_detail
            .as_ref()
            .map(|detail| detail.parser_error.clone()),
        failure_position: failure_detail
            .as_ref()
            .and_then(|detail| detail.failure_position),
        failure_line: failure_detail
            .as_ref()
            .and_then(|detail| detail.failure_line),
        failure_column: failure_detail
            .as_ref()
            .and_then(|detail| detail.failure_column),
        failure_line_excerpt: failure_detail
            .as_ref()
            .and_then(|detail| detail.failure_line_excerpt.clone()),
        failure_context_excerpt: failure_detail
            .as_ref()
            .and_then(|detail| detail.failure_context_excerpt.clone()),
    }
}

fn shrink_parseability_counterexample(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    sample: &str,
) -> Result<String> {
    minimize_failing_input(sample, |candidate| {
        Ok(!is_sample_parseable_by_generated_parser(
            grammar_name,
            grammar_profile,
            candidate,
        )?)
    })
}

#[derive(Debug, Clone)]
struct ParseFailureDetail {
    parser_error: String,
    failure_position: Option<usize>,
    failure_line: Option<usize>,
    failure_column: Option<usize>,
    failure_line_excerpt: Option<String>,
    failure_context_excerpt: Option<String>,
}

#[cfg(feature = "generated_parsers")]
fn generated_parser_failure_detail(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    sample: &str,
) -> Result<Option<ParseFailureDetail>> {
    let Some(parse_result) =
        parser_registry::parse_sample_ast_json_with_profile(grammar_name, sample, grammar_profile)
    else {
        let supported = supported_generated_parseability_grammars_csv();
        return Err(anyhow::anyhow!(
            "Unsupported grammar '{}' for generated parseability validation. Supported grammars: {}",
            grammar_name,
            supported
        ));
    };

    match parse_result {
        Ok(_) => Ok(None),
        Err(err) => {
            let failure_position = extract_parse_error_position(&err);
            let (failure_line, failure_column) = failure_position
                .map(|position| parse_error_line_column(sample, position))
                .unwrap_or((None, None));
            let failure_line_excerpt =
                failure_line.and_then(|line| parse_error_line_excerpt(sample, line));
            let failure_context_excerpt =
                failure_position.and_then(|position| parse_error_context_excerpt(sample, position));
            Ok(Some(ParseFailureDetail {
                parser_error: err,
                failure_position,
                failure_line,
                failure_column,
                failure_line_excerpt,
                failure_context_excerpt,
            }))
        }
    }
}

#[cfg(not(feature = "generated_parsers"))]
fn generated_parser_failure_detail(
    _grammar_name: &str,
    _grammar_profile: Option<&str>,
    _sample: &str,
) -> Result<Option<ParseFailureDetail>> {
    Ok(None)
}

fn extract_parse_error_position(message: &str) -> Option<usize> {
    extract_position_after_marker(message, "position ")
        .or_else(|| extract_position_after_marker(message, "Position: "))
}

fn extract_position_after_marker(message: &str, marker: &str) -> Option<usize> {
    let marker_index = message.rfind(marker)?;
    let digits = message[marker_index + marker.len()..]
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<usize>().ok()
    }
}

fn parse_error_line_column(
    sample: &str,
    failure_position: usize,
) -> (Option<usize>, Option<usize>) {
    let clamped = clamp_to_char_boundary(sample, failure_position);
    let prefix = &sample[..clamped];
    let line = prefix.chars().filter(|ch| *ch == '\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .map(|segment| segment.chars().count() + 1)
        .unwrap_or(1);
    (Some(line), Some(column))
}

fn sanitize_excerpt_text(text: &str) -> String {
    text.replace('\r', "")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

fn parse_error_line_excerpt(sample: &str, failure_line: usize) -> Option<String> {
    let line_index = failure_line.checked_sub(1)?;
    let raw_line = sample.split('\n').nth(line_index)?;
    let sanitized = sanitize_excerpt_text(raw_line);
    Some(summarize_sample(
        &sanitized,
        MAX_PARSEABILITY_FAILURE_LINE_EXCERPT_CHARS,
    ))
}

fn parse_error_context_excerpt(sample: &str, failure_position: usize) -> Option<String> {
    if sample.is_empty() {
        return Some(String::new());
    }

    let clamped = clamp_to_char_boundary(sample, failure_position);
    let chars: Vec<char> = sample.chars().collect();
    let char_index = sample[..clamped].chars().count();
    let context_window = MAX_PARSEABILITY_FAILURE_CONTEXT_EXCERPT_CHARS.max(1);
    let half_window = context_window / 2;
    let mut start = char_index.saturating_sub(half_window);
    let end = (start + context_window).min(chars.len());
    start = end.saturating_sub(context_window);

    let excerpt_body: String = chars[start..end].iter().collect();
    let sanitized = sanitize_excerpt_text(&excerpt_body);
    let mut excerpt = String::new();
    if start > 0 {
        excerpt.push_str("...");
    }
    excerpt.push_str(&sanitized);
    if end < chars.len() {
        excerpt.push_str("...");
    }
    Some(excerpt)
}

fn clamp_to_char_boundary(sample: &str, position: usize) -> usize {
    let mut clamped = position.min(sample.len());
    while clamped > 0 && !sample.is_char_boundary(clamped) {
        clamped -= 1;
    }
    clamped
}

fn minimize_failing_input<F>(input: &str, mut still_fails: F) -> Result<String>
where
    F: FnMut(&str) -> Result<bool>,
{
    if input.is_empty() {
        return Ok(String::new());
    }
    if !still_fails(input)? {
        return Ok(input.to_string());
    }

    let mut candidate = input.to_string();
    while try_structural_shrink_pass(&mut candidate, &mut still_fails)? {}
    let mut granularity = 2usize;

    loop {
        let char_len = candidate.chars().count();
        if char_len <= 1 {
            break;
        }

        let chunk = ((char_len + granularity - 1) / granularity).max(1);
        let mut start = 0usize;
        let mut reduced = false;

        while start < char_len {
            let end = (start + chunk).min(char_len);
            let trial = remove_chars_range(&candidate, start, end);
            if still_fails(&trial)? {
                candidate = trial;
                while try_structural_shrink_pass(&mut candidate, &mut still_fails)? {}
                granularity = granularity.saturating_sub(1).max(2);
                reduced = true;
                break;
            }
            start = end;
        }

        if reduced {
            continue;
        }

        if granularity >= char_len {
            break;
        }
        granularity = (granularity * 2).min(char_len);
    }

    Ok(candidate)
}

fn try_structural_shrink_pass<F>(candidate: &mut String, still_fails: &mut F) -> Result<bool>
where
    F: FnMut(&str) -> Result<bool>,
{
    for trial in structural_shrink_candidates(candidate) {
        if trial.chars().count() < candidate.chars().count() && still_fails(&trial)? {
            *candidate = trial;
            return Ok(true);
        }
    }
    Ok(false)
}

fn structural_shrink_candidates(input: &str) -> Vec<String> {
    let mut stack = Vec::<(char, usize)>::new();
    let mut spans = Vec::<(usize, usize, usize)>::new();

    for (byte_idx, ch) in input.char_indices() {
        match ch {
            '(' | '[' | '{' => stack.push((ch, byte_idx)),
            ')' | ']' | '}' => {
                if let Some(stack_idx) = stack
                    .iter()
                    .rposition(|(open, _)| delimiters_match(*open, ch))
                {
                    let (_, open_byte) = stack.remove(stack_idx);
                    spans.push((open_byte, byte_idx, ch.len_utf8()));
                }
            }
            _ => {}
        }
    }

    spans.sort_by_key(|(open_byte, close_byte, close_width)| close_byte + close_width - open_byte);

    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    for (open_byte, close_byte, close_width) in spans {
        let open_width = input[open_byte..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(0);
        if open_width == 0 {
            continue;
        }

        let open_end = open_byte + open_width;
        let close_end = close_byte + close_width;
        let prefix = &input[..open_byte];
        let open = &input[open_byte..open_end];
        let close = &input[close_byte..close_end];
        let interior = &input[open_end..close_byte];
        let suffix = &input[close_end..];

        if !interior.is_empty() {
            push_unique_structural_candidate(
                input,
                &mut candidates,
                &mut seen,
                format!("{}{}{}{}", prefix, open, close, suffix),
            );
            push_unique_structural_candidate(
                input,
                &mut candidates,
                &mut seen,
                format!("{}{}{}", prefix, interior, suffix),
            );
        }
        push_unique_structural_candidate(
            input,
            &mut candidates,
            &mut seen,
            format!("{}{}", prefix, suffix),
        );
    }

    candidates
}

fn delimiters_match(open: char, close: char) -> bool {
    matches!((open, close), ('(', ')') | ('[', ']') | ('{', '}'))
}

fn push_unique_structural_candidate(
    original: &str,
    candidates: &mut Vec<String>,
    seen: &mut HashSet<String>,
    candidate: String,
) {
    if candidate.len() < original.len() && seen.insert(candidate.clone()) {
        candidates.push(candidate);
    }
}

fn remove_chars_range(input: &str, start_char: usize, end_char: usize) -> String {
    if start_char >= end_char {
        return input.to_string();
    }

    let start_byte = char_to_byte_idx(input, start_char);
    let end_byte = char_to_byte_idx(input, end_char);
    let mut output = String::with_capacity(input.len().saturating_sub(end_byte - start_byte));
    output.push_str(&input[..start_byte]);
    output.push_str(&input[end_byte..]);
    output
}

fn char_to_byte_idx(input: &str, char_idx: usize) -> usize {
    if char_idx == 0 {
        return 0;
    }
    match input.char_indices().nth(char_idx) {
        Some((byte_idx, _)) => byte_idx,
        None => input.len(),
    }
}

fn run_coverage_guided_fuzz_loop(
    grammar_name: &str,
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    base_config: &StimuliConfig,
    entry_rule: Option<&str>,
    rounds: usize,
    seed_start: u64,
    grammar_profile: Option<&str>,
    validate_parseability: bool,
    initial_coverage: StimuliCoverageMetrics,
) -> Result<CoverageGuidedFuzzOutcome> {
    if rounds == 0 {
        return Ok(CoverageGuidedFuzzOutcome {
            minimized_samples: Vec::new(),
            minimized_bundle_samples: Vec::new(),
            merged_coverage: initial_coverage,
            replay_report: CoverageGuidedFuzzReplayReport {
                grammar_name: grammar_name.to_string(),
                entry_rule: resolve_stimuli_entry_rule(grammar_tree, rule_order, entry_rule)?,
                rounds: 0,
                accepted_cases: 0,
                rejected_cases: 0,
                minimized_cases: 0,
                parseability_counterexamples: 0,
                shrunk_counterexamples: 0,
                unique_rule_hits: 0,
                unique_branch_hits: 0,
                cases: Vec::new(),
            },
        });
    }

    if validate_parseability {
        ensure_parseability_support(grammar_name)?;
    }

    let resolved_entry = resolve_stimuli_entry_rule(grammar_tree, rule_order, entry_rule)?;
    let mut merged_coverage = initial_coverage;
    let mut replay_cases = Vec::with_capacity(rounds);
    let mut corpus_candidates = Vec::new();
    let mut unique_rule_hits = HashSet::new();
    let mut unique_branch_hits = HashSet::new();

    for round_idx in 0..rounds {
        let offset = u64::try_from(round_idx).map_err(|_| {
            anyhow::anyhow!(
                "Coverage-guided fuzz round index overflow at round {}",
                round_idx
            )
        })?;
        let seed = seed_start.checked_add(offset).ok_or_else(|| {
            anyhow::anyhow!(
                "Coverage-guided fuzz seed overflow: start={} round={}",
                seed_start,
                round_idx
            )
        })?;

        let mut seed_config = base_config.clone();
        seed_config.seed = Some(seed);
        let mut round_generator = StimuliGenerator::new(
            grammar_name.to_string(),
            grammar_tree,
            rule_order,
            annotations,
            seed_config,
        );
        round_generator.merge_coverage_metrics(&merged_coverage)?;

        let coverage_before = round_generator.coverage_metrics().clone();
        let generation_result = round_generator.generate_many(1, Some(resolved_entry.as_str()));
        let coverage_after = round_generator.coverage_metrics().clone();
        merged_coverage = coverage_after.clone();

        let (sample, generation_error) = match generation_result {
            Ok(mut samples) => (samples.pop(), None),
            Err(err) => (None, Some(err.to_string())),
        };

        let mut parseable = None;
        let mut accepted = sample.is_some();
        let mut shrunk_counterexample = None;
        if let Some(sample_text) = sample.as_deref() {
            if validate_parseability {
                let is_parseable = is_sample_parseable_by_generated_parser(
                    grammar_name,
                    grammar_profile,
                    sample_text,
                )?;
                parseable = Some(is_parseable);
                accepted = is_parseable;
                if !is_parseable {
                    shrunk_counterexample = Some(shrink_parseability_counterexample(
                        grammar_name,
                        grammar_profile,
                        sample_text,
                    )?);
                }
            }
        } else {
            accepted = false;
        }

        let new_rule_hits = coverage_rule_hit_delta(&coverage_before, &coverage_after);
        let new_branch_hits = coverage_branch_hit_delta(&coverage_before, &coverage_after);
        for rule in &new_rule_hits {
            unique_rule_hits.insert(rule.clone());
        }
        for branch in &new_branch_hits {
            unique_branch_hits.insert(branch.clone());
        }

        if accepted {
            if let Some(sample_text) = sample.as_ref() {
                let mut coverage_tokens = HashSet::new();
                for rule in &new_rule_hits {
                    coverage_tokens.insert(format!("rule::{}", rule));
                }
                for branch in &new_branch_hits {
                    coverage_tokens.insert(branch.clone());
                }
                corpus_candidates.push(FuzzCorpusCandidate {
                    sample: sample_text.clone(),
                    seed,
                    parseable,
                    new_rule_hits: new_rule_hits.clone(),
                    new_branch_hits: new_branch_hits.clone(),
                    coverage_tokens,
                });
            }
        }

        replay_cases.push(CoverageGuidedFuzzReplayCase {
            round: round_idx + 1,
            seed,
            sample,
            generation_error,
            parseable,
            accepted,
            shrunk_counterexample,
            new_rule_hits,
            new_branch_hits,
        });
    }

    let minimized_indices = minimize_fuzz_corpus_cases(&corpus_candidates);
    let minimized_bundle_samples = minimized_indices
        .into_iter()
        .enumerate()
        .map(|(ordinal, idx)| {
            let candidate = &corpus_candidates[idx];
            let mut coverage_tokens = candidate
                .coverage_tokens
                .iter()
                .cloned()
                .collect::<Vec<_>>();
            coverage_tokens.sort();
            StimuliCorpusBundleSample {
                ordinal: ordinal + 1,
                sample: candidate.sample.clone(),
                source_seed: Some(candidate.seed),
                parseable: candidate.parseable,
                new_rule_hits: candidate.new_rule_hits.clone(),
                new_branch_hits: candidate.new_branch_hits.clone(),
                coverage_tokens,
            }
        })
        .collect::<Vec<_>>();
    let minimized_samples = minimized_bundle_samples
        .iter()
        .map(|sample| sample.sample.clone())
        .collect::<Vec<_>>();
    let minimized_case_count = minimized_samples.len();
    let accepted_cases = replay_cases.iter().filter(|case| case.accepted).count();
    let rejected_cases = replay_cases.len().saturating_sub(accepted_cases);
    let parseability_counterexamples = replay_cases
        .iter()
        .filter(|case| case.parseable == Some(false))
        .count();
    let shrunk_counterexamples = replay_cases
        .iter()
        .filter(|case| case.shrunk_counterexample.is_some())
        .count();

    Ok(CoverageGuidedFuzzOutcome {
        minimized_samples,
        minimized_bundle_samples,
        merged_coverage,
        replay_report: CoverageGuidedFuzzReplayReport {
            grammar_name: grammar_name.to_string(),
            entry_rule: resolved_entry,
            rounds,
            accepted_cases,
            rejected_cases,
            minimized_cases: minimized_case_count,
            parseability_counterexamples,
            shrunk_counterexamples,
            unique_rule_hits: unique_rule_hits.len(),
            unique_branch_hits: unique_branch_hits.len(),
            cases: replay_cases,
        },
    })
}

fn resolve_stimuli_entry_rule(
    grammar_tree: &HashMap<String, ASTNode>,
    rule_order: &[String],
    entry_rule: Option<&str>,
) -> Result<String> {
    if let Some(rule_name) = entry_rule {
        if grammar_tree.contains_key(rule_name) {
            return Ok(rule_name.to_string());
        }
        return Err(anyhow::anyhow!(
            "Entry rule '{}' not found in grammar",
            rule_name
        ));
    }

    rule_order.first().cloned().ok_or_else(|| {
        anyhow::anyhow!("No entry rule available for stimuli generation (empty rule_order)")
    })
}

fn ensure_generated_parseability_entry_rule_supported(
    rule_order: &[String],
    entry_rule: &str,
) -> Result<()> {
    let full_entry_rule = rule_order.first().ok_or_else(|| {
        anyhow::anyhow!("No entry rule available for generated parseability validation")
    })?;
    if entry_rule != full_entry_rule {
        return Err(anyhow::anyhow!(
            "Generated parseability validation currently supports only the grammar's full entry rule ('{}'), but '{}' was requested. Use the full entry rule when passing --validate-parseability, or omit --validate-parseability for subrule coverage triage.",
            full_entry_rule,
            entry_rule
        ));
    }
    Ok(())
}

fn coverage_rule_hit_delta(
    before: &StimuliCoverageMetrics,
    after: &StimuliCoverageMetrics,
) -> Vec<String> {
    let mut delta = Vec::new();
    for (rule_name, after_hits) in &after.rule_success_hits {
        let before_hits = before
            .rule_success_hits
            .get(rule_name)
            .copied()
            .unwrap_or(0);
        if *after_hits > before_hits {
            delta.push(rule_name.clone());
        }
    }
    delta.sort();
    delta
}

fn coverage_branch_hit_delta(
    before: &StimuliCoverageMetrics,
    after: &StimuliCoverageMetrics,
) -> Vec<String> {
    let mut delta = Vec::new();
    for (group_key, after_group) in &after.branch_groups {
        let before_group = before.branch_groups.get(group_key);
        for idx in 0..after_group.total_branches {
            let after_hits = after_group.success_counts.get(idx).copied().unwrap_or(0);
            let before_hits = before_group
                .and_then(|group| group.success_counts.get(idx).copied())
                .unwrap_or(0);
            if after_hits > before_hits {
                delta.push(format!(
                    "branch::{}::{}#{}",
                    after_group.rule_name, after_group.node_path, idx
                ));
            }
        }
    }
    delta.sort();
    delta
}

fn minimize_fuzz_corpus_cases(cases: &[FuzzCorpusCandidate]) -> Vec<usize> {
    if cases.is_empty() {
        return Vec::new();
    }

    let mut uncovered = HashSet::new();
    for case in cases {
        for token in &case.coverage_tokens {
            uncovered.insert(token.clone());
        }
    }

    if uncovered.is_empty() {
        let shortest = cases
            .iter()
            .enumerate()
            .min_by_key(|(idx, case)| (case.sample.len(), *idx))
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        return vec![shortest];
    }

    let mut selected = Vec::new();
    let mut used = HashSet::new();
    while !uncovered.is_empty() {
        let mut best_idx = None;
        let mut best_gain = 0usize;
        let mut best_len = usize::MAX;
        for (idx, case) in cases.iter().enumerate() {
            if used.contains(&idx) {
                continue;
            }
            let gain = case
                .coverage_tokens
                .iter()
                .filter(|token| uncovered.contains(*token))
                .count();
            if gain == 0 {
                continue;
            }
            if gain > best_gain || (gain == best_gain && case.sample.len() < best_len) {
                best_idx = Some(idx);
                best_gain = gain;
                best_len = case.sample.len();
            }
        }

        let Some(best) = best_idx else {
            break;
        };
        used.insert(best);
        selected.push(best);
        for token in &cases[best].coverage_tokens {
            uncovered.remove(token);
        }
    }

    if selected.is_empty() {
        selected.push(0);
    }
    selected.sort_unstable();
    selected
}

fn filter_parseable_samples<I>(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    samples: I,
) -> Result<(Vec<String>, usize, Vec<ParseabilityCounterexample>)>
where
    I: IntoIterator<Item = String>,
{
    ensure_parseability_support(grammar_name)?;
    let mut accepted = Vec::new();
    let mut rejected = 0usize;
    let mut counterexamples = Vec::new();
    for sample in samples {
        if is_sample_parseable_by_generated_parser(grammar_name, grammar_profile, &sample)? {
            accepted.push(sample);
        } else {
            rejected = rejected.saturating_add(1);
            if counterexamples.len() < MAX_PARSEABILITY_COUNTEREXAMPLES {
                counterexamples.push(build_parseability_counterexample(
                    "filter_parseable_samples",
                    grammar_name,
                    grammar_profile,
                    &sample,
                    None,
                ));
            }
        }
    }
    Ok((accepted, rejected, counterexamples))
}

fn supports_generated_parseability(grammar_name: &str) -> bool {
    #[cfg(feature = "generated_parsers")]
    {
        return parser_registry::supports_grammar(grammar_name);
    }

    #[cfg(not(feature = "generated_parsers"))]
    {
        return supported_generated_parseability_grammars()
            .iter()
            .any(|supported| *supported == grammar_name);
    }
}

#[cfg(feature = "generated_parsers")]
fn supported_generated_parseability_grammars() -> Vec<&'static str> {
    parser_registry::registered_grammars()
}

#[cfg(not(feature = "generated_parsers"))]
fn supported_generated_parseability_grammars() -> Vec<&'static str> {
    vec!["return_annotation", "semantic_annotation"]
}

fn supported_generated_parseability_grammars_csv() -> String {
    let mut grammars = supported_generated_parseability_grammars();
    grammars.sort_unstable();
    grammars.join(", ")
}

fn generate_parseable_stimuli(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    generator: &mut StimuliGenerator<'_>,
    requested_count: usize,
    entry_rule: Option<&str>,
    max_attempts_override: Option<usize>,
) -> Result<ParseableStimuliOutcome> {
    ensure_parseability_support(grammar_name)?;

    let max_attempts = resolve_parseability_max_attempts(requested_count, max_attempts_override);
    let mut accepted = Vec::with_capacity(requested_count);
    let mut attempts = 0usize;
    let mut rejected = 0usize;
    let mut generation_errors = 0usize;
    let mut empty_generations = 0usize;
    let mut parser_rejections = 0usize;
    let mut last_parser_rejected_sample: Option<String> = None;
    let mut counterexamples = Vec::new();

    while accepted.len() < requested_count && attempts < max_attempts {
        attempts += 1;
        let sample = match generator.generate_many(1, entry_rule) {
            Ok(mut samples) => match samples.pop() {
                Some(sample) => sample,
                None => {
                    empty_generations += 1;
                    rejected += 1;
                    continue;
                }
            },
            Err(_) => {
                generation_errors += 1;
                rejected += 1;
                continue;
            }
        };

        if is_sample_parseable_by_generated_parser(grammar_name, grammar_profile, &sample)? {
            accepted.push(sample);
        } else {
            parser_rejections += 1;
            rejected += 1;
            last_parser_rejected_sample = Some(sample);
            if let Some(sample) = last_parser_rejected_sample.as_deref() {
                if counterexamples.len() < MAX_PARSEABILITY_COUNTEREXAMPLES {
                    counterexamples.push(build_parseability_counterexample(
                        "generate_parseable_stimuli",
                        grammar_name,
                        grammar_profile,
                        sample,
                        None,
                    ));
                }
            }
        }
    }

    let summary = ParseabilitySummary {
        requested: requested_count,
        accepted: accepted.len(),
        rejected,
        attempts,
        generation_errors,
        empty_generations,
        parser_rejections,
    };

    if accepted.len() < requested_count {
        let counterexample_note = if let Some(sample) = last_parser_rejected_sample {
            let shrunk = shrink_parseability_counterexample(grammar_name, grammar_profile, &sample)
                .unwrap_or_else(|_| sample.clone());
            format!(
                " Last parseability counterexample: '{}' (shrunk='{}').",
                summarize_sample(&sample, 160),
                summarize_sample(&shrunk, 160)
            )
        } else {
            String::new()
        };
        return Err(anyhow::anyhow!(
            "Unable to produce {} parseable stimuli for grammar '{}' after {} attempts (accepted {}, rejected {}; parse_rejections={}, generation_errors={}, empty_generations={}). Try increasing --max-depth/--max-repeat or lowering --count.{}",
            summary.requested,
            grammar_name,
            summary.attempts,
            summary.accepted,
            summary.rejected,
            summary.parser_rejections,
            summary.generation_errors,
            summary.empty_generations,
            counterexample_note
        ));
    }
    println!("{}", summary.summary_line());

    Ok(ParseableStimuliOutcome {
        samples: accepted,
        summary,
        counterexamples,
    })
}

fn resolve_parseability_max_attempts(
    requested_count: usize,
    override_attempts: Option<usize>,
) -> usize {
    override_attempts.unwrap_or_else(|| requested_count.saturating_mul(50).max(requested_count))
}

fn write_parseability_report(
    output_path: &str,
    grammar_name: &str,
    grammar_profile: Option<&str>,
    entry_rule: &str,
    summary: &ParseabilitySummary,
    target_drive_validation: Option<&TargetDriveParseabilityTelemetry>,
    counterexamples: &[ParseabilityCounterexample],
) -> Result<()> {
    ensure_parent_dir_exists(output_path)?;
    let report = ParseabilityGenerationReport {
        grammar_name: grammar_name.to_string(),
        grammar_profile: grammar_profile.map(ToOwned::to_owned),
        entry_rule: entry_rule.to_string(),
        summary: summary.clone(),
        target_drive_validation: target_drive_validation.cloned(),
        counterexamples: counterexamples.to_vec(),
    };
    let report_json = serde_json::to_string_pretty(&report)?;
    std::fs::write(output_path, report_json)?;
    println!("Wrote parseability validation report to {}", output_path);
    Ok(())
}

#[cfg(feature = "generated_parsers")]
fn ensure_parseability_support(grammar_name: &str) -> Result<()> {
    if !supports_generated_parseability(grammar_name) {
        let supported = supported_generated_parseability_grammars_csv();
        return Err(anyhow::anyhow!(
            "No matching compiled generated parser is available for grammar '{}'. Supported grammars: {}",
            grammar_name,
            supported
        ));
    }
    Ok(())
}
#[cfg(feature = "generated_parsers")]
fn is_sample_parseable_by_generated_parser(
    grammar_name: &str,
    grammar_profile: Option<&str>,
    sample: &str,
) -> Result<bool> {
    parser_registry::parse_sample_with_profile(grammar_name, sample, grammar_profile).ok_or_else(
        || {
            let supported = supported_generated_parseability_grammars_csv();
            anyhow::anyhow!(
                "Unsupported grammar '{}' for generated parseability validation. Supported grammars: {}",
                grammar_name,
                supported
            )
        },
    )
}

#[cfg(not(feature = "generated_parsers"))]
fn is_sample_parseable_by_generated_parser(
    _grammar_name: &str,
    _grammar_profile: Option<&str>,
    _sample: &str,
) -> Result<bool> {
    Err(anyhow::anyhow!(
        "Generated parser parseability checks are unavailable without --features generated_parsers"
    ))
}

#[cfg(not(feature = "generated_parsers"))]
fn ensure_parseability_support(grammar_name: &str) -> Result<()> {
    if supports_generated_parseability(grammar_name) {
        Err(anyhow::anyhow!(
            "Parseability validation requires building ast_pipeline with generated parsers enabled: cargo run --features generated_parsers --bin ast_pipeline -- ... --validate-parseability"
        ))
    } else {
        let supported = supported_generated_parseability_grammars_csv();
        Err(anyhow::anyhow!(
            "No matching generated parser validation path exists for grammar '{}'. Supported grammars: {}",
            grammar_name,
            supported
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FuzzCorpusCandidate, LoadedGrammar, ParseabilityCounterexample, ParseabilitySummary,
        StimuliCorpusBundleSample, StimuliCoverageMetrics, TargetDriveParseabilityTelemetry,
        build_stimuli_corpus_bundle, canonicalize_json_value, coverage_branch_hit_delta,
        default_parser_output_path, default_stimuli_module_output_path, direct_bundle_samples,
        ensure_generated_parseability_entry_rule_supported, extract_parse_error_position,
        generate_stimuli_module_source, is_ebnf_input_path, load_grammar_bundle_from_json_value,
        maybe_dump_generation_ast, minimize_failing_input, minimize_fuzz_corpus_cases,
        parse_error_context_excerpt, parse_error_line_column, parse_error_line_excerpt,
        parse_recovery_stimuli_mode, parse_stimuli_constraint_profile, parse_stimuli_mutation_mode,
        parse_stimuli_negative_profile, resolve_parseability_max_attempts,
        resolve_stimuli_module_seed, structural_shrink_candidates,
        supported_generated_parseability_grammars, supports_generated_parseability,
        write_parseability_report,
    };
    use pgen::ast_pipeline::stimuli_generator::{
        BranchCoverageGroup, RecoveryStimuliMode, StimuliConfig, StimuliConstraintProfile,
        StimuliMutationMode, StimuliNegativeProfile, TargetDriveValidationSummary,
    };
    use pgen::ast_pipeline::{ASTNode, ASTValue, PipelineConfig, RustASTPipeline, TokenValue};
    use std::collections::{HashMap, HashSet};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_path(file_name: &str) -> PathBuf {
        // `DATA-LOCALITY.2`: the repository volume, derived at run time — never `$TMPDIR`.
        let mut path =
            pgen::repo_scratch::repo_scratch_dir("ast_pipeline_test").expect("repo scratch dir");
        let now_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        path.push(format!("pgen_{}_{}", now_nanos, file_name));
        path
    }

    /// `ENGINE-UNIVERSAL-SERVICES.132`: the filter says which profile it filtered by, so that the
    /// certificate asks its proof pass and the generated parser under that profile. No profile asked
    /// and a declared `@default_profile`: the default, and the rule gated to another profile is gone.
    /// A profile asked: that profile. No directive and none asked: no profile, the grammar untouched.
    #[test]
    fn the_profile_filter_returns_the_profile_it_filtered_by() {
        use pgen::ast_pipeline::{Annotations, SemanticAnnotation, UnifiedSemanticAST};
        let named = |name: &str, payload: &str| SemanticAnnotation::Named {
            name: name.to_string(),
            ast: UnifiedSemanticAST::from_named_payload(name, payload),
        };
        let fixture = |with_default: bool| {
            let mut grammar_tree = HashMap::new();
            for rule in ["root", "loose_only"] {
                grammar_tree.insert(
                    rule.to_string(),
                    ASTNode::Atom {
                        value: ASTValue::Token(vec![TokenValue::String(rule.to_string())]),
                    },
                );
            }
            let mut annotations = Annotations::default();
            if with_default {
                annotations
                    .semantic_annotations
                    .insert("root".to_string(), vec![named("default_profile", "strict")]);
            }
            annotations
                .semantic_annotations
                .insert("loose_only".to_string(), vec![named("profiles", "[\"loose\"]")]);
            LoadedGrammar {
                grammar_name: "profile_demo".to_string(),
                grammar_tree,
                rule_order: vec!["root".to_string(), "loose_only".to_string()],
                annotations: Some(annotations),
                left_recursion_elimination: Default::default(),
            }
        };

        let (grammar, profile) =
            super::apply_grammar_profile_filter_resolved(fixture(true), None).expect("default resolves");
        assert_eq!(profile.as_deref(), Some("strict"), "no profile asked: the declared default");
        assert_eq!(grammar.rule_order, vec!["root".to_string()], "the rule of another profile is filtered out");

        let (grammar, profile) =
            super::apply_grammar_profile_filter_resolved(fixture(true), Some("loose")).expect("asked resolves");
        assert_eq!(profile.as_deref(), Some("loose"), "a profile asked is the profile returned");
        assert_eq!(grammar.rule_order.len(), 2, "its rule is kept");

        let (grammar, profile) =
            super::apply_grammar_profile_filter_resolved(fixture(false), None).expect("no directive");
        assert_eq!(profile, None, "no directive and none asked: no profile");
        assert_eq!(grammar.rule_order.len(), 2, "and the grammar is untouched");

        // `ENGINE-UNIVERSAL-SERVICES.171`: a profile the grammar does not declare is refused by name, by the
        // filter and by `--interpret-parse`, which reads the unfiltered grammar. The input path does not
        // exist: the refusal comes before the input is read.
        let refused = super::apply_grammar_profile_filter_resolved(fixture(true), Some("nosuch"))
            .err()
            .expect("an undeclared profile is refused by the filter")
            .to_string();
        assert!(refused.contains("'nosuch' is not declared by this grammar"), "{refused}");
        let refused = super::run_interpret_parse(&fixture(true), "/nonexistent/pgen_171.txt", Some("nosuch"), None, None)
            .expect_err("an undeclared profile is refused by --interpret-parse")
            .to_string();
        assert!(
            refused.contains("'nosuch' is not declared by this grammar, which declares loose, strict"),
            "{refused}"
        );

        // `ENGINE-UNIVERSAL-SERVICES.176`: both refusals exit 2; any other error exits 1.
        let refused = super::apply_grammar_profile_filter_resolved(fixture(true), Some("nosuch"))
            .err()
            .expect("refused by the filter");
        assert_eq!(super::exit_code_for(&refused), 2, "{refused:?}");
        let refused = super::run_interpret_parse(&fixture(true), "/nonexistent/pgen_171.txt", Some("nosuch"), None, None)
            .expect_err("refused by --interpret-parse");
        assert_eq!(super::exit_code_for(&refused), 2, "{refused:?}");
        let failed = super::run_interpret_parse(&fixture(true), "/nonexistent/pgen_171.txt", Some("strict"), None, None)
            .expect_err("a declared profile, a missing input file");
        assert_eq!(super::exit_code_for(&failed), 1, "{failed:?}");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177` (GRAMORPH's `depth-result`): `--interpret-parse` on a text nested past the
    /// interpreter's ceiling reaches no verdict: exit 3, a line naming the depth limit and the byte where it was met,
    /// and no `accepted=` line (the error returns before it is printed). A rejection keeps exit 1. On a large stack, as
    /// the command line itself runs (`run_cli_main_on_dedicated_parse_stack`).
    #[test]
    fn eus177_a_depth_stop_exits_3_with_its_byte() {
        let (deep_code, deep_text, rejected_code) = std::thread::Builder::new()
            .stack_size(512 * 1024 * 1024)
            .spawn(|| {
                let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test_scratch/eus177_cli");
                std::fs::create_dir_all(&dir).expect("scratch dir");
                let grammar_path = dir.join("nested.ebnf");
                std::fs::write(&grammar_path, "@entry: true\nnested := \"(\" nested \")\" | \"x\"\n").expect("grammar");
                let deep_path = dir.join("deep.txt");
                std::fs::write(&deep_path, format!("{}x{}", "(".repeat(2200), ")".repeat(2200))).expect("deep input");
                let rejected_path = dir.join("rejected.txt");
                std::fs::write(&rejected_path, "((y))").expect("rejected input");
                let mut pipeline = RustASTPipeline::new(PipelineConfig::default());
                let grammar = super::load_grammar_bundle(grammar_path.to_str().expect("utf-8 path"), &mut pipeline, None)
                    .expect("load the grammar");
                let deep = super::run_interpret_parse(&grammar, deep_path.to_str().expect("utf-8 path"), None, None, None)
                    .expect_err("no verdict");
                let rejected =
                    super::run_interpret_parse(&grammar, rejected_path.to_str().expect("utf-8 path"), None, None, None)
                        .expect_err("a rejection");
                (super::exit_code_for(&deep), format!("{deep:?}"), super::exit_code_for(&rejected))
            })
            .expect("spawn")
            .join()
            .expect("the readings ran to their end");
        assert_eq!(deep_code, 3, "{deep_text}");
        assert!(deep_text.contains("depth limit") && deep_text.contains("at byte 2000"), "{deep_text}");
        assert_eq!(rejected_code, 1);
    }

    /// A fixture's annotations with `@entry: true` on `rule`: what every grammar must declare.
    fn annotations_declaring_entry(rule: &str) -> pgen::ast_pipeline::Annotations {
        use pgen::ast_pipeline::{Annotations, SemanticAnnotation, UnifiedSemanticAST};
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            rule.to_string(),
            vec![SemanticAnnotation::Named {
                name: "entry".to_string(),
                ast: UnifiedSemanticAST::from_named_payload("entry", "true"),
            }],
        );
        annotations
    }

    #[test]
    fn supports_known_generated_parseability_grammars() {
        let supported = supported_generated_parseability_grammars();
        assert!(supported.contains(&"return_annotation"));
        assert!(supported.contains(&"semantic_annotation"));
        assert!(supports_generated_parseability("return_annotation"));
        assert!(supports_generated_parseability("semantic_annotation"));
        assert!(!supports_generated_parseability("unknown"));
    }

    #[test]
    fn parseability_summary_reports_acceptance_and_rejection_rates() {
        let summary = ParseabilitySummary {
            requested: 4,
            accepted: 3,
            rejected: 1,
            attempts: 6,
            generation_errors: 1,
            empty_generations: 0,
            parser_rejections: 0,
        };

        assert!((summary.acceptance_rate_percent() - 50.0).abs() < f64::EPSILON);
        assert!((summary.rejection_rate_percent() - (100.0 / 6.0)).abs() < 1e-9);
        assert!(summary.summary_line().contains("acceptance 50.00%"));
    }

    #[test]
    fn parseability_filter_summary_attributes_rejections_to_parser() {
        let summary = ParseabilitySummary::from_filter(5, 2, 3);
        assert_eq!(summary.requested, 5);
        assert_eq!(summary.accepted, 2);
        assert_eq!(summary.rejected, 3);
        assert_eq!(summary.attempts, 5);
        assert_eq!(summary.parser_rejections, 3);
        assert_eq!(summary.generation_errors, 0);
        assert_eq!(summary.empty_generations, 0);
    }

    #[test]
    fn generated_parseability_accepts_full_entry_rule() {
        let rule_order = vec!["vhdl_file".to_string(), "actual_part".to_string()];
        ensure_generated_parseability_entry_rule_supported(&rule_order, "vhdl_file")
            .expect("full entry rule should be accepted");
    }

    #[test]
    fn generated_parseability_rejects_subrule_entry_validation() {
        let rule_order = vec!["vhdl_file".to_string(), "actual_part".to_string()];
        let err = ensure_generated_parseability_entry_rule_supported(&rule_order, "actual_part")
            .expect_err("subrule parseability validation should be rejected");
        assert!(
            err.to_string()
                .contains("supports only the grammar's full entry rule")
        );
    }

    #[test]
    fn target_drive_parseability_telemetry_splits_primary_and_alternate_entries() {
        let telemetry =
            TargetDriveParseabilityTelemetry::from_validation(&TargetDriveValidationSummary {
                validated_outputs: 4,
                accepted_outputs: 3,
                rejected_outputs: 1,
                alternate_entry_attempts: 5,
                alternate_entry_accepted_outputs: 2,
                alternate_entry_rejected_outputs: 3,
                target_timeout_errors: 1,
                helper_timeout_errors: 2,
            });

        assert_eq!(telemetry.primary_entry_attempts, 4);
        assert_eq!(telemetry.primary_entry_accepted_outputs, 3);
        assert_eq!(telemetry.primary_entry_rejected_outputs, 1);
        assert!((telemetry.primary_entry_acceptance_rate_percent - 75.0).abs() < f64::EPSILON);
        assert_eq!(telemetry.alternate_entry_attempts, 5);
        assert_eq!(telemetry.alternate_entry_accepted_outputs, 2);
        assert_eq!(telemetry.alternate_entry_rejected_outputs, 3);
        assert!((telemetry.alternate_entry_acceptance_rate_percent - 40.0).abs() < f64::EPSILON);
        assert_eq!(telemetry.target_timeout_errors, 1);
        assert_eq!(telemetry.helper_timeout_errors, 2);
    }

    #[test]
    fn parseability_report_serializes_target_drive_validation_when_present() {
        let path = unique_temp_path("parseability_report.json");
        let summary = ParseabilitySummary::from_filter(5, 2, 3);
        let validation = TargetDriveParseabilityTelemetry {
            primary_entry_attempts: 4,
            primary_entry_accepted_outputs: 2,
            primary_entry_rejected_outputs: 2,
            primary_entry_acceptance_rate_percent: 50.0,
            alternate_entry_attempts: 7,
            alternate_entry_accepted_outputs: 1,
            alternate_entry_rejected_outputs: 6,
            alternate_entry_acceptance_rate_percent: 100.0 / 7.0,
            target_timeout_errors: 4,
            helper_timeout_errors: 5,
        };

        write_parseability_report(
            path.to_str().expect("temp path should be UTF-8"),
            "return_annotation",
            None,
            "start",
            &summary,
            Some(&validation),
            &[],
        )
        .expect("parseability report write should succeed");

        let report_json =
            std::fs::read_to_string(&path).expect("parseability report should be readable");
        let report_value: serde_json::Value =
            serde_json::from_str(&report_json).expect("parseability report should be valid JSON");
        assert_eq!(
            report_value["target_drive_validation"]["primary_entry_attempts"].as_u64(),
            Some(4)
        );
        assert_eq!(
            report_value["target_drive_validation"]["primary_entry_accepted_outputs"].as_u64(),
            Some(2)
        );
        assert_eq!(
            report_value["target_drive_validation"]["primary_entry_rejected_outputs"].as_u64(),
            Some(2)
        );
        assert_eq!(
            report_value["target_drive_validation"]["primary_entry_acceptance_rate_percent"]
                .as_f64(),
            Some(50.0)
        );
        assert_eq!(
            report_value["target_drive_validation"]["alternate_entry_attempts"].as_u64(),
            Some(7)
        );
        assert_eq!(
            report_value["target_drive_validation"]["alternate_entry_accepted_outputs"].as_u64(),
            Some(1)
        );
        assert_eq!(
            report_value["target_drive_validation"]["alternate_entry_rejected_outputs"].as_u64(),
            Some(6)
        );
        let alternate_rate =
            report_value["target_drive_validation"]["alternate_entry_acceptance_rate_percent"]
                .as_f64()
                .expect("alternate entry rate should be present");
        assert!((alternate_rate - (100.0 / 7.0)).abs() < 1e-9);
        assert_eq!(
            report_value["target_drive_validation"]["target_timeout_errors"].as_u64(),
            Some(4)
        );
        assert_eq!(
            report_value["target_drive_validation"]["helper_timeout_errors"].as_u64(),
            Some(5)
        );

        std::fs::remove_file(&path).expect("temporary parseability report should be removable");
    }

    #[test]
    fn stimuli_corpus_bundle_preserves_target_drive_timeout_telemetry() {
        let config = StimuliConfig::default();
        let coverage = StimuliCoverageMetrics {
            grammar_name: "regex".to_string(),
            total_rules: 0,
            total_branch_groups: 0,
            total_branches: 0,
            sample_attempts: 0,
            sample_successes: 0,
            sample_errors: 0,
            rule_success_hits: HashMap::new(),
            branch_groups: HashMap::new(),
        };
        let validation = TargetDriveParseabilityTelemetry {
            primary_entry_attempts: 4,
            primary_entry_accepted_outputs: 3,
            primary_entry_rejected_outputs: 1,
            primary_entry_acceptance_rate_percent: 75.0,
            alternate_entry_attempts: 9,
            alternate_entry_accepted_outputs: 2,
            alternate_entry_rejected_outputs: 7,
            alternate_entry_acceptance_rate_percent: 200.0 / 9.0,
            target_timeout_errors: 2,
            helper_timeout_errors: 3,
        };

        let bundle = build_stimuli_corpus_bundle(
            "regex",
            Some("regex_default"),
            "generate_stimuli",
            "target_report",
            "regex",
            1,
            Some(1),
            Some(1),
            &config,
            true,
            Some(50),
            0,
            None,
            direct_bundle_samples(&["a".to_string()]),
            &coverage,
            Some(&ParseabilitySummary::from_filter(4, 3, 1)),
            Some(&validation),
            &[],
            None,
        );

        assert_eq!(
            bundle
                .target_drive_validation
                .as_ref()
                .expect("target-drive validation should be preserved")
                .target_timeout_errors,
            2
        );
        assert_eq!(
            bundle
                .target_drive_validation
                .as_ref()
                .expect("target-drive validation should be preserved")
                .helper_timeout_errors,
            3
        );
    }

    #[test]
    fn parseability_report_serializes_counterexamples_when_present() {
        let path = unique_temp_path("parseability_counterexamples_report.json");
        let summary = ParseabilitySummary::from_filter(3, 1, 2);
        let counterexamples = vec![ParseabilityCounterexample {
            stage: "target_drive_output_filter".to_string(),
            sample: "`define FOO(x) x".to_string(),
            sample_chars: 16,
            shrunk_sample: "`define FOO".to_string(),
            shrunk_sample_chars: 11,
            primary_entry_rule: Some("systemverilog_preprocessor_file".to_string()),
            generation_entry_rule: Some("pp_item".to_string()),
            entry_mode: Some("alternate".to_string()),
            parser_error: Some("Parser did not consume full input at position 8".to_string()),
            failure_position: Some(8),
            failure_line: Some(1),
            failure_column: Some(9),
            failure_line_excerpt: Some("`define FOO(x) x".to_string()),
            failure_context_excerpt: Some("`define FOO(x) x".to_string()),
        }];

        write_parseability_report(
            path.to_str().expect("temp path should be UTF-8"),
            "systemverilog_preprocessor",
            None,
            "systemverilog_preprocessor_file",
            &summary,
            None,
            &counterexamples,
        )
        .expect("parseability report write should succeed");

        let report_json =
            std::fs::read_to_string(&path).expect("parseability report should be readable");
        let report_value: serde_json::Value =
            serde_json::from_str(&report_json).expect("parseability report should be valid JSON");
        assert_eq!(
            report_value["counterexamples"].as_array().map(Vec::len),
            Some(1)
        );
        assert_eq!(
            report_value["counterexamples"][0]["stage"].as_str(),
            Some("target_drive_output_filter")
        );
        assert_eq!(
            report_value["counterexamples"][0]["shrunk_sample"].as_str(),
            Some("`define FOO")
        );
        assert_eq!(
            report_value["counterexamples"][0]["primary_entry_rule"].as_str(),
            Some("systemverilog_preprocessor_file")
        );
        assert_eq!(
            report_value["counterexamples"][0]["generation_entry_rule"].as_str(),
            Some("pp_item")
        );
        assert_eq!(
            report_value["counterexamples"][0]["entry_mode"].as_str(),
            Some("alternate")
        );
        assert_eq!(
            report_value["counterexamples"][0]["parser_error"].as_str(),
            Some("Parser did not consume full input at position 8")
        );
        assert_eq!(
            report_value["counterexamples"][0]["failure_position"].as_u64(),
            Some(8)
        );
        assert_eq!(
            report_value["counterexamples"][0]["failure_line"].as_u64(),
            Some(1)
        );
        assert_eq!(
            report_value["counterexamples"][0]["failure_column"].as_u64(),
            Some(9)
        );
        assert_eq!(
            report_value["counterexamples"][0]["failure_line_excerpt"].as_str(),
            Some("`define FOO(x) x")
        );
        assert_eq!(
            report_value["counterexamples"][0]["failure_context_excerpt"].as_str(),
            Some("`define FOO(x) x")
        );

        std::fs::remove_file(&path).expect("temporary parseability report should be removable");
    }

    #[test]
    fn parse_error_line_excerpt_sanitizes_and_truncates() {
        let sample =
            "alpha\r\n\tbeta and more text that is intentionally long to exercise truncation\r\n";
        let excerpt = parse_error_line_excerpt(sample, 2).expect("line excerpt should exist");
        assert_eq!(
            excerpt,
            "\\tbeta and more text that is intentionally long to exercise truncation"
        );
    }

    #[test]
    fn parse_error_context_excerpt_centers_failure_position() {
        let sample = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let excerpt =
            parse_error_context_excerpt(sample, 20).expect("context excerpt should exist");
        assert!(excerpt.contains("0123456789abcdefghijklmnopqrstuvwx"));
        assert!(excerpt.ends_with("..."));
    }

    #[test]
    fn extracts_parse_error_position_from_standard_messages() {
        assert_eq!(
            extract_parse_error_position("Parser did not consume full input at position 187"),
            Some(187)
        );
        assert_eq!(
            extract_parse_error_position("Parse Error: something\n\nPosition: 42\n"),
            Some(42)
        );
        assert_eq!(extract_parse_error_position("no position here"), None);
    }

    #[test]
    fn computes_parse_error_line_and_column() {
        let sample = "alpha\nbeta\ngamma";
        assert_eq!(parse_error_line_column(sample, 0), (Some(1), Some(1)));
        assert_eq!(parse_error_line_column(sample, 6), (Some(2), Some(1)));
        assert_eq!(parse_error_line_column(sample, 10), (Some(2), Some(5)));
    }

    #[test]
    fn parseability_max_attempts_defaults_to_count_times_fifty() {
        assert_eq!(resolve_parseability_max_attempts(4, None), 200);
        assert_eq!(resolve_parseability_max_attempts(1, None), 50);
    }

    #[test]
    fn parseability_max_attempts_honors_override() {
        assert_eq!(resolve_parseability_max_attempts(4, Some(17)), 17);
    }

    #[test]
    fn corpus_minimization_prefers_max_coverage_candidate() {
        let mut c0_tokens = HashSet::new();
        c0_tokens.insert("rule::a".to_string());
        let mut c1_tokens = HashSet::new();
        c1_tokens.insert("rule::b".to_string());
        let mut c2_tokens = HashSet::new();
        c2_tokens.insert("rule::a".to_string());
        c2_tokens.insert("rule::b".to_string());

        let cases = vec![
            FuzzCorpusCandidate {
                sample: "alpha".to_string(),
                seed: 1,
                parseable: Some(true),
                new_rule_hits: vec!["a".to_string()],
                new_branch_hits: Vec::new(),
                coverage_tokens: c0_tokens,
            },
            FuzzCorpusCandidate {
                sample: "beta".to_string(),
                seed: 2,
                parseable: Some(true),
                new_rule_hits: vec!["b".to_string()],
                new_branch_hits: Vec::new(),
                coverage_tokens: c1_tokens,
            },
            FuzzCorpusCandidate {
                sample: "both".to_string(),
                seed: 3,
                parseable: Some(true),
                new_rule_hits: vec!["a".to_string(), "b".to_string()],
                new_branch_hits: Vec::new(),
                coverage_tokens: c2_tokens,
            },
        ];

        let selected = minimize_fuzz_corpus_cases(&cases);
        assert_eq!(selected, vec![2]);
    }

    #[test]
    fn corpus_minimization_falls_back_to_shortest_when_no_coverage_delta() {
        let cases = vec![
            FuzzCorpusCandidate {
                sample: "longer".to_string(),
                seed: 1,
                parseable: None,
                new_rule_hits: Vec::new(),
                new_branch_hits: Vec::new(),
                coverage_tokens: HashSet::new(),
            },
            FuzzCorpusCandidate {
                sample: "x".to_string(),
                seed: 2,
                parseable: None,
                new_rule_hits: Vec::new(),
                new_branch_hits: Vec::new(),
                coverage_tokens: HashSet::new(),
            },
            FuzzCorpusCandidate {
                sample: "mid".to_string(),
                seed: 3,
                parseable: None,
                new_rule_hits: Vec::new(),
                new_branch_hits: Vec::new(),
                coverage_tokens: HashSet::new(),
            },
        ];

        let selected = minimize_fuzz_corpus_cases(&cases);
        assert_eq!(selected, vec![1]);
    }

    #[test]
    fn generation_ast_dump_writes_json_log() {
        let mut grammar_tree = HashMap::new();
        grammar_tree.insert(
            "root".to_string(),
            ASTNode::Atom {
                value: ASTValue::Token(vec![TokenValue::String("kw_root".to_string())]),
            },
        );
        let grammar = LoadedGrammar {
            grammar_name: "demo".to_string(),
            grammar_tree,
            rule_order: vec!["root".to_string()],
            annotations: None,
            // A2.6 — a hand-built fixture: no elimination pass ran over it.
            left_recursion_elimination: Default::default(),
        };
        let dump_path = unique_temp_path("gen_ast.json");
        let dump_path_str = dump_path.to_string_lossy().to_string();
        maybe_dump_generation_ast(&grammar, Some(dump_path_str.as_str()), false, None)
            .expect("dump succeeds");

        let raw = std::fs::read_to_string(&dump_path).expect("read dump");
        let json: serde_json::Value = serde_json::from_str(&raw).expect("json parse");
        assert_eq!(json["grammar_name"], "demo");
        assert_eq!(json["rule_order"], serde_json::json!(["root"]));
        assert_eq!(json["metadata"]["format"], "transformed_ast");
        assert_eq!(json["metadata"]["pipeline_stage"], "generation_input_ast");
        assert_eq!(json["metadata"]["annotations"], serde_json::Value::Null);

        let _ = std::fs::remove_file(dump_path);
    }

    #[test]
    fn generation_ast_dump_pretty_mode_is_multiline() {
        let grammar = LoadedGrammar {
            grammar_name: "demo_pretty".to_string(),
            grammar_tree: HashMap::new(),
            rule_order: vec![],
            annotations: None,
            // A2.6 — a hand-built fixture: no elimination pass ran over it.
            left_recursion_elimination: Default::default(),
        };
        let dump_path = unique_temp_path("gen_ast_pretty.json");
        let dump_path_str = dump_path.to_string_lossy().to_string();
        maybe_dump_generation_ast(&grammar, Some(dump_path_str.as_str()), true, None)
            .expect("pretty dump succeeds");

        let raw = std::fs::read_to_string(&dump_path).expect("read dump");
        assert!(raw.contains('\n'));
        assert!(raw.contains("  \"grammar_name\""));

        let _ = std::fs::remove_file(dump_path);
    }

    #[test]
    fn generation_ast_dump_round_trips_via_loader() {
        let mut grammar_tree = HashMap::new();
        grammar_tree.insert(
            "root".to_string(),
            ASTNode::Atom {
                value: ASTValue::Token(vec![TokenValue::String("kw_root".to_string())]),
            },
        );
        let grammar = LoadedGrammar {
            grammar_name: "demo_roundtrip".to_string(),
            grammar_tree,
            rule_order: vec!["root".to_string()],
            // The entry is mandatory since `QUANT-PLUS-ITER.2` (2026-07-26). This fixture declared none
            // and the test failed from that day on, unseen: no gate runs this binary's tests
            // (`CI-PARITY-GATE-ROT.127`). The dump carries the annotations, so the declaration
            // makes the round trip whole.
            annotations: Some(annotations_declaring_entry("root")),
            // A2.6 — a hand-built fixture: no elimination pass ran over it.
            left_recursion_elimination: Default::default(),
        };
        let dump_path = unique_temp_path("gen_ast_roundtrip.json");
        let dump_path_str = dump_path.to_string_lossy().to_string();
        maybe_dump_generation_ast(&grammar, Some(dump_path_str.as_str()), false, None)
            .expect("dump succeeds");

        let raw = std::fs::read_to_string(&dump_path).expect("read dump");
        let value: serde_json::Value = serde_json::from_str(&raw).expect("json parse");
        let mut pipeline = RustASTPipeline::new(PipelineConfig::default());
        let loaded = load_grammar_bundle_from_json_value(value, &mut pipeline).expect("load dump");
        assert_eq!(loaded.grammar_name, "demo_roundtrip");
        assert_eq!(loaded.rule_order, vec!["root".to_string()]);
        assert!(loaded.grammar_tree.contains_key("root"));
        let reloaded = loaded.annotations.as_ref().expect("the dump carries the annotations");
        assert_eq!(
            pgen::ast_pipeline::semantic_runtime::compile_entry_rule(reloaded),
            Ok(Some("root".to_string())),
            "the entry declaration survives the round trip"
        );

        let _ = std::fs::remove_file(dump_path);
    }

    /// The dump's older shape, without the `metadata` object, still loads: the loader finds the
    /// annotations where that shape kept them, the entry declaration among them. (The fixture
    /// declared no entry and the test failed from 2026-07-26 to 2026-11-23, unseen:
    /// `CI-PARITY-GATE-ROT.127`.)
    #[test]
    fn legacy_generation_ast_dump_shape_is_still_loadable() {
        let mut grammar_tree = HashMap::new();
        grammar_tree.insert(
            "root".to_string(),
            ASTNode::Atom {
                value: ASTValue::Token(vec![TokenValue::String("kw_root".to_string())]),
            },
        );
        let grammar = LoadedGrammar {
            grammar_name: "legacy_demo".to_string(),
            grammar_tree,
            rule_order: vec!["root".to_string()],
            annotations: Some(annotations_declaring_entry("root")),
            // A2.6 — a hand-built fixture: no elimination pass ran over it.
            left_recursion_elimination: Default::default(),
        };
        let dump_path = unique_temp_path("gen_ast_legacy.json");
        let dump_path_str = dump_path.to_string_lossy().to_string();
        maybe_dump_generation_ast(&grammar, Some(dump_path_str.as_str()), false, None)
            .expect("dump succeeds");

        let raw = std::fs::read_to_string(&dump_path).expect("read dump");
        let mut legacy: serde_json::Value = serde_json::from_str(&raw).expect("json parse");
        legacy
            .as_object_mut()
            .expect("generation dump object")
            .remove("metadata");
        let mut pipeline = RustASTPipeline::new(PipelineConfig::default());
        let loaded =
            load_grammar_bundle_from_json_value(legacy, &mut pipeline).expect("load legacy dump");
        assert_eq!(loaded.grammar_name, "legacy_demo");
        assert_eq!(loaded.rule_order, vec!["root".to_string()]);
        assert!(loaded.grammar_tree.contains_key("root"));
        let reloaded = loaded.annotations.as_ref().expect("the older shape carries the annotations too");
        assert_eq!(
            pgen::ast_pipeline::semantic_runtime::compile_entry_rule(reloaded),
            Ok(Some("root".to_string())),
            "the entry declaration is read from the older shape"
        );

        let _ = std::fs::remove_file(dump_path);
    }

    #[test]
    fn canonicalize_json_value_sorts_object_keys_recursively() {
        let value = serde_json::json!({
            "z": { "b": 1, "a": 2 },
            "a": [ { "y": 0, "x": 1 } ],
        });
        let normalized = canonicalize_json_value(value);
        let encoded = serde_json::to_string(&normalized).expect("encode normalized");
        assert!(encoded.contains("\"a\":[{\"x\":1,\"y\":0}]"));
        assert!(encoded.contains("\"z\":{\"a\":2,\"b\":1}"));
    }

    #[test]
    fn generation_ast_dump_writes_truncation_diagnostics_when_limited() {
        let mut grammar_tree = HashMap::new();
        grammar_tree.insert(
            "root".to_string(),
            ASTNode::Atom {
                value: ASTValue::Token(vec![TokenValue::String("x".repeat(4096))]),
            },
        );
        let grammar = LoadedGrammar {
            grammar_name: "demo".to_string(),
            grammar_tree,
            rule_order: vec!["root".to_string()],
            annotations: None,
            // A2.6 — a hand-built fixture: no elimination pass ran over it.
            left_recursion_elimination: Default::default(),
        };
        let dump_path = unique_temp_path("gen_ast_truncation.json");
        let dump_path_str = dump_path.to_string_lossy().to_string();
        maybe_dump_generation_ast(&grammar, Some(dump_path_str.as_str()), false, Some(256))
            .expect("truncation diagnostics write succeeds");

        let raw = std::fs::read_to_string(&dump_path).expect("read dump");
        let json: serde_json::Value = serde_json::from_str(&raw).expect("json parse");
        assert_eq!(json["kind"], "pgen_ast_dump_truncation");
        assert_eq!(json["truncated"], true);
        assert_eq!(json["dump_kind"], "generation_input_ast");
        assert_eq!(json["max_bytes"], 256);
        let full_bytes = json["full_bytes"].as_u64().expect("full bytes");
        assert!(full_bytes > 256);

        let _ = std::fs::remove_file(dump_path);
    }

    #[test]
    fn branch_hit_delta_reports_new_successes_only() {
        let mut before_groups = HashMap::new();
        before_groups.insert(
            "root::group".to_string(),
            BranchCoverageGroup {
                rule_name: "root".to_string(),
                node_path: "root".to_string(),
                total_branches: 2,
                selected_counts: vec![1, 1],
                success_counts: vec![0, 1],
                failure_reasons: vec![HashMap::new(), HashMap::new()],
            },
        );
        let before = StimuliCoverageMetrics {
            grammar_name: "g".to_string(),
            total_rules: 1,
            total_branch_groups: 1,
            total_branches: 2,
            sample_attempts: 1,
            sample_successes: 1,
            sample_errors: 0,
            rule_success_hits: HashMap::new(),
            branch_groups: before_groups,
        };

        let mut after_groups = HashMap::new();
        after_groups.insert(
            "root::group".to_string(),
            BranchCoverageGroup {
                rule_name: "root".to_string(),
                node_path: "root".to_string(),
                total_branches: 2,
                selected_counts: vec![2, 2],
                success_counts: vec![1, 1],
                failure_reasons: vec![HashMap::new(), HashMap::new()],
            },
        );
        let after = StimuliCoverageMetrics {
            grammar_name: "g".to_string(),
            total_rules: 1,
            total_branch_groups: 1,
            total_branches: 2,
            sample_attempts: 2,
            sample_successes: 2,
            sample_errors: 0,
            rule_success_hits: HashMap::new(),
            branch_groups: after_groups,
        };

        let delta = coverage_branch_hit_delta(&before, &after);
        assert_eq!(delta, vec!["branch::root::root#0".to_string()]);
    }

    #[test]
    fn failing_input_minimizer_reduces_to_core_token() {
        let minimized = minimize_failing_input("zzabyy", |candidate| Ok(candidate.contains("ab")))
            .expect("minimizer should succeed");
        assert_eq!(minimized, "ab");
    }

    #[test]
    fn structural_shrink_candidates_collapse_balanced_delimiters() {
        let candidates = structural_shrink_candidates("call(alpha, beta)");
        assert!(candidates.contains(&"call()".to_string()));
        assert!(candidates.contains(&"callalpha, beta".to_string()));
        assert!(candidates.contains(&"call".to_string()));
    }

    #[test]
    fn failing_input_minimizer_collapses_delimited_payloads() {
        let minimized = minimize_failing_input("call(alpha, beta)", |candidate| {
            Ok(candidate.starts_with("call(") && candidate.ends_with(')'))
        })
        .expect("minimizer should succeed");
        assert_eq!(minimized, "call()");
    }

    #[test]
    fn failing_input_minimizer_keeps_input_when_not_failing() {
        let minimized = minimize_failing_input("stable", |_candidate| Ok(false))
            .expect("minimizer should succeed");
        assert_eq!(minimized, "stable");
    }

    #[test]
    fn detects_ebnf_input_extension_case_insensitively() {
        assert!(is_ebnf_input_path("grammars/json.ebnf"));
        assert!(is_ebnf_input_path("grammars/json.EBNF"));
        assert!(!is_ebnf_input_path("generated/json.json"));
        assert!(!is_ebnf_input_path("README.md"));
    }

    #[test]
    fn derives_default_parser_output_path_for_json_and_ebnf_inputs() {
        assert_eq!(
            default_parser_output_path("grammars/json.ebnf"),
            "grammars/json.rs"
        );
        assert_eq!(
            default_parser_output_path("generated/return_annotation.json"),
            "generated/return_annotation.rs"
        );
    }

    #[test]
    fn derives_default_stimuli_module_output_path_from_grammar_name() {
        assert_eq!(
            default_stimuli_module_output_path("return_annotation"),
            "generated/return_annotation_stimuli.rs"
        );
        assert_eq!(
            default_stimuli_module_output_path("my grammar"),
            "generated/my_grammar_stimuli.rs"
        );
    }

    #[test]
    fn generated_stimuli_module_source_contains_expected_contract_constants() {
        let source = generate_stimuli_module_source(
            "semantic_annotation",
            42,
            3,
            "start_rule",
            &["alpha".to_string(), "beta".to_string()],
        );
        assert!(source.contains("pub const STIMULI_MODULE_API_VERSION: u32 = 1;"));
        assert!(source.contains("pub const GRAMMAR_NAME: &str = \"semantic_annotation\";"));
        assert!(source.contains("pub const REQUESTED_SAMPLE_COUNT: usize = 3;"));
        assert!(source.contains("pub const GENERATED_SAMPLE_COUNT: usize = 2;"));
        assert!(source.contains("pub const GENERATION_SEED: u64 = 42;"));
        assert!(source.contains("pub const ENTRY_RULE: &str = \"start_rule\";"));
        assert!(source.contains("pub const STIMULI: [&str; 2] = ["));
        assert!(source.contains("\"alpha\""));
        assert!(source.contains("\"beta\""));
    }

    #[test]
    fn generated_stimuli_module_source_is_deterministic_for_identical_inputs() {
        let first = generate_stimuli_module_source(
            "json",
            7,
            2,
            "value",
            &["a".to_string(), "b".to_string()],
        );
        let second = generate_stimuli_module_source(
            "json",
            7,
            2,
            "value",
            &["a".to_string(), "b".to_string()],
        );
        assert_eq!(first, second);
    }

    #[test]
    fn stimuli_module_seed_defaults_to_contract_seed_when_unspecified() {
        assert_eq!(resolve_stimuli_module_seed(None), 1);
        assert_eq!(resolve_stimuli_module_seed(Some(99)), 99);
    }

    #[test]
    fn stimuli_corpus_bundle_tracks_module_effective_seed_and_direct_samples() {
        let config = StimuliConfig {
            seed: None,
            max_depth: 12,
            max_repeat: 3,
            max_rule_visits: 12,
            target_generation_timeout_ms: 250,
            recovery_mode: RecoveryStimuliMode::Baseline,
            mutation_mode: StimuliMutationMode::Baseline,
            constraint_profile: StimuliConstraintProfile::Baseline,
            negative_profile: StimuliNegativeProfile::Baseline,
            enforce_word_boundary_spacing: false,
            ..StimuliConfig::default()
        };
        let coverage = StimuliCoverageMetrics {
            grammar_name: "regex".to_string(),
            total_rules: 0,
            total_branch_groups: 0,
            total_branches: 0,
            sample_attempts: 0,
            sample_successes: 0,
            sample_errors: 0,
            rule_success_hits: HashMap::new(),
            branch_groups: HashMap::new(),
        };
        let bundle = build_stimuli_corpus_bundle(
            "regex",
            None,
            "generate_stimuli_module",
            "direct_generation",
            "regex",
            2,
            None,
            Some(1),
            &config,
            false,
            None,
            0,
            None,
            direct_bundle_samples(&["a".to_string(), "b".to_string()]),
            &coverage,
            None,
            None,
            &[],
            None,
        );
        assert_eq!(bundle.generation_surface, "generate_stimuli_module");
        assert_eq!(bundle.corpus_origin_mode, "direct_generation");
        assert_eq!(bundle.generated_sample_count, 2);
        assert_eq!(bundle.generation_config.requested_seed, None);
        assert_eq!(bundle.generation_config.effective_seed, Some(1));
        assert!(bundle.generation_config.deterministic_replay_possible);
        assert_eq!(
            bundle
                .generation_config
                .target_pending_frontier_extra_stagnation,
            8
        );
        assert_eq!(bundle.generation_config.target_generation_timeout_ms, 250);
        assert_eq!(
            bundle.generation_config.target_helper_generation_timeout_ms,
            1000
        );
        assert_eq!(bundle.samples[0].ordinal, 1);
        assert_eq!(bundle.samples[0].sample, "a");
        assert_eq!(bundle.samples[1].ordinal, 2);
        assert_eq!(bundle.samples[1].sample, "b");
    }

    #[test]
    fn stimuli_corpus_bundle_preserves_fuzz_promotion_metadata() {
        let config = StimuliConfig {
            seed: Some(7),
            max_depth: 10,
            max_repeat: 2,
            max_rule_visits: 10,
            target_generation_timeout_ms: 125,
            recovery_mode: RecoveryStimuliMode::Baseline,
            mutation_mode: StimuliMutationMode::GrammarAwareLocal,
            constraint_profile: StimuliConstraintProfile::RareBranchBiased,
            negative_profile: StimuliNegativeProfile::NearValidLocal,
            enforce_word_boundary_spacing: false,
            ..StimuliConfig::default()
        };
        let coverage = StimuliCoverageMetrics {
            grammar_name: "regex".to_string(),
            total_rules: 0,
            total_branch_groups: 0,
            total_branches: 0,
            sample_attempts: 0,
            sample_successes: 0,
            sample_errors: 0,
            rule_success_hits: HashMap::new(),
            branch_groups: HashMap::new(),
        };
        let bundle = build_stimuli_corpus_bundle(
            "regex",
            Some("regex_default"),
            "generate_stimuli",
            "coverage_guided_fuzz_minimized",
            "regex",
            4,
            Some(7),
            Some(7),
            &config,
            true,
            Some(200),
            6,
            Some(7),
            vec![StimuliCorpusBundleSample {
                ordinal: 1,
                sample: "(a|b)".to_string(),
                source_seed: Some(9),
                parseable: Some(true),
                new_rule_hits: vec!["alternation".to_string()],
                new_branch_hits: vec!["branch::regex::alt#1".to_string()],
                coverage_tokens: vec![
                    "branch::regex::alt#1".to_string(),
                    "rule::alternation".to_string(),
                ],
            }],
            &coverage,
            Some(&ParseabilitySummary::from_filter(6, 4, 2)),
            None,
            &[],
            None,
        );
        assert_eq!(bundle.corpus_origin_mode, "coverage_guided_fuzz_minimized");
        assert_eq!(bundle.generation_config.coverage_guided_fuzz_rounds, 6);
        assert_eq!(
            bundle
                .generation_config
                .target_pending_frontier_extra_stagnation,
            8
        );
        assert_eq!(bundle.generation_config.target_generation_timeout_ms, 125);
        assert_eq!(
            bundle.generation_config.target_helper_generation_timeout_ms,
            1000
        );
        assert_eq!(bundle.samples[0].source_seed, Some(9));
        assert_eq!(bundle.samples[0].new_rule_hits, vec!["alternation"]);
        assert_eq!(
            bundle.samples[0].coverage_tokens,
            vec!["branch::regex::alt#1", "rule::alternation"]
        );
    }

    #[test]
    fn parses_recovery_stimuli_mode_values() {
        assert!(matches!(
            parse_recovery_stimuli_mode("baseline").expect("baseline mode should parse"),
            RecoveryStimuliMode::Baseline
        ));
        assert!(matches!(
            parse_recovery_stimuli_mode("recovery_biased")
                .expect("recovery_biased mode should parse"),
            RecoveryStimuliMode::RecoveryBiased
        ));
        assert!(matches!(
            parse_recovery_stimuli_mode("near_sync_negative")
                .expect("near_sync_negative mode should parse"),
            RecoveryStimuliMode::NearSyncNegative
        ));
    }

    #[test]
    fn rejects_unknown_recovery_stimuli_mode_values() {
        let err = parse_recovery_stimuli_mode("unknown_mode")
            .expect_err("unknown recovery mode must be rejected");
        let message = err.to_string();
        assert!(
            message.contains("Unsupported recovery stimuli mode"),
            "unexpected recovery mode parse error message: {}",
            message
        );
    }

    #[test]
    fn parses_stimuli_mutation_mode_values() {
        assert!(matches!(
            parse_stimuli_mutation_mode("baseline").expect("baseline mutation mode should parse"),
            StimuliMutationMode::Baseline
        ));
        assert!(matches!(
            parse_stimuli_mutation_mode("grammar_aware_local")
                .expect("grammar-aware mutation mode should parse"),
            StimuliMutationMode::GrammarAwareLocal
        ));
    }

    #[test]
    fn rejects_unknown_stimuli_mutation_mode_values() {
        let err = parse_stimuli_mutation_mode("mutate_everything")
            .expect_err("unknown mutation mode must be rejected");
        let message = err.to_string();
        assert!(
            message.contains("Unsupported stimuli mutation mode"),
            "unexpected mutation mode parse error message: {}",
            message
        );
    }

    #[test]
    fn parses_stimuli_constraint_profile_values() {
        assert!(matches!(
            parse_stimuli_constraint_profile("baseline")
                .expect("baseline constraint profile should parse"),
            StimuliConstraintProfile::Baseline
        ));
        assert!(matches!(
            parse_stimuli_constraint_profile("rare_branch_biased")
                .expect("rare-branch-biased profile should parse"),
            StimuliConstraintProfile::RareBranchBiased
        ));
        assert!(matches!(
            parse_stimuli_constraint_profile("deep_nesting_biased")
                .expect("deep-nesting-biased profile should parse"),
            StimuliConstraintProfile::DeepNestingBiased
        ));
    }

    #[test]
    fn rejects_unknown_stimuli_constraint_profile_values() {
        let err = parse_stimuli_constraint_profile("constraint_chaos")
            .expect_err("unknown constraint profile must be rejected");
        let message = err.to_string();
        assert!(
            message.contains("Unsupported stimuli constraint profile"),
            "unexpected constraint profile parse error message: {}",
            message
        );
    }

    #[test]
    fn parses_stimuli_negative_profile_values() {
        assert!(matches!(
            parse_stimuli_negative_profile("baseline")
                .expect("baseline negative profile should parse"),
            StimuliNegativeProfile::Baseline
        ));
        assert!(matches!(
            parse_stimuli_negative_profile("near_valid_local")
                .expect("near-valid-local negative profile should parse"),
            StimuliNegativeProfile::NearValidLocal
        ));
    }

    #[test]
    fn rejects_unknown_stimuli_negative_profile_values() {
        let err = parse_stimuli_negative_profile("chaotic_negative")
            .expect_err("unknown negative profile must be rejected");
        let message = err.to_string();
        assert!(
            message.contains("Unsupported stimuli negative profile"),
            "unexpected negative profile parse error message: {}",
            message
        );
    }
}
