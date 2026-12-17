//! LANG-CAPABILITY-AUDIT.10.6 part 2 — the frontend⟷meta-parser **raw-AST envelope
//! differential**.
//!
//! # What this measures, and why the existing instruments cannot
//!
//! PGEN's stated endgame is that `grammars/ebnf.ebnf` REPLACES the hand-written EBNF frontend
//! (`README.md`: *"handwritten parsers exist only as bootstrap scaffolding"*). Three instruments
//! already touch the pair, and none of them can size that replacement:
//!
//! | instrument | what it compares |
//! |---|---|
//! | [`crate::ebnf_frontend`]'s check on every grammar load | **verdict only** (`Ok`/`Err`); a refusal is an error since 2026-12-16 |
//! | `ebnf_frontend_dual_run_diff_gate.sh` before this module | the generated meta-parser's `parse_full` verdict |
//! | `parse_harness_equivalence` | interpreter ⟷ generated `ebnf.rs` — the *same* arm twice |
//!
//! A verdict says the meta-parser **reads** every grammar we ship. It cannot say it reads them
//! the **same way**. This module answers that second question: it projects the meta-parser's
//! typed AST into the hand-written frontend's `raw_ast` token-envelope vocabulary and diffs the
//! two, token by token.
//!
//! # The two arms
//!
//! - **Arm 1** — the hand-written Rust frontend, [`crate::ebnf_frontend`], which emits a flat
//!   per-rule token envelope: `[["rule","json"], ["rule_reference","value"], …]`.
//! - **Arm 2** — the parser GENERATED from `grammars/ebnf.ebnf`, whose return annotations shape
//!   a tree: `{type: "grammar_file", elements: [{type: "grammar_rule", …}]}`.
//!
//! The shapes differ by construction, so the differential needs a **projection**: an explicit,
//! auditable mapping from arm 2's 30-odd node types onto arm 1's 14 envelope kinds
//! ([`project_meta_parser_ast`]). Everything the projection cannot map is COUNTED AND NAMED
//! ([`Projection::unmapped`]) rather than dropped — an unmapped construct is a measurement gap,
//! and a differential that silently ignored it would report false parity.
//!
//! # What is compared
//!
//! The kind and the payload of every token. Until 2026-12-16 the payload of a return annotation was compared by kind only:
//! arm 2 carried it as a tree of its own. `grammars/ebnf.ebnf` reads a template as text now, the way arm 1 does, and
//! `grammars/return_annotation.ebnf` is the one definition of what may stand in it.
//!
//! # Ground truth — this instrument refuses rather than guesses
//!
//! Per the standing decision *"an instrument with no ground truth is a confident guess"*, the
//! differential carries **both** a positive and a negative control and REFUSES on a miss:
//!
//! - [`positive_control_grammar`] — a synthetic grammar exercising every projected construct,
//!   which MUST project to an exactly-identical envelope. A divergence there means the
//!   PROJECTION is broken, so every number it produces is meaningless.
//! - [`negative_control_mutation`] — one token of the positive control's arm-1 envelope is
//!   mutated, and the differ MUST report exactly that one divergence at exactly that index. A
//!   clean verdict there means the DIFFER is blind, so its parity claims are meaningless.
//!
//! [`run_ground_truth_controls`] executes both against the live arms and returns `Err` on either
//! miss; the `ebnf_dual_run_diff` binary runs it before it will emit a report.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};

/// A single token of the hand-written frontend's `raw_ast` envelope, in the flat
/// `[kind, payload]` form arm 1 emits.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EnvelopeToken {
    /// One of the 14 envelope kinds arm 1 produces (`rule`, `rule_reference`, `operator`, …).
    pub kind: String,
    /// The token's payload.
    pub payload: Value,
}

impl EnvelopeToken {
    fn new(kind: &str, payload: Value) -> Self {
        Self {
            kind: kind.to_string(),
            payload,
        }
    }

    /// Read arm 1's `[kind, payload]` pair. Returns `None` for anything that is not a
    /// two-element array with a string head — arm 1 emits nothing else, so a `None` here is a
    /// malformed envelope and the caller reports it rather than skipping it.
    fn from_arm1(value: &Value) -> Option<Self> {
        let items = value.as_array()?;
        if items.len() != 2 {
            return None;
        }
        Some(Self {
            kind: items[0].as_str()?.to_string(),
            payload: items[1].clone(),
        })
    }
}

/// One rule's worth of envelope tokens. The leading `["rule", <name>]` token is kept in
/// [`tokens`](Self::tokens) so both arms are compared over identical sequences; [`name`](Self::name)
/// is lifted out purely to pair the arms up and to label divergences.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RuleEnvelope {
    pub name: Option<String>,
    pub tokens: Vec<EnvelopeToken>,
}

impl RuleEnvelope {
    fn from_arm1(value: &Value) -> Self {
        let tokens: Vec<EnvelopeToken> = value
            .as_array()
            .map(|items| items.iter().filter_map(EnvelopeToken::from_arm1).collect())
            .unwrap_or_default();
        let name = tokens
            .first()
            .filter(|token| token.kind == "rule")
            .and_then(|token| token.payload.as_str())
            .map(str::to_string);
        Self { name, tokens }
    }
}

/// The result of projecting arm 2's typed AST into arm 1's envelope vocabulary.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Projection {
    pub rules: Vec<RuleEnvelope>,
    /// Every arm-2 construct the projection has no mapping for, by `<site>:<type>` label and
    /// count. A non-empty map means the differential's coverage is incomplete BY THAT MUCH, and
    /// the report says so instead of counting the construct as agreement.
    pub unmapped: BTreeMap<String, usize>,
    /// Top-level `grammar_file` elements that are not `grammar_rule` — comments, which arm 1
    /// drops entirely. Recorded so "arm 2 saw more elements" is never mistaken for a divergence.
    pub skipped_non_rule_elements: usize,
    /// Top-level `include(…)` directives arm 2 parsed but did NOT resolve.
    ///
    /// Arm 1 resolves includes and puts the included rules into its envelope; arm 2 is a parser and
    /// stops at the directive. A count that is not zero means that the two arms describe different
    /// rule sets: it defeats [`DifferentialReport::is_envelope_equivalent`] and is named in the
    /// report. [`Projection::compose`] clears it by adding the projections of the included files.
    pub unresolved_include_directives: usize,
}

impl Projection {
    /// Put the rules of the included files behind the rules of the including one. `included` holds one projection per
    /// file, in the order in which arm 1 composes them (`ebnf_frontend::composing_grammar_files`), so both arms describe
    /// the whole grammar.
    pub fn compose(mut self, included: Vec<Projection>) -> Projection {
        for file in included {
            self.rules.extend(file.rules);
            for (label, count) in file.unmapped {
                *self.unmapped.entry(label).or_insert(0) += count;
            }
            self.skipped_non_rule_elements += file.skipped_non_rule_elements;
        }
        self.unresolved_include_directives = 0;
        self
    }

    fn note_unmapped(&mut self, label: String) {
        *self.unmapped.entry(label).or_insert(0) += 1;
    }
}

/// How one token position compared across the two arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenComparison {
    /// Same kind, same payload.
    Match,
    /// Same kind, different payload.
    PayloadDivergence,
    /// Different kind, or one arm ran out of tokens.
    KindDivergence,
}

/// A single located disagreement between the arms.
#[derive(Debug, Clone, Serialize)]
pub struct Divergence {
    pub rule_index: usize,
    pub rule_name: Option<String>,
    pub token_index: usize,
    pub comparison: TokenComparison,
    pub arm1: Option<EnvelopeToken>,
    pub arm2: Option<EnvelopeToken>,
}

/// The differential's verdict for one grammar.
#[derive(Debug, Clone, Serialize)]
pub struct DifferentialReport {
    pub grammar: String,
    pub arm1_rules: usize,
    pub arm2_rules: usize,
    /// `true` iff both arms produced the same rule names in the same source order. This is the
    /// pairing precondition: when it is `false`, per-token counts below compare rules that may
    /// not correspond, and the flag says so.
    pub rule_name_sequence_identical: bool,
    pub tokens_compared: usize,
    pub token_matches: usize,
    pub payload_divergences: usize,
    pub kind_divergences: usize,
    /// Tokens after a rule's first divergence. One inserted or dropped token desynchronizes
    /// everything after it, so those positions are NOT counted as agreement or disagreement —
    /// they are unverified, and reported as such.
    pub tokens_unverified: usize,
    /// Divergences in source order, capped at [`MAX_REPORTED_DIVERGENCES`]. `divergence_total`
    /// is the uncapped count, so a truncated list can never read as a complete one.
    pub divergences: Vec<Divergence>,
    pub divergence_total: usize,
    pub unmapped_arm2_constructs: BTreeMap<String, usize>,
    pub skipped_non_rule_elements: usize,
    /// See [`Projection::unresolved_include_directives`] — a non-zero count means the arms are
    /// describing different rule sets and the token counts below cannot be read as parity.
    pub unresolved_include_directives: usize,
    /// [`Self::is_envelope_equivalent`], carried in the serialized report so a consuming gate
    /// reads THIS verdict rather than re-deriving it from the counts — two implementations of
    /// one predicate is how a gate starts disagreeing with the instrument it runs.
    pub is_envelope_equivalent: bool,
}

impl DifferentialReport {
    /// The headline number: the share of compared token positions where the arms agree. `None` when nothing was compared.
    pub fn agreement_ratio(&self) -> Option<f64> {
        if self.tokens_compared == 0 {
            return None;
        }
        Some(self.token_matches as f64 / self.tokens_compared as f64)
    }

    /// Derive [`Self::is_envelope_equivalent`] from the final counts. Private, and called once
    /// by [`diff_envelopes`] the moment they are final: the FIELD is the single public answer,
    /// so a consumer cannot read one verdict while the serialized report carries another.
    fn compute_envelope_equivalence(&self) -> bool {
        self.rule_name_sequence_identical
            && self.payload_divergences == 0
            && self.kind_divergences == 0
            && self.tokens_unverified == 0
            && self.unmapped_arm2_constructs.is_empty()
            && self.unresolved_include_directives == 0
    }
}

/// Cap on the divergence list carried in a report. The uncapped count travels alongside it
/// (`divergence_total`), so truncation is always visible.
///
/// ⛔ **VISIBLE IS NOT THE SAME AS DIAGNOSABLE, and this cap cost a leaf to learn it**
/// (`SV-CORPUS-GRAD.13c.2i`). `ebnf_frontend_dual_run_gate` went RED on `systemverilog` at
/// `151 > ceiling 150`, and a set-diff of the divergence lists from the ceiling's founding commit
/// and from today came back **empty on both sides**: both are the same first 40 rows, and the extra
/// divergence sits past the cap. So the report says *how many* and can never say *which* — the same
/// shape `--lint-grammar`'s per-class cap had, which hid 20 of SystemVerilog's 30 left-recursion
/// findings until `PGEN_LINT_DUMP_ALL` existed (TOOLBOX 5.1).
///
/// ⇒ `PGEN_ENVELOPE_DUMP_ALL=1` lifts the cap, deliberately mirroring that variable's name so the
/// escape is guessable from the one a reader already knows. Read via [`reported_divergence_cap`],
/// once per call rather than per token.
pub const MAX_REPORTED_DIVERGENCES: usize = 40;

/// The divergence-list cap in force for this run — [`MAX_REPORTED_DIVERGENCES`], or unbounded when
/// `PGEN_ENVELOPE_DUMP_ALL` is set to anything other than `0`/empty.
///
/// ⭐ Presence-gated read, exactly like the other `PGEN_*_DUMP_ALL` knobs: the comparison itself is
/// untouched, so `divergence_total`, `token_matches` and every ratchet-bearing count are
/// byte-identical with the variable set and unset. Only the LIST grows.
pub fn reported_divergence_cap() -> usize {
    match std::env::var("PGEN_ENVELOPE_DUMP_ALL") {
        Ok(value) if !value.is_empty() && value != "0" => usize::MAX,
        _ => MAX_REPORTED_DIVERGENCES,
    }
}

/// Project arm 2's typed AST — the `serde_json` serialization of the generated meta-parser's
/// `parse_full_grammar_file()` node — into arm 1's envelope vocabulary.
pub fn project_meta_parser_ast(ast: &Value) -> Projection {
    let mut projection = Projection::default();

    let Some(elements) = ast
        .pointer("/content/Json/elements")
        .and_then(Value::as_array)
    else {
        projection.note_unmapped("root:missing_grammar_file_elements".to_string());
        return projection;
    };

    for element in elements {
        match element.get("type").and_then(Value::as_str) {
            Some("grammar_rule") => {
                let rule = project_grammar_rule(element, &mut projection);
                projection.rules.push(rule);
            }
            // Arm 1 drops comments, so an arm-2 comment element is no divergence.
            Some("line_comment")
            | Some("block_comment")
            | Some("documentation_comment")
            | Some("whitespace") => {
                projection.skipped_non_rule_elements += 1;
            }
            // Arm 1 RESOLVES includes; arm 2 parses the directive of the one file it reads. See
            // `Projection::compose`.
            Some("include") | Some("include_file") | Some("include_dir") => {
                projection.unresolved_include_directives += 1;
            }
            Some(other) => projection.note_unmapped(format!("grammar_file_element:{}", other)),
            None => projection.note_unmapped("grammar_file_element:<untyped>".to_string()),
        }
    }

    projection
}

fn project_grammar_rule(element: &Value, projection: &mut Projection) -> RuleEnvelope {
    let mut tokens = Vec::new();
    let Some(rule) = element.get("rule") else {
        projection.note_unmapped("grammar_rule:missing_rule".to_string());
        return RuleEnvelope { name: None, tokens };
    };

    let name = rule
        .pointer("/name/name")
        .and_then(Value::as_str)
        .map(str::to_string);
    match name.as_deref() {
        Some(rule_name) => tokens.push(EnvelopeToken::new("rule", json!(rule_name))),
        None => projection.note_unmapped("rule_definition:missing_name".to_string()),
    }

    // `annotation_list? rule_definition`: the annotation lines above the rule belong to it. Arm 1 collects the two kinds
    // in two lists and emits the `@` lines first, then the `[> … ]` lines, each kind in source order.
    let annotations = optional_list(element.get("annotations"));
    let is_lexical = |annotation: &&Value| {
        annotation.get("type").and_then(Value::as_str) == Some("lexical_annotation")
    };
    for annotation in annotations.iter().filter(|annotation| !is_lexical(annotation)) {
        project_semantic_annotation(annotation, "semantic_annotation", &mut tokens, projection);
    }
    for annotation in annotations.iter().filter(|annotation| is_lexical(annotation)) {
        project_lexical_annotation(annotation, &mut tokens, projection);
    }

    project_expression(rule.get("expression"), &mut tokens, projection);

    // `return_annotation?` — an absent optional serializes as an empty array, a present one as
    // the node itself.
    if let Some(return_annotation) = optional_node(rule.get("return_annotation")) {
        project_return_annotation(return_annotation, &mut tokens, projection);
    }

    RuleEnvelope { name, tokens }
}

fn project_semantic_annotation(
    annotation: &Value,
    kind: &str,
    tokens: &mut Vec<EnvelopeToken>,
    projection: &mut Projection,
) {
    let annotation_type = annotation.get("type").and_then(Value::as_str);
    if !matches!(
        annotation_type,
        Some("semantic_annotation" | "inline_semantic_annotation")
    ) {
        projection.note_unmapped(format!(
            "annotation:{}",
            annotation_type.unwrap_or("<untyped>")
        ));
        return;
    }

    let annotation_name = annotation
        .pointer("/name/name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(text) = annotation.get("value").and_then(Value::as_str) else {
        projection.note_unmapped("annotation_payload:<not text>".to_string());
        return;
    };
    // The payload is the source text in both arms; arm 1 cuts the white space around the whole.
    let payload = without_blanks_at_line_ends(text);

    // Arm 1 emits the annotation as a NESTED pair: `["semantic_annotation", [name, payload]]`.
    tokens.push(EnvelopeToken::new(
        kind,
        json!([annotation_name, payload.trim()]),
    ));
}

/// `[> LIST ]` / `[>! LIST ]`: arm 1 emits `["lexical_annotation", {polarity, items: [{kind, value}]}]`.
fn project_lexical_annotation(
    annotation: &Value,
    tokens: &mut Vec<EnvelopeToken>,
    projection: &mut Projection,
) {
    let polarity = match annotation.get("operator").and_then(Value::as_str) {
        Some("[>") => "require",
        Some("[>!") => "forbid",
        _ => {
            projection.note_unmapped("lexical_annotation:missing_operator".to_string());
            return;
        }
    };
    let mut nodes = Vec::new();
    collect_typed_nodes(annotation.get("items"), &mut nodes);
    let mut items = Vec::with_capacity(nodes.len());
    for node in nodes {
        let item = match node.get("type").and_then(Value::as_str) {
            Some("regex") => node
                .get("pattern")
                .and_then(Value::as_str)
                .map(|pattern| json!({"kind": "regex", "value": pattern})),
            Some("quoted_string") => node.get("value").and_then(Value::as_str).map(
                |literal| json!({"kind": "literal", "value": decode_quoted_source_literal(literal)}),
            ),
            _ => None,
        };
        match item {
            Some(item) => items.push(item),
            None => projection.note_unmapped("lexical_annotation:item".to_string()),
        }
    }
    tokens.push(EnvelopeToken::new(
        "lexical_annotation",
        json!({"polarity": polarity, "items": items}),
    ));
}

/// The nodes of a list whose carrier nests arrays, in source order.
fn collect_typed_nodes<'v>(value: Option<&'v Value>, nodes: &mut Vec<&'v Value>) {
    match value {
        Some(Value::Array(items)) => {
            for item in items {
                collect_typed_nodes(Some(item), nodes);
            }
        }
        Some(node @ Value::Object(_)) => nodes.push(node),
        _ => {}
    }
}

/// The kind of an annotation that stands inside the body of a rule, by its place among the tokens before it. Arm 1 calls
/// it `semantic_annotation_inline` at the start of an alternative of the rule and `semantic_annotation_mid_sequence`
/// anywhere else; arm 2 reads both by one rule.
fn inline_annotation_kind(tokens: &[EnvelopeToken]) -> &'static str {
    let mut depth = 0usize;
    let mut alternative_has_syntax = false;
    for token in tokens {
        match token.kind.as_str() {
            "group_open" => {
                depth += 1;
                alternative_has_syntax = true;
            }
            "group_close" => {
                depth = depth.saturating_sub(1);
                alternative_has_syntax = true;
            }
            "operator" if depth == 0 && token.payload == json!("|") => {
                alternative_has_syntax = false;
            }
            "operator" | "rule_reference" | "quoted_string" | "regex" | "quantifier" => {
                alternative_has_syntax = true;
            }
            _ => {}
        }
    }
    if depth == 0 && !alternative_has_syntax {
        "semantic_annotation_inline"
    } else {
        "semantic_annotation_mid_sequence"
    }
}

fn project_expression(
    expression: Option<&Value>,
    tokens: &mut Vec<EnvelopeToken>,
    projection: &mut Projection,
) {
    let Some(expression) = expression else {
        return;
    };

    match expression {
        // Bare punctuation the shaped AST carries through verbatim. The alternation separator is
        // a REAL token in arm 1's envelope and must be projected AT THE POSITION arm 2 carries
        // it, not synthesized between alternatives: with per-branch return annotations
        // (`a := x -> $1 | y -> $2`) arm 2 stores branch x's `->` at the head of the NEXT
        // alternative, ahead of the `|`. Synthesizing the separator first put every such rule
        // one token out of step and reported ~100 false divergences across the tracked
        // grammars. Everything else here (`"]"`, `"}"`, `","`) is return-expression interior,
        // which this walk never enters.
        Value::String(text) => {
            if text == "|" {
                tokens.push(EnvelopeToken::new("operator", json!("|")));
            }
        }
        // The shaped carrier wraps repeated groups in anonymous arrays; walk through them.
        Value::Array(items) => {
            for item in items {
                project_expression(Some(item), tokens, projection);
            }
        }
        Value::Object(_) => project_expression_node(expression, tokens, projection),
        other => projection.note_unmapped(format!("expression:<{}>", json_type_name(other))),
    }
}

fn project_expression_node(
    node: &Value,
    tokens: &mut Vec<EnvelopeToken>,
    projection: &mut Projection,
) {
    let node_type = node.get("type").and_then(Value::as_str);
    match node_type {
        // The `|` separators are NOT synthesized here — each alternative after the first carries
        // its own literal `"|"`, and the walk emits it where arm 2 actually stores it. See the
        // `Value::String` arm of `project_expression`.
        Some("alternation") => {
            for alternative in optional_list(node.get("alternatives")) {
                project_expression(Some(alternative), tokens, projection);
            }
        }
        Some("sequence") => {
            for element in optional_list(node.get("elements")) {
                project_expression(Some(element), tokens, projection);
            }
        }
        // `@30% a`: arm 1 emits the weight, digits only, in front of the alternative.
        Some("weighted") => {
            match node.get("weight").and_then(Value::as_str) {
                Some(weight) => tokens.push(EnvelopeToken::new(
                    "probability",
                    json!(weight.trim_matches(['@', '%'])),
                )),
                None => projection.note_unmapped("weighted:missing_weight".to_string()),
            }
            project_expression(node.get("sequence"), tokens, projection);
        }
        Some("non_terminal") => match node.pointer("/name/name").and_then(Value::as_str) {
            Some(name) => tokens.push(EnvelopeToken::new("rule_reference", json!(name))),
            None => projection.note_unmapped("non_terminal:missing_name".to_string()),
        },
        Some("quantified") => {
            project_expression(node.get("element"), tokens, projection);
            project_quantifier(node.get("quantifier"), tokens, projection);
        }
        Some("grouped") => {
            tokens.push(EnvelopeToken::new("group_open", json!("(")));
            project_expression(node.get("expression"), tokens, projection);
            tokens.push(EnvelopeToken::new("group_close", json!(")")));
        }
        // `[ a ]` is `( a )?`: arm 1 lowers it to those tokens.
        Some("optional") => {
            tokens.push(EnvelopeToken::new("group_open", json!("(")));
            project_expression(node.get("expression"), tokens, projection);
            tokens.push(EnvelopeToken::new("group_close", json!(")")));
            tokens.push(EnvelopeToken::new("operator", json!("?")));
        }
        Some("lookahead") => {
            // Arm 1 emits the operator BEFORE its operand (`anchor !quantifier` becomes
            // `["rule_reference","anchor"], ["operator","!"], ["rule_reference","quantifier"]`).
            match node.get("operator").and_then(Value::as_str) {
                Some(operator) => tokens.push(EnvelopeToken::new("operator", json!(operator))),
                None => projection.note_unmapped("lookahead:missing_operator".to_string()),
            }
            project_expression(node.get("expression"), tokens, projection);
        }
        Some("quoted_string") => {
            // Arm 2 keeps the source delimiters and the source escapes; arm 1 strips the former
            // and decodes the latter. Normalizing here — through arm 1's OWN decoder — is what
            // keeps a representational difference from reading as a divergence.
            match node.get("value").and_then(Value::as_str) {
                Some(literal) => tokens.push(EnvelopeToken::new(
                    "quoted_string",
                    json!(decode_quoted_source_literal(literal)),
                )),
                None => projection.note_unmapped("quoted_string:missing_value".to_string()),
            }
        }
        Some("raw_string") => match node.get("value").and_then(Value::as_str) {
            // `r"…"`: no escape processing in either arm. Arm 2 keeps the source delimiters.
            Some(literal) => {
                let body = literal
                    .strip_prefix("r\"")
                    .and_then(|rest| rest.strip_suffix('"'))
                    .unwrap_or(literal);
                tokens.push(EnvelopeToken::new("quoted_string", json!(body)));
            }
            None => projection.note_unmapped("raw_string:missing_value".to_string()),
        },
        Some("regex") => match node.get("pattern").and_then(Value::as_str) {
            Some(pattern) => tokens.push(EnvelopeToken::new("regex", json!(pattern))),
            None => projection.note_unmapped("regex:missing_pattern".to_string()),
        },
        Some("inline_semantic_annotation") => {
            let kind = inline_annotation_kind(tokens);
            project_semantic_annotation(node, kind, tokens, projection);
        }
        // A PER-BRANCH return annotation: `a := x -> $1 | y -> $2` puts one `->` inside each
        // alternative, so it reaches the walk through the expression rather than through
        // `rule_definition.return_annotation`. Arm 1 emits it inline at exactly this position.
        Some("return_annotation") => project_return_annotation(node, tokens, projection),
        Some("line_comment") | Some("block_comment") | Some("whitespace") => {}
        Some(other) => projection.note_unmapped(format!("expression:{}", other)),
        None => projection.note_unmapped("expression:<untyped>".to_string()),
    }
}

fn project_quantifier(
    quantifier: Option<&Value>,
    tokens: &mut Vec<EnvelopeToken>,
    projection: &mut Projection,
) {
    let Some(quantifier) = optional_node(quantifier) else {
        return;
    };
    match quantifier.get("type").and_then(Value::as_str) {
        Some("simple_quantifier") => match quantifier.get("symbol").and_then(Value::as_str) {
            Some(symbol) => tokens.push(EnvelopeToken::new("operator", json!(symbol))),
            None => projection.note_unmapped("simple_quantifier:missing_symbol".to_string()),
        },
        // `{n}`, `{n,}`, `{,m}`, `{n,m}`: arm 1 emits the text between the braces as one token.
        Some("bounded_quantifier") => {
            let bound = |name: &str| {
                quantifier
                    .pointer(&format!("/bounds/{name}"))
                    .and_then(Value::as_str)
            };
            let text = match quantifier.pointer("/bounds/type").and_then(Value::as_str) {
                Some("exact") => bound("count").map(str::to_string),
                Some("minimum") => bound("count").map(|count| format!("{count},")),
                Some("maximum") => bound("count").map(|count| format!(",{count}")),
                Some("range") => bound("min")
                    .zip(bound("max"))
                    .map(|(min, max)| format!("{min},{max}")),
                _ => None,
            };
            match text {
                Some(text) => tokens.push(EnvelopeToken::new("quantifier", json!(text))),
                None => projection.note_unmapped("bounded_quantifier:missing_bounds".to_string()),
            }
        }
        other => projection.note_unmapped(format!("quantifier:{}", other.unwrap_or("<untyped>"))),
    }
}

fn project_return_annotation(
    return_annotation: &Value,
    tokens: &mut Vec<EnvelopeToken>,
    projection: &mut Projection,
) {
    let Some(template) = return_annotation.get("template").and_then(Value::as_str) else {
        projection.note_unmapped("return_annotation:missing_template".to_string());
        return;
    };
    // Arm 2 hands back the source text, comments included. Arm 1's own reader cuts them and names the kind, so one
    // implementation decides both.
    match crate::ebnf_frontend::read_return_template(&without_blanks_at_line_ends(template)) {
        Ok((kind, text)) => tokens.push(EnvelopeToken::new(kind, json!(text))),
        Err(_) => projection.note_unmapped("return_annotation:unreadable_template".to_string()),
    }
}

/// The text as arm 1 holds one that spans lines: it reads a rule line by line and cuts the white space at the end of each.
fn without_blanks_at_line_ends(text: &str) -> String {
    text.lines().map(str::trim_end).collect::<Vec<_>>().join("\n")
}

/// Strip arm 2's retained source delimiters and decode the escapes, using the hand-written
/// frontend's OWN decoder so the two arms cannot disagree through two implementations of the
/// same rule.
fn decode_quoted_source_literal(literal: &str) -> String {
    let mut chars = literal.chars();
    let opening = chars.next();
    let body = match opening {
        Some(quote @ ('"' | '\'')) => literal
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
            .unwrap_or(literal),
        _ => literal,
    };
    crate::ebnf_frontend::decode_quoted_literal_body(body)
}

/// Read an optional node that the shaped AST may serialize either as the node itself or — when
/// the `?` optional did not match — as an empty array.
fn optional_node(value: Option<&Value>) -> Option<&Value> {
    match value {
        Some(Value::Array(items)) => items.first(),
        Some(Value::Null) | None => None,
        other => other,
    }
}

fn optional_list(value: Option<&Value>) -> Vec<&Value> {
    match value {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(Value::Null) | None => Vec::new(),
        Some(single) => vec![single],
    }
}

fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Read the hand-written frontend's `raw_ast` envelope into the comparison form.
pub fn read_arm1_envelope(raw_ast_envelope: &Value) -> Vec<RuleEnvelope> {
    raw_ast_envelope
        .get("raw_ast")
        .and_then(Value::as_array)
        .map(|rules| rules.iter().map(RuleEnvelope::from_arm1).collect())
        .unwrap_or_default()
}

/// Diff the two arms and produce the located, counted verdict.
pub fn diff_envelopes(
    grammar: &str,
    arm1: &[RuleEnvelope],
    projection: &Projection,
) -> DifferentialReport {
    let arm2 = &projection.rules;
    let arm1_names: Vec<Option<&String>> = arm1.iter().map(|rule| rule.name.as_ref()).collect();
    let arm2_names: Vec<Option<&String>> = arm2.iter().map(|rule| rule.name.as_ref()).collect();
    // Read once per comparison, not per token: the cap is a reporting knob, and re-reading the
    // environment inside the loop would make the instrument's cost depend on the divergence count.
    let divergence_cap = reported_divergence_cap();

    let mut report = DifferentialReport {
        grammar: grammar.to_string(),
        arm1_rules: arm1.len(),
        arm2_rules: arm2.len(),
        rule_name_sequence_identical: arm1_names == arm2_names,
        tokens_compared: 0,
        token_matches: 0,
        payload_divergences: 0,
        kind_divergences: 0,
        tokens_unverified: 0,
        divergences: Vec::new(),
        divergence_total: 0,
        unmapped_arm2_constructs: projection.unmapped.clone(),
        skipped_non_rule_elements: projection.skipped_non_rule_elements,
        unresolved_include_directives: projection.unresolved_include_directives,
        // Recomputed once every count is final, immediately before the report is returned.
        is_envelope_equivalent: false,
    };

    // Both arms emit rules in source order, so index pairing is correct exactly when the name
    // sequences agree — which the report states either way.
    for rule_index in 0..arm1.len().max(arm2.len()) {
        let left = arm1.get(rule_index);
        let right = arm2.get(rule_index);
        let rule_name = left
            .and_then(|rule| rule.name.clone())
            .or_else(|| right.and_then(|rule| rule.name.clone()));

        let empty: Vec<EnvelopeToken> = Vec::new();
        let left_tokens = left.map(|rule| &rule.tokens).unwrap_or(&empty);
        let right_tokens = right.map(|rule| &rule.tokens).unwrap_or(&empty);

        let mut diverged = false;
        for token_index in 0..left_tokens.len().max(right_tokens.len()) {
            let arm1_token = left_tokens.get(token_index);
            let arm2_token = right_tokens.get(token_index);

            // One inserted or dropped token desynchronizes every position after it. Counting
            // those as disagreement would inflate the gap; counting them as agreement would
            // hide it. They are UNVERIFIED, and reported under their own name.
            if diverged {
                report.tokens_unverified += 1;
                continue;
            }

            let comparison = compare_tokens(arm1_token, arm2_token);
            report.tokens_compared += 1;
            match comparison {
                TokenComparison::Match => report.token_matches += 1,
                TokenComparison::PayloadDivergence => report.payload_divergences += 1,
                TokenComparison::KindDivergence => {
                    report.kind_divergences += 1;
                    // A payload disagreement is local; a KIND disagreement means the two token
                    // streams have parted company, so nothing after it can be trusted.
                    diverged = true;
                }
            }

            if matches!(
                comparison,
                TokenComparison::PayloadDivergence | TokenComparison::KindDivergence
            ) {
                report.divergence_total += 1;
                if report.divergences.len() < divergence_cap {
                    report.divergences.push(Divergence {
                        rule_index,
                        rule_name: rule_name.clone(),
                        token_index,
                        comparison,
                        arm1: arm1_token.cloned(),
                        arm2: arm2_token.cloned(),
                    });
                }
            }
        }
    }

    report.is_envelope_equivalent = report.compute_envelope_equivalence();
    report
}

fn compare_tokens(arm1: Option<&EnvelopeToken>, arm2: Option<&EnvelopeToken>) -> TokenComparison {
    let (Some(arm1), Some(arm2)) = (arm1, arm2) else {
        return TokenComparison::KindDivergence;
    };
    if arm1.kind != arm2.kind {
        return TokenComparison::KindDivergence;
    }
    if canonical_payload(&arm1.kind, &arm1.payload) == canonical_payload(&arm2.kind, &arm2.payload) {
        TokenComparison::Match
    } else {
        TokenComparison::PayloadDivergence
    }
}

/// Normalize a payload to the form both arms can be held to. One kind needs it: arm 1 keeps the white space between the
/// braces of a quantifier, `{ 2 , 3 }`, and arm 2 hands back the bounds. An annotation's payload needed it until
/// 2026-12-16, when arm 2 handed back the interior of a `{ … }` and dropped its braces; both arms give the source text now.
fn canonical_payload(kind: &str, payload: &Value) -> Value {
    match payload.as_str() {
        Some(text) if kind == "quantifier" => {
            json!(text.split_whitespace().collect::<String>())
        }
        _ => payload.clone(),
    }
}

// ---------------------------------------------------------------------------------------------
// Ground truth
// ---------------------------------------------------------------------------------------------

/// The POSITIVE control: a synthetic grammar that writes every construct the projection maps: the annotation lines above
/// a rule in both kinds, one of them over several lines and with brackets and a comment mark inside quoted strings; an
/// annotation at the start of an alternative and one inside a sequence; weights; alternation, grouping and the optional
/// `[ … ]`; every quantifier form; both lookaheads; quoted strings of both delimiters, an escape and a raw string; regular
/// expressions with a class that holds a `/`, one followed by a word of option letters and one that starts with a blank;
/// and all three kinds of return annotation, one with a bare word.
///
/// Both arms MUST project this to an exactly-identical envelope. If they do not, the PROJECTION
/// is wrong and every number this module produces is meaningless — so the instrument refuses.
pub fn positive_control_grammar() -> &'static str {
    concat!(
        "@entry: true\n",
        "control_root := control_alternatives control_terminals\n",
        "    -> {type: \"control_root\", head: $1[$2], # a comment, {\n",
        "        tail: ($2*).x, bar: \"|\",  \n",
        "        kind: bare}\n",
        "\n",
        "@note: { rows: [ { a: \"]\" },\n",
        "  { b: '}' }\n",
        "] }\n",
        "[>! /[^/a-z]/, \"x\" ]\n",
        "@other: plain text # no comment\n",
        "control_alternatives := (control_atom | \"literal\" | 'single')* control_atom{0,4}\n",
        "    -> [$1*, $2]\n",
        "\n",
        "control_terminals := /[a-z]+/ simple !control_atom \"esc\\\\aped\"? / +/ /[^/]/ r\"ra\\w\" &control_atom\n",
        "    -> $1\n",
        "@kept: above_the_rule_below\n",
        "simple := @at_start: \"a # b\" control_atom{2} @inside: { k: v } control_atom{2,} control_atom{,3}\n",
        "    | [ control_atom ] control_atom+ control_atom?\n",
        "\n",
        "weighted_choice := @30% simple | @70% ( @50% simple | @50 control_atom )\n",
        "\n",
        "control_atom := \"atom\"\n",
        "    -> $1\n",
    )
}

/// The NEGATIVE control: the index of the arm-1 token the differ must be shown to catch when it
/// is mutated. Token 2 of rule 0 is `["rule_reference", "control_alternatives"]`.
pub const NEGATIVE_CONTROL_RULE_INDEX: usize = 0;
/// The token index mutated by [`negative_control_mutation`].
pub const NEGATIVE_CONTROL_TOKEN_INDEX: usize = 2;

/// Plant one payload divergence in a copy of arm 1's envelope. The differ MUST report exactly
/// one divergence, at exactly [`NEGATIVE_CONTROL_RULE_INDEX`]/[`NEGATIVE_CONTROL_TOKEN_INDEX`].
/// A clean verdict here means the differ is blind and its parity claims are worthless.
pub fn negative_control_mutation(arm1: &[RuleEnvelope]) -> Vec<RuleEnvelope> {
    let mut mutated = arm1.to_vec();
    if let Some(token) = mutated
        .get_mut(NEGATIVE_CONTROL_RULE_INDEX)
        .and_then(|rule| rule.tokens.get_mut(NEGATIVE_CONTROL_TOKEN_INDEX))
    {
        token.payload = json!("a_name_no_arm_produces");
    }
    mutated
}

/// The outcome of the two ground-truth controls.
#[derive(Debug, Clone, Serialize)]
pub struct GroundTruthOutcome {
    pub positive_control_report: DifferentialReport,
    pub negative_control_divergences: usize,
}

/// Run both controls against the LIVE arms and refuse on either miss.
///
/// `arm1_envelope` and `arm2_ast` must be the two arms' output for
/// [`positive_control_grammar`]. Returns `Err` with the reason when a control fails — the caller
/// is expected to abort rather than publish numbers from an unvalidated instrument.
pub fn run_ground_truth_controls(
    arm1_envelope: &Value,
    arm2_ast: &Value,
) -> Result<GroundTruthOutcome, String> {
    let arm1 = read_arm1_envelope(arm1_envelope);
    if arm1.is_empty() {
        return Err("positive control: arm 1 produced no rules".to_string());
    }

    let projection = project_meta_parser_ast(arm2_ast);
    let positive = diff_envelopes("<positive-control>", &arm1, &projection);
    if !positive.is_envelope_equivalent {
        return Err(format!(
            "POSITIVE CONTROL FAILED — the projection does not reproduce arm 1 on a grammar it \
             must: {} kind divergence(s), {} payload divergence(s), {} unverified token(s), \
             unmapped {:?}, rule-name sequences identical: {}. First divergence: {}",
            positive.kind_divergences,
            positive.payload_divergences,
            positive.tokens_unverified,
            positive.unmapped_arm2_constructs,
            positive.rule_name_sequence_identical,
            positive
                .divergences
                .first()
                .map(|divergence| format!("{:?}", divergence))
                .unwrap_or_else(|| "<none recorded>".to_string()),
        ));
    }

    let mutated = negative_control_mutation(&arm1);
    let negative = diff_envelopes("<negative-control>", &mutated, &projection);
    if negative.divergence_total != 1 {
        return Err(format!(
            "NEGATIVE CONTROL FAILED — a planted divergence must be caught exactly once, but the \
             differ reported {}. A differ that cannot see a known defect cannot certify parity.",
            negative.divergence_total
        ));
    }
    let located = negative
        .divergences
        .first()
        .map(|divergence| {
            divergence.rule_index == NEGATIVE_CONTROL_RULE_INDEX
                && divergence.token_index == NEGATIVE_CONTROL_TOKEN_INDEX
        })
        .unwrap_or(false);
    if !located {
        return Err(format!(
            "NEGATIVE CONTROL FAILED — the planted divergence was reported at the wrong place: \
             expected rule {} token {}, got {:?}.",
            NEGATIVE_CONTROL_RULE_INDEX, NEGATIVE_CONTROL_TOKEN_INDEX, negative.divergences,
        ));
    }

    Ok(GroundTruthOutcome {
        positive_control_report: positive,
        negative_control_divergences: negative.divergence_total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal arm-2 AST: one rule `a := b -> $1`.
    fn arm2_single_rule() -> Value {
        json!({
            "rule_name": "grammar_file",
            "content": {"Json": {"type": "grammar_file", "elements": [
                {"type": "grammar_rule", "annotations": [], "rule": {
                    "type": "rule_definition",
                    "name": {"type": "rule_name", "name": "a"},
                    "operator": {"type": "rule_operator", "symbol": ":="},
                    "expression": {"type": "alternation", "alternatives": [
                        {"type": "sequence", "elements": [
                            {"type": "non_terminal", "name": {"type": "rule_name", "name": "b"}}
                        ]}
                    ]},
                    "return_annotation": {"type": "return_annotation", "template": " $1"}
                }}
            ]}}
        })
    }

    fn arm1_single_rule() -> Value {
        json!({"raw_ast": [[["rule", "a"], ["rule_reference", "b"], ["return_scalar", "$1"]]]})
    }

    #[test]
    fn projects_a_single_rule_into_the_arm1_envelope() {
        let projection = project_meta_parser_ast(&arm2_single_rule());
        assert!(projection.unmapped.is_empty(), "{:?}", projection.unmapped);
        assert_eq!(projection.rules.len(), 1);
        let tokens = &projection.rules[0].tokens;
        assert_eq!(tokens[0], EnvelopeToken::new("rule", json!("a")));
        assert_eq!(tokens[1], EnvelopeToken::new("rule_reference", json!("b")));
        assert_eq!(tokens[2], EnvelopeToken::new("return_scalar", json!("$1")));
    }

    #[test]
    fn a_matching_pair_reports_envelope_equivalence() {
        let arm1 = read_arm1_envelope(&arm1_single_rule());
        let projection = project_meta_parser_ast(&arm2_single_rule());
        let report = diff_envelopes("fixture", &arm1, &projection);
        assert!(report.is_envelope_equivalent, "{:?}", report.divergences);
        assert_eq!(report.tokens_compared, 3);
        assert_eq!(report.token_matches, 3);
        assert_eq!(report.agreement_ratio(), Some(1.0));
    }

    #[test]
    fn a_renamed_reference_is_located_as_a_payload_divergence() {
        let arm1 = read_arm1_envelope(&json!({
            "raw_ast": [[["rule", "a"], ["rule_reference", "DIFFERENT"], ["return_scalar", "$1"]]]
        }));
        let projection = project_meta_parser_ast(&arm2_single_rule());
        let report = diff_envelopes("fixture", &arm1, &projection);
        assert!(!report.is_envelope_equivalent);
        assert_eq!(report.divergence_total, 1);
        assert_eq!(report.payload_divergences, 1);
        let divergence = &report.divergences[0];
        assert_eq!(divergence.token_index, 1);
        assert_eq!(divergence.comparison, TokenComparison::PayloadDivergence);
    }

    #[test]
    fn a_kind_divergence_stops_the_rule_and_marks_the_rest_unverified() {
        // Arm 1 has an extra leading reference, so every later position is shifted.
        let arm1 = read_arm1_envelope(&json!({
            "raw_ast": [[
                ["rule", "a"], ["quoted_string", "x"], ["rule_reference", "b"],
                ["return_scalar", "$1"]
            ]]
        }));
        let projection = project_meta_parser_ast(&arm2_single_rule());
        let report = diff_envelopes("fixture", &arm1, &projection);
        assert_eq!(report.kind_divergences, 1);
        assert_eq!(report.tokens_unverified, 2);
        // The shifted tail is counted as unverified, NOT as agreement.
        assert_eq!(report.tokens_compared, 2);
    }

    #[test]
    fn an_unmapped_construct_defeats_equivalence_instead_of_being_dropped() {
        let mut ast = arm2_single_rule();
        ast["content"]["Json"]["elements"][0]["rule"]["expression"]["alternatives"][0]["elements"]
            [0] = json!({"type": "a_construct_nobody_mapped"});
        let projection = project_meta_parser_ast(&ast);
        assert_eq!(
            projection
                .unmapped
                .get("expression:a_construct_nobody_mapped"),
            Some(&1)
        );
        let arm1 = read_arm1_envelope(&arm1_single_rule());
        let report = diff_envelopes("fixture", &arm1, &projection);
        assert!(!report.is_envelope_equivalent);
    }

    #[test]
    fn quoted_literals_are_normalized_through_arm1s_own_decoder() {
        assert_eq!(decode_quoted_source_literal("\"|\""), "|");
        assert_eq!(decode_quoted_source_literal("'->'"), "->");
        // `"\\Q"` in source is backslash + Q after decoding — the exact shape arm 1 emits.
        assert_eq!(decode_quoted_source_literal("\"\\\\Q\""), "\\Q");
        assert_eq!(decode_quoted_source_literal("\"a\\nb\""), "a\nb");
    }

    #[test]
    fn the_negative_control_mutation_is_caught_exactly_once() {
        let arm1 = read_arm1_envelope(&json!({
            "raw_ast": [[["rule", "a"], ["rule_reference", "b"], ["rule_reference", "c"]]]
        }));
        let projection = Projection {
            rules: arm1.clone(),
            ..Projection::default()
        };
        let mutated = negative_control_mutation(&arm1);
        let report = diff_envelopes("fixture", &mutated, &projection);
        assert_eq!(report.divergence_total, 1);
        assert_eq!(
            report.divergences[0].token_index,
            NEGATIVE_CONTROL_TOKEN_INDEX
        );
    }

    /// Regression pin. `a := x -> $1 | y -> $2` stores branch x's `->` at the HEAD of the next
    /// alternative, ahead of the `|`. Synthesizing the separator between alternatives instead of
    /// projecting the one arm 2 carries put every such rule one token out of step — measured at
    /// ~100 false divergences across the tracked grammars, including all 37 in `vhdl.ebnf`.
    #[test]
    fn a_per_branch_return_annotation_is_projected_before_its_separator() {
        let ast = json!({
            "content": {"Json": {"type": "grammar_file", "elements": [
                {"type": "grammar_rule", "annotations": [], "rule": {
                    "type": "rule_definition",
                    "name": {"type": "rule_name", "name": "a"},
                    "expression": {"type": "alternation", "alternatives": [
                        {"type": "sequence", "elements": [
                            {"type": "non_terminal", "name": {"type": "rule_name", "name": "x"}}
                        ]},
                        [
                            {"type": "return_annotation", "template": " $1 "},
                            "|",
                            {"type": "sequence", "elements": [
                                {"type": "non_terminal", "name": {"type": "rule_name", "name": "y"}}
                            ]}
                        ]
                    ]},
                    "return_annotation": {"type": "return_annotation", "template": " $2"}
                }}
            ]}}
        });
        let projection = project_meta_parser_ast(&ast);
        let kinds: Vec<&str> = projection.rules[0]
            .tokens
            .iter()
            .map(|token| token.kind.as_str())
            .collect();
        assert_eq!(
            kinds,
            vec![
                "rule",
                "rule_reference",
                "return_scalar",
                "operator",
                "rule_reference",
                "return_scalar",
            ]
        );

        // The same order arm 1 emits — so the pair must compare clean.
        let arm1 = read_arm1_envelope(&json!({"raw_ast": [[
            ["rule", "a"], ["rule_reference", "x"], ["return_scalar", "$1"],
            ["operator", "|"], ["rule_reference", "y"], ["return_scalar", "$2"]
        ]]}));
        assert!(diff_envelopes("fixture", &arm1, &projection).is_envelope_equivalent);
    }

    /// Both arms give an annotation's payload as source text: brackets, inner line ends and order count. Only the white
    /// space inside the braces of a quantifier does not.
    #[test]
    fn a_payload_is_compared_as_the_source_text() {
        let kind = "semantic_annotation";
        let braced = json!(["profile_alias", "{ \"2017\": sv_2017 }"]);
        let bare = json!(["profile_alias", "\"2017\": sv_2017"]);
        assert_ne!(canonical_payload(kind, &braced), canonical_payload(kind, &bare));
        assert_eq!(
            canonical_payload("quantifier", &json!("2 , 3")),
            canonical_payload("quantifier", &json!("2,3"))
        );
    }

    /// The annotation lines above a rule: arm 1 emits the `@` lines first, then the `[> … ]` lines.
    #[test]
    fn the_two_kinds_of_annotation_line_are_projected_in_arm1s_order() {
        let mut ast = arm2_single_rule();
        ast["content"]["Json"]["elements"][0]["annotations"] = json!([
            {"type": "lexical_annotation", "operator": "[>!", "items": [
                {"type": "regex", "pattern": "[^/a-z]"},
                [{"type": "quoted_string", "value": "\"\\n\"", "quote_style": "double"}]
            ]},
            {"type": "semantic_annotation", "name": {"type": "annotation_key", "name": "note"},
             "value": " { a: 1,  \n  b: 2 } "}
        ]);
        let projection = project_meta_parser_ast(&ast);
        assert!(projection.unmapped.is_empty(), "{:?}", projection.unmapped);
        let tokens = &projection.rules[0].tokens;
        assert_eq!(
            tokens[1],
            EnvelopeToken::new("semantic_annotation", json!(["note", "{ a: 1,\n  b: 2 }"]))
        );
        assert_eq!(
            tokens[2],
            EnvelopeToken::new(
                "lexical_annotation",
                json!({"polarity": "forbid", "items": [
                    {"kind": "regex", "value": "[^/a-z]"},
                    {"kind": "literal", "value": "\n"}
                ]})
            )
        );
    }

    /// An annotation inside a body gets its kind from its place, as arm 1 decides it.
    #[test]
    fn an_annotation_inside_a_body_is_named_by_its_place() {
        let word = || EnvelopeToken::new("rule_reference", json!("a"));
        let bar = || EnvelopeToken::new("operator", json!("|"));
        let open = || EnvelopeToken::new("group_open", json!("("));
        let rule = || EnvelopeToken::new("rule", json!("r"));
        assert_eq!(inline_annotation_kind(&[rule()]), "semantic_annotation_inline");
        assert_eq!(
            inline_annotation_kind(&[rule(), word()]),
            "semantic_annotation_mid_sequence"
        );
        assert_eq!(
            inline_annotation_kind(&[rule(), word(), bar()]),
            "semantic_annotation_inline"
        );
        assert_eq!(
            inline_annotation_kind(&[rule(), open(), word(), bar()]),
            "semantic_annotation_mid_sequence"
        );
    }

    #[test]
    fn an_absent_optional_serialized_as_an_empty_array_reads_as_absent() {
        assert!(optional_node(Some(&json!([]))).is_none());
        assert!(optional_node(Some(&json!(null))).is_none());
        assert_eq!(
            optional_node(Some(&json!({"type": "x"}))),
            Some(&json!({"type": "x"}))
        );
    }
}
