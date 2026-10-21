//! `SVPP-EXPANSION.9.3`(a) — the walk over the svpp tree (behind the generated parser).
//!
//! The items are parsed one at a time by driving the generated `parse_pp_item` ([`parse_items`]):
//! the node each call returns carries its own span, so `content[span]` is the item's exact text —
//! what the stage's loop saw as its raw line(s), terminator included — while the shaped `body`
//! gives the words the engine needs (the kind, a macro's name). Every item kind this sub-slice
//! does not read is refused by name ([`deferred`]) with the sub-slice that brings it.

use super::super::keyword_versions::version_for_profile;
use super::super::preprocessor::{
    IncludePathPolicy, MacroRedefinitionPolicy, PreprocessorEventKind, PreprocessorState, RefusalKind, RefusalSite,
    contains_line_start_backtick, define_leaves_block_comment_open, expand_builtin_macro,
    expand_directive_argument, expand_macros_in_text, has_unclosed_function_macro_invocation,
    define_formal_list_unclosed, line_has_continuation, macro_text_leaves_string_open, parse_define_directive,
    parse_directive_line, parse_include_directive, parse_line_directive, parse_macro_name_token,
    preprocess_file_internal, protect_pragma_has_keyword, reads_1800_2023, resolve_include_path,
    split_lines_preserve_terminator, strip_line_continuation,
};
use super::fragments::{as_str, field};
use super::refusal;
use crate::ast_pipeline::{NodeArena, ParseContent, PgenValue, runtime_logger_box};
use crate::generated_parsers::systemverilog_preprocessor::SystemverilogPreprocessorParser;
use anyhow::{Context, Result};
use std::cell::{Cell, RefCell};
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
            let stop_line = line_base.unwrap_or_else(|| lines.line_of(failure.at));
            clause_bearing_refusal(state, content, failure.at, file_path, stop_line)?;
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

/// A line the grammar rejected at the top level, read by the stage's own readers so the refusal
/// names the CLAUSE where the stage would: a malformed `` `define `` through the stage's define reader
/// (the 1800-2017 open-comment refusal first, as the stage orders them), then the stage's post-pass
/// over the output — a stray macro-string or paste token, an undefined usage — over this one line.
/// `Ok(())` means none of them refuses it, and the caller names the byte.
fn clause_bearing_refusal(
    state: &mut PreprocessorState,
    content: &str,
    at: usize,
    file_path: &Path,
    line_no: usize,
) -> Result<()> {
    let lrm_2023 = reads_1800_2023(&state.config);
    let line_end = content[at..].find('\n').map(|k| at + k + 1).unwrap_or(content.len());
    let first = &content[at..line_end];
    let trimmed = first.trim_start_matches([' ', '\t']);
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
        if let Some((_, rest)) = parse_directive_line(joined.trim_start_matches([' ', '\t'])) {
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
    state.append_output_chunk(first, file_path, line_no, 1, first.chars().count().max(1));
    state.refuse_unresolved_backticks()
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
                    (None, true) => {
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
                        plain_line(state, walk, &logical, file_path, line_no, depth)?;
                    }
                    (None, false) => skipped(state, line_no, "inactive branch".to_string()),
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
        assert!(refused.message.contains("rejects 't.sv' at byte"), "{}", refused.message);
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
        assert!(refused.message.contains("rejects 't.sv' at byte"), "{}", refused.message);
    }

    #[test]
    fn an_unterminated_conditional_is_refused_by_the_grammar() {
        let refused = preprocess_str("t.sv", "`ifdef A\nlogic a;\n", &ctx(Engine::Tree, "sv_2017")).expect_err("unterminated");
        assert_eq!(refused.kind, RefusalKind::Other);
        assert!(refused.message.contains("rejects 't.sv' at byte"), "{}", refused.message);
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
        assert!(refused.message.contains("rejects 't.sv' at byte"), "{}", refused.message);
    }
}
