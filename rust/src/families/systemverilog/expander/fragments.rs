//! `SVPP-EXPANSION.9.3`(a) — the FRAGMENT RENDERER: a `define`'s shaped `body.fragments` (svpp
//! `1.0.9`, schema `7`: twelve kinds) joined back into the macro TEXT the engine consumes.
//!
//! What the carrier holds, per kind (measured on the released grammar, 2026-10-21):
//! - `text`, `macro_reference`, `directive` carry `body: [trivia, "…"]` — the trivia before the
//!   run (spaces, tabs, block comments, as strings) and the run itself; both are rendered.
//! - `line_continuation`, `token_paste`, `stringize`, `escaped_quote`, `lparen`, `rparen`,
//!   `comma`, `question`, `colon` carry NO body: the grammar's `macro_trivia` before them is
//!   dropped by the shaped value, and so is the flavour of a continuation's newline (`\n` /
//!   `\r\n`). They are rendered as the characters the stage's scanner yields for them: a
//!   continuation as the newline the scanner substitutes (or nothing inside a string literal under
//!   IEEE 1800-2023 §22.5.1 — the same `macro_text_leaves_string_open` test the stage applies), the
//!   rest as their own spelling.
//!
//! So the renderer is EXACT where no trivia precedes a bodiless fragment, and short of the bytes
//! where one does. That gap is a carrier fact, not a reading: `.9.3`(a)'s measurement harness
//! counts it over every corpus `define` (`harness::measure_corpus`), and closing it is a field on
//! the fragment (additive, schema `7` → `8`) that rides svpp's own release — not this slice.

use super::super::preprocessor::macro_text_leaves_string_open;
use crate::ast_pipeline::PgenValue;

/// Render `fragments` (the shaped array under `body.fragments`) into macro text. `lrm_2023`
/// selects the 1800-2023 reading of a backslash-newline inside a string literal.
///
/// Measured 2026-10-21 (`.9.3`(a), question 2): the carrier drops the trivia before a bodiless
/// fragment on 2,014 of 5,385 corpus defines, so the ENGINE reads macro text from the item's bytes
/// and this renderer is the measurement's instrument (`harness::measure_corpus`) until the carrier
/// carries that trivia — hence not dead, not yet live.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_fragments(fragments: &[PgenValue<'_>], lrm_2023: bool) -> String {
    let mut out = String::new();
    for fragment in fragments {
        let kind = field(fragment, "kind").and_then(as_str).unwrap_or("");
        match kind {
            "text" | "macro_reference" | "directive" => {
                if let Some(body) = field(fragment, "body") {
                    render_value(body, &mut out);
                }
            }
            "line_continuation" => {
                let joiner = if lrm_2023 && macro_text_leaves_string_open(&out) { "" } else { "\n" };
                out.push_str(joiner);
            }
            "token_paste" => out.push_str("``"),
            "stringize" => out.push_str("`\""),
            "escaped_quote" => out.push_str("`\\`\""),
            "lparen" => out.push('('),
            "rparen" => out.push(')'),
            "comma" => out.push(','),
            "question" => out.push('?'),
            "colon" => out.push(':'),
            _ => {
                // an unknown kind is a carrier the renderer was not written for: render what it
                // carries rather than drop it silently, so a diff names the place
                if let Some(body) = field(fragment, "body") {
                    render_value(body, &mut out);
                }
            }
        }
    }
    out
}

/// Append every string a shaped value holds, in order: a string itself, an array its elements
/// (the `[trivia, text]` envelopes and the `[[…], "="]` of a formal's default), an object its
/// values. Numbers, booleans and nulls render nothing.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_value(value: &PgenValue<'_>, out: &mut String) {
    match value {
        PgenValue::Str(text) => out.push_str(text),
        PgenValue::Array(items) => {
            for item in items.iter() {
                render_value(item, out);
            }
        }
        PgenValue::Object(pairs) => {
            for (_, item) in pairs.iter() {
                render_value(item, out);
            }
        }
        PgenValue::Null | PgenValue::Bool(_) | PgenValue::Int(_) | PgenValue::UInt(_) | PgenValue::Float(_) => {}
    }
}

/// The `key` member of a shaped object, when the value is one and has it.
pub(crate) fn field<'a, 'input>(value: &'a PgenValue<'input>, key: &str) -> Option<&'a PgenValue<'input>> {
    match value {
        PgenValue::Object(pairs) => pairs.iter().find(|(name, _)| *name == key).map(|(_, item)| item),
        _ => None,
    }
}

pub(crate) fn as_str<'input>(value: &PgenValue<'input>) -> Option<&'input str> {
    match value {
        PgenValue::Str(text) => Some(text),
        _ => None,
    }
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn as_array<'input>(value: &PgenValue<'input>) -> Option<&'input [PgenValue<'input>]> {
    match value {
        PgenValue::Array(items) => Some(items),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast_pipeline::NodeArena;

    /// A shaped value from its JSON spelling — the carrier's own form, so a test reads like the
    /// probe's dump.
    fn shaped<'a>(arena: &'a NodeArena<'a>, json: &str) -> PgenValue<'a> {
        let value: serde_json::Value = serde_json::from_str(json).expect("test JSON");
        PgenValue::from_serde(&value, arena)
    }

    fn render(json: &str, lrm_2023: bool) -> String {
        let arena = NodeArena::new();
        let value = shaped(&arena, json);
        let fragments = as_array(&value).expect("an array of fragments");
        render_fragments(fragments, lrm_2023)
    }

    // ── RED-first: every one of the twelve kinds renders as the scanner would read it ─────────

    #[test]
    fn a_text_fragment_renders_its_trivia_and_its_run() {
        assert_eq!(render(r#"[{"kind":"text","body":[[" "],"x + 1"]}]"#, false), " x + 1");
        assert_eq!(
            render(r#"[{"kind":"text","body":[["/* c */"," "],"logic q;"]}]"#, false),
            "/* c */ logic q;"
        );
    }

    #[test]
    fn a_macro_reference_and_a_directive_word_keep_their_backtick() {
        assert_eq!(
            render(r#"[{"kind":"text","body":[[" "],"a "]},{"kind":"macro_reference","body":[[],"`B"]}]"#, false),
            " a `B"
        );
        assert_eq!(render(r#"[{"kind":"directive","body":[[" "],"`ifdef"]}]"#, false), " `ifdef");
    }

    #[test]
    fn a_continuation_is_the_newline_the_scanner_substitutes() {
        let json = r#"[{"kind":"text","body":[[" "],"x + "]},{"kind":"line_continuation"},{"kind":"text","body":[[" "],"y"]}]"#;
        assert_eq!(render(json, false), " x + \n y");
        assert_eq!(render(json, true), " x + \n y", "outside a string the 2023 reading is the same");
    }

    #[test]
    fn a_continuation_inside_a_string_vanishes_under_1800_2023_only() {
        // IEEE 1800-2023 §22.5.1: inside a string literal both the backslash and the newline are
        // omitted; 1800-2017 has no such sentence.
        let json = r#"[{"kind":"text","body":[[" "],"\"ab"]},{"kind":"line_continuation"},{"kind":"text","body":[[],"cd\""]}]"#;
        assert_eq!(render(json, true), " \"abcd\"");
        assert_eq!(render(json, false), " \"ab\ncd\"");
    }

    #[test]
    fn the_bodiless_kinds_render_their_own_spelling() {
        let json = r#"[{"kind":"lparen"},{"kind":"text","body":[[],"a"]},{"kind":"comma"},{"kind":"text","body":[[" "],"b"]},{"kind":"rparen"},{"kind":"question"},{"kind":"colon"}]"#;
        assert_eq!(render(json, false), "(a, b)?:");
        let json = r#"[{"kind":"stringize"},{"kind":"text","body":[[],"v="]},{"kind":"token_paste"},{"kind":"text","body":[[],"x"]},{"kind":"escaped_quote"}]"#;
        assert_eq!(render(json, false), "`\"v=``x`\\`\"");
    }

    #[test]
    fn an_empty_body_renders_empty_and_an_unknown_kind_renders_what_it_carries() {
        assert_eq!(render("[]", false), "");
        assert_eq!(render(r#"[{"kind":"future","body":[[],"kept"]}]"#, false), "kept");
    }

    // ── the carrier's measured gap, pinned as a fact: trivia before a bodiless fragment is gone ─

    #[test]
    fn trivia_before_a_bodiless_fragment_is_not_in_the_carrier() {
        // The source `(/*c*/)` parses to lparen, rparen — the comment sat in the rparen's
        // `macro_trivia`, which the shaped value drops. The renderer cannot restore what the
        // carrier never held; the harness counts how often the corpus does this.
        assert_eq!(render(r#"[{"kind":"lparen"},{"kind":"rparen"}]"#, false), "()");
    }
}
