use super::{Annotations, SemanticAnnotation, UnifiedSemanticAST};
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticDirectiveCapability {
    ParsedOnly,
    ParsedAndValidated,
    ParserSteering,
    StimuliSteering,
    ParserAndStimuliSteering,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticDeterministicGroupHint {
    pub enabled: bool,
    pub group: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticAssociativity {
    Left,
    Right,
    NonAssoc,
}

impl SemanticAssociativity {
    pub fn as_str(self) -> &'static str {
        match self {
            SemanticAssociativity::Left => "left",
            SemanticAssociativity::Right => "right",
            SemanticAssociativity::NonAssoc => "nonassoc",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let normalized = strip_optional_quotes(value).to_ascii_lowercase();
        match normalized.as_str() {
            "left" => Some(SemanticAssociativity::Left),
            "right" => Some(SemanticAssociativity::Right),
            "nonassoc" | "non_assoc" | "non-assoc" | "none" => {
                Some(SemanticAssociativity::NonAssoc)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticBranchPolicy {
    LongestMatch,
    Ordered,
    PriorityFirst,
}

impl SemanticBranchPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            SemanticBranchPolicy::LongestMatch => "longest_match",
            SemanticBranchPolicy::Ordered => "ordered",
            SemanticBranchPolicy::PriorityFirst => "priority_first",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let normalized = strip_optional_quotes(value).to_ascii_lowercase();
        match normalized.as_str() {
            "longest_match" | "longest" | "max_consumed" => {
                Some(SemanticBranchPolicy::LongestMatch)
            }
            "ordered" | "first" | "first_match" => Some(SemanticBranchPolicy::Ordered),
            "priority_first" | "priority" => Some(SemanticBranchPolicy::PriorityFirst),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticTokenClass {
    Identifier,
    Integer,
    Float,
    Boolean,
    Whitespace,
    Hexadecimal,
    Binary,
    Word,
    Alnum,
    Lower,
    Upper,
    PrintableAscii,
}

impl SemanticTokenClass {
    pub fn as_str(self) -> &'static str {
        match self {
            SemanticTokenClass::Identifier => "identifier",
            SemanticTokenClass::Integer => "integer",
            SemanticTokenClass::Float => "float",
            SemanticTokenClass::Boolean => "boolean",
            SemanticTokenClass::Whitespace => "whitespace",
            SemanticTokenClass::Hexadecimal => "hexadecimal",
            SemanticTokenClass::Binary => "binary",
            SemanticTokenClass::Word => "word",
            SemanticTokenClass::Alnum => "alnum",
            SemanticTokenClass::Lower => "lower",
            SemanticTokenClass::Upper => "upper",
            SemanticTokenClass::PrintableAscii => "printable_ascii",
        }
    }

    pub fn regex_pattern(self) -> &'static str {
        match self {
            SemanticTokenClass::Identifier => r"[A-Za-z_][A-Za-z0-9_]*",
            SemanticTokenClass::Integer => r"[+-]?[0-9]+",
            SemanticTokenClass::Float => r"[+-]?(?:[0-9]+\.[0-9]+|[0-9]+)",
            SemanticTokenClass::Boolean => r"(?:true|false)",
            SemanticTokenClass::Whitespace => r"[ \t\r\n]+",
            SemanticTokenClass::Hexadecimal => r"(?:0[xX][0-9A-Fa-f]+|[0-9A-Fa-f]+)",
            SemanticTokenClass::Binary => r"(?:0[bB][01]+|[01]+)",
            SemanticTokenClass::Word => r"[A-Za-z0-9_]+",
            SemanticTokenClass::Alnum => r"[A-Za-z0-9]+",
            SemanticTokenClass::Lower => r"[a-z]+",
            SemanticTokenClass::Upper => r"[A-Z]+",
            SemanticTokenClass::PrintableAscii => r"[ -~]+",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let normalized = strip_optional_quotes(value).to_ascii_lowercase();
        match normalized.as_str() {
            "identifier" | "ident" | "name" => Some(SemanticTokenClass::Identifier),
            "integer" | "int" | "signed_int" => Some(SemanticTokenClass::Integer),
            "float" | "number" | "decimal" => Some(SemanticTokenClass::Float),
            "boolean" | "bool" => Some(SemanticTokenClass::Boolean),
            "whitespace" | "ws" | "space" => Some(SemanticTokenClass::Whitespace),
            "hex" | "hexadecimal" => Some(SemanticTokenClass::Hexadecimal),
            "bin" | "binary" => Some(SemanticTokenClass::Binary),
            "word" => Some(SemanticTokenClass::Word),
            "alnum" | "alphanumeric" => Some(SemanticTokenClass::Alnum),
            "lower" | "lower_alpha" | "lowercase" => Some(SemanticTokenClass::Lower),
            "upper" | "upper_alpha" | "uppercase" => Some(SemanticTokenClass::Upper),
            "printable" | "ascii_printable" => Some(SemanticTokenClass::PrintableAscii),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SemanticValueConstraints {
    pub enum_values: Vec<String>,
    pub regex_pattern: Option<String>,
    pub min_numeric: Option<f64>,
    pub max_numeric: Option<f64>,
    pub min_len: Option<usize>,
    pub max_len: Option<usize>,
}

impl SemanticValueConstraints {
    pub fn is_empty(&self) -> bool {
        self.enum_values.is_empty()
            && self.regex_pattern.is_none()
            && self.min_numeric.is_none()
            && self.max_numeric.is_none()
            && self.min_len.is_none()
            && self.max_len.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticDirectiveSpec {
    pub name: &'static str,
    pub capability: SemanticDirectiveCapability,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnknownSemanticDirectivePolicy {
    Ignore,
    #[default]
    Warn,
    Strict,
}

impl UnknownSemanticDirectivePolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            UnknownSemanticDirectivePolicy::Ignore => "ignore",
            UnknownSemanticDirectivePolicy::Warn => "warn",
            UnknownSemanticDirectivePolicy::Strict => "strict",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let normalized = value.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "ignore" => Some(UnknownSemanticDirectivePolicy::Ignore),
            "warn" | "warning" => Some(UnknownSemanticDirectivePolicy::Warn),
            "strict" | "error" => Some(UnknownSemanticDirectivePolicy::Strict),
            _ => None,
        }
    }
}

const DIRECTIVES: &[SemanticDirectiveSpec] = &[
    // Tier-4 steering path today.
    SemanticDirectiveSpec {
        name: "transform",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    // Parsed/validated metadata directives.
    SemanticDirectiveSpec {
        name: "type",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    SemanticDirectiveSpec {
        name: "category",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    SemanticDirectiveSpec {
        name: "effect",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    SemanticDirectiveSpec {
        name: "deprecated",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    // Planned steering directives (registry-first, steering rollout follows).
    SemanticDirectiveSpec {
        name: "sample",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "precedence",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "associativity",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "priority",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "weight",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "branch_policy",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "recover",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "recover_budget",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    SemanticDirectiveSpec {
        name: "recover_parse_budget",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    SemanticDirectiveSpec {
        name: "recover_global_budget",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    SemanticDirectiveSpec {
        name: "sync",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "panic_until",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "range",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "enum",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "regex",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "len",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "constraint",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "requires",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "implies",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "token_class",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "charset",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "pattern",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "coverage_target",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "critical_path",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "invalid_case",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "negative",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "seed_group",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "deterministic_group",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "profiles",
        capability: SemanticDirectiveCapability::ParserAndStimuliSteering,
    },
    // Semantic-runtime scaffold directives (parsed/validated now, execution follows).
    SemanticDirectiveSpec {
        name: "emit_fact",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    SemanticDirectiveSpec {
        name: "open_scope",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    SemanticDirectiveSpec {
        name: "close_scope",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    SemanticDirectiveSpec {
        name: "predicate",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
    // `STIMULI-SIGNOFF.13.4`: the generation-side duals of `@emit_fact` /
    // `@predicate` — declarative store emission + store gating that binds at
    // GENERATION time only (for cross-referential constraints whose
    // parse-time evaluation is unsound, e.g. forward references). Compiled by
    // the stimuli generator's `compute_store_aware_gen_directives`; never
    // serialized into parser artifacts.
    SemanticDirectiveSpec {
        name: "gen_emit_fact",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "gen_predicate",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    // Literal-oriented generation hint directives.
    SemanticDirectiveSpec {
        name: "literal",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    SemanticDirectiveSpec {
        name: "example",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    // `WS-DIRECTIVE.2`: grammar-level layout policy — whether the generated
    // parser auto-skips layout before terminals / regex tokens and consumes
    // trailing layout. Compiled by `semantic_runtime::compile_layout_sensitivity`;
    // steers parser codegen (and the parse-harness interpreter), not stimuli.
    SemanticDirectiveSpec {
        name: "whitespace_sensitive",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `ENGINE-UNIVERSAL-SERVICES.129`: grammar-level white space: which characters the layout skipper takes
    // between tokens, by name, as the language's standard lists them. Compiled by
    // `semantic_runtime::compile_layout_whitespace`; steers parser codegen and the parse-harness interpreter.
    SemanticDirectiveSpec {
        name: "whitespace_characters",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `DEFAULT-PROFILE.2`: grammar-level default dialect profile — the
    // profile an UNSPECIFIED requested profile resolves to (e.g. regex →
    // `pcre2`). Compiled by `semantic_runtime::compile_default_profile`;
    // burned into the generated parser's constructor/`set_grammar_profile`
    // and consulted by the generation-side profile filter and the
    // parse-harness interpreter.
    SemanticDirectiveSpec {
        name: "default_profile",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `QUANT-PLUS-ITER.2`: the grammar's ENTRY RULE (start symbol) — declared by
    // attaching `@entry: true` to the rule itself. Compiled by
    // `semantic_runtime::compile_entry_rule`, which returns the ATTACHMENT rule
    // name; the grammar-load chokepoint then normalizes `rule_order` so that rule
    // is first, and every downstream consumer (codegen, the linter's reachability
    // roots, certificate coverage, stimuli, the parse-harness interpreter)
    // inherits it structurally without a per-call-site change. Absent = the
    // positional `rule_order[0]` default, byte-identical to today.
    SemanticDirectiveSpec {
        name: "entry",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `PROFILE-ALIAS.2`: grammar-level request-spelling alias map — which
    // requested profile spellings resolve to which canonical profile names
    // (e.g. SV's `2017` → `sv_2017`). Compiled by
    // `semantic_runtime::compile_profile_aliases`; burned into the generated
    // parser's `GRAMMAR_PROFILE_ALIASES` const + alias-resolving
    // `set_grammar_profile`, and consulted by the registry's profile oracle,
    // the generation-side profile filter, and the parse-harness interpreter.
    SemanticDirectiveSpec {
        name: "profile_alias",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `ENGINE-UNIVERSAL-SERVICES.149`: grammar-level profile inclusion: which profile's reading a
    // text is given once more when the requested profile's own reading refuses it
    // (`@profile_includes: { wide: strict }`). Compiled by
    // `semantic_runtime::compile_profile_includes`; carried in the compiled annotations of a
    // parser whose grammar declares it, and read by every host that builds a parser per parse
    // (`semantic_runtime::read_with_profile_inclusion`).
    SemanticDirectiveSpec {
        name: "profile_includes",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `STIMULI-SIGNOFF.12`: rule-level stacked-rendering separator cohesion —
    // the literal the stimuli generator inserts between successive quantified
    // renderings of the annotated rule, plus which junction spellings already
    // count as separated. Compiled by
    // `semantic_runtime::compile_quantified_separators`; steers stimuli
    // generation only (never serialized into parser artifacts — emit-neutral).
    // Replaces the retired svpp generator name-gate.
    SemanticDirectiveSpec {
        name: "quantified_separator",
        capability: SemanticDirectiveCapability::StimuliSteering,
    },
    // `ENGINE-UNIVERSAL-SERVICES.123`: a rule that derives nothing in the language and names the
    // clause of a refusal. Live only in the second pass a consumer asks for after a parse failed
    // (`read_refusal`); compiled by `semantic_runtime::compile_refusal_directives`.
    SemanticDirectiveSpec {
        name: "refusal",
        capability: SemanticDirectiveCapability::ParserSteering,
    },
    // `ENGINE-UNIVERSAL-SERVICES.148`: a text of the grammar's language, declared on the rule its
    // parse commits. The certificate reads it with the grammar's real parser
    // (`grammar_wellformedness::read_declared_witnesses`); it steers neither parser nor generator.
    SemanticDirectiveSpec {
        name: "witness",
        capability: SemanticDirectiveCapability::ParsedAndValidated,
    },
];

pub fn semantic_directive_spec(name: &str) -> Option<SemanticDirectiveSpec> {
    let normalized = name.trim().to_ascii_lowercase();
    DIRECTIVES
        .iter()
        .copied()
        .find(|spec| spec.name == normalized.as_str())
}

fn directive_name_regex() -> &'static Regex {
    static DIRECTIVE_NAME_RE: OnceLock<Regex> = OnceLock::new();
    DIRECTIVE_NAME_RE.get_or_init(|| {
        Regex::new(r"^\s*@?(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*:")
            .expect("semantic directive name regex must compile")
    })
}

fn semantic_reference_regex() -> &'static Regex {
    static SEMANTIC_REFERENCE_RE: OnceLock<Regex> = OnceLock::new();
    SEMANTIC_REFERENCE_RE.get_or_init(|| {
        Regex::new(
            r"^(?:\$[0-9]+(?:\.[A-Za-z_][A-Za-z0-9_]*)*|[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*)$",
        )
        .expect("semantic reference regex must compile")
    })
}

pub fn extract_semantic_directive(content: &str) -> Option<(String, String)> {
    let captures = directive_name_regex().captures(content)?;
    let matched = captures.get(0)?;
    let remainder = &content[matched.end()..];
    if remainder.trim_start().starts_with(':') {
        return None;
    }

    let name = captures.name("name")?.as_str().trim();
    if name.is_empty() {
        return None;
    }

    Some((name.to_ascii_lowercase(), remainder.trim().to_string()))
}

pub fn extract_semantic_directive_name(content: &str) -> Option<String> {
    extract_semantic_directive(content).map(|(name, _)| name)
}

/// Resolve a semantic annotation into its `(directive_name, payload)` pair — named annotations
/// directly; legacy `TransformExpr`/raw payload shapes via `extract_semantic_directive`. This is
/// THE shared derivation for steering directives: the generator's `semantic_directive_parts`
/// delegates here, and the wellformedness linter's policy-conditioned verdicts read the same
/// function (GRAMMAR-WELLFORMED.A2.3), so codegen and linter can never drift on what a directive
/// says.
pub fn semantic_directive_name_payload(
    annotation: &SemanticAnnotation,
) -> Option<(String, String)> {
    if let Some(name) = annotation.name() {
        let normalized = name.trim().to_ascii_lowercase();
        if !normalized.is_empty() {
            let payload = annotation.ast().payload_text().to_string();
            return Some((normalized, payload.trim().to_string()));
        }
    }

    match annotation.ast() {
        UnifiedSemanticAST::TransformExpr { expression } => {
            if let Some(parts) = extract_semantic_directive(expression) {
                return Some(parts);
            }
            Some(("transform".to_string(), expression.clone()))
        }
        _ => extract_semantic_directive(annotation.ast().payload_text()),
    }
}

/// The effective `@branch_policy` codegen resolves for `rule_name`: the LAST `@branch_policy`
/// directive on the rule wins; absent any directive (or any annotations at all), the engine
/// default `LongestMatch`. Shared by the tournament codegen (`rule_branch_policy`) and the
/// linter's policy-conditioned shadowing verdicts (GRAMMAR-WELLFORMED.A2.3) — a deadness verdict
/// is only as sound as the selection semantics it assumes, so both must read the SAME resolution.
pub fn effective_rule_branch_policy(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> SemanticBranchPolicy {
    let Some(annotations) = annotations else {
        return SemanticBranchPolicy::LongestMatch;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return SemanticBranchPolicy::LongestMatch;
    };

    let mut policy = SemanticBranchPolicy::LongestMatch;
    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        if name == "branch_policy" {
            if let Some(parsed) = SemanticBranchPolicy::parse(&payload) {
                policy = parsed;
            }
        }
    }

    policy
}

/// The effective `@associativity` codegen resolves for `rule_name`: the LAST parseable
/// `@associativity` directive on the rule wins; absent any (or any annotations at all), the engine
/// default `Left`. Shared by the tournament codegen (`rule_associativity`) and the linter's
/// selection-semantics-conditioned duplicate verdicts (GRAMMAR-WELLFORMED.A2.4) — under
/// `@associativity: right` an equal-length/equal-priority tie selects the LATER branch, so a
/// "later duplicate is unreachable" verdict must read the same resolution codegen emits.
pub fn effective_rule_associativity(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> SemanticAssociativity {
    let Some(annotations) = annotations else {
        return SemanticAssociativity::Left;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return SemanticAssociativity::Left;
    };

    let mut associativity = SemanticAssociativity::Left;
    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        if name == "associativity" {
            if let Some(parsed) = SemanticAssociativity::parse(&payload) {
                associativity = parsed;
            }
        }
    }

    associativity
}

/// The effective per-branch tournament priorities codegen resolves for a `branch_count`-ary
/// choice in `rule_name`: an explicit `@priority` list wins over `@precedence`; a single value
/// broadcasts to every branch; missing tail entries default to `0`; absent both directives (or any
/// annotations at all), all-zero. Shared by the tournament codegen (`rule_branch_priorities`) and
/// the linter's duplicate verdicts (GRAMMAR-WELLFORMED.A2.4) — priority is compared BEFORE the
/// associativity tie-break, so a later exact-duplicate with the higher priority WINS and any
/// deadness verdict must read the same resolution codegen emits.
pub fn effective_rule_branch_priorities(
    annotations: Option<&Annotations>,
    rule_name: &str,
    branch_count: usize,
) -> Vec<i64> {
    let default_priorities = vec![0i64; branch_count];
    let Some(annotations) = annotations else {
        return default_priorities;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return default_priorities;
    };

    let mut precedence_priorities: Option<Vec<i64>> = None;
    let mut explicit_priorities: Option<Vec<i64>> = None;

    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        let Some(parsed) = parse_semantic_branch_priorities(&payload, branch_count) else {
            continue;
        };
        match name.as_str() {
            "precedence" => {
                precedence_priorities = Some(parsed);
            }
            "priority" => {
                explicit_priorities = Some(parsed);
            }
            _ => {}
        }
    }

    explicit_priorities
        .or(precedence_priorities)
        .unwrap_or(default_priorities)
}

/// The effective SC-08 value-constraint set (`@enum` / `@regex` / `@range` / `@len`) codegen
/// compiles into rule `rule_name`'s parse-time atom guards (`semantic_value_constraint_tokens`,
/// `ast_based_generator.rs`) — the guards run on the matched string directly after the rule's
/// guarded atoms (`match_string`/`match_regex`).
///
/// STIMULI-SIGNOFF.13.2: extracted here (verbatim from codegen's `rule_value_constraints`) so the
/// parse-harness interpreter mirrors the guards through the SAME constraint resolution codegen
/// emits from — the `effective_rule_branch_policy`/`effective_rule_branch_priorities`
/// shared-delegate precedent. A malformed payload resolves to "no constraint" on BOTH consumers
/// identically (the annotation validator owns payload lints).
pub fn effective_rule_value_constraints(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> SemanticValueConstraints {
    let mut constraints = SemanticValueConstraints::default();
    let Some(annotations) = annotations else {
        return constraints;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return constraints;
    };

    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };

        match name.as_str() {
            "enum" => {
                if let Some(values) = parse_semantic_string_list(&payload) {
                    constraints.enum_values = values;
                }
            }
            "regex" => {
                let pattern = normalize_semantic_scalar(&payload);
                if !pattern.is_empty() {
                    constraints.regex_pattern = Some(pattern);
                }
            }
            "range" => {
                if let Some((min, max)) = parse_semantic_numeric_bounds(&payload) {
                    constraints.min_numeric = Some(min);
                    constraints.max_numeric = Some(max);
                }
            }
            "len" => {
                if let Some((min_len, max_len)) = parse_semantic_len_bounds(&payload) {
                    constraints.min_len = Some(min_len);
                    constraints.max_len = Some(max_len);
                }
            }
            _ => {}
        }
    }

    constraints
}

/// The deterministic-partition policy a rule's branch tournament runs under (`@deterministic_group`
/// enables it; `@seed_group` / a group payload names the partition group; an enabled policy with no
/// explicit label defaults to `rule.<name>`). When enabled, the generated tournament ROTATES its
/// branch evaluation order by a group-keyed offset — which reorders `ordered` first-success commit
/// and flips which side of an equal tie is the incumbent — so every evaluation-order-based deadness
/// verdict is conditioned on this policy being disabled (GRAMMAR-WELLFORMED.A2.4 probe D). Shared
/// by codegen (`rule_deterministic_partition_policy`) and the linter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SemanticDeterminismPartitionPolicy {
    pub enabled: bool,
    pub group_label: Option<String>,
}

/// The effective deterministic-partition policy codegen resolves for `rule_name` — see
/// [`SemanticDeterminismPartitionPolicy`].
pub fn effective_rule_deterministic_partition_policy(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> SemanticDeterminismPartitionPolicy {
    let Some(annotations) = annotations else {
        return SemanticDeterminismPartitionPolicy::default();
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return SemanticDeterminismPartitionPolicy::default();
    };

    let mut policy = SemanticDeterminismPartitionPolicy::default();
    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        match name.as_str() {
            "seed_group" => {
                if let Some(label) = parse_semantic_group_label(&payload) {
                    policy.group_label = Some(label);
                }
            }
            "deterministic_group" => {
                if let Some(parsed) = parse_semantic_deterministic_group(&payload) {
                    policy.enabled = parsed.enabled;
                    if let Some(label) = parsed.group {
                        policy.group_label = Some(label);
                    }
                }
            }
            _ => {}
        }
    }

    if !policy.enabled {
        policy.group_label = None;
        return policy;
    }
    if policy.group_label.is_none() {
        policy.group_label = Some(format!("rule.{}", rule_name));
    }

    policy
}

/// RGX-0078.5.i.7 (D2-A) — the effective boolean-directive verdict codegen resolves for
/// `rule_name` under any of the given directive `names` (case-insensitive): presence implies
/// `true`; an explicit falsy payload (`false`/`0`/`no`/`off`) disables it. Extracted VERBATIM
/// from codegen's `rule_has_semantic_bool_directive` so the fusibility census's cascade gate
/// reads the SAME resolution the generated parser's behavior is emitted from (the
/// `effective_rule_branch_policy` shared-delegate precedent). Codegen's consumer is the
/// `@stop_at_rule_boundary` / `@stop_on_rule_boundary` / `@line_delimited_sequence` quantifier
/// break/error family — an outcome-relevant loop policy a fused emission must not silently drop.
pub fn effective_rule_bool_directive(
    annotations: Option<&Annotations>,
    rule_name: &str,
    names: &[&str],
) -> bool {
    let Some(annotations) = annotations else {
        return false;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return false;
    };

    entries.iter().any(|annotation| {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            return false;
        };
        let name_matches = names
            .iter()
            .any(|candidate| name.eq_ignore_ascii_case(candidate));
        if !name_matches {
            return false;
        }

        // Presence implies true; explicit falsy payload disables the gate.
        let normalized = payload
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .to_ascii_lowercase();
        !matches!(normalized.as_str(), "false" | "0" | "no" | "off")
    })
}

/// RGX-0078.5.i.7 (D2-A) — the effective `@coverage_target` weight codegen resolves for
/// `rule_name` (last parseable directive wins; absent ⇒ `0`). Mirrors the weight half of
/// codegen's `rule_coverage_target_policy`, which emits an UNCONDITIONAL
/// `record_coverage_target_event` call at the rule body's tail whenever the weight is nonzero —
/// observable parser state a fused emission must not silently drop, so the census cascade gate
/// excludes such rules through this shared resolution.
pub fn effective_rule_coverage_target_weight(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> u64 {
    let Some(annotations) = annotations else {
        return 0;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return 0;
    };

    let mut weight = 0u64;
    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        if name == "coverage_target" {
            if let Some(parsed) = parse_semantic_coverage_target_weight(&payload) {
                weight = parsed;
            }
        }
    }
    weight
}

/// RGX-0078.5.i.7 (D2-A) — the effective `@recover` verdict codegen resolves for `rule_name`
/// (last parseable directive wins; absent ⇒ disabled). Mirrors the enable half of codegen's
/// `rule_recovery_hints`, which routes a rule's tournament failure path through
/// `recover_with_hints` when enabled — outcome-changing recovery behavior a fused emission must
/// not silently drop, so the census cascade gate excludes such rules through this shared
/// resolution.
pub fn effective_rule_recovery_enabled(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> bool {
    let Some(annotations) = annotations else {
        return false;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return false;
    };

    let mut recover_enabled = false;
    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        if name == "recover" {
            if let Some(parsed) = parse_semantic_bool(&payload) {
                recover_enabled = parsed;
            }
        }
    }
    recover_enabled
}

/// RGX-0078.5.i.7 (D2-A) — the effective `@invalid_case` verdict codegen resolves for
/// `rule_name` (last parseable directive wins; absent ⇒ disabled). Mirrors the enable half of
/// codegen's `rule_negative_case_policy`, which emits a `record_negative_case_failure` call on
/// the rule method's failure path when enabled — observable parser state a fused emission must
/// not silently drop, so the census cascade gate excludes such rules through this shared
/// resolution. (The `negative` strictness flag rides on `invalid_case` and needs no separate
/// gate: with `invalid_case` off codegen forces it off too.)
pub fn effective_rule_negative_case_enabled(
    annotations: Option<&Annotations>,
    rule_name: &str,
) -> bool {
    let Some(annotations) = annotations else {
        return false;
    };
    let Some(entries) = annotations.semantic_annotations.get(rule_name) else {
        return false;
    };

    let mut invalid_case = false;
    for annotation in entries {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        if name == "invalid_case" {
            if let Some(parsed) = parse_semantic_bool(&payload) {
                invalid_case = parsed;
            }
        }
    }
    invalid_case
}

pub fn parse_semantic_numeric_list(payload: &str) -> Option<Vec<i64>> {
    let normalized = payload.trim();
    if normalized.is_empty() {
        return None;
    }

    let inner = if normalized.starts_with('[') && normalized.ends_with(']') {
        &normalized[1..normalized.len() - 1]
    } else {
        normalized
    };

    let mut values = Vec::new();
    for segment in inner.split(',') {
        let raw = strip_optional_quotes(segment);
        if raw.is_empty() {
            continue;
        }
        let parsed = raw.parse::<i64>().ok()?;
        values.push(parsed);
    }

    if values.is_empty() {
        return None;
    }

    Some(values)
}

pub fn parse_semantic_branch_priorities(payload: &str, branch_count: usize) -> Option<Vec<i64>> {
    if branch_count == 0 {
        return Some(Vec::new());
    }

    let values = parse_semantic_numeric_list(payload)?;
    let mut priorities = vec![0i64; branch_count];

    if values.len() == 1 {
        priorities.fill(values[0]);
        return Some(priorities);
    }

    for (idx, value) in values.iter().enumerate().take(branch_count) {
        priorities[idx] = *value;
    }

    Some(priorities)
}

pub fn parse_semantic_float_list(payload: &str) -> Option<Vec<f64>> {
    let normalized = payload.trim();
    if normalized.is_empty() {
        return None;
    }

    let inner = if normalized.starts_with('[') && normalized.ends_with(']') {
        &normalized[1..normalized.len() - 1]
    } else {
        normalized
    };

    let mut values = Vec::new();
    for segment in inner.split(',') {
        let raw = strip_optional_quotes(segment);
        if raw.is_empty() {
            continue;
        }
        let parsed = raw.parse::<f64>().ok()?;
        values.push(parsed);
    }

    if values.is_empty() {
        return None;
    }

    Some(values)
}

pub fn parse_semantic_string_list(payload: &str) -> Option<Vec<String>> {
    let normalized = payload.trim();
    if normalized.is_empty() {
        return None;
    }

    let inner = if normalized.starts_with('[') && normalized.ends_with(']') {
        &normalized[1..normalized.len() - 1]
    } else {
        normalized
    };

    let mut values = Vec::new();
    for segment in inner.split(',') {
        let raw = normalize_semantic_scalar(segment);
        if raw.is_empty() {
            continue;
        }
        values.push(raw);
    }

    if values.is_empty() {
        return None;
    }

    Some(values)
}

pub fn parse_semantic_bool(payload: &str) -> Option<bool> {
    let normalized = normalize_semantic_scalar(payload).to_ascii_lowercase();
    match normalized.as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub fn parse_semantic_token_class(payload: &str) -> Option<SemanticTokenClass> {
    SemanticTokenClass::parse(payload)
}

pub fn parse_semantic_charset(payload: &str) -> Option<String> {
    let normalized = normalize_semantic_scalar(payload);
    if normalized.is_empty() {
        return None;
    }

    let charset_body = if normalized.starts_with('[') && normalized.ends_with(']') {
        &normalized[1..normalized.len() - 1]
    } else {
        normalized.as_str()
    };
    if charset_body.is_empty() {
        return None;
    }
    if charset_body.contains('[') || charset_body.contains(']') {
        return None;
    }

    let pattern = format!("[{}]+", charset_body);
    if Regex::new(pattern.as_str()).is_err() {
        return None;
    }

    Some(pattern)
}

pub fn parse_semantic_pattern(payload: &str) -> Option<String> {
    let pattern = normalize_semantic_scalar(payload);
    if pattern.is_empty() {
        return None;
    }
    Regex::new(pattern.as_str()).ok()?;
    Some(pattern)
}

pub fn parse_semantic_nonnegative_usize(payload: &str) -> Option<usize> {
    let normalized = normalize_semantic_scalar(payload);
    if normalized.is_empty() {
        return None;
    }
    normalized.parse::<usize>().ok()
}

pub fn parse_semantic_group_label(payload: &str) -> Option<String> {
    let normalized = normalize_semantic_scalar(payload);
    if normalized.is_empty() {
        return None;
    }
    if !normalized
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
    {
        return None;
    }
    Some(normalized)
}

pub fn parse_semantic_deterministic_group(payload: &str) -> Option<SemanticDeterministicGroupHint> {
    if let Some(enabled) = parse_semantic_bool(payload) {
        return Some(SemanticDeterministicGroupHint {
            enabled,
            group: None,
        });
    }

    let group = parse_semantic_group_label(payload)?;
    Some(SemanticDeterministicGroupHint {
        enabled: true,
        group: Some(group),
    })
}

pub fn parse_semantic_coverage_target_weight(payload: &str) -> Option<u64> {
    if let Some(enabled) = parse_semantic_bool(payload) {
        return Some(if enabled { 1 } else { 0 });
    }

    parse_semantic_nonnegative_usize(payload).map(|value| value as u64)
}

pub fn parse_semantic_constraint_expression(payload: &str) -> Option<String> {
    let normalized = normalize_semantic_scalar(payload);
    if normalized.is_empty() {
        return None;
    }
    Some(normalized)
}

pub fn parse_semantic_reference_list(payload: &str) -> Option<Vec<String>> {
    let references = parse_semantic_string_list(payload)?;
    if references
        .iter()
        .any(|reference| !is_semantic_reference(reference))
    {
        return None;
    }
    Some(references)
}

pub fn parse_semantic_implication(payload: &str) -> Option<(String, String)> {
    let normalized = normalize_semantic_scalar(payload);
    if normalized.is_empty() {
        return None;
    }

    let mut segments = normalized.split("=>");
    let antecedent = segments.next()?.trim();
    let consequent = segments.next()?.trim();
    if segments.next().is_some() {
        return None;
    }
    if antecedent.is_empty() || consequent.is_empty() {
        return None;
    }

    Some((antecedent.to_string(), consequent.to_string()))
}

pub fn parse_semantic_numeric_bounds(payload: &str) -> Option<(f64, f64)> {
    let normalized = payload.trim();
    if normalized.is_empty() {
        return None;
    }

    if normalized.contains("..") {
        let mut parts = normalized.splitn(2, "..");
        let lower = normalize_semantic_scalar(parts.next()?);
        let upper = normalize_semantic_scalar(parts.next()?);
        if lower.is_empty() || upper.is_empty() {
            return None;
        }
        let start = lower.parse::<f64>().ok()?;
        let end = upper.parse::<f64>().ok()?;
        return Some(sorted_numeric_bounds(start, end));
    }

    let values = parse_semantic_float_list(normalized)?;
    if values.len() == 1 {
        return Some((values[0], values[0]));
    }
    Some(sorted_numeric_bounds(values[0], values[1]))
}

pub fn parse_semantic_len_bounds(payload: &str) -> Option<(usize, usize)> {
    let normalized = payload.trim();
    if normalized.is_empty() {
        return None;
    }

    if normalized.contains("..") {
        let mut parts = normalized.splitn(2, "..");
        let lower = normalize_semantic_scalar(parts.next()?);
        let upper = normalize_semantic_scalar(parts.next()?);
        if lower.is_empty() || upper.is_empty() {
            return None;
        }
        let start = lower.parse::<usize>().ok()?;
        let end = upper.parse::<usize>().ok()?;
        return Some(sorted_len_bounds(start, end));
    }

    let values = parse_semantic_numeric_list(normalized)?;
    if values.is_empty() {
        return None;
    }
    if values[0] < 0 {
        return None;
    }
    if values.len() == 1 {
        let exact = values[0] as usize;
        return Some((exact, exact));
    }
    if values[1] < 0 {
        return None;
    }
    Some(sorted_len_bounds(values[0] as usize, values[1] as usize))
}

pub fn normalize_semantic_scalar(value: &str) -> String {
    strip_optional_quotes(value).trim().to_string()
}

fn is_semantic_reference(value: &str) -> bool {
    semantic_reference_regex().is_match(value.trim())
}

fn sorted_numeric_bounds(a: f64, b: f64) -> (f64, f64) {
    if a <= b { (a, b) } else { (b, a) }
}

fn sorted_len_bounds(a: usize, b: usize) -> (usize, usize) {
    if a <= b { (a, b) } else { (b, a) }
}

fn strip_optional_quotes(value: &str) -> &str {
    let trimmed = value.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::{
        SemanticAssociativity, SemanticBranchPolicy, SemanticDirectiveCapability,
        SemanticTokenClass, UnknownSemanticDirectivePolicy, extract_semantic_directive,
        extract_semantic_directive_name, normalize_semantic_scalar, parse_semantic_bool,
        parse_semantic_branch_priorities, parse_semantic_charset,
        parse_semantic_constraint_expression, parse_semantic_coverage_target_weight,
        parse_semantic_deterministic_group, parse_semantic_float_list, parse_semantic_group_label,
        parse_semantic_implication, parse_semantic_len_bounds, parse_semantic_nonnegative_usize,
        parse_semantic_numeric_bounds, parse_semantic_numeric_list, parse_semantic_pattern,
        parse_semantic_reference_list, parse_semantic_string_list, parse_semantic_token_class,
        semantic_directive_spec,
    };

    #[test]
    fn parses_unknown_directive_policy_strings() {
        assert_eq!(
            UnknownSemanticDirectivePolicy::parse("warn"),
            Some(UnknownSemanticDirectivePolicy::Warn)
        );
        assert_eq!(
            UnknownSemanticDirectivePolicy::parse("strict"),
            Some(UnknownSemanticDirectivePolicy::Strict)
        );
        assert_eq!(
            UnknownSemanticDirectivePolicy::parse("ignore"),
            Some(UnknownSemanticDirectivePolicy::Ignore)
        );
        assert_eq!(UnknownSemanticDirectivePolicy::parse("???"), None);
    }

    // `STIMULI-SIGNOFF.13.4`: the generation-side store directives are
    // registered as StimuliSteering — recognized by the validator, never
    // serialized into parser artifacts.
    #[test]
    fn gen_store_directives_are_registered_as_stimuli_steering() {
        for name in ["gen_emit_fact", "gen_predicate"] {
            let spec = semantic_directive_spec(name)
                .unwrap_or_else(|| panic!("directive '{name}' must be registered"));
            assert_eq!(
                spec.capability,
                SemanticDirectiveCapability::StimuliSteering,
                "'{name}' must be StimuliSteering (generation-side only)"
            );
        }
    }

    #[test]
    fn extracts_semantic_directive_name() {
        assert_eq!(
            extract_semantic_directive_name("@transform: str::parse::<i64>().unwrap_or(0)")
                .as_deref(),
            Some("transform")
        );
        assert_eq!(
            extract_semantic_directive_name("  type: \"Expr\"").as_deref(),
            Some("type")
        );
        assert_eq!(
            extract_semantic_directive_name("str::parse::<i64>().unwrap_or(0)"),
            None
        );
        assert_eq!(extract_semantic_directive_name("no directive"), None);
    }

    #[test]
    fn extracts_semantic_directive_payload() {
        assert_eq!(
            extract_semantic_directive("@priority: [1, 5, 2]"),
            Some(("priority".to_string(), "[1, 5, 2]".to_string()))
        );
        assert_eq!(
            extract_semantic_directive("priority: 9"),
            Some(("priority".to_string(), "9".to_string()))
        );
    }

    #[test]
    fn parses_semantic_numeric_list_payloads() {
        assert_eq!(
            parse_semantic_numeric_list("[1, 2, 3]"),
            Some(vec![1, 2, 3])
        );
        assert_eq!(parse_semantic_numeric_list("9"), Some(vec![9]));
        assert_eq!(parse_semantic_numeric_list("'4', \"6\""), Some(vec![4, 6]));
        assert_eq!(parse_semantic_numeric_list("[]"), None);
        assert_eq!(parse_semantic_numeric_list("[x]"), None);
    }

    #[test]
    fn parses_semantic_branch_priority_vectors() {
        assert_eq!(
            parse_semantic_branch_priorities("9", 3),
            Some(vec![9, 9, 9])
        );
        assert_eq!(
            parse_semantic_branch_priorities("[1, 5, 2]", 3),
            Some(vec![1, 5, 2])
        );
        assert_eq!(
            parse_semantic_branch_priorities("[7, 8]", 4),
            Some(vec![7, 8, 0, 0])
        );
        assert_eq!(parse_semantic_branch_priorities("bad", 2), None);
    }

    #[test]
    fn parses_semantic_float_and_bounds_payloads() {
        assert_eq!(
            parse_semantic_float_list("[1.5, 2.25, 3]"),
            Some(vec![1.5, 2.25, 3.0])
        );
        assert_eq!(parse_semantic_numeric_bounds("[3, 1]"), Some((1.0, 3.0)));
        assert_eq!(parse_semantic_numeric_bounds("2..5"), Some((2.0, 5.0)));
        assert_eq!(parse_semantic_numeric_bounds("4"), Some((4.0, 4.0)));
        assert_eq!(parse_semantic_numeric_bounds("x..5"), None);
    }

    #[test]
    fn parses_semantic_len_bounds_payloads() {
        assert_eq!(parse_semantic_len_bounds("[2, 6]"), Some((2, 6)));
        assert_eq!(parse_semantic_len_bounds("8"), Some((8, 8)));
        assert_eq!(parse_semantic_len_bounds("10..4"), Some((4, 10)));
        assert_eq!(parse_semantic_len_bounds("-1"), None);
    }

    #[test]
    fn parses_semantic_string_lists_and_scalars() {
        assert_eq!(
            parse_semantic_string_list("[\"A\", 'B', C]"),
            Some(vec!["A".to_string(), "B".to_string(), "C".to_string()])
        );
        assert_eq!(
            parse_semantic_string_list("\"single\""),
            Some(vec!["single".to_string()])
        );
        assert_eq!(normalize_semantic_scalar("\"abc\""), "abc".to_string());
    }

    #[test]
    fn parses_semantic_associativity_values() {
        assert_eq!(
            SemanticAssociativity::parse("left"),
            Some(SemanticAssociativity::Left)
        );
        assert_eq!(
            SemanticAssociativity::parse("\"right\""),
            Some(SemanticAssociativity::Right)
        );
        assert_eq!(
            SemanticAssociativity::parse("non-assoc"),
            Some(SemanticAssociativity::NonAssoc)
        );
        assert_eq!(SemanticAssociativity::parse("diagonal"), None);
    }

    #[test]
    fn parses_semantic_branch_policy_values() {
        assert_eq!(
            SemanticBranchPolicy::parse("longest_match"),
            Some(SemanticBranchPolicy::LongestMatch)
        );
        assert_eq!(
            SemanticBranchPolicy::parse("\"ordered\""),
            Some(SemanticBranchPolicy::Ordered)
        );
        assert_eq!(
            SemanticBranchPolicy::parse("priority"),
            Some(SemanticBranchPolicy::PriorityFirst)
        );
        assert_eq!(SemanticBranchPolicy::parse("diagonal"), None);
    }

    #[test]
    fn parses_semantic_bool_values() {
        assert_eq!(parse_semantic_bool("true"), Some(true));
        assert_eq!(parse_semantic_bool("\"on\""), Some(true));
        assert_eq!(parse_semantic_bool("0"), Some(false));
        assert_eq!(parse_semantic_bool("'no'"), Some(false));
        assert_eq!(parse_semantic_bool("maybe"), None);
    }

    #[test]
    fn parses_semantic_token_class_payloads() {
        assert_eq!(
            parse_semantic_token_class("identifier"),
            Some(SemanticTokenClass::Identifier)
        );
        assert_eq!(
            parse_semantic_token_class("\"int\""),
            Some(SemanticTokenClass::Integer)
        );
        assert_eq!(
            parse_semantic_token_class("ascii_printable"),
            Some(SemanticTokenClass::PrintableAscii)
        );
        assert_eq!(parse_semantic_token_class("unknown"), None);
    }

    #[test]
    fn parses_semantic_charset_payloads() {
        assert_eq!(
            parse_semantic_charset("A-Za-z_"),
            Some("[A-Za-z_]+".to_string())
        );
        assert_eq!(
            parse_semantic_charset("[0-9A-Fa-f]"),
            Some("[0-9A-Fa-f]+".to_string())
        );
        assert_eq!(parse_semantic_charset("[]"), None);
        assert_eq!(parse_semantic_charset("[abc"), None);
    }

    #[test]
    fn parses_semantic_pattern_payloads() {
        assert_eq!(
            parse_semantic_pattern("^[A-Z]{2}$"),
            Some("^[A-Z]{2}$".to_string())
        );
        assert_eq!(parse_semantic_pattern("\"\\d+\""), Some("\\d+".to_string()));
        assert_eq!(parse_semantic_pattern(""), None);
        assert_eq!(parse_semantic_pattern("[A-Z+"), None);
    }

    #[test]
    fn parses_semantic_nonnegative_usize_values() {
        assert_eq!(parse_semantic_nonnegative_usize("0"), Some(0));
        assert_eq!(parse_semantic_nonnegative_usize("\"8\""), Some(8));
        assert_eq!(parse_semantic_nonnegative_usize("-1"), None);
        assert_eq!(parse_semantic_nonnegative_usize("abc"), None);
    }

    #[test]
    fn parses_semantic_group_labels() {
        assert_eq!(
            parse_semantic_group_label("\"rule.alpha_1\""),
            Some("rule.alpha_1".to_string())
        );
        assert_eq!(
            parse_semantic_group_label("partition-02"),
            Some("partition-02".to_string())
        );
        assert_eq!(parse_semantic_group_label("with spaces"), None);
        assert_eq!(parse_semantic_group_label(""), None);
    }

    #[test]
    fn parses_semantic_deterministic_group_payloads() {
        let enabled_bool =
            parse_semantic_deterministic_group("true").expect("boolean payload should parse");
        assert!(enabled_bool.enabled);
        assert_eq!(enabled_bool.group, None);

        let disabled_bool =
            parse_semantic_deterministic_group("false").expect("boolean payload should parse");
        assert!(!disabled_bool.enabled);
        assert_eq!(disabled_bool.group, None);

        let grouped = parse_semantic_deterministic_group("\"stable.alpha\"")
            .expect("group payload should parse");
        assert!(grouped.enabled);
        assert_eq!(grouped.group.as_deref(), Some("stable.alpha"));

        assert!(parse_semantic_deterministic_group("group with space").is_none());
    }

    #[test]
    fn parses_semantic_coverage_target_weights() {
        assert_eq!(parse_semantic_coverage_target_weight("true"), Some(1));
        assert_eq!(parse_semantic_coverage_target_weight("\"on\""), Some(1));
        assert_eq!(parse_semantic_coverage_target_weight("false"), Some(0));
        assert_eq!(parse_semantic_coverage_target_weight("0"), Some(0));
        assert_eq!(parse_semantic_coverage_target_weight("4"), Some(4));
        assert_eq!(parse_semantic_coverage_target_weight("\"high\""), None);
    }

    #[test]
    fn parses_semantic_constraint_expressions() {
        assert_eq!(
            parse_semantic_constraint_expression("\"$1.len >= 1\""),
            Some("$1.len >= 1".to_string())
        );
        assert_eq!(
            parse_semantic_constraint_expression("lhs == rhs"),
            Some("lhs == rhs".to_string())
        );
        assert_eq!(parse_semantic_constraint_expression(""), None);
    }

    #[test]
    fn parses_semantic_reference_lists() {
        assert_eq!(
            parse_semantic_reference_list("[\"$1\", \"lhs.name\"]"),
            Some(vec!["$1".to_string(), "lhs.name".to_string()])
        );
        assert_eq!(
            parse_semantic_reference_list("rhs"),
            Some(vec!["rhs".to_string()])
        );
        assert_eq!(parse_semantic_reference_list("[\"1bad\"]"), None);
    }

    #[test]
    fn parses_semantic_implication_payloads() {
        assert_eq!(
            parse_semantic_implication("\"$1 => $2\""),
            Some(("$1".to_string(), "$2".to_string()))
        );
        assert_eq!(
            parse_semantic_implication("lhs.ready => rhs.valid"),
            Some(("lhs.ready".to_string(), "rhs.valid".to_string()))
        );
        assert_eq!(parse_semantic_implication("lhs => rhs => z"), None);
        assert_eq!(parse_semantic_implication("lhs => "), None);
    }

    #[test]
    fn recognizes_known_directives() {
        assert!(semantic_directive_spec("transform").is_some());
        assert!(semantic_directive_spec("precedence").is_some());
        assert!(semantic_directive_spec("branch_policy").is_some());
        assert!(semantic_directive_spec("recover").is_some());
        assert!(semantic_directive_spec("recover_budget").is_some());
        assert!(semantic_directive_spec("recover_parse_budget").is_some());
        assert!(semantic_directive_spec("recover_global_budget").is_some());
        assert!(semantic_directive_spec("sync").is_some());
        assert!(semantic_directive_spec("panic_until").is_some());
        assert!(semantic_directive_spec("constraint").is_some());
        assert!(semantic_directive_spec("requires").is_some());
        assert!(semantic_directive_spec("implies").is_some());
        assert!(semantic_directive_spec("token_class").is_some());
        assert!(semantic_directive_spec("charset").is_some());
        assert!(semantic_directive_spec("pattern").is_some());
        assert!(semantic_directive_spec("invalid_case").is_some());
        assert!(semantic_directive_spec("negative").is_some());
        assert!(semantic_directive_spec("seed_group").is_some());
        assert!(semantic_directive_spec("deterministic_group").is_some());
        assert!(semantic_directive_spec("emit_fact").is_some());
        assert!(semantic_directive_spec("open_scope").is_some());
        assert!(semantic_directive_spec("close_scope").is_some());
        assert!(semantic_directive_spec("predicate").is_some());
        assert!(semantic_directive_spec("whitespace_sensitive").is_some());
        assert!(semantic_directive_spec("witness").is_some());
        assert!(semantic_directive_spec("unknown_directive").is_none());
    }

    #[test]
    fn directive_capability_matrix_reflects_runtime_surface() {
        assert_eq!(
            semantic_directive_spec("transform").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserAndStimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("sample").map(|s| s.capability),
            Some(SemanticDirectiveCapability::StimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("weight").map(|s| s.capability),
            Some(SemanticDirectiveCapability::StimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("branch_policy").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserAndStimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("recover").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserAndStimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("recover_budget").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserSteering)
        );
        assert_eq!(
            semantic_directive_spec("sync").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserAndStimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("constraint").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserAndStimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("coverage_target").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserAndStimuliSteering)
        );
        assert_eq!(
            semantic_directive_spec("emit_fact").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParsedAndValidated)
        );
        assert_eq!(
            semantic_directive_spec("open_scope").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParsedAndValidated)
        );
        assert_eq!(
            semantic_directive_spec("close_scope").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParsedAndValidated)
        );
        assert_eq!(
            semantic_directive_spec("predicate").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParsedAndValidated)
        );
        assert_eq!(
            semantic_directive_spec("literal").map(|s| s.capability),
            Some(SemanticDirectiveCapability::StimuliSteering)
        );
        // `WS-DIRECTIVE.2`: the grammar-level layout policy steers parser
        // codegen (and the parse-harness interpreter), not stimuli.
        assert_eq!(
            semantic_directive_spec("whitespace_sensitive").map(|s| s.capability),
            Some(SemanticDirectiveCapability::ParserSteering)
        );
    }

    /// STIMULI-SIGNOFF.13.2 — the shared SC-08 extraction both codegen (emitted atom guards) and
    /// the parse-harness interpreter (guard mirror) resolve constraints through. Payload shapes
    /// per the SC-08 contract (`rust/test_data/semantic_annotation/sc08_contract.json`).
    #[test]
    fn effective_rule_value_constraints_resolves_all_four_sc08_directives() {
        use super::effective_rule_value_constraints;
        use crate::ast_pipeline::{Annotations, SemanticAnnotation, UnifiedSemanticAST};

        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "token".to_string(),
            vec![
                SemanticAnnotation::Named {
                    name: "enum".to_string(),
                    ast: UnifiedSemanticAST::Raw {
                        content: "[\"aa\", \"bb\"]".to_string(),
                    },
                },
                SemanticAnnotation::Named {
                    name: "regex".to_string(),
                    ast: UnifiedSemanticAST::Raw {
                        content: "[A-Z]{2}".to_string(),
                    },
                },
                SemanticAnnotation::Named {
                    name: "range".to_string(),
                    ast: UnifiedSemanticAST::Raw {
                        content: "[0, 255]".to_string(),
                    },
                },
                SemanticAnnotation::Named {
                    name: "len".to_string(),
                    ast: UnifiedSemanticAST::Raw {
                        content: "[2, 3]".to_string(),
                    },
                },
            ],
        );

        let constraints = effective_rule_value_constraints(Some(&annotations), "token");
        assert_eq!(
            constraints.enum_values,
            vec!["aa".to_string(), "bb".to_string()]
        );
        assert_eq!(constraints.regex_pattern.as_deref(), Some("[A-Z]{2}"));
        assert_eq!(constraints.min_numeric, Some(0.0));
        assert_eq!(constraints.max_numeric, Some(255.0));
        assert_eq!(constraints.min_len, Some(2));
        assert_eq!(constraints.max_len, Some(3));

        // Absent annotations / an unconstrained rule → the empty set on both consumers.
        assert!(effective_rule_value_constraints(None, "token").is_empty());
        assert!(effective_rule_value_constraints(Some(&annotations), "other").is_empty());
    }
}
