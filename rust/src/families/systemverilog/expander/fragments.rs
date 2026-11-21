//! `SVPP-EXPANSION.9.3`(a) — the FRAGMENT RENDERER: a `define`'s shaped `body.fragments` (svpp
//! `1.0.9`, schema `7`: twelve kinds) joined back into the macro TEXT the engine consumes.
//!
//! What the carrier holds, per kind (schema `8`, svpp `1.0.11`): every fragment carries `body: [trivia, "…"]`,
//! the trivia before it (spaces, tabs, block comments, as strings) and its spelling. Through schema `7` nine kinds
//! carried no body and the trivia before them was dropped (measured 2026-10-21: 2,014 of the corpus's 5,385
//! defines; `SV-CORPUS-GRAD.13c.2v.22` finding 4). A continuation is rendered as the newline the stage's
//! scanner substitutes (or nothing inside a string literal under IEEE 1800-2023 §22.5.1 — the same
//! `macro_text_leaves_string_open` test the stage applies), after its trivia.

use super::super::preprocessor::{macro_text_leaves_string_open, Lex};
use crate::ast_pipeline::PgenValue;

/// Render `fragments` (the shaped array under `body.fragments`) into macro text. `lrm_2023`
/// selects the 1800-2023 reading of a backslash-newline inside a string literal.
///
/// The ENGINE reads macro text from the item's bytes; this renderer is the measurement's instrument
/// (`harness::measure_corpus`), which holds it against the scanner over every corpus `define`.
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
                // the trivia before the backslash, then what the scanner substitutes for the backslash-newline
                if let Some(trivia) = field(fragment, "body").and_then(as_array).and_then(|parts| parts.first()) {
                    render_value(trivia, &mut out);
                }
                let joiner = if lrm_2023 && macro_text_leaves_string_open(&out, Lex::SV2023) { "" } else { "\n" };
                out.push_str(joiner);
            }
            // every other kind carries `[trivia, spelling]` (schema 8); an unknown kind is rendered too
            // rather than dropped silently, so a diff names the place
            _ => {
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
        let json = r#"[{"kind":"lparen","body":[[],"("]},{"kind":"text","body":[[],"a"]},{"kind":"comma","body":[[],","]},{"kind":"text","body":[[" "],"b"]},{"kind":"rparen","body":[[],")"]},{"kind":"question","body":[[],"?"]},{"kind":"colon","body":[[],":"]}]"#;
        assert_eq!(render(json, false), "(a, b)?:");
        let json = r#"[{"kind":"stringize","body":[[],"`\""]},{"kind":"text","body":[[],"v="]},{"kind":"token_paste","body":[[],"``"]},{"kind":"text","body":[[],"x"]},{"kind":"escaped_quote","body":[[],"`\\`\""]}]"#;
        assert_eq!(render(json, false), "`\"v=``x`\\`\"");
    }

    #[test]
    fn an_empty_body_renders_empty_and_an_unknown_kind_renders_what_it_carries() {
        assert_eq!(render("[]", false), "");
        assert_eq!(render(r#"[{"kind":"future","body":[[],"kept"]}]"#, false), "kept");
    }

    // ── the carrier's former gap, closed by schema `8`: the trivia before every fragment is held ─

    #[test]
    fn trivia_before_every_fragment_is_in_the_carrier() {
        // The source `(/*c*/)` parses to lparen, rparen, the comment in the rparen's `macro_trivia`.
        assert_eq!(render(r#"[{"kind":"lparen","body":[[],"("]},{"kind":"rparen","body":[["/*c*/"],")"]}]"#, false), "(/*c*/)");
        // a continuation renders its trivia and the scanner's newline, never its own backslash
        assert_eq!(render(r#"[{"kind":"text","body":[[],"a"]},{"kind":"line_continuation","body":[[" "],"\\\n"]},{"kind":"text","body":[[],"b"]}]"#, false), "a \nb");
    }
}
