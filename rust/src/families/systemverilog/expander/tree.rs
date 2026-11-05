//! `SVPP-EXPANSION.9.3`(a) — the walk over the svpp tree (behind the generated parser).
//!
//! The items are parsed one at a time by driving the generated `parse_pp_item` ([`parse_items`]):
//! the node each call returns carries its own span, so `content[span]` is the item's exact text —
//! what the stage's loop saw as its raw line(s), terminator included — while the shaped `body`
//! gives the words the engine needs (the kind, a macro's name). Every item kind this sub-slice
//! does not read is refused by name ([`deferred`]) with the sub-slice that brings it.

use super::super::keyword_versions::{KeywordVersion, profile_admits_specifier, version_for_profile};
use super::super::preprocessor::{
    IncludePathPolicy, MacroRedefinitionPolicy, PreprocessorEventKind, PreprocessorState, RefusalKind, RefusalSite,
    contains_line_start_backtick, define_leaves_block_comment_open, expand_builtin_macro,
    expand_directive_argument, expand_macros_in_text, has_unclosed_function_macro_invocation,
    define_formal_list_unclosed, include_directive_remainder, is_compiler_directive_name, leaves_block_comment_open,
    line_has_continuation, macro_text_leaves_string_open, parse_define_directive, parse_directive_line, parse_include_directive,
    parse_line_directive, parse_macro_name_token, preprocess_file_internal, protect_pragma_has_keyword,
    reads_1800_2023, resolve_include_path, split_lines_preserve_terminator, strip_line_continuation,
};
use super::fragments::{as_str, field};
use super::refusal;
use crate::ast_pipeline::{NodeArena, ParseContent, PgenValue, runtime_logger_box};
use crate::generated_parsers::systemverilog_preprocessor::SystemverilogPreprocessorParser;
use anyhow::{Context, Result};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ops::Range;
use std::path::{Path, PathBuf};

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
pub(super) struct ParseFailure<'input> {
    /// The items that DID tile, in order — the walk reads them first, so a refusal the stage would
    /// raise on an earlier line is raised there, before the failing line is named.
    pub items: Vec<Item<'input>>,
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
) -> Result<Vec<Item<'input>>, ParseFailure<'input>> {
    let mut parser =
        SystemverilogPreprocessorParser::new(content, arena, runtime_logger_box("svpp.expander"));
    parser.set_grammar_profile(Some(profile));
    // `ENGINE-UNIVERSAL-SERVICES.121` L0: this loop drives `parse_pp_item` directly, which ran the
    // protocol graph (the per-rule frame, the memo round trip on every entry) because only `parse()`
    // set the flag; the expander asks for the fused twin under `parse()`'s own predicate — false under
    // a trace logger or an observed counter, and then the protocol graph as before. `furthest_position`
    // parity is exact by construction (`cascade.rs`), so every refusal names the byte it did.
    parser.enter_bare_parse();
    let mut items = Vec::new();
    let mut at = 0usize;
    while at < content.len() {
        match parser.parse_pp_item() {
            Ok(node) => {
                let start = node.span.start as usize;
                let end = node.span.end as usize;
                if start != at || end <= start {
                    return Err(ParseFailure {
                        items,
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
                        items,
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
                return Err(ParseFailure {
                    items,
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
    /// The byte offset where the line holding `offset` starts.
    pub(super) fn line_start(&self, offset: usize) -> usize {
        self.starts[self.line_of(offset) - 1]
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

/// The stage's passthrough of a directive line: expanded, one event with `detail`, one chunk.
fn passthrough(
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    raw: &str,
    file_path: &Path,
    line_no: usize,
    detail: String,
) -> Result<()> {
    let (exp_file, exp_line) = walk.expansion_site(line_no);
    let expanded = expand_macros_in_text(
        raw,
        &state.macros,
        0,
        &mut state.events,
        exp_file.as_path(),
        exp_line,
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
    walk: &Walk<'_, '_>,
    logical: &str,
    file_path: &Path,
    line_no: usize,
    depth: usize,
) -> Result<()> {
    let (exp_file, exp_line) = walk.expansion_site(line_no);
    let expanded = expand_macros_in_text(
        logical,
        &state.macros,
        0,
        &mut state.events,
        exp_file.as_path(),
        exp_line,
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
    walk: &Walk<'_, '_>,
    rest: &str,
    file_path: &Path,
    line_no: usize,
    lrm_2023: bool,
) -> Result<()> {
    state.push_event(PreprocessorEventKind::Undef, file_path, line_no, true, rest.to_string());
    let (exp_file, exp_line) = walk.expansion_site(line_no);
    let argument = if lrm_2023 && rest.trim_start().starts_with('`') {
        Some(expand_directive_argument(rest, state, exp_file.as_path(), exp_line)?)
    } else {
        None
    };
    let rest: &str = argument.as_deref().unwrap_or(rest);
    if let Some((name, _)) = parse_macro_name_token(rest.trim_start()) {
        state.macros.remove(name);
    }
    Ok(())
}

/// The stage's live `include` arm over the directive's remainder: a macro usage as the path is expanded
/// first (§22.5.1), the token read by the stage's own reader, the `relative_only` policy's warning,
/// the path resolved through the provider's search, the file entered at `depth + 1` — through the
/// stage's own file entry, so the included file is read by whichever reader the configuration names
/// and `included_files` keeps its order. §22.4 lets only a comment follow the filename, which the
/// grammar enforces, so the stage's remainder-as-next-line has nothing to carry here.
fn include_item(
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    rest: &str,
    file_path: &Path,
    line_no: usize,
    depth: usize,
) -> Result<()> {
    let (exp_file, exp_line) = walk.expansion_site(line_no);
    let expanded_rest: Option<String> = if rest.trim_start().starts_with('`') {
        Some(expand_macros_in_text(
            rest,
            &state.macros,
            0,
            &mut state.events,
            exp_file.as_path(),
            exp_line,
            &mut Vec::new(),
            None,
            state.config.plain_string_substitution,
        )?)
    } else {
        None
    };
    let rest: &str = expanded_rest.as_deref().unwrap_or(rest);
    let (include_token, is_angle) = parse_include_directive(rest).with_context(|| {
        RefusalSite::new(
            RefusalKind::IncludeMalformed,
            file_path,
            Some(line_no),
            format!("invalid `include directive at {}:{}", file_path.display(), line_no),
        )
    })?;
    if Path::new(include_token).is_absolute() && state.config.include_path_policy == IncludePathPolicy::RelativeOnly {
        state.push_warning(
            "W_SVPP_ABSOLUTE_INCLUDE_PATH",
            file_path,
            line_no,
            "absolute include path violates include_path_policy=relative_only",
            include_token.to_string(),
        )?;
    }
    let include_path = resolve_include_path(include_token, is_angle, file_path, state).with_context(|| {
        RefusalSite::new(
            RefusalKind::IncludeNotFound,
            file_path,
            Some(line_no),
            format!("failed to resolve include '{}' at {}:{}", include_token, file_path.display(), line_no),
        )
    })?;
    preprocess_file_internal(&include_path, state, depth + 1)
}

/// The stage's `` `line `` arm: parameters that are macro usages are expanded first (1800-2023 §22.2;
/// their events kept only when the directive is then consumed), a well-formed directive sets the
/// override for the FOLLOWING lines and is consumed (§22.12 — the preprocessor maintains the current
/// line number and file name), one the stage's reader cannot read passes through as the stage passes it.
fn line_item(
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    raw: &str,
    rest: &str,
    file_path: &Path,
    line_no: usize,
    active: bool,
) -> Result<()> {
    let (exp_file, exp_line) = walk.expansion_site(line_no);
    let mut line_probe_events = Vec::new();
    let line_rest_expanded: Option<String> = if active && rest.contains('`') {
        Some(expand_macros_in_text(
            rest,
            &state.macros,
            0,
            &mut line_probe_events,
            exp_file.as_path(),
            exp_line,
            &mut Vec::new(),
            None,
            state.config.plain_string_substitution,
        )?)
    } else {
        None
    };
    let line_rest: &str = line_rest_expanded.as_deref().unwrap_or(rest);
    match parse_line_directive(line_rest) {
        Some((number, named_file)) => {
            state.events.append(&mut line_probe_events);
            if active {
                *walk.line_override.borrow_mut() = Some((PathBuf::from(&named_file), number, line_no + 1));
            }
            state.push_event(
                PreprocessorEventKind::LineDirective,
                file_path,
                line_no,
                active,
                format!("{} \"{}\"", number, named_file),
            );
            Ok(())
        }
        None if active => passthrough(state, walk, raw, file_path, line_no, "unknown directive `line`".to_string()),
        None => {
            state.push_event(PreprocessorEventKind::SkippedLine, file_path, line_no, false, "inactive unknown directive `line`".to_string());
            Ok(())
        }
    }
}

/// The stage's loop over the PHYSICAL lines of the text an active group holds: the lines of this item —
/// one lexeme may span several (a block comment, a string continued by a backslash-newline, §5.9, a
/// 1800-2023 triple-quoted string), where the stage's loop reads physical lines — and, while a
/// function-like usage's actual list is still open at a line's end, the lines of the items that
/// follow (the stage's `collect_multiline_macro_invocation`). Each logical line is expanded and mapped
/// to its first physical line. Inside a block comment every line is emitted verbatim as its own chunk
/// with a `PassthroughLine` event detailed "block comment"; the closing line's head up to `*/` is a
/// chunk of its own with no event, and its tail is a logical line again (the stage's "the rest of the
/// line is its own logical line"), or the whole line is the chunk when the tail is blank. `index` is
/// left on the last item consumed. Measured 2026-10-21 (`.9.3`(d) part 2, the identity sweep): 17 of
/// the first 277 corpus rows differed in the source map and the events alone — the text identical —
/// because one item carried a comment's lines as one chunk and one event; five more (iverilog
/// `string12.v`, verilator `t_display.v:175`, …) carried a continued string so. ⛔ `.9.3`(d) part 3
/// (v): that first per-line reading asked no continuation question between the lines of one item, so
/// a usage whose actual held a continued string was refused "used without a complete argument list"
/// (OpenTitan `dv_base_reg.sv:178`, `uart_scoreboard.sv:490` under the sv_2023 lane reading, both
/// editions on the reproducer); the question is now asked after every physical line, as the stage asks it.
fn plain_text_item(
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    items: &[Item<'_>],
    index: &mut usize,
    depth: usize,
) -> Result<()> {
    let content = walk.content;
    let file_path = walk.file_path;
    // the physical lines still to read, each with its line number (a re-entered expansion names the
    // line of the use for every one of them)
    let queue_item = |pending: &mut VecDeque<(String, usize)>, item: &Item<'_>| {
        let first = walk.line_base.unwrap_or_else(|| walk.lines.line_of(item.range.start));
        for (offset, line) in split_lines_preserve_terminator(&content[item.range.clone()]).into_iter().enumerate() {
            let physical = if walk.line_base.is_some() { first } else { first + offset };
            pending.push_back((line, physical));
        }
    };
    let mut pending: VecDeque<(String, usize)> = VecDeque::new();
    queue_item(&mut pending, &items[*index]);
    let mut in_block_comment = false;
    while let Some((line, physical)) = pending.pop_front() {
        let mut logical = line;
        if in_block_comment {
            match logical.find("*/") {
                None => {
                    state.append_output_chunk(&logical, file_path, physical, 1, logical.chars().count().max(1));
                    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, physical, true, "block comment".to_string());
                    continue;
                }
                Some(close) => {
                    in_block_comment = false;
                    if logical[close + 2..].trim().is_empty() {
                        state.append_output_chunk(&logical, file_path, physical, 1, logical.chars().count().max(1));
                        continue;
                    }
                    let head = &logical[..close + 2];
                    state.append_output_chunk(head, file_path, physical, 1, head.chars().count().max(1));
                    logical = logical[close + 2..].to_string();
                }
            }
        }
        // the continuation question, after every physical line: a function-like usage whose argument
        // list is still open continues on the next line — of this item, or of the next one
        while has_unclosed_function_macro_invocation(&logical, &state.macros) {
            if pending.is_empty() {
                if *index + 1 >= items.len() {
                    break;
                }
                *index += 1;
                queue_item(&mut pending, &items[*index]);
            }
            let (next, _) = pending.pop_front().expect("a queued line");
            logical.push_str(&next);
        }
        plain_line(state, walk, &logical, file_path, physical, depth)?;
        in_block_comment = leaves_block_comment_open(&logical);
    }
    Ok(())
}

/// The stage's reading of a text item an INACTIVE group holds when one lexeme spans physical lines:
/// every line inside a block comment carries a `PassthroughLine` event detailed "block comment" and
/// every other line a `SkippedLine` event, as its own line (the stage's loop reads physical lines);
/// the closing line of a comment with nothing after `*/` carries no event. `false`: one physical line
/// (the caller records the one event).
fn skipped_lines_item(state: &mut PreprocessorState, walk: &Walk<'_, '_>, raw: &str, file_path: &Path, line_no: usize) -> bool {
    let lines = split_lines_preserve_terminator(raw);
    if lines.len() < 2 {
        return false;
    }
    let skipped = |state: &mut PreprocessorState, physical: usize| {
        state.push_event(PreprocessorEventKind::SkippedLine, file_path, physical, false, "inactive branch".to_string());
    };
    let mut in_block_comment = false;
    for (offset, line) in lines.iter().enumerate() {
        let physical = walk.line_base.unwrap_or(line_no + offset);
        if in_block_comment {
            match line.find("*/") {
                None => {
                    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, physical, false, "block comment".to_string());
                    continue;
                }
                Some(close) => {
                    in_block_comment = false;
                    let tail = &line[close + 2..];
                    if tail.trim().is_empty() {
                        continue;
                    }
                    skipped(state, physical);
                    in_block_comment = leaves_block_comment_open(tail);
                    continue;
                }
            }
        }
        skipped(state, physical);
        in_block_comment = leaves_block_comment_open(line);
    }
    true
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
    // a re-read EXPANSION reads an `` `include `` it produced as ending at its filename (the director's
    // reading, 2026-10-21): the rest of the expanded line is the next logical line
    let relined;
    let content: &str = if line_base.is_some() {
        relined = reline_expanded_includes(content);
        &relined
    } else {
        content
    };
    let lines = Lines::new(content);
    let arena = NodeArena::new();
    let items = match parse_items(content, &arena, profile) {
        Ok(items) => items,
        Err(failure) => {
            // the stage refuses in LINE ORDER: the items that tiled are walked first (a define the
            // stage would refuse, an include it cannot find, …), then the failing line is read
            let prefix = Walk {
                content,
                arena: &arena,
                lines: &lines,
                profile,
                file_path,
                depth,
                line_base,
                line_override: RefCell::new(None),
                protected_depth: Cell::new(0),
            };
            walk_items(state, &prefix, &failure.items, true)?;
            clause_bearing_refusal(state, content, &failure, &lines, file_path, line_base)?;
            return Err(grammar_refusal(content, &lines, profile, file_path, line_base, &failure));
        }
    };
    let walk = Walk {
        content,
        arena: &arena,
        lines: &lines,
        profile,
        file_path,
        depth,
        line_base,
        line_override: RefCell::new(None),
        protected_depth: Cell::new(0),
    };
    walk_items(state, &walk, &items, true)?;
    if walk.protected_depth.get() > 0 {
        return Err(refusal(
            RefusalKind::UnterminatedProtectedEnvelope,
            Some(file_path),
            None,
            format!(
                "E_SVPP_UNTERMINATED_PROTECTED_ENVELOPE in {}: a `pragma protect begin_protected has no \
                 matching end_protected — IEEE 1800-2017 §34.3: \"The end_protected pragma expression … \
                 shall be associated with the most recent begin_protected that has not already been closed\"",
                file_path.display()
            ),
        ));
    }
    Ok(())
}

/// The director's reading (2026-10-21, `.9.3`(d) part 2) of a directive an EXPANSION produced: an
/// `` `include `` ends where its own syntax ends — the filename — and the rest of the expanded line is
/// the next logical line, as the stage's include reader read it (`.6b.5`(b)); IEEE 1800-2017 §22.4's
/// *"Only white space or a comment may appear on the same line as the `include compiler directive"*
/// governs a SOURCE line, and no sentence of either edition governs the text an expansion yields.
/// Measured: sv-tests `22.4--include_via_define.sv:19` — `` `DO_INCLUDE("f") `DO_INCLUDE("f") `` expands
/// to two includes on one line and the suite expects both included. The expanded text is re-lined
/// before the grammar reads it (a newline after the filename when text that is not a comment follows);
/// every line of a re-read names the line of the use, so no line number moves. The strict reading
/// (one rule for source and expansion, the row refused) is kept in mind as the alternative.
fn reline_expanded_includes(text: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(text.len() + 8);
    let mut changed = false;
    for line in split_lines_preserve_terminator(text) {
        let mut rest_line: &str = &line;
        loop {
            let trimmed = rest_line.trim_start_matches([' ', '\t']);
            if let Some(("include", rest)) = parse_directive_line(trimmed) {
                let remainder = include_directive_remainder(rest);
                let tail = remainder.trim();
                if !tail.is_empty() && !tail.starts_with("//") && !tail.starts_with("/*") {
                    let head_len = rest_line.len() - remainder.len();
                    out.push_str(&rest_line[..head_len]);
                    out.push('\n');
                    rest_line = remainder;
                    changed = true;
                    continue;
                }
            }
            out.push_str(rest_line);
            break;
        }
    }
    if changed { Cow::Owned(out) } else { Cow::Borrowed(text) }
}

/// The grammar's own refusal of a file: the profile, the byte, the line and column, how far the items
/// tiled, and the parser's message — after the clause-bearing readers found nothing to name.
fn grammar_refusal(
    content: &str,
    lines: &Lines,
    profile: &str,
    file_path: &Path,
    line_base: Option<usize>,
    failure: &ParseFailure<'_>,
) -> anyhow::Error {
    let _ = content;
    // a re-entered EXPANSION (`line_base`) is read as the stage re-reads it — every line of it is
    // the line of the use, so the position is the expanded text's, named as such (`.9.3`(d) part
    // 2: the first lane reading named "line 1" of an expansion for sv-tests
    // `22.4--include_via_define.sv:19`)
    let where_ = match line_base {
        Some(use_line) => format!(
            "the expansion re-read on line {} of '{}' at byte {} of the expanded text (column {}; \
             the items tiled {} bytes)",
            use_line,
            file_path.display(),
            failure.furthest,
            lines.column_of(failure.furthest),
            failure.at
        ),
        None => format!(
            "'{}' at byte {} (line {}, column {}; the items tiled {} bytes)",
            file_path.display(),
            failure.furthest,
            lines.line_of(failure.furthest),
            lines.column_of(failure.furthest),
            failure.at
        ),
    };
    let line = line_base.unwrap_or_else(|| lines.line_of(failure.furthest));
    refusal(
        RefusalKind::Other,
        Some(file_path),
        Some(line),
        format!(
            "expander=tree: the systemverilog_preprocessor grammar (profile {}) rejects {}: {} — \
             expander=stage (the default) reads this file by its own rules",
            profile, where_, failure.message
        ),
    )
}

/// The stage's collection of a `` `define ``'s physical lines — its continuation, formal-list and
/// 1800-2023 block-comment rules — used on the REFUSAL path only: when the grammar rejects a file at
/// a line that opens a define, the stage's own reader names the clause the line breaks.
fn collect_define(content: &str, at: usize, lrm_2023: bool) -> String {
    let lines = split_lines_preserve_terminator(&content[at..]);
    let mut raw = lines.first().cloned().unwrap_or_default();
    let mut index = 0usize;
    loop {
        if define_formal_list_unclosed(&raw) && index + 1 < lines.len() {
            raw = format!("{}\n{}", raw.trim_end_matches(['\r', '\n']), lines[index + 1]);
            index += 1;
            continue;
        }
        if line_has_continuation(&raw) && index + 1 < lines.len() {
            let stripped = strip_line_continuation(&raw).to_string();
            let joiner = if lrm_2023 && macro_text_leaves_string_open(&stripped) { "" } else { "\n" };
            raw = format!("{}{}{}", stripped, joiner, lines[index + 1]);
            index += 1;
            continue;
        }
        if lrm_2023 && define_leaves_block_comment_open(&raw) && index + 1 < lines.len() {
            raw = format!("{}\n{}", raw.trim_end_matches(['\r', '\n']), lines[index + 1]);
            index += 1;
            continue;
        }
        break;
    }
    raw
}

/// The line past its inline trivia — spaces, tabs and block comments closed on the line — as the
/// grammar's `inline_trivia` reads it before a directive keyword (`.9.3`(d) part 3: iverilog's
/// `br_gh782*.v` write `` /* comment */ `timescale … ``, and the clause pass had looked for the
/// backtick at the line's first byte). A block comment the line does not close is not trivia: the
/// lexical clause names it.
fn after_inline_trivia(line: &str) -> &str {
    let mut rest = line;
    loop {
        let stripped = rest.trim_start_matches([' ', '\t']);
        match stripped.strip_prefix("/*").and_then(|after| after.find("*/").map(|close| &after[close + 2..])) {
            Some(after_comment) => rest = after_comment,
            None => return stripped,
        }
    }
}

/// Does `rest` — the bytes after a directive keyword, to the end of the file — hold nothing but
/// white space and comments before its line ends? A block comment may run over the line's end
/// (iverilog `br_gh782c.v:33`, `` `unconnected_drive/* `` ⏎ `comment */`); a `//` comment runs to it.
fn only_trivia_to_line_end(rest: &str) -> bool {
    let mut s = rest;
    loop {
        s = s.trim_start_matches([' ', '\t', '\r']);
        if s.is_empty() || s.starts_with('\n') || s.starts_with("//") {
            return true;
        }
        match s.strip_prefix("/*").and_then(|after| after.find("*/").map(|close| &after[close + 2..])) {
            Some(after) => s = after,
            None => return false,
        }
    }
}

/// The directives whose production takes an argument on the directive's line — the ones IEEE
/// 1800-2023 §22.2's "all on one line" can refuse when the line carries none of it.
fn directive_takes_arguments(directive: &str) -> bool {
    matches!(
        directive,
        "ifdef" | "ifndef" | "elsif" | "define" | "undef" | "include" | "line" | "begin_keywords" | "default_nettype"
            | "unconnected_drive" | "timescale" | "pragma"
    )
}

/// A line the grammar rejected at the top level, read by the stage's own readers so the refusal
/// names the CLAUSE where the stage would, in the stage's own order: a malformed `` `define ``
/// through the stage's define reader (the 1800-2017 open-comment refusal first, as the stage orders
/// them); then the directive the line opens, held to its production ([`directive_clause`] — an
/// orphan `` `else `` / `` `elsif `` / `` `endif ``, a conditional left open at the end of the
/// file, an `` `include `` / `` `line `` / `` `begin_keywords `` / `` `default_nettype `` /
/// `` `unconnected_drive `` / `` `timescale `` / `` `pragma `` the production does not derive:
/// `.9.3`(d) part 2 — the first lane reading moved 42 rows and re-worded 20 to refusals that named
/// the grammar's byte and nothing else), first on the line the tiling stopped at and then on the
/// line the grammar's own position names; then the lexical clause on that named line
/// ([`lexical_clause`] — a string literal or a block comment left open, IEEE 1800-2017 §5.9 /
/// §5.4, and §22.6 when the group is ignored: `.5`(x)); then the stage's post-pass over the output
/// and these lines — a stray macro-string or paste token, an undefined usage. `Ok(())` means none
/// of them refuses it, and the caller names the byte.
fn clause_bearing_refusal(
    state: &mut PreprocessorState,
    content: &str,
    failure: &ParseFailure<'_>,
    lines: &Lines,
    file_path: &Path,
    line_base: Option<usize>,
) -> Result<()> {
    let at = failure.at;
    let line_no = line_base.unwrap_or_else(|| lines.line_of(at));
    let lrm_2023 = reads_1800_2023(&state.config);
    let line_end = content[at..].find('\n').map(|k| at + k + 1).unwrap_or(content.len());
    let first = &content[at..line_end];
    let trimmed = after_inline_trivia(first);
    if let Some(("define", _)) = parse_directive_line(trimmed) {
        let joined = collect_define(content, at, lrm_2023);
        if !lrm_2023 && define_leaves_block_comment_open(&joined) {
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
        if let Some((_, rest)) = parse_directive_line(after_inline_trivia(&joined)) {
            parse_define_directive(rest, lrm_2023, version_for_profile(state.config.parse_profile.as_deref()))
                .map(|_| ())
                .with_context(|| {
                    RefusalSite::new(
                        RefusalKind::DefineMalformed,
                        file_path,
                        Some(line_no),
                        format!("invalid `define directive at {}:{}", file_path.display(), line_no),
                    )
                })?;
        }
    }
    // the directive the first untiled line opens, then the one on the line the grammar's own
    // position names (the failure may sit inside an untiled conditional group)
    let named_start = lines.line_start(failure.furthest.min(content.len()));
    let named_end = content[named_start..].find('\n').map(|k| named_start + k + 1).unwrap_or(content.len());
    let named = &content[named_start..named_end];
    let named_line = line_base.unwrap_or_else(|| lines.line_of(named_start));
    directive_clause(state, content, at, trimmed, file_path, line_no, lrm_2023)?;
    if named_start != at {
        let named_trimmed = after_inline_trivia(named);
        directive_clause(state, content, named_start, named_trimmed, file_path, named_line, lrm_2023)?;
    }
    lexical_clause(&content[named_start..], named, file_path, named_line, lrm_2023)?;
    state.append_output_chunk(first, file_path, line_no, 1, first.chars().count().max(1));
    if named_start != at {
        state.append_output_chunk(named, file_path, named_line, 1, named.chars().count().max(1));
    }
    state.refuse_unresolved_backticks()
}

/// The clause a top-level directive line the grammar rejects is held to — in the stage's own
/// spelling and kind where the stage has one (`` `else without matching `ifdef/`ifndef ``,
/// `unterminated conditional block`, `` invalid `include directive ``), and
/// `` invalid `<directive> directive at <file>:<line>: <clause>; got '<line>' `` for the directives
/// the stage passed to the parser unread (the parser refused them; the grammar refuses them here,
/// by the production the clause names). `Ok(())` when `trimmed` opens no directive, or opens a
/// conditional the grammar stopped INSIDE of (the named line then carries the clause).
fn directive_clause(
    state: &mut PreprocessorState,
    content: &str,
    at: usize,
    trimmed: &str,
    file_path: &Path,
    line_no: usize,
    lrm_2023: bool,
) -> Result<()> {
    let Some((directive, rest)) = parse_directive_line(trimmed) else {
        return Ok(());
    };
    let profile = state.config.parse_profile.as_deref();
    // the opt-in tolerance profile: 1800-2023's directives plus the family's closed list of tolerated spellings
    let tolerant = profile == Some("sv_2023_tolerant");
    let line_text = trimmed.trim_end_matches(['\r', '\n']);
    let invalid = |kind: RefusalKind, clause: String| -> anyhow::Error {
        refusal(
            kind,
            Some(file_path),
            Some(line_no),
            format!(
                "invalid `{} directive at {}:{}: {}; got '{}'",
                directive,
                file_path.display(),
                line_no,
                clause,
                line_text
            ),
        )
    };
    // `.9.3`(d) part 3 (i): where the keyword ends in `content` — `rest` is a suffix of `trimmed`, which
    // ends at the line's end, so the bytes after the keyword (to the end of the file, for a block
    // comment that runs over the line) start there
    let line_end = content[at..].find('\n').map(|k| at + k + 1).unwrap_or(content.len());
    let after_keyword = &content[line_end - trimmed.len() + 1 + directive.len()..];
    match directive {
        "else" | "elsif" | "endif" => Err(refusal(
            RefusalKind::Other,
            Some(file_path),
            Some(line_no),
            format!("`{} without matching `ifdef/`ifndef at {}:{}", directive, file_path.display(), line_no),
        )),
        "ifdef" | "ifndef" if conditional_left_open(&content[at..]) => Err(refusal(
            RefusalKind::UnterminatedConditional,
            Some(file_path),
            None,
            format!("unterminated conditional block in '{}'", file_path.display()),
        )),
        // `.9.3`(d) part 3 (i): IEEE 1800-2023 §22.2 — "Unless specified below as supporting multiple
        // lines, compiler directives shall be all on one line" (a `define's macro text and a
        // conditional's block of text are the directives so specified). The grammar holds a directive
        // to its line under the 2023 profiles and not under 1800-2017 / 1364-2005, which have no such
        // sentence (iverilog `br_gh782b/c/f.v`: `` /* comment */ `timescale /* comment */ // comment ``
        // with `1`, `s`, `/`, `100`, `ms` on the five lines after it); a directive whose line carries
        // none of its arguments is refused by that sentence, not by its production.
        _ if lrm_2023 && directive_takes_arguments(directive) && only_trivia_to_line_end(after_keyword) => {
            let (_, kind) = super::conditions::malformed_clause(directive);
            Err(invalid(
                kind,
                "the directive's line carries none of its arguments — IEEE 1800-2023 §22.2: \"Unless specified below as \
                 supporting multiple lines, compiler directives shall be all on one line\" (a `define's macro text and a \
                 conditional's block of text are the directives so specified); IEEE 1800-2017 and 1364-2005 have no such \
                 sentence, and --profile sv_2017 / verilog_2005 read the following line as the directive's"
                    .to_string(),
            ))
        }
        "ifdef" | "ifndef" => {
            if !lrm_2023 && rest.trim_start().starts_with('(') {
                // `.5`(y): the parenthesized condition is IEEE 1800-2023 §22.6 syntax (Syntax 22-5's
                // `ifdef_condition ::= text_macro_identifier | ( ifdef_expression )`); under 1800-2017
                // and 1364-2005 the condition is a text_macro_identifier and nothing else
                return Err(invalid(
                    RefusalKind::Other,
                    format!(
                        "a parenthesized condition is IEEE 1800-2023 §22.6 syntax (Syntax 22-5: `ifdef_condition \
                         ::= text_macro_identifier | ( ifdef_expression )`); under --profile {} the condition is a \
                         text_macro_identifier (IEEE 1800-2017 §22.6 Syntax 22-5; IEEE 1364-2005 §19.4 Syntax 19-4)",
                        profile.unwrap_or("sv_2017")
                    ),
                ));
            }
            Ok(())
        }
        "include" => {
            // the stage's own include reader over the stage's own expansion of a macro path
            let expanded: Option<String> = if rest.trim_start().starts_with('`') {
                Some(expand_macros_in_text(
                    rest,
                    &state.macros,
                    0,
                    &mut state.events,
                    file_path,
                    line_no,
                    &mut Vec::new(),
                    None,
                    state.config.plain_string_substitution,
                )?)
            } else {
                None
            };
            let rest: &str = expanded.as_deref().unwrap_or(rest);
            parse_include_directive(rest).map(|_| ()).with_context(|| {
                RefusalSite::new(
                    RefusalKind::IncludeMalformed,
                    file_path,
                    Some(line_no),
                    format!("invalid `include directive at {}:{}", file_path.display(), line_no),
                )
            })?;
            let tail = include_directive_remainder(rest).trim();
            if !tail.is_empty() && !tail.starts_with("//") && !tail.starts_with("/*") {
                // adjudicated for the tree at (c): the stage carried the text as the next line
                return Err(invalid(
                    RefusalKind::IncludeMalformed,
                    "text after the filename — IEEE 1800-2017 / 1800-2023 §22.4: \"Only white space or a comment \
                     may appear on the same line as the `include compiler directive\""
                        .to_string(),
                ));
            }
            Ok(())
        }
        "line" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.12 Syntax 22-9: `line number \"filename\" level — the number a positive \
             integer, the filename in double quotes, the level 0, 1 or 2, and nothing else on the line"
                .to_string(),
        )),
        "begin_keywords" => {
            let specifier = rest.trim().strip_prefix('"').and_then(|s| s.split_once('"')).map(|(spec, _)| spec);
            let clause = match specifier {
                Some(spec) if KeywordVersion::from_specifier(spec).is_none() => format!(
                    "unrecognized version_specifier \"{}\" — IEEE 1800-2017 / 1800-2023 §22.14: \"It shall be an error \
                     if an implementation does not recognize the version_specifier used with the `begin_keywords \
                     directive\"; the specifiers the standards define are {}",
                    spec,
                    KeywordVersion::ALL.iter().map(|version| version.specifier()).collect::<Vec<_>>().join(", ")
                ),
                Some(spec) if !profile_admits_specifier(profile, spec) => format!(
                    "version_specifier \"{}\" is not one this edition's Syntax 22-10 lists (IEEE 1800-2017 §22.14; \
                     IEEE 1800-2023 §22.14 adds 1800-2023) — the reading is --profile {}",
                    spec,
                    profile.unwrap_or("<none>")
                ),
                _ => "IEEE 1800-2017 / 1800-2023 §22.14 Syntax 22-10: `begin_keywords \"version_specifier\" and \
                      nothing else on the line"
                    .to_string(),
            };
            Err(invalid(RefusalKind::KeywordsRegion, clause))
        }
        "default_nettype" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.8 Syntax 22-7: default_nettype_value ::= wire | tri | tri0 | tri1 | wand | \
             triand | wor | trior | trireg | uwire | none"
                .to_string(),
        )),
        "unconnected_drive" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.9: \"The directive `unconnected_drive takes one of two arguments—pull1 or \
             pull0\""
                .to_string(),
        )),
        "nounconnected_drive" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.9: `nounconnected_drive takes no argument".to_string(),
        )),
        "timescale" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.7 Syntax 22-6: `timescale time_unit / time_precision — each an integer 1, \
             10 or 100 followed by s, ms, us, ns, ps or fs"
                .to_string(),
        )),
        "pragma" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.11 Syntax 22-8: `pragma pragma_name [ pragma_expression { , \
             pragma_expression } ] — pragma_name ::= simple_identifier"
                .to_string(),
        )),
        "undef" => Err(invalid(
            RefusalKind::Other,
            "IEEE 1800-2017 / 1800-2023 §22.5.2 Syntax 22-3: `undef text_macro_identifier".to_string(),
        )),
        "define" if lrm_2023 && !tolerant && define_formal_list_unclosed(line_text) => {
            // `.9.3`(d) part 3 (ii): the grammar refuses a formal list that continues past the line under
            // the 2023 profiles — §22.2 above, and §22.5.1 lets the MACRO TEXT alone continue ("the
            // newline character shall be immediately preceded by a backslash") and says nothing of the
            // list; the stage's define reader joins the lines under every edition (`.5`(a)). Eight corpus
            // rows write the form (OpenTitan `cip_base_vseq__tl_errors.svh:8`, sv2v `dimensions.v:13`,
            // verilator `t_array_pattern_concat.v:8`, `t_property_until.v:8`, `t_preproc_def09.v:61`, …);
            // `sv_2023_tolerant` admits it since svpp release 1.0.10 — the family's sixth tolerated spelling,
            // decided 2026-10-26 (`PGEN-SV-CORPUS-GRAD-0474`): the grammar's `tolerated_formal_newline` reads
            // the list under that profile, so this arm is the strict profile's alone.
            Err(invalid(
                RefusalKind::DefineMalformed,
                "the formal argument list continues on the next line — IEEE 1800-2023 §22.2: \"Unless specified below as \
                 supporting multiple lines, compiler directives shall be all on one line\"; §22.5.1 lets the macro text \
                 alone continue, each newline immediately preceded by a backslash; IEEE 1800-2017 has no such sentence, \
                 and --profile sv_2017 reads the list to its closing parenthesis, as does --profile sv_2023_tolerant (the \
                 SystemVerilog family's sixth tolerated spelling, svpp release 1.0.10)"
                    .to_string(),
            ))
        }
        _ if is_compiler_directive_name(directive, version_for_profile(profile)) => {
            // the stage's spelling (`invalid `X directive at …`) so the pipeline's re-adjudication
            // lands the refusal where the stage's land — an ENGINE refusal, not a context gap
            let (clause, kind) = super::conditions::malformed_clause(directive);
            Err(invalid(
                kind,
                format!("the directive's production (IEEE 1800-2017 / 1800-2023 {}) does not derive this line", clause),
            ))
        }
        _ => Ok(()),
    }
}

/// Does the conditional opened at the start of `rest` reach the end of the text unclosed? The
/// stage's own structure reading — `` `ifdef `` / `` `ifndef `` open, `` `endif `` closes — over the
/// physical lines; an `` `endif `` with nothing open stops the reading (the orphan is the clause).
fn conditional_left_open(rest: &str) -> bool {
    let mut depth = 0usize;
    for line in rest.lines() {
        match parse_directive_line(line.trim_start_matches([' ', '\t'])) {
            Some(("ifdef" | "ifndef", _)) => depth += 1,
            Some(("endif", _)) => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    depth > 0
}

/// The lexical clause on the line the grammar names: a string literal left open at the line's end
/// (IEEE 1800-2017 / 1800-2023 §5.9 — unless the newline is escaped) or a block comment opened on it
/// and never closed (§5.4). Outside strings and comments a `` `" `` / `` `\`" `` token and an escaped
/// identifier are one lexeme each, as the grammar lexes them; under 1800-2023 a triple-quoted string
/// (§5.9.1) may span lines.
fn lexical_clause(remainder: &str, named: &str, file_path: &Path, line_no: usize, lrm_2023: bool) -> Result<()> {
    let bytes = named.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'`' if named[i..].starts_with("`\\`\"") => i += 4,
            b'`' if bytes.get(i + 1) == Some(&b'"') => i += 2,
            b'\\' => {
                let mut end = i + 1;
                while end < bytes.len() && bytes[end] > b' ' && bytes[end] < 0x7f {
                    end += 1;
                }
                i = end.max(i + 1);
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => break,
            b'/' if bytes.get(i + 1) == Some(&b'*') => match remainder[i + 2..].find("*/") {
                Some(close) => i += 2 + close + 2,
                None => {
                    return Err(refusal(
                        RefusalKind::Other,
                        Some(file_path),
                        Some(line_no),
                        format!(
                            "an unterminated block comment opened at {}:{} reaches the end of the file — IEEE \
                             1800-2017 / 1800-2023 §5.4: \"A block comment shall start with /* and end with */\"",
                            file_path.display(),
                            line_no
                        ),
                    ));
                }
            },
            b'"' if lrm_2023 && named[i..].starts_with("\"\"\"") => match remainder[i + 3..].find("\"\"\"") {
                Some(close) => i += 3 + close + 3,
                None => {
                    // `.9.3`(d) part 3 (i): verilator `t_parse_eof_qqq_bad.v` — the clause-less path was this `break`
                    return Err(refusal(
                        RefusalKind::Other,
                        Some(file_path),
                        Some(line_no),
                        format!(
                            "an unterminated triple-quoted string literal opened at {}:{} reaches the end of the file — IEEE \
                             1800-2023 §5.9 Syntax 5-3: triple_quoted_string ::= \"\"\" {{ triple_quoted_string_item | \
                             string_escape_seq }} \"\"\"",
                            file_path.display(),
                            line_no
                        ),
                    ));
                }
            },
            b'"' => {
                let mut end = i + 1;
                let mut closed = false;
                while end < bytes.len() {
                    match bytes[end] {
                        b'\\' => end += 2,
                        b'"' => {
                            closed = true;
                            break;
                        }
                        b'\n' | b'\r' => break,
                        _ => end += 1,
                    }
                }
                if !closed {
                    let escaped_newline = named.trim_end_matches(['\r', '\n']).ends_with('\\');
                    if escaped_newline {
                        break;
                    }
                    return Err(refusal(
                        RefusalKind::Other,
                        Some(file_path),
                        Some(line_no),
                        format!(
                            "an unterminated string literal at {}:{} — IEEE 1800-2017 / 1800-2023 §5.9: \"A string \
                             literal shall be contained in a single line unless the newline character is immediately \
                             preceded by a \\ (backslash)\"; §22.6: a group of lines the compiler ignores \"shall still \
                             follow the SystemVerilog lexical conventions\"",
                            file_path.display(),
                            line_no
                        ),
                    ));
                }
                i = end + 1;
            }
            _ => i += 1,
        }
    }
    Ok(())
}

/// What a walk carries besides the state: the content and its line table, the arena the parsers
/// allocate in, the svpp profile, the file's name, the include depth and the re-entry line.
pub(super) struct Walk<'input, 'a> {
    pub content: &'input str,
    pub arena: &'input NodeArena<'input>,
    pub lines: &'a Lines,
    pub profile: &'a str,
    pub file_path: &'a Path,
    pub depth: usize,
    pub line_base: Option<usize>,
    /// `SVPP-EXPANSION.6b.2`(ii): the file name and line number a `` `line `` directive assigned to the
    /// FOLLOWING physical lines — (named file, number for the first of them, that line's number);
    /// one per walk, as the stage keeps one per `preprocess_text_internal`.
    pub line_override: RefCell<Option<(PathBuf, usize, usize)>>,
    /// `SVPP-EXPANSION.6b.5`(d): the nesting depth of IEEE 1800-2017 §34 protected envelopes being
    /// consumed — inside one, every item is the envelope's until the `end_protected` that closes it.
    pub protected_depth: Cell<usize>,
}

impl Walk<'_, '_> {
    /// Where an expansion on `line_no` says it is: `__FILE__` / `__LINE__` and the messages read the
    /// `` `line ``-assigned location (IEEE 1800-2017 §22.12); the events and the source map keep the
    /// physical one.
    pub fn expansion_site(&self, line_no: usize) -> (PathBuf, usize) {
        match (&*self.line_override.borrow(), self.line_base) {
            (Some((named_file, number, start)), None) if line_no >= *start => (named_file.clone(), number + (line_no - start)),
            _ => (self.file_path.to_path_buf(), line_no),
        }
    }
}

/// The shaped value under a node — its own, or the one its alternative wraps.
pub(super) fn shaped_of<'input>(content: &ParseContent<'input>) -> Option<PgenValue<'input>> {
    match content {
        ParseContent::Shaped(value) => Some(*value),
        ParseContent::Alternative(node) => shaped_of(&node.content),
        _ => None,
    }
}

/// Walk `items` under `active` — the stage's live arms when the group is live, its inactive arms
/// (the event with `active=false`, a skipped line, no output and no table edit) when it is not.
pub(super) fn walk_items(
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    items: &[Item<'_>],
    active: bool,
) -> Result<()> {
    let content = walk.content;
    let file_path = walk.file_path;
    let depth = walk.depth;
    let lrm_2023 = reads_1800_2023(&state.config);
    let skipped = |state: &mut PreprocessorState, line_no: usize, detail: String| {
        state.push_event(PreprocessorEventKind::SkippedLine, file_path, line_no, false, detail);
    };
    let mut index = 0usize;
    while index < items.len() {
        let item = &items[index];
        let line_no = walk.line_base.unwrap_or_else(|| walk.lines.line_of(item.range.start));
        let raw = &content[item.range.clone()];
        let trimmed = raw.trim_start_matches([' ', '\t']);
        // `SVPP-EXPANSION.6b.5`(d): inside a §34 protected envelope every item is the envelope's,
        // consumed until the `pragma protect … end_protected` that closes it; the payload is not
        // source text until decrypted, and this stage does not decrypt
        if walk.protected_depth.get() > 0 {
            if item.kind == "pragma"
                && let Some(("pragma", rest)) = parse_directive_line(trimmed)
            {
                if protect_pragma_has_keyword(rest, "end_protected") {
                    walk.protected_depth.set(walk.protected_depth.get() - 1);
                    if walk.protected_depth.get() == 0 {
                        state.push_event(PreprocessorEventKind::ProtectedEnvelope, file_path, line_no, active, "end_protected".to_string());
                    }
                } else if protect_pragma_has_keyword(rest, "begin_protected") {
                    walk.protected_depth.set(walk.protected_depth.get() + 1);
                }
            }
            index += 1;
            continue;
        }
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
                match (unknown, active) {
                    (Some(directive), true) => passthrough(state, walk, raw, file_path, line_no, format!("unknown directive `{}`", directive))?,
                    (Some(directive), false) => skipped(state, line_no, format!("inactive unknown directive `{}`", directive)),
                    // the stage's loop over physical lines: a logical line is joined while a function-like
                    // usage's argument list is open (`collect_multiline_macro_invocation`), over the lines
                    // of this item and of the items after it
                    (None, true) => plain_text_item(state, walk, items, &mut index, depth)?,
                    (None, false) => {
                        if !skipped_lines_item(state, walk, raw, file_path, line_no) {
                            skipped(state, line_no, "inactive branch".to_string());
                        }
                    }
                }
            }
            "define" => {
                let joined = join_physical_lines(trimmed, lrm_2023);
                match parse_directive_line(&joined) {
                    Some((_, rest)) if active => define_item(state, &joined, rest, file_path, line_no, lrm_2023)?,
                    Some((_, rest)) => state.push_event(PreprocessorEventKind::Define, file_path, line_no, false, rest.to_string()),
                    // the grammar lets trivia precede the keyword; the stage reads such a line as text
                    None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                    None => skipped(state, line_no, "inactive branch".to_string()),
                }
            }
            "undef" => match parse_directive_line(trimmed) {
                Some((_, rest)) if active => undef_item(state, walk, rest, file_path, line_no, lrm_2023)?,
                Some((_, rest)) => state.push_event(PreprocessorEventKind::Undef, file_path, line_no, false, rest.to_string()),
                None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                None => skipped(state, line_no, "inactive branch".to_string()),
            },
            "timescale" | "default_nettype" | "celldefine" | "endcelldefine" => {
                match parse_directive_line(trimmed) {
                    Some((directive, _)) if active => passthrough(state, walk, raw, file_path, line_no, directive.to_string())?,
                    Some((directive, _)) => skipped(state, line_no, format!("inactive directive `{}`", directive)),
                    None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                    None => skipped(state, line_no, "inactive branch".to_string()),
                }
            }
            // `SVPP-EXPANSION.8`: a keyword region is rendered by the stage's pass over the EXPANDED text
            // (`render_keyword_regions`, after the walk), so its two directives pass through as the stage
            // passes every directive it does not consume
            "resetall" | "undefineall" | "unconnected_drive" | "nounconnected_drive" | "begin_keywords" | "end_keywords" => {
                match parse_directive_line(trimmed) {
                    Some((directive, _)) if active => {
                        passthrough(state, walk, raw, file_path, line_no, format!("unknown directive `{}`", directive))?
                    }
                    Some((directive, _)) => skipped(state, line_no, format!("inactive unknown directive `{}`", directive)),
                    None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                    None => skipped(state, line_no, "inactive branch".to_string()),
                }
            }
            "pragma" => match parse_directive_line(trimmed) {
                Some((directive, rest)) => {
                    if protect_pragma_has_keyword(rest, "begin_protected") {
                        // the envelope opens on this line (§34.3); the stage sets the depth to ONE
                        if active {
                            walk.protected_depth.set(1);
                        }
                        state.push_event(PreprocessorEventKind::ProtectedEnvelope, file_path, line_no, active, "begin_protected".to_string());
                        index += 1;
                        continue;
                    }
                    if active {
                        passthrough(state, walk, raw, file_path, line_no, format!("unknown directive `{}`", directive))?
                    } else {
                        skipped(state, line_no, format!("inactive unknown directive `{}`", directive))
                    }
                }
                None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                None => skipped(state, line_no, "inactive branch".to_string()),
            },
            "conditional" => super::conditions::conditional_item(state, walk, item.range.clone(), active)?,
            "malformed_directive" => {
                // the grammar records a directive line inside a group that its production does not
                // derive: live, a refusal with the clause; ignored, what the stage does with the
                // keyword's inactive arm (IEEE 1800-2017 §22.6: an ignored group need only be lexical)
                let directive = parse_directive_line(trimmed).map(|(directive, rest)| (directive.to_string(), rest.to_string()));
                match (directive, active) {
                    (Some((directive, _)), true) => {
                        let (clause, kind) = super::conditions::malformed_clause(&directive);
                        return Err(refusal(
                            kind,
                            Some(file_path),
                            Some(line_no),
                            format!(
                                "malformed `{} directive at {}:{} inside a live conditional group — the directive's production \
                                 (IEEE 1800-2017 / 1800-2023 {}) does not derive this line: {}",
                                directive,
                                file_path.display(),
                                line_no,
                                clause,
                                trimmed.trim_end_matches(['\r', '\n'])
                            ),
                        ));
                    }
                    (Some((directive, rest)), false) => match directive.as_str() {
                        "define" => state.push_event(PreprocessorEventKind::Define, file_path, line_no, false, rest),
                        "undef" => state.push_event(PreprocessorEventKind::Undef, file_path, line_no, false, rest),
                        "include" => state.push_event(PreprocessorEventKind::Include, file_path, line_no, false, rest),
                        "timescale" | "default_nettype" | "celldefine" | "endcelldefine" => {
                            skipped(state, line_no, format!("inactive directive `{}`", directive))
                        }
                        _ => skipped(state, line_no, format!("inactive unknown directive `{}`", directive)),
                    },
                    (None, true) => plain_line(state, walk, raw, file_path, line_no, depth)?,
                    (None, false) => skipped(state, line_no, "inactive branch".to_string()),
                }
            }
            "include" => match parse_directive_line(trimmed) {
                Some((_, rest)) => {
                    state.push_event(PreprocessorEventKind::Include, file_path, line_no, active, rest.to_string());
                    if active {
                        include_item(state, walk, rest, file_path, line_no, depth)?;
                    }
                }
                None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                None => skipped(state, line_no, "inactive branch".to_string()),
            },
            "line" => match parse_directive_line(trimmed) {
                Some((_, rest)) => line_item(state, walk, raw, rest, file_path, line_no, active)?,
                None if active => plain_line(state, walk, raw, file_path, line_no, depth)?,
                None => skipped(state, line_no, "inactive branch".to_string()),
            },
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
    use super::super::super::preprocessor::{PreprocessedOutput, RefusalKind};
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
    }

    /// One text's top-level items as the carrier shapes them: `(kind, body as JSON)`.
    fn shaped_items(text: &str, profile: &str) -> Vec<(String, serde_json::Value)> {
        let arena = NodeArena::new();
        let items = match parse_items(text, &arena, profile) {
            Ok(items) => items,
            Err(failure) => panic!("{text:?} does not tile under {profile}: {}", failure.message),
        };
        items
            .iter()
            .map(|item| (item.kind.to_string(), item.body.as_ref().map_or(serde_json::Value::Null, |b| b.to_serde_value())))
            .collect()
    }

    /// Every string a shaped JSON value holds, in document order of its keys' source (the carrier sorts keys, so a
    /// caller asks for the member it means).
    fn joined(value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::String(text) => text.clone(),
            serde_json::Value::Array(items) => items.iter().map(joined).collect(),
            _ => String::new(),
        }
    }

    #[test]
    fn an_escaped_macro_name_is_read_by_undef_and_the_conditionals() {
        // SV-CORPUS-GRAD.13c.2v.22 finding 1: `undef and the `ifdef family take a text_macro_identifier, which A.9.3 lets be
        // escaped. RED on the 1.0.10 generated parser: the tree refused `undef \esc*ape under every profile.
        let text = "`define \\esc*ape 1\n`ifdef \\esc*ape \nlogic a;\n`elsif \\other \nlogic x;\n`endif\n`undef \\esc*ape \n`ifndef \\esc*ape \nlogic b;\n`endif\n";
        for profile in ["sv_2017", "sv_2023", "sv_2023_tolerant", "verilog_2005"] {
            let (stage, tree) = both(text, profile);
            assert_eq!(stage, tree, "{profile}");
            let out = tree["text"].as_str().unwrap();
            assert!(out.contains("logic a;") && out.contains("logic b;") && !out.contains("logic x;"), "{profile}: {out}");
            // `SVPP-EXPANSION.5`(ae): `\esc*ape` is a legal name, and W_SVPP_INVALID_CONDITIONAL_SYMBOL called it not one
            // because the reader judged the name after the backslash was gone
            assert_eq!(tree["diagnostics"], serde_json::json!([]), "{profile}");
        }
        // 1800-2023 §22.6: the parenthesized condition's text_macro_identifier, and the terminating white space it needs. The
        // stage reads a parenthesized condition as one undefined symbol (`.5`(y), closed by the switch to this reader), so
        // this half is the tree's alone.
        let tree = preprocess_str("t.sv", "`define \\esc 1\n`ifdef (\\esc && !\\no )\nlogic a;\n`endif\n", &ctx(Engine::Tree, "sv_2023")).expect("tree");
        assert_eq!(tree.text, "logic a;\n");
        assert!(preprocess_str("t.sv", "`ifdef (\\esc)\n`endif\n", &ctx(Engine::Tree, "sv_2023")).is_err(), "\\esc) is one identifier and the list never closes");
        // the identifier's layout is not its name: a comment there left the symbol undefined
        let tree = preprocess_str("t.sv", "`define A\n`ifdef ( /*c*/ A )\nlogic a;\n`endif\n", &ctx(Engine::Tree, "sv_2023")).expect("tree");
        assert_eq!(tree.text, "logic a;\n");
    }

    #[test]
    fn the_grammar_tiles_the_layout_after_the_last_item() {
        // finding 3: the entry rule took white space and comments the item rule could not tile, and the walk mirrored the
        // engine's skipper. RED on 1.0.10: the walk's last item was its own `non_directive_line` standing in for the mirror.
        for (text, layout) in [
            ("logic a;\n/* tail */", "/* tail */"),
            ("logic a;\n   ", "   "),
            ("/* only */", "/* only */"),
            ("logic a;\n/* a */ \t/* b */  ", "/* a */ \t/* b */  "),
            ("logic a;\n\r", "\r"),
            ("logic a;\n// c\r", "// c\r"),
            ("`resetall /* c */ \r", "\r"),
        ] {
            let items = shaped_items(text, "sv_2017");
            let (kind, body) = items.last().unwrap();
            assert_eq!(kind, "blank_line", "{text:?}");
            assert_eq!(body["text"], layout, "{text:?}");
        }
        // a lone `\r` inside the file is no layout, an unclosed comment none either: both stay refused
        for text in ["x\n\r y\n", "x\n/* open"] {
            let arena = NodeArena::new();
            assert!(parse_items(text, &arena, "sv_2017").is_err(), "{text:?}");
        }
    }

    #[test]
    fn the_carrier_holds_a_runs_terminator_and_the_trivia_of_every_fragment() {
        // finding 4: RED on 1.0.10, whose tree dropped each of these.
        let items = shaped_items("x  /* c */ \r\n  /* d */\n`celldefine // e\n`endcelldefine // f\n", "sv_2017");
        assert_eq!(items[0].1["end"], "\r\n", "{:?}", items[0]);
        assert_eq!(items[1].0, "blank_line");
        assert_eq!(items[1].1["text"], "  /* d */\n");
        assert_eq!(joined(&items[2].1["comment"]), " // e", "{:?}", items[2]);
        assert_eq!(joined(&items[3].1["comment"]), " // f", "{:?}", items[3]);
        // before a mid-line directive the run ends empty, as it does at the end of the file
        let items = shaped_items("a `resetall\nb", "sv_2023");
        assert_eq!(items[0].1["end"], "", "{:?}", items[0]);
        assert_eq!(items[2].1["end"], "", "{:?}", items[2]);
        // every fragment's body, the trivia before it included, so the renderer is exact
        let text = "`define M(a) x /*c*/ ( a /*d*/ , \t) /*e*/ ? /*f*/ : /*g*/ `` /*h*/ `\" /*i*/ \\\n  y\n";
        let items = shaped_items(text, "sv_2017");
        let fragments = items[0].1["body"]["fragments"].as_array().unwrap();
        let bodiless: Vec<&str> = fragments.iter().filter(|f| f["body"].is_null()).map(|f| f["kind"].as_str().unwrap()).collect();
        assert!(bodiless.is_empty(), "{bodiless:?}");
        assert_eq!(items[0].1["end"], "\n", "{:?}", items[0]);
        // the layout after the last fragment is the define's: after a continuation, and after a macro usage
        let items = shaped_items("`define N a \\\n  /* c */\n`define O `P \n", "sv_2017");
        assert_eq!(items[0].1["end"], "  /* c */\n", "{:?}", items[0]);
        assert_eq!(items[1].1["end"], " \n", "{:?}", items[1]);
        let rendered: String = fragments.iter().map(|f| joined(&f["body"])).collect();
        assert!(rendered.contains("/*c*/ (") && rendered.contains("/*d*/ ,") && rendered.contains("/*e*/ ?") && rendered.contains("/*h*/ `\""), "{rendered:?}");
    }

    #[test]
    fn a_default_closes_outside_matched_pairs_and_escaped_identifiers_in_the_tree() {
        // finding 5, §22.5.1. RED on 1.0.10: `formals: [p, a = "x["]`, the body `], b = \y) ) p a b`.
        let name = |formal: &serde_json::Value| joined(&formal["name"]).trim().to_string();
        let items = shaped_items("`define P(p, a = x[)], b = \\y) ) p a b\n", "sv_2017");
        let formals = items[0].1["formals"].as_array().unwrap();
        assert_eq!(formals.iter().map(name).collect::<Vec<_>>(), ["p", "a", "b"], "{formals:?}");
        let items = shaped_items("`define Q(a = {1)}, b = \"(\") a b\n", "sv_2017");
        let formals = items[0].1["formals"].as_array().unwrap();
        assert_eq!(formals.iter().map(name).collect::<Vec<_>>(), ["a", "b"], "{formals:?}");
        // a comma inside a pair is the default's own: through 1.0.10 these refused, the `2]` no formal's name
        for (text, count) in [("`define R(a = x[1,2], b = {3,4}) a b\n", 2), ("`define S(a = f(x[1,(]), b = 2) a b\n", 2)] {
            let items = shaped_items(text, "sv_2017");
            assert_eq!(items[0].1["formals"].as_array().unwrap().len(), count, "{text:?}: {:?}", items[0]);
        }
        // a bracket no pair closes is a character, as in an actual: the `)` still closes the list
        for text in ["`define T(a = [) a\n", "`define U(a = x]) a\n", "`define V(a = {) a\n"] {
            let items = shaped_items(text, "sv_2017");
            assert_eq!(items[0].1["formals"].as_array().unwrap().len(), 1, "{text:?}: {:?}", items[0]);
        }
        // the expansion engine's reader agrees on each of them
        for text in ["`define P(p, a = x[)], b = \\y) ) p a b\n`P(0)\n", "`define R(a = x[1,2], b = {3,4}) a b\n`R()\n"] {
            let (stage, tree) = both(text, "sv_2017");
            assert_eq!(stage, tree, "{text:?}");
        }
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
    fn every_item_kind_the_grammar_yields_is_read_and_matches_the_stage() {
        // (d): no kind is deferred any more — one file with all eighteen
        let provider = Arc::new(MemoryFileProvider::new().with_file("inc.svh", b"logic inc;\n".to_vec()));
        let text = "`define A 1\n`undef A\n`include \"inc.svh\"\n`timescale 1ns/1ps\n`default_nettype none\n`celldefine\n`endcelldefine\n`resetall\n`undefineall\n`unconnected_drive pull1\n`nounconnected_drive\n`pragma once\n`line 7 \"f.sv\" 0\n`begin_keywords \"1364-2001\"\nreg logic;\n`end_keywords\n`ifdef Z\n`elsif Y\n`else\nlogic e;\n`endif\nlogic q;\n\n";
        let (stage, tree, out) = both_with(text, "sv_2017", provider);
        assert_eq!(stage, tree);
        assert!(out.text.contains("reg \\logic ;") && out.text.contains("logic inc;") && out.text.contains("logic e;"), "{}", out.text);
    }

    // ── (d): keyword regions, protected envelopes, the clause on a top-level refusal ─────────

    #[test]
    fn keyword_regions_are_rendered_by_the_stages_pass_under_both_readers() {
        let text = "`begin_keywords \"1364-2001\"\nmodule top;\n  reg [63:0] logic;\nendmodule\n`end_keywords\nlogic after;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("reg [63:0] \\logic ;"));
        let ctx_for = |engine| ctx(engine, "sv_2017");
        let stage = preprocess_str("t.sv", "`end_keywords\n", &ctx_for(Engine::Stage)).expect_err("unmatched");
        let tree = preprocess_str("t.sv", "`end_keywords\n", &ctx_for(Engine::Tree)).expect_err("unmatched");
        assert_eq!((stage.kind, &stage.message), (tree.kind, &tree.message));
    }

    #[test]
    fn a_protected_envelope_is_consumed_as_opaque_under_both_readers() {
        let text = "module top;\n`pragma protect encoding=(enctype=\"raw\")\n`pragma protect data_method=\"x\", begin_protected\nsecret line;\n`pragma protect begin_protected\n`ifdef INSIDE\ndeeper;\n`endif\n`pragma protect end_protected\nstill secret;\n`pragma protect end_protected\n`pragma reset protect\nendmodule\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        let out = tree["text"].as_str().unwrap();
        assert!(!out.contains("secret") && !out.contains("deeper") && out.contains("`pragma reset protect") && out.contains("endmodule"), "{}", out);
        let envelopes = tree["events"].as_array().unwrap().iter().filter(|e| e["kind"] == "protected_envelope").count();
        assert_eq!(envelopes, 2, "begin and the matching end");
        let (stage_i, tree_i) = both("`ifdef NOPE\n`pragma protect begin_protected\n`endif\nlogic q;\n", "sv_2017");
        assert_eq!(stage_i, tree_i, "an inactive begin opens nothing and is recorded");
        assert_eq!(tree_i["text"], "logic q;\n");
        let ctx_for = |engine| ctx(engine, "sv_2017");
        let stage = preprocess_str("t.sv", "`pragma protect begin_protected\nx\n", &ctx_for(Engine::Stage)).expect_err("unterminated");
        let tree = preprocess_str("t.sv", "`pragma protect begin_protected\nx\n", &ctx_for(Engine::Tree)).expect_err("unterminated");
        assert_eq!(stage.kind, RefusalKind::UnterminatedProtectedEnvelope);
        assert_eq!((stage.kind, &stage.message), (tree.kind, &tree.message));
    }

    #[test]
    fn a_top_level_line_the_grammar_rejects_is_refused_with_the_stages_clause() {
        // (a) owed it: the grammar has no top-level `malformed_directive`, so the stage's own readers
        // name the clause before the byte is named
        let ctx_for = |engine| ctx(engine, "sv_2017");
        for text in [
            "`define define 1\n",
            "`define first_half \"start of string\n",
            "`define M(a /* c */) a\n",
            "`define X /* open\nlogic a;\n",
            "logic a;\n`define __FILE__ 1\n",
            "logic a;\n`\" stray\n",
        ] {
            let stage = preprocess_str("t.sv", text, &ctx_for(Engine::Stage)).expect_err("stage refuses");
            let tree = preprocess_str("t.sv", text, &ctx_for(Engine::Tree)).expect_err("tree refuses");
            assert_eq!((stage.kind, &stage.message, stage.line), (tree.kind, &tree.message, tree.line), "{:?}", text);
        }
    }

    #[test]
    fn an_orphan_conditional_directive_is_refused_as_the_stage_refuses_it() {
        // (d) part 2: a bare `else / `elsif / `endif is a tiling failure (`!directive_keyword` keeps
        // it out of a text run); the clause pass names the stage's own clause, kind and message —
        // the stage's refusal carries no line (an untyped context), the tree's names it
        for (text, word) in [("logic a;\n`else\n", "else"), ("logic a;\n`elsif B\n", "elsif"), ("`endif  // c\nlogic a;\n", "endif")] {
            let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage refuses");
            let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree refuses");
            assert_eq!((stage.kind, &stage.message), (tree.kind, &tree.message), "{:?}", text);
            assert!(tree.message.contains(&format!("`{} without matching `ifdef/`ifndef at t.sv:", word)), "{}", tree.message);
            assert!(tree.line.is_some(), "{:?}", text);
        }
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

    // ── (b): conditionals — the groups, the shapes, liveness, the readings ────────────────────

    #[test]
    fn ifdef_elsif_else_endif_match_the_stage_in_all_five_outputs() {
        let text = "`define A\n`ifdef A\nlogic a;\n`else\nlogic b;\n`endif\n`ifdef Z\nlogic z;\n`elsif A\nlogic e;\n`else\nlogic o;\n`endif\n`ifndef A\nlogic na;\n`endif\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        let out = tree["text"].as_str().unwrap();
        assert!(out.contains("logic a;") && out.contains("logic e;"), "{}", out);
        assert!(!out.contains("logic b;") && !out.contains("logic z;") && !out.contains("logic o;") && !out.contains("logic na;"), "{}", out);
        let kinds: Vec<&str> = tree["events"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect();
        assert_eq!(&kinds[..6], &["define", "ifdef", "passthrough_line", "else", "skipped_line", "endif"]);
    }

    #[test]
    fn an_inactive_group_records_its_directives_without_touching_the_table() {
        let text = "`ifdef B\n`define C 2\n`undef C\n`timescale 1ns/1ps\n`resetall\n`ifdef C\nlogic n;\n`endif\n`endif\nlogic q;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert_eq!(tree["text"], "logic q;\n");
        let events = tree["events"].as_array().unwrap();
        assert_eq!(events[1]["kind"], "define");
        assert_eq!(events[1]["active"], false);
        assert_eq!(events[3]["detail"], "inactive directive `timescale`");
        assert_eq!(events[4]["detail"], "inactive unknown directive `resetall`");
    }

    #[test]
    fn a_mid_line_conditional_and_a_commented_endif_keep_every_byte_the_stage_trimmed_one() {
        // `.5`(b)'s form. The stage trims the white space between `` `endif `` (or `` `else ``) and
        // the text that follows on the same line (its `rest` is `trim_start`ed before it becomes
        // the next logical line), so it emits `;` where the source has ` ;`; the tree keeps the
        // byte. Adjudicated for the tree: the source's bytes, not the scanner's trim.
        let text = "`define X\nx `ifdef X y `endif ;\n`ifdef X\n`endif // X\nlogic q;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(tree["text"], "x  y  ;\nlogic q;\n");
        assert_eq!(stage["text"], "x  y ;\nlogic q;\n", "the stage's lost byte, pinned so a change is seen");
        assert_eq!(stage["events"], tree["events"]);
        assert_eq!(stage["diagnostics"], tree["diagnostics"]);
        assert_eq!(tree["source_map"].as_array().unwrap().len(), 3 + 1, "x, y, ; and the last line");
    }

    #[test]
    fn a_macro_usage_condition_is_expanded_under_1800_2023_and_read_as_written_under_2017() {
        let text = "`define M(x) A\n`define A\n`ifdef `M(1)\nlogic y;\n`endif\n";
        let (stage, tree) = both(text, "sv_2023");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("logic y;"));
        let (stage17, tree17) = both(text, "sv_2017");
        assert_eq!(stage17, tree17);
        assert!(!tree17["text"].as_str().unwrap().contains("logic y;"), "2017 reads the usage as an (undefined) symbol");
    }

    #[test]
    fn an_ifdef_expression_is_evaluated_under_1800_2023_where_the_stage_read_a_symbol() {
        // `.5`(y): the stage reads `(A && !B)` as one undefined symbol; the grammar yields the
        // expression under sv_2023 and the tree evaluates it — an adjudicated mover
        let text = "`define A\n`ifdef (A && !B)\nlogic y;\n`endif\n`ifdef (B || !A)\nlogic n;\n`endif\n`ifdef (A -> B)\nlogic imp;\n`endif\n`ifdef (A <-> A)\nlogic iff;\n`endif\n`ifndef (A)\nlogic nn;\n`elsif (!A)\nlogic ne;\n`else\nlogic ee;\n`endif\n";
        let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2023")).expect("tree");
        assert_eq!(tree.text, "logic y;\nlogic iff;\nlogic ee;\n");
        let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2023")).expect("stage");
        assert_ne!(stage.text, tree.text, "the stage's reading of a parenthesized condition is the `.5`(y) finding");
        assert_eq!(tree.events[1].detail, "(A && !B)", "the event names the condition as written");
    }

    #[test]
    fn a_parenthesized_condition_outside_1800_2023_is_refused_by_the_grammar() {
        // `.5`(y): 1800-2017 §22.6 takes a text_macro_identifier; the grammar yields the expression
        // under the 2023 profiles only, so the tree refuses where the stage accepted
        let refused = preprocess_str("t.sv", "`ifdef (A)\nlogic a;\n`endif\n", &ctx(Engine::Tree, "sv_2017")).expect_err("refused");
        // (d) part 2: with the clause naming the edition
        assert!(refused.message.contains("invalid `ifdef directive at t.sv:1: a parenthesized condition is IEEE 1800-2023 §22.6 syntax"), "{}", refused.message);
        assert_eq!(refused.line, Some(1));
        assert!(preprocess_str("t.sv", "`ifdef (A)\nlogic a;\n`endif\n", &ctx(Engine::Stage, "sv_2017")).is_ok());
    }

    #[test]
    fn a_malformed_directive_in_a_live_group_is_refused_with_its_clause_and_skipped_in_an_ignored_one() {
        let refused = preprocess_str("t.sv", "`define A\n`ifdef A\n`timescale 1ns\n`endif\n", &ctx(Engine::Tree, "sv_2017")).expect_err("live");
        assert!(refused.message.contains("§22.7") && refused.message.contains("malformed `timescale"), "{}", refused.message);
        assert_eq!(refused.line, Some(3));
        let (stage, tree) = both("`ifdef A\n`timescale 1ns\n`endif\n", "sv_2017");
        assert_eq!(stage, tree, "ignored: the stage's inactive arm by keyword");
        assert_eq!(tree["events"][1]["detail"], "inactive directive `timescale`");
    }

    #[test]
    fn an_ignored_group_is_still_lexed_by_the_grammar() {
        // `.5`(x): IEEE 1800-2017 §22.6 — an ignored group "shall still follow the SystemVerilog
        // lexical conventions"; the stage skips without lexing, the grammar refuses an open string
        let text = "`ifdef DNE\ninitial $display(\"unterminated);\n`endif\nmodule m; endmodule\n";
        assert!(preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).is_ok(), "the stage passes it");
        let refused = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("the grammar refuses it");
        // (d) part 2: the clause, on the line the grammar names (ispras `test_19_03_01_2.v:13`)
        assert!(refused.message.contains("an unterminated string literal at t.sv:2"), "{}", refused.message);
        assert!(refused.message.contains("§22.6"), "{}", refused.message);
        assert_eq!(refused.line, Some(2));
    }

    #[test]
    fn a_string_or_block_comment_left_open_in_live_text_is_refused_with_the_lexical_clause() {
        // (d) part 2: sv2v `error/string_literal_eof.sv`, `error/block_comment_eof.sv`, verilator
        // `t_preproc_cmtend_bad.v`, `t_fuzz_eof_bad.v` — the stage passed them to the parser
        let open_string = preprocess_str("t.sv", "logic a;\n  initial $lay(*Hello!=n\");\nlogic b;\n", &ctx(Engine::Tree, "sv_2017")).expect_err("open string");
        assert!(open_string.message.contains("an unterminated string literal at t.sv:2"), "{}", open_string.message);
        let open_comment = preprocess_str("t.sv", "logic a;\n/* Blah\nlogic b;\n", &ctx(Engine::Tree, "sv_2017")).expect_err("open comment");
        assert!(open_comment.message.contains("an unterminated block comment opened at t.sv:2"), "{}", open_comment.message);
        assert!(open_comment.message.contains("§5.4"), "{}", open_comment.message);
        // an escaped newline continues a string (§5.9), a `" token is one lexeme, a closed comment is layout
        for text in ["logic a = \"abc \\\n def\";\n", "`define S(x) `\"x`\"\nlogic s = `S(1);\n", "/* a */ logic a; /* b\n c */\n"] {
            assert!(preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).is_ok(), "{:?}", text);
        }
    }

    #[test]
    fn a_directive_the_production_does_not_derive_is_refused_with_its_clause() {
        // (d) part 2: the first lane reading's movers — each a directive the stage passed to the
        // parser unread; the tree names the production (sv-tests chapter-22 and verilator rows)
        let refused = |text: &str, profile: &str| preprocess_str("t.sv", text, &ctx(Engine::Tree, profile)).expect_err(text);
        let cases: [(&str, &str, &str); 9] = [
            ("`line 1 \"somefile\" 3\n", "sv_2017", "invalid `line directive at t.sv:1: IEEE 1800-2017 / 1800-2023 §22.12 Syntax 22-9"),
            ("`line 1 somefile 2\n", "sv_2017", "invalid `line directive at t.sv:1"),
            ("`default_nettype invalid\n", "sv_2017", "invalid `default_nettype directive at t.sv:1: IEEE 1800-2017 / 1800-2023 §22.8 Syntax 22-7"),
            ("`unconnected_drive pull2\n", "sv_2017", "invalid `unconnected_drive directive at t.sv:1: IEEE 1800-2017 / 1800-2023 §22.9"),
            ("`unconnected_drive\n", "sv_2017", "invalid `unconnected_drive directive at t.sv:1"),
            ("`timescale frump\n", "sv_2017", "invalid `timescale directive at t.sv:1: IEEE 1800-2017 / 1800-2023 §22.7 Syntax 22-6"),
            ("`pragma\n", "sv_2017", "invalid `pragma directive at t.sv:1: IEEE 1800-2017 / 1800-2023 §22.11 Syntax 22-8"),
            ("`begin_keywords \"VAMS-2.3\"\n", "sv_2017", "unrecognized version_specifier \"VAMS-2.3\" — IEEE 1800-2017 / 1800-2023 §22.14"),
            ("`begin_keywords \"1800-2023\"\n", "sv_2017", "version_specifier \"1800-2023\" is not one this edition's Syntax 22-10 lists"),
        ];
        for (text, profile, clause) in cases {
            let err = refused(text, profile);
            assert!(err.message.contains(clause), "{:?}: {}", text, err.message);
            assert_eq!(err.line, Some(1), "{:?}", text);
        }
        assert_eq!(refused("`begin_keywords \"VAMS-2.3\"\n", "sv_2017").kind, RefusalKind::KeywordsRegion);
        // the edition reads: 1800-2023's own specifier is admitted under its profile (both readers)
        for engine in [Engine::Stage, Engine::Tree] {
            let out = preprocess_str("t.sv", "`begin_keywords \"1800-2023\"\nlogic a;\n`end_keywords\n", &ctx(engine, "sv_2023")).expect("admitted under sv_2023");
            assert!(out.text.contains("logic a;"), "{}", out.text);
        }
        // `.5`(y): the parenthesized condition under 1800-2017 names its edition
        let y = refused("`ifdef (A)\nlogic a;\n`endif\n", "sv_2017");
        assert!(y.message.contains("a parenthesized condition is IEEE 1800-2023 §22.6 syntax"), "{}", y.message);
    }

    #[test]
    fn an_include_an_expansion_produced_ends_at_its_filename_and_a_source_line_keeps_section_22_4() {
        // (d) part 2, the director's reading of 2026-10-21: sv-tests `22.4--include_via_define.sv:19` —
        // `DO_INCLUDE("f") `DO_INCLUDE("f") expands to two `include directives on ONE line; the directive an
        // expansion produced ends at its filename and the rest is the next logical line (the stage's reading,
        // the suite's expectation), while §22.4's "only white space or a comment" governs a SOURCE line (the
        // (c) adjudication, unchanged: the tree refuses, the stage carried the text as the next line)
        let provider = Arc::new(MemoryFileProvider::new().with_file("inc.svh", b"logic inc;\n".to_vec()));
        let text = "`define DO(FN) `include FN\n`DO(\"inc.svh\") `DO(\"inc.svh\")\nmodule top; endmodule\n";
        let to_json = |output: PreprocessedOutput| serde_json::to_value(crate::preprocessing_stage::StageOutput::from(output)).unwrap();
        let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017").with_file_provider(provider.clone())).expect("the stage reads both");
        let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017").with_file_provider(provider.clone())).expect("the tree reads both");
        assert_eq!(tree.text.matches("logic inc;").count(), 2, "{}", tree.text);
        let (s, t) = (to_json(stage), to_json(tree));
        for key in ["text", "source_map", "diagnostics", "included_files"] {
            assert_eq!(s[key], t[key], "{key}");
        }
        // the Include event's detail is the directive's remainder as each reader recorded it: the stage's
        // carried the tail that became the next line, the tree's is the directive's own (the decided
        // reading) — pinned; everything else about the events is equal
        let (se, te) = (s["events"].as_array().unwrap(), t["events"].as_array().unwrap());
        assert_eq!(se.len(), te.len(), "{:?}\n{:?}", se, te);
        let mut first_include = true;
        for (a, b) in se.iter().zip(te) {
            if a["kind"] == "include" && first_include {
                first_include = false;
                assert_eq!(a["detail"], "\"inc.svh\" `include \"inc.svh\"\n");
                assert_eq!(b["detail"], "\"inc.svh\"\n");
                assert_eq!((&a["file"], &a["line"], &a["active"]), (&b["file"], &b["line"], &b["active"]));
            } else {
                assert_eq!(a, b);
            }
        }
        let source_line = "`include \"inc.svh\" logic after;\n";
        assert!(preprocess_str("t.sv", source_line, &ctx(Engine::Stage, "sv_2017").with_file_provider(provider.clone())).is_ok(), "the stage carries the text as the next line");
        let refused = preprocess_str("t.sv", source_line, &ctx(Engine::Tree, "sv_2017").with_file_provider(provider)).expect_err("the tree refuses a source line");
        assert_eq!(refused.kind, RefusalKind::IncludeMalformed);
        assert!(refused.message.contains("invalid `include directive at t.sv:1: text after the filename — IEEE 1800-2017 / 1800-2023 §22.4"), "{}", refused.message);
        assert_eq!(reline_expanded_includes("`include \"a.svh\" `include \"b.svh\" // c\nx\n"), "`include \"a.svh\"\n `include \"b.svh\" // c\nx\n");
        assert!(matches!(reline_expanded_includes("`include \"a.svh\" // c\n"), Cow::Borrowed(_)));
        // and on a source line, under both readers' own words: the stage's include reader refuses a bad path alike
        for text in ["`include '/dev/null'\n", "`include <foo\n"] {
            let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage");
            let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree");
            assert_eq!((stage.kind, &stage.message, stage.line), (tree.kind, &tree.message, tree.line), "{:?}", text);
        }
    }

    #[test]
    fn a_stray_macro_string_token_inside_an_untiled_group_is_refused_with_the_stages_clause() {
        // (d) part 2: verilator `t_pp_display.v:40` — the grammar stops INSIDE the `ifndef group, so the
        // first untiled line is the `ifndef; the stage's post-pass runs over the line the grammar names
        let text = "logic a;\n`ifndef NC\n  $display(`\"standalone`\");\n`endif\n";
        let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage");
        let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree");
        assert!(stage.message.contains("outside macro text at t.sv:3"), "{}", stage.message);
        assert_eq!((stage.kind, &stage.message), (tree.kind, &tree.message));
    }

    #[test]
    fn an_empty_formal_list_is_refused_alike_by_both_readers() {
        // `.5`(ab) closes for the tree: verilator `t_timing_split.v:20`, sv2v `error/macro_args_empty.sv`
        for text in ["`define foo8() 8\nwire [`foo8():0] w;\n", "  `define foo8() \\\n  8\n"] {
            let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage");
            let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree");
            assert_eq!((stage.kind, &stage.message, stage.line), (tree.kind, &tree.message, tree.line), "{:?}", text);
            assert!(tree.message.contains("an empty formal argument list `()`"), "{}", tree.message);
            assert_eq!(tree.kind, RefusalKind::DefineMalformed);
        }
    }

    #[test]
    fn an_actual_list_is_delimited_alike_by_both_readers() {
        // `.5`(ac) for the tree: one scanner delimits a usage's actuals, a define's defaults and the
        // continuation question under both readers (§22.5.1's matched pairs, strings and escaped
        // identifiers; the svpp grammar lexes a usage's actuals to the same sentence, ledger `SVPP-0015`,
        // and only TILES the define — both readers read its formals with the stage's define reader).
        let text = "`define M(a) a\n`define P(p, a = x[)], b = \\y) ) p a b\nwire [`M(\\x) ):0] w;\nA `M(3[)]) `M({x)}) `M(\")\")\nB `P(0) `P(0, 1)\nC `P(1,\n  2[)])\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        let out = tree["text"].as_str().unwrap();
        assert!(out.contains("wire [\\x):0] w;\n"), "{out}");
        assert!(out.contains("A 3[)] {x)} \")\"\n"), "{out}");
        assert!(out.contains("B 0 x[)] \\y) 0 1 \\y)\n"), "{out}");
        assert!(out.contains("C 1 2[)] \\y)"), "{out}");
    }

    #[test]
    fn the_item_loop_enters_the_fused_twin_under_the_expanders_own_configuration() {
        // `ENGINE-UNIVERSAL-SERVICES.121` L0: with the expander's logger (a no-op unless a trace
        // verbosity is set) and no instrument observed, `parse()`'s predicate holds and the item loop
        // runs the fused twin; the readings are identical by construction — the replay bank, the 62 rows
        // and the sampled sv_2017 sweep re-read in the slice's chain say so for the corpus.
        let arena = NodeArena::new();
        let content = "`define A 1\nA\n";
        let mut parser = SystemverilogPreprocessorParser::new(content, &arena, runtime_logger_box("svpp.expander"));
        parser.set_grammar_profile(Some("sv_2017"));
        assert!(parser.enter_bare_parse(), "the expander's configuration admits the twin");
        let items = match parse_items(content, &arena, "sv_2017") {
            Ok(items) => items,
            Err(_) => panic!("the two lines tile"),
        };
        assert_eq!(items.last().map(|item| item.range.end), Some(content.len()));
    }

    #[test]
    fn a_usage_whose_list_never_closes_says_why_under_both_readers() {
        // `.5`(ad): "used without a complete argument list" names WHY the list did not close, from the
        // scanner's own state, at the one site both readers share. sv2v `lex/macro_arg_escape.sv:4`
        // `` `PRINT(\\) `` is the LRM's escaped identifier — §5.6.1 runs it from the backslash to white
        // space, §22.5.1 keeps the `)` inside it — so the list never closes; an open inner pair and a
        // plain end of input are the other causes. The verdict is unchanged (the tolerant lane reading,
        // `-0066`): the LRM's, under every profile; Verilator and Icarus apply no such rule in an actual.
        let define = "`define PRINT(str) initial $display(`\"str`\");\n";
        for (text, needles) in [
            (
                "`PRINT(\\\\)\nendmodule\n",
                vec![
                    "the escaped identifier `\\\\)` at t.sv:2 runs from its backslash to white space",
                    "the `)` inside it is the identifier's, not the list's",
                    "write `\\\\ )`, and the actual is `\\\\`",
                ],
            ),
            ("`PRINT([1,2)\n", vec!["the `[` opened at t.sv:2 is not closed before the end of the input"]),
            ("`PRINT(1,\n", vec!["the input ends at t.sv:2 before its `)`"]),
        ] {
            let text = format!("{define}{text}");
            let stage = preprocess_str("t.sv", &text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage refuses");
            let tree = preprocess_str("t.sv", &text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree refuses");
            assert_eq!((stage.kind, &stage.message, stage.line), (tree.kind, &tree.message, tree.line), "{text:?}");
            assert!(tree.message.contains("is used without a complete argument list at t.sv:2"), "{}", tree.message);
            assert!(tree.message.contains("; the list opened at t.sv:2 never closes: "), "{}", tree.message);
            for needle in needles {
                assert!(tree.message.contains(needle), "{text:?}: {}", tree.message);
            }
        }
        // a string literal left open inside an actual: the tree's lexeme reader refuses it first (§5.9,
        // `-0063`), the stage reaches the shared site and names the open string — the same verdict
        // (`pp_fail`) for a different reason, the class of `-0061`'s seven rows
        let text = format!("{define}`PRINT(\"abc)\n");
        let stage = preprocess_str("t.sv", &text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage refuses");
        let tree = preprocess_str("t.sv", &text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree refuses");
        assert!(stage.message.contains("the string literal opened at t.sv:2 is not closed before the end of the input"), "{}", stage.message);
        assert!(tree.message.contains("an unterminated string literal at t.sv:2"), "{}", tree.message);
        // the spelling the message points to reads the actual `\\`, the text Verilator and Icarus print
        let (stage, tree) = both(&format!("{define}module top;\n`PRINT(\\\\ )\nendmodule\n"), "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("initial $display(\"\\\\\");\n"), "{}", tree["text"]);
    }

    #[test]
    fn a_usage_whose_actual_holds_a_lexeme_spanning_lines_is_one_logical_line_under_both_readers() {
        // (d) part 3 (v): the grammar's text run lexes a continued string, a block comment and a 1800-2023
        // triple-quoted string as ONE lexeme, so the item spans physical lines; the per-line reading fed
        // each line to `plain_line` without the stage's continuation question, and a function-like usage
        // whose actual held one was refused "used without a complete argument list" — OpenTitan
        // `dv_base_reg.sv:178`, `uart_scoreboard.sv:490` under the sv_2023 lane reading (`-0061`)
        let define = "`define M(a, b) $display(a, b)\n`define T(a, b, c) $display(a, b, c)\n";
        let cases: [(&str, &str, &str); 5] = [
            // a string continued by a backslash-newline (§5.9), both editions
            ("initial `M(\"x\", \"abc\\\ndef\");\n", "sv_2017", "initial $display(\"x\", \"abc\\\ndef\");\n"),
            ("initial `M(\"x\", \"abc\\\ndef\");\n", "sv_2023", "initial $display(\"x\", \"abc\\\ndef\");\n"),
            // the OpenTitan shape: the continued string is the third actual, an apostrophe and parentheses in it
            ("`T(m.size(), 1, \"more than one field.\\\n  use field's add() instead.\")\n", "sv_2023", "$display(m.size(), 1, \"more than one field.\\\n  use field's add() instead.\")\n"),
            // a block comment spanning lines inside the actuals
            ("initial `M(x, /* c\n d */ y);\n", "sv_2017", "initial $display(x, /* c\n d */ y);\n"),
            // a 1800-2023 triple-quoted string spanning lines inside the actuals
            ("initial `M(\"x\", \"\"\"ab\ncd\"\"\");\n", "sv_2023", "initial $display(\"x\", \"\"\"ab\ncd\"\"\");\n"),
        ];
        for (text, profile, expected) in cases {
            let (stage, tree) = both(&format!("{define}{text}"), profile);
            assert_eq!(stage, tree, "{text:?} under {profile}");
            assert!(tree["text"].as_str().unwrap().contains(expected), "{text:?}: {}", tree["text"]);
        }
        // the usage closes on the first line of the next item, and that item's other line is read on its
        // own, as the stage's physical-line loop reads it
        let (stage, tree) = both("`define M(a, b) a b\n`M(x,\n  y) \"p\\\nq\"\nlogic z;\n", "sv_2017");
        assert_eq!(stage, tree);
    }

    #[test]
    fn a_directive_whose_arguments_follow_on_the_next_line_is_refused_by_section_22_2_under_1800_2023() {
        // (d) part 3 (i): the grammar holds a directive to its line under the 2023 profiles (§22.2) and not
        // under 1800-2017; the clause pass named the grammar's byte alone for iverilog `br_gh782b/c/f.v`,
        // whose directives follow a leading block comment with their arguments on the next lines
        let refused = |text: &str| preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2023")).expect_err(text);
        let cases: [(&str, &str); 7] = [
            ("`timescale\n1ns / 1ps\nmodule m; endmodule\n", "invalid `timescale directive at t.sv:1: the directive's line carries none of its arguments — IEEE 1800-2023 §22.2"),
            ("/* comment */ `timescale /* comment */ // comment\n/* comment */ 1          /* comment */ // comment\ns / 100 ms\nmodule m; endmodule\n", "invalid `timescale directive at t.sv:1: the directive's line carries none of its arguments"),
            ("`default_nettype\nwire\nmodule m; endmodule\n", "invalid `default_nettype directive at t.sv:1: the directive's line carries none of its arguments"),
            ("/* comment */`unconnected_drive/*\n   comment */\n/* comment */pull1/*\n   comment */\nmodule m; endmodule\n", "invalid `unconnected_drive directive at t.sv:1: the directive's line carries none of its arguments"),
            ("`begin_keywords\n\"1800-2017\"\nmodule m; endmodule\n`end_keywords\n", "invalid `begin_keywords directive at t.sv:1: the directive's line carries none of its arguments"),
            ("`define X 1\n`undef\nX\n", "invalid `undef directive at t.sv:2: the directive's line carries none of its arguments"),
            ("`ifdef\nX\nlogic a;\n`endif\n", "invalid `ifdef directive at t.sv:1: the directive's line carries none of its arguments"),
        ];
        for (text, clause) in cases {
            let err = refused(text);
            assert!(err.message.contains(clause), "{text:?}: {}", err.message);
            assert!(err.message.contains("shall be all on one line"), "{}", err.message);
        }
        // 1800-2017 has no such sentence: the clause never fires, and the three directives the stage passes
        // to the parser unread expand to the stage's text under the tree
        for (text, _) in cases {
            if let Err(err) = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")) {
                assert!(!err.message.contains("shall be all on one line"), "{text:?}: {}", err.message);
            }
        }
        for (text, _) in &cases[..4] {
            let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect("stage");
            let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect("tree under sv_2017");
            assert_eq!(stage.text, tree.text, "{text:?}");
        }
    }

    #[test]
    fn a_formal_list_that_continues_on_the_next_line_names_section_22_2_under_1800_2023() {
        // (d) part 3 (ii): the eight sv_2023 define rows — OpenTitan `cip_base_vseq__tl_errors.svh:8`, sv2v
        // `dimensions.v:13`, verilator `t_array_pattern_concat.v:8`, `t_property_until.v:8`,
        // `t_preproc_def09.v:61` — are one class: a formal list over physical lines without the macro text's
        // backslash continuation; 1800-2023 §22.2 refuses it, 1800-2017 (no such sentence) reads it
        let text = "`define checkh(gotv,\n               expv) do if ((gotv) !== (expv)) $stop; while(0)\n`checkh(1, 2)\n";
        let err = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2023")).expect_err("sv_2023 refuses");
        assert!(
            err.message.contains("invalid `define directive at t.sv:1: the formal argument list continues on the next line — IEEE 1800-2023 §22.2"),
            "{}",
            err.message
        );
        assert_eq!(err.kind, RefusalKind::DefineMalformed);
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("do if ((1) !== (2)) $stop; while(0)\n"), "{}", tree["text"]);
    }

    #[test]
    fn a_triple_quoted_string_left_open_reaches_the_end_of_the_file_with_its_clause() {
        // (d) part 3 (i): verilator `t_parse_eof_qqq_bad.v`, `t_preproc_eof_qqq_bad.v` — the lexical clause
        // broke out of the line on an unclosed `"""` (it may span lines) and the refusal named the byte alone
        let err = preprocess_str("t.sv", "logic a;\n\"\"\"str\n", &ctx(Engine::Tree, "sv_2023")).expect_err("open");
        assert!(
            err.message.contains("an unterminated triple-quoted string literal opened at t.sv:2 reaches the end of the file — IEEE 1800-2023 §5.9 Syntax 5-3"),
            "{}",
            err.message
        );
        assert!(preprocess_str("t.sv", "logic a;\n\"\"\"str\nmore\"\"\"\nlogic b;\n", &ctx(Engine::Tree, "sv_2023")).is_ok());
        // under 1800-2017 `"""` is `""` and an unterminated `"`: the §5.9 single-line clause
        let err17 = preprocess_str("t.sv", "logic a;\n\"\"\"str\n", &ctx(Engine::Tree, "sv_2017")).expect_err("open");
        assert!(err17.message.contains("an unterminated string literal at t.sv:2"), "{}", err17.message);
    }

    #[test]
    fn a_formal_list_over_lines_is_admitted_under_the_tolerant_profile_and_refused_under_sv_2023() {
        // SV-CORPUS-GRAD.13c.2v.22 / PGEN-SV-CORPUS-GRAD-0474: the family's sixth tolerated spelling — a `define`'s
        // formal argument list continued over physical lines is read under `sv_2023_tolerant` as 1800-2017 reads
        // it (the grammar's `tolerated_formal_newline`), and the strict `sv_2023` keeps refusing it by §22.2, the
        // refusal naming the profile that admits it. RED on the 1.0.9 generated parser (the tolerant profile refused).
        let text = "`define checkh(gotv,\n               expv) do if ((gotv) !== (expv)) $stop; while(0)\n`checkh(1, 2)\n";
        let (stage, tree) = both(text, "sv_2023_tolerant");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("do if ((1) !== (2)) $stop; while(0)\n"), "{}", tree["text"]);
        let err = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2023")).expect_err("sv_2023 refuses");
        assert!(err.message.contains("IEEE 1800-2023 §22.2"), "{}", err.message);
        assert!(err.message.contains("--profile sv_2023_tolerant"), "{}", err.message);
        // the boundary: a backslash inside the list and a comment inside it stay refused under the tolerant profile
        for form in ["`define M(a, \\\n  b) a+b\n", "`define M(a,\n  /* c */ b) a+b\n"] {
            assert!(preprocess_str("t.sv", form, &ctx(Engine::Tree, "sv_2023_tolerant")).is_err(), "{form:?}");
        }
    }

    #[test]
    fn a_block_comment_spanning_lines_is_mapped_line_by_line_as_the_stage_maps_it() {
        // (d) part 2, the identity sweep: the lexed text run carries a block comment as one lexeme,
        // so one item spanned the comment's lines and the tree's source map and events were coarser
        // than the stage's on 17 of the first 277 corpus rows (VeeR `axi_crossbar.v`, black-parrot
        // `bp_common_core_if.svh`) — the text identical. Live, inactive, a closing line with a tail
        // that is text, one that is a macro use, and a second comment opening in the tail.
        let text = "`define W 8\n/* header\n * line two `W stays\n * line three\n */\nlogic [`W-1:0] a; /* b\n c */ logic [`W:0] d;\n/* e\n f */ /* g\n h */\n`ifdef DNE\n/* i\n j\n k */ logic z;\n`endif\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains(" * line two `W stays\n"), "{}", tree["text"]);
        assert!(tree["text"].as_str().unwrap().contains("logic [8:0] d;"), "{}", tree["text"]);
        // the stage's event is for a line strictly INSIDE the comment (not the opening line, not the
        // closing one): lines 3 – 4 of the header (live) and ` j` of the ignored comment (inactive)
        let block: Vec<(u64, bool)> = tree["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["detail"] == "block comment")
            .map(|e| (e["line"].as_u64().unwrap(), e["active"].as_bool().unwrap()))
            .collect();
        assert_eq!(block, vec![(3, true), (4, true), (13, false)], "{:?}", tree["events"]);
        // a string continued by a backslash-newline (§5.9) and, under 1800-2023, a triple-quoted
        // string spanning lines (§5.9.1) are one lexeme each — the stage reads their physical lines
        // (iverilog `string12.v:4`, verilator `t_display.v:175`, the sweep's five continued-string rows)
        let continued = "`define W 8\n  if (\"this matches\" == \"this\\\n matches\") $display(\"PASSED\");\n  x = `W;\n";
        let (stage, tree) = both(continued, "sv_2017");
        assert_eq!(stage, tree);
        assert_eq!(tree["source_map"].as_array().unwrap().len(), 3, "{:?}", tree["source_map"]);
        let triple = "`define W 8\n  $display(\"\"\"First \"quoted\"\nsecond\"\"\");\n  x = `W;\n";
        let (stage, tree) = both(triple, "sv_2023");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("x = 8;"), "{}", tree["text"]);
    }

    #[test]
    fn an_unterminated_conditional_is_refused_by_the_grammar() {
        // (d) part 2: with the stage's own clause, kind and message (sv2v `error/unmatched_ifdef.sv`)
        for text in ["`ifdef A\nlogic a;\n", "`ifdef A\n`ifdef B\nlogic a;\n`endif\n", "`ifndef FOO\nlogic a;\n`else\nlogic b;\n"] {
            let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage");
            let refused = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("unterminated");
            assert_eq!(refused.kind, RefusalKind::UnterminatedConditional);
            assert_eq!((stage.kind, &stage.message, stage.line), (refused.kind, &refused.message, refused.line), "{:?}", text);
            assert!(refused.message.contains("unterminated conditional block in 't.sv'"), "{}", refused.message);
        }
    }

    #[test]
    fn nested_conditionals_with_defines_inside_match_the_stage() {
        let text = "`ifndef G\n`define G\n`ifdef G\n`define W 4\n`else\n`define W 8\n`endif\n`endif\nlogic [`W-1:0] v;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        assert!(tree["text"].as_str().unwrap().contains("logic [4-1:0] v;"));
    }

    // ── (c): includes and `line` ────────────────────────────────────────────────────────────

    fn both_with(text: &str, profile: &str, provider: Arc<MemoryFileProvider>) -> (serde_json::Value, serde_json::Value, PreprocessedOutput) {
        let ctx_for = |engine| {
            PreprocessContext { profile: Some(profile.to_string()), engine, ..PreprocessContext::default() }
                .with_file_provider(provider.clone())
        };
        let stage = preprocess_str("top.sv", text, &ctx_for(Engine::Stage)).expect("stage");
        let tree = preprocess_str("top.sv", text, &ctx_for(Engine::Tree)).expect("tree");
        let to_json = |o: PreprocessedOutput| serde_json::to_value(crate::preprocessing_stage::StageOutput::from(o)).unwrap();
        (to_json(stage), to_json(tree.clone()), tree)
    }

    #[test]
    fn includes_from_the_provider_match_the_stage_and_list_the_files_in_order() {
        let provider = Arc::new(
            MemoryFileProvider::new()
                .with_file("inc.svh", b"`define FROM_INC 3\nlogic from_inc;\n".to_vec())
                .with_file("deep.svh", b"`include \"inc.svh\"\nlogic deep;\n".to_vec()),
        );
        let text = "`include \"deep.svh\"\nlogic [`FROM_INC:0] a;\n`ifdef NOPE\n`include \"missing.svh\"\n`endif\n`define P \"inc.svh\"\n`include `P\n`include <inc.svh>\n";
        let (stage, tree, out) = both_with(text, "sv_2017", provider);
        assert_eq!(stage, tree);
        assert_eq!(out.text, "logic from_inc;\nlogic deep;\nlogic [3:0] a;\nlogic from_inc;\nlogic from_inc;\n");
        assert_eq!(out.included_files, vec!["top.sv", "deep.svh", "inc.svh"], "every file read, once, the unit file first");
        assert!(out.events.iter().any(|e| e.kind == super::super::super::preprocessor::PreprocessorEventKind::Include && !e.active));
    }

    #[test]
    fn a_comment_after_an_include_belongs_to_the_directive_not_to_the_text() {
        // §22.4: only white space or a comment may follow the filename. The grammar reads the comment
        // as the directive's tail; the stage's include arm carries anything non-blank after the
        // filename as the NEXT logical line (`include_directive_remainder`), so it emits ` // c` as
        // a text line AFTER the included file's output. Adjudicated for the tree: the comment is the
        // directive's, and the included output stands where the directive stood.
        let provider = Arc::new(MemoryFileProvider::new().with_file("inc.svh", b"logic from_inc;\n".to_vec()));
        let ctx_for = |engine| PreprocessContext { profile: Some("sv_2017".into()), engine, ..PreprocessContext::default() }.with_file_provider(provider.clone());
        let text = "`include \"inc.svh\" // c\nlogic q;\n";
        let stage = preprocess_str("top.sv", text, &ctx_for(Engine::Stage)).expect("stage");
        let tree = preprocess_str("top.sv", text, &ctx_for(Engine::Tree)).expect("tree");
        assert_eq!(tree.text, "logic from_inc;\nlogic q;\n");
        assert_eq!(stage.text, "logic from_inc;\n // c\nlogic q;\n", "the stage's reading, pinned so a change is seen");
        assert_eq!(stage.included_files, tree.included_files);
        assert_eq!(stage.events.len(), tree.events.len() + 1, "the stage's extra passthrough of the comment");
    }

    #[test]
    fn a_guarded_self_include_nests_once_and_an_unguarded_one_is_refused_alike() {
        let guarded = Arc::new(MemoryFileProvider::new().with_file("self.svh", b"`ifndef SELF\n`define SELF\n`include \"self.svh\"\nlogic once;\n`endif\n".to_vec()));
        let (stage, tree, out) = both_with("`include \"self.svh\"\n", "sv_2017", guarded);
        assert_eq!(stage, tree);
        assert_eq!(out.text, "logic once;\n");
        let unguarded = Arc::new(MemoryFileProvider::new().with_file("self.svh", b"`include \"self.svh\"\n".to_vec()));
        let ctx_for = |engine| PreprocessContext { profile: Some("sv_2017".into()), engine, ..PreprocessContext::default() }.with_file_provider(unguarded.clone());
        let stage = preprocess_str("top.sv", "`include \"self.svh\"\n", &ctx_for(Engine::Stage)).expect_err("stage nesting");
        let tree = preprocess_str("top.sv", "`include \"self.svh\"\n", &ctx_for(Engine::Tree)).expect_err("tree nesting");
        assert_eq!(stage.kind, RefusalKind::IncludeNesting);
        assert_eq!((stage.kind, &stage.message), (tree.kind, &tree.message));
        let missing = preprocess_str("top.sv", "`include \"nope.svh\"\n", &ctx(Engine::Tree, "sv_2017")).expect_err("missing");
        assert_eq!(missing.kind, RefusalKind::IncludeNotFound);
    }

    #[test]
    fn a_line_directive_moves_the_file_and_line_the_following_text_reports() {
        let text = "int a = `__LINE__;\n`line 100 \"renamed.sv\" 0\nint l = `__LINE__;\nstring f = `__FILE__;\n`ifdef NOPE\n`line 5 \"x.sv\" 0\n`endif\nint m = `__LINE__;\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage, tree);
        let out = tree["text"].as_str().unwrap();
        assert!(out.contains("int a = 1;") && out.contains("int l = 100;") && out.contains("\"renamed.sv\"") && out.contains("int m = 105;"), "{}", out);
        assert_eq!(tree["events"][1]["kind"], "line_directive");
        assert_eq!(tree["events"][1]["detail"], "100 \"renamed.sv\"");
    }

    #[test]
    fn a_zero_line_number_is_refused_by_the_grammar_where_the_stage_consumed_it() {
        // `.5`(w): §22.12 "a positive integer"; the grammar's `line_number := /0*[1-9][0-9]*/`
        let text = "`line 0 \"f.sv\" 0\nlogic a;\n";
        assert!(preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).is_ok(), "the stage consumes it");
        let refused = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("the grammar refuses it");
        // (d) part 2: with the clause (sv2v `error/line_level.sv`, sv-tests `22.12--line-illegal-3.sv`)
        assert!(refused.message.contains("invalid `line directive at t.sv:1: IEEE 1800-2017 / 1800-2023 §22.12 Syntax 22-9"), "{}", refused.message);
        assert_eq!(refused.line, Some(1));
    }
}
