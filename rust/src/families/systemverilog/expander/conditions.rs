//! `SVPP-EXPANSION.9.3`(b) — conditionals over the svpp tree: the groups, the three condition
//! shapes, a `malformed_directive` inside a group, liveness on every event.
//!
//! A `conditional` item's node is shaped, so its branches' lines carry no spans. The item's byte
//! range is re-read by the grammar's OWN rules, driven in the grammar's own order — `pp_if_keyword`,
//! `if_condition`, `conditional_tail?`, `newline?`, `pp_group_item*`, then `kw_elsif` /
//! `kw_else` / `kw_endif` — each on a fresh parser over the remaining bytes, so every piece comes
//! back with its span and no reading is added that the grammar does not make. The conditions are
//! then evaluated as the stage evaluates them (its own functions, its own policies and warnings),
//! an `expression` (IEEE 1800-2023 §22.6) by a tree evaluator over the shaped operators, and each
//! branch's items are walked with its liveness.
//!
//! `SVPP-EXPANSION.9.3`(d) part 3 slice B — [`read_items_once`] makes that reading the FIRST one:
//! the item loop reads a conditional's pieces itself, in the same order, on its own parser under
//! the fused twin, so a conditional's bytes are parsed once whatever its nesting depth. Measured
//! before it (`docs/tasks/artifacts/svpp_expansion/whole_unit_cost/nesting.tsv`): the whole-rule
//! parse of a conditional followed by [`read_conditional`]'s re-read on fresh parsers cost one more
//! reading of the bytes per nesting level, and an include guard is a conditional.
//! [`read_conditional`] stays for a conditional the grammar parsed as one item.

use super::super::keyword_versions::version_for_profile;
use super::super::preprocessor::{
    PreprocessorEventKind, PreprocessorState, RefusalKind, eval_symbol_condition,
    evaluate_elsif_expression, expand_directive_argument, is_compiler_directive_name,
    is_conditional_symbol_as_written, reads_1800_2023, split_conditional_argument,
    split_conditional_expression,
};
use super::super::standard_citations::Rule;
use super::fragments::{as_str, field, render_value};
use super::refusal;
use super::tree::{Item, ParseFailure, Walk, after_inline_trivia, shaped_of, walk_items};
use crate::ast_pipeline::{NodeArena, ParseContent, ParseNode, ParseResult, PgenValue, runtime_logger_box};
use crate::generated_parsers::systemverilog_preprocessor::SystemverilogPreprocessorParser;
use anyhow::Result;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Keyword {
    Ifdef,
    Ifndef,
    Elsif,
    Else,
}

/// One branch: its directive line (the keyword through the newline, when there is one), where the
/// keyword ends, its condition (none for `else`) and the group's items, each with its span.
pub(super) struct Branch<'input> {
    pub keyword: Keyword,
    pub head: Range<usize>,
    pub kw_end: usize,
    /// the condition's bytes and, when the grammar shaped it (a 1800-2023 `expression`, a
    /// `macro_usage`), its shaped value — an identifier is an unshaped sequence and has none
    pub condition: Option<(Range<usize>, Option<PgenValue<'input>>)>,
    pub items: Vec<Item<'input>>,
}

pub(super) struct Conditional<'input> {
    pub branches: Vec<Branch<'input>>,
    /// the `` `endif `` line
    pub endif: Range<usize>,
}

/// One rule at `at`, on a fresh parser over `content[at..end]`: the absolute end and the node.
fn try_rule<'input, F>(
    content: &'input str,
    arena: &'input NodeArena<'input>,
    at: usize,
    end: usize,
    profile: &str,
    rule: F,
) -> Option<(usize, ParseNode<'input>)>
where
    F: FnOnce(&mut SystemverilogPreprocessorParser<'input>) -> ParseResult<ParseNode<'input>>,
{
    if at >= end {
        return None;
    }
    let mut parser = SystemverilogPreprocessorParser::new(
        &content[at..end],
        arena,
        runtime_logger_box("svpp.expander.conditional"),
    );
    parser.set_grammar_profile(Some(profile));
    match rule(&mut parser) {
        Ok(node) if node.span.start == 0 && node.span.end > 0 => Some((at + node.span.end as usize, node)),
        _ => None,
    }
}

/// Re-read a `conditional` item's bytes by the grammar's own rules, piece by piece.
pub(super) fn read_conditional<'input>(
    content: &'input str,
    arena: &'input NodeArena<'input>,
    range: Range<usize>,
    profile: &str,
) -> Result<Conditional<'input>, ParseFailure<'input>> {
    let end = range.end;
    let fail = |at: usize, what: &str| ParseFailure {
        items: Vec::new(),
        at,
        furthest: at,
        message: format!("the conditional's {} did not re-read at byte {}", what, at),
    };
    let (kw_end, kw_node) = try_rule(content, arena, range.start, end, profile, |p| p.parse_pp_if_keyword())
        .ok_or_else(|| fail(range.start, "opening keyword"))?;
    let mut keyword = match shaped_of(&kw_node.content).and_then(|v| field(&v, "kind").and_then(as_str)) {
        Some("ifndef") => Keyword::Ifndef,
        _ => Keyword::Ifdef,
    };
    let mut head_start = range.start;
    let mut kw_end = kw_end;
    let mut at = kw_end;
    let mut branches = Vec::new();
    loop {
        let condition = if keyword == Keyword::Else {
            None
        } else {
            let (c_end, c_node) = try_rule(content, arena, at, end, profile, |p| p.parse_if_condition())
                .ok_or_else(|| fail(at, "condition"))?;
            let value = shaped_of(&c_node.content);
            let cond_range = at..c_end;
            at = c_end;
            Some((cond_range, value))
        };
        if let Some((t_end, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_conditional_tail()) {
            at = t_end;
        }
        if let Some((n_end, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_newline()) {
            at = n_end;
        }
        let head = head_start..at;
        let mut items = Vec::new();
        while at < end {
            match try_rule(content, arena, at, end, profile, |p| p.parse_pp_group_item()) {
                Some((i_end, node)) => {
                    let value = shaped_of(&node.content).ok_or_else(|| fail(at, "group item's shaped value"))?;
                    let kind = field(&value, "kind").and_then(as_str).unwrap_or("");
                    let body = field(&value, "body").cloned();
                    items.push(Item { range: at..i_end, kind, body, conditional: None });
                    at = i_end;
                }
                None => break,
            }
        }
        branches.push(Branch { keyword, head, kw_end, condition, items });
        if let Some((e, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_kw_elsif()) {
            keyword = Keyword::Elsif;
            head_start = at;
            kw_end = e;
            at = e;
            continue;
        }
        if let Some((e, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_kw_else()) {
            keyword = Keyword::Else;
            head_start = at;
            kw_end = e;
            at = e;
            continue;
        }
        if let Some((e, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_kw_endif()) {
            let endif_start = at;
            at = e;
            if let Some((t_end, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_conditional_tail()) {
                at = t_end;
            }
            if let Some((n_end, _)) = try_rule(content, arena, at, end, profile, |p| p.parse_newline()) {
                at = n_end;
            }
            return Ok(Conditional { branches, endif: endif_start..at });
        }
        return Err(fail(at, "next directive (`elsif / `else / `endif)"));
    }
}

/// The reading gave up: a piece did not read where the text said it would, or a node did not start
/// at the cursor. The caller falls back to the whole-rule reading of the text.
struct Abandoned;

/// The conditional keywords, as the text ahead is tested for them.
const IFDEF: &str = "`ifdef";
const IFNDEF: &str = "`ifndef";
const ELSIF: &str = "`elsif";
const ELSE: &str = "`else";
const ENDIF: &str = "`endif";

/// The cursor of [`read_items_once`]: one parser over the whole content, and the byte the next
/// piece starts at.
///
/// A generated rule method that FAILS leaves the parser past the input it consumed before failing
/// (measured: `conditional_tail` on `` `endif `` followed by a space leaves it past the space). When
/// this reader was written the parser offered no way to put it back, so it never calls a rule to
/// find out whether it matches: it looks at the text ahead — past the grammar's inline trivia — and
/// calls the one rule that text opens. The grammar still does the reading; a rule that fails where
/// the text promised it, or a node that does not start at the cursor, abandons the reading. Since
/// `ENGINE-UNIVERSAL-SERVICES.121` L5 the parser's `speculate` puts a failed rule back; reading the
/// optional pieces through it instead of predicting them is `SVPP-EXPANSION.9.3`(d) part 3's open
/// item, not measured.
struct OnceReader<'input> {
    content: &'input str,
    parser: SystemverilogPreprocessorParser<'input>,
    at: usize,
}

impl<'input> OnceReader<'input> {
    /// The text at the cursor past the grammar's `inline_trivia` (spaces, tabs, closed block comments).
    fn ahead(&self) -> &'input str {
        after_inline_trivia(&self.content[self.at..])
    }

    /// The conditional keyword the text ahead opens with, read as the grammar's keyword tokens read
    /// one (the word, then no word character: `` `elsewhere `` is a macro usage).
    fn keyword_ahead(&self) -> Option<&'static str> {
        let ahead = self.ahead();
        if !ahead.starts_with('`') {
            return None;
        }
        [IFDEF, IFNDEF, ELSIF, ELSE, ENDIF].into_iter().find(|word| {
            ahead.strip_prefix(word).is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
        })
    }

    /// One rule the text ahead opens: its node, which must start at the cursor and hold a byte.
    fn expect<F>(&mut self, rule: F) -> Result<ParseNode<'input>, Abandoned>
    where
        F: FnOnce(&mut SystemverilogPreprocessorParser<'input>) -> ParseResult<ParseNode<'input>>,
    {
        match rule(&mut self.parser) {
            Ok(node) if node.span.start as usize == self.at && node.span.end as usize > self.at => {
                self.at = node.span.end as usize;
                Ok(node)
            }
            _ => Err(Abandoned),
        }
    }

    /// `conditional_tail? newline?` after a directive: a `//` comment, then the line's end.
    fn tail_and_newline(&mut self) -> Result<(), Abandoned> {
        if self.ahead().starts_with("//") {
            self.expect(|p| p.parse_conditional_tail())?;
        }
        let ahead = self.ahead();
        if ahead.starts_with('\n') || ahead.starts_with("\r\n") {
            self.expect(|p| p.parse_newline())?;
        }
        Ok(())
    }

    /// The item at the cursor: a conditional read piece by piece, or one `pp_item` (`group`: one
    /// `pp_group_item`). `Ok(None)`: a group's items end here, at the `` `elsif `` / `` `else `` /
    /// `` `endif `` the grammar's `pp_group_item*` stops before.
    fn item(&mut self, group: bool) -> Result<Option<Item<'input>>, Abandoned> {
        let start = self.at;
        match self.keyword_ahead() {
            Some(IFDEF | IFNDEF) => {
                let keyword = self.expect(|p| p.parse_pp_if_keyword())?;
                let conditional = self.conditional(start, &keyword)?;
                #[cfg(test)]
                readings::count(readings::ONCE);
                return Ok(Some(Item {
                    range: start..self.at,
                    kind: "conditional",
                    body: None,
                    conditional: Some(Box::new(conditional)),
                }));
            }
            Some(_) if group => return Ok(None),
            _ => {}
        }
        let node = if group { self.expect(|p| p.parse_pp_group_item())? } else { self.expect(|p| p.parse_pp_item())? };
        // the two readings this replaces: `parse_items` takes a top-level item's own shaped value,
        // `read_conditional` a group item's through its alternative
        let value = match (&node.content, group) {
            (ParseContent::Shaped(value), false) => *value,
            (_, false) => return Err(Abandoned),
            (content, true) => shaped_of(content).ok_or(Abandoned)?,
        };
        let kind = field(&value, "kind").and_then(as_str).unwrap_or("");
        let body = field(&value, "body").cloned();
        Ok(Some(Item { range: start..self.at, kind, body, conditional: None }))
    }

    /// The rest of a conditional whose opening keyword was just read, in the grammar's own order
    /// (`pp_conditional := pp_if_branch pp_elsif_branch* pp_else_branch? … pp_endif`): the condition,
    /// `conditional_tail?`, `newline?`, the group's items; `` `elsif `` groups, at most one
    /// `` `else `` group, then `` `endif `` with its tail and newline.
    fn conditional(&mut self, start: usize, keyword_node: &ParseNode<'input>) -> Result<Conditional<'input>, Abandoned> {
        let mut keyword = match shaped_of(&keyword_node.content).and_then(|v| field(&v, "kind").and_then(as_str)) {
            Some("ifndef") => Keyword::Ifndef,
            _ => Keyword::Ifdef,
        };
        let mut head_start = start;
        let mut kw_end = self.at;
        let mut branches = Vec::new();
        loop {
            let condition = if keyword == Keyword::Else {
                None
            } else {
                let condition_start = self.at;
                let node = self.expect(|p| p.parse_if_condition())?;
                Some((condition_start..self.at, shaped_of(&node.content)))
            };
            self.tail_and_newline()?;
            let head = head_start..self.at;
            let mut items = Vec::new();
            while self.at < self.content.len() {
                match self.item(true)? {
                    Some(item) => items.push(item),
                    None => break,
                }
            }
            let after_else = keyword == Keyword::Else;
            branches.push(Branch { keyword, head, kw_end, condition, items });
            let directive = self.at;
            match self.keyword_ahead() {
                Some(ELSIF) if !after_else => {
                    self.expect(|p| p.parse_kw_elsif())?;
                    keyword = Keyword::Elsif;
                }
                Some(ELSE) if !after_else => {
                    self.expect(|p| p.parse_kw_else())?;
                    keyword = Keyword::Else;
                }
                Some(ENDIF) => {
                    self.expect(|p| p.parse_kw_endif())?;
                    self.tail_and_newline()?;
                    return Ok(Conditional { branches, endif: directive..self.at });
                }
                // the end of the text, or a second `else / an `elsif after it: the grammar's to refuse
                _ => return Err(Abandoned),
            }
            head_start = directive;
            kw_end = self.at;
        }
    }
}

/// `content`'s top-level items with every conditional read ONCE: the item loop's own parser, under
/// the fused twin, reads a conditional's pieces in the grammar's order instead of parsing it as one
/// `pp_item` and re-reading its bytes at each nesting level. `None`: some piece did not read this
/// way — the caller takes the grammar's whole-rule reading ([`super::tree::parse_items`]), which
/// accepts or refuses the text exactly as it did before this reading existed.
pub(super) fn read_items_once<'input>(
    content: &'input str,
    arena: &'input NodeArena<'input>,
    profile: &str,
) -> Option<Vec<Item<'input>>> {
    #[cfg(test)]
    if readings::whole_rule_forced() {
        return None;
    }
    let mut parser = SystemverilogPreprocessorParser::new(content, arena, runtime_logger_box("svpp.expander"));
    parser.set_grammar_profile(Some(profile));
    parser.enter_bare_parse();
    let mut reader = OnceReader { content, parser, at: 0 };
    let mut items = Vec::new();
    while reader.at < content.len() {
        match reader.item(false) {
            Ok(Some(item)) => items.push(item),
            // a line the grammar rejects, or a piece that did not read where the text promised it
            Ok(None) | Err(Abandoned) => {
                #[cfg(test)]
                readings::count(readings::ABANDONED);
                return None;
            }
        }
    }
    Some(items)
}

/// IEEE 1800-2023 §22.6's `ifdef_macro_expression`, over the shaped tree the grammar built:
/// an identifier is *defined?* (the stage's own symbol test, with its policy), `!` negates,
/// `&&` / `||` / `->` / `<->` combine (both sides evaluated, so the policy's warnings fire for
/// every symbol named), a group is its inner expression, a macro usage is expanded first.
fn eval_expression(
    value: &PgenValue<'_>,
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    line_no: usize,
) -> Result<bool> {
    let kind = field(value, "kind").and_then(as_str).unwrap_or("");
    let inner = |key: &str| -> Result<&PgenValue<'_>> {
        field(value, key).ok_or_else(|| {
            refusal(
                RefusalKind::Other,
                Some(walk.file_path),
                Some(line_no),
                format!("expander=tree: an ifdef expression node of kind '{}' carries no `{}`", kind, key),
            )
        })
    };
    match kind {
        "expression" | "group" => eval_expression(inner("expression")?, state, walk, line_no),
        "not" => Ok(!eval_expression(inner("operand")?, state, walk, line_no)?),
        "binary" => {
            let left = eval_expression(inner("left")?, state, walk, line_no)?;
            let right = eval_expression(inner("right")?, state, walk, line_no)?;
            match field(value, "operator").and_then(as_str).unwrap_or("") {
                "&&" => Ok(left && right),
                "||" => Ok(left || right),
                "->" => Ok(!left || right),
                "<->" => Ok(left == right),
                other => Err(refusal(
                    RefusalKind::Other,
                    Some(walk.file_path),
                    Some(line_no),
                    format!("expander=tree: an ifdef expression operator '{}' this reader does not know", other),
                )),
            }
        }
        "identifier" => {
            // the name's own token, the envelope's last string: its layout may hold a comment
            // (`( /*c*/ A )`). An escaped name is one key with its simple spelling, as the stage's reader
            // keys it (`parse_macro_name_token`; 1800-2023 §22.5.1), so the backslash goes here too.
            let name = inner("name")?;
            let token = match name {
                PgenValue::Array(parts) => parts.last().and_then(as_str),
                other => as_str(other),
            }
            .unwrap_or("");
            let (symbol, _) = split_conditional_argument(token);
            eval_symbol_condition(symbol, state, walk.file_path, line_no, "ifdef")
        }
        "macro_usage" => {
            let mut text = String::new();
            render_value(inner("name")?, &mut text);
            if let Some(arguments) = field(value, "arguments").and_then(as_str) {
                text.push_str(arguments);
            }
            let (exp_file, exp_line) = walk.expansion_site(line_no);
            let expanded = expand_directive_argument(text.trim_start(), state, exp_file.as_path(), exp_line)?;
            let (name, _) = split_conditional_argument(&expanded);
            eval_symbol_condition(name, state, walk.file_path, line_no, "ifdef")
        }
        other => Err(refusal(
            RefusalKind::Other,
            Some(walk.file_path),
            Some(line_no),
            format!("expander=tree: an ifdef expression node of kind '{}' this reader does not know", other),
        )),
    }
}

fn is_expression(condition: &Option<(Range<usize>, Option<PgenValue<'_>>)>) -> bool {
    condition
        .as_ref()
        .and_then(|(_, value)| value.as_ref())
        .map(|value| field(value, "kind").and_then(as_str) == Some("expression"))
        .unwrap_or(false)
}

fn expression_of<'a, 'input>(condition: &'a Option<(Range<usize>, Option<PgenValue<'input>>)>) -> &'a PgenValue<'input> {
    condition.as_ref().and_then(|(_, value)| value.as_ref()).expect("an expression condition carries its shaped value")
}

/// The stage's conditional arms over the conditional's branches — the ones the item loop read
/// (`item.conditional`), or the re-read of a conditional the grammar parsed as one item: the frame
/// (`parent_active`, `current_active`, `branch_taken`), the events with their liveness, each group
/// walked live or skipped.
pub(super) fn conditional_item(
    state: &mut PreprocessorState,
    walk: &Walk<'_, '_>,
    item: &Item<'_>,
    active: bool,
) -> Result<()> {
    let reread;
    let conditional: &Conditional<'_> = match item.conditional.as_deref() {
        Some(conditional) => conditional,
        None => {
            #[cfg(test)]
            readings::count(readings::REREAD);
            let first_line = walk.line_base.unwrap_or_else(|| walk.lines.line_of(item.range.start));
            reread = read_conditional(walk.content, walk.arena, item.range.clone(), walk.profile).map_err(|failure| {
                refusal(
                    RefusalKind::Other,
                    Some(walk.file_path),
                    Some(first_line),
                    format!(
                        "expander=tree: the conditional at {}:{} parsed as one item but did not re-read by its own rules: {}",
                        walk.file_path.display(),
                        first_line,
                        failure.message
                    ),
                )
            })?;
            &reread
        }
    };
    let lrm_2023 = reads_1800_2023(&state.config);
    let parent_active = active;
    let mut branch_taken = false;
    let mut current_active = false;
    for branch in &conditional.branches {
        let line_no = walk.line_base.unwrap_or_else(|| walk.lines.line_of(branch.head.start));
        // the stage's `rest`: everything after the keyword, leading white space trimmed
        let rest: &str = walk.content[branch.kw_end..branch.head.end].trim_start();
        match branch.keyword {
            Keyword::Ifdef | Keyword::Ifndef => {
                let is_ifdef = branch.keyword == Keyword::Ifdef;
                let (cond, name) = if is_expression(&branch.condition) {
                    let (name, _) = split_conditional_argument(rest);
                    let value = eval_expression(expression_of(&branch.condition), state, walk, line_no)?;
                    (if is_ifdef { value } else { !value }, name.to_string())
                } else {
                    // `SVPP-EXPANSION.5`(p)(iii): the 1800-2023 macro-usage argument, expanded when live
                    let argument = if lrm_2023 && active && rest.trim_start().starts_with('`') {
                        let (exp_file, exp_line) = walk.expansion_site(line_no);
                        Some(expand_directive_argument(rest, state, exp_file.as_path(), exp_line)?)
                    } else {
                        None
                    };
                    let rest: &str = argument.as_deref().unwrap_or(rest);
                    let (name, _) = split_conditional_argument(rest);
                    if !is_conditional_symbol_as_written(rest, name) {
                        state.push_warning(
                            "W_SVPP_INVALID_CONDITIONAL_SYMBOL",
                            walk.file_path,
                            line_no,
                            if is_ifdef { "`ifdef expects an identifier-like macro symbol" } else { "`ifndef expects an identifier-like macro symbol" },
                            name.to_string(),
                        )?;
                    }
                    let value = if is_ifdef {
                        eval_symbol_condition(name, state, walk.file_path, line_no, "ifdef")?
                    } else {
                        !(state.macros.contains_key(name)
                            || is_compiler_directive_name(name, version_for_profile(state.config.parse_profile.as_deref())))
                    };
                    (value, name.to_string())
                };
                current_active = parent_active && cond;
                branch_taken = cond;
                state.push_event(
                    if is_ifdef { PreprocessorEventKind::Ifdef } else { PreprocessorEventKind::Ifndef },
                    walk.file_path,
                    line_no,
                    current_active,
                    name,
                );
            }
            Keyword::Elsif => {
                let evaluated = parent_active && !branch_taken;
                let (cond, expr) = if is_expression(&branch.condition) {
                    let (expr, _) = split_conditional_expression(rest);
                    let value = eval_expression(expression_of(&branch.condition), state, walk, line_no)?;
                    (value, expr.to_string())
                } else {
                    let argument = if lrm_2023 && evaluated && rest.trim_start().starts_with('`') {
                        let (exp_file, exp_line) = walk.expansion_site(line_no);
                        Some(expand_directive_argument(rest, state, exp_file.as_path(), exp_line)?)
                    } else {
                        None
                    };
                    let rest: &str = argument.as_deref().unwrap_or(rest);
                    let (expr, _) = split_conditional_expression(rest);
                    let value = evaluate_elsif_expression(expr, state, walk.file_path, line_no)?;
                    (value, expr.to_string())
                };
                if branch_taken {
                    current_active = false;
                } else {
                    current_active = parent_active && cond;
                    if cond {
                        branch_taken = true;
                    }
                }
                state.push_event(PreprocessorEventKind::Elsif, walk.file_path, line_no, current_active, expr);
            }
            Keyword::Else => {
                if branch_taken {
                    current_active = false;
                } else {
                    current_active = parent_active;
                    branch_taken = true;
                }
                state.push_event(PreprocessorEventKind::Else, walk.file_path, line_no, current_active, String::new());
            }
        }
        walk_items(state, walk, &branch.items, current_active)?;
    }
    let endif_line = walk.line_base.unwrap_or_else(|| walk.lines.line_of(conditional.endif.start));
    state.push_event(PreprocessorEventKind::Endif, walk.file_path, endif_line, current_active, String::new());
    Ok(())
}

/// The clause a directive's line is held to when the grammar records it as malformed inside a
/// live group (IEEE 1800-2017 / 1800-2023 §22), and the refusal kind the stage uses for it.
pub(super) fn malformed_clause(directive: &str) -> (Rule, RefusalKind) {
    match directive {
        "define" => (Rule::MalformedDefine, RefusalKind::DefineMalformed),
        "undef" => (Rule::MalformedUndef, RefusalKind::Other),
        "undefineall" => (Rule::MalformedUndefineall, RefusalKind::Other),
        "include" => (Rule::MalformedInclude, RefusalKind::IncludeMalformed),
        "timescale" => (Rule::MalformedTimescale, RefusalKind::Other),
        "default_nettype" => (Rule::MalformedDefaultNettype, RefusalKind::Other),
        "unconnected_drive" | "nounconnected_drive" => (Rule::MalformedUnconnectedDrive, RefusalKind::Other),
        "celldefine" | "endcelldefine" => (Rule::MalformedCelldefine, RefusalKind::Other),
        "pragma" => (Rule::MalformedPragma, RefusalKind::Other),
        "line" => (Rule::MalformedLine, RefusalKind::Other),
        "resetall" => (Rule::MalformedResetall, RefusalKind::Other),
        "begin_keywords" | "end_keywords" => (Rule::MalformedKeywordsRegion, RefusalKind::KeywordsRegion),
        _ => (Rule::MalformedOtherDirective, RefusalKind::Other),
    }
}

/// The instruments' view of which reading ran, per thread (a test's own thread): how many
/// conditionals the item loop read once, how many were re-read after a whole-rule parse, how many
/// texts the single reading gave up on; and a switch that forces the whole-rule reading, so the two
/// can be compared in one binary.
#[cfg(test)]
pub(super) mod readings {
    use std::cell::Cell;

    pub const ONCE: usize = 0;
    pub const REREAD: usize = 1;
    pub const ABANDONED: usize = 2;

    thread_local! {
        static FORCE_WHOLE_RULE: Cell<bool> = const { Cell::new(false) };
        static COUNTS: Cell<[u64; 3]> = const { Cell::new([0; 3]) };
    }

    pub fn force_whole_rule(on: bool) {
        FORCE_WHOLE_RULE.with(|flag| flag.set(on));
    }

    pub fn whole_rule_forced() -> bool {
        FORCE_WHOLE_RULE.with(|flag| flag.get())
    }

    pub fn count(which: usize) {
        COUNTS.with(|counts| {
            let mut now = counts.get();
            now[which] += 1;
            counts.set(now);
        });
    }

    /// `[read once, re-read, texts abandoned]` since the last call, which resets them.
    pub fn take() -> [u64; 3] {
        COUNTS.with(|counts| counts.replace([0; 3]))
    }
}
