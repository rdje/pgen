//! Which encodings a file in the grammar's language may have, as the grammar declares them (`JSON-RFC8259.6`).
//!
//! The reader of source files ([`crate::source_text`]) tries several encodings, because hardware sources come in several. A
//! language that has one says so:
//!
//! ```text
//! @source_encoding: ["utf_8"]
//! ```
//!
//! The list names the steps of the reader that the language allows. `utf_8` is every language's and has to be in it.
//! `utf_8_bom`: a UTF-8 byte order mark in front is taken away. `utf_16`: a file that begins with a UTF-16 byte order mark is
//! transcoded. `iso_8859_1`: bytes that are no UTF-8 are read one by one. A step that is not in the list is not tried: the
//! byte order mark stays a character of the text, for the grammar to accept or refuse, and bytes that are no UTF-8 are refused
//! with the place of the first one. A grammar without the directive has all four.
//!
//! The directive speaks of FILES. A host that hands a parser a string has decoded it already.

use super::{Annotations, UnifiedSemanticAST, UnifiedSemanticValue};
use crate::source_text::SourceEncodings;

/// The normalized directive name recognized by [`compile_source_encoding`].
pub const SOURCE_ENCODING_DIRECTIVE_NAME: &str = "source_encoding";

/// The steps a grammar declares; `None` when it declares none. Declared twice with different lists is an error.
pub fn compile_source_encoding(annotations: &Annotations) -> Result<Option<SourceEncodings>, String> {
    let mut declared: Option<SourceEncodings> = None;
    let rule_level = annotations.semantic_annotations.iter().flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        if !annotation.name().is_some_and(|name| name.trim().eq_ignore_ascii_case(SOURCE_ENCODING_DIRECTIVE_NAME)) {
            continue;
        }
        let parsed = parse_source_encoding_payload(annotation.ast())?;
        if declared.is_some_and(|prior| prior != parsed) {
            return Err(format!(
                "@{SOURCE_ENCODING_DIRECTIVE_NAME}: declared more than once with different lists. Declare the encodings of the language's files once."
            ));
        }
        declared = Some(parsed);
    }
    Ok(declared)
}

/// Parses one `@source_encoding:` payload. `pub(crate)` so the annotation validator lints the payload through the SAME parser
/// that codegen compiles it with.
pub(crate) fn parse_source_encoding_payload(ast: &UnifiedSemanticAST) -> Result<SourceEncodings, String> {
    let Some(UnifiedSemanticValue::Array(items)) = ast.structured_value() else {
        return Err(format!(
            "@{SOURCE_ENCODING_DIRECTIVE_NAME}: expects the list of the encodings a file of the language may have, e.g. [\"utf_8\"]."
        ));
    };
    let mut names = Vec::with_capacity(items.len());
    for item in items {
        match item {
            UnifiedSemanticValue::String(name) | UnifiedSemanticValue::Identifier(name) => names.push(name.as_str()),
            other => return Err(format!("@{SOURCE_ENCODING_DIRECTIVE_NAME}: an encoding is a name, not {other:?}.")),
        }
    }
    SourceEncodings::from_names(&names).map_err(|err| format!("@{SOURCE_ENCODING_DIRECTIVE_NAME}: {err}"))
}
