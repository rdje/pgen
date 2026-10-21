//! `SVPP-EXPANSION.9.3`(a) — the walk over the svpp tree (behind the generated parser).
//!
//! The items are parsed one at a time by driving the generated `parse_pp_item` ([`parse_items`]):
//! the node each call returns carries its own span, so `content[span]` is the item's exact text —
//! what the stage's loop saw as its raw line(s), terminator included — while the shaped `body`
//! gives the words the engine needs (the kind, a macro's name). Every item kind this sub-slice
//! does not read is refused by name ([`deferred`]) with the sub-slice that brings it.

use super::super::keyword_versions::version_for_profile;
use super::super::preprocessor::{
    MacroRedefinitionPolicy, PreprocessorEventKind, PreprocessorState, RefusalKind, RefusalSite,
    contains_line_start_backtick, define_leaves_block_comment_open, expand_builtin_macro,
    expand_directive_argument, expand_macros_in_text, has_unclosed_function_macro_invocation,
    line_has_continuation, macro_text_leaves_string_open, parse_define_directive,
    parse_directive_line, parse_macro_name_token, protect_pragma_has_keyword, reads_1800_2023,
    split_lines_preserve_terminator, strip_line_continuation,
};
use super::fragments::{as_str, field};
use super::refusal;
use crate::ast_pipeline::{NodeArena, ParseContent, PgenValue, runtime_logger_box};
use crate::generated_parsers::systemverilog_preprocessor::SystemverilogPreprocessorParser;
use anyhow::{Context, Result};
use std::ops::Range;
use std::path::Path;

/// One top-level `pp_item`: where its bytes sit in the content, its kind, its shaped body.
pub(super) struct Item<'input> {
    pub range: Range<usize>,
    pub kind: &'input str,
    /// Read by the measurement instruments only: the walk takes every byte it emits from `range`
    /// (question 1's answer) and the words it needs from the directive line itself.
    #[cfg_attr(not(test), allow(dead_code))]
    pub body: Option<PgenValue<'input>>,
}

/// Why the grammar did not tile the content into items.
#[derive(Debug)]
pub(super) struct ParseFailure {
    /// Where the tiling stopped (the end of the last item read).
    pub at: usize,
    /// The furthest byte the parser reached.
    pub furthest: usize,
    pub message: String,
}

/// The svpp grammar's profile for the stage's parse profile: the alias resolved, an unknown
/// spelling refused by name (the stage reads an unknown profile as 1800-2017; this reader does
/// not guess).
pub(super) fn svpp_profile(parse_profile: Option<&str>) -> Result<&'static str, String> {
    let raw = parse_profile.unwrap_or(SystemverilogPreprocessorParser::DEFAULT_GRAMMAR_PROFILE);
    let canonical = SystemverilogPreprocessorParser::resolve_grammar_profile_alias(raw);
    SystemverilogPreprocessorParser::GRAMMAR_PROFILES
        .iter()
        .copied()
        .find(|known| known.eq_ignore_ascii_case(canonical))
        .ok_or_else(|| raw.to_string())
}

/// Parse `content` into its top-level items, each with its span, by driving `parse_pp_item`
/// until the content is tiled. A gap, an empty item or a rejected item is a [`ParseFailure`].
pub(super) fn parse_items<'input>(
    content: &'input str,
    arena: &'input NodeArena<'input>,
    profile: &str,
) -> Result<Vec<Item<'input>>, ParseFailure> {
    let mut parser =
        SystemverilogPreprocessorParser::new(content, arena, runtime_logger_box("svpp.expander"));
    parser.set_grammar_profile(Some(profile));
    let mut items = Vec::new();
    let mut at = 0usize;
    while at < content.len() {
        match parser.parse_pp_item() {
            Ok(node) => {
                let start = node.span.start as usize;
                let end = node.span.end as usize;
                if start != at || end <= start {
                    return Err(ParseFailure {
                        at,
                        furthest: parser.furthest_position(),
                        message: format!(
                            "pp_item spans {}..{}, which does not continue the tiling at {}",
                            start, end, at
                        ),
                    });
                }
                let ParseContent::Shaped(value) = node.content else {
                    return Err(ParseFailure {
                        at,
                        furthest: parser.furthest_position(),
                        message: "pp_item yielded no shaped value".to_string(),
                    });
                };
                let kind = field(&value, "kind").and_then(as_str).unwrap_or("");
                let body = field(&value, "body").cloned();
                items.push(Item {
                    range: start..end,
                    kind,
                    body,
                });
                at = end;
            }
            Err(err) => {
                // the grammar's entry rule accepts trailing LAYOUT — white space and comments
                // after the last item, with no terminator (the engine's end-of-input skipper
                // runs before its full-consumption check); measured 2026-10-21: 16 of the
                // corpus's 16,336 files end in a comment without a newline. The remainder is one
                // more text run, emitted as the stage emits a last unterminated line.
                if trailing_layout(&content[at..]) {
                    items.push(Item {
                        range: at..content.len(),
                        kind: "non_directive_line",
                        body: None,
                    });
                    at = content.len();
                    break;
                }
                return Err(ParseFailure {
                    at,
                    furthest: parser.furthest_position(),
                    message: err.to_string(),
                });
            }
        }
    }
    debug_assert_eq!(at, content.len());
    Ok(items)
}

/// Is `rest` layout only — white space, `//` comments and `/* */` comments — as the generated
/// entry rule's end-of-input skipper reads it?
pub(super) fn trailing_layout(rest: &str) -> bool {
    let bytes = rest.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\r' | b'\n' | 0x0c => i += 1,
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' && bytes[i] != b'\r' {
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let Some(close) = rest[i + 2..].find("*/") else { return false };
                i += 2 + close + 2;
            }
            _ => return false,
        }
    }
    true
}

/// 1-based physical line numbers by byte offset.
pub(super) struct Lines {
    starts: Vec<usize>,
}

impl Lines {
    pub(super) fn new(content: &str) -> Self {
        let mut starts = vec![0usize];
        starts.extend(content.match_indices('\n').map(|(at, _)| at + 1));
        Self { starts }
    }

    pub(super) fn line_of(&self, offset: usize) -> usize {
        self.starts.partition_point(|&start| start <= offset)
    }

    pub(super) fn column_of(&self, offset: usize) -> usize {
        let line = self.line_of(offset);
        offset - self.starts[line - 1] + 1
    }
}

/// The stage's reading of a `define`'s physical lines as ONE line: a backslash-newline becomes
/// the newline the scanner substitutes (nothing inside a string literal under 1800-2023), and a
/// newline the directive carries across without a backslash — inside a formal list, or inside a
/// block comment under 1800-2023 — becomes a plain `\n`. The last line keeps its terminator.
pub(super) fn join_physical_lines(text: &str, lrm_2023: bool) -> String {
    let lines = split_lines_preserve_terminator(text);
    let last = lines.len().saturating_sub(1);
    let mut joined = String::with_capacity(text.len());
    for (index, line) in lines.iter().enumerate() {
        if index == last {
            joined.push_str(line);
            break;
        }
        if line_has_continuation(line) {
            joined.push_str(strip_line_continuation(line));
            if !(lrm_2023 && macro_text_leaves_string_open(&joined)) {
                joined.push('\n');
            }
        } else {
            joined.push_str(line.trim_end_matches(['\r', '\n']));
            joined.push('\n');
        }
    }
    joined
}

/// A kind this sub-slice does not read: refused by name, with the sub-slice that brings it.
fn deferred(file_path: &Path, line_no: usize, kind: &str, slice: &str) -> anyhow::Error {
    refusal(
        RefusalKind::Other,
        Some(file_path),
        Some(line_no),
        format!(
            "expander=tree does not read `{}` items before SVPP-EXPANSION.9.3{} — {}:{} holds \
             one; expander=stage (the default) reads it",
            kind,
            slice,
            file_path.display(),
            line_no
        ),
    )
}

/// The stage's passthrough of a directive line: expanded, one event with `detail`, one chunk.
fn passthrough(
    state: &mut PreprocessorState,
    raw: &str,
    file_path: &Path,
    line_no: usize,
    detail: String,
) -> Result<()> {
    let expanded = expand_macros_in_text(
        raw,
        &state.macros,
        0,
        &mut state.events,
        file_path,
        line_no,
        &mut Vec::new(),
        None,
        state.config.plain_string_substitution,
    )?;
    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, line_no, true, detail);
    state.append_output_chunk(&expanded, file_path, line_no, 1, raw.chars().count().max(1));
    Ok(())
}

/// The stage's plain line: expanded, one event, then either re-entered (an expansion that put a
/// directive at a line start) or emitted as one chunk mapped to the line of the use.
fn plain_line(
    state: &mut PreprocessorState,
    logical: &str,
    file_path: &Path,
    line_no: usize,
    depth: usize,
) -> Result<()> {
    let expanded = expand_macros_in_text(
        logical,
        &state.macros,
        0,
        &mut state.events,
        file_path,
        line_no,
        &mut Vec::new(),
        None,
        state.config.plain_string_substitution,
    )?;
    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, line_no, true, String::new());
    if expanded != logical && contains_line_start_backtick(&expanded) {
        expand_text(&expanded, file_path, state, depth, Some(line_no))?;
    } else {
        state.append_output_chunk(&expanded, file_path, line_no, 1, logical.chars().count().max(1));
    }
    Ok(())
}

/// The stage's `define` arm over the item's bytes: the event with the directive's remainder, the
/// definition read from that remainder, the redefinition policy, the table.
fn define_item(
    state: &mut PreprocessorState,
    joined: &str,
    rest: &str,
    file_path: &Path,
    line_no: usize,
    lrm_2023: bool,
) -> Result<()> {
    // the stage's 2017 refusal, before the arm: the newline ended the macro text inside a comment
    if !lrm_2023 && define_leaves_block_comment_open(joined) {
        return Err(refusal(
            RefusalKind::DefineMalformed,
            Some(file_path),
            Some(line_no),
            format!(
                "invalid `define directive at {}:{}: a block comment opened in the macro text is \
                 not closed before the text ends (IEEE 1800-2017 §22.5.1: the first newline not \
                 preceded by a backslash ends the macro text, and the text \"shall not be split \
                 across\" a comment; IEEE 1800-2023 §22.5.1 lets a block comment carry the text \
                 across its newlines — that reading is selected by --profile sv_2023)",
                file_path.display(),
                line_no
            ),
        ));
    }
    state.push_event(PreprocessorEventKind::Define, file_path, line_no, true, rest.to_string());
    let (name, definition) = parse_define_directive(
        rest,
        lrm_2023,
        version_for_profile(state.config.parse_profile.as_deref()),
    )
    .with_context(|| {
        RefusalSite::new(
            RefusalKind::DefineMalformed,
            file_path,
            Some(line_no),
            format!("invalid `define directive at {}:{}", file_path.display(), line_no),
        )
    })?;
    if state.macros.contains_key(&name) {
        match state.config.macro_redefinition_policy {
            MacroRedefinitionPolicy::Allow => {}
            MacroRedefinitionPolicy::Warn => state.push_warning(
                "W_SVPP_MACRO_REDEFINED",
                file_path,
                line_no,
                "macro redefinition detected",
                format!("macro '{}'", name),
            )?,
            MacroRedefinitionPolicy::Error => state.push_error(
                RefusalKind::MacroRedefined,
                "E_SVPP_MACRO_REDEFINED",
                file_path,
                line_no,
                "macro redefinition is disallowed by policy",
                format!("macro '{}'", name),
            )?,
        }
    }
    state.macros.insert(name, definition);
    Ok(())
}

/// The stage's `undef` arm: the event, the 1800-2023 macro-usage argument, the table.
fn undef_item(
    state: &mut PreprocessorState,
    rest: &str,
    file_path: &Path,
    line_no: usize,
    lrm_2023: bool,
) -> Result<()> {
    state.push_event(PreprocessorEventKind::Undef, file_path, line_no, true, rest.to_string());
    let argument = if lrm_2023 && rest.trim_start().starts_with('`') {
        Some(expand_directive_argument(rest, state, file_path, line_no)?)
    } else {
        None
    };
    let rest: &str = argument.as_deref().unwrap_or(rest);
    if let Some((name, _)) = parse_macro_name_token(rest.trim_start()) {
        state.macros.remove(name);
    }
    Ok(())
}

/// The walk. `line_base` is `Some(use_line)` for a re-entered expansion (every line of it names
/// the line of the use, as the stage's loop does).
pub(super) fn expand_text(
    content: &str,
    file_path: &Path,
    state: &mut PreprocessorState,
    depth: usize,
    line_base: Option<usize>,
) -> Result<()> {
    let profile = svpp_profile(state.config.parse_profile.as_deref()).map_err(|spelling| {
        refusal(
            RefusalKind::InvalidContext,
            Some(file_path),
            None,
            format!(
                "expander=tree: the systemverilog_preprocessor grammar has no profile '{}' (it \
                 reads {}); expander=stage reads an unknown profile as IEEE 1800-2017",
                spelling,
                SystemverilogPreprocessorParser::GRAMMAR_PROFILES.join(", ")
            ),
        )
    })?;
    let lines = Lines::new(content);
    let arena = NodeArena::new();
    let items = parse_items(content, &arena, profile).map_err(|failure| {
        let line = line_base.unwrap_or_else(|| lines.line_of(failure.furthest));
        refusal(
            RefusalKind::Other,
            Some(file_path),
            Some(line),
            format!(
                "expander=tree: the systemverilog_preprocessor grammar (profile {}) rejects \
                 '{}' at byte {} (line {}, column {}; the items tiled {} bytes): {} — \
                 expander=stage (the default) reads this file by its own rules",
                profile,
                file_path.display(),
                failure.furthest,
                lines.line_of(failure.furthest),
                lines.column_of(failure.furthest),
                failure.at,
                failure.message
            ),
        )
    })?;
    let lrm_2023 = reads_1800_2023(&state.config);
    let mut index = 0usize;
    while index < items.len() {
        let item = &items[index];
        let line_no = line_base.unwrap_or_else(|| lines.line_of(item.range.start));
        let raw = &content[item.range.clone()];
        let trimmed = raw.trim_start_matches([' ', '\t']);
        match item.kind {
            "non_directive_line" | "blank_line" => {
                // the stage's `directive_parse`: a line opening with a backtick word that is neither
                // a defined macro nor a built-in is an UNKNOWN DIRECTIVE, passed through by name
                let unknown = parse_directive_line(trimmed)
                    .filter(|(directive, _)| {
                        !state.macros.contains_key(*directive)
                            && expand_builtin_macro(directive, file_path, line_no).is_none()
                    })
                    .map(|(directive, _)| directive.to_string());
                if let Some(directive) = unknown {
                    passthrough(state, raw, file_path, line_no, format!("unknown directive `{}`", directive))?;
                } else {
                    // the engine's notion of an invocation's extent (the stage's
                    // `collect_multiline_macro_invocation`): a function-like usage whose argument
                    // list is still open at the line's end continues on the following lines
                    let mut logical = raw.to_string();
                    while has_unclosed_function_macro_invocation(&logical, &state.macros)
                        && index + 1 < items.len()
                    {
                        index += 1;
                        logical.push_str(&content[items[index].range.clone()]);
                    }
                    plain_line(state, &logical, file_path, line_no, depth)?;
                }
            }
            "define" => {
                let joined = join_physical_lines(trimmed, lrm_2023);
                match parse_directive_line(&joined) {
                    Some((_, rest)) => define_item(state, &joined, rest, file_path, line_no, lrm_2023)?,
                    // the grammar lets trivia precede the keyword; the stage reads such a line as text
                    None => plain_line(state, raw, file_path, line_no, depth)?,
                }
            }
            "undef" => match parse_directive_line(trimmed) {
                Some((_, rest)) => undef_item(state, rest, file_path, line_no, lrm_2023)?,
                None => plain_line(state, raw, file_path, line_no, depth)?,
            },
            "timescale" | "default_nettype" | "celldefine" | "endcelldefine" => {
                match parse_directive_line(trimmed) {
                    Some((directive, _)) => passthrough(state, raw, file_path, line_no, directive.to_string())?,
                    None => plain_line(state, raw, file_path, line_no, depth)?,
                }
            }
            "resetall" | "undefineall" | "unconnected_drive" | "nounconnected_drive" => {
                match parse_directive_line(trimmed) {
                    Some((directive, _)) => {
                        passthrough(state, raw, file_path, line_no, format!("unknown directive `{}`", directive))?
                    }
                    None => plain_line(state, raw, file_path, line_no, depth)?,
                }
            }
            "pragma" => match parse_directive_line(trimmed) {
                Some((directive, rest)) => {
                    if protect_pragma_has_keyword(rest, "begin_protected") {
                        return Err(deferred(file_path, line_no, "pragma protect begin_protected", "(d)"));
                    }
                    passthrough(state, raw, file_path, line_no, format!("unknown directive `{}`", directive))?
                }
                None => plain_line(state, raw, file_path, line_no, depth)?,
            },
            "conditional" => return Err(deferred(file_path, line_no, item.kind, "(b)")),
            "include" | "line" => return Err(deferred(file_path, line_no, item.kind, "(c)")),
            "begin_keywords" | "end_keywords" => return Err(deferred(file_path, line_no, item.kind, "(d)")),
            other => {
                return Err(refusal(
                    RefusalKind::Other,
                    Some(file_path),
                    Some(line_no),
                    format!(
                        "expander=tree: the grammar yielded a pp_item kind '{}' at {}:{} this reader \
                         does not know",
                        other,
                        file_path.display(),
                        line_no
                    ),
                ));
            }
        }
        index += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::preprocessing_service::{
        Engine, MemoryFileProvider, PreprocessContext, preprocess_str,
    };
    use super::super::super::preprocessor::RefusalKind;
    use super::*;
    use std::sync::Arc;

    fn ctx(engine: Engine, profile: &str) -> PreprocessContext {
        PreprocessContext {
            profile: Some(profile.to_string()),
            engine,
            ..PreprocessContext::default()
        }
        .with_file_provider(Arc::new(MemoryFileProvider::new()))
    }

    /// Both engines over one text: the five outputs as the socket serializes them.
    fn both(text: &str, profile: &str) -> (serde_json::Value, serde_json::Value) {
        let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, profile)).expect("stage");
        let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, profile)).expect("tree");
        let to_json = |output| {
            serde_json::to_value(crate::preprocessing_stage::StageOutput::from(output)).unwrap()
        };
        (to_json(stage), to_json(tree))
    }

    // ── RED-first: the no-directive identity, and the stage's five outputs reproduced ───────

    #[test]
    fn a_file_with_no_directive_expands_to_itself_byte_for_byte() {
        let text = "module m;\n  logic a; // c\n\n  /* multi\n     line */ logic b;\nendmodule\n";
        let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect("tree");
        assert_eq!(tree.text, text);
        assert_eq!(tree.included_files, vec!["t.sv".to_string()]);
    }

    #[test]
    fn trailing_layout_without_a_terminator_is_read_as_the_entry_rule_reads_it() {
        // the grammar's entry accepts a file whose last bytes are a comment with no newline
        for text in ["module m; endmodule\n/* tail */", "logic a;\n   ", "/* only */", "logic a;\n// end"] {
            let (stage, tree) = both(text, "sv_2017");
            assert_eq!(stage, tree, "{:?}", text);
            assert_eq!(tree["text"].as_str().unwrap(), text);
        }
        assert!(trailing_layout("  /* a */ // b\n\t"));
        assert!(!trailing_layout("/* open"));
        assert!(!trailing_layout(" x "));
        assert!(trailing_layout(""));
    }

    #[test]
    fn plain_lines_and_blank_lines_match_the_stage_in_all_five_outputs() {
        let text = "module m;\n  logic a;\n\n  logic b;\nendmodule\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert_eq!(tree["events"].as_array().unwrap().len(), 5, "one passthrough event per line");
    }

    #[test]
    fn a_define_and_its_use_match_the_stage() {
        let text = "`define W 8\n`define F(x, y=2) ((x) + (y))\nlogic [`W-1:0] a = `F(1);\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("logic [8-1:0] a = ((1) + (2));"));
        assert_eq!(tree["events"][0]["kind"], "define");
        assert_eq!(tree["events"][0]["detail"], "W 8\n", "the directive's remainder, as the stage records it");
    }

    #[test]
    fn a_continued_define_is_joined_as_the_stage_joins_it() {
        let text = "`define SUM(a, b) \\\n  ((a) + \\\n   (b))\nint x = `SUM(1, 2);\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("int x = ((1) + \n   (2));"));
    }

    #[test]
    fn undef_removes_the_macro_and_the_passthrough_directives_keep_their_text() {
        let text = "`define A 1\n`undef A\n`timescale 1ns/1ps\n`default_nettype none\n`celldefine\n`endcelldefine\n`resetall\n`pragma once\n`undefineall\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        let text_out = tree["text"].as_str().unwrap();
        assert!(text_out.starts_with("`timescale 1ns/1ps\n`default_nettype none\n"));
        assert!(text_out.contains("`resetall\n`pragma once\n`undefineall\n"));
        assert_eq!(tree["events"][1]["kind"], "undef");
        assert_eq!(tree["events"][2]["detail"], "timescale");
        assert_eq!(tree["events"][6]["detail"], "unknown directive `resetall`");
    }

    #[test]
    fn an_unknown_backtick_word_at_a_line_start_passes_through_by_name() {
        let text = "`foo bar\nlogic a;\n";
        let ctx_keep = |engine| PreprocessContext {
            options: vec![("undefined_macro_policy".to_string(), "keep".to_string())],
            ..ctx(engine, "sv_2017")
        };
        let stage = preprocess_str("t.sv", text, &ctx_keep(Engine::Stage)).expect("stage");
        let tree = preprocess_str("t.sv", text, &ctx_keep(Engine::Tree)).expect("tree");
        assert_eq!(stage.text, tree.text);
        assert_eq!(stage.events, tree.events);
        assert_eq!(tree.events[0].detail, "unknown directive `foo`");
    }

    #[test]
    fn a_multi_line_invocation_is_one_logical_line_under_both_readers() {
        let text = "`define P(a, b) a b\n`P(x,\n   y)\nlogic q;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        // the actuals are trimmed (`x`, `y`); the joined logical line is one chunk on line 2
        assert!(tree["text"].as_str().unwrap().starts_with("x y\n"), "{}", tree["text"]);
        assert_eq!(tree["source_map"][0]["source"]["line"], 2);
        assert_eq!(tree["events"].as_array().unwrap().len(), stage["events"].as_array().unwrap().len());
    }

    #[test]
    fn an_expansion_that_puts_a_directive_at_a_line_start_is_re_entered() {
        let text = "`define D `define INNER 3\n`D\nlogic [`INNER:0] a;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("logic [3:0] a;"));
    }

    #[test]
    fn the_1800_2023_reading_of_a_string_continuation_is_the_stages() {
        let text = "`define S \"ab\\\ncd\"\nstring s = `S;\n";
        let (stage, tree) = both(text, "sv_2023");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("string s = \"abcd\";"));
        let (stage17, tree17) = both(text, "sv_2017");
        assert_eq!(stage17, tree17);
        assert!(tree17["text"].as_str().unwrap().contains("string s = \"ab\ncd\";"));
    }

    // ── RED-first: the refusals of this sub-slice, by name ──────────────────────────────────

    #[test]
    fn a_kind_this_sub_slice_does_not_read_is_refused_by_name_with_its_sub_slice() {
        for (text, kind, slice) in [
            ("`ifdef A\nlogic a;\n`endif\n", "conditional", "(b)"),
            ("`include \"x.svh\"\n", "include", "(c)"),
            ("`line 3 \"f.sv\" 0\n", "line", "(c)"),
            ("`begin_keywords \"1800-2017\"\n`end_keywords\n", "begin_keywords", "(d)"),
            ("`pragma protect begin_protected\n", "pragma protect begin_protected", "(d)"),
        ] {
            let refused = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err(kind);
            assert_eq!(refused.kind, RefusalKind::Other, "{}", refused.message);
            assert!(refused.message.contains(&format!("`{}` items before SVPP-EXPANSION.9.3{}", kind, slice)), "{}", refused.message);
            assert_eq!(refused.file.as_deref(), Some("t.sv"));
            assert_eq!(refused.line, Some(1));
        }
    }

    #[test]
    fn a_file_the_grammar_rejects_is_refused_with_the_position() {
        // a bare `else is a malformed directive: `!directive_keyword` keeps it out of a text run
        let refused = preprocess_str("t.sv", "logic a;\n`else\n", &ctx(Engine::Tree, "sv_2017")).expect_err("rejected");
        assert_eq!(refused.kind, RefusalKind::Other);
        assert!(refused.message.contains("rejects 't.sv' at byte"), "{}", refused.message);
        assert_eq!(refused.line, Some(2));
    }

    #[test]
    fn an_unknown_profile_is_an_invalid_context_refusal_naming_the_grammars_profiles() {
        let refused = preprocess_str("t.sv", "logic a;\n", &ctx(Engine::Tree, "sv_1999")).expect_err("profile");
        assert_eq!(refused.kind, RefusalKind::InvalidContext);
        assert!(refused.message.contains("no profile 'sv_1999'"), "{}", refused.message);
        assert!(refused.message.contains("sv_2017, sv_2023, sv_2023_tolerant, verilog_2005"));
    }

    #[test]
    fn the_stage_stays_the_default_reader() {
        assert_eq!(PreprocessContext::default().engine, Engine::Stage);
        let refused = preprocess_str("t.sv", "`ifdef A\n`endif\n", &ctx(Engine::Stage, "sv_2017"));
        assert!(refused.is_ok(), "the stage reads a conditional today");
    }

    // ── the helpers ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn lines_number_bytes_as_the_stage_numbers_its_lines() {
        let lines = Lines::new("ab\ncd\r\n\nxy");
        assert_eq!((lines.line_of(0), lines.line_of(2)), (1, 1));
        assert_eq!((lines.line_of(3), lines.line_of(6)), (2, 2));
        assert_eq!((lines.line_of(7), lines.line_of(8), lines.line_of(9)), (3, 4, 4));
        assert_eq!(lines.column_of(4), 2);
    }

    #[test]
    fn join_physical_lines_reads_a_continuation_and_a_formal_list_newline_as_the_stage() {
        assert_eq!(join_physical_lines("`define A x \\\r\n y\n", false), "`define A x \n y\n");
        assert_eq!(join_physical_lines("`define F(a,\r\n b) a\n", false), "`define F(a,\n b) a\n");
        assert_eq!(join_physical_lines("`define S \"a\\\nb\"\n", true), "`define S \"ab\"\n");
        assert_eq!(join_physical_lines("`define S \"a\\\nb\"\n", false), "`define S \"a\nb\"\n");
        assert_eq!(join_physical_lines("`define L 1", false), "`define L 1");
    }
}
