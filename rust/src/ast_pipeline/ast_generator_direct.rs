// Direct AST-based generator integration
// No adapter layer needed - string-based generator has been removed

use crate::ast_pipeline::{
    ASTNode, Annotations, BranchAnnotation, TransformedASTJson, UnknownSemanticDirectivePolicy,
    annotation_validator::{
        AnnotationSeverity, AnnotationValidationReport, AnnotationValidator, AnnotationValidatorConfig,
    },
    ast_based_generator::AstBasedGenerator,
};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};

/// Direct integration point for AST-based parser generation
pub struct AstGeneratorIntegration {
    debug: bool,
}

impl AstGeneratorIntegration {
    /// Create a new integration instance
    pub fn new() -> Self {
        Self { debug: false }
    }

    /// Enable debug output
    pub fn with_debug(mut self, debug: bool) -> Self {
        self.debug = debug;
        self
    }

    /// Generate parser from transformed AST using AST-based generator
    pub fn generate_parser(&self, transformed_ast: &TransformedASTJson) -> Result<String> {
        if self.debug {
            crate::pgen_trace_high!(
                "[ast_generator] Generating parser '{}' with {} rules",
                transformed_ast.grammar_name,
                transformed_ast.grammar_tree.len()
            );
        }

        generate_parser_ast_based(
            &transformed_ast.grammar_name,
            &transformed_ast.grammar_tree,
            &transformed_ast.rule_order,
            transformed_ast.metadata.annotations.as_ref(),
            &format!("{}_parser.rs", transformed_ast.grammar_name),
            // Phase 2 M1: this internal generator entry path keeps the legacy emit
            // shape; --emit-typed-entry-skeleton is only routed through the CLI binary path.
            false,
        )
    }
}

/// Direct function to generate parser using AST-based approach.
///
/// `emit_typed_entry_skeleton` is the Phase 2 M1 toggle. When false (default),
/// the generator emits the existing parser shape unchanged. When true, the
/// generator additionally emits a passthrough skeleton `parse_full_<entry>_typed`
/// returning `ParseResult<serde_json::Value>` (parse + `serde_json::to_value`).
/// The flag does NOT control annotation support — `@predicate`, `@emit_fact`,
/// `@semantic_value`, and `-> {...}` return annotations always fire.
/// (PARSER-NEUTRALITY.1: the per-grammar "parser hook" registry variant of
/// this entry point is REMOVED by director ruling — generation takes no
/// per-parser inputs beyond the grammar itself.)
pub fn generate_parser_ast_based(
    grammar_name: &str,
    grammar: &HashMap<String, ASTNode>,
    rule_order: &[String],
    annotations: Option<&Annotations>,
    filename: &str,
    emit_typed_entry_skeleton: bool,
) -> Result<String> {
    // The existing `AstBasedGenerator::new` interprets its argument
    // as the input to the parser-type-name derivation
    // (`{Pascal(grammar_name)}Parser`). Other constructor paths in
    // tests pass snake_case here on the assumption that capitalize-
    // first does the right thing for single-word names like `regex`,
    // and the existing emit code only does capitalize-first (not full
    // snake-to-pascal). For multi-word EBNF stems like
    // `return_annotation`, the historical contract is that the
    // generator receives a PascalCase string already (e.g.
    // `ReturnAnnotation`), so the emitted parser type name is
    // `ReturnAnnotationParser`. We preserve that contract here.
    let parser_name = snake_to_pascal(grammar_name);
    let mut generator = AstBasedGenerator::new(parser_name);
    // ENGINE-UNIVERSAL-SERVICES.31 (e) — keep the REGISTERED spelling. `snake_to_pascal` is lossy
    // for a reader (`rtl_const_expr` -> `RtlConstExpr`), and the emitted diagnostic label must name
    // the grammar the way `--parse <grammar>` does. Threading the original beats inverting the
    // transform: an inverse would be a second derivation of one fact.
    generator.source_grammar_name = Some(grammar_name.to_string());
    generator.emit_typed_entry_skeleton = emit_typed_entry_skeleton;

    // Transfer annotations if provided
    if let Some(annotations) = annotations {
        let strict_validation = strict_annotation_validation_enabled();

        let validator = AnnotationValidator::new(AnnotationValidatorConfig {
            max_capture_index: None,
            strict_semantic_transforms: strict_validation,
            unknown_semantic_directive_policy: unknown_semantic_directive_policy(),
            strict_semantic_warning_codes: strict_semantic_warning_codes(strict_validation),
        });
        let validation_report = validator.validate_annotations_with_grammar(annotations, grammar);

        // `ENGINE-UNIVERSAL-SERVICES.136`: the lines below only trace; their arguments build a string for each
        // diagnostic, so the loop runs when the trace is asked for.
        if crate::ast_pipeline::trace_enabled(crate::ast_pipeline::TraceLevel::Low) {
            for diagnostic in &validation_report.diagnostics {
                crate::pgen_trace_low!(
                    "[annotation-validator][{}][{}][{}][rule='{}'][annotation={}] {}",
                    diagnostic.severity.as_str(),
                    diagnostic.code,
                    diagnostic.kind.as_str(),
                    diagnostic.rule_name,
                    diagnostic
                        .annotation_index
                        .map(|i| i.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    diagnostic.message
                );

                if let Some(annotation_text) = &diagnostic.annotation {
                    crate::pgen_trace_low!("  -> {}", annotation_text);
                }
            }
        }

        // `ENGINE-UNIVERSAL-SERVICES.190`: an error is said in every mode, with its code, rule and annotation, so an
        // author or an emitter learns of it without running as CI does. Warnings stay behind the trace: the shipped
        // grammars print 3,073 of them and no error (measured 2026-12-22).
        for line in annotation_error_lines(&validation_report) {
            eprintln!("{line}");
        }

        if strict_validation && validation_report.has_errors() {
            return Err(anyhow::anyhow!(
                "Annotation validation failed: {} error(s), {} warning(s); each error is printed above. Strict mode is enabled by CI default or PGEN_STRICT_ANNOTATION_VALIDATION=1; set PGEN_STRICT_ANNOTATION_VALIDATION=0 to keep non-blocking diagnostics.",
                validation_report.error_count(),
                validation_report.warning_count()
            ));
        } else if !validation_report.diagnostics.is_empty() {
            let error_count = validation_report
                .diagnostics
                .iter()
                .filter(|d| d.severity == AnnotationSeverity::Error)
                .count();
            let warning_count = validation_report
                .diagnostics
                .iter()
                .filter(|d| d.severity == AnnotationSeverity::Warning)
                .count();
            crate::pgen_trace_medium!(
                "[annotation-validator] Completed with {} error(s), {} warning(s).",
                error_count,
                warning_count
            );
        }

        // The AST generator stores annotations as Option<Annotations>
        generator.annotations = Some(annotations.clone());
        generator.branch_return_annotations = annotations
            .branch_return_annotations
            .iter()
            .map(|(rule, branches)| {
                let converted_branches = branches
                    .iter()
                    .map(|opt_annotation| {
                        opt_annotation.as_ref().map(|ann| BranchAnnotation {
                            annotation_type: ann.annotation_type.clone(),
                            annotation_content: ann.annotation_content.clone(),
                            parsed_ast: ann.parsed_ast.clone(),
                        })
                    })
                    .collect();
                (rule.clone(), converted_branches)
            })
            .collect();
    }

    generator
        .generate_parser(grammar, rule_order, filename)
        .context("Failed to generate parser using AST-based generator")
}

fn strict_annotation_validation_enabled() -> bool {
    if let Some(explicit) = parse_bool_env("PGEN_STRICT_ANNOTATION_VALIDATION") {
        return explicit;
    }

    // In CI, strict annotation validation is the default unless CI is explicitly false-ish.
    parse_bool_env("CI").unwrap_or(false)
}

fn unknown_semantic_directive_policy() -> UnknownSemanticDirectivePolicy {
    std::env::var("PGEN_UNKNOWN_SEMANTIC_DIRECTIVE_POLICY")
        .ok()
        .and_then(|raw| UnknownSemanticDirectivePolicy::parse(&raw))
        .unwrap_or_default()
}

fn strict_semantic_warning_codes(strict_validation: bool) -> HashSet<String> {
    if let Ok(raw) = std::env::var("PGEN_STRICT_SEMANTIC_WARNING_CODES") {
        let mut codes = HashSet::new();
        for token in raw.split(',') {
            let normalized = token.trim().to_ascii_uppercase();
            if normalized.is_empty() || normalized == "NONE" {
                continue;
            }
            if normalized == "ALL" {
                codes.insert("*".to_string());
                continue;
            }
            codes.insert(normalized);
        }
        return codes;
    }

    if strict_validation {
        return HashSet::from([
            "W_SEM_INVALID_COVERAGE_TARGET_PAYLOAD".to_string(),
            "W_SEM_INVALID_CRITICAL_PATH_PAYLOAD".to_string(),
        ]);
    }

    HashSet::new()
}

fn parse_bool_env(var_name: &str) -> Option<bool> {
    std::env::var(var_name).ok().map(|value| {
        let normalized = value.trim().to_ascii_lowercase();
        !(normalized.is_empty()
            || normalized == "0"
            || normalized == "false"
            || normalized == "no"
            || normalized == "off")
    })
}

/// The grammar's name as the stem of the emitted type name (`<Stem>Parser`), in PascalCase: `systemverilog` gives
/// `Systemverilog` and `rtl_const_expr` gives `RtlConstExpr`.
///
/// `ENGINE-UNIVERSAL-SERVICES.175`: the name is the grammar file's stem, and a file may be called `repair-base.ebnf`. The
/// derivation split on `_` alone, built `Repair-baseParser`, and `quote` panicked. Three readings, in order, the first
/// that makes `<Stem>Parser` an identifier:
/// 1. words split at `_`, as before: every stem that generated a parser keeps its type name, byte for byte;
/// 2. words split at every character that is neither a letter nor a digit: `repair-base` gives `RepairBase`;
/// 3. the ASCII letters and digits alone, behind `Grammar`: `2023-sv` gives `Grammar2023Sv`, and a stem with no letter or
///    digit gives `Grammar`. This one is always an identifier, so code generation never panics on a name.
///
/// The grammar's registered spelling, the one a reader sees (`GRAMMAR_NAME`, the diagnostics), stays the stem itself.
pub(crate) fn snake_to_pascal(name: &str) -> String {
    fn pascal(name: &str, word_char: impl Fn(char) -> bool) -> String {
        name.split(|c: char| !word_char(c))
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect()
    }
    let names_a_type =
        |stem: &str| !stem.is_empty() && syn::parse_str::<syn::Ident>(&format!("{stem}Parser")).is_ok();
    let as_before = pascal(name, |c| c != '_');
    if names_a_type(&as_before) {
        return as_before;
    }
    let words = pascal(name, char::is_alphanumeric);
    if names_a_type(&words) {
        return words;
    }
    format!("Grammar{}", pascal(name, |c| c.is_ascii_alphanumeric()))
}

/// `ENGINE-UNIVERSAL-SERVICES.190`: the lines that say each error-class annotation diagnostic, in the order the validator
/// reports them: `error[CODE]: rule 'R', annotation N: message`, then the annotation's text when the diagnostic carries
/// it. A diagnostic of the whole rule has no annotation number, and its line says none. A warning gives no line.
fn annotation_error_lines(report: &AnnotationValidationReport) -> Vec<String> {
    let mut lines = Vec::new();
    for diagnostic in report.diagnostics.iter().filter(|d| d.severity == AnnotationSeverity::Error) {
        let place = diagnostic.annotation_index.map(|i| format!(", annotation {i}")).unwrap_or_default();
        lines.push(format!(
            "error[{}]: rule '{}'{}: {}",
            diagnostic.code, diagnostic.rule_name, place, diagnostic.message
        ));
        if let Some(annotation_text) = &diagnostic.annotation {
            lines.push(format!("  -> {annotation_text}"));
        }
    }
    lines
}

#[cfg(test)]
mod annotation_error_line_tests {
    use super::annotation_error_lines;
    use crate::ast_pipeline::annotation_validator::{
        AnnotationDiagnostic, AnnotationKind, AnnotationSeverity, AnnotationValidationReport, AnnotationValidator,
    };

    /// `ENGINE-UNIVERSAL-SERVICES.190`: the grammar `r := "a" "b" -> $0::1` has the error
    /// `E_RET_WHOLE_MATCH_NOT_COMPOSABLE`; through `-0252` `--generate-parser` said nothing of it outside strict mode,
    /// and strict mode named neither code nor rule. Its line names both.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn an_annotation_error_is_said_with_its_code_and_rule() {
        use crate::ast_pipeline::{PipelineConfig, RustASTPipeline};
        let text = "@entry: true\nr := \"a\" \"b\" -> $0::1\n";
        let envelope = crate::ebnf_frontend::parse_ebnf_text_to_raw_ast_envelope(text, "whole", None)
            .expect("the frontend reads the grammar text");
        let raw_ast = envelope["raw_ast"].as_array().expect("envelope.raw_ast").clone();
        let (grammar, _rule_order, annotations) = RustASTPipeline::new(PipelineConfig::default())
            .transform_from_raw_ast(&raw_ast)
            .expect("the grammar loads");
        let annotations = annotations.expect("the grammar has a template");
        let report = AnnotationValidator::default().validate_annotations_with_grammar(&annotations, &grammar);
        let lines = annotation_error_lines(&report);
        assert!(
            lines.iter().any(|line| line.starts_with("error[E_RET_WHOLE_MATCH_NOT_COMPOSABLE]: rule 'r', annotation ")),
            "the error's line names its code and rule: {lines:?}"
        );
    }

    /// A warning stays behind the trace: it gives no line.
    #[test]
    fn a_warning_gives_no_line() {
        let report = AnnotationValidationReport {
            diagnostics: vec![AnnotationDiagnostic {
                code: "W_RET_BRANCH_NOT_SEQUENCE",
                severity: AnnotationSeverity::Warning,
                kind: AnnotationKind::Return,
                rule_name: "r".to_string(),
                annotation_index: Some(0),
                message: "a warning".to_string(),
                annotation: None,
            }],
        };
        assert!(annotation_error_lines(&report).is_empty());
    }

    /// An error with no annotation number names none. The validator reports none such today (the four diagnostics it
    /// gives without a number are warnings), so the report is built by hand.
    #[test]
    fn an_error_without_an_annotation_number_names_none() {
        let report = AnnotationValidationReport {
            diagnostics: vec![AnnotationDiagnostic {
                code: "E_RET_WHOLE_MATCH_NOT_COMPOSABLE",
                severity: AnnotationSeverity::Error,
                kind: AnnotationKind::Return,
                rule_name: "r".to_string(),
                annotation_index: None,
                message: "an error".to_string(),
                annotation: None,
            }],
        };
        assert_eq!(
            annotation_error_lines(&report),
            vec!["error[E_RET_WHOLE_MATCH_NOT_COMPOSABLE]: rule 'r': an error".to_string()]
        );
    }
}

#[cfg(test)]
mod type_name_tests {
    use super::snake_to_pascal;

    /// `ENGINE-UNIVERSAL-SERVICES.175`: every stem gives a type name, and a stem that gave one before gives the same.
    #[test]
    fn every_grammar_stem_names_a_parser_type() {
        for (stem, want) in [
            ("systemverilog", "Systemverilog"),
            ("rtl_const_expr", "RtlConstExpr"),
            ("return_annotation", "ReturnAnnotation"),
            ("sv_2017", "Sv2017"),
            ("a__b", "AB"),
            ("grämmar", "Grämmar"),
            ("école", "École"),
            ("repair-base", "RepairBase"),
            ("repair.base v2", "RepairBaseV2"),
            ("2023-sv", "Grammar2023Sv"),
            ("x²", "GrammarX"),
            ("-", "Grammar"),
            ("", "Grammar"),
        ] {
            let got = snake_to_pascal(stem);
            assert_eq!(got, want, "the type name of {stem:?}");
            let parser = quote::format_ident!("{}Parser", got);
            assert_eq!(parser.to_string(), format!("{want}Parser"));
        }
    }
}
