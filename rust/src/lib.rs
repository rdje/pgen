//! EBNF AST Transformation Pipeline Library
//!
//! This library provides AST transformation capabilities for EBNF grammars,
//! including semantic annotation parsing and high-performance parser generation.

pub mod ast_pipeline;
pub mod ast_shape_contract;
pub mod auto_return_annotation_shape_gate;
/// `SV-CORPUS-GRAD.8c.3` — dedicated 256 MiB-stack execution for generated-parser entry
/// boundaries, so the engine's 4096-frame recursion ceiling provably fires before the OS guard
/// page in BOTH build modes (the PGEN-RGX-0085 "ceiling must bound the REAL stack" law,
/// generalized parser-agnostically). See the module docs for the measured constants.
pub mod dedicated_parse_stack;
#[cfg(feature = "ebnf_dual_run")]
pub mod ebnf_frontend;
/// LANG-CAPABILITY-AUDIT.10.6 part 2 — the frontend⟷meta-parser raw-AST envelope differential:
/// project the parser GENERATED from `grammars/ebnf.ebnf` into the hand-written frontend's
/// `raw_ast` token vocabulary and diff them, so the frontend-REPLACEMENT gap is measured rather
/// than assumed from a parse verdict. Carries its own positive and negative controls. See the
/// module docs.
#[cfg(feature = "ebnf_dual_run")]
pub mod ebnf_envelope_differential;
pub mod embedding_api;
/// PARSE-HARNESS.3 — the compile-and-run harness (approach 2): run the REAL codegen + runtime on an
/// ARBITRARY grammar via a throwaway external crate, authoritative by construction. See the module docs.
pub mod parse_harness;
/// PARSE-HARNESS.4 — the grammar-AST interpreter (approach 1): an in-process, no-codegen dynamic
/// dispatcher over the normalized gen-AST that reuses the shipped semantic/AST runtime, authoritative
/// by VERIFICATION (a differential-equivalence oracle vs the generated parser). See the module docs.
pub mod parse_harness_interpreter;
/// PARSE-HARNESS.5 — the differential-equivalence gate driver: run the interpreter (`.4`) and the
/// shipped generated parser over one deterministic stimuli corpus and assert byte-identical
/// verdict + typed AST, per registered grammar. Report-first (never panics); the certified/deferred
/// split is the honest scope of the interpreter's trust. Requires BOTH `ebnf_dual_run` (the `.ebnf`
/// loader + stimuli corpus) and `generated_parsers` (the `parser_registry` oracle). See the module docs.
#[cfg(all(feature = "ebnf_dual_run", feature = "generated_parsers"))]
pub mod parse_harness_equivalence;
/// PARSE-HARNESS.6.1 — the structural combinator isolating suite: a table of small synthetic grammars,
/// one per structural combinator the `.4` interpreter dispatches, each differentially verified
/// byte-identical against the compile-and-run oracle (`.3`). Upgrades the interpreter's trust from "the
/// shipped grammars' constructs" to "any grammar built from PGEN's structural constructs". Requires
/// `ebnf_dual_run` (the interpreter's `.ebnf` loader; the oracle shells the codegen binary). See the
/// module docs.
#[cfg(feature = "ebnf_dual_run")]
pub mod parse_harness_combinator_suite;
/// `ENGINE-UNIVERSAL-SERVICES.123` — the `@refusal` directive, differentially: the first pass cannot
/// tell the rules exist, and the second pass names the clause, on the generated parser and the interpreter.
#[cfg(all(test, feature = "ebnf_dual_run"))]
mod parse_harness_refusal_suite;
/// `ENGINE-UNIVERSAL-SERVICES.121` L5 — what a failed rule method leaves in the parser (cursor, semantic
/// facts, coverage), read against the speculative entry on three small grammars' generated parsers.
#[cfg(all(test, feature = "ebnf_dual_run"))]
mod parse_harness_driven_entry_suite;
/// PARSE-HARNESS.6.2 — the semantic-directive orchestration isolating suite: the `.6.1` sibling for the
/// store-gated-outcome surface (`@predicate` pre/branch/post gates, `@emit_fact` + the query vocabulary,
/// the scope tree, C3-B rollback, `$reference` resolution, branch-start inline actions, library no-op
/// parity, and memoization × store composition), each construct differentially verified byte-identical
/// against the compile-and-run oracle (`.3`) on small isolating grammars. See the module docs.
#[cfg(feature = "ebnf_dual_run")]
pub mod parse_harness_semantic_suite;
pub mod regex_compile_validation;
/// `SV-CORPUS-GRAD.12c.1` — the single decoder for USER SOURCE TEXT (BOM sniff → UTF-8 /
/// UTF-16 → ISO-8859-1 fallback, encoding reported). Before it, every reader called
/// `read_to_string` and refused any non-UTF-8 file outright — refusing the FILE rather than
/// rejecting a construct. ⛔ Not for files PGEN itself writes. See the module docs.
/// `DATA-LOCALITY.2` — the ONE place that answers where project-owned scratch goes: inside the
/// repository, derived at run time, never `$TMPDIR`. See the module docs.
pub mod repo_scratch;
pub mod source_text;
/// `ENGINE-UNIVERSAL-SERVICES.113` — the PREPROCESSING STAGE the engine owns: a unit of files in,
/// expanded text + source map + diagnostics out, selected by family; every language's own
/// preprocessor lives beside its family under `families/` and is reached only through it.
pub mod preprocessing_stage;
pub mod test_registry;
pub mod test_runner; // Only declare once

// New automation modules
pub mod test_discovery;

// Re-export Logger trait for generated parsers
pub use ast_pipeline::Logger;
pub use ast_pipeline::NoOpLogger;
// RGX-0078.5.d.4.i — the per-parse node arena (candidate B). Re-exported at the
// crate root so boundary sites and the compile-and-run harness template can
// create one (`pgen::NodeArena::new()`) and pass `&arena` into a generated
// parser's `new(input, arena, logger)`.
pub use ast_pipeline::NodeArena;

#[cfg(all(feature = "ebnf_dual_run", has_generated_ebnf_parser))]
pub mod ebnf_generated_parser {
    include!(env!("PGEN_EBNF_PARSER_PATH_RESOLVED"));
}

// Generated parsers from EBNF grammars — the module list is DERIVED by build.rs from
// `../generated` (`ENGINE-UNIVERSAL-SERVICES.112` slice 2): one `pub mod <name>` per artifact,
// each gated on its own `has_generated_<name>_parser` cfg (the annotation pair keeps its
// backward-compat snake_case type aliases inside its modules, written by build.rs).
#[cfg(feature = "generated_parsers")]
pub mod generated_parsers {
    include!(concat!(env!("OUT_DIR"), "/generated_parser_modules.rs"));
}

/// `ENGINE-UNIVERSAL-SERVICES.112` slice 2 / `.113` — the per-family COMPONENTS (the only place
/// under `rust/src` where a language's name may appear, one module per family, each naming its
/// own): hooks around a parse, and — `.113` — a family's preprocessing stage. Unconditional: a
/// component is a fact of the source tree, not of a generated artifact.
pub mod families;

#[cfg(feature = "generated_parsers")]
pub mod parser_registry;
