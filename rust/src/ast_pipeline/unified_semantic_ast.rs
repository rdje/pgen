//! Unified Semantic Annotation AST
//!
//! This module provides a single, consistent AST representation for semantic annotations
//! that is used throughout the pipeline:
//! 1. Parsed from text by the external parser or bootstrap parser
//! 2. Pretty-printed for debugging
//! 3. Used directly by the code generator to emit Rust code
//!
//! This eliminates the need for multiple parallel AST representations and parsers.

use super::{Logger, ParseContent, ParseNode, Span};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UnifiedSemanticValue {
    String(String),
    Number(String),
    Boolean(bool),
    Null,
    Identifier(String),
    RuleReference(String),
    Array(Vec<UnifiedSemanticValue>),
    Object(Vec<UnifiedSemanticProperty>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UnifiedSemanticProperty {
    pub key: String,
    pub value: UnifiedSemanticValue,
}

/// The unified AST representation of a semantic annotation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UnifiedSemanticAST {
    /// Transform expression: str::parse::<f64>().unwrap_or(0.0)
    /// These map to transformation functions applied to matched terminals
    TransformExpr {
        expression: String, // The raw transform expression for now
    },

    /// Structured payload retained for future directive/runtime use while also
    /// preserving the canonical textual payload for existing directive consumers.
    Structured {
        canonical: String,
        value: UnifiedSemanticValue,
    },

    /// Raw annotation that couldn't be parsed
    Raw { content: String },
}

impl UnifiedSemanticAST {
    pub fn payload_text(&self) -> &str {
        match self {
            UnifiedSemanticAST::TransformExpr { expression } => expression.as_str(),
            UnifiedSemanticAST::Structured { canonical, .. } => canonical.as_str(),
            UnifiedSemanticAST::Raw { content } => content.as_str(),
        }
    }

    pub fn structured_value(&self) -> Option<&UnifiedSemanticValue> {
        match self {
            UnifiedSemanticAST::Structured { value, .. } => Some(value),
            _ => None,
        }
    }

    pub fn from_named_payload(annotation_name: &str, payload: &str) -> Self {
        let trimmed = payload.trim().to_string();
        if annotation_name.trim().eq_ignore_ascii_case("transform") {
            UnifiedSemanticAST::TransformExpr {
                expression: trimmed,
            }
        } else if let Some(value) = Self::parse_structured_payload(&trimmed) {
            UnifiedSemanticAST::Structured {
                canonical: trimmed,
                value,
            }
        } else {
            UnifiedSemanticAST::Raw { content: trimmed }
        }
    }

    /// Build semantic AST from a generated-parser parse tree.
    /// This is used by non-bootstrap generated parser paths.
    pub fn parse_generated_semantic_annotation<'input>(
        input: &'input str,
        parse_tree: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<Self, String> {
        let (_name, ast) =
            Self::parse_generated_semantic_annotation_entry(input, parse_tree, logger)?;
        Ok(ast)
    }

    /// Build semantic AST entry (name + AST) from a generated-parser parse tree.
    /// This is used when caller needs the parsed directive name in addition to the AST.
    pub fn parse_generated_semantic_annotation_entry<'input>(
        input: &'input str,
        parse_tree: &ParseNode<'input>,
        logger: &dyn Logger,
    ) -> Result<(String, Self), String> {
        let root = if *parse_tree.rule_name == "semantic_annotation" {
            parse_tree
        } else if let Some(node) = Self::find_first_rule_node(parse_tree, "semantic_annotation") {
            node
        } else {
            parse_tree
        };

        // Fast path: when the codegen-fix from 6ad4ffd applies the entry
        // rule's `{type: "semantic_annotation", name: $3, value: $6}`
        // annotation, the rule's content carries the typed Json directly
        // and the underlying `annotation_name` / `annotation_value`
        // ParseNode children are no longer reachable via tree walking.
        //
        // The typed `name` field is the annotation_name terminal (a clean
        // string), but `value` is whatever annotation_value's runtime
        // ParseContent serialised to via `to_json_value()` — for multi-
        // element values like `[9, 1]` this is a JSON array of per-token
        // strings which would re-stringify back to `[\"[\",\"9\",...]`,
        // not the original `[9, 1]` text. So recover the original value
        // text by slicing the input across root.span and parsing past the
        // `@<name>:` prefix. The semantic_annotation grammar guarantees
        // the `@<name>:` prefix shape, so a single `:` split is robust.
        // RGX-0078.5.i.7 (`-0105`/`-0106`): the typed fast path reads the
        // arena `Shaped` carrier; `to_serde_value()` reproduces the exact
        // `Value` the eager path built, so the body below works on the owned
        // view.
        let typed_fast_path_value: Option<serde_json::Value> = match &root.content {
            ParseContent::Shaped(shaped) => Some(shaped.to_serde_value()),
            _ => None,
        };
        if let Some(ref value) = typed_fast_path_value {
            let map = value.as_object().ok_or_else(|| {
                format!(
                    "semantic_annotation typed Json must be an Object; got {}",
                    value
                )
            })?;
            let name_raw_value = map
                .get("name")
                .ok_or_else(|| "semantic_annotation typed Json missing 'name' field".to_string())?;
            // annotation_name produces either:
            //   - a bare string (predefined_annotation flowed through Alternative
            //     terminal -> JSON string), or
            //   - a typed object `{type: "custom_annotation", name: "..."}`
            //     (custom_annotation's own return annotation applied).
            // Both encode the same logical "annotation name", so collapse to
            // a single string.
            let name_raw_owned: String = match name_raw_value {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Object(obj) => {
                    let inner = obj
                        .get("name")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| {
                            format!(
                                "semantic_annotation typed Json 'name' object missing inner 'name' string; got {}",
                                name_raw_value
                            )
                        })?;
                    inner.to_string()
                }
                serde_json::Value::Array(arr) => {
                    let mut acc = String::new();
                    for elem in arr {
                        match elem {
                            serde_json::Value::String(s) => acc.push_str(s),
                            other => {
                                return Err(format!(
                                    "semantic_annotation typed Json 'name' array contains non-string element {} (full name={})",
                                    other, name_raw_value
                                ));
                            }
                        }
                    }
                    acc
                }
                other => {
                    return Err(format!(
                        "semantic_annotation typed Json 'name' must be string, object, or array of strings; got {}",
                        other
                    ));
                }
            };
            let name_raw = name_raw_owned.as_str();
            let name_text = name_raw.trim().to_ascii_lowercase();

            let span_text = Self::slice_span(input, root.span).ok_or_else(|| {
                format!(
                    "semantic_annotation root span {}..{} out of bounds for input len {}",
                    root.span.start,
                    root.span.end,
                    input.len()
                )
            })?;
            // Strip leading `@<name>` prefix and the first `:` separator,
            // then trim whitespace. Any `:` later in the payload (e.g.
            // `Foo::Bar`) stays in the recovered value because we split
            // only on the FIRST occurrence.
            let after_at = span_text.trim_start().trim_start_matches('@');
            let after_at = after_at.trim_start();
            let after_name = after_at
                .strip_prefix(name_raw.trim())
                .or_else(|| after_at.strip_prefix(&name_text))
                .ok_or_else(|| {
                    format!(
                        "semantic_annotation span text '{}' does not start with name '{}'",
                        span_text, name_raw
                    )
                })?;
            let after_colon = after_name
                .trim_start()
                .strip_prefix(':')
                .ok_or_else(|| {
                    format!(
                        "semantic_annotation span text '{}' missing ':' after name '{}'",
                        span_text, name_raw
                    )
                })?;
            let value_text = after_colon.trim().to_string();

            if logger.is_enabled() {
                logger.log_debug(
                    "unified_semantic_ast.rs",
                    line!(),
                    &format!(
                        "Generated semantic typed-Json conversion: name='{}' value='{}'",
                        name_text, value_text
                    ),
                );
            }

            let ast = Self::from_named_payload(&name_text, &value_text);
            return Ok((name_text, ast));
        }

        let name_node = Self::find_first_rule_node(root, "annotation_name")
            .ok_or_else(|| "Generated semantic parse tree missing annotation_name".to_string())?;
        let value_node = Self::find_first_rule_node(root, "annotation_value")
            .ok_or_else(|| "Generated semantic parse tree missing annotation_value".to_string())?;

        let name_text = Self::slice_span(input, name_node.span)
            .ok_or_else(|| {
                format!(
                    "annotation_name span {}..{} out of bounds for input len {}",
                    name_node.span.start,
                    name_node.span.end,
                    input.len()
                )
            })?
            .trim()
            .to_ascii_lowercase();
        let value_text = Self::slice_span(input, value_node.span)
            .ok_or_else(|| {
                format!(
                    "annotation_value span {}..{} out of bounds for input len {}",
                    value_node.span.start,
                    value_node.span.end,
                    input.len()
                )
            })?
            .trim()
            .to_string();

        if logger.is_enabled() {
            logger.log_debug(
                "unified_semantic_ast.rs",
                line!(),
                &format!(
                    "Generated semantic parse-tree conversion: name='{}' value='{}'",
                    name_text, value_text
                ),
            );
        }

        let ast = Self::from_named_payload(&name_text, &value_text);

        Ok((name_text, ast))
    }

    /// Parse a semantic annotation in bootstrap mode (minimal support)
    pub fn parse_bootstrap(annotation_value: &str, logger: &dyn Logger) -> Result<Self, String> {
        let trimmed = annotation_value.trim();

        if logger.is_enabled() {
            logger.log_info(
                "unified_semantic_ast.rs",
                line!(),
                &format!(
                    "Parsing semantic annotation in bootstrap mode: '{}'",
                    trimmed
                ),
            );
        }

        // For now, we only support transform expressions as raw strings
        // TODO: Add proper AST parsing for function calls, type parameters, etc.
        if trimmed.contains("::parse::<") && trimmed.contains(">().unwrap_or(") {
            if logger.is_enabled() {
                logger.log_success(
                    "unified_semantic_ast.rs",
                    line!(),
                    "Recognized as transform expression",
                );
            }
            Ok(UnifiedSemanticAST::TransformExpr {
                expression: trimmed.to_string(),
            })
        } else if let Some(value) = Self::parse_structured_payload(trimmed) {
            if logger.is_enabled() {
                logger.log_success(
                    "unified_semantic_ast.rs",
                    line!(),
                    "Recognized as structured semantic payload",
                );
            }
            Ok(UnifiedSemanticAST::Structured {
                canonical: trimmed.to_string(),
                value,
            })
        } else {
            if logger.is_enabled() {
                logger.log_info(
                    "unified_semantic_ast.rs",
                    line!(),
                    "Unrecognized semantic annotation, storing as raw",
                );
            }
            Ok(UnifiedSemanticAST::Raw {
                content: trimmed.to_string(),
            })
        }
    }

    fn parse_structured_payload(input: &str) -> Option<UnifiedSemanticValue> {
        let mut parser = StructuredSemanticValueParser::new(input);
        parser.parse_root()
    }

    fn find_first_rule_node<'a, 'input>(
        node: &'a ParseNode<'input>,
        rule_name: &str,
    ) -> Option<&'a ParseNode<'input>> {
        if *node.rule_name == rule_name {
            return Some(node);
        }

        match &node.content {
            ParseContent::Sequence(children) | ParseContent::Quantified(children, _) => {
                for child in children {
                    if let Some(found) = Self::find_first_rule_node(child, rule_name) {
                        return Some(found);
                    }
                }
            }
            ParseContent::Shaped(_) => {}
            ParseContent::Alternative(child) => {
                if let Some(found) = Self::find_first_rule_node(child, rule_name) {
                    return Some(found);
                }
            }
            ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_) => {}
        }

        None
    }

    fn slice_span<'input>(input: &'input str, span: Span) -> Option<&'input str> {
        if span.start <= span.end && (span.end as usize) <= input.len() {
            input.get(span.range())
        } else {
            None
        }
    }

    /// Pretty print the AST for debugging
    pub fn pretty_print(&self) -> String {
        match self {
            UnifiedSemanticAST::TransformExpr { expression } => {
                format!("TransformExpr({})", expression)
            }
            UnifiedSemanticAST::Structured { canonical, value } => {
                format!("Structured({}, {:?})", canonical, value)
            }
            UnifiedSemanticAST::Raw { content } => {
                format!("Raw({})", content)
            }
        }
    }
}

/// The code-point escape of the grammar notation, on the text after its backslash: `u{h…}` with one to six
/// hexadecimal digits that name a Unicode scalar value (no surrogate, at most 10FFFF). Returns the character and the
/// number of bytes read. A grammar names with it a character that must not stand raw in a source file: a control
/// code, a line separator, a mark that changes the direction of the text. Two readers call it, a quoted literal
/// (`ebnf_frontend::decode_quoted_literal_body`) and the string value of an annotation (`parse_string` below): one
/// function, so the two readings cannot drift apart.
pub(crate) fn decode_code_point_escape(after_backslash: &str) -> Option<(char, usize)> {
    let digits_and_rest = after_backslash.strip_prefix("u{")?;
    let end = digits_and_rest.find('}')?;
    let digits = &digits_and_rest[..end];
    if digits.is_empty() || digits.len() > 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return None;
    }
    let decoded = char::from_u32(u32::from_str_radix(digits, 16).ok()?)?;
    Some((decoded, "u{".len() + end + 1))
}

/// The one-character escapes of the grammar notation: what the character after a backslash stands for. A character that
/// has no meaning there stands for itself. The readers of `decode_code_point_escape` share this table for the reason it
/// gives: until `ENGINE-UNIVERSAL-SERVICES.160` each had its own, and `\f` in an annotation's string was the letter `f`.
pub(crate) fn decode_one_character_escape(after_backslash: char) -> char {
    match after_backslash {
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'f' => '\u{000C}',
        'v' => '\u{000B}',
        other => other,
    }
}

struct StructuredSemanticValueParser<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> StructuredSemanticValueParser<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, position: 0 }
    }

    fn parse_root(&mut self) -> Option<UnifiedSemanticValue> {
        self.skip_ws();
        let value = self.parse_value()?;
        self.skip_ws();
        if self.position == self.input.len() {
            Some(value)
        } else {
            None
        }
    }

    fn parse_value(&mut self) -> Option<UnifiedSemanticValue> {
        self.skip_ws();
        let ch = self.peek_char()?;
        match ch {
            '[' => self.parse_array(),
            '{' => self.parse_object(),
            '"' | '\'' => self.parse_string().map(UnifiedSemanticValue::String),
            '$' => self
                .parse_rule_reference()
                .map(UnifiedSemanticValue::RuleReference),
            '+' | '-' | '0'..='9' => self.parse_number().map(UnifiedSemanticValue::Number),
            _ => {
                let ident = self.parse_identifier_like()?;
                Some(match bare_word_value(&ident) {
                    Some(Some(truth)) => UnifiedSemanticValue::Boolean(truth),
                    Some(None) => UnifiedSemanticValue::Null,
                    None => UnifiedSemanticValue::Identifier(ident),
                })
            }
        }
    }

    fn parse_array(&mut self) -> Option<UnifiedSemanticValue> {
        self.expect_char('[')?;
        let mut elements = Vec::new();
        loop {
            self.skip_ws();
            if self.consume_char_if(']') {
                break;
            }
            let value = self.parse_value()?;
            elements.push(value);
            self.skip_ws();
            if self.consume_char_if(']') {
                break;
            }
            self.expect_char(',')?;
        }
        Some(UnifiedSemanticValue::Array(elements))
    }

    fn parse_object(&mut self) -> Option<UnifiedSemanticValue> {
        self.expect_char('{')?;
        let mut properties = Vec::new();
        loop {
            self.skip_ws();
            if self.consume_char_if('}') {
                break;
            }
            let key = self.parse_object_key()?;
            self.skip_ws();
            self.expect_char(':')?;
            let value = self.parse_value()?;
            properties.push(UnifiedSemanticProperty { key, value });
            self.skip_ws();
            if self.consume_char_if('}') {
                break;
            }
            self.expect_char(',')?;
        }
        Some(UnifiedSemanticValue::Object(properties))
    }

    fn parse_object_key(&mut self) -> Option<String> {
        self.skip_ws();
        match self.peek_char()? {
            '"' | '\'' => self.parse_string(),
            _ => self.parse_identifier_like(),
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        let quote = self.next_char()?;
        let mut output = String::new();
        loop {
            let ch = self.next_char()?;
            if ch == quote {
                break;
            }
            if ch == '\\' {
                // `\u{h…}`: a character by its code point, the escape a quoted literal reads
                // (`ENGINE-UNIVERSAL-SERVICES.146`, `.148`). A text that is no such escape falls
                // through to the reading below, as before.
                if let Some((decoded, consumed)) =
                    decode_code_point_escape(&self.input[self.position..])
                {
                    output.push(decoded);
                    self.position += consumed;
                    continue;
                }
                output.push(decode_one_character_escape(self.next_char()?));
            } else {
                output.push(ch);
            }
        }
        Some(output)
    }

    fn parse_rule_reference(&mut self) -> Option<String> {
        let sigil_start = self.position;
        self.expect_char('$')?;
        let start = self.position;
        let first = self.peek_char()?;
        // POSITIONAL-PAYLOAD-REFS.2 (2026-07-06): digit-headed (positional)
        // references KEEP the leading `$` in the captured text
        // (`$2.word` → `"$2.word"`), because the runtime resolver
        // (`resolve_semantic_reference`) dispatches to the positional walk
        // only on a `$`-headed, digit-bodied reference and its segment
        // parser (`parse_semantic_reference_segments`) requires the `$`
        // itself. Alpha-headed (named) references stay sigil-stripped
        // (`$body` → `"body"`) — the named resolution path expects the
        // bare name and is byte-identical to the pre-fix behavior.
        let capture_start = if first.is_ascii_digit() {
            sigil_start
        } else {
            start
        };
        if first.is_ascii_digit() {
            self.consume_while(|ch| ch.is_ascii_digit());
        } else if first.is_ascii_alphabetic() || first == '_' {
            self.consume_while(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        } else {
            return None;
        }
        // SV-EXH-PROOF.3.3.4.a.1 (2026-05-20, PGEN-SV-EXH-PROOF-0026):
        // accept dotted property-access chains so the directive payload
        // can reference nested shaped-output fields directly (e.g.
        // `$name.body`, `$1.body`, `$pkg.body.subkey`). The runtime
        // resolver already walks dotted refs via
        // `parse_semantic_reference_segments` /
        // `resolve_named_semantic_reference` (`ast_based_generator.rs`);
        // this closes the bootstrap-parser-surface gap so the directive
        // payload no longer needs the SV `body:$N.body` shape workaround
        // landed in `.3.3.4.a`. Strictly additive — every prior `$name`
        // / `$1` reference parses byte-identically; only previously
        // rejected dotted forms now succeed.
        //
        // SV-EXH-PROOF.3.3.4.a.2 (2026-05-20, PGEN-SV-EXH-PROOF-0027):
        // extend the chain loop to ALSO accept non-negative-integer
        // indexed-access segments `[<digits>]` (`$items[0]`,
        // `$1[0].name`, `$matrix[0][1]`, mixed `$a.b[0].c[1].d.e[2]`).
        // SAME unbounded-depth guarantee. Subset boundary: dotted
        // property + non-negative integer indexing only — NOT full
        // JSONPath (no filters `[?(@.foo)]`, no wildcards `*`, no
        // recursive descent `..`).
        //
        // Mirror EBNF change: `grammars/semantic_annotation.ebnf`
        // `rule_reference_name` regex extended in lockstep so the
        // EBNF surface and the hand-rolled bootstrap parser stay
        // consistent. Strict trailing-dot / strict-bracket policy: a
        // bare `.` with no following identifier, or `[` with no
        // following digits / no closing `]`, rolls back to before the
        // segment (leaves it to the surrounding parser to handle / fail).
        loop {
            match self.peek_char() {
                Some('.') => {
                    let dot_checkpoint = self.position;
                    self.position += 1; // consume '.'
                    match self.peek_char() {
                        Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {
                            let seg_start = self.position;
                            self.consume_while(|ch| ch.is_ascii_alphanumeric() || ch == '_');
                            if self.position == seg_start {
                                // Defensive: the peek_char check should have
                                // guaranteed at least one char was consumable.
                                self.position = dot_checkpoint;
                                break;
                            }
                        }
                        _ => {
                            // Bare trailing dot — back out.
                            self.position = dot_checkpoint;
                            break;
                        }
                    }
                }
                Some('[') => {
                    let bracket_checkpoint = self.position;
                    self.position += 1; // consume '['
                    let digits_start = self.position;
                    self.consume_while(|ch| ch.is_ascii_digit());
                    if self.position == digits_start {
                        // No digits → not an indexed segment.
                        self.position = bracket_checkpoint;
                        break;
                    }
                    if self.peek_char() != Some(']') {
                        // Missing closing ']' → not a well-formed
                        // indexed segment; back out.
                        self.position = bracket_checkpoint;
                        break;
                    }
                    self.position += 1; // consume ']'
                }
                _ => break,
            }
        }
        Some(self.input[capture_start..self.position].to_string())
    }

    fn parse_number(&mut self) -> Option<String> {
        let start = self.position;
        self.consume_char_if('+');
        self.consume_char_if('-');
        let int_start = self.position;
        self.consume_while(|ch| ch.is_ascii_digit());
        let mut consumed_any = self.position > int_start;
        if self.consume_char_if('.') {
            let frac_start = self.position;
            self.consume_while(|ch| ch.is_ascii_digit());
            consumed_any |= self.position > frac_start;
        }
        if matches!(self.peek_char(), Some('e' | 'E')) {
            let checkpoint = self.position;
            self.position += 1;
            self.consume_char_if('+');
            self.consume_char_if('-');
            let exp_start = self.position;
            self.consume_while(|ch| ch.is_ascii_digit());
            if self.position == exp_start {
                self.position = checkpoint;
            } else {
                consumed_any = true;
            }
        }
        if !consumed_any {
            return None;
        }
        Some(self.input[start..self.position].to_string())
    }

    fn parse_identifier_like(&mut self) -> Option<String> {
        let start = self.position;
        let first = self.peek_char()?;
        if !(first.is_ascii_alphabetic() || first == '_') {
            return None;
        }
        self.position += first.len_utf8();
        self.consume_while(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        while self.consume_char_if('.') {
            let first = self.peek_char()?;
            if !(first.is_ascii_alphabetic() || first == '_') {
                return None;
            }
            self.position += first.len_utf8();
            self.consume_while(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        }
        Some(self.input[start..self.position].to_string())
    }

    fn skip_ws(&mut self) {
        self.consume_while(|ch| ch.is_whitespace());
    }

    fn consume_while<F>(&mut self, predicate: F)
    where
        F: Fn(char) -> bool,
    {
        while let Some(ch) = self.peek_char() {
            if !predicate(ch) {
                break;
            }
            self.position += ch.len_utf8();
        }
    }

    fn expect_char(&mut self, expected: char) -> Option<()> {
        if self.consume_char_if(expected) {
            Some(())
        } else {
            None
        }
    }

    fn consume_char_if(&mut self, expected: char) -> bool {
        match self.peek_char() {
            Some(ch) if ch == expected => {
                self.position += ch.len_utf8();
                true
            }
            _ => false,
        }
    }

    fn next_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.position += ch.len_utf8();
        Some(ch)
    }

    fn peek_char(&self) -> Option<char> {
        self.input[self.position..].chars().next()
    }
}

impl fmt::Display for UnifiedSemanticAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.pretty_print())
    }
}

/// What a bare word of an annotation stands for: `Some(Some(truth))` for the ten truth words, `Some(None)` for the five
/// words of no value, `None` for a name. `ENGINE-UNIVERSAL-SERVICES.150`: a directive's value and the body of a
/// `@predicate_def` both read their bare words here, so a word means the same in both.
pub(crate) fn bare_word_value(word: &str) -> Option<Option<bool>> {
    match word.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "enabled" | "active" => Some(Some(true)),
        "false" | "no" | "off" | "disabled" | "inactive" => Some(Some(false)),
        "null" | "nil" | "none" | "undefined" | "void" => Some(None),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ENGINE-UNIVERSAL-SERVICES.160`.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn a_token_and_an_annotation_string_read_every_escape_alike() {
        for escape in ["n", "r", "t", "f", "v", "\\", "'", "\"", "u{c}", "u{b}", "q"] {
            let body = format!("\\{escape}");
            let token = crate::ebnf_frontend::decode_quoted_literal_body(&body);
            let string = StructuredSemanticValueParser::new(&format!("\"{body}\"")).parse_root();
            assert_eq!(string, Some(UnifiedSemanticValue::String(token.clone())), "{body}");
        }
        assert_eq!(crate::ebnf_frontend::decode_quoted_literal_body("\\f\\v"), "\u{c}\u{b}");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.148`: the string value of an annotation names a character by its code point, as
    /// a quoted literal does. What is no such escape is read as it was: the backslash goes and the text stays.
    #[test]
    fn a_string_value_names_a_character_by_its_code_point() {
        let string = |payload: &str| match UnifiedSemanticAST::parse_structured_payload(payload) {
            Some(UnifiedSemanticValue::String(text)) => text,
            other => panic!("{payload}: not a string value: {other:?}"),
        };
        assert_eq!(string(r#""(?x)a\u{85}b""#), "(?x)a\u{85}b");
        assert_eq!(string(r#""a\u{1}b\u{10FFFF}c""#), "a\u{1}b\u{10FFFF}c");
        assert_eq!(string(r#"'\u{0}'"#), "\u{0}");
        assert_eq!(string(r#""\u{41}\u{00005A}""#), "AZ");
        for (payload, wanted) in [
            (r#""\u0041""#, "u0041"),
            (r#""\u{}""#, "u{}"),
            (r#""\u{110000}""#, "u{110000}"),
            (r#""\u{D800}""#, "u{D800}"),
            (r#""\u{1234567}""#, "u{1234567}"),
            (r#""\u{41""#, "u{41"),
            (r#""\u{4G}""#, "u{4G}"),
            (r#""a\nb\\u{41}\t\"""#, "a\nb\\u{41}\t\""),
        ] {
            assert_eq!(string(payload), wanted, "{payload}");
        }
    }

    #[test]
    fn bootstrap_semantic_never_errors_and_falls_back_to_raw() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed = UnifiedSemanticAST::parse_bootstrap("not a transform", &logger)
            .expect("bootstrap semantic parser should not error on unknown syntax");
        assert!(matches!(
            parsed,
            UnifiedSemanticAST::Raw { ref content } if content == "not a transform"
        ));
    }

    #[test]
    fn bootstrap_semantic_detects_transform_by_substring_markers() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed =
            UnifiedSemanticAST::parse_bootstrap("str::parse::<u32>().unwrap_or(0)", &logger)
                .expect("bootstrap semantic parser should detect known transform marker pattern");
        assert!(matches!(parsed, UnifiedSemanticAST::TransformExpr { .. }));
    }

    #[test]
    fn bootstrap_semantic_detection_is_marker_based_not_structural() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed =
            UnifiedSemanticAST::parse_bootstrap("x>().unwrap_or(0) ... ::parse::<u8>", &logger)
                .expect("bootstrap semantic parser only checks marker substrings");
        assert!(matches!(parsed, UnifiedSemanticAST::TransformExpr { .. }));
    }

    #[test]
    fn bootstrap_semantic_trims_outer_whitespace() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed = UnifiedSemanticAST::parse_bootstrap("   value   ", &logger)
            .expect("bootstrap semantic parser should trim outer whitespace");
        assert!(matches!(
            parsed,
            UnifiedSemanticAST::Structured { ref canonical, .. } if canonical == "value"
        ));
    }

    #[test]
    fn bootstrap_semantic_structures_simple_array_payload() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed = UnifiedSemanticAST::parse_bootstrap(" [9, $1, foo] ", &logger)
            .expect("bootstrap semantic parser should retain structured subset payloads");
        assert!(matches!(
            parsed,
            UnifiedSemanticAST::Structured { ref canonical, .. } if canonical == "[9, $1, foo]"
        ));
    }

    #[test]
    fn bootstrap_semantic_structures_object_payload_with_rule_reference() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed = UnifiedSemanticAST::parse_bootstrap(
            " { kind: type_name, name: $class_identifier } ",
            &logger,
        )
        .expect("bootstrap semantic parser should retain structured object payloads");
        assert!(matches!(
            parsed,
            UnifiedSemanticAST::Structured { ref canonical, .. }
                if canonical == "{ kind: type_name, name: $class_identifier }"
        ));
    }

    #[test]
    fn bootstrap_semantic_structures_single_quoted_and_dotted_identifier_payloads() {
        let logger = crate::test_runner::NoOpLogger;

        let single_quoted = UnifiedSemanticAST::parse_bootstrap(" 'scoped_name' ", &logger)
            .expect("bootstrap semantic parser should retain single-quoted strings");
        assert!(matches!(
            single_quoted,
            UnifiedSemanticAST::Structured { ref canonical, .. } if canonical == "'scoped_name'"
        ));

        let dotted_identifier = UnifiedSemanticAST::parse_bootstrap(" lhs.ready ", &logger)
            .expect("bootstrap semantic parser should retain dotted identifiers");
        assert!(matches!(
            dotted_identifier,
            UnifiedSemanticAST::Structured { ref canonical, .. } if canonical == "lhs.ready"
        ));
    }

    // `SV-EXH-PROOF.3.3.4.a.1` (PGEN-SV-EXH-PROOF-0026, 2026-05-20): the
    // bootstrap-mode `parse_rule_reference` accepts dotted property-access
    // chains (`$name.body`, `$1.body.subkey`, …). DURABLE GUARANTEE: depth
    // is structurally unbounded — the parse loop is a plain `while
    // peek_char() == Some('.')` with no max-iteration cap, the runtime
    // resolver's segment walk is iterative (`for segment in split('.')`),
    // and the EBNF surface uses regex `*` (strict-math unbounded). If a
    // future slice ever proposes a `MAX_REFERENCE_DEPTH` constant for
    // "safety" or perf, this test fires and forces an explicit leaf to
    // justify the cap or back off (the
    // `feedback_recursion_ceiling_must_bound_real_stack` discipline
    // applied to a non-stack resource).
    #[test]
    fn bootstrap_semantic_dotted_rule_reference_depth_is_structurally_unbounded() {
        let logger = crate::test_runner::NoOpLogger;

        // Depth 1, 2, 3 — sanity for the common cases the cleanup of the
        // `.3.3.4.a` `body: $4.body` workaround relies on.
        for shallow in [
            " { name: $a } ",
            " { name: $a.b } ",
            " { name: $a.b.c } ",
        ] {
            let parsed = UnifiedSemanticAST::parse_bootstrap(shallow, &logger)
                .expect("bootstrap parser should accept shallow dotted refs");
            assert!(
                matches!(parsed, UnifiedSemanticAST::Structured { .. }),
                "shallow dotted ref payload should parse as structured, got: {:?}",
                parsed
            );
        }

        // Deep depth — 64 segments. Picked to be far larger than any
        // realistic grammar's nesting (real-world grammars top out at
        // 3-4 dotted levels). If anyone caps the depth below 64 they have
        // to justify it; if anyone caps above 64 this test still fires
        // first to make them increase it.
        let mut deep_ref = String::from("$head");
        for i in 0..64 {
            deep_ref.push('.');
            deep_ref.push_str(&format!("seg{}", i));
        }
        let deep_payload = format!(" {{ name: {} }} ", deep_ref);
        let deep_parsed = UnifiedSemanticAST::parse_bootstrap(&deep_payload, &logger)
            .expect("bootstrap parser should accept 64-level dotted ref");
        match deep_parsed {
            UnifiedSemanticAST::Structured { value, .. } => {
                // Drill the structured object to assert the rule_reference
                // text retained the entire 64-segment chain verbatim.
                let UnifiedSemanticValue::Object(properties) = &value else {
                    panic!("expected object payload, got: {:?}", value);
                };
                let name_property = properties
                    .iter()
                    .find(|p| p.key == "name")
                    .expect("payload should have a 'name' property");
                let UnifiedSemanticValue::RuleReference(text) = &name_property.value else {
                    panic!(
                        "expected rule_reference value, got: {:?}",
                        name_property.value
                    );
                };
                // 1 head + 64 segments = 65 dot-separated parts.
                assert_eq!(
                    text.split('.').count(),
                    65,
                    "64-level dotted ref should retain all 65 dot-separated parts; got {} parts in {:?}",
                    text.split('.').count(),
                    text
                );
                assert!(
                    text.starts_with("head."),
                    "deep ref text should start with the head segment; got {:?}",
                    text
                );
                assert!(
                    text.ends_with(".seg63"),
                    "deep ref text should end with the last appended segment; got {:?}",
                    text
                );
            }
            other => panic!("expected Structured payload, got: {:?}", other),
        }

        // Trailing-bare-dot policy: `$a.` rolls back to before the `.`,
        // leaving the `.` for the surrounding parser to handle (today the
        // structured-payload parser then expects a `,` or `}` and fails
        // → falls back to Raw). The test pins the policy.
        let bare_dot_parsed = UnifiedSemanticAST::parse_bootstrap(" { name: $a. } ", &logger)
            .expect("bootstrap parser should never error on bare-trailing-dot input");
        assert!(
            matches!(bare_dot_parsed, UnifiedSemanticAST::Raw { .. }),
            "bare-trailing-dot should fall back to Raw, got: {:?}",
            bare_dot_parsed
        );
    }

    // `SV-EXH-PROOF.3.3.4.a.2` (PGEN-SV-EXH-PROOF-0027, 2026-05-20):
    // the bootstrap-mode `parse_rule_reference` accepts `[<digits>]`
    // indexed-access segments alongside dotted property-access chains
    // (`$items[0]`, `$1[0].name`, `$matrix[0][1]`, mixed
    // `$a.b[0].c[1].d.e[2]`). SAME DURABLE NO-DEPTH-LIMIT GUARANTEE as
    // `.3.3.4.a.1`: the parse loop is a plain `loop` with `match
    // peek_char()` arms for `.` and `[`, no max-iteration cap; the
    // runtime resolver walks segments iteratively; the EBNF surface
    // uses regex `*` (strict-math unbounded). If a future slice ever
    // proposes a `MAX_REFERENCE_DEPTH` constant for "safety" or perf,
    // this test fires and forces an explicit leaf to justify the cap
    // or back off.
    #[test]
    fn bootstrap_semantic_indexed_rule_reference_depth_is_structurally_unbounded() {
        let logger = crate::test_runner::NoOpLogger;

        // Sanity for the canonical use cases: pure-indexed, mixed, and
        // the head-positional-with-indexed-tail form.
        for shallow in [
            " { name: $items[0] } ",
            " { name: $items[0].name } ",
            " { name: $matrix[0][1] } ",
            " { name: $1[0].body } ",
            " { name: $a.b[0].c[1].d } ",
        ] {
            let parsed = UnifiedSemanticAST::parse_bootstrap(shallow, &logger)
                .expect("bootstrap parser should accept shallow mixed dotted+indexed refs");
            assert!(
                matches!(parsed, UnifiedSemanticAST::Structured { .. }),
                "shallow mixed ref payload should parse as structured, got: {:?}",
                parsed
            );
        }

        // Deep depth — 32 mixed `.<ident>` + 32 `[N]` segments (64
        // total). Picked to be far larger than any realistic grammar's
        // nesting. The chain alternates so we exercise both lexer
        // branches end-to-end.
        let mut deep_ref = String::from("$head");
        for i in 0..32 {
            deep_ref.push('.');
            deep_ref.push_str(&format!("seg{}", i));
            deep_ref.push('[');
            deep_ref.push_str(&format!("{}", i));
            deep_ref.push(']');
        }
        let deep_payload = format!(" {{ name: {} }} ", deep_ref);
        let deep_parsed = UnifiedSemanticAST::parse_bootstrap(&deep_payload, &logger)
            .expect("bootstrap parser should accept 64-segment mixed dotted+indexed ref");
        match deep_parsed {
            UnifiedSemanticAST::Structured { value, .. } => {
                let UnifiedSemanticValue::Object(properties) = &value else {
                    panic!("expected object payload, got: {:?}", value);
                };
                let name_property = properties
                    .iter()
                    .find(|p| p.key == "name")
                    .expect("payload should have a 'name' property");
                let UnifiedSemanticValue::RuleReference(text) = &name_property.value else {
                    panic!(
                        "expected rule_reference value, got: {:?}",
                        name_property.value
                    );
                };
                // head + (32 dotted segments) + (32 indexed segments) = 65 components in the text.
                // Verify both kinds of segments are retained verbatim.
                assert!(
                    text.starts_with("head."),
                    "deep ref text should start with the head segment; got {:?}",
                    text
                );
                assert!(
                    text.ends_with("[31]"),
                    "deep ref text should end with the last appended indexed segment; got {:?}",
                    text
                );
                // Count the dotted segments by splitting on '.'.
                // 33 parts: head + 32 `seg<i>[<i>]` pairs.
                assert_eq!(
                    text.split('.').count(),
                    33,
                    "64-segment mixed ref should retain all 33 dot-separated chunks; got {} in {:?}",
                    text.split('.').count(),
                    text
                );
                // Count the indexed segments by occurrences of '['.
                assert_eq!(
                    text.matches('[').count(),
                    32,
                    "64-segment mixed ref should retain all 32 bracketed segments; got {} in {:?}",
                    text.matches('[').count(),
                    text
                );
            }
            other => panic!("expected Structured payload, got: {:?}", other),
        }

        // Strict-bracket policy: malformed bracket forms roll back to
        // before the bracket. `$a[abc]` → only `$a` consumed; `$a[`
        // → only `$a` consumed; `$a[0` → only `$a` consumed. The
        // surrounding parser then errors / falls back to Raw on the
        // leftover content. Test pins this policy across all three
        // shapes.
        for bad_input in [
            " { name: $a[abc] } ",
            " { name: $a[ } ",
            " { name: $a[0 } ",
        ] {
            let bad_parsed = UnifiedSemanticAST::parse_bootstrap(bad_input, &logger)
                .expect("bootstrap parser should never error on malformed bracket forms");
            assert!(
                matches!(bad_parsed, UnifiedSemanticAST::Raw { .. }),
                "malformed bracket input should fall back to Raw, got: {:?} for {:?}",
                bad_parsed,
                bad_input
            );
        }
    }

    #[test]
    fn bootstrap_semantic_invalid_structured_prefix_falls_back_to_raw() {
        let logger = crate::test_runner::NoOpLogger;
        let parsed = UnifiedSemanticAST::parse_bootstrap("{ kind: }", &logger)
            .expect("bootstrap semantic parser should never error on invalid structured syntax");
        assert!(matches!(
            parsed,
            UnifiedSemanticAST::Raw { ref content } if content == "{ kind: }"
        ));
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_semantic_tree_to_ast_supports_transform_and_named_raw() {
        use crate::generated_parsers::semantic_annotation::Semantic_annotationParser;

        let logger = crate::test_runner::NoOpLogger;
        let transform_input = "@transform: $1";
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut transform_parser = Semantic_annotationParser::new(
            transform_input,
            &node_arena,
            Box::new(crate::NoOpLogger),
        );
        let transform_tree = transform_parser
            .parse_full_semantic_annotation()
            .expect("generated parser should parse transform sample");
        let transform_ast = UnifiedSemanticAST::parse_generated_semantic_annotation(
            transform_input,
            &transform_tree,
            &logger,
        )
        .expect("generated tree -> semantic ast should succeed for transform");
        assert!(matches!(
            transform_ast,
            UnifiedSemanticAST::TransformExpr { ref expression }
                if expression == "$1"
        ));

        let raw_input = "@priority: [9, 1]";
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut raw_parser =
            Semantic_annotationParser::new(raw_input, &node_arena, Box::new(crate::NoOpLogger));
        let raw_tree = raw_parser
            .parse_full_semantic_annotation()
            .expect("generated parser should parse non-transform sample");
        let raw_ast =
            UnifiedSemanticAST::parse_generated_semantic_annotation(raw_input, &raw_tree, &logger)
                .expect("generated tree -> semantic ast should succeed for named raw");
        assert!(matches!(
            raw_ast,
            UnifiedSemanticAST::Structured { ref canonical, .. } if canonical == "[9, 1]"
        ));
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_semantic_tree_to_entry_returns_name_and_payload_ast() {
        use crate::generated_parsers::semantic_annotation::Semantic_annotationParser;

        let logger = crate::test_runner::NoOpLogger;
        let input = "@priority: [9, 1]";
        let node_arena = crate::ast_pipeline::NodeArena::new();
        let mut parser =
            Semantic_annotationParser::new(input, &node_arena, Box::new(crate::NoOpLogger));
        let parse_tree = parser
            .parse_full_semantic_annotation()
            .expect("generated parser should parse sample");
        let (name, ast) = UnifiedSemanticAST::parse_generated_semantic_annotation_entry(
            input,
            &parse_tree,
            &logger,
        )
        .expect("generated tree -> semantic entry should succeed");
        assert_eq!(name, "priority");
        assert!(matches!(
            ast,
            UnifiedSemanticAST::Structured { ref canonical, .. } if canonical == "[9, 1]"
        ));
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn generated_semantic_tree_to_ast_matches_expected_pass_semantic_corpus_contract() {
        use crate::generated_parsers::semantic_annotation::Semantic_annotationParser;
        use crate::test_runner::round_trip_tests::RoundTripTestRunner;

        fn expectation_is_pass(expectation: &str) -> bool {
            !matches!(
                expectation.trim().to_ascii_lowercase().as_str(),
                "fail" | "expected_fail" | "skip"
            )
        }

        fn is_semantic_parser_type(parser_type: &str) -> bool {
            matches!(
                parser_type.trim().to_ascii_lowercase().as_str(),
                "semantic" | "semantic_annotation" | "semantic_annotations"
            )
        }

        fn ast_payload(ast: &UnifiedSemanticAST) -> &str {
            ast.payload_text()
        }

        let logger = crate::test_runner::NoOpLogger;
        let suites = RoundTripTestRunner::new()
            .discover_test_suites()
            .expect("semantic corpus suites should load");

        let mut checked = 0usize;
        let mut bootstrap_comparable_checked = 0usize;
        for suite in suites {
            for test in suite.tests {
                if test.skip || !is_semantic_parser_type(&test.parser_type) {
                    continue;
                }
                if !expectation_is_pass(&test.expectations.generated_parser) {
                    continue;
                }

                let node_arena = crate::ast_pipeline::NodeArena::new();
                let mut parser = Semantic_annotationParser::new(
                    &test.input,
                    &node_arena,
                    Box::new(crate::NoOpLogger),
                );
                let parse_tree = parser.parse_full_semantic_annotation().unwrap_or_else(|err| {
                    panic!(
                        "generated parser should parse semantic corpus case '{} / {}' (input='{}'): {}",
                        suite.name, test.name, test.input, err
                    )
                });
                let direct_ast = UnifiedSemanticAST::parse_generated_semantic_annotation(
                    &test.input,
                    &parse_tree,
                    &logger,
                )
                .unwrap_or_else(|err| {
                    panic!(
                        "generated semantic tree -> ast should succeed for '{} / {}' (input='{}'): {}",
                        suite.name, test.name, test.input, err
                    )
                });
                let (name, entry_ast) = UnifiedSemanticAST::parse_generated_semantic_annotation_entry(
                    &test.input,
                    &parse_tree,
                    &logger,
                )
                .unwrap_or_else(|err| {
                    panic!(
                        "generated semantic tree -> entry should succeed for '{} / {}' (input='{}'): {}",
                        suite.name, test.name, test.input, err
                    )
                });

                assert_eq!(
                    direct_ast, entry_ast,
                    "entry and direct semantic AST conversion mismatch for '{} / {}' (input='{}')",
                    suite.name, test.name, test.input
                );
                if name == "transform" {
                    assert!(
                        matches!(entry_ast, UnifiedSemanticAST::TransformExpr { .. }),
                        "transform directive should convert to TransformExpr for '{} / {}' (input='{}')",
                        suite.name,
                        test.name,
                        test.input
                    );
                } else {
                    assert!(
                        !matches!(entry_ast, UnifiedSemanticAST::TransformExpr { .. }),
                        "non-transform directive should not convert to TransformExpr for '{} / {}' (input='{}')",
                        suite.name,
                        test.name,
                        test.input
                    );
                }

                let payload = ast_payload(&entry_ast).to_string();
                let canonical = format!("@{}: {}", name, payload);
                let node_arena = crate::ast_pipeline::NodeArena::new();
                let mut canonical_parser = Semantic_annotationParser::new(
                    &canonical,
                    &node_arena,
                    Box::new(crate::NoOpLogger),
                );
                let canonical_tree = canonical_parser
                    .parse_full_semantic_annotation()
                    .unwrap_or_else(|err| {
                        panic!(
                            "canonical semantic annotation should parse for '{} / {}' (canonical='{}'): {}",
                            suite.name, test.name, canonical, err
                        )
                    });
                let (canonical_name, canonical_ast) =
                    UnifiedSemanticAST::parse_generated_semantic_annotation_entry(
                        &canonical,
                        &canonical_tree,
                        &logger,
                    )
                    .unwrap_or_else(|err| {
                        panic!(
                            "canonical semantic tree -> entry should succeed for '{} / {}' (canonical='{}'): {}",
                            suite.name, test.name, canonical, err
                        )
                    });
                assert_eq!(
                    canonical_name, name,
                    "canonical semantic name changed for '{} / {}' (canonical='{}')",
                    suite.name, test.name, canonical
                );
                assert_eq!(
                    canonical_ast, entry_ast,
                    "canonical semantic AST changed for '{} / {}' (canonical='{}')",
                    suite.name, test.name, canonical
                );

                if expectation_is_pass(&test.expectations.bootstrap_parser) && name != "transform" {
                    let bootstrap_ast = UnifiedSemanticAST::parse_bootstrap(&payload, &logger)
                        .unwrap_or_else(|err| {
                            panic!(
                                "bootstrap parser should parse comparable semantic payload for '{} / {}' (payload='{}'): {}",
                                suite.name, test.name, payload, err
                            )
                        });
                    assert_eq!(
                        entry_ast, bootstrap_ast,
                        "generated/bootstrap payload AST mismatch for semantic corpus case '{} / {}' (payload='{}')",
                        suite.name, test.name, payload
                    );
                    bootstrap_comparable_checked += 1;
                }

                checked += 1;
            }
        }

        assert!(
            checked > 0,
            "expected at least one generated-pass semantic corpus case"
        );
        assert!(
            bootstrap_comparable_checked > 0,
            "expected at least one bootstrap-comparable semantic corpus case"
        );
    }
}
