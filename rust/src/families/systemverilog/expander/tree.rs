//! `SVPP-EXPANSION.9.3`(a) — the walk over the svpp tree (behind the generated parser).
//!
//! The items are parsed one at a time by driving the generated `parse_pp_item` ([`parse_items`]):
//! the node each call returns carries its own span, so `content[span]` is the item's exact text —
//! what the stage's loop saw as its raw line(s), terminator included — while the shaped `body`
//! gives the words the engine needs (the kind, a macro's name). Every item kind this sub-slice
//! does not read is refused by name ([`deferred`]) with the sub-slice that brings it.
//!
//! `SVPP-EXPANSION.9.3`(d) part 3 slice B — [`expand_text`] first asks for the reading in which a
//! conditional is read once (`conditions::read_items_once`); [`parse_items`] is the grammar's
//! whole-rule reading, kept for a text that reading gives up on.

use super::super::keyword_versions::version_for_profile;
use super::super::standard_citations::Standard;
use super::super::preprocessor::{
    IncludePathPolicy, Joins, LineCarry, MacroRedefinitionPolicy, OpenString, PreprocessorEventKind, PreprocessorState, RefusalKind,
    RefusalSite, UndefinedMacroPolicy, preprocess_text_internal,
    contains_line_start_backtick, define_formal_list_unclosed, define_leaves_block_comment_open_joined, expand_builtin_macro,
    expand_directive_argument, expand_macros_in_text, has_unclosed_function_macro_invocation,
    include_directive_remainder, line_carry, macro_text_open_string_joined, open_triple_quoted_string_close,
    define_line_continues, line_has_continuation, parse_define_directive_joined, Lex, parse_directive_line, parse_include_directive,
    parse_line_directive, parse_macro_name_token, preprocess_file_internal, protect_pragma_has_keyword,
    reads_1800_2023, refuse_lone_backtick, resolve_include_path, split_lines_preserve_terminator, strip_line_continuation,
    without_last_line_end, block_comment_in_macro_text_message, unterminated_protected_envelope_message,
    WhiteSpace, WHITE_SPACE_IN_A_LINE, after_inline_trivia, comment_before_a_directive,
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
    /// A conditional's branches when the item loop read them itself, piece by piece
    /// (`conditions::read_items_once`); `None` for a conditional the grammar parsed as one
    /// `pp_item`, which `conditions::conditional_item` re-reads, and for every other kind.
    pub conditional: Option<Box<super::conditions::Conditional<'input>>>,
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
            Ok(_) if parser.spent_stack_position().is_some() => {
                return Err(ParseFailure {
                    items,
                    at,
                    furthest: parser.furthest_position(),
                    message: "the item nests deeper than this parse can follow".to_string(),
                });
            }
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
                    conditional: None,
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
#[cfg(test)]
pub(super) fn join_physical_lines(text: &str, lrm_2023: bool, standard: Standard) -> String {
    join_physical_lines_marked(text, lrm_2023, standard).0
}

/// [`join_physical_lines`], with what the join knows and the joined text cannot say (`SV-CORPUS-GRAD.13c.2v.56`,
/// ledger `SVPP-0052`): which `\n` it wrote for a line end that no backslash preceded, and where it left nothing of a
/// backslash-newline ([`Joins`], offsets into the joined text). The define's reader finds the macro strings with it.
pub(super) fn join_physical_lines_marked(text: &str, lrm_2023: bool, standard: Standard) -> (String, Joins) {
    let lines = split_lines_preserve_terminator(text);
    let last = lines.len().saturating_sub(1);
    let mut joined = String::with_capacity(text.len());
    let mut joins = Joins::default();
    // once the formal list is closed, or there is none, no later line opens it again
    let mut formal_list_may_be_open = true;
    for (index, line) in lines.iter().enumerate() {
        if index == last {
            joined.push_str(line);
            break;
        }
        // `SV-CORPUS-GRAD.13c.2v.61` (ledger `SVPP-0057`): while the formal list is open a line end is the list's
        // white space and a backslash before it is a character (`SVPP-EXPANSION.5`(a): the list closes at its `)`,
        // "only then does the macro TEXT's own backslash-newline rule apply"). The older reader and the grammar's
        // tree read it so. Through service 1.1.4 this joiner asked for a continuation first and dropped that
        // backslash: for `` `define M(p = \a\ `` and `) p` on the next line the default was `\a` here and `\a\`
        // there, and a usage of the default named two macros.
        if formal_list_may_be_open {
            let before = joined.len();
            joined.push_str(line);
            let open = define_formal_list_unclosed(&joined, standard);
            joined.truncate(before);
            if open {
                joined.push_str(without_last_line_end(line));
                joins.hard_nls.push(joined.len());
                joined.push('\n');
                continue;
            }
            formal_list_may_be_open = false;
        }
        // `SV-CORPUS-GRAD.13c.2v.50`: a line end inside a 1800-2023 triple-quoted string is the string's (§22.5.1), or,
        // where a backslash of the string's precedes it, §5.9's escaped newline, omitted with its backslash
        if lrm_2023 && (line.contains("\"\"\"") || joined.contains("\"\"\"")) {
            let before = joined.len();
            joined.push_str(line);
            match macro_text_open_string_joined(&joined, Lex::SV2023, &joins) {
                Some(OpenString::Triple { escaped_line_end: false }) => {
                    joined.truncate(before);
                    joined.push_str(line.trim_end_matches(['\r', '\n']));
                    joins.hard_nls.push(joined.len());
                    joined.push('\n');
                    continue;
                }
                Some(OpenString::Triple { escaped_line_end: true }) => {
                    joined.truncate(before);
                    joined.push_str(strip_line_continuation(line));
                    joins.seams.push(joined.len());
                    continue;
                }
                _ => joined.truncate(before),
            }
        }
        if line_has_continuation(line) {
            joined.push_str(strip_line_continuation(line));
            if lrm_2023 && macro_text_open_string_joined(&joined, Lex::SV2023, &joins).is_some() {
                // nothing is left of the continuation: the two bytes it stood between are no token
                joins.seams.push(joined.len());
            } else {
                joined.push('\n');
            }
        } else {
            // a line end that no backslash preceded: the grammar's item goes on past it (a block comment carried it)
            joined.push_str(line.trim_end_matches(['\r', '\n']));
            joins.hard_nls.push(joined.len());
            joined.push('\n');
        }
    }
    (joined, joins)
}

/// `SV-CORPUS-GRAD.13c.2v.55` (ledger `SVPP-0051`): the characters of its physical line that stand before `item`
/// (0 for an item that begins its line, and for the items of a re-entered expansion, which has no line of the file).
fn item_column_base(walk: &Walk<'_, '_>, start: usize) -> usize {
    if walk.line_base.is_some() {
        return 0;
    }
    walk.content.get(walk.lines.line_start(start)..start).map_or(0, |before| before.chars().count())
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
        state.expansion,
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
        state.expansion,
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
    joins: &Joins,
    rest: &str,
    file_path: &Path,
    line_no: usize,
    lrm_2023: bool,
) -> Result<()> {
    // the stage's 2017 refusal, before the arm: the newline ended the macro text inside a comment
    if !lrm_2023 && define_leaves_block_comment_open_joined(joined, Lex::of(false, state.expansion.standard), joins) {
        return Err(refusal(
            RefusalKind::DefineMalformed,
            Some(file_path),
            Some(line_no),
            block_comment_in_macro_text_message(file_path, line_no, state.expansion.standard),
        ));
    }
    state.push_event(PreprocessorEventKind::Define, file_path, line_no, true, rest.to_string());
    // `rest` is a part of `joined`: what the joiner knows of the joined text (`SVPP-0052`), that many bytes further on
    let (name, definition) = parse_define_directive_joined(
        rest,
        &joins.shifted(rest.as_ptr() as usize - joined.as_ptr() as usize),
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
    state.define_by_directive(name, definition);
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
    let argument = if lrm_2023 && rest.trim_white_space_start().starts_with('`') {
        Some(expand_directive_argument(rest, state, exp_file.as_path(), exp_line)?)
    } else {
        None
    };
    let rest: &str = argument.as_deref().unwrap_or(rest);
    if let Some((name, _)) = parse_macro_name_token(rest.trim_white_space_start()) {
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
    let expanded_rest: Option<String> = if rest.trim_white_space_start().starts_with('`') {
        Some(expand_macros_in_text(
            rest,
            &state.macros,
            0,
            &mut state.events,
            exp_file.as_path(),
            exp_line,
            &mut Vec::new(),
            None,
            state.expansion,
        )?)
    } else {
        None
    };
    let rest: &str = expanded_rest.as_deref().unwrap_or(rest);
    let (include_token, is_angle) = parse_include_directive(rest, state.expansion.standard).with_context(|| {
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
            state.expansion,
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
    // … and with the characters of its physical line that stand before it (`.13c.2v.55`, ledger `SVPP-0051`): an
    // item that follows a directive on its line begins after it, and its chunk is mapped to the columns it stands at
    let queue_item = |pending: &mut VecDeque<(String, usize, usize)>, item: &Item<'_>| {
        let first = walk.line_base.unwrap_or_else(|| walk.lines.line_of(item.range.start));
        let first_base = item_column_base(walk, item.range.start);
        for (offset, line) in split_lines_preserve_terminator(&content[item.range.clone()]).into_iter().enumerate() {
            let physical = if walk.line_base.is_some() { first } else { first + offset };
            pending.push_back((line, physical, if offset == 0 { first_base } else { 0 }));
        }
    };
    let mut pending: VecDeque<(String, usize, usize)> = VecDeque::new();
    queue_item(&mut pending, &items[*index]);
    let triple = state.expansion.standard == Standard::Sv2023;
    let mut in_block_comment = false;
    // `SV-CORPUS-GRAD.13c.2v.50`: inside a triple-quoted string every line is the string's, emitted verbatim as its own
    // chunk with a `PassthroughLine` event detailed "string literal"; the closing line's head is a chunk with no event
    // and its tail a logical line again, as for a block comment. Through 1.0.20 each line of the string was expanded.
    let mut in_triple_string = false;
    while let Some((line, physical, base)) = pending.pop_front() {
        if walk.line_base.is_none() {
            state.column_base = base;
        }
        let mut logical = line;
        if in_triple_string {
            match open_triple_quoted_string_close(&logical) {
                None => {
                    state.append_output_chunk(&logical, file_path, physical, 1, logical.chars().count().max(1));
                    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, physical, true, "string literal".to_string());
                    continue;
                }
                Some(close) => {
                    in_triple_string = false;
                    if logical[close..].trim_white_space().is_empty() {
                        state.append_output_chunk(&logical, file_path, physical, 1, logical.chars().count().max(1));
                        continue;
                    }
                    let head = &logical[..close];
                    state.append_output_chunk(head, file_path, physical, 1, head.chars().count().max(1));
                    if walk.line_base.is_none() {
                        state.column_base += head.chars().count();
                    }
                    logical = logical[close..].to_string();
                }
            }
        }
        if in_block_comment {
            match logical.find("*/") {
                None => {
                    state.append_output_chunk(&logical, file_path, physical, 1, logical.chars().count().max(1));
                    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, physical, true, "block comment".to_string());
                    continue;
                }
                Some(close) => {
                    in_block_comment = false;
                    if logical[close + 2..].trim_white_space().is_empty() {
                        state.append_output_chunk(&logical, file_path, physical, 1, logical.chars().count().max(1));
                        continue;
                    }
                    let head = &logical[..close + 2];
                    state.append_output_chunk(head, file_path, physical, 1, head.chars().count().max(1));
                    if walk.line_base.is_none() {
                        state.column_base += head.chars().count();
                    }
                    logical = logical[close + 2..].to_string();
                }
            }
        }
        // the continuation question, after every physical line: a function-like usage whose argument
        // list is still open continues on the next line — of this item, or of the next one
        while has_unclosed_function_macro_invocation(&logical, &state.macros, state.expansion.standard) {
            if pending.is_empty() {
                if *index + 1 >= items.len() {
                    break;
                }
                *index += 1;
                queue_item(&mut pending, &items[*index]);
            }
            let (next, _, _) = pending.pop_front().expect("a queued line");
            logical.push_str(&next);
        }
        plain_line(state, walk, &logical, file_path, physical, depth)?;
        let carry = line_carry(&logical, triple);
        in_block_comment = carry == LineCarry::BlockComment;
        in_triple_string = carry == LineCarry::TripleQuotedString;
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
    let triple = state.expansion.standard == Standard::Sv2023;
    let mut in_block_comment = false;
    let mut in_triple_string = false;
    for (offset, line) in lines.iter().enumerate() {
        let physical = walk.line_base.unwrap_or(line_no + offset);
        if in_triple_string {
            match open_triple_quoted_string_close(line) {
                None => {
                    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, physical, false, "string literal".to_string());
                    continue;
                }
                Some(close) => {
                    in_triple_string = false;
                    let tail = &line[close..];
                    if tail.trim_white_space().is_empty() {
                        continue;
                    }
                    skipped(state, physical);
                    let carry = line_carry(tail, triple);
                    in_block_comment = carry == LineCarry::BlockComment;
                    in_triple_string = carry == LineCarry::TripleQuotedString;
                    continue;
                }
            }
        }
        if in_block_comment {
            match line.find("*/") {
                None => {
                    state.push_event(PreprocessorEventKind::PassthroughLine, file_path, physical, false, "block comment".to_string());
                    continue;
                }
                Some(close) => {
                    in_block_comment = false;
                    let tail = &line[close + 2..];
                    if tail.trim_white_space().is_empty() {
                        continue;
                    }
                    skipped(state, physical);
                    let carry = line_carry(tail, triple);
                    in_block_comment = carry == LineCarry::BlockComment;
                    in_triple_string = carry == LineCarry::TripleQuotedString;
                    continue;
                }
            }
        }
        skipped(state, physical);
        let carry = line_carry(line, triple);
        in_block_comment = carry == LineCarry::BlockComment;
        in_triple_string = carry == LineCarry::TripleQuotedString;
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
    // slice B: a conditional read once where every piece reads; the grammar's whole-rule reading for a
    // text that does not (a file the grammar rejects among them, so every refusal below is the one
    // that reading has always raised)
    let items = match super::conditions::read_items_once(content, &arena, profile) {
        Some(items) => Ok(items),
        None => parse_items(content, &arena, profile),
    };
    let items = match items {
        Ok(items) => items,
        Err(failure) => {
            // `undefined_macro_policy=keep` (`SVPP-EXPANSION.6f`) asks that a backtick the readers cannot
            // resolve stays as written, "for a consumer that resolves the rest itself". The grammar does
            // not tile a backtick that begins no directive and no usage, nor a macro-string token outside
            // macro text (its refusal `backtick_outside_macro`). Under `keep`, a file the grammar refuses
            // for THAT reason is read by the line-oriented reader, which keeps the token, as it did while
            // it was the default (the switch, `.9.3`(d) part 3). Any other refusal of the grammar stands
            // under `keep` as well. Nothing of this file has been walked yet.
            if state.config.undefined_macro_policy == UndefinedMacroPolicy::Keep
                && grammar_clause(content, profile).is_some_and(|answer| answer.code == "backtick_outside_macro")
            {
                return preprocess_text_internal(content, file_path, state, depth, line_base);
            }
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
            clause_bearing_refusal(state, content, &failure, &lines, file_path, line_base, profile)?;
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
            unterminated_protected_envelope_message(file_path, state.expansion.standard),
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
            let trimmed = rest_line.trim_start_matches(WHITE_SPACE_IN_A_LINE);
            if let Some(("include", rest)) = parse_directive_line(trimmed) {
                let remainder = include_directive_remainder(rest);
                let tail = remainder.trim_white_space();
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
             expander=stage reads this file by its own rules",
            profile, where_, failure.message
        ),
    )
}

/// The stage's collection of a `` `define ``'s physical lines — its continuation, formal-list and
/// 1800-2023 block-comment rules — used on the REFUSAL path only: when the grammar rejects a file at
/// a line that opens a define, the stage's own reader names the clause the line breaks.
fn collect_define(content: &str, at: usize, lrm_2023: bool, standard: Standard) -> (String, Joins) {
    let lines = split_lines_preserve_terminator(&content[at..]);
    let mut raw = lines.first().cloned().unwrap_or_default();
    // what this join knows of the text it makes (`SVPP-0052`), as the stage's loop records it
    let mut joins = Joins::default();
    let mut index = 0usize;
    loop {
        if define_formal_list_unclosed(&raw, standard) && index + 1 < lines.len() {
            joins.hard_nls.push(without_last_line_end(&raw).len());
            raw = format!("{}\n{}", without_last_line_end(&raw), lines[index + 1]);
            index += 1;
            continue;
        }
        if lrm_2023
            && index + 1 < lines.len()
            && raw.contains("\"\"\"")
            && let Some(OpenString::Triple { escaped_line_end }) = macro_text_open_string_joined(&raw, Lex::SV2023, &joins)
        {
            raw = if escaped_line_end {
                joins.seams.push(strip_line_continuation(&raw).len());
                format!("{}{}", strip_line_continuation(&raw), lines[index + 1])
            } else {
                joins.hard_nls.push(without_last_line_end(&raw).len());
                format!("{}\n{}", without_last_line_end(&raw), lines[index + 1])
            };
            index += 1;
            continue;
        }
        if line_has_continuation(&raw) && index + 1 < lines.len() && define_line_continues(&raw, &joins, Lex::of(lrm_2023, standard)) {
            let stripped = strip_line_continuation(&raw).to_string();
            let joiner = if lrm_2023 && macro_text_open_string_joined(&stripped, Lex::SV2023, &joins).is_some() {
                joins.seams.push(stripped.len());
                ""
            } else {
                "\n"
            };
            raw = format!("{}{}{}", stripped, joiner, lines[index + 1]);
            index += 1;
            continue;
        }
        if lrm_2023 && define_leaves_block_comment_open_joined(&raw, Lex::SV2023, &joins) && index + 1 < lines.len() {
            joins.hard_nls.push(without_last_line_end(&raw).len());
            raw = format!("{}\n{}", without_last_line_end(&raw), lines[index + 1]);
            index += 1;
            continue;
        }
        break;
    }
    (raw, joins)
}

/// A file the grammar refused, read for the clause it breaks: first a `` `define ``'s own line by the
/// stage's reader, whose refusals name what no grammar rule can (a comment inside a formal list, a block
/// comment the text leaves open); then the grammar's answer ([`grammar_clause`]: its `@refusal` rules, one per
/// clause, `SV-CORPUS-GRAD.13c.2v.23`); then the stage's post-pass over the output and these lines (a stray
/// macro-string or paste token, an undefined usage). `Ok(())` means none of them refuses it, and the caller
/// names the byte.
fn clause_bearing_refusal(
    state: &mut PreprocessorState,
    content: &str,
    failure: &ParseFailure<'_>,
    lines: &Lines,
    file_path: &Path,
    line_base: Option<usize>,
    profile: &str,
) -> Result<()> {
    let at = failure.at;
    let line_no = line_base.unwrap_or_else(|| lines.line_of(at));
    let lrm_2023 = reads_1800_2023(&state.config);
    let line_end = content[at..].find('\n').map(|k| at + k + 1).unwrap_or(content.len());
    let first = &content[at..line_end];
    let trimmed = after_inline_trivia(first);
    if let Some(("define", _)) = parse_directive_line(trimmed) {
        let (joined, joins) = collect_define(content, at, lrm_2023, state.expansion.standard);
        if !lrm_2023 && define_leaves_block_comment_open_joined(&joined, Lex::of(false, state.expansion.standard), &joins) {
            return Err(refusal(
                RefusalKind::DefineMalformed,
                Some(file_path),
                Some(line_no),
                block_comment_in_macro_text_message(file_path, line_no, state.expansion.standard),
            ));
        }
        if let Some((_, rest)) = parse_directive_line(after_inline_trivia(&joined)) {
            parse_define_directive_joined(
                rest,
                &joins.shifted(rest.as_ptr() as usize - joined.as_ptr() as usize),
                lrm_2023,
                version_for_profile(state.config.parse_profile.as_deref()),
            )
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
    // the clause the grammar names for this content (`SV-CORPUS-GRAD.13c.2v.23`): a second parser with
    // the `@refusal` rules live, so the reading cannot move a verdict. `` `include `` is read here too,
    // because only the macro table can say what a macro path expands to.
    let named_start = lines.line_start(failure.furthest.min(content.len()));
    let named_end = content[named_start..].find('\n').map(|k| named_start + k + 1).unwrap_or(content.len());
    let named = &content[named_start..named_end];
    let named_line = line_base.unwrap_or_else(|| lines.line_of(named_start));
    // `SV-CORPUS-GRAD.13c.2v.68`: a grave accent the grammar finds inside a conditional's group may stand in a group the
    // compiler ignores, which expands no usage: the post-pass then names the breach that holds in both readings (the grave
    // accent, or the stray macro-string or paste token) and asks no usage on the line whether its macro is defined
    // (through service 1.1.9 `` x `p` y `` there was refused as an undefined macro)
    let mut grave_accent_in_a_group = None;
    if let Some(answer) = grammar_clause(content, profile) {
        grammar_clause_refusal(state, content, &answer, lines, file_path, line_base)?;
        if answer.code == "backtick_outside_macro_in_a_conditional" {
            grave_accent_in_a_group = Some(answer.end.saturating_sub(1));
        }
    }
    state.append_output_chunk(first, file_path, line_no, 1, first.chars().count().max(1));
    if named_start != at {
        state.append_output_chunk(named, file_path, named_line, 1, named.chars().count().max(1));
    }
    match grave_accent_in_a_group {
        None => state.refuse_unresolved_backticks(),
        Some(accent) => {
            state.refuse_stray_backticks()?;
            // the post-pass reads a backslash before the line end as a character of an escaped name; in a define it
            // continues the define, and the grammar found the grave accent before it beginning nothing
            let accent_line = line_base.unwrap_or_else(|| lines.line_of(accent));
            refuse_lone_backtick(file_path, accent_line, content.as_bytes().get(accent + 1).copied(), state.expansion.standard)
        }
    }
}

/// What the grammar names for `content`: its `@refusal` rules, live in a second parser over the same
/// bytes. `None` when no rule matches.
fn grammar_clause(content: &str, profile: &str) -> Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal> {
    let arena = NodeArena::new();
    let mut reader = SystemverilogPreprocessorParser::new(content, &arena, runtime_logger_box("svpp.expander"));
    reader.set_grammar_profile(Some(profile));
    reader.read_refusal()
}

/// The refusal for the clause the grammar named, in the stage's spelling and kind where the stage has
/// one (`` `else without matching `ifdef/`ifndef ``, `unterminated conditional block`,
/// `` invalid `<directive> directive at <file>:<line>: <clause>; got '<line>' ``), so the pipeline's
/// re-adjudication lands it where the stage's land. `Ok(())` for the codes that name no more than "this
/// line does not derive": the stage's post-pass reads those next, and the caller names the byte.
fn grammar_clause_refusal(
    state: &mut PreprocessorState,
    content: &str,
    answer: &crate::ast_pipeline::semantic_runtime::GrammarRefusal,
    lines: &Lines,
    file_path: &Path,
    line_base: Option<usize>,
) -> Result<()> {
    let code = answer.code.as_str();
    if matches!(
        code,
        "line_not_derived" | "conditional_end_expected" | "backtick_outside_macro" | "backtick_outside_macro_in_a_conditional" | "lone_carriage_return"
    ) {
        return Ok(());
    }
    let start = answer.start + (content[answer.start..].len() - after_inline_trivia(&content[answer.start..]).len());
    let line_no = line_base.unwrap_or_else(|| lines.line_of(start));
    let line_end = content[start..].find('\n').map(|k| start + k).unwrap_or(content.len());
    let line_text = content[start..line_end].trim_end_matches(['\r', '\n']);
    let directive = match code {
        "include_mid_line" | "include_trailing_text" => "include",
        "line_mid_line" => "line",
        "define_list_unclosed" => "define",
        "begin_keywords_unknown_specifier" | "begin_keywords_edition" => "begin_keywords",
        _ => code
            .strip_suffix("_malformed")
            .filter(|_| code != "condition_malformed" && code != "elsif_malformed")
            .or_else(|| parse_directive_line(line_text).map(|(directive, _)| directive))
            .unwrap_or(""),
    };
    let file = file_path.display();
    match code {
        "conditional_orphan" => Err(refusal(
            RefusalKind::Other,
            Some(file_path),
            Some(line_no),
            match answer.clause.split_once(" — ") {
                Some((what, rest)) => format!("`{directive} {what} at {file}:{line_no} — {rest}"),
                None => format!("`{directive} {} at {file}:{line_no}", answer.clause),
            },
        )),
        "conditional_unterminated" => Err(refusal(
            RefusalKind::UnterminatedConditional,
            Some(file_path),
            None,
            match answer.clause.split_once(" — ") {
                Some((what, rest)) => format!("{what} in '{file}' — {rest}"),
                None => format!("{} in '{file}'", answer.clause),
            },
        )),
        "string_unterminated" | "block_comment_unterminated" | "triple_string_unterminated" => {
            // the location goes where a reader expects it: `<what> opened at <place> reaches …`, `<what> at <place> — …`
            let located = match answer.clause.split_once(" reaches ") {
                Some((what, rest)) => format!("{what} opened at {file}:{line_no} reaches {rest}"),
                None => match answer.clause.split_once(" — ") {
                    Some((what, rest)) => format!("{what} at {file}:{line_no} — {rest}"),
                    None => format!("{} at {file}:{line_no}", answer.clause),
                },
            };
            // a literal or a comment that a define's text opens is the define's refusal, as every other clause the
            // grammar names on a define's line is (`.13c.2v.65`, release 1.0.25: the grammar names a triple-quoted
            // literal that a define's text leaves open by its own clause, where it named `define_malformed`)
            let line_begin = lines.line_start(start);
            let on_a_define = matches!(parse_directive_line(after_inline_trivia(&content[line_begin..line_end])), Some(("define", _)));
            let kind = if on_a_define { RefusalKind::DefineMalformed } else { RefusalKind::Other };
            Err(refusal(kind, Some(file_path), Some(line_no), located))
        }
        _ => {
            if directive == "include" {
                include_clause(state, line_text, file_path, line_no)?;
            }
            let kind = if code == "parenthesized_condition" {
                RefusalKind::Other
            } else {
                super::conditions::malformed_clause(directive).1
            };
            Err(refusal(
                kind,
                Some(file_path),
                Some(line_no),
                format!(
                    "invalid `{} directive at {}:{}: {}; got '{}'",
                    directive, file, line_no, answer.clause, line_text
                ),
            ))
        }
    }
}

/// The refusal the grammar names for `content`, all of it said to stand on line `line_no`; `Ok(())` where it names none.
pub(super) fn named_refusal(state: &mut PreprocessorState, content: &str, profile: &str, file_path: &Path, line_no: usize) -> Result<()> {
    match grammar_clause(content, profile) {
        Some(answer) => grammar_clause_refusal(state, content, &answer, &Lines::new(content), file_path, Some(line_no)),
        None => Ok(()),
    }
}

/// A top-level `` `include `` read as the stage reads it, over the stage's expansion of a macro path:
/// the grammar sees a usage and no definition, so what the path expands to is this reader's to say.
fn include_clause(state: &mut PreprocessorState, line_text: &str, file_path: &Path, line_no: usize) -> Result<()> {
    let Some(("include", rest)) = parse_directive_line(line_text) else {
        return Ok(());
    };
    let expanded: Option<String> = if rest.trim_white_space_start().starts_with('`') {
        Some(expand_macros_in_text(
            rest,
            &state.macros,
            0,
            &mut state.events,
            file_path,
            line_no,
            &mut Vec::new(),
            None,
            state.expansion,
        )?)
    } else {
        None
    };
    let rest: &str = expanded.as_deref().unwrap_or(rest);
    parse_include_directive(rest, state.expansion.standard).map(|_| ()).with_context(|| {
        RefusalSite::new(
            RefusalKind::IncludeMalformed,
            file_path,
            Some(line_no),
            format!("invalid `include directive at {}:{}", file_path.display(), line_no),
        )
    })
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

/// The comment before a directive, as the text it is ([`comment_before_a_directive`]): every line of it as one of a text item.
pub(super) fn leading_comment(state: &mut PreprocessorState, walk: &Walk<'_, '_>, range: Range<usize>, active: bool) -> Result<()> {
    let line_no = walk.line_base.unwrap_or_else(|| walk.lines.line_of(range.start));
    if active {
        let text = [Item { range, kind: "non_directive_line", body: None, conditional: None }];
        return plain_text_item(state, walk, &text, &mut 0, walk.depth);
    }
    if !skipped_lines_item(state, walk, &walk.content[range], walk.file_path, line_no) {
        state.push_event(PreprocessorEventKind::SkippedLine, walk.file_path, line_no, false, "inactive branch".to_string());
    }
    Ok(())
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
        // `SV-CORPUS-GRAD.13c.2v.73` (ledger `SVPP-0077`): the grammar lets a comment stand before a directive's keyword; the
        // comment is passed on as text, and the directive begins after it. A conditional's branches do the same each.
        let comment = match item.kind {
            "non_directive_line" | "blank_line" | "conditional" => 0,
            _ => comment_before_a_directive(&content[item.range.clone()]),
        };
        let start = item.range.start + comment;
        if comment > 0 && walk.protected_depth.get() == 0 {
            leading_comment(state, walk, item.range.start..start, active)?;
        }
        let line_no = walk.line_base.unwrap_or_else(|| walk.lines.line_of(start));
        let raw = &content[start..item.range.end];
        let trimmed = raw.trim_start_matches(WHITE_SPACE_IN_A_LINE);
        // `.13c.2v.55` (ledger `SVPP-0051`): an item's chunks are mapped to the columns the item stands at
        if walk.line_base.is_none() {
            state.column_base = item_column_base(walk, start);
        }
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
                let (joined, joins) = join_physical_lines_marked(trimmed, lrm_2023, state.expansion.standard);
                match parse_directive_line(&joined) {
                    Some((_, rest)) if active => define_item(state, &joined, &joins, rest, file_path, line_no, lrm_2023)?,
                    Some((_, rest)) => state.push_event(PreprocessorEventKind::Define, file_path, line_no, false, rest.to_string()),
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
                        if directive == "undefineall" {
                            state.undefine_all();
                        }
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
                        // the envelope opens on this line (§34.2); the stage sets the depth to ONE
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
            "conditional" => super::conditions::conditional_item(state, walk, item, active)?,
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
                                 ({}) does not derive this line: {}",
                                directive,
                                file_path.display(),
                                line_no,
                                clause.cite(state.expansion.standard),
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
        // every fragment's body, the trivia before it included, so the renderer is exact. Since release 1.0.25
        // (`.13c.2v.65`) the `" is closed: one that nothing closes is no fragment (the text is split across a string
        // literal), and inside the macro string `/*i*/` is text of the string, not layout
        let text = "`define M(a) x /*c*/ ( a /*d*/ , \t) /*e*/ ? /*f*/ : /*g*/ `` /*h*/ `\" /*i*/ \\\n  y`\"\n";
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
        for (text, count) in [("`define R(a = x[1,2], b = {3,4}) a b\n", 2), ("`define X(a = x[f(1)], b = {g(2)}) a b\n", 2)] {
            let items = shaped_items(text, "sv_2017");
            assert_eq!(items[0].1["formals"].as_array().unwrap().len(), count, "{text:?}: {:?}", items[0]);
        }
        // a closer no pair opened is a character, as in an actual: the `)` still closes the list
        for text in ["`define U(a = x]) a\n", "`define W(a = x}) a\n"] {
            let items = shaped_items(text, "sv_2017");
            assert_eq!(items[0].1["formals"].as_array().unwrap().len(), 1, "{text:?}: {:?}", items[0]);
        }
        // `.13c.2v.46` (release 1.0.19): an opener that nothing closes keeps the list open, and the define is refused. Through
        // 1.0.18 the tree read each of these as a define with its formals (2, 1, 1, 1, 1, 1), where the service refused them.
        for text in [
            "`define S(a = f(x[1,(]), b = 2) a b\n",
            "`define T(a = [) a\n",
            "`define V(a = {) a\n",
            "`define Y(a = \") a\n",
            "`define Z(a = /*) a\n",
            "`define K(a = //) a\n",
        ] {
            let arena = NodeArena::new();
            assert!(parse_items(text, &arena, "sv_2017").is_err(), "{text:?}: the tree reads a define");
            for engine in [Engine::Stage, Engine::Tree] {
                let refused = preprocess_str("t.sv", text, &ctx(engine, "sv_2017"));
                assert!(refused.is_err(), "{text:?} under {engine:?}: the service expands it");
            }
        }
        // inside brackets or braces a parenthesis opens a nested group, as it does outside every pair
        let items = shaped_items("`define X(a = x[f(1)]) a\n", "sv_2017");
        // a formal's `default` is the pair [the `=`, the value]
        let square = &items[0].1["formals"][0]["default"][1]["atoms"][1];
        assert_eq!(square["kind"], "square_group", "{:?}", items[0]);
        assert!(square["atoms"].as_array().unwrap().iter().any(|atom| atom["kind"] == "paren_group"), "{square:?}");
        // the expansion engine's reader agrees on each of them
        for text in [
            "`define P(p, a = x[)], b = \\y) ) p a b\n`P(0)\n",
            "`define R(a = x[1,2], b = {3,4}) a b\n`R()\n",
            "`define X(a = x[f(1)], b = {g(2)}) a b\n`X()\n",
        ] {
            let (stage, tree) = both(text, "sv_2017");
            assert_eq!(stage, tree, "{text:?}");
        }
    }

    #[test]
    fn a_parameter_usage_has_the_list_its_edition_closes_and_no_other() {
        // `.13c.2v.45` (release 1.0.19; ledger SVPP-0035). Under the editions whose directives may cross lines, the bracket
        // opened on the usage's line is matched by the one on the next, and the `)` inside the pair ends nothing: the usage
        // has no list. Through 1.0.18 the tree held the list `([)` there, read by the 1800-2023 form after the edition's own
        // form had failed.
        let arguments = |text: &str, profile: &str| shaped_items(text, profile)[0].1["macro"]["arguments"].clone();
        for profile in ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"] {
            assert_eq!(arguments("`timescale `T([)\n]\n", profile), serde_json::json!([]), "{profile}");
            // closed on its own line, the list is the same text under every edition
            assert_eq!(arguments("`timescale `T(1, [2])\n", profile), "(1, [2])", "{profile}");
        }
        // where a later `)` closes the list, the editions that cross lines read it whole
        for profile in ["verilog_2005", "sv_2017"] {
            assert_eq!(arguments("`timescale `T([)\n] x )\n", profile), "([)\n] x )", "{profile}");
            // `.13c.2v.47` (ledger SVPP-0037): a string continued by a backslash stays one string across the line end
            assert_eq!(arguments("`timescale `T(\"a\\\n)\", 1)\n", profile), "(\"a\\\n)\", 1)", "{profile}");
        }
        // `.13c.2v.46`: an opener that nothing closes leaves the usage without a list, whatever the edition
        for profile in ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"] {
            for text in ["`timescale `T([)\n", "`timescale `T({)\n", "`timescale `T(x[1,(])\n"] {
                assert_eq!(arguments(text, profile), serde_json::json!([]), "{text:?} under {profile}");
            }
        }
    }

    #[test]
    fn a_string_that_meets_a_bare_line_end_closes_no_argument_list_under_either_reader() {
        // `.13c.2v.48` (release 1.0.20; ledger SVPP-0038). 1800-2017 and 1800-2023 §5.9, 1364-2005 §3.6: a string
        // literal stays on its line unless a backslash precedes the newline. Through service 1.1.0 the scanner's quote
        // state crossed line ends: the stage expanded the first text below under sv_2017 (RED on release 1.0.19's probe,
        // `--expander stage`: `parse_full passed`), where the tree refused it by this grammar's own string.
        let define = "`define T(a, b) 1ns/1ps\n`define M(x) <x>\n";
        for (text, profiles) in [
            ("`timescale `T(\"x\ny\", 1)\nmodule m; endmodule\n", &["verilog_2005", "sv_2017", "sv_2023"][..]),
            ("module m; initial $display(`M(\"a\nb\")); endmodule\n", &["verilog_2005", "sv_2017", "sv_2023"][..]),
            // under the older editions three quotation marks are an empty string and an opening quote
            ("module m; initial $display(`M(\"\"\"a\nb\"\"\")); endmodule\n", &["verilog_2005", "sv_2017"][..]),
            // 1800-2023 §22.2: a compiler directive is all on one line, and §22.5.1 lets a newline inside a
            // triple-quoted string go on only in a macro definition. So in a directive's parameter the list does not
            // close on a later line. The first candidate of release 1.0.20 let the tree's list cross the line here
            // while the stage, which reads the parameter on its line, refused: found by running the two side by side.
            ("`timescale `T(\"\"\"a\n)\"\"\", 1)\nmodule m; endmodule\n", &["sv_2023", "sv_2023_tolerant"][..]),
        ] {
            for profile in profiles {
                for engine in [Engine::Stage, Engine::Tree] {
                    let refused = preprocess_str("t.sv", &format!("{define}{text}"), &ctx(engine, profile));
                    assert!(refused.is_err(), "{text:?} under {profile}, {engine:?}: the service expands it");
                }
            }
        }
        // the stage names the string and the clause it rests on
        let refused = preprocess_str("t.sv", &format!("{define}module m; initial $display(`M(\"a\nb\")); endmodule\n"), &ctx(Engine::Stage, "sv_2017"))
            .expect_err("a string across a bare line end");
        assert!(refused.message.contains("is not closed on its line") && refused.message.contains("§5.9"), "{}", refused.message);
        // a string continued by a backslash, and 1800-2023's triple-quoted string, are read whole by both readers
        for (text, profile) in [
            ("module m; initial $display(`M(\"a\\\nb\")); endmodule\n", "sv_2017"),
            ("module m; initial $display(`M(\"\"\"a\n)\"b\"\"\")); endmodule\n", "sv_2023"),
            // a triple-quoted string that stays on the directive's line, a `)` and a quote inside it
            ("`timescale `T(\"\"\"a)\"b\"\"\", 1)\nmodule m; endmodule\n", "sv_2023"),
            // and one in a default, where a newline inside it does not end the definition (1800-2023 §22.5.1)
            ("`define D(a = \"\"\"x\ny)\"\"\") a\nmodule m; string s = `D(); endmodule\n", "sv_2023"),
        ] {
            let (stage, tree) = both(&format!("{define}{text}"), profile);
            assert_eq!(stage, tree, "{text:?} under {profile}");
        }
    }

    #[test]
    fn a_character_outside_ascii_ends_no_process_under_either_reader() {
        // `.13c.2v.51` (preprocessing service 1.1.2; ledger SVPP-0042). Two functions of the service walked their text one byte
        // at a time and sliced `text[i..]` at each byte: at the second byte of a character of more than one byte
        // that is no character boundary, and the slice panics. Through 1.0.20, `module m; wire é; endmodule`
        // ended the process under both readers (`refuse_unresolved_backticks`), and so did a `` `define `` whose
        // macro text holds such a character (`macro_text_leaves_string_open`). Found by the en dash 1800-2023
        // prints in its `` `""" `` example. The character is no part of an identifier, and saying so is the
        // parser's: the preprocessor passes the text on.
        for profile in ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"] {
            for (text, holds) in [
                ("module m; wire \u{e9}; endmodule\n", "wire \u{e9};"),
                ("`define A 1\nmodule m; wire w = `A; wire \u{e9}; endmodule\n", "wire w = 1; wire \u{e9};"),
                ("`define F(x) x\nmodule m; wire w = `F(\u{e9}); endmodule\n", "wire w = \u{e9};"),
                ("`define M \u{e9}\nmodule m; wire `M; endmodule\n", "wire \u{e9};"),
                ("`define M(x) x \u{2013}\nmodule m; wire `M(a); endmodule\n", "wire a \u{2013};"),
                // three bytes, and four
                ("module m; wire \u{2013}\u{1f600}; endmodule // \u{2013}\n", "wire \u{2013}\u{1f600};"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage, tree, "{text:?} under {profile}");
                assert!(tree["text"].as_str().unwrap().contains(holds), "{text:?} under {profile}: {}", tree["text"]);
            }
        }
        // `` `undef `` takes a text_macro_identifier (Syntax 22-4), and a language element may follow it on its
        // line (§22.2). Through 1.0.20 the stage read an argument that is no identifier as nothing, and dropped
        // the text after the name.
        for profile in ["verilog_2005", "sv_2017", "sv_2023"] {
            for text in ["`define A 1\n`undef \u{e9}\nmodule m; endmodule\n", "`define A 1\n`undef 9\nmodule m; endmodule\n"] {
                for engine in [Engine::Stage, Engine::Tree] {
                    let refused = preprocess_str("t.sv", text, &ctx(engine, profile)).expect_err("an `undef whose argument is no identifier");
                    assert!(refused.message.contains("`undef"), "{text:?} under {profile}, {engine:?}: {}", refused.message);
                }
            }
            let (stage, tree) = both("`define A 1\n`undef A wire w;\nmodule m; endmodule\n", profile);
            assert_eq!(stage["text"], tree["text"], "{profile}: the text after `undef's name");
            assert!(tree["text"].as_str().unwrap().contains("wire w;"), "{profile}: {}", tree["text"]);
        }
        // a macro string is 1800's (1364-2005 has no `` `" ``)
        for profile in ["sv_2017", "sv_2023"] {
            let text = "`define MSG(x) `\"caf\u{e9} x`\"\nmodule m; initial $display(`MSG(1)); endmodule\n";
            let (stage, tree) = both(text, profile);
            assert_eq!(stage, tree, "{profile}");
            assert!(tree["text"].as_str().unwrap().contains("$display(\"caf\u{e9} 1\")"), "{profile}: {}", tree["text"]);
        }
    }

    #[test]
    fn a_triple_quoted_string_is_one_literal_wherever_it_stands_under_either_reader() {
        // `.13c.2v.50` (release 1.0.21; ledger SVPP-0040, SVPP-0041). 1800-2023 §5.9: a triple-quoted string runs
        // from three quotation marks to the next three, line ends and quotation marks inside it included. §22.5.1:
        // "Macro substitution and argument substitution shall not occur within string literals"; "Newline
        // characters within a triple-quoted sting literal used in a macro will not terminate the macro
        // definition". Through 1.0.20 every scanner outside an argument list switched a flag at each quotation
        // mark and read text a line at a time.
        for profile in ["sv_2023", "sv_2023_tolerant"] {
            for (text, holds) in [
                // the standard's own example (§22.5.1): refused by the parser and by both readers through 1.0.20
                (
                    "`define TEST \"\"\"\nmany\nmany\nmore\nlines\"\"\" // end of macro\nmodule main;\ninitial $display(`TEST);\nendmodule\n",
                    "initial $display(\"\"\"\nmany\nmany\nmore\nlines\"\"\");",
                ),
                // a formal's name inside the literal is the string's
                ("`define G(b) \"\"\"a \"b\" c\"\"\"\nmodule m; initial $display(`G(ZZ)); endmodule\n", "$display(\"\"\"a \"b\" c\"\"\");"),
                // a usage inside the literal is the string's: in text, in macro text, on the literal's second line
                ("`define M 1\nmodule m; initial $display(\"\"\"a \"`M\" b\"\"\"); endmodule\n", "$display(\"\"\"a \"`M\" b\"\"\");"),
                ("`define M 1\n`define S \"\"\"a \"`M\" b\"\"\"\nmodule m; initial $display(`S); endmodule\n", "$display(\"\"\"a \"`M\" b\"\"\");"),
                ("`define M 1\nmodule m; string s; initial s = \"\"\"a\n`M b\"\"\"; endmodule\n", "s = \"\"\"a\n`M b\"\"\";"),
                // a comment opener inside the literal is the string's
                ("`define C \"\"\"a \" // b\"\"\"\nmodule m; initial $display(`C); endmodule\n", "$display(\"\"\"a \" // b\"\"\");"),
                ("`define C \"\"\"a \" /* b */ c\"\"\"\nmodule m; initial $display(`C); endmodule\n", "$display(\"\"\"a \" /* b */ c\"\"\");"),
                // a line of the literal that begins with a directive is the string's: in text, in macro text
                (
                    "module m; string s; initial s = \"\"\"line1\n`define X 1\nline3\"\"\";\n`ifdef X\nwire x_is_defined;\n`else\nwire x_is_not_defined;\n`endif\nendmodule\n",
                    "s = \"\"\"line1\n`define X 1\nline3\"\"\";\nwire x_is_not_defined;",
                ),
                ("`define T \"\"\"a\n`ifdef X\nb\"\"\"\nmodule m; initial $display(`T); endmodule\n", "$display(\"\"\"a\n`ifdef X\nb\"\"\");"),
                // §5.9: an escaped newline in a triple-quoted string is read as in a quoted string; §22.5.1: in macro
                // text both the backslash and the newline are omitted
                ("`define E \"\"\"a \\\nb\"\"\" + 1\nmodule m; string s = {`E}; endmodule\n", "string s = {\"\"\"a b\"\"\" + 1};"),
                // a usage AFTER the literal, on the line that closes it, is expanded
                ("`define M 1\nmodule m; string s; int i; initial begin s = \"\"\"a\nb\"\"\"; i = `M; end endmodule\n", "b\"\"\"; i = 1; end"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{text:?} under {profile}");
                assert!(tree["text"].as_str().unwrap().contains(holds), "{text:?} under {profile}: {}", tree["text"]);
            }
            // `` `""" `` (§22.5.1): the expansion holds the triple quotation mark, the actual is substituted, a
            // backslash-newline inside it leaves its newline, and the comment after it is no part of the text. The
            // standard's example, with its en dash.
            let text = "`define MACRO4(VAL) `\"\"\"line1\\\nline2 - VAL\\\nline3 \u{2013} backslash\\\\\\\nline4`\"\"\" // end of macro\nmodule m; initial $display(`MACRO4(FOO)); endmodule\n";
            let (stage, tree) = both(text, profile);
            assert_eq!(stage["text"], tree["text"], "the macro triple quote under {profile}");
            let holds = "$display(\"\"\"line1\nline2 - FOO\nline3 \u{2013} backslash\\\\\nline4\"\"\");";
            assert!(tree["text"].as_str().unwrap().contains(holds), "the macro triple quote under {profile}: {}", tree["text"]);
            // three quotation marks that close nowhere open no string of one pair: the define is refused
            for engine in [Engine::Stage, Engine::Tree] {
                preprocess_str("t.sv", "`define X \"\"\"3\"\nmodule m; endmodule\n", &ctx(engine, profile)).expect_err("a triple-quoted string that closes nowhere");
            }
        }
        // the older editions have no such literal: three quotation marks are an empty string and an opening one
        let (stage, tree) = both("`define G(b) \"\" \"b\"\nmodule m; initial $display(`G(Z)); endmodule\n", "sv_2017");
        assert_eq!(stage["text"], tree["text"]);
    }

    #[test]
    fn a_macro_string_that_spans_lines_keeps_no_comment_under_either_reader() {
        // `.13c.2v.52` (release 1.0.21; ledger SVPP-0043). §22.5.1: "If a one-line comment […] is included in the
        // text, then the comment shall not become part of the substituted text". Through 1.0.20 the function that
        // cuts the comment set its string flags anew at each line of the macro's text: after a macro string that
        // ran over two lines the comment stayed, and a `//` inside such a string, on its second line, was cut.
        for profile in ["sv_2017", "sv_2023"] {
            for (text, holds, lacks) in [
                ("`define MSG(x) `\"a \\\n x`\" // a comment\nmodule m; initial $display(`MSG(1)); endmodule\n", "$display(\"a   1\");", "comment"),
                ("`define MSG(x) `\"a \\\n x`\" /* c */ + \"b\" // d\nmodule m; string s = {`MSG(1)}; endmodule\n", "+ \"b\"};", "// d"),
                // the one-line reading of `//` inside a macro string (the string's), on two lines
                ("`define URL(x) `\"http:\\\n//x/y`\"\nmodule m; initial $display(`URL(h)); endmodule\n", "$display(\"http: //h/y\");", "`\""),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{text:?} under {profile}");
                let expanded = tree["text"].as_str().unwrap();
                assert!(expanded.contains(holds) && !expanded.contains(lacks), "{text:?} under {profile}: {expanded}");
            }
        }
        // a string literal continued over two lines, 1800-2017's reading (the continuation is a line end there)
        let (stage, tree) = both("`define S \"a \\\n b\" // c\nmodule m; initial $display(`S); endmodule\n", "sv_2017");
        assert_eq!(stage["text"], tree["text"]);
        assert!(!tree["text"].as_str().unwrap().contains("// c"), "{}", tree["text"]);
    }

    #[test]
    fn a_triple_quoted_string_that_crosses_a_line_stands_in_no_macro_string() {
        // `.13c.2v.52` (release 1.0.21; found by the release chain's second run, before any release). A macro string
        // builds a string literal of one pair of quotation marks, and 1800-2023 §5.9 has: "A quoted string shall be
        // contained in a single line unless the newline character is immediately preceded by a \\ (backslash)."
        // On the release's first two builds a triple-quoted string inside a macro string crossed lines in the
        // grammar: the define below took three lines (in a macro string the quotation mark of the comment opens a
        // literal, and the three after G open a second one, which closed on the third line), and the `else had no
        // `ifdef. Read alone, its first line was a whole define. Both readers take a define's lines from the tree.
        let text = "`define M `\" /*\"*/ \"\"\"G\"\"\"\n`ifdef X\n`define N `\"\"\" a `\"\"\" `\"\n`else\nlogic kept;\n`endif\n";
        // Since service 1.1.7 (`.13c.2v.64`, ledger `SVPP-0061`) both readers refuse the text at its first define: the
        // `" of M closes nowhere, so M's text opens a string literal it does not close (§22.5.1: "shall not be split
        // across ... String literals"). Through service 1.1.6 the define was accepted and the text read `logic kept;`.
        // What this test pins is unchanged: where the grammar ends each define.
        for engine in [Engine::Stage, Engine::Tree] {
            let refused = preprocess_str("t.sv", text, &ctx(engine, "sv_2023")).expect_err("M leaves a macro string open");
            assert!(refused.message.contains("split across a string literal") && refused.message.contains("t.sv:1"), "{engine:?}: {}", refused.message);
        }
        let svpp = svpp_profile(Some("sv_2023")).unwrap();
        let first_define = |text: &str| -> String {
            let arena = NodeArena::new();
            let items = parse_items(text, &arena, svpp).ok().expect("the text parses");
            assert_eq!(items[0].kind, "define", "{text:?}");
            text[items[0].range.clone()].to_string()
        };
        // Since svpp 1.0.25 (`.13c.2v.65`, ledger `SVPP-0063`) the GRAMMAR refuses the three defines below, each at its
        // first line: in each a `" closes nowhere on the define's logical line, so the define's text is split across a
        // string literal. Through 1.0.24 the grammar read that `" as one token and accepted the define, which ended at
        // the line this test names. The refusal the grammar names reads that first line and no more, so the define
        // still ends where it did; the lines after it are not taken into it.
        let refused_at_its_first_line = |text: &str| {
            let first_line_end = text.find('\n').expect("a line end") + 1;
            let arena = NodeArena::new();
            assert!(parse_items(text, &arena, svpp).is_err(), "{text:?}: the grammar refuses the define");
            let answer = grammar_clause(text, svpp).expect("the grammar names a clause");
            assert_eq!(
                (answer.code.as_str(), answer.start, answer.end),
                ("macro_text_split_across_string", 0, first_line_end),
                "{text:?}"
            );
        };
        refused_at_its_first_line(text);
        // `//` after a `" that closes nowhere on its line is two characters of the macro string being built, which the
        // three quotation marks after it leave open: a triple-quoted string inside a macro string closes on its line
        // (refused on release 1.0.21's first two builds for another reason: the macro string closed on the second line,
        // and the three quotation marks after it opened a string that nothing closed)
        refused_at_its_first_line("`define M `\" h://a \"\"\" x\ny \"\"\" b `\" \"\"\"\n");
        // where no `" opens a macro string, the triple-quoted string is the macro text's and crosses the line (§22.5.1:
        // "Newline characters within a triple-quoted sting literal used in a macro will not terminate the macro
        // definition"): the define is its two lines. Through 1.0.24 the text below, with a `" before each triple-quoted
        // string's line, was read so, the two `" as two tokens that opened no macro string; each now leaves one open.
        let two_lines = "`define M a \"\"\" x\ny \"\"\" b\n";
        assert_eq!(first_define(two_lines), two_lines);
        refused_at_its_first_line("`define M `\" a \"\"\" x\ny \"\"\" b `\"\n");
        // on one line the triple-quoted string stands in the macro string, and so it does where a backslash
        // continues the line inside it (§5.9): the two slashes are the string's
        for (define, holds) in [
            ("`define U(x) `\"x://a \"\"\"b\"\"\" c`\"\n", "string s = \"h://a \"\"\"b\"\"\" c\";"),
            ("`define U(x) `\"x://a \"\"\"b \\\nc\"\"\" `\"\n", "string s = \"h://a \"\"\"b"),
        ] {
            assert_eq!(first_define(define), define);
            let (stage, tree) = both(&format!("{define}module m; string s = `U(h); endmodule\n"), "sv_2023");
            assert_eq!(stage["text"], tree["text"], "{define:?}");
            assert!(tree["text"].as_str().unwrap().contains(holds), "{define:?}: {}", tree["text"]);
        }
        // an empty line of a triple-quoted string is a line of the string, under either reader (the stage reader cut
        // every line end before the line it joined, on the same two builds: one line end where the tree reader kept two)
        let (stage, tree) = both("`define M \"\"\"\n\n\"\"\"\nmodule m; string s = `M; endmodule\n", "sv_2023");
        assert_eq!(stage["text"], tree["text"]);
        assert!(tree["text"].as_str().unwrap().contains("string s = \"\"\"\n\n\"\"\";"), "{}", tree["text"]);
    }
    #[test]
    fn a_backslash_before_a_line_end_continues_the_line_wherever_it_stands() {
        // `.13c.2v.54` (release 1.0.22; ledger `SVPP-0050`). 1800-2023 §22.5.1: "the newline character shall be
        // immediately preceded by a backslash ( \ ). A newline character that … is not preceded by a backslash shall
        // end the macro text." The sentence speaks of two characters and names no exception. Through 1.0.21 the
        // grammar read a backslash with the ONE character after it: after `a \\` the define ended at its line under
        // the tree reader, and the older reader continued it.
        for profile in ["sv_2017", "sv_2023"] {
            for (text, expanded) in [
                ("`define M a \\\\\nb\nx `M y\n", "x a \\\nb y\n"),
                // a `//` comment runs to its line's end, the first backslash with it; the second continues the line
                // (through 1.0.21 the first one was written back after the cut: `a \`)
                ("`define G a // c \\\\\nb\nx `G y\n", "x a\nb y\n"),
                // a backslash followed by white space continues nothing ("immediately preceded"): the define ends
                // at its line and the comment is cut whole. Through 1.0.21 the backslash was written back here
                // too (`x a \ y`); one corpus define has the shape (Surelog `tests/TestMacros/macros.v`)
                ("`define K a // c \\ \nb\nx `K y\n", "b\nx a y\n"),
                ("`define T a // c \\\t   \nb\nx `T y\n", "b\nx a y\n"),
                // the line after the continuation is empty and ends the text; the next line is source text (the older
                // reader read the first backslash a second time and took that line into the define)
                ("`define M a \\\\\n\nz `M z\n", "z a \\ z\n"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{profile} {text:?}");
                assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile} {text:?}");
            }
        }
        // inside a string literal too (§5.9: "unless the newline character is immediately preceded by a \"): one
        // literal, which the tree reader refused through 1.0.21. 1800-2023 omits the backslash and the line end in
        // the middle of a string literal; 1800-2017 replaces them by a line end. There a backslash takes the character
        // after it, so of a run before the line end only an odd one continues the literal (svpp 1.0.27, service 1.1.11,
        // ledger `SVPP-0068`; 1800-2023 §5.9.1: "a line continuation sequence requires a third backslash"). Through
        // 1.0.26 two backslashes continued it too, and this test pinned `` `define R "s \\ `` continued.
        let text = "`define R \"s \\\\\\\nt\"\nx `R y\n";
        for (profile, expanded) in [("sv_2017", "x \"s \\\\\nt\" y\n"), ("sv_2023", "x \"s \\\\t\" y\n")] {
            let (stage, tree) = both(text, profile);
            assert_eq!(stage["text"], tree["text"], "{profile}");
            assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile}");
        }
        // two backslashes are one escaped backslash and the line end is bare: the literal is open, the text split across it
        let even = "`define R \"s \\\\\nt\"\nx `R y\n";
        for profile in ["sv_2017", "sv_2023"] {
            for engine in [Engine::Stage, Engine::Tree] {
                let refused = preprocess_str("t.sv", even, &ctx(engine, profile)).expect_err("an even run of backslashes ends the line");
                assert!(refused.message.contains("split across a string literal"), "{profile} {engine:?}: {}", refused.message);
            }
        }
    }

    #[test]
    fn an_escaped_name_ends_before_a_backslash_that_continues_the_line() {
        // `.13c.2v.58` (release 1.0.23; ledger `SVPP-0055`). §22.5.1's backslash immediately before a line end
        // continues the line (release 1.0.22's decision), so it is no character of an escaped name. Through 1.0.22
        // the grammar's lexemes of a usage's escaped name and of a macro's own escaped name ran to white space and
        // took it: the define ended at its line under the default reader, which then refused each of these texts
        // (the name it had read is defined nowhere), and the older reader continued the define.
        for profile in ["sv_2017", "sv_2023"] {
            for (text, expanded) in [
                // the macro's own name
                ("`define \\a\\\n1\nx `\\a  y\n", "x 1  y\n"),
                // a usage in macro text: the name is `\a`, and the line is continued
                ("`define \\a 1\n`define M `\\a\\\n + 2\nz `M z\n", "z 1\n + 2 z\n"),
                // two backslashes: the first is a character of the name, the second continues the line
                ("`define \\a\\ 1\n`define M `\\a\\\\\n + 2\nz `M z\n", "z 1\n + 2 z\n"),
                // a backslash inside the name, and one that a space follows, are characters of the name as they were
                // (the white space that ends the second name is kept, as it is after any escaped name)
                ("`define \\a\\b 1\n`define \\c\\ 2\n`define M `\\a\\b `\\c\\ \nz `M z\n", "z 1 2  z\n"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{profile} {text:?}");
                assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile} {text:?}");
            }
        }
    }

    #[test]
    fn a_usage_with_an_escaped_name_inside_a_macro_string_is_expanded() {
        // `.13c.2v.60` (release 1.0.23; ledger `SVPP-0056`). §22.5.1: a `` `" `` "indicates that the expansion shall
        // include the quotation mark, substitution of actual arguments, and expansions of embedded macros". Through
        // service 1.1.4 the renderer of a macro string knew a usage with a simple name only: both readers wrote
        // `` "`\a q" `` for the first text, silently, where the same usage outside a macro string was expanded.
        for profile in ["sv_2017", "sv_2023"] {
            for (text, expanded) in [
                ("`define \\a 1\n`define M(p) `\"`\\a p`\"\nz `M(q) z\n", "z \"1 q\" z\n"),
                // the readings it joins: the same name outside a macro string, a simple name inside one
                ("`define \\a 1\n`define M(p) `\\a p\nz `M(q) z\n", "z 1 q z\n"),
                ("`define A 1\n`define M(p) `\"`A p`\"\nz `M(q) z\n", "z \"1 q\" z\n"),
                // an escaped name no macro has is kept as written, as a simple one is
                ("`define M(p) `\"`\\b p`\"\nz `M(q) z\n", "z \"`\\b q\" z\n"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{profile} {text:?}");
                assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile} {text:?}");
            }
        }
        // a function-like macro with an escaped name (1800-2023: the name, one white space, the list) takes its list
        // inside a macro string as it does outside one
        for (text, expanded) in [
            ("`define \\f (x) <x>\n`define M(p) `\"`\\f (p)`\"\nz `M(q) z\n", "z \"<q>\" z\n"),
            ("`define \\f (x) <x>\n`define M(p) `\\f (p)\nz `M(q) z\n", "z <q> z\n"),
        ] {
            let (stage, tree) = both(text, "sv_2023");
            assert_eq!(stage["text"], tree["text"], "{text:?}");
            assert_eq!(tree["text"].as_str().unwrap(), expanded, "{text:?}");
        }
    }

    #[test]
    fn a_backslash_before_a_line_end_inside_a_formal_list_is_a_character() {
        // `.13c.2v.61` (release 1.0.23; ledger `SVPP-0057`). A formal list is read to its closing parenthesis and a
        // line end in it is white space (`SVPP-EXPANSION.5`(a)); the backslash-newline rule is the macro TEXT's. So a
        // backslash before a line end of the list is a character: of an escaped name, or alone. The grammar's tree
        // and the older reader read it so. Through service 1.1.4 the default reader's joiner dropped it, and the two
        // readers wrote two texts for each of these (`z 1 z`, `z 1 z`, `z \a z` under the default reader).
        for profile in ["sv_2017", "sv_2023_tolerant"] {
            for (text, expanded) in [
                ("`define \\a 1\n`define \\a\\ 2\n`define M(p = `\\a\\\n) p\nz `M() z\n", "z 2 z\n"),
                ("`define M(p = 1 \\\n) p\nz `M() z\n", "z 1 \\ z\n"),
                ("`define M(p = \\a\\\n) p\nz `M() z\n", "z \\a\\ z\n"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{profile} {text:?}");
                assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile} {text:?}");
            }
        }
    }

    #[test]
    fn a_macro_string_closes_on_its_logical_line() {
        // `.13c.2v.56` (release 1.0.24; ledger `SVPP-0052`). A macro string closes on its logical line: the physical
        // lines a backslash joined, and no line end that a block comment or a triple-quoted string carried. A `" that
        // nothing closes there stands alone. Since service 1.1.7 (`.13c.2v.64`, ledger `SVPP-0061`) the DEFINE is refused
        // for it: its text opens a string literal it does not close, and "shall not be split across" one (§22.5.1);
        // service 1.1.6 refused the usage, where the token reached source text. Through service 1.1.5 the define's reader
        // joined the lines and then looked for the macro strings in the joined text, again in what a dropped comment
        // left, and again in each expansion. The eight texts of
        // `docs/tasks/artifacts/sv_corpus_grad/macro_string_on_its_logical_line/`, each under both readers.
        // (the define and the usage, then per edition: the expanded text, or the words of the refusal)
        let comment = "a block comment opened in the macro text is not closed before the text ends";
        let split = "the macro text is split across a string literal";
        for (text, in_2017, in_2023) in [
            // a block comment carried the line: the token stands alone (the define is split across a string), the comment holds the second one
            ("`define M `\"/*\n`\"*/\nx `M y\n", Err(comment), Err(split)),
            // a triple-quoted string carried the line: two tokens that stand alone
            ("`define M `\" a \"\"\" x\n y \"\"\" b `\"\nx `M y\n", Err(split), Err(split)),
            // a block comment was dropped first: what it left was read as a macro string
            ("`define M `\"/*\"\"\"*///`\"\nx `M y\n", Err(split), Err(split)),
            // a continuation inside a string literal: the token before it is two bytes, not four
            ("`define M `\"\"\\\n\"\nx `M y\n", Err(split), Err(split)),
            // a string literal continued over a line inside a macro string is one literal of that string
            ("`define M `\"\"\\\n\" `\"\nx `M y\n", Ok("x \"\" \" \" y\n"), Ok("x \"\"\" \" y\n")),
            ("`define M(p) `\"p\"\\\n\"p`\"\nx `M(q) y\n", Ok("x \"q\" \"q\" y\n"), Ok("x \"q\"\"q\" y\n")),
            ("`define M `\"a\"\\\n\"b`\"\nx `M y\n", Ok("x \"a\" \"b\" y\n"), Ok("x \"a\"\"b\" y\n")),
            // after the continued literal, "`" is a string literal: nothing closes the first token
            ("`define M `\"\"\\\n\"\"`\"\nx `M y\n", Err(split), Err(split)),
        ] {
            for (profile, wanted) in [("sv_2017", in_2017), ("sv_2023", in_2023)] {
                for engine in [Engine::Stage, Engine::Tree] {
                    let read = preprocess_str("t.sv", text, &ctx(engine, profile));
                    match (wanted, read) {
                        (Ok(expanded), Ok(output)) => assert_eq!(output.text, expanded, "{profile} {engine:?} {text:?}"),
                        (Err(words), Err(refusal)) => assert!(refusal.message.contains(words), "{profile} {engine:?} {text:?}: {}", refusal.message),
                        (Ok(expanded), Err(refusal)) => panic!("{profile} {engine:?} {text:?}: refused ({}), wanted {expanded:?}", refusal.message),
                        (Err(words), Ok(output)) => panic!("{profile} {engine:?} {text:?}: expanded to {:?}, wanted a refusal ({words})", output.text),
                    }
                }
            }
        }
    }

    #[test]
    fn a_string_literal_inside_a_macro_string_keeps_its_formals_and_a_define_that_leaves_one_open_is_refused() {
        // `.13c.2v.64` (service 1.1.7; ledger `SVPP-0060`, `SVPP-0061`) and `.13c.2v.65` (service 1.1.8; `SVPP-0064`).
        // The texts of `docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/`, each under both readers.
        // IEEE 1800-2017 §22.5.1: "the use of \" always starts a string literal", and "Macro substitution and argument
        // substitution shall not occur within string literals": a formal named in a string literal that stands
        // inside a macro string is replaced as the option for a plain string literal reads it, not at all by default.
        // And: "The text specified for macro text shall not be split across ... String literals": a define whose
        // text opens a string literal, by `"` or by `` `" ``, and does not close it is refused where it is read.
        // Through service 1.1.6 the formal was replaced under every value of the option, a define that left a `` `" ``
        // open was accepted, and `` `define F(p) `"p `` expanded `F(q)` to "q".
        let split = "the macro text is split across a string literal";
        let a1 = "`define F(p) `\"a \"p\" b`\"\nx `F(1) y\n";
        let a6 = "`define F(p) `\"a \"[``p``]\" b`\"\nx `F(1) y\n";
        for (text, policy, wanted) in [
            // a formal in the inner literal: by the standard it stays; the option's two other values replace it
            (a1, "standard", Ok("x \"a \"p\" b\" y\n")),
            (a1, "paste_delimited", Ok("x \"a \"p\" b\" y\n")),
            (a1, "all", Ok("x \"a \"1\" b\" y\n")),
            // a macro in the inner literal. The standard's sentences pull two ways: on the macro's text the usage is
            // inside a string literal; "Such usages shall be substituted after the outer macro is substituted", and in
            // the replaced text it stands outside one. The service reads replaced text again, here as everywhere
            ("`define G 5\n`define S `\"a \"`G\" b`\"\nx `S y\n", "standard", Ok("x \"a \"5\" b\" y\n")),
            // the standard's own shape, a formal between two escaped quotes; a formal in the macro string; a formal in
            // a plain string literal: the three controls
            ("`define F(p) `\"a `\\`\"p`\\`\" b`\"\nx `F(1) y\n", "standard", Ok("x \"a \\\"1\\\" b\" y\n")),
            ("`define F(p) `\"a p b`\"\nx `F(1) y\n", "standard", Ok("x \"a 1 b\" y\n")),
            ("`define F(p) \"a p b\"\nx `F(1) y\n", "standard", Ok("x \"a p b\" y\n")),
            // a formal that pastes delimit, in the inner literal; the pastes are gone once the replaced text is read
            (a6, "standard", Ok("x \"a \"[p]\" b\" y\n")),
            (a6, "paste_delimited", Ok("x \"a \"[1]\" b\" y\n")),
            (a6, "all", Ok("x \"a \"[1]\" b\" y\n")),
            // 1800-2023's forms, which 1800-2017 reads as other literals with the same text: a pair of quotation marks
            // between two `""", and a triple-quoted string between two `"
            ("`define F(p) `\"\"\"a \"p\" b`\"\"\"\nx `F(1) y\n", "standard", Ok("x \"\"\"a \"p\" b\"\"\" y\n")),
            ("`define F(p) `\"a \"\"\"p\"\"\" b`\"\nx `F(1) y\n", "standard", Ok("x \"a \"\"\"p\"\"\" b\" y\n")),
            // a define whose text opens a string literal and does not close it
            ("`define F(p) `\"p\nx `F(q) y\n", "standard", Err(split)),
            ("`define F(p) `\"p x\nx `F(q) y\n", "standard", Err(split)),
            ("`define Q `\"\nx `Q hello `Q y\n", "standard", Err(split)),
            ("`define first_half \"start of string\n$display(`first_half end of string\");\n", "standard", Err(split)),
            ("`define first_half `\"start of string\n$display(`first_half end of string\");\n", "standard", Err(split)),
            ("`define U `\"never used\nx y\n", "standard", Err(split)),
            ("`define first_half \"start of string\nx y\n", "standard", Err(split)),
            // `.13c.2v.65` (service 1.1.8; ledger `SVPP-0064`): between two `""" a quotation mark, or three, opens a
            // literal that ends at the first quotation marks of the closing token (IEEE 1800-2023 §22.5.1: "the use of
            // \" or \"\"\" always starts a string literal and shall have a corresponding terminating delimiter"), so
            // nothing closes the macro string. Under 1800-2017 the same characters leave a `" open. Through service
            // 1.1.7 both texts expanded under 1800-2023, to """5" disk""" and """a """b""".
            ("`define T `\"\"\"5\" disk`\"\"\"\nx `T y\n", "standard", Err(split)),
            ("`define T `\"\"\"a \"\"\"b`\"\"\"\nx `T y\n", "standard", Err(split)),
        ] {
            for profile in ["sv_2017", "sv_2023"] {
                for engine in [Engine::Stage, Engine::Tree] {
                    let mut context = ctx(engine, profile);
                    context.options = vec![("plain_string_substitution".to_string(), policy.to_string())];
                    let read = preprocess_str("t.sv", text, &context);
                    match (wanted, read) {
                        (Ok(expanded), Ok(output)) => assert_eq!(output.text, expanded, "{profile} {engine:?} {policy} {text:?}"),
                        (Err(words), Err(refusal)) => {
                            assert!(refusal.message.contains(words), "{profile} {engine:?} {text:?}: {}", refusal.message);
                            assert!(refusal.message.contains("t.sv:1"), "refused at the define: {profile} {engine:?} {text:?}: {}", refusal.message);
                        }
                        (Ok(expanded), Err(refusal)) => panic!("{profile} {engine:?} {policy} {text:?}: refused ({}), wanted {expanded:?}", refusal.message),
                        (Err(words), Ok(output)) => panic!("{profile} {engine:?} {text:?}: expanded to {:?}, wanted a refusal ({words})", output.text),
                    }
                }
            }
        }
    }

    #[test]
    fn a_define_whose_line_ends_inside_a_block_comment_is_refused_under_the_older_editions() {
        // `.13c.2v.62` (release 1.0.24; ledger `SVPP-0058`). 1364-2005 §19.3.1 and 1800-2017 §22.5.1 end the macro
        // text at "the first newline character not preceded by a backslash", and the text "shall not be split across"
        // a comment; 1800-2023 §22.5.1 lets a block comment carry the line. Through release 1.0.23 the grammar read a
        // comment that closes on a later line, with nothing after its close, as the define's end under every edition,
        // and the default reader asked whether the define leaves a comment open of the whole item, in which the comment
        // is closed: it expanded the macro with the comment in its text, where the older reader refused the define.
        // The four texts of `docs/tasks/artifacts/sv_corpus_grad/define_left_inside_a_block_comment/`.
        let comment = "a block comment opened in the macro text is not closed before the text ends";
        for (text, in_2023) in [
            ("`define M 1 /* a comment\n   that goes on */\nw = `M;\n", "w = 1  ;\n"),
            ("`define M /* a comment\n   that goes on */\n`M wire w;\n", "  wire w;\n"),
            ("`define M 1 /* a comment\n   that goes on\n   and on */\nw = `M;\n", "w = 1  ;\n"),
            // text after the comment's close: refused under the older editions before this release too
            ("`define M 1 /* a comment\n   that goes on */ + 2\nw = `M;\n", "w = 1   + 2;\n"),
        ] {
            for engine in [Engine::Stage, Engine::Tree] {
                for profile in ["verilog_2005", "sv_2017"] {
                    let refusal = match preprocess_str("t.sv", text, &ctx(engine, profile)) {
                        Err(refusal) => refusal,
                        Ok(output) => panic!("{profile} {engine:?} {text:?}: expanded to {:?}", output.text),
                    };
                    assert!(refusal.message.contains(comment), "{profile} {engine:?} {text:?}: {}", refusal.message);
                    assert_eq!(refusal.line, Some(1), "{profile} {engine:?} {text:?}");
                }
                let output = preprocess_str("t.sv", text, &ctx(engine, "sv_2023")).unwrap_or_else(|refusal| panic!("sv_2023 {engine:?} {text:?}: {}", refusal.message));
                assert_eq!(output.text, in_2023, "sv_2023 {engine:?} {text:?}");
            }
        }
    }

    #[test]
    fn the_rest_of_a_cut_line_is_mapped_to_the_columns_it_stands_at() {
        // `.13c.2v.55` (release 1.0.23; ledger `SVPP-0051`). Where the service cuts a physical line in two, the rest
        // is read as a logical line of its own. Through service 1.1.4 its source-map entry counted columns from 1:
        // ` wire w;` after a `*/` that closes a comment opened on the line before stands at columns 6 to 14 and was
        // mapped to 1 to 9. Three cuts: that `*/`, a directive that shares its line with text, and the three
        // quotation marks that close a 1800-2023 triple-quoted string opened on an earlier line.
        // (profile, text, then per reader: the chunk's text, its line, its first and last column)
        let same = |chunk: &'static str, line: u64, first: u64, last: u64| [(chunk, line, first, last); 2];
        for (profile, text, [stage_wants, tree_wants]) in [
            ("sv_2017", "module m; /* a\n b */ wire w;\nendmodule\n", same(" wire w;\n", 2, 6, 14)),
            // the older reader drops the white space after the directive (a difference of the readers that
            // `a_mid_line_conditional_and_a_commented_endif_keep_every_byte_the_stage_trimmed_one` holds): each
            // reader maps the text it writes to where that text stands
            ("sv_2017", "`ifdef X\n`endif wire w;\n", [("wire w;\n", 2, 8, 15), (" wire w;\n", 2, 7, 15)]),
            ("sv_2023", "module m; string s = \"\"\" a\n b \"\"\"; wire w;\nendmodule\n", same("; wire w;\n", 2, 7, 16)),
            // two cuts on one line: the text between them
            ("sv_2017", "module m; /* a\n b */ wire w; `ifdef X\n`endif\n", same(" wire w; ", 2, 6, 14)),
            // a line read from its first column is mapped as it was
            ("sv_2017", "wire a;\nwire bb;\n", same("wire bb;\n", 2, 1, 9)),
        ] {
            let (stage, tree) = both(text, profile);
            for (reader, output, (chunk, line, first, last)) in [("stage", &stage, stage_wants), ("tree", &tree, tree_wants)] {
                let expanded = output["text"].as_str().unwrap();
                let entry = output["source_map"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|entry| {
                        let (start, end) = (entry["output_start"].as_u64().unwrap() as usize, entry["output_end"].as_u64().unwrap() as usize);
                        expanded.get(start..end) == Some(chunk)
                    })
                    .unwrap_or_else(|| panic!("{profile} {reader} {text:?}: no chunk {chunk:?} in {}", output["source_map"]));
                assert_eq!(
                    (entry["source"]["line"].as_u64(), entry["source"]["column_start"].as_u64(), entry["source"]["column_end"].as_u64()),
                    (Some(line), Some(first), Some(last)),
                    "{profile} {reader} {text:?}"
                );
            }
        }
    }

    #[test]
    fn an_escaped_name_in_macro_text_opens_no_string_and_no_comment() {
        // `.13c.2v.54` (release 1.0.22; ledger `SVPP-0050`). §5.6.1: "Escaped identifiers shall start with the
        // backslash character (\) and end with white space", holding "any of the printable ASCII characters". In macro
        // text the name also ends at a backtick that begins a token (§22.5.1: the paste "delimits lexical tokens"),
        // and a formal named in it is replaced (§22.5.1 exempts string literals only). Through 1.0.21 every scanner
        // read a quotation mark, `//` and `/*` after a backslash as live.
        for profile in ["sv_2017", "sv_2023"] {
            for (text, expanded) in [
                // refused through 1.0.21: "the macro text is split across a string literal"
                ("`define A(x) \\\"x\\\" x\nx `A(q) y\n", "x \\\"q\\\" q y\n"),
                ("`define N a \\/* c */ b\nx `N y\n", "x a \\/* c */ b y\n"),
                // cut as a comment through 1.0.21: `a \`
                ("`define B a \\// c\nx `B y\n", "x a \\// c y\n"),
                // under 1800-2023 the comment was dropped from inside the name through 1.0.21: `\q _x`
                ("`define C(n) \\n/**/_x n\nx `C(q) y\n", "x \\q/**/_x q y\n"),
                // the name ends at the paste; the string literal after it is one, and its `n` no use of the formal
                ("`define H(n) \\a``\"n\" n\nx `H(q) y\n", "x \\a\"n\" q y\n"),
                // a backtick that begins no token is a character of the name
                ("`define T \\`~ t\nx `T y\n", "x \\`~ t y\n"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{profile} {text:?}");
                assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile} {text:?}");
            }
        }
    }

    #[test]
    fn an_escaped_identifier_of_an_actual_keeps_its_two_slashes() {
        // `.13c.2v.54` (release 1.0.22; ledger `SVPP-0053`, found 2026-11-17 by reading the scanners). The scanner that
        // closes an actual-argument list reads `\p//q` as one escaped identifier (§5.6.1); the function that cuts the
        // `//` comments of an actual then cut `//q `. Through service 1.1.3 this usage expanded to `[\p]`, silently.
        for profile in ["sv_2017", "sv_2023"] {
            let (stage, tree) = both("`define M(a) [a]\nx `M(\\p//q ) y\n", profile);
            assert_eq!(stage["text"], tree["text"], "{profile}");
            assert_eq!(tree["text"].as_str().unwrap(), "x [\\p//q] y\n", "{profile}");
        }
    }

    #[test]
    fn an_escaped_identifier_in_source_text_opens_no_string_and_no_comment() {
        // `.13c.2v.54` (release 1.0.22; ledger `SVPP-0054`, found 2026-11-17). In a source line an escaped identifier
        // runs to white space and a backtick in it is a character (§5.6.1). Through service 1.1.3 the scanners of a
        // source line knew no escaped identifier: the first two texts were refused by both readers as "an internal
        // expansion gap" (the quotation mark opened a string, the two slashes a comment, and the usage after them was
        // never read), and after the third the older reader read the `define as comment text.
        for profile in ["sv_2017", "sv_2023"] {
            for (text, expanded) in [
                ("`define M 1\nwire \\a\"b ; wire c = `M ;\nwire d = `M ;\n", "wire \\a\"b ; wire c = 1 ;\nwire d = 1 ;\n"),
                ("`define M 1\nwire \\a//b ; wire c = `M ;\n", "wire \\a//b ; wire c = 1 ;\n"),
                ("wire \\a/* ;\n`define M 1\nwire b = `M ;\n", "wire \\a/* ;\nwire b = 1 ;\n"),
                // a backtick inside the identifier, where the name after it is a macro's: no usage
                ("`define b 2\nwire \\a`b ; wire c = `b ;\n", "wire \\a`b ; wire c = 2 ;\n"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{profile} {text:?}");
                assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile} {text:?}");
            }
        }
    }

    #[test]
    fn a_string_literal_continued_over_a_line_is_one_fragment_of_the_tree() {
        // `.13c.2v.54` (release 1.0.22; ledger `SVPP-0049`). §5.9: "A quoted string shall be contained in a single line
        // unless the newline character is immediately preceded by a \ (backslash)." Through 1.0.21 the grammar's
        // string literal of macro text ended at the line end: the tree held the text `"FOO`, a `line_continuation`
        // and the text `BAR "`, and a parenthesis or a comma on the later line was a fragment of its kind.
        use super::super::fragments::{as_array, as_str, field};
        let text = "`define S \"FOO \\\n  BAR (a, b) \"\nx `S y\n";
        // Under IEEE 1364-2005 a string "is contained on a single line" (§3.6): no backslash continues it, and the define
        // is split across a string literal (svpp 1.0.27, service 1.1.11, ledger `SVPP-0069`; through 1.0.26 it was one
        // fragment under that profile too).
        for engine in [Engine::Stage, Engine::Tree] {
            let refused = preprocess_str("t.sv", text, &ctx(engine, "verilog_2005")).expect_err("1364-2005 continues no string");
            assert!(refused.message.contains("split across a string literal"), "{engine:?}: {}", refused.message);
        }
        for profile in ["sv_2017", "sv_2023"] {
            let svpp = svpp_profile(Some(profile)).unwrap();
            let arena = NodeArena::new();
            let items = parse_items(text, &arena, svpp).ok().expect("the text parses");
            assert_eq!(items[0].kind, "define", "{profile}");
            assert_eq!(&text[items[0].range.clone()], "`define S \"FOO \\\n  BAR (a, b) \"\n", "{profile}");
            let fragments = items[0]
                .body
                .as_ref()
                .and_then(|body| field(body, "body"))
                .and_then(|inner| field(inner, "fragments"))
                .and_then(as_array)
                .expect("the define's fragments");
            let read: Vec<(&str, &str)> = fragments
                .iter()
                .map(|fragment| {
                    let kind = field(fragment, "kind").and_then(as_str).unwrap_or("");
                    let spelling = field(fragment, "body").and_then(as_array).and_then(|parts| parts.last()).and_then(as_str).unwrap_or("");
                    (kind, spelling)
                })
                .collect();
            assert_eq!(read, vec![("text", "\"FOO \\\n  BAR (a, b) \"")], "{profile}");
        }
        for (profile, expanded) in [("sv_2017", "x \"FOO \n  BAR (a, b) \" y\n"), ("sv_2023", "x \"FOO   BAR (a, b) \" y\n")] {
            let (stage, tree) = both(text, profile);
            assert_eq!(stage["text"], tree["text"], "{profile}");
            assert_eq!(tree["text"].as_str().unwrap(), expanded, "{profile}");
        }
    }

    #[test]
    fn a_macro_string_is_the_string_it_builds_and_a_paste_is_one_token_under_either_reader() {
        // `.13c.2v.52` (release 1.0.21; ledger SVPP-0044, SVPP-0046). §22.5.1: "A `" overrides the usual lexical
        // meaning of " and indicates that the expansion shall include the quotation mark, substitution of actual
        // arguments, and expansions of embedded macros. This allows string literals to be constructed from macro
        // arguments." Between a `" and the `" that closes it stands the body of a string literal: `//` and `/*`
        // there are its characters. Through 1.0.20 the service read them so and the grammar's tree read a comment
        // that took the closing token; the stage's own question "does this define end inside a block comment"
        // knew no macro string at all.
        use super::super::fragments::as_array;
        for profile in ["sv_2017", "sv_2023"] {
            for (text, holds) in [
                ("`define URL(x) `\"http://x/y`\"\nmodule m; initial $display(`URL(h)); endmodule\n", "$display(\"http://h/y\");"),
                ("`define G(x) `\"x/*.sv`\"\nmodule m; initial $display(`G(d)); endmodule\n", "$display(\"d/*.sv\");"),
                ("`define Q(x) `\"`\\`\"x/*`\\`\"`\"\nmodule m; initial $display(`Q(d)); endmodule\n", "$display(\"\\\"d/*\\\"\");"),
                // a comment after the closing token is a comment
                ("`define URL(x) `\"http://x/y`\" // c\nmodule m; initial $display(`URL(h)); endmodule\n", "$display(\"http://h/y\");"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{text:?} under {profile}");
                let expanded = tree["text"].as_str().unwrap();
                assert!(expanded.contains(holds) && !expanded.contains("// c"), "{text:?} under {profile}: {expanded}");
            }
            // the tree holds the region as the service reads it: two tokens, and the slashes in the text between them
            let text = "`define URL(x) `\"http://x/y`\" // c\n";
            let arena = NodeArena::new();
            let items = parse_items(text, &arena, svpp_profile(Some(profile)).unwrap()).ok().expect("the define parses");
            let fragments = items[0]
                .body
                .as_ref()
                .and_then(|body| field(body, "body"))
                .and_then(|inner| field(inner, "fragments"))
                .and_then(as_array)
                .expect("the define's fragments");
            let kinds: Vec<&str> = fragments.iter().map(|fragment| field(fragment, "kind").and_then(as_str).unwrap_or("")).collect();
            // the comment after the closing token is the last text fragment, as a comment in macro text always was
            assert_eq!(kinds, ["stringize", "text", "colon", "text", "stringize", "text"], "{profile}");
            let spelling = |index: usize| field(&fragments[index], "body").and_then(as_array).and_then(|parts| parts.last()).and_then(as_str);
            assert_eq!((spelling(3), spelling(5)), (Some("//x/y"), Some("// c")), "{profile}");
            // a `" that nothing closes: the two readers give one answer (the comment after it is cut by both)
            let text = "`define O(x) `\"x // c\nmodule m; initial $display(`O(a)); endmodule\n";
            let answers: Vec<Result<String, String>> = [Engine::Stage, Engine::Tree]
                .into_iter()
                .map(|engine| preprocess_str("t.sv", text, &ctx(engine, profile)).map(|output| output.text).map_err(|refusal| refusal.code))
                .collect();
            assert_eq!(answers[0], answers[1], "{profile}: a macro string that nothing closes");
            assert!(!format!("{:?}", answers[1]).contains("// c"), "{profile}: {:?}", answers[1]);
            // SVPP-0046: a paste is one token. Through 1.0.20 no scanner of macro text knew it: in a``"b" the second
            // backtick and the quotation mark were read as a `" token, and the comment after the text stayed in the macro.
            for (text, holds) in [
                ("`define P(a) $display(a``\"b\"); // c\nmodule m; initial begin `P(x) end endmodule\n", "$display(x\"b\"); end endmodule"),
                ("`define DD(x,y) initial $display(\"start\", y``\"end\"); // c\nmodule m; `DD(1,2) endmodule\n", "$display(\"start\", 2\"end\"); endmodule"),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{text:?} under {profile}");
                let expanded = tree["text"].as_str().unwrap();
                assert!(expanded.contains(holds) && !expanded.contains("// c"), "{text:?} under {profile}: {expanded}");
            }
            // and a string literal the macro text leaves open after a paste is refused (§22.5.1: the text is not split
            // across a string literal); the stage reader accepted it
            for engine in [Engine::Stage, Engine::Tree] {
                preprocess_str("t.sv", "`define P(a) a``\"b\nmodule m; initial $display(`P(x) c\"); endmodule\n", &ctx(engine, profile))
                    .expect_err("a string literal left open after a paste");
            }
            // SVPP-0048: inside a string literal a backtick is the string's (§22.5.1: "the \" starts a string literal
            // whose last character is ` and is terminated by the \" of `\""). Through 1.0.20 the literal "`" never
            // closed for the substitution, and the formal after it stayed as written.
            let (stage, tree) = both("`define TICKED(p) {\"`\", p}\nmodule m; string s = `TICKED(\"a\"); endmodule\n", profile);
            assert_eq!(stage["text"], tree["text"], "{profile}: a formal after a string that ends in a backtick");
            assert!(tree["text"].as_str().unwrap().contains("string s = {\"`\", \"a\"};"), "{profile}: {}", tree["text"]);
        }
        // SVPP-0047: a block comment the macro's text keeps (1364-2005, 1800-2017) is white space, and a formal's name
        // in it is no use of the formal. Through 1.0.20 the actual was written into the comment; an actual that holds
        // `*/` ended the comment there, and the parser refused a legal file. 1800-2023 drops the comment at the define.
        for (profile, holds) in [
            ("verilog_2005", "reg [8*4:1] s = \"x*/y\" /* the p */;"),
            ("sv_2017", "reg [8*4:1] s = \"x*/y\" /* the p */;"),
            ("sv_2023", "reg [8*4:1] s = \"x*/y\"  ;"),
        ] {
            let (stage, tree) = both("`define F(p) p /* the p */\nmodule m; reg [8*4:1] s = `F(\"x*/y\"); endmodule\n", profile);
            assert_eq!(stage["text"], tree["text"], "{profile}: a formal named in a block comment");
            assert!(tree["text"].as_str().unwrap().contains(holds), "{profile}: {}", tree["text"]);
        }
    }

    #[test]
    fn the_lines_after_a_usage_that_crosses_a_line_inside_a_comment_are_read_under_either_reader() {
        // `.13c.2v.53` (release 1.0.21; ledger SVPP-0045). Through 1.0.20 the stage asked the FIRST physical line of a
        // usage whose argument list was open what it left open; where that line ended inside a block comment the next
        // line closed, every line after the usage was passed on as comment text up to the next `*/` of the file.
        for profile in ["verilog_2005", "sv_2017", "sv_2023"] {
            for (text, holds) in [
                ("`define M(x) x\nmodule m; int a = `M(1 /* c\n */ + 2);\nint c = `M(4);\nendmodule\n", "int c = 4;"),
                ("`define M(x) x\nmodule m; int a = `M(1 /* c\n */ + 2);\n`define N 5\nint c = `N;\nendmodule\n", "int c = 5;"),
                // a `//` comment on the usage's first line hides the rest of THAT line: a block comment the joined
                // line leaves open after the usage is open, and the usage inside it is the comment's
                (
                    "`define M(x, y) x + y\nmodule m; int a = `M(1, // c\n 2) /* open\n `M(3, 4) still a comment */ ;\nendmodule\n",
                    "int a = 1 + 2 /* open\n `M(3, 4) still a comment */ ;",
                ),
                // the same with no `//`: the comment the joined line leaves open after the usage is open
                (
                    "`define M(x, y) x + y\nmodule m; int a = `M(1,\n 2) /* open\n `M(3, 4) still a comment */ ;\nendmodule\n",
                    "int a = 1 + 2 /* open\n `M(3, 4) still a comment */ ;",
                ),
            ] {
                let (stage, tree) = both(text, profile);
                assert_eq!(stage["text"], tree["text"], "{text:?} under {profile}");
                assert!(tree["text"].as_str().unwrap().contains(holds), "{text:?} under {profile}: {}", tree["text"]);
            }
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
            // The two say the same before the citation; the tree's cites every edition, as the grammar's clause does.
            assert_eq!((stage.kind, stage.message.split(" — ").next()), (tree.kind, tree.message.split(" — ").next()), "{:?}", text);
            assert!(tree.message.contains(&format!("`{} without matching `ifdef/`ifndef at t.sv:", word)), "{}", tree.message);
            assert!(stage.message.ends_with("IEEE 1800-2017 §22.6 Syntax 22-5"), "{}", stage.message);
            assert!(tree.message.contains("IEEE 1364-2005 §19.4 Syntax 19-5"), "{}", tree.message);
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

    /// `undefined_macro_policy=keep` under the tree (`SVPP-EXPANSION.9.3`(d) part 3): a backtick that begins
    /// no directive and no usage is kept as written, as the option says and as the stage keeps it (the file
    /// is read by the line-oriented reader); a refusal of the grammar of any other kind stands under `keep`.
    #[test]
    fn keep_keeps_a_stray_backtick_and_no_other_refusal() {
        let keep = |engine, profile: &str| PreprocessContext {
            options: vec![("undefined_macro_policy".to_string(), "keep".to_string())],
            ..ctx(engine, profile)
        };
        for text in ["module t; endmodule\n`+\n", "`define FOO BAR\nmodule t; initial $display(`\"x `FOO`\"); endmodule\n"] {
            let tree = preprocess_str("t.sv", text, &keep(Engine::Tree, "sv_2017")).expect("kept under the tree");
            let stage = preprocess_str("t.sv", text, &keep(Engine::Stage, "sv_2017")).expect("kept under the stage");
            assert_eq!(tree.text, stage.text, "{text:?}");
            assert!(tree.text.contains('`'), "{}", tree.text);
            assert!(preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).is_err(), "refused without keep: {text:?}");
        }
        let over_two_lines = "`timescale 1ns /\n 1ps\n";
        assert!(preprocess_str("t.sv", over_two_lines, &keep(Engine::Tree, "sv_2023")).is_err(), "IEEE 1800-2023 §22.2 stands under keep");
        assert!(preprocess_str("t.sv", over_two_lines, &keep(Engine::Tree, "sv_2017")).is_ok());
    }

    /// The switch (`SVPP-EXPANSION.9.3`(d) part 3): in a build that holds the grammar's parser, as
    /// this test's is, the reader nobody names is the tree, at every surface; the stage stays
    /// selectable.
    #[test]
    fn the_tree_is_the_default_reader_and_the_stage_stays_selectable() {
        use super::super::super::preprocessor::{Expander, SvPreprocessorConfig};
        assert_eq!(Expander::DEFAULT, Expander::Tree);
        assert_eq!(Expander::default(), Expander::Tree);
        assert_eq!(SvPreprocessorConfig::default().expander, Expander::Tree);
        assert_eq!(Engine::default(), Engine::Tree);
        assert_eq!(PreprocessContext::default().engine, Engine::Tree);
        let read = preprocess_str("t.sv", "`ifdef A\n`endif\n", &ctx(Engine::Stage, "sv_2017"));
        assert!(read.is_ok(), "the stage still reads a conditional when it is named");
        // One of the texts the two readers judge differently, read by the default: a `timescale over two
        // lines under sv_2023 (IEEE 1800-2023 §22.2), which the stage passes on and the tree refuses.
        let unnamed = PreprocessContext { profile: Some("sv_2023".to_string()), ..PreprocessContext::default() };
        assert!(preprocess_str("t.sv", "`timescale 1ns /\n 1ps\n", &unnamed).is_err(), "the default reader is the tree");
        assert!(preprocess_str("t.sv", "`timescale 1ns /\n 1ps\n", &ctx(Engine::Stage, "sv_2023")).is_ok(), "the stage passes it on");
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
        assert_eq!(join_physical_lines("`define A x \\\r\n y\n", false, Standard::Sv2017), "`define A x \n y\n");
        assert_eq!(join_physical_lines("`define F(a,\r\n b) a\n", false, Standard::Sv2017), "`define F(a,\n b) a\n");
        assert_eq!(join_physical_lines("`define S \"a\\\nb\"\n", true, Standard::Sv2023), "`define S \"ab\"\n");
        assert_eq!(join_physical_lines("`define S \"a\\\nb\"\n", false, Standard::Sv2017), "`define S \"a\nb\"\n");
        assert_eq!(join_physical_lines("`define L 1", false, Standard::Sv2017), "`define L 1");
        // `SV-CORPUS-GRAD.13c.2v.61` (ledger `SVPP-0057`): inside an open formal list a backslash before the line end stays
        assert_eq!(join_physical_lines("`define M(p = \\a\\\n) p\n", false, Standard::Sv2017), "`define M(p = \\a\\\n) p\n");
        assert_eq!(join_physical_lines("`define M(p = 1 \\\r\n) p \\\n q\n", false, Standard::Sv2017), "`define M(p = 1 \\\n) p \n q\n");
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
    fn an_ifdef_expression_is_evaluated_under_1800_2023_by_both_readers() {
        // through service 1.1.12 the older reader read `(A && !B)` as one undefined symbol (ledger `SVPP-0073`)
        let text = "`define A\n`ifdef (A && !B)\nlogic y;\n`endif\n`ifdef (B || !A)\nlogic n;\n`endif\n`ifdef (A -> B)\nlogic imp;\n`endif\n`ifdef (A <-> A)\nlogic iff;\n`endif\n`ifndef (A)\nlogic nn;\n`elsif (!A)\nlogic ne;\n`else\nlogic ee;\n`endif\n";
        let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2023")).expect("tree");
        assert_eq!(tree.text, "logic y;\nlogic iff;\nlogic ee;\n");
        let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2023")).expect("stage");
        assert_eq!(stage.text, tree.text);
        assert_eq!(stage.events, tree.events);
        assert_eq!(tree.events[1].detail, "(A && !B)", "the event names the condition as written");
    }

    #[test]
    fn a_parenthesized_condition_outside_1800_2023_is_refused_by_the_grammar() {
        // `.5`(y): 1800-2017 §22.6 takes a text_macro_identifier; the grammar yields the expression
        // under the 2023 profiles only, so both readers refuse (the older one since service 1.1.13, ledger `SVPP-0073`)
        for engine in [Engine::Tree, Engine::Stage] {
            let refused = preprocess_str("t.sv", "`ifdef (A)\nlogic a;\n`endif\n", &ctx(engine, "sv_2017")).expect_err("refused");
            // (d) part 2: with the clause naming the edition
            assert!(refused.message.contains("invalid `ifdef directive at t.sv:1: a parenthesized condition is IEEE 1800-2023 §22.6 syntax"), "{}", refused.message);
            assert_eq!(refused.line, Some(1));
        }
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
        // lexical conventions"; the grammar refuses an open string. Through service 1.1.8 the stage skipped the
        // group without lexing it and passed the text; since 1.1.9 (`.13c.2v.67`, ledger `SVPP-0065`) it refuses it
        // on the same line, with the same code, and names the same clause
        let text = "`ifdef DNE\ninitial $display(\"unterminated);\n`endif\nmodule m; endmodule\n";
        let refused = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("the grammar refuses it");
        // (d) part 2: the clause, on the line the grammar names (ispras `test_19_03_01_2.v:13`)
        assert!(refused.message.contains("an unterminated string literal at t.sv:2"), "{}", refused.message);
        assert!(refused.message.contains("§22.6"), "{}", refused.message);
        assert_eq!(refused.line, Some(2));
        let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("the stage refuses it");
        assert!(stage.message.contains("an unterminated string literal at t.sv:2") && stage.message.contains("§22.6"), "{}", stage.message);
        assert_eq!((stage.line, stage.code.as_str()), (Some(2), refused.code.as_str()));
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
            ("`begin_keywords \"VAMS-2.3\"\n", "sv_2017", "unrecognized version_specifier — IEEE 1800-2017 / 1800-2023 §22.14"),
            ("`begin_keywords \"1800-2023\"\n", "sv_2017", "this version_specifier is not one this edition's syntax lists"),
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
        // (`pp_fail`) for a different reason, the class of `-0061`'s seven rows. Since release 1.0.20
        // (`.13c.2v.48`) the stage names the same clause as the tree: the string meets its line's end.
        let text = format!("{define}`PRINT(\"abc)\n");
        let stage = preprocess_str("t.sv", &text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage refuses");
        let tree = preprocess_str("t.sv", &text, &ctx(Engine::Tree, "sv_2017")).expect_err("tree refuses");
        assert!(stage.message.contains("the string literal opened at t.sv:2 is not closed on its line"), "{}", stage.message);
        assert!(stage.message.contains("§5.9"), "{}", stage.message);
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
    fn the_grammar_names_each_clause_through_its_refusal_rules() {
        // `SV-CORPUS-GRAD.13c.2v.23`: one input per `@refusal` rule of the svpp grammar, read through the
        // registry; a rule with no row here is a clause nobody has seen named. `None` is a profile the
        // clause does not belong to. A row whose input the grammar accepts would be a test of nothing, so
        // each is held to a refusal first.
        let rows: &[(&str, &str, Option<&str>)] = &[
            ("`timescale\n", "sv_2023", Some("directive_no_arguments")),
            ("`ifdef (A)\n`endif\n", "sv_2017", Some("parenthesized_condition")),
            ("`else\n", "sv_2017", Some("conditional_orphan")),
            ("`endif\n", "sv_2017", Some("conditional_orphan")),
            ("`ifdef 9\n`endif\n", "sv_2017", Some("condition_malformed")),
            ("`define F(a,\nb) a\n", "sv_2023", Some("define_list_unclosed")),
            ("`define 9\n", "sv_2017", Some("define_malformed")),
            ("`undef 9\n", "sv_2017", Some("undef_malformed")),
            ("`include \"a.svh\" x\n", "sv_2017", Some("include_trailing_text")),
            ("`include a.svh\n", "sv_2017", Some("include_malformed")),
            ("`timescale frump\n", "sv_2017", Some("timescale_malformed")),
            ("`default_nettype invalid\n", "sv_2017", Some("default_nettype_malformed")),
            ("`unconnected_drive pull2\n", "sv_2017", Some("unconnected_drive_malformed")),
            ("`pragma\n", "sv_2017", Some("pragma_malformed")),
            ("`line 1 \"f\" 3\n", "sv_2017", Some("line_malformed")),
            ("`begin_keywords \"VAMS-2.3\"\n", "sv_2017", Some("begin_keywords_unknown_specifier")),
            ("`begin_keywords \"1800-2023\"\n", "sv_2017", Some("begin_keywords_edition")),
            ("`begin_keywords 1800\n", "sv_2017", Some("begin_keywords_malformed")),
            ("`nounconnected_drive x\n", "sv_2017", None),
            ("`end_keywords x\n", "sv_2017", None),
            ("`celldefine x\n", "sv_2017", None),
            ("`resetall x\n", "sv_2017", None),
            ("x `include \"a.svh\"\n", "sv_2017", Some("include_mid_line")),
            ("x `line 1 \"f\" 0\n", "sv_2017", Some("line_mid_line")),
            ("x ` y\n", "sv_2017", Some("backtick_outside_macro")),
            ("x\ry\n", "sv_2017", Some("lone_carriage_return")),
            ("logic a;\n/* b\nlogic c;\n", "sv_2017", Some("block_comment_unterminated")),
            ("\"\"\"str\n", "sv_2023", Some("triple_string_unterminated")),
            ("logic s = \"abc;\n", "sv_2017", Some("string_unterminated")),
            ("`ifdef A\nlogic a;\n", "sv_2017", Some("conditional_unterminated")),
            ("`ifdef A\n`ifdef B\nlogic a;\n`endif\n", "sv_2017", Some("conditional_unterminated")),
            ("`ifdef A\n`else\n`else\n`endif\n", "sv_2017", Some("conditional_second_else")),
            ("`ifdef A\n`elsif 9\n`endif\n", "sv_2017", Some("elsif_malformed")),
        ];
        for (text, profile, code) in rows {
            let answer = crate::parser_registry::read_grammar_refusal("systemverilog_preprocessor", Some(profile), text);
            let verdict = crate::parser_registry::parse_sample_with_profile("systemverilog_preprocessor", text, Some(profile));
            match code {
                Some(code) => {
                    assert_eq!(verdict, Some(false), "{text:?} under {profile}: this row tests a refusal");
                    assert_eq!(answer.as_ref().map(|hit| hit.code.as_str()), Some(*code), "{text:?} under {profile}");
                }
                // a directive with a defined end has no malformed form of its own: `x` is the next item
                None => assert_eq!(verdict, Some(true), "{text:?} under {profile}"),
            }
        }
    }

    #[test]
    fn the_embedding_api_reads_the_clause_by_name() {
        let refusal = crate::embedding_api::read_grammar_refusal_named("systemverilog_preprocessor", "sv_2017", "`timescale frump\n")
            .expect("a known grammar and profile")
            .expect("the grammar names it");
        assert_eq!(refusal.code, "timescale_malformed");
        assert!(refusal.clause.contains("§22.7 Syntax 22-6"), "{}", refusal.clause);
        // a family with no refusal rules names nothing, and an unknown name is a parse's own diagnostic
        assert_eq!(crate::embedding_api::read_grammar_refusal_named("json", "default", "{").ok().flatten(), None);
        assert!(crate::embedding_api::read_grammar_refusal_named("no_such_grammar", "default", "x").is_err());
        assert!(crate::embedding_api::read_grammar_refusal_named("systemverilog_preprocessor", "no_such_profile", "x").is_err());
    }

    #[test]
    fn a_first_pass_is_not_moved_by_a_grammar_that_names_its_refusals() {
        // the zero-cost half on the real grammar: an accepted file reads the same with and without asking,
        // and the same verdict answers before and after a second pass over the same bytes
        let text = "`define T(a,b) a/b\n`timescale `T(1ns,\n1ps)\nmodule m; endmodule\n";
        let before = crate::parser_registry::parse_sample_ast_json_with_profile("systemverilog_preprocessor", text, Some("sv_2017"));
        let _ = crate::parser_registry::read_grammar_refusal("systemverilog_preprocessor", Some("sv_2017"), text);
        let after = crate::parser_registry::parse_sample_ast_json_with_profile("systemverilog_preprocessor", text, Some("sv_2017"));
        assert_eq!(before.is_some(), after.is_some());
        let tree = before.expect("registered").expect("accepted");
        assert_eq!(tree, after.expect("registered").expect("accepted"));
        assert!(tree.to_string().contains("(1ns,\\n1ps)"), "{tree}");
    }

    #[test]
    fn a_usage_continued_onto_the_next_line_in_a_directive_parameter_reads_as_its_actuals_where_the_edition_allows() {
        // `SV-CORPUS-GRAD.13c.2v.17`: 1364-2005 and 1800-2017 let a directive's tokens cross lines, so the list
        // continues; under 1800-2023 (§22.2) the directive is one line, the usage ends at its name and the text follows
        let text = "`timescale `T(1ns,\n1ps)\nmodule m; endmodule\n";
        for (profile, continued) in [("sv_2017", true), ("verilog_2005", true), ("sv_2023", false), ("sv_2023_tolerant", false)] {
            let tree = crate::parser_registry::parse_sample_ast_json_with_profile("systemverilog_preprocessor", text, Some(profile))
                .expect("registered")
                .unwrap_or_else(|err| panic!("{profile}: {err}"));
            assert_eq!(tree.to_string().contains("(1ns,\\n1ps)"), continued, "{profile}: {tree}");
        }
        // `` `line `` owns its line in every edition (§22.12)
        for profile in ["sv_2017", "verilog_2005", "sv_2023"] {
            assert_eq!(
                crate::parser_registry::parse_sample_with_profile("systemverilog_preprocessor", "`line `L(1,\n2) \"f\" 0\n", Some(profile)),
                Some(false),
                "{profile}"
            );
        }
        // and the two readers agree on what the continued usage expands to
        let text = "`define T(u,p) u/p\n`timescale `T(1ns,\n1ps)\nmodule m; endmodule\n";
        let (stage, tree) = both(text, "sv_2017");
        assert_eq!(stage["text"], tree["text"]);
    }

    #[test]
    fn a_paste_under_verilog_2005_is_not_said_to_be_outside_macro_text() {
        // sv2v `core/net_base_type.sv`: the verilog_2005 replay read this as a token "outside macro text", inside a
        // `define. 1364-2005 has the token nowhere, so the words say that, wherever the reader meets it.
        for text in [
            "`define T(a) \\\n    wire x``a;\n",
            "`define REF\n`ifdef REF\n    `define T(a) \\\n        wire x``a;\n`endif\n",
            "`define REF\n`ifdef REF\n`define T(a) wire x``a;\n`endif\n",
            "`ifndef REF\n    `define T(a) \\\n        wire x``a;\n`endif\n",
        ] {
            let tree = preprocess_str("t.sv", text, &ctx(Engine::Tree, "verilog_2005")).expect_err("no paste in 1364-2005");
            assert!(tree.message.contains("IEEE 1364-2005 §19.3.1"), "{:?}: {}", text, tree.message);
            assert!(!tree.message.contains("outside macro text"), "{:?}: {}", text, tree.message);
        }
    }

    #[test]
    fn an_unterminated_conditional_is_refused_by_the_grammar() {
        // (d) part 2: with the stage's own clause, kind and message (sv2v `error/unmatched_ifdef.sv`)
        for text in ["`ifdef A\nlogic a;\n", "`ifdef A\n`ifdef B\nlogic a;\n`endif\n", "`ifndef FOO\nlogic a;\n`else\nlogic b;\n"] {
            let stage = preprocess_str("t.sv", text, &ctx(Engine::Stage, "sv_2017")).expect_err("stage");
            let refused = preprocess_str("t.sv", text, &ctx(Engine::Tree, "sv_2017")).expect_err("unterminated");
            assert_eq!(refused.kind, RefusalKind::UnterminatedConditional);
            assert_eq!((stage.kind, stage.message.split(" — ").next(), stage.line), (refused.kind, refused.message.split(" — ").next(), refused.line), "{:?}", text);
            assert!(refused.message.contains("unterminated conditional block in 't.sv'"), "{}", refused.message);
            assert!(stage.message.ends_with("IEEE 1800-2017 §22.6 Syntax 22-5"), "{}", stage.message);
        }
    }

    /// The tree's five outputs for `text`, or its refusal's code and message, under the reading named.
    fn tree_reading(text: &str, profile: &str, whole_rule: bool) -> Result<serde_json::Value, (String, String)> {
        use super::super::conditions::readings;
        readings::force_whole_rule(whole_rule);
        let result = preprocess_str("t.sv", text, &ctx(Engine::Tree, profile));
        readings::force_whole_rule(false);
        match result {
            Ok(output) => Ok(serde_json::to_value(crate::preprocessing_stage::StageOutput::from(output)).unwrap()),
            Err(refusal) => Err((refusal.code.to_string(), refusal.message.clone())),
        }
    }

    const EVERY_PROFILE: [&str; 4] = ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"];

    // ── slice B: a conditional is read once, and reads as the whole-rule reading reads it ────

    #[test]
    fn a_conditional_is_read_once_whatever_its_depth() {
        use super::super::conditions::readings;
        // an include guard, a conditional inside it, a conditional inside that one
        let text = "`ifndef G\n`define G\n`ifdef A\nwire a;\n`ifdef B\nwire b;\n`else\nwire nb;\n`endif\n`elsif C\nwire c;\n`endif\n`endif\nwire z;\n";
        for profile in EVERY_PROFILE {
            readings::take();
            let once = tree_reading(text, profile, false);
            assert_eq!(readings::take(), [3, 0, 0], "{profile}: three conditionals read once, none re-read, nothing abandoned");
            let whole = tree_reading(text, profile, true);
            assert_eq!(readings::take(), [0, 3, 0], "{profile}: the whole-rule reading re-reads each of the three");
            assert!(once.is_ok(), "{profile}: {once:?}");
            assert_eq!(once, whole, "{profile}");
        }
    }

    #[test]
    fn the_single_reading_agrees_with_the_whole_rule_reading_on_every_shape() {
        let texts = [
            "`ifdef A\nx\n`elsif B\ny\n`else\nz\n`endif // done\n",
            "`define B\n`ifdef A\nx\n`elsif B\ny\n`elsif C\nw\n`else\nz\n`endif\n",
            "a `ifdef A b `else c `endif d\n",
            "/* c */ `ifdef A\nx\n`endif\n",
            "  \t`ifndef A\n  x\n  `endif\n",
            "`ifdef A\n`define\n`endif\n",
            "`define A\n`ifdef A\n`define\n`endif\n",
            "`ifdef A\nx\n",
            "`ifdef A\nx\n`else\ny\n",
            "`ifdef A\n`else\n`else\n`endif\n",
            "`ifdef A\n`else\n`elsif B\n`endif\n",
            "`endif\n",
            "x\n`else\ny\n",
            "`ifdef A\r\nx\r\n`endif\r\n",
            "`ifdef (A && !B)\nx\n`endif\n",
            "`define A\n`ifdef (A || B)\nx\n`elsif (C)\ny\n`endif\n",
            "`ifdef \\esc*ape \nx\n`endif\n",
            "`ifndef G\n`define G\n`define M(a) a+1\nwire [`M(2):0] w;\n`endif\n",
            "`ifdef A\n`ifdef B\n`ifdef C\n`ifdef D\nd\n`endif\nc\n`endif\nb\n`endif\na\n`endif\nz\n",
            "`ifndef A\n`ifndef B\n`ifndef C\n`define D 1\nc `D\n`endif\nb `D\n`endif\na `D\n`endif\n",
            "`ifdef A `endif",
            "`ifdef",
            "`ifdef A\n\"open string\n`endif\n",
            "`ifdef A\n/* open comment\n`endif\n",
            "`ifndef A\n`include \"missing.svh\"\n`endif\n",
            "`ifdef A\n`line 3 \"f.sv\" 0\nx\n`endif\ny\n",
            "`ifndef A\n`timescale 1ns/1ps\n`default_nettype none\n`resetall\n`endif\n",
            "`define M(x) `ifdef x 1 `else 0 `endif\n`M(A)\n",
            "`ifndef A\n`define F(a, \\\n  b) a b\n`F(1,\n 2)\n`endif\n",
            "`ifdef A \nx\n`elsif B\t\ny\n`else \nz\n`endif \nw\n",
            "`ifndef A /* c */ // t\nx\n`else /* c */\ny\n`endif /* c */ // t\n",
            "`define elsewhere 1\n`define endifx 2\n`ifndef A\n`elsewhere\n`endifx\n`endif\n",
            "`ifdef A\nx\n`endifx\n",
            "`ifdef A\nx\n`else\ny\n`elsif B\nz\n`endif\n",
        ];
        for text in texts {
            for profile in EVERY_PROFILE {
                assert_eq!(tree_reading(text, profile, false), tree_reading(text, profile, true), "{profile}: {text:?}");
            }
        }
    }

    #[test]
    fn a_conditional_that_does_not_read_piece_by_piece_is_left_to_the_whole_rule_reading() {
        use super::super::conditions::readings;
        // no `endif: the single reading gives the text up, and the refusal is the grammar's
        readings::take();
        let refused = tree_reading("`ifdef A\nx\n", "sv_2017", false);
        assert_eq!(readings::take(), [0, 0, 1], "abandoned once, and no conditional walked");
        assert!(refused.is_err(), "{refused:?}");
        // a block comment before the keyword is the grammar's inline trivia: still read once
        readings::take();
        let commented = tree_reading("/* c */ `ifdef A\nx\n`endif\n", "sv_2017", false);
        assert_eq!(readings::take(), [1, 0, 0]);
        assert!(commented.is_ok(), "{commented:?}");
    }

    #[test]
    fn a_directive_followed_by_white_space_is_still_read_once() {
        use super::super::conditions::readings;
        // measured on the corpus sample before this test: a rule method that fails leaves the parser past
        // the trivia it consumed, so a reader that PROBED `conditional_tail` after `` `endif `` and a
        // space lost its cursor and gave the whole text up (3,112 of 35,299 conditionals under sv_2023)
        for (text, conditionals) in [
            ("`ifdef A \nx\n`elsif B\t\ny\n`else \nz\n`endif \nw\n", 1),
            ("`ifndef A /* c */ // t\nx\n`else /* c */\ny\n`endif /* c */ // t\n", 1),
            ("`ifndef G \n`ifdef A  \nx\n`endif  \n`endif \n", 2),
            // a macro whose name only begins like a conditional keyword is a usage, not the group's end
            ("`define elsewhere 1\n`define endifx 2\n`ifndef A\n`elsewhere\n`endifx\n`endif\n", 1),
        ] {
            for profile in EVERY_PROFILE {
                readings::take();
                let once = tree_reading(text, profile, false);
                assert_eq!(readings::take(), [conditionals, 0, 0], "{profile}: {text:?}");
                assert!(once.is_ok(), "{profile}: {text:?}: {once:?}");
                assert_eq!(once, tree_reading(text, profile, true), "{profile}: {text:?}");
            }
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

    #[test]
    fn a_macro_string_whose_line_ends_in_two_backslashes_is_left_open_in_either_block() {
        // `.13c.2v.70` (svpp 1.0.27, service 1.1.11, ledger `SVPP-0068`): inside a macro string a backslash takes the character
        // after it, so two before the line end are an escaped backslash and the line end is bare; the macro string closes on
        // its logical line, and nothing closes this one. Through service 1.1.10 the older reader continued the define and the
        // `" on the next line closed it, compiled or ignored. Three backslashes continue it under both readers.
        for profile in ["sv_2017", "sv_2023"] {
            for text in ["`define M `\"a\\\\\n`\"\nx `M y\n", "`ifdef X\n`define M `\"a\\\\\n`\"\n`endif\nx\n"] {
                for engine in [Engine::Stage, Engine::Tree] {
                    preprocess_str("t.sv", text, &ctx(engine, profile)).expect_err("an even run before the line end");
                }
            }
            let (stage, tree) = both("`define M `\"a\\\\\\\n`\"\nx `M y\n", profile);
            assert_eq!(stage["text"], tree["text"], "{profile}");
        }
    }

    #[test]
    fn under_1364_2005_a_string_literal_is_on_one_line() {
        // `.13c.2v.69` (svpp 1.0.27, service 1.1.11, ledger `SVPP-0069`). 1364-2005 §3.6: "A string is a sequence of
        // characters enclosed by double quotes ("") and contained on a single line"; its escapes hold no backslash-newline.
        // In a block the compiler ignores the lexical conventions hold too (§19.4). Through 1.0.26 a backslash before the
        // line end continued the literal under every profile.
        for text in ["`ifdef X\n`define M \"a\\\n b\"\n`endif\nx\n", "`ifdef X\nx = \"a\\\n b\";\n`endif\nx\n"] {
            for engine in [Engine::Stage, Engine::Tree] {
                let refused = preprocess_str("t.sv", text, &ctx(engine, "verilog_2005")).expect_err("1364-2005 continues no string");
                assert!(refused.message.contains("1364-2005 §3.6"), "{engine:?}: {}", refused.message);
            }
            let (stage, tree) = both(text, "sv_2017");
            assert_eq!(stage["text"], tree["text"]);
        }
        // a line of text the compiler reads: the default reader refuses it, as the grammar does; the older reader leaves a
        // string left open on a compiled line to the parser after it, as it does with any (its design, unchanged)
        let refused = preprocess_str("t.sv", "x = \"a\\\n b\";\n", &ctx(Engine::Tree, "verilog_2005")).expect_err("open string");
        assert!(refused.message.contains("t.sv:1"), "{}", refused.message);
    }

    #[test]
    fn the_escaped_quote_is_a_token_of_a_defines_text_under_ieee_1800_and_none_under_1364_2005() {
        // `.13c.2v.69` (svpp 1.0.27, service 1.1.11, ledgers `SVPP-0070` and `SVPP-0067`). 1800-2017 / 1800-2023 §22.5.1:
        // "The `define macro text can also include `", `\`", and ``." So `\`" is a token wherever it stands in a define's
        // text, in a conditional's group as outside one: `/*` after it opens a block comment that nothing closes, and a `"`
        // after it opens a string literal. 1364-2005 has none of these tokens: there `\`"abc" is a usage of the macro
        // `\`"abc"` (§3.7.1), and the define is legal. Through 1.0.26 a group read `\`"` as a grave accent and an escaped name
        // under IEEE 1800 (`.13c.2v.68`'s w03), and both readers refused the 1364-2005 define as split across a string.
        let ignored = ["`ifdef X\n`define M `\\`\"/*\n`endif\nx\n", "`ifdef X\n`define M `\\`\"abc\"\n`endif\nx\n"];
        let compiled = ["`define M `\\`\"abc\"\nx\n", "`define X\n`ifdef X\n`define M `\\`\"abc\"\n`endif\nx\n"];
        for profile in ["sv_2017", "sv_2023"] {
            for text in ignored.iter().chain(compiled.iter()) {
                for engine in [Engine::Stage, Engine::Tree] {
                    preprocess_str("t.sv", text, &ctx(engine, profile)).expect_err("the escaped quote, then what it leaves open");
                }
            }
        }
        for text in ignored.iter().chain(compiled.iter()).chain(["`define M `\\`\"\nx\n", "`define M x `\\`\" y\nx\n"].iter()) {
            let (stage, tree) = both(text, "verilog_2005");
            assert_eq!(stage["text"], tree["text"], "{text:?}");
        }
    }

    #[test]
    fn a_grave_accent_that_begins_nothing_in_a_defines_text_is_refused_at_the_define() {
        // `.13c.2v.69` (service 1.1.11): a grave accent "introduces a compiler directive or a text macro usage" (1800 §22.2,
        // 1364-2005 clause 19), and in IEEE 1800 a macro-text token; one that begins none makes the define malformed, as the
        // default reader's grammar reads it, whether the macro is used or not. Through service 1.1.10 the older reader refused
        // it only at a usage, so an unused define passed; and under 1364-2005, which has no `" token, `define M `"a`" passed
        // under it too.
        for profile in ["verilog_2005", "sv_2017", "sv_2023"] {
            for engine in [Engine::Stage, Engine::Tree] {
                let refused = preprocess_str("t.sv", "`define M a ` b\nx\n", &ctx(engine, profile)).expect_err("a lone grave accent");
                assert_eq!(refused.code, "E_SVPP_DEFINE_MALFORMED", "{profile} {engine:?}: {}", refused.message);
            }
        }
        for engine in [Engine::Stage, Engine::Tree] {
            preprocess_str("t.sv", "`define M `\"a`\"\nx\n", &ctx(engine, "verilog_2005")).expect_err("1364-2005 has no `\"");
        }
    }

    #[test]
    fn under_1800_2023_a_defines_block_comment_that_never_closes_is_refused() {
        // `.13c.2v.69` (service 1.1.11, ledger `SVPP-0071`). 1800-2023 §22.5.1: a newline "in a block comment" does not end
        // the macro text, so the comment carries the define; one that the text never closes reaches the end of the file
        // (§5.4: "A block comment shall start with /* and end with */"). Through service 1.1.10 the older reader took the
        // rest of the file as the define's text.
        for engine in [Engine::Stage, Engine::Tree] {
            preprocess_str("t.sv", "`define M a /*\nmodule m; endmodule\n", &ctx(engine, "sv_2023")).expect_err("a comment to the end");
        }
        let (stage, tree) = both("`define M a /*\nmodule m; endmodule */\nx\n", "sv_2023");
        assert_eq!(stage["text"], tree["text"]);
    }
}
