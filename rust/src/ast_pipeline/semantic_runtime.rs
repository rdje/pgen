use super::{
    Annotations, ParseContent, SemanticAnnotation, UnifiedSemanticAST, UnifiedSemanticProperty,
    UnifiedSemanticValue,
};
use super::pgen_value::PgenValue;
use super::late_choice::{CHOICE_FIELDS, LateAnswers};
use super::character_spellings::{self, CharacterSpelling, SharedCharacterSpellings};
use crate::source_text::SourceEncodings;
use super::tree_measure::{self, TreeMeasure, TreeMeasureVerdict};
use super::predicate_expr::{
    PredicateDef, PredicateExpr, PredicateValue, PrimitiveCall, parse_predicate_expression,
};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{smallvec, SmallVec};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What kind of region a scope is: a name the GRAMMAR gives it (`@open_scope: { kind: … }`), matched in lower case. The
/// engine opens one scope of its own, the one of the whole text, and calls it `global`; no other name means anything to
/// it (`ENGINE-UNIVERSAL-SERVICES.161`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticScopeKind {
    Global,
    Custom(String),
}

impl SemanticScopeKind {
    /// The kind a grammar calls `name`.
    pub fn named(name: &str) -> Self {
        match name.trim().to_ascii_lowercase() {
            name if name == GLOBAL_SCOPE_KIND => Self::Global,
            name => Self::Custom(name),
        }
    }

    fn parse(value: &UnifiedSemanticValue) -> Option<Self> {
        scalar_text(value).filter(|name| !name.is_empty()).map(Self::named)
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: the name of the kind, in lower case. Used by `@fact_kind`'s V-DECL-6 check (does
    /// this kind's `scope_kind` field reference a known scope label?).
    pub fn label(&self) -> &str {
        match self {
            Self::Global => GLOBAL_SCOPE_KIND,
            Self::Custom(name) => name.as_str(),
        }
    }
}

/// The name of the scope the engine opens itself, around the whole text.
const GLOBAL_SCOPE_KIND: &str = "global";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticRuntimeValue {
    String(String),
    Identifier(String),
    RuleReference(String),
    Number(String),
    Boolean(bool),
    Null,
}

impl SemanticRuntimeValue {
    fn from_semantic_value(value: &UnifiedSemanticValue) -> Option<Self> {
        match value {
            UnifiedSemanticValue::String(text) => Some(Self::String(text.clone())),
            UnifiedSemanticValue::Identifier(text) => Some(Self::Identifier(text.clone())),
            UnifiedSemanticValue::RuleReference(text) => Some(Self::RuleReference(text.clone())),
            UnifiedSemanticValue::Number(text) => Some(Self::Number(text.clone())),
            UnifiedSemanticValue::Boolean(value) => Some(Self::Boolean(*value)),
            UnifiedSemanticValue::Null => Some(Self::Null),
            UnifiedSemanticValue::Array(_) | UnifiedSemanticValue::Object(_) => None,
        }
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: borrow the underlying text for the
    /// text-bearing variants (`String` / `Identifier` / `RuleReference` /
    /// `Number`). Returns `None` for `Boolean` / `Null` (no canonical text
    /// suitable for use as an artifact name / file-system path component).
    ///
    /// Used by the library import/export helpers to convert a resolved
    /// `name_from` value into a string suitable for `library::artifact_path`.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::String(text)
            | Self::Identifier(text)
            | Self::RuleReference(text)
            | Self::Number(text) => Some(text.as_str()),
            Self::Boolean(_) | Self::Null => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticScopeSpec {
    pub kind: SemanticScopeKind,
    pub name: Option<SemanticRuntimeValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticCloseScopeSpec {
    pub kind: Option<SemanticScopeKind>,
    pub name: Option<SemanticRuntimeValue>,
}

impl SemanticCloseScopeSpec {
    fn matches(&self, frame: &SemanticScopeFrame) -> bool {
        if let Some(kind) = &self.kind {
            if kind != &frame.kind {
                return false;
            }
        }
        if let Some(name) = &self.name {
            if Some(name) != frame.name.as_ref() {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticFactSpec {
    pub kind: String,
    pub name: SemanticRuntimeValue,
    pub attributes: Vec<UnifiedSemanticProperty>,
}

/// Spec for the parser-agnostic `@export_to_library` directive
/// (`SV-EXH-PROOF.3.3.4.a` MVP-0; see
/// `docs/design/SV-EXH-PROOF-3-3-4-a-MVP-0-library-and-artifact.md`).
///
/// On rule **successful commit**, the generator-emitted
/// `with_semantic_runtime_rule_transaction` (the IIFE-wrapped version after
/// `.3.3.3`) snapshots the rule's emitted facts and writes them as a JSON
/// artifact under the configured library-out directory. `kind` is a static
/// classifier (e.g. `package` / `module` / `entity`); `name` is resolved
/// against the rule's parse content (typically a field reference like `$body`).
///
/// This directive is engine-agnostic: it expresses "this rule's commit boundary
/// defines a library-exportable scope-creating entity"; the engine handles I/O.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticLibraryExportSpec {
    pub kind: String,
    pub name: SemanticRuntimeValue,
}

/// Spec for the parser-agnostic `@import_from_library` directive
/// (`SV-EXH-PROOF.3.3.4.a` MVP-0).
///
/// On rule **entry** (before pre-predicates fire), the generator-emitted
/// `with_semantic_runtime_rule_transaction` reads the artifact for
/// `<kind>/<name>` from the configured library-in directory and merges its
/// facts into the current `SemanticRuntimeState`, making them visible to any
/// subsequent `@predicate has_fact(...)` check in the same parse.
///
/// A missing artifact is an `Err`; the `.3.3.3` IIFE ensures the rule's
/// semantic-state restore fires cleanly on that error path.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticLibraryImportSpec {
    pub kind: String,
    pub name: SemanticRuntimeValue,
}

/// `WS-DIRECTIVE.2`: the compiled payload of the grammar-level
/// `@whitespace_sensitive:` directive — the parser's declared LAYOUT policy.
///
/// Each `true` facet means the generated parser (and the interpreter) must
/// NOT auto-skip layout (whitespace/comments) at that point:
///
/// - `terminals`    — `match_string` must not skip leading layout,
/// - `regex_tokens` — `match_regex` must not skip leading layout,
/// - `trailing`     — `parse_full` must not consume trailing layout.
///
/// Surface syntax (parsed by [`compile_layout_sensitivity`]):
///
/// ```text
/// @whitespace_sensitive: true                          # all three facets
/// @whitespace_sensitive: { regex_tokens: true }        # granular (absent = false)
/// ```
///
/// The default (directive absent) is all-`false` — whitespace-INSENSITIVE,
/// i.e. the historical behavior of every grammar. This directive replaces
/// the retired grammar-NAME layout gate (`grammar_name != "regex"` /
/// `"systemverilogpreprocessor"`), so the layout policy is declared IN the
/// `.ebnf` per the EBNF-single-source-of-truth doctrine.
///
/// The directive is **compile-time only**: it never enters
/// `directives_by_rule` (no runtime semantics — the policy is burned into
/// the emitted parser code), so declaring it is emit-neutral for the
/// serialized runtime-annotations blob.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayoutSensitivity {
    pub terminals: bool,
    pub regex_tokens: bool,
    pub trailing: bool,
}

impl LayoutSensitivity {
    /// The `@whitespace_sensitive: true` shorthand — all three facets.
    pub const FULL: Self = Self {
        terminals: true,
        regex_tokens: true,
        trailing: true,
    };
}

/// `ENGINE-UNIVERSAL-SERVICES.129`: the characters the layout skipper takes as white space, declared by the
/// grammar-level `@whitespace_characters:` directive.
///
/// Which characters separate tokens is the LANGUAGE's to say: IEEE 1800 §5.3 counts the form feed, IEEE 1076 §15.3
/// the vertical tab, the form feed and the no-break space, RFC 8259 none of them. Through this leaf the skipper took
/// a space, a horizontal tab, a line feed and a carriage return for every grammar, so a SystemVerilog source with a
/// form feed between two tokens was refused (ledger `SV-0139`, `VHDL-0008`).
///
/// Surface syntax (parsed by [`compile_layout_whitespace`]): the COMPLETE set, by name, as the standard lists it:
///
/// ```text
/// @whitespace_characters: ["space", "horizontal_tab", "line_feed", "carriage_return", "form_feed"]
/// ```
///
/// The names are a closed vocabulary ([`WHITESPACE_CHARACTER_NAMES`]); a grammar file holds no invisible byte.
/// The set must hold the engine's four: the comment arms end a line at a line feed or a carriage return, and
/// the horizontal skipper is a space and a tab, so a set without one of them is refused rather than half honoured.
/// A grammar that declares nothing keeps the four, and its emitted parser is byte-identical to the one before.
///
/// Like `@whitespace_sensitive:` the directive is **compile-time only**: it never enters `directives_by_rule`.
/// The value is a set over the closed vocabulary, so it is `Copy` and the interpreter's policy stays `Copy`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayoutWhitespace {
    /// One bit per entry of [`WHITESPACE_CHARACTER_NAMES`] beyond the engine's four.
    extra_mask: u8,
}

/// The normalized directive name recognized by [`compile_layout_whitespace`].
pub const WHITESPACE_CHARACTERS_DIRECTIVE_NAME: &str = "whitespace_characters";

/// The closed vocabulary of `@whitespace_characters:`: a name and its character. The first
/// [`BASE_WHITESPACE_CHARACTER_COUNT`] are the engine's own four, which every declaration holds.
pub const WHITESPACE_CHARACTER_NAMES: [(&str, char); 7] = [
    ("space", ' '),
    ("horizontal_tab", '\t'),
    ("line_feed", '\n'),
    ("carriage_return", '\r'),
    ("vertical_tab", '\u{000B}'),
    ("form_feed", '\u{000C}'),
    ("no_break_space", '\u{00A0}'),
];

/// How many entries of [`WHITESPACE_CHARACTER_NAMES`] are the engine's own.
pub const BASE_WHITESPACE_CHARACTER_COUNT: usize = 4;

impl LayoutWhitespace {
    /// The declared characters beyond the engine's four, in the vocabulary's order.
    pub fn extra_characters(&self) -> Vec<char> {
        WHITESPACE_CHARACTER_NAMES[BASE_WHITESPACE_CHARACTER_COUNT..]
            .iter()
            .enumerate()
            .filter(|(bit, _)| self.extra_mask & (1 << bit) != 0)
            .map(|(_, (_, character))| *character)
            .collect()
    }

    /// The length in bytes of the white-space character `rest` begins with, if it begins with one: the single
    /// definition the parse-harness interpreter reads, and the one the emitted skipper is written from.
    pub fn leading_length(&self, rest: &[u8]) -> Option<usize> {
        let first = *rest.first()?;
        if matches!(first, b' ' | b'\t' | b'\n' | b'\r') {
            return Some(1);
        }
        if self.extra_mask == 0 {
            return None;
        }
        let mut buffer = [0u8; 4];
        self.extra_characters().into_iter().find_map(|character| {
            let encoded = character.encode_utf8(&mut buffer).as_bytes();
            rest.starts_with(encoded).then_some(encoded.len())
        })
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.129`: scan a grammar's semantic annotations for the grammar-level
/// `@whitespace_characters:` directive and compile it into a [`LayoutWhitespace`]. `Ok(None)` when the grammar
/// declares none (the engine's four). Identical duplicates are allowed, conflicting ones a hard error, exactly as
/// [`compile_layout_sensitivity`].
pub fn compile_layout_whitespace(annotations: &Annotations) -> Result<Option<LayoutWhitespace>, String> {
    let mut declared: Option<LayoutWhitespace> = None;
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some(name) = annotation.name() else {
            continue;
        };
        if name.trim().to_ascii_lowercase() != WHITESPACE_CHARACTERS_DIRECTIVE_NAME {
            continue;
        }
        let parsed = parse_layout_whitespace_payload(annotation.ast())?;
        match declared {
            Some(prior) if prior != parsed => {
                return Err(format!(
                    "@{WHITESPACE_CHARACTERS_DIRECTIVE_NAME}: declared more than once with conflicting payloads (first: {:?}; second: {:?}). Declare the grammar's white space exactly once.",
                    prior.extra_characters(),
                    parsed.extra_characters()
                ));
            }
            _ => declared = Some(parsed),
        }
    }
    Ok(declared)
}

/// Parses one `@whitespace_characters:` payload (see [`LayoutWhitespace`] for the form). `pub(crate)` so the
/// annotation validator lints the payload through the SAME parser that codegen compiles it with.
pub(crate) fn parse_layout_whitespace_payload(ast: &UnifiedSemanticAST) -> Result<LayoutWhitespace, String> {
    let vocabulary = || {
        WHITESPACE_CHARACTER_NAMES
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let usage = || {
        format!(
            "Directive '@whitespace_characters' expects the list of the grammar's white-space characters, by name, drawn from {{{}}}.",
            vocabulary()
        )
    };
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{} (payload is not a structured value)", usage()))?;
    let UnifiedSemanticValue::Array(items) = payload else {
        return Err(format!("{} (got a payload that is not a list: {payload:?})", usage()));
    };
    let mut seen = [false; WHITESPACE_CHARACTER_NAMES.len()];
    for item in items {
        let text = scalar_text(item)
            .ok_or_else(|| format!("@whitespace_characters: an element is not a name; got {item:?}."))?;
        let wanted = text.trim().to_ascii_lowercase();
        let index = WHITESPACE_CHARACTER_NAMES
            .iter()
            .position(|(name, _)| *name == wanted)
            .ok_or_else(|| {
                format!(
                    "@whitespace_characters: unknown character name '{wanted}'. Known names: {}.",
                    vocabulary()
                )
            })?;
        if seen[index] {
            return Err(format!("@whitespace_characters: '{wanted}' is named twice."));
        }
        seen[index] = true;
    }
    if let Some(missing) = (0..BASE_WHITESPACE_CHARACTER_COUNT).find(|index| !seen[*index]) {
        return Err(format!(
            "@whitespace_characters: the set must hold '{}': the layout skipper's line and comment handling reads the engine's four (space, horizontal_tab, line_feed, carriage_return), so a set without one of them is not supported.",
            WHITESPACE_CHARACTER_NAMES[missing].0
        ));
    }
    let mut extra_mask = 0u8;
    for (bit, index) in (BASE_WHITESPACE_CHARACTER_COUNT..WHITESPACE_CHARACTER_NAMES.len()).enumerate() {
        if seen[index] {
            extra_mask |= 1 << bit;
        }
    }
    Ok(LayoutWhitespace { extra_mask })
}

/// The normalized directive name recognized by [`compile_layout_sensitivity`].
pub const WHITESPACE_SENSITIVE_DIRECTIVE_NAME: &str = "whitespace_sensitive";

/// `WS-DIRECTIVE.2`: scan a grammar's semantic annotations for the
/// grammar-level `@whitespace_sensitive:` directive and compile it into a
/// [`LayoutSensitivity`]. Returns `Ok(None)` when the grammar declares no
/// layout policy (the whitespace-insensitive default).
///
/// Payload forms:
/// - scalar `true`  → [`LayoutSensitivity::FULL`],
/// - scalar `false` → all facets `false` (explicit default; allowed),
/// - object `{ terminals: <bool>, regex_tokens: <bool>, trailing: <bool> }`
///   — any subset of the three keys; an absent key means `false`; an
///   unknown key or non-boolean value is a hard compile error.
///
/// Duplicate declarations with IDENTICAL payloads are allowed (mirroring the
/// `@fact_kind` V-DECL-1 convenience); CONFLICTING payloads are a hard error.
/// Mechanically the directive binds to whichever rule follows it, but its
/// meaning is grammar-level, so every occurrence (rule- or branch-attached)
/// is merged through the same conflict check.
pub fn compile_layout_sensitivity(
    annotations: &Annotations,
) -> Result<Option<LayoutSensitivity>, String> {
    let mut declared: Option<LayoutSensitivity> = None;
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some(name) = annotation.name() else {
            continue;
        };
        if name.trim().to_ascii_lowercase() != WHITESPACE_SENSITIVE_DIRECTIVE_NAME {
            continue;
        }
        let parsed = parse_layout_sensitivity_payload(annotation.ast())?;
        match declared {
            Some(prior) if prior != parsed => {
                return Err(format!(
                    "@{WHITESPACE_SENSITIVE_DIRECTIVE_NAME}: declared more than once with conflicting payloads (first: {prior:?}; second: {parsed:?}). Declare the grammar's layout policy exactly once."
                ));
            }
            _ => declared = Some(parsed),
        }
    }
    Ok(declared)
}

/// Parses one `@whitespace_sensitive:` payload (see
/// [`compile_layout_sensitivity`] for the accepted forms). `pub(crate)` so
/// the annotation validator lints the payload through the SAME parser that
/// codegen compiles it with (no second dialect).
pub(crate) fn parse_layout_sensitivity_payload(
    ast: &UnifiedSemanticAST,
) -> Result<LayoutSensitivity, String> {
    const USAGE: &str = "Directive '@whitespace_sensitive' expects `true`, `false`, or an object with boolean fields drawn from {terminals, regex_tokens, trailing}.";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    if let Some(full) = scalar_bool(payload) {
        return Ok(if full {
            LayoutSensitivity::FULL
        } else {
            LayoutSensitivity::default()
        });
    }
    let properties = object_properties(payload)
        .ok_or_else(|| format!("{USAGE} (got a non-boolean, non-object payload: {payload:?})"))?;
    let mut sensitivity = LayoutSensitivity::default();
    for property in properties {
        let value = scalar_bool(&property.value).ok_or_else(|| {
            format!(
                "@whitespace_sensitive: field '{}' must be a boolean; got {:?}.",
                property.key, property.value
            )
        })?;
        match property.key.trim().to_ascii_lowercase().as_str() {
            "terminals" => sensitivity.terminals = value,
            "regex_tokens" => sensitivity.regex_tokens = value,
            "trailing" => sensitivity.trailing = value,
            other => {
                return Err(format!(
                    "@whitespace_sensitive: unknown field '{other}'. Known fields: terminals, regex_tokens, trailing."
                ));
            }
        }
    }
    Ok(sensitivity)
}

/// The normalized directive name recognized by [`rule_is_glued`].
pub const GLUED_DIRECTIVE_NAME: &str = "glued";

/// `GLUED-DIRECTIVE` (`ENGINE-UNIVERSAL-SERVICES.103`, opened by `SV-CORPUS-GRAD.3.55`): the
/// RULE-level `@glued: <bool>` directive. A rule declared `@glued: true` owns the ADJACENCY of its
/// regex terminals: the engine's pre-match layout skip (white space and unclaimed comment
/// introducers, `consume_layout_for_regex`) is disabled in front of every regex atom the rule
/// spells, so each atom must begin at the byte the previous element ended on. The one grammar-level
/// way to say what IEEE 1800-2017 Annex A footnote 44 says of a time literal — "the unsigned number
/// or fixed-point number in time_literal shall not be followed by white_space" — without folding the
/// number and the unit into one opaque regex (which would change every time literal's typed node):
/// `time_literal := number time_unit_glued` with `@glued: true` on `time_unit_glued` reads `1ns`
/// and refuses `1 ns`, so `#1 s = 0;` and `##1 s` keep their identifier `s`. A literal (string)
/// terminal takes the layout skip unconditionally (`match_string`), so codegen REFUSES a glued rule
/// that spells one rather than half-honour the promise. `pub(crate)` so the annotation validator
/// lints the payload through the SAME parser codegen compiles it with (no second dialect).
pub(crate) fn parse_glued_payload(ast: &UnifiedSemanticAST) -> Result<bool, String> {
    const USAGE: &str = "Directive '@glued' expects `true` or `false`";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    scalar_bool(payload).ok_or_else(|| format!("{USAGE} (got a non-boolean payload: {payload:?})"))
}

/// Is `rule` declared `@glued: true`? Reads the rule's own (rule-level) annotations only — a
/// branch-level `@glued` would gate one alternative's adjacency, which the layout decision (keyed
/// on the rule and the pattern) cannot express, so it is not read. Duplicate declarations with
/// identical payloads are allowed; conflicting payloads are an error the caller surfaces as a
/// generation failure (the interpreter's mirror reads the same function and refuses the same way).
pub(crate) fn rule_is_glued(annotations: Option<&Annotations>, rule: &str) -> Result<bool, String> {
    let Some(annotations) = annotations else {
        return Ok(false);
    };
    let Some(anns) = annotations.semantic_annotations.get(rule) else {
        return Ok(false);
    };
    let mut declared: Option<bool> = None;
    for ann in anns {
        if ann
            .name()
            .map(|n| n.trim().eq_ignore_ascii_case(GLUED_DIRECTIVE_NAME))
            != Some(true)
        {
            continue;
        }
        let value = parse_glued_payload(ann.ast())?;
        match declared {
            Some(prev) if prev != value => {
                return Err(format!(
                    "rule '{rule}': conflicting '@glued' declarations ({prev} and {value})"
                ));
            }
            _ => declared = Some(value),
        }
    }
    Ok(declared.unwrap_or(false))
}

/// The normalized directive name recognized by [`compile_default_profile`].
pub const DEFAULT_PROFILE_DIRECTIVE_NAME: &str = "default_profile";

/// `DEFAULT-PROFILE.2`: scan a grammar's semantic annotations for the
/// grammar-level `@default_profile:` directive and compile it into the
/// dialect-profile name an UNSPECIFIED requested profile resolves to.
/// Returns `Ok(None)` when the grammar declares none (an unspecified profile
/// stays unset — the permissive `rule_profile_is_enabled` default).
///
/// Payload form: ONE non-empty profile name (an identifier-shaped scalar such
/// as `pcre2` — ASCII alphanumerics, `_`, `-`). Anything else is a hard
/// compile error.
///
/// Duplicate declarations with IDENTICAL payloads are allowed (mirroring the
/// `@fact_kind` V-DECL-1 convenience); CONFLICTING payloads are a hard error.
/// Mechanically the directive binds to whichever rule follows it, but its
/// meaning is grammar-level, so every occurrence (rule- or branch-attached)
/// is merged through the same conflict check — exactly like
/// [`compile_layout_sensitivity`].
pub fn compile_default_profile(annotations: &Annotations) -> Result<Option<String>, String> {
    let mut declared: Option<String> = None;
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some(name) = annotation.name() else {
            continue;
        };
        if name.trim().to_ascii_lowercase() != DEFAULT_PROFILE_DIRECTIVE_NAME {
            continue;
        }
        let parsed = parse_default_profile_payload(annotation.ast())?;
        match &declared {
            Some(prior) if *prior != parsed => {
                return Err(format!(
                    "@{DEFAULT_PROFILE_DIRECTIVE_NAME}: declared more than once with conflicting payloads (first: {prior:?}; second: {parsed:?}). Declare the grammar's default profile exactly once."
                ));
            }
            _ => declared = Some(parsed),
        }
    }
    Ok(declared)
}

/// Parses one `@default_profile:` payload (see [`compile_default_profile`]
/// for the accepted form). `pub(crate)` so the annotation validator lints the
/// payload through the SAME parser that codegen compiles it with (no second
/// dialect).
pub(crate) fn parse_default_profile_payload(ast: &UnifiedSemanticAST) -> Result<String, String> {
    const USAGE: &str = "Directive '@default_profile' expects ONE non-empty profile name (an identifier-shaped scalar).";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    let text = scalar_text(payload)
        .ok_or_else(|| format!("{USAGE} (got a non-scalar payload: {payload:?})"))?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(format!("{USAGE} (payload is empty)"));
    }
    if !is_identifier_shaped_profile_name(trimmed) {
        return Err(format!(
            "@{DEFAULT_PROFILE_DIRECTIVE_NAME}: '{trimmed}' is not an identifier-shaped profile name (ASCII alphanumerics, '_', '-')."
        ));
    }
    Ok(trimmed.to_string())
}

/// The normalized directive name recognized by [`compile_entry_rule`].
pub const ENTRY_RULE_DIRECTIVE_NAME: &str = "entry";

/// `QUANT-PLUS-ITER.2`: put the declared entry rule (`@entry: true`) at index 0 of `rule_order`, where every consumer
/// reads the entry (code generation, the linter's roots, the interpreter), and refuse a grammar that declares none (the
/// director, 2026-07-26: *"A main EBNF file shall contain one and only one `@entry: true` attached to the proper rule"*).
/// The rest keeps its order; a grammar whose entry is already first is left as it is.
///
/// `ENGINE-UNIVERSAL-SERVICES.174`: this lived in `main.rs`, so only the command line did it. The library's interpreter
/// took `rule_order[0]`, and the left-recursion pass puts its helpers in front of the author's rules: a left-recursive
/// entry rule was read from its helper (`8-3-1` refused, `8` read and `-3-1` left). Every loader calls this now.
/// `first_written` is the first rule the author wrote, for the refusal's example; `rule_order[0]` may be a helper of
/// the pass (`expr_lr_base`), which is no rule to put `@entry: true` on.
pub fn order_declared_entry_first(
    grammar_name: &str,
    rule_order: &mut Vec<String>,
    annotations: Option<&Annotations>,
    first_written: Option<&str>,
) -> Result<(), String> {
    let declared = annotations
        .map(|annotations| compile_entry_rule(annotations).map_err(|err| format!("grammar '{grammar_name}': {err}")))
        .transpose()?
        .flatten();
    let Some(declared) = declared else {
        return Err(format!(
            "grammar '{grammar_name}': no entry rule is declared. A main EBNF file must contain one and only \
             one `@entry: true`, written directly above the rule where parsing starts:\n\
             \n    @entry: true\n    {} := …\n\n\
             (The first rule defined is no longer assumed to be the entry — relying on file \
             order silently changes the accepted language when rules are reordered.)",
            first_written.or(rule_order.first().map(String::as_str)).unwrap_or("<your entry rule>")
        ));
    };
    // Not reachable through the normal path: `compile_entry_rule` returns an ATTACHMENT key, so the rule exists. A
    // named error rather than an `unwrap`, so a caller that synthesizes annotations gets a diagnosis.
    let Some(index) = rule_order.iter().position(|rule| *rule == declared) else {
        return Err(format!(
            "grammar '{grammar_name}': '@entry: true' is attached to '{declared}', which is not in the grammar's rule set"
        ));
    };
    if index > 0 {
        let rule = rule_order.remove(index);
        rule_order.insert(0, rule);
    }
    Ok(())
}

/// `QUANT-PLUS-ITER.2`: scan a grammar's semantic annotations for the
/// `@entry: true` directive and return **the name of the rule it is attached
/// to** — the grammar's declared start symbol. Returns `Ok(None)` when no rule
/// declares it, in which case the entry stays `rule_order[0]`, the positional
/// default every tracked grammar relies on today.
///
/// WHY THIS EXISTS (director, 2026-07-26): in EBNF a grammar is a *set* of
/// productions — rule order is presentation, not semantics. PGEN honoured that
/// everywhere except one hidden place: the start symbol was whichever rule
/// happened to be written first, so reordering two definitions silently changed
/// the accepted language while `--lint-grammar` reported `unreachable_rules=0`
/// and exited 0 (measured, `QUANT-PLUS-ITER.1` — it cost a whole task-tree).
/// Declaring the entry makes file order irrelevant again, and satisfies the
/// standing directive that every user-controllable feature be declared IN the
/// EBNF rather than by a CLI flag or an engine table.
///
/// ⭐ SHAPE (director-corrected mid-design): this is a **rule-level** directive,
/// like `@profiles` / `@emit_fact` / `@recover` — it steers the rule it precedes.
/// It is deliberately NOT one of the three grammar-level directives
/// ([`compile_layout_sensitivity`], [`compile_default_profile`],
/// [`compile_profile_aliases`]), all of which `flat_map` over every rule and
/// **discard the attachment key**. "This rule is the start symbol" is
/// intrinsically a statement *about a rule*, so this compiler does the opposite:
/// the attachment key IS the answer. That also makes "declared entry does not
/// exist" unrepresentable rather than merely checked.
///
/// Payload: `true` — required only because the annotation grammar makes a
/// payload syntactically mandatory (`grammars/semantic_annotation.ebnf`:
/// `semantic_annotation := "@" … ":" … annotation_value`). A bare `@entry` is
/// accepted by the frontend and then **silently dropped** (measured: 0 mentions
/// in the raw AST), so it is not a viable spelling and is rejected here with a
/// clear reason rather than tolerated. `@entry: false` is accepted and means
/// "not the entry" (an explicit no-op), mirroring `@whitespace_sensitive: false`.
///
/// Increment 1 is single-entry by director decision: `@entry: true` on more than
/// one rule is a hard error naming both rules.
pub fn compile_entry_rule(annotations: &Annotations) -> Result<Option<String>, String> {
    let mut declared: Option<String> = None;

    // ANNOTATION-PLACEMENT: a directive the engine cannot honour in a given
    // placement must HALT with a clear reason — never be silently dropped. An
    // `@entry` written inside a rule body has no rule to name, so it is refused
    // explicitly. BOTH inline maps are checked: branch-start
    // (`branch_semantic_annotations`) AND mid-sequence
    // (`branch_mid_sequence_semantic_annotations`) — the latter is the map the
    // engine extracts and then never compiles, so a directive landing there would
    // otherwise vanish without a word. Deterministic: rule names sorted.
    let mut branch_rules: Vec<&String> = annotations.branch_semantic_annotations.keys().collect();
    branch_rules.sort();
    for rule in branch_rules {
        let found = annotations.branch_semantic_annotations[rule]
            .iter()
            .flatten()
            .any(is_entry_directive);
        if found {
            return Err(entry_placement_error(rule, "a branch of"));
        }
    }
    let mut mid_rules: Vec<&String> = annotations
        .branch_mid_sequence_semantic_annotations
        .keys()
        .collect();
    mid_rules.sort();
    for rule in mid_rules {
        let found = annotations.branch_mid_sequence_semantic_annotations[rule]
            .iter()
            .flatten()
            .any(|entry| is_entry_directive(&entry.annotation));
        if found {
            return Err(entry_placement_error(rule, "mid-sequence inside"));
        }
    }

    // Deterministic: iterate the attachment keys in sorted order so a
    // multi-declaration error names the same two rules on every run.
    let mut rules: Vec<&String> = annotations.semantic_annotations.keys().collect();
    rules.sort();
    for rule in rules {
        let Some(list) = annotations.semantic_annotations.get(rule) else {
            continue;
        };
        for annotation in list {
            let Some(name) = annotation.name() else {
                continue;
            };
            if name.trim().to_ascii_lowercase() != ENTRY_RULE_DIRECTIVE_NAME {
                continue;
            }
            if !parse_entry_rule_payload(annotation.ast())? {
                continue; // `@entry: false` — an explicit no-op.
            }
            match &declared {
                Some(prior) if prior != rule => {
                    return Err(format!(
                        "@{ENTRY_RULE_DIRECTIVE_NAME}: declared on more than one rule ('{prior}' and '{rule}'). \
                         A grammar has exactly ONE entry rule; declare it once."
                    ));
                }
                _ => declared = Some(rule.clone()),
            }
        }
    }
    Ok(declared)
}

/// Is this annotation the `@entry` directive (case-insensitive, trimmed)?
fn is_entry_directive(annotation: &SemanticAnnotation) -> bool {
    annotation
        .name()
        .is_some_and(|n| n.trim().to_ascii_lowercase() == ENTRY_RULE_DIRECTIVE_NAME)
}

/// The shared `@entry`-in-the-wrong-place diagnostic, so both inline placements
/// report the same contract in the same words.
fn entry_placement_error(rule: &str, placement: &str) -> String {
    format!(
        "@{ENTRY_RULE_DIRECTIVE_NAME}: found {placement} rule '{rule}'. \
         '@{ENTRY_RULE_DIRECTIVE_NAME}' marks a whole RULE as the grammar's entry, so it must be \
         written directly ABOVE the rule definition, not within one."
    )
}

/// Parses one `@entry:` payload (see [`compile_entry_rule`]). `pub(crate)` so the
/// annotation validator lints the payload through the SAME parser the loader
/// compiles it with (no second dialect).
pub(crate) fn parse_entry_rule_payload(ast: &UnifiedSemanticAST) -> Result<bool, String> {
    const USAGE: &str = "Directive '@entry' expects the boolean `true` (written `@entry: true`, directly above the grammar's entry rule).";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    scalar_bool(payload).ok_or_else(|| {
        format!("{USAGE} (got a non-boolean payload: {payload:?}). Note: the entry rule is identified by WHICH rule the annotation is attached to, so the payload does not name it.")
    })
}

/// The normalized directive name recognized by [`compile_profile_aliases`].
pub const PROFILE_ALIAS_DIRECTIVE_NAME: &str = "profile_alias";

/// `PROFILE-ALIAS.2`: scan a grammar's semantic annotations for the
/// grammar-level `@profile_alias:` directive(s) and compile them into ONE
/// merged map of request-spelling → canonical dialect-profile name. Returns
/// `Ok(None)` when the grammar declares none (requested profiles pass
/// through unresolved — today's behavior for every alias-free grammar).
///
/// Payload form: an object of `alias → canonical` pairs, e.g.
/// `{ "2017": sv_2017, "ieee1800-2017": sv_2017 }`. Keys may be quoted (for
/// spellings like `1364-2005`) or identifier-shaped; targets are
/// identifier-shaped profile names.
///
/// MERGE semantics (deliberately unlike `@default_profile`'s single scalar):
/// multiple declarations merge into one map — an alias table is naturally
/// declared in groups. Re-declaring the same alias (case-insensitive) with
/// the SAME target is tolerated; with a DIFFERENT target it is a hard
/// compile error.
///
/// Well-formedness (hard compile errors, both checked against the grammar's
/// declared profile universe — the union of every `@profiles` list payload
/// plus the `@default_profile` payload):
/// - every alias TARGET must be a declared canonical profile (catches typos
///   and forbids alias→alias chains structurally),
/// - no alias KEY may shadow a declared canonical profile name.
///
/// Alias keys are stored lowercased: the lookup contract is case-insensitive
/// on the request spelling, mirroring the emitted `rule_profile_is_enabled`
/// guard's `eq_ignore_ascii_case` comparison.
pub fn compile_profile_aliases(
    annotations: &Annotations,
) -> Result<Option<BTreeMap<String, String>>, String> {
    let mut declared: BTreeMap<String, String> = BTreeMap::new();
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some(name) = annotation.name() else {
            continue;
        };
        if name.trim().to_ascii_lowercase() != PROFILE_ALIAS_DIRECTIVE_NAME {
            continue;
        }
        for (alias, canonical) in parse_profile_alias_payload(annotation.ast())? {
            let key = alias.to_ascii_lowercase();
            match declared.get(&key) {
                Some(prior) if !prior.eq_ignore_ascii_case(&canonical) => {
                    return Err(format!(
                        "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' declared more than once with conflicting targets (first: '{prior}'; second: '{canonical}'). Declare each alias exactly once."
                    ));
                }
                _ => {
                    declared.insert(key, canonical);
                }
            }
        }
    }
    if declared.is_empty() {
        return Ok(None);
    }

    let universe = declared_profile_universe(annotations)?;
    if universe.is_empty() {
        return Err(format!(
            "@{PROFILE_ALIAS_DIRECTIVE_NAME}: the grammar declares profile aliases but no profiles (no `@profiles` lists and no `@default_profile`) — there is nothing to alias."
        ));
    }
    for (alias, canonical) in &declared {
        if !universe.contains(&canonical.to_ascii_lowercase()) {
            return Err(format!(
                "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' targets '{canonical}', which is not a profile this grammar declares (declared universe: {:?}).",
                universe.iter().collect::<Vec<_>>()
            ));
        }
        if universe.contains(alias) {
            return Err(format!(
                "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' shadows a declared canonical profile name — an alias may not redefine a real profile."
            ));
        }
    }
    Ok(Some(declared))
}

/// The normalized directive name recognized by [`compile_profile_includes`].
pub const PROFILE_INCLUDES_DIRECTIVE_NAME: &str = "profile_includes";

/// `ENGINE-UNIVERSAL-SERVICES.149`: scan a grammar's annotations for the grammar-level
/// `@profile_includes:` directive(s) and compile them into ONE map, profile → the profile it
/// includes (both canonical names, lowercased). `Ok(None)` when the grammar declares none.
///
/// `@profile_includes: { wide: strict }` states that profile `wide` accepts every text profile
/// `strict` accepts. The engine keeps the statement true by construction: a host that builds a
/// parser per parse reads a text once more under `strict` when the reading under `wide` refuses
/// it ([`read_with_profile_inclusion`]).
///
/// Hard compile errors: a name on either side that is not a declared canonical profile (an alias
/// is not one: the map is read after alias resolution); a profile that includes itself; a profile
/// declared with two different included profiles; an included profile that itself includes one
/// (a chain, not built until a grammar needs one).
pub fn compile_profile_includes(
    annotations: &Annotations,
) -> Result<Option<BTreeMap<String, String>>, String> {
    let mut declared: BTreeMap<String, String> = BTreeMap::new();
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some(name) = annotation.name() else {
            continue;
        };
        if name.trim().to_ascii_lowercase() != PROFILE_INCLUDES_DIRECTIVE_NAME {
            continue;
        }
        for (including, included) in parse_profile_includes_payload(annotation.ast())? {
            let key = including.to_ascii_lowercase();
            let value = included.to_ascii_lowercase();
            match declared.get(&key) {
                Some(prior) if *prior != value => {
                    return Err(format!(
                        "@{PROFILE_INCLUDES_DIRECTIVE_NAME}: profile '{including}' is declared with two included profiles ('{prior}' and '{included}'). A profile includes ONE profile."
                    ));
                }
                _ => {
                    declared.insert(key, value);
                }
            }
        }
    }
    if declared.is_empty() {
        return Ok(None);
    }
    let universe = declared_profile_universe(annotations)?;
    for (including, included) in &declared {
        for name in [including, included] {
            if !universe.contains(name) {
                return Err(format!(
                    "@{PROFILE_INCLUDES_DIRECTIVE_NAME}: '{name}' is not a profile this grammar declares (declared universe: {:?}). An alias is not accepted here.",
                    universe.iter().collect::<Vec<_>>()
                ));
            }
        }
        if including == included {
            return Err(format!(
                "@{PROFILE_INCLUDES_DIRECTIVE_NAME}: profile '{including}' includes itself."
            ));
        }
        if declared.contains_key(included) {
            return Err(format!(
                "@{PROFILE_INCLUDES_DIRECTIVE_NAME}: profile '{including}' includes '{included}', which itself includes a profile. A chain is not supported: a text gets at most two readings."
            ));
        }
    }
    Ok(Some(declared))
}

/// `ENGINE-UNIVERSAL-SERVICES.149`: the profile a host reads a text under once more, as an owned
/// name: what [`read_with_profile_inclusion`]'s `attempt` returns beside its result. `profile` is
/// the parser's resolved profile (`grammar_profile()`), so an unspecified request reads the
/// grammar's default.
pub fn profile_included_for(
    profile: Option<&str>,
    compiled: &CompiledSemanticRuntimeAnnotations,
) -> Option<String> {
    profile
        .and_then(|profile| compiled.profile_included_by(profile))
        .map(str::to_string)
}

/// `ENGINE-UNIVERSAL-SERVICES.149`: ONE TEXT, AT MOST TWO READINGS.
///
/// `attempt(profile)` builds a parser, reads the text under `profile`, and returns the result
/// with the profile that the parser's own profile includes ([`profile_included_for`]). When the
/// first reading refuses and a profile is included, the text is read once more under it, by a
/// NEW parser: a parser runs one whole parse (`.126`). An accepting second reading is the
/// answer. When it refuses too, the answer is the FIRST refusal, the one of the profile that was
/// asked for. What the second reading says it includes is not read: a chain is a compile error.
pub fn read_with_profile_inclusion<T, E>(
    profile: Option<&str>,
    mut attempt: impl FnMut(Option<&str>) -> (Result<T, E>, Option<String>),
) -> Result<T, E> {
    match attempt(profile) {
        (Err(refusal), Some(included)) => match attempt(Some(included.as_str())).0 {
            Ok(accepted) => Ok(accepted),
            Err(_) => Err(refusal),
        },
        (first, _) => first,
    }
}

/// The grammar's declared dialect-profile universe: the lowercased union of
/// every `@profiles` list payload (rule- and branch-level) plus the
/// `@default_profile` payload. Used by [`compile_profile_aliases`] to
/// validate alias targets and keys.
/// `ENGINE-UNIVERSAL-SERVICES.112`: the grammar's declared PROFILE UNIVERSE — every value any
/// `@profiles:` directive in the grammar names, lowercased and sorted — as the generator emits it
/// into the parser (`GRAMMAR_PROFILES`), so a consumer reads a family's dialects from the artifact
/// the grammar produced and never types them. The same set `compile_profile_aliases` validates
/// alias targets against; an unprofiled grammar yields an empty list.
pub fn compile_profile_universe(annotations: &Annotations) -> Result<Vec<String>, String> {
    Ok(declared_profile_universe(annotations)?.into_iter().collect())
}

/// `ENGINE-UNIVERSAL-SERVICES.171`: the profile a tool was asked for, resolved through the grammar's own
/// `@profile_alias` and lowercased, or refused when the grammar declares profiles and not this one. A
/// grammar that declares none filters nothing, so the name passes through. Without this check a
/// misspelt profile dropped every rule under a profile and the reading looked like a verdict.
pub fn check_requested_profile(
    annotations: &Annotations,
    requested: &str,
) -> Result<String, String> {
    resolve_requested_profile(annotations, requested)?.map_err(|declared| {
        format!(
            "profile '{}' is not declared by this grammar, which declares {}",
            requested.trim(),
            declared.join(", ")
        )
    })
}

/// `ENGINE-UNIVERSAL-SERVICES.176`: [`check_requested_profile`]'s verdict, typed, for a caller that reports an
/// undeclared profile as an error of its own (the library interpreter's `InterpretError::UnknownProfile`, the
/// exit code of `ast_pipeline`). `Ok(Ok(resolved))`: a profile the grammar declares, resolved through its
/// `@profile_alias` map and lowercased, or any name for a grammar that declares none. `Ok(Err(declared))`: a
/// profile the grammar does not declare, with the grammar's profile universe, sorted. `Err`: the grammar's
/// profile directives do not compile.
pub fn resolve_requested_profile(
    annotations: &Annotations,
    requested: &str,
) -> Result<Result<String, Vec<String>>, String> {
    let requested = requested.trim();
    let resolved = compile_profile_aliases(annotations)?
        .and_then(|aliases| aliases.get(&requested.to_ascii_lowercase()).cloned())
        .unwrap_or_else(|| requested.to_string())
        .to_ascii_lowercase();
    let universe = declared_profile_universe(annotations)?;
    if universe.is_empty() || universe.contains(&resolved) {
        return Ok(Ok(resolved));
    }
    Ok(Err(universe.into_iter().collect()))
}

fn declared_profile_universe(annotations: &Annotations) -> Result<BTreeSet<String>, String> {
    use super::semantic_directive_registry::{
        parse_semantic_string_list, semantic_directive_name_payload,
    };
    let mut universe = BTreeSet::new();
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some((name, payload)) = semantic_directive_name_payload(annotation) else {
            continue;
        };
        if name != "profiles" {
            continue;
        }
        if let Some(values) = parse_semantic_string_list(&payload) {
            universe.extend(
                values
                    .into_iter()
                    .map(|value| value.trim().to_ascii_lowercase())
                    .filter(|value| !value.is_empty()),
            );
        }
    }
    if let Some(default_profile) = compile_default_profile(annotations)? {
        universe.insert(default_profile.to_ascii_lowercase());
    }
    Ok(universe)
}

/// Parses one `@profile_alias:` payload (see [`compile_profile_aliases`] for
/// the accepted form). `pub(crate)` so the annotation validator lints the
/// payload through the SAME parser that codegen compiles it with (no second
/// dialect).
pub(crate) fn parse_profile_alias_payload(
    ast: &UnifiedSemanticAST,
) -> Result<Vec<(String, String)>, String> {
    const USAGE: &str = "Directive '@profile_alias' expects an object of alias → canonical-profile pairs, e.g. `{ \"short\": edition_a, \"standard-name\": edition_a }` (aliases for a profile the grammar declares).";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    let properties = object_properties(payload)
        .ok_or_else(|| format!("{USAGE} (got a non-object payload: {payload:?})"))?;
    if properties.is_empty() {
        return Err(format!("{USAGE} (the object is empty)"));
    }
    let mut pairs = Vec::with_capacity(properties.len());
    for property in properties {
        let alias = property.key.trim();
        if alias.is_empty() {
            return Err(format!("{USAGE} (an alias spelling is empty)"));
        }
        if !is_identifier_shaped_profile_name(alias) {
            return Err(format!(
                "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' is not an identifier-shaped spelling (ASCII alphanumerics, '_', '-')."
            ));
        }
        let canonical = scalar_text(&property.value).map(str::trim).ok_or_else(|| {
            format!(
                "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' must target ONE profile name; got {:?}.",
                property.value
            )
        })?;
        if canonical.is_empty() {
            return Err(format!(
                "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' targets an empty profile name."
            ));
        }
        if !is_identifier_shaped_profile_name(canonical) {
            return Err(format!(
                "@{PROFILE_ALIAS_DIRECTIVE_NAME}: alias '{alias}' targets '{canonical}', which is not an identifier-shaped profile name (ASCII alphanumerics, '_', '-')."
            ));
        }
        pairs.push((alias.to_string(), canonical.to_string()));
    }
    Ok(pairs)
}

/// Parses one `@profile_includes:` payload (see [`compile_profile_includes`]). `pub(crate)` so
/// the annotation validator lints the payload through the SAME parser codegen compiles it with.
pub(crate) fn parse_profile_includes_payload(
    ast: &UnifiedSemanticAST,
) -> Result<Vec<(String, String)>, String> {
    const USAGE: &str = "Directive '@profile_includes' expects an object of profile → included-profile pairs, e.g. `{ wide: strict }` (profile `wide` accepts every text profile `strict` accepts)";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    let properties = object_properties(payload)
        .ok_or_else(|| format!("{USAGE} (got a non-object payload: {payload:?})"))?;
    if properties.is_empty() {
        return Err(format!("{USAGE} (the object is empty)"));
    }
    let mut pairs = Vec::with_capacity(properties.len());
    for property in properties {
        let including = property.key.trim();
        let included = scalar_text(&property.value).map(str::trim).ok_or_else(|| {
            format!(
                "@{PROFILE_INCLUDES_DIRECTIVE_NAME}: profile '{including}' must include ONE profile name; got {:?}.",
                property.value
            )
        })?;
        for name in [including, included] {
            if name.is_empty() || !is_identifier_shaped_profile_name(name) {
                return Err(format!(
                    "@{PROFILE_INCLUDES_DIRECTIVE_NAME}: '{name}' is not an identifier-shaped profile name (ASCII alphanumerics, '_', '-')."
                ));
            }
        }
        pairs.push((including.to_string(), included.to_string()));
    }
    Ok(pairs)
}

/// `ENGINE-UNIVERSAL-SERVICES.154`: the normalized name of the directive [`compile_tree_measures`] reads.
pub const TREE_MEASURE_DIRECTIVE_NAME: &str = "tree_measure";

/// `ENGINE-UNIVERSAL-SERVICES.154`: `@predicate: { name: tree_measure_holds, args: [NAME], phase: final }`: is every
/// node that the named measure bounds within its bounds. Answered at the end of the parse, over the finished tree.
pub(crate) const TREE_MEASURE_HOLDS: &str = "tree_measure_holds";

/// `ENGINE-UNIVERSAL-SERVICES.139`: a rule with a `phase: choose` question asks one, on the rule itself, and each of its
/// alternatives returns an object with the two fields `if_so` and `if_not` and no other.
fn check_late_choices(
    annotations: &Annotations,
    directives_by_rule: &FxHashMap<String, Vec<SemanticRuntimeDirective>>,
    branch_directives_by_rule: &FxHashMap<String, Vec<Vec<SemanticRuntimeDirective>>>,
) -> Result<(), String> {
    let asks = |list: &[SemanticRuntimeDirective]| list.iter().filter(|directive| directive.late_choice().is_some()).count();
    let mut on_a_branch: Vec<_> =
        branch_directives_by_rule.iter().filter(|(_, branches)| branches.iter().any(|list| asks(list) > 0)).collect();
    on_a_branch.sort_by_key(|(rule_name, _)| *rule_name);
    if let Some((rule_name, _)) = on_a_branch.first() {
        return Err(format!(
            "Rule '{rule_name}': a '@predicate' of `phase: choose` stands on a rule, not on one of its alternatives; give the alternative a rule of its own"
        ));
    }
    let mut asking: Vec<_> = directives_by_rule.iter().filter(|(_, list)| asks(list) > 0).collect();
    asking.sort_by_key(|(rule_name, _)| *rule_name);
    for (rule_name, list) in asking {
        if asks(list) > 1 {
            return Err(format!("Rule '{rule_name}': one '@predicate' of `phase: choose` chooses its node, and it has {}", asks(list)));
        }
        // The rule returns an object, so a captured position is out of reach: it would resolve to nothing, and the rule
        // would refuse every text.
        if list.iter().filter_map(|directive| directive.late_choice()).any(|spec| spec.args.iter().any(predicate_arg_is_positional_reference)) {
            return Err(format!(
                "Rule '{rule_name}': a '@predicate' of `phase: choose` names a field of what the rule returns, as `$if_so.name`, and no position"
            ));
        }
        let returns_both = |branch: &Option<super::BranchAnnotation>| {
            matches!(
                branch.as_ref().and_then(|branch| branch.parsed_ast.as_ref()),
                Some(super::UnifiedReturnAST::Object { properties })
                    if properties.len() == CHOICE_FIELDS.len() && CHOICE_FIELDS.iter().all(|field| properties.contains_key(*field))
            )
        };
        if !annotations
            .branch_return_annotations
            .get(rule_name)
            .is_some_and(|branches| !branches.is_empty() && branches.iter().all(returns_both))
        {
            return Err(format!(
                "Rule '{rule_name}': a '@predicate' of `phase: choose` chooses between two nodes, so each alternative returns `{{if_so: …, if_not: …}}`"
            ));
        }
    }
    Ok(())
}

/// Parses one `@tree_measure:` payload. `pub(crate)` so the annotation validator lints the payload with the parser
/// codegen compiles it with.
pub(crate) fn parse_tree_measure_payload(ast: &UnifiedSemanticAST) -> Result<tree_measure::DeclaredMeasure, String> {
    ast.structured_value()
        .ok_or_else(|| "the payload is not a structured value".to_string())
        .and_then(tree_measure::Payload::read)
        .map_err(|err| format!("@{TREE_MEASURE_DIRECTIVE_NAME}: {err}"))
}

/// `ENGINE-UNIVERSAL-SERVICES.154`: the measures a grammar declares (see [`crate::ast_pipeline::tree_measure`]).
///
/// Hard compile errors: a malformed table, a name declared twice, a measure no rule asks about, a question about a
/// measure nobody declares or at another phase than `final`, and a numbering fact kind that no rule emits.
fn compile_tree_measures<'a>(
    annotations: &Annotations,
    directives: impl Iterator<Item = (&'a str, &'a SemanticRuntimeDirective)>,
) -> Result<Vec<TreeMeasure>, String> {
    let mut declared: Vec<tree_measure::DeclaredMeasure> = Vec::new();
    let rule_level = annotations.semantic_annotations.values().flat_map(|list| list.iter());
    let branch_level =
        annotations.branch_semantic_annotations.values().flat_map(|branches| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        if annotation.name().is_some_and(|name| name.trim().eq_ignore_ascii_case(TREE_MEASURE_DIRECTIVE_NAME)) {
            let measure = parse_tree_measure_payload(annotation.ast())?;
            if declared.iter().any(|other| other.name() == measure.name()) {
                return Err(format!("@{TREE_MEASURE_DIRECTIVE_NAME}: `{}` is declared twice", measure.name()));
            }
            declared.push(measure);
        }
    }
    let mut measures = declared
        .iter()
        .map(|measure| measure.table(&declared))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("@{TREE_MEASURE_DIRECTIVE_NAME}: {err}"))?;
    measures.sort_by(|a, b| a.name.cmp(&b.name));
    let mut asked = std::collections::BTreeSet::new();
    let mut emitted = std::collections::BTreeSet::new();
    for (rule_name, directive) in directives {
        match directive {
            SemanticRuntimeDirective::EmitFact(spec) => {
                emitted.insert(spec.kind.to_ascii_lowercase());
            }
            SemanticRuntimeDirective::Predicate(spec) if spec.name.trim().eq_ignore_ascii_case(TREE_MEASURE_HOLDS) => {
                let name = spec.args.first().and_then(scalar_text).unwrap_or_default();
                if !measures.iter().any(|measure| measure.name == name) {
                    return Err(format!(
                        "Rule '{rule_name}': '{TREE_MEASURE_HOLDS}' asks about '{name}', and no @{TREE_MEASURE_DIRECTIVE_NAME} declares it"
                    ));
                }
                if spec.phase != SemanticPredicatePhase::Final {
                    return Err(format!(
                        "Rule '{rule_name}': '{TREE_MEASURE_HOLDS}' is asked over the finished tree and needs `phase: final`"
                    ));
                }
                asked.insert(name.to_string());
            }
            _ => {}
        }
    }
    for measure in &measures {
        if !asked.contains(&measure.name) {
            return Err(format!(
                "@{TREE_MEASURE_DIRECTIVE_NAME}: no rule asks about `{}` with '{TREE_MEASURE_HOLDS}'",
                measure.name
            ));
        }
        for kind in measure.number_kind.iter().chain(&measure.unnumbered_kind) {
            if !emitted.contains(&kind.to_ascii_lowercase()) {
                return Err(format!(
                    "@{TREE_MEASURE_DIRECTIVE_NAME}: `{}` reads the facts of the kind '{kind}', and no @emit_fact emits one",
                    measure.name
                ));
            }
        }
    }
    Ok(measures)
}

/// `ENGINE-UNIVERSAL-SERVICES.139`: the key of an undecided node, which is its question.
fn late_choice_key(question: &SemanticPredicateSpec) -> String {
    format!("{}{:?}", question.name.trim(), question.args)
}

/// The normalized directive name recognized by [`compile_quantified_separators`].
pub const QUANTIFIED_SEPARATOR_DIRECTIVE_NAME: &str = "quantified_separator";

/// `ENGINE-UNIVERSAL-SERVICES.148`: the normalized name of the directive that declares a witness, a text of the
/// grammar's language declared on the rule its parse commits. The certificate alone reads it
/// (`grammar_wellformedness::collect_declared_witnesses`). It steers neither the parser nor the generator and
/// compiles to no runtime directive, so the rule it stands on keeps the fast-path emission.
pub const DECLARED_WITNESS_DIRECTIVE_NAME: &str = "witness";

/// `STIMULI-SIGNOFF.12`: the RULE-level `@quantified_separator:` directive —
/// the grammar-declared lexical-cohesion property for STACKED quantified
/// renderings of the annotated rule.
///
/// When the stimuli generator joins successive iterations of a quantified
/// rule reference (`item*` / `item+` / bounded forms) and the referenced rule
/// declares this directive, it inserts `insert` between two non-empty
/// adjacent renderings UNLESS the junction is already separated — i.e. the
/// output so far ends with, or the incoming rendering starts with, any
/// `satisfied_by` spelling.
///
/// Surface syntax (parsed by [`parse_quantified_separator_payload`]):
///
/// ```text
/// @quantified_separator: "\n"                                    # shorthand: satisfied only by itself
/// @quantified_separator: { insert: "\n", satisfied_by: ["\n", "\r\n"] }
/// ```
///
/// `satisfied_by` must contain `insert` (a junction that already carries the
/// inserted text IS separated); alternate spellings (e.g. `"\r\n"` when the
/// grammar's own `newline` token is `/\r?\n/`) are GRAMMAR knowledge and are
/// declared here, never hardcoded in the engine. This directive replaces the
/// retired generator name-gate (`grammar_name == "systemverilog_preprocessor"`
/// + four container-rule names), per the EBNF-single-source-of-truth doctrine.
///
/// The directive is **generation-side only** (`StimuliSteering`): it never
/// enters `directives_by_rule`, so declaring it is emit-neutral for every
/// generated parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantifiedSeparatorPolicy {
    /// The literal text inserted between two adjacent quantified renderings.
    pub insert: String,
    /// The junction spellings that count as "already separated" (always
    /// includes `insert`).
    pub satisfied_by: Vec<String>,
}

/// `STIMULI-SIGNOFF.12`: scan a grammar's RULE-level semantic annotations for
/// `@quantified_separator:` directives and compile them into a per-rule
/// policy map. The map is keyed by the ANNOTATED rule (the rule whose stacked
/// renderings need separating), with a per-rule verdict so one malformed
/// payload poisons exactly the rules it annotates — the generator fails
/// loudly at the first join that would need the broken policy, and the
/// annotation validator lints the same payloads statically.
///
/// Duplicate declarations on one rule with IDENTICAL payloads are allowed
/// (the `@fact_kind` V-DECL-1 convenience); CONFLICTING payloads are that
/// rule's compile error. A BRANCH-level occurrence is rejected (per-branch
/// separator cohesion is not a meaningful property — the directive describes
/// the rule's whole rendering).
/// `ENGINE-UNIVERSAL-SERVICES.123` — the clause a grammar named for an input it refused, read by a
/// second pass over that input with the grammar's `@refusal` rules live (a generated parser's
/// `read_refusal`, the interpreter's `interpret_read_refusal`). The first pass never enters those
/// rules, so a refusal reading can only label a verdict, never move one.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GrammarRefusal {
    /// The grammar's stable name for this refusal (`@refusal: { code: "…" }`).
    pub code: String,
    /// The sentence the grammar wrote for it (`@refusal: { clause: "…" }`).
    pub clause: String,
    /// The `@refusal` rule that matched.
    pub rule: String,
    /// Where it matched, as byte offsets of the input.
    pub start: usize,
    pub end: usize,
}

/// `ENGINE-UNIVERSAL-SERVICES.123`: the payload of one `@refusal:` directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalDirective {
    pub code: String,
    pub clause: String,
}

pub const REFUSAL_DIRECTIVE_NAME: &str = "refusal";

/// `ENGINE-UNIVERSAL-SERVICES.123`: every rule carrying `@refusal:` and its payload, in rule-name
/// order. A rule-level directive only: on a branch it is an `Err` under that rule, because the
/// directive gates a whole rule and its position is what the grammar chooses by referencing it.
pub fn compile_refusal_directives(
    annotations: &Annotations,
) -> BTreeMap<String, Result<RefusalDirective, String>> {
    let mut compiled: BTreeMap<String, Result<RefusalDirective, String>> = BTreeMap::new();
    for (rule, list) in &annotations.semantic_annotations {
        for annotation in list {
            let Some(name) = annotation.name() else {
                continue;
            };
            if name.trim().to_ascii_lowercase() != REFUSAL_DIRECTIVE_NAME {
                continue;
            }
            let parsed = parse_refusal_payload(annotation.ast());
            let value = match compiled.get(rule) {
                Some(Ok(prior)) if parsed.as_ref().is_ok_and(|current| current != prior) => {
                    Err(format!("@{REFUSAL_DIRECTIVE_NAME}: rule '{rule}' declares conflicting payloads"))
                }
                Some(Err(prior)) => Err(prior.clone()),
                _ => parsed,
            };
            compiled.insert(rule.clone(), value);
        }
    }
    for (rule, branches) in &annotations.branch_semantic_annotations {
        let on_branch = branches.iter().flatten().any(|annotation| {
            annotation
                .name()
                .is_some_and(|name| name.trim().to_ascii_lowercase() == REFUSAL_DIRECTIVE_NAME)
        });
        if on_branch {
            compiled.insert(
                rule.clone(),
                Err(format!(
                    "@{REFUSAL_DIRECTIVE_NAME}: rule '{rule}' attaches the directive to a branch; it is rule-level"
                )),
            );
        }
    }
    compiled
}

/// Parses one `@refusal:` payload, `{ code: "snake_case_name", clause: "the sentence" }`. `pub(crate)`
/// so the annotation validator lints it through the same parser codegen compiles it with.
pub(crate) fn parse_refusal_payload(ast: &UnifiedSemanticAST) -> Result<RefusalDirective, String> {
    const USAGE: &str =
        "Directive '@refusal' expects { code: \"snake_case_name\", clause: \"the sentence the refusal names\" }";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    let properties =
        object_properties(payload).ok_or_else(|| format!("{USAGE} (got {payload:?})"))?;
    let mut code: Option<String> = None;
    let mut clause: Option<String> = None;
    for prop in properties {
        let UnifiedSemanticValue::String(text) = &prop.value else {
            return Err(format!("{USAGE} (field '{}' must be a quoted string)", prop.key));
        };
        match prop.key.trim().to_ascii_lowercase().as_str() {
            "code" => code = Some(text.clone()),
            "clause" => clause = Some(text.clone()),
            other => return Err(format!("{USAGE} (unknown field '{other}')")),
        }
    }
    let code = code.ok_or_else(|| format!("{USAGE} (code is missing)"))?;
    let clause = clause.ok_or_else(|| format!("{USAGE} (clause is missing)"))?;
    let well_named = code.starts_with(|c: char| c.is_ascii_lowercase())
        && code.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !well_named {
        return Err(format!("{USAGE} (code '{code}' is not snake_case)"));
    }
    if clause.trim().is_empty() {
        return Err(format!("{USAGE} (clause is empty)"));
    }
    Ok(RefusalDirective { code, clause })
}

pub fn compile_quantified_separators(
    annotations: &Annotations,
) -> BTreeMap<String, Result<QuantifiedSeparatorPolicy, String>> {
    let mut compiled: BTreeMap<String, Result<QuantifiedSeparatorPolicy, String>> =
        BTreeMap::new();
    for (rule, list) in &annotations.semantic_annotations {
        for annotation in list {
            let Some(name) = annotation.name() else {
                continue;
            };
            if name.trim().to_ascii_lowercase() != QUANTIFIED_SEPARATOR_DIRECTIVE_NAME {
                continue;
            }
            let parsed = parse_quantified_separator_payload(annotation.ast());
            match (compiled.get(rule), &parsed) {
                (Some(Ok(prior)), Ok(current)) if prior != current => {
                    compiled.insert(
                        rule.clone(),
                        Err(format!(
                            "@{QUANTIFIED_SEPARATOR_DIRECTIVE_NAME}: rule '{rule}' declares conflicting payloads (first: {prior:?}; second: {current:?}). Declare the rule's separator exactly once."
                        )),
                    );
                }
                (Some(Err(_)), _) => {}
                _ => {
                    compiled.insert(rule.clone(), parsed);
                }
            }
        }
    }
    for (rule, branches) in &annotations.branch_semantic_annotations {
        for list in branches {
            for annotation in list {
                let Some(name) = annotation.name() else {
                    continue;
                };
                if name.trim().to_ascii_lowercase() == QUANTIFIED_SEPARATOR_DIRECTIVE_NAME {
                    compiled.insert(
                        rule.clone(),
                        Err(format!(
                            "@{QUANTIFIED_SEPARATOR_DIRECTIVE_NAME}: rule '{rule}' attaches the directive to a BRANCH; it is a whole-rule property — declare it at rule level."
                        )),
                    );
                }
            }
        }
    }
    compiled
}

/// Parses one `@quantified_separator:` payload (see
/// [`compile_quantified_separators`] for the accepted forms). `pub(crate)` so
/// the annotation validator lints the payload through the SAME parser the
/// stimuli generator compiles it with (no second dialect).
pub(crate) fn parse_quantified_separator_payload(
    ast: &UnifiedSemanticAST,
) -> Result<QuantifiedSeparatorPolicy, String> {
    const USAGE: &str = "Directive '@quantified_separator' expects a non-empty quoted separator string (e.g. \"\\n\") or an object { insert: \"...\", satisfied_by: [\"...\", ...] } whose satisfied_by list contains insert.";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    let quoted_string = |value: &UnifiedSemanticValue, field: &str| -> Result<String, String> {
        match value {
            UnifiedSemanticValue::String(text) if !text.is_empty() => Ok(text.clone()),
            UnifiedSemanticValue::String(_) => {
                Err(format!("{USAGE} ({field} is an empty string)"))
            }
            other => Err(format!(
                "{USAGE} ({field} must be a quoted string; got {other:?})"
            )),
        }
    };
    if let UnifiedSemanticValue::String(_) = payload {
        let insert = quoted_string(payload, "the separator")?;
        return Ok(QuantifiedSeparatorPolicy {
            satisfied_by: vec![insert.clone()],
            insert,
        });
    }
    let properties = object_properties(payload)
        .ok_or_else(|| format!("{USAGE} (got a non-string, non-object payload: {payload:?})"))?;
    let mut insert: Option<String> = None;
    let mut satisfied_by: Option<Vec<String>> = None;
    for prop in properties {
        match prop.key.trim().to_ascii_lowercase().as_str() {
            "insert" => insert = Some(quoted_string(&prop.value, "insert")?),
            "satisfied_by" => {
                let UnifiedSemanticValue::Array(items) = &prop.value else {
                    return Err(format!(
                        "{USAGE} (satisfied_by must be an array of quoted strings; got {:?})",
                        prop.value
                    ));
                };
                if items.is_empty() {
                    return Err(format!("{USAGE} (satisfied_by is empty)"));
                }
                let mut spellings = Vec::with_capacity(items.len());
                for item in items {
                    spellings.push(quoted_string(item, "a satisfied_by entry")?);
                }
                satisfied_by = Some(spellings);
            }
            other => {
                return Err(format!(
                    "@{QUANTIFIED_SEPARATOR_DIRECTIVE_NAME}: unknown field '{other}'. Known fields: insert, satisfied_by."
                ));
            }
        }
    }
    let insert = insert.ok_or_else(|| format!("{USAGE} (missing the required insert field)"))?;
    let satisfied_by = satisfied_by.unwrap_or_else(|| vec![insert.clone()]);
    if !satisfied_by.contains(&insert) {
        return Err(format!(
            "@{QUANTIFIED_SEPARATOR_DIRECTIVE_NAME}: satisfied_by {satisfied_by:?} must contain the insert string {insert:?} (a junction already carrying the inserted text IS separated)."
        ));
    }
    Ok(QuantifiedSeparatorPolicy {
        insert,
        satisfied_by,
    })
}

/// `STIMULI-SIGNOFF.13.4`: the GENERATION-SIDE duals of `@emit_fact` /
/// `@predicate` — for cross-referential constraints whose PARSE-time
/// evaluation is unsound (forward references are legal, e.g. the regex
/// scan-substring capture list) but whose GENERATION-time enforcement over
/// the already-generated prefix is a sound subset.
///
/// Both are `StimuliSteering` directives: they compile to ZERO runtime
/// directives (never enter `directives_by_rule`), so declaring them is
/// emit-neutral for every generated parser and invisible to the
/// parse-harness interpreter. Their payloads are EXACTLY the `@emit_fact` /
/// `@predicate` payload schemas, parsed by the same parsers (no second
/// dialect):
///
/// ```text
/// @gen_emit_fact: { kind: regex_capture_name, name: $name }
/// @gen_predicate: { name: has_fact, args: [regex_capture_name, $text], phase: post }
/// @gen_predicate: { name: fact_count_at_least, args: [regex_capture_group, $value], phase: post }
/// ```
///
/// The stimuli generator folds `@gen_emit_fact` into its generation-time
/// store emission and `@gen_predicate` into its count-prune / prelude maps,
/// and derives a render-time VALUE DRAW from the predicate shape
/// (`has_fact(K, $ref)` → the rule's whole render is drawn from the live
/// `K`-fact names; `fact_count_at_least(K, $ref)` → drawn from
/// `1..=count(K)`). See `stimuli_generator::compute_store_aware_gen_directives`.
pub const GEN_EMIT_FACT_DIRECTIVE_NAME: &str = "gen_emit_fact";
pub const GEN_PREDICATE_DIRECTIVE_NAME: &str = "gen_predicate";

/// `STIMULI-SIGNOFF.13.4`: parse a `@gen_emit_fact:` payload through the SAME
/// parser `@emit_fact` uses, so the generation-side dual can never grow a
/// second payload dialect. `pub(crate)` for the annotation validator + the
/// stimuli generator.
pub(crate) fn parse_gen_emit_fact_payload(
    ast: &UnifiedSemanticAST,
) -> Result<SemanticFactSpec, String> {
    match parse_emit_fact(ast)? {
        SemanticRuntimeDirective::EmitFact(spec) => Ok(spec),
        other => Err(format!(
            "@{GEN_EMIT_FACT_DIRECTIVE_NAME}: internal error — emit_fact payload parsed to a non-EmitFact directive ({other:?})."
        )),
    }
}

/// `STIMULI-SIGNOFF.13.4`: parse a `@gen_predicate:` payload through the SAME
/// parser `@predicate` uses. `pub(crate)` for the annotation validator + the
/// stimuli generator.
pub(crate) fn parse_gen_predicate_payload(
    ast: &UnifiedSemanticAST,
) -> Result<SemanticPredicateSpec, String> {
    match parse_predicate(ast)? {
        SemanticRuntimeDirective::Predicate(spec) => Ok(spec),
        other => Err(format!(
            "@{GEN_PREDICATE_DIRECTIVE_NAME}: internal error — predicate payload parsed to a non-Predicate directive ({other:?})."
        )),
    }
}

/// The shared identifier shape for dialect-profile names and alias spellings
/// (ASCII alphanumerics, '_', '-') — one character class for
/// `@default_profile` payloads, `@profile_alias` keys, and their targets.
fn is_identifier_shaped_profile_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Boolean reading of a scalar payload value: the typed `Boolean` variant or
/// the literal texts `true` / `false` (case-insensitive).
fn scalar_bool(value: &UnifiedSemanticValue) -> Option<bool> {
    if let UnifiedSemanticValue::Boolean(b) = value {
        return Some(*b);
    }
    match scalar_text(value)?.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.2`: payload of a `@fact_kind:` declaration.
///
/// Surface syntax (per `PGEN_SEMANTIC_STORE_SCHEMA_LANGUAGE_SPEC.md` §4):
///
/// ```text
/// @fact_kind: {
///   name:           variable_binding,
///   attributes:     [name, type_kind, type_ref, declared_in],
///   required:       [name, type_kind],
///   indexes:        [(scope, name), (scope, type_kind), (name)],
///   scope_kind:     block,
///   exportable:     true,
///   artefact_kind:  bindings,
///   description:    "A bound identifier with its declared type."
/// }
/// ```
///
/// Mandatory fields:    `name`, `attributes`.
/// Optional fields:     `required` (default `[]`), `indexes` (default
/// `[(scope, kind, name)]`), `scope_kind` (default `"current"`),
/// `exportable` (default `false`), `artefact_kind` (default = `name`),
/// `description` (default empty).
///
/// Validation rules (V-DECL-1..7 from the schema spec) — codegen-time errors:
/// 1. `name` unique across all `@fact_kind` declarations in this grammar.
///    (Cross-declaration check; performed in
///    `compile_semantic_runtime_annotations` once all parses are in.)
/// 2. `attributes` non-empty.
/// 3. Every name in `required` appears in `attributes`.
/// 4. Every name in every index tuple appears in `attributes` ∪
///    `{"scope", "kind"}` (the implicit attributes).
/// 5. Each index tuple is non-empty and contains no duplicate attribute names.
/// 6. `scope_kind` (if specified) matches a label used in some `@open_scope`
///    directive **or** one of the engine's two own labels, `global` and
///    `current`. Cross-declaration check; warn-only
///    at compile time (lenient — grammars in motion may add `@open_scope`
///    rules incrementally).
/// 7. `name` and `artefact_kind` (if specified) are valid path components:
///    no `/`, no `..`, no leading dot.
///
/// Per-instance validation (V-DECL-2..5, V-DECL-7, V-DECL-8) lives in
/// `validate_local` and `parse_fact_kind`; V-DECL-1 / V-DECL-6 are deferred to
/// `compile_semantic_runtime_annotations`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FactKindDecl {
    pub name: String,
    pub attributes: Vec<String>,
    pub required: Vec<String>,
    /// Composite-key index specifications. Each inner `Vec<String>` is a
    /// tuple of attribute names that together index a fact. Default
    /// `[(scope, kind, name)]` is conventional; grammar authors may add or
    /// override (e.g. `(scope, name)`, `(container)`, `(name)`).
    pub indexes: Vec<Vec<String>>,
    pub scope_kind: Option<String>,
    pub exportable: bool,
    pub artefact_kind: Option<String>,
    pub description: Option<String>,
    /// `ENGINE-UNIVERSAL-SERVICES.89`: which facts of this kind an existence
    /// query sees — every fact in the store (`store`, the default) or only
    /// the facts whose scope is still open (`lexical`). See [`FactVisibility`].
    pub visibility: FactVisibility,
}

/// `ENGINE-UNIVERSAL-SERVICES.89`: the `visibility:` field of a `@fact_kind:`
/// declaration — the scope rule the existence family (`has_fact`,
/// `lacks_fact`, `has_fact_attribute`, `fact_attribute_equals`,
/// `lacks_fact_attribute_equals`, `latest_fact_attribute_equals`,
/// `fact_count_at_least`) and `has_fact_in_current_scope` apply to facts of
/// the kind.
///
/// - `Store` (the default, and the only behaviour before `.89`): a fact is
///   found wherever it was emitted, in a scope that is open or one that has
///   since closed. A grammar depends on this — the regex grammar's
///   `phase: final` check that a named back-reference names a DEFINED group
///   must see groups defined inside lookaround scopes that closed long
///   before parse completion — so the default never changed.
/// - `Lexical`: a fact is found only while the scope it was emitted into is
///   still on the active chain (the root scope always is). A fact emitted
///   inside a region that then closed is invisible from outside it, a
///   sibling scope at the same depth cannot see it, and a rolled-back scope
///   takes its facts with it. `has_fact_in_current_scope` on a lexical kind
///   means the innermost OPEN scope by identity, not any scope at the same
///   depth. This is the declare-a-name-only-inside-a-region idiom
///   (`@open_scope` + `@emit_fact` + `@close_scope`) the book had described
///   and the engine had not honoured (`SV-CORPUS-GRAD.3.29`, 2026-09-03).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FactVisibility {
    #[default]
    Store,
    Lexical,
}

impl FactVisibility {
    /// The spelling a grammar writes in `visibility:`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Store => "store",
            Self::Lexical => "lexical",
        }
    }

    /// Parse the `visibility:` spelling (case-insensitive); `None` for any
    /// other word — the caller reports it as a V-DECL-8 violation.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "store" => Some(Self::Store),
            "lexical" => Some(Self::Lexical),
            _ => None,
        }
    }
}

impl FactKindDecl {
    /// Per-declaration validation (V-DECL-2, V-DECL-3, V-DECL-4, V-DECL-5,
    /// V-DECL-7). Returns Err with a precise message if any rule is violated.
    /// Cross-declaration rules (V-DECL-1 uniqueness, V-DECL-6 scope_kind
    /// label) are checked in the compile pass.
    pub fn validate_local(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err(format!(
                "@fact_kind: 'name' field is required (V-DECL-2 surface check)."
            ));
        }
        // V-DECL-2: attributes non-empty.
        if self.attributes.is_empty() {
            return Err(format!(
                "@fact_kind '{}': V-DECL-2 violation — 'attributes' must be non-empty.",
                self.name
            ));
        }
        // V-DECL-3: every name in `required` appears in `attributes`.
        for attr in &self.required {
            if !self.attributes.iter().any(|a| a == attr) {
                return Err(format!(
                    "@fact_kind '{}': V-DECL-3 violation — 'required' lists '{}' but it is not in 'attributes' (declared attributes: {:?}).",
                    self.name, attr, self.attributes
                ));
            }
        }
        // V-DECL-4 + V-DECL-5: per-index tuple validation.
        for (i, index_tuple) in self.indexes.iter().enumerate() {
            // V-DECL-5: non-empty.
            if index_tuple.is_empty() {
                return Err(format!(
                    "@fact_kind '{}': V-DECL-5 violation — index tuple #{} is empty.",
                    self.name, i
                ));
            }
            // V-DECL-5: no duplicate attribute names within a tuple.
            for j in 0..index_tuple.len() {
                for k in (j + 1)..index_tuple.len() {
                    if index_tuple[j] == index_tuple[k] {
                        return Err(format!(
                            "@fact_kind '{}': V-DECL-5 violation — index tuple #{} repeats attribute '{}'.",
                            self.name, i, index_tuple[j]
                        ));
                    }
                }
            }
            // V-DECL-4: every name in tuple ∈ attributes ∪ {scope, kind}.
            for attr in index_tuple {
                let is_implicit = attr == "scope" || attr == "kind";
                let is_declared = self.attributes.iter().any(|a| a == attr);
                if !is_implicit && !is_declared {
                    return Err(format!(
                        "@fact_kind '{}': V-DECL-4 violation — index tuple #{} references '{}' which is neither a declared attribute nor one of the implicit attributes 'scope'/'kind'.",
                        self.name, i, attr
                    ));
                }
            }
        }
        // V-DECL-7: `name` and `artefact_kind` are valid path components.
        validate_path_component(&self.name, "name", &self.name)?;
        if let Some(artefact_kind) = self.artefact_kind.as_deref() {
            validate_path_component(artefact_kind, "artefact_kind", &self.name)?;
        }
        Ok(())
    }

    /// `artefact_kind` resolved against the default (= `name`).
    pub fn resolved_artefact_kind(&self) -> &str {
        self.artefact_kind.as_deref().unwrap_or(&self.name)
    }
}

/// V-DECL-7 helper: a valid path component contains no `/`, no `..`, no
/// leading dot, no embedded NUL.
fn validate_path_component(value: &str, field_name: &str, kind_name: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err(format!(
            "@fact_kind '{}': V-DECL-7 violation — '{}' is empty.",
            kind_name, field_name
        ));
    }
    if value.contains('/') || value.contains('\\') {
        return Err(format!(
            "@fact_kind '{}': V-DECL-7 violation — '{}' = '{}' contains a path separator.",
            kind_name, field_name, value
        ));
    }
    if value == ".." || value == "." {
        return Err(format!(
            "@fact_kind '{}': V-DECL-7 violation — '{}' = '{}' is not a valid path component.",
            kind_name, field_name, value
        ));
    }
    if value.starts_with('.') {
        return Err(format!(
            "@fact_kind '{}': V-DECL-7 violation — '{}' = '{}' begins with a dot (would become a hidden file).",
            kind_name, field_name, value
        ));
    }
    if value.contains('\0') {
        return Err(format!(
            "@fact_kind '{}': V-DECL-7 violation — '{}' contains an embedded NUL byte.",
            kind_name, field_name
        ));
    }
    Ok(())
}

/// V-DECL-6: does the `scope_kind` of a `@fact_kind` name a scope that can be open? `global` and `current` always can;
/// any other is a kind that an `@open_scope` of the grammar opens, or `enclosing_` before one.
fn scope_kind_can_be_open(label: &str, opened: &std::collections::HashSet<String>) -> bool {
    label == GLOBAL_SCOPE_KIND
        || label == "current"
        || opened.contains(label)
        || label.strip_prefix("enclosing_").is_some_and(|kind| opened.contains(kind))
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticPredicateSpec {
    pub name: String,
    pub args: Vec<UnifiedSemanticValue>,
    pub phase: SemanticPredicatePhase,
    pub view: SemanticPredicateContentView,
}

impl SemanticPredicateSpec {
    /// Can the answer refuse the rule that asks? `ENGINE-UNIVERSAL-SERVICES.139`: a `choose` question is asked by a rule
    /// that stands whatever the answer is.
    pub fn is_gate(&self) -> bool {
        self.phase != SemanticPredicatePhase::Choose
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SemanticPredicatePhase {
    #[default]
    Pre,
    Branch,
    Post,
    /// FINAL-PHASE-PREDICATE.2: the WHOLE-INPUT / parse-completion phase. A
    /// `final` predicate is NOT an inline gate on its own rule (the rule has
    /// already committed). It resolves its args against the carrying rule's
    /// captured content **at rule commit** and enqueues a DEFERRED OBLIGATION
    /// (transactional — it rides the same speculation rollback as `@emit_fact`);
    /// the obligation is checked ONCE, after the top-level parse succeeds and
    /// consumes the full input, against the now-complete semantic store — so it
    /// can see facts emitted ANYWHERE, including LATER than the rule that
    /// carries it. This is the whole-input generalization of `post` and the
    /// missing capability for validating a LEGAL FORWARD REFERENCE (a reference
    /// whose definition appears later than the reference). Realized via
    /// [`SemanticRuntimeState::enqueue_deferred_obligation`] +
    /// [`SemanticRuntimeState::discharge_deferred_obligations`]; see the
    /// decision record `project_final_phase_deferred_predicate_primitive`.
    Final,
    /// `ENGINE-UNIVERSAL-SERVICES.139`: asked where and when a `final` question is, and its answer refuses nothing: it
    /// chooses the node of the rule that asks. The rule returns `{if_so: …, if_not: …}` (see
    /// [`crate::ast_pipeline::late_choice`]).
    Choose,
}

impl SemanticPredicatePhase {
    fn parse(value: &UnifiedSemanticValue) -> Option<Self> {
        let normalized = scalar_text(value)?.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "pre" | "rule_entry" | "rule-entry" => Some(Self::Pre),
            "branch" | "branch_local" | "branch-local" => Some(Self::Branch),
            "post" | "rule_exit" | "rule-exit" => Some(Self::Post),
            // FINAL-PHASE-PREDICATE.2: aliases for the whole-input phase.
            "final" | "parse_complete" | "whole_input" => Some(Self::Final),
            "choose" => Some(Self::Choose),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SemanticPredicateContentView {
    #[default]
    Raw,
    Shaped,
}

impl SemanticPredicateContentView {
    fn parse(value: &UnifiedSemanticValue) -> Option<Self> {
        let normalized = scalar_text(value)?.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "raw" => Some(Self::Raw),
            "shaped" => Some(Self::Shaped),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SemanticRuntimeDirective {
    OpenScope(SemanticScopeSpec),
    CloseScope(SemanticCloseScopeSpec),
    EmitFact(SemanticFactSpec),
    Predicate(SemanticPredicateSpec),
    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: parser-agnostic library export directive.
    /// Fires on rule **successful commit** (its own phase, not `is_effect`);
    /// see `is_library_export`.
    ExportToLibrary(SemanticLibraryExportSpec),
    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: parser-agnostic library import directive.
    /// Fires on rule **entry**, before pre-predicates (its own phase, not
    /// `is_pre_predicate`); see `is_library_import`.
    ImportFromLibrary(SemanticLibraryImportSpec),
    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: grammar-level fact-kind declaration
    /// (Stage 1 of the lifecycle protocol per `CONTEXT_AWARE_PARSING_DESIGN.md`
    /// §4). Declares a new semantic-fact type with its attributes, required-set,
    /// secondary indexes, default scope, and library-export eligibility. The
    /// directive is **compile-time only**: at runtime it's a no-op
    /// (`apply_directive` short-circuits). At codegen time the compiled
    /// annotations carry a registry of all declared fact-kinds for downstream
    /// consumers (library export, schema-aware diagnostics, future scope-tree
    /// emission rules).
    DeclareFactKind(FactKindDecl),
    /// `SV-EXH-PROOF.3.3.4.b.5.1.5`: grammar-level composed-predicate
    /// definition (Stage 3 of the lifecycle protocol — the `@predicate_def:`
    /// block). Defines a named boolean predicate whose body is an expression
    /// over the built-in primitives. Like `DeclareFactKind` this directive
    /// is **compile-time only**: a no-op at `apply_directive`; the compiled
    /// annotations carry a registry of all predicate definitions so a
    /// `@predicate <user-name>` call site can resolve + evaluate the
    /// composed body.
    DefinePredicate(PredicateDef),
}

impl SemanticRuntimeDirective {
    pub fn predicate_phase(&self) -> Option<SemanticPredicatePhase> {
        match self {
            Self::Predicate(spec) => Some(spec.phase),
            Self::OpenScope(_)
            | Self::CloseScope(_)
            | Self::EmitFact(_)
            | Self::ExportToLibrary(_)
            | Self::ImportFromLibrary(_)
            | Self::DeclareFactKind(_)
            | Self::DefinePredicate(_) => None,
        }
    }

    pub fn predicate_view(&self) -> Option<SemanticPredicateContentView> {
        match self {
            Self::Predicate(spec) => Some(spec.view),
            Self::OpenScope(_)
            | Self::CloseScope(_)
            | Self::EmitFact(_)
            | Self::ExportToLibrary(_)
            | Self::ImportFromLibrary(_)
            | Self::DeclareFactKind(_)
            | Self::DefinePredicate(_) => None,
        }
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: true for `DeclareFactKind` only.
    /// Declarations are compile-time only; the generator collects them into
    /// the schema registry. At runtime `apply_directive` short-circuits.
    pub fn is_fact_kind_declaration(&self) -> bool {
        matches!(self, Self::DeclareFactKind(_))
    }

    pub fn is_pre_predicate(&self) -> bool {
        self.predicate_phase() == Some(SemanticPredicatePhase::Pre)
    }

    pub fn is_post_predicate(&self) -> bool {
        self.predicate_phase() == Some(SemanticPredicatePhase::Post)
    }

    pub fn is_branch_predicate(&self) -> bool {
        self.predicate_phase() == Some(SemanticPredicatePhase::Branch)
    }

    /// FINAL-PHASE-PREDICATE.2: true for a `@predicate … phase: final`. A
    /// `final` predicate is NOT an inline gate — the generator/interpreter
    /// route it through the post-body effect path (resolve args at commit,
    /// enqueue a deferred obligation) rather than evaluating it inline; the
    /// obligation is discharged once at top-level parse completion. See
    /// [`SemanticRuntimeState::discharge_deferred_obligations`].
    pub fn is_final_predicate(&self) -> bool {
        self.predicate_phase() == Some(SemanticPredicatePhase::Final)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.139`: the question of a `phase: choose` predicate.
    pub fn late_choice(&self) -> Option<&SemanticPredicateSpec> {
        match self {
            Self::Predicate(spec) if spec.phase == SemanticPredicatePhase::Choose => Some(spec),
            _ => None,
        }
    }

    pub fn is_effect(&self) -> bool {
        matches!(
            self,
            Self::OpenScope(_) | Self::CloseScope(_) | Self::EmitFact(_)
        )
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: true for `ImportFromLibrary` only.
    /// Library imports are a distinct phase from `is_pre_predicate` so the
    /// generator can guarantee they fire **before** pre-predicates evaluate
    /// (so a pre-predicate `has_fact(type_name, X)` can see the imported
    /// facts in the same rule's transaction).
    pub fn is_library_import(&self) -> bool {
        matches!(self, Self::ImportFromLibrary(_))
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: true for `ExportToLibrary` only.
    /// Library exports are a distinct phase from `is_effect` so the generator
    /// can guarantee they fire **after** the rule's body emit_facts have all
    /// been applied (the export captures the rule's emitted facts delta).
    pub fn is_library_export(&self) -> bool {
        matches!(self, Self::ExportToLibrary(_))
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.134`: a grammar's `@predicate_def:` registry behind one pointer.
///
/// A generated parser is constructed for each parse, and it used to copy every definition three times per parse:
/// the compiled annotations cloned their map, the state collected it again, and `reset_for_new_parse` cleared it
/// and copied it back. A grammar with one composed predicate paid 0.3 to 0.4 µs for that on every pattern,
/// whatever the pattern held. The registry is constant for a grammar, so it is built once and every state holds
/// a pointer to it.
///
/// A registry with no definition holds no pointer (`None`): a default one allocates nothing and a copy of it
/// counts nothing. That matters because a semantic transaction takes the state and leaves a default one in its
/// place until it puts the state back. The first form of this type held an `Arc` always, so each default state
/// allocated an empty map for this registry and another for the lexical kinds, and freed both a moment later, for
/// each rule entered that carries a directive, on a grammar that declares neither (the leaf's record has the counts).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SharedPredicateDefs(Option<std::sync::Arc<FxHashMap<String, PredicateDef>>>);

impl SharedPredicateDefs {
    /// Do the two handles point at one registry? No content is compared. Two registries without a definition are
    /// one registry.
    pub fn same_registry(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(mine), Some(theirs)) => std::sync::Arc::ptr_eq(mine, theirs),
            _ => false,
        }
    }

    /// Does this handle hold a pointer? `false` for a registry without a definition, which is never allocated.
    pub fn is_allocated(&self) -> bool {
        self.0.is_some()
    }
}

impl std::ops::Deref for SharedPredicateDefs {
    type Target = FxHashMap<String, PredicateDef>;
    fn deref(&self) -> &Self::Target {
        static NO_DEFINITION: std::sync::OnceLock<FxHashMap<String, PredicateDef>> = std::sync::OnceLock::new();
        match &self.0 {
            Some(defs) => defs,
            None => NO_DEFINITION.get_or_init(FxHashMap::default),
        }
    }
}

impl From<HashMap<String, PredicateDef>> for SharedPredicateDefs {
    fn from(defs: HashMap<String, PredicateDef>) -> Self {
        if defs.is_empty() {
            return Self(None);
        }
        Self(Some(std::sync::Arc::new(defs.into_iter().collect())))
    }
}

impl From<FxHashMap<String, PredicateDef>> for SharedPredicateDefs {
    fn from(defs: FxHashMap<String, PredicateDef>) -> Self {
        if defs.is_empty() {
            return Self(None);
        }
        Self(Some(std::sync::Arc::new(defs)))
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.134`: what [`SemanticRuntimeState::reset_for_new_parse`] is handed. The compiled
/// annotations hand their shared registry and the state keeps its pointer when it is the same one; a plain map
/// (a test, a caller that built its own) is copied in, as every reset did before.
pub trait PredicateDefsSource {
    fn install_into(&self, registry: &mut SharedPredicateDefs);
}

impl PredicateDefsSource for SharedPredicateDefs {
    fn install_into(&self, registry: &mut SharedPredicateDefs) {
        if !registry.same_registry(self) {
            *registry = self.clone();
        }
    }
}

impl PredicateDefsSource for HashMap<String, PredicateDef> {
    fn install_into(&self, registry: &mut SharedPredicateDefs) {
        *registry = SharedPredicateDefs::from(self.clone());
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.134`: the kinds a grammar declares `visibility: lexical`, lower-cased, behind one
/// pointer. The set was built again at each construction of a parser and lower-cased a second time by the state.
/// An empty set holds no pointer, for the reason [`SharedPredicateDefs`] gives.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SharedLexicalFactKinds(Option<std::sync::Arc<FxHashSet<String>>>);

impl SharedLexicalFactKinds {
    /// Do the two handles point at one set? No content is compared. Two empty sets are one set.
    pub fn same_set(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(mine), Some(theirs)) => std::sync::Arc::ptr_eq(mine, theirs),
            _ => false,
        }
    }

    /// Does this handle hold a pointer? `false` for the empty set, which is never allocated.
    pub fn is_allocated(&self) -> bool {
        self.0.is_some()
    }

    /// Is no kind lexical? One test of the handle, no pointer followed: the question every fact asks first.
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }
}

impl std::ops::Deref for SharedLexicalFactKinds {
    type Target = FxHashSet<String>;
    fn deref(&self) -> &Self::Target {
        static NO_KIND: std::sync::OnceLock<FxHashSet<String>> = std::sync::OnceLock::new();
        match &self.0 {
            Some(kinds) => kinds,
            None => NO_KIND.get_or_init(FxHashSet::default),
        }
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.134`: what [`SemanticRuntimeState::set_lexical_fact_kinds`] takes: the shared set of
/// the compiled annotations, kept as it is, or any list of declared spellings, lower-cased into a new set.
pub trait LexicalFactKindsSource {
    fn into_shared(self) -> SharedLexicalFactKinds;
}

impl LexicalFactKindsSource for SharedLexicalFactKinds {
    fn into_shared(self) -> SharedLexicalFactKinds {
        self
    }
}

impl<I, K> LexicalFactKindsSource for I
where
    I: IntoIterator<Item = K>,
    K: AsRef<str>,
{
    fn into_shared(self) -> SharedLexicalFactKinds {
        let kinds: FxHashSet<String> = self.into_iter().map(|kind| kind.as_ref().to_ascii_lowercase()).collect();
        if kinds.is_empty() {
            return SharedLexicalFactKinds(None);
        }
        SharedLexicalFactKinds(Some(std::sync::Arc::new(kinds)))
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.134`: a value derived from the fields beside it, built on first use. It is a cache
/// and no part of what two sets of annotations are compared on.
#[derive(Debug, Clone, Default)]
struct DerivedOnce<T>(std::sync::OnceLock<T>);

impl<T> PartialEq for DerivedOnce<T> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompiledSemanticRuntimeAnnotations {
    // `RGX-0078.5.a` (speed): the two per-rule-entry lookup maps use `FxHashMap`
    // (rustc-hash), not the std `SipHash` default. The `.2` profile pinned the
    // per-rule SipHash lookups of these tables at ~6% of regex parse self-time
    // (`has_rule` / `directives_for_rule` / `pre_predicates_for_rule` /
    // `needs_raw_post_capture_for_rule` all funnel through
    // `directives_by_rule.get(rule_name)`, evaluated on EVERY rule entry and
    // every backtrack under the `longest_match` atom-tournament). FxHash is a
    // faster non-cryptographic hash for short string keys (same Optim-#6
    // precedent as the parser memo). This is a semantic-preserving hasher swap on
    // POINT-LOOKUP-ONLY maps — they are read exclusively via `get`/`contains_key`
    // and only ever *counted* (`.keys()` in `len()`), never iterated for any
    // output-affecting purpose — so the swap is byte-identical to parser output
    // BY CONSTRUCTION (and FxHash's fixed seed is strictly more deterministic than
    // the std `RandomState`). Parser-AGNOSTIC (every grammar's parser + the
    // interpreter share this) with NO codegen/regen: the public constructors keep
    // taking `std::HashMap` (the generated parser is unchanged) and convert to
    // `FxHashMap` at the construction boundary (a one-time O(rules) cost).
    directives_by_rule: FxHashMap<String, Vec<SemanticRuntimeDirective>>,
    branch_directives_by_rule: FxHashMap<String, Vec<Vec<SemanticRuntimeDirective>>>,
    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: registry of `@fact_kind:` declarations
    /// collected at compile time. Keys are kind names (case-sensitive, as
    /// declared); values are the parsed + locally-validated `FactKindDecl`.
    /// Cross-declaration uniqueness (V-DECL-1) is enforced when this map is
    /// populated. Downstream consumers (library export, scope-tree emitters,
    /// schema-aware diagnostics) look up declarations by name.
    fact_kinds: HashMap<String, FactKindDecl>,
    /// `SV-EXH-PROOF.3.3.4.b.5.1.5`: registry of `@predicate_def:` composed
    /// predicate definitions collected at compile time. Keys are predicate
    /// names; values are the parsed + locally-validated `PredicateDef`.
    /// V-QDEF-1 (uniqueness + non-shadowing of built-ins) is enforced when
    /// this map is populated. A `@predicate <user-name>` call site resolves
    /// against this registry.
    predicate_defs: HashMap<String, PredicateDef>,
    /// `ENGINE-UNIVERSAL-SERVICES.134`: `predicate_defs` behind one pointer, built on first use and dropped by
    /// [`Self::set_predicate_defs`]. Every state of the grammar holds this pointer.
    shared_predicate_defs: DerivedOnce<SharedPredicateDefs>,
    /// `ENGINE-UNIVERSAL-SERVICES.134`: the lexical kinds of `fact_kinds`, lower-cased, behind one pointer; built
    /// on first use and dropped by [`Self::set_fact_kinds`].
    shared_lexical_fact_kinds: DerivedOnce<SharedLexicalFactKinds>,
    /// `WS-DIRECTIVE.2`: the grammar-level `@whitespace_sensitive:` layout
    /// policy, compiled by [`compile_layout_sensitivity`]. `None` = the
    /// directive is absent (whitespace-insensitive default). Compile-time
    /// only: consumed by parser codegen and the parse-harness interpreter;
    /// never serialized into generated parsers (the policy is burned into
    /// the emitted code) — `from_rule_directives` / `from_parts` seed `None`.
    layout_sensitivity: Option<LayoutSensitivity>,
    /// `ENGINE-UNIVERSAL-SERVICES.129`: the grammar-level `@whitespace_characters:` declaration, compiled by
    /// [`compile_layout_whitespace`]. `None` = absent (the engine's four). Compile-time only, as the field above.
    layout_whitespace: Option<LayoutWhitespace>,
    /// `ENGINE-UNIVERSAL-SERVICES.161`: the grammar-level `@comments:` declaration (empty: the language has none).
    /// Compile-time only, as the fields above.
    comment_forms: Vec<super::layout_comments::CommentForm<String>>,
    /// `DEFAULT-PROFILE.2`: the grammar-level `@default_profile:` directive,
    /// compiled by [`compile_default_profile`]. `None` = the directive is
    /// absent (an unspecified requested profile stays unset — the permissive
    /// guard default). Compile-time only: consumed by parser codegen (the
    /// default is burned into the emitted constructor/setter) and the
    /// parse-harness interpreter; never serialized into generated parsers —
    /// `from_rule_directives` / `from_parts` seed `None`.
    default_profile: Option<String>,
    /// `PROFILE-ALIAS.2`: the grammar-level `@profile_alias:` map, compiled
    /// by [`compile_profile_aliases`] (alias spellings lowercased; targets
    /// validated against the declared profile universe). `None` = the
    /// grammar declares no aliases (requested profiles pass through
    /// unresolved). Compile-time only: consumed by parser codegen (burned
    /// into the emitted `GRAMMAR_PROFILE_ALIASES` const + alias-resolving
    /// `set_grammar_profile`), the generation-side profile filter, and the
    /// parse-harness interpreter; never serialized into generated parsers —
    /// `from_rule_directives` / `from_parts` seed `None`.
    profile_aliases: Option<BTreeMap<String, String>>,
    /// `ENGINE-UNIVERSAL-SERVICES.149`: the grammar-level `@profile_includes:` map, compiled by
    /// [`compile_profile_includes`]. `None` = the grammar declares none. Unlike the alias map it
    /// IS carried by a generated parser: the generator emits one `set_profile_includes` call for
    /// a grammar that declares the directive and nothing for one that does not, so
    /// `from_rule_directives` / `from_parts` seed `None`.
    profile_includes: Option<BTreeMap<String, String>>,
    /// `ENGINE-UNIVERSAL-SERVICES.154`: the grammar's `@tree_measure:` tables, in the order of their names. Carried by a
    /// generated parser whose grammar declares one, through [`Self::install_tree_measures`].
    tree_measures: Vec<TreeMeasure>,
    /// `ENGINE-UNIVERSAL-SERVICES.161`: the grammar's `@character_spellings:` table, empty when it declares none.
    /// Carried by a generated parser whose grammar declares one, through [`Self::install_character_spellings`].
    character_spellings: SharedCharacterSpellings,
    /// `JSON-RFC8259.6`: the grammar's `@source_encoding:` list; `None` when it declares none. Carried by a generated parser
    /// whose grammar declares it, through [`Self::set_source_encodings`].
    source_encodings: Option<SourceEncodings>,
    /// `RGX-0078.5.j.4` (K3c): dense per-rule-id MIRROR of the two String-keyed
    /// per-rule maps, installed once by [`Self::install_rule_id_index`] from the
    /// generated parser's `RULE_NAMES` table (rule id = table index — the C1
    /// `rule_id_stack` precedent). The `*_for_rule_id` accessors below serve the
    /// generated hot path with O(1) indexed loads instead of a String hash per
    /// probe (`has_rule` + up to six phase filters per annotated rule entry —
    /// measured 5.9% cum of the RGX corpus-MAX cell). A pure derived VIEW:
    /// every id slot is cloned from the name-keyed maps, which stay the source
    /// of truth for the interpreter and every non-generated consumer. Empty
    /// until installed (the compile()/interpreter path never installs it and
    /// never calls the id accessors).
    rule_id_has: Vec<bool>,
    rule_id_directives: Vec<Vec<SemanticRuntimeDirective>>,
    rule_id_branch_directives: Vec<Vec<Vec<SemanticRuntimeDirective>>>,
}

impl CompiledSemanticRuntimeAnnotations {
    pub fn compile(annotations: &Annotations) -> Result<Self, String> {
        compile_semantic_runtime_annotations(annotations)
    }

    pub fn from_rule_directives(
        directives_by_rule: HashMap<String, Vec<SemanticRuntimeDirective>>,
    ) -> Self {
        Self {
            // `RGX-0078.5.a`: convert the std-`HashMap` public input to the
            // internal `FxHashMap` at the boundary (a one-time O(rules) cost),
            // keeping this constructor's signature stable so the generated
            // parser is unchanged (no codegen/regen).
            directives_by_rule: directives_by_rule.into_iter().collect(),
            branch_directives_by_rule: FxHashMap::default(),
            fact_kinds: HashMap::new(),
            predicate_defs: HashMap::new(),
            shared_predicate_defs: DerivedOnce::default(),
            shared_lexical_fact_kinds: DerivedOnce::default(),
            layout_sensitivity: None,
            layout_whitespace: None,
            comment_forms: Vec::new(),
            default_profile: None,
            profile_aliases: None,
            profile_includes: None,
            tree_measures: Vec::new(),
            character_spellings: SharedCharacterSpellings::default(),
            source_encodings: None,
            rule_id_has: Vec::new(),
            rule_id_directives: Vec::new(),
            rule_id_branch_directives: Vec::new(),
        }
    }

    pub fn from_parts(
        directives_by_rule: HashMap<String, Vec<SemanticRuntimeDirective>>,
        branch_directives_by_rule: HashMap<String, Vec<Vec<SemanticRuntimeDirective>>>,
    ) -> Self {
        Self {
            // `RGX-0078.5.a`: std-`HashMap` in (stable signature — the generated
            // parser's `from_parts(...)` call is unchanged), `FxHashMap` stored.
            directives_by_rule: directives_by_rule.into_iter().collect(),
            branch_directives_by_rule: branch_directives_by_rule.into_iter().collect(),
            fact_kinds: HashMap::new(),
            predicate_defs: HashMap::new(),
            shared_predicate_defs: DerivedOnce::default(),
            shared_lexical_fact_kinds: DerivedOnce::default(),
            layout_sensitivity: None,
            layout_whitespace: None,
            comment_forms: Vec::new(),
            default_profile: None,
            profile_aliases: None,
            profile_includes: None,
            tree_measures: Vec::new(),
            character_spellings: SharedCharacterSpellings::default(),
            source_encodings: None,
            rule_id_has: Vec::new(),
            rule_id_directives: Vec::new(),
            rule_id_branch_directives: Vec::new(),
        }
    }

    /// `WS-DIRECTIVE.2`: the grammar's declared `@whitespace_sensitive:`
    /// layout policy; all-`false` (whitespace-insensitive) when the grammar
    /// declares none. See [`LayoutSensitivity`].
    pub fn layout_sensitivity(&self) -> LayoutSensitivity {
        self.layout_sensitivity.unwrap_or_default()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.129`: the grammar's declared white space; the engine's four when the grammar
    /// declares none. See [`LayoutWhitespace`].
    pub fn layout_whitespace(&self) -> LayoutWhitespace {
        self.layout_whitespace.unwrap_or_default()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.161`: the comments the grammar declares with `@comments:`; none when it declares
    /// none. See [`super::layout_comments`].
    pub fn comment_forms(&self) -> &[super::layout_comments::CommentForm<String>] {
        &self.comment_forms
    }

    /// `DEFAULT-PROFILE.2`: the grammar's declared `@default_profile:` — the
    /// dialect-profile name an UNSPECIFIED requested profile resolves to;
    /// `None` when the grammar declares none. See [`compile_default_profile`].
    pub fn default_profile(&self) -> Option<&str> {
        self.default_profile.as_deref()
    }

    /// `PROFILE-ALIAS.2`: the grammar's declared `@profile_alias` map —
    /// request spellings (lowercased) → canonical profile names; `None` when
    /// the grammar declares none. See [`compile_profile_aliases`].
    pub fn profile_aliases(&self) -> Option<&BTreeMap<String, String>> {
        self.profile_aliases.as_ref()
    }

    /// `PROFILE-ALIAS.2`: resolve ONE requested profile spelling through the
    /// declared alias map — case-insensitive on the spelling; unmatched (or
    /// alias-free-grammar) requests pass through unchanged.
    pub fn resolve_profile_alias<'a>(&'a self, requested: &'a str) -> &'a str {
        let Some(aliases) = self.profile_aliases.as_ref() else {
            return requested;
        };
        aliases
            .get(&requested.trim().to_ascii_lowercase())
            .map(String::as_str)
            .unwrap_or(requested)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.149`: the declared `@profile_includes` map, for the generator.
    pub fn profile_includes(&self) -> Option<&BTreeMap<String, String>> {
        self.profile_includes.as_ref()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.149`: the profile whose reading a text gets once more when the
    /// reading of `profile` refuses it; `None` when the grammar declares none for it. `profile`
    /// is a canonical name (after alias resolution), compared without case.
    pub fn profile_included_by(&self, profile: &str) -> Option<&str> {
        self.profile_includes
            .as_ref()?
            .get(&profile.trim().to_ascii_lowercase())
            .map(String::as_str)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.149`: installed by a generated parser whose grammar declares
    /// `@profile_includes` (the map was validated when the grammar was compiled).
    pub fn set_profile_includes(&mut self, includes: BTreeMap<String, String>) {
        self.profile_includes = (!includes.is_empty()).then_some(includes);
    }

    /// `JSON-RFC8259.6`: the steps of the source reader that the language allows: the whole ladder when the grammar declares none.
    pub fn source_encodings(&self) -> SourceEncodings {
        self.source_encodings.unwrap_or_default()
    }

    /// `JSON-RFC8259.6`: the declared list itself, for the generator.
    pub fn declared_source_encodings(&self) -> Option<SourceEncodings> {
        self.source_encodings
    }

    /// `JSON-RFC8259.6`: installed by a generated parser whose grammar declares `@source_encoding` (the list was validated when
    /// the grammar was compiled).
    pub fn set_source_encodings(&mut self, names: &[&str]) {
        self.source_encodings = Some(SourceEncodings::from_names(names).expect("a @source_encoding list written by this release's generator"));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.154`: the declared measures, for the generator.
    pub fn tree_measures(&self) -> &[TreeMeasure] {
        &self.tree_measures
    }

    /// `ENGINE-UNIVERSAL-SERVICES.154`: installed by a generated parser whose grammar declares `@tree_measure`: each
    /// table as the generator wrote it down.
    ///
    /// # Panics
    ///
    /// On a table that no generator of this release wrote: a parser generated by another release of the engine.
    pub fn install_tree_measures(&mut self, tables: &[&str]) {
        self.tree_measures = tables
            .iter()
            .map(|table| serde_json::from_str(table).expect("a @tree_measure table written by this release's generator"))
            .collect();
    }

    /// `ENGINE-UNIVERSAL-SERVICES.161`: how the grammar says its language spells a character: the one table every state
    /// of the grammar holds.
    pub fn character_spellings(&self) -> SharedCharacterSpellings {
        self.character_spellings.clone()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.161`: installed by a generated parser whose grammar declares `@character_spellings`:
    /// the table as the generator wrote it down.
    ///
    /// # Panics
    ///
    /// On a table that no generator of this release wrote: a parser generated by another release of the engine.
    pub fn install_character_spellings(&mut self, table: &str) {
        let spellings: Vec<CharacterSpelling> =
            serde_json::from_str(table).expect("a @character_spellings table written by this release's generator");
        self.character_spellings = spellings.into();
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.5`: accessor for the predicate-def registry.
    pub fn predicate_def(&self, name: &str) -> Option<&PredicateDef> {
        self.predicate_defs.get(name)
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.5`: iterate every composed predicate.
    pub fn predicate_defs(&self) -> impl Iterator<Item = (&str, &PredicateDef)> {
        self.predicate_defs
            .iter()
            .map(|(name, decl)| (name.as_str(), decl))
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.5`: number of composed predicates.
    pub fn predicate_defs_len(&self) -> usize {
        self.predicate_defs.len()
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.5.c`: clone the predicate-def registry for
    /// seeding into a `SemanticRuntimeState` via `set_predicate_defs`. Called
    /// once at generated-parser construction (and after each `parse()`
    /// reset). The registry is bounded by the grammar's `@predicate_def:`
    /// count — tiny — so the clone is cheap.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.134`: since that leaf this hands out a pointer to the one shared registry; no
    /// definition is copied. The name is kept because generated parsers call it.
    pub fn clone_predicate_defs(&self) -> SharedPredicateDefs {
        self.predicate_defs_map().clone()
    }

    /// `PGEN-RGX-0078-0198`: borrow the predicate-def registry for the
    /// in-place per-parse reset ([`SemanticRuntimeState::reset_for_new_parse`]),
    /// which `clone_from`s it into the state instead of the historical
    /// per-parse fresh clone + drop.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.134`: the shared registry, built on first use. The reset keeps the state's
    /// pointer when it is this one, so a parse copies no definition.
    pub fn predicate_defs_map(&self) -> &SharedPredicateDefs {
        self.shared_predicate_defs
            .0
            .get_or_init(|| SharedPredicateDefs::from(self.predicate_defs.clone()))
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: accessor for the fact-kind registry.
    /// Returns the declared `FactKindDecl` for `name`, or `None` if no
    /// `@fact_kind:` block declared this name.
    pub fn fact_kind(&self, name: &str) -> Option<&FactKindDecl> {
        self.fact_kinds.get(name)
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: iterate every declared fact-kind.
    /// Order is unspecified (the registry is a HashMap); consumers that need
    /// deterministic ordering should sort by `decl.name`.
    pub fn fact_kinds(&self) -> impl Iterator<Item = (&str, &FactKindDecl)> {
        self.fact_kinds.iter().map(|(name, decl)| (name.as_str(), decl))
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.2`: number of declared fact-kinds.
    pub fn fact_kinds_len(&self) -> usize {
        self.fact_kinds.len()
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.3`: the fact kinds whose facts a library export may write: the ones the grammar declares
    /// with `@fact_kind: { …, exportable: true }`, and no other. A grammar that declares none exports nothing.
    /// `apply_semantic_runtime_library_export_directive` (generated) passes the result to `library::write_artifact`.
    pub fn exportable_fact_kinds(&self) -> std::collections::HashSet<String> {
        self.fact_kinds
            .values()
            .filter(|decl| decl.exportable)
            .map(|decl| decl.name.clone())
            .collect()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: the kinds declared `visibility: lexical`,
    /// lower-cased to the index's key normalisation — the set a
    /// [`SemanticRuntimeState`] is seeded with (`set_lexical_fact_kinds`) so
    /// every existence query on such a kind reads only the open scopes.
    /// Empty for a grammar with no `@fact_kind:` schema or none lexical, which
    /// keeps the store-wide default byte-for-byte.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.134`: the set is built once and shared; this hands out a pointer to it.
    pub fn lexical_fact_kinds(&self) -> SharedLexicalFactKinds {
        self.shared_lexical_fact_kinds
            .0
            .get_or_init(|| {
                self.fact_kinds
                    .values()
                    .filter(|decl| decl.visibility == FactVisibility::Lexical)
                    .map(|decl| decl.name.as_str())
                    .into_shared()
            })
            .clone()
    }

    /// `SV-EXH-PROOF.3.3.4.b.6.1.1`: replace the `@fact_kind:` registry.
    ///
    /// `from_parts` (used by codegen) seeds an empty registry; the generated
    /// parser's `generate_compiled_semantic_runtime_annotations_tokens` emits
    /// the real declarations and calls this to install them. Without it the
    /// generated parser's `fact_kinds` is always empty — the registry was
    /// only ever populated on the compile-time `compile()` path before
    /// `.b.6.1` (the first grammar to use `@fact_kind:`).
    pub fn set_fact_kinds(&mut self, fact_kinds: HashMap<String, FactKindDecl>) {
        self.fact_kinds = fact_kinds;
        self.shared_lexical_fact_kinds = DerivedOnce::default();
    }

    /// `ENGINE-UNIVERSAL-SERVICES.133`: install the `@predicate_def:` registry, the sibling of
    /// [`Self::set_fact_kinds`]. `from_parts` (used by codegen) seeds an empty one; the generated
    /// parser's `generate_compiled_semantic_runtime_annotations_tokens` emits the definitions and
    /// calls this. Until that leaf a generated parser carried none: a `@predicate` that named a
    /// composed predicate was unknown at parse time, read as undetermined, and never blocked,
    /// while the interpreter, which compiles the grammar itself, evaluated it.
    pub fn set_predicate_defs(&mut self, predicate_defs: HashMap<String, PredicateDef>) {
        self.predicate_defs = predicate_defs;
        self.shared_predicate_defs = DerivedOnce::default();
    }

    pub fn is_empty(&self) -> bool {
        self.directives_by_rule.is_empty() && self.branch_directives_by_rule.is_empty()
    }

    pub fn len(&self) -> usize {
        let mut rule_names = self.directives_by_rule.keys().collect::<Vec<_>>();
        for rule_name in self.branch_directives_by_rule.keys() {
            if !rule_names.iter().any(|existing| *existing == rule_name) {
                rule_names.push(rule_name);
            }
        }
        rule_names.len()
    }

    pub fn has_rule(&self, rule_name: &str) -> bool {
        self.directives_by_rule.contains_key(rule_name)
            || self.branch_directives_by_rule.contains_key(rule_name)
    }

    pub fn directives_for_rule(&self, rule_name: &str) -> &[SemanticRuntimeDirective] {
        self.directives_by_rule
            .get(rule_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn branch_directives_for_rule(&self, rule_name: &str) -> &[Vec<SemanticRuntimeDirective>] {
        self.branch_directives_by_rule
            .get(rule_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn branch_directives_for_rule_branch(
        &self,
        rule_name: &str,
        branch_index: usize,
    ) -> &[SemanticRuntimeDirective] {
        self.branch_directives_for_rule(rule_name)
            .get(branch_index)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn pre_predicates_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_pre_predicate())
    }

    pub fn effect_directives_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_effect())
    }

    pub fn post_predicates_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_post_predicate())
    }

    /// FINAL-PHASE-PREDICATE.2: the rule's `phase: final` predicates. These are
    /// NOT inline gates — the generator/interpreter resolve their args against
    /// the rule's captured content at commit (exactly like a `post` predicate)
    /// and enqueue a deferred obligation instead of evaluating inline; the
    /// obligation is discharged once at top-level parse completion. Mirrors
    /// [`Self::post_predicates_for_rule`] so a `final` predicate reuses the same
    /// raw/shaped content-resolution path a `post` predicate already has.
    pub fn final_predicates_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_final_predicate())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.139`: the question that chooses the node of this rule, if one does.
    pub fn late_choice_for_rule(&self, rule_name: &str) -> Option<&SemanticPredicateSpec> {
        self.directives_for_rule(rule_name).iter().find_map(SemanticRuntimeDirective::late_choice)
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: library imports for the rule (fired at
    /// rule entry, before pre-predicates, by the generator-emitted
    /// `with_semantic_runtime_rule_transaction`).
    pub fn library_imports_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_library_import())
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: library exports for the rule (fired at
    /// rule successful commit, after effect directives, by the generator-emitted
    /// `with_semantic_runtime_rule_transaction`).
    pub fn library_exports_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_library_export())
    }

    /// RULE-level branch-phase predicates ONLY (from `directives_by_rule`).
    /// An INLINE (per-branch) branch predicate is branch-LOCAL and reaches the
    /// tournament exclusively via `branch_predicates_for_rule_branch` — every
    /// call site chains the two (BRANCH-PREDICATE-LOCALITY.2). This restores
    /// the introducing seam's semantics ("rule-wide plus branch-local for the
    /// candidate branch only", 43bbc43c): the former flat-map over ALL branch
    /// buckets broadcast each inline predicate rule-wide and double-evaluated
    /// it on its own branch.
    pub fn branch_predicates_for_rule<'a>(
        &'a self,
        rule_name: &'a str,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.directives_for_rule(rule_name)
            .iter()
            .filter(|directive| directive.is_branch_predicate())
    }

    pub fn branch_predicates_for_rule_branch<'a>(
        &'a self,
        rule_name: &'a str,
        branch_index: usize,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.branch_directives_for_rule_branch(rule_name, branch_index)
            .iter()
            .filter(|directive| directive.is_branch_predicate())
    }

    /// INLINE-ACTIONS.2: the branch-local inline ACTION directives (the
    /// `is_effect()` set — `@emit_fact` / `@open_scope` / `@close_scope`)
    /// attached at the start of a specific branch. The generated parser
    /// applies these for the WINNING branch (resolved against that branch's
    /// content) so a fact can be emitted exactly where a declaration is
    /// recognized — not only at rule level. This is the *action* dual of
    /// `branch_predicates_for_rule_branch` (the branch-local *steering* view);
    /// together they make every semantic annotation usable on a specific
    /// branch, as the meta-grammar's `inline_semantic_annotation` intends.
    pub fn branch_effect_directives_for_rule_branch<'a>(
        &'a self,
        rule_name: &'a str,
        branch_index: usize,
    ) -> impl Iterator<Item = &'a SemanticRuntimeDirective> + 'a {
        self.branch_directives_for_rule_branch(rule_name, branch_index)
            .iter()
            .filter(|directive| directive.is_effect())
    }

    /// `RGX-0078.5.j.4` (K3c): build the dense per-rule-id mirror from the
    /// generated parser's `RULE_NAMES` table (rule id = index, the codegen
    /// invariant behind the emitted `RULE_<NAME>: RuleId` constants). Called
    /// once at generated-parser construction (inside the process-wide
    /// `OnceLock` build); the clone is a one-time O(annotated rules) cost.
    pub fn install_rule_id_index(&mut self, rule_names: &[&str]) {
        self.rule_id_has = rule_names.iter().map(|name| self.has_rule(name)).collect();
        self.rule_id_directives = rule_names
            .iter()
            .map(|name| self.directives_for_rule(name).to_vec())
            .collect();
        self.rule_id_branch_directives = rule_names
            .iter()
            .map(|name| self.branch_directives_for_rule(name).to_vec())
            .collect();
    }

    /// `RGX-0078.5.j.4` (K3c): O(1) id-indexed twin of [`Self::has_rule`].
    /// Sound only after [`Self::install_rule_id_index`] — the generated parser
    /// installs the index in the same artifact vintage that emits the id-keyed
    /// call sites, so the pairing is vintage-coherent by construction (the
    /// debug assert catches any future decoupling).
    #[inline]
    pub fn has_rule_id(&self, rule_id: crate::ast_pipeline::RuleId) -> bool {
        debug_assert!(
            self.is_empty() || !self.rule_id_has.is_empty(),
            "has_rule_id called before install_rule_id_index on non-empty annotations"
        );
        self.rule_id_has
            .get(rule_id as usize)
            .copied()
            .unwrap_or(false)
    }

    /// `RGX-0078.5.j.4` (K3c): O(1) id-indexed twin of [`Self::directives_for_rule`].
    #[inline]
    pub fn directives_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> &[SemanticRuntimeDirective] {
        self.rule_id_directives
            .get(rule_id as usize)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of [`Self::pre_predicates_for_rule`].
    pub fn pre_predicates_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.directives_for_rule_id(rule_id)
            .iter()
            .filter(|directive| directive.is_pre_predicate())
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of [`Self::effect_directives_for_rule`].
    pub fn effect_directives_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.directives_for_rule_id(rule_id)
            .iter()
            .filter(|directive| directive.is_effect())
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of [`Self::post_predicates_for_rule`].
    pub fn post_predicates_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.directives_for_rule_id(rule_id)
            .iter()
            .filter(|directive| directive.is_post_predicate())
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of [`Self::final_predicates_for_rule`].
    pub fn final_predicates_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.directives_for_rule_id(rule_id)
            .iter()
            .filter(|directive| directive.is_final_predicate())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.139`: id twin of [`Self::late_choice_for_rule`].
    pub fn late_choice_for_rule_id(&self, rule_id: crate::ast_pipeline::RuleId) -> Option<&SemanticPredicateSpec> {
        self.directives_for_rule_id(rule_id).iter().find_map(SemanticRuntimeDirective::late_choice)
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of [`Self::library_imports_for_rule`].
    pub fn library_imports_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.directives_for_rule_id(rule_id)
            .iter()
            .filter(|directive| directive.is_library_import())
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of [`Self::library_exports_for_rule`].
    pub fn library_exports_for_rule_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.directives_for_rule_id(rule_id)
            .iter()
            .filter(|directive| directive.is_library_export())
    }

    /// `RGX-0078.5.j.4` (K3c): id twin of
    /// [`Self::branch_effect_directives_for_rule_branch`] (the INLINE-ACTIONS.2
    /// winning-branch action view, served without the rule-name hash).
    pub fn branch_effect_directives_for_rule_branch_id(
        &self,
        rule_id: crate::ast_pipeline::RuleId,
        branch_index: usize,
    ) -> impl Iterator<Item = &SemanticRuntimeDirective> + '_ {
        self.rule_id_branch_directives
            .get(rule_id as usize)
            .and_then(|branches| branches.get(branch_index))
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .filter(|directive| directive.is_effect())
    }

    pub fn has_post_predicates_for_rule(&self, rule_name: &str) -> bool {
        self.post_predicates_for_rule(rule_name).next().is_some()
    }

    pub fn needs_raw_post_capture_for_rule(&self, rule_name: &str) -> bool {
        self.post_predicates_for_rule(rule_name)
            .any(|directive| directive.predicate_view() == Some(SemanticPredicateContentView::Raw))
    }

    /// FINAL-PHASE-PREDICATE.2: true iff the rule carries any `phase: final`
    /// predicate. A `final` predicate resolves its args against the rule's
    /// captured content at commit (exactly like a `post` predicate), so the
    /// generator/interpreter's content-capture decision for a rule is
    /// `has_post_predicates_for_rule || has_final_predicates_for_rule`.
    pub fn has_final_predicates_for_rule(&self, rule_name: &str) -> bool {
        self.final_predicates_for_rule(rule_name).next().is_some()
    }

    /// FINAL-PHASE-PREDICATE.2: raw-content capture gate for `final`
    /// predicates — the `final` mirror of [`Self::needs_raw_post_capture_for_rule`]
    /// (a Raw-view `final` predicate resolves `$name`/`$N` against the rule's
    /// raw body just as a Raw-view `post` predicate does).
    pub fn needs_raw_final_capture_for_rule(&self, rule_name: &str) -> bool {
        self.final_predicates_for_rule(rule_name)
            .any(|directive| directive.predicate_view() == Some(SemanticPredicateContentView::Raw))
    }

    /// `RAWCAP-TRANSFORM-PATH.2`: the NARROW capture gate for the non-`Or`
    /// transform path — true iff some Raw-view POST predicate on `rule_name`
    /// references a POSITIONAL capture (`$N`, compiled to a `RuleReference`
    /// whose text is all-digits). A positional `$N` has no slot in a rule's
    /// shaped `->` Json, so it MUST resolve against the raw body content, which
    /// the non-`Or` `rule_body_inner` only captures when this returns true (the
    /// `Or` path captures inline in `generate_or_logic` regardless). Named refs
    /// (`$body` → `RuleReference("body")`) are DELIBERATELY excluded: on a `->`
    /// rule they resolve against the shaped Json (the `SEMREF-SHAPED` contract),
    /// so capturing raw for them would flip resolution to a failing raw-tree walk
    /// and regress consumers like the SV `declared_*` family and regex
    /// `numeric_backreference`. This is strictly narrower than
    /// `needs_raw_post_capture_for_rule` and is used ONLY by the non-`Or` path,
    /// leaving the shared gate and the `Or` path byte-identical. No shipped
    /// grammar has a positional Raw-view post-predicate today, so this returns
    /// false everywhere until such a consumer lands (zero regression by
    /// construction).
    pub fn needs_positional_raw_post_capture_for_rule(&self, rule_name: &str) -> bool {
        self.post_predicates_for_rule(rule_name)
            .any(|directive| match directive {
                SemanticRuntimeDirective::Predicate(spec) => {
                    spec.view == SemanticPredicateContentView::Raw
                        && spec.args.iter().any(predicate_arg_is_positional_reference)
                }
                _ => false,
            })
    }

    pub fn apply_to_rule(&self, state: &mut SemanticRuntimeState, rule_name: &str) -> usize {
        state.apply_compiled_rule(self, rule_name)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (&str, &[SemanticRuntimeDirective])> + ExactSizeIterator + '_ {
        self.directives_by_rule
            .iter()
            .map(|(rule_name, directives)| (rule_name.as_str(), directives.as_slice()))
    }

    pub fn branch_iter(
        &self,
    ) -> impl Iterator<Item = (&str, &[Vec<SemanticRuntimeDirective>])> + ExactSizeIterator + '_
    {
        self.branch_directives_by_rule
            .iter()
            .map(|(rule_name, directives)| (rule_name.as_str(), directives.as_slice()))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticScopeFrame {
    pub kind: SemanticScopeKind,
    pub name: Option<SemanticRuntimeValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticFactRecord {
    pub kind: String,
    pub name: SemanticRuntimeValue,
    /// Legacy field: the depth (= position in the active chain) of the scope
    /// the fact was emitted into. Maintained alongside `scope_id` for
    /// backward compatibility with `.3.3.4.a` library export/import paths
    /// and the `.b.5.1.1` `(scope_depth, name)` index keys.
    pub scope_depth: usize,
    /// `SV-EXH-PROOF.3.3.4.b.5.1.3`: precise scope-arena identifier of the
    /// scope this fact belongs to. Set on emit/import; preserved across
    /// rollback (a rolled-back emit removes the fact entirely, so its
    /// scope_id never appears in the live store after rollback). Used by
    /// future tree-walking queries (resolve_path in .b.5.1.4 onwards).
    /// `ScopeId::ROOT` (0) on facts emitted while only the global scope
    /// is active.
    pub scope_id: ScopeId,
    pub attributes: Vec<UnifiedSemanticProperty>,
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.3`: dense identifier for a scope node in the
/// `scope_arena`. `ScopeId(0)` is reserved for the global (root) scope —
/// `SemanticRuntimeState::new` always allocates it as arena entry 0 so
/// `current_scope_id()` is total.
///
/// Newtype rather than a bare `usize` so accidental arithmetic doesn't
/// compile and the type signature of every tree-walking API is unambiguous.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScopeId(pub u32);

/// RGX-0078.5.j.4 (K3b): the open-scope chain representation. The chain is
/// NEVER empty (`[ScopeId::ROOT]` at rest, `:2333`) so a plain `Vec` clone in
/// `checkpoint()` always allocated; inline-8 storage (32 bytes) makes every
/// checkpoint/delta snapshot allocation-free for scope depth ≤ 8, spilling
/// transparently for deeper nests. Semantics identical to `Vec<ScopeId>`.
pub(crate) type ActiveChain = SmallVec<[ScopeId; 8]>;

/// `RGX-0078.5.j.4` (K4a): one recorded `active_chain` mutation — the undo
/// trail's unit. The chain mutates at exactly four sites (`open_scope` push /
/// `close_scope` pop / `apply_delta` wholesale replace / the labeled-rollback
/// restore, which is the UNWIND of this trail rather than a recorded
/// mutation), so `chain_trail.len()` is a monotone mutation counter within a
/// speculation: trail-length equality with a checkpoint proves the chain is
/// bit-identical to its checkpoint state, and unwinding the entries above a
/// checkpoint's `chain_trail_len` restores that state exactly. This is what
/// lets `SemanticRuntimeCheckpoint` carry two `usize`s instead of a chain
/// CONTENT clone (the `-0148`-pinned per-checkpoint copy populations).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChainTrailOp {
    /// `open_scope` pushed a new id (inverse: pop).
    Pushed,
    /// `close_scope` popped this id (inverse: push it back; the closed-flag
    /// reset is owned by the restore's existing re-open loop).
    Popped(ScopeId),
    /// `apply_delta` replaced the whole chain; the pre-replace chain moves
    /// into the trail (inverse: move it back). Recorded only when the new
    /// content actually differs, so trail-length equality stays an exact
    /// unchanged proof.
    Replaced(ActiveChain),
}

impl ScopeId {
    /// The implicit global scope, allocated as arena entry 0 at construction.
    pub const ROOT: ScopeId = ScopeId(0);

    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.4`: result of a `resolve_path` walk through
/// the scope tree.
///
/// `Resolved` is returned when every segment of the dotted path successfully
/// looked up a fact. `Unresolved` is returned when some prefix resolved but
/// a later segment failed — the `resolved_prefix` field captures how far
/// the walk got, and `last_kind` records the kind of the last successfully
/// resolved fact (useful for diagnostics: "the path resolves up to `a.b`
/// which is a `variable_binding`, but `.c` could not be resolved against
/// the referenced type's scope").
#[derive(Debug, Clone, PartialEq)]
pub enum ResolveResult {
    Resolved {
        kind: String,
        name: SemanticRuntimeValue,
        scope_id: ScopeId,
        attributes: Vec<UnifiedSemanticProperty>,
    },
    Unresolved {
        /// Segments that were successfully resolved before the walk failed.
        /// Empty if even the first segment failed.
        resolved_prefix: Vec<String>,
        /// Kind of the deepest successfully-resolved fact, if any.
        last_kind: Option<String>,
    },
}

impl ResolveResult {
    pub fn is_resolved(&self) -> bool {
        matches!(self, Self::Resolved { .. })
    }

    /// Look up an attribute by key on the resolved fact (case-insensitive,
    /// matching the engine's predicate convention). Returns `None` if the
    /// path is `Unresolved` or the attribute is absent. Used by composed
    /// predicates that drill into the resolved fact (e.g.,
    /// `resolve_path($p).attribute("type_kind")`).
    pub fn attribute(&self, key: &str) -> Option<&UnifiedSemanticValue> {
        match self {
            Self::Resolved { attributes, .. } => attributes
                .iter()
                .find(|p| p.key.eq_ignore_ascii_case(key))
                .map(|p| &p.value),
            Self::Unresolved { .. } => None,
        }
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.3`: one node in the scope tree.
///
/// The tree is the canonical structure for the lifecycle protocol's Stage 4
/// (SCOPE) and its consumers (resolve_path in .b.5.1.4, library export in
/// .b.5.1.3 onwards). Each node knows its parent; children are derived on
/// demand by scanning the arena. The arena is append-only during a
/// transaction; rollback truncates back to the checkpoint length.
///
/// Closed scopes (`closed == true`) stay in the arena — they are queryable
/// for archived-scope lookups (e.g., "list all variable bindings declared
/// inside class Foo, even after the class scope has closed"). The runtime's
/// `active_chain` tracks only currently-open scopes; the arena tracks
/// everything ever opened (and not rolled back).
#[derive(Debug, Clone, PartialEq)]
pub struct ScopeNode {
    pub id: ScopeId,
    /// Parent scope id. `None` only for the root (`ScopeId::ROOT`).
    pub parent: Option<ScopeId>,
    pub kind: SemanticScopeKind,
    pub name: Option<SemanticRuntimeValue>,
    /// True after `close_scope` matched and popped this node from the
    /// `active_chain`. The node remains in the arena.
    pub closed: bool,
    /// Depth of this scope in the active chain at the moment it was
    /// opened (root = 0). Recorded for backward-compat with
    /// `SemanticFactRecord.scope_depth`.
    pub depth_when_opened: usize,
}

/// FINAL-PHASE-PREDICATE.2: a WHOLE-INPUT predicate obligation deferred to
/// parse completion.
///
/// A `@predicate … phase: final` is not evaluated inline (its rule may have
/// committed before the definition it references is even parsed — the legal
/// forward-reference case). Instead, at rule commit the generator/interpreter
/// resolves the predicate's args against the carrying rule's captured content
/// (so `$name` becomes the concrete captured string) and enqueues one of these
/// onto [`SemanticRuntimeState::deferred_obligations`]. After the top-level
/// parse succeeds and consumes the full input,
/// [`SemanticRuntimeState::discharge_deferred_obligations`] evaluates every
/// enqueued obligation against the now-complete store.
///
/// The obligation is TRANSACTIONAL: it rides the same speculation rollback as
/// an emitted fact (`SemanticRuntimeCheckpoint.deferred_len` truncates it, and
/// the [`SemanticRuntimeDelta`] captures/replays it), so only obligations on
/// the FINAL successful parse tree survive to discharge.
#[derive(Debug, Clone, PartialEq)]
pub struct DeferredObligation {
    /// The predicate to evaluate at discharge. Its `args` are ALREADY resolved
    /// to concrete literals at enqueue time (the `$name`/`$N` capture references
    /// were substituted while the carrying rule's content still existed), so
    /// discharge is a pure store query — [`SemanticRuntimeState::evaluate_predicate`]
    /// needs no parse content.
    pub spec: SemanticPredicateSpec,
    /// Input byte position of the carrying reference (the rule's start offset).
    /// Obligations discharge in ascending position order and the first that
    /// evaluates to `Some(false)` fails the whole parse at this position, so a
    /// grammar author gets a validator-style first-error-by-position report.
    pub source_position: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticRuntimeCheckpoint {
    fact_len: usize,
    /// FINAL-PHASE-PREDICATE.2: number of deferred obligations enqueued at
    /// checkpoint time. On rollback the obligation worklist truncates back to
    /// this length, so a speculative branch that enqueued a `phase: final`
    /// obligation and then failed discards it — mirrors `fact_len`.
    deferred_len: usize,
    /// `SV-EXH-PROOF.3.3.4.b.5.1.3`: arena length at checkpoint time. On
    /// rollback the arena truncates back to this point — nodes allocated
    /// during the speculative tx vanish.
    scope_arena_len: usize,
    /// `RGX-0078.5.j.4` (K4a): the active-chain DEPTH at checkpoint time.
    /// Replaces the former chain CONTENT snapshot (`ActiveChain`, the struct's
    /// last non-`Copy` field — K3b/K3d history in git): content restoration is
    /// now owned by the `chain_trail` unwind (`chain_trail_len` below), so the
    /// checkpoint is 6 words, `Copy`, and free of Drop glue — the `-0148`
    /// profile pinned the per-attempt construct/copy/drop of the old ~88-B
    /// struct at 8.1% of the corpus-MAX cell (~20k calls/parse, every one the
    /// unchanged fast path) plus the depth≥2 content clone at 7.5% of the
    /// scope-open exemplar. The depth is retained for the debug asserts and
    /// the `rollbacks_nonempty_chain` counter ("non-root chain at checkpoint",
    /// the `-0147` pin — `chain_len > 1` preserves its meaning exactly).
    /// `PGEN-RGX-0078-0199`: the former companion word `scope_len`
    /// (`scopes.len()` at checkpoint time) was removed as a provable
    /// duplicate — `scopes` and `active_chain` are maintained in lockstep at
    /// every mutation site (`new()`/reset, `open_scope`, `close_scope`, the
    /// rollback rebuild, `apply_delta`), so it always equalled this field.
    /// The public [`SemanticRuntimeCheckpoint::scope_len`] accessor now
    /// answers from here, and the `scopes`-side debug asserts compare
    /// against this field, doubling as the lockstep tripwire.
    chain_len: usize,
    /// `RGX-0078.5.j.4` (K4a): `chain_trail.len()` at checkpoint time. The
    /// trail is append-only within a speculation (only rollback unwinds
    /// truncate it), so trail-length equality proves the chain is
    /// bit-identical to its checkpoint state — an O(1) exact guard replacing
    /// the former O(len) content compare — and the entries above this length
    /// are exactly the mutations a rollback must undo.
    chain_trail_len: usize,
    /// RGX-0078.5.i.5 P3c-i: the state's `write_epoch` at checkpoint time.
    /// Every delta-visible store mutation bumps the (monotone) epoch, EXCEPT
    /// a deferred-obligation enqueue (deliberately epoch-blind — it never
    /// taints the memo), so `epoch unchanged && deferred_len unchanged` is an
    /// O(1) proof that NOTHING changed since this checkpoint. That proof
    /// powers the empty-delta fast path in `extract_delta_since` and the
    /// no-op fast path in `rollback_to_labeled` (mutation-site audit in the
    /// `.5.i.5` P3c sections of `docs/tasks/RGX-0078.md`).
    write_epoch: u64,
}

/// `SV-EXH-PROOF.3.3.4.b.6.2.33` (C3-B fix): the captured semantic effects
/// of a parse branch. Produced by `extract_delta_since(&checkpoint)`;
/// consumed by `apply_delta(delta)`. The pair lets a multi-branch
/// tournament try each branch, capture only the WINNER'S effects, and
/// replay them — eliminating the "loser-successful branch emissions
/// accumulate in committed state" defect (C3-B) by construction.
#[derive(Debug, Clone)]
pub struct SemanticRuntimeDelta {
    /// Facts emitted during the transaction (records appended past the
    /// checkpoint's fact_len position).
    new_facts: Vec<SemanticFactRecord>,
    /// Scope arena nodes opened during the transaction (entries
    /// appended past the checkpoint's scope_arena_len index). Each
    /// preserves its final `closed` flag, so a scope opened-and-closed
    /// within the branch reapplies correctly.
    new_scope_nodes: Vec<ScopeNode>,
    /// Pre-existing scope ids (allocated before the checkpoint) that
    /// the transaction CLOSED. On apply, these get `closed = true`
    /// marked on their existing arena entries.
    closed_scope_ids: Vec<ScopeId>,
    /// The active_chain at end of transaction (i.e., the scope path
    /// the branch left open).
    final_active_chain: ActiveChain,
    /// The legacy `scopes` Vec at end of transaction (mirror of the
    /// active_chain; kept in lockstep with the active chain since other
    /// code still consults `scopes`).
    final_scopes: Vec<SemanticScopeFrame>,
    /// FINAL-PHASE-PREDICATE.2: the `phase: final` obligations the branch
    /// enqueued (records appended past the checkpoint's `deferred_len`). Only
    /// the WINNING branch's obligations are replayed by `apply_delta`, so a
    /// losing-but-successful branch's `final` obligation never survives to
    /// discharge (the C3-B discipline extended to obligations).
    new_obligations: Vec<DeferredObligation>,
    /// `MEMO-STORE-SOUNDNESS.5`: the write epoch, the number of open scopes and the
    /// length of the scope arena where the transaction began. The fields above hold
    /// absolute scope ids and depths, right only for that state; a memo hit can ask
    /// for them under another one (see `apply_delta`).
    base_epoch: u64,
    base_scope_len: u32,
    base_arena_len: u32,
}

impl SemanticRuntimeDelta {
    /// True iff this delta has no semantic effects (no new facts,
    /// no new scope nodes, no scope closures, no deferred obligations). Used by
    /// codegen to skip the `apply_delta` call when the winner emitted nothing.
    /// FINAL-PHASE-PREDICATE.2: obligations count as an effect here so a
    /// winning branch that enqueued ONLY a `phase: final` obligation (and no
    /// fact/scope change) is still applied — otherwise the obligation would be
    /// dropped on winner-replay.
    pub fn is_empty(&self) -> bool {
        self.new_facts.is_empty()
            && self.new_scope_nodes.is_empty()
            && self.closed_scope_ids.is_empty()
            && self.new_obligations.is_empty()
    }

    /// `MEMO-STORE-SOUNDNESS.5`: the transaction closed a scope that was open before it
    /// began. What it did then depends on the scopes it found, so the memo stamps such a
    /// reading as it stamps one that evaluated a predicate.
    pub fn closes_an_outer_scope(&self) -> bool {
        !self.closed_scope_ids.is_empty()
    }
}

impl SemanticRuntimeCheckpoint {
    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: number of facts in the state at checkpoint
    /// time. Exposed so `@export_to_library` can snapshot the delta — the facts
    /// emitted by the current rule's body — via
    /// `&state.facts()[checkpoint.fact_len()..]`.
    pub fn fact_len(&self) -> usize {
        self.fact_len
    }

    /// `MEMO-STORE-SOUNDNESS.6`: the write epoch at the checkpoint, the name of the store a
    /// reading that begins here is read under.
    #[inline]
    pub fn write_epoch(&self) -> u64 {
        self.write_epoch
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0 companion accessor for scope depth at
    /// checkpoint. Not used by the import/export path today but mirrors
    /// `fact_len` for completeness and future use.
    /// `PGEN-RGX-0078-0199`: answers from `chain_len` — `scopes` and
    /// `active_chain` are maintained in lockstep at every mutation site, so
    /// the dedicated `scope_len` word was a provable duplicate and was
    /// removed. The returned value is unchanged: `scopes.len()` at
    /// checkpoint time.
    pub fn scope_len(&self) -> usize {
        self.chain_len
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.3`: arena length at checkpoint time.
    pub fn scope_arena_len(&self) -> usize {
        self.scope_arena_len
    }
}

/// `.3.3.4.b.5.1.1`: per-kind secondary index for O(1)-avg fact queries.
///
/// Before this slice, every predicate on `SemanticRuntimeState` walked the
/// full `facts: Vec<SemanticFactRecord>` with a linear scan
/// (`self.facts.iter().filter(...)`). At uvm-scale fact populations (tens of
/// thousands of variable bindings, class members, typedefs, …) those linear
/// scans become the parser's hottest cost — that's precisely the
/// "bottleneck" the user mandate rules out
/// (`CONTEXT_AWARE_PARSING_DESIGN.md` §3.5 / §11; `PGEN_SEMANTIC_STORE_PERFORMANCE_CONTRACT.md` §3.3).
///
/// This index is maintained ALONGSIDE the master `facts` Vec (which remains
/// the source of truth in insertion order — required by the `.3.3.4.a`
/// library-export path which slices `&state.facts()[checkpoint.fact_len()..]`
/// for the per-rule delta). The Vec stays; the index makes lookups cheap.
///
/// Shape (per fact-kind, kind comparison case-insensitive — kind keys are
/// stored lowercased to match the existing `eq_ignore_ascii_case` predicate
/// semantics):
/// - `by_scope_and_name: HashMap<(usize, SemanticRuntimeValue), Vec<usize>>`
///   maps `(scope_depth, name)` to the positions in `facts` Vec. A Vec of
///   positions handles the duplicate-emit case (allowed today; semantics
///   for duplicate-in-scope are still `[TBC]` per the API contract §7).
/// - `total_count: usize` — fast `fact_count_at_least` (counts ALL facts of
///   this kind, regardless of scope; the legacy semantic).
///
/// Rollback (`rollback_to`) extends to the index: when the master Vec
/// truncates from `facts.len()` to `fact_len`, every fact at position
/// `>= fact_len` is removed from its index buckets. Cost is O(emitted-in-tx),
/// not O(store), matching the performance contract §3.7.
#[derive(Debug, Clone, Default, PartialEq)]
struct FactIndex {
    // `RGX-0078.5.j.4` `-0207`: FxHash — fixed-seed, so index behavior is
    // process-deterministic; keys are never iterated into any output.
    by_kind: FxHashMap<String, FactKindIndex>,
}

/// `FACT-NAME-MATCHING.2` (2026-07-06): the normalized fact-NAME index key.
/// Text-bearing variants (`String` / `Identifier` / `RuleReference` /
/// `Number`) normalize to their scalar TEXT, so `Identifier("x")` and
/// `String("x")` occupy (and find) the SAME bucket — exactly the
/// `semantic_values_match` attribute-comparison semantics, now applied to
/// names. `Boolean` / `Null` stay distinct categories (they have no scalar
/// text; `semantic_values_match` compares them strictly too). HISTORY: the
/// key used to be the raw `SemanticRuntimeValue` enum (variant-STRICT —
/// derived `Hash`/`PartialEq` from the `be3c5754` performance index, which
/// inherited the original `fact.name == expected_name` comparison), so a
/// quoted `"x"` predicate arg (`String`) could never match a `$ref`-emitted
/// name (`Identifier` via `coerce_semantic_runtime_scalar`) — a silently
/// dead gate. Names now match textually like every sibling comparison
/// (kind, attribute key, attribute value, `resolve_path` names).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum FactNameKey {
    Text(String),
    Boolean(bool),
    Null,
}

impl FactNameKey {
    fn from_value(value: &SemanticRuntimeValue) -> Self {
        match value {
            SemanticRuntimeValue::String(s)
            | SemanticRuntimeValue::Identifier(s)
            | SemanticRuntimeValue::RuleReference(s)
            | SemanticRuntimeValue::Number(s) => Self::Text(s.clone()),
            SemanticRuntimeValue::Boolean(b) => Self::Boolean(*b),
            SemanticRuntimeValue::Null => Self::Null,
        }
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.136`: a fact NAME as a question holds it, borrowed from the question's argument. It
/// compares with a stored [`FactNameKey`] exactly as two keys compare (the text-bearing variants by their text,
/// `Boolean` and `Null` strictly), so a store-wide question builds no key of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FactNameRef<'a> {
    Text(&'a str),
    Boolean(bool),
    Null,
}

impl<'a> FactNameRef<'a> {
    fn from_runtime_value(value: &'a SemanticRuntimeValue) -> Self {
        match value {
            SemanticRuntimeValue::String(text)
            | SemanticRuntimeValue::Identifier(text)
            | SemanticRuntimeValue::RuleReference(text)
            | SemanticRuntimeValue::Number(text) => Self::Text(text),
            SemanticRuntimeValue::Boolean(value) => Self::Boolean(*value),
            SemanticRuntimeValue::Null => Self::Null,
        }
    }

    /// `None` for an array or an object, which name no fact: the convention of
    /// `SemanticRuntimeValue::from_semantic_value`, whose place this takes in a question.
    fn from_semantic_value(value: &'a UnifiedSemanticValue) -> Option<Self> {
        match value {
            UnifiedSemanticValue::String(text)
            | UnifiedSemanticValue::Identifier(text)
            | UnifiedSemanticValue::RuleReference(text)
            | UnifiedSemanticValue::Number(text) => Some(Self::Text(text)),
            UnifiedSemanticValue::Boolean(value) => Some(Self::Boolean(*value)),
            UnifiedSemanticValue::Null => Some(Self::Null),
            UnifiedSemanticValue::Array(_) | UnifiedSemanticValue::Object(_) => None,
        }
    }

    /// The owned key, for the one lookup that hashes a `(scope depth, name)` pair.
    fn to_key(self) -> FactNameKey {
        match self {
            Self::Text(text) => FactNameKey::Text(text.to_string()),
            Self::Boolean(value) => FactNameKey::Boolean(value),
            Self::Null => FactNameKey::Null,
        }
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.136`: the value a question compares an attribute with: an argument of the grammar's
/// `@predicate`, or what a composed predicate bound: a text, which is an identifier, a truth value or no value.
#[derive(Clone, Copy)]
enum AskedValue<'a> {
    Value(&'a UnifiedSemanticValue),
    Bound(FactNameRef<'a>),
}

impl AskedValue<'_> {
    /// `semantic_values_match(actual, asked)`.
    fn matches(self, actual: &UnifiedSemanticValue) -> bool {
        match self {
            Self::Value(asked) => semantic_values_match(actual, asked),
            // A text matches a text-bearing value of the same text and no other value; a truth value and no value match
            // themselves alone.
            Self::Bound(asked) => FactNameRef::from_semantic_value(actual) == Some(asked),
        }
    }
}

/// A trace line prints an asked value as it printed the argument: the grammar's value by its own form, a bound
/// text as the identifier it stands for.
impl std::fmt::Debug for AskedValue<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Value(value) => std::fmt::Debug::fmt(value, formatter),
            Self::Bound(FactNameRef::Text(text)) => formatter.debug_tuple("Identifier").field(text).finish(),
            Self::Bound(FactNameRef::Boolean(value)) => formatter.debug_tuple("Boolean").field(value).finish(),
            Self::Bound(FactNameRef::Null) => formatter.write_str("Null"),
        }
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.136`: the arguments of one composed call, bound by position to the parameter names
/// of the definition. A definition has a handful of parameters: a name is found by walking them, and nothing is
/// copied.
#[derive(Clone, Copy)]
struct PredicateBindings<'a> {
    names: &'a [String],
    values: &'a [FactNameRef<'a>],
}

/// `ENGINE-UNIVERSAL-SERVICES.150`: a value inside a composed question: a text, borrowed wherever it already exists, or
/// what a truth word or a word of no value stands for.
enum ComposedValue<'a> {
    Text(Cow<'a, str>),
    Boolean(bool),
    Null,
}

impl<'a> ComposedValue<'a> {
    fn bound(value: FactNameRef<'a>) -> Self {
        match value {
            FactNameRef::Text(text) => Self::Text(Cow::Borrowed(text)),
            FactNameRef::Boolean(value) => Self::Boolean(value),
            FactNameRef::Null => Self::Null,
        }
    }

    fn as_ref(&self) -> FactNameRef<'_> {
        match self {
            Self::Text(text) => FactNameRef::Text(text),
            Self::Boolean(value) => FactNameRef::Boolean(*value),
            Self::Null => FactNameRef::Null,
        }
    }

    /// `None` for a truth value and for no value, which have no order and name nothing.
    fn into_text(self) -> Option<Cow<'a, str>> {
        match self {
            Self::Text(text) => Some(text),
            Self::Boolean(_) | Self::Null => None,
        }
    }
}

impl<'a> PredicateBindings<'a> {
    /// The value bound to `name`. Were a definition to repeat a parameter name, the LAST one answers, as it did
    /// when the bindings were collected into a map.
    fn get(&self, name: &str) -> Option<FactNameRef<'a>> {
        self.names
            .iter()
            .rposition(|parameter| parameter == name)
            .and_then(|index| self.values.get(index).copied())
    }
}

impl FactNameKey {
    fn matches(&self, name: FactNameRef<'_>) -> bool {
        match (self, name) {
            (Self::Text(stored), FactNameRef::Text(asked)) => stored == asked,
            (Self::Boolean(stored), FactNameRef::Boolean(asked)) => *stored == asked,
            (Self::Null, FactNameRef::Null) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct FactKindIndex {
    // `-0207`: the sole iteration over this map (`positions_for_name`) feeds
    // only order-independent aggregates (`count`/`any`).
    by_scope_and_name: FxHashMap<(usize, FactNameKey), Vec<usize>>,
    total_count: usize,
}

impl FactKindIndex {
    fn push(&mut self, name_key: (usize, FactNameKey), position: usize) {
        self.by_scope_and_name.entry(name_key).or_default().push(position);
        self.total_count += 1;
    }
}

impl FactIndex {
    /// The index of a kind, looked up without building a key: kinds are keyed lower-case, and a kind written
    /// without a capital is looked up as it is (`ENGINE-UNIVERSAL-SERVICES.136`).
    fn kind_index(&self, kind: &str) -> Option<&FactKindIndex> {
        self.by_kind.get(&*ascii_lowercase_cow(kind))
    }

    /// Insert `position` (the master `facts` Vec index) for the given fact.
    /// Kind is normalised lowercase to match `eq_ignore_ascii_case` query
    /// semantics already in place; name is normalised via [`FactNameKey`].
    fn insert(&mut self, kind: &str, scope_depth: usize, name: &SemanticRuntimeValue, position: usize) {
        let name_key = (scope_depth, FactNameKey::from_value(name));
        let kind_key = ascii_lowercase_cow(kind);
        // Past its first fact a kind has its index: it is found by the borrowed spelling, and no key is built.
        if let Some(kind_index) = self.by_kind.get_mut(&*kind_key) {
            kind_index.push(name_key, position);
            return;
        }
        self.by_kind.entry(kind_key.into_owned()).or_default().push(name_key, position);
    }

    /// Remove the index entry for a fact at `position`. Returns true if the
    /// entry was present. Used by `rollback_to` to undo emits.
    fn remove(&mut self, kind: &str, scope_depth: usize, name: &SemanticRuntimeValue, position: usize) -> bool {
        let kind_normalised = ascii_lowercase_cow(kind);
        let Some(kind_index) = self.by_kind.get_mut(&*kind_normalised) else {
            return false;
        };
        let key = (scope_depth, FactNameKey::from_value(name));
        let Some(positions) = kind_index.by_scope_and_name.get_mut(&key) else {
            return false;
        };
        let Some(idx) = positions.iter().rposition(|&p| p == position) else {
            return false;
        };
        positions.swap_remove(idx);
        if positions.is_empty() {
            kind_index.by_scope_and_name.remove(&key);
        }
        kind_index.total_count -= 1;
        if kind_index.total_count == 0 && kind_index.by_scope_and_name.is_empty() {
            self.by_kind.remove(&*kind_normalised);
        }
        true
    }

    /// Existence check across the whole store: is there any fact of `kind` with
    /// this `name` (in any scope_depth)? Name matching is TEXTUAL via
    /// [`FactNameKey`]. It walks the kind's `(scope depth, name)` entries: LINEAR
    /// in the names the kind holds, not constant as this comment said until
    /// `ENGINE-UNIVERSAL-SERVICES.136` (the map is keyed for the lookup at one
    /// depth). `ENGINE-UNIVERSAL-SERVICES.138` owns a lookup by name.
    fn any_with_name(&self, kind: &str, name: FactNameRef<'_>) -> bool {
        let Some(kind_index) = self.kind_index(kind) else {
            return false;
        };
        kind_index
            .by_scope_and_name
            .iter()
            .any(|((_, stored), positions)| stored.matches(name) && !positions.is_empty())
    }

    /// O(1) existence check at a specific scope depth.
    fn any_with_name_at_scope(
        &self,
        kind: &str,
        scope_depth: usize,
        name: FactNameRef<'_>,
    ) -> bool {
        let Some(kind_index) = self.kind_index(kind) else {
            return false;
        };
        kind_index
            .by_scope_and_name
            .get(&(scope_depth, name.to_key()))
            .is_some_and(|positions| !positions.is_empty())
    }

    /// Enumerate positions in the master Vec for facts matching
    /// `(kind, name)` across ALL scope depths. Used by attribute-existence
    /// and attribute-value-equality predicates which need to look up the
    /// fact's `attributes` payload. Name matching is TEXTUAL via
    /// [`FactNameKey`].
    fn positions_for_name<'a>(
        &'a self,
        kind: &str,
        name: FactNameRef<'a>,
    ) -> impl Iterator<Item = usize> + 'a {
        self.kind_index(kind)
            .into_iter()
            .flat_map(|kind_index| kind_index.by_scope_and_name.iter())
            .filter(move |((_, stored), _)| stored.matches(name))
            .flat_map(|(_, positions)| positions.iter().copied())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.108`: the position of the most recently emitted
    /// fact of `kind` whose scope depth is at most `max_depth` — "latest" is the
    /// largest position, because `emit_fact` appends and `rollback_to` truncates,
    /// so positions are emission order over the facts still standing. Closed
    /// scopes are NOT excluded (the existence family's whole-store semantics; a
    /// closed scope's facts keep their depth). O(buckets of the kind).
    fn latest_position_for_kind(&self, kind: &str, max_depth: usize) -> Option<usize> {
        self.kind_index(kind)
            .into_iter()
            .flat_map(|kind_index| kind_index.by_scope_and_name.iter())
            .filter(move |((depth, _), _)| *depth <= max_depth)
            .filter_map(|(_, positions)| positions.last().copied())
            .max()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: every position of a fact of `kind`,
    /// across all scope depths and names, in no particular order — the
    /// candidate set a lexical-visibility count or latest-fact query filters
    /// by the LIVE active chain. O(facts of the kind).
    fn positions_for_kind<'a>(&'a self, kind: &str) -> impl Iterator<Item = usize> + 'a {
        self.kind_index(kind)
            .into_iter()
            .flat_map(|kind_index| kind_index.by_scope_and_name.values())
            .flat_map(|positions| positions.iter().copied())
    }

    /// O(1) total fact count for a given kind.
    fn count_for_kind(&self, kind: &str) -> usize {
        self.kind_index(kind).map_or(0, |k| k.total_count)
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.6`: cumulative operation counters for the
/// semantic store — the "is the store a bottleneck?" diagnostic signal
/// (`CONTEXT_AWARE_PARSING_DESIGN.md` §11.3,
/// `PGEN_SEMANTIC_STORE_API_CONTRACT.md` §3.9).
///
/// Semantics: counters are CUMULATIVE over the lifetime of this state
/// value. They count operations *performed* — an emit that is later rolled
/// back still increments `facts_emitted` (and the rollback increments
/// `facts_rolled_back`), so the pair surfaces speculative-parse churn.
/// `rollback_to` does not reset them. A clone-based state restore (the
/// `.3.3.3` IIFE error path) copies whatever counter values the snapshot
/// held — counters then reflect the committed lineage. Either way the
/// numbers are an honest record of work the store did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SemanticStoreCounters {
    /// `emit_fact` calls.
    pub facts_emitted: u64,
    /// `push_fact_record` calls (library-import path).
    pub facts_imported: u64,
    /// Facts removed by `rollback_to` (summed across all rollbacks).
    pub facts_rolled_back: u64,
    /// `open_scope` calls.
    pub scopes_opened: u64,
    /// `close_scope` calls that matched and popped a scope.
    pub scopes_closed: u64,
    /// `rollback_to` calls.
    pub rollbacks: u64,
    /// RGX-0078.5.i.5 (P3c scout) — rollbacks where the store was PROVABLY
    /// unchanged since the checkpoint: the write-epoch guard condition was
    /// false (no facts discarded, no arena growth, active chain == snapshot)
    /// AND the deferred-obligation worklist length is unchanged (obligations
    /// do not bump the epoch, so they need their own O(1) check). This is the
    /// population an O(1) "nothing changed" fast path in the checkpoint/
    /// delta/rollback protocol would serve.
    pub rollbacks_unchanged: u64,
    /// RGX-0078.5.i.5 (P3c scout) — rollbacks labeled `C3bBranchCleanup`
    /// (the per-successful-branch tournament cleanup). Each such rollback is
    /// paired 1:1 with an immediately-preceding `extract_delta_since`, so
    /// this also counts the tournament delta extractions.
    pub rollbacks_tournament: u64,
    /// RGX-0078.5.i.5 (P3c scout) — the intersection: tournament cleanups
    /// with an unchanged store. Each one paid `extract_delta_since`'s two
    /// unconditional clones (`final_active_chain` + `final_scopes`) plus the
    /// delta drop for a delta that is empty by construction — the direct
    /// savings population of the empty-delta fast path.
    pub rollbacks_tournament_unchanged: u64,
    /// RGX-0078.5.i.5 (P3c scout; re-pinned by `-0147` K3d, representation
    /// updated by `-0150` K4a) — rollbacks whose checkpoint recorded a
    /// NON-ROOT active chain (`chain_len > 1`, i.e. at least one scope open
    /// at checkpoint time). Diagnostic: the per-cell scope-open exposure
    /// class (`line_2880`-style cells run ~97% here; scope-free parses 0%).
    ///
    /// RGX-0078.5.j.4 (`-0201`) — OBSERVED-PARSE boundary: this
    /// classification is diagnostic-only (it steers no parse decision), so it
    /// is exact on OBSERVED parses — any parse with a diagnostic consumer
    /// active before parsing (transactional coverage / outcome dumps, trace,
    /// rule-counter observation, memo-stats), each of which routes the parse
    /// to the generated protocol graph. A BARE parse (no consumer) may skip
    /// its maintenance via [`SemanticRuntimeState::rollback_to_labeled_bare`]
    /// — the same documented boundary the per-rule entry counters already
    /// have (a bare parse ticks no rule counters). Every other counter here,
    /// including the rollback telemetry quartet and the REQUIRED
    /// `predicate_evaluations` memo-taint signal, is maintained identically
    /// on bare and observed parses.
    pub rollbacks_nonempty_chain: u64,
    /// MEMO-STORE-SOUNDNESS.2 — store-consulting predicate evaluations
    /// (`evaluate_predicate` entries; the content-only `content_kind_is`
    /// short-circuit is deliberately exempt — its verdict depends on parse
    /// content, which the memo key already covers). This is the memo TAINT
    /// signal: `memoized_call` snapshots it around a rule body, and a changed
    /// count means the body's outcome may depend on the mutable store, so the
    /// attempt must not be cached. A `Cell` because predicate evaluation is a
    /// `&self` query path by design; like every counter here it is CUMULATIVE
    /// — truncation-based `rollback_to` never resets it, which is exactly what
    /// keeps the taint signal monotonic across speculation (a predicate
    /// evaluated inside a rolled-back nested speculation still tainted the
    /// enclosing attempt).
    pub predicate_evaluations: std::cell::Cell<u64>,
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.6`: filter for `dump_facts`. A `None` field
/// matches anything; multiple `Some` fields are ANDed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FactFilter {
    /// Restrict to a fact-kind (case-insensitive).
    pub kind: Option<String>,
    /// Restrict to a specific scope.
    pub scope_id: Option<ScopeId>,
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.6`: read-only query plan returned by
/// `explain_has_fact` — surfaces which index serves a query and how many
/// candidate facts it would touch, without executing the query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryExplain {
    /// Human-readable description of the query being explained.
    pub query: String,
    /// Which index structure serves this query.
    pub index_used: String,
    /// Number of candidate facts the index lookup yields (the work the
    /// query would do beyond the O(1) hash probe).
    pub candidate_count: usize,
}

/// A nesting limit that refused a rule: a `@predicate: { name: scope_kind_depth_below, args: [kind, bound] }` that
/// answered no, and where the rule would have begun.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestingLimitMet {
    pub position: usize,
    pub scope_kind: String,
    pub bound: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticRuntimeState {
    scopes: Vec<SemanticScopeFrame>,
    facts: Vec<SemanticFactRecord>,
    /// `.3.3.4.b.5.1.1`: secondary index for O(1)-avg queries by `(kind, name)`
    /// and `(kind, scope_depth, name)`. Maintained in lockstep with `facts`.
    fact_index: FactIndex,
    /// `.3.3.4.b.5.1.3`: append-only arena of every scope node ever opened
    /// (and not rolled back). Indexed by `ScopeId`. Entry 0 is the global
    /// (root) scope, allocated by `new`. Closed scopes stay in the arena
    /// with `closed: true` for archived queries.
    scope_arena: Vec<ScopeNode>,
    /// `.3.3.4.b.5.1.3`: stack of currently-open scope ids — the active
    /// chain. Innermost is `last()`. `[ScopeId::ROOT]` initially. Maintained
    /// in lockstep with the legacy `scopes` Vec (one entry per active
    /// scope) so existing consumers (predicates that read scope_depth /
    /// current_scope) continue to work unchanged.
    active_chain: ActiveChain,
    /// `ENGINE-UNIVERSAL-SERVICES.89`: the fact kinds declared
    /// `visibility: lexical` (lower-cased, the index's normalisation).
    /// Grammar-constant — installed once from the compiled annotations
    /// (`set_lexical_fact_kinds`), never touched by checkpoint / rollback /
    /// `reset_for_new_parse`. Empty ⇒ every existence query is store-wide,
    /// the pre-`.89` behaviour, at the cost of one `is_empty` per query.
    lexical_fact_kinds: SharedLexicalFactKinds,
    /// `ENGINE-UNIVERSAL-SERVICES.161`: how the language spells a character, for `value_compare_codepoint`.
    /// Grammar-constant, as the field above.
    character_spellings: SharedCharacterSpellings,
    /// `RGX-0078.5.j.4` (K4a): the chain UNDO TRAIL — one entry per
    /// `active_chain` mutation (see [`ChainTrailOp`]). Checkpoints record its
    /// length instead of cloning chain content; rollbacks unwind the entries
    /// above the checkpoint's length. Append-only between unwinds; cleared
    /// only with a fresh state. Growth is bounded by the parse's net
    /// un-unwound scope operations (regex: ~2 per lookaround) — commits
    /// deliberately do NOT truncate it, because an outer speculation may
    /// still unwind past committed operations (the same LIFO discipline the
    /// former content snapshots relied on).
    chain_trail: Vec<ChainTrailOp>,
    /// `.3.3.4.b.5.1.5.c`: composed-predicate registry, seeded at parser
    /// construction from `CompiledSemanticRuntimeAnnotations.predicate_defs`
    /// via `set_predicate_defs`. `evaluate_predicate` consults this when a
    /// predicate name is not a built-in — that's how a runtime
    /// `@predicate <user-defined-name>` call dispatches to its
    /// `@predicate_def:` body. Empty in a freshly-`new`'d state.
    /// (`-0207`: FxHash; the public `set_predicate_defs` /
    /// `reset_for_new_parse` signatures keep std maps and convert here.)
    predicate_defs: SharedPredicateDefs,
    /// `.3.3.4.b.5.1.6`: cumulative operation counters (observability).
    counters: SemanticStoreCounters,
    /// MEMO-STORE-SOUNDNESS.2 — the store WRITE epoch: an IDENTITY OF THE
    /// STORE's CONTENT. Every observable store MUTATION (fact emission/import,
    /// scope open/close, delta application) sets it to a FRESH value from
    /// `next_epoch`, a monotone allocator that never hands out a value twice;
    /// a rollback that actually discards something RESTORES it to the
    /// checkpoint's value, because the store's content IS the checkpoint's
    /// content again (`ENGINE-UNIVERSAL-SERVICES.111`, 2026-09-24 — before
    /// that a discarding rollback bumped the counter, so a memoized success
    /// stamped BEFORE a speculative branch was evicted by the branch's own
    /// rollback although nothing it had consulted had changed: `.28`'s first
    /// candidate re-parsed an instantiation head's parameter list on the
    /// instantiation route after the class route rolled back, entries
    /// +5.18 %). Pure queries never touch it. `memoized_call` stamps
    /// store-tainted memo entries with this epoch at insert time and treats
    /// them as valid only while it is unchanged: predicates are pure
    /// functions of (position-determined args, store), and one epoch value
    /// names exactly one content, so an unchanged epoch means every predicate
    /// the cached body evaluated would evaluate identically today — replay is
    /// sound. A changed epoch evicts the entry and the retry honestly
    /// re-parses (the `sem_memo_*` sound anchors). Deliberately NOT part of
    /// the memo key (a keyed epoch would strand every entry on each write and
    /// collapse the memo on store-heavy grammars — the rejected alternative
    /// in `docs/tasks/MEMO-STORE-SOUNDNESS.md` §2).
    write_epoch: u64,
    /// `ENGINE-UNIVERSAL-SERVICES.111` — the epoch ALLOCATOR: the largest
    /// epoch ever handed out. A mutation takes `next_epoch + 1`; a rollback
    /// restores an older `write_epoch` and leaves this alone, so no two
    /// distinct store contents ever share an epoch value.
    next_epoch: u64,
    /// `MEMO-STORE-SOUNDNESS.4`: how often a dependence on the store was found without a
    /// predicate (see [`Self::store_dependence`]). Monotone: a rollback does not touch it.
    other_store_dependence: std::cell::Cell<u64>,
    /// Set when `scope_kind_depth_below` answers no; taken by [`Self::note_refused_pre_predicate`].
    depth_limit_answered_no: std::cell::Cell<bool>,
    /// The furthest place where a nesting limit refused a rule ([`Self::nesting_limit_met`]). A diagnostic: a rollback
    /// does not touch it and nothing in a parse reads it.
    nesting_limit_met: Option<NestingLimitMet>,
    /// `SV-EXH-PROOF.3.3.4.b.6.2.36.2` — the rule whose IIFE / transaction
    /// currently owns the state. Set by `with_rule_context` (called by the
    /// generated `with_semantic_runtime_rule_transaction` wrapper); cleared
    /// on exit. Used to tag `emit_fact` / `evaluate_predicate` / `apply_delta`
    /// trace events with the rule that triggered them, so every state-store
    /// trace event answers WHO + WHY (no more "anonymous" events). Per
    /// [[feedback_why_and_where_before_solution]].
    ///
    /// Tracked as a stack (Vec) rather than `Option<String>` because rule
    /// transactions nest (parent rule calls child rule which is itself
    /// wrapped in a per-rule transaction); each entry/exit
    /// push/pops the innermost frame.
    ///
    /// RGX-0078.5.i.2 (P0) — entries are `Cow<'static, str>` so the two parse
    /// hot paths push allocation-free: generated parsers pass `&'static str`
    /// rule-name literals and the interpreter passes interned `&'static str`
    /// names (both `Cow::Borrowed`). Owners of non-static names (the stimuli
    /// generator) pass an owned `String` (`Cow::Owned`) — unchanged cost.
    current_rule_context_stack: Vec<Cow<'static, str>>,
    /// FINAL-PHASE-PREDICATE.2: the worklist of `phase: final` obligations
    /// enqueued (with args already resolved) during the parse. Appended by
    /// [`Self::enqueue_deferred_obligation`], truncated on rollback (via
    /// `SemanticRuntimeCheckpoint.deferred_len`), captured/replayed across the
    /// tournament delta path (via `SemanticRuntimeDelta.new_obligations`), and
    /// drained ONCE at top-level parse success by
    /// [`Self::discharge_deferred_obligations`]. Not consulted by any predicate
    /// during the pass (obligations are inert until discharge), so it never
    /// taints the memo (`write_epoch` is untouched by enqueue).
    deferred_obligations: Vec<DeferredObligation>,
    /// RGX-0078.5.i.4 (P1 STEP-0) — per-rule-id memo-HIT counters, recorded by the
    /// generated parser's `memoized_call` hit paths (fail-set, valid tainted-failure,
    /// success replay) ONLY while its transactional coverage stack is enabled (the
    /// same opt-in that gates the outcome dump), so ordinary parsing pays nothing.
    /// Engine-owned deliberately — reachable through the EXISTING emitted
    /// `semantic_runtime_state()` accessor, so the registry's outcome dump needs NO
    /// new generated-parser API and PREVIOUSLY-generated parsers keep compiling
    /// (the `.5.i.1.t1` lesson: a new emitted-API requirement forces the
    /// non-canonical bootstrap regen path). Cumulative like every counter here:
    /// truncation rollbacks never rewind it. `raw entries − hits` = body executions
    /// per rule — the P1b lost-hit surface the inline census prices.
    memo_hit_counts: Vec<u64>,
}

#[derive(Debug)]
pub struct SemanticRuntimeTransaction<'a> {
    state: &'a mut SemanticRuntimeState,
    checkpoint: SemanticRuntimeCheckpoint,
    committed: bool,
    /// SV-EXH-PROOF.3.3.4.b.6.2.36.2 — name of the rule (if any) that owns
    /// this transaction. Used to annotate the `rollback_to` trace event so
    /// rollback events are no longer "anonymous" w.r.t. which try_parse /
    /// rule transaction owned them. Per [[feedback_why_and_where_before_solution]]:
    /// every issue / unexpected behaviour needs WHY (cause) and WHERE
    /// (rule/function); rollback events without rule_name only gave us WHY.
    rule_name: Option<std::borrow::Cow<'a, str>>,
}

/// RGX-0078.5.i.2 (P0) — a DEFERRED rollback label: the parts needed to name a
/// rollback's owner, materialized into a string ONLY inside the trace-enabled
/// branch of [`SemanticRuntimeState::rollback_to_labeled`].
///
/// WHY: the `.5.i.1` cost census measured that building these labels EAGERLY —
/// two `String`s per failed `try_parse` speculation plus one `format!` per
/// successful tournament branch (C3-B cleanup), consumed only under trace —
/// cost ≈14.7% of the whole regex bench (2676 rollbacks/bench, ~31ns each).
/// Carrying the label as cheap parts (`Copy`: a couple of pointers + integers)
/// keeps the always-on WHO/WHY observability contract intact while making the
/// trace-off hot path allocation-free.
///
/// The materialized forms reproduce the previous eager strings byte-for-byte,
/// so enabled-trace output is unchanged.
#[derive(Clone, Copy)]
pub enum RollbackLabel<'a> {
    /// No context available (legacy `rollback_to` / tests / library-import).
    Unspecified,
    /// A plain borrowed label (a rule name or a fixed literal).
    Str(&'a str),
    /// A failed `try_parse` speculation owned by `rule` (`None` = top-level).
    TryParseErr(Option<&'a str>),
    /// A C3-B per-successful-branch tournament cleanup
    /// (`branch` is 1-based, matching the branch-entry trace lines).
    C3bBranchCleanup {
        rule: &'a str,
        branch: usize,
        total: usize,
    },
}

impl RollbackLabel<'_> {
    /// Materialize the label text. Call ONLY inside a trace-enabled branch —
    /// the whole point of this type is that the hot path never runs this.
    fn materialize(&self) -> Cow<'_, str> {
        match self {
            RollbackLabel::Unspecified => Cow::Borrowed("<unspecified>"),
            RollbackLabel::Str(label) => Cow::Borrowed(label),
            RollbackLabel::TryParseErr(Some(rule)) => {
                Cow::Owned(format!("{} (try_parse Err)", rule))
            }
            RollbackLabel::TryParseErr(None) => {
                Cow::Borrowed("<top-level try_parse> (try_parse Err)")
            }
            RollbackLabel::C3bBranchCleanup {
                rule,
                branch,
                total,
            } => Cow::Owned(format!("{} (C3-B branch {}/{} cleanup)", rule, branch, total)),
        }
    }
}

impl Default for SemanticRuntimeState {
    /// `ENGINE-UNIVERSAL-SERVICES.136`: a HOLLOW state, with no scope at all and no allocation. It is what
    /// `std::mem::take` leaves in the place of a state while a transaction holds it: a generated parser's rule
    /// transaction (and the interpreter's mirror of it) takes the state, works on it and puts it back, and nothing
    /// reads the place in between (the helpers called there take the transaction, never the parser's state). When
    /// this was `Self::new()`, each transaction built a whole state with its global scope (two vectors of one element)
    /// and dropped it a moment later: two allocations and two frees for each rule entered through a transaction, on
    /// every grammar. A state to USE is built by [`Self::new`]; every constructor in the engine calls that one.
    fn default() -> Self {
        Self {
            scopes: Vec::new(),
            facts: Vec::new(),
            fact_index: FactIndex::default(),
            scope_arena: Vec::new(),
            active_chain: SmallVec::new(),
            lexical_fact_kinds: SharedLexicalFactKinds::default(),
            character_spellings: SharedCharacterSpellings::default(),
            chain_trail: Vec::new(),
            predicate_defs: SharedPredicateDefs::default(),
            counters: SemanticStoreCounters::default(),
            write_epoch: 0,
            next_epoch: 0,
            other_store_dependence: std::cell::Cell::new(0),
            depth_limit_answered_no: std::cell::Cell::new(false),
            nesting_limit_met: None,
            current_rule_context_stack: Vec::new(),
            deferred_obligations: Vec::new(),
            memo_hit_counts: Vec::new(),
        }
    }
}

impl SemanticRuntimeState {
    pub fn new() -> Self {
        // `.3.3.4.b.5.1.3`: the global (root) scope is arena entry 0. The
        // legacy `scopes` Vec and the new `active_chain` Vec are populated
        // in lockstep — both reference the same global frame.
        let root_node = ScopeNode {
            id: ScopeId::ROOT,
            parent: None,
            kind: SemanticScopeKind::Global,
            name: None,
            closed: false,
            depth_when_opened: 0,
        };
        Self {
            scopes: vec![SemanticScopeFrame {
                kind: SemanticScopeKind::Global,
                name: None,
            }],
            facts: Vec::new(),
            fact_index: FactIndex::default(),
            scope_arena: vec![root_node],
            active_chain: smallvec![ScopeId::ROOT],
            lexical_fact_kinds: SharedLexicalFactKinds::default(),
            character_spellings: SharedCharacterSpellings::default(),
            chain_trail: Vec::new(),
            predicate_defs: SharedPredicateDefs::default(),
            counters: SemanticStoreCounters::default(),
            write_epoch: 0,
            next_epoch: 0,
            other_store_dependence: std::cell::Cell::new(0),
            depth_limit_answered_no: std::cell::Cell::new(false),
            nesting_limit_met: None,
            // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — initialised empty; the
            // generated parser's per-rule IIFE pushes/pops via
            // `push_rule_context` / `pop_rule_context`.
            current_rule_context_stack: Vec::new(),
            // FINAL-PHASE-PREDICATE.2 — empty worklist; `phase: final`
            // predicates enqueue obligations during the parse.
            deferred_obligations: Vec::new(),
            // RGX-0078.5.i.4 (P1 STEP-0) — empty until a coverage-enabled parse
            // records memo hits; grown on demand by `record_memo_hit`.
            memo_hit_counts: Vec::new(),
        }
    }

    /// SV-EXH-PROOF.3.3.4.b.6.2.36.2 — push the rule whose transaction is
    /// taking ownership of state-store events. Trace events fired between
    /// `push_rule_context(rule)` and the matching `pop_rule_context()` will
    /// include the rule name. Stack discipline: every push must be paired
    /// with exactly one pop (the generated IIFE handles this).
    ///
    /// Allocating form — kept signature-compatible so PREVIOUSLY-generated
    /// parsers still compile against this lib (the canonical `make focus_*`
    /// regen builds `ast_pipeline` WITH the old `generated_parsers`; a
    /// breaking signature here would force the non-canonical bootstrap regen
    /// path that caused the `.5.i.1.t1` annotation-payload drift incident).
    /// Hot paths use [`Self::push_rule_context_static`] instead.
    pub fn push_rule_context(&mut self, rule_name: &str) {
        self.current_rule_context_stack
            .push(Cow::Owned(rule_name.to_string()));
    }

    /// RGX-0078.5.i.2 (P0) — the no-alloc form: a `&'static str` rule name
    /// (generated parsers pass rule-name literals; the interpreter passes
    /// interned names) is pushed as `Cow::Borrowed`, with NO per-entry
    /// allocation. The previous `&str`-only signature forced a `to_string()`
    /// on EVERY rule entry (the measured V1 census surface, ≈−4.3% of the
    /// regex bench).
    pub fn push_rule_context_static(&mut self, rule_name: &'static str) {
        self.current_rule_context_stack
            .push(Cow::Borrowed(rule_name));
    }

    /// Pair with `push_rule_context`. Pops the innermost frame.
    pub fn pop_rule_context(&mut self) {
        self.current_rule_context_stack.pop();
    }

    /// Returns the innermost rule context (if any). Used by the state-store
    /// trace events to identify the rule that triggered them.
    pub fn current_rule_context(&self) -> Option<&str> {
        self.current_rule_context_stack
            .last()
            .map(|s| s.as_ref())
    }

    /// SV-EXH-PROOF.3.3.4.b.6.2.36.2 — return the FULL nested call chain
    /// joined by `>` (e.g. `class_declaration > class_item > function_declaration
    /// > tf_port_item > data_type > declared_type_parameter_identifier`).
    /// Used in trace events so WHO is the full call context, not just the
    /// innermost rule — answers "where in the rule hierarchy did this fire"
    /// per the user's 2026-05-25 clarification of
    /// [[feedback_why_and_where_before_solution]].
    pub fn rule_context_path(&self) -> String {
        self.rule_context_path_shown().to_string()
    }

    /// `ENGINE-UNIVERSAL-SERVICES.136`: the same path as a value that writes itself. A trace line takes it as an
    /// argument, and the arguments of a trace line are evaluated whether or not the line is rendered: with the
    /// `String` form every question, every emitted fact and every applied delta joined the whole rule stack into a
    /// new string while tracing was off. This form is two words until something formats it.
    pub fn rule_context_path_shown(&self) -> RuleContextPath<'_> {
        RuleContextPath(&self.current_rule_context_stack)
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.6` observability — counters, dump_facts, explain.
    // -------------------------------------------------------------------------

    /// Snapshot of the cumulative operation counters.
    ///
    /// RGX-0078.5.j.4 (`-0201`) — observability boundary: the diagnostic-only
    /// `rollbacks_nonempty_chain` classification is exact on OBSERVED parses
    /// (any parse with a diagnostic consumer opted in before parsing — see
    /// the field doc); a bare parse may skip it. All required semantic
    /// counters (`predicate_evaluations` memo taint) and the rollback
    /// telemetry quartet are exact on every parse.
    pub fn counters(&self) -> &SemanticStoreCounters {
        &self.counters
    }

    /// RGX-0078.5.i.4 (P1 STEP-0) — record one memo HIT for `rule_id`. Called by the
    /// generated parser's `memoized_call` hit paths, gated on its `coverage_enabled`
    /// flag (zero cost for ordinary parsing). Grow-on-demand so the engine never
    /// needs the grammar's rule count up front. Cumulative — never rewound by
    /// truncation rollbacks (the standing counter semantics).
    pub fn record_memo_hit(&mut self, rule_id: usize) {
        if self.memo_hit_counts.len() <= rule_id {
            self.memo_hit_counts.resize(rule_id + 1, 0);
        }
        self.memo_hit_counts[rule_id] += 1;
    }

    /// RGX-0078.5.i.4 (P1 STEP-0) — the per-rule-id memo-hit counters (index =
    /// generated rule id; may be shorter than the grammar's rule count — absent
    /// tail entries are zero). Empty unless a coverage-enabled parse recorded hits.
    pub fn memo_hit_counts(&self) -> &[u64] {
        &self.memo_hit_counts
    }

    /// MEMO-STORE-SOUNDNESS.2 — the cumulative store-consulting predicate
    /// evaluation count (the memo taint signal; see the field doc on
    /// [`SemanticStoreCounters::predicate_evaluations`]). `memoized_call`
    /// snapshots this before a rule body and compares after: a changed count
    /// means the body (transitively — nested rules' pre/post gates, inline
    /// branch predicates, composed defs) consulted the mutable store, so
    /// neither its failure nor its success may be cached under the
    /// store-blind `(rule, position)` key.
    pub fn predicate_evaluations(&self) -> u64 {
        self.counters.predicate_evaluations.get()
    }

    /// `MEMO-STORE-SOUNDNESS.4`: a number that moves whenever what is being read is found to
    /// depend on the store: a predicate was evaluated, the memo answered with a reading that had
    /// evaluated one, or a `@close_scope` found no scope of its kind. `memoized_call` compares
    /// it before and after a rule's body. `predicate_evaluations` keeps its own meaning for the
    /// statistics.
    #[inline]
    pub fn store_dependence(&self) -> u64 {
        self.counters
            .predicate_evaluations
            .get()
            .wrapping_add(self.other_store_dependence.get())
    }

    /// `MEMO-STORE-SOUNDNESS.4`: record a dependence on the store that evaluates no predicate.
    #[inline]
    pub fn note_store_dependence(&self) {
        self.other_store_dependence
            .set(self.other_store_dependence.get().wrapping_add(1));
    }

    /// MEMO-STORE-SOUNDNESS.2 — the current store write epoch (see the field
    /// doc). `memoized_call` stamps tainted memo entries with this and
    /// re-validates on every hit.
    pub fn write_epoch(&self) -> u64 {
        self.write_epoch
    }

    /// `ENGINE-UNIVERSAL-SERVICES.111` — a store MUTATION: the content is new,
    /// so it gets an epoch value nobody has ever seen (see `write_epoch`).
    #[inline]
    fn fresh_write_epoch(&mut self) {
        self.next_epoch += 1;
        self.write_epoch = self.next_epoch;
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.6`: iterate the facts matching `filter`.
    /// A `None` filter field matches anything; `Some` fields are ANDed.
    /// Read-only — does not touch counters. Iteration order is insertion
    /// order (the master Vec order).
    pub fn dump_facts<'a>(
        &'a self,
        filter: &'a FactFilter,
    ) -> impl Iterator<Item = &'a SemanticFactRecord> + 'a {
        self.facts.iter().filter(move |fact| {
            let kind_ok = filter
                .kind
                .as_deref()
                .is_none_or(|k| fact.kind.eq_ignore_ascii_case(k));
            let scope_ok = filter
                .scope_id
                .is_none_or(|s| fact.scope_id == s);
            kind_ok && scope_ok
        })
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.6`: read-only query plan for a
    /// `has_fact(kind, name)` query — reports which index serves it and how
    /// many candidate facts the index lookup yields, WITHOUT executing the
    /// query. Powers an `--explain`-style diagnostic.
    pub fn explain_has_fact(&self, kind: &str, name: &SemanticRuntimeValue) -> QueryExplain {
        // The `(scope, name)` per-kind index serves `has_fact`; the
        // candidate count is the number of index entries matching the name
        // across all scope depths (what `any_with_name` would scan).
        let candidate_count = self
            .fact_index
            .positions_for_name(kind, FactNameRef::from_runtime_value(name))
            .count();
        QueryExplain {
            query: format!("has_fact({}, {:?})", kind, name),
            index_used: "FactIndex.by_kind[kind].by_scope_and_name".to_string(),
            candidate_count,
        }
    }

    /// `SV-EXH-PROOF.3.3.4.b.5.1.5.c`: seed the composed-predicate registry.
    /// Called once at parser construction (and after each `parse()` reset)
    /// so a runtime `@predicate <user-defined-name>` call can resolve its
    /// `@predicate_def:` body. Built-in predicate names never reach this
    /// registry — they are handled directly by `evaluate_predicate`.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.134`: takes the compiled annotations' shared registry as a pointer, or a map,
    /// which becomes a registry of its own.
    pub fn set_predicate_defs(&mut self, defs: impl Into<SharedPredicateDefs>) {
        self.predicate_defs = defs.into();
    }

    /// `ENGINE-UNIVERSAL-SERVICES.134`: the registry this state resolves a composed predicate against.
    pub fn predicate_defs(&self) -> &SharedPredicateDefs {
        &self.predicate_defs
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: install the kinds declared
    /// `visibility: lexical` (`CompiledSemanticRuntimeAnnotations::lexical_fact_kinds`).
    /// Grammar-constant, so it is installed once at construction by every
    /// consumer of the state — the generated parser, the parse-harness
    /// interpreter and the stimuli generator's generation-time store — and
    /// survives `reset_for_new_parse`. Keys are lower-cased here so a caller
    /// may pass the declared spelling.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.134`: the compiled annotations' shared set is kept as the pointer it is.
    pub fn set_lexical_fact_kinds<S: LexicalFactKindsSource>(&mut self, kinds: S) {
        self.lexical_fact_kinds = kinds.into_shared();
    }

    /// `ENGINE-UNIVERSAL-SERVICES.161`: install the grammar's `@character_spellings`
    /// (`CompiledSemanticRuntimeAnnotations::character_spellings`), once, at construction. A state without it reads a
    /// single character and nothing else.
    pub fn set_character_spellings(&mut self, spellings: SharedCharacterSpellings) {
        self.character_spellings = spellings;
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: the kinds installed by
    /// [`Self::set_lexical_fact_kinds`], lower-cased.
    pub fn lexical_fact_kinds(&self) -> &FxHashSet<String> {
        &self.lexical_fact_kinds
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: is `kind` declared `visibility: lexical`?
    /// The empty-set fast path costs one branch and no allocation, which is
    /// what keeps a grammar without lexical kinds at the pre-`.89` cost.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.134`: a kind that is already lower-case, which is how a grammar writes one, is
    /// looked up as it is; only a spelling with a capital is lower-cased into a new string.
    fn kind_is_lexical(&self, kind: &str) -> bool {
        if self.lexical_fact_kinds.is_empty() {
            return false;
        }
        if kind.bytes().any(|byte| byte.is_ascii_uppercase()) {
            self.lexical_fact_kinds.contains(&kind.to_ascii_lowercase())
        } else {
            self.lexical_fact_kinds.contains(kind)
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: is the fact at `position` visible under
    /// LEXICAL visibility — was it emitted into a scope that is still open?
    /// The root scope is always on the chain, so a root-level fact (every
    /// fact of a grammar that opens no scopes, every library import) is
    /// visible everywhere. O(active depth), read against the LIVE chain, so
    /// it auto-unwinds the instant `@close_scope` pops the scope and is
    /// restored by a rollback that re-opens it.
    fn fact_is_lexically_visible(&self, position: usize) -> bool {
        self.active_chain.contains(&self.facts[position].scope_id)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: the `(kind, name)` candidate positions
    /// an existence query may consult — every position for a store-visible
    /// kind, only the lexically visible ones for a lexical kind. The single
    /// funnel the attribute-reading arms of `evaluate_predicate` share, so a
    /// kind's visibility rule cannot be honoured by one arm and missed by
    /// another.
    fn visible_positions_for_name<'a>(
        &'a self,
        kind: &str,
        name: FactNameRef<'a>,
    ) -> impl Iterator<Item = usize> + 'a {
        let lexical = self.kind_is_lexical(kind);
        self.fact_index
            .positions_for_name(kind, name)
            .filter(move |&position| !lexical || self.fact_is_lexically_visible(position))
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: `has_fact` / `lacks_fact` under the
    /// kind's declared visibility — the store-wide O(1)-average index probe
    /// for a store-visible kind, the visible-candidate scan for a lexical one.
    fn any_fact_visible_with_name(&self, kind: &str, name: FactNameRef<'_>) -> bool {
        if self.kind_is_lexical(kind) {
            self.visible_positions_for_name(kind, name).next().is_some()
        } else {
            self.fact_index.any_with_name(kind, name)
        }
    }

    /// `PGEN-RGX-0078-0198`: the in-place per-parse reset — the allocation-
    /// reusing equivalent of the historical generated `prepare_parse_state`
    /// ceremony (`facts().to_vec()` snapshot → whole
    /// `SemanticRuntimeState::new()` replacement/drop → `push_fact_record`
    /// replay → `set_predicate_defs` fresh clone), which priced at ≈22.6 ns of
    /// every parse (G3, `docs/tasks/artifacts/g3_setup_teardown_pricing/`).
    ///
    /// Exact-equivalence contract (proven against the replayed legacy ceremony
    /// by the `reset_for_new_parse_*` tests via the derived `PartialEq`):
    /// after this call the state is field-for-field equal to a fresh `new()`
    /// state that replayed every fact via `push_fact_record` and was then
    /// seeded with `set_predicate_defs(predicate_defs.clone())`:
    /// - facts survive in insertion order, each re-stamped to the root scope
    ///   (`scope_depth = 0`, `scope_id = ScopeId::ROOT`) exactly as the replay
    ///   re-bases them, with the `(kind, scope_depth, name)` index rebuilt in
    ///   ascending-position order;
    /// - `write_epoch` and `counters.facts_imported` equal `facts.len()` (the
    ///   replay bumps both once per record); every other counter and state
    ///   category — scopes, scope arena, active chain, chain trail,
    ///   rule-context stack, deferred obligations, memo-hit counters — returns
    ///   to `new()` semantics;
    /// - `predicate_defs` is overwritten from the caller's table. A caller may
    ///   have replaced the registry between parses through the public
    ///   `semantic_runtime_state_mut()` surface, so preserving it in place
    ///   would be a behavior change — which is also why a first-parse reset
    ///   bypass is unsound and no such bypass exists here.
    pub fn reset_for_new_parse<D: PredicateDefsSource + ?Sized>(&mut self, predicate_defs: &D) {
        self.scopes.clear();
        self.scopes.push(SemanticScopeFrame {
            kind: SemanticScopeKind::Global,
            name: None,
        });
        self.scope_arena.clear();
        self.scope_arena.push(ScopeNode {
            id: ScopeId::ROOT,
            parent: None,
            kind: SemanticScopeKind::Global,
            name: None,
            closed: false,
            depth_when_opened: 0,
        });
        self.active_chain.clear();
        self.active_chain.push(ScopeId::ROOT);
        self.chain_trail.clear();
        self.current_rule_context_stack.clear();
        self.deferred_obligations.clear();
        self.memo_hit_counts.clear();
        self.counters = SemanticStoreCounters::default();
        self.counters.facts_imported = self.facts.len() as u64;
        self.write_epoch = self.facts.len() as u64;
        self.next_epoch = self.facts.len() as u64;
        let facts = &mut self.facts;
        let fact_index = &mut self.fact_index;
        fact_index.by_kind.clear();
        for (position, record) in facts.iter_mut().enumerate() {
            record.scope_depth = 0;
            record.scope_id = ScopeId::ROOT;
            fact_index.insert(&record.kind, 0, &record.name, position);
        }
        // `ENGINE-UNIVERSAL-SERVICES.134`: the compiled annotations' registry is one pointer; it is kept when the
        // state already holds it. A drifted or foreign registry is replaced, as the copy did.
        predicate_defs.install_into(&mut self.predicate_defs);
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.3` scope-tree accessors
    // -------------------------------------------------------------------------

    /// Read-only access to the scope arena (every scope ever opened, alive
    /// or closed).
    pub fn scope_arena(&self) -> &[ScopeNode] {
        &self.scope_arena
    }

    /// Lookup a scope node by id. Returns `None` if the id is out of bounds
    /// (e.g., a stale id captured before rollback).
    pub fn scope_node(&self, id: ScopeId) -> Option<&ScopeNode> {
        self.scope_arena.get(id.index())
    }

    /// The id of the innermost currently-open scope. Always at least
    /// `ScopeId::ROOT` because the global scope is never closed.
    pub fn current_scope_id(&self) -> ScopeId {
        *self
            .active_chain
            .last()
            .expect("semantic runtime state always maintains at least the root scope")
    }

    /// The active scope chain from outermost (root) to innermost. Used by
    /// queries that need to walk up the visibility stack.
    pub fn active_chain(&self) -> &[ScopeId] {
        &self.active_chain
    }

    /// Iterate the direct children of `id` in the arena. O(arena.len())
    /// scan; future optimisation can maintain a per-node children list if
    /// query patterns demand it.
    pub fn scope_children(&self, id: ScopeId) -> impl Iterator<Item = &ScopeNode> + '_ {
        self.scope_arena
            .iter()
            .filter(move |node| node.parent == Some(id))
    }

    /// `SCOPE-CONTEXT-PREDICATE.1`: does any currently-open (active) scope — the
    /// innermost frame OR any enclosing ancestor up to and including root — have
    /// this kind? The shared walk behind the `in_scope_kind` /
    /// `not_in_scope_kind` predicates. Reads the LIVE `active_chain`, so it
    /// auto-unwinds the instant a scope closes (unlike the global+monotonic fact
    /// index, which `close_scope` never retracts). O(active-depth).
    fn active_scope_chain_has_kind(&self, kind: &SemanticScopeKind) -> bool {
        self.active_chain
            .iter()
            .filter_map(|id| self.scope_node(*id))
            .any(|node| &node.kind == kind)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.133`: HOW MANY currently-open scopes have this kind — the
    /// count behind `scope_kind_depth_at_least` / `scope_kind_depth_below`, of which
    /// [`Self::active_scope_chain_has_kind`] asks whether it is at least one. The same walk of
    /// the LIVE `active_chain`: a scope that has closed is not on it, so scopes side by side
    /// never add up, and a rollback that re-opens a scope restores the count. O(active depth),
    /// no allocation.
    fn active_scope_chain_count_of_kind(&self, kind: &SemanticScopeKind) -> usize {
        self.active_chain
            .iter()
            .filter_map(|id| self.scope_node(*id))
            .filter(|node| &node.kind == kind)
            .count()
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.4` resolve_path — multi-segment dotted lookup through
    // the scope tree.
    // -------------------------------------------------------------------------

    /// `SV-EXH-PROOF.3.3.4.b.5.1.4`: resolve a path of names through the scope tree. How the language writes a path is
    /// the caller's to say, and so is the attribute by which a fact leads to a scope: `separator` stands between two
    /// names, and `leads_to` names the attribute whose value is the name of the scope the next name is sought in
    /// (`ENGINE-UNIVERSAL-SERVICES.161`: both were built in, as `.` and `type_ref`).
    ///
    /// **Algorithm (one name at a time):**
    ///
    /// - An empty path, an empty name in it or an empty separator → `Unresolved`.
    /// - **The first name:** walk the active chain innermost → outermost. For each active scope, scan its emitted
    ///   facts. The first fact of that name wins. If no scope contains one, the path is `Unresolved` with an empty
    ///   prefix.
    /// - **Each further name:** the fact before it carries the attribute `leads_to`. Find any scope of the name that
    ///   value gives, and look the next name up in that scope's facts. The first match wins; absence is `Unresolved`
    ///   with the prefix walked so far.
    /// - When all names resolve, return `Resolved` with the deepest fact's kind / name / scope_id / attributes.
    ///
    /// **Complexity:** O(active_chain_depth × facts_per_scope) for the first name; O(arena_size) for finding each
    /// subsequent scope by name + O(facts_in_target_scope) per inner lookup. The future optimisation (a `(name)`-keyed
    /// index across scopes) is tracked under `feedback_universal_semantic_store`; for now linear scans are adequate at
    /// uvm-scale fact populations (sub-microsecond walks per the perf contract §3.3 budget for `resolve_path` ≤ 1 µs at
    /// depth 5).
    pub fn resolve_path(&self, path: &str, separator: &str, leads_to: &str) -> ResolveResult {
        let mut resolved_prefix: Vec<String> = Vec::new();
        let mut found: Option<&SemanticFactRecord> = None;
        if separator.is_empty() || path.split(separator).any(str::is_empty) {
            return ResolveResult::Unresolved { resolved_prefix, last_kind: None };
        }
        for name in path.split(separator) {
            let position = match found {
                None => self
                    .active_chain
                    .iter()
                    .rev()
                    .find_map(|&scope_id| self.find_fact_position_by_name_in_scope(scope_id, name)),
                Some(fact) => attribute_text(fact, leads_to)
                    .and_then(|scope_name| self.find_scope_by_name(&scope_name))
                    .and_then(|scope_id| self.find_fact_position_by_name_in_scope(scope_id, name)),
            };
            let Some(position) = position else {
                return ResolveResult::Unresolved { resolved_prefix, last_kind: found.map(|fact| fact.kind.clone()) };
            };
            found = Some(&self.facts[position]);
            resolved_prefix.push(name.to_string());
        }
        match found {
            Some(fact) => ResolveResult::Resolved {
                kind: fact.kind.clone(),
                name: fact.name.clone(),
                scope_id: fact.scope_id,
                attributes: fact.attributes.clone(),
            },
            None => ResolveResult::Unresolved { resolved_prefix, last_kind: None },
        }
    }

    /// Helper: scan `self.facts` for the first fact in `scope_id` whose
    /// textual `name` matches. Returns the position in `self.facts` so the
    /// caller can borrow the record via index without re-fetching.
    fn find_fact_position_by_name_in_scope(&self, scope_id: ScopeId, name: &str) -> Option<usize> {
        self.facts.iter().position(|f| {
            f.scope_id == scope_id && fact_name_matches(&f.name, name)
        })
    }

    /// Helper: find any scope in the arena (active OR closed) whose `name`
    /// text matches the supplied value. First match wins; ties go to the
    /// earliest arena insertion order (outermost / oldest). Returns
    /// `ScopeId::ROOT` is not a match unless the root's name happens to
    /// equal `name` — typically root.name is None.
    fn find_scope_by_name(&self, name: &str) -> Option<ScopeId> {
        for node in &self.scope_arena {
            if let Some(scope_name) = &node.name {
                if fact_name_matches(scope_name, name) {
                    return Some(node.id);
                }
            }
        }
        None
    }

    pub fn scopes(&self) -> &[SemanticScopeFrame] {
        &self.scopes
    }

    pub fn facts(&self) -> &[SemanticFactRecord] {
        &self.facts
    }

    pub fn current_scope(&self) -> &SemanticScopeFrame {
        self.scopes
            .last()
            .expect("semantic runtime state always maintains at least the global scope")
    }

    pub fn transaction(&mut self) -> SemanticRuntimeTransaction<'_> {
        let checkpoint = self.checkpoint();
        SemanticRuntimeTransaction {
            state: self,
            checkpoint,
            committed: false,
            rule_name: None,
        }
    }

    /// SV-EXH-PROOF.3.3.4.b.6.2.36.2 — same as `transaction()` but tags the
    /// transaction with a `rule_name` so rollback trace events identify the
    /// owning rule. Use this from generated parsers' per-rule transaction
    /// wrappers; `transaction()` stays available for callers that don't have
    /// (or don't need) a rule identity (tests, library import path, etc.).
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.136`: the name is BORROWED. A generated parser passes its rule-name literal, and
    /// this function copied it into a `String` at every transaction: one allocation and one free per rule entered
    /// through a transaction, for a label only a rollback's trace line reads.
    pub fn transaction_named<'a>(&'a mut self, rule_name: &'a str) -> SemanticRuntimeTransaction<'a> {
        let checkpoint = self.checkpoint();
        SemanticRuntimeTransaction {
            state: self,
            checkpoint,
            committed: false,
            rule_name: Some(std::borrow::Cow::Borrowed(rule_name)),
        }
    }

    pub fn transaction_for_rule<'a>(
        &'a mut self,
        compiled: &CompiledSemanticRuntimeAnnotations,
        rule_name: &str,
    ) -> (SemanticRuntimeTransaction<'a>, usize) {
        // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — use the rule-named transaction so
        // any auto-rollback on Drop identifies the rule in the trace. The name is owned here: this
        // signature (which generated parsers call) does not tie the name's lifetime to the transaction's.
        let checkpoint = self.checkpoint();
        let mut transaction = SemanticRuntimeTransaction {
            state: self,
            checkpoint,
            committed: false,
            rule_name: Some(std::borrow::Cow::Owned(rule_name.to_string())),
        };
        let applied = transaction.apply_compiled_rule(compiled, rule_name);
        (transaction, applied)
    }

    pub fn checkpoint(&self) -> SemanticRuntimeCheckpoint {
        SemanticRuntimeCheckpoint {
            fact_len: self.facts.len(),
            // FINAL-PHASE-PREDICATE.2: record the obligation worklist length so
            // a rollback to this checkpoint discards obligations enqueued after
            // it (mirrors `fact_len`).
            deferred_len: self.deferred_obligations.len(),
            scope_arena_len: self.scope_arena.len(),
            // `RGX-0078.5.j.4` (K4a): two lens instead of a content clone at
            // ANY depth — the trail owns restoration (the K3d depth-1
            // sentinel this subsumes lives in git history).
            chain_len: self.active_chain.len(),
            chain_trail_len: self.chain_trail.len(),
            write_epoch: self.write_epoch,
        }
    }

    /// `RGX-0078.5.j.4` (K4a): is the live chain bit-identical to its state at
    /// the checkpoint? Exact by the trail's append-only-between-unwinds
    /// discipline: any mutation appends an entry, so equal length ⟺ zero
    /// mutations since the checkpoint ⟹ identical content.
    #[inline]
    fn chain_unchanged_since(&self, checkpoint: &SemanticRuntimeCheckpoint) -> bool {
        self.chain_trail.len() == checkpoint.chain_trail_len
    }

    /// `RGX-0078.5.j.4` (K4a): reconstruct the chain CONTENT as it was when
    /// `chain_trail.len()` equalled `trail_len`, by inverse-walking the trail
    /// above that mark over a clone of the live chain. Slow-path only (the
    /// extract `closed_scope_ids` filter); O(mutations since the checkpoint).
    fn reconstruct_chain_at(&self, trail_len: usize) -> ActiveChain {
        let mut chain = self.active_chain.clone();
        for op in self.chain_trail[trail_len..].iter().rev() {
            match op {
                ChainTrailOp::Pushed => {
                    chain.pop();
                }
                ChainTrailOp::Popped(id) => chain.push(*id),
                ChainTrailOp::Replaced(old) => chain = old.clone(),
            }
        }
        chain
    }

    // ========================================================================
    // SV-EXH-PROOF.3.3.4.b.6.2.33 — C3-B FIX: per-branch delta extraction +
    // winner-only replay. The multi-branch tournament codegen (in
    // ast_based_generator.rs) calls these to isolate each branch's semantic
    // effects, then applies ONLY the winning branch's delta to the committed
    // state. Eliminates the "loser-successful branch emissions accumulate in
    // committed state" defect ([[feedback_try_parse_must_snapshot_semantic_state]]
    // C3-B) by construction: state changes during branch B are captured in
    // the delta then rolled back; only winner's delta is reapplied.
    //
    // GUARANTEE: after a full tournament, the only effects that persist are
    // the WINNING branch's. Loser branches contribute zero state. The same
    // `has_fact` query at any later point returns the same answer regardless
    // of how many losing branches happened to emit facts. The class of bug
    // where a winning branch's emission gets wiped by a peer speculation's
    // rollback (Slice-65 trace showed this on T_repro) becomes structurally
    // impossible.
    // ========================================================================

    /// Capture the semantic effects accumulated since a checkpoint.
    /// Returns a delta that `apply_delta` can replay onto the state at
    /// any later point (provided the state's checkpoint matches the one
    /// used to extract this delta).
    #[inline]
    pub fn extract_delta_since(&self, checkpoint: &SemanticRuntimeCheckpoint) -> SemanticRuntimeDelta {
        // RGX-0078.5.i.5 P3c-i — the O(1) empty fast path. The write epoch is
        // monotone and bumped by EVERY delta-visible mutation (mutation-site
        // audit in the task leaf); a deferred-obligation enqueue is the one
        // deliberate exception, covered by the explicit length compare. When
        // both are unchanged the delta is empty BY PROOF, so skip the two
        // unconditional clones (`final_active_chain` + `final_scopes`), the
        // subslice copies, and the closed-scope filter — measured on the
        // 8-pattern bench, 93.6% of tournament extractions (and the memo
        // success-insert extractions on top) take this path. An empty delta's
        // `final_*` fields are never consumed: every `apply_delta` call site
        // (codegen + interpreter, audited) is guarded by `!delta.is_empty()`,
        // which ignores `final_*` by design.
        // RGX-0078.5.j.4 (K4a): guard inline / slow path outlined `#[cold]`,
        // so the dominant unchanged case costs a compare-and-construct at the
        // call site.
        if self.write_epoch == checkpoint.write_epoch
            && self.deferred_obligations.len() == checkpoint.deferred_len
        {
            debug_assert_eq!(self.facts.len(), checkpoint.fact_len);
            debug_assert_eq!(self.scope_arena.len(), checkpoint.scope_arena_len);
            debug_assert!(self.chain_unchanged_since(checkpoint));
            debug_assert_eq!(self.active_chain.len(), checkpoint.chain_len);
            return SemanticRuntimeDelta {
                new_facts: Vec::new(),
                new_scope_nodes: Vec::new(),
                closed_scope_ids: Vec::new(),
                final_active_chain: SmallVec::new(),
                final_scopes: Vec::new(),
                new_obligations: Vec::new(),
                base_epoch: checkpoint.write_epoch,
                base_scope_len: 0,
                base_arena_len: 0,
            };
        }
        self.extract_delta_since_slow(checkpoint)
    }

    /// The outlined slow path of [`Self::extract_delta_since`] — something
    /// mutated since the checkpoint, so the delta must be materialized.
    #[cold]
    #[inline(never)]
    fn extract_delta_since_slow(
        &self,
        checkpoint: &SemanticRuntimeCheckpoint,
    ) -> SemanticRuntimeDelta {
        let new_facts = if checkpoint.fact_len <= self.facts.len() {
            self.facts[checkpoint.fact_len..].to_vec()
        } else {
            Vec::new()
        };
        let new_scope_nodes = if checkpoint.scope_arena_len <= self.scope_arena.len() {
            self.scope_arena[checkpoint.scope_arena_len..].to_vec()
        } else {
            Vec::new()
        };
        // Pre-existing scopes that were CLOSED in this transaction: those
        // open at checkpoint time but NOT in the current `active_chain`
        // (closed since). RGX-0078.5.j.4 (K4a): the checkpoint no longer
        // carries chain content — reconstruct it from the trail (slow path
        // only, O(mutations since the checkpoint)).
        let checkpoint_chain = self.reconstruct_chain_at(checkpoint.chain_trail_len);
        let closed_scope_ids: Vec<ScopeId> = checkpoint_chain
            .iter()
            .filter(|id| !self.active_chain.contains(id))
            .copied()
            .collect();
        // FINAL-PHASE-PREDICATE.2: obligations appended past the checkpoint's
        // `deferred_len` are this branch's; capture them so `apply_delta` can
        // replay only the winning branch's onto committed state.
        let new_obligations = if checkpoint.deferred_len <= self.deferred_obligations.len() {
            self.deferred_obligations[checkpoint.deferred_len..].to_vec()
        } else {
            Vec::new()
        };
        SemanticRuntimeDelta {
            new_facts,
            new_scope_nodes,
            closed_scope_ids,
            final_active_chain: self.active_chain.clone(),
            final_scopes: self.scopes.clone(),
            new_obligations,
            base_epoch: checkpoint.write_epoch,
            base_scope_len: checkpoint_chain.len() as u32,
            base_arena_len: checkpoint.scope_arena_len as u32,
        }
    }

    /// Replay a delta onto the current state. Where the state is at the
    /// checkpoint that was passed to `extract_delta_since`, it is
    /// fast-forwarded to whatever the source transaction's end state was.
    ///
    /// `MEMO-STORE-SOUNDNESS.5`: a choice between alternatives always calls this at
    /// that checkpoint. A memo hit may not: its key is the rule and the position, and the
    /// same rule can be read at one position with other scopes open. The delta is then
    /// applied relative to the scopes open now. One comparison tells the two apart,
    /// because a write epoch names a store content.
    pub fn apply_delta(&mut self, delta: SemanticRuntimeDelta) {
        if self.write_epoch != delta.base_epoch {
            return self.apply_delta_elsewhere(delta);
        }
        // MEMO-STORE-SOUNDNESS.2 — a delta taints the memo only when it mutates
        // STORE state a predicate can read (facts appended / scopes opened /
        // scopes closed). FINAL-PHASE-PREDICATE.2: deferred obligations are
        // deliberately EXCLUDED from this condition — no predicate reads the
        // obligation worklist during the pass (obligations are inert until
        // discharge), so replaying a winning branch's obligation-only delta
        // must not evict tainted memo entries. Callers already skip apply_delta
        // for fully-empty deltas; guard anyway so a no-op apply never
        // invalidates tainted memo entries.
        if !delta.new_facts.is_empty()
            || !delta.new_scope_nodes.is_empty()
            || !delta.closed_scope_ids.is_empty()
        {
            self.fresh_write_epoch();
        }
        // Push new scope_arena nodes (preserving their `closed` flag —
        // a scope opened AND closed in the branch is reapplied as
        // closed; a scope opened and still active is reapplied as open).
        self.scope_arena.extend(delta.new_scope_nodes);
        // Mark pre-existing scopes as closed (those that were open at
        // checkpoint and closed during the branch). Idempotent.
        for id in &delta.closed_scope_ids {
            if let Some(node) = self.scope_arena.get_mut(id.index()) {
                node.closed = true;
            }
        }
        // Push new facts via the same path emit_fact takes, so the
        // per-kind secondary index stays consistent.
        for fact in delta.new_facts {
            let position = self.facts.len();
            self.fact_index.insert(&fact.kind, fact.scope_depth, &fact.name, position);
            self.facts.push(fact);
            self.counters.facts_emitted += 1;
        }
        // FINAL-PHASE-PREDICATE.2: replay the winning branch's deferred
        // obligations onto committed state, preserving their enqueue order
        // (discharge re-sorts by source_position, so append order is
        // immaterial). A losing branch's obligations were captured in ITS delta
        // and discarded with it, so only the winner's survive to discharge.
        self.deferred_obligations.extend(delta.new_obligations);
        // Restore active_chain + scopes to the branch's end state.
        // RGX-0078.5.j.4 (K4a): a wholesale chain replace is a trailed
        // mutation — the pre-replace chain MOVES into the trail (zero-copy)
        // so an outer rollback can unwind past this apply. Trailed only when
        // the content actually differs, so trail-length equality stays an
        // exact unchanged proof (the common tournament winner leaves the
        // chain untouched and must not degrade outer fast paths).
        if self.active_chain != delta.final_active_chain {
            let old_chain = std::mem::replace(&mut self.active_chain, delta.final_active_chain);
            self.chain_trail.push(ChainTrailOp::Replaced(old_chain));
        }
        self.scopes = delta.final_scopes;
        // SV-EXH-PROOF.3.3.4.b.6.2.28 cont. — self-explaining delta-apply.
        // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — include rule_context_path for WHO.
        crate::pgen_trace_high!(
            "🔁 apply_delta — facts now at {} (was lower), active_chain now {}, chain={}",
            self.facts.len(),
            self.active_chain.len(),
            self.rule_context_path_shown(),
        );
    }

    /// `MEMO-STORE-SOUNDNESS.5`: the part of [`Self::apply_delta`] for a state that is not the
    /// one the delta began with. The memo gives only deltas that add: a reading that closed an
    /// outer scope is stamped and never comes here. So every scope id below the delta's own
    /// arena entries stands for the scope that was innermost when it began, and here that is
    /// the scope innermost now; the delta's own scopes get the next numbers of this arena.
    #[cold]
    #[inline(never)]
    fn apply_delta_elsewhere(&mut self, delta: SemanticRuntimeDelta) {
        debug_assert!(
            delta.closed_scope_ids.is_empty(),
            "a reading that closed an outer scope is replayed only in the state it was read in"
        );
        if !delta.new_facts.is_empty() || !delta.new_scope_nodes.is_empty() {
            self.fresh_write_epoch();
        }
        let base_arena_len = delta.base_arena_len;
        let arena_len = self.scope_arena.len() as u32;
        let innermost = self.current_scope_id();
        let here = |id: ScopeId| {
            if id.0 >= base_arena_len {
                ScopeId(id.0 - base_arena_len + arena_len)
            } else {
                innermost
            }
        };
        let base_depth = (delta.base_scope_len as usize).saturating_sub(1);
        let depth_now = self.scopes.len() - 1;
        for mut node in delta.new_scope_nodes {
            node.id = here(node.id);
            node.parent = node.parent.map(here);
            node.depth_when_opened = node.depth_when_opened - base_depth + depth_now;
            self.scope_arena.push(node);
        }
        for mut fact in delta.new_facts {
            fact.scope_id = here(fact.scope_id);
            fact.scope_depth = fact.scope_depth - base_depth + depth_now;
            let position = self.facts.len();
            self.fact_index.insert(&fact.kind, fact.scope_depth, &fact.name, position);
            self.facts.push(fact);
            self.counters.facts_emitted += 1;
        }
        self.deferred_obligations.extend(delta.new_obligations);
        let base_scope_len = delta.base_scope_len as usize;
        for id in delta.final_active_chain.iter().skip(base_scope_len) {
            self.active_chain.push(here(*id));
            self.chain_trail.push(ChainTrailOp::Pushed);
        }
        self.scopes
            .extend(delta.final_scopes.into_iter().skip(base_scope_len));
        debug_assert_eq!(self.scopes.len(), self.active_chain.len());
    }

    pub fn rollback_to(&mut self, checkpoint: SemanticRuntimeCheckpoint) {
        self.rollback_to_named(checkpoint, None);
    }

    /// SV-EXH-PROOF.3.3.4.b.6.2.36.2 — same as `rollback_to` but tags the
    /// trace event with the rule/caller that owned the failing transaction
    /// or try_parse. Closes the "anonymous rollback" tooling gap per
    /// [[feedback_why_and_where_before_solution]] — every rollback now
    /// identifies WHO triggered it, not just WHAT was discarded.
    ///
    /// `caller_context` may be a bare rule name, a path like
    /// `"<rule> (try_parse Err)"`, `"<rule> (C3-B branch cleanup)"`, or any
    /// short label that helps diagnose which speculation owned the
    /// checkpoint. Pass `None` (or use `rollback_to`) when no context is
    /// available (legacy / tests / library-import).
    ///
    /// RGX-0078.5.i.2 (P0): hot-path callers whose label needs a `format!`
    /// (failed `try_parse` speculations, C3-B branch cleanups) should use
    /// [`Self::rollback_to_labeled`] with a [`RollbackLabel`] instead, so the
    /// label text is built only when trace actually consumes it.
    pub fn rollback_to_named(
        &mut self,
        checkpoint: SemanticRuntimeCheckpoint,
        caller_context: Option<&str>,
    ) {
        let label = match caller_context {
            Some(context) => RollbackLabel::Str(context),
            None => RollbackLabel::Unspecified,
        };
        self.rollback_to_labeled(checkpoint, label);
    }

    /// Same as [`Self::rollback_to_named`], but the caller context arrives as
    /// a DEFERRED [`RollbackLabel`] materialized only inside the trace-enabled
    /// branch (RGX-0078.5.i.2 P0 — kills the 2×`String` per failed speculation
    /// + the per-successful-branch `format!` the `.5.i.1` census measured at
    /// ≈14.7% of the regex bench, while preserving the WHO/WHY trace contract).
    #[inline]
    pub fn rollback_to_labeled(
        &mut self,
        checkpoint: SemanticRuntimeCheckpoint,
        label: RollbackLabel<'_>,
    ) {
        // RGX-0078.5.i.5 P3c-i — the O(1) no-op fast path (same proof as the
        // `extract_delta_since` fast path: monotone epoch + the epoch-blind
        // deferred-obligation length). Nothing was mutated since the
        // checkpoint, so the fact-index walk, the truncations, and the
        // active-chain restore are skipped; the classification counters (an
        // oracle surface) record EXACTLY what the slow path would have — this
        // state is `rollbacks_unchanged` by construction. Measured on the
        // 8-pattern bench, 98.8% of all rollbacks take this path. No trace
        // delta: an unchanged rollback never satisfied the trace condition
        // (facts discarded / arena shrink) on the slow path either.
        // RGX-0078.5.j.4 (K4a): the checkpoint is now a 6-word `Copy` value
        // (7 at K4a; the duplicate scope word left with `-0199`)
        // and this guard is `#[inline]` with the slow path outlined `#[cold]`
        // — the `-0148` counter dump measured 100% of the corpus-MAX cell's
        // 20,490 rollbacks taking this path, pricing the former per-call
        // non-`Copy` construct/copy/drop at 8.1% of the cell.
        if self.write_epoch == checkpoint.write_epoch
            && self.deferred_obligations.len() == checkpoint.deferred_len
        {
            debug_assert_eq!(self.facts.len(), checkpoint.fact_len);
            debug_assert_eq!(self.scope_arena.len(), checkpoint.scope_arena_len);
            debug_assert!(self.chain_unchanged_since(&checkpoint));
            debug_assert_eq!(self.active_chain.len(), checkpoint.chain_len);
            // `-0199`: the `scopes` side compares against `chain_len` too —
            // the checkpoint's dedicated scope word was a provable duplicate.
            // This assert is the mechanical lockstep tripwire.
            debug_assert_eq!(self.scopes.len(), checkpoint.chain_len);
            self.counters.rollbacks += 1;
            self.counters.rollbacks_unchanged += 1;
            if matches!(label, RollbackLabel::C3bBranchCleanup { .. }) {
                self.counters.rollbacks_tournament += 1;
                self.counters.rollbacks_tournament_unchanged += 1;
            }
            if checkpoint.chain_len > 1 {
                self.counters.rollbacks_nonempty_chain += 1;
            }
            return;
        }
        self.rollback_to_labeled_slow(checkpoint, label, true);
    }

    /// RGX-0078.5.j.4 (`-0201`) — the BARE-parse twin of
    /// [`Self::rollback_to_labeled`]: identical rollback semantics and
    /// telemetry EXCEPT the diagnostic-only `rollbacks_nonempty_chain`
    /// classification, which the documented OBSERVED-PARSE boundary (see
    /// [`SemanticStoreCounters::rollbacks_nonempty_chain`]) licenses a bare
    /// parse — one with no diagnostic consumer active — to skip. Generated
    /// parsers call this ONLY from bare fused-graph sites (`try_parse_bare`,
    /// the island C3-B tournament cleanups); every protocol/observed path
    /// keeps calling [`Self::rollback_to_labeled`]. Required memo-taint
    /// state (`predicate_evaluations`, `write_epoch`) and the rollback
    /// telemetry quartet are maintained identically on both variants.
    #[inline]
    pub fn rollback_to_labeled_bare(
        &mut self,
        checkpoint: SemanticRuntimeCheckpoint,
        label: RollbackLabel<'_>,
    ) {
        if self.write_epoch == checkpoint.write_epoch
            && self.deferred_obligations.len() == checkpoint.deferred_len
        {
            debug_assert_eq!(self.facts.len(), checkpoint.fact_len);
            debug_assert_eq!(self.scope_arena.len(), checkpoint.scope_arena_len);
            debug_assert!(self.chain_unchanged_since(&checkpoint));
            debug_assert_eq!(self.active_chain.len(), checkpoint.chain_len);
            debug_assert_eq!(self.scopes.len(), checkpoint.chain_len);
            self.counters.rollbacks += 1;
            self.counters.rollbacks_unchanged += 1;
            if matches!(label, RollbackLabel::C3bBranchCleanup { .. }) {
                self.counters.rollbacks_tournament += 1;
                self.counters.rollbacks_tournament_unchanged += 1;
            }
            return;
        }
        self.rollback_to_labeled_slow(checkpoint, label, false);
    }

    /// The outlined slow path of [`Self::rollback_to_labeled`] /
    /// [`Self::rollback_to_labeled_bare`] — something mutated since the
    /// checkpoint, so the discards/restores must run. `maintain_chain_diag`
    /// is `true` for every observed/protocol entry point and `false` only for
    /// the bare twin (RGX-0078.5.j.4 `-0201`: the diagnostic-only
    /// `rollbacks_nonempty_chain` classification is skipped on bare parses;
    /// everything else is identical).
    #[cold]
    #[inline(never)]
    fn rollback_to_labeled_slow(
        &mut self,
        checkpoint: SemanticRuntimeCheckpoint,
        label: RollbackLabel<'_>,
        maintain_chain_diag: bool,
    ) {
        let fact_len = checkpoint.fact_len.min(self.facts.len());
        let scope_arena_len = checkpoint.scope_arena_len.max(1).min(self.scope_arena.len());
        // `.3.3.4.b.5.1.1`: extend rollback to undo the per-kind index entries
        // for every fact at position `>= fact_len`. The master Vec is the
        // source of truth, so we iterate it in reverse to find the kinds /
        // names / scopes of the facts being discarded, then remove their
        // index entries one by one. Cost is O(facts emitted in the rolled-
        // back portion) — the performance contract's required bound for the
        // rollback primitive (`PGEN_SEMANTIC_STORE_PERFORMANCE_CONTRACT.md`
        // §3.7).
        // `.3.3.4.b.5.1.6`: count the rollback + the facts it discards.
        let facts_being_rolled_back = (self.facts.len() - fact_len) as u64;
        self.counters.rollbacks += 1;
        self.counters.facts_rolled_back += facts_being_rolled_back;
        // MEMO-STORE-SOUNDNESS.2 — a rollback is a store mutation ONLY when
        // it actually discards facts, truncates arena nodes, or restores a
        // different active chain; the ubiquitous zero-change speculation
        // rollback must NOT invalidate tainted memo entries (that would
        // re-collapse the memo on store-heavy grammars).
        let store_changed = facts_being_rolled_back > 0
            || self.scope_arena.len() > scope_arena_len
            || !self.chain_unchanged_since(&checkpoint);
        if store_changed {
            // ENGINE-UNIVERSAL-SERVICES.111 — the store is being put back to
            // EXACTLY the checkpoint's content (facts, arena, chain), so its
            // epoch is the checkpoint's epoch again: every store-tainted memo
            // entry stamped with that value — inserted before the branch, or
            // inside it before its first mutation — consulted this very
            // content and is answered again. Entries stamped inside the
            // branch AFTER a mutation carry values the allocator will never
            // hand out again, so they stay unanswerable. (Through 2026-09-24
            // this line was `write_epoch += 1`, which evicted them all.)
            self.write_epoch = checkpoint.write_epoch;
        }
        // RGX-0078.5.i.5 (P3c scout) — classify this rollback for the
        // checkpoint/delta-protocol exposure census. `store_changed` is the
        // write-epoch guard already computed above; the deferred-obligation
        // length check is the one condition the epoch cannot see (enqueue
        // deliberately does not bump it). The label match is structural —
        // nothing is materialized. Counters only; no behavioral effect.
        let rollback_unchanged = !store_changed
            && checkpoint.deferred_len == self.deferred_obligations.len();
        if rollback_unchanged {
            self.counters.rollbacks_unchanged += 1;
        }
        if matches!(label, RollbackLabel::C3bBranchCleanup { .. }) {
            self.counters.rollbacks_tournament += 1;
            if rollback_unchanged {
                self.counters.rollbacks_tournament_unchanged += 1;
            }
        }
        if maintain_chain_diag && checkpoint.chain_len > 1 {
            self.counters.rollbacks_nonempty_chain += 1;
        }
        // SV-EXH-PROOF.3.3.4.b.6.2.28 cont. — self-explaining rollback trace.
        // Pair with emit_fact + has_fact traces to spot C3-B style bugs
        // where a fact emitted on the eventual-winning parse path gets
        // wiped by a peer speculation's rollback.
        if (facts_being_rolled_back > 0 || self.scope_arena.len() > scope_arena_len)
            && crate::ast_pipeline::trace_enabled(crate::ast_pipeline::TraceLevel::High)
        {
            // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — include the caller label AND
            // the full nested rule_context_path in the trace so the rollback
            // event identifies WHO triggered it (full call chain).
            // The label adds local detail like "(try_parse Err)" or
            // "(C3-B branch 2/4 cleanup)"; `rule_context_path` gives the
            // outer call chain. RGX-0078.5.i.2 (P0): both strings are built
            // ONLY here, inside the trace-enabled branch — `materialize` is
            // where a deferred label's `format!` finally runs.
            let local_label = label.materialize();
            let chain = self.rule_context_path();
            crate::pgen_trace_high!(
                "♻️ rollback_to(checkpoint fact_len={}, scope_arena_len={}, caller={}, chain={}) — discarding {} fact(s) + {} scope-arena node(s)",
                fact_len,
                scope_arena_len,
                local_label,
                chain,
                facts_being_rolled_back,
                self.scope_arena.len() - scope_arena_len,
            );
            if crate::ast_pipeline::trace_enabled(crate::ast_pipeline::TraceLevel::Debug) {
                for position in (fact_len..self.facts.len()).rev() {
                    let record = &self.facts[position];
                    crate::pgen_trace_debug!(
                        "   ↪ discarding fact[{}] kind={} name={:?} scope_depth={}",
                        position,
                        record.kind,
                        record.name,
                        record.scope_depth,
                    );
                }
            }
        }
        for position in (fact_len..self.facts.len()).rev() {
            let record = &self.facts[position];
            self.fact_index.remove(
                &record.kind,
                record.scope_depth,
                &record.name,
                position,
            );
        }
        self.facts.truncate(fact_len);
        // FINAL-PHASE-PREDICATE.2: discard obligations enqueued after the
        // checkpoint — a speculative branch that registered a `phase: final`
        // obligation and then failed must not leave it on the worklist (mirrors
        // the fact truncation above). Obligations do not taint the memo, so
        // this does not touch `write_epoch`.
        let deferred_len = checkpoint.deferred_len.min(self.deferred_obligations.len());
        self.deferred_obligations.truncate(deferred_len);
        // RGX-0078.3 (SPEED): the scope-state restoration below (arena truncate +
        // active-chain clone + closed-flag reset + legacy `scopes` rebuild) is a NO-OP
        // whenever the rolled-back speculation had zero net effect on scope state. That is
        // provable: `self.scopes` is maintained in lockstep with `self.active_chain`
        // (`open_scope` pushes BOTH; `close_scope` pops BOTH), so when the arena did not
        // grow AND the active chain already equals the checkpoint snapshot, `self.scopes`
        // (and the arena, and every `closed` flag on a surviving node) is already exactly
        // the checkpoint state. Any real scope mutation surfaces in one of the two guard
        // terms: an `open_scope` grows the arena; a net `close_scope` (or an open-then-close
        // that changed ids) makes `active_chain != snapshot`. Gating removes the
        // UNCONDITIONAL `active_chain` clone + `scopes` `.collect()` rebuild from every
        // failed speculation's backtrack — profiled (session #90) as ~24% of regex parse
        // self-time (`rollback_to_named`). Parser-AGNOSTIC (every generated parser + the
        // interpreter share this method) and correctness-neutral (a no-op skip).
        let scope_state_changed = self.scope_arena.len() > scope_arena_len
            || !self.chain_unchanged_since(&checkpoint);
        if scope_state_changed {
            // `.3.3.4.b.5.1.3`: truncate the arena to checkpoint length —
            // nodes opened during the rolled-back tx are discarded.
            self.scope_arena.truncate(scope_arena_len);
            // Restore the active chain to its checkpoint state exactly.
            // `RGX-0078.5.j.4` (K4a): unwind the trail — pop every mutation
            // recorded after the checkpoint, applying its inverse in place
            // (`Pushed`⇒pop, `Popped`⇒push it back, `Replaced`⇒move the old
            // chain back). The unwind consumes the popped entries, so the
            // trail ends exactly at the checkpoint's length. Every restored
            // id references a node that survives the arena truncation
            // (invariant: chain members at checkpoint time had id <
            // scope_arena_len). The closed-flag resets stay owned by the
            // re-open loop below.
            while self.chain_trail.len() > checkpoint.chain_trail_len {
                match self
                    .chain_trail
                    .pop()
                    .expect("trail length checked by the loop condition")
                {
                    ChainTrailOp::Pushed => {
                        self.active_chain.pop();
                    }
                    ChainTrailOp::Popped(id) => self.active_chain.push(id),
                    ChainTrailOp::Replaced(old) => self.active_chain = old,
                }
            }
            debug_assert_eq!(self.active_chain.len(), checkpoint.chain_len);
            // Re-open every node in the restored active chain — the rolled-back
            // tx may have called `close_scope` on any subset of them. Reset
            // their `closed` flag to mirror the checkpoint state.
            for &id in &self.active_chain {
                if let Some(node) = self.scope_arena.get_mut(id.index()) {
                    node.closed = false;
                }
            }
            // Rebuild the legacy `scopes` Vec in lockstep with the restored
            // active_chain (one frame per active node, in chain order).
            self.scopes = self
                .active_chain
                .iter()
                .map(|&id| {
                    let node = &self.scope_arena[id.index()];
                    SemanticScopeFrame {
                        kind: node.kind.clone(),
                        name: node.name.clone(),
                    }
                })
                .collect();
        }
        // `-0199`: `chain_len` is the one scope-depth word (lockstep tripwire).
        debug_assert_eq!(self.scopes.len(), checkpoint.chain_len);
    }

    pub fn commit(&self, checkpoint: SemanticRuntimeCheckpoint) -> bool {
        checkpoint.chain_len <= self.scopes.len()
            && checkpoint.fact_len <= self.facts.len()
            && checkpoint.scope_arena_len <= self.scope_arena.len()
    }

    /// FINAL-PHASE-PREDICATE.2: register a `phase: final` obligation.
    ///
    /// Called from the post-body effect path (generator + interpreter) with the
    /// predicate's args ALREADY resolved to concrete literals against the
    /// carrying rule's captured content, plus the rule's start byte offset. The
    /// obligation is inert until [`Self::discharge_deferred_obligations`] drains
    /// it at top-level parse success. Transactional: it is appended past the
    /// current checkpoint's `deferred_len`, so a later rollback discards it (and
    /// the tournament delta path captures/replays it). Does NOT bump
    /// `write_epoch` — no predicate reads the worklist during the pass, so an
    /// enqueue can never taint a memoized store-consulting body.
    ///
    /// `ENGINE-UNIVERSAL-SERVICES.135`: one question does read the store here, `fact_number_from_here_at_least`, and
    /// that read is counted as a predicate evaluation (`question_from_here_as_absolute`), so every enclosing memo
    /// entry is stamped with the epoch it was made in.
    pub fn enqueue_deferred_obligation(
        &mut self,
        spec: SemanticPredicateSpec,
        source_position: usize,
    ) {
        let spec = self.question_from_here_as_absolute(&spec).unwrap_or(spec);
        crate::pgen_trace_high!(
            "⏳ enqueue phase:final obligation — predicate '{}' at position {} caller={}",
            spec.name,
            source_position,
            self.rule_context_path_shown(),
        );
        self.deferred_obligations
            .push(DeferredObligation { spec, source_position });
    }

    /// `ENGINE-UNIVERSAL-SERVICES.139`: keeps a `phase: choose` question beside the `final` ones, and returns the key
    /// that its undecided node carries: the question as it was resolved, so that two nodes with one key have one answer.
    pub fn enqueue_late_choice(&mut self, spec: SemanticPredicateSpec, source_position: usize) -> String {
        let spec = self.question_from_here_as_absolute(&spec).unwrap_or(spec);
        let key = late_choice_key(&spec);
        self.deferred_obligations.push(DeferredObligation { spec, source_position });
        key
    }

    /// `ENGINE-UNIVERSAL-SERVICES.139`: the answer to every `phase: choose` question the parse has left. A question that
    /// cannot be answered does not hold.
    pub fn late_answers(&self) -> LateAnswers {
        self.deferred_obligations
            .iter()
            .filter(|obligation| obligation.spec.phase == SemanticPredicatePhase::Choose)
            .map(|obligation| {
                let holds = self.evaluate_predicate(&obligation.spec) == Some(true);
                crate::pgen_trace_high!("🔀 phase:choose at {} — {:?} → {holds}", obligation.source_position, obligation.spec.args);
                (late_choice_key(&obligation.spec), holds)
            })
            .collect()
    }

    /// FINAL-PHASE-PREDICATE.2: number of `phase: final` obligations currently
    /// enqueued. Exposed for the parse-harness gates + isolation proofs.
    pub fn deferred_obligation_count(&self) -> usize {
        self.deferred_obligations.len()
    }

    /// FINAL-PHASE-PREDICATE.2: discharge every enqueued `phase: final`
    /// obligation against the now-COMPLETE store.
    ///
    /// Called ONCE, at top-level `parse_full` success (generator) / top-level
    /// completion (interpreter), after full-input consumption is confirmed.
    /// Obligations are evaluated in ascending `source_position` order (stable in
    /// enqueue order for ties). Returns the `(position, message)` of the FIRST
    /// obligation that evaluates to `Some(false)` — validator
    /// first-error-by-position semantics — or `Ok(())` if all hold. An
    /// obligation that evaluates to `None` (inapplicable / unresolvable args) is
    /// non-blocking: only a definite `Some(false)` fails the parse, per the
    /// frozen design (a `final` predicate is an ASSERTION, not a filter — an
    /// unevaluable assertion is not a violation).
    pub fn discharge_deferred_obligations(&self) -> Result<(), (usize, String)> {
        self.discharge_deferred_obligations_on(&[], || PgenValue::Null)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.154`: [`Self::discharge_deferred_obligations`] for a grammar that declares tree
    /// measures. `tree_measure_holds` is asked of the finished tree, which `tree` gives; it is called for a text that
    /// left such a question and for no other.
    pub fn discharge_deferred_obligations_on<'t>(
        &self,
        measures: &[TreeMeasure],
        tree: impl FnOnce() -> PgenValue<'t>,
    ) -> Result<(), (usize, String)> {
        if self.deferred_obligations.is_empty() {
            return Ok(());
        }
        // A whole-input parse carries few obligations, so the clone + stable
        // sort is negligible; sorting by position (not enqueue order) gives the
        // grammar author a first-error-by-position report regardless of the
        // order the parse happened to enqueue them.
        // `ENGINE-UNIVERSAL-SERVICES.139`: a `choose` question has chosen a node already, and refuses nothing.
        let mut ordered: Vec<&DeferredObligation> = self
            .deferred_obligations
            .iter()
            .filter(|obligation| obligation.spec.phase != SemanticPredicatePhase::Choose)
            .collect();
        ordered.sort_by_key(|obligation| obligation.source_position);
        let broken = self.broken_tree_measure(&ordered, measures, tree);
        for (index, obligation) in ordered.into_iter().enumerate() {
            if let Some((_, message)) = broken.as_ref().filter(|(place, _)| *place == index) {
                return Err((obligation.source_position, message.clone()));
            }
            if self.evaluate_predicate(&obligation.spec) == Some(false) {
                let message = format!(
                    "whole-input predicate '{}' not satisfied at parse completion \
                     (phase:final obligation unresolved: args {:?})",
                    obligation.spec.name, obligation.spec.args,
                );
                crate::pgen_trace_high!(
                    "🚫 phase:final obligation FAILED at position {} — {}",
                    obligation.source_position,
                    message,
                );
                return Err((obligation.source_position, message));
            }
        }
        Ok(())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.154`: the first question about a tree measure that the tree answers with no: its place
    /// among the obligations, and what to say. The n-th node that the measure bounds is the one that the n-th question
    /// about it was asked for; where the two numbers differ, the first question speaks for all.
    fn broken_tree_measure<'t>(
        &self,
        ordered: &[&DeferredObligation],
        measures: &[TreeMeasure],
        tree: impl FnOnce() -> PgenValue<'t>,
    ) -> Option<(usize, String)> {
        let asks_about = |obligation: &DeferredObligation, name: Option<&str>| {
            obligation.spec.name.trim().eq_ignore_ascii_case(TREE_MEASURE_HOLDS)
                && name.is_none_or(|name| obligation.spec.args.first().and_then(scalar_text) == Some(name))
        };
        if !ordered.iter().any(|obligation| asks_about(obligation, None)) {
            return None;
        }
        let root = tree();
        measures
            .iter()
            .filter_map(|measure| {
                let places: Vec<usize> =
                    (0..ordered.len()).filter(|&place| asks_about(ordered[place], Some(&measure.name))).collect();
                let first = *places.first()?;
                let is = |fact: &SemanticFactRecord, kind: &Option<String>| {
                    kind.as_ref().is_some_and(|kind| fact.kind.eq_ignore_ascii_case(kind))
                };
                let numbered: Vec<bool> = self
                    .facts
                    .iter()
                    .filter_map(|fact| {
                        let has_a_number = is(fact, &measure.number_kind);
                        (has_a_number || is(fact, &measure.unnumbered_kind)).then_some(has_a_number)
                    })
                    .collect();
                let verdict = measure.read(&root, &numbered);
                crate::pgen_trace_high!("📏 tree measure '{}' → {:?}", measure.name, verdict);
                match verdict {
                    TreeMeasureVerdict::Holds => None,
                    TreeMeasureVerdict::Broken { bounded, finding } => Some((
                        places.get(bounded).copied().unwrap_or(first),
                        format!("the measure '{}' does not hold here: {}", measure.name, finding.text()),
                    )),
                    // The table and the rules of the grammar disagree. The text is not at fault, so it is not refused;
                    // a debug build, which every suite of the grammar runs, stops on it.
                    TreeMeasureVerdict::DoesNotFit(misfit) => {
                        debug_assert!(false, "@{TREE_MEASURE_DIRECTIVE_NAME} '{}' does not fit the tree: {misfit}", measure.name);
                        None
                    }
                }
            })
            .min_by_key(|(place, _)| *place)
    }

    /// `SV-EXH-PROOF.3.3.4.b.6.2.34` (Architecture B — REVERTED, no-op stub).
    /// Slice-68 attempted "rule-commit fact promotion": on successful rule
    /// completion, promote every fact emitted in the rule body to a
    /// `committed` state that would survive enclosing-speculation rollback.
    /// The decisive-baseline corpus sweep (2026-05-25) proved the universal
    /// promotion design caused an 8-case corpus regression (10/4/2 →
    /// 0/4/12, all 4 friscv + all 4 scr1 + both veer bootstrap cases
    /// regressed from PASS to TIMEOUT) — preserving facts across rollback
    /// and the extra Vec drain/filter/push per rollback combined into
    /// pathological backtracking. Kept as a no-op so existing generated
    /// parsers still compile; the next-iteration design (Architecture B′,
    /// targeted preservation rather than universal) is the open follow-up.
    /// See [[feedback_predicate_parse_order_sota]].
    pub fn promote_facts_since(&mut self, _entry_fact_len: usize) {
        // intentional no-op
    }

    /// A rule that a `phase: pre` predicate refused at `position`. Only a nesting limit is kept, the one furthest into the
    /// text, so that a refused parse can name it: the reading goes back to the outermost group, and the error it leaves
    /// says no more than that the text was not read whole.
    #[inline]
    pub fn note_refused_pre_predicate(&mut self, directive: &SemanticRuntimeDirective, position: usize) {
        if self.depth_limit_answered_no.replace(false) {
            self.note_nesting_limit(directive, position);
        }
    }

    #[cold]
    fn note_nesting_limit(&mut self, directive: &SemanticRuntimeDirective, position: usize) {
        let SemanticRuntimeDirective::Predicate(spec) = directive else { return };
        if spec.name != "scope_kind_depth_below" || self.nesting_limit_met.as_ref().is_some_and(|met| met.position >= position) {
            return;
        }
        let text = |at: usize| spec.args.get(at).and_then(scalar_text).unwrap_or_default().trim().to_string();
        self.nesting_limit_met = Some(NestingLimitMet { position, scope_kind: text(0), bound: text(1) });
    }

    /// The nesting limit that refused a rule furthest into the text, if one did.
    pub fn nesting_limit_met(&self) -> Option<&NestingLimitMet> {
        self.nesting_limit_met.as_ref()
    }

    pub fn open_scope(&mut self, spec: SemanticScopeSpec) {
        self.fresh_write_epoch(); // MEMO-STORE-SOUNDNESS.2 — store mutation (.111: a fresh content id)
        // `.3.3.4.b.5.1.3`: allocate a new arena node, parent = current
        // active leaf. Maintain the legacy `scopes` Vec in lockstep so
        // existing predicates that consult `scopes` keep working.
        let parent = Some(self.current_scope_id());
        let depth_when_opened = self.active_chain.len();
        let new_id = ScopeId(self.scope_arena.len() as u32);
        // SV-EXH-PROOF.3.3.4.b.6.2.28 — self-explaining scope-event trace.
        crate::pgen_trace_high!(
            "🔓 @open_scope kind={:?} name={:?} new_id={:?} parent={:?} new_depth={}",
            spec.kind,
            spec.name,
            new_id,
            parent,
            depth_when_opened + 1,
        );
        let node = ScopeNode {
            id: new_id,
            parent,
            kind: spec.kind.clone(),
            name: spec.name.clone(),
            closed: false,
            depth_when_opened,
        };
        self.scope_arena.push(node);
        self.active_chain.push(new_id);
        // RGX-0078.5.j.4 (K4a): trail the push so a rollback can unwind it.
        self.chain_trail.push(ChainTrailOp::Pushed);
        self.scopes.push(SemanticScopeFrame {
            kind: spec.kind,
            name: spec.name,
        });
        self.counters.scopes_opened += 1;
    }

    pub fn close_scope(&mut self, spec: &SemanticCloseScopeSpec) -> bool {
        if self.scopes.len() <= 1 {
            // SV-EXH-PROOF.3.3.4.b.6.2.28 — close attempt on root scope.
            crate::pgen_trace_high!(
                "🔒 @close_scope REJECTED — would underflow root scope (current depth=0)"
            );
            self.note_store_dependence();
            return false;
        }
        if spec.matches(
            self.scopes
                .last()
                .expect("semantic runtime state always maintains at least the global scope"),
        ) {
            // `.3.3.4.b.5.1.3`: pop the active chain AND mark the arena
            // node closed (it stays in the arena, queryable via
            // `scope_arena()` / `scope_children()`).
            let popped_id = self.active_chain.pop();
            // RGX-0078.5.j.4 (K4a): trail the pop (with its id) so a rollback
            // can push it back; the restore's re-open loop resets its
            // `closed` flag.
            if let Some(id) = popped_id {
                self.chain_trail.push(ChainTrailOp::Popped(id));
            }
            let popped_frame = self.scopes.pop();
            // SV-EXH-PROOF.3.3.4.b.6.2.28 — successful scope close.
            crate::pgen_trace_high!(
                "🔒 @close_scope OK id={:?} frame={:?} new_depth={}",
                popped_id,
                popped_frame.as_ref().map(|f| (&f.kind, &f.name)),
                self.scopes.len() - 1,
            );
            if let Some(popped_id) = popped_id {
                if let Some(node) = self.scope_arena.get_mut(popped_id.index()) {
                    node.closed = true;
                }
            }
            self.counters.scopes_closed += 1;
            self.fresh_write_epoch(); // MEMO-STORE-SOUNDNESS.2 — store mutation (.111: a fresh content id)
            true
        } else {
            // SV-EXH-PROOF.3.3.4.b.6.2.28 — close mismatch.
            crate::pgen_trace_high!(
                "🔒 @close_scope MISMATCH spec={:?} current_frame={:?}",
                spec,
                self.scopes.last().map(|f| (&f.kind, &f.name)),
            );
            self.note_store_dependence();
            false
        }
    }

    pub fn emit_fact(&mut self, fact: SemanticFactSpec) {
        self.fresh_write_epoch(); // MEMO-STORE-SOUNDNESS.2 — store mutation (.111: a fresh content id)
        let scope_depth = self.scopes.len() - 1;
        let scope_id = self.current_scope_id();
        let position = self.facts.len();
        // `.3.3.4.b.5.1.1`: mirror the insertion into the secondary index.
        self.fact_index.insert(&fact.kind, scope_depth, &fact.name, position);
        // SV-EXH-PROOF.3.3.4.b.6.2.28 — self-explaining fact-emission trace.
        // Logged at HIGH (the verdict-level summary) so users can SEE which
        // facts entered the store. DBG additionally shows full attributes.
        // Per user 2026-05-24: "Any semantic annotations that can impact
        // the outcome of the parsing shall explain themselves clearly
        // about the reason they pass or fail." emit_fact is the producer
        // side — without seeing emissions, predicate-fails can't be
        // distinguished from "fact was never emitted" vs "fact emitted
        // but predicate query missed it."
        // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — every emit_fact event identifies
        // the FULL rule call chain that triggered it (e.g.
        // `class_declaration > class_item > function_declaration > ...`).
        // Closes the once-anonymous WHO gap per
        // [[feedback_why_and_where_before_solution]].
        crate::pgen_trace_high!(
            "📥 @emit_fact kind={} name={:?} scope_depth={} scope_id={:?} attrs={} caller={}",
            fact.kind,
            fact.name,
            scope_depth,
            scope_id,
            fact.attributes.len(),
            self.rule_context_path_shown(),
        );
        if !fact.attributes.is_empty() {
            crate::pgen_trace_debug!(
                "   ↪ attrs (full): {:?}",
                fact.attributes,
            );
        }
        self.facts.push(SemanticFactRecord {
            kind: fact.kind,
            name: fact.name,
            scope_depth,
            scope_id,
            attributes: fact.attributes,
        });
        self.counters.facts_emitted += 1;
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: append an already-formed `SemanticFactRecord`
    /// to the state.
    ///
    /// Used by the library-import path: artifacts contain `SemanticFactRecord`s
    /// that have ALREADY been resolved by the original exporting parser run, so
    /// there is no `SemanticFactSpec` shape to evaluate here — we just merge
    /// them in. `scope_depth` AND `scope_id` are both rebased to the current
    /// scope (the original exporter's depth/id have no meaning in the
    /// importer's scope tree); MVP-0 imports merge at the current active
    /// scope.
    pub fn push_fact_record(&mut self, mut record: SemanticFactRecord) {
        self.fresh_write_epoch(); // MEMO-STORE-SOUNDNESS.2 — store mutation (.111: a fresh content id)
        record.scope_depth = self.scopes.len() - 1;
        record.scope_id = self.current_scope_id();
        let position = self.facts.len();
        // `.3.3.4.b.5.1.1`: mirror the import into the secondary index.
        self.fact_index.insert(&record.kind, record.scope_depth, &record.name, position);
        self.facts.push(record);
        self.counters.facts_imported += 1;
    }

    pub fn apply_directive(&mut self, directive: &SemanticRuntimeDirective) -> bool {
        match directive {
            SemanticRuntimeDirective::OpenScope(spec) => {
                self.open_scope(spec.clone());
                true
            }
            SemanticRuntimeDirective::CloseScope(spec) => self.close_scope(spec),
            SemanticRuntimeDirective::EmitFact(spec) => {
                self.emit_fact(spec.clone());
                true
            }
            SemanticRuntimeDirective::Predicate(_) => true,
            // `SV-EXH-PROOF.3.3.4.a` MVP-0: library import/export need parser
            // context (the configured lib-in / lib-out dir, the current rule's
            // emitted-fact delta, and library I/O). They are wired into the
            // generator-emitted `with_semantic_runtime_rule_transaction` and
            // are no-ops at the state level (mirroring how `Predicate` is a
            // no-op here — the generator evaluates it with content access).
            SemanticRuntimeDirective::ExportToLibrary(_)
            | SemanticRuntimeDirective::ImportFromLibrary(_) => true,
            // `SV-EXH-PROOF.3.3.4.b.5.1.2`: declarations are compile-time
            // only; at runtime they are no-ops (mirroring `Predicate`
            // and the library directives — actual handling lives in the
            // generator-emitted wrapper).
            SemanticRuntimeDirective::DeclareFactKind(_)
            | SemanticRuntimeDirective::DefinePredicate(_) => true,
        }
    }

    pub fn apply_directives<'b, I>(&mut self, directives: I) -> usize
    where
        I: IntoIterator<Item = &'b SemanticRuntimeDirective>,
    {
        let mut applied = 0;
        for directive in directives {
            if self.apply_directive(directive) {
                applied += 1;
            }
        }
        applied
    }

    pub fn apply_compiled_rule(
        &mut self,
        compiled: &CompiledSemanticRuntimeAnnotations,
        rule_name: &str,
    ) -> usize {
        self.apply_directives(compiled.effect_directives_for_rule(rule_name))
    }

    pub fn evaluate_predicate(&self, predicate: &SemanticPredicateSpec) -> Option<bool> {
        // MEMO-STORE-SOUNDNESS.2 — the memo taint signal. EVERY store-consulting
        // predicate evaluation funnels through here (pre gates via
        // `evaluate_directive_predicate`, post/branch gates via
        // `evaluate_content_aware_predicate`'s delegation, composed
        // `@predicate_def`s via the default arm below), so this single bump is a
        // COMPLETE "the caller consulted the store" record. Composed-def bodies
        // re-enter through `eval_primitive_call_as_bool`; the extra bumps are
        // harmless (taint is a ≥1 threshold).
        self.note_predicate_evaluation();
        // `ENGINE-UNIVERSAL-SERVICES.136`: a name written lower-case, as a grammar writes one, is matched as it is.
        let normalized_name = ascii_lowercase_cow(predicate.name.trim());
        match &*normalized_name {
            // `ENGINE-UNIVERSAL-SERVICES.154`: answered by `discharge_deferred_obligations`, which has the tree.
            TREE_MEASURE_HOLDS => None,
            "current_scope_is" => {
                let expected_kind = predicate.args.first().and_then(SemanticScopeKind::parse)?;
                let current_scope = self.current_scope();
                if current_scope.kind != expected_kind {
                    return Some(false);
                }
                let Some(expected_name_arg) = predicate.args.get(1) else {
                    return Some(true);
                };
                let expected_name = SemanticRuntimeValue::from_semantic_value(expected_name_arg)?;
                // FACT-NAME-MATCHING.2: textual comparison (a quoted String
                // arg matches an Identifier-coerced scope name), consistent
                // with fact-NAME matching and `find_scope_by_name`.
                Some(
                    current_scope
                        .name
                        .as_ref()
                        .is_some_and(|name| semantic_runtime_values_match(name, &expected_name)),
                )
            }
            // `SCOPE-CONTEXT-PREDICATE.1`: the whole-active-chain generalization
            // of `current_scope_is`. TRUE iff ANY currently-open scope — the
            // innermost frame or any enclosing ancestor up to root — has this
            // kind. Answers the lexical-containment question ("am I inside a
            // lookaround / a function / a loop, at ANY nesting depth?") that
            // `current_scope_is` (innermost-only) and the global+monotonic fact
            // predicates cannot. Auto-unwinds on `@close_scope` because it reads
            // the LIVE `active_chain`. Parser-agnostic: a grammar picks which
            // rule `@open_scope`s which kind and which rule gates on containment.
            "in_scope_kind" => {
                let expected_kind = predicate.args.first().and_then(SemanticScopeKind::parse)?;
                let result = self.active_scope_chain_has_kind(&expected_kind);
                // Self-explaining verdict (the "annotations explain themselves"
                // doctrine) — WHO is querying + the containment answer.
                crate::pgen_trace_high!(
                    "🔎 in_scope_kind(kind={}) → {} caller={}",
                    expected_kind.label(),
                    result,
                    self.rule_context_path_shown(),
                );
                Some(result)
            }
            // `SCOPE-CONTEXT-PREDICATE.1`: boolean complement of `in_scope_kind`
            // (the `has_fact`/`lacks_fact` pairing), so a grammar can express the
            // common "reject X inside Y" gate — a `pre` gate that PASSES only
            // when NOT inside a scope of this kind — without a `@predicate_def`
            // negation wrapper (e.g. reject `\K` inside a lookaround).
            "not_in_scope_kind" => {
                let expected_kind = predicate.args.first().and_then(SemanticScopeKind::parse)?;
                let result = !self.active_scope_chain_has_kind(&expected_kind);
                crate::pgen_trace_high!(
                    "🔎 not_in_scope_kind(kind={}) → {} caller={}",
                    expected_kind.label(),
                    result,
                    self.rule_context_path_shown(),
                );
                Some(result)
            }
            // `ENGINE-UNIVERSAL-SERVICES.133`: the COUNTING pair over the same live chain —
            // are at least / fewer than N scopes of this kind open? `in_scope_kind` is the
            // `>= 1` case. It is how a grammar states a NESTING BOUND: the opener of a
            // construct opens a scope of a kind and is gated `scope_kind_depth_below(kind, N)`
            // at `phase: pre`; the closer closes the scope. The count unwinds with the chain,
            // so constructs side by side do not add up, and it costs a walk of the open
            // scopes: no fact, no registry, no allocation. (A count of lexically visible facts
            // behind a composed predicate states the same bound, and costs every parse of the
            // grammar a copy of its predicate registry: measured on the regex grammar, and
            // not released.) Parser-agnostic: the grammar names the kind and the bound.
            // Paired like `in_scope_kind` / `not_in_scope_kind`, so neither direction needs a
            // `@predicate_def` negation wrapper. A malformed kind or bound is `None`, the
            // family's convention: undetermined, not a silent gate.
            "scope_kind_depth_at_least" => {
                let expected_kind = predicate.args.first().and_then(SemanticScopeKind::parse)?;
                let bound = scalar_text(predicate.args.get(1)?)?
                    .trim()
                    .parse::<usize>()
                    .ok()?;
                let open = self.active_scope_chain_count_of_kind(&expected_kind);
                let result = open >= bound;
                crate::pgen_trace_high!(
                    "🔎 scope_kind_depth_at_least(kind={}, bound={}) → {} (open={}) caller={}",
                    expected_kind.label(),
                    bound,
                    result,
                    open,
                    self.rule_context_path_shown(),
                );
                Some(result)
            }
            "scope_kind_depth_below" => {
                let expected_kind = predicate.args.first().and_then(SemanticScopeKind::parse)?;
                let bound = scalar_text(predicate.args.get(1)?)?
                    .trim()
                    .parse::<usize>()
                    .ok()?;
                let open = self.active_scope_chain_count_of_kind(&expected_kind);
                let result = open < bound;
                crate::pgen_trace_high!(
                    "🔎 scope_kind_depth_below(kind={}, bound={}) → {} (open={}) caller={}",
                    expected_kind.label(),
                    bound,
                    result,
                    open,
                    self.rule_context_path_shown(),
                );
                if !result {
                    self.depth_limit_answered_no.set(true);
                }
                Some(result)
            }
            // `.3.3.4.b.5.1.1`: index-backed O(1)-avg existence check.
            "has_fact" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let name_arg = predicate.args.get(1)?;
                let expected_name = FactNameRef::from_semantic_value(name_arg)?;
                Some(self.question_has_fact(expected_kind, expected_name, name_arg))
            }
            // `.3.3.4.b.5.1.1`: index-backed; complement of has_fact.
            "lacks_fact" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let expected_name = FactNameRef::from_semantic_value(predicate.args.get(1)?)?;
                Some(!self.any_fact_visible_with_name(expected_kind, expected_name))
            }
            // `.3.3.4.b.5.1.1`: index-backed at exact scope depth via
            // `any_with_name_at_scope`. `ENGINE-UNIVERSAL-SERVICES.89`: for a
            // `visibility: lexical` kind the question is asked of the innermost
            // OPEN scope by identity — a closed sibling at the same depth no
            // longer answers it.
            "has_fact_in_current_scope" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let expected_name = FactNameRef::from_semantic_value(predicate.args.get(1)?)?;
                if self.kind_is_lexical(expected_kind) {
                    let current_scope_id = self.current_scope_id();
                    return Some(
                        self.fact_index
                            .positions_for_name(expected_kind, expected_name)
                            .any(|position| self.facts[position].scope_id == current_scope_id),
                    );
                }
                let current_depth = self.scopes.len().saturating_sub(1);
                Some(self.fact_index.any_with_name_at_scope(
                    expected_kind,
                    current_depth,
                    expected_name,
                ))
            }
            // `.3.3.4.b.5.1.1`: index narrows to candidate positions; only
            // the matching facts' attribute lists need scanning. Worst-case
            // is bounded by the number of facts with this (kind, name) tuple
            // — which is normally O(1) for unique-name kinds.
            "has_fact_attribute" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let expected_name = FactNameRef::from_semantic_value(predicate.args.get(1)?)?;
                let expected_key = scalar_text(predicate.args.get(2)?)?;
                Some(
                    self.visible_positions_for_name(expected_kind, expected_name)
                        .any(|position| {
                            self.facts[position]
                                .attributes
                                .iter()
                                .any(|property| property.key.eq_ignore_ascii_case(expected_key))
                        }),
                )
            }
            // `.3.3.4.b.5.1.1`: index-backed candidate positions; per-candidate
            // attribute scan as above.
            "fact_attribute_equals" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let expected_name = FactNameRef::from_semantic_value(predicate.args.get(1)?)?;
                let expected_key = scalar_text(predicate.args.get(2)?)?;
                let expected_value = AskedValue::Value(predicate.args.get(3)?);
                Some(self.question_fact_attribute_equals(
                    expected_kind,
                    expected_name,
                    expected_key,
                    expected_value,
                ))
            }
            // `ENGINE-UNIVERSAL-SERVICES.108`: the LATEST fact of a kind — args
            // `[kind, attribute, value]` — true iff the most recently emitted,
            // still-standing fact of `kind` at any depth up to the current one
            // carries `attribute = value`; false with no such fact. The
            // data-dependent primitive a header-less ANSI port item needs: every
            // header re-emits the same kind, and only the NEAREST one governs.
            "latest_fact_attribute_equals" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let expected_key = scalar_text(predicate.args.get(1)?)?;
                let expected_value = AskedValue::Value(predicate.args.get(2)?);
                Some(self.question_latest_fact_attribute_equals(
                    expected_kind,
                    expected_key,
                    expected_value,
                ))
            }
            // `.3.3.4.b.5.1.1`: index-backed; complement of fact_attribute_equals.
            "lacks_fact_attribute_equals" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let name_arg = predicate.args.get(1)?;
                let expected_name = FactNameRef::from_semantic_value(name_arg)?;
                let expected_key = scalar_text(predicate.args.get(2)?)?;
                let expected_value = predicate.args.get(3)?;
                let any_match = self
                    .visible_positions_for_name(expected_kind, expected_name)
                    .any(|position| {
                        self.facts[position].attributes.iter().any(|property| {
                            property.key.eq_ignore_ascii_case(expected_key)
                                && semantic_values_match(&property.value, expected_value)
                        })
                    });
                let result = !any_match;
                // SV-EXH-PROOF.3.3.4.b.6.2.28 — self-explaining fact-query trace.
                // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — include rule_context_path WHO.
                crate::pgen_trace_high!(
                    "🔍 lacks_fact_attribute_equals(kind={}, name={:?}, key={}, value={:?}) → {} caller={}",
                    expected_kind,
                    name_arg,
                    expected_key,
                    expected_value,
                    result,
                    self.rule_context_path_shown(),
                );
                if !result && crate::ast_pipeline::trace_enabled(crate::ast_pipeline::TraceLevel::Debug) {
                    crate::pgen_trace_debug!(
                        "   ↪ NEGATIVE: at least one fact (kind={}, name={:?}) has attribute {}={:?}",
                        expected_kind,
                        name_arg,
                        expected_key,
                        expected_value,
                    );
                }
                Some(result)
            }
            "scope_depth_at_least" => {
                let minimum_depth = scalar_text(predicate.args.first()?)?
                    .parse::<usize>()
                    .ok()?;
                Some(self.scopes.len().saturating_sub(1) >= minimum_depth)
            }
            // Parser-agnostic, general context-steering primitive: is the
            // number of facts of `kind` emitted so far (in source order, as
            // the parser has progressed) at least the integer threshold?
            // A strict generalization of `has_fact` (which is the
            // `count(kind, name) >= 1` special case): `fact_count_at_least`
            // counts by `kind` only, so `name` is irrelevant. Usable by ANY
            // grammar for context-sensitive decisions — declaration-count
            // -before-use, nesting/recursion bounds, ordinal-sensitive
            // parsing, etc. No parser-specific concept lives here; a grammar
            // chooses which rule `@emit_fact`s which `kind` and which rule
            // `@predicate`-gates on the running count (e.g. the regex grammar
            // emits a capture-group fact and gates `\NN` backref-vs-octal
            // per PCRE2 — `PGEN-RGX-0084`).
            //
            // `.3.3.4.b.5.1.1`: now O(1) via the index's per-kind counter
            // (was O(N) linear scan).
            "fact_count_at_least" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                self.question_fact_count_at_least(expected_kind, scalar_text(predicate.args.get(1)?)?)
            }
            // `ENGINE-UNIVERSAL-SERVICES.135`: the NUMBER a thing has among its kind. Facts of a kind are numbered in
            // the order they are emitted, as `fact_count_at_least` counts them, except that a grammar may name a
            // REGION kind whose facts restart the numbering: `open`, `next` at each further alternative, `close`
            // (see `fact_number`). The question is "is the number in force here at least N?". With no region kind,
            // or with a text that holds no region, it is `fact_count_at_least` at that question's price.
            NAME_STANDS_AT_ANOTHER_NUMBER | NEXT_NUMBER_BEARS_ANOTHER_NAME => {
                let kind = scalar_text(predicate.args.first()?)?;
                let name = FactNameRef::from_semantic_value(predicate.args.get(1)?)?;
                let number_kind = scalar_text(predicate.args.get(2)?)?;
                let region_kind = match predicate.args.get(3) {
                    Some(argument) => Some(scalar_text(argument)?),
                    None => None,
                };
                let asked = if normalized_name == NAME_STANDS_AT_ANOTHER_NUMBER {
                    NumberedNameClash::NameAtAnotherNumber
                } else {
                    NumberedNameClash::NumberUnderAnotherName
                };
                Some(self.numbered_name_clash(kind, name, number_kind, region_kind) == Some(asked))
            }
            "fact_number_at_least" => {
                let expected_kind = scalar_text(predicate.args.first()?)?;
                let minimum = scalar_text(predicate.args.get(1)?)?.trim().parse::<usize>().ok()?;
                let region_kind = match predicate.args.get(2) {
                    Some(argument) => Some(scalar_text(argument)?),
                    None => None,
                };
                let number = self.fact_number(expected_kind, region_kind);
                let result = number >= minimum;
                crate::pgen_trace_high!(
                    "🔎 fact_number_at_least(kind={}, minimum={}, regions={:?}) → {} (number={}) caller={}",
                    expected_kind,
                    minimum,
                    region_kind,
                    result,
                    number,
                    self.rule_context_path_shown(),
                );
                Some(result)
            }
            // `SV-EXH-PROOF.3.3.4.b.5.1.4`: built-in `resolve_path(path, separator, attribute)` predicate. True iff
            // every name of the path resolves. Composed predicates (`.b.5.1.5` onwards) can call it and read the fact
            // it finds via `.attribute("key")`.
            "resolve_path" => {
                let [path, separator, leads_to] = predicate.args.as_slice() else {
                    return None;
                };
                let found = self.resolve_path(scalar_text(path)?, scalar_text(separator)?, scalar_text(leads_to)?);
                Some(found.is_resolved())
            }
            // RULE-SPAN-VALUE-CONSTRAINT.2: the general value-comparison builtin.
            // Compares two of a rule's RESOLVED captures as VALUES (`compare_values`:
            // numeric when BOTH sides parse as `i64` — for all six ops, so `05`==`5`
            // and `05`<`4` is false — deterministic lexical/textual fallback
            // otherwise). Exposed as a first-class `@predicate` builtin so a grammar
            // can gate a rule on a RULE-SPAN cross-capture constraint (e.g.
            // counted-quantifier `{min,max}` order) declaratively. Categorically
            // distinct from the ATOM-scoped value guards (`@range`/`@len`/`@enum`/
            // `@regex`), which constrain a SINGLE atom's matched text against a
            // constant.
            //
            // Shape: `@predicate value_compare args:[$lhs, <op>, $rhs]`, `<op>` one
            // of `lt`/`le`/`gt`/`ge`/`eq`/`ne`. The args are already resolved to
            // concrete values by `resolve_semantic_predicate_spec_against_content`
            // before this point (an unresolvable `$ref` hard-errors in that layer,
            // so the rule fails loudly). A malformed SHAPE here — wrong arity or an
            // unknown op word — yields `None` (INAPPLICABLE / non-blocking), the
            // same `?`-on-malformed convention every other builtin follows.
            "value_compare" => {
                if predicate.args.len() != 3 {
                    return None;
                }
                let lhs = scalar_text(predicate.args.first()?)?;
                let op = super::predicate_expr::CompareOp::from_word(scalar_text(
                    predicate.args.get(1)?,
                )?)?;
                let rhs = scalar_text(predicate.args.get(2)?)?;
                let result = compare_values(lhs, op, rhs);
                crate::pgen_trace_high!(
                    "⚖️ value_compare({:?} {} {:?}) → {} caller={}",
                    lhs,
                    op,
                    rhs,
                    result,
                    self.rule_context_path_shown(),
                );
                Some(result)
            }
            // RULE-SPAN-VALUE-CONSTRAINT.3: the CODE-POINT-coercion sibling of
            // `value_compare`. Decodes each operand as a single CHARACTER LITERAL
            // — a bare Unicode scalar or a standard C/Perl char escape (hex
            // `\xHH` / `\x{H..}`, octal `\o{O..}` / `\NNN`, control `\cX`, the
            // named escapes `\a \b \e \f \n \r \t`, or an escaped literal `\X`) —
            // to its Unicode code point, then compares the two code points
            // NUMERICALLY. This is what a grammar needs to own a code-point order
            // constraint declaratively (a regex class range `[z-a]` /
            // `[\x{100}-z]`, `REGEX-PCRE2-FIDELITY.4.5.c`): the endpoints reach
            // the predicate as raw spellings, and a plain textual/`i64`
            // `value_compare` mis-orders an escape spelling against a bare
            // character (textual `"\x{100}" < "\x{FF}"`, but the code points are
            // `256 > 255`). An operand that is not a single decodable character
            // literal → `None` (INAPPLICABLE / non-blocking), the same
            // `?`-on-malformed convention every builtin follows. Parser-agnostic
            // (it decodes character literals, not grammar constructs);
            // byte-identical codegen⟷interpreter by shared-runtime construction.
            "value_compare_codepoint" => {
                if predicate.args.len() != 3 {
                    return None;
                }
                let lhs = scalar_text(predicate.args.first()?)?;
                let op = super::predicate_expr::CompareOp::from_word(scalar_text(
                    predicate.args.get(1)?,
                )?)?;
                let rhs = scalar_text(predicate.args.get(2)?)?;
                let result = compare_codepoints(&self.character_spellings, lhs, op, rhs);
                crate::pgen_trace_high!(
                    "⚖️ value_compare_codepoint({:?} {} {:?}) → {:?} caller={}",
                    lhs,
                    op,
                    rhs,
                    result,
                    self.rule_context_path_shown(),
                );
                result
            }
            // `SV-EXH-PROOF.3.3.4.b.5.1.5.c`: not a built-in predicate name.
            // Dispatch to a composed `@predicate_def:` if one is registered
            // under this name. The predicate-def registry is keyed by the
            // name as declared (case-sensitive), so look up the trimmed
            // original name (not the lowercased `normalized_name`). The call
            // site's args are already resolved to concrete values by
            // `resolve_semantic_predicate_spec_against_content` before this
            // point; extract their text and bind positionally.
            _ => {
                let def = self.predicate_defs.get(predicate.name.trim())?;
                // `ENGINE-UNIVERSAL-SERVICES.136`: the arguments are bound as they stand in the question, a truth value
                // too (`.150`). An array or an object binds to nothing; the grammar's compilation refuses it.
                let call_args: SmallVec<[FactNameRef<'_>; 4]> =
                    predicate.args.iter().map(FactNameRef::from_semantic_value).collect::<Option<_>>()?;
                self.evaluate_composed_predicate_bound(def, &call_args)
            }
        }
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.5` composed-predicate evaluation.
    //
    // A `@predicate_def:` body is a `PredicateExpr` tree over the four
    // built-in primitives. `evaluate_composed_predicate` binds the call
    // site's args to the def's parameter names, then `eval_predicate_expr`
    // walks the tree.
    // -------------------------------------------------------------------------

    /// Evaluate a composed predicate `def` with `call_args` bound positionally
    /// to `def.args`. Returns `None` on arity mismatch or any sub-evaluation
    /// that cannot be resolved (treated as "indeterminate", same convention
    /// as `evaluate_predicate`).
    pub fn evaluate_composed_predicate(
        &self,
        def: &PredicateDef,
        call_args: &[String],
    ) -> Option<bool> {
        let call_args: SmallVec<[FactNameRef<'_>; 4]> =
            call_args.iter().map(|text| FactNameRef::Text(text)).collect();
        self.evaluate_composed_predicate_bound(def, &call_args)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.136`: the same evaluation on borrowed arguments. A composed question used to
    /// copy each argument, build a hash map of the bindings, then, for each primitive call of its body, a
    /// predicate spec with its own name and argument strings: about a dozen allocations for one `has_fact`.
    /// The arguments are bound by position here and the body's primitives are answered on the borrowed text.
    fn evaluate_composed_predicate_bound(&self, def: &PredicateDef, call_args: &[FactNameRef<'_>]) -> Option<bool> {
        if call_args.len() != def.args.len() {
            // Arity mismatch between the call site and the definition.
            return None;
        }
        self.eval_predicate_expr(
            &def.body,
            PredicateBindings {
                names: &def.args,
                values: call_args,
            },
        )
    }

    /// Evaluate a `PredicateExpr` boolean tree against this state, with
    /// `$arg` references resolved through `bindings`.
    fn eval_predicate_expr(
        &self,
        expr: &PredicateExpr,
        bindings: PredicateBindings<'_>,
    ) -> Option<bool> {
        match expr {
            PredicateExpr::Call(call) => self.eval_primitive_call_as_bool(call, bindings),
            PredicateExpr::Not(inner) => Some(!self.eval_predicate_expr(inner, bindings)?),
            PredicateExpr::And(a, b) => {
                let left = self.eval_predicate_expr(a, bindings)?;
                if !left {
                    return Some(false); // short-circuit
                }
                self.eval_predicate_expr(b, bindings)
            }
            PredicateExpr::Or(a, b) => {
                let left = self.eval_predicate_expr(a, bindings)?;
                if left {
                    return Some(true); // short-circuit
                }
                self.eval_predicate_expr(b, bindings)
            }
            PredicateExpr::Compare { lhs, op, rhs } => {
                use super::predicate_expr::CompareOp;
                let left = self.eval_predicate_value(lhs, bindings)?;
                let right = self.eval_predicate_value(rhs, bindings)?;
                match op {
                    CompareOp::Eq => Some(left.as_ref() == right.as_ref()),
                    CompareOp::Ne => Some(left.as_ref() != right.as_ref()),
                    _ => Some(compare_predicate_values(&left.into_text()?, *op, &right.into_text()?)),
                }
            }
            PredicateExpr::In { lhs, set } => {
                let left = self.eval_predicate_value(lhs, bindings)?;
                for member in set {
                    let member = self.eval_predicate_value(member, bindings)?;
                    if left.as_ref() == member.as_ref() {
                        return Some(true);
                    }
                }
                Some(false)
            }
            // a truth value and no value are no word
            PredicateExpr::InWords { lhs, words } => Some(
                self.eval_predicate_value(lhs, bindings)?
                    .into_text()
                    .is_some_and(|text| words.binary_search_by(|word| word.as_str().cmp(&text)).is_ok()),
            ),
        }
    }

    /// Evaluate a sub-expression that NAMES something, a fact kind, an attribute or a path: its text. A bare truth word is
    /// its spelling here, since a name is asked (`ENGINE-UNIVERSAL-SERVICES.150`).
    fn eval_predicate_text<'v>(
        &self,
        value: &'v PredicateValue,
        bindings: PredicateBindings<'v>,
    ) -> Option<Cow<'v, str>> {
        match value {
            PredicateValue::TruthLit { word, .. } => Some(Cow::Borrowed(word.as_str())),
            other => self.eval_predicate_value(other, bindings)?.into_text(),
        }
    }

    /// `resolve_path(path, separator, attribute)` inside a composed predicate.
    fn eval_resolve_path(&self, args: &[PredicateValue], bindings: PredicateBindings<'_>) -> Option<ResolveResult> {
        let [path, separator, leads_to] = args else {
            return None;
        };
        Some(self.resolve_path(
            &self.eval_predicate_text(path, bindings)?,
            &self.eval_predicate_text(separator, bindings)?,
            &self.eval_predicate_text(leads_to, bindings)?,
        ))
    }

    /// Evaluate a value-bearing sub-expression: a text borrowed from the binding or from the definition wherever it
    /// already exists, or what a bare truth word stands for.
    fn eval_predicate_value<'v>(
        &self,
        value: &'v PredicateValue,
        bindings: PredicateBindings<'v>,
    ) -> Option<ComposedValue<'v>> {
        match value {
            PredicateValue::ArgRef(name) => bindings.get(name).map(ComposedValue::bound),
            PredicateValue::StringLit(text) | PredicateValue::IdentLit(text) => {
                Some(ComposedValue::Text(Cow::Borrowed(text.as_str())))
            }
            PredicateValue::IntLit(number) => Some(ComposedValue::Text(Cow::Owned(number.to_string()))),
            PredicateValue::Loosely { value, ignored } => {
                let text = self.eval_predicate_text(value, bindings)?;
                Some(ComposedValue::Text(Cow::Owned(super::predicate_expr::loose_text(&text, ignored))))
            }
            PredicateValue::TruthLit { value: Some(truth), .. } => Some(ComposedValue::Boolean(*truth)),
            PredicateValue::TruthLit { value: None, .. } => Some(ComposedValue::Null),
            PredicateValue::AttributeOf { call, key } => {
                // Per V-QDEF-5 the call is always `resolve_path`.
                let resolved = self.eval_resolve_path(&call.args, bindings)?;
                Some(match FactNameRef::from_semantic_value(resolved.attribute(key)?)? {
                    FactNameRef::Text(text) => ComposedValue::Text(Cow::Owned(text.to_string())),
                    FactNameRef::Boolean(value) => ComposedValue::Boolean(value),
                    FactNameRef::Null => ComposedValue::Null,
                })
            }
        }
    }

    /// Evaluate a bare primitive call used as a boolean. The five composable primitives are answered in place,
    /// on the borrowed text of their arguments, by the functions the builtins themselves call: one
    /// implementation of each primitive, reached two ways. An argument a body supplies is an identifier, as it
    /// was when a spec was built for it, and a call is counted as an evaluation once its arguments resolve, as
    /// it was. Any other name takes the general road: a `SemanticPredicateSpec` handed to `evaluate_predicate`,
    /// so the answer never depends on a primitive having its short road here.
    fn eval_primitive_call_as_bool(
        &self,
        call: &PrimitiveCall,
        bindings: PredicateBindings<'_>,
    ) -> Option<bool> {
        match (call.name.as_str(), call.args.as_slice()) {
            ("has_fact", [kind, name]) => {
                let kind = self.eval_predicate_text(kind, bindings)?;
                let name = self.eval_predicate_value(name, bindings)?;
                self.note_predicate_evaluation();
                Some(self.question_has_fact(&kind, name.as_ref(), &AskedValue::Bound(name.as_ref())))
            }
            ("fact_attribute_equals", [kind, name, key, value]) => {
                let kind = self.eval_predicate_text(kind, bindings)?;
                let name = self.eval_predicate_value(name, bindings)?;
                let key = self.eval_predicate_text(key, bindings)?;
                let value = self.eval_predicate_value(value, bindings)?;
                self.note_predicate_evaluation();
                Some(self.question_fact_attribute_equals(
                    &kind,
                    name.as_ref(),
                    &key,
                    AskedValue::Bound(value.as_ref()),
                ))
            }
            ("latest_fact_attribute_equals", [kind, key, value]) => {
                let kind = self.eval_predicate_text(kind, bindings)?;
                let key = self.eval_predicate_text(key, bindings)?;
                let value = self.eval_predicate_value(value, bindings)?;
                self.note_predicate_evaluation();
                Some(self.question_latest_fact_attribute_equals(&kind, &key, AskedValue::Bound(value.as_ref())))
            }
            ("fact_count_at_least", [kind, minimum]) => {
                let kind = self.eval_predicate_text(kind, bindings)?;
                let minimum = self.eval_predicate_text(minimum, bindings)?;
                self.note_predicate_evaluation();
                self.question_fact_count_at_least(&kind, &minimum)
            }
            (NAME_STANDS_AT_ANOTHER_NUMBER | NEXT_NUMBER_BEARS_ANOTHER_NAME, [kind, name, number_kind, region_kind]) => {
                let kind = self.eval_predicate_text(kind, bindings)?;
                let name = self.eval_predicate_value(name, bindings)?;
                let number_kind = self.eval_predicate_text(number_kind, bindings)?;
                let region_kind = self.eval_predicate_text(region_kind, bindings)?;
                self.note_predicate_evaluation();
                let asked = if call.name == NAME_STANDS_AT_ANOTHER_NUMBER {
                    NumberedNameClash::NameAtAnotherNumber
                } else {
                    NumberedNameClash::NumberUnderAnotherName
                };
                Some(self.numbered_name_clash(&kind, name.as_ref(), &number_kind, Some(&region_kind)) == Some(asked))
            }
            ("resolve_path", args) => {
                let resolved = self.eval_resolve_path(args, bindings)?;
                self.note_predicate_evaluation();
                Some(resolved.is_resolved())
            }
            _ => {
                let mut spec_args = Vec::with_capacity(call.args.len());
                for arg in &call.args {
                    spec_args.push(match self.eval_predicate_value(arg, bindings)? {
                        ComposedValue::Text(text) => UnifiedSemanticValue::Identifier(text.into_owned()),
                        ComposedValue::Boolean(value) => UnifiedSemanticValue::Boolean(value),
                        ComposedValue::Null => UnifiedSemanticValue::Null,
                    });
                }
                let spec = SemanticPredicateSpec {
                    name: call.name.clone(),
                    args: spec_args,
                    phase: SemanticPredicatePhase::Pre,
                    view: SemanticPredicateContentView::Raw,
                };
                self.evaluate_predicate(&spec)
            }
        }
    }

    // -------------------------------------------------------------------------
    // `ENGINE-UNIVERSAL-SERVICES.136`: the composable primitives on borrowed arguments. Each is the one
    // implementation of its question: `evaluate_predicate`'s arm calls it with the arguments of a grammar's
    // `@predicate`, a composed predicate's body with the text it bound.
    // -------------------------------------------------------------------------

    /// MEMO-STORE-SOUNDNESS.2: one more evaluation that consulted the store (the memo taint signal).
    fn note_predicate_evaluation(&self) {
        self.counters
            .predicate_evaluations
            .set(self.counters.predicate_evaluations.get() + 1);
    }

    /// `has_fact(kind, name)`. `name_shown` is the argument as a trace line prints it.
    fn question_has_fact(
        &self,
        expected_kind: &str,
        expected_name: FactNameRef<'_>,
        name_shown: &dyn std::fmt::Debug,
    ) -> bool {
        // `ENGINE-UNIVERSAL-SERVICES.89`: store-wide unless the kind is
        // declared `visibility: lexical`, then open scopes only.
        let result = self.any_fact_visible_with_name(expected_kind, expected_name);
        // SV-EXH-PROOF.3.3.4.b.6.2.28 — self-explaining fact-query trace.
        // HIGH = the query + verdict; DBG = additionally lists the
        // facts found (or the count of all facts of that kind, when
        // the query was negative — to help diagnose "fact never
        // emitted" vs "fact emitted with wrong name").
        // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — include the rule context
        // chain so the trace identifies WHO is querying. Closes
        // the once-anonymous WHO gap per
        // [[feedback_why_and_where_before_solution]].
        crate::pgen_trace_high!(
            "🔍 has_fact(kind={}, name={:?}) → {} caller={}",
            expected_kind,
            name_shown,
            result,
            self.rule_context_path_shown(),
        );
        if !result && crate::ast_pipeline::trace_enabled(crate::ast_pipeline::TraceLevel::Debug) {
            let total_of_kind = self.fact_index.count_for_kind(expected_kind);
            crate::pgen_trace_debug!(
                "   ↪ NEGATIVE: {} facts of kind '{}' exist (none matched name {:?})",
                total_of_kind,
                expected_kind,
                name_shown,
            );
        }
        result
    }

    /// `fact_attribute_equals(kind, name, attribute, value)`.
    fn question_fact_attribute_equals(
        &self,
        expected_kind: &str,
        expected_name: FactNameRef<'_>,
        expected_key: &str,
        expected_value: AskedValue<'_>,
    ) -> bool {
        self.visible_positions_for_name(expected_kind, expected_name)
            .any(|position| {
                self.facts[position].attributes.iter().any(|property| {
                    property.key.eq_ignore_ascii_case(expected_key)
                        && expected_value.matches(&property.value)
                })
            })
    }

    /// `latest_fact_attribute_equals(kind, attribute, value)` (`ENGINE-UNIVERSAL-SERVICES.108`).
    fn question_latest_fact_attribute_equals(
        &self,
        expected_kind: &str,
        expected_key: &str,
        expected_value: AskedValue<'_>,
    ) -> bool {
        let current_depth = self.scopes.len().saturating_sub(1);
        // `ENGINE-UNIVERSAL-SERVICES.89`: a lexical kind's latest fact is
        // the latest one still visible — a header emitted in a scope that
        // has since closed no longer governs.
        let latest = if self.kind_is_lexical(expected_kind) {
            self.fact_index
                .positions_for_kind(expected_kind)
                .filter(|&position| self.fact_is_lexically_visible(position))
                .max()
        } else {
            self.fact_index.latest_position_for_kind(expected_kind, current_depth)
        };
        let result = latest.is_some_and(|position| {
            self.facts[position].attributes.iter().any(|property| {
                property.key.eq_ignore_ascii_case(expected_key)
                    && expected_value.matches(&property.value)
            })
        });
        crate::pgen_trace_high!(
            "🔍 latest_fact_attribute_equals(kind={}, key={}, value={:?}) → {} latest_position={:?} caller={}",
            expected_kind,
            expected_key,
            expected_value,
            result,
            latest,
            self.rule_context_path_shown(),
        );
        result
    }

    /// `fact_count_at_least(kind, minimum)`; `None` when the minimum is no number.
    fn question_fact_count_at_least(&self, expected_kind: &str, minimum: &str) -> Option<bool> {
        let minimum = minimum.trim().parse::<usize>().ok()?;
        Some(self.visible_fact_count(expected_kind) >= minimum)
    }

    /// How many facts of `kind` a question may count.
    fn visible_fact_count(&self, kind: &str) -> usize {
        // `ENGINE-UNIVERSAL-SERVICES.89`: a lexical kind counts only the
        // facts whose scope is still open; the O(1) per-kind counter is
        // the store-wide answer and stays the default.
        if self.kind_is_lexical(kind) {
            return self
                .fact_index
                .positions_for_kind(kind)
                .filter(|&position| self.fact_is_lexically_visible(position))
                .count();
        }
        self.fact_index.count_for_kind(kind)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: the number in force of `kind`: the number its latest fact has, which is what
    /// the next one goes on from. Facts of the kind are numbered in the order they were emitted. A fact of
    /// `region_kind` moves the number, by its name:
    ///
    /// - [`NUMBERING_REGION_OPEN`]: a region opens; its alternatives number alike, from the number in force now;
    /// - [`NUMBERING_REGION_NEXT`]: a further alternative begins; the number goes back to the one the region opened at;
    /// - [`NUMBERING_REGION_CLOSE`]: the region closes; the number goes on from the highest that an alternative reached.
    ///
    /// Regions nest. The number is DERIVED from the order of the facts and is stored nowhere, so it rolls back with
    /// them and is replayed with them. A region is closed by the end of a parse that succeeds, where the number in
    /// force is the highest of the text: a `phase: final` question needs no other definition. A `next` or a `close`
    /// with no region open moves nothing, and so does any other name; `compile_semantic_runtime_annotations` refuses a
    /// grammar that emits one. A text that holds no region pays the counter alone; the walk over the facts is paid
    /// by a text that holds one.
    pub fn fact_number(&self, kind: &str, region_kind: Option<&str>) -> usize {
        let Some(region_kind) = region_kind.filter(|region| self.fact_index.count_for_kind(region) > 0) else {
            return self.visible_fact_count(kind);
        };
        let mut in_force = 0usize;
        self.walk_numbers(kind, region_kind, |_, _, number| {
            in_force = number;
            true
        });
        in_force
    }

    /// The facts in the order they were emitted, each with the number of `kind` in force just after it (see
    /// [`Self::fact_number`], whose one definition this is). The walk ends when `visit` answers `false`.
    fn walk_numbers(
        &self,
        kind: &str,
        region_kind: &str,
        mut visit: impl FnMut(usize, &SemanticFactRecord, usize) -> bool,
    ) {
        let kind_is_lexical = self.kind_is_lexical(kind);
        let region_is_lexical = self.kind_is_lexical(region_kind);
        let mut number = 0usize;
        // One entry per open region: the number it opened at, and the highest an earlier alternative reached.
        let mut regions: Vec<(usize, usize)> = Vec::new();
        for (position, fact) in self.facts.iter().enumerate() {
            if fact.kind.eq_ignore_ascii_case(kind) {
                if !kind_is_lexical || self.fact_is_lexically_visible(position) {
                    number += 1;
                }
            } else if fact.kind.eq_ignore_ascii_case(region_kind)
                && (!region_is_lexical || self.fact_is_lexically_visible(position))
            {
                match fact.name.as_text() {
                    Some(NUMBERING_REGION_OPEN) => regions.push((number, number)),
                    Some(NUMBERING_REGION_NEXT) => {
                        if let Some((opened_at, highest)) = regions.last_mut() {
                            *highest = (*highest).max(number);
                            number = *opened_at;
                        }
                    }
                    Some(NUMBERING_REGION_CLOSE) => {
                        if let Some((_, highest)) = regions.pop() {
                            number = number.max(highest);
                        }
                    }
                    _ => {}
                }
            }
            if !visit(position, fact, number) {
                return;
            }
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`, part 5: how a name that is about to be given to the NEXT fact of `number_kind`
    /// clashes with the facts of `kind` already there, each of which stands at the number in force where it was emitted.
    /// The FIRST of them that shares the name or the number decides, as a list of declarations is read in order: one
    /// that shares both is no clash, one that shares the name alone stands at another number, one that shares the number
    /// alone bears another name. Outside a numbering region a number is never used twice, so the index by name answers.
    fn numbered_name_clash(
        &self,
        kind: &str,
        name: FactNameRef<'_>,
        number_kind: &str,
        region_kind: Option<&str>,
    ) -> Option<NumberedNameClash> {
        let Some(region_kind) = region_kind.filter(|region| self.fact_index.count_for_kind(region) > 0) else {
            return self
                .any_fact_visible_with_name(kind, name)
                .then_some(NumberedNameClash::NameAtAnotherNumber);
        };
        let next = self.fact_number(number_kind, Some(region_kind)) + 1;
        let mut clash = None;
        self.walk_numbers(number_kind, region_kind, |position, fact, number| {
            if !fact.kind.eq_ignore_ascii_case(kind)
                || (self.kind_is_lexical(kind) && !self.fact_is_lexically_visible(position))
            {
                return true;
            }
            clash = match (FactNameRef::from_runtime_value(&fact.name) == name, number == next) {
                (true, false) => Some(NumberedNameClash::NameAtAnotherNumber),
                (false, true) => Some(NumberedNameClash::NumberUnderAnotherName),
                (true, true) => None,
                (false, false) => return true,
            };
            false
        });
        clash
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: `fact_number_from_here_at_least(kind, N, region_kind)`, the Nth fact of a kind
    /// counted from where the question stands, asked at the end of the parse. "Here" exists only while the rule that
    /// asks is being read, so the question is turned into `fact_number_at_least(kind, number here + N, region_kind)`
    /// as its obligation is registered. `None` when the question is another one, or has no number to add.
    fn question_from_here_as_absolute(&self, spec: &SemanticPredicateSpec) -> Option<SemanticPredicateSpec> {
        if !spec.name.trim().eq_ignore_ascii_case(FACT_NUMBER_FROM_HERE_AT_LEAST) {
            return None;
        }
        // The verdict depends on the facts before this point, so whatever encloses this rule has consulted the store:
        // a memoized success of it must not be replayed where another number is in force.
        self.note_predicate_evaluation();
        let kind = scalar_text(spec.args.first()?)?;
        let distance = scalar_text(spec.args.get(1)?)?.trim().parse::<usize>().ok()?;
        let region_kind = match spec.args.get(2) {
            Some(argument) => Some(scalar_text(argument)?),
            None => None,
        };
        let minimum = self.fact_number(kind, region_kind).saturating_add(distance);
        let mut args = spec.args.clone();
        args[1] = UnifiedSemanticValue::Number(minimum.to_string());
        Some(SemanticPredicateSpec {
            name: FACT_NUMBER_AT_LEAST.to_string(),
            args,
            phase: spec.phase,
            view: spec.view,
        })
    }

    pub fn evaluate_content_aware_predicate<'input>(
        &self,
        predicate: &SemanticPredicateSpec,
        raw_content: &ParseContent<'input>,
        shaped_content: &ParseContent<'input>,
    ) -> Option<bool> {
        let selected_content = match predicate.view {
            SemanticPredicateContentView::Raw => raw_content,
            SemanticPredicateContentView::Shaped => shaped_content,
        };

        let normalized_name = ascii_lowercase_cow(predicate.name.trim());
        match &*normalized_name {
            "content_kind_is" => {
                let expected = scalar_text(predicate.args.first()?)?
                    .trim()
                    .to_ascii_lowercase();
                Some(content_kind_name(selected_content) == expected)
            }
            _ => self.evaluate_predicate(predicate),
        }
    }

    pub fn evaluate_directive_predicate(
        &self,
        directive: &SemanticRuntimeDirective,
    ) -> Option<bool> {
        match directive {
            SemanticRuntimeDirective::Predicate(spec)
                if spec.phase == SemanticPredicatePhase::Pre =>
            {
                self.evaluate_predicate(spec)
            }
            SemanticRuntimeDirective::OpenScope(_)
            | SemanticRuntimeDirective::CloseScope(_)
            | SemanticRuntimeDirective::EmitFact(_)
            | SemanticRuntimeDirective::Predicate(_)
            | SemanticRuntimeDirective::ExportToLibrary(_)
            | SemanticRuntimeDirective::ImportFromLibrary(_)
            | SemanticRuntimeDirective::DeclareFactKind(_)
            | SemanticRuntimeDirective::DefinePredicate(_) => None,
        }
    }

    pub fn evaluate_post_directive_predicate<'input>(
        &self,
        directive: &SemanticRuntimeDirective,
        raw_content: &ParseContent<'input>,
        shaped_content: &ParseContent<'input>,
    ) -> Option<bool> {
        match directive {
            SemanticRuntimeDirective::Predicate(spec)
                if spec.phase == SemanticPredicatePhase::Post =>
            {
                self.evaluate_content_aware_predicate(spec, raw_content, shaped_content)
            }
            SemanticRuntimeDirective::OpenScope(_)
            | SemanticRuntimeDirective::CloseScope(_)
            | SemanticRuntimeDirective::EmitFact(_)
            | SemanticRuntimeDirective::Predicate(_)
            | SemanticRuntimeDirective::ExportToLibrary(_)
            | SemanticRuntimeDirective::ImportFromLibrary(_)
            | SemanticRuntimeDirective::DeclareFactKind(_)
            | SemanticRuntimeDirective::DefinePredicate(_) => None,
        }
    }
}

impl<'a> SemanticRuntimeTransaction<'a> {
    pub fn state(&self) -> &SemanticRuntimeState {
        self.state
    }

    /// `SV-EXH-PROOF.3.3.4.a` MVP-0: mutable access to the transaction's state.
    /// Used by `@import_from_library` to merge facts read from a library
    /// artifact into the in-progress transaction. Any mutation goes through the
    /// transaction's checkpoint, so a later rollback unwinds it cleanly.
    pub fn state_mut(&mut self) -> &mut SemanticRuntimeState {
        self.state
    }

    pub fn checkpoint(&self) -> SemanticRuntimeCheckpoint {
        self.checkpoint.clone()
    }

    pub fn apply_directive(&mut self, directive: &SemanticRuntimeDirective) -> bool {
        self.state.apply_directive(directive)
    }

    pub fn apply_directives<'b, I>(&mut self, directives: I) -> usize
    where
        I: IntoIterator<Item = &'b SemanticRuntimeDirective>,
    {
        self.state.apply_directives(directives)
    }

    pub fn apply_compiled_rule(
        &mut self,
        compiled: &CompiledSemanticRuntimeAnnotations,
        rule_name: &str,
    ) -> usize {
        self.state.apply_compiled_rule(compiled, rule_name)
    }

    pub fn apply_annotations<'b, I>(
        &mut self,
        annotations: I,
    ) -> Result<Vec<SemanticRuntimeDirective>, String>
    where
        I: IntoIterator<Item = &'b SemanticAnnotation>,
    {
        let directives = parse_semantic_runtime_directives(annotations)?;
        self.apply_directives(directives.iter());
        Ok(directives)
    }

    pub fn rollback(mut self) {
        // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — pass rule_name so the rollback
        // event identifies the owning rule's transaction.
        let context = self
            .rule_name
            .as_deref()
            .map(|name| format!("{} (transaction.rollback)", name));
        self.state
            .rollback_to_named(self.checkpoint.clone(), context.as_deref());
        self.committed = true;
    }

    pub fn commit(mut self) -> bool {
        let committed = self.state.commit(self.checkpoint.clone());
        self.committed = true;
        committed
    }
}

impl Drop for SemanticRuntimeTransaction<'_> {
    fn drop(&mut self) {
        if !self.committed {
            // SV-EXH-PROOF.3.3.4.b.6.2.36.2 — Drop auto-rollback now names
            // the owning rule so this once-anonymous code path identifies
            // itself in the trace.
            let context = self
                .rule_name
                .as_deref()
                .map(|name| format!("{} (transaction.drop)", name));
            self.state
                .rollback_to_named(self.checkpoint.clone(), context.as_deref());
        }
    }
}

pub fn parse_semantic_runtime_directive(
    annotation: &SemanticAnnotation,
) -> Result<Option<SemanticRuntimeDirective>, String> {
    let Some(name) = annotation.name() else {
        return Ok(None);
    };

    let normalized = name.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "open_scope" => parse_open_scope(annotation.ast()).map(Some),
        "close_scope" => parse_close_scope(annotation.ast()).map(Some),
        "emit_fact" => parse_emit_fact(annotation.ast()).map(Some),
        "predicate" => parse_predicate(annotation.ast()).map(Some),
        // `SV-EXH-PROOF.3.3.4.a` MVP-0 parser-agnostic library directives.
        "export_to_library" => parse_export_to_library(annotation.ast()).map(Some),
        "import_from_library" => parse_import_from_library(annotation.ast()).map(Some),
        // `SV-EXH-PROOF.3.3.4.b.5.1.2`: grammar-level fact-kind declaration
        // (Stage 1 of the lifecycle protocol).
        "fact_kind" => parse_fact_kind(annotation.ast()).map(Some),
        // `SV-EXH-PROOF.3.3.4.b.5.1.5`: grammar-level composed-predicate
        // definition (Stage 3 of the lifecycle protocol).
        "predicate_def" => parse_predicate_def(annotation.ast()).map(Some),
        _ => Ok(None),
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.5`: parses `@predicate_def: { name: <ident>,
/// args: [<idents>], body: <string> }`.
///
/// The `body` field is a quoted string whose content is the predicate
/// expression (parsed by `predicate_expr::parse_predicate_expression`).
/// Per-declaration validation (V-QDEF-2..5) runs here via
/// `PredicateDef::validate_local`; V-QDEF-1 (uniqueness + non-shadowing)
/// is deferred to `compile_semantic_runtime_annotations`.
fn parse_predicate_def(ast: &UnifiedSemanticAST) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast.structured_value().ok_or_else(|| {
        "Directive '@predicate_def' expects a structured object payload.".to_string()
    })?;
    let properties = object_properties(payload)
        .ok_or_else(|| "Directive '@predicate_def' expects an object payload.".to_string())?;

    let mut name: Option<String> = None;
    let mut args: Vec<String> = Vec::new();
    let mut body_text: Option<String> = None;

    for property in properties {
        match property.key.as_str() {
            "name" => {
                name = Some(
                    scalar_text(&property.value)
                        .ok_or_else(|| {
                            format!(
                                "@predicate_def 'name' must be a scalar identifier; got {:?}.",
                                property.value
                            )
                        })?
                        .to_string(),
                );
            }
            "args" => {
                args = parse_string_list("args", &property.value)?;
            }
            "body" => {
                body_text = Some(
                    scalar_text(&property.value)
                        .ok_or_else(|| {
                            "@predicate_def 'body' must be a (quoted) string expression."
                                .to_string()
                        })?
                        .to_string(),
                );
            }
            other => {
                return Err(format!(
                    "@predicate_def: unknown field '{}' (accepted: name, args, body).",
                    other
                ));
            }
        }
    }

    let name =
        name.ok_or_else(|| "@predicate_def: required field 'name' is missing.".to_string())?;
    let body_text = body_text.ok_or_else(|| {
        format!("@predicate_def '{}': required field 'body' is missing.", name)
    })?;

    let body = parse_predicate_expression(&body_text)
        .map_err(|err| format!("@predicate_def '{}': body parse failed — {}", name, err))?;

    let decl = PredicateDef { name, args, body };
    // V-QDEF-2..5 (per-declaration).
    decl.validate_local()?;

    Ok(SemanticRuntimeDirective::DefinePredicate(decl))
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.2`: parses `@fact_kind: { name: <ident>, attributes: [...],
/// required: [...]?, indexes: [(...), ...]?, scope_kind: <ident>?,
/// exportable: <bool>?, artefact_kind: <ident>?, description: <string>? }`.
///
/// Per-declaration validation (V-DECL-2..5, V-DECL-7) runs at parse time via
/// `FactKindDecl::validate_local`. Cross-declaration rules (V-DECL-1
/// uniqueness, V-DECL-6 scope_kind label) are deferred to
/// `compile_semantic_runtime_annotations`.
fn parse_fact_kind(ast: &UnifiedSemanticAST) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast.structured_value().ok_or_else(|| {
        "Directive '@fact_kind' expects a structured object payload.".to_string()
    })?;
    let properties = object_properties(payload)
        .ok_or_else(|| "Directive '@fact_kind' expects an object payload.".to_string())?;

    let mut decl = FactKindDecl::default();
    let mut seen_attributes = false;

    for property in properties {
        match property.key.as_str() {
            "name" => {
                decl.name = scalar_text(&property.value)
                    .ok_or_else(|| {
                        format!(
                            "@fact_kind 'name' field must be a scalar identifier; got {:?}.",
                            property.value
                        )
                    })?
                    .to_string();
            }
            "attributes" => {
                decl.attributes = parse_string_list("attributes", &property.value)?;
                seen_attributes = true;
            }
            "required" => {
                decl.required = parse_string_list("required", &property.value)?;
            }
            "indexes" => {
                decl.indexes = parse_index_list("indexes", &property.value)?;
            }
            "scope_kind" => {
                decl.scope_kind = Some(
                    scalar_text(&property.value)
                        .ok_or_else(|| {
                            format!(
                                "@fact_kind 'scope_kind' field must be a scalar; got {:?}.",
                                property.value
                            )
                        })?
                        .to_string(),
                );
            }
            "exportable" => {
                decl.exportable = parse_bool_literal("exportable", &property.value)?;
            }
            "artefact_kind" => {
                decl.artefact_kind = Some(
                    scalar_text(&property.value)
                        .ok_or_else(|| {
                            format!(
                                "@fact_kind 'artefact_kind' field must be a scalar; got {:?}.",
                                property.value
                            )
                        })?
                        .to_string(),
                );
            }
            "description" => {
                decl.description = Some(
                    scalar_text(&property.value)
                        .ok_or_else(|| {
                            format!(
                                "@fact_kind 'description' field must be a scalar string; got {:?}.",
                                property.value
                            )
                        })?
                        .to_string(),
                );
            }
            // `ENGINE-UNIVERSAL-SERVICES.89`: V-DECL-8 — `visibility` is `store`
            // (default) or `lexical`; any other spelling is a hard error, never
            // a silent fall-back to the default.
            "visibility" => {
                let text = scalar_text(&property.value).ok_or_else(|| {
                    format!(
                        "@fact_kind 'visibility' field must be a scalar identifier; got {:?}.",
                        property.value
                    )
                })?;
                decl.visibility = FactVisibility::parse(text).ok_or_else(|| {
                    format!(
                        "@fact_kind '{}': V-DECL-8 violation — visibility '{}' is not one of 'store' / 'lexical'.",
                        decl.name, text
                    )
                })?;
            }
            other => {
                return Err(format!(
                    "@fact_kind: unknown field '{}' (accepted: name, attributes, required, indexes, scope_kind, exportable, artefact_kind, description, visibility).",
                    other
                ));
            }
        }
    }

    // Mandatory-field check (surface-level — V-DECL-2 fires deeper for the
    // attributes content check; here we only catch the totally-missing case).
    if decl.name.is_empty() {
        return Err("@fact_kind: required field 'name' is missing.".to_string());
    }
    if !seen_attributes {
        return Err(format!(
            "@fact_kind '{}': required field 'attributes' is missing.",
            decl.name
        ));
    }

    // V-DECL-2 / -3 / -4 / -5 / -7 (per-declaration).
    decl.validate_local()?;

    Ok(SemanticRuntimeDirective::DeclareFactKind(decl))
}

/// Parse a UnifiedSemanticValue::Array of scalar strings into a `Vec<String>`.
/// Helper used by `@fact_kind`'s `attributes` and `required` fields.
fn parse_string_list(field_name: &str, value: &UnifiedSemanticValue) -> Result<Vec<String>, String> {
    let UnifiedSemanticValue::Array(items) = value else {
        return Err(format!(
            "@fact_kind '{}' field must be a list; got {:?}.",
            field_name, value
        ));
    };
    items
        .iter()
        .map(|item| {
            scalar_text(item)
                .map(str::to_string)
                .ok_or_else(|| {
                    format!(
                        "@fact_kind '{}' list element must be a scalar identifier; got {:?}.",
                        field_name, item
                    )
                })
        })
        .collect()
}

/// Parse the `indexes:` field: a list of tuples, each tuple a list of
/// attribute names. Today UnifiedSemanticValue has no native tuple form;
/// we accept nested arrays (`[[name, scope], [container]]`) as the surface.
fn parse_index_list(
    field_name: &str,
    value: &UnifiedSemanticValue,
) -> Result<Vec<Vec<String>>, String> {
    let UnifiedSemanticValue::Array(items) = value else {
        return Err(format!(
            "@fact_kind '{}' field must be a list of tuples (nested lists); got {:?}.",
            field_name, value
        ));
    };
    items
        .iter()
        .map(|tuple| parse_string_list("indexes (inner tuple)", tuple))
        .collect()
}

/// Parse a boolean literal from a UnifiedSemanticValue. Accepts `true`/`false`
/// (UnifiedSemanticValue::Boolean) and the identifier forms `true` / `false`
/// (UnifiedSemanticValue::Identifier) for grammar-author convenience.
fn parse_bool_literal(field_name: &str, value: &UnifiedSemanticValue) -> Result<bool, String> {
    match value {
        UnifiedSemanticValue::Boolean(b) => Ok(*b),
        UnifiedSemanticValue::Identifier(s) if s.eq_ignore_ascii_case("true") => Ok(true),
        UnifiedSemanticValue::Identifier(s) if s.eq_ignore_ascii_case("false") => Ok(false),
        _ => Err(format!(
            "@fact_kind '{}' field must be a boolean (true/false); got {:?}.",
            field_name, value
        )),
    }
}

/// `SV-EXH-PROOF.3.3.4.a` MVP-0: parses `@export_to_library: { kind: <static>,
/// name_from: <field-or-positional-expr> }`. `kind` must be a non-empty scalar
/// (e.g. `package`, `module`, `entity`); `name_from` is resolved against the
/// rule's parse content at directive-evaluation time (typically a field
/// reference like `$body` or `$package_identifier.body`).
fn parse_export_to_library(
    ast: &UnifiedSemanticAST,
) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast.structured_value().ok_or_else(|| {
        "Directive '@export_to_library' expects a structured object payload.".to_string()
    })?;
    let properties = object_properties(payload).ok_or_else(|| {
        "Directive '@export_to_library' expects an object payload.".to_string()
    })?;

    let kind = property(properties, "kind")
        .and_then(scalar_text)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            "Directive '@export_to_library' requires a non-empty 'kind' field.".to_string()
        })?
        .to_string();
    let name = property(properties, "name_from")
        .ok_or_else(|| {
            "Directive '@export_to_library' requires a 'name_from' field.".to_string()
        })
        .and_then(|value| {
            SemanticRuntimeValue::from_semantic_value(value).ok_or_else(|| {
                "Directive '@export_to_library.name_from' must be a scalar or rule reference."
                    .to_string()
            })
        })?;

    for property in properties {
        if matches!(property.key.as_str(), "kind" | "name_from") {
            continue;
        }
        return Err(format!(
            "Directive '@export_to_library' rejects unknown field '{}' (MVP-0 supports 'kind' and 'name_from').",
            property.key
        ));
    }

    Ok(SemanticRuntimeDirective::ExportToLibrary(
        SemanticLibraryExportSpec { kind, name },
    ))
}

/// `SV-EXH-PROOF.3.3.4.a` MVP-0: parses `@import_from_library: { kind: <static>,
/// name_from: <field-or-positional-expr> }`. Same payload shape as
/// `@export_to_library`.
fn parse_import_from_library(
    ast: &UnifiedSemanticAST,
) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast.structured_value().ok_or_else(|| {
        "Directive '@import_from_library' expects a structured object payload.".to_string()
    })?;
    let properties = object_properties(payload).ok_or_else(|| {
        "Directive '@import_from_library' expects an object payload.".to_string()
    })?;

    let kind = property(properties, "kind")
        .and_then(scalar_text)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            "Directive '@import_from_library' requires a non-empty 'kind' field.".to_string()
        })?
        .to_string();
    let name = property(properties, "name_from")
        .ok_or_else(|| {
            "Directive '@import_from_library' requires a 'name_from' field.".to_string()
        })
        .and_then(|value| {
            SemanticRuntimeValue::from_semantic_value(value).ok_or_else(|| {
                "Directive '@import_from_library.name_from' must be a scalar or rule reference."
                    .to_string()
            })
        })?;

    for property in properties {
        if matches!(property.key.as_str(), "kind" | "name_from") {
            continue;
        }
        return Err(format!(
            "Directive '@import_from_library' rejects unknown field '{}' (MVP-0 supports 'kind' and 'name_from').",
            property.key
        ));
    }

    Ok(SemanticRuntimeDirective::ImportFromLibrary(
        SemanticLibraryImportSpec { kind, name },
    ))
}

pub fn parse_semantic_runtime_directives<'a, I>(
    annotations: I,
) -> Result<Vec<SemanticRuntimeDirective>, String>
where
    I: IntoIterator<Item = &'a SemanticAnnotation>,
{
    let mut directives = Vec::new();
    for annotation in annotations {
        if let Some(directive) = parse_semantic_runtime_directive(annotation)? {
            directives.push(directive);
        }
    }
    Ok(directives)
}

/// `ENGINE-UNIVERSAL-SERVICES.135`: the facts of a numbering region are markers the engine reads by name. One that says
/// anything but `open`, `next` or `close`, or whose name is computed, would move no number and no one would be told:
/// the grammar is refused instead, at compile time. The region kinds of a grammar are the third arguments of its two
/// number questions.
fn check_numbering_region_markers<'a>(
    directives: impl Iterator<Item = (&'a str, &'a SemanticRuntimeDirective)> + Clone,
) -> Result<(), String> {
    let region_kinds: std::collections::BTreeSet<String> = directives
        .clone()
        .filter_map(|(_, directive)| match directive {
            SemanticRuntimeDirective::Predicate(spec)
                if matches!(spec.name.trim(), FACT_NUMBER_AT_LEAST | FACT_NUMBER_FROM_HERE_AT_LEAST) =>
            {
                spec.args.get(2).and_then(scalar_text).map(str::to_ascii_lowercase)
            }
            _ => None,
        })
        .collect();
    if region_kinds.is_empty() {
        return Ok(());
    }
    for (rule_name, directive) in directives {
        let SemanticRuntimeDirective::EmitFact(spec) = directive else {
            continue;
        };
        if !region_kinds.contains(&spec.kind.to_ascii_lowercase()) {
            continue;
        }
        let is_marker = matches!(
            &spec.name,
            SemanticRuntimeValue::String(text) | SemanticRuntimeValue::Identifier(text)
                if matches!(text.as_str(), NUMBERING_REGION_OPEN | NUMBERING_REGION_NEXT | NUMBERING_REGION_CLOSE)
        );
        if !is_marker {
            return Err(format!(
                "Rule '{}': @emit_fact of kind '{}' is a marker of a numbering region (a third argument of '{}' or '{}') and its name must be '{}', '{}' or '{}', written as it is; got {:?}.",
                rule_name,
                spec.kind,
                FACT_NUMBER_AT_LEAST,
                FACT_NUMBER_FROM_HERE_AT_LEAST,
                NUMBERING_REGION_OPEN,
                NUMBERING_REGION_NEXT,
                NUMBERING_REGION_CLOSE,
                spec.name
            ));
        }
    }
    Ok(())
}

/// `ENGINE-UNIVERSAL-SERVICES.150`: a question that a `@predicate_def` defines is asked with as many arguments as the
/// definition has parameters, each a scalar. Any other call is undetermined on every text, and an undetermined question
/// refuses nothing, so the grammar is refused instead, at compile time.
fn check_composed_question_arguments<'a>(
    directives: impl Iterator<Item = (&'a str, &'a SemanticRuntimeDirective)>,
    predicate_defs: &HashMap<String, PredicateDef>,
) -> Result<(), String> {
    for (rule_name, directive) in directives {
        let SemanticRuntimeDirective::Predicate(spec) = directive else {
            continue;
        };
        let Some(def) = predicate_defs.get(spec.name.trim()) else {
            continue;
        };
        if spec.args.len() != def.args.len() {
            return Err(format!(
                "Rule '{}': the question '{}' takes {} argument(s) {:?} by its @predicate_def, got {}.",
                rule_name,
                def.name,
                def.args.len(),
                def.args,
                spec.args.len()
            ));
        }
        if let Some(position) = spec
            .args
            .iter()
            .position(|arg| matches!(arg, UnifiedSemanticValue::Array(_) | UnifiedSemanticValue::Object(_)))
        {
            return Err(format!(
                "Rule '{}': argument {} of the question '{}' is a list or an object; a @predicate_def binds a scalar.",
                rule_name,
                position + 1,
                def.name
            ));
        }
    }
    Ok(())
}

pub fn compile_rule_semantic_runtime_directives<'a, I>(
    rule_name: &str,
    annotations: I,
) -> Result<Vec<SemanticRuntimeDirective>, String>
where
    I: IntoIterator<Item = &'a SemanticAnnotation>,
{
    let mut directives = Vec::new();
    for (index, annotation) in annotations.into_iter().enumerate() {
        match parse_semantic_runtime_directive(annotation) {
            Ok(Some(directive)) => directives.push(directive),
            Ok(None) => {}
            Err(err) => {
                return Err(format!(
                    "Failed to compile semantic runtime directive for rule '{}' at annotation #{}: {}",
                    rule_name, index, err
                ));
            }
        }
    }
    Ok(directives)
}

pub fn compile_semantic_runtime_annotations(
    annotations: &Annotations,
) -> Result<CompiledSemanticRuntimeAnnotations, String> {
    // `RGX-0078.5.a`: the two per-rule-entry lookup maps are `FxHashMap` (built
    // directly here so the struct-literal shorthand at the tail matches the field
    // types — no boundary conversion on the compile path).
    let mut directives_by_rule: FxHashMap<String, Vec<SemanticRuntimeDirective>> =
        FxHashMap::default();
    let mut branch_directives_by_rule: FxHashMap<String, Vec<Vec<SemanticRuntimeDirective>>> =
        FxHashMap::default();
    // `SV-EXH-PROOF.3.3.4.b.5.1.2`: collect `@fact_kind:` declarations
    // from every rule's annotations. V-DECL-1 (uniqueness across the grammar)
    // is checked HERE; V-DECL-2..5, V-DECL-7 are already enforced at parse
    // time via `FactKindDecl::validate_local`.
    let mut fact_kinds: HashMap<String, FactKindDecl> = HashMap::new();
    // `SV-EXH-PROOF.3.3.4.b.5.1.5`: registry of `@predicate_def:` composed
    // predicates. V-QDEF-1 (uniqueness + non-shadowing) checked as it fills.
    let mut predicate_defs: HashMap<String, PredicateDef> = HashMap::new();
    // Track all scope-kind labels referenced by `@open_scope` directives so
    // V-DECL-6 (scope_kind ∈ open_scope labels ∪ engine reserved) can be
    // validated after the full pass. Warn-only per design (lenient).
    let mut declared_scope_kinds: std::collections::HashSet<String> = std::collections::HashSet::new();

    for (rule_name, semantic_annotations) in &annotations.semantic_annotations {
        let directives =
            compile_rule_semantic_runtime_directives(rule_name, semantic_annotations.iter())?;
        collect_fact_kind_decls_and_scope_kinds(
            &directives,
            &mut fact_kinds,
            &mut predicate_defs,
            &mut declared_scope_kinds,
        )?;
        if !directives.is_empty() {
            directives_by_rule.insert(rule_name.clone(), directives);
        }
    }
    for (rule_name, branch_semantic_annotations) in &annotations.branch_semantic_annotations {
        let mut compiled_branches = Vec::with_capacity(branch_semantic_annotations.len());
        let mut has_runtime_directive = false;
        for (branch_index, semantic_annotations) in branch_semantic_annotations.iter().enumerate() {
            let directives = compile_rule_semantic_runtime_directives(
                rule_name,
                semantic_annotations.iter(),
            )
            .map_err(|err| {
                format!(
                    "Failed to compile branch semantic runtime directives for rule '{}' branch #{}: {}",
                    rule_name,
                    branch_index + 1,
                    err
                )
            })?;
            collect_fact_kind_decls_and_scope_kinds(
                &directives,
                &mut fact_kinds,
                &mut predicate_defs,
                &mut declared_scope_kinds,
            )?;
            if !directives.is_empty() {
                has_runtime_directive = true;
            }
            compiled_branches.push(directives);
        }
        if has_runtime_directive {
            branch_directives_by_rule.insert(rule_name.clone(), compiled_branches);
        }
    }

    let every_directive = directives_by_rule
        .iter()
        .flat_map(|(rule, directives)| directives.iter().map(move |directive| (rule.as_str(), directive)))
        .chain(branch_directives_by_rule.iter().flat_map(|(rule, branches)| {
            branches.iter().flatten().map(move |directive| (rule.as_str(), directive))
        }));
    check_numbering_region_markers(every_directive.clone())?;
    check_composed_question_arguments(every_directive, &predicate_defs)?;

    // V-DECL-6: warn (do not error) if any `@fact_kind` references a
    // `scope_kind` label that no `@open_scope` directive opens. We don't have an output stream here — emit
    // via eprintln! at compile time. Test suites assert via the (private)
    // helper `validate_scope_kind_label_for_test`; grammar authors will see
    // the warning during codegen.
    for decl in fact_kinds.values() {
        if let Some(scope_kind) = &decl.scope_kind {
            if !scope_kind_can_be_open(scope_kind, &declared_scope_kinds) {
                eprintln!(
                    "warning: @fact_kind '{}': V-DECL-6 — no @open_scope directive of this grammar opens a scope of the kind '{}' ('global' and 'current' always stand, and 'enclosing_' may precede a kind). This will silently match no scope at runtime.",
                    decl.name, scope_kind
                );
            }
        }
    }

    check_late_choices(annotations, &directives_by_rule, &branch_directives_by_rule)?;
    let tree_measures = compile_tree_measures(
        annotations,
        directives_by_rule
            .iter()
            .flat_map(|(rule, list)| list.iter().map(move |directive| (rule.as_str(), directive)))
            .chain(branch_directives_by_rule.iter().flat_map(|(rule, branches)| {
                branches.iter().flatten().map(move |directive| (rule.as_str(), directive))
            })),
    )?;
    Ok(CompiledSemanticRuntimeAnnotations {
        tree_measures,
        directives_by_rule,
        branch_directives_by_rule,
        fact_kinds,
        predicate_defs,
        shared_predicate_defs: DerivedOnce::default(),
        shared_lexical_fact_kinds: DerivedOnce::default(),
        // `WS-DIRECTIVE.2`: the grammar-level layout policy (its own scan —
        // the directive never enters the per-rule directive lists).
        layout_sensitivity: compile_layout_sensitivity(annotations)?,
        // `ENGINE-UNIVERSAL-SERVICES.129`: the grammar-level white-space set (the same grammar-wide scan).
        layout_whitespace: compile_layout_whitespace(annotations)?,
        // `ENGINE-UNIVERSAL-SERVICES.161`: the language's comments (the same grammar-wide scan).
        comment_forms: super::layout_comments::compile_comment_forms(annotations)?.unwrap_or_default(),
        // `ENGINE-UNIVERSAL-SERVICES.161`: how the language spells a character (the same grammar-wide scan).
        character_spellings: character_spellings::compile_character_spellings(annotations)?.into(),
        // `JSON-RFC8259.6`: the encodings a file of the language may have (the same grammar-wide scan).
        source_encodings: super::source_encoding::compile_source_encoding(annotations)?,
        // `DEFAULT-PROFILE.2`: the grammar-level default dialect profile
        // (same grammar-wide-scan pattern; never enters the per-rule lists).
        default_profile: compile_default_profile(annotations)?,
        // `PROFILE-ALIAS.2`: the grammar-level request-spelling alias map
        // (same grammar-wide-scan pattern; never enters the per-rule lists).
        profile_aliases: compile_profile_aliases(annotations)?,
        // `ENGINE-UNIVERSAL-SERVICES.149`: the grammar-level profile inclusion (the same
        // grammar-wide scan; never enters the per-rule lists).
        profile_includes: compile_profile_includes(annotations)?,
        // `RGX-0078.5.j.4` (K3c): the id mirror is installed by the generated
        // parser only (it owns the RULE_NAMES table); the compile()/interpreter
        // path keeps the String-keyed maps as its sole view.
        rule_id_has: Vec::new(),
        rule_id_directives: Vec::new(),
        rule_id_branch_directives: Vec::new(),
    })
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.5`: every predicate name the engine recognises
/// as a built-in (evaluated directly by `evaluate_predicate` /
/// `evaluate_content_aware_predicate`). A `@predicate_def` may not shadow
/// any of these (V-QDEF-1).
const ENGINE_BUILTIN_PREDICATE_NAMES: &[&str] = &[
    "current_scope_is",
    "has_fact",
    "lacks_fact",
    "has_fact_in_current_scope",
    "has_fact_attribute",
    "fact_attribute_equals",
    "lacks_fact_attribute_equals",
    // ENGINE-UNIVERSAL-SERVICES.108: the latest fact of a kind (the nearest
    // governing header in a per-item ANSI port list).
    "latest_fact_attribute_equals",
    "scope_depth_at_least",
    "fact_count_at_least",
    "resolve_path",
    "content_kind_is",
    // RULE-SPAN-VALUE-CONSTRAINT.2: the general value-comparison builtin.
    "value_compare",
    // RULE-SPAN-VALUE-CONSTRAINT.3: the code-point-coercion sibling — decodes
    // each operand as a character literal to its Unicode code point, then
    // compares numerically (the `.4.5.c` class-range-order enabler).
    "value_compare_codepoint",
    // SCOPE-CONTEXT-PREDICATE.1: the scope-ancestry containment pair — is the
    // parser currently inside an open scope of a given kind, at ANY nesting
    // depth (the whole-active-chain generalization of `current_scope_is`)? The
    // `.4.10` `\K`-in-lookaround enabler; general "reject X inside Y" gate.
    "in_scope_kind",
    "not_in_scope_kind",
    // ENGINE-UNIVERSAL-SERVICES.133: the counting pair over the same live chain — how many
    // scopes of a kind are open. A nesting bound is `scope_kind_depth_below(kind, N)` on the
    // construct's opener.
    "scope_kind_depth_at_least",
    "scope_kind_depth_below",
    // ENGINE-UNIVERSAL-SERVICES.135: the number a thing has among its kind, with regions whose alternatives number
    // alike; asked of the number in force, and, for a reference ahead, of N more than the number where it stands.
    FACT_NUMBER_AT_LEAST,
    FACT_NUMBER_FROM_HERE_AT_LEAST,
    // ENGINE-UNIVERSAL-SERVICES.135, part 5: a name and the number it stands at, asked before the named thing is numbered.
    NAME_STANDS_AT_ANOTHER_NUMBER,
    NEXT_NUMBER_BEARS_ANOTHER_NAME,
    // ENGINE-UNIVERSAL-SERVICES.154: asked over the finished tree.
    TREE_MEASURE_HOLDS,
];

/// `ENGINE-UNIVERSAL-SERVICES.135`: the region kind a number question names, its third argument.
pub(crate) fn numbering_region_kind(spec: &SemanticPredicateSpec) -> Option<String> {
    spec.args.get(2).and_then(scalar_text).map(str::to_string)
}

/// `ENGINE-UNIVERSAL-SERVICES.135`: is the number in force of a kind at least N?
pub(crate) const FACT_NUMBER_AT_LEAST: &str = "fact_number_at_least";
/// `ENGINE-UNIVERSAL-SERVICES.135`: `(kind, name, number_kind[, region_kind])`: does the name already stand at a number
/// other than the one the next fact of `number_kind` takes?
pub(crate) const NAME_STANDS_AT_ANOTHER_NUMBER: &str = "name_stands_at_another_number";
/// `ENGINE-UNIVERSAL-SERVICES.135`: `(kind, name, number_kind[, region_kind])`: does the number the next fact of
/// `number_kind` takes already bear another name?
pub(crate) const NEXT_NUMBER_BEARS_ANOTHER_NAME: &str = "next_number_bears_another_name";

/// How a name and a number clash (see [`SemanticRuntimeState::numbered_name_clash`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumberedNameClash {
    NameAtAnotherNumber,
    NumberUnderAnotherName,
}
/// `ENGINE-UNIVERSAL-SERVICES.135`: will the kind reach N more than its number here by the end of the parse?
pub(crate) const FACT_NUMBER_FROM_HERE_AT_LEAST: &str = "fact_number_from_here_at_least";
/// The name of a fact that opens a numbering region (see [`SemanticRuntimeState::fact_number`]).
pub const NUMBERING_REGION_OPEN: &str = "open";
/// The name of a fact that begins a further alternative of the innermost open numbering region.
pub const NUMBERING_REGION_NEXT: &str = "next";
/// The name of a fact that closes the innermost open numbering region.
pub const NUMBERING_REGION_CLOSE: &str = "close";

/// `SV-EXH-PROOF.3.3.4.b.5.1.2` + `.b.5.1.5`: scan a list of directives,
/// extracting `DeclareFactKind` payloads into the fact-kind registry
/// (V-DECL-1) and `DefinePredicate` payloads into the predicate-def registry
/// (V-QDEF-1), and accumulating `OpenScope` kinds into the per-grammar label
/// set for V-DECL-6's deferred check.
fn collect_fact_kind_decls_and_scope_kinds(
    directives: &[SemanticRuntimeDirective],
    fact_kinds: &mut HashMap<String, FactKindDecl>,
    predicate_defs: &mut HashMap<String, PredicateDef>,
    scope_kinds: &mut std::collections::HashSet<String>,
) -> Result<(), String> {
    for directive in directives {
        match directive {
            SemanticRuntimeDirective::DeclareFactKind(decl) => {
                // V-DECL-1: uniqueness across the grammar. If the same kind
                // name is declared twice, the second declaration is rejected
                // with a precise message naming the conflicting kind.
                if let Some(prior) = fact_kinds.get(&decl.name) {
                    if prior != decl {
                        return Err(format!(
                            "@fact_kind '{}': V-DECL-1 violation — declared more than once with conflicting payloads (first: {:?}; second: {:?}).",
                            decl.name, prior, decl
                        ));
                    }
                    // Identical re-declarations are allowed (e.g., the same
                    // @fact_kind: block attached to two rules for visibility).
                    // This is a deliberate convenience; downstream consumers
                    // see a single registry entry.
                    continue;
                }
                fact_kinds.insert(decl.name.clone(), decl.clone());
            }
            SemanticRuntimeDirective::DefinePredicate(decl) => {
                // V-QDEF-1: must not shadow a built-in predicate.
                if ENGINE_BUILTIN_PREDICATE_NAMES.contains(&decl.name.as_str()) {
                    return Err(format!(
                        "@predicate_def '{}': V-QDEF-1 violation — name shadows a built-in predicate ({:?}).",
                        decl.name, ENGINE_BUILTIN_PREDICATE_NAMES
                    ));
                }
                // V-QDEF-1: uniqueness across the grammar. Identical
                // re-declarations are allowed (same convenience carve-out
                // as @fact_kind); conflicting payloads are rejected.
                if let Some(prior) = predicate_defs.get(&decl.name) {
                    if prior != decl {
                        return Err(format!(
                            "@predicate_def '{}': V-QDEF-1 violation — defined more than once with conflicting payloads.",
                            decl.name
                        ));
                    }
                    continue;
                }
                predicate_defs.insert(decl.name.clone(), decl.clone());
            }
            SemanticRuntimeDirective::OpenScope(spec) => {
                // Accumulate user-declared scope-kind labels for V-DECL-6.
                let label = spec.kind.label();
                scope_kinds.insert(label.to_string());
            }
            _ => {}
        }
    }
    Ok(())
}

fn parse_open_scope(ast: &UnifiedSemanticAST) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast.structured_value().ok_or_else(|| {
        "Directive '@open_scope' expects a structured object payload.".to_string()
    })?;
    let properties = object_properties(payload)
        .ok_or_else(|| "Directive '@open_scope' expects an object payload.".to_string())?;
    let kind = property(properties, "kind")
        .ok_or_else(|| "Directive '@open_scope' requires a 'kind' field.".to_string())
        .and_then(|value| {
            SemanticScopeKind::parse(value).ok_or_else(|| {
                "Directive '@open_scope.kind' must be a known scope kind.".to_string()
            })
        })?;
    let name = property(properties, "name")
        .map(|value| {
            SemanticRuntimeValue::from_semantic_value(value).ok_or_else(|| {
                "Directive '@open_scope.name' must be a scalar or rule reference.".to_string()
            })
        })
        .transpose()?;

    Ok(SemanticRuntimeDirective::OpenScope(SemanticScopeSpec {
        kind,
        name,
    }))
}

fn parse_close_scope(ast: &UnifiedSemanticAST) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast.structured_value().ok_or_else(|| {
        "Directive '@close_scope' expects a structured object payload.".to_string()
    })?;
    let properties = object_properties(payload)
        .ok_or_else(|| "Directive '@close_scope' expects an object payload.".to_string())?;

    let kind = property(properties, "kind")
        .map(|value| {
            SemanticScopeKind::parse(value).ok_or_else(|| {
                "Directive '@close_scope.kind' must be a known scope kind.".to_string()
            })
        })
        .transpose()?;
    let name = property(properties, "name")
        .map(|value| {
            SemanticRuntimeValue::from_semantic_value(value).ok_or_else(|| {
                "Directive '@close_scope.name' must be a scalar or rule reference.".to_string()
            })
        })
        .transpose()?;

    Ok(SemanticRuntimeDirective::CloseScope(
        SemanticCloseScopeSpec { kind, name },
    ))
}

fn parse_emit_fact(ast: &UnifiedSemanticAST) -> Result<SemanticRuntimeDirective, String> {
    let payload = ast
        .structured_value()
        .ok_or_else(|| "Directive '@emit_fact' expects a structured object payload.".to_string())?;
    let properties = object_properties(payload)
        .ok_or_else(|| "Directive '@emit_fact' expects an object payload.".to_string())?;

    let kind = property(properties, "kind")
        .and_then(scalar_text)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Directive '@emit_fact' requires a non-empty 'kind' field.".to_string())?
        .to_string();
    let name = property(properties, "name")
        .ok_or_else(|| "Directive '@emit_fact' requires a 'name' field.".to_string())
        .and_then(|value| {
            SemanticRuntimeValue::from_semantic_value(value).ok_or_else(|| {
                "Directive '@emit_fact.name' must be a scalar or rule reference.".to_string()
            })
        })?;

    let mut attributes = match property(properties, "attributes") {
        Some(UnifiedSemanticValue::Object(properties)) => properties.clone(),
        Some(_) => {
            return Err(
                "Directive '@emit_fact.attributes' must be an object when present.".to_string(),
            );
        }
        None => Vec::new(),
    };

    for property in properties {
        if matches!(property.key.as_str(), "kind" | "name" | "attributes") {
            continue;
        }
        attributes.push(property.clone());
    }

    Ok(SemanticRuntimeDirective::EmitFact(SemanticFactSpec {
        kind,
        name,
        attributes,
    }))
}

fn parse_predicate(ast: &UnifiedSemanticAST) -> Result<SemanticRuntimeDirective, String> {
    if let Some(payload) = ast.structured_value() {
        match payload {
            UnifiedSemanticValue::String(text) | UnifiedSemanticValue::Identifier(text) => {
                return Ok(SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                    name: text.clone(),
                    args: Vec::new(),
                    phase: SemanticPredicatePhase::Pre,
                    view: SemanticPredicateContentView::Raw,
                }));
            }
            UnifiedSemanticValue::Object(properties) => {
                let name = property(properties, "name")
                    .and_then(scalar_text)
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| {
                        "Directive '@predicate' requires a non-empty 'name' field.".to_string()
                    })?
                    .to_string();
                let args = match property(properties, "args") {
                    Some(UnifiedSemanticValue::Array(values)) => values.clone(),
                    Some(_) => {
                        return Err("Directive '@predicate.args' must be an array when present."
                            .to_string());
                    }
                    None => Vec::new(),
                };
                let phase = match property(properties, "phase") {
                    Some(value) => SemanticPredicatePhase::parse(value).ok_or_else(|| {
                        "Directive '@predicate.phase' must be one of 'pre', 'branch', 'post', 'final', or 'choose'."
                            .to_string()
                    })?,
                    None => SemanticPredicatePhase::Pre,
                };
                let view = match property(properties, "view") {
                    Some(value) => SemanticPredicateContentView::parse(value).ok_or_else(|| {
                        "Directive '@predicate.view' must be either 'raw' or 'shaped'.".to_string()
                    })?,
                    None => SemanticPredicateContentView::Raw,
                };
                // `ENGINE-UNIVERSAL-SERVICES.135`: "N more from here" is known only when the parse ends. At another
                // phase it could only be answered "not yet", so the grammar is refused rather than read that way.
                if name.trim().eq_ignore_ascii_case(FACT_NUMBER_FROM_HERE_AT_LEAST)
                    && !matches!(phase, SemanticPredicatePhase::Final | SemanticPredicatePhase::Choose)
                {
                    return Err(format!(
                        "Directive '@predicate': '{FACT_NUMBER_FROM_HERE_AT_LEAST}' asks about facts that come after the rule; its phase must be 'final' or 'choose'."
                    ));
                }
                return Ok(SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                    name,
                    args,
                    phase,
                    view,
                }));
            }
            _ => {}
        }
    }

    Err("Directive '@predicate' expects a predicate name or structured object payload.".to_string())
}

pub(super) fn object_properties(value: &UnifiedSemanticValue) -> Option<&[UnifiedSemanticProperty]> {
    match value {
        UnifiedSemanticValue::Object(properties) => Some(properties.as_slice()),
        _ => None,
    }
}

fn property<'a>(
    properties: &'a [UnifiedSemanticProperty],
    key: &str,
) -> Option<&'a UnifiedSemanticValue> {
    properties
        .iter()
        .find(|property| property.key.eq_ignore_ascii_case(key))
        .map(|property| &property.value)
}

/// `ENGINE-UNIVERSAL-SERVICES.136`: the lower-case form of a name the engine compares without regard to case (a
/// predicate's name, a fact kind). A name that holds no capital, which is how a grammar writes one, is borrowed, so
/// a question lower-cases nothing into a new string.
fn ascii_lowercase_cow(text: &str) -> Cow<'_, str> {
    if text.bytes().any(|byte| byte.is_ascii_uppercase()) {
        Cow::Owned(text.to_ascii_lowercase())
    } else {
        Cow::Borrowed(text)
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.136`: the rule context path of a state, written on demand (`a > b > c`, or
/// `<anonymous>` outside every rule). See [`SemanticRuntimeState::rule_context_path_shown`].
pub struct RuleContextPath<'a>(&'a [Cow<'static, str>]);

impl std::fmt::Display for RuleContextPath<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            return formatter.write_str("<anonymous>");
        }
        for (index, rule) in self.0.iter().enumerate() {
            if index > 0 {
                formatter.write_str(" > ")?;
            }
            formatter.write_str(rule)?;
        }
        Ok(())
    }
}

pub(super) fn scalar_text(value: &UnifiedSemanticValue) -> Option<&str> {
    match value {
        UnifiedSemanticValue::String(text)
        | UnifiedSemanticValue::Identifier(text)
        | UnifiedSemanticValue::RuleReference(text)
        | UnifiedSemanticValue::Number(text) => Some(text.as_str()),
        UnifiedSemanticValue::Boolean(_) | UnifiedSemanticValue::Null => None,
        UnifiedSemanticValue::Array(_) | UnifiedSemanticValue::Object(_) => None,
    }
}

/// `RAWCAP-TRANSFORM-PATH.2`: true iff a compiled predicate arg is a POSITIONAL
/// capture reference. A grammar `$ref` compiles to
/// `UnifiedSemanticValue::RuleReference(text)`, but the `$` sigil is retained
/// EXACTLY when the ref is positional (digit-headed): `POSITIONAL-PAYLOAD-REFS.2`
/// freezes `$1` → `RuleReference("$1")` and `$2.word` → `RuleReference("$2.word")`
/// (sigil PRESERVED so the runtime positional walk fires), while a NAMED `$body`
/// freezes sigil-STRIPPED → `RuleReference("body")`. So the discriminator mirrors
/// the resolver's own dispatch (`resolve_semantic_reference`,
/// `ast_based_generator.rs:5832-5838`): a `$`-prefix followed by a digit.
fn predicate_arg_is_positional_reference(arg: &UnifiedSemanticValue) -> bool {
    match arg {
        UnifiedSemanticValue::RuleReference(text) => text
            .strip_prefix('$')
            .and_then(|rest| rest.as_bytes().first())
            .is_some_and(|byte| byte.is_ascii_digit()),
        _ => false,
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.4`: textual content of a `SemanticRuntimeValue`
/// for path-resolution comparisons. Matches `scalar_text` semantics but
/// operates on the `SemanticRuntimeValue` enum (used by fact names, scope
/// names) rather than `UnifiedSemanticValue`.
fn semantic_runtime_value_text(value: &SemanticRuntimeValue) -> Option<&str> {
    match value {
        SemanticRuntimeValue::String(s)
        | SemanticRuntimeValue::Identifier(s)
        | SemanticRuntimeValue::RuleReference(s)
        | SemanticRuntimeValue::Number(s) => Some(s.as_str()),
        SemanticRuntimeValue::Boolean(_) | SemanticRuntimeValue::Null => None,
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.4`: true when `value`'s textual content equals
/// `name` (case-sensitive — names in SV are case-sensitive). Returns false
/// for non-textual variants (Boolean, Null).
fn fact_name_matches(value: &SemanticRuntimeValue, name: &str) -> bool {
    semantic_runtime_value_text(value).is_some_and(|t| t == name)
}

/// `FACT-NAME-MATCHING.2`: the `SemanticRuntimeValue` counterpart of
/// `semantic_values_match` — textual equality whenever BOTH sides are
/// text-bearing (`String` / `Identifier` / `RuleReference` / `Number`),
/// strict variant equality otherwise (`Boolean` / `Null`). Used by
/// `current_scope_is` so a quoted `"c"` query arg (String) matches a scope
/// named from a `$ref` (Identifier via `coerce_semantic_runtime_scalar`),
/// consistent with the now-textual fact-NAME index matching.
fn semantic_runtime_values_match(left: &SemanticRuntimeValue, right: &SemanticRuntimeValue) -> bool {
    match (
        semantic_runtime_value_text(left),
        semantic_runtime_value_text(right),
    ) {
        (Some(left_text), Some(right_text)) => left_text == right_text,
        _ => left == right,
    }
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.4`: look up an attribute's textual value on a
/// fact record. Returns `None` if the attribute is absent or its value is
/// non-scalar (e.g., an embedded array or object).
fn attribute_text(fact: &SemanticFactRecord, key: &str) -> Option<String> {
    fact.attributes
        .iter()
        .find(|p| p.key.eq_ignore_ascii_case(key))
        .and_then(|p| scalar_text(&p.value).map(str::to_string))
}

/// `SV-EXH-PROOF.3.3.4.b.5.1.5`: compare two textual values per a
/// `CompareOp`. `==` / `!=` are string equality. The ordering operators
/// (`<` / `<=` / `>` / `>=`) compare numerically when BOTH operands parse
/// as `i64`, and fall back to lexical ordering otherwise.
fn compare_predicate_values(
    lhs: &str,
    op: super::predicate_expr::CompareOp,
    rhs: &str,
) -> bool {
    use super::predicate_expr::CompareOp;
    match op {
        CompareOp::Eq => lhs == rhs,
        CompareOp::Ne => lhs != rhs,
        CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge => {
            match (lhs.parse::<i64>(), rhs.parse::<i64>()) {
                (Ok(l), Ok(r)) => match op {
                    CompareOp::Lt => l < r,
                    CompareOp::Le => l <= r,
                    CompareOp::Gt => l > r,
                    CompareOp::Ge => l >= r,
                    _ => unreachable!(),
                },
                _ => match op {
                    CompareOp::Lt => lhs < rhs,
                    CompareOp::Le => lhs <= rhs,
                    CompareOp::Gt => lhs > rhs,
                    CompareOp::Ge => lhs >= rhs,
                    _ => unreachable!(),
                },
            }
        }
    }
}

/// RULE-SPAN-VALUE-CONSTRAINT.2: the comparison contract for the `value_compare`
/// `@predicate` builtin. A **value** comparison is uniformly value-oriented: when
/// BOTH operands parse as `i64` the comparison is numeric for **all six** ops — so
/// `value_compare("05", eq, "5")` is TRUE (5 == 5) and `value_compare("05", lt, "4")`
/// is FALSE (5 < 4) despite the leading zeros. When either operand is not an integer
/// it delegates to [`compare_predicate_values`] (deterministic lexical ordering /
/// textual equality), so a non-numeric comparison still has well-defined behavior.
///
/// This differs from [`compare_predicate_values`] ONLY for `eq`/`ne` on two numeric
/// operands: the composed-`@predicate_def` body language keeps textual equality
/// (its historical, unchanged semantics — zero blast radius), while a `value_compare`
/// treats equality as a value comparison, matching the primitive's name and intent.
/// The tool-surfaced motivation (the isolation-proof anchor that caught the textual-eq
/// asymmetry BEFORE any shipped consumer) is recorded in
/// `docs/tasks/RULE-SPAN-VALUE-CONSTRAINT.md`.
fn compare_values(lhs: &str, op: super::predicate_expr::CompareOp, rhs: &str) -> bool {
    use super::predicate_expr::CompareOp;
    if let (Ok(l), Ok(r)) = (lhs.parse::<i64>(), rhs.parse::<i64>()) {
        match op {
            CompareOp::Eq => l == r,
            CompareOp::Ne => l != r,
            CompareOp::Lt => l < r,
            CompareOp::Le => l <= r,
            CompareOp::Gt => l > r,
            CompareOp::Ge => l >= r,
        }
    } else {
        compare_predicate_values(lhs, op, rhs)
    }
}

/// `RULE-SPAN-VALUE-CONSTRAINT.3`: compare two operands by Unicode CODE POINT. Each names one character: itself, or a
/// spelling that the grammar's `@character_spellings` table reads ([`character_spellings::code_point`]). `None` when one
/// of them names no character: the caller treats that as INAPPLICABLE (non-blocking), the convention `value_compare`
/// follows on a malformed shape.
fn compare_codepoints(
    spellings: &[CharacterSpelling],
    lhs: &str,
    op: super::predicate_expr::CompareOp,
    rhs: &str,
) -> Option<bool> {
    use super::predicate_expr::CompareOp;
    let left = character_spellings::code_point(spellings, lhs)?;
    let right = character_spellings::code_point(spellings, rhs)?;
    Some(match op {
        CompareOp::Eq => left == right,
        CompareOp::Ne => left != right,
        CompareOp::Lt => left < right,
        CompareOp::Le => left <= right,
        CompareOp::Gt => left > right,
        CompareOp::Ge => left >= right,
    })
}

/// ENGINE-UNIVERSAL-SERVICES.109: shared with the stimuli generator's name-gate planner, so the
/// generation-side reading of a fact attribute is the parser's own.
pub(crate) fn semantic_values_match(left: &UnifiedSemanticValue, right: &UnifiedSemanticValue) -> bool {
    match (scalar_text(left), scalar_text(right)) {
        (Some(left_text), Some(right_text)) => left_text == right_text,
        _ => left == right,
    }
}

fn content_kind_name(content: &ParseContent<'_>) -> &'static str {
    match content {
        ParseContent::Terminal(_) => "terminal",
        ParseContent::TransformedTerminal(_) => "transformed_terminal",
        // `Shaped` serializes as "Json" — the diagnostic label keeps the wire
        // name so messages stay stable across the representation migration.
        ParseContent::Shaped(_) => "json",
        ParseContent::Sequence(_) => "sequence",
        ParseContent::Alternative(_) => "alternative",
        ParseContent::Quantified(_, _) => "quantified",
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CompiledSemanticRuntimeAnnotations, FactVisibility, LayoutSensitivity,
        QuantifiedSeparatorPolicy, SemanticFactSpec,
        SemanticLibraryExportSpec, SemanticLibraryImportSpec, SemanticPredicateContentView,
        SemanticPredicatePhase, SemanticPredicateSpec, SemanticRuntimeDirective,
        SemanticRuntimeState, SemanticRuntimeValue, SemanticScopeKind,
        compile_default_profile, compile_layout_sensitivity, compile_layout_whitespace, compile_profile_aliases,
        compile_profile_includes, profile_included_for, read_with_profile_inclusion,
        LayoutWhitespace,
        compile_quantified_separators, compile_rule_semantic_runtime_directives,
        compile_semantic_runtime_annotations, compare_codepoints,
        parse_semantic_runtime_directive,
        parse_semantic_runtime_directives,
    };
    use crate::ast_pipeline::predicate_expr::CompareOp;
    use std::collections::HashMap;
    use crate::ast_pipeline::{
        Annotations, ParseContent, ParseNode, SemanticAnnotation, UnifiedSemanticAST,
        UnifiedSemanticValue,
    };

    /// `RULE-SPAN-VALUE-CONSTRAINT.3`, `ENGINE-UNIVERSAL-SERVICES.161`: the order is the code points', and which text
    /// names which character is the table's to say.
    #[test]
    fn compare_codepoints_orders_by_the_character_that_a_text_names() {
        let table = crate::ast_pipeline::character_spellings::tests::table(
            r#"[{ open: "%(", close: ")", base: 16 }, { open: "%bel", value: 7 }]"#,
        )
        .expect("a table");
        for (lhs, op, rhs, wanted) in [
            ("z", CompareOp::Le, "a", Some(false)),
            ("a", CompareOp::Le, "z", Some(true)),
            ("%(100)", CompareOp::Gt, "%(FF)", Some(true)), // `1` sorts before `F`, 256 after 255
            ("%(41)", CompareOp::Eq, "A", Some(true)),
            ("%bel", CompareOp::Ne, "%(07)", Some(false)),
            ("%()", CompareOp::Lt, "z", None),
            ("\\a", CompareOp::Eq, "a", None),
        ] {
            assert_eq!(compare_codepoints(&table, lhs, op, rhs), wanted, "{lhs} {op} {rhs}");
        }
        assert_eq!(compare_codepoints(&[], "%bel", CompareOp::Eq, "%bel"), None, "no table, no spelling");
    }

    fn structured_named(
        name: &str,
        canonical: &str,
        value: UnifiedSemanticValue,
    ) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: name.to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: canonical.to_string(),
                value,
            },
        }
    }

    #[test]
    fn latest_fact_attribute_equals_reads_the_nearest_standing_fact() {
        // ENGINE-UNIVERSAL-SERVICES.108. Three headers of one kind; the latest governs;
        // a header emitted in a rolled-back branch does not stand; no fact is false.
        fn header(defaults: &str) -> SemanticFactSpec {
            SemanticFactSpec {
                kind: "ansi_port_header".to_string(),
                name: SemanticRuntimeValue::Identifier("header".to_string()),
                attributes: vec![UnifiedSemanticProperty {
                    key: "defaults".to_string(),
                    value: UnifiedSemanticValue::Identifier(defaults.to_string()),
                }],
            }
        }
        let query = SemanticPredicateSpec {
            name: "latest_fact_attribute_equals".to_string(),
            args: vec![
                UnifiedSemanticValue::Identifier("ansi_port_header".to_string()),
                UnifiedSemanticValue::Identifier("defaults".to_string()),
                UnifiedSemanticValue::Identifier("yes".to_string()),
            ],
            phase: SemanticPredicatePhase::Post,
            view: SemanticPredicateContentView::Raw,
        };
        let mut state = SemanticRuntimeState::new();
        assert_eq!(state.evaluate_predicate(&query), Some(false), "no fact of the kind => false");
        state.emit_fact(header("yes"));
        assert_eq!(state.evaluate_predicate(&query), Some(true), "the only header admits defaults");
        state.emit_fact(header("no"));
        assert_eq!(state.evaluate_predicate(&query), Some(false), "the LATEST header refuses defaults");
        let before_branch = state.checkpoint();
        state.emit_fact(header("yes"));
        assert_eq!(state.evaluate_predicate(&query), Some(true), "inside the branch the newest header admits");
        state.rollback_to(before_branch);
        assert_eq!(state.evaluate_predicate(&query), Some(false), "a rolled-back header does not stand: the `no` header is latest again");
        state.emit_fact(header("yes"));
        assert_eq!(state.evaluate_predicate(&query), Some(true));
        // The existence family still sees every header, which is why it cannot answer this question.
        let any_no = SemanticPredicateSpec {
            name: "fact_attribute_equals".to_string(),
            args: vec![
                UnifiedSemanticValue::Identifier("ansi_port_header".to_string()),
                UnifiedSemanticValue::Identifier("header".to_string()),
                UnifiedSemanticValue::Identifier("defaults".to_string()),
                UnifiedSemanticValue::Identifier("no".to_string()),
            ],
            phase: SemanticPredicatePhase::Post,
            view: SemanticPredicateContentView::Raw,
        };
        assert_eq!(state.evaluate_predicate(&any_no), Some(true));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: the existence family under `visibility: lexical`.
    /// A fact emitted into a region that then CLOSED is invisible from outside it, a sibling
    /// region at the same depth cannot see it, a root-level fact is visible everywhere, a
    /// rolled-back region takes its facts with it — and a `store` kind under the identical
    /// sequence of events keeps the pre-`.89` store-wide answers (the control).
    #[test]
    fn lexical_visibility_confines_facts_to_open_scopes() {
        fn fact(kind: &str, name: &str, family: &str) -> SemanticFactSpec {
            SemanticFactSpec {
                kind: kind.to_string(),
                name: SemanticRuntimeValue::Identifier(name.to_string()),
                attributes: vec![UnifiedSemanticProperty {
                    key: "family".to_string(),
                    value: UnifiedSemanticValue::Identifier(family.to_string()),
                }],
            }
        }
        fn query(name: &str, args: &[&str]) -> SemanticPredicateSpec {
            SemanticPredicateSpec {
                name: name.to_string(),
                args: args
                    .iter()
                    .map(|a| UnifiedSemanticValue::Identifier((*a).to_string()))
                    .collect(),
                phase: SemanticPredicatePhase::Post,
                view: SemanticPredicateContentView::Raw,
            }
        }
        let region = || SemanticScopeSpec {
            kind: SemanticScopeKind::Custom("region".to_string()),
            name: None,
        };
        let close_region = SemanticCloseScopeSpec {
            kind: Some(SemanticScopeKind::Custom("region".to_string())),
            name: None,
        };
        // Two kinds, one sequence of events: `lx` is lexical, `st` is the store-wide control.
        let mut state = SemanticRuntimeState::new();
        state.set_lexical_fact_kinds(["LX"]); // the declared spelling; keys are lower-cased
        assert!(state.lexical_fact_kinds().contains("lx"));

        // A root-level fact is visible from every depth (the root is always on the chain).
        state.emit_fact(fact("lx", "root_name", "r"));
        state.emit_fact(fact("st", "root_name", "r"));
        state.open_scope(region());
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "root_name"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["st", "root_name"])), Some(true));

        // Inside the region: emitted here, visible here — every arm of the family agrees.
        state.emit_fact(fact("lx", "inner", "i"));
        state.emit_fact(fact("st", "inner", "i"));
        for kind in ["lx", "st"] {
            assert_eq!(state.evaluate_predicate(&query("has_fact", &[kind, "inner"])), Some(true), "{kind}");
            assert_eq!(state.evaluate_predicate(&query("lacks_fact", &[kind, "inner"])), Some(false), "{kind}");
            assert_eq!(
                state.evaluate_predicate(&query("has_fact_in_current_scope", &[kind, "inner"])),
                Some(true),
                "{kind}"
            );
            assert_eq!(
                state.evaluate_predicate(&query("has_fact_attribute", &[kind, "inner", "family"])),
                Some(true),
                "{kind}"
            );
            assert_eq!(
                state.evaluate_predicate(&query("fact_attribute_equals", &[kind, "inner", "family", "i"])),
                Some(true),
                "{kind}"
            );
            assert_eq!(
                state.evaluate_predicate(&query("lacks_fact_attribute_equals", &[kind, "inner", "family", "i"])),
                Some(false),
                "{kind}"
            );
            assert_eq!(
                state.evaluate_predicate(&query("latest_fact_attribute_equals", &[kind, "family", "i"])),
                Some(true),
                "{kind}"
            );
            assert_eq!(state.evaluate_predicate(&query("fact_count_at_least", &[kind, "2"])), Some(true), "{kind}");
        }

        // The region closes: the lexical fact vanishes from every arm, the store fact stays.
        assert!(state.close_scope(&close_region));
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "inner"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("lacks_fact", &["lx", "inner"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("has_fact_in_current_scope", &["lx", "inner"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("has_fact_attribute", &["lx", "inner", "family"])), Some(false));
        assert_eq!(
            state.evaluate_predicate(&query("fact_attribute_equals", &["lx", "inner", "family", "i"])),
            Some(false)
        );
        assert_eq!(
            state.evaluate_predicate(&query("lacks_fact_attribute_equals", &["lx", "inner", "family", "i"])),
            Some(true)
        );
        // The latest VISIBLE lexical fact is the root one again. The store kind agrees here for a
        // different reason — `.108`'s "at any depth up to the current one" is a DEPTH filter, so at
        // depth 0 the closed region's depth-1 header is out of range too; the two readings part ways
        // in the sibling region below, where the depth is 1 again.
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["lx", "family", "r"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["lx", "family", "i"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["st", "family", "r"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["st", "family", "i"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("fact_count_at_least", &["lx", "2"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("fact_count_at_least", &["lx", "1"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("fact_count_at_least", &["st", "2"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["st", "inner"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("has_fact_in_current_scope", &["st", "inner"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "root_name"])), Some(true));

        // A SIBLING region at the same depth: the closed sibling's lexical fact is not visible
        // (the depth-keyed reading would have found it — that reading is the store kind's).
        state.open_scope(region());
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "inner"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("has_fact_in_current_scope", &["lx", "inner"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("has_fact_in_current_scope", &["st", "inner"])), Some(true));
        // At depth 1 the closed sibling's header is in the store kind's depth range again — and the
        // lexical kind still refuses it, which is the whole difference between the two readings.
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["st", "family", "i"])), Some(true));
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["lx", "family", "i"])), Some(false));
        assert_eq!(state.evaluate_predicate(&query("latest_fact_attribute_equals", &["lx", "family", "r"])), Some(true));

        // A rolled-back region takes its lexical fact with it; a rollback that RE-OPENS a region
        // restores visibility (the chain trail is what the query reads).
        let before_emit = state.checkpoint();
        state.emit_fact(fact("lx", "spec", "s"));
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "spec"])), Some(true));
        state.rollback_to(before_emit);
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "spec"])), Some(false));
        state.emit_fact(fact("lx", "kept", "k"));
        let inside = state.checkpoint();
        assert!(state.close_scope(&close_region));
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "kept"])), Some(false));
        state.rollback_to(inside);
        assert_eq!(state.evaluate_predicate(&query("has_fact", &["lx", "kept"])), Some(true));

        // The lexical set is grammar-constant: the in-place per-parse reset keeps it.
        state.reset_for_new_parse(&HashMap::new());
        assert!(state.lexical_fact_kinds().contains("lx"));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: a state with NO lexical kinds is the pre-`.89` state —
    /// the `is_empty` fast path — and the compiled registry derives the set from the declarations.
    #[test]
    fn lexical_fact_kinds_derive_from_the_declared_visibility() {
        let mut compiled = CompiledSemanticRuntimeAnnotations::default();
        compiled.fact_kinds.insert(
            "region_name".to_string(),
            FactKindDecl {
                name: "Region_Name".to_string(),
                visibility: FactVisibility::Lexical,
                ..FactKindDecl::default()
            },
        );
        compiled.fact_kinds.insert(
            "type_name".to_string(),
            FactKindDecl {
                name: "type_name".to_string(),
                ..FactKindDecl::default()
            },
        );
        let lexical = compiled.lexical_fact_kinds();
        assert_eq!(lexical.len(), 1);
        assert!(lexical.contains("region_name"), "lower-cased, the index's normalisation");
        let state = SemanticRuntimeState::new();
        assert!(state.lexical_fact_kinds().is_empty());
        assert!(!state.kind_is_lexical("region_name"));
        let mut seeded = SemanticRuntimeState::new();
        seeded.set_lexical_fact_kinds(compiled.lexical_fact_kinds());
        assert!(seeded.kind_is_lexical("REGION_NAME"));
        assert!(!seeded.kind_is_lexical("type_name"));
    }

    #[test]
    fn parses_open_scope_and_emit_fact_runtime_directives() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: $1 }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::RuleReference("$1".to_string()),
                },
            ]),
        );
        let emit_fact = structured_named(
            "emit_fact",
            "{ kind: typedef, name: $2, declared_in: current_scope }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::RuleReference("$2".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "declared_in".to_string(),
                    value: UnifiedSemanticValue::Identifier("current_scope".to_string()),
                },
            ]),
        );

        let parsed_scope =
            parse_semantic_runtime_directive(&open_scope).expect("open_scope should parse");
        assert!(matches!(
            parsed_scope,
            Some(SemanticRuntimeDirective::OpenScope(ref spec))
                if spec.kind == SemanticScopeKind::named("package")
                    && spec.name == Some(SemanticRuntimeValue::RuleReference("$1".to_string()))
        ));

        let parsed_fact =
            parse_semantic_runtime_directive(&emit_fact).expect("emit_fact should parse");
        assert!(matches!(
            parsed_fact,
            Some(SemanticRuntimeDirective::EmitFact(ref spec))
                if spec.kind == "typedef"
                    && spec.name == SemanticRuntimeValue::RuleReference("$2".to_string())
                    && spec.attributes.iter().any(|property| property.key == "declared_in")
        ));
    }

    #[test]
    fn parses_predicate_runtime_directive() {
        let predicate = structured_named(
            "predicate",
            "{ name: is_block_declaration_start, args: [$1, lhs] }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier(
                        "is_block_declaration_start".to_string(),
                    ),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "args".to_string(),
                    value: UnifiedSemanticValue::Array(vec![
                        UnifiedSemanticValue::RuleReference("$1".to_string()),
                        UnifiedSemanticValue::Identifier("lhs".to_string()),
                    ]),
                },
            ]),
        );

        let parsed = parse_semantic_runtime_directive(&predicate).expect("predicate should parse");
        assert_eq!(
            parsed,
            Some(SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                name: "is_block_declaration_start".to_string(),
                args: vec![
                    UnifiedSemanticValue::RuleReference("$1".to_string()),
                    UnifiedSemanticValue::Identifier("lhs".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }))
        );
    }

    #[test]
    fn parses_predicate_runtime_directive_with_explicit_phase_and_view() {
        let predicate = structured_named(
            "predicate",
            "{ name: current_scope_is, args: [package], phase: post, view: shaped }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("current_scope_is".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "args".to_string(),
                    value: UnifiedSemanticValue::Array(vec![UnifiedSemanticValue::Identifier(
                        "package".to_string(),
                    )]),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "phase".to_string(),
                    value: UnifiedSemanticValue::Identifier("post".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "view".to_string(),
                    value: UnifiedSemanticValue::Identifier("shaped".to_string()),
                },
            ]),
        );

        let parsed = parse_semantic_runtime_directive(&predicate).expect("predicate should parse");
        assert_eq!(
            parsed,
            Some(SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                name: "current_scope_is".to_string(),
                args: vec![UnifiedSemanticValue::Identifier("package".to_string())],
                phase: SemanticPredicatePhase::Post,
                view: SemanticPredicateContentView::Shaped,
            }))
        );
    }

    // `SV-EXH-PROOF.3.3.4.a` MVP-0 directive-parser tests for the
    // parser-agnostic `@export_to_library` / `@import_from_library` directives.

    #[test]
    fn parses_export_to_library_runtime_directive() {
        let export = structured_named(
            "export_to_library",
            "{ kind: package, name_from: $body }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name_from".to_string(),
                    value: UnifiedSemanticValue::RuleReference("$body".to_string()),
                },
            ]),
        );

        let parsed =
            parse_semantic_runtime_directive(&export).expect("export_to_library should parse");
        assert_eq!(
            parsed,
            Some(SemanticRuntimeDirective::ExportToLibrary(
                SemanticLibraryExportSpec {
                    kind: "package".to_string(),
                    name: SemanticRuntimeValue::RuleReference("$body".to_string()),
                }
            ))
        );
        // Classifier coverage: not a predicate, not a generic effect.
        let directive = match parsed.as_ref().unwrap() {
            d @ SemanticRuntimeDirective::ExportToLibrary(_) => d,
            other => panic!("unexpected variant: {:?}", other),
        };
        assert!(directive.is_library_export());
        assert!(!directive.is_library_import());
        assert!(!directive.is_effect());
        assert!(directive.predicate_phase().is_none());
    }

    #[test]
    fn parses_import_from_library_runtime_directive() {
        let import = structured_named(
            "import_from_library",
            "{ kind: package, name_from: $package_identifier.body }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name_from".to_string(),
                    value: UnifiedSemanticValue::RuleReference(
                        "$package_identifier.body".to_string(),
                    ),
                },
            ]),
        );

        let parsed =
            parse_semantic_runtime_directive(&import).expect("import_from_library should parse");
        assert_eq!(
            parsed,
            Some(SemanticRuntimeDirective::ImportFromLibrary(
                SemanticLibraryImportSpec {
                    kind: "package".to_string(),
                    name: SemanticRuntimeValue::RuleReference(
                        "$package_identifier.body".to_string()
                    ),
                }
            ))
        );
        let directive = parsed.as_ref().unwrap();
        assert!(directive.is_library_import());
        assert!(!directive.is_library_export());
        assert!(!directive.is_pre_predicate());
    }

    #[test]
    fn library_directive_rejects_unknown_field() {
        let export = structured_named(
            "export_to_library",
            "{ kind: package, name_from: $body, attributes: {} }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name_from".to_string(),
                    value: UnifiedSemanticValue::RuleReference("$body".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "attributes".to_string(),
                    value: UnifiedSemanticValue::Object(Vec::new()),
                },
            ]),
        );

        let err = parse_semantic_runtime_directive(&export)
            .expect_err("unknown field should cause an error");
        assert!(err.contains("rejects unknown field"));
        assert!(err.contains("attributes"));
    }

    #[test]
    fn library_directive_requires_kind() {
        let export = structured_named(
            "export_to_library",
            "{ name_from: $body }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name_from".to_string(),
                    value: UnifiedSemanticValue::RuleReference("$body".to_string()),
                },
            ]),
        );

        let err = parse_semantic_runtime_directive(&export)
            .expect_err("missing kind should cause an error");
        assert!(err.contains("requires a non-empty 'kind' field"));
    }

    #[test]
    fn library_directive_requires_name_from() {
        let import = structured_named(
            "import_from_library",
            "{ kind: package }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
            ]),
        );

        let err = parse_semantic_runtime_directive(&import)
            .expect_err("missing name_from should cause an error");
        assert!(err.contains("requires a 'name_from' field"));
    }

    #[test]
    fn compiled_library_directives_register_under_their_rule() {
        // The compiler should route the new directives through
        // `directives_by_rule` so the generator's `library_imports_for_rule`
        // and `library_exports_for_rule` iterators find them. We test via the
        // compile entry point (which the generator uses) to lock the shape.
        let import = structured_named(
            "import_from_library",
            "{ kind: package, name_from: $package_identifier.body }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name_from".to_string(),
                    value: UnifiedSemanticValue::RuleReference(
                        "$package_identifier.body".to_string(),
                    ),
                },
            ]),
        );
        let directives = compile_rule_semantic_runtime_directives(
            "package_import_item",
            std::iter::once(&import),
        )
        .expect("compile should succeed");
        let mut by_rule = std::collections::HashMap::new();
        by_rule.insert("package_import_item".to_string(), directives);
        let compiled = CompiledSemanticRuntimeAnnotations::from_rule_directives(by_rule);

        let imports: Vec<&SemanticRuntimeDirective> = compiled
            .library_imports_for_rule("package_import_item")
            .collect();
        assert_eq!(imports.len(), 1);
        assert!(imports[0].is_library_import());

        // Sanity: an unrelated rule has no library imports.
        assert_eq!(
            compiled.library_imports_for_rule("some_other_rule").count(),
            0
        );
        // Library directives must not leak into the predicate/effect lanes.
        assert_eq!(
            compiled
                .pre_predicates_for_rule("package_import_item")
                .count(),
            0
        );
        assert_eq!(
            compiled
                .effect_directives_for_rule("package_import_item")
                .count(),
            0
        );
    }

    #[test]
    fn built_in_predicates_query_current_scope_and_facts() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: top_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("top_pkg".to_string()),
                },
            ]),
        );
        let emit_fact = structured_named(
            "emit_fact",
            "{ kind: typedef, name: my_type, declaration_family: typedef }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("my_type".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "declaration_family".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
            ]),
        );

        let open_directive = parse_semantic_runtime_directive(&open_scope)
            .expect("open_scope should parse")
            .expect("directive should be present");
        let fact_directive = parse_semantic_runtime_directive(&emit_fact)
            .expect("emit_fact should parse")
            .expect("directive should be present");

        let mut state = SemanticRuntimeState::new();
        assert!(state.apply_directive(&open_directive));
        assert!(state.apply_directive(&fact_directive));

        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "current_scope_is".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("package".to_string()),
                    UnifiedSemanticValue::Identifier("top_pkg".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "current_scope_is".to_string(),
                args: vec![UnifiedSemanticValue::Identifier("class".to_string())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(false)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "lacks_fact".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("missing_type".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact_in_current_scope".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact_attribute".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                    UnifiedSemanticValue::Identifier("declaration_family".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "fact_attribute_equals".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                    UnifiedSemanticValue::Identifier("declaration_family".to_string()),
                    UnifiedSemanticValue::String("typedef".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "lacks_fact_attribute_equals".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                    UnifiedSemanticValue::Identifier("declaration_family".to_string()),
                    UnifiedSemanticValue::String("class".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "scope_depth_at_least".to_string(),
                args: vec![UnifiedSemanticValue::Number("1".to_string())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.133`: the counting pair. The count is of the OPEN scopes of
    /// one kind: a scope of another kind between them does not count, a closed scope does not
    /// count (scopes side by side never add up), and the two predicates are complements. A
    /// missing bound or a bound that is no number is `None`, undetermined.
    #[test]
    fn scope_kind_depth_predicates_count_the_open_scopes_of_a_kind() {
        fn probe(state: &SemanticRuntimeState, name: &str, kind: &str, bound: &str) -> Option<bool> {
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: name.to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier(kind.to_string()),
                    UnifiedSemanticValue::Number(bound.to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            })
        }
        let group = || SemanticScopeSpec {
            kind: SemanticScopeKind::Custom("group".to_string()),
            name: None,
        };
        let close_group = SemanticCloseScopeSpec {
            kind: Some(SemanticScopeKind::Custom("group".to_string())),
            name: None,
        };
        let mut state = SemanticRuntimeState::new();

        // No group open.
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "group", "0"), Some(true));
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "group", "1"), Some(false));
        assert_eq!(probe(&state, "scope_kind_depth_below", "group", "1"), Some(true));

        // Two groups open, with a scope of another kind between them: it does not count.
        state.open_scope(group());
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("block"),
            name: None,
        });
        state.open_scope(group());
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "group", "2"), Some(true));
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "group", "3"), Some(false));
        assert_eq!(probe(&state, "scope_kind_depth_below", "group", "2"), Some(false));
        assert_eq!(probe(&state, "scope_kind_depth_below", "group", "3"), Some(true));
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "block", "1"), Some(true));
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "block", "2"), Some(false));

        // The inner group closes and another opens beside it: still two, never three.
        assert!(state.close_scope(&close_group));
        assert_eq!(probe(&state, "scope_kind_depth_below", "group", "2"), Some(true));
        state.open_scope(group());
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "group", "2"), Some(true));
        assert_eq!(probe(&state, "scope_kind_depth_at_least", "group", "3"), Some(false));

        // Everything closed: back to none.
        assert!(state.close_scope(&close_group));
        assert!(state.close_scope(&SemanticCloseScopeSpec {
            kind: Some(SemanticScopeKind::named("block")),
            name: None,
        }));
        assert!(state.close_scope(&close_group));
        assert_eq!(probe(&state, "scope_kind_depth_below", "group", "1"), Some(true));

        // A limit that refuses a rule is kept with its place, the furthest one; any other refused predicate is not.
        let below = |kind: &str, bound: &str| {
            SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                name: "scope_kind_depth_below".to_string(),
                args: vec![UnifiedSemanticValue::Identifier(kind.to_string()), UnifiedSemanticValue::Identifier(bound.to_string())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            })
        };
        let mut fresh = SemanticRuntimeState::new();
        fresh.open_scope(group());
        fresh.note_refused_pre_predicate(&below("group", "1"), 9);
        assert_eq!(fresh.nesting_limit_met(), None, "nothing was asked");
        for (position, kept) in [(4, 4), (7, 7), (5, 7)] {
            assert_eq!(fresh.evaluate_directive_predicate(&below("group", "1")), Some(false));
            fresh.note_refused_pre_predicate(&below("group", "1"), position);
            let met = fresh.nesting_limit_met().expect("a limit refused");
            assert_eq!((met.position, met.scope_kind.as_str(), met.bound.as_str()), (kept, "group", "1"));
        }
        assert_eq!(fresh.evaluate_directive_predicate(&below("group", "2")), Some(true));
        fresh.note_refused_pre_predicate(&below("group", "2"), 20);
        assert_eq!(fresh.nesting_limit_met().map(|met| met.position), Some(7), "this one answered yes");

        // Malformed: no bound, or a bound that is no number.
        for name in ["scope_kind_depth_at_least", "scope_kind_depth_below"] {
            assert_eq!(
                state.evaluate_predicate(&SemanticPredicateSpec {
                    name: name.to_string(),
                    args: vec![UnifiedSemanticValue::Identifier("group".to_string())],
                    phase: SemanticPredicatePhase::Pre,
                    view: SemanticPredicateContentView::Raw,
                }),
                None
            );
            assert_eq!(probe(&state, name, "group", "many"), None);
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: a state fed by a word of events, one letter each: `t` emits a thing, `(`, `|`
    /// and `)` the three markers of a numbering region, `?` a marker of no meaning.
    fn numbered(events: &str) -> SemanticRuntimeState {
        let mut state = SemanticRuntimeState::new();
        numbered_on(&mut state, events);
        state
    }

    fn numbered_on(state: &mut SemanticRuntimeState, events: &str) {
        for event in events.chars() {
            let (kind, name) = match event {
                't' => ("thing", "t"),
                '(' => ("numbering", "open"),
                '|' => ("numbering", "next"),
                ')' => ("numbering", "close"),
                _ => ("numbering", "elsewhere"),
            };
            state.emit_fact(SemanticFactSpec {
                kind: kind.to_string(),
                name: SemanticRuntimeValue::Identifier(name.to_string()),
                attributes: Vec::new(),
            });
        }
    }

    fn number_question(name: &str, args: &[&str], phase: SemanticPredicatePhase) -> SemanticPredicateSpec {
        SemanticPredicateSpec {
            name: name.to_string(),
            args: args
                .iter()
                .map(|argument| UnifiedSemanticValue::Identifier(argument.to_string()))
                .collect(),
            phase,
            view: SemanticPredicateContentView::Raw,
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: the number in force, event by event. With no region it is the count; the
    /// alternatives of a region number alike; what follows a region goes on from its highest; regions nest.
    #[test]
    fn fact_number_restarts_at_each_alternative_of_a_region() {
        for (events, number) in [
            ("", 0),
            ("tt", 2),
            ("(", 0),
            ("(t|", 0),
            ("(t|t", 1),
            ("(t|t)", 1),
            ("(tt|t", 1),
            ("(tt|t)", 2),
            ("(t|tt)", 2),
            ("(tt|t)t", 3),
            ("t(t|t)t", 3),
            ("t(tt||t", 2),
            ("t(tt||t)", 3),
            ("(t(t|tt)|t", 1),
            ("(t(t|tt)|t)", 3),
            ("(t(t|tt)|t)t", 4),
            ("(tt)(t|t)t", 4),
            // A marker with no region open, and one of no meaning, move nothing.
            ("t|t)t", 3),
            ("(t?|t)", 1),
        ] {
            let state = numbered(events);
            assert_eq!(state.fact_number("thing", Some("numbering")), number, "{events:?}");
            let things = events.matches('t').count();
            assert_eq!(state.fact_number("thing", None), things, "no region kind is the count: {events:?}");
            assert_eq!(state.fact_number("thing", Some("no_such_kind")), things, "{events:?}");
            for (minimum, holds) in [(number, true), (number + 1, false)] {
                let question =
                    number_question("fact_number_at_least", &["thing", &minimum.to_string(), "numbering"], SemanticPredicatePhase::Post);
                assert_eq!(state.evaluate_predicate(&question), Some(holds), "{events:?} at least {minimum}");
            }
        }
        // A kind is matched without its case, as every question about a kind matches it.
        assert_eq!(numbered("(t|t").fact_number("Thing", Some("NUMBERING")), 1);
        // Malformed: no minimum, or a minimum that is no number, is undetermined.
        for args in [&["thing"][..], &["thing", "many", "numbering"][..]] {
            let question = number_question("fact_number_at_least", args, SemanticPredicatePhase::Post);
            assert_eq!(numbered("t").evaluate_predicate(&question), None);
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: the number is derived from the facts, so an abandoned reading takes its
    /// markers and its things with it, and a replayed one brings them back.
    #[test]
    fn fact_number_rolls_back_and_is_replayed_with_the_facts() {
        let mut state = numbered("t(t");
        let checkpoint = state.checkpoint();
        numbered_on(&mut state, "t|t(t|");
        assert_eq!(state.fact_number("thing", Some("numbering")), 2);
        let delta = state.extract_delta_since(&checkpoint);
        state.rollback_to(checkpoint);
        assert_eq!(state.fact_number("thing", Some("numbering")), 2, "t, then t in the first alternative");
        numbered_on(&mut state, "|");
        assert_eq!(state.fact_number("thing", Some("numbering")), 1, "back to the number the region opened at");

        let mut replayed = numbered("t(t");
        replayed.apply_delta(delta);
        assert_eq!(replayed.fact_number("thing", Some("numbering")), 2, "the inner region's second alternative");
        numbered_on(&mut replayed, "tt))");
        assert_eq!(replayed.fact_number("thing", Some("numbering")), 4);
    }

    /// `MEMO-STORE-SOUNDNESS.5`: a delta taken with no scope open and replayed inside one takes its place there. Its
    /// fact belongs to the scope innermost now and ends with it; a scope it left open stands above the open ones; a
    /// scope it opened and closed stays closed and has the innermost scope as its parent.
    #[test]
    fn a_delta_replayed_under_other_scopes_is_relative_to_them() {
        let scope = |kind: &str| SemanticScopeSpec { kind: SemanticScopeKind::Custom(kind.to_string()), name: None };
        let close = |kind: &str| SemanticCloseScopeSpec { kind: Some(SemanticScopeKind::Custom(kind.to_string())), name: None };
        let fact = |name: &str| SemanticFactSpec {
            kind: "opt".to_string(),
            name: SemanticRuntimeValue::Identifier(name.to_string()),
            attributes: Vec::new(),
        };
        let mut state = SemanticRuntimeState::new();
        let checkpoint = state.checkpoint();
        state.emit_fact(fact("plain"));
        state.open_scope(scope("brief"));
        state.emit_fact(fact("inner"));
        assert!(state.close_scope(&close("brief")));
        state.open_scope(scope("left_open"));
        state.emit_fact(fact("last"));
        let delta = state.extract_delta_since(&checkpoint);
        assert!(!delta.closes_an_outer_scope());
        state.rollback_to(checkpoint);

        state.open_scope(scope("first"));
        state.open_scope(scope("group"));
        let group = state.current_scope_id();
        state.apply_delta(delta);
        assert_eq!(state.scopes.len(), 4, "the global scope, first, group and left_open");
        let ids: Vec<usize> = state.scope_arena.iter().map(|node| node.id.index()).collect();
        assert_eq!(ids, (0..ids.len()).collect::<Vec<_>>(), "a scope's number is its place in the arena");
        let of = |name: &str| {
            state.facts().iter().find(|f| f.name == SemanticRuntimeValue::Identifier(name.to_string())).map(|f| (f.scope_id, f.scope_depth)).unwrap()
        };
        assert_eq!(of("plain"), (group, 2));
        let brief = state.scope_arena.iter().find(|n| n.kind == SemanticScopeKind::Custom("brief".into())).unwrap();
        assert_eq!((brief.parent, brief.closed, brief.depth_when_opened), (Some(group), true, 3));
        assert_eq!(of("inner"), (brief.id, 3));
        assert_eq!(of("last"), (state.current_scope_id(), 3));
        assert!(state.close_scope(&close("left_open")));
        assert_eq!(state.current_scope_id(), group);
        assert!(state.close_scope(&close("group")));
    }

    /// `MEMO-STORE-SOUNDNESS.4` and `.5`: closing a scope that was open before is a dependence on the store, and so is
    /// a close that finds no scope of its kind.
    #[test]
    fn a_close_that_depends_on_the_open_scopes_is_reported() {
        let scope = SemanticScopeSpec { kind: SemanticScopeKind::Custom("group".to_string()), name: None };
        let close = SemanticCloseScopeSpec { kind: Some(SemanticScopeKind::Custom("group".to_string())), name: None };
        let mut state = SemanticRuntimeState::new();
        let before = state.store_dependence();
        assert!(!state.close_scope(&close), "the global scope is not closed");
        assert_eq!(state.store_dependence(), before + 1);
        state.open_scope(scope);
        let checkpoint = state.checkpoint();
        assert!(state.close_scope(&close));
        assert_eq!(state.store_dependence(), before + 1);
        assert!(state.extract_delta_since(&checkpoint).closes_an_outer_scope());
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: "N more from here" is fixed when the obligation is registered and judged at the
    /// end; registering it counts as reading the store, so a memo entry that holds it is stamped.
    #[test]
    fn a_number_counted_from_here_is_fixed_where_it_is_asked_and_judged_at_the_end() {
        for (before, distance, after, holds) in [
            ("", 1, "t", true),
            ("", 1, "", false),
            ("t", 1, "", false),
            ("t", 1, "t", true),
            ("t", 2, "t", false),
            ("", 1, "(t|t)", true),
            ("", 2, "(t|t)", false),
            ("(tt|", 2, ")", true),
            ("(tt|", 3, ")", false),
            ("(tt|", 3, ")t", true),
            ("(t|t)", 1, "t", true),
            ("(t|t)", 2, "t", false),
        ] {
            let mut state = numbered(before);
            let evaluations = state.predicate_evaluations();
            state.enqueue_deferred_obligation(
                number_question(
                    "fact_number_from_here_at_least",
                    &["thing", &distance.to_string(), "numbering"],
                    SemanticPredicatePhase::Final,
                ),
                7,
            );
            assert!(state.predicate_evaluations() > evaluations, "the registration read the store");
            numbered_on(&mut state, after);
            let verdict = state.discharge_deferred_obligations();
            assert_eq!(verdict.is_ok(), holds, "{before:?} +{distance} {after:?}: {verdict:?}");
            if let Err((position, message)) = verdict {
                assert_eq!(position, 7);
                assert!(message.contains("fact_number_at_least"), "{message}");
            }
        }
        // Another question is registered as it is, and reads nothing.
        let mut state = numbered("t");
        let evaluations = state.predicate_evaluations();
        state.enqueue_deferred_obligation(
            number_question("fact_number_at_least", &["thing", "1", "numbering"], SemanticPredicatePhase::Final),
            0,
        );
        assert_eq!(state.predicate_evaluations(), evaluations);
    }

    #[test]
    fn in_scope_kind_predicates_walk_the_active_scope_chain() {
        // `SCOPE-CONTEXT-PREDICATE.1`: the scope-ancestry containment pair,
        // proven in isolation against the exact `\K`-in-lookaround semantics the
        // primitive exists for (the `REGEX-PCRE2-FIDELITY.4.10` consumer):
        // nested-depth TRUE, post-close FALSE (auto-unwind), root-global TRUE,
        // malformed None — and the KEY contrast with innermost-only
        // `current_scope_is`.
        fn probe(state: &SemanticRuntimeState, name: &str, kind: &str) -> Option<bool> {
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: name.to_string(),
                args: vec![UnifiedSemanticValue::Identifier(kind.to_string())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            })
        }
        let lookaround = || SemanticScopeSpec {
            kind: SemanticScopeKind::Custom("lookaround".to_string()),
            name: None,
        };

        let mut state = SemanticRuntimeState::new();

        // At root: not inside a lookaround; always inside the global scope.
        assert_eq!(probe(&state, "in_scope_kind", "lookaround"), Some(false));
        assert_eq!(probe(&state, "not_in_scope_kind", "lookaround"), Some(true));
        assert_eq!(probe(&state, "in_scope_kind", "global"), Some(true));

        // Enter a lookaround scope — the gate flips.
        state.open_scope(lookaround());
        assert_eq!(probe(&state, "in_scope_kind", "lookaround"), Some(true));
        assert_eq!(probe(&state, "not_in_scope_kind", "lookaround"), Some(false));
        assert_eq!(probe(&state, "current_scope_is", "lookaround"), Some(true));

        // Enter a nested BLOCK scope (a plain group nested inside the
        // lookaround). THE KEY CONTRAST — the ancestry walk still sees the
        // enclosing lookaround at depth, but innermost-only `current_scope_is`
        // does NOT. This is exactly the `(?=a(b\Kc))` oracle-REJECT case.
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("block"),
            name: None,
        });
        assert_eq!(probe(&state, "in_scope_kind", "lookaround"), Some(true));
        assert_eq!(probe(&state, "not_in_scope_kind", "lookaround"), Some(false));
        assert_eq!(probe(&state, "current_scope_is", "lookaround"), Some(false));

        // Leave the nested block; still inside the lookaround.
        assert!(state.close_scope(&SemanticCloseScopeSpec {
            kind: Some(SemanticScopeKind::named("block")),
            name: None,
        }));
        assert_eq!(probe(&state, "in_scope_kind", "lookaround"), Some(true));

        // Leave the lookaround — AUTO-UNWIND: the active chain shrinks, so the
        // gate flips back to allow. This is the property the global+monotonic
        // fact predicates (never retracted on close) cannot provide.
        assert!(state.close_scope(&SemanticCloseScopeSpec {
            kind: Some(SemanticScopeKind::Custom("lookaround".to_string())),
            name: None,
        }));
        assert_eq!(probe(&state, "in_scope_kind", "lookaround"), Some(false));
        assert_eq!(probe(&state, "not_in_scope_kind", "lookaround"), Some(true));

        // Malformed / empty kind → None (the `?`-on-malformed convention shared
        // with `current_scope_is`), so a broken payload is non-blocking rather
        // than silently gating.
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "in_scope_kind".to_string(),
                args: vec![],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            None
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "not_in_scope_kind".to_string(),
                args: vec![UnifiedSemanticValue::Identifier(String::new())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            None
        );
    }

    #[test]
    fn built_in_predicates_respect_scope_changes_and_unknowns() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: top_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("top_pkg".to_string()),
                },
            ]),
        );
        let emit_fact = structured_named(
            "emit_fact",
            "{ kind: typedef, name: my_type, declaration_family: typedef }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("my_type".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "declaration_family".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
            ]),
        );
        let close_scope = structured_named(
            "close_scope",
            "{ kind: package, name: top_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("top_pkg".to_string()),
                },
            ]),
        );

        let open_directive = parse_semantic_runtime_directive(&open_scope)
            .expect("open_scope should parse")
            .expect("directive should be present");
        let fact_directive = parse_semantic_runtime_directive(&emit_fact)
            .expect("emit_fact should parse")
            .expect("directive should be present");
        let close_directive = parse_semantic_runtime_directive(&close_scope)
            .expect("close_scope should parse")
            .expect("directive should be present");

        let mut state = SemanticRuntimeState::new();
        assert!(state.apply_directive(&open_directive));
        assert!(state.apply_directive(&fact_directive));
        assert!(state.apply_directive(&close_directive));

        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "current_scope_is".to_string(),
                args: vec![UnifiedSemanticValue::Identifier("global".to_string())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact_in_current_scope".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(false)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact_attribute".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                    UnifiedSemanticValue::Identifier("missing_attribute".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(false)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "fact_attribute_equals".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                    UnifiedSemanticValue::Identifier("declaration_family".to_string()),
                    UnifiedSemanticValue::Identifier("class".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(false)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "lacks_fact".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(false)
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "lacks_fact_attribute_equals".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("my_type".to_string()),
                    UnifiedSemanticValue::Identifier("declaration_family".to_string()),
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(false)
        );
        assert_eq!(
            state.evaluate_directive_predicate(&SemanticRuntimeDirective::Predicate(
                SemanticPredicateSpec {
                    name: "unknown_predicate".to_string(),
                    args: vec![],
                    phase: SemanticPredicatePhase::Pre,
                    view: SemanticPredicateContentView::Raw,
                },
            )),
            None
        );
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "scope_depth_at_least".to_string(),
                args: vec![UnifiedSemanticValue::Identifier("not_a_number".to_string())],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            None
        );
    }

    #[test]
    fn rule_entry_predicate_evaluation_ignores_non_pre_phases() {
        let state = SemanticRuntimeState::new();
        assert_eq!(
            state.evaluate_directive_predicate(&SemanticRuntimeDirective::Predicate(
                SemanticPredicateSpec {
                    name: "current_scope_is".to_string(),
                    args: vec![UnifiedSemanticValue::Identifier("global".to_string())],
                    phase: SemanticPredicatePhase::Branch,
                    view: SemanticPredicateContentView::Raw,
                },
            )),
            None
        );
        assert_eq!(
            state.evaluate_directive_predicate(&SemanticRuntimeDirective::Predicate(
                SemanticPredicateSpec {
                    name: "current_scope_is".to_string(),
                    args: vec![UnifiedSemanticValue::Identifier("global".to_string())],
                    phase: SemanticPredicatePhase::Post,
                    view: SemanticPredicateContentView::Shaped,
                },
            )),
            None
        );
    }

    #[test]
    fn runtime_state_tracks_scope_stack_and_facts() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: top_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("top_pkg".to_string()),
                },
            ]),
        );
        let emit_fact = structured_named(
            "emit_fact",
            "{ kind: typedef, name: my_type }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("my_type".to_string()),
                },
            ]),
        );
        let close_scope = structured_named(
            "close_scope",
            "{ kind: package, name: top_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("top_pkg".to_string()),
                },
            ]),
        );

        let mut state = SemanticRuntimeState::new();
        let open_directive = parse_semantic_runtime_directive(&open_scope)
            .expect("open_scope should parse")
            .expect("directive should be present");
        let fact_directive = parse_semantic_runtime_directive(&emit_fact)
            .expect("emit_fact should parse")
            .expect("directive should be present");
        let close_directive = parse_semantic_runtime_directive(&close_scope)
            .expect("close_scope should parse")
            .expect("directive should be present");

        assert!(state.apply_directive(&open_directive));
        assert!(state.apply_directive(&fact_directive));
        assert!(state.apply_directive(&close_directive));

        assert_eq!(state.scopes().len(), 1);
        assert_eq!(state.facts().len(), 1);
        assert_eq!(state.facts()[0].kind, "typedef");
        assert_eq!(
            state.facts()[0].name,
            SemanticRuntimeValue::Identifier("my_type".to_string())
        );
        assert_eq!(state.facts()[0].scope_depth, 1);
    }

    #[test]
    fn runtime_state_rolls_back_speculative_changes_to_checkpoint() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: trial_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("trial_pkg".to_string()),
                },
            ]),
        );
        let emit_fact = structured_named(
            "emit_fact",
            "{ kind: typedef, name: transient_type }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("transient_type".to_string()),
                },
            ]),
        );

        let mut state = SemanticRuntimeState::new();
        let checkpoint = state.checkpoint();
        let open_directive = parse_semantic_runtime_directive(&open_scope)
            .expect("open_scope should parse")
            .expect("directive should be present");
        let fact_directive = parse_semantic_runtime_directive(&emit_fact)
            .expect("emit_fact should parse")
            .expect("directive should be present");

        assert!(state.apply_directive(&open_directive));
        assert!(state.apply_directive(&fact_directive));
        assert_eq!(state.scopes().len(), 2);
        assert_eq!(state.facts().len(), 1);

        state.rollback_to(checkpoint);

        assert_eq!(state.scopes().len(), 1);
        assert_eq!(state.facts().len(), 0);
        assert_eq!(state.current_scope().kind, SemanticScopeKind::Global);
    }

    #[test]
    fn runtime_state_commit_keeps_accumulated_changes() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: committed_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("committed_pkg".to_string()),
                },
            ]),
        );

        let mut state = SemanticRuntimeState::new();
        let checkpoint = state.checkpoint();
        let open_directive = parse_semantic_runtime_directive(&open_scope)
            .expect("open_scope should parse")
            .expect("directive should be present");

        assert!(state.apply_directive(&open_directive));
        assert!(state.commit(checkpoint));
        assert_eq!(state.scopes().len(), 2);
        assert_eq!(
            state.current_scope().name,
            Some(SemanticRuntimeValue::Identifier(
                "committed_pkg".to_string()
            ))
        );
    }

    #[test]
    fn transaction_rolls_back_on_drop_without_commit() {
        let open_scope = structured_named(
            "open_scope",
            "{ kind: package, name: dropped_pkg }",
            UnifiedSemanticValue::Object(vec![
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "kind".to_string(),
                    value: UnifiedSemanticValue::Identifier("package".to_string()),
                },
                crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("dropped_pkg".to_string()),
                },
            ]),
        );

        let mut state = SemanticRuntimeState::new();
        let directive = parse_semantic_runtime_directive(&open_scope)
            .expect("open_scope should parse")
            .expect("directive should be present");

        {
            let mut transaction = state.transaction();
            assert!(transaction.apply_directive(&directive));
            assert_eq!(transaction.state().scopes().len(), 2);
        }

        assert_eq!(state.scopes().len(), 1);
        assert_eq!(state.current_scope().kind, SemanticScopeKind::Global);
    }

    #[test]
    fn transaction_apply_annotations_filters_non_runtime_directives() {
        let annotations = vec![
            structured_named(
                "priority",
                "[1, 2]",
                UnifiedSemanticValue::Array(vec![
                    UnifiedSemanticValue::Number("1".to_string()),
                    UnifiedSemanticValue::Number("2".to_string()),
                ]),
            ),
            structured_named(
                "open_scope",
                "{ kind: package, name: batched_pkg }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("package".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("batched_pkg".to_string()),
                    },
                ]),
            ),
            structured_named(
                "emit_fact",
                "{ kind: typedef, name: batched_type }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("batched_type".to_string()),
                    },
                ]),
            ),
        ];

        let directives =
            parse_semantic_runtime_directives(annotations.iter()).expect("directives should parse");
        assert_eq!(directives.len(), 2);

        let mut state = SemanticRuntimeState::new();
        {
            let mut transaction = state.transaction();
            let applied = transaction
                .apply_annotations(annotations.iter())
                .expect("runtime annotations should apply");
            assert_eq!(applied.len(), 2);
            assert!(transaction.commit());
        }

        assert_eq!(state.scopes().len(), 2);
        assert_eq!(state.facts().len(), 1);
        assert_eq!(state.facts()[0].kind, "typedef");
    }

    #[test]
    fn compile_rule_directives_preserves_runtime_order_and_skips_other_annotations() {
        let annotations = vec![
            structured_named(
                "category",
                "\"metadata\"",
                UnifiedSemanticValue::String("metadata".to_string()),
            ),
            structured_named(
                "open_scope",
                "{ kind: package, name: batched_pkg }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("package".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("batched_pkg".to_string()),
                    },
                ]),
            ),
            structured_named(
                "emit_fact",
                "{ kind: typedef, name: batched_type }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("batched_type".to_string()),
                    },
                ]),
            ),
        ];

        let directives =
            compile_rule_semantic_runtime_directives("package_declaration", annotations.iter())
                .expect("runtime directives should compile");

        assert_eq!(directives.len(), 2);
        assert!(matches!(
            directives.first(),
            Some(SemanticRuntimeDirective::OpenScope(_))
        ));
        assert!(matches!(
            directives.get(1),
            Some(SemanticRuntimeDirective::EmitFact(_))
        ));
    }

    #[test]
    fn compile_annotations_groups_runtime_directives_by_rule() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![
                structured_named(
                    "open_scope",
                    "{ kind: package, name: batched_pkg }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("package".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("batched_pkg".to_string()),
                        },
                    ]),
                ),
                structured_named(
                    "emit_fact",
                    "{ kind: typedef, name: batched_type }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("batched_type".to_string()),
                        },
                    ]),
                ),
            ],
        );
        annotations.semantic_annotations.insert(
            "metadata_only_rule".to_string(),
            vec![structured_named(
                "category",
                "\"metadata\"",
                UnifiedSemanticValue::String("metadata".to_string()),
            )],
        );
        annotations.semantic_annotations.insert(
            "function_declaration".to_string(),
            vec![structured_named(
                "predicate",
                "{ name: is_type_reference_start, args: [lhs] }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier(
                            "is_type_reference_start".to_string(),
                        ),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "args".to_string(),
                        value: UnifiedSemanticValue::Array(vec![UnifiedSemanticValue::Identifier(
                            "lhs".to_string(),
                        )]),
                    },
                ]),
            )],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");

        assert_eq!(compiled.len(), 2);
        assert!(compiled.has_rule("package_declaration"));
        assert!(compiled.has_rule("function_declaration"));
        assert!(!compiled.has_rule("metadata_only_rule"));
        assert_eq!(compiled.directives_for_rule("package_declaration").len(), 2);
        assert_eq!(
            compiled.directives_for_rule("function_declaration").len(),
            1
        );
        assert!(compiled.directives_for_rule("missing_rule").is_empty());
        assert!(
            compiled
                .branch_directives_for_rule("missing_rule")
                .is_empty()
        );
    }

    #[test]
    fn compile_annotations_groups_branch_runtime_directives_by_rule_and_branch() {
        let mut annotations = Annotations::default();
        annotations.branch_semantic_annotations.insert(
            "statement_or_decl".to_string(),
            vec![
                vec![structured_named(
                    "predicate",
                    "{ name: content_kind_is, args: [sequence], phase: branch, view: raw }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("content_kind_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("sequence".to_string()),
                            ]),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "phase".to_string(),
                            value: UnifiedSemanticValue::Identifier("branch".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "view".to_string(),
                            value: UnifiedSemanticValue::Identifier("raw".to_string()),
                        },
                    ]),
                )],
                vec![structured_named(
                    "category",
                    "\"metadata\"",
                    UnifiedSemanticValue::String("metadata".to_string()),
                )],
                vec![structured_named(
                    "predicate",
                    "{ name: content_kind_is, args: [terminal], phase: branch, view: raw }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("content_kind_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("terminal".to_string()),
                            ]),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "phase".to_string(),
                            value: UnifiedSemanticValue::Identifier("branch".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "view".to_string(),
                            value: UnifiedSemanticValue::Identifier("raw".to_string()),
                        },
                    ]),
                )],
            ],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");

        assert_eq!(compiled.len(), 1);
        assert!(compiled.has_rule("statement_or_decl"));
        assert_eq!(
            compiled
                .branch_directives_for_rule("statement_or_decl")
                .len(),
            3
        );
        assert_eq!(
            compiled
                .branch_directives_for_rule_branch("statement_or_decl", 0)
                .len(),
            1
        );
        assert_eq!(
            compiled
                .branch_directives_for_rule_branch("statement_or_decl", 1)
                .len(),
            0
        );
        assert_eq!(
            compiled
                .branch_directives_for_rule_branch("statement_or_decl", 2)
                .len(),
            1
        );
        assert_eq!(
            compiled
                .branch_predicates_for_rule_branch("statement_or_decl", 0)
                .count(),
            1
        );
        assert_eq!(
            compiled
                .branch_predicates_for_rule_branch("statement_or_decl", 1)
                .count(),
            0
        );
        assert_eq!(
            compiled
                .branch_predicates_for_rule_branch("statement_or_decl", 2)
                .count(),
            1
        );
    }

    #[test]
    fn branch_effect_directives_accessor_returns_only_effects_and_emit_fires() {
        // INLINE-ACTIONS.2: the runtime data path the generated parser uses for a
        // branch-start action. `branch_effect_directives_for_rule_branch` returns
        // a branch's effect directives (and only those — predicates excluded), and
        // applying one via `SemanticRuntimeState::apply_directive` emits the fact
        // so a later consumer predicate observes it.
        let mut annotations = Annotations::default();
        annotations.branch_semantic_annotations.insert(
            "import_item".to_string(),
            vec![
                // branch 0: a branch-local PREDICATE (steering), not an effect.
                vec![structured_named(
                    "predicate",
                    "{ name: content_kind_is, args: [sequence], phase: branch, view: raw }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("content_kind_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("sequence".to_string()),
                            ]),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "phase".to_string(),
                            value: UnifiedSemanticValue::Identifier("branch".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "view".to_string(),
                            value: UnifiedSemanticValue::Identifier("raw".to_string()),
                        },
                    ]),
                )],
                // branch 1: a branch-start @emit_fact (the ACTION).
                vec![structured_named(
                    "emit_fact",
                    "{ kind: wildcard_open, name: pkg }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("wildcard_open".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("pkg".to_string()),
                        },
                    ]),
                )],
            ],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");

        // The accessor returns ONLY the effect directive, and only for the branch
        // that carries it.
        assert_eq!(
            compiled
                .branch_effect_directives_for_rule_branch("import_item", 0)
                .count(),
            0,
            "branch 0 carries a predicate, not an effect",
        );
        let branch1_effects: Vec<&SemanticRuntimeDirective> = compiled
            .branch_effect_directives_for_rule_branch("import_item", 1)
            .collect();
        assert_eq!(branch1_effects.len(), 1, "branch 1 carries one @emit_fact");
        assert!(branch1_effects[0].is_effect());
        // The predicate view must NOT surface the effect.
        assert_eq!(
            compiled
                .branch_predicates_for_rule_branch("import_item", 1)
                .count(),
            0,
            "an @emit_fact is not a branch predicate",
        );

        // Applying the branch-start effect to the live state emits the fact — the
        // runtime half of what the generated winning-branch loop performs.
        let mut state = SemanticRuntimeState::new();
        assert_eq!(
            state.evaluate_predicate(&count_at_least("wildcard_open", 1)),
            Some(false),
        );
        assert!(state.apply_directive(branch1_effects[0]));
        assert_eq!(
            state.evaluate_predicate(&count_at_least("wildcard_open", 1)),
            Some(true),
            "the branch-start @emit_fact fired, so a consumer predicate now sees it",
        );
    }

    #[test]
    fn compiled_annotations_split_pre_predicates_from_effects() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![
                structured_named(
                    "predicate",
                    "{ name: current_scope_is, args: [global] }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("current_scope_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("global".to_string()),
                            ]),
                        },
                    ]),
                ),
                structured_named(
                    "predicate",
                    "{ name: current_scope_is, args: [package], phase: post, view: shaped }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("current_scope_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("package".to_string()),
                            ]),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "phase".to_string(),
                            value: UnifiedSemanticValue::Identifier("post".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "view".to_string(),
                            value: UnifiedSemanticValue::Identifier("shaped".to_string()),
                        },
                    ]),
                ),
                structured_named(
                    "open_scope",
                    "{ kind: package, name: pkg }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("package".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("pkg".to_string()),
                        },
                    ]),
                ),
            ],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");
        let pre_predicates = compiled
            .pre_predicates_for_rule("package_declaration")
            .collect::<Vec<_>>();
        let effects = compiled
            .effect_directives_for_rule("package_declaration")
            .collect::<Vec<_>>();

        assert_eq!(pre_predicates.len(), 1);
        assert_eq!(effects.len(), 1);
        assert!(matches!(
            pre_predicates[0],
            SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                phase: SemanticPredicatePhase::Pre,
                ..
            })
        ));
        assert!(matches!(effects[0], SemanticRuntimeDirective::OpenScope(_)));
        assert!(compiled.has_post_predicates_for_rule("package_declaration"));
        assert!(!compiled.needs_raw_post_capture_for_rule("package_declaration"));
    }

    #[test]
    fn post_predicates_can_inspect_raw_or_shaped_content_kind() {
        let state = SemanticRuntimeState::new();
        let inner_node = ParseNode {
            rule_name: &"inner",
            content: ParseContent::Terminal("pkg"),
            span: crate::ast_pipeline::Span::new(0, 3),
        };
        let raw_content = ParseContent::Sequence(vec![&inner_node]);
        let shaped_content = ParseContent::TransformedTerminal("pkg".to_string());

        assert_eq!(
            state.evaluate_content_aware_predicate(
                &SemanticPredicateSpec {
                    name: "content_kind_is".to_string(),
                    args: vec![UnifiedSemanticValue::Identifier("sequence".to_string())],
                    phase: SemanticPredicatePhase::Post,
                    view: SemanticPredicateContentView::Raw,
                },
                &raw_content,
                &shaped_content,
            ),
            Some(true)
        );
        assert_eq!(
            state.evaluate_content_aware_predicate(
                &SemanticPredicateSpec {
                    name: "content_kind_is".to_string(),
                    args: vec![UnifiedSemanticValue::Identifier(
                        "transformed_terminal".to_string(),
                    )],
                    phase: SemanticPredicatePhase::Post,
                    view: SemanticPredicateContentView::Shaped,
                },
                &raw_content,
                &shaped_content,
            ),
            Some(true)
        );
        assert_eq!(
            state.evaluate_post_directive_predicate(
                &SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                    name: "content_kind_is".to_string(),
                    args: vec![UnifiedSemanticValue::Identifier("terminal".to_string())],
                    phase: SemanticPredicatePhase::Post,
                    view: SemanticPredicateContentView::Raw,
                }),
                &raw_content,
                &shaped_content,
            ),
            Some(false)
        );
    }

    #[test]
    fn compiled_annotations_expose_branch_predicates_separately() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "statement_or_decl".to_string(),
            vec![
                structured_named(
                    "predicate",
                    "{ name: content_kind_is, args: [sequence], phase: branch, view: raw }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("content_kind_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("sequence".to_string()),
                            ]),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "phase".to_string(),
                            value: UnifiedSemanticValue::Identifier("branch".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "view".to_string(),
                            value: UnifiedSemanticValue::Identifier("raw".to_string()),
                        },
                    ]),
                ),
                structured_named(
                    "predicate",
                    "{ name: current_scope_is, args: [global] }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("current_scope_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("global".to_string()),
                            ]),
                        },
                    ]),
                ),
            ],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");
        let branch_predicates = compiled
            .branch_predicates_for_rule("statement_or_decl")
            .collect::<Vec<_>>();
        let pre_predicates = compiled
            .pre_predicates_for_rule("statement_or_decl")
            .collect::<Vec<_>>();

        assert_eq!(branch_predicates.len(), 1);
        assert_eq!(pre_predicates.len(), 1);
        assert!(matches!(
            branch_predicates[0],
            SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                phase: SemanticPredicatePhase::Branch,
                ..
            })
        ));
    }

    #[test]
    fn compile_annotations_reports_rule_context_for_invalid_runtime_payloads() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![structured_named(
                "open_scope",
                "{ name: broken_pkg }",
                UnifiedSemanticValue::Object(vec![crate::ast_pipeline::UnifiedSemanticProperty {
                    key: "name".to_string(),
                    value: UnifiedSemanticValue::Identifier("broken_pkg".to_string()),
                }]),
            )],
        );

        let err = compile_semantic_runtime_annotations(&annotations)
            .expect_err("invalid runtime payload should fail compilation");

        assert!(err.contains("rule 'package_declaration'"));
        assert!(err.contains("annotation #0"));
        assert!(err.contains("@open_scope"));
    }

    #[test]
    fn compiled_annotation_wrapper_matches_free_function() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![structured_named(
                "emit_fact",
                "{ kind: typedef, name: batched_type }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("batched_type".to_string()),
                    },
                ]),
            )],
        );

        let via_wrapper = CompiledSemanticRuntimeAnnotations::compile(&annotations)
            .expect("wrapper compilation should succeed");
        let via_function = compile_semantic_runtime_annotations(&annotations)
            .expect("free-function compilation should succeed");

        assert_eq!(via_wrapper, via_function);
    }

    #[test]
    fn compiled_annotations_apply_only_requested_rule() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![
                structured_named(
                    "open_scope",
                    "{ kind: package, name: pkg_a }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("package".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("pkg_a".to_string()),
                        },
                    ]),
                ),
                structured_named(
                    "emit_fact",
                    "{ kind: typedef, name: type_a }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("type_a".to_string()),
                        },
                    ]),
                ),
            ],
        );
        annotations.semantic_annotations.insert(
            "function_declaration".to_string(),
            vec![structured_named(
                "emit_fact",
                "{ kind: function, name: fn_b }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("function".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("fn_b".to_string()),
                    },
                ]),
            )],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");
        let mut state = SemanticRuntimeState::new();

        let applied = compiled.apply_to_rule(&mut state, "package_declaration");

        assert_eq!(applied, 2);
        assert_eq!(state.current_scope().kind, SemanticScopeKind::named("package"));
        assert_eq!(state.facts().len(), 1);
        assert_eq!(state.facts()[0].kind, "typedef");
        assert_eq!(
            state.facts()[0].name,
            SemanticRuntimeValue::Identifier("type_a".to_string())
        );
    }

    #[test]
    fn compiled_annotations_missing_rule_is_a_noop() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![structured_named(
                "emit_fact",
                "{ kind: typedef, name: type_a }",
                UnifiedSemanticValue::Object(vec![
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "kind".to_string(),
                        value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                    },
                    crate::ast_pipeline::UnifiedSemanticProperty {
                        key: "name".to_string(),
                        value: UnifiedSemanticValue::Identifier("type_a".to_string()),
                    },
                ]),
            )],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");
        let mut state = SemanticRuntimeState::new();

        let applied = state.apply_compiled_rule(&compiled, "missing_rule");

        assert_eq!(applied, 0);
        assert_eq!(state.scopes().len(), 1);
        assert!(state.facts().is_empty());
    }

    #[test]
    fn transaction_apply_compiled_rule_rolls_back_without_commit() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![
                structured_named(
                    "open_scope",
                    "{ kind: package, name: speculative_pkg }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("package".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("speculative_pkg".to_string()),
                        },
                    ]),
                ),
                structured_named(
                    "predicate",
                    "{ name: current_scope_is, args: [global] }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("current_scope_is".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "args".to_string(),
                            value: UnifiedSemanticValue::Array(vec![
                                UnifiedSemanticValue::Identifier("global".to_string()),
                            ]),
                        },
                    ]),
                ),
                structured_named(
                    "emit_fact",
                    "{ kind: typedef, name: speculative_type }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("speculative_type".to_string()),
                        },
                    ]),
                ),
            ],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");
        let mut state = SemanticRuntimeState::new();

        {
            let mut transaction = state.transaction();
            let applied = transaction.apply_compiled_rule(&compiled, "package_declaration");
            assert_eq!(applied, 2);
            assert_eq!(transaction.state().scopes().len(), 2);
            assert_eq!(transaction.state().facts().len(), 1);
        }

        assert_eq!(state.scopes().len(), 1);
        assert!(state.facts().is_empty());
        assert_eq!(state.current_scope().kind, SemanticScopeKind::Global);
    }

    #[test]
    fn transaction_for_rule_applies_directives_before_commit() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "package_declaration".to_string(),
            vec![
                structured_named(
                    "open_scope",
                    "{ kind: package, name: committed_pkg }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("package".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("committed_pkg".to_string()),
                        },
                    ]),
                ),
                structured_named(
                    "emit_fact",
                    "{ kind: typedef, name: committed_type }",
                    UnifiedSemanticValue::Object(vec![
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "kind".to_string(),
                            value: UnifiedSemanticValue::Identifier("typedef".to_string()),
                        },
                        crate::ast_pipeline::UnifiedSemanticProperty {
                            key: "name".to_string(),
                            value: UnifiedSemanticValue::Identifier("committed_type".to_string()),
                        },
                    ]),
                ),
            ],
        );

        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("compiled semantic runtime annotations should succeed");
        let mut state = SemanticRuntimeState::new();

        {
            let (transaction, applied) =
                state.transaction_for_rule(&compiled, "package_declaration");
            assert_eq!(applied, 2);
            assert_eq!(transaction.state().scopes().len(), 2);
            assert_eq!(transaction.state().facts().len(), 1);
            assert!(transaction.commit());
        }

        assert_eq!(state.current_scope().kind, SemanticScopeKind::named("package"));
        assert_eq!(state.facts().len(), 1);
        assert_eq!(
            state.facts()[0].name,
            SemanticRuntimeValue::Identifier("committed_type".to_string())
        );
    }

    #[test]
    fn transaction_for_rule_missing_rule_is_still_transaction_safe() {
        let compiled = CompiledSemanticRuntimeAnnotations::default();
        let mut state = SemanticRuntimeState::new();

        {
            let (transaction, applied) = state.transaction_for_rule(&compiled, "missing_rule");
            assert_eq!(applied, 0);
            assert_eq!(transaction.state().scopes().len(), 1);
            assert!(transaction.state().facts().is_empty());
        }

        assert_eq!(state.scopes().len(), 1);
        assert!(state.facts().is_empty());
    }

    #[test]
    fn fact_count_at_least_is_parser_agnostic_generalization_of_has_fact() {
        // `fact_count_at_least` counts facts by `kind` only — a strict
        // generalization of `has_fact` (the `count(kind, name) >= 1`
        // special case). It is a GENERAL context-steering primitive: any
        // grammar may emit a fact and gate on its running count. This test
        // deliberately uses a neutral kind (NOT a regex/capture-group
        // concept) to assert the engine stays parser-agnostic; the
        // PGEN-RGX-0084 regex fix is just one consumer.
        let mut state = SemanticRuntimeState::new();
        let pred = |kind: &str, n: &str| SemanticPredicateSpec {
            name: "fact_count_at_least".to_string(),
            args: vec![
                UnifiedSemanticValue::Identifier(kind.to_string()),
                UnifiedSemanticValue::Identifier(n.to_string()),
            ],
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        };

        // No facts yet → count 0.
        assert_eq!(
            state.evaluate_predicate(&pred("opened_construct", "1")),
            Some(false)
        );

        // Emit two facts of the kind (names differ — count is by `kind`).
        for nm in ["a", "b"] {
            state.emit_fact(SemanticFactSpec {
                kind: "opened_construct".to_string(),
                name: SemanticRuntimeValue::Identifier(nm.to_string()),
                attributes: Vec::new(),
            });
        }

        assert_eq!(
            state.evaluate_predicate(&pred("opened_construct", "1")),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&pred("opened_construct", "2")),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&pred("opened_construct", "3")),
            Some(false)
        );
        // A different kind is independent (parser-agnostic: `kind` is an
        // arbitrary grammar-chosen string the engine never interprets).
        assert_eq!(
            state.evaluate_predicate(&pred("other_kind", "1")),
            Some(false)
        );

        // Strict generalization: count >= 1 ⟺ has_fact(kind, <a name>).
        assert_eq!(
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("opened_construct".to_string()),
                    UnifiedSemanticValue::Identifier("a".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.1` multi-index tests (U-EMIT-*, U-QUERY-HAS-*, P-EMIT-*)
    //
    // Verify the per-kind index machinery: emit-mirrors-to-index,
    // query-uses-index, rollback-undoes-index, count-by-kind is O(1).
    // -------------------------------------------------------------------------

    use super::SemanticFactRecord;

    fn ident(s: &str) -> SemanticRuntimeValue {
        SemanticRuntimeValue::Identifier(s.to_string())
    }

    fn kind_arg(kind: &str) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Identifier(kind.to_string())
    }

    fn name_arg(name: &str) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Identifier(name.to_string())
    }

    fn has_fact_predicate(kind: &str, name: &str) -> SemanticPredicateSpec {
        SemanticPredicateSpec {
            name: "has_fact".to_string(),
            args: vec![kind_arg(kind), name_arg(name)],
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        }
    }

    fn count_at_least(kind: &str, n: usize) -> SemanticPredicateSpec {
        SemanticPredicateSpec {
            name: "fact_count_at_least".to_string(),
            args: vec![
                kind_arg(kind),
                UnifiedSemanticValue::Number(n.to_string()),
            ],
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        }
    }

    #[test]
    fn multi_index_u_emit_1_emit_then_has_fact_succeeds() {
        // U-EMIT-1: emit a fact; has_fact returns true immediately.
        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("seed_map"),
            attributes: vec![],
        });
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "seed_map")),
            Some(true)
        );
    }

    #[test]
    fn multi_index_u_query_has_2_nonexistent_returns_false() {
        // U-QUERY-HAS-2: missing fact returns false (NOT None — predicate is well-formed).
        let state = SemanticRuntimeState::new();
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "absent")),
            Some(false)
        );
    }

    #[test]
    fn multi_index_kind_is_case_insensitive() {
        // The legacy predicate semantics use `eq_ignore_ascii_case` on kind;
        // the index normalises kinds to lowercase on insert + on query.
        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "Variable_Binding".to_string(),
            name: ident("x"),
            attributes: vec![],
        });
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "x")),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("VARIABLE_BINDING", "x")),
            Some(true)
        );
    }

    #[test]
    fn multi_index_p_tx_1_rollback_leaves_no_trace() {
        // P-TX-1 (THE KEY INVARIANT): after rollback the store is byte-identical
        // to its pre-tx state. Verified by checking the predicate result + the
        // fact-count-by-kind shortcut return to baseline.
        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("pre_tx"),
            attributes: vec![],
        });
        let checkpoint = state.checkpoint();
        // Emit several facts inside the speculative tx.
        for i in 0..5 {
            state.emit_fact(SemanticFactSpec {
                kind: "variable_binding".to_string(),
                name: ident(&format!("speculative_{}", i)),
                attributes: vec![],
            });
        }
        // Tx-inserted facts are visible mid-tx.
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "speculative_3")),
            Some(true)
        );
        assert_eq!(state.fact_index.count_for_kind("variable_binding"), 6);
        // Rollback.
        state.rollback_to(checkpoint);
        // Tx-inserted facts are GONE from both the master Vec and the index.
        assert_eq!(state.facts().len(), 1);
        assert_eq!(state.fact_index.count_for_kind("variable_binding"), 1);
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "speculative_3")),
            Some(false)
        );
        // The pre-tx fact is still present.
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "pre_tx")),
            Some(true)
        );
    }

    #[test]
    fn multi_index_fact_count_at_least_is_o1_via_counter() {
        // fact_count_at_least previously linear-scanned the whole Vec; now
        // backed by the per-kind counter. Verify behaviour preserved across
        // edge cases.
        let mut state = SemanticRuntimeState::new();
        assert_eq!(
            state.evaluate_predicate(&count_at_least("variable_binding", 0)),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&count_at_least("variable_binding", 1)),
            Some(false)
        );
        for i in 0..3 {
            state.emit_fact(SemanticFactSpec {
                kind: "variable_binding".to_string(),
                name: ident(&format!("v{}", i)),
                attributes: vec![],
            });
        }
        assert_eq!(
            state.evaluate_predicate(&count_at_least("variable_binding", 3)),
            Some(true)
        );
        assert_eq!(
            state.evaluate_predicate(&count_at_least("variable_binding", 4)),
            Some(false)
        );
        // Different kind is independent.
        assert_eq!(
            state.evaluate_predicate(&count_at_least("type_binding", 1)),
            Some(false)
        );
    }

    #[test]
    fn multi_index_p_emit_2_inserts_into_every_index_path() {
        // P-EMIT-2 (simplified): for each emit, both the master Vec AND the
        // per-kind index see the new entry. Verified via the public
        // `facts()` slice (Vec) + the private counter (index).
        let mut state = SemanticRuntimeState::new();
        for i in 0..10 {
            state.emit_fact(SemanticFactSpec {
                kind: "type_binding".to_string(),
                name: ident(&format!("T{}", i)),
                attributes: vec![],
            });
        }
        assert_eq!(state.facts().len(), 10);
        assert_eq!(state.fact_index.count_for_kind("type_binding"), 10);
    }

    #[test]
    fn multi_index_push_fact_record_also_indexes() {
        // The library-import path uses `push_fact_record` (not `emit_fact`);
        // it must ALSO maintain the index so imported facts are queryable.
        let mut state = SemanticRuntimeState::new();
        state.push_fact_record(SemanticFactRecord {
            kind: "type_binding".to_string(),
            name: ident("ImportedT"),
            scope_depth: 0,
            scope_id: super::ScopeId::ROOT,
            attributes: vec![],
        });
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("type_binding", "ImportedT")),
            Some(true)
        );
        assert_eq!(state.fact_index.count_for_kind("type_binding"), 1);
    }

    #[test]
    fn multi_index_duplicate_emits_both_tracked() {
        // Today's semantics allow duplicate-in-scope emits (the U-EMIT-7 [TBC]
        // policy stays "allow" in this sub-leaf). The counter tracks both;
        // has_fact returns true; rollback restores correctly.
        let mut state = SemanticRuntimeState::new();
        for _ in 0..3 {
            state.emit_fact(SemanticFactSpec {
                kind: "variable_binding".to_string(),
                name: ident("dup"),
                attributes: vec![],
            });
        }
        assert_eq!(state.fact_index.count_for_kind("variable_binding"), 3);
        assert_eq!(
            state.evaluate_predicate(&has_fact_predicate("variable_binding", "dup")),
            Some(true)
        );
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.2` @fact_kind: declaration tests
    //
    // Cover the parse path + V-DECL-1..7 validation rules. Test names follow
    // the U-DECL-N / V-DECL-N convention from PGEN_SEMANTIC_STORE_TEST_PLAN.md.
    // -------------------------------------------------------------------------

    use super::{FactKindDecl, parse_fact_kind};
    use crate::ast_pipeline::UnifiedSemanticProperty;

    /// Build a `UnifiedSemanticValue::Object` from `(key, value)` pairs.
    fn object(pairs: Vec<(&str, UnifiedSemanticValue)>) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Object(
            pairs
                .into_iter()
                .map(|(k, v)| UnifiedSemanticProperty {
                    key: k.to_string(),
                    value: v,
                })
                .collect(),
        )
    }

    fn ident_val(s: &str) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Identifier(s.to_string())
    }

    fn string_val(s: &str) -> UnifiedSemanticValue {
        UnifiedSemanticValue::String(s.to_string())
    }

    fn arr(items: Vec<UnifiedSemanticValue>) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Array(items)
    }

    fn ident_list(items: &[&str]) -> UnifiedSemanticValue {
        arr(items.iter().map(|s| ident_val(s)).collect())
    }

    fn bool_val(b: bool) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Boolean(b)
    }

    /// Wrap an object payload in the `UnifiedSemanticAST::Structured` shape
    /// and feed it through `parse_fact_kind`.
    fn parse_fact_kind_payload(payload: UnifiedSemanticValue) -> Result<FactKindDecl, String> {
        let ast = UnifiedSemanticAST::Structured {
            canonical: String::new(),
            value: payload,
        };
        match parse_fact_kind(&ast)? {
            SemanticRuntimeDirective::DeclareFactKind(decl) => Ok(decl),
            other => Err(format!("expected DeclareFactKind, got {:?}", other)),
        }
    }

    fn fact_kind_annotation(payload: UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "fact_kind".to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        }
    }

    #[test]
    fn u_decl_1_minimal_well_formed_declaration_parses() {
        // U-DECL-1: a well-formed declaration returns Ok with the parsed payload.
        let decl = parse_fact_kind_payload(object(vec![
            ("name", ident_val("variable_binding")),
            ("attributes", ident_list(&["name", "type_kind"])),
        ]))
        .expect("well-formed @fact_kind: should parse");
        assert_eq!(decl.name, "variable_binding");
        assert_eq!(decl.attributes, vec!["name", "type_kind"]);
        assert_eq!(decl.required, Vec::<String>::new());
        assert!(decl.indexes.is_empty());
        assert!(!decl.exportable);
        assert!(decl.description.is_none());
    }

    /// `ENGINE-UNIVERSAL-SERVICES.89`: V-DECL-8 — `visibility` is `store` (the default when the
    /// field is absent) or `lexical`; any other spelling is a hard error, never a silent default.
    #[test]
    fn v_decl_8_visibility_is_store_or_lexical() {
        let absent = parse_fact_kind_payload(object(vec![
            ("name", ident_val("nm")),
            ("attributes", ident_list(&["x"])),
        ]))
        .expect("absent visibility parses");
        assert_eq!(absent.visibility, FactVisibility::Store);
        let store = parse_fact_kind_payload(object(vec![
            ("name", ident_val("nm")),
            ("attributes", ident_list(&["x"])),
            ("visibility", ident_val("store")),
        ]))
        .expect("visibility: store parses");
        assert_eq!(store.visibility, FactVisibility::Store);
        let lexical = parse_fact_kind_payload(object(vec![
            ("name", ident_val("nm")),
            ("attributes", ident_list(&["x"])),
            ("visibility", ident_val("Lexical")),
        ]))
        .expect("visibility: lexical parses (case-insensitive)");
        assert_eq!(lexical.visibility, FactVisibility::Lexical);
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("nm")),
            ("attributes", ident_list(&["x"])),
            ("visibility", ident_val("global")),
        ]))
        .expect_err("an unknown visibility must be refused");
        assert!(err.contains("V-DECL-8"), "{err}");
        assert!(err.contains("global"), "{err}");
        assert_eq!(FactVisibility::Lexical.label(), "lexical");
        assert_eq!(FactVisibility::Store.label(), "store");
    }

    #[test]
    fn u_decl_full_declaration_parses_all_fields() {
        let decl = parse_fact_kind_payload(object(vec![
            ("name", ident_val("variable_binding")),
            ("attributes", ident_list(&["name", "type_kind", "type_ref"])),
            ("required", ident_list(&["name", "type_kind"])),
            (
                "indexes",
                arr(vec![ident_list(&["scope", "name"]), ident_list(&["scope", "type_kind"])]),
            ),
            ("scope_kind", ident_val("enclosing_block")),
            ("exportable", bool_val(true)),
            ("artefact_kind", ident_val("bindings")),
            ("description", string_val("A bound identifier with its declared type.")),
        ]))
        .expect("full @fact_kind: should parse");
        assert_eq!(decl.name, "variable_binding");
        assert_eq!(decl.attributes, vec!["name", "type_kind", "type_ref"]);
        assert_eq!(decl.required, vec!["name", "type_kind"]);
        assert_eq!(
            decl.indexes,
            vec![
                vec!["scope".to_string(), "name".to_string()],
                vec!["scope".to_string(), "type_kind".to_string()],
            ]
        );
        assert_eq!(decl.scope_kind.as_deref(), Some("enclosing_block"));
        assert!(decl.exportable);
        assert_eq!(decl.artefact_kind.as_deref(), Some("bindings"));
        assert_eq!(decl.resolved_artefact_kind(), "bindings");
        assert_eq!(
            decl.description.as_deref(),
            Some("A bound identifier with its declared type.")
        );
    }

    #[test]
    fn u_decl_resolved_artefact_kind_defaults_to_name() {
        let decl = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["x"])),
            ("exportable", bool_val(true)),
        ]))
        .expect("parse");
        assert_eq!(decl.resolved_artefact_kind(), "foo");
    }

    #[test]
    fn v_decl_2_empty_attributes_rejected() {
        // V-DECL-2: attributes must be non-empty.
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", arr(vec![])),
        ]))
        .expect_err("V-DECL-2 should reject");
        assert!(err.contains("V-DECL-2"), "got: {}", err);
    }

    #[test]
    fn v_decl_3_required_not_in_attributes_rejected() {
        // V-DECL-3: every name in `required` must appear in `attributes`.
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["name"])),
            ("required", ident_list(&["type_kind"])),
        ]))
        .expect_err("V-DECL-3 should reject");
        assert!(err.contains("V-DECL-3"), "got: {}", err);
        assert!(err.contains("type_kind"), "got: {}", err);
    }

    #[test]
    fn v_decl_4_index_attr_not_in_attributes_rejected() {
        // V-DECL-4: every name in an index tuple must be in `attributes` ∪ {scope, kind}.
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["name"])),
            ("indexes", arr(vec![ident_list(&["scope", "missing_attr"])])),
        ]))
        .expect_err("V-DECL-4 should reject");
        assert!(err.contains("V-DECL-4"), "got: {}", err);
        assert!(err.contains("missing_attr"), "got: {}", err);
    }

    #[test]
    fn v_decl_4_scope_and_kind_are_implicit() {
        // V-DECL-4 carve-out: 'scope' and 'kind' are always indexable.
        let _decl = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["name"])),
            ("indexes", arr(vec![ident_list(&["scope", "kind", "name"])])),
        ]))
        .expect("scope+kind should be accepted as implicit attributes");
    }

    #[test]
    fn v_decl_5_empty_index_tuple_rejected() {
        // V-DECL-5: index tuple non-empty.
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["name"])),
            ("indexes", arr(vec![arr(vec![])])),
        ]))
        .expect_err("V-DECL-5 (empty tuple) should reject");
        assert!(err.contains("V-DECL-5"), "got: {}", err);
    }

    #[test]
    fn v_decl_5_duplicate_in_tuple_rejected() {
        // V-DECL-5: index tuple no duplicates.
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["name"])),
            ("indexes", arr(vec![ident_list(&["name", "name"])])),
        ]))
        .expect_err("V-DECL-5 (duplicate) should reject");
        assert!(err.contains("V-DECL-5"), "got: {}", err);
    }

    #[test]
    fn v_decl_7_name_path_components_validated() {
        // V-DECL-7: name with slash rejected.
        let err = parse_fact_kind_payload(object(vec![
            ("name", string_val("foo/bar")),
            ("attributes", ident_list(&["x"])),
        ]))
        .expect_err("V-DECL-7 should reject slash");
        assert!(err.contains("V-DECL-7"), "got: {}", err);

        // V-DECL-7: artefact_kind with leading dot rejected.
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["x"])),
            ("artefact_kind", string_val(".hidden")),
        ]))
        .expect_err("V-DECL-7 should reject leading dot");
        assert!(err.contains("V-DECL-7"), "got: {}", err);
        assert!(err.contains("artefact_kind"), "got: {}", err);
    }

    #[test]
    fn unknown_field_rejected() {
        // Unknown fields are codegen errors (typo protection).
        let err = parse_fact_kind_payload(object(vec![
            ("name", ident_val("foo")),
            ("attributes", ident_list(&["x"])),
            ("gibberish", UnifiedSemanticValue::Number("1".to_string())),
        ]))
        .expect_err("unknown field should reject");
        assert!(err.contains("gibberish"), "got: {}", err);
    }

    #[test]
    fn missing_attributes_field_rejected() {
        // Surface-level required-field check.
        let err = parse_fact_kind_payload(object(vec![("name", ident_val("foo"))]))
            .expect_err("missing attributes should reject");
        assert!(err.contains("attributes"), "got: {}", err);
    }

    #[test]
    fn missing_name_field_rejected() {
        let err = parse_fact_kind_payload(object(vec![("attributes", ident_list(&["x"]))]))
            .expect_err("missing name should reject");
        assert!(err.contains("name"), "got: {}", err);
    }

    #[test]
    fn v_decl_1_duplicate_declaration_with_conflicting_payloads_rejected() {
        // V-DECL-1 cross-declaration uniqueness check via compile_semantic_runtime_annotations.
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "rule_alpha".to_string(),
            vec![fact_kind_annotation(object(vec![
                ("name", ident_val("foo")),
                ("attributes", ident_list(&["a"])),
            ]))],
        );
        annotations.semantic_annotations.insert(
            "rule_beta".to_string(),
            vec![fact_kind_annotation(object(vec![
                ("name", ident_val("foo")),
                ("attributes", ident_list(&["b"])),
            ]))],
        );
        let err = compile_semantic_runtime_annotations(&annotations)
            .expect_err("V-DECL-1 should reject duplicate kind with conflicting payloads");
        assert!(err.contains("V-DECL-1"), "got: {}", err);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`: what would be read as something else is refused when the grammar is compiled: a
    /// marker of a numbering region that is none of the three, or whose name is computed, and the question about
    /// facts to come at a phase before the end.
    #[test]
    fn a_numbering_region_marker_is_one_of_three_words_and_a_number_from_here_is_asked_at_the_end() {
        let named = |name: &str, payload: UnifiedSemanticValue| SemanticAnnotation::Named {
            name: name.to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        };
        let annotations_with = |marker: UnifiedSemanticValue, name: &str, phase: &str| {
            let mut annotations = Annotations::default();
            annotations.semantic_annotations.insert(
                "bar".to_string(),
                vec![named("emit_fact", object(vec![("kind", ident_val("numbering")), ("name", marker)]))],
            );
            annotations.semantic_annotations.insert(
                "reference".to_string(),
                vec![named(
                    "predicate",
                    object(vec![
                        ("name", ident_val(name)),
                        (
                            "args",
                            UnifiedSemanticValue::Array(vec![
                                ident_val("thing"),
                                UnifiedSemanticValue::RuleReference("value".to_string()),
                                ident_val("numbering"),
                            ]),
                        ),
                        ("phase", ident_val(phase)),
                    ]),
                )],
            );
            compile_semantic_runtime_annotations(&annotations).map(|_| ())
        };
        for marker in ["open", "next", "close"] {
            assert_eq!(annotations_with(ident_val(marker), "fact_number_at_least", "post"), Ok(()));
            assert_eq!(annotations_with(ident_val(marker), "fact_number_from_here_at_least", "final"), Ok(()));
        }
        for marker in [ident_val("nxet"), UnifiedSemanticValue::RuleReference("name".to_string())] {
            for (name, phase) in [("fact_number_at_least", "post"), ("fact_number_from_here_at_least", "final")] {
                let error = annotations_with(marker.clone(), name, phase).expect_err("no marker of a region");
                assert!(error.contains("numbering region") && error.contains("'bar'"), "{error}");
            }
        }
        // The same fact is an ordinary one where no question names its kind as a region kind.
        assert_eq!(annotations_with(ident_val("nxet"), "fact_count_at_least", "post"), Ok(()));
        for phase in ["pre", "post", "branch"] {
            let error = annotations_with(ident_val("next"), "fact_number_from_here_at_least", phase)
                .expect_err("only the end of the parse can answer");
            assert!(error.contains("phase must be 'final'"), "{error}");
        }
    }

    #[test]
    fn v_decl_1_identical_redeclaration_allowed() {
        // V-DECL-1 deliberate carve-out: identical re-declarations (same payload)
        // are allowed for the convenience of attaching the same block to multiple rules.
        let mut annotations = Annotations::default();
        let payload = || {
            object(vec![
                ("name", ident_val("foo")),
                ("attributes", ident_list(&["a", "b"])),
            ])
        };
        annotations
            .semantic_annotations
            .insert("rule_alpha".to_string(), vec![fact_kind_annotation(payload())]);
        annotations
            .semantic_annotations
            .insert("rule_beta".to_string(), vec![fact_kind_annotation(payload())]);
        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("identical re-declarations should be OK");
        assert_eq!(compiled.fact_kinds_len(), 1);
        let decl = compiled.fact_kind("foo").expect("registered");
        assert_eq!(decl.attributes, vec!["a", "b"]);
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.3` scope-tree tests
    //
    // Verify the scope arena + active_chain + tree-walking accessors:
    // root invariant, open/close propagation, closed-scope survival,
    // rollback truncation, scope_id on emitted facts.
    // -------------------------------------------------------------------------

    use super::{SemanticCloseScopeSpec, SemanticScopeSpec};

    #[test]
    fn scope_tree_root_invariants() {
        // The root scope is always present with id 0 and depth 0; it is
        // never closed by the engine.
        let state = SemanticRuntimeState::new();
        assert_eq!(state.scope_arena().len(), 1);
        let root = state.scope_node(super::ScopeId::ROOT).expect("root present");
        assert_eq!(root.id, super::ScopeId::ROOT);
        assert!(root.parent.is_none());
        assert_eq!(root.depth_when_opened, 0);
        assert!(!root.closed);
        assert_eq!(state.current_scope_id(), super::ScopeId::ROOT);
        assert_eq!(state.active_chain(), &[super::ScopeId::ROOT]);
    }

    #[test]
    fn scope_tree_open_pushes_node_with_parent() {
        // Open a class scope; arena grows; new node parent = root; active chain extends.
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Foo")),
        });
        assert_eq!(state.scope_arena().len(), 2);
        let class_id = state.current_scope_id();
        assert_eq!(class_id, super::ScopeId(1));
        let class_node = state.scope_node(class_id).expect("class node");
        assert_eq!(class_node.parent, Some(super::ScopeId::ROOT));
        assert_eq!(class_node.kind, SemanticScopeKind::named("class"));
        assert_eq!(class_node.name, Some(ident("Foo")));
        assert_eq!(class_node.depth_when_opened, 1);
        assert!(!class_node.closed);
        assert_eq!(
            state.active_chain(),
            &[super::ScopeId::ROOT, super::ScopeId(1)]
        );
    }

    #[test]
    fn scope_tree_close_marks_node_closed_but_keeps_it_in_arena() {
        // After close_scope, the node is still in the arena (queryable for
        // archived lookups) but marked closed = true; active_chain pops it.
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Foo")),
        });
        let class_id = state.current_scope_id();
        let closed = state.close_scope(&SemanticCloseScopeSpec { kind: None, name: None });
        assert!(closed, "close_scope should match");
        // Arena length is unchanged: closed scopes stay.
        assert_eq!(state.scope_arena().len(), 2);
        // Node is marked closed.
        let class_node = state.scope_node(class_id).expect("class node still present");
        assert!(class_node.closed);
        // Active chain is back to just the root.
        assert_eq!(state.active_chain(), &[super::ScopeId::ROOT]);
        assert_eq!(state.current_scope_id(), super::ScopeId::ROOT);
    }

    #[test]
    fn scope_tree_nested_scopes_form_a_proper_tree() {
        // Open class -> function -> block; each step's node parent points
        // back one level. After closing function, the block (already closed
        // by then) survives in the arena.
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Foo")),
        });
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("function"),
            name: Some(ident("bar")),
        });
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("block"),
            name: None,
        });
        let block_id = state.current_scope_id();
        let function_id = state.scope_arena()[2].id;
        let class_id = state.scope_arena()[1].id;
        assert_eq!(state.scope_arena().len(), 4);
        assert_eq!(state.scope_node(block_id).unwrap().parent, Some(function_id));
        assert_eq!(state.scope_node(function_id).unwrap().parent, Some(class_id));
        assert_eq!(state.scope_node(class_id).unwrap().parent, Some(super::ScopeId::ROOT));
        // Children scan: root has one direct child (the class).
        let root_children: Vec<_> = state.scope_children(super::ScopeId::ROOT).collect();
        assert_eq!(root_children.len(), 1);
        assert_eq!(root_children[0].id, class_id);
        // Class has one direct child (function).
        let class_children: Vec<_> = state.scope_children(class_id).collect();
        assert_eq!(class_children.len(), 1);
        assert_eq!(class_children[0].id, function_id);
    }

    #[test]
    fn scope_tree_rollback_truncates_arena_and_restores_open_state() {
        // P-TX-1 extension: rollback restores arena to checkpoint state AND
        // re-opens any scope that was speculatively closed inside the tx.
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Foo")),
        });
        let pre_tx_class_id = state.current_scope_id();
        let checkpoint = state.checkpoint();
        // Speculate: open and close several nested scopes.
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("function"),
            name: Some(ident("bar")),
        });
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("block"),
            name: None,
        });
        // Close the inner two.
        state.close_scope(&SemanticCloseScopeSpec { kind: None, name: None });
        state.close_scope(&SemanticCloseScopeSpec { kind: None, name: None });
        // The class scope is the only one ALSO open at checkpoint time, so
        // close it speculatively too — that's the "premature close" case
        // rollback must reverse.
        state.close_scope(&SemanticCloseScopeSpec { kind: None, name: None });
        // Roll back.
        state.rollback_to(checkpoint);
        // Arena truncated back to (root, class).
        assert_eq!(state.scope_arena().len(), 2);
        // Class scope is OPEN again — its `closed` flag was reset by rollback.
        let class_node = state.scope_node(pre_tx_class_id).expect("class survives rollback");
        assert!(!class_node.closed, "class scope should be re-opened by rollback");
        // Active chain restored: root + class.
        assert_eq!(state.active_chain(), &[super::ScopeId::ROOT, pre_tx_class_id]);
        assert_eq!(state.current_scope_id(), pre_tx_class_id);
    }

    #[test]
    fn chain_trail_unwinds_apply_delta_replacement() {
        // RGX-0078.5.j.4 (K4a): an OUTER rollback must restore the chain past
        // an inner tournament's `apply_delta` wholesale replacement — the
        // `Replaced` trail arm (the one trail op with no pre-K4a analogue in
        // the Pushed/Popped restore test above).
        let mut state = SemanticRuntimeState::new();
        let outer_cp = state.checkpoint();
        // Inner tournament branch: opens a scope and leaves it open.
        let inner_cp = state.checkpoint();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("W")),
        });
        let winner_scope = state.current_scope_id();
        let delta = state.extract_delta_since(&inner_cp);
        assert!(!delta.is_empty());
        // C3-B branch cleanup, then the winner's delta replays — the chain is
        // wholesale-replaced `[ROOT]` → `[ROOT, W]` (the `Replaced` append).
        state.rollback_to(inner_cp);
        assert_eq!(state.active_chain(), &[super::ScopeId::ROOT]);
        state.apply_delta(delta);
        assert_eq!(state.active_chain(), &[super::ScopeId::ROOT, winner_scope]);
        // The outer speculation fails: the unwind must move the pre-apply
        // chain back and the arena/scopes must return to the outer state.
        state.rollback_to(outer_cp);
        assert_eq!(state.active_chain(), &[super::ScopeId::ROOT]);
        assert_eq!(state.scope_arena().len(), 1);
        assert_eq!(state.current_scope_id(), super::ScopeId::ROOT);
        assert_eq!(state.scopes().len(), 1);
    }

    #[test]
    fn scope_tree_emitted_fact_carries_scope_id() {
        // Emitting a fact while inside a class scope records the class's
        // scope_id on the fact record.
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Foo")),
        });
        let class_id = state.current_scope_id();
        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("local_var"),
            attributes: vec![],
        });
        assert_eq!(state.facts().len(), 1);
        let fact = &state.facts()[0];
        assert_eq!(fact.scope_id, class_id);
        // Legacy scope_depth is also correct.
        assert_eq!(fact.scope_depth, 1);
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.4` resolve_path tests
    //
    // Cover the dotted-path walk through the scope tree: single-segment
    // active-chain lookups, multi-segment via type_ref traversal, partial
    // resolution with `Unresolved { resolved_prefix }`, error cases, and
    // the built-in predicate wrapping.
    // -------------------------------------------------------------------------

    use super::{ResolveResult, attribute_text};

    fn type_ref_attr(scope_name: &str) -> UnifiedSemanticProperty {
        UnifiedSemanticProperty {
            key: "type_ref".to_string(),
            value: UnifiedSemanticValue::Identifier(scope_name.to_string()),
        }
    }

    fn type_kind_attr(kind: &str) -> UnifiedSemanticProperty {
        UnifiedSemanticProperty {
            key: "type_kind".to_string(),
            value: UnifiedSemanticValue::Identifier(kind.to_string()),
        }
    }

    fn emit_with_attrs(
        state: &mut SemanticRuntimeState,
        kind: &str,
        name: &str,
        attrs: Vec<UnifiedSemanticProperty>,
    ) {
        state.emit_fact(SemanticFactSpec {
            kind: kind.to_string(),
            name: ident(name),
            attributes: attrs,
        });
    }

    #[test]
    fn resolve_path_single_segment_in_current_scope() {
        // Resolve "x" → finds the variable_binding emitted in the active
        // (root) scope. Resolved variant carries the fact's data.
        let mut state = SemanticRuntimeState::new();
        emit_with_attrs(
            &mut state,
            "variable_binding",
            "x",
            vec![type_kind_attr("int")],
        );
        let result = state.resolve_path("x", ".", "type_ref");
        match result {
            ResolveResult::Resolved { kind, name, scope_id, attributes } => {
                assert_eq!(kind, "variable_binding");
                assert_eq!(name, ident("x"));
                assert_eq!(scope_id, super::ScopeId::ROOT);
                assert_eq!(attributes.len(), 1);
                assert_eq!(attributes[0].key, "type_kind");
            }
            other => panic!("expected Resolved, got {:?}", other),
        }
    }

    #[test]
    fn resolve_path_single_segment_walks_active_chain_outward() {
        // Emit fact in root scope; open a class scope; resolve "x" finds
        // the root scope's fact (visible from inner scope via outward walk).
        let mut state = SemanticRuntimeState::new();
        emit_with_attrs(&mut state, "variable_binding", "x", vec![]);
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Foo")),
        });
        let result = state.resolve_path("x", ".", "type_ref");
        assert!(result.is_resolved(), "outer scope's x should be visible inside class");
    }

    #[test]
    fn resolve_path_missing_segment_returns_unresolved() {
        let state = SemanticRuntimeState::new();
        let result = state.resolve_path("ghost", ".", "type_ref");
        match result {
            ResolveResult::Unresolved { resolved_prefix, last_kind } => {
                assert!(resolved_prefix.is_empty());
                assert!(last_kind.is_none());
            }
            other => panic!("expected Unresolved, got {:?}", other),
        }
    }

    #[test]
    fn resolve_path_multi_segment_via_type_ref() {
        // Walk seed_map.seed_table.exists:
        //   - seed_map is a class instance of Container (in root scope).
        //   - Container's scope contains seed_table (an array).
        //   - But array doesn't have methods named "exists" as facts here;
        //     we'll test 2-segment first.
        let mut state = SemanticRuntimeState::new();
        // Container is a class scope with a single member "field_x".
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Container")),
        });
        emit_with_attrs(
            &mut state,
            "class_member",
            "field_x",
            vec![type_kind_attr("int")],
        );
        let close_spec = super::SemanticCloseScopeSpec { kind: None, name: None };
        state.close_scope(&close_spec);
        // In root scope, declare seed_map of type Container.
        emit_with_attrs(
            &mut state,
            "variable_binding",
            "seed_map",
            vec![type_kind_attr("class"), type_ref_attr("Container")],
        );
        // Resolve seed_map.field_x.
        let result = state.resolve_path("seed_map.field_x", ".", "type_ref");
        match result {
            ResolveResult::Resolved { kind, name, .. } => {
                assert_eq!(kind, "class_member");
                assert_eq!(name, ident("field_x"));
            }
            other => panic!("expected Resolved, got {:?}", other),
        }
    }

    #[test]
    fn resolve_path_partial_returns_unresolved_with_prefix() {
        // seed_map resolves (root-scope variable_binding) but seed_map's
        // type_ref points to a scope that doesn't contain "nonexistent".
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("Container")),
        });
        let close_spec = super::SemanticCloseScopeSpec { kind: None, name: None };
        state.close_scope(&close_spec);
        emit_with_attrs(
            &mut state,
            "variable_binding",
            "seed_map",
            vec![type_ref_attr("Container")],
        );
        let result = state.resolve_path("seed_map.nonexistent", ".", "type_ref");
        match result {
            ResolveResult::Unresolved { resolved_prefix, last_kind } => {
                assert_eq!(resolved_prefix, vec!["seed_map".to_string()]);
                assert_eq!(last_kind.as_deref(), Some("variable_binding"));
            }
            other => panic!("expected Unresolved with prefix, got {:?}", other),
        }
    }

    #[test]
    fn resolve_path_missing_type_ref_blocks_descent() {
        // seed_map exists but has no type_ref attribute; the second
        // segment can't be walked.
        let mut state = SemanticRuntimeState::new();
        emit_with_attrs(&mut state, "variable_binding", "seed_map", vec![]);
        let result = state.resolve_path("seed_map.anything", ".", "type_ref");
        match result {
            ResolveResult::Unresolved { resolved_prefix, last_kind } => {
                assert_eq!(resolved_prefix, vec!["seed_map".to_string()]);
                assert_eq!(last_kind.as_deref(), Some("variable_binding"));
            }
            other => panic!("expected Unresolved, got {:?}", other),
        }
    }

    #[test]
    fn resolve_path_empty_path_and_empty_segments_rejected() {
        let state = SemanticRuntimeState::new();
        assert!(!state.resolve_path("", ".", "type_ref").is_resolved());
        assert!(!state.resolve_path(".x", ".", "type_ref").is_resolved());
        assert!(!state.resolve_path("x.", ".", "type_ref").is_resolved());
        assert!(!state.resolve_path("x..y", ".", "type_ref").is_resolved());
    }

    #[test]
    fn resolve_path_resolved_attribute_accessor() {
        // ResolveResult::attribute() drill-down used by composed predicates.
        let mut state = SemanticRuntimeState::new();
        emit_with_attrs(
            &mut state,
            "variable_binding",
            "x",
            vec![type_kind_attr("array")],
        );
        let result = state.resolve_path("x", ".", "type_ref");
        let type_kind = result.attribute("type_kind");
        assert!(type_kind.is_some());
        match type_kind.unwrap() {
            UnifiedSemanticValue::Identifier(s) => assert_eq!(s, "array"),
            other => panic!("expected Identifier, got {:?}", other),
        }
        // Missing attribute returns None.
        assert!(result.attribute("nonexistent").is_none());
    }

    #[test]
    fn resolve_path_as_built_in_predicate_returns_bool() {
        // The "resolve_path" predicate name returns Some(true) on Resolved,
        // Some(false) on Unresolved.
        let mut state = SemanticRuntimeState::new();
        emit_with_attrs(&mut state, "variable_binding", "x", vec![]);
        let path_args = |path: &str| {
            vec![
                UnifiedSemanticValue::Identifier(path.to_string()),
                UnifiedSemanticValue::String(".".to_string()),
                UnifiedSemanticValue::Identifier("type_ref".to_string()),
            ]
        };

        let pred_resolved = SemanticPredicateSpec {
            name: "resolve_path".to_string(),
            args: path_args("x"),
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        };
        let pred_unresolved = SemanticPredicateSpec {
            name: "resolve_path".to_string(),
            args: path_args("ghost"),
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        };

        assert_eq!(state.evaluate_predicate(&pred_resolved), Some(true));
        assert_eq!(state.evaluate_predicate(&pred_unresolved), Some(false));
    }

    #[test]
    fn attribute_text_helper_handles_case_insensitive_keys() {
        // attribute_text() uses eq_ignore_ascii_case so grammar authors can
        // write attribute keys in any case at the use site.
        let fact = SemanticFactRecord {
            kind: "x".to_string(),
            name: ident("y"),
            scope_depth: 0,
            scope_id: super::ScopeId::ROOT,
            attributes: vec![type_kind_attr("class")],
        };
        assert_eq!(attribute_text(&fact, "type_kind"), Some("class".to_string()));
        assert_eq!(attribute_text(&fact, "TYPE_KIND"), Some("class".to_string()));
        assert_eq!(attribute_text(&fact, "nonexistent"), None);
    }

    #[test]
    fn scope_tree_imported_fact_rebases_scope_id() {
        // push_fact_record (the library-import path) rebases scope_id to
        // the importer's current scope, ignoring any scope_id carried on
        // the artefact.
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("package"),
            name: Some(ident("p")),
        });
        let pkg_id = state.current_scope_id();
        state.push_fact_record(SemanticFactRecord {
            kind: "type_binding".to_string(),
            name: ident("ImportedType"),
            scope_depth: 0,                                // ignored on import
            scope_id: super::ScopeId(999),                 // ignored on import
            attributes: vec![],
        });
        let fact = &state.facts()[0];
        assert_eq!(fact.scope_id, pkg_id);
        assert_eq!(fact.scope_depth, 1);
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.5` @predicate_def: composed-predicate tests
    //
    // parse_predicate_def + V-QDEF-1..5 + the evaluator
    // (evaluate_composed_predicate / eval_predicate_expr).
    // -------------------------------------------------------------------------

    use super::parse_predicate_def;
    use crate::ast_pipeline::PredicateDef;

    fn parse_predicate_def_payload(
        payload: UnifiedSemanticValue,
    ) -> Result<PredicateDef, String> {
        let ast = UnifiedSemanticAST::Structured {
            canonical: String::new(),
            value: payload,
        };
        match parse_predicate_def(&ast)? {
            SemanticRuntimeDirective::DefinePredicate(def) => Ok(def),
            other => Err(format!("expected DefinePredicate, got {:?}", other)),
        }
    }

    fn predicate_def_annotation(payload: UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "predicate_def".to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        }
    }

    #[test]
    fn predicate_def_well_formed_parses() {
        let def = parse_predicate_def_payload(object(vec![
            ("name", ident_val("receiver_is_array")),
            ("args", ident_list(&["receiver_path"])),
            (
                "body",
                string_val(
                    "resolve_path($receiver_path, '.', type_ref).attribute('type_kind') in ['array','queue']",
                ),
            ),
        ]))
        .expect("well-formed @predicate_def: should parse");
        assert_eq!(def.name, "receiver_is_array");
        assert_eq!(def.args, vec!["receiver_path"]);
    }

    #[test]
    fn predicate_def_missing_name_rejected() {
        let err = parse_predicate_def_payload(object(vec![
            ("args", ident_list(&["p"])),
            ("body", string_val("has_fact(k, $p)")),
        ]))
        .expect_err("missing name should reject");
        assert!(err.contains("name"), "got: {}", err);
    }

    #[test]
    fn predicate_def_missing_body_rejected() {
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p"])),
        ]))
        .expect_err("missing body should reject");
        assert!(err.contains("body"), "got: {}", err);
    }

    #[test]
    fn predicate_def_unknown_field_rejected() {
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p"])),
            ("body", string_val("has_fact(k, $p)")),
            ("gibberish", bool_val(true)),
        ]))
        .expect_err("unknown field should reject");
        assert!(err.contains("gibberish"), "got: {}", err);
    }

    #[test]
    fn v_qdef_2_duplicate_args_rejected() {
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p", "p"])),
            ("body", string_val("has_fact(k, $p)")),
        ]))
        .expect_err("V-QDEF-2 should reject");
        assert!(err.contains("V-QDEF-2"), "got: {}", err);
    }

    #[test]
    fn v_qdef_3_unknown_primitive_rejected() {
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p"])),
            ("body", string_val("not_a_primitive($p)")),
        ]))
        .expect_err("V-QDEF-3 (unknown primitive) should reject");
        assert!(err.contains("V-QDEF-3"), "got: {}", err);
    }

    #[test]
    fn v_qdef_3_wrong_arity_rejected() {
        // has_fact takes 2 args; supply 1.
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p"])),
            ("body", string_val("has_fact($p)")),
        ]))
        .expect_err("V-QDEF-3 (wrong arity) should reject");
        assert!(err.contains("V-QDEF-3"), "got: {}", err);
    }

    #[test]
    fn v_qdef_4_unbound_arg_ref_rejected() {
        // body references $other but args only has $p.
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p"])),
            ("body", string_val("has_fact(k, $other)")),
        ]))
        .expect_err("V-QDEF-4 should reject");
        assert!(err.contains("V-QDEF-4"), "got: {}", err);
        assert!(err.contains("other"), "got: {}", err);
    }

    #[test]
    fn v_qdef_5_attribute_on_non_resolve_path_rejected() {
        // .attribute() only on resolve_path; has_fact.attribute(...) is bad.
        let err = parse_predicate_def_payload(object(vec![
            ("name", ident_val("foo")),
            ("args", ident_list(&["p"])),
            ("body", string_val("has_fact(k, $p).attribute('x') == 'y'")),
        ]))
        .expect_err("V-QDEF-5 should reject");
        assert!(err.contains("V-QDEF-5"), "got: {}", err);
    }

    #[test]
    fn v_qdef_1_shadowing_builtin_rejected() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "rule_a".to_string(),
            vec![predicate_def_annotation(object(vec![
                ("name", ident_val("has_fact")), // shadows a built-in
                ("args", ident_list(&["p"])),
                ("body", string_val("resolve_path($p, '.', type_ref)")),
            ]))],
        );
        let err = compile_semantic_runtime_annotations(&annotations)
            .expect_err("V-QDEF-1 (shadowing) should reject");
        assert!(err.contains("V-QDEF-1"), "got: {}", err);
        assert!(err.contains("shadows"), "got: {}", err);
    }

    #[test]
    fn v_qdef_1_conflicting_redeclaration_rejected() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "rule_a".to_string(),
            vec![predicate_def_annotation(object(vec![
                ("name", ident_val("foo")),
                ("args", ident_list(&["p"])),
                ("body", string_val("has_fact(ka, $p)")),
            ]))],
        );
        annotations.semantic_annotations.insert(
            "rule_b".to_string(),
            vec![predicate_def_annotation(object(vec![
                ("name", ident_val("foo")),
                ("args", ident_list(&["p"])),
                ("body", string_val("has_fact(kb, $p)")),
            ]))],
        );
        let err = compile_semantic_runtime_annotations(&annotations)
            .expect_err("V-QDEF-1 (conflicting redecl) should reject");
        assert!(err.contains("V-QDEF-1"), "got: {}", err);
    }

    #[test]
    fn predicate_def_registry_populated_and_identical_redecl_allowed() {
        let mut annotations = Annotations::default();
        let payload = || {
            object(vec![
                ("name", ident_val("receiver_is_array")),
                ("args", ident_list(&["p"])),
                (
                    "body",
                    string_val("resolve_path($p, '.', type_ref).attribute('type_kind') in ['array']"),
                ),
            ])
        };
        annotations
            .semantic_annotations
            .insert("rule_a".to_string(), vec![predicate_def_annotation(payload())]);
        annotations
            .semantic_annotations
            .insert("rule_b".to_string(), vec![predicate_def_annotation(payload())]);
        let compiled = compile_semantic_runtime_annotations(&annotations)
            .expect("identical re-decls should be OK");
        assert_eq!(compiled.predicate_defs_len(), 1);
        let def = compiled.predicate_def("receiver_is_array").expect("registered");
        assert_eq!(def.args, vec!["p"]);
    }

    #[test]
    fn evaluate_composed_predicate_receiver_is_array() {
        // The motivating end-to-end: a receiver_is_array composed predicate
        // evaluated against a state where `x` is an array and `y` is an int.
        let def = parse_predicate_def_payload(object(vec![
            ("name", ident_val("receiver_is_array")),
            ("args", ident_list(&["path"])),
            (
                "body",
                string_val(
                    "resolve_path($path, '.', type_ref).attribute('type_kind') in ['array','queue','dynamic_array']",
                ),
            ),
        ]))
        .expect("parse");

        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("x"),
            attributes: vec![UnifiedSemanticProperty {
                key: "type_kind".to_string(),
                value: UnifiedSemanticValue::Identifier("array".to_string()),
            }],
        });
        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("y"),
            attributes: vec![UnifiedSemanticProperty {
                key: "type_kind".to_string(),
                value: UnifiedSemanticValue::Identifier("int".to_string()),
            }],
        });

        // x is an array → predicate true.
        assert_eq!(
            state.evaluate_composed_predicate(&def, &["x".to_string()]),
            Some(true)
        );
        // y is an int → predicate false.
        assert_eq!(
            state.evaluate_composed_predicate(&def, &["y".to_string()]),
            Some(false)
        );
        // Unknown receiver → resolve_path Unresolved → attribute None →
        // membership cannot be evaluated → None (indeterminate).
        assert_eq!(
            state.evaluate_composed_predicate(&def, &["ghost".to_string()]),
            None
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.150`: a bare word means the same in a directive's value, in the body of a composed
    /// question and in an argument of one. The fifteen words of the value reader, and a name beside them.
    #[test]
    fn a_bare_word_reads_alike_in_a_directive_and_in_a_composed_question() {
        use crate::ast_pipeline::unified_semantic_ast::bare_word_value;
        const WORDS: [&str; 16] = [
            "true", "false", "yes", "no", "on", "off", "enabled", "disabled", "active", "inactive", "null", "nil", "none",
            "undefined", "void", "shared",
        ];
        let written = |word: &str| match bare_word_value(word) {
            Some(Some(truth)) => UnifiedSemanticValue::Boolean(truth),
            Some(None) => UnifiedSemanticValue::Null,
            None => UnifiedSemanticValue::Identifier(word.to_string()),
        };
        let define = |name: &str, args: &[&str], body: &str| PredicateDef {
            name: name.to_string(),
            args: args.iter().map(|arg| (*arg).to_string()).collect(),
            body: crate::ast_pipeline::parse_predicate_expression(body).expect("parse body"),
        };
        for stated in WORDS {
            for asked in WORDS {
                let mut state = SemanticRuntimeState::new();
                state.emit_fact(SemanticFactSpec {
                    kind: "mode".to_string(),
                    name: ident("m"),
                    attributes: vec![UnifiedSemanticProperty { key: "state".to_string(), value: written(stated) }],
                });
                state.set_predicate_defs(HashMap::from([
                    (
                        "in_body".to_string(),
                        define("in_body", &["k"], &format!("latest_fact_attribute_equals($k, state, {asked})")),
                    ),
                    (
                        "by_argument".to_string(),
                        define("by_argument", &["k", "w"], "latest_fact_attribute_equals($k, state, $w)"),
                    ),
                ]));
                let ask = |name: &str, args: Vec<UnifiedSemanticValue>| {
                    state.evaluate_predicate(&SemanticPredicateSpec {
                        name: name.to_string(),
                        args,
                        phase: SemanticPredicatePhase::Pre,
                        view: SemanticPredicateContentView::Raw,
                    })
                };
                let kind = UnifiedSemanticValue::Identifier("mode".to_string());
                let key = UnifiedSemanticValue::Identifier("state".to_string());
                let direct = ask("latest_fact_attribute_equals", vec![kind.clone(), key, written(asked)]);
                assert_eq!(direct, Some(written(stated) == written(asked)), "state: {stated}, asked: {asked}");
                assert_eq!(ask("in_body", vec![kind.clone()]), direct, "in the body: {stated}, {asked}");
                assert_eq!(ask("by_argument", vec![kind, written(asked)]), direct, "by argument: {stated}, {asked}");
            }
        }
        // A word that NAMES a kind or an attribute is its spelling; a quoted word is a text.
        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "active".to_string(),
            name: ident("m"),
            attributes: vec![UnifiedSemanticProperty {
                key: "on".to_string(),
                value: UnifiedSemanticValue::String("yes".to_string()),
            }],
        });
        for (body, answer) in [
            ("has_fact(active, m)", Some(true)),
            ("fact_count_at_least(active, 1)", Some(true)),
            ("latest_fact_attribute_equals(active, on, 'yes')", Some(true)),
            ("latest_fact_attribute_equals(active, on, yes)", Some(false)),
            ("$x == yes", Some(false)),
            ("$x in ['yes', none]", Some(true)),
            ("yes < no", None),
        ] {
            let def = define("q", &["x"], body);
            assert_eq!(state.evaluate_composed_predicate(&def, &["yes".to_string()]), answer, "{body}");
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.135`, part 5. Each text is a run of steps: a letter declares a thing of that name, `(`,
    /// `|` and `)` open a region, begin its next alternative and close it. The last letter is asked before it is declared.
    #[test]
    fn a_name_and_the_number_it_stands_at() {
        let step = |state: &mut SemanticRuntimeState, letter: char| {
            let mut emit = |kind: &str, name: &str| {
                state.emit_fact(SemanticFactSpec { kind: kind.to_string(), name: ident(name), attributes: vec![] });
            };
            match letter {
                '(' => emit("numbering", "open"),
                '|' => emit("numbering", "next"),
                ')' => emit("numbering", "close"),
                '.' => emit("thing", "thing"),
                _ => {
                    emit("thing", "thing");
                    emit("thing_name", &letter.to_string());
                }
            }
        };
        for (text, asked, elsewhere, otherwise) in [
            ("", 'a', false, false),
            ("a", 'b', false, false),
            ("a", 'a', true, false),
            ("(a|", 'a', false, false),
            ("(a|", 'b', false, true),
            ("(ab|", 'a', false, false),
            ("(ab|a", 'a', true, false),
            ("(...a|", 'a', true, false),
            ("(a|.", 'a', true, false),
            ("(ab|a", 'b', false, false),
            ("(a|b)", 'a', true, false),
            ("(a|a)", 'b', false, false),
            ("((a|a)b|.", 'b', false, false),
            // The first declaration that shares the name or the number decides: `b` stands at 1, so the `a` that shares
            // the number 2 is never reached; where the order is the other way round the number decides.
            ("b(a|", 'b', true, false),
            ("(ab|.", 'a', true, false),
            ("(.b|b", 'b', false, false),
            ("(.cb|.", 'b', false, true),
            ("(ba|.", 'b', true, false),
            ("(a|.b)(", 'a', true, false),
        ] {
            let mut state = SemanticRuntimeState::new();
            text.chars().for_each(|letter| step(&mut state, letter));
            let name = asked.to_string();
            for (question, answer) in [
                ("name_stands_at_another_number", elsewhere),
                ("next_number_bears_another_name", otherwise),
            ] {
                let args = ["thing_name", name.as_str(), "thing", "numbering"];
                let spec = number_question(question, &args, SemanticPredicatePhase::Post);
                assert_eq!(state.evaluate_predicate(&spec), Some(answer), "{question} of {asked} after {text:?}");
                let def = PredicateDef {
                    name: "q".to_string(),
                    args: vec!["n".to_string()],
                    body: crate::ast_pipeline::parse_predicate_expression(&format!(
                        "{question}(thing_name, $n, thing, numbering)"
                    ))
                    .expect("parse body"),
                };
                assert_eq!(state.evaluate_composed_predicate(&def, &[name.clone()]), Some(answer), "{question}, composed");
            }
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.150`: a call that no text could ever answer is refused when the grammar compiles.
    #[test]
    fn a_composed_question_with_the_wrong_arguments_is_refused_at_compile_time() {
        let defs = HashMap::from([(
            "says".to_string(),
            PredicateDef {
                name: "says".to_string(),
                args: vec!["k".to_string(), "w".to_string()],
                body: crate::ast_pipeline::parse_predicate_expression("has_fact($k, $w)").expect("parse body"),
            },
        )]);
        let check = |args: Vec<UnifiedSemanticValue>| {
            let question = SemanticRuntimeDirective::Predicate(SemanticPredicateSpec {
                name: "says".to_string(),
                args,
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            });
            super::check_composed_question_arguments([("r", &question)].into_iter(), &defs)
        };
        let word = |text: &str| UnifiedSemanticValue::Identifier(text.to_string());
        assert_eq!(check(vec![word("k"), UnifiedSemanticValue::Boolean(true)]), Ok(()));
        let short = check(vec![word("k")]).expect_err("one argument of two");
        assert!(short.contains("takes 2 argument(s)") && short.contains("got 1"), "{short}");
        let list = check(vec![word("k"), UnifiedSemanticValue::Array(vec![])]).expect_err("a list binds to nothing");
        assert!(list.contains("argument 2"), "{list}");
    }

    #[test]
    fn evaluate_composed_predicate_arity_mismatch_returns_none() {
        let def = PredicateDef {
            name: "foo".to_string(),
            args: vec!["a".to_string(), "b".to_string()],
            body: crate::ast_pipeline::parse_predicate_expression("has_fact($a, $b)")
                .expect("parse body"),
        };
        let state = SemanticRuntimeState::new();
        // Call with 1 arg but def expects 2.
        assert_eq!(
            state.evaluate_composed_predicate(&def, &["only_one".to_string()]),
            None
        );
    }

    #[test]
    fn composed_predicate_dispatches_via_evaluate_predicate() {
        // `.b.5.1.5.c`: after set_predicate_defs, evaluate_predicate
        // dispatches a non-built-in predicate name to its @predicate_def:
        // body. This is the wiring that makes a runtime
        // `@predicate <user-defined-name>` call actually fire.
        let def = parse_predicate_def_payload(object(vec![
            ("name", ident_val("receiver_is_array")),
            ("args", ident_list(&["path"])),
            (
                "body",
                string_val("resolve_path($path, '.', type_ref).attribute('type_kind') in ['array']"),
            ),
        ]))
        .expect("parse");

        let mut state = SemanticRuntimeState::new();
        let mut defs = std::collections::HashMap::new();
        defs.insert("receiver_is_array".to_string(), def);
        state.set_predicate_defs(defs);

        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("arr"),
            attributes: vec![UnifiedSemanticProperty {
                key: "type_kind".to_string(),
                value: UnifiedSemanticValue::Identifier("array".to_string()),
            }],
        });

        // evaluate_predicate with the user-defined name dispatches to the
        // composed body — "arr" is an array → true.
        let spec = SemanticPredicateSpec {
            name: "receiver_is_array".to_string(),
            args: vec![UnifiedSemanticValue::Identifier("arr".to_string())],
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        };
        assert_eq!(state.evaluate_predicate(&spec), Some(true));

        // A non-built-in name with no registered @predicate_def → None
        // (indeterminate — unchanged from pre-.c behaviour).
        let unknown = SemanticPredicateSpec {
            name: "totally_unknown".to_string(),
            args: vec![],
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        };
        assert_eq!(state.evaluate_predicate(&unknown), None);

        // Without set_predicate_defs, even a known name is not dispatched.
        let bare_state = SemanticRuntimeState::new();
        assert_eq!(bare_state.evaluate_predicate(&spec), None);
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.2` branch-by-predicate — verify the EXISTING `phase: branch`
    // mechanism dispatches composed predicates with no new primitive.
    // -------------------------------------------------------------------------

    #[test]
    fn branch_phase_composed_predicate_dispatches_via_content_aware_entry() {
        // `.b.5.2`: the generated branch-predicate codegen
        // (`ast_based_generator.rs` ~L2541) routes every `phase: branch`
        // predicate through `evaluate_content_aware_predicate`. That entry
        // point handles the `content_kind_is` built-in, then falls through to
        // `evaluate_predicate`, which (since `.b.5.1.5.c`) dispatches a
        // user-defined name to its `@predicate_def:` composed body. So a
        // composed predicate used as a branch predicate already works
        // end-to-end with NO new branch-by-predicate engine primitive.
        //
        // This test pins that path: a `phase: Branch` composed-predicate spec,
        // evaluated through `evaluate_content_aware_predicate` (the exact
        // codegen entry point), fires the composed body.
        let def = parse_predicate_def_payload(object(vec![
            ("name", ident_val("receiver_is_array")),
            ("args", ident_list(&["path"])),
            (
                "body",
                string_val("resolve_path($path, '.', type_ref).attribute('type_kind') in ['array']"),
            ),
        ]))
        .expect("parse");

        let mut state = SemanticRuntimeState::new();
        let mut defs = std::collections::HashMap::new();
        defs.insert("receiver_is_array".to_string(), def);
        state.set_predicate_defs(defs);

        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("arr"),
            attributes: vec![UnifiedSemanticProperty {
                key: "type_kind".to_string(),
                value: UnifiedSemanticValue::Identifier("array".to_string()),
            }],
        });
        state.emit_fact(SemanticFactSpec {
            kind: "variable_binding".to_string(),
            name: ident("scalar"),
            attributes: vec![UnifiedSemanticProperty {
                key: "type_kind".to_string(),
                value: UnifiedSemanticValue::Identifier("int".to_string()),
            }],
        });

        // The branch-predicate codegen passes the rule's raw + shaped content;
        // a composed predicate does not consult it — dummy content suffices.
        let raw_content = ParseContent::Terminal("arr");
        let shaped_content = ParseContent::TransformedTerminal("arr".to_string());

        // `arr` is an array → branch predicate true → the branch is taken.
        let arr_spec = SemanticPredicateSpec {
            name: "receiver_is_array".to_string(),
            args: vec![UnifiedSemanticValue::Identifier("arr".to_string())],
            phase: SemanticPredicatePhase::Branch,
            view: SemanticPredicateContentView::Raw,
        };
        assert_eq!(
            state.evaluate_content_aware_predicate(&arr_spec, &raw_content, &shaped_content),
            Some(true),
        );

        // `scalar` is an int → branch predicate false → the codegen sets
        // `branch_predicate_blocked = true` and skips the branch.
        let scalar_spec = SemanticPredicateSpec {
            name: "receiver_is_array".to_string(),
            args: vec![UnifiedSemanticValue::Identifier("scalar".to_string())],
            phase: SemanticPredicatePhase::Branch,
            view: SemanticPredicateContentView::Raw,
        };
        assert_eq!(
            state.evaluate_content_aware_predicate(&scalar_spec, &raw_content, &shaped_content),
            Some(false),
        );

        // Unknown receiver → resolve_path Unresolved → composed body
        // indeterminate → None. The codegen's `None => {}` arm treats this as
        // "no signal" (branch NOT blocked) — same as for built-in predicates.
        // Whether an unknown receiver should hard-block the array-method
        // branch is a CONSUMER-pass (`.b.6.2`) concern: the consumer's
        // composed body can be authored to yield `Some(false)` for the
        // unknown case, or rely on branch ordering. Pinned here so `.b.6.2`
        // inherits the documented contract.
        let ghost_spec = SemanticPredicateSpec {
            name: "receiver_is_array".to_string(),
            args: vec![UnifiedSemanticValue::Identifier("ghost".to_string())],
            phase: SemanticPredicatePhase::Branch,
            view: SemanticPredicateContentView::Raw,
        };
        assert_eq!(
            state.evaluate_content_aware_predicate(&ghost_spec, &raw_content, &shaped_content),
            None,
        );
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.3` exportable-fact-kind derivation — schema-driven library
    // export eligibility.
    // -------------------------------------------------------------------------

    #[test]
    fn a_grammar_that_declares_no_fact_kind_exports_nothing() {
        let compiled = CompiledSemanticRuntimeAnnotations::default();
        assert_eq!(compiled.fact_kinds_len(), 0);
        assert!(compiled.exportable_fact_kinds().is_empty());
    }

    #[test]
    fn exportable_fact_kinds_honours_declared_exportable_flag() {
        // Once a grammar declares its schema, the per-kind `exportable` flag
        // is authoritative — declared-exportable kinds are returned, others
        // are not.
        let mut compiled = CompiledSemanticRuntimeAnnotations::default();
        compiled.fact_kinds.insert(
            "class_decl".to_string(),
            FactKindDecl {
                name: "class_decl".to_string(),
                exportable: true,
                ..FactKindDecl::default()
            },
        );
        compiled.fact_kinds.insert(
            "variable_binding".to_string(),
            FactKindDecl {
                name: "variable_binding".to_string(),
                exportable: false,
                ..FactKindDecl::default()
            },
        );
        let exportable = compiled.exportable_fact_kinds();
        assert_eq!(exportable.len(), 1);
        assert!(exportable.contains("class_decl"));
        assert!(!exportable.contains("variable_binding"));
    }

    #[test]
    fn exportable_fact_kinds_empty_when_schema_declared_but_none_exportable() {
        // A grammar that declares fact kinds but marks them all
        // `exportable: false` exports nothing.
        let mut compiled = CompiledSemanticRuntimeAnnotations::default();
        compiled.fact_kinds.insert(
            "internal_marker".to_string(),
            FactKindDecl {
                name: "internal_marker".to_string(),
                exportable: false,
                ..FactKindDecl::default()
            },
        );
        assert!(compiled.exportable_fact_kinds().is_empty());
    }

    // -------------------------------------------------------------------------
    // `.3.3.4.b.5.1.6` observability tests — counters, dump_facts, explain.
    // -------------------------------------------------------------------------

    use super::FactFilter;

    #[test]
    fn counters_track_emit_scope_rollback() {
        let mut state = SemanticRuntimeState::new();
        // Fresh state: all counters zero.
        assert_eq!(state.counters().facts_emitted, 0);
        assert_eq!(state.counters().scopes_opened, 0);

        // Emit 3 facts.
        for i in 0..3 {
            state.emit_fact(SemanticFactSpec {
                kind: "k".to_string(),
                name: ident(&format!("f{}", i)),
                attributes: vec![],
            });
        }
        assert_eq!(state.counters().facts_emitted, 3);

        // Open + close a scope.
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("C")),
        });
        assert_eq!(state.counters().scopes_opened, 1);
        let checkpoint = state.checkpoint();
        // Emit 2 more inside the speculative region.
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("spec1"),
            attributes: vec![],
        });
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("spec2"),
            attributes: vec![],
        });
        assert_eq!(state.counters().facts_emitted, 5);
        // Roll back.
        state.rollback_to(checkpoint);
        assert_eq!(state.counters().rollbacks, 1);
        assert_eq!(state.counters().facts_rolled_back, 2);
        // facts_emitted is cumulative — it counts the speculative emits too
        // (they were performed, then rolled back).
        assert_eq!(state.counters().facts_emitted, 5);

        state.close_scope(&SemanticCloseScopeSpec { kind: None, name: None });
        assert_eq!(state.counters().scopes_closed, 1);
    }

    #[test]
    fn rollback_classification_counters_track_protocol_exposure() {
        // RGX-0078.5.i.5 (P3c scout) — the checkpoint/delta-protocol exposure
        // classification recorded by `rollback_to_labeled`.
        use super::RollbackLabel;
        let mut state = SemanticRuntimeState::new();

        // 1. A zero-change speculation rollback (the try_parse Err shape) is
        //    UNCHANGED and non-tournament. `RGX-0078.5.j.4` (K3d, semantics;
        //    K4a, representation — the checkpoint records `chain_len`, no
        //    content): the `rollbacks_nonempty_chain` counter means "the
        //    checkpoint had a NON-ROOT chain" (`chain_len > 1`) — a root-only
        //    rollback does not increment it (pre-K3d the never-empty chain
        //    made this counter degenerate: it incremented on every rollback).
        let cp = state.checkpoint();
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.counters().rollbacks, 1);
        assert_eq!(state.counters().rollbacks_unchanged, 1);
        assert_eq!(state.counters().rollbacks_tournament, 0);
        assert_eq!(state.counters().rollbacks_tournament_unchanged, 0);
        assert_eq!(state.counters().rollbacks_nonempty_chain, 0);

        // 2. A zero-change TOURNAMENT cleanup counts in both tournament
        //    buckets (this is the empty-delta-extraction population).
        let cp = state.checkpoint();
        state.rollback_to_labeled(
            cp,
            RollbackLabel::C3bBranchCleanup { rule: "r", branch: 1, total: 2 },
        );
        assert_eq!(state.counters().rollbacks_unchanged, 2);
        assert_eq!(state.counters().rollbacks_tournament, 1);
        assert_eq!(state.counters().rollbacks_tournament_unchanged, 1);

        // 3. A tournament cleanup that discards a fact is CHANGED — it counts
        //    as tournament but not as unchanged.
        let cp = state.checkpoint();
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("spec"),
            attributes: vec![],
        });
        state.rollback_to_labeled(
            cp,
            RollbackLabel::C3bBranchCleanup { rule: "r", branch: 2, total: 2 },
        );
        assert_eq!(state.counters().rollbacks_unchanged, 2);
        assert_eq!(state.counters().rollbacks_tournament, 2);
        assert_eq!(state.counters().rollbacks_tournament_unchanged, 1);

        // 4. A rollback that discards ONLY a deferred obligation is CHANGED
        //    for classification purposes even though obligations never bump
        //    the write epoch — the one condition an epoch-only fast path
        //    would miss (the soundness pin for any future O(1) gate).
        let cp = state.checkpoint();
        state.enqueue_deferred_obligation(
            SemanticPredicateSpec {
                name: "has_fact".to_string(),
                args: vec![],
                phase: SemanticPredicatePhase::Final,
                view: SemanticPredicateContentView::default(),
            },
            0,
        );
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.counters().rollbacks, 4);
        assert_eq!(state.counters().rollbacks_unchanged, 2);
        // K3d: all four checkpoints above were depth-1 (root-only) — the
        // non-root-chain counter never moved.
        assert_eq!(state.counters().rollbacks_nonempty_chain, 0);
        // The obligation itself was discarded by the rollback.
        assert_eq!(state.deferred_obligation_count(), 0);

        // 5. K3d positive direction (K4a-preserved): a checkpoint taken with a
        //    real (non-root) scope open DOES count (`chain_len == 2`), and the
        //    rollback leaves/restores the deeper chain exactly.
        state.open_scope(SemanticScopeSpec {
            kind: super::SemanticScopeKind::Custom("class".to_string()),
            name: Some(ident("C")),
        });
        let chain_with_scope: Vec<super::ScopeId> = state.active_chain().to_vec();
        assert_eq!(chain_with_scope.len(), 2);
        let cp = state.checkpoint();
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.counters().rollbacks, 5);
        assert_eq!(state.counters().rollbacks_nonempty_chain, 1);
        assert_eq!(state.active_chain(), chain_with_scope.as_slice());
    }

    #[test]
    fn bare_rollback_skips_only_the_chain_diagnostic_on_both_paths() {
        // RGX-0078.5.j.4 (`-0201`) — the bare twin's ONLY delta vs
        // `rollback_to_labeled` is the diagnostic-only
        // `rollbacks_nonempty_chain` classification (the documented
        // observed-parse boundary). Rollback semantics, the telemetry
        // quartet, and required memo-taint state are identical.
        use super::RollbackLabel;
        let mut state = SemanticRuntimeState::new();
        state.open_scope(SemanticScopeSpec {
            kind: super::SemanticScopeKind::Custom("class".to_string()),
            name: Some(ident("C")),
        });
        let chain_with_scope: Vec<super::ScopeId> = state.active_chain().to_vec();
        assert_eq!(chain_with_scope.len(), 2);

        // 1. FAST path (unchanged store, non-root chain): the bare twin
        //    counts the rollback + unchanged telemetry but NOT the chain
        //    diagnostic; the observed variant counts all three.
        let cp = state.checkpoint();
        state.rollback_to_labeled_bare(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.counters().rollbacks, 1);
        assert_eq!(state.counters().rollbacks_unchanged, 1);
        assert_eq!(state.counters().rollbacks_nonempty_chain, 0);
        let cp = state.checkpoint();
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.counters().rollbacks, 2);
        assert_eq!(state.counters().rollbacks_nonempty_chain, 1);

        // 2. SLOW path (a discarded fact forces the outlined path): identical
        //    rollback effects; the chain diagnostic moves only for the
        //    observed variant. Tournament telemetry ticks on BOTH variants.
        let cp = state.checkpoint();
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("bare"),
            attributes: vec![],
        });
        state.rollback_to_labeled_bare(
            cp,
            RollbackLabel::C3bBranchCleanup { rule: "r", branch: 1, total: 2 },
        );
        assert_eq!(state.facts().len(), 0);
        assert_eq!(state.counters().rollbacks, 3);
        assert_eq!(state.counters().rollbacks_tournament, 1);
        assert_eq!(state.counters().rollbacks_nonempty_chain, 1);
        assert_eq!(state.active_chain(), chain_with_scope.as_slice());
        let cp = state.checkpoint();
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("observed"),
            attributes: vec![],
        });
        state.rollback_to_labeled(
            cp,
            RollbackLabel::C3bBranchCleanup { rule: "r", branch: 2, total: 2 },
        );
        assert_eq!(state.facts().len(), 0);
        assert_eq!(state.counters().rollbacks, 4);
        assert_eq!(state.counters().rollbacks_tournament, 2);
        assert_eq!(state.counters().rollbacks_nonempty_chain, 2);
        assert_eq!(state.active_chain(), chain_with_scope.as_slice());
    }

    #[test]
    fn epoch_fast_path_is_equivalent_to_the_slow_path() {
        // RGX-0078.5.i.5 P3c-i — the O(1) unchanged-store fast path in
        // `extract_delta_since` / `rollback_to_labeled` must be observably
        // identical to the slow path it shortcuts.
        use super::RollbackLabel;
        let mut state = SemanticRuntimeState::new();

        // 1. Unchanged store ⇒ the extract fast path fires: the delta is
        //    empty (so every guarded `apply_delta` site skips it), exactly as
        //    the slow path's delta would have been.
        let cp = state.checkpoint();
        let delta = state.extract_delta_since(&cp);
        assert!(delta.is_empty());

        // 2. A changed store bypasses the fast path and captures the change.
        let cp = state.checkpoint();
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("f"),
            attributes: vec![],
        });
        let delta = state.extract_delta_since(&cp);
        assert!(!delta.is_empty());
        assert_eq!(delta.new_facts.len(), 1);
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.facts.len(), 0);

        // 3. The epoch-blind mutation: an enqueued `phase: final` obligation
        //    must defeat BOTH fast paths (the deferred-length check) — the
        //    delta carries the obligation, and the rollback truncates it.
        let cp = state.checkpoint();
        state.enqueue_deferred_obligation(
            SemanticPredicateSpec {
                name: "has_fact".to_string(),
                args: vec![],
                phase: SemanticPredicatePhase::Final,
                view: SemanticPredicateContentView::default(),
            },
            0,
        );
        let delta = state.extract_delta_since(&cp);
        assert!(!delta.is_empty());
        assert_eq!(delta.new_obligations.len(), 1);
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.deferred_obligation_count(), 0);

        // 4. Scope open/close bumps the epoch, so a scope-touching branch
        //    bypasses the fast path and the rollback restores the chain.
        let chain_before = state.active_chain.clone();
        let cp = state.checkpoint();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("C")),
        });
        let delta = state.extract_delta_since(&cp);
        assert!(!delta.is_empty());
        assert_eq!(delta.new_scope_nodes.len(), 1);
        state.rollback_to_labeled(cp, RollbackLabel::TryParseErr(Some("r")));
        assert_eq!(state.active_chain, chain_before);

        // 5. Counter equivalence on the fast path: a no-op tournament cleanup
        //    classifies exactly as the slow path would (see the sibling
        //    classification test for the slow-path pins).
        let rollbacks_before = state.counters().rollbacks;
        let unchanged_before = state.counters().rollbacks_unchanged;
        let cp = state.checkpoint();
        state.rollback_to_labeled(
            cp,
            RollbackLabel::C3bBranchCleanup { rule: "r", branch: 1, total: 2 },
        );
        assert_eq!(state.counters().rollbacks, rollbacks_before + 1);
        assert_eq!(state.counters().rollbacks_unchanged, unchanged_before + 1);
    }

    #[test]
    fn counters_track_imported_facts() {
        let mut state = SemanticRuntimeState::new();
        state.push_fact_record(SemanticFactRecord {
            kind: "type_binding".to_string(),
            name: ident("ImportedT"),
            scope_depth: 0,
            scope_id: super::ScopeId::ROOT,
            attributes: vec![],
        });
        assert_eq!(state.counters().facts_imported, 1);
        assert_eq!(state.counters().facts_emitted, 0);
    }

    #[test]
    fn dump_facts_filters_by_kind_and_scope() {
        let mut state = SemanticRuntimeState::new();
        // Two type_binding in root, one variable_binding in a class scope.
        emit_with_attrs(&mut state, "type_binding", "T1", vec![]);
        emit_with_attrs(&mut state, "type_binding", "T2", vec![]);
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(ident("C")),
        });
        let class_id = state.current_scope_id();
        emit_with_attrs(&mut state, "variable_binding", "v", vec![]);

        // No filter → all 3.
        assert_eq!(state.dump_facts(&FactFilter::default()).count(), 3);
        // Filter by kind.
        assert_eq!(
            state
                .dump_facts(&FactFilter {
                    kind: Some("type_binding".to_string()),
                    scope_id: None,
                })
                .count(),
            2
        );
        // Filter by kind case-insensitively.
        assert_eq!(
            state
                .dump_facts(&FactFilter {
                    kind: Some("TYPE_BINDING".to_string()),
                    scope_id: None,
                })
                .count(),
            2
        );
        // Filter by scope.
        assert_eq!(
            state
                .dump_facts(&FactFilter {
                    kind: None,
                    scope_id: Some(class_id),
                })
                .count(),
            1
        );
        // Kind AND scope.
        assert_eq!(
            state
                .dump_facts(&FactFilter {
                    kind: Some("variable_binding".to_string()),
                    scope_id: Some(class_id),
                })
                .count(),
            1
        );
        assert_eq!(
            state
                .dump_facts(&FactFilter {
                    kind: Some("type_binding".to_string()),
                    scope_id: Some(class_id),
                })
                .count(),
            0
        );
    }

    #[test]
    fn explain_has_fact_reports_index_and_candidate_count() {
        let mut state = SemanticRuntimeState::new();
        // Two facts of kind k named "dup" (duplicate-in-scope allowed).
        emit_with_attrs(&mut state, "k", "dup", vec![]);
        emit_with_attrs(&mut state, "k", "dup", vec![]);
        emit_with_attrs(&mut state, "k", "unique", vec![]);

        let plan = state.explain_has_fact("k", &ident("dup"));
        assert!(plan.index_used.contains("by_scope_and_name"), "got: {}", plan.index_used);
        assert_eq!(plan.candidate_count, 2);

        let plan = state.explain_has_fact("k", &ident("unique"));
        assert_eq!(plan.candidate_count, 1);

        let plan = state.explain_has_fact("k", &ident("absent"));
        assert_eq!(plan.candidate_count, 0);
    }

    #[test]
    fn eval_predicate_expr_boolean_combinators() {
        // && / || / ! over has_fact calls.
        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "k".to_string(),
            name: ident("present"),
            attributes: vec![],
        });
        let def = |body: &str| PredicateDef {
            name: "p".to_string(),
            args: vec![],
            body: crate::ast_pipeline::parse_predicate_expression(body).expect("parse"),
        };
        // has_fact(k, present) && !has_fact(k, absent)  → true && !false → true
        assert_eq!(
            state.evaluate_composed_predicate(
                &def("has_fact(k, present) && !has_fact(k, absent)"),
                &[]
            ),
            Some(true)
        );
        // has_fact(k, absent) || has_fact(k, present)  → false || true → true
        assert_eq!(
            state.evaluate_composed_predicate(
                &def("has_fact(k, absent) || has_fact(k, present)"),
                &[]
            ),
            Some(true)
        );
        // has_fact(k, absent) && has_fact(k, present)  → false && _ → false
        assert_eq!(
            state.evaluate_composed_predicate(
                &def("has_fact(k, absent) && has_fact(k, present)"),
                &[]
            ),
            Some(false)
        );
    }

    #[test]
    fn fact_kind_registry_populated_from_directives() {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "some_rule".to_string(),
            vec![fact_kind_annotation(object(vec![
                ("name", ident_val("variable_binding")),
                ("attributes", ident_list(&["name", "type_kind"])),
                ("required", ident_list(&["name"])),
                ("exportable", bool_val(true)),
            ]))],
        );
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.fact_kinds_len(), 1);
        let decl = compiled.fact_kind("variable_binding").expect("registered");
        assert_eq!(decl.attributes, vec!["name", "type_kind"]);
        assert_eq!(decl.required, vec!["name"]);
        assert!(decl.exportable);
    }

    // ── WS-DIRECTIVE.2: the grammar-level `@whitespace_sensitive:` directive ──

    fn whitespace_sensitive_annotation(payload: UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "whitespace_sensitive".to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        }
    }

    fn annotations_with_ws_directives(payloads: Vec<UnifiedSemanticValue>) -> Annotations {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "entry_rule".to_string(),
            payloads
                .into_iter()
                .map(whitespace_sensitive_annotation)
                .collect(),
        );
        annotations
    }

    // ── ENGINE-UNIVERSAL-SERVICES.129: the grammar-level `@whitespace_characters:` directive ──

    fn whitespace_characters_annotations(payloads: Vec<UnifiedSemanticValue>) -> Annotations {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "entry_rule".to_string(),
            payloads
                .into_iter()
                .map(|payload| SemanticAnnotation::Named {
                    name: "whitespace_characters".to_string(),
                    ast: UnifiedSemanticAST::Structured {
                        canonical: String::new(),
                        value: payload,
                    },
                })
                .collect(),
        );
        annotations
    }

    fn names(list: &[&str]) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Array(
            list.iter()
                .map(|name| UnifiedSemanticValue::String((*name).to_string()))
                .collect(),
        )
    }

    const ENGINE_FOUR: [&str; 4] = ["space", "horizontal_tab", "line_feed", "carriage_return"];

    #[test]
    fn layout_whitespace_absent_directive_is_the_engines_four() {
        let annotations = Annotations::default();
        assert_eq!(compile_layout_whitespace(&annotations), Ok(None));
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        let whitespace = compiled.layout_whitespace();
        assert_eq!(whitespace, LayoutWhitespace::default());
        assert!(whitespace.extra_characters().is_empty());
        for byte in [b' ', b'\t', b'\n', b'\r'] {
            assert_eq!(whitespace.leading_length(&[byte, b'x']), Some(1));
        }
        // A form feed, a vertical tab and a no-break space are no white space unless the grammar says so.
        assert_eq!(whitespace.leading_length(b"\x0cx"), None);
        assert_eq!(whitespace.leading_length(b"\x0bx"), None);
        assert_eq!(whitespace.leading_length("\u{a0}x".as_bytes()), None);
        assert_eq!(whitespace.leading_length(b""), None);
    }

    #[test]
    fn layout_whitespace_declares_the_named_characters_and_no_other() {
        // IEEE 1800 5.3: spaces, tabs, newlines and formfeeds.
        let mut sv = ENGINE_FOUR.to_vec();
        sv.push("form_feed");
        let compiled =
            compile_semantic_runtime_annotations(&whitespace_characters_annotations(vec![names(&sv)])).expect("compile");
        let whitespace = compiled.layout_whitespace();
        assert_eq!(whitespace.extra_characters(), vec!['\u{000C}']);
        assert_eq!(whitespace.leading_length(b"\x0cx"), Some(1));
        assert_eq!(whitespace.leading_length(b"\x0bx"), None, "5.3 names no vertical tab");
        assert_eq!(whitespace.leading_length("\u{a0}x".as_bytes()), None);

        // IEEE 1076 15.3: SPACE or NBSP, a format effector, or the end of a line. The no-break space is two bytes.
        let mut vhdl = ENGINE_FOUR.to_vec();
        vhdl.extend(["no_break_space", "form_feed", "vertical_tab"]);
        let compiled =
            compile_semantic_runtime_annotations(&whitespace_characters_annotations(vec![names(&vhdl)])).expect("compile");
        let whitespace = compiled.layout_whitespace();
        assert_eq!(whitespace.extra_characters(), vec!['\u{000B}', '\u{000C}', '\u{00A0}'], "the vocabulary's order");
        assert_eq!(whitespace.leading_length("\u{a0}x".as_bytes()), Some(2));
        assert_eq!(whitespace.leading_length(b"\x0bx"), Some(1));
        assert_eq!(whitespace.leading_length(&[0xC2]), None, "half a no-break space is no character");
        assert_eq!(whitespace.leading_length("\u{a1}".as_bytes()), None, "the neighbouring character is not it");
    }

    #[test]
    fn layout_whitespace_identical_duplicates_are_allowed_and_conflicts_refused() {
        let mut sv = ENGINE_FOUR.to_vec();
        sv.push("form_feed");
        let same = whitespace_characters_annotations(vec![names(&sv), names(&sv)]);
        assert_eq!(
            compile_layout_whitespace(&same).expect("identical duplicates").map(|w| w.extra_characters()),
            Some(vec!['\u{000C}'])
        );
        let conflict = whitespace_characters_annotations(vec![names(&sv), names(&ENGINE_FOUR)]);
        let err = compile_layout_whitespace(&conflict).expect_err("conflict must error");
        assert!(err.contains("declared more than once with conflicting payloads"), "{err}");
    }

    #[test]
    fn layout_whitespace_refuses_what_it_cannot_honour() {
        let cases: Vec<(UnifiedSemanticValue, &str)> = vec![
            (names(&["space", "horizontal_tab", "line_feed", "carriage_return", "tabulator"]), "unknown character name 'tabulator'"),
            (names(&["space", "horizontal_tab", "line_feed", "carriage_return", "form_feed", "form_feed"]), "'form_feed' is named twice"),
            (names(&["space", "horizontal_tab", "line_feed", "form_feed"]), "the set must hold 'carriage_return'"),
            (names(&[]), "the set must hold 'space'"),
            (UnifiedSemanticValue::String("form_feed".to_string()), "is not a list"),
        ];
        for (payload, wanted) in cases {
            let err = compile_layout_whitespace(&whitespace_characters_annotations(vec![payload.clone()]))
                .expect_err("must be refused");
            assert!(err.contains(wanted), "payload {payload:?}: {err}");
            // The whole compile refuses too: codegen never runs on a declaration it cannot honour.
            assert!(compile_semantic_runtime_annotations(&whitespace_characters_annotations(vec![payload])).is_err());
        }
    }

    #[test]
    fn layout_sensitivity_absent_directive_defaults_whitespace_insensitive() {
        let annotations = Annotations::default();
        assert_eq!(compile_layout_sensitivity(&annotations), Ok(None));
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.layout_sensitivity(), LayoutSensitivity::default());
    }

    #[test]
    fn layout_sensitivity_scalar_true_declares_full_sensitivity() {
        // Both the typed Boolean payload and the textual `true` spelling.
        for payload in [bool_val(true), ident_val("true")] {
            let annotations = annotations_with_ws_directives(vec![payload]);
            let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
            assert_eq!(compiled.layout_sensitivity(), LayoutSensitivity::FULL);
        }
    }

    #[test]
    fn layout_sensitivity_scalar_false_is_the_explicit_default() {
        let annotations = annotations_with_ws_directives(vec![bool_val(false)]);
        assert_eq!(
            compile_layout_sensitivity(&annotations),
            Ok(Some(LayoutSensitivity::default()))
        );
    }

    #[test]
    fn layout_sensitivity_granular_object_sets_only_named_facets() {
        // The systemverilog_preprocessor shape: regex tokens only.
        let annotations = annotations_with_ws_directives(vec![object(vec![(
            "regex_tokens",
            bool_val(true),
        )])]);
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(
            compiled.layout_sensitivity(),
            LayoutSensitivity {
                terminals: false,
                regex_tokens: true,
                trailing: false,
            }
        );
    }

    #[test]
    fn layout_sensitivity_identical_duplicate_declarations_are_allowed() {
        let annotations =
            annotations_with_ws_directives(vec![bool_val(true), ident_val("true")]);
        assert_eq!(
            compile_layout_sensitivity(&annotations),
            Ok(Some(LayoutSensitivity::FULL))
        );
    }

    #[test]
    fn layout_sensitivity_conflicting_declarations_are_a_hard_error() {
        let annotations = annotations_with_ws_directives(vec![
            bool_val(true),
            object(vec![("terminals", bool_val(true))]),
        ]);
        let err = compile_layout_sensitivity(&annotations).expect_err("conflict must error");
        assert!(
            err.contains("conflicting payloads"),
            "error should name the conflict: {err}"
        );
        // The full compile pass must surface the same error.
        assert!(compile_semantic_runtime_annotations(&annotations).is_err());
    }

    #[test]
    fn layout_sensitivity_unknown_field_is_a_hard_error() {
        let annotations =
            annotations_with_ws_directives(vec![object(vec![("tokens", bool_val(true))])]);
        let err = compile_layout_sensitivity(&annotations).expect_err("unknown field must error");
        assert!(
            err.contains("unknown field 'tokens'"),
            "error should name the field: {err}"
        );
    }

    #[test]
    fn layout_sensitivity_non_boolean_field_value_is_a_hard_error() {
        let annotations = annotations_with_ws_directives(vec![object(vec![(
            "terminals",
            ident_val("yes"),
        )])]);
        let err = compile_layout_sensitivity(&annotations).expect_err("non-bool must error");
        assert!(
            err.contains("must be a boolean"),
            "error should explain the type: {err}"
        );
    }

    // ── DEFAULT-PROFILE.2: the grammar-level `@default_profile:` directive ──

    fn default_profile_annotation(payload: UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "default_profile".to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        }
    }

    fn annotations_with_default_profile_directives(
        payloads: Vec<UnifiedSemanticValue>,
    ) -> Annotations {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "entry_rule".to_string(),
            payloads
                .into_iter()
                .map(default_profile_annotation)
                .collect(),
        );
        annotations
    }

    #[test]
    fn default_profile_absent_directive_stays_unset() {
        let annotations = Annotations::default();
        assert_eq!(compile_default_profile(&annotations), Ok(None));
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.default_profile(), None);
    }

    #[test]
    fn default_profile_scalar_identifier_declares_the_default() {
        let annotations =
            annotations_with_default_profile_directives(vec![ident_val("pcre2")]);
        assert_eq!(
            compile_default_profile(&annotations),
            Ok(Some("pcre2".to_string()))
        );
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.default_profile(), Some("pcre2"));
    }

    #[test]
    fn default_profile_identical_duplicate_declarations_are_allowed() {
        let annotations = annotations_with_default_profile_directives(vec![
            ident_val("pcre2"),
            ident_val("pcre2"),
        ]);
        assert_eq!(
            compile_default_profile(&annotations),
            Ok(Some("pcre2".to_string()))
        );
    }

    #[test]
    fn default_profile_conflicting_declarations_are_a_hard_error() {
        let annotations = annotations_with_default_profile_directives(vec![
            ident_val("pcre2"),
            ident_val("relaxed"),
        ]);
        let err = compile_default_profile(&annotations).expect_err("conflict must error");
        assert!(
            err.contains("conflicting payloads"),
            "error should name the conflict: {err}"
        );
        // The full compile pass must surface the same error.
        assert!(compile_semantic_runtime_annotations(&annotations).is_err());
    }

    #[test]
    fn default_profile_empty_payload_is_a_hard_error() {
        let annotations =
            annotations_with_default_profile_directives(vec![UnifiedSemanticValue::String(
                "  ".to_string(),
            )]);
        let err = compile_default_profile(&annotations).expect_err("empty must error");
        assert!(err.contains("empty"), "error should say empty: {err}");
    }

    #[test]
    fn default_profile_non_scalar_payload_is_a_hard_error() {
        let annotations = annotations_with_default_profile_directives(vec![object(vec![(
            "profile",
            ident_val("pcre2"),
        )])]);
        let err = compile_default_profile(&annotations).expect_err("non-scalar must error");
        assert!(
            err.contains("non-scalar"),
            "error should say non-scalar: {err}"
        );
    }

    #[test]
    fn default_profile_non_identifier_payload_is_a_hard_error() {
        let annotations =
            annotations_with_default_profile_directives(vec![UnifiedSemanticValue::String(
                "pc re2".to_string(),
            )]);
        let err = compile_default_profile(&annotations).expect_err("non-identifier must error");
        assert!(
            err.contains("identifier-shaped"),
            "error should explain the shape: {err}"
        );
    }

    // ── PROFILE-ALIAS.2: the grammar-level `@profile_alias:` directive ──

    fn profile_alias_annotation(payload: UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "profile_alias".to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        }
    }

    fn profiles_list_annotation(list: &str) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "profiles".to_string(),
            ast: UnifiedSemanticAST::from_named_payload("profiles", list),
        }
    }

    fn annotations_with_profile_alias(
        alias_payloads: Vec<UnifiedSemanticValue>,
        profiles_lists: Vec<&str>,
    ) -> Annotations {
        let mut annotations = Annotations::default();
        let mut entries: Vec<SemanticAnnotation> = alias_payloads
            .into_iter()
            .map(profile_alias_annotation)
            .collect();
        entries.extend(profiles_lists.into_iter().map(profiles_list_annotation));
        annotations
            .semantic_annotations
            .insert("entry_rule".to_string(), entries);
        annotations
    }

    #[test]
    fn profile_alias_absent_directive_stays_unset_and_resolve_passes_through() {
        let annotations = Annotations::default();
        assert_eq!(compile_profile_aliases(&annotations), Ok(None));
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.profile_aliases(), None);
        assert_eq!(compiled.resolve_profile_alias("2017"), "2017");
    }

    #[test]
    fn profile_alias_maps_merge_across_declarations_with_lowercased_keys() {
        let annotations = annotations_with_profile_alias(
            vec![
                object(vec![("2017", ident_val("sv_2017"))]),
                object(vec![("IEEE1800-2017", ident_val("sv_2017"))]),
            ],
            vec![r#"["sv_2017"]"#],
        );
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        let aliases = compiled.profile_aliases().expect("aliases declared");
        assert_eq!(aliases.len(), 2);
        assert_eq!(aliases.get("2017").map(String::as_str), Some("sv_2017"));
        assert_eq!(
            aliases.get("ieee1800-2017").map(String::as_str),
            Some("sv_2017")
        );
        // Case-insensitive resolution; unmatched spellings pass through.
        assert_eq!(compiled.resolve_profile_alias("Ieee1800-2017"), "sv_2017");
        assert_eq!(compiled.resolve_profile_alias("sv_2017"), "sv_2017");
        assert_eq!(compiled.resolve_profile_alias("bogus"), "bogus");
    }

    #[test]
    fn a_requested_profile_is_declared_or_refused() {
        // `ENGINE-UNIVERSAL-SERVICES.171`.
        use super::check_requested_profile;
        let annotations = annotations_with_profile_alias(
            vec![object(vec![("1364-2005", ident_val("verilog_2005"))])],
            vec![r#"["sv_2017", "verilog_2005"]"#],
        );
        assert_eq!(
            check_requested_profile(&annotations, "sv_2017"),
            Ok("sv_2017".to_string())
        );
        assert_eq!(
            check_requested_profile(&annotations, " SV_2017 "),
            Ok("sv_2017".to_string())
        );
        assert_eq!(
            check_requested_profile(&annotations, "1364-2005"),
            Ok("verilog_2005".to_string())
        );
        let err =
            check_requested_profile(&annotations, "nosuch").expect_err("an undeclared profile");
        assert!(
            err.contains("'nosuch'") && err.contains("sv_2017, verilog_2005"),
            "{err}"
        );
        // `ENGINE-UNIVERSAL-SERVICES.176`: the same verdict, typed.
        assert_eq!(
            super::resolve_requested_profile(&annotations, " NoSuch "),
            Ok(Err(vec!["sv_2017".to_string(), "verilog_2005".to_string()]))
        );
        assert_eq!(
            super::resolve_requested_profile(&annotations, "1364-2005"),
            Ok(Ok("verilog_2005".to_string()))
        );
        assert_eq!(
            super::resolve_requested_profile(&Annotations::default(), "nosuch"),
            Ok(Ok("nosuch".to_string()))
        );
        // A grammar that declares no profile filters nothing: the name passes through.
        assert_eq!(
            check_requested_profile(&Annotations::default(), "nosuch"),
            Ok("nosuch".to_string())
        );
    }

    #[test]
    fn profile_alias_identical_duplicate_declarations_are_allowed() {
        let annotations = annotations_with_profile_alias(
            vec![
                object(vec![("2017", ident_val("sv_2017"))]),
                object(vec![("2017", ident_val("sv_2017"))]),
            ],
            vec![r#"["sv_2017"]"#],
        );
        let compiled = compile_profile_aliases(&annotations).expect("compile");
        assert_eq!(compiled.expect("declared").len(), 1);
    }

    #[test]
    fn profile_alias_conflicting_duplicate_targets_are_a_hard_error() {
        let annotations = annotations_with_profile_alias(
            vec![
                object(vec![("2017", ident_val("sv_2017"))]),
                object(vec![("2017", ident_val("sv_2023"))]),
            ],
            vec![r#"["sv_2017", "sv_2023"]"#],
        );
        let err = compile_profile_aliases(&annotations).expect_err("conflict must error");
        assert!(
            err.contains("conflicting targets"),
            "error should name the conflict: {err}"
        );
        assert!(compile_semantic_runtime_annotations(&annotations).is_err());
    }

    #[test]
    fn profile_alias_target_outside_the_declared_universe_is_a_hard_error() {
        let annotations = annotations_with_profile_alias(
            vec![object(vec![("2017", ident_val("sv_2107"))])],
            vec![r#"["sv_2017"]"#],
        );
        let err = compile_profile_aliases(&annotations).expect_err("typo target must error");
        assert!(
            err.contains("not a profile this grammar declares"),
            "error should name the universe miss: {err}"
        );
    }

    #[test]
    fn profile_alias_key_shadowing_a_canonical_profile_is_a_hard_error() {
        let annotations = annotations_with_profile_alias(
            vec![object(vec![("sv_2017", ident_val("sv_2023"))])],
            vec![r#"["sv_2017", "sv_2023"]"#],
        );
        let err = compile_profile_aliases(&annotations).expect_err("shadowing must error");
        assert!(
            err.contains("shadows a declared canonical profile"),
            "error should name the shadowing: {err}"
        );
    }

    #[test]
    fn profile_alias_without_any_declared_profiles_is_a_hard_error() {
        let annotations = annotations_with_profile_alias(
            vec![object(vec![("2017", ident_val("sv_2017"))])],
            vec![],
        );
        let err = compile_profile_aliases(&annotations).expect_err("no universe must error");
        assert!(
            err.contains("nothing to alias"),
            "error should say the grammar declares no profiles: {err}"
        );
    }

    #[test]
    fn profile_alias_default_profile_counts_toward_the_universe() {
        let mut annotations = annotations_with_profile_alias(
            vec![object(vec![("old", ident_val("base"))])],
            vec![],
        );
        annotations
            .semantic_annotations
            .get_mut("entry_rule")
            .expect("entry present")
            .push(default_profile_annotation(ident_val("base")));
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.resolve_profile_alias("OLD"), "base");
    }

    #[test]
    fn profile_alias_empty_object_payload_is_a_hard_error() {
        let annotations =
            annotations_with_profile_alias(vec![object(vec![])], vec![r#"["sv_2017"]"#]);
        let err = compile_profile_aliases(&annotations).expect_err("empty object must error");
        assert!(err.contains("empty"), "error should say empty: {err}");
    }

    #[test]
    fn profile_alias_non_object_payload_is_a_hard_error() {
        let annotations = annotations_with_profile_alias(
            vec![ident_val("sv_2017")],
            vec![r#"["sv_2017"]"#],
        );
        let err = compile_profile_aliases(&annotations).expect_err("non-object must error");
        assert!(
            err.contains("non-object"),
            "error should say non-object: {err}"
        );
    }

    #[test]
    fn profile_alias_non_scalar_target_is_a_hard_error() {
        let annotations = annotations_with_profile_alias(
            vec![object(vec![("2017", arr(vec![ident_val("sv_2017")]))])],
            vec![r#"["sv_2017"]"#],
        );
        let err = compile_profile_aliases(&annotations).expect_err("non-scalar must error");
        assert!(
            err.contains("must target ONE profile name"),
            "error should explain the target shape: {err}"
        );
    }

    // ── ENGINE-UNIVERSAL-SERVICES.149: the grammar-level `@profile_includes:` directive ──

    fn annotations_with_profile_includes(
        payloads: Vec<UnifiedSemanticValue>,
        profiles_lists: Vec<&str>,
    ) -> Annotations {
        let mut annotations = annotations_with_profile_alias(vec![], profiles_lists);
        let entries = annotations
            .semantic_annotations
            .get_mut("entry_rule")
            .expect("entry present");
        for payload in payloads {
            entries.push(SemanticAnnotation::Named {
                name: "profile_includes".to_string(),
                ast: UnifiedSemanticAST::Structured {
                    canonical: String::new(),
                    value: payload,
                },
            });
        }
        annotations
    }

    #[test]
    fn profile_includes_absent_directive_includes_nothing() {
        let annotations = annotations_with_profile_includes(vec![], vec![r#"["wide", "strict"]"#]);
        assert_eq!(compile_profile_includes(&annotations), Ok(None));
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.profile_includes(), None);
        assert_eq!(compiled.profile_included_by("wide"), None);
        assert_eq!(profile_included_for(Some("wide"), &compiled), None);
    }

    #[test]
    fn profile_includes_maps_are_compared_without_case_and_have_a_direction() {
        let annotations = annotations_with_profile_includes(
            vec![object(vec![("Wide", ident_val("strict"))])],
            vec![r#"["wide", "strict"]"#],
        );
        let compiled = compile_semantic_runtime_annotations(&annotations).expect("compile");
        assert_eq!(compiled.profile_included_by(" WIDE "), Some("strict"));
        assert_eq!(compiled.profile_included_by("strict"), None);
        assert_eq!(
            profile_included_for(Some("wide"), &compiled),
            Some("strict".to_string())
        );
        assert_eq!(profile_included_for(None, &compiled), None);
    }

    #[test]
    fn profile_includes_refuses_each_malformed_declaration_by_name() {
        let pair = |a: &'static str, b: &'static str| object(vec![(a, ident_val(b))]);
        let two = r#"["a", "b"]"#;
        let cases = [
            (
                vec![pair("a", "c")],
                two,
                "'c' is not a profile this grammar declares",
            ),
            (
                vec![pair("c", "a")],
                two,
                "'c' is not a profile this grammar declares",
            ),
            (vec![pair("a", "a")], two, "includes itself"),
            (
                vec![pair("a", "b"), pair("a", "c")],
                r#"["a", "b", "c"]"#,
                "two included profiles",
            ),
            (
                vec![pair("a", "b"), pair("b", "c")],
                r#"["a", "b", "c"]"#,
                "A chain is not supported",
            ),
            (vec![object(vec![])], two, "the object is empty"),
            (vec![ident_val("a")], two, "non-object payload"),
            (
                vec![object(vec![("a", arr(vec![ident_val("b")]))])],
                two,
                "must include ONE profile name",
            ),
        ];
        for (payloads, profiles, wanted) in cases {
            let annotations = annotations_with_profile_includes(payloads, vec![profiles]);
            let err = compile_profile_includes(&annotations).expect_err(wanted);
            assert!(err.contains(wanted), "wanted {wanted:?} in: {err}");
            assert!(
                compile_semantic_runtime_annotations(&annotations).is_err(),
                "{wanted}"
            );
        }
    }

    #[test]
    fn profile_includes_does_not_accept_an_alias() {
        let mut annotations = annotations_with_profile_includes(
            vec![object(vec![("old", ident_val("strict"))])],
            vec![r#"["wide", "strict"]"#],
        );
        annotations
            .semantic_annotations
            .get_mut("entry_rule")
            .expect("entry present")
            .push(profile_alias_annotation(object(vec![(
                "old",
                ident_val("wide"),
            )])));
        let err = compile_profile_includes(&annotations).expect_err("an alias is no profile");
        assert!(err.contains("An alias is not accepted here"), "{err}");
    }

    // ── ENGINE-UNIVERSAL-SERVICES.139: `phase: choose` ──

    #[test]
    fn a_late_choice_is_refused_where_the_rule_does_not_return_both_nodes() {
        const ASKED: &str = "{ name: has_fact, args: [def, $if_so], phase: choose }";
        let returns = |fields: &[&str]| {
            let literal = || Box::new(crate::ast_pipeline::UnifiedReturnAST::StringLiteral { value: "x".to_string() });
            Some(crate::ast_pipeline::BranchAnnotation {
                annotation_type: "return_object".to_string(),
                annotation_content: String::new(),
                parsed_ast: Some(crate::ast_pipeline::UnifiedReturnAST::Object {
                    properties: fields.iter().map(|field| (field.to_string(), literal())).collect(),
                }),
            })
        };
        let named = |payload: &str| SemanticAnnotation::Named {
            name: "predicate".to_string(),
            ast: UnifiedSemanticAST::from_named_payload("predicate", payload),
        };
        let compile_one = |asked: &str, questions: usize, on_a_branch: bool, branches: Vec<Option<crate::ast_pipeline::BranchAnnotation>>| {
            let mut annotations = Annotations::default();
            annotations.branch_return_annotations.insert("rule".to_string(), branches);
            let list: Vec<_> = (0..questions).map(|_| named(asked)).collect();
            if on_a_branch {
                annotations.branch_semantic_annotations.insert("rule".to_string(), vec![list]);
            } else {
                annotations.semantic_annotations.insert("rule".to_string(), list);
            }
            compile_semantic_runtime_annotations(&annotations)
        };
        let compile = |questions, on_a_branch, branches| compile_one(ASKED, questions, on_a_branch, branches);
        let both = || returns(&["if_so", "if_not"]);
        let positional = compile_one("{ name: has_fact, args: [def, $1], phase: choose }", 1, false, vec![both()]);
        assert!(positional.expect_err("a position cannot be read").contains("and no position"));
        let compiled = compile(1, false, vec![both(), both()]).expect("the rule returns both nodes");
        assert_eq!(compiled.late_choice_for_rule("rule").map(|spec| spec.name.as_str()), Some("has_fact"));
        assert_eq!(compiled.final_predicates_for_rule("rule").count(), 0, "it refuses nothing");
        for (questions, on_a_branch, branches, said) in [
            (1, false, vec![], "each alternative returns"),
            (1, false, vec![None], "each alternative returns"),
            (1, false, vec![both(), returns(&["if_so"])], "each alternative returns"),
            (1, false, vec![returns(&["if_so", "if_not", "kind"])], "each alternative returns"),
            (2, false, vec![both()], "and it has 2"),
            (1, true, vec![both()], "a rule of its own"),
        ] {
            let err = compile(questions, on_a_branch, branches).expect_err(said);
            assert!(err.contains(said), "{err}");
        }
    }

    #[test]
    fn a_late_choice_is_answered_by_the_finished_store_and_refuses_nothing() {
        let question = |name: &str| SemanticPredicateSpec {
            name: "has_fact".to_string(),
            args: vec![UnifiedSemanticValue::Identifier("def".to_string()), UnifiedSemanticValue::String(name.to_string())],
            phase: SemanticPredicatePhase::Choose,
            view: SemanticPredicateContentView::default(),
        };
        let mut state = SemanticRuntimeState::new();
        let before = state.checkpoint();
        let (early, never) = (state.enqueue_late_choice(question("a"), 0), state.enqueue_late_choice(question("b"), 1));
        assert_ne!(early, never);
        state.apply_directive(&SemanticRuntimeDirective::EmitFact(SemanticFactSpec {
            kind: "def".to_string(),
            name: SemanticRuntimeValue::String("a".to_string()),
            attributes: Vec::new(),
        }));
        assert_eq!(state.late_answers(), crate::ast_pipeline::late_choice::LateAnswers::from([(early, true), (never, false)]));
        assert!(state.discharge_deferred_obligations().is_ok(), "the answer no refuses nothing");
        state.rollback_to(before);
        assert!(state.late_answers().is_empty(), "a reading that is given up takes its question with it");
    }

    // ── ENGINE-UNIVERSAL-SERVICES.154: the grammar-level `@tree_measure:` directive ──

    #[test]
    fn a_tree_measure_is_refused_where_the_grammar_around_it_does_not_fit() {
        const TABLE: &str = "{ name: w, at: body, otherwise: 1, longest: 9, longest_if_varies: 4, alternatives_read: 9, \
             numbered_by: grp, rows: [{ when: { kind: b }, alternatives: body, bounded: true, target: true }] }";
        const ASKED: &str = "{ name: tree_measure_holds, args: [w], phase: final }";
        const FACT: (&str, &str) = ("emit_fact", "{ kind: grp, name: g }");
        let compile = |list: &[(&str, &str)]| {
            let mut annotations = Annotations::default();
            let list = list.iter().map(|(name, payload)| SemanticAnnotation::Named {
                name: name.to_string(),
                ast: UnifiedSemanticAST::from_named_payload(name, payload),
            });
            annotations.semantic_annotations.insert("rule".to_string(), list.collect());
            compile_semantic_runtime_annotations(&annotations)
        };
        let compiled = compile(&[("tree_measure", TABLE), ("predicate", ASKED), FACT]).expect("the grammar is well formed");
        assert_eq!(compiled.tree_measures().len(), 1);
        for (list, said) in [
            (vec![("tree_measure", TABLE), FACT], "no rule asks about `w`"),
            (vec![("predicate", ASKED), FACT], "no @tree_measure declares it"),
            (vec![("tree_measure", TABLE), ("predicate", ASKED)], "no @emit_fact emits one"),
            (vec![("tree_measure", TABLE), ("tree_measure", TABLE), ("predicate", ASKED), FACT], "declared twice"),
            (
                vec![("tree_measure", TABLE), ("predicate", "{ name: tree_measure_holds, args: [w], phase: post }"), FACT],
                "needs `phase: final`",
            ),
            (vec![("tree_measure", "{ name: w }"), ("predicate", ASKED), FACT], "@tree_measure: "),
        ] {
            let err = compile(&list).expect_err(said);
            assert!(err.contains(said), "{err}");
        }
    }

    /// The question that speaks is the one asked for the node that breaks the measure, and it speaks in the order of
    /// the text among the other questions of the final phase.
    #[test]
    fn a_broken_tree_measure_is_reported_where_its_question_was_asked() {
        let table = crate::ast_pipeline::tree_measure::Payload::read(
            UnifiedSemanticAST::from_named_payload(
                "tree_measure",
                "{ name: w, at: body, otherwise: 1, longest: 1, longest_if_varies: 1, alternatives_read: 9, \
                   rows: [{ when: { kind: b }, alternatives: body, bounded: true }] }",
            )
            .structured_value()
            .expect("structured"),
        )
        .and_then(|declared| declared.table(&[]))
        .expect("the table is well formed");
        let question = |name: &str, argument: &str| SemanticPredicateSpec {
            name: name.to_string(),
            args: vec![UnifiedSemanticValue::Identifier(argument.to_string())],
            phase: SemanticPredicatePhase::Final,
            view: SemanticPredicateContentView::default(),
        };
        let arena = crate::ast_pipeline::NodeArena::new();
        let node = |length: usize| serde_json::json!({ "kind": "b", "body": [vec![serde_json::json!({}); length], []] });
        let tree = serde_json::json!({ "body": [[node(1), node(2)], []] });
        let tree = crate::ast_pipeline::PgenValue::from_serde(&tree, &arena);
        let mut state = SemanticRuntimeState::new();
        state.enqueue_deferred_obligation(question("tree_measure_holds", "w"), 7);
        state.enqueue_deferred_obligation(question("tree_measure_holds", "w"), 3);
        let discharge = |state: &SemanticRuntimeState| state.discharge_deferred_obligations_on(std::slice::from_ref(&table), || tree);
        let (position, message) = discharge(&state).expect_err("the second node is too long");
        assert_eq!((position, message.as_str()), (7, "the measure 'w' does not hold here: it is too long"));
        state.enqueue_deferred_obligation(question("has_fact", "never"), 5);
        assert_eq!(discharge(&state).expect_err("an earlier question fails").0, 7, "has_fact without a name has no answer");
        assert!(state.discharge_deferred_obligations().is_ok(), "without the tree the question has no answer");
    }

    #[test]
    fn a_text_gets_at_most_two_readings_and_the_first_refusal_is_the_answer() {
        // (first reading, included profile, second reading) -> (answer, profiles asked)
        type Reading = Result<&'static str, &'static str>;
        let cases: [(Reading, Option<&str>, Reading, Reading, &[&str]); 4] = [
            (
                Ok("first"),
                Some("strict"),
                Ok("second"),
                Ok("first"),
                &["wide"],
            ),
            (Err("no"), None, Ok("second"), Err("no"), &["wide"]),
            (
                Err("no"),
                Some("strict"),
                Ok("second"),
                Ok("second"),
                &["wide", "strict"],
            ),
            (
                Err("no"),
                Some("strict"),
                Err("nor here"),
                Err("no"),
                &["wide", "strict"],
            ),
        ];
        for (first, included, second, wanted, wanted_asked) in cases {
            let mut asked: Vec<String> = Vec::new();
            let answer = read_with_profile_inclusion(Some("wide"), |profile| {
                asked.push(profile.unwrap_or("-").to_string());
                // The second reading names an included profile too: it is not read.
                let reading = if asked.len() == 1 { first } else { second };
                (reading, included.map(str::to_string))
            });
            assert_eq!(answer, wanted);
            assert_eq!(asked, wanted_asked);
        }
    }

    // ── STIMULI-SIGNOFF.12: the rule-level `@quantified_separator:` directive ──

    fn quantified_separator_annotation(payload: UnifiedSemanticValue) -> SemanticAnnotation {
        SemanticAnnotation::Named {
            name: "quantified_separator".to_string(),
            ast: UnifiedSemanticAST::Structured {
                canonical: String::new(),
                value: payload,
            },
        }
    }

    fn annotations_with_quantified_separator(
        rule: &str,
        payloads: Vec<UnifiedSemanticValue>,
    ) -> Annotations {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            rule.to_string(),
            payloads
                .into_iter()
                .map(quantified_separator_annotation)
                .collect(),
        );
        annotations
    }

    #[test]
    fn quantified_separator_absent_directive_compiles_to_an_empty_map() {
        assert!(compile_quantified_separators(&Annotations::default()).is_empty());
    }

    #[test]
    fn quantified_separator_string_shorthand_is_satisfied_only_by_itself() {
        let annotations =
            annotations_with_quantified_separator("item", vec![string_val("\n")]);
        let compiled = compile_quantified_separators(&annotations);
        assert_eq!(
            compiled.get("item"),
            Some(&Ok(QuantifiedSeparatorPolicy {
                insert: "\n".to_string(),
                satisfied_by: vec!["\n".to_string()],
            }))
        );
    }

    #[test]
    fn quantified_separator_object_declares_alternate_satisfying_spellings() {
        // The svpp shape: insert "\n"; the grammar's own `/\r?\n/` newline
        // token means "\r\n" also counts as an already-separated junction.
        let annotations = annotations_with_quantified_separator(
            "pp_item",
            vec![object(vec![
                ("insert", string_val("\n")),
                (
                    "satisfied_by",
                    arr(vec![string_val("\n"), string_val("\r\n")]),
                ),
            ])],
        );
        let compiled = compile_quantified_separators(&annotations);
        assert_eq!(
            compiled.get("pp_item"),
            Some(&Ok(QuantifiedSeparatorPolicy {
                insert: "\n".to_string(),
                satisfied_by: vec!["\n".to_string(), "\r\n".to_string()],
            }))
        );
    }

    #[test]
    fn quantified_separator_object_without_satisfied_by_defaults_to_insert() {
        let annotations = annotations_with_quantified_separator(
            "item",
            vec![object(vec![("insert", string_val(";"))])],
        );
        let compiled = compile_quantified_separators(&annotations);
        assert_eq!(
            compiled.get("item"),
            Some(&Ok(QuantifiedSeparatorPolicy {
                insert: ";".to_string(),
                satisfied_by: vec![";".to_string()],
            }))
        );
    }

    #[test]
    fn quantified_separator_satisfied_by_must_contain_insert() {
        let annotations = annotations_with_quantified_separator(
            "item",
            vec![object(vec![
                ("insert", string_val("\n")),
                ("satisfied_by", arr(vec![string_val("\r\n")])),
            ])],
        );
        let err = compile_quantified_separators(&annotations)
            .get("item")
            .cloned()
            .expect("compiled")
            .expect_err("satisfied_by missing insert must error");
        assert!(
            err.contains("must contain the insert string"),
            "error should explain the containment rule: {err}"
        );
    }

    #[test]
    fn quantified_separator_rejects_empty_and_non_string_payloads() {
        for (payload, needle) in [
            (string_val(""), "empty string"),
            (ident_val("newline"), "non-string, non-object"),
            (bool_val(true), "non-string, non-object"),
            (
                object(vec![("insert", ident_val("nl"))]),
                "must be a quoted string",
            ),
            (
                object(vec![("separator", string_val("\n"))]),
                "unknown field 'separator'",
            ),
            (object(vec![]), "missing the required insert field"),
            (
                object(vec![
                    ("insert", string_val("\n")),
                    ("satisfied_by", arr(vec![])),
                ]),
                "satisfied_by is empty",
            ),
        ] {
            let annotations =
                annotations_with_quantified_separator("item", vec![payload.clone()]);
            let err = compile_quantified_separators(&annotations)
                .get("item")
                .cloned()
                .expect("compiled")
                .expect_err("malformed payload must error");
            assert!(
                err.contains(needle),
                "payload {payload:?} should error with '{needle}': {err}"
            );
        }
    }

    #[test]
    fn quantified_separator_identical_duplicates_allowed_conflicts_error() {
        let identical = annotations_with_quantified_separator(
            "item",
            vec![string_val("\n"), string_val("\n")],
        );
        assert!(compile_quantified_separators(&identical).get("item").expect("compiled").is_ok());

        let conflicting = annotations_with_quantified_separator(
            "item",
            vec![string_val("\n"), string_val(";")],
        );
        let err = compile_quantified_separators(&conflicting)
            .get("item")
            .cloned()
            .expect("compiled")
            .expect_err("conflicting payloads must error");
        assert!(
            err.contains("conflicting payloads"),
            "error should name the conflict: {err}"
        );
    }

    #[test]
    fn quantified_separator_branch_level_attachment_is_rejected() {
        let mut annotations = Annotations::default();
        annotations.branch_semantic_annotations.insert(
            "item".to_string(),
            vec![vec![quantified_separator_annotation(string_val("\n"))]],
        );
        let err = compile_quantified_separators(&annotations)
            .get("item")
            .cloned()
            .expect("compiled")
            .expect_err("branch-level attachment must error");
        assert!(
            err.contains("declare it at rule level"),
            "error should direct to rule level: {err}"
        );
    }

    /// `PGEN-RGX-0078-0198`: the OLD generated `prepare_parse_state` ceremony,
    /// replayed verbatim as the reference implementation the in-place reset
    /// must match field-for-field.
    fn legacy_prepare_parse_state_ceremony(
        state: &mut SemanticRuntimeState,
        defs: &std::collections::HashMap<String, super::PredicateDef>,
    ) {
        use super::SemanticFactRecord;
        let preloaded_facts: Vec<SemanticFactRecord> = state.facts().to_vec();
        *state = SemanticRuntimeState::new();
        for record in preloaded_facts {
            state.push_fact_record(record);
        }
        state.set_predicate_defs(defs.clone());
    }

    /// `ENGINE-UNIVERSAL-SERVICES.134`: a grammar's composed predicates and its lexical kinds are built once and
    /// shared. A parser is constructed for each parse and resets its state for each parse; neither copies a
    /// definition or rebuilds the set. A registry that drifted is still replaced, and a plain map is still copied.
    #[test]
    fn the_predicate_registry_and_the_lexical_kinds_are_shared_between_parses() {
        use super::{
            CompiledSemanticRuntimeAnnotations, FactKindDecl, FactVisibility, PredicateDef, SemanticRuntimeState,
        };
        let mut compiled = CompiledSemanticRuntimeAnnotations::default();
        compiled.set_predicate_defs(std::collections::HashMap::from([(
            "composed".to_string(),
            PredicateDef { name: "composed".to_string(), ..Default::default() },
        )]));
        compiled.set_fact_kinds(std::collections::HashMap::from([(
            "Region_Name".to_string(),
            FactKindDecl { name: "Region_Name".to_string(), visibility: FactVisibility::Lexical, ..Default::default() },
        )]));
        // The annotations hand out one registry and one set, however often they are asked.
        assert!(compiled.clone_predicate_defs().same_registry(&compiled.clone_predicate_defs()));
        assert!(compiled.clone_predicate_defs().same_registry(compiled.predicate_defs_map()));
        assert!(compiled.lexical_fact_kinds().same_set(&compiled.lexical_fact_kinds()));
        assert!(compiled.lexical_fact_kinds().contains("region_name"), "lower-cased once, when the set is built");

        // What a generated parser does for each parse: construct, seed, reset.
        let mut state = SemanticRuntimeState::new();
        state.set_predicate_defs(compiled.clone_predicate_defs());
        state.set_lexical_fact_kinds(compiled.lexical_fact_kinds());
        state.reset_for_new_parse(compiled.predicate_defs_map());
        assert!(state.predicate_defs().same_registry(compiled.predicate_defs_map()), "the reset kept the pointer");
        assert!(state.predicate_defs().contains_key("composed"));
        assert!(state.kind_is_lexical("region_name"));
        assert!(state.kind_is_lexical("REGION_NAME"), "a spelling with capitals is still found");
        assert!(!state.kind_is_lexical("type_name"));

        // A registry that drifted through the public setter is replaced by the reset.
        state.set_predicate_defs(std::collections::HashMap::from([(
            "drifted".to_string(),
            PredicateDef { name: "drifted".to_string(), ..Default::default() },
        )]));
        assert!(!state.predicate_defs().same_registry(compiled.predicate_defs_map()));
        state.reset_for_new_parse(compiled.predicate_defs_map());
        assert!(state.predicate_defs().same_registry(compiled.predicate_defs_map()));
        assert!(!state.predicate_defs().contains_key("drifted"));

        // A plain map is copied in, as before: the result is a registry of its own with the map's content.
        let plain = std::collections::HashMap::from([(
            "plain".to_string(),
            PredicateDef { name: "plain".to_string(), ..Default::default() },
        )]);
        state.reset_for_new_parse(&plain);
        assert!(state.predicate_defs().contains_key("plain") && state.predicate_defs().len() == 1);

        // Setting the definitions again drops the shared registry; the next one asked for is a new pointer.
        let before = compiled.clone_predicate_defs();
        compiled.set_predicate_defs(std::collections::HashMap::new());
        assert!(!compiled.clone_predicate_defs().same_registry(&before));
        assert!(compiled.clone_predicate_defs().is_empty());
        // Two sets of annotations with equal content are equal whether or not either has built its shared copy.
        let fresh = CompiledSemanticRuntimeAnnotations::default();
        let asked = CompiledSemanticRuntimeAnnotations::default();
        let _ = asked.clone_predicate_defs();
        assert_eq!(fresh, asked);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.136`, second slice: a question, an emitted fact and an applied delta build no string
    /// of their own. An allocation is not something a test here can count (the instruction counts of the leaf do
    /// that); what it holds is that each borrowed form is borrowed and answers exactly as the owned form did: a kind
    /// or a builtin name written with a capital, a name as a string / an identifier / a rule reference / a number, a
    /// boolean, null, and a composed predicate against its primitives, each counted once.
    #[test]
    fn a_question_builds_no_string_of_its_own() {
        use super::{ascii_lowercase_cow, AskedValue, FactNameKey, FactNameRef, PredicateBindings, PredicateDef};
        use std::borrow::Cow;

        // A lower-case name is borrowed; one with a capital is lower-cased once.
        assert!(matches!(ascii_lowercase_cow("has_fact"), Cow::Borrowed("has_fact")));
        assert!(matches!(ascii_lowercase_cow("Has_Fact"), Cow::Owned(ref lowered) if lowered == "has_fact"));

        // A borrowed name compares with a stored key as two keys compare.
        let text_key = FactNameKey::from_value(&ident("n"));
        assert!(text_key.matches(FactNameRef::Text("n")) && !text_key.matches(FactNameRef::Text("m")));
        assert!(!text_key.matches(FactNameRef::Null) && !text_key.matches(FactNameRef::Boolean(true)));
        for value in [
            UnifiedSemanticValue::String("n".to_string()),
            UnifiedSemanticValue::Identifier("n".to_string()),
            UnifiedSemanticValue::RuleReference("n".to_string()),
            UnifiedSemanticValue::Number("n".to_string()),
        ] {
            assert_eq!(FactNameRef::from_semantic_value(&value), Some(FactNameRef::Text("n")));
        }
        assert_eq!(
            FactNameRef::from_semantic_value(&UnifiedSemanticValue::Boolean(true)),
            Some(FactNameRef::Boolean(true))
        );
        assert_eq!(FactNameRef::from_semantic_value(&UnifiedSemanticValue::Null), Some(FactNameRef::Null));
        assert_eq!(FactNameRef::from_semantic_value(&UnifiedSemanticValue::Array(vec![])), None);
        assert_eq!(FactNameRef::Text("n").to_key(), text_key);
        let no = SemanticRuntimeValue::Boolean(false);
        assert_eq!(FactNameRef::from_runtime_value(&no).to_key(), FactNameKey::from_value(&no));
        assert_eq!(
            FactNameRef::from_runtime_value(&SemanticRuntimeValue::Null).to_key(),
            FactNameKey::from_value(&SemanticRuntimeValue::Null)
        );

        // An asked value compares, and is printed by a trace line, as the argument it stands for.
        let open = UnifiedSemanticValue::String("open".to_string());
        assert!(AskedValue::Bound(FactNameRef::Text("open")).matches(&open) && AskedValue::Value(&open).matches(&open));
        assert!(!AskedValue::Bound(FactNameRef::Text("shut")).matches(&open));
        assert!(!AskedValue::Bound(FactNameRef::Text("true")).matches(&UnifiedSemanticValue::Boolean(true)));
        assert!(AskedValue::Bound(FactNameRef::Boolean(true)).matches(&UnifiedSemanticValue::Boolean(true)));
        assert!(!AskedValue::Bound(FactNameRef::Boolean(true)).matches(&UnifiedSemanticValue::Boolean(false)));
        assert!(AskedValue::Bound(FactNameRef::Null).matches(&UnifiedSemanticValue::Null));
        let shown = UnifiedSemanticValue::Identifier("x".to_string());
        assert_eq!(
            format!("{:?} {:?}", AskedValue::Bound(FactNameRef::Text("x")), AskedValue::Value(&shown)),
            "Identifier(\"x\") Identifier(\"x\")"
        );

        // Bindings are positional; were a parameter name repeated, the last one answers, as in the map they were.
        let names = ["a".to_string(), "b".to_string(), "a".to_string()];
        let bindings = PredicateBindings {
            names: &names,
            values: &[FactNameRef::Text("first"), FactNameRef::Text("second"), FactNameRef::Text("third")],
        };
        assert_eq!(
            (bindings.get("a"), bindings.get("b"), bindings.get("c")),
            (Some(FactNameRef::Text("third")), Some(FactNameRef::Text("second")), None)
        );

        // The store answers a kind and a builtin name whatever their case, as it did.
        let mut state = SemanticRuntimeState::new();
        state.emit_fact(SemanticFactSpec {
            kind: "Group_Name".to_string(),
            name: ident("n"),
            attributes: vec![UnifiedSemanticProperty {
                key: "state".to_string(),
                value: UnifiedSemanticValue::Identifier("open".to_string()),
            }],
        });
        state.emit_fact(SemanticFactSpec {
            kind: "group_name".to_string(),
            name: SemanticRuntimeValue::String("m".to_string()),
            attributes: vec![],
        });
        assert_eq!(state.fact_index.by_kind.len(), 1, "two spellings of one kind share one index");
        let free = PredicateDef {
            name: "name_is_free".to_string(),
            args: vec!["n".to_string()],
            body: crate::ast_pipeline::parse_predicate_expression(
                "!has_fact(group_name, $n) || has_fact(group_name, never)",
            )
            .expect("parse"),
        };
        state.set_predicate_defs(HashMap::from([("name_is_free".to_string(), free.clone())]));
        let ask = |name: &str, args: &[&str]| {
            state.evaluate_predicate(&SemanticPredicateSpec {
                name: name.to_string(),
                args: args
                    .iter()
                    .map(|arg| UnifiedSemanticValue::Identifier((*arg).to_string()))
                    .collect(),
                phase: SemanticPredicatePhase::Post,
                view: SemanticPredicateContentView::Raw,
            })
        };
        assert_eq!(ask("has_fact", &["group_name", "n"]), Some(true));
        assert_eq!(ask("HAS_FACT", &["GROUP_NAME", "m"]), Some(true));
        assert_eq!(ask(" has_fact ", &["group_name", "x"]), Some(false));
        assert_eq!(ask("lacks_fact", &["group_name", "x"]), Some(true));
        assert_eq!(ask("has_fact_in_current_scope", &["group_name", "n"]), Some(true));
        assert_eq!(ask("has_fact_attribute", &["group_name", "n", "STATE"]), Some(true));
        assert_eq!(ask("fact_count_at_least", &["Group_Name", "2"]), Some(true));
        assert_eq!(ask("fact_count_at_least", &["group_name", "3"]), Some(false));
        assert_eq!(ask("fact_count_at_least", &["group_name", "many"]), None);
        assert_eq!(ask("fact_attribute_equals", &["group_name", "n", "STATE", "open"]), Some(true));
        assert_eq!(ask("lacks_fact_attribute_equals", &["group_name", "n", "state", "open"]), Some(false));
        // The latest fact of the kind is `m`, which has no attribute.
        assert_eq!(ask("latest_fact_attribute_equals", &["group_name", "state", "open"]), Some(false));

        // A composed predicate binds by position and answers as its primitives do, on either road.
        assert_eq!(ask("name_is_free", &["n"]), Some(false));
        assert_eq!(ask("name_is_free", &["fresh"]), Some(true));
        assert_eq!(state.evaluate_composed_predicate(&free, &["n".to_string()]), Some(false));
        assert_eq!(state.evaluate_composed_predicate(&free, &[]), None, "an arity mismatch is undetermined");
        let every = PredicateDef {
            name: "every".to_string(),
            args: vec!["k".to_string(), "n".to_string(), "v".to_string()],
            body: crate::ast_pipeline::parse_predicate_expression(
                "has_fact($k, $n) && fact_attribute_equals($k, $n, state, $v) && fact_count_at_least($k, 2) && !latest_fact_attribute_equals($k, state, $v)",
            )
            .expect("parse"),
        };
        let arguments = ["group_name".to_string(), "n".to_string(), "open".to_string()];
        let before = state.predicate_evaluations();
        assert_eq!(state.evaluate_composed_predicate(&every, &arguments), Some(true));
        assert_eq!(state.predicate_evaluations() - before, 4, "each primitive call is one evaluation");
        let before = state.predicate_evaluations();
        assert_eq!(ask("name_is_free", &["n"]), Some(false));
        assert_eq!(state.predicate_evaluations() - before, 3, "the question and its two primitive calls");
        // A call whose argument does not resolve is undetermined, and is not counted: nothing was asked of the store.
        let unbound = PredicateDef {
            name: "unbound".to_string(),
            args: vec![],
            body: crate::ast_pipeline::parse_predicate_expression("has_fact(group_name, $missing)").expect("parse"),
        };
        let before = state.predicate_evaluations();
        assert_eq!(state.evaluate_composed_predicate(&unbound, &[]), None);
        assert_eq!(state.predicate_evaluations(), before);
        // A primitive the short road does not know takes the general one, and answers the same.
        let general = PredicateDef {
            name: "general".to_string(),
            args: vec!["n".to_string()],
            body: crate::ast_pipeline::parse_predicate_expression("lacks_fact(group_name, $n)").expect("parse"),
        };
        assert_eq!(state.evaluate_composed_predicate(&general, &["n".to_string()]), Some(false));
        assert_eq!(state.evaluate_composed_predicate(&general, &["fresh".to_string()]), Some(true));

        // The rule context path writes itself as the joined string read.
        let mut traced = SemanticRuntimeState::new();
        assert_eq!(traced.rule_context_path_shown().to_string(), "<anonymous>");
        traced.push_rule_context_static("outer");
        traced.push_rule_context("inner");
        assert_eq!(traced.rule_context_path_shown().to_string(), "outer > inner");
        assert_eq!(traced.rule_context_path(), "outer > inner");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.136`: a rule's transaction allocates nothing of its own. What it leaves in the
    /// state's place while it holds the state is hollow, and its label is the rule-name literal, borrowed. Before, each
    /// rule entered through a transaction cost three allocations and three frees that no effect needed.
    #[test]
    fn a_transaction_allocates_nothing_of_its_own() {
        use super::{CompiledSemanticRuntimeAnnotations, SemanticRuntimeState, SemanticScopeKind};
        // The default is hollow: no scope, no capacity anywhere.
        let hollow = SemanticRuntimeState::default();
        assert!(hollow.scopes.is_empty() && hollow.scope_arena.is_empty() && hollow.active_chain.is_empty());
        assert_eq!((hollow.scopes.capacity(), hollow.scope_arena.capacity(), hollow.facts.capacity()), (0, 0, 0));
        assert!(!hollow.predicate_defs().is_allocated() && !hollow.lexical_fact_kinds.is_allocated());

        // A state to use is `new()`'s, with its global scope, as before.
        let mut state = SemanticRuntimeState::new();
        assert_eq!((state.scopes.len(), state.scope_arena.len(), state.active_chain.len()), (1, 1, 1));
        assert!(matches!(state.current_scope().kind, SemanticScopeKind::Global));

        // Take and put back, as a generated parser's transaction does: the place is hollow meanwhile, the state whole after.
        let taken = std::mem::take(&mut state);
        assert!(state.scopes.is_empty() && state.scope_arena.is_empty());
        state = taken;
        assert_eq!((state.scopes.len(), state.scope_arena.len(), state.active_chain.len()), (1, 1, 1));

        // The label of a generated parser's transaction is its rule-name literal, borrowed.
        {
            let transaction = state.transaction_named("some_rule");
            assert!(matches!(transaction.rule_name, Some(std::borrow::Cow::Borrowed("some_rule"))));
            let _ = transaction.commit();
        }
        // The by-table form keeps a copy: its signature does not tie the name to the transaction.
        {
            let compiled = CompiledSemanticRuntimeAnnotations::default();
            let (transaction, applied) = state.transaction_for_rule(&compiled, "some_rule");
            assert_eq!(applied, 0);
            assert!(matches!(transaction.rule_name, Some(std::borrow::Cow::Owned(_))));
            let _ = transaction.commit();
        }
        assert_eq!((state.scopes.len(), state.scope_arena.len()), (1, 1));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.134`, reopened: a state that declares nothing allocates neither registry. A
    /// semantic transaction takes the state and leaves a default one in its place (`std::mem::take`), once for each
    /// rule that carries a directive: a default that allocated cost every capture group of a regex two allocations
    /// and two frees. A grammar without a definition and without a lexical kind hands out the same nothing, so the
    /// construction, the seeding and the reset of a parser allocate nothing either.
    #[test]
    fn a_state_that_declares_nothing_allocates_no_registry() {
        use super::{CompiledSemanticRuntimeAnnotations, FactKindDecl, PredicateDef, SemanticRuntimeState};
        let state = SemanticRuntimeState::default();
        assert!(!state.predicate_defs().is_allocated() && !state.lexical_fact_kinds.is_allocated());
        assert!(state.predicate_defs().is_empty() && state.lexical_fact_kinds().is_empty());
        assert!(!state.kind_is_lexical("type_name"));

        // What is left behind by a transaction is such a state.
        let mut live = SemanticRuntimeState::new();
        let taken = std::mem::take(&mut live);
        assert!(!live.predicate_defs().is_allocated() && !live.lexical_fact_kinds.is_allocated());
        drop(taken);

        // A grammar that declares a kind, none of them lexical, and no composed predicate: nothing to point at.
        let mut compiled = CompiledSemanticRuntimeAnnotations::default();
        compiled.set_fact_kinds(std::collections::HashMap::from([(
            "capture_group".to_string(),
            FactKindDecl { name: "capture_group".to_string(), ..Default::default() },
        )]));
        assert!(!compiled.clone_predicate_defs().is_allocated() && !compiled.lexical_fact_kinds().is_allocated());
        let mut parser_state = SemanticRuntimeState::new();
        parser_state.set_predicate_defs(compiled.clone_predicate_defs());
        parser_state.set_lexical_fact_kinds(compiled.lexical_fact_kinds());
        parser_state.reset_for_new_parse(compiled.predicate_defs_map());
        assert!(!parser_state.predicate_defs().is_allocated() && !parser_state.lexical_fact_kinds.is_allocated());
        assert!(parser_state.predicate_defs().same_registry(compiled.predicate_defs_map()));

        // An empty map and an empty list are that same nothing; a declaration is a pointer, as before.
        parser_state.set_predicate_defs(std::collections::HashMap::<String, PredicateDef>::new());
        parser_state.set_lexical_fact_kinds(Vec::<String>::new());
        assert!(!parser_state.predicate_defs().is_allocated() && !parser_state.lexical_fact_kinds.is_allocated());
        parser_state.set_lexical_fact_kinds(["Region_Name"]);
        assert!(parser_state.lexical_fact_kinds.is_allocated() && parser_state.kind_is_lexical("region_name"));
        assert!(!parser_state.lexical_fact_kinds.same_set(&SemanticRuntimeState::new().lexical_fact_kinds));
    }

    /// `PGEN-RGX-0078-0198`: drive every state category reachable through
    /// PUBLIC operations into a non-`new()` value — the correctness boundary
    /// for the reset is that generated parsers expose
    /// `semantic_runtime_state_mut()`, so a caller may have perturbed any of
    /// this before `parse()` runs.
    fn mutate_every_public_state_category(state: &mut SemanticRuntimeState) {
        use super::{PredicateDef, ScopeId, SemanticFactRecord, SemanticScopeSpec};
        // Predicate-def drift through the public setter — the reset must
        // OVERWRITE it from the compiled annotations, not preserve it.
        state.set_predicate_defs(std::collections::HashMap::from([(
            "drifted".to_string(),
            PredicateDef {
                name: "drifted".to_string(),
                ..Default::default()
            },
        )]));
        // A preloaded fact via the library-import path, with deliberately
        // bogus scope stamps: `push_fact_record` re-bases both, and so must
        // the reset when it re-stamps surviving facts.
        state.push_fact_record(SemanticFactRecord {
            kind: "type_name".to_string(),
            name: SemanticRuntimeValue::Identifier("process".to_string()),
            scope_depth: 7,
            scope_id: ScopeId(42),
            attributes: Vec::new(),
        });
        // Scope churn: an open+emit rolled back (grows counters/trail
        // history), then an open+emit left ACTIVE across the reset boundary.
        let checkpoint = state.checkpoint();
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("package"),
            name: Some(SemanticRuntimeValue::Identifier("top_pkg".to_string())),
        });
        state.emit_fact(SemanticFactSpec {
            kind: "typedef".to_string(),
            name: SemanticRuntimeValue::Identifier("rolled_back".to_string()),
            attributes: Vec::new(),
        });
        state.rollback_to(checkpoint);
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(SemanticRuntimeValue::Identifier("left_open".to_string())),
        });
        state.emit_fact(SemanticFactSpec {
            kind: "member".to_string(),
            name: SemanticRuntimeValue::Identifier("deep_fact".to_string()),
            attributes: Vec::new(),
        });
        // Rule-context stack left non-empty (a mid-parse abort shape).
        state.push_rule_context_static("outer_rule");
        state.push_rule_context("inner_rule");
        // Memo-hit counters, a deferred `phase: final` obligation, and a
        // store-consulting predicate evaluation (the `Cell` counter).
        state.record_memo_hit(3);
        state.enqueue_deferred_obligation(
            SemanticPredicateSpec {
                name: "has_fact".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("typedef".to_string()),
                    UnifiedSemanticValue::Identifier("rolled_back".to_string()),
                ],
                phase: SemanticPredicatePhase::Final,
                view: SemanticPredicateContentView::Raw,
            },
            17,
        );
        let _ = state.evaluate_predicate(&SemanticPredicateSpec {
            name: "has_fact".to_string(),
            args: vec![
                UnifiedSemanticValue::Identifier("member".to_string()),
                UnifiedSemanticValue::Identifier("deep_fact".to_string()),
            ],
            phase: SemanticPredicatePhase::Pre,
            view: SemanticPredicateContentView::Raw,
        });
    }

    #[test]
    fn reset_for_new_parse_matches_legacy_ceremony_after_public_mutations() {
        use super::{PredicateDef, ScopeId};
        let defs = std::collections::HashMap::from([(
            "is_declared".to_string(),
            PredicateDef {
                name: "is_declared".to_string(),
                args: vec!["name".to_string()],
                ..Default::default()
            },
        )]);
        let mut legacy = SemanticRuntimeState::new();
        let mut inplace = SemanticRuntimeState::new();
        mutate_every_public_state_category(&mut legacy);
        mutate_every_public_state_category(&mut inplace);
        assert_eq!(
            legacy, inplace,
            "identical mutation drives must agree before reset"
        );

        legacy_prepare_parse_state_ceremony(&mut legacy, &defs);
        inplace.reset_for_new_parse(&defs);
        assert_eq!(legacy, inplace);

        // Behavioral spot checks on the reset state: both facts survive at
        // the root scope (the preload AND the never-rolled-back deep emit,
        // exactly like the legacy replay), the replay bookkeeping matches,
        // and everything else is back to `new()` semantics.
        assert_eq!(inplace.scopes().len(), 1);
        assert_eq!(inplace.facts().len(), 2);
        assert!(inplace
            .facts()
            .iter()
            .all(|fact| fact.scope_depth == 0 && fact.scope_id == ScopeId::ROOT));
        assert_eq!(inplace.write_epoch(), 2);
        assert_eq!(inplace.counters().facts_imported, 2);
        assert_eq!(inplace.counters().facts_emitted, 0);
        assert_eq!(inplace.deferred_obligation_count(), 0);
        assert!(inplace.memo_hit_counts().is_empty());
        assert_eq!(inplace.rule_context_path(), "<anonymous>");
        assert_eq!(
            inplace.evaluate_predicate(&SemanticPredicateSpec {
                name: "has_fact".to_string(),
                args: vec![
                    UnifiedSemanticValue::Identifier("member".to_string()),
                    UnifiedSemanticValue::Identifier("deep_fact".to_string()),
                ],
                phase: SemanticPredicatePhase::Pre,
                view: SemanticPredicateContentView::Raw,
            }),
            Some(true)
        );
    }

    #[test]
    /// ENGINE-UNIVERSAL-SERVICES.111 — a discarding rollback RESTORES the
    /// checkpoint's epoch (the store's content is the checkpoint's again), a
    /// mutation always takes a value nobody has seen, and the zero-change
    /// rollback keeps the epoch as before. Together: a store-tainted memo
    /// entry stamped before a speculative branch is valid again after the
    /// branch rolls back, and one stamped after the branch's mutation never is.
    #[test]
    fn write_epoch_is_a_content_identity_restored_by_rollback() {
        let mut st = SemanticRuntimeState::new();
        let e0 = st.write_epoch();
        let before_branch = st.checkpoint();
        // a zero-change rollback: nothing moved, the epoch is untouched
        st.rollback_to(before_branch);
        assert_eq!(st.write_epoch(), e0, "a no-op rollback keeps the epoch");
        // the branch mutates: a fresh epoch
        st.emit_fact(SemanticFactSpec {
            kind: "g".to_string(),
            name: SemanticRuntimeValue::Identifier("on".to_string()),
            attributes: Vec::new(),
        });
        let e_branch = st.write_epoch();
        assert_ne!(e_branch, e0, "a mutation moves the epoch");
        // the branch fails and rolls back: the content is the checkpoint's again,
        // and so is the epoch — the entry stamped `e0` before the branch is valid
        st.rollback_to(before_branch);
        assert_eq!(st.facts().len(), 0);
        assert_eq!(st.write_epoch(), e0, "a discarding rollback restores the checkpoint's epoch");
        // a later mutation must NOT reuse the rolled-back branch's value: two
        // different contents never share an epoch
        st.emit_fact(SemanticFactSpec {
            kind: "g".to_string(),
            name: SemanticRuntimeValue::Identifier("other".to_string()),
            attributes: Vec::new(),
        });
        let e_after = st.write_epoch();
        assert_ne!(e_after, e_branch, "a fresh mutation never reuses a rolled-back epoch");
        assert_ne!(e_after, e0);
        assert!(e_after > e_branch, "the allocator is monotone");
        // nested: a checkpoint inside a mutated branch restores to ITS epoch, not the outer one
        let inner = st.checkpoint();
        st.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(SemanticRuntimeValue::Identifier("m".to_string())),
        });
        assert_ne!(st.write_epoch(), e_after);
        st.rollback_to(inner);
        assert_eq!(st.write_epoch(), e_after, "the inner checkpoint's epoch is restored");
    }

    // `ENGINE-UNIVERSAL-SERVICES.134`: this test had lost its `#[test]` line (the test above it was written between
    // the attribute and the function) and did not run; the compiler said so in a warning nobody read. Restored.
    #[test]
    fn reset_for_new_parse_matches_legacy_on_empty_and_repeated_resets() {
        use super::PredicateDef;
        // Empty fast path: a virgin state resets to exactly a fresh state.
        let empty_defs = std::collections::HashMap::new();
        let mut legacy = SemanticRuntimeState::new();
        let mut inplace = SemanticRuntimeState::new();
        legacy_prepare_parse_state_ceremony(&mut legacy, &empty_defs);
        inplace.reset_for_new_parse(&empty_defs);
        assert_eq!(legacy, inplace);
        assert_eq!(
            inplace,
            SemanticRuntimeState::new(),
            "empty reset is exactly a fresh state"
        );

        // Repeated parse ceremonies with public churn in between: surviving
        // facts accumulate (2 per round, exactly like the legacy replay) and
        // the two implementations must stay field-for-field equal each round.
        let defs = std::collections::HashMap::from([(
            "again".to_string(),
            PredicateDef {
                name: "again".to_string(),
                ..Default::default()
            },
        )]);
        for round in 1..=3u64 {
            mutate_every_public_state_category(&mut legacy);
            mutate_every_public_state_category(&mut inplace);
            legacy_prepare_parse_state_ceremony(&mut legacy, &defs);
            inplace.reset_for_new_parse(&defs);
            assert_eq!(legacy, inplace, "round {round}");
            assert_eq!(inplace.facts().len(), (2 * round) as usize);
            assert_eq!(inplace.write_epoch(), 2 * round);
        }
    }

    #[test]
    fn checkpoint_scope_len_stays_lockstep_with_chain_depth() {
        // `PGEN-RGX-0078-0199`: the checkpoint's dedicated `scope_len` word
        // was removed as a provable duplicate — the public `scope_len()`
        // accessor now answers from `chain_len`. This pins the contract that
        // makes the removal sound: `scopes` and `active_chain` are maintained
        // in lockstep, so the accessor keeps returning `scopes.len()` at
        // checkpoint time, exactly as before, across open/close/rollback.
        let mut state = SemanticRuntimeState::new();
        let root = state.checkpoint();
        assert_eq!(root.scope_len(), 1);
        assert_eq!(root.scope_len(), state.scopes().len());

        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("package"),
            name: Some(SemanticRuntimeValue::Identifier("pkg".to_string())),
        });
        state.open_scope(SemanticScopeSpec {
            kind: SemanticScopeKind::named("class"),
            name: Some(SemanticRuntimeValue::Identifier("cls".to_string())),
        });
        let two_deep = state.checkpoint();
        assert_eq!(two_deep.scope_len(), 3);
        assert_eq!(two_deep.scope_len(), state.scopes().len());
        assert_ne!(root.scope_len(), two_deep.scope_len());

        // A close inside a speculation moves the live depth but not the
        // checkpoint's answer; the rollback restores the agreement.
        assert!(state.close_scope(&SemanticCloseScopeSpec {
            kind: Some(SemanticScopeKind::named("class")),
            name: None,
        }));
        assert_eq!(state.scopes().len(), 2);
        assert_eq!(two_deep.scope_len(), 3);
        state.rollback_to(two_deep);
        assert_eq!(state.scopes().len(), 3);
        assert_eq!(two_deep.scope_len(), state.scopes().len());
        assert!(state.commit(two_deep));
    }
}
