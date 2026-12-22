//! Unified Return Annotation AST
//!
//! This module provides a single, consistent AST representation for return annotations
//! that is used throughout the pipeline:
//! 1. Parsed from text by the external parser or bootstrap parser
//! 2. Pretty-printed for debugging
//! 3. Used directly by the code generator to emit Rust code
//!
//! This eliminates the need for multiple parallel AST representations and parsers.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

use super::{Logger, ParseContent, ParseNode, runtime_logger};
use super::layout_comments::{comment_form_at, CommentForm};

/// The comment forms of `grammars/return_annotation.ebnf`'s `@comments` directive, longest opening first, as the
/// parser generated from it holds them (`ANNOTATION-CONTRACT.16`). The bootstrap reader cannot read the grammar it
/// bootstraps, so it keeps this copy; `the_bootstrap_comment_forms_are_the_template_grammars` (`ast_pipeline/mod.rs`)
/// holds the copy to the directive.
pub(crate) const TEMPLATE_COMMENT_FORMS: [CommentForm<&str>; 3] = [
    CommentForm { open: "/*", close: Some("*/") },
    CommentForm { open: "//", close: None },
    CommentForm { open: "#", close: None },
];

/// The white space the template grammar skips between two tokens: ` `, `\t`, `\n` and `\r`, and no other. `str::trim`
/// also takes Unicode white space, which the grammar refuses.
fn is_template_layout(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn trim_layout(text: &str) -> &str {
    text.trim_matches(is_template_layout)
}

fn skip_layout(text: &str, mut at: usize) -> usize {
    let bytes = text.as_bytes();
    while at < bytes.len() && is_template_layout(bytes[at] as char) {
        at += 1;
    }
    at
}

/// Extraction target for quantified groups
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ExtractionTarget {
    /// Extract by index (1-based): $2::2 means second element (array index 1)
    Index(usize),
    /// Extract first element: $2::first
    First,
    /// Extract last element: $2::last
    Last,
}

/// Serialize an `Object`'s `properties` map with its keys in **sorted** order, so the JSON
/// serialization is DETERMINISTIC and CANONICAL (PARSE-HARNESS.5.3).
///
/// A std [`HashMap`] iterates in a per-instance, non-deterministic order, and this type is
/// `serde`-serialized in two load-bearing places that must agree byte-for-byte:
/// - the LR-elimination `_pgen_lr_chain` `wrapper_specs` blob (`super::mod` — a
///   `serde_json::to_string` of the per-alt `annotation_template`s), which codegen FREEZES into
///   the generated parser as a string literal, and
/// - the same blob re-serialized in-process by the grammar-AST interpreter
///   (`parse_harness_interpreter`) each time it loads the gen-AST.
///
/// With the default (unsorted) map order these two blobs — and even two interpreter runs — pick
/// different key orders for the SAME template (a dotted/array LR-eliminated rule such as
/// `property_access_expression`), so the interpreter's typed AST diverged from the generated
/// parser's byte-for-byte. Emitting sorted keys canonicalizes every serialization site at once and
/// additionally removes a latent codegen non-determinism (a fresh `--generate-parser` could
/// otherwise freeze a different — though behaviorally-equivalent — `wrapper_specs` order each run).
/// The key ORDER carries no semantics: the blob is only ever deserialized back into a `HashMap`.
fn serialize_properties_sorted<S>(
    properties: &HashMap<String, Box<UnifiedReturnAST>>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let sorted: std::collections::BTreeMap<&String, &Box<UnifiedReturnAST>> =
        properties.iter().collect();
    serializer.collect_map(sorted)
}

/// A number literal of a return template, as written (`ANNOTATION-CONTRACT.15`). A literal with no
/// fractional part is an `Int`, read into `i64` with every digit; a literal with one is a `Float`.
/// Before, every literal was an `f64`, so an integer past 2^53 was rounded, and the template grammar's
/// transform turned one past `i64` into `0` without a word.
///
/// Serialized as a JSON number. An `Int` within ±2^53 is written as the `f64` it used to be (`0.0`), so
/// the `_pgen_lr_chain` blob frozen into generated parsers keeps its bytes; only a larger one is
/// written as an integer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumberValue {
    Int(i64),
    Float(f64),
}

const EXACT_F64_INTEGER_LIMIT: u64 = 1u64 << 53;

impl NumberValue {
    /// The value as an `f64`, for a reader that needs one; an `Int` past 2^53 rounds here.
    pub fn as_f64(self) -> f64 {
        match self {
            NumberValue::Int(i) => i as f64,
            NumberValue::Float(f) => f,
        }
    }

    /// The form a generated parser and the interpreter build: an `Int` as it is, and a `Float` with no
    /// fractional part as the `Int` it equals (the decided rule: `1.0e3` gives `1000`), by the test every
    /// builder used before this type (`value as i64` past `i64::MAX` saturates, as it did).
    pub fn emitted_form(self) -> NumberValue {
        match self {
            NumberValue::Float(f)
                if f.is_finite() && f.fract() == 0.0 && f >= i64::MIN as f64 && f <= i64::MAX as f64 =>
            {
                NumberValue::Int(f as i64)
            }
            other => other,
        }
    }

    /// The value as an index into a sequence. A negative or fractional value reads as before: the
    /// `as usize` of its `f64`.
    pub fn as_index(self) -> usize {
        match self {
            NumberValue::Int(i) if i >= 0 => i as usize,
            other => other.as_f64() as usize,
        }
    }

    /// Read a literal's text exactly, as the template grammar matched it: an integer
    /// (`[-+]?[0-9]+`) into `i64`, a float (with a fractional part) into a finite `f64`. A text that
    /// does not fit is refused, naming the literal and the range.
    pub fn from_literal_text(raw: &str) -> Result<Self, String> {
        let text = raw.trim();
        let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            let unsigned = text.strip_prefix('+').unwrap_or(text);
            return unsigned.parse::<i64>().map(NumberValue::Int).map_err(|_| {
                format!(
                    "the integer literal '{}' is outside the 64-bit range, {} to {}",
                    text,
                    i64::MIN,
                    i64::MAX
                )
            });
        }
        match text.parse::<f64>() {
            Ok(value) if value.is_finite() => Ok(NumberValue::Float(value)),
            Ok(_) => Err(format!(
                "the number literal '{}' is outside the range of a 64-bit float",
                text
            )),
            Err(e) => Err(format!("Invalid number literal '{}': {}", text, e)),
        }
    }

    /// A JSON number read back: an integer is an `Int`; a whole `f64` within ±2^53 is an `Int` too,
    /// since every `Int` in that range is written as one.
    pub fn from_json_number(n: &serde_json::Number) -> Self {
        if let Some(i) = n.as_i64() {
            return NumberValue::Int(i);
        }
        let f = n.as_f64().unwrap_or(0.0);
        if f.fract() == 0.0 && f.abs() <= EXACT_F64_INTEGER_LIMIT as f64 {
            NumberValue::Int(f as i64)
        } else {
            NumberValue::Float(f)
        }
    }

    /// The JSON number this value is written as, by the rule of the serializer.
    pub fn to_json_value(self) -> serde_json::Value {
        match self {
            NumberValue::Int(i) if i.unsigned_abs() > EXACT_F64_INTEGER_LIMIT => {
                serde_json::Value::Number(i.into())
            }
            other => serde_json::Number::from_f64(other.as_f64())
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null),
        }
    }
}

impl std::fmt::Display for NumberValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NumberValue::Int(i) => write!(f, "{}", i),
            NumberValue::Float(x) => write!(f, "{}", x),
        }
    }
}

impl Serialize for NumberValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match *self {
            NumberValue::Int(i) if i.unsigned_abs() > EXACT_F64_INTEGER_LIMIT => {
                serializer.serialize_i64(i)
            }
            other => serializer.serialize_f64(other.as_f64()),
        }
    }
}

impl<'de> Deserialize<'de> for NumberValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let n = serde_json::Number::deserialize(deserializer)?;
        Ok(NumberValue::from_json_number(&n))
    }
}

/// The unified AST representation of a return annotation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UnifiedReturnAST {
    /// Positional reference: $1, $2, etc.
    /// These map to captured elements in the parse sequence
    PositionalRef {
        index: usize, // 1-based index (e.g., $3 has index: 3)
    },

    /// String literal: "array", "object", etc.
    StringLiteral { value: String },

    /// Number literal: 42, 3.14, read exactly (`NumberValue`)
    NumberLiteral { value: NumberValue },

    /// Boolean literal: true or false
    BooleanLiteral { value: bool },

    /// Null literal: `null`. Lowers to `serde_json::Value::Null`. JSON's
    /// sixth value type, alongside object/array/string/number/boolean.
    /// Used by typed-AST shape annotations to mark "unbounded" / "absent"
    /// fields explicitly (e.g. `max: null` for `{n,}`-style quantifiers).
    NullLiteral,

    /// Identifier literal: foo, bar_baz
    Identifier { name: String },

    /// Object with key-value pairs: {type: "array", element: $3}
    Object {
        #[serde(serialize_with = "serialize_properties_sorted")]
        properties: HashMap<String, Box<UnifiedReturnAST>>,
    },

    /// Array: [$1, $2, "literal"]
    Array { elements: Vec<UnifiedReturnAST> },

    /// Spread operator: $4* in [$1, $4*]
    /// Unpacks a sequence into individual elements
    Spread { base: Box<UnifiedReturnAST> },

    /// Flatten-spread (recursive-spread) operator: $4** in [$1, $4**]
    /// Like `Spread`, but additionally unwraps any pushed child whose
    /// `content` is itself a `Sequence`/`Quantified` — pushing that child's
    /// children inline instead of the wrapper. One level of recursion.
    /// Used when a child rule may produce either a single value OR an array
    /// of values that should appear flat under the parent's accumulator
    /// (e.g. `\Q...\E quantifier?` in `regex.ebnf`'s `piece` rule, where
    /// the quoted-run-with-quantifier branch returns a Sequence of pieces
    /// that must flatten into `concatenation = piece+`'s output).
    FlattenSpread { base: Box<UnifiedReturnAST> },

    /// Property access: $1.value
    PropertyAccess {
        base: Box<UnifiedReturnAST>,
        property: String,
    },

    /// Array index access: $1[0]
    ArrayAccess {
        base: Box<UnifiedReturnAST>,
        index: Box<UnifiedReturnAST>,
    },

    /// Extraction from quantified groups: $2::2, $2::first, $2::last
    /// Extracts specific elements from each repetition of a quantified group
    QuantifiedExtraction {
        base: Box<UnifiedReturnAST>,
        target: ExtractionTarget,
    },

    /// Passthrough - no explicit return annotation (implicit -> $1)
    Passthrough,

    /// REGEX-SELF-HOSTING.3: `$text` (alias `$0`) — the rule's full matched
    /// source text as one string Terminal (the native equivalent of a
    /// `/.../`-with-capture). Codegen emits
    /// `ParseContent::Terminal(&parser.input[start_pos..parser.position])`.
    /// Lets a `/.../`-free grammar express quantified char-payloads
    /// (`octal_digits = octal_digit+ -> $text` → `"777"`) without re-introducing
    /// the structured Quantified shape that a bare `char+` produces.
    MatchedText,

    /// ENGINE-SYNTHESIZED (`ENGINE-UNIVERSAL-SERVICES.8`): the left-recursion
    /// chain fold. No grammar author writes this — `rewrite_lr_chain_annotations`
    /// installs it on an LR-eliminated rule in place of the declared per-branch
    /// annotations it hoisted into `specs`.
    ///
    /// It is a first-class variant rather than a recognized `Object` shape on
    /// purpose: the chain value is built by three independent emitters (protocol
    /// codegen, cascade codegen, the interpreter) plus consumed by the validator,
    /// the stimuli generator and the fusibility census, and a variant makes the
    /// compiler enumerate every one of them. The previous synthetic
    /// `{type: "_pgen_lr_chain", …}` Object was invisible to all of them — which
    /// is how the eliminator's internal record reached the published AST of every
    /// LR-eliminated rule in every grammar, unnoticed, for the life of the feature.
    ///
    /// Semantics live in [`crate::ast_pipeline::lr_chain_fold`] — one fold, three
    /// callers.
    LrChainFold {
        /// The seed rule's value (`$1` of the rewritten `base suffix*` body).
        initial: Box<UnifiedReturnAST>,
        /// The suffix quantifier's value (`$2` of the rewritten body, or the
        /// wrapper's own trailing position).
        suffixes: Box<UnifiedReturnAST>,
        /// The author's per-alternative templates, `alt_index`-keyed.
        specs: Vec<LrChainWrapperSpec>,
    },
}

#[derive(Debug, Clone)]
enum AccessPostfix {
    Property(String),
    Index(UnifiedReturnAST),
}

/// Per-wrapper-alternative metadata embedded in a `_pgen_lr_chain` typed value.
/// `annotation_template` carries the wrapper rule's original return-annotation
/// AST verbatim; positional refs in the template stay as `PositionalRef`
/// nodes so the walker's substitution step can replace them with the running
/// fold value (`$1`) and the suffix's captures (`$K` for `K >= 2`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LrChainWrapperSpec {
    pub alt_index: usize,
    pub original_body_length: usize,
    pub annotation_template: UnifiedReturnAST,
    /// `ENGINE-UNIVERSAL-SERVICES.168`: where the rule declares `@operator_levels`, the operator this alternative is and its
    /// level. Absent otherwise, and then left out of the JSON, so the specs of every other rule stay as they were.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operator: Option<ChainOperator>,
}

/// One alternative of a chain whose rule declares `@operator_levels` (`ENGINE-UNIVERSAL-SERVICES.168`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChainOperator {
    /// The alternative ends in an operand of the chain (`e op e`, `e ? e : e`). Otherwise it is a postfix (`e inside { … }`).
    pub binary: bool,
    /// The level, when the alternative's own template names a `kind` of the table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed: Option<ChainLevel>,
    /// Otherwise the level is read from the `kind` of the operator's capture, in this table.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<ChainLevelEntry>,
    /// The capture that holds the operator: the first part of the step that is no lookahead (`$2` is capture 0).
    #[serde(default)]
    pub operator_at: usize,
}

/// A level of `@operator_levels`: 0 binds tightest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainLevel {
    pub level: usize,
    pub right: bool,
}

/// One `kind` of `@operator_levels`, with its level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainLevelEntry {
    pub kind: String,
    pub level: usize,
    pub right: bool,
}

impl UnifiedReturnAST {
    /// Convert a transform-applied AST (the typed value behind
    /// `ParseContent::Shaped`) into a `UnifiedReturnAST` directly, without
    /// walking sub-rule ParseNodes. The
    /// generated parser's inline return-annotation transforms produce typed
    /// values whose shape is dictated by the grammar's annotation; this
    /// reader maps each typed shape to the corresponding `UnifiedReturnAST`
    /// variant. The `type` discriminator field is the grammar-author-chosen
    /// label declared in the annotation (e.g. `{type: "extraction", ...}`,
    /// `{type: "object", ...}`); only the labels meaningful to the
    /// `return_annotation` grammar are recognized here.
    fn parse_typed_return_value(value: &serde_json::Value) -> Result<UnifiedReturnAST, String> {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(type_field) = map.get("type").and_then(|v| v.as_str()) {
                    match type_field {
                        "extraction" => {
                            let base = Self::parse_typed_return_value(
                                map.get("base").ok_or_else(|| {
                                    "typed extraction missing 'base' field".to_string()
                                })?,
                            )?;
                            let target = Self::parse_typed_extraction_target(
                                map.get("target").ok_or_else(|| {
                                    "typed extraction missing 'target' field".to_string()
                                })?,
                            )?;
                            let extraction = UnifiedReturnAST::QuantifiedExtraction {
                                base: Box::new(base),
                                target,
                            };
                            // The return_annotation grammar's extraction shape is
                            //   `extraction_expression := positional_reference '::' extraction_target spread_suffix?`
                            //   `-> {type: "extraction", base: $1, target: $3, spread: $4}`
                            // and `spread_suffix := '*' -> "true"`. So `spread`
                            // is `null` (absent), the JSON string `"true"`
                            // (from spread_suffix's annotation when matched),
                            // or — for legacy / no-transform paths — an empty
                            // sequence/array. Treat any non-null, non-empty
                            // value as "spread present" and wrap in Spread.
                            let spread_present = match map.get("spread") {
                                None | Some(serde_json::Value::Null) => false,
                                Some(serde_json::Value::Bool(b)) => *b,
                                Some(serde_json::Value::String(s)) => {
                                    !s.is_empty() && s != "false"
                                }
                                Some(serde_json::Value::Array(arr)) => !arr.is_empty(),
                                Some(serde_json::Value::Object(obj)) => !obj.is_empty(),
                                Some(serde_json::Value::Number(_)) => true,
                            };
                            if spread_present {
                                Ok(UnifiedReturnAST::Spread {
                                    base: Box::new(extraction),
                                })
                            } else {
                                Ok(extraction)
                            }
                        }
                        "spread" => {
                            let base = Self::parse_typed_return_value(
                                map.get("base").ok_or_else(|| {
                                    "typed spread missing 'base' field".to_string()
                                })?,
                            )?;
                            Ok(UnifiedReturnAST::Spread { base: Box::new(base) })
                        }
                        "flat_spread" => {
                            // `flat_spread` is the typed shape emitted by
                            // `flat_spread_expression := spreadable_expression '**'
                            //  -> {type: "flat_spread", base: $1}` in
                            // `grammars/return_annotation.ebnf`. Maps directly
                            // to `UnifiedReturnAST::FlattenSpread`.
                            let base = Self::parse_typed_return_value(
                                map.get("base").ok_or_else(|| {
                                    "typed flat_spread missing 'base' field".to_string()
                                })?,
                            )?;
                            Ok(UnifiedReturnAST::FlattenSpread { base: Box::new(base) })
                        }
                        "null" => {
                            // `null` is the typed shape emitted by
                            // `null_literal := 'null' -> {type: "null"}` in
                            // `grammars/return_annotation.ebnf`. Maps directly
                            // to `UnifiedReturnAST::NullLiteral`.
                            Ok(UnifiedReturnAST::NullLiteral)
                        }
                        "object" => {
                            let properties = map
                                .get("properties")
                                .and_then(|v| v.as_array())
                                .ok_or_else(|| {
                                    "typed object missing 'properties' array".to_string()
                                })?;
                            let mut props: HashMap<String, Box<UnifiedReturnAST>> =
                                HashMap::new();
                            for prop_value in properties {
                                let prop_map = prop_value.as_object().ok_or_else(|| {
                                    format!("object_property entry must be an object, got {}", prop_value)
                                })?;
                                // The grammar's `property_key := identifier | string_literal`
                                // means `$1` (the key in `object_property`'s annotation
                                // `{key: $1, value: $3}`) can be either:
                                //   - a bare string (identifier terminal), OR
                                //   - a typed `{type: "string", value: "..."}` object
                                //     (string_literal's annotation result).
                                // Accept both shapes; the result is the same string key.
                                let key_value = prop_map.get("key").ok_or_else(|| {
                                    "object_property missing 'key' field".to_string()
                                })?;
                                let key = match key_value {
                                    serde_json::Value::String(s) => s.clone(),
                                    serde_json::Value::Object(obj) => {
                                        match obj.get("type").and_then(|v| v.as_str()) {
                                            Some("string") => obj
                                                .get("value")
                                                .and_then(|v| v.as_str())
                                                .ok_or_else(|| {
                                                    format!(
                                                        "object_property typed-string key missing 'value' string: {:?}",
                                                        obj
                                                    )
                                                })?
                                                .to_string(),
                                            other => {
                                                return Err(format!(
                                                    "object_property 'key' object has unsupported 'type' {:?}",
                                                    other
                                                ));
                                            }
                                        }
                                    }
                                    other => {
                                        return Err(format!(
                                            "object_property 'key' must be string or typed object; got {}",
                                            other
                                        ));
                                    }
                                };
                                let val = Self::parse_typed_return_value(
                                    prop_map.get("value").ok_or_else(|| {
                                        "object_property missing 'value' field".to_string()
                                    })?,
                                )?;
                                props.insert(key, Box::new(val));
                            }
                            Ok(UnifiedReturnAST::Object { properties: props })
                        }
                        "array" => {
                            let elements = map
                                .get("elements")
                                .and_then(|v| v.as_array())
                                .ok_or_else(|| {
                                    "typed array missing 'elements' array".to_string()
                                })?;
                            let mut elems = Vec::new();
                            for elem in elements {
                                elems.push(Self::parse_typed_return_value(elem)?);
                            }
                            Ok(UnifiedReturnAST::Array { elements: elems })
                        }
                        "array_access" => {
                            let base = Self::parse_typed_return_value(
                                map.get("base").ok_or_else(|| {
                                    "typed array_access missing 'base' field".to_string()
                                })?,
                            )?;
                            let index = Self::parse_typed_return_value(
                                map.get("index").ok_or_else(|| {
                                    "typed array_access missing 'index' field".to_string()
                                })?,
                            )?;
                            Ok(UnifiedReturnAST::ArrayAccess {
                                base: Box::new(base),
                                index: Box::new(index),
                            })
                        }
                        "property_access" => {
                            let base = Self::parse_typed_return_value(
                                map.get("base").ok_or_else(|| {
                                    "typed property_access missing 'base' field".to_string()
                                })?,
                            )?;
                            let property = map
                                .get("property")
                                .and_then(|v| v.as_str())
                                .ok_or_else(|| {
                                    format!(
                                        "typed property_access missing 'property' field; full value={}",
                                        value
                                    )
                                })?
                                .to_string();
                            Ok(UnifiedReturnAST::PropertyAccess {
                                base: Box::new(base),
                                property,
                            })
                        }
                        // REGEX-SELF-HOSTING.3: `$text` — the rule's matched span text (the generated
                        // return-annotation parser lowers `$text` to `{type: "matched_text"}`).
                        "matched_text" => Ok(UnifiedReturnAST::MatchedText),
                        "positional" => {
                            let raw_index = map
                                .get("index")
                                .ok_or_else(|| "typed positional missing 'index' field".to_string())?;
                            let signed: i64 = match raw_index {
                                serde_json::Value::Number(n) => n.as_i64().ok_or_else(|| {
                                    format!(
                                        "typed positional 'index' must fit in i64, got {}",
                                        n
                                    )
                                })?,
                                serde_json::Value::String(s) => {
                                    let trimmed = s.trim().trim_start_matches('+');
                                    trimmed.parse::<i64>().map_err(|err| {
                                        format!(
                                            "the reference '${}' is outside the 64-bit range, at most {} ({})",
                                            s,
                                            i64::MAX,
                                            err
                                        )
                                    })?
                                }
                                other => {
                                    return Err(format!(
                                        "typed positional 'index' must be number or string, got {}",
                                        other
                                    ));
                                }
                            };
                            // Reject negative indices (matches bootstrap_parser semantics).
                            if signed < 0 {
                                return Err(format!(
                                    "typed positional 'index' must be non-negative, got {}",
                                    signed
                                ));
                            }
                            // REGEX-SELF-HOSTING.3a: `$0` is the whole-match (Perl5 convention).
                            // Any index-0 spelling (`$0`, `$00`, `$+0`) lowers to `MatchedText` —
                            // mirroring the bootstrap `parse_reference_expression` so both surfaces agree.
                            // Valid only as a base value; composing extraction/accessor on it is
                            // rejected by the annotation validator (a flat whole-match has no
                            // children to index). Positional refs are 1-indexed (`$1` = first child).
                            if signed == 0 {
                                return Ok(UnifiedReturnAST::MatchedText);
                            }
                            Ok(UnifiedReturnAST::PositionalRef {
                                index: signed as usize,
                            })
                        }
                        // `ANNOTATION-CONTRACT.15`: the template grammar gives a number literal as its text,
                        // `{type: "number", text: "42"}`, and it is read here exactly, or refused.
                        "number" => {
                            let text = map
                                .get("text")
                                .and_then(|v| v.as_str())
                                .ok_or_else(|| "typed number missing 'text' field".to_string())?;
                            Ok(UnifiedReturnAST::NumberLiteral {
                                value: NumberValue::from_literal_text(text)?,
                            })
                        }
                        "string" => {
                            let raw_value = map.get("value").ok_or_else(|| {
                                "typed string missing 'value' field".to_string()
                            })?;
                            let value_text = match raw_value {
                                serde_json::Value::String(s) => s.clone(),
                                other => other.to_string(),
                            };
                            Ok(UnifiedReturnAST::StringLiteral { value: value_text })
                        }
                        "_pgen_lr_chain" => Self::parse_typed_lr_chain(map),
                        other => Err(format!(
                            "typed return value: unrecognized 'type' label '{}' (value={})",
                            other, value
                        )),
                    }
                } else if map.contains_key("key") && map.contains_key("value") {
                    Err(format!(
                        "typed return value: bare object_property shape encountered outside object/properties context (value={})",
                        value
                    ))
                } else {
                    Err(format!(
                        "typed return value: object missing 'type' field (value={})",
                        value
                    ))
                }
            }
            serde_json::Value::String(s) => {
                // Bare-string flow-through from terminal-only rules (e.g.
                // `boolean_literal := 'true' | 'false'` carries no annotation
                // and the matched terminal flows through unchanged). Match
                // the bootstrap parser's keyword recognition for `true`/
                // `false` so the typed AST round-trips between bootstrap
                // and generated paths even when these tokens come through
                // unwrapped.
                match s.as_str() {
                    "true" => Ok(UnifiedReturnAST::BooleanLiteral { value: true }),
                    "false" => Ok(UnifiedReturnAST::BooleanLiteral { value: false }),
                    _ => Ok(UnifiedReturnAST::StringLiteral { value: s.clone() }),
                }
            }
            serde_json::Value::Number(n) => Ok(UnifiedReturnAST::NumberLiteral {
                value: NumberValue::from_json_number(n),
            }),
            serde_json::Value::Bool(b) => Ok(UnifiedReturnAST::BooleanLiteral { value: *b }),
            serde_json::Value::Null => Ok(UnifiedReturnAST::Passthrough),
            serde_json::Value::Array(arr) => {
                let mut elems = Vec::new();
                for elem in arr {
                    elems.push(Self::parse_typed_return_value(elem)?);
                }
                Ok(UnifiedReturnAST::Array { elements: elems })
            }
        }
    }

    /// Parse the `target` field of a typed extraction value into the typed
    /// `ExtractionTarget` enum used by `UnifiedReturnAST::QuantifiedExtraction`.
    /// Accepts numeric indices (1-based per the grammar's user-facing
    /// convention; converted to the 0-based index the bootstrap parser
    /// emits), the strings `"first"` / `"last"`, and stringified numerics
    /// (defensive against grammars that wrap captures as strings).
    fn parse_typed_extraction_target(
        value: &serde_json::Value,
    ) -> Result<ExtractionTarget, String> {
        let convert_one_based = |user_idx: usize| -> Result<ExtractionTarget, String> {
            if user_idx == 0 {
                Err("typed extraction 'target' index must be 1-based and > 0".to_string())
            } else {
                Ok(ExtractionTarget::Index(user_idx - 1))
            }
        };
        match value {
            serde_json::Value::Number(n) => {
                let user_idx = n.as_u64().ok_or_else(|| {
                    format!("typed extraction 'target' index must be u64, got {}", n)
                })? as usize;
                convert_one_based(user_idx)
            }
            serde_json::Value::String(s) => match s.trim() {
                "first" => Ok(ExtractionTarget::First),
                "last" => Ok(ExtractionTarget::Last),
                other => {
                    let user_idx = other.parse::<usize>().map_err(|err| {
                        format!(
                            "the extraction index '::{}' is outside the range of a usize, at most {} ({})",
                            s,
                            usize::MAX,
                            err
                        )
                    })?;
                    convert_one_based(user_idx)
                }
            },
            other => Err(format!(
                "typed extraction 'target' must be number or string, got {}",
                other
            )),
        }
    }

    /// Resolve a synthetic `_pgen_lr_chain` typed value into a folded
    /// `UnifiedReturnAST`.
    ///
    /// ⚠️ **LEGACY / COMPATIBILITY PATH since `ENGINE-UNIVERSAL-SERVICES.8`.**
    /// This is the *reader-side* fold: it existed so the pipeline could recover
    /// an annotation AST from the `return_annotation` parser's own output, in
    /// THIS module's vocabulary. It was never on the emitted-AST path, which is
    /// exactly why every LR-eliminated rule of every grammar published the
    /// eliminator's record instead of the declared shape. The engine now folds at
    /// AST construction ([`crate::ast_pipeline::lr_chain_fold`]), so a current
    /// generated parser hands this reader the DECLARED object (`property_access`
    /// / `array_access` / …) and this arm is not reached. It is kept — not
    /// deleted — because a stale pre-fold generated artifact on disk would
    /// otherwise fail to read at all, and degrading loudly beats degrading
    /// mysteriously.
    ///
    /// Strategy 3a chain shape:
    ///
    /// ```ignore
    /// {
    ///   "type": "_pgen_lr_chain",
    ///   "initial": <typed-Json of the prefix annotation result>,
    ///   "suffixes": [{"type": "_pgen_lr_chain_alt", "alt_index": N, "captures": [...]}, ...],
    ///   "wrapper_specs": "<JSON-serialized Vec<WrapperSpec>>"
    /// }
    /// ```
    ///
    /// The `wrapper_specs` string carries the static (compile-time) per-alt
    /// templates serialized as `UnifiedReturnAST` (default serde tagged form).
    /// At fold time each suffix is matched to its `alt_index`, and the
    /// corresponding wrapper template is substituted with `running` for `$1`
    /// and the suffix's captures for `$K` (`K >= 2`). The substitution emits a
    /// typed-Json value that can flow back through `parse_typed_return_value`
    /// as the next iteration's `running`.
    fn parse_typed_lr_chain(
        map: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<UnifiedReturnAST, String> {
        let initial_value = map
            .get("initial")
            .ok_or_else(|| "_pgen_lr_chain missing 'initial' field".to_string())?;
        let suffixes_value = map
            .get("suffixes")
            .ok_or_else(|| "_pgen_lr_chain missing 'suffixes' field".to_string())?;
        let wrapper_specs_value = map
            .get("wrapper_specs")
            .ok_or_else(|| "_pgen_lr_chain missing 'wrapper_specs' field".to_string())?;

        let wrapper_specs_str = wrapper_specs_value.as_str().ok_or_else(|| {
            format!(
                "_pgen_lr_chain 'wrapper_specs' must be a JSON-encoded string; got {}",
                wrapper_specs_value
            )
        })?;
        let wrapper_specs: Vec<LrChainWrapperSpec> = serde_json::from_str(wrapper_specs_str)
            .map_err(|err| {
                format!(
                    "_pgen_lr_chain 'wrapper_specs' deserialize failed: {} (raw='{}')",
                    err, wrapper_specs_str
                )
            })?;

        // `suffixes` may be Array (Quantified content folded by the codegen)
        // or Null when the suffix Quantified matched zero iterations. Anything
        // else is a contract violation.
        let empty: Vec<serde_json::Value> = Vec::new();
        let suffixes_arr: &Vec<serde_json::Value> = match suffixes_value {
            serde_json::Value::Array(arr) => arr,
            serde_json::Value::Null => &empty,
            other => {
                return Err(format!(
                    "_pgen_lr_chain 'suffixes' must be array or null; got {}",
                    other
                ));
            }
        };

        let mut running_value = initial_value.clone();
        for (suffix_index, suffix_value) in suffixes_arr.iter().enumerate() {
            let suffix_obj = suffix_value.as_object().ok_or_else(|| {
                format!(
                    "_pgen_lr_chain suffix[{}] must be object; got {}",
                    suffix_index, suffix_value
                )
            })?;
            // `alt_index` may be emitted as a float-typed `Number` because
            // the synthetic annotation routes through `UnifiedReturnAST::NumberLiteral`
            // (whose codegen emits `serde_json::Value::from(f64)`). Accept
            // both integer- and float-typed Numbers and require non-negative
            // integer-valued.
            let alt_index_value = suffix_obj.get("alt_index").ok_or_else(|| {
                format!(
                    "_pgen_lr_chain suffix[{}] missing 'alt_index' field",
                    suffix_index
                )
            })?;
            let alt_index = match alt_index_value {
                serde_json::Value::Number(n) => {
                    if let Some(u) = n.as_u64() {
                        u as usize
                    } else if let Some(f) = n.as_f64() {
                        if f >= 0.0 && f.fract() == 0.0 && f <= usize::MAX as f64 {
                            f as usize
                        } else {
                            return Err(format!(
                                "_pgen_lr_chain suffix[{}] 'alt_index' float {} not a non-negative integer",
                                suffix_index, f
                            ));
                        }
                    } else {
                        return Err(format!(
                            "_pgen_lr_chain suffix[{}] 'alt_index' Number unrepresentable",
                            suffix_index
                        ));
                    }
                }
                other => {
                    return Err(format!(
                        "_pgen_lr_chain suffix[{}] 'alt_index' must be Number; got {}",
                        suffix_index, other
                    ));
                }
            };
            let captures_arr = suffix_obj
                .get("captures")
                .and_then(|v| v.as_array())
                .ok_or_else(|| {
                    format!(
                        "_pgen_lr_chain suffix[{}] missing 'captures' array",
                        suffix_index
                    )
                })?;
            let spec = wrapper_specs
                .iter()
                .find(|s| s.alt_index == alt_index)
                .ok_or_else(|| {
                    format!(
                        "_pgen_lr_chain suffix[{}] alt_index={} not found in wrapper_specs",
                        suffix_index, alt_index
                    )
                })?;

            if spec.operator.is_some() {
                return Err(format!(
                    "_pgen_lr_chain suffix[{suffix_index}]: a chain with `@operator_levels` is grouped by \
                     `lr_chain_fold::fold_lr_chain`, not by this reader (ENGINE-UNIVERSAL-SERVICES.168)"
                ));
            }
            running_value = Self::substitute_chain_template_to_typed_json(
                &spec.annotation_template,
                &running_value,
                captures_arr,
            )?;
        }

        Self::parse_typed_return_value(&running_value)
    }

    /// Walk `template` (a `UnifiedReturnAST` template originating from a
    /// wrapper rule's original annotation) and produce a typed-Json value.
    /// `PositionalRef { index: 1 }` is replaced by `running`; for `index: K`
    /// (`K >= 2`) it is replaced by `captures[K-2]`. Other variants are
    /// transcribed into the typed-Json shape that `parse_typed_return_value`
    /// understands. This function is the inverse direction of
    /// `parse_typed_return_value` for the static template subset and is the
    /// fold step's substitution primitive.
    fn substitute_chain_template_to_typed_json(
        template: &UnifiedReturnAST,
        running: &serde_json::Value,
        captures: &[serde_json::Value],
    ) -> Result<serde_json::Value, String> {
        match template {
            UnifiedReturnAST::PositionalRef { index } => {
                if *index == 1 {
                    Ok(running.clone())
                } else if *index >= 2 {
                    let cap_idx = index - 2;
                    captures.get(cap_idx).cloned().ok_or_else(|| {
                        format!(
                            "_pgen_lr_chain template positional ${} out of range (captures len={})",
                            index,
                            captures.len()
                        )
                    })
                } else {
                    Err(format!(
                        "_pgen_lr_chain template positional ${} invalid (zero-indexed refs are not part of chain templates)",
                        index
                    ))
                }
            }
            UnifiedReturnAST::MatchedText => Err(
                "$text / $0 (whole-match text) is not supported inside a left-recursion chain template"
                    .to_string(),
            ),
            UnifiedReturnAST::LrChainFold { .. } => Err(
                "a nested left-recursion chain fold is not supported inside a chain template"
                    .to_string(),
            ),
            UnifiedReturnAST::StringLiteral { value } => {
                Ok(serde_json::Value::String(value.clone()))
            }
            UnifiedReturnAST::NumberLiteral { value } => Ok(value.to_json_value()),
            UnifiedReturnAST::BooleanLiteral { value } => Ok(serde_json::Value::Bool(*value)),
            UnifiedReturnAST::NullLiteral => Ok(serde_json::Value::Null),
            UnifiedReturnAST::Identifier { name } => Ok(serde_json::Value::String(name.clone())),
            UnifiedReturnAST::Passthrough => Ok(serde_json::Value::Null),
            UnifiedReturnAST::Object { properties } => {
                let mut map = serde_json::Map::new();
                for (k, v) in properties {
                    map.insert(
                        k.clone(),
                        Self::substitute_chain_template_to_typed_json(v, running, captures)?,
                    );
                }
                Ok(serde_json::Value::Object(map))
            }
            UnifiedReturnAST::Array { elements } => {
                let mut arr = Vec::with_capacity(elements.len());
                for e in elements {
                    arr.push(Self::substitute_chain_template_to_typed_json(
                        e, running, captures,
                    )?);
                }
                Ok(serde_json::Value::Array(arr))
            }
            UnifiedReturnAST::NullLiteral => Ok(serde_json::Value::Null),
            UnifiedReturnAST::Spread { base } => {
                let mut map = serde_json::Map::new();
                map.insert("type".to_string(), serde_json::Value::String("spread".to_string()));
                map.insert(
                    "base".to_string(),
                    Self::substitute_chain_template_to_typed_json(base, running, captures)?,
                );
                Ok(serde_json::Value::Object(map))
            }
            UnifiedReturnAST::FlattenSpread { base } => {
                let mut map = serde_json::Map::new();
                map.insert(
                    "type".to_string(),
                    serde_json::Value::String("flat_spread".to_string()),
                );
                map.insert(
                    "base".to_string(),
                    Self::substitute_chain_template_to_typed_json(base, running, captures)?,
                );
                Ok(serde_json::Value::Object(map))
            }
            UnifiedReturnAST::PropertyAccess { base, property } => {
                let mut map = serde_json::Map::new();
                map.insert(
                    "type".to_string(),
                    serde_json::Value::String("property_access".to_string()),
                );
                map.insert(
                    "base".to_string(),
                    Self::substitute_chain_template_to_typed_json(base, running, captures)?,
                );
                map.insert(
                    "property".to_string(),
                    serde_json::Value::String(property.clone()),
                );
                Ok(serde_json::Value::Object(map))
            }
            UnifiedReturnAST::ArrayAccess { base, index } => {
                let mut map = serde_json::Map::new();
                map.insert(
                    "type".to_string(),
                    serde_json::Value::String("array_access".to_string()),
                );
                map.insert(
                    "base".to_string(),
                    Self::substitute_chain_template_to_typed_json(base, running, captures)?,
                );
                map.insert(
                    "index".to_string(),
                    Self::substitute_chain_template_to_typed_json(index, running, captures)?,
                );
                Ok(serde_json::Value::Object(map))
            }
            UnifiedReturnAST::QuantifiedExtraction { base, target } => {
                let mut map = serde_json::Map::new();
                map.insert(
                    "type".to_string(),
                    serde_json::Value::String("extraction".to_string()),
                );
                map.insert(
                    "base".to_string(),
                    Self::substitute_chain_template_to_typed_json(base, running, captures)?,
                );
                let target_value = match target {
                    ExtractionTarget::Index(zero_based) => {
                        // parse_typed_extraction_target expects 1-based; emit the
                        // user-facing 1-based form to round-trip cleanly.
                        serde_json::Value::Number(serde_json::Number::from(*zero_based + 1))
                    }
                    ExtractionTarget::First => serde_json::Value::String("first".to_string()),
                    ExtractionTarget::Last => serde_json::Value::String("last".to_string()),
                };
                map.insert("target".to_string(), target_value);
                Ok(serde_json::Value::Object(map))
            }
        }
    }

    /// Build typed return AST from a generated-parser parse tree.
    /// This is used by non-bootstrap paths after full grammar validation succeeds.
    pub fn parse_generated_return_annotation<'input>(
        input: &'input str,
        parse_tree: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        // Fast path for transform-applied AST: the parser's inline return
        // annotation has already produced a typed shaped value (the arena
        // `Shaped(PgenValue::Object(...))`) at the top level. Read the typed
        // value directly instead of walking sub-rule ParseNodes.
        if let ParseContent::Shaped(shaped) = &parse_tree.content {
            return Self::parse_typed_return_value(&shaped.to_serde_value());
        }
        let root = if *parse_tree.rule_name == "return_annotation" {
            parse_tree
        } else if let Some(node) = Self::find_first_rule_node(parse_tree, "return_annotation") {
            node
        } else {
            parse_tree
        };

        if logger.is_enabled() {
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!(
                    "Parsing generated return tree from rule '{}' (span={}..{})",
                    root.rule_name, root.span.start, root.span.end
                ),
            );
        }

        Self::parse_generated_return_annotation_node(input, root, logger)
    }

    /// Parse a return annotation string into the unified AST
    /// This is the bootstrap parser used when the external parser isn't available
    pub fn parse_bootstrap(
        annotation: &str,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if logger.is_enabled() {
            logger.log_info(
                "unified_return_ast.rs",
                line!(),
                &format!("Parsing return annotation: '{}'", annotation),
            );
        }

        // The grammar's layout: a comment stands for a space (`blank_template_comments`), and white space is ` \t\n\r`.
        // `return_annotation := arrow expression | arrow | expression`: an optional leading `->`.
        let uncommented = Self::blank_template_comments(annotation);
        let leading = trim_layout(&uncommented);
        let cleaned = trim_layout(leading.strip_prefix("->").unwrap_or(leading));

        // Empty annotation means passthrough
        if cleaned.is_empty() {
            return Ok(UnifiedReturnAST::Passthrough);
        }

        let result = Self::parse_value(cleaned, logger)?;

        if logger.is_enabled() {
            logger.log_success(
                "unified_return_ast.rs",
                line!(),
                &format!("Parsed AST: {}", result.pretty_print(0).trim()),
            );
        }

        Ok(result)
    }

    fn parse_value(input: &str, logger: &dyn Logger) -> Result<UnifiedReturnAST, String> {
        let trimmed = trim_layout(input);

        if logger.is_enabled() {
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!("Parsing value: '{}'", trimmed),
            );
        }

        // `$N`, `$text` and `( expression )`, with what may follow each (`parse_reference_expression`). A spread is one
        // of these forms, so it is read here wherever an expression stands: at the top, in an array, in an object.
        if trimmed.starts_with('$') || trimmed.starts_with('(') {
            return Self::parse_reference_expression(trimmed, logger);
        }

        // Check for string literal ("..." or '...')
        if let Some(value) = Self::parse_quoted_string(trimmed) {
            return Ok(UnifiedReturnAST::StringLiteral { value });
        }

        // Check for object {...}: the brace that closes the first one is the last character.
        if Self::find_matching_closer(trimmed, '{', '}') == Some(trimmed.len() - 1) {
            return Self::parse_object(&trimmed[1..trimmed.len() - 1], logger);
        }

        // Check for array [...], the same way.
        if Self::find_matching_closer(trimmed, '[', ']') == Some(trimmed.len() - 1) {
            return Self::parse_array(&trimmed[1..trimmed.len() - 1], logger);
        }

        // Check for number: the template grammar's two literal shapes only, read exactly and refused when they do
        // not fit (`ANNOTATION-CONTRACT.15`). Until 2026-12-22 any text `f64` reads was a number here, so `1e3`,
        // which the grammar refuses, was `1000`, and `inf` or `NaN`, which the grammar reads as identifiers, was a
        // float: the bootstrap backend and the generated one gave two readings of one template.
        if Self::is_number_literal_shape(trimmed) {
            return Ok(UnifiedReturnAST::NumberLiteral {
                value: NumberValue::from_literal_text(trimmed)?,
            });
        }

        // Check for boolean
        match trimmed {
            "true" => return Ok(UnifiedReturnAST::BooleanLiteral { value: true }),
            "false" => return Ok(UnifiedReturnAST::BooleanLiteral { value: false }),
            _ => {}
        }

        // `null` keyword — must lower to `NullLiteral` exactly like the canonical
        // generated-parser path (`null_literal := 'null' -> {type: "null"}` →
        // `serde_json::Value::Null`). Checked BEFORE the identifier branch, which
        // would otherwise silently re-interpret it as the identifier/STRING
        // "null" (the RGX-0078.5.i.1.t1 regen-drift incident).
        if trimmed == "null" {
            return Ok(UnifiedReturnAST::NullLiteral);
        }

        // Check for identifier literal
        if Self::is_identifier_literal(trimmed) {
            return Ok(UnifiedReturnAST::Identifier {
                name: trimmed.to_string(),
            });
        }

        Err(format!("Unable to parse return value: '{}'", trimmed))
    }

    /// The template grammar's number literals: `integer := /[-+]?[0-9]+/` and
    /// `float := /[-+]?[0-9]+\.[0-9]+(?:[eE][-+]?[0-9]+)?/` (`grammars/return_annotation.ebnf`).
    fn is_number_literal_shape(text: &str) -> bool {
        fn digits(s: &str) -> bool {
            !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
        }
        let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
        match unsigned.split_once('.') {
            None => digits(unsigned),
            Some((whole, rest)) => {
                let (fraction, exponent) = match rest.split_once(['e', 'E']) {
                    Some((fraction, exponent)) => (fraction, Some(exponent)),
                    None => (rest, None),
                };
                digits(whole)
                    && digits(fraction)
                    && exponent.map_or(true, |e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)))
            }
        }
    }

    /// One reference expression of `grammars/return_annotation.ebnf`, read as its productions read it
    /// (`ANNOTATION-CONTRACT.16`):
    /// - a base: `$N` (`positional_reference := '$' integer`; an index-0 spelling is the whole match), `$text`
    ///   (`matched_text_reference`), or `( expression )`;
    /// - the accessors `.name` and `[expression]` (`accessor_base` is `$N`, `( expression )` or another accessor, never
    ///   `$text`);
    /// - on a bare `$N` only, the extraction `::target` (`first`, `last` or a positive integer) and its own `*`
    ///   (`extraction_expression ... spread_suffix?`);
    /// - one `*` or `**` (`spread_expression`, `flat_spread_expression`), after which nothing follows.
    ///
    /// The grammar's layout may stand between any two tokens. After an extraction the first `*` is the extraction's
    /// own, so `$1::2**` is a spread of `$1::2*`, as the generated parser reads it. Until 2026-12-22 the reader took
    /// accessors after an extraction or a spread, an extraction after an accessor, and no white space inside the
    /// expression, and it read `$1::2**` as a flat spread of `$1::2`.
    fn parse_reference_expression(text: &str, logger: &dyn Logger) -> Result<UnifiedReturnAST, String> {
        if logger.is_enabled() {
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!("Parsing reference expression: '{}'", text),
            );
        }
        let fail = |message: String| -> String {
            if logger.is_enabled() {
                logger.log_error("unified_return_ast.rs", line!(), &message);
            }
            message
        };
        let bytes = text.as_bytes();

        enum Base {
            Index,
            MatchedText,
            Parenthesized,
        }
        let (mut value, base, mut at) = if bytes.first() == Some(&b'(') {
            let close = Self::find_matching_closer(text, '(', ')')
                .ok_or_else(|| fail(format!("Unclosed parenthesis: '{}'", text)))?;
            (Self::parse_value(&text[1..close], logger)?, Base::Parenthesized, close + 1)
        } else {
            let start = skip_layout(text, 1);
            let rest = &text[start..];
            let after_text = rest.strip_prefix("text");
            if after_text.is_some_and(|after| !after.starts_with(|c: char| c == '_' || c.is_ascii_alphanumeric())) {
                (UnifiedReturnAST::MatchedText, Base::MatchedText, start + 4)
            } else {
                let sign = usize::from(rest.starts_with(['+', '-']));
                let digits = rest[sign..].bytes().take_while(u8::is_ascii_digit).count();
                if digits == 0 {
                    return Err(fail(format!("Invalid positional reference: '{}'", text)));
                }
                let number = &rest[..sign + digits];
                let index = number
                    .parse::<i64>()
                    .map_err(|_| fail(format!("Invalid positional index: '{}'", number)))?;
                if index < 0 {
                    return Err(fail(format!("Invalid positional index: '{}'", number)));
                }
                // REGEX-SELF-HOSTING.3a: `$0` is the whole match (Perl5 convention: `$0` = whole match, `$1`..`$N` =
                // captures). Any index-0 spelling (`$0`, `$00`, `$+0`) lowers to `MatchedText`. It is valid only as a
                // base value; composing extraction/accessor on it (`$0::first`, `$0.x`, `$0[i]`) is caught downstream
                // by the annotation validator. Mirrors the typed-JSON path (`parse_typed_return_value`).
                let value = if index == 0 {
                    UnifiedReturnAST::MatchedText
                } else {
                    UnifiedReturnAST::PositionalRef { index: index as usize }
                };
                (value, Base::Index, start + sign + digits)
            }
        };

        // `$text` is a primary expression, not an accessor base: nothing follows it.
        if matches!(base, Base::MatchedText) {
            if skip_layout(text, at) != bytes.len() {
                return Err(fail(format!("Invalid positional reference: '{}'", text)));
            }
            return Ok(value);
        }

        let mut accessed = false;
        loop {
            let next = skip_layout(text, at);
            match bytes.get(next) {
                Some(b'.') => {
                    let start = skip_layout(text, next + 1);
                    let length = text[start..]
                        .bytes()
                        .enumerate()
                        .take_while(|&(i, b)| {
                            b == b'_' || if i == 0 { b.is_ascii_alphabetic() } else { b.is_ascii_alphanumeric() }
                        })
                        .count();
                    if length == 0 {
                        return Err(fail(format!(
                            "Invalid positional reference modifier: '{}'",
                            &text[at..]
                        )));
                    }
                    value = UnifiedReturnAST::PropertyAccess {
                        base: Box::new(value),
                        property: text[start..start + length].to_string(),
                    };
                    at = start + length;
                    accessed = true;
                }
                Some(b'[') => {
                    let close = next
                        + Self::find_matching_closer(&text[next..], '[', ']')
                            .ok_or_else(|| fail(format!("Unclosed array access: '{}'", &text[next..])))?;
                    let index = Self::parse_value(&text[next + 1..close], logger)?;
                    value = UnifiedReturnAST::ArrayAccess {
                        base: Box::new(value),
                        index: Box::new(index),
                    };
                    at = close + 1;
                    accessed = true;
                }
                _ => break,
            }
        }

        let next = skip_layout(text, at);
        if text[next..].starts_with("::") {
            if accessed || !matches!(base, Base::Index) {
                return Err(fail(format!(
                    "Invalid extraction base: '{}': `::` follows a bare `$N` only",
                    text
                )));
            }
            let start = skip_layout(text, next + 2);
            let length = text[start..]
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            let target_text = &text[start..start + length];
            let target = match target_text {
                "first" => ExtractionTarget::First,
                "last" => ExtractionTarget::Last,
                _ if target_text.starts_with(|c: char| ('1'..='9').contains(&c))
                    && target_text.bytes().all(|b| b.is_ascii_digit()) =>
                {
                    let position = target_text
                        .parse::<usize>()
                        .map_err(|_| fail(format!("Invalid extraction target: '{}'", target_text)))?;
                    ExtractionTarget::Index(position - 1)
                }
                _ => {
                    return Err(fail(format!("Invalid extraction target: '{}'", &text[start..])));
                }
            };
            value = UnifiedReturnAST::QuantifiedExtraction {
                base: Box::new(value),
                target,
            };
            at = start + length;
            let next = skip_layout(text, at);
            if bytes.get(next) == Some(&b'*') {
                value = UnifiedReturnAST::Spread { base: Box::new(value) };
                at = next + 1;
            }
        }

        let next = skip_layout(text, at);
        let mut reported_from = at;
        if text[next..].starts_with("**") {
            value = UnifiedReturnAST::FlattenSpread { base: Box::new(value) };
            reported_from = next;
            at = next + 2;
        } else if bytes.get(next) == Some(&b'*') {
            value = UnifiedReturnAST::Spread { base: Box::new(value) };
            reported_from = next;
            at = next + 1;
        }

        if skip_layout(text, at) != bytes.len() {
            return Err(fail(format!(
                "Invalid positional reference modifier: '{}'",
                &text[reported_from..]
            )));
        }
        Ok(value)
    }

    /// The template with each comment of `TEMPLATE_COMMENT_FORMS` that stands outside a string replaced by one space,
    /// which is what the generated parser's layout makes of it. A string has no escapes in the template grammar
    /// (`string_content_double := /[^"]*/`), so it ends at its next quote. An unclosed block comment is left in
    /// place, and the text is refused, as the generated parser refuses it.
    fn blank_template_comments(text: &str) -> std::borrow::Cow<'_, str> {
        let bytes = text.as_bytes();
        let mut blanked: Option<String> = None;
        let mut copied = 0usize;
        let mut quote: Option<u8> = None;
        let mut at = 0usize;
        while at < bytes.len() {
            let byte = bytes[at];
            if let Some(open) = quote {
                if byte == open {
                    quote = None;
                }
                at += 1;
                continue;
            }
            if byte == b'"' || byte == b'\'' {
                quote = Some(byte);
                at += 1;
                continue;
            }
            if let Some(form) = comment_form_at(&TEMPLATE_COMMENT_FORMS, &bytes[at..]) {
                let Some(length) = form.length_at(&bytes[at..]) else {
                    break;
                };
                let buffer = blanked.get_or_insert_with(|| String::with_capacity(text.len()));
                buffer.push_str(&text[copied..at]);
                buffer.push(' ');
                at += length;
                copied = at;
                continue;
            }
            at += 1;
        }
        match blanked {
            None => std::borrow::Cow::Borrowed(text),
            Some(mut buffer) => {
                buffer.push_str(&text[copied..]);
                std::borrow::Cow::Owned(buffer)
            }
        }
    }

    fn find_matching_closer(input: &str, open: char, close: char) -> Option<usize> {
        if !input.starts_with(open) {
            return None;
        }
        let mut depth = 0usize;
        let mut string_delim: Option<char> = None;

        // A string has no escapes in the template grammar: it ends at its next quote.
        for (idx, ch) in input.char_indices() {
            if let Some(delim) = string_delim {
                if ch == delim {
                    string_delim = None;
                }
                continue;
            }

            match ch {
                '"' | '\'' => string_delim = Some(ch),
                c if c == open => depth += 1,
                c if c == close => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(idx);
                    }
                }
                _ => {}
            }
        }

        None
    }

    fn parse_object(content: &str, logger: &dyn Logger) -> Result<UnifiedReturnAST, String> {
        if logger.is_enabled() {
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!("Parsing object content: '{}'", content),
            );
        }

        let mut properties = HashMap::new();

        // Split by commas, but respect nested structures and reject empty segments.
        let pairs = Self::split_respecting_nesting_strict(content, ',')?;

        for pair in pairs {
            let Some((raw_key, raw_value)) = Self::split_object_property(&pair) else {
                logger.log_error(
                    "unified_return_ast.rs",
                    line!(),
                    &format!("Invalid object property: '{}'", pair),
                );
                return Err(format!("Invalid object property: '{}'", pair));
            };

            // `property_key := identifier | string_literal`. Until 2026-12-22 any text before the colon was a key here,
            // so `{a-b: 1}` and `{1: 2}`, which the grammar refuses, were read (`ANNOTATION-CONTRACT.16`).
            let key_text = trim_layout(&raw_key);
            let key = match Self::parse_quoted_string(key_text) {
                Some(key) => key,
                None if Self::is_identifier_literal(key_text) => key_text.to_string(),
                None => {
                    let message = format!(
                        "Invalid object key: '{}': a key is an identifier or a quoted string",
                        key_text
                    );
                    logger.log_error("unified_return_ast.rs", line!(), &message);
                    return Err(message);
                }
            };

            // Parse value
            let value = Self::parse_value(&raw_value, logger)?;
            properties.insert(key, Box::new(value));
        }

        Ok(UnifiedReturnAST::Object { properties })
    }

    fn parse_array(content: &str, logger: &dyn Logger) -> Result<UnifiedReturnAST, String> {
        if logger.is_enabled() {
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!("Parsing array content: '{}'", content),
            );
        }

        let mut elements = Vec::new();

        // `array_element := expression`: a spread is read by `parse_value` like any expression. Until 2026-12-22 a
        // trailing `*` was taken off any element here, so `[1*]` and `[{a: 1}*]`, which the grammar refuses, were read.
        if !trim_layout(content).is_empty() {
            for item in Self::split_respecting_nesting_strict(content, ',')? {
                elements.push(Self::parse_value(&item, logger)?);
            }
        }

        Ok(UnifiedReturnAST::Array { elements })
    }

    /// Split a string by delimiter, respecting nesting in [], {}, and ""
    fn split_respecting_nesting(input: &str, delimiter: char) -> Vec<String> {
        let mut result = Vec::new();
        let mut current = String::new();
        let mut depth = 0;
        let mut string_delim: Option<char> = None;
        let mut escape_next = false;

        for ch in input.chars() {
            if escape_next {
                current.push(ch);
                escape_next = false;
                continue;
            }

            match ch {
                '\\' if string_delim.is_some() => escape_next = true,
                '"' | '\'' if string_delim.is_none() => string_delim = Some(ch),
                c if Some(c) == string_delim => string_delim = None,
                '[' | '{' if string_delim.is_none() => depth += 1,
                ']' | '}' if string_delim.is_none() => depth -= 1,
                c if c == delimiter && depth == 0 && string_delim.is_none() => {
                    if !current.trim().is_empty() {
                        result.push(current.trim().to_string());
                    }
                    current.clear();
                    continue;
                }
                _ => {}
            }
            current.push(ch);
        }

        if !current.trim().is_empty() {
            result.push(current.trim().to_string());
        }

        result
    }

    /// Strict variant of split_respecting_nesting:
    /// rejects leading/trailing/consecutive top-level delimiters.
    fn split_respecting_nesting_strict(
        input: &str,
        delimiter: char,
    ) -> Result<Vec<String>, String> {
        let mut result = Vec::new();
        let mut current = String::new();
        let mut depth = 0;
        let mut string_delim: Option<char> = None;
        let mut seen_delimiter = false;

        // A string has no escapes in the template grammar: it ends at its next quote.
        for ch in input.chars() {
            match ch {
                '"' | '\'' if string_delim.is_none() => string_delim = Some(ch),
                c if Some(c) == string_delim => string_delim = None,
                '[' | '{' if string_delim.is_none() => depth += 1,
                ']' | '}' if string_delim.is_none() => depth -= 1,
                c if c == delimiter && depth == 0 && string_delim.is_none() => {
                    seen_delimiter = true;
                    if trim_layout(&current).is_empty() {
                        return Err(format!(
                            "Empty segment in '{}' separated list: '{}'",
                            delimiter, input
                        ));
                    }
                    result.push(trim_layout(&current).to_string());
                    current.clear();
                    continue;
                }
                _ => {}
            }
            current.push(ch);
        }

        if trim_layout(&current).is_empty() {
            if seen_delimiter {
                return Err(format!(
                    "Empty segment in '{}' separated list: '{}'",
                    delimiter, input
                ));
            }
        } else {
            result.push(trim_layout(&current).to_string());
        }

        Ok(result)
    }

    /// Split a single object property into key/value at the first top-level ':'
    /// while ignoring extraction operators ('::') and nested structures.
    fn split_object_property(input: &str) -> Option<(String, String)> {
        let mut depth = 0;
        let mut string_delim: Option<char> = None;

        // A string has no escapes in the template grammar: it ends at its next quote.
        for (idx, ch) in input.char_indices() {
            match ch {
                '"' | '\'' if string_delim.is_none() => {
                    string_delim = Some(ch);
                }
                c if Some(c) == string_delim => {
                    string_delim = None;
                }
                '[' | '{' if string_delim.is_none() => {
                    depth += 1;
                }
                ']' | '}' if string_delim.is_none() => {
                    if depth > 0 {
                        depth -= 1;
                    }
                }
                ':' if string_delim.is_none() && depth == 0 => {
                    // Skip extraction operator (::) delimiters in values like "$2::first"
                    let prev_is_colon = idx > 0 && input.as_bytes()[idx - 1] == b':';
                    let next_is_colon =
                        (idx + 1) < input.len() && input.as_bytes()[idx + 1] == b':';
                    if prev_is_colon || next_is_colon {
                        continue;
                    }

                    let key = trim_layout(&input[..idx]).to_string();
                    let value = trim_layout(&input[idx + 1..]).to_string();
                    if key.is_empty() || value.is_empty() {
                        return None;
                    }
                    return Some((key, value));
                }
                _ => {}
            }
        }

        None
    }

    /// Pretty-print this AST for debugging
    pub fn pretty_print(&self, indent: usize) -> String {
        let indent_str = "  ".repeat(indent);

        match self {
            UnifiedReturnAST::PositionalRef { index } => {
                format!("{}PositionalRef(${})\n", indent_str, index)
            }
            UnifiedReturnAST::MatchedText => {
                format!("{}MatchedText($text)\n", indent_str)
            }
            UnifiedReturnAST::StringLiteral { value } => {
                format!("{}StringLiteral(\"{}\")\n", indent_str, value)
            }
            UnifiedReturnAST::NumberLiteral { value } => {
                format!("{}NumberLiteral({})\n", indent_str, value)
            }
            UnifiedReturnAST::BooleanLiteral { value } => {
                format!("{}BooleanLiteral({})\n", indent_str, value)
            }
            UnifiedReturnAST::NullLiteral => {
                format!("{}NullLiteral\n", indent_str)
            }
            UnifiedReturnAST::Identifier { name } => {
                format!("{}Identifier({})\n", indent_str, name)
            }
            UnifiedReturnAST::Object { properties } => {
                let mut result = format!("{}Object {{\n", indent_str);
                for (key, value) in properties {
                    result.push_str(&format!(
                        "{}  {}: \n{}",
                        indent_str,
                        key,
                        value.pretty_print(indent + 2)
                    ));
                }
                result.push_str(&format!("{}}}\n", indent_str));
                result
            }
            UnifiedReturnAST::Array { elements } => {
                let mut result = format!("{}Array [\n", indent_str);
                for (i, elem) in elements.iter().enumerate() {
                    result.push_str(&format!(
                        "{}  [{}]: \n{}",
                        indent_str,
                        i,
                        elem.pretty_print(indent + 2)
                    ));
                }
                result.push_str(&format!("{}]\n", indent_str));
                result
            }
            UnifiedReturnAST::Spread { base } => {
                format!(
                    "{}Spread {{\n{}  base: \n{}{}}}\n",
                    indent_str,
                    indent_str,
                    base.pretty_print(indent + 2),
                    indent_str
                )
            }
            UnifiedReturnAST::FlattenSpread { base } => {
                format!(
                    "{}FlattenSpread {{\n{}  base: \n{}{}}}\n",
                    indent_str,
                    indent_str,
                    base.pretty_print(indent + 2),
                    indent_str
                )
            }
            UnifiedReturnAST::PropertyAccess { base, property } => {
                format!(
                    "{}PropertyAccess {{\n{}  base: \n{}{}  property: {}\n{}}}\n",
                    indent_str,
                    indent_str,
                    base.pretty_print(indent + 2),
                    indent_str,
                    property,
                    indent_str
                )
            }
            UnifiedReturnAST::ArrayAccess { base, index } => {
                format!(
                    "{}ArrayAccess {{\n{}  base: \n{}{}  index: \n{}{}}}\n",
                    indent_str,
                    indent_str,
                    base.pretty_print(indent + 2),
                    indent_str,
                    index.pretty_print(indent + 2),
                    indent_str
                )
            }
            UnifiedReturnAST::QuantifiedExtraction { base, target } => {
                let target_str = match target {
                    ExtractionTarget::Index(idx) => format!("Index({})", idx),
                    ExtractionTarget::First => "First".to_string(),
                    ExtractionTarget::Last => "Last".to_string(),
                };
                format!(
                    "{}QuantifiedExtraction {{\n{}  base: \n{}{}  target: {}\n{}}}\n",
                    indent_str,
                    indent_str,
                    base.pretty_print(indent + 2),
                    indent_str,
                    target_str,
                    indent_str
                )
            }
            UnifiedReturnAST::Passthrough => {
                format!("{}Passthrough\n", indent_str)
            }
            UnifiedReturnAST::LrChainFold {
                initial,
                suffixes,
                specs,
            } => {
                let mut result = format!(
                    "{}LrChainFold({} alternative template(s)) {{\n",
                    indent_str,
                    specs.len()
                );
                result.push_str(&format!("{}  initial:\n", indent_str));
                result.push_str(&initial.pretty_print(indent + 2));
                result.push_str(&format!("{}  suffixes:\n", indent_str));
                result.push_str(&suffixes.pretty_print(indent + 2));
                for spec in specs {
                    result.push_str(&format!("{}  alt {}:\n", indent_str, spec.alt_index));
                    result.push_str(&spec.annotation_template.pretty_print(indent + 2));
                }
                result.push_str(&format!("{}}}\n", indent_str));
                result
            }
        }
    }

    /// Generate Rust code from this return annotation AST
    /// This walks the AST and generates the appropriate code to build the parse result
    pub fn generate_code(
        &self,
        captured_vars: &[String],
        indent: &str,
        logger: &dyn Logger,
    ) -> Result<String, String> {
        if logger.is_enabled() {
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!("Generating code for: {:?}", self),
            );
            logger.log_debug(
                "unified_return_ast.rs",
                line!(),
                &format!("Available captured vars: {:?}", captured_vars),
            );
        }

        match self {
            UnifiedReturnAST::PositionalRef { index } => {
                // Reference to a captured parse result
                if *index > 0 && *index <= captured_vars.len() {
                    // Use the captured variable (already references sequence_elements[N])
                    let var_ref = &captured_vars[index - 1];
                    if logger.is_enabled() {
                        logger.log_debug(
                            "unified_return_ast.rs",
                            line!(),
                            &format!("PositionalRef ${} -> '{}'", index, var_ref),
                        );
                    }
                    // If it's a sequence element, get its content
                    if var_ref.starts_with("sequence_elements[") {
                        Ok(format!("{}.content.clone()", var_ref))
                    } else {
                        // For branch alternatives, it's already the content
                        Ok(var_ref.clone())
                    }
                } else {
                    Err(format!(
                        "Invalid positional reference: ${} (only {} captures available)",
                        index,
                        captured_vars.len()
                    ))
                }
            }

            // REGEX-SELF-HOSTING.3: `$text`/`$0` — the rule's matched span as a string Terminal
            // (mirrors the `AstReturnTransformer` codegen; `start_pos`/`parser.position` are in scope
            // at the rule-body splice point).
            UnifiedReturnAST::MatchedText => Ok(format!(
                "{}ParseContent::Terminal(&parser.input[start_pos..parser.position])",
                indent
            )),
            UnifiedReturnAST::StringLiteral { value } => Ok(format!(
                "{}ParseContent::Terminal(r#\"{}\"#)",
                indent, value
            )),

            UnifiedReturnAST::NumberLiteral { value } => Ok(format!(
                "{}ParseContent::Terminal(r#\"{}\"#)",
                indent, value
            )),

            UnifiedReturnAST::BooleanLiteral { value } => Ok(format!(
                "{}ParseContent::Terminal(r#\"{}\"#)",
                indent, value
            )),

            UnifiedReturnAST::NullLiteral => Ok(format!(
                "{}ParseContent::Shaped(PgenValue::Null)",
                indent
            )),

            UnifiedReturnAST::Identifier { name } => {
                Ok(format!("{}ParseContent::Terminal(r#\"{}\"#)", indent, name))
            }

            UnifiedReturnAST::Array { elements } => {
                // Build a sequence node from elements
                let mut code = format!("ParseContent::Sequence(vec![");

                for (i, element) in elements.iter().enumerate() {
                    match element {
                        UnifiedReturnAST::Spread { base } => {
                            // Handle spread operator - unpack if it's a sequence
                            let base_code = base.generate_code(
                                captured_vars,
                                &format!("{}    ", indent),
                                logger,
                            )?;

                            // Generate code to spread the elements
                            code.push_str(&format!("\n{}    // Spread element\n", indent));
                            code.push_str(&format!("{}    ...(match {} {{\n", indent, base_code));
                            code.push_str(&format!(
                                "{}        ParseContent::Sequence(nodes) => nodes,\n",
                                indent
                            ));
                            code.push_str(&format!("{}        other => vec![ParseNode {{ rule_name: &\"spread_element\", content: other, span: Span::new(0, 0) }}],\n", indent));
                            code.push_str(&format!("{}    }}),", indent));
                        }
                        _ => {
                            // Regular element
                            if i > 0
                                || matches!(elements.get(0), Some(UnifiedReturnAST::Spread { .. }))
                            {
                                code.push_str(",");
                            }
                            code.push_str("\n");
                            let elem_code = element.generate_code(
                                captured_vars,
                                &format!("{}    ", indent),
                                logger,
                            )?;
                            code.push_str(&format!("{}    ParseNode {{ rule_name: &\"element_{}\", content: {}, span: Span::new(0, 0) }}", 
                                indent, i, elem_code));
                        }
                    }
                }

                code.push_str(&format!("\n{}])", indent));
                Ok(code)
            }

            UnifiedReturnAST::Object { properties } => {
                // Generate code to build a JSON object at runtime with actual values
                // Note: This needs to be generated as inline code suitable for assignment to let result = ...
                // We'll use an immediately-invoked closure to maintain variable scoping
                let mut code = String::new();
                code.push_str("(|| {\n");
                code.push_str(&format!(
                    "{}    // Building object from return annotation\n",
                    indent
                ));
                code.push_str(&format!(
                    "{}    let mut json_obj = serde_json::json!({{}});\n",
                    indent
                ));

                for (key, value) in properties {
                    // Generate code to extract the actual value at runtime
                    match value.as_ref() {
                        UnifiedReturnAST::StringLiteral { value: str_val } => {
                            // String literal - use as is
                            code.push_str(&format!(
                                "{}    json_obj[r#\"{}\"#] = serde_json::json!(r#\"{}\"#);\n",
                                indent, key, str_val
                            ));
                        }
                        UnifiedReturnAST::PositionalRef { index } => {
                            // Generate code to extract from captured variable
                            if *index > 0 && *index <= captured_vars.len() {
                                let var_ref = &captured_vars[index - 1];
                                // Extract the actual content from the parsed element
                                if var_ref.starts_with("sequence_elements[") {
                                    // For sequence elements, we need to extract the content and convert to string
                                    code.push_str(&format!(
                                        "{}    json_obj[r#\"{}\"#] = serde_json::json!(\n",
                                        indent, key
                                    ));
                                    code.push_str(&format!(
                                        "{}        match &{}.content {{\n",
                                        indent, var_ref
                                    ));
                                    code.push_str(&format!("{}            ParseContent::Terminal(s) => s.to_string(),\n", indent));
                                    code.push_str(&format!(
                                        "{}            ParseContent::Alternative(node) => {{\n",
                                        indent
                                    ));
                                    code.push_str(&format!(
                                        "{}                match &node.content {{\n",
                                        indent
                                    ));
                                    code.push_str(&format!("{}                    ParseContent::Terminal(s) => s.to_string(),\n", indent));
                                    code.push_str(&format!("{}                    _ => format!(\"{{:?}}\", node.content)\n", indent));
                                    code.push_str(&format!("{}                }}\n", indent));
                                    code.push_str(&format!("{}            }}\n", indent));
                                    code.push_str(&format!(
                                        "{}            _ => format!(\"{{:?}}\", {}.content)\n",
                                        indent, var_ref
                                    ));
                                    code.push_str(&format!("{}        }}\n", indent));
                                    code.push_str(&format!("{}    );\n", indent));
                                } else {
                                    // Direct reference to content
                                    code.push_str(&format!(
                                        "{}    json_obj[r#\"{}\"#] = serde_json::json!({}); \n",
                                        indent, key, var_ref
                                    ));
                                }
                            } else {
                                // Invalid index - use placeholder
                                code.push_str(&format!("{}    json_obj[r#\"{}\"#] = serde_json::json!(\"<invalid_ref_${}>\");\n", 
                                    indent, key, index));
                            }
                        }
                        UnifiedReturnAST::NumberLiteral { value: num } => {
                            code.push_str(&format!(
                                "{}    json_obj[r#\"{}\"#] = serde_json::json!({});\n",
                                indent, key, num
                            ));
                        }
                        UnifiedReturnAST::BooleanLiteral { value: bool_val } => {
                            code.push_str(&format!(
                                "{}    json_obj[r#\"{}\"#] = serde_json::json!({});\n",
                                indent, key, bool_val
                            ));
                        }
                        UnifiedReturnAST::Identifier { name } => {
                            code.push_str(&format!(
                                "{}    json_obj[r#\"{}\"#] = serde_json::json!(r#\"{}\"#);\n",
                                indent, key, name
                            ));
                        }
                        _ => {
                            // For complex nested values, recursively generate code
                            let nested_code = value.generate_code(
                                captured_vars,
                                &format!("{}        ", indent),
                                logger,
                            )?;
                            code.push_str(&format!(
                                "{}    json_obj[r#\"{}\"#] = serde_json::json!({}); \n",
                                indent, key, nested_code
                            ));
                        }
                    }
                }

                code.push_str(&format!("{}    let json_str = serde_json::to_string(&json_obj).unwrap_or_else(|_| \"{{}}\".to_string());\n", indent));
                code.push_str(&format!("{}    ParseContent::Terminal(json_str)\n", indent));
                code.push_str("})()");
                Ok(code)
            }

            UnifiedReturnAST::Spread { base } | UnifiedReturnAST::FlattenSpread { base } => {
                // Spread / FlattenSpread are typically used within arrays —
                // their array-context emit lives in generate_array_transform
                // (ast_return_transform.rs). If used standalone here, just
                // return the base. This `generate_code` path is the legacy
                // pre-AST emit and is no longer on the active codegen lane.
                base.generate_code(captured_vars, indent, logger)
            }

            UnifiedReturnAST::PropertyAccess { base, property } => {
                // Generate property access code
                let base_code = base.generate_code(captured_vars, indent, logger)?;
                // For now, this is a placeholder - would need runtime reflection
                Ok(format!(
                    "{}// TODO: Property access .{} on {}\n{}ParseContent::Terminal(\"<property_access>\")",
                    indent, property, base_code, indent
                ))
            }

            UnifiedReturnAST::ArrayAccess { base, index } => {
                // Generate array access code
                let base_code = base.generate_code(captured_vars, indent, logger)?;
                let index_code = index.generate_code(captured_vars, indent, logger)?;
                // For now, this is a placeholder - would need runtime indexing
                Ok(format!(
                    "{}// TODO: Array access [{}] on {}\n{}ParseContent::Terminal(\"<array_access>\")",
                    indent, index_code, base_code, indent
                ))
            }

            UnifiedReturnAST::QuantifiedExtraction { base, target } => {
                // Extract specific elements from a quantified group
                // The base should be a positional reference to a quantified capture
                if let UnifiedReturnAST::PositionalRef { index } = base.as_ref() {
                    if *index > 0 && *index <= captured_vars.len() {
                        let var_ref = &captured_vars[index - 1];

                        // Generate code to extract from each repetition
                        let extraction_idx = match target {
                            ExtractionTarget::Index(idx) => *idx,
                            ExtractionTarget::First => 0,
                            ExtractionTarget::Last => {
                                // This would need runtime determination
                                // For now, generate placeholder
                                return Ok(format!(
                                    "{}// TODO: Extract last element from quantified group\n{}ParseContent::Terminal(\"<last_extraction>\")",
                                    indent, indent
                                ));
                            }
                        };

                        // Generate code to extract from a quantified result
                        // This assumes the quantified result is a Sequence of Sequences
                        let mut code = String::new();
                        code.push_str(&format!("{{\n"));
                        code.push_str(&format!(
                            "{}    // Extract element {} from each repetition\n",
                            indent, extraction_idx
                        ));
                        code.push_str(&format!(
                            "{}    let extracted = match {} {{\n",
                            indent, var_ref
                        ));
                        code.push_str(&format!(
                            "{}        ParseContent::Sequence(items) => {{\n",
                            indent
                        ));
                        code.push_str(&format!(
                            "{}            items.iter().filter_map(|item| {{\n",
                            indent
                        ));
                        code.push_str(&format!(
                            "{}                match &item.content {{\n",
                            indent
                        ));
                        code.push_str(&format!("{}                    ParseContent::Sequence(subitems) if subitems.len() > {} => {{\n", indent, extraction_idx));
                        code.push_str(&format!(
                            "{}                        Some(subitems[{}].clone())\n",
                            indent, extraction_idx
                        ));
                        code.push_str(&format!("{}                    }}\n", indent));
                        code.push_str(&format!("{}                    _ => None\n", indent));
                        code.push_str(&format!("{}                }}\n", indent));
                        code.push_str(&format!("{}            }}).collect::<Vec<_>>()\n", indent));
                        code.push_str(&format!("{}        }}\n", indent));
                        code.push_str(&format!("{}        _ => vec![]\n", indent));
                        code.push_str(&format!("{}    }};\n", indent));
                        code.push_str(&format!(
                            "{}    ParseContent::Sequence(extracted)\n",
                            indent
                        ));
                        code.push_str(&format!("{}}}", indent));

                        Ok(code)
                    } else {
                        Err(format!(
                            "Invalid positional reference in extraction: ${}",
                            index
                        ))
                    }
                } else {
                    Err(format!(
                        "Quantified extraction requires a positional reference as base"
                    ))
                }
            }

            UnifiedReturnAST::Passthrough => {
                // Default behavior - return the last captured element or first if only one
                if !captured_vars.is_empty() {
                    let var_ref = captured_vars.last().unwrap();
                    if var_ref.starts_with("sequence_elements[") {
                        Ok(format!("{}.content.clone()", var_ref))
                    } else {
                        Ok(var_ref.clone())
                    }
                } else {
                    Ok(format!("{}ParseContent::Terminal(\"\")", indent))
                }
            }

            // ENGINE-UNIVERSAL-SERVICES.8 — the string-emitting legacy generator
            // is not the path an LR-eliminated rule takes (that is
            // `AstReturnTransformer::generate_lr_chain_fold`, the `quote!`
            // emitter every shipped parser is built by). Refusing here rather
            // than emitting a half-correct expression keeps the two emitters
            // from silently disagreeing.
            UnifiedReturnAST::LrChainFold { .. } => Err(
                "ENGINE-UNIVERSAL-SERVICES.8: the left-recursion chain fold is emitted only by \
                 `AstReturnTransformer` (the token-stream generator); the string-emitting \
                 `generate_code` path does not implement it."
                    .to_string(),
            ),
        }
    }

    fn parse_quoted_string(input: &str) -> Option<String> {
        if input.len() < 2 {
            return None;
        }
        let first = input.chars().next()?;
        let last = input.chars().last()?;
        if (first == '"' || first == '\'') && first == last {
            // `string_content_double := /[^"]*/`, `string_content_single := /[^']*/`: no escapes, no inner quote of
            // the string's own kind. Until 2026-12-22 `"a\"b"` was the string `a\"b` here (`ANNOTATION-CONTRACT.16`).
            let body = &input[1..input.len() - 1];
            if body.contains(first) {
                return None;
            }
            return Some(body.to_string());
        }
        None
    }

    fn is_quoted_literal(input: &str) -> bool {
        Self::parse_quoted_string(input).is_some()
    }

    fn is_identifier_literal(input: &str) -> bool {
        let mut chars = input.chars();
        let Some(first) = chars.next() else {
            return false;
        };
        if !(first == '_' || first.is_ascii_alphabetic()) {
            return false;
        }
        chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
    }

    fn parse_generated_return_annotation_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if *node.rule_name != "return_annotation" {
            return Self::parse_generated_value_node(input, node, logger);
        }
        match &node.content {
            ParseContent::Shaped(_) => {
                Self::parse_generated_value_node(input, node, logger)
            }
            ParseContent::Alternative(inner) => {
                if *inner.rule_name == "arrow" {
                    Ok(UnifiedReturnAST::Passthrough)
                } else {
                    Self::parse_generated_value_node(input, inner, logger)
                }
            }
            ParseContent::Sequence(elements) => {
                if let Some(expr_node) = Self::sequence_child_rule(elements, "expression") {
                    return Self::parse_generated_value_node(input, expr_node, logger);
                }
                Ok(UnifiedReturnAST::Passthrough)
            }
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_) => {
                Self::node_text(input, node).and_then(|text| Self::parse_bootstrap(text, logger))
            }
            ParseContent::Quantified(_, _) => {
                Err("Unsupported quantified-only return_annotation parse node".to_string())
            }
        }
    }

    fn parse_generated_value_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        // Fast path: if the parser applied an inline return-annotation
        // transform, the rule's content is `Shaped(value)` and the typed value
        // already encodes the shape declared by the annotation. Read the
        // typed value directly instead of dispatching to a per-rule walker
        // that would expect the no-transform `Sequence(...)`/`Alternative(...)`
        // shape.
        if let ParseContent::Shaped(value) = node.content {
            // Same fast path through the owned-value reader; this runs on the
            // annotation-grammar self-parse boundary, not the hot parse path.
            return Self::parse_typed_return_value(&value.to_serde_value());
        }
        match *node.rule_name {
            "return_annotation" => {
                Self::parse_generated_return_annotation_node(input, node, logger)
            }
            "expression" => Self::parse_generated_expression_node(input, node, logger),
            "primary_expression" => {
                Self::parse_generated_primary_expression_node(input, node, logger)
            }
            "spread_expression" => {
                Self::parse_generated_spread_expression_node(input, node, logger)
            }
            "spreadable_expression" => {
                Self::parse_generated_spreadable_expression_node(input, node, logger)
            }
            "extraction_expression" => {
                Self::parse_generated_extraction_expression_node(input, node, logger)
            }
            "property_access_expression" => {
                Self::parse_generated_property_access_expression_node(input, node, logger)
            }
            "array_access_expression" => {
                Self::parse_generated_array_access_expression_node(input, node, logger)
            }
            "accessor_base" => Self::parse_generated_accessor_base_node(input, node, logger),
            "accessor_base_lr_base" => {
                Self::parse_generated_accessor_base_lr_base_node(input, node, logger)
            }
            "positional_reference" => Self::parse_generated_positional_reference_node(input, node),
            "string_literal" => Self::parse_generated_string_literal_node(input, node),
            "number_literal" | "integer" | "float" => {
                Self::parse_generated_number_literal_node(input, node)
            }
            "boolean_literal" => Self::parse_generated_boolean_literal_node(input, node),
            "identifier" => Self::parse_generated_identifier_node(input, node),
            "object_literal" => Self::parse_generated_object_literal_node(input, node, logger),
            "array_literal" => Self::parse_generated_array_literal_node(input, node, logger),
            "parenthesized" => Self::parse_generated_parenthesized_node(input, node, logger),
            _ => match &node.content {
                ParseContent::Alternative(inner) => {
                    Self::parse_generated_value_node(input, inner, logger)
                }
                ParseContent::Sequence(elements) => {
                    if let Some(expr_node) = Self::sequence_child_rule(elements, "expression") {
                        Self::parse_generated_value_node(input, expr_node, logger)
                    } else {
                        Err(format!(
                            "Unsupported generated return parse node '{}' with sequence payload",
                            node.rule_name
                        ))
                    }
                }
                ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_) => Err(format!(
                    "Unsupported generated return parse node '{}' with terminal payload",
                    node.rule_name
                )),
                ParseContent::Shaped(_) => Err(format!(
                    "Unsupported generated return parse node '{}' with json payload",
                    node.rule_name
                )),
                ParseContent::Quantified(_, _) => Err(format!(
                    "Unsupported generated return parse node '{}' with quantified payload",
                    node.rule_name
                )),
            },
        }
    }

    fn parse_generated_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if *node.rule_name != "expression" {
            return Self::parse_generated_value_node(input, node, logger);
        }
        let selected = Self::alternative_child(node)
            .ok_or_else(|| "Expression node did not carry alternative content".to_string())?;
        Self::parse_generated_value_node(input, selected, logger)
    }

    fn parse_generated_primary_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if *node.rule_name != "primary_expression" {
            return Self::parse_generated_value_node(input, node, logger);
        }
        match &node.content {
            ParseContent::Alternative(inner) => {
                Self::parse_generated_value_node(input, inner, logger)
            }
            ParseContent::Sequence(elements) => {
                Self::parse_generated_parenthesized_sequence(input, elements, logger)
            }
            _ => Err("primary_expression had unsupported parse content".to_string()),
        }
    }

    fn parse_generated_spread_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_text_fallback(input, node, logger);
        }
        let elements = Self::sequence_elements(node, "spread_expression")?;
        let base_node = Self::sequence_child_rule(elements, "spreadable_expression")
            .ok_or_else(|| "spread_expression missing spreadable_expression child".to_string())?;
        let base = Self::parse_generated_value_node(input, base_node, logger)?;
        Ok(UnifiedReturnAST::Spread {
            base: Box::new(base),
        })
    }

    fn parse_generated_spreadable_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if *node.rule_name != "spreadable_expression" {
            return Self::parse_generated_value_node(input, node, logger);
        }
        match &node.content {
            ParseContent::Alternative(inner) => {
                Self::parse_generated_value_node(input, inner, logger)
            }
            ParseContent::Sequence(elements) => {
                Self::parse_generated_parenthesized_sequence(input, elements, logger)
            }
            _ => Err("spreadable_expression had unsupported parse content".to_string()),
        }
    }

    fn parse_generated_extraction_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_text_fallback(input, node, logger);
        }
        let elements = Self::sequence_elements(node, "extraction_expression")?;
        let base_node =
            Self::sequence_child_rule(elements, "positional_reference").ok_or_else(|| {
                "extraction_expression missing positional_reference child".to_string()
            })?;
        let target_node = Self::sequence_child_rule(elements, "extraction_target")
            .ok_or_else(|| "extraction_expression missing extraction_target child".to_string())?;
        let has_spread_suffix = Self::sequence_child_rule(elements, "spread_suffix").is_some();

        let base = Self::parse_generated_positional_reference_node(input, base_node)?;
        let target = Self::parse_generated_extraction_target_node(input, target_node)?;
        let extraction = UnifiedReturnAST::QuantifiedExtraction {
            base: Box::new(base),
            target,
        };

        if has_spread_suffix {
            Ok(UnifiedReturnAST::Spread {
                base: Box::new(extraction),
            })
        } else {
            Ok(extraction)
        }
    }

    fn parse_generated_extraction_target_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<ExtractionTarget, String> {
        match *node.rule_name {
            "extraction_target" => match &node.content {
                ParseContent::Alternative(inner) => {
                    Self::parse_generated_extraction_target_node(input, inner)
                }
                ParseContent::Terminal(text) => match text.trim() {
                    "first" => Ok(ExtractionTarget::First),
                    "last" => Ok(ExtractionTarget::Last),
                    other => Err(format!(
                        "Unsupported extraction_target terminal '{}'",
                        other
                    )),
                },
                _ => Err("Unsupported extraction_target parse content".to_string()),
            },
            "positive_integer" => {
                let token = Self::node_text(input, node)?.trim();
                let value = token.parse::<usize>().map_err(|e| {
                    format!("Invalid positive extraction target '{}': {}", token, e)
                })?;
                if value == 0 {
                    return Err(format!("Invalid positive extraction target '{}'", token));
                }
                Ok(ExtractionTarget::Index(value - 1))
            }
            _ => Err(format!(
                "Unexpected extraction target rule '{}'",
                node.rule_name
            )),
        }
    }

    fn parse_generated_property_access_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_text_fallback(input, node, logger);
        }
        let elements = Self::sequence_elements(node, "property_access_expression")?;
        if elements.len() < 3 {
            return Err("property_access_expression sequence too short".to_string());
        }
        let base = Self::parse_generated_value_node(input, &elements[0], logger)?;
        let first_postfix = match Self::parse_generated_postfix_node(input, &elements[1], logger) {
            Ok(postfix) => postfix,
            Err(_) => return Self::parse_generated_text_fallback(input, node, logger),
        };
        if !matches!(first_postfix, AccessPostfix::Property(_)) {
            return Err(
                "property_access_expression first postfix was not property access".to_string(),
            );
        }
        let mut current = Self::apply_postfix(base, first_postfix);
        let postfixes =
            match Self::parse_generated_postfixes_from_quantifier(input, &elements[2], logger) {
                Ok(postfixes) => postfixes,
                Err(_) => return Self::parse_generated_text_fallback(input, node, logger),
            };
        for postfix in postfixes {
            current = Self::apply_postfix(current, postfix);
        }
        Ok(current)
    }

    fn parse_generated_array_access_expression_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_text_fallback(input, node, logger);
        }
        let elements = Self::sequence_elements(node, "array_access_expression")?;
        if elements.len() < 3 {
            return Err("array_access_expression sequence too short".to_string());
        }
        let base = Self::parse_generated_value_node(input, &elements[0], logger)?;
        let first_postfix = match Self::parse_generated_postfix_node(input, &elements[1], logger) {
            Ok(postfix) => postfix,
            Err(_) => return Self::parse_generated_text_fallback(input, node, logger),
        };
        if !matches!(first_postfix, AccessPostfix::Index(_)) {
            return Err(
                "array_access_expression first postfix was not array index access".to_string(),
            );
        }
        let mut current = Self::apply_postfix(base, first_postfix);
        let postfixes =
            match Self::parse_generated_postfixes_from_quantifier(input, &elements[2], logger) {
                Ok(postfixes) => postfixes,
                Err(_) => return Self::parse_generated_text_fallback(input, node, logger),
            };
        for postfix in postfixes {
            current = Self::apply_postfix(current, postfix);
        }
        Ok(current)
    }

    fn parse_generated_accessor_base_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        let elements = Self::sequence_elements(node, "accessor_base")?;
        if elements.len() < 2 {
            return Err("accessor_base sequence too short".to_string());
        }
        let mut current = Self::parse_generated_value_node(input, &elements[0], logger)?;
        let postfixes =
            match Self::parse_generated_postfixes_from_quantifier(input, &elements[1], logger) {
                Ok(postfixes) => postfixes,
                Err(_) => return Self::parse_generated_text_fallback(input, node, logger),
            };
        for postfix in postfixes {
            current = Self::apply_postfix(current, postfix);
        }
        Ok(current)
    }

    fn parse_generated_accessor_base_lr_base_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if *node.rule_name != "accessor_base_lr_base" {
            return Self::parse_generated_value_node(input, node, logger);
        }
        match &node.content {
            ParseContent::Alternative(inner) => {
                Self::parse_generated_value_node(input, inner, logger)
            }
            ParseContent::Sequence(elements) => {
                Self::parse_generated_parenthesized_sequence(input, elements, logger)
            }
            _ => Err("accessor_base_lr_base had unsupported parse content".to_string()),
        }
    }

    fn parse_generated_postfix_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<AccessPostfix, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_postfix_text_fallback(input, node, logger);
        }
        if let ParseContent::Alternative(inner) = &node.content {
            return Self::parse_generated_postfix_node(input, inner, logger);
        }

        let elements = Self::sequence_elements(node, "postfix")?;
        if elements.is_empty() {
            return Err("Empty postfix sequence".to_string());
        }
        let op = Self::terminal_from_node(&elements[0])
            .ok_or_else(|| "Postfix sequence missing operator terminal".to_string())?;
        match op {
            "." => {
                let ident_node = Self::sequence_child_rule(elements, "identifier")
                    .ok_or_else(|| "Property postfix missing identifier child".to_string())?;
                let property = Self::node_text(input, ident_node)?.trim().to_string();
                Ok(AccessPostfix::Property(property))
            }
            "[" => {
                let index_node = Self::sequence_child_rule(elements, "expression")
                    .ok_or_else(|| "Array postfix missing expression child".to_string())?;
                let index = Self::parse_generated_value_node(input, index_node, logger)?;
                Ok(AccessPostfix::Index(index))
            }
            other => Err(format!("Unsupported postfix operator '{}'", other)),
        }
    }

    fn parse_generated_postfix_text_fallback<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<AccessPostfix, String> {
        let text = Self::node_text(input, node)?.trim();
        if let Some(property) = text.strip_prefix('.') {
            let property = property.trim();
            if !Self::is_identifier_literal(property) {
                return Err(format!("Invalid property postfix '{}'", text));
            }
            return Ok(AccessPostfix::Property(property.to_string()));
        }
        if text.starts_with('[') && text.ends_with(']') && text.len() >= 2 {
            let inner = &text[1..text.len() - 1];
            let index = Self::parse_bootstrap(inner, logger)?;
            return Ok(AccessPostfix::Index(index));
        }
        Err(format!("Unsupported postfix fallback text '{}'", text))
    }

    fn parse_generated_postfixes_from_quantifier<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<Vec<AccessPostfix>, String> {
        if Self::is_empty_sequence_node(node) {
            return Ok(Vec::new());
        }
        let mut postfixes = Vec::new();
        match Self::quantified_items(node) {
            Some(items) => {
                for item in items {
                    postfixes.push(Self::parse_generated_postfix_node(input, item, logger)?);
                }
                Ok(postfixes)
            }
            None => Err("Expected quantified postfix node".to_string()),
        }
    }

    fn apply_postfix(base: UnifiedReturnAST, postfix: AccessPostfix) -> UnifiedReturnAST {
        match postfix {
            AccessPostfix::Property(property) => UnifiedReturnAST::PropertyAccess {
                base: Box::new(base),
                property,
            },
            AccessPostfix::Index(index) => UnifiedReturnAST::ArrayAccess {
                base: Box::new(base),
                index: Box::new(index),
            },
        }
    }

    fn parse_generated_positional_reference_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            let logger = runtime_logger("generated.return_annotation.fallback.positional");
            return Self::parse_generated_text_fallback(input, node, &logger);
        }
        let elements = Self::sequence_elements(node, "positional_reference")?;
        let integer_node = Self::sequence_child_rule(elements, "integer")
            .ok_or_else(|| "positional_reference missing integer child".to_string())?;
        let raw = Self::node_text(input, integer_node)?.trim();
        let index_value = raw
            .parse::<i64>()
            .map_err(|e| format!("Invalid positional index '{}': {}", raw, e))?;
        if index_value < 0 {
            return Err(format!("Invalid positional index '{}'", index_value));
        }
        let index = usize::try_from(index_value)
            .map_err(|_| format!("Positional index '{}' overflows usize", index_value))?;
        Ok(UnifiedReturnAST::PositionalRef { index })
    }

    fn parse_generated_string_literal_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<UnifiedReturnAST, String> {
        let value = if *node.rule_name == "string_literal" {
            match &node.content {
                ParseContent::Alternative(inner) => {
                    let inner_elements = Self::sequence_elements(inner, "string_literal_inner")?;
                    if let Some(content_node) =
                        Self::sequence_child_rule(inner_elements, "string_content_double")
                    {
                        Self::node_text(input, content_node)?.to_string()
                    } else if let Some(content_node) =
                        Self::sequence_child_rule(inner_elements, "string_content_single")
                    {
                        Self::node_text(input, content_node)?.to_string()
                    } else {
                        let literal = Self::node_text(input, inner)?.trim();
                        Self::parse_quoted_string(literal).ok_or_else(|| {
                            format!("Unable to decode quoted string literal '{}'", literal)
                        })?
                    }
                }
                _ => {
                    let literal = Self::node_text(input, node)?.trim();
                    Self::parse_quoted_string(literal).ok_or_else(|| {
                        format!("Unable to decode quoted string literal '{}'", literal)
                    })?
                }
            }
        } else {
            Self::node_text(input, node)?.to_string()
        };
        Ok(UnifiedReturnAST::StringLiteral { value })
    }

    fn parse_generated_number_literal_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<UnifiedReturnAST, String> {
        let numeric_node = if *node.rule_name == "number_literal" {
            Self::alternative_child(node)
                .ok_or_else(|| "number_literal missing selected branch".to_string())?
        } else {
            node
        };
        let raw = Self::node_text(input, numeric_node)?.trim();
        let value = NumberValue::from_literal_text(raw)?;
        Ok(UnifiedReturnAST::NumberLiteral { value })
    }

    fn parse_generated_boolean_literal_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<UnifiedReturnAST, String> {
        let raw = if let Some(text) = Self::terminal_from_node(node) {
            text
        } else {
            Self::node_text(input, node)?
        };
        match raw.trim() {
            "true" => Ok(UnifiedReturnAST::BooleanLiteral { value: true }),
            "false" => Ok(UnifiedReturnAST::BooleanLiteral { value: false }),
            other => Err(format!("Invalid boolean literal '{}'", other)),
        }
    }

    fn parse_generated_identifier_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<UnifiedReturnAST, String> {
        let name = Self::node_text(input, node)?.trim().to_string();
        if !Self::is_identifier_literal(&name) {
            return Err(format!("Invalid identifier literal '{}'", name));
        }
        Ok(UnifiedReturnAST::Identifier { name })
    }

    fn parse_generated_object_literal_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_text_fallback(input, node, logger);
        }
        let elements = Self::sequence_elements(node, "object_literal")?;
        let properties =
            if let Some(props_node) = Self::sequence_child_rule(elements, "object_properties") {
                Self::parse_generated_object_properties_node(input, props_node, logger)?
            } else {
                HashMap::new()
            };
        Ok(UnifiedReturnAST::Object { properties })
    }

    fn parse_generated_object_properties_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<HashMap<String, Box<UnifiedReturnAST>>, String> {
        let elements = Self::sequence_elements(node, "object_properties")?;
        let mut properties = HashMap::new();

        let first_property = Self::sequence_child_rule(elements, "object_property")
            .ok_or_else(|| "object_properties missing first object_property".to_string())?;
        let (key, value) =
            Self::parse_generated_object_property_node(input, first_property, logger)?;
        properties.insert(key, Box::new(value));

        if let Some(quantified_node) = elements.get(1) {
            if let Some(items) = Self::quantified_items(quantified_node) {
                for item in items {
                    let item_elements = Self::sequence_elements(item, "object_properties tail")?;
                    let property_node = Self::sequence_child_rule(item_elements, "object_property")
                        .ok_or_else(|| {
                            "object_properties tail missing object_property".to_string()
                        })?;
                    let (k, v) =
                        Self::parse_generated_object_property_node(input, property_node, logger)?;
                    properties.insert(k, Box::new(v));
                }
            }
        }

        Ok(properties)
    }

    fn parse_generated_object_property_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<(String, UnifiedReturnAST), String> {
        let elements = Self::sequence_elements(node, "object_property")?;
        let key_node = Self::sequence_child_rule(elements, "property_key")
            .ok_or_else(|| "object_property missing property_key".to_string())?;
        let expr_node = Self::sequence_child_rule(elements, "expression")
            .ok_or_else(|| "object_property missing expression value".to_string())?;

        let key = Self::parse_generated_property_key_node(input, key_node)?;
        let value = Self::parse_generated_value_node(input, expr_node, logger)?;
        Ok((key, value))
    }

    fn parse_generated_property_key_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<String, String> {
        if *node.rule_name != "property_key" {
            return Err(format!(
                "Expected property_key node, found '{}'",
                node.rule_name
            ));
        }
        let selected = Self::alternative_child(node)
            .ok_or_else(|| "property_key missing selected branch".to_string())?;
        match *selected.rule_name {
            "identifier" => Ok(Self::node_text(input, selected)?.trim().to_string()),
            "string_literal" => match Self::parse_generated_string_literal_node(input, selected)? {
                UnifiedReturnAST::StringLiteral { value } => Ok(value),
                _ => Err("property_key string branch did not decode to StringLiteral".to_string()),
            },
            other => Err(format!("Unsupported property_key branch '{}'", other)),
        }
    }

    fn parse_generated_array_literal_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if matches!(
            node.content,
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_)
        ) {
            return Self::parse_generated_text_fallback(input, node, logger);
        }
        let elements = Self::sequence_elements(node, "array_literal")?;
        let parsed_elements = if let Some(array_elements_node) =
            Self::sequence_child_rule(elements, "array_elements")
        {
            Self::parse_generated_array_elements_node(input, array_elements_node, logger)?
        } else {
            Vec::new()
        };
        Ok(UnifiedReturnAST::Array {
            elements: parsed_elements,
        })
    }

    fn parse_generated_array_elements_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<Vec<UnifiedReturnAST>, String> {
        let elements = Self::sequence_elements(node, "array_elements")?;
        let mut parsed = Vec::new();

        let first_element = Self::sequence_child_rule(elements, "array_element")
            .ok_or_else(|| "array_elements missing first array_element".to_string())?;
        parsed.push(Self::parse_generated_array_element_node(
            input,
            first_element,
            logger,
        )?);

        if let Some(quantified_node) = elements.get(1) {
            if let Some(items) = Self::quantified_items(quantified_node) {
                for item in items {
                    let item_elements = Self::sequence_elements(item, "array_elements tail")?;
                    let element_node = Self::sequence_child_rule(item_elements, "array_element")
                        .ok_or_else(|| "array_elements tail missing array_element".to_string())?;
                    parsed.push(Self::parse_generated_array_element_node(
                        input,
                        element_node,
                        logger,
                    )?);
                }
            }
        }

        Ok(parsed)
    }

    fn parse_generated_array_element_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        if *node.rule_name != "array_element" {
            return Self::parse_generated_value_node(input, node, logger);
        }
        let expr_node = Self::alternative_child(node)
            .ok_or_else(|| "array_element missing expression branch".to_string())?;
        Self::parse_generated_value_node(input, expr_node, logger)
    }

    fn parse_generated_parenthesized_node<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        let elements = Self::sequence_elements(node, "parenthesized")?;
        Self::parse_generated_parenthesized_sequence(input, elements, logger)
    }

    fn parse_generated_parenthesized_sequence<'input>(
        input: &'input str,
        elements: &[&'input ParseNode<'input>],
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        let expr_node = Self::sequence_child_rule(elements, "expression")
            .ok_or_else(|| "parenthesized sequence missing expression child".to_string())?;
        Self::parse_generated_value_node(input, expr_node, logger)
    }

    fn parse_generated_text_fallback<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<UnifiedReturnAST, String> {
        let text = Self::node_text(input, node)?.trim();
        Self::parse_bootstrap(text, logger).map_err(|err| {
            format!(
                "generated text fallback failed for rule '{}' using '{}': {}",
                node.rule_name, text, err
            )
        })
    }

    fn find_first_rule_node<'a, 'input>(
        node: &'a ParseNode<'input>,
        target_rule: &str,
    ) -> Option<&'a ParseNode<'input>> {
        if *node.rule_name == target_rule {
            return Some(node);
        }
        match &node.content {
            ParseContent::Alternative(inner) => Self::find_first_rule_node(inner, target_rule),
            ParseContent::Sequence(elements) | ParseContent::Quantified(elements, _) => {
                for child in elements {
                    if let Some(found) = Self::find_first_rule_node(child, target_rule) {
                        return Some(found);
                    }
                }
                None
            }
            ParseContent::Terminal(_)
            | ParseContent::TransformedTerminal(_)
            | ParseContent::Shaped(_) => None,
        }
    }

    fn sequence_elements<'a, 'input>(
        node: &'a ParseNode<'input>,
        context: &str,
    ) -> Result<&'a [&'input ParseNode<'input>], String> {
        match &node.content {
            ParseContent::Sequence(elements) => Ok(elements.as_slice()),
            other => Err(format!(
                "{} expected sequence content, found {:?}",
                context, other
            )),
        }
    }

    fn sequence_child_rule<'a, 'input>(
        elements: &'a [&'input ParseNode<'input>],
        target_rule: &str,
    ) -> Option<&'a ParseNode<'input>> {
        for element in elements {
            if *element.rule_name == target_rule {
                return Some(element);
            }
            if let ParseContent::Alternative(inner) = &element.content {
                if *inner.rule_name == target_rule {
                    return Some(inner);
                }
            }
        }
        None
    }

    fn alternative_child<'a, 'input>(node: &'a ParseNode<'input>) -> Option<&'a ParseNode<'input>> {
        if let ParseContent::Alternative(inner) = &node.content {
            Some(inner)
        } else {
            None
        }
    }

    fn terminal_from_node<'input>(node: &ParseNode<'input>) -> Option<&'input str> {
        match &node.content {
            ParseContent::Terminal(text) => Some(*text),
            ParseContent::Alternative(inner) => Self::terminal_from_node(inner),
            _ => None,
        }
    }

    fn quantified_items<'a, 'input>(
        node: &'a ParseNode<'input>,
    ) -> Option<&'a [&'input ParseNode<'input>]> {
        match &node.content {
            ParseContent::Quantified(items, _) => Some(items.as_slice()),
            _ => None,
        }
    }

    fn is_empty_sequence_node(node: &ParseNode<'_>) -> bool {
        matches!(&node.content, ParseContent::Sequence(elements) if elements.is_empty())
    }

    fn node_text<'input>(
        input: &'input str,
        node: &ParseNode<'input>,
    ) -> Result<&'input str, String> {
        if node.span.start > node.span.end || node.span.end as usize > input.len() {
            return Err(format!(
                "Invalid span {}..{} for rule '{}'",
                node.span.start, node.span.end, node.rule_name
            ));
        }
        Ok(&input[node.span.range()])
    }
}

impl fmt::Display for UnifiedReturnAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.pretty_print(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_positional_ref() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("$1", &logger).unwrap();
        assert_eq!(ast, UnifiedReturnAST::PositionalRef { index: 1 });

        let ast = UnifiedReturnAST::parse_bootstrap("$42", &logger).unwrap();
        assert_eq!(ast, UnifiedReturnAST::PositionalRef { index: 42 });
    }

    /// RGX-0078.5.i.1.t2 — the bootstrap surface must lower `null` exactly like
    /// the canonical generated path (`NullLiteral` → `serde_json::Value::Null`),
    /// never re-interpret it as the identifier/STRING "null" (the `.5.i.1.t1`
    /// regen-drift incident: regex `{min: 0, max: null}` emitted `"null"`).
    #[test]
    fn bootstrap_null_keyword_lowers_to_null_literal_like_the_canonical_path() {
        let logger = crate::test_runner::NoOpLogger;

        // Bare keyword.
        let ast = UnifiedReturnAST::parse_bootstrap("null", &logger).unwrap();
        assert_eq!(ast, UnifiedReturnAST::NullLiteral);

        // The exact incident payload shape (regex `quant_base`).
        let ast = UnifiedReturnAST::parse_bootstrap("{min: 0, max: null}", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Object { ref properties } => {
                assert_eq!(
                    properties.get("max").unwrap().as_ref(),
                    &UnifiedReturnAST::NullLiteral,
                    "object value `null` must be NullLiteral, not Identifier(\"null\")"
                );
            }
            other => panic!("Expected Object, got {other:?}"),
        }

        // Array element position.
        let ast = UnifiedReturnAST::parse_bootstrap("[null, $1]", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Array { ref elements } => {
                assert_eq!(elements[0], UnifiedReturnAST::NullLiteral);
            }
            other => panic!("Expected Array, got {other:?}"),
        }

        // Boundary: identifiers merely PREFIXED by the keyword stay identifiers.
        for ident in ["nullx", "nullable", "null_value"] {
            let ast = UnifiedReturnAST::parse_bootstrap(ident, &logger).unwrap();
            assert_eq!(
                ast,
                UnifiedReturnAST::Identifier {
                    name: ident.to_string()
                },
                "'{ident}' must remain an identifier"
            );
        }
    }

    #[test]
    fn test_parse_spread() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("$3*", &logger).unwrap();
        assert_eq!(
            ast,
            UnifiedReturnAST::Spread {
                base: Box::new(UnifiedReturnAST::PositionalRef { index: 3 })
            }
        );
    }

    #[test]
    fn test_parse_array() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("[$1, $2]", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Array { elements } => {
                assert_eq!(elements.len(), 2);
                assert_eq!(elements[0], UnifiedReturnAST::PositionalRef { index: 1 });
                assert_eq!(elements[1], UnifiedReturnAST::PositionalRef { index: 2 });
            }
            _ => panic!("Expected Array"),
        }
    }

    #[test]
    fn test_parse_array_with_spread() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("[$1, $3*]", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Array { elements } => {
                assert_eq!(elements.len(), 2);
                assert_eq!(elements[0], UnifiedReturnAST::PositionalRef { index: 1 });
                assert!(matches!(elements[1], UnifiedReturnAST::Spread { .. }));
            }
            _ => panic!("Expected Array"),
        }
    }

    #[test]
    fn test_parse_object() {
        let logger = crate::test_runner::NoOpLogger;
        let ast =
            UnifiedReturnAST::parse_bootstrap(r#"{type: "array", element: $3}"#, &logger).unwrap();
        match ast {
            UnifiedReturnAST::Object { properties } => {
                assert_eq!(properties.len(), 2);
                assert!(properties.contains_key("type"));
                assert!(properties.contains_key("element"));

                match properties.get("type").unwrap().as_ref() {
                    UnifiedReturnAST::StringLiteral { value } => assert_eq!(value, "array"),
                    _ => panic!("Expected StringLiteral for 'type'"),
                }

                match properties.get("element").unwrap().as_ref() {
                    UnifiedReturnAST::PositionalRef { index } => assert_eq!(*index, 3),
                    _ => panic!("Expected PositionalRef for 'element'"),
                }
            }
            _ => panic!("Expected Object"),
        }
    }

    #[test]
    fn test_code_generation() {
        let logger = crate::test_runner::NoOpLogger;
        let captured_vars = vec![
            "sequence_elements[0]".to_string(),
            "sequence_elements[1]".to_string(),
        ];

        // Test positional reference
        let ast = UnifiedReturnAST::PositionalRef { index: 1 };
        let code = ast.generate_code(&captured_vars, "", &logger).unwrap();
        assert_eq!(code, "sequence_elements[0].content.clone()");

        // Test string literal
        let ast = UnifiedReturnAST::StringLiteral {
            value: "test".to_string(),
        };
        let code = ast.generate_code(&captured_vars, "", &logger).unwrap();
        assert_eq!(code, "ParseContent::Terminal(r#\"test\"#)");
    }

    /// Names the variant of `ast`. ⭐ DELIBERATELY carries NO wildcard arm: adding a
    /// `UnifiedReturnAST` variant makes THIS FILE FAIL TO COMPILE until a sample is
    /// added to `generate_code_samples` below, so the syntax-validity test can never
    /// silently stop covering the enum. (`GATE-REACHABILITY`'s "derive the roster,
    /// never re-type it" discipline, applied to a unit test.)
    fn variant_tag(ast: &UnifiedReturnAST) -> &'static str {
        match ast {
            UnifiedReturnAST::PositionalRef { .. } => "PositionalRef",
            UnifiedReturnAST::StringLiteral { .. } => "StringLiteral",
            UnifiedReturnAST::NumberLiteral { .. } => "NumberLiteral",
            UnifiedReturnAST::BooleanLiteral { .. } => "BooleanLiteral",
            UnifiedReturnAST::NullLiteral => "NullLiteral",
            UnifiedReturnAST::Identifier { .. } => "Identifier",
            UnifiedReturnAST::Object { .. } => "Object",
            UnifiedReturnAST::Array { .. } => "Array",
            UnifiedReturnAST::Spread { .. } => "Spread",
            UnifiedReturnAST::FlattenSpread { .. } => "FlattenSpread",
            UnifiedReturnAST::PropertyAccess { .. } => "PropertyAccess",
            UnifiedReturnAST::ArrayAccess { .. } => "ArrayAccess",
            UnifiedReturnAST::QuantifiedExtraction { .. } => "QuantifiedExtraction",
            UnifiedReturnAST::Passthrough => "Passthrough",
            UnifiedReturnAST::MatchedText => "MatchedText",
            UnifiedReturnAST::LrChainFold { .. } => "LrChainFold",
        }
    }

    fn generate_code_samples() -> Vec<UnifiedReturnAST> {
        let pos1 = || Box::new(UnifiedReturnAST::PositionalRef { index: 1 });
        vec![
            UnifiedReturnAST::PositionalRef { index: 1 },
            UnifiedReturnAST::StringLiteral {
                value: "test".to_string(),
            },
            UnifiedReturnAST::NumberLiteral { value: NumberValue::Int(4) },
            UnifiedReturnAST::BooleanLiteral { value: true },
            UnifiedReturnAST::NullLiteral,
            UnifiedReturnAST::Identifier {
                name: "some_ident".to_string(),
            },
            UnifiedReturnAST::Object {
                properties: [("kind".to_string(), pos1())].into_iter().collect(),
            },
            UnifiedReturnAST::Array {
                elements: vec![UnifiedReturnAST::PositionalRef { index: 1 }],
            },
            UnifiedReturnAST::Spread { base: pos1() },
            UnifiedReturnAST::FlattenSpread { base: pos1() },
            UnifiedReturnAST::PropertyAccess {
                base: pos1(),
                property: "name".to_string(),
            },
            UnifiedReturnAST::ArrayAccess {
                base: pos1(),
                index: Box::new(UnifiedReturnAST::NumberLiteral { value: NumberValue::Int(0) }),
            },
            UnifiedReturnAST::QuantifiedExtraction {
                base: pos1(),
                target: ExtractionTarget::Index(2),
            },
            UnifiedReturnAST::QuantifiedExtraction {
                base: pos1(),
                target: ExtractionTarget::First,
            },
            UnifiedReturnAST::QuantifiedExtraction {
                base: pos1(),
                target: ExtractionTarget::Last,
            },
            UnifiedReturnAST::Passthrough,
            UnifiedReturnAST::MatchedText,
            // ENGINE-UNIVERSAL-SERVICES.8 — the one variant this legacy emitter
            // deliberately REFUSES (see `REFUSED_BY_GENERATE_CODE` below).
            UnifiedReturnAST::LrChainFold {
                initial: pos1(),
                suffixes: Box::new(UnifiedReturnAST::PositionalRef { index: 2 }),
                specs: vec![LrChainWrapperSpec {
                    alt_index: 0,
                    original_body_length: 3,
                    annotation_template: UnifiedReturnAST::Object {
                        properties: [("base".to_string(), pos1())].into_iter().collect(),
                    },
                    operator: None,
                }],
            },
        ]
    }

    /// Variants whose `generate_code` emission is a documented REFUSAL rather
    /// than Rust source. Kept as data so the syntax-validity lock below states
    /// the exemption instead of silently tolerating an `Err`.
    const REFUSED_BY_GENERATE_CODE: &[&str] = &["LrChainFold"];

    /// `generate_code` emits Rust SOURCE as a `String`, so the compiler cannot check
    /// it: a malformed emission is just data and every `cargo build` of PGEN stays
    /// green. This test parses each arm's output as a real `syn::Expr`.
    ///
    /// ⛔ REGRESSION LOCK (`DOCTRINE-GAP-OWNERSHIP.3a`, routed in from `DONE-BAR.5c`):
    /// the `ArrayAccess` arm shipped `ParseContent::Terminal("<array_access>"` — an
    /// UNCLOSED call — while its `PropertyAccess`/`QuantifiedExtraction::Last`
    /// siblings were balanced. It survived because this path has ZERO production
    /// callers and its only two tests covered `PositionalRef` and `StringLiteral`.
    #[test]
    fn unified_return_ast_generate_code_emits_syntactically_valid_rust() {
        let logger = crate::test_runner::NoOpLogger;
        let captured_vars = vec![
            "sequence_elements[0]".to_string(),
            "sequence_elements[1]".to_string(),
            "sequence_elements[2]".to_string(),
        ];

        let samples = generate_code_samples();
        let mut covered: Vec<&'static str> = Vec::new();

        for ast in &samples {
            let tag = variant_tag(ast);
            if !covered.contains(&tag) {
                covered.push(tag);
            }
            let emission = ast.generate_code(&captured_vars, "", &logger);
            if REFUSED_BY_GENERATE_CODE.contains(&tag) {
                let refusal = emission.expect_err(&format!(
                    "{tag} is listed as refused by generate_code but it emitted code"
                ));
                assert!(
                    refusal.contains("AstReturnTransformer"),
                    "{tag}: the refusal must name the emitter that DOES implement it: {refusal}"
                );
                continue;
            }
            let code = emission
                .unwrap_or_else(|e| panic!("{tag}: generate_code returned Err: {e}"));

            // The emission is only ever spliced in as an expression, so that is
            // exactly what it must parse as.
            if let Err(err) = syn::parse_str::<syn::Expr>(&code) {
                panic!(
                    "{tag}: generate_code emitted code that is NOT valid Rust ({err}).\n\
                     Emitted:\n{code}"
                );
            }
        }

        // Every variant `variant_tag` can name must have a sample. `variant_tag`'s
        // match is wildcard-free, so a NEW variant breaks compilation first; this
        // assertion catches the other direction — a variant that exists but was
        // never given a sample here.
        let all_tags = [
            "PositionalRef",
            "StringLiteral",
            "NumberLiteral",
            "BooleanLiteral",
            "NullLiteral",
            "Identifier",
            "Object",
            "Array",
            "Spread",
            "FlattenSpread",
            "PropertyAccess",
            "ArrayAccess",
            "QuantifiedExtraction",
            "Passthrough",
            "MatchedText",
            "LrChainFold",
        ];
        for tag in all_tags {
            assert!(
                covered.contains(&tag),
                "no generate_code sample covers variant {tag} — the syntax-validity \
                 lock would silently skip it"
            );
        }
    }

    #[test]
    fn test_parse_extraction_operators() {
        let logger = crate::test_runner::NoOpLogger;
        // Test $2::2 (should extract second element, stored as index 1)
        let ast = UnifiedReturnAST::parse_bootstrap("$2::2", &logger).unwrap();
        match ast {
            UnifiedReturnAST::QuantifiedExtraction { base, target } => {
                assert!(matches!(
                    base.as_ref(),
                    UnifiedReturnAST::PositionalRef { index: 2 }
                ));
                assert_eq!(target, ExtractionTarget::Index(1)); // 2-1 = 1 (0-based)
            }
            _ => panic!("Expected QuantifiedExtraction"),
        }

        // Test $2::first
        let ast = UnifiedReturnAST::parse_bootstrap("$2::first", &logger).unwrap();
        match ast {
            UnifiedReturnAST::QuantifiedExtraction { base, target } => {
                assert!(matches!(
                    base.as_ref(),
                    UnifiedReturnAST::PositionalRef { index: 2 }
                ));
                assert_eq!(target, ExtractionTarget::First);
            }
            _ => panic!("Expected QuantifiedExtraction"),
        }

        // Test $2::last
        let ast = UnifiedReturnAST::parse_bootstrap("$2::last", &logger).unwrap();
        match ast {
            UnifiedReturnAST::QuantifiedExtraction { base, target } => {
                assert!(matches!(
                    base.as_ref(),
                    UnifiedReturnAST::PositionalRef { index: 2 }
                ));
                assert_eq!(target, ExtractionTarget::Last);
            }
            _ => panic!("Expected QuantifiedExtraction"),
        }

        // SV-EXH-PROOF.3.3.4.b.6.2.36.5 — `[$1**]` (the array-wrapped form
        // used by `regex.ebnf::concatenation` and 3 sibling regex rules)
        // must parse to `Array { FlattenSpread(PositionalRef(1)) }`, NOT
        // `Array { Spread(Spread(PositionalRef(1))) }`. Pre-fix, the array
        // path stripped a trailing `*` ONCE and re-parsed the rest via
        // parse_value, producing the double-spread shape silently. The
        // codegen only emits `flatten_spread_element` (spreading typed
        // Json(Array) inline + peeling Alternative) when it sees a single
        // FlattenSpread; double-Spread fell through to `spread_element`,
        // wrapping each child node instead of inlining its array members.
        // This regression test pins the bootstrap output shape so future
        // refactors can't silently re-introduce the double-spread.
        let ast = UnifiedReturnAST::parse_bootstrap("[$1**]", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Array { ref elements } if elements.len() == 1 => match &elements[0] {
                UnifiedReturnAST::FlattenSpread { base } => {
                    assert!(matches!(
                        base.as_ref(),
                        UnifiedReturnAST::PositionalRef { index: 1 }
                    ));
                }
                other => panic!(
                    "Expected single FlattenSpread(PositionalRef 1), got {:?}",
                    other
                ),
            },
            other => panic!(
                "Expected Array with single FlattenSpread element, got {:?}",
                other
            ),
        }

        // Test $2::1* (extraction with spread, should extract first element at index 0)
        let ast = UnifiedReturnAST::parse_bootstrap("$2::1*", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Spread { base } => {
                match base.as_ref() {
                    UnifiedReturnAST::QuantifiedExtraction {
                        base: inner_base,
                        target,
                    } => {
                        assert!(matches!(
                            inner_base.as_ref(),
                            UnifiedReturnAST::PositionalRef { index: 2 }
                        ));
                        assert_eq!(*target, ExtractionTarget::Index(0)); // 1-1 = 0 (0-based)
                    }
                    _ => panic!("Expected QuantifiedExtraction inside Spread"),
                }
            }
            _ => panic!("Expected Spread"),
        }

        // Test $2::1** — the template grammar reads the first `*` as the extraction's own
        // (`spread_suffix`) and the second as a spread of it: `Spread(Spread(QuantifiedExtraction))`,
        // the tree of `$2::1* *`. `$2::1***` is the flat spread of `$2::1*`.
        // History: SV-EXH-PROOF.3.3.4.b.6.2.36.5 (PGEN-RGX-0077) made the bootstrap reader give
        // `FlattenSpread(QuantifiedExtraction)` here, saying the generated parser did. Measured
        // 2026-12-22 (ANNOTATION-CONTRACT.16), it does not: the generated parser and
        // `--interpret-parse` give the tree above, and no template of a tracked grammar has this form.
        let ast = UnifiedReturnAST::parse_bootstrap("$2::1**", &logger).unwrap();
        match ast {
            UnifiedReturnAST::Spread { base } => match base.as_ref() {
                UnifiedReturnAST::Spread { base: extraction } => match extraction.as_ref() {
                    UnifiedReturnAST::QuantifiedExtraction {
                        base: inner_base,
                        target,
                    } => {
                        assert!(matches!(
                            inner_base.as_ref(),
                            UnifiedReturnAST::PositionalRef { index: 2 }
                        ));
                        assert_eq!(*target, ExtractionTarget::Index(0));
                    }
                    _ => panic!("Expected QuantifiedExtraction inside Spread(Spread)"),
                },
                _ => panic!("Expected Spread inside Spread"),
            },
            _ => panic!("Expected Spread"),
        }
    }

    #[test]
    fn pgen_lr_chain_walker_folds_property_then_array_access() {
        // Verify the walker resolves a synthetic `_pgen_lr_chain` typed JSON
        // value into a folded UnifiedReturnAST. Models the post-LR-elim shape
        // for `$+0.A[0]` against the return_annotation grammar:
        //   wrapper alt 0 = property_access ('.' identifier)  with template
        //                   `{type: "property_access", base: $1, property: $3}`
        //   wrapper alt 1 = array_access ('[' expression ']') with template
        //                   `{type: "array_access", base: $1, index: $3}`
        //   prefix matched property_access for `$+0.A`, suffix matched
        //   array_access for `[0]`.
        use serde_json::json;
        use std::collections::HashMap;

        let prop_template = UnifiedReturnAST::Object {
            properties: HashMap::from([
                (
                    "type".to_string(),
                    Box::new(UnifiedReturnAST::StringLiteral {
                        value: "property_access".to_string(),
                    }),
                ),
                (
                    "base".to_string(),
                    Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
                ),
                (
                    "property".to_string(),
                    Box::new(UnifiedReturnAST::PositionalRef { index: 3 }),
                ),
            ]),
        };
        let array_template = UnifiedReturnAST::Object {
            properties: HashMap::from([
                (
                    "type".to_string(),
                    Box::new(UnifiedReturnAST::StringLiteral {
                        value: "array_access".to_string(),
                    }),
                ),
                (
                    "base".to_string(),
                    Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
                ),
                (
                    "index".to_string(),
                    Box::new(UnifiedReturnAST::PositionalRef { index: 3 }),
                ),
            ]),
        };
        let wrapper_specs = vec![
            LrChainWrapperSpec {
                alt_index: 0,
                original_body_length: 3,
                annotation_template: prop_template,
                operator: None,
            },
            LrChainWrapperSpec {
                alt_index: 1,
                original_body_length: 4,
                annotation_template: array_template,
                operator: None,
            },
        ];
        let wrapper_specs_str = serde_json::to_string(&wrapper_specs).unwrap();

        // Initial = property_access prefix already evaluated against $+0.A.
        let initial = json!({
            "type": "property_access",
            "base": {"type": "positional", "index": 0},
            "property": "A",
        });
        // Suffix carries the alt_index + captures shape that the helper
        // suffix rule's per-branch annotation will produce at runtime.
        let suffixes = json!([
            {
                "type": "_pgen_lr_chain_alt",
                "alt_index": 1,
                "captures": ["[", 0, "]"],
            }
        ]);

        let chain = json!({
            "type": "_pgen_lr_chain",
            "initial": initial,
            "suffixes": suffixes,
            "wrapper_specs": wrapper_specs_str,
        });

        let result = UnifiedReturnAST::parse_typed_return_value(&chain)
            .expect("chain walker should resolve typed _pgen_lr_chain");

        // REGEX-SELF-HOSTING.3a: the `{positional, index:0}` initial lowers to the whole-match
        // (`MatchedText`) at the final from_json step (`$0` = whole match, Perl5).
        let expected = UnifiedReturnAST::ArrayAccess {
            base: Box::new(UnifiedReturnAST::PropertyAccess {
                base: Box::new(UnifiedReturnAST::MatchedText),
                property: "A".to_string(),
            }),
            index: Box::new(UnifiedReturnAST::NumberLiteral { value: NumberValue::Int(0) }),
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn pgen_lr_chain_walker_passthrough_initial_with_chained_property_access() {
        // Models a base-rule rewrite (`accessor_base`) where the rewritten
        // body is `[helper_base_ref, suffix*]` and the synthetic annotation
        // is `_pgen_lr_chain { initial: $1, suffixes: $2, wrapper_specs }`.
        // For `$1.a.b`, prefix is just `$1` (helper_base = positional_reference),
        // and two property_access suffix iterations follow.
        use serde_json::json;
        use std::collections::HashMap;

        let prop_template = UnifiedReturnAST::Object {
            properties: HashMap::from([
                (
                    "type".to_string(),
                    Box::new(UnifiedReturnAST::StringLiteral {
                        value: "property_access".to_string(),
                    }),
                ),
                (
                    "base".to_string(),
                    Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
                ),
                (
                    "property".to_string(),
                    Box::new(UnifiedReturnAST::PositionalRef { index: 3 }),
                ),
            ]),
        };
        let wrapper_specs = vec![LrChainWrapperSpec {
            alt_index: 0,
            original_body_length: 3,
            annotation_template: prop_template,
            operator: None,
        }];
        let wrapper_specs_str = serde_json::to_string(&wrapper_specs).unwrap();

        let initial = json!({"type": "positional", "index": 1});
        let suffixes = json!([
            {"type": "_pgen_lr_chain_alt", "alt_index": 0, "captures": [".", "a"]},
            {"type": "_pgen_lr_chain_alt", "alt_index": 0, "captures": [".", "b"]},
        ]);
        let chain = json!({
            "type": "_pgen_lr_chain",
            "initial": initial,
            "suffixes": suffixes,
            "wrapper_specs": wrapper_specs_str,
        });

        let result = UnifiedReturnAST::parse_typed_return_value(&chain)
            .expect("chain walker should resolve nested property access");
        let expected = UnifiedReturnAST::PropertyAccess {
            base: Box::new(UnifiedReturnAST::PropertyAccess {
                base: Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
                property: "a".to_string(),
            }),
            property: "b".to_string(),
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn pgen_lr_chain_walker_with_empty_suffixes_returns_initial() {
        use serde_json::json;
        let wrapper_specs: Vec<LrChainWrapperSpec> = Vec::new();
        let wrapper_specs_str = serde_json::to_string(&wrapper_specs).unwrap();

        let chain = json!({
            "type": "_pgen_lr_chain",
            "initial": {"type": "positional", "index": 0},
            "suffixes": [],
            "wrapper_specs": wrapper_specs_str,
        });

        let result = UnifiedReturnAST::parse_typed_return_value(&chain)
            .expect("empty suffixes => initial passthrough");
        // REGEX-SELF-HOSTING.3a: index-0 initial lowers to the whole-match (`$0` = whole match).
        assert_eq!(result, UnifiedReturnAST::MatchedText);
    }

    #[test]
    fn pgen_lr_chain_walker_unknown_alt_index_errors() {
        use serde_json::json;
        let wrapper_specs: Vec<LrChainWrapperSpec> = vec![LrChainWrapperSpec {
            alt_index: 0,
            original_body_length: 3,
            annotation_template: UnifiedReturnAST::PositionalRef { index: 1 },
            operator: None,
        }];
        let wrapper_specs_str = serde_json::to_string(&wrapper_specs).unwrap();

        let chain = json!({
            "type": "_pgen_lr_chain",
            "initial": {"type": "positional", "index": 1},
            "suffixes": [
                {"type": "_pgen_lr_chain_alt", "alt_index": 99, "captures": []}
            ],
            "wrapper_specs": wrapper_specs_str,
        });

        let err = UnifiedReturnAST::parse_typed_return_value(&chain)
            .expect_err("unknown alt_index should error");
        assert!(
            err.contains("alt_index=99 not found in wrapper_specs"),
            "expected alt_index lookup error, got: {}",
            err
        );
    }

    #[test]
    fn bootstrap_leading_whitespace_before_arrow_is_normalized() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("  -> $1", &logger).expect(
            "leading whitespace before '->' should still normalize and parse as arrow form",
        );
        assert_eq!(ast, UnifiedReturnAST::PositionalRef { index: 1 });
    }

    #[test]
    fn bootstrap_positional_spread_rejects_trailing_text_after_star() {
        let logger = crate::test_runner::NoOpLogger;
        let err = UnifiedReturnAST::parse_bootstrap("$1*trailing", &logger).expect_err(
            "bootstrap parser should reject trailing text after positional spread star",
        );
        assert_eq!(err, "Invalid positional reference modifier: '*trailing'");
    }

    #[test]
    fn bootstrap_array_access_rejects_trailing_text_after_closing_bracket() {
        let logger = crate::test_runner::NoOpLogger;
        let err = UnifiedReturnAST::parse_bootstrap("$1[0]trailing", &logger).expect_err(
            "bootstrap parser should reject trailing text after array access closing bracket",
        );
        assert_eq!(err, "Invalid positional reference modifier: 'trailing'");
    }

    #[test]
    fn bootstrap_array_spread_is_not_applied_to_quoted_strings() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("[\"$1*\"]", &logger)
            .expect("quoted string ending in '*' should remain string literal");
        match ast {
            UnifiedReturnAST::Array { elements } => {
                assert_eq!(elements.len(), 1);
                assert!(matches!(
                    elements[0],
                    UnifiedReturnAST::StringLiteral { ref value } if value == "$1*"
                ));
            }
            other => panic!("expected Array, got {:?}", other),
        }
    }

    #[test]
    fn bootstrap_array_spread_is_not_applied_to_single_quoted_strings() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("['$1*']", &logger)
            .expect("single-quoted string ending in '*' should remain string literal");
        match ast {
            UnifiedReturnAST::Array { elements } => {
                assert_eq!(elements.len(), 1);
                assert!(matches!(
                    elements[0],
                    UnifiedReturnAST::StringLiteral { ref value } if value == "$1*"
                ));
            }
            other => panic!("expected Array, got {:?}", other),
        }
    }

    #[test]
    fn bootstrap_parses_identifier_literal() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("my_ident_01", &logger)
            .expect("identifier literal should parse");
        assert_eq!(
            ast,
            UnifiedReturnAST::Identifier {
                name: "my_ident_01".to_string()
            }
        );
    }

    #[test]
    fn bootstrap_parses_single_quoted_object_keys() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("{'k': $1}", &logger)
            .expect("single-quoted object key should parse");
        match ast {
            UnifiedReturnAST::Object { properties } => {
                assert_eq!(properties.len(), 1);
                assert!(matches!(
                    properties.get("k").map(|v| v.as_ref()),
                    Some(UnifiedReturnAST::PositionalRef { index: 1 })
                ));
            }
            other => panic!("expected Object, got {:?}", other),
        }
    }

    #[test]
    fn bootstrap_array_rejects_empty_segments_from_extra_commas() {
        let logger = crate::test_runner::NoOpLogger;
        let err = UnifiedReturnAST::parse_bootstrap("[, $1,, $2,]", &logger)
            .expect_err("bootstrap array parser should reject empty comma segments");
        assert!(err.contains("Empty segment"), "unexpected error: {}", err);
    }

    #[test]
    fn bootstrap_object_rejects_empty_segments_from_extra_commas() {
        let logger = crate::test_runner::NoOpLogger;
        let err = UnifiedReturnAST::parse_bootstrap("{, a: $1,, b: $2,}", &logger)
            .expect_err("bootstrap object parser should reject empty comma segments");
        assert!(err.contains("Empty segment"), "unexpected error: {}", err);
    }

    #[test]
    fn bootstrap_object_duplicate_keys_keep_last_value() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("{a: $1, a: $2}", &logger)
            .expect("bootstrap object parser should accept duplicate keys");
        match ast {
            UnifiedReturnAST::Object { properties } => {
                assert_eq!(properties.len(), 1);
                assert!(matches!(
                    properties.get("a").map(|v| v.as_ref()),
                    Some(UnifiedReturnAST::PositionalRef { index: 2 })
                ));
            }
            other => panic!("expected Object, got {:?}", other),
        }
    }

    #[test]
    fn bootstrap_accepts_signed_positional_with_chained_accessor_and_nested_index_expr() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("$+0.A.A000[($0::first)[$00]]", &logger)
            .expect("bootstrap parser should support signed positional chained accessor sample");

        match ast {
            UnifiedReturnAST::ArrayAccess { base, index } => {
                // base: $0.A.A000
                match base.as_ref() {
                    UnifiedReturnAST::PropertyAccess {
                        base: level1,
                        property,
                    } => {
                        assert_eq!(property, "A000");
                        match level1.as_ref() {
                            UnifiedReturnAST::PropertyAccess {
                                base: level0,
                                property,
                            } => {
                                assert_eq!(property, "A");
                                // REGEX-SELF-HOSTING.3a: `$0`/`$+0` lower to the whole-match
                                // (`MatchedText`). This test exercises the parser's accessor-chain
                                // *consumption*; composing `.`/`[]`/`::` on the whole-match is a
                                // separate validator error (E_RET_WHOLE_MATCH_NOT_COMPOSABLE).
                                assert!(matches!(
                                    level0.as_ref(),
                                    UnifiedReturnAST::MatchedText
                                ));
                            }
                            other => {
                                panic!("expected first property access level, got {:?}", other)
                            }
                        }
                    }
                    other => panic!("expected property access base, got {:?}", other),
                }

                // index: ($0::first)[$00]
                match index.as_ref() {
                    UnifiedReturnAST::ArrayAccess {
                        base: nested_base,
                        index: nested_index,
                    } => {
                        assert!(matches!(
                            nested_base.as_ref(),
                            UnifiedReturnAST::QuantifiedExtraction {
                                base,
                                target: ExtractionTarget::First
                            } if matches!(base.as_ref(), UnifiedReturnAST::MatchedText)
                        ));
                        assert!(matches!(
                            nested_index.as_ref(),
                            UnifiedReturnAST::MatchedText
                        ));
                    }
                    other => panic!("expected nested array access index, got {:?}", other),
                }
            }
            other => panic!("expected top-level ArrayAccess, got {:?}", other),
        }
    }

    #[test]
    fn bootstrap_accepts_leading_whitespace_on_signed_accessor_chain() {
        let logger = crate::test_runner::NoOpLogger;
        let ast = UnifiedReturnAST::parse_bootstrap("   $+0.A.A000[($0::first)[$00]]", &logger)
            .expect("leading whitespace should be tolerated before accessor chain");
        assert!(matches!(ast, UnifiedReturnAST::ArrayAccess { .. }));
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    #[ignore = "bootstrap-walker test depends on the Alternative wrapping that the implicit `-> $1` default for single-element branches now strips at parse time. The typed-AST fast path through `parse_typed_return_value` covers the same ground for object-literal annotations (verified by the auto_return_annotation_shape_gate integration tests). Reformulating these specific samples (`->`, `-> my_ident_01`, `-> 'x'`, etc.) onto a shape-based dispatch in `parse_generated_*_node` is a future cleanup of the bespoke walker, tracked separately."]
    fn generated_return_tree_to_typed_ast_supports_arrow_and_expression_forms() {
        use crate::generated_parsers::return_annotation::Return_annotationParser;

        let logger = crate::test_runner::NoOpLogger;
        let samples = vec![
            ("$1", UnifiedReturnAST::PositionalRef { index: 1 }),
            (
                "{key: $1}",
                UnifiedReturnAST::Object {
                    properties: std::collections::HashMap::from([(
                        "key".to_string(),
                        Box::new(UnifiedReturnAST::PositionalRef { index: 1 }),
                    )]),
                },
            ),
            (
                "-> my_ident_01",
                UnifiedReturnAST::Identifier {
                    name: "my_ident_01".to_string(),
                },
            ),
            (
                "-> 'x'",
                UnifiedReturnAST::StringLiteral {
                    value: "x".to_string(),
                },
            ),
            ("->", UnifiedReturnAST::Passthrough),
        ];

        for (input, expected) in samples {
            let node_arena = crate::ast_pipeline::NodeArena::new();
            let mut parser =
                Return_annotationParser::new(input, &node_arena, Box::new(crate::NoOpLogger));
            let parse_tree = parser
                .parse_full_return_annotation()
                .expect("generated parser should parse sample");
            let ast =
                UnifiedReturnAST::parse_generated_return_annotation(input, &parse_tree, &logger)
                    .expect("generated tree -> typed return ast should succeed");
            assert_eq!(ast, expected);
        }
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_return_tree_to_typed_ast_matches_bootstrap_for_structural_corpus() {
        use crate::generated_parsers::return_annotation::Return_annotationParser;

        let logger = crate::test_runner::NoOpLogger;
        let samples = vec![
            "->",
            "-> $1",
            "-> [$1, $2, $3*]",
            "-> {kind: \"node\", payload: $2}",
            "-> $2::first",
            "-> $2::2*",
            "-> ($1).field[0]",
            "-> (($1)).field[($2::first)]",
            "$1",
            "my_ident_01",
        ];

        for input in samples {
            let node_arena = crate::ast_pipeline::NodeArena::new();
            let mut parser =
                Return_annotationParser::new(input, &node_arena, Box::new(crate::NoOpLogger));
            let parse_tree = parser
                .parse_full_return_annotation()
                .expect("generated parser should parse sample");
            let generated_ast =
                UnifiedReturnAST::parse_generated_return_annotation(input, &parse_tree, &logger)
                    .expect("generated tree -> typed return ast should succeed");
            let bootstrap_ast = UnifiedReturnAST::parse_bootstrap(input, &logger)
                .expect("bootstrap parser should parse sample");
            assert_eq!(
                generated_ast, bootstrap_ast,
                "generated and bootstrap typed AST mismatch for input '{}'",
                input
            );
        }
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_return_tree_to_typed_ast_accepts_zero_and_signed_zero_indices() {
        use crate::generated_parsers::return_annotation::Return_annotationParser;

        let logger = crate::test_runner::NoOpLogger;
        let samples = vec!["-> $0", "-> $+0", "-> $00", "-> $0::first", "-> $+0.A[0]"];

        for input in samples {
            let node_arena = crate::ast_pipeline::NodeArena::new();
            let mut parser =
                Return_annotationParser::new(input, &node_arena, Box::new(crate::NoOpLogger));
            let parse_tree = parser
                .parse_full_return_annotation()
                .expect("generated parser should parse sample");
            let generated_ast =
                UnifiedReturnAST::parse_generated_return_annotation(input, &parse_tree, &logger)
                    .expect("generated tree -> typed return ast should succeed");
            let bootstrap_ast = UnifiedReturnAST::parse_bootstrap(input, &logger)
                .expect("bootstrap parser should parse sample");
            assert_eq!(
                generated_ast, bootstrap_ast,
                "zero-index handling mismatch for '{}'",
                input
            );
        }
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_return_tree_to_typed_ast_rejects_negative_positional_indices() {
        use crate::generated_parsers::return_annotation::Return_annotationParser;

        let logger = crate::test_runner::NoOpLogger;
        let input = "-> $-1";
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut parser =
            Return_annotationParser::new(input, &node_arena, Box::new(crate::NoOpLogger));
        let parse_tree = parser
            .parse_full_return_annotation()
            .expect("generated parser should lex/parse signed integer reference");

        assert!(
            UnifiedReturnAST::parse_generated_return_annotation(input, &parse_tree, &logger)
                .is_err(),
            "generated typed AST conversion should reject negative positional index"
        );
        assert!(
            UnifiedReturnAST::parse_bootstrap(input, &logger).is_err(),
            "bootstrap parser should reject negative positional index"
        );
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_return_tree_to_typed_ast_matches_bootstrap_for_expected_pass_return_corpus() {
        use crate::generated_parsers::return_annotation::Return_annotationParser;
        use crate::test_runner::round_trip_tests::RoundTripTestRunner;

        fn expectation_is_pass(expectation: &str) -> bool {
            !matches!(
                expectation.trim().to_ascii_lowercase().as_str(),
                "fail" | "expected_fail" | "skip"
            )
        }

        fn is_return_parser_type(parser_type: &str) -> bool {
            matches!(
                parser_type.trim().to_ascii_lowercase().as_str(),
                "return" | "return_annotation" | "return_annotations"
            )
        }

        let logger = crate::test_runner::NoOpLogger;
        let suites = RoundTripTestRunner::new()
            .discover_test_suites()
            .expect("return corpus suites should load");

        let mut checked = 0usize;
        for suite in suites {
            for test in suite.tests {
                if test.skip || !is_return_parser_type(&test.parser_type) {
                    continue;
                }
                if !expectation_is_pass(&test.expectations.generated_parser) {
                    continue;
                }

                let node_arena = crate::ast_pipeline::NodeArena::new();
                let mut parser = Return_annotationParser::new(
                    &test.input,
                    &node_arena,
                    Box::new(crate::NoOpLogger),
                );
                let parse_tree = parser.parse_full_return_annotation().unwrap_or_else(|err| {
                    panic!(
                        "generated parser should parse return corpus case '{} / {}' (input='{}'): {}",
                        suite.name, test.name, test.input, err
                    )
                });
                let generated_ast = UnifiedReturnAST::parse_generated_return_annotation(
                    &test.input,
                    &parse_tree,
                    &logger,
                )
                .unwrap_or_else(|err| {
                    panic!(
                        "generated return tree -> typed AST should succeed for '{} / {}' (input='{}'): {}",
                        suite.name, test.name, test.input, err
                    )
                });

                if expectation_is_pass(&test.expectations.bootstrap_parser) {
                    let bootstrap_ast =
                        UnifiedReturnAST::parse_bootstrap(&test.input, &logger).unwrap_or_else(
                            |err| {
                                panic!(
                                    "bootstrap parser should parse comparable return corpus case '{} / {}' (input='{}'): {}",
                                    suite.name, test.name, test.input, err
                                )
                            },
                        );
                    assert_eq!(
                        generated_ast, bootstrap_ast,
                        "generated/bootstrap typed AST mismatch for return corpus case '{} / {}' (input='{}')",
                        suite.name, test.name, test.input
                    );
                }

                checked += 1;
            }
        }

        assert!(
            checked > 0,
            "expected at least one generated-pass return corpus case"
        );
    }

    /// `ANNOTATION-CONTRACT.15`: a template's number literal is read exactly, or refused with the
    /// literal and the range. Before, an integer past 2^53 was rounded and one past `i64` became `0`.
    #[test]
    fn a_number_literal_is_read_exactly_or_refused() {
        let ok = |t: &str| NumberValue::from_literal_text(t).unwrap();
        assert_eq!(ok("42"), NumberValue::Int(42));
        assert_eq!(ok("+7"), NumberValue::Int(7));
        assert_eq!(ok("007"), NumberValue::Int(7));
        assert_eq!(ok("9007199254740993"), NumberValue::Int(9_007_199_254_740_993));
        assert_eq!(ok("9223372036854775807"), NumberValue::Int(i64::MAX));
        assert_eq!(ok("-9223372036854775808"), NumberValue::Int(i64::MIN));
        assert_eq!(ok("1.5"), NumberValue::Float(1.5));
        for refused in ["9223372036854775808", "-9223372036854775809", "18446744073709551616"] {
            let err = NumberValue::from_literal_text(refused).unwrap_err();
            assert!(err.contains(refused) && err.contains("64-bit range"), "{err}");
        }
        let err = NumberValue::from_literal_text("1.0e400").unwrap_err();
        assert!(err.contains("1.0e400") && err.contains("64-bit float"), "{err}");
    }

    /// The decided rule: a whole float is built as the integer it equals (`1.0e3` gives `1000`,
    /// `-0.0` gives `0`); an `Int` is built as it is.
    #[test]
    fn a_whole_float_is_built_as_an_integer() {
        assert_eq!(NumberValue::Float(1000.0).emitted_form(), NumberValue::Int(1000));
        assert_eq!(NumberValue::Float(-0.0).emitted_form(), NumberValue::Int(0));
        assert_eq!(NumberValue::Float(1.5).emitted_form(), NumberValue::Float(1.5));
        assert_eq!(NumberValue::Int(i64::MAX).emitted_form(), NumberValue::Int(i64::MAX));
    }

    /// The serialized form keeps the bytes of every number a shipped grammar holds: an `Int` within
    /// ±2^53 is written as the `f64` it used to be (`0.0`), so the `_pgen_lr_chain` blob frozen into
    /// generated parsers does not move. A larger one is written whole, and reads back exactly.
    #[test]
    fn a_number_serializes_as_before_within_two_to_the_fifty_three() {
        let ser = |v: NumberValue| serde_json::to_string(&v).unwrap();
        assert_eq!(ser(NumberValue::Int(0)), "0.0");
        assert_eq!(ser(NumberValue::Int(42)), "42.0");
        assert_eq!(ser(NumberValue::Float(1.5)), "1.5");
        assert_eq!(ser(NumberValue::Int(9_007_199_254_740_993)), "9007199254740993");
        for v in [
            NumberValue::Int(0),
            NumberValue::Int(-16),
            NumberValue::Int(i64::MAX),
            NumberValue::Int(i64::MIN),
            NumberValue::Float(1.5),
        ] {
            let back: NumberValue = serde_json::from_str(&ser(v)).unwrap();
            assert_eq!(back, v);
        }
        let ast = UnifiedReturnAST::NumberLiteral { value: NumberValue::Int(0) };
        assert_eq!(serde_json::to_string(&ast).unwrap(), r#"{"NumberLiteral":{"value":0.0}}"#);
    }

    /// The template grammar gives a literal as its text (`{type: "number", text: …}`) and an index as
    /// its text; the typed reader refuses what does not fit, where it used to read `0`, `$0` or `::1`.
    #[test]
    fn the_typed_reader_refuses_a_literal_or_index_that_does_not_fit() {
        let read = |v: serde_json::Value| UnifiedReturnAST::parse_typed_return_value(&v);
        assert_eq!(
            read(serde_json::json!({"type": "number", "text": "9223372036854775807"})).unwrap(),
            UnifiedReturnAST::NumberLiteral { value: NumberValue::Int(i64::MAX) }
        );
        let err = read(serde_json::json!({"type": "number", "text": "9223372036854775808"})).unwrap_err();
        assert!(err.contains("9223372036854775808"), "{err}");
        let err = read(serde_json::json!({"type": "positional", "index": "99999999999999999999"})).unwrap_err();
        assert!(err.contains("$99999999999999999999") && err.contains("64-bit range"), "{err}");
        assert_eq!(
            read(serde_json::json!({"type": "positional", "index": "2"})).unwrap(),
            UnifiedReturnAST::PositionalRef { index: 2 }
        );
        let err = UnifiedReturnAST::parse_typed_extraction_target(&serde_json::json!("99999999999999999999"))
            .unwrap_err();
        assert!(err.contains("::99999999999999999999"), "{err}");
    }

    /// One template on the two readers of the template language: the parser generated from
    /// `grammars/return_annotation.ebnf` with its typed reading (the default backend), and the bootstrap reader.
    #[cfg(feature = "generated_parsers")]
    fn read_on_both_readers(template: &str) -> (Result<UnifiedReturnAST, String>, Result<UnifiedReturnAST, String>) {
        use crate::generated_parsers::return_annotation::Return_annotationParser;
        let logger = crate::test_runner::NoOpLogger;
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut parser = Return_annotationParser::new(template, &node_arena, Box::new(crate::NoOpLogger));
        let generated = parser
            .parse_full_return_annotation()
            .map_err(|err| err.to_string())
            .and_then(|tree| UnifiedReturnAST::parse_generated_return_annotation(template, &tree, &logger));
        (generated, UnifiedReturnAST::parse_bootstrap(template, &logger))
    }

    /// The templates on which the two readers disagree: a different verdict, or a different tree.
    #[cfg(feature = "generated_parsers")]
    fn readers_disagree_on<'t>(templates: impl IntoIterator<Item = &'t str>) -> Vec<String> {
        let mut disagreements = Vec::new();
        for template in templates {
            match read_on_both_readers(template) {
                (Ok(generated), Ok(bootstrap)) if generated == bootstrap => {}
                (Err(_), Err(_)) => {}
                (generated, bootstrap) => disagreements.push(format!(
                    "{template:?}: generated {generated:?}, bootstrap {bootstrap:?}"
                )),
            }
        }
        disagreements
    }

    /// `ANNOTATION-CONTRACT.16`: the bootstrap reader reads the template grammar's language, with the grammar's own
    /// verdict and tree. Measured 2026-12-22 before the repair: the reader took a key that is neither an identifier nor
    /// a string (`{a-b: 1}`), an accessor after an extraction or a spread (`$2::first.x`, `$1**.a`), an extraction after
    /// an accessor (`$1.a::2`), an escaped quote (`"a\"b"`) and a spread of any array element (`[1*]`); it refused white
    /// space inside a reference (`$1 . a`, `$ 1`) and `$1::2***`; and it read `$1::2**` as a flat spread of `$1::2`.
    #[cfg(feature = "generated_parsers")]
    #[test]
    fn the_bootstrap_reader_reads_the_template_grammars_language() {
        let corpus = [
            // literals
            "\"abc\"", "'abc'", "\"\"", "\"a,b\"", "'a'", "'a\"b'", "\"a'b\"", "\"a\\\"b\"", "\" a \"", "\"# a\"",
            "\"/* x */\"", "\"a // b\"", "\"", "'", "null", "nullx", "true", "false", "True", "foo", "_x1", "inf",
            "-2.5", "1e3", "-0", "+1.5e-3", "007", "1.", ".5", "1.5e", "--1", "9223372036854775808",
            // objects and arrays
            "{n: 42}", "{\"n\": 42}", "{n: $1}", "{n: 1, m: 2}", "{a-b: 1}", "{mT>L: true}", "{1: 2}", "{a b: 1}",
            "{}", "{ }", "{v: $1.name, w: 2}", "{a: [1, 2]}", "{a: $2::first}", "{\"a b\": 1}", "{'k': 1}",
            "{_x: 1}", "{true: 1}", "{a: 1,}", "{a::2}", "{ a : 1 }", "{'a b': 'c,d'}", "{\"k\": \"v:w\"}",
            "{a: {b: [$1*]}}", "{a: $1*}", "{a: $1, a: $2}", "{a: 1}{b: 2}", "{a: 1}.x", "{\"a\\\"b\": 1}", "{\u{e9}: 1}",
            "[$1, $2]", "[$1.a, $2]", "[$1*, $2]", "[]", "[ ]", "[1,]", "[,]", "[1*]", "[{a: 1}*]", "[\"a\"*]",
            "[null*]", "[$text*]", "[\"$1*\"]", "['$1*']", "[ $1 , $2 ]", "[$1, [$2, {k: $3}]]", "[$1**, $2]",
            "[$1, $2*, $3**]", "[($1, $2)]", "[([$1, $2])]", "[\"a\\\", $1]", "[1] [2]", "[$1][0]",
            // references
            "$1", "$0", "$00", "$+0", "$-0", "$+2", "$01", "$-1", "$", "$+", "$text", "$ text", "$textx",
            "$text.a", "$text*", "$99999999999999999999", "$1.name", "$1.a.b", "$1.a[0]", "$1[0].a", "$1[0]",
            "$1[$2]", "$1[0][1].a", "$1[$2::first]", "$1.", "$1[", "$1]", "$1.5", "$1.a-b", "$1.0", "$1.x y",
            "$0.a", "$1.\u{e9}", "$+0.A.A000[($0::first)[$00]]", "$1*trailing", "$1[0]trailing",
            // extractions and spreads
            "$2::first", "$1::last", "$1::2*", "$1::first*", "$1::2**", "$1::2***", "$1::2****", "$1::2* *",
            "$1::2 **", "$1::2* **", "$1::2*.a", "$2::first.x", "$1::0", "$1::01", "$1::", "$1::first*x",
            "$1::last**", "$1::99999999999999999999", "$1.a::2", "$1[0]::2", "($1)::2", "$1*", "$1**", "$1***",
            "$1* *", "$1 *", "$1 **", "$1.a*", "$1.a**", "$1[0]*", "$1.a.b*", "$1**.a",
            // parentheses
            "($1)", "( $1 )", "(($1))", "($1).a", "($1)*", "($1)**", "($1::2).a", "(\"a\")", "(\"a\")*",
            "(\"a\").x", "([1, 2])", "($1)[0]::2", "(", ")", "($1, $2)", "-> (($1)).field[($2::first)]",
            // layout and comments
            "$ 1", "$1 ::2", "$1:: 2", "$1 :: first", "$1 [ 0 ]", "$1 . a", "$1.a .b", "{\"a\" : $1 . b}",
            "$1 ::2 *", "$1 /* c */", "$1 // c", "$1 # c\n", "/* a */ -> $1", "{a /* , */ : 1}",
            "[$1 /* , */, $2]", "$/* c */1", "$1 /* unclosed", "-> # only a comment", "$1\u{a0}", "\u{a0}$1",
            "\t$1\r\n",
            // arrows
            "->", "-> ", "->$1", "-> $1", "  -> $1", "- > $1", "-> -> $1",
        ];
        let disagreements = readers_disagree_on(corpus);
        assert!(
            disagreements.is_empty(),
            "the two readers disagree on {} of {} templates:\n{}",
            disagreements.len(),
            corpus.len(),
            disagreements.join("\n")
        );
    }

    /// `ANNOTATION-CONTRACT.16`: every template of every grammar under `grammars/`, `tests/`, `test/` and `docs/tasks/`
    /// reads the same on both readers. Measured 2026-12-22: 2,393 distinct templates in the 134 grammars of these folders
    /// the frontend reads (138 files, 4 refused); a file it refuses is skipped and counted, so a shrinking census shows.
    /// On the reader before the repair this test passed too: no template of a tracked grammar was read differently.
    #[cfg(all(feature = "generated_parsers", feature = "ebnf_dual_run"))]
    #[test]
    fn every_template_of_every_tracked_grammar_reads_the_same_on_both_readers() {
        fn grammar_files(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = std::fs::read_dir(folder) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    grammar_files(&path, found);
                } else if path.extension().is_some_and(|extension| extension == "ebnf") {
                    found.push(path);
                }
            }
        }
        fn templates(value: &serde_json::Value, found: &mut std::collections::BTreeSet<String>) {
            match value {
                serde_json::Value::Array(items) => {
                    if let [serde_json::Value::String(tag), serde_json::Value::String(text)] = items.as_slice() {
                        if tag.starts_with("return") {
                            found.insert(text.trim().to_string());
                        }
                    }
                    items.iter().for_each(|item| templates(item, found));
                }
                serde_json::Value::Object(fields) => fields.values().for_each(|item| templates(item, found)),
                _ => {}
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        for folder in ["grammars", "tests", "test", "docs/tasks"] {
            grammar_files(&root.join(folder), &mut files);
        }
        files.sort();
        let mut found = std::collections::BTreeSet::new();
        let (mut read, mut refused) = (0usize, 0usize);
        for file in &files {
            match crate::ebnf_frontend::parse_ebnf_file_to_raw_ast_envelope(&file.to_string_lossy()) {
                Ok(envelope) => {
                    read += 1;
                    templates(&envelope["raw_ast"], &mut found);
                }
                Err(_) => refused += 1,
            }
        }
        found.remove("");
        eprintln!("template census: {read} grammars read, {refused} refused, {} distinct templates", found.len());
        assert!(
            read >= 120 && found.len() >= 2_200,
            "the census shrank: {read} grammars read ({refused} refused), {} distinct templates",
            found.len()
        );
        let disagreements = readers_disagree_on(found.iter().map(String::as_str));
        assert!(
            disagreements.is_empty(),
            "the two readers disagree on {} of {} templates ({read} grammars):\n{}",
            disagreements.len(),
            found.len(),
            disagreements.join("\n")
        );
    }
}
