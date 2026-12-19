//! The comments of a language, as its grammar declares them (`ENGINE-UNIVERSAL-SERVICES.161`).
//!
//! What a comment looks like is the LANGUAGE's to say. RFC 8259 has none, IEEE 1076 opens one with `--`, IEEE 1800
//! with `//` and `/*`, EBNF files with `#`. The engine holds no comment mark of its own: it skips between two tokens
//! what the grammar declares, and a grammar that declares nothing gets a parser that skips white space alone.
//!
//! Surface syntax, on any rule of the grammar (by convention the entry rule):
//!
//! ```text
//! @comments: [ { open: "//" }, { open: "/*", close: "*/" } ]
//! ```
//!
//! Each form has the text that opens a comment and the text that closes it. A form without `close` runs to the end of
//! its line; the line feed or carriage return that ends the line is not part of it. A comment whose closing text never
//! comes is no comment: the parser stops in front of it, so a file that ends inside one is refused.
//!
//! The directive is **compile-time only**: it never enters the per-rule directive lists. The functions of this module
//! are the single definition of "a comment stands here": the emitted parser calls them with its own table of forms,
//! and the parse-harness interpreter with the table compiled from the same declaration.

use super::semantic_runtime::{object_properties, scalar_text};
use super::{Annotations, UnifiedSemanticAST, UnifiedSemanticValue};

/// The normalized directive name recognized by [`compile_comment_forms`].
pub const COMMENTS_DIRECTIVE_NAME: &str = "comments";

/// One form of comment: the text that opens it, and the text that closes it (`None`: the end of the line). Generic
/// over the text, so that an emitted parser holds a constant table and the interpreter an owned one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentForm<S> {
    pub open: S,
    pub close: Option<S>,
}

impl<S: AsRef<str>> CommentForm<S> {
    /// The length in bytes of the comment of this form that `rest` begins with. `rest` begins with the opening text
    /// (see [`comment_form_at`]). `None` when the closing text never comes.
    #[inline]
    pub fn length_at(&self, rest: &[u8]) -> Option<usize> {
        let opening = self.open.as_ref().len();
        let body = rest.get(opening..)?;
        match &self.close {
            None => Some(
                opening
                    + body
                        .iter()
                        .position(|byte| matches!(byte, b'\n' | b'\r'))
                        .unwrap_or(body.len()),
            ),
            Some(close) => {
                let close = close.as_ref().as_bytes();
                body.windows(close.len())
                    .position(|window| window == close)
                    .map(|start| opening + start + close.len())
            }
        }
    }
}

/// The declared form whose opening text stands at the start of `rest`. The table is ordered, longest opening first
/// ([`parse_comment_forms_payload`]), so the longer of two openings that share a beginning is the one read.
#[inline]
pub fn comment_form_at<'f, S: AsRef<str>>(forms: &'f [CommentForm<S>], rest: &[u8]) -> Option<&'f CommentForm<S>> {
    forms
        .iter()
        .find(|form| rest.starts_with(form.open.as_ref().as_bytes()))
}

/// Where the opening of `form` stands, does a token that matches `length` bytes there take them, or does the comment?
///
/// The token, if it reads the whole opening; a shorter one is only the beginning of the comment. A language reads its
/// longest lexical element: no minus sign stands in `a -- note`, and in `a /* note */ / b` the division is the second
/// `/` (`ENGINE-UNIVERSAL-SERVICES.165`; before it the shorter token won, and that text was refused). `None`: the token
/// does not match there.
#[inline]
pub fn token_takes_the_opening<S: AsRef<str>>(form: &CommentForm<S>, length: Option<usize>) -> bool {
    length.is_some_and(|length| length >= form.open.as_ref().len())
}

/// The same question for a literal terminal, which matches its own text or nothing.
#[inline]
pub fn literal_takes_the_opening<S: AsRef<str>>(form: &CommentForm<S>, expected: &str) -> bool {
    expected.starts_with(form.open.as_ref())
}

/// Would `right`, appended to `left`, open a comment across the joint? The sample generator puts a blank there.
pub fn joint_opens_a_comment<S: AsRef<str>>(forms: &[CommentForm<S>], left: &str, right: &str) -> bool {
    forms.iter().any(|form| {
        let open = form.open.as_ref();
        open.char_indices()
            .skip(1)
            .any(|(at, _)| left.ends_with(&open[..at]) && right.starts_with(&open[at..]))
    })
}

/// Scan a grammar's semantic annotations for the grammar-level `@comments:` directive. `Ok(None)` when the grammar
/// declares none. Identical duplicates are allowed, conflicting ones are a hard error, as for the layout directives.
pub fn compile_comment_forms(annotations: &Annotations) -> Result<Option<Vec<CommentForm<String>>>, String> {
    let mut declared: Option<Vec<CommentForm<String>>> = None;
    let rule_level = annotations
        .semantic_annotations
        .iter()
        .flat_map(|(_, list)| list.iter());
    let branch_level = annotations
        .branch_semantic_annotations
        .iter()
        .flat_map(|(_, branches)| branches.iter().flat_map(|list| list.iter()));
    for annotation in rule_level.chain(branch_level) {
        let Some(name) = annotation.name() else {
            continue;
        };
        if name.trim().to_ascii_lowercase() != COMMENTS_DIRECTIVE_NAME {
            continue;
        }
        let parsed = parse_comment_forms_payload(annotation.ast())?;
        match &declared {
            Some(prior) if *prior != parsed => {
                return Err(format!(
                    "@{COMMENTS_DIRECTIVE_NAME}: declared more than once with conflicting payloads (first: {prior:?}; second: {parsed:?}). Declare the language's comments exactly once."
                ));
            }
            _ => declared = Some(parsed),
        }
    }
    Ok(declared)
}

/// The comment forms `annotations` declares, empty when it declares none or declares them wrongly: for the readers
/// that run where the same payload has already aborted the generation with its error.
pub(crate) fn comment_forms_of(annotations: Option<&Annotations>) -> Vec<CommentForm<String>> {
    annotations
        .and_then(|annotations| compile_comment_forms(annotations).ok().flatten())
        .unwrap_or_default()
}

/// Parses one `@comments:` payload. `pub(crate)` so the annotation validator lints the payload through the SAME
/// parser that codegen compiles it with.
pub(crate) fn parse_comment_forms_payload(ast: &UnifiedSemanticAST) -> Result<Vec<CommentForm<String>>, String> {
    const USAGE: &str = "Directive '@comments' expects the list of the language's comments, each { open: \"…\" } for one that runs to the end of its line or { open: \"…\", close: \"…\" }.";
    let payload = ast
        .structured_value()
        .ok_or_else(|| format!("{USAGE} (payload is not a structured value)"))?;
    let UnifiedSemanticValue::Array(items) = payload else {
        return Err(format!("{USAGE} (got a payload that is not a list: {payload:?})"));
    };
    let mut forms: Vec<CommentForm<String>> = Vec::with_capacity(items.len());
    for item in items {
        let properties = object_properties(item).ok_or_else(|| format!("{USAGE} (got the element {item:?})"))?;
        let mut open: Option<String> = None;
        let mut close: Option<String> = None;
        for property in properties {
            let slot = match property.key.as_str() {
                "open" => &mut open,
                "close" => &mut close,
                other => return Err(format!("@comments: unknown key '{other}'; a comment has 'open' and, unless it ends with its line, 'close'.")),
            };
            let text = scalar_text(&property.value)
                .ok_or_else(|| format!("@comments: '{}' is not a text; got {:?}.", property.key, property.value))?;
            if text.is_empty() || text.contains(char::is_whitespace) {
                return Err(format!("@comments: '{}' must be a text without white space; got {text:?}.", property.key));
            }
            if slot.replace(text.to_string()).is_some() {
                return Err(format!("@comments: '{}' is given twice in one element.", property.key));
            }
        }
        let open = open.ok_or_else(|| format!("@comments: an element without 'open'. {USAGE}"))?;
        if forms.iter().any(|form| form.open == open) {
            return Err(format!("@comments: the opening {open:?} is declared twice."));
        }
        forms.push(CommentForm { open, close });
    }
    forms.sort_by(|left, right| right.open.len().cmp(&left.open.len()).then_with(|| left.open.cmp(&right.open)));
    Ok(forms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast_pipeline::{SemanticAnnotation, UnifiedSemanticProperty};

    fn text(value: &str) -> UnifiedSemanticValue {
        UnifiedSemanticValue::String(value.to_string())
    }

    fn form(keys: &[(&str, &str)]) -> UnifiedSemanticValue {
        UnifiedSemanticValue::Object(
            keys.iter()
                .map(|(key, value)| UnifiedSemanticProperty { key: key.to_string(), value: text(value) })
                .collect(),
        )
    }

    fn declaring(payloads: Vec<UnifiedSemanticValue>) -> Annotations {
        let mut annotations = Annotations::default();
        annotations.semantic_annotations.insert(
            "entry_rule".to_string(),
            payloads
                .into_iter()
                .map(|value| SemanticAnnotation::Named {
                    name: COMMENTS_DIRECTIVE_NAME.to_string(),
                    ast: UnifiedSemanticAST::Structured { canonical: String::new(), value },
                })
                .collect(),
        );
        annotations
    }

    fn forms(list: &[&[(&str, &str)]]) -> Vec<CommentForm<String>> {
        let payload = UnifiedSemanticValue::Array(list.iter().map(|keys| form(keys)).collect());
        compile_comment_forms(&declaring(vec![payload])).expect("compile").expect("declared")
    }

    /// The length of the comment at the start of `input`, as both skippers read it.
    fn skipped(forms: &[CommentForm<String>], input: &str) -> Option<usize> {
        comment_form_at(forms, input.as_bytes())?.length_at(input.as_bytes())
    }

    #[test]
    fn a_grammar_that_declares_nothing_has_no_comment() {
        assert_eq!(compile_comment_forms(&Annotations::default()), Ok(None));
        assert!(comment_forms_of(None).is_empty());
        let none = comment_forms_of(Some(&Annotations::default()));
        for input in ["# a", "// a", "/* a */", "-- a", "; a", "% a", "(* a *)", "<!-- a -->"] {
            assert_eq!(skipped(&none, input), None, "{input}");
        }
    }

    #[test]
    fn only_the_declared_comments_are_read() {
        let verilog = forms(&[&[("open", "//")], &[("open", "/*"), ("close", "*/")]]);
        assert_eq!(skipped(&verilog, "// a\nb"), Some(4), "the line feed is not part of it");
        assert_eq!(skipped(&verilog, "// a\r\nb"), Some(4));
        assert_eq!(skipped(&verilog, "// a"), Some(4), "the end of the input ends the line");
        assert_eq!(skipped(&verilog, "/* a\n */b"), Some(8));
        assert_eq!(skipped(&verilog, "/**/b"), Some(4));
        assert_eq!(skipped(&verilog, "# a"), None);
        assert_eq!(skipped(&verilog, "/ a"), None);

        // A language of another family, whose marks the engine never had.
        let ml = forms(&[&[("open", "(*"), ("close", "*)")], &[("open", "--")]]);
        assert_eq!(skipped(&ml, "(* a *) b"), Some(7));
        assert_eq!(skipped(&ml, "--a\nb"), Some(3));
        assert_eq!(skipped(&ml, "// a"), None);
    }

    #[test]
    fn a_comment_that_never_closes_is_none() {
        let verilog = forms(&[&[("open", "/*"), ("close", "*/")]]);
        for input in ["/*", "/* a", "/*/", "/* a *"] {
            assert_eq!(skipped(&verilog, input), None, "{input}");
        }
    }

    #[test]
    fn the_longer_of_two_openings_is_the_one_read() {
        let lua = forms(&[&[("open", "--")], &[("open", "--[["), ("close", "]]")]]);
        assert_eq!(lua[0].open, "--[[");
        assert_eq!(skipped(&lua, "--[[ a\nb ]]c"), Some(11));
        assert_eq!(skipped(&lua, "-- a\nb"), Some(4));
    }

    #[test]
    fn a_token_takes_the_opening_if_it_reads_all_of_it() {
        let line = CommentForm { open: "//", close: None };
        for (terminal, takes) in [("/", false), ("//", true), ("///", true), ("/*", false), ("/=", false), ("", false)] {
            assert_eq!(literal_takes_the_opening(&line, terminal), takes, "{terminal:?}");
        }
        for (length, takes) in [(None, false), (Some(0), false), (Some(1), false), (Some(2), true), (Some(9), true)] {
            assert_eq!(token_takes_the_opening(&line, length), takes, "{length:?}");
        }
    }

    #[test]
    fn a_joint_that_would_open_a_comment_is_seen() {
        let verilog = forms(&[&[("open", "//")], &[("open", "/*"), ("close", "*/")]]);
        assert!(joint_opens_a_comment(&verilog, "a/", "/x"));
        assert!(joint_opens_a_comment(&verilog, "a/", "*b"));
        assert!(!joint_opens_a_comment(&verilog, "a/", "b"));
        assert!(!joint_opens_a_comment(&verilog, "a", "//b"), "the comment is the right part's own");
        assert!(!joint_opens_a_comment(&verilog, "-", "-a"));
        let sgml = forms(&[&[("open", "<!--"), ("close", "-->")]]);
        assert!(joint_opens_a_comment(&sgml, "<", "!--a"));
        assert!(joint_opens_a_comment(&sgml, "<!-", "-a"));
        assert!(!joint_opens_a_comment(&sgml, "<", "!a"));
    }

    #[test]
    fn identical_duplicates_are_allowed_and_conflicts_refused() {
        let line = || UnifiedSemanticValue::Array(vec![form(&[("open", "//")])]);
        let other = || UnifiedSemanticValue::Array(vec![form(&[("open", "#")])]);
        assert_eq!(compile_comment_forms(&declaring(vec![line(), line()])).expect("same").expect("declared").len(), 1);
        let err = compile_comment_forms(&declaring(vec![line(), other()])).expect_err("conflict");
        assert!(err.contains("declared more than once with conflicting payloads"), "{err}");
    }

    #[test]
    fn a_declaration_it_cannot_honour_is_refused() {
        let list = |item: UnifiedSemanticValue| UnifiedSemanticValue::Array(vec![item]);
        let cases: Vec<(UnifiedSemanticValue, &str)> = vec![
            (text("//"), "is not a list"),
            (list(text("//")), "got the element"),
            (list(form(&[("close", "*/")])), "without 'open'"),
            (list(form(&[("open", "")])), "must be a text without white space"),
            (list(form(&[("open", "/ *")])), "must be a text without white space"),
            (list(form(&[("open", "//"), ("end", "x")])), "unknown key 'end'"),
            (list(form(&[("open", "//"), ("open", "#")])), "'open' is given twice"),
            (
                UnifiedSemanticValue::Array(vec![form(&[("open", "//")]), form(&[("open", "//"), ("close", "x")])]),
                "is declared twice",
            ),
        ];
        for (payload, wanted) in cases {
            let annotations = declaring(vec![payload.clone()]);
            let err = compile_comment_forms(&annotations).expect_err("must be refused");
            assert!(err.contains(wanted), "payload {payload:?}: {err}");
            // The whole compile refuses too: codegen never runs on a declaration it cannot honour.
            assert!(crate::ast_pipeline::compile_semantic_runtime_annotations(&annotations).is_err());
        }
        assert_eq!(
            compile_comment_forms(&declaring(vec![UnifiedSemanticValue::Array(Vec::new())])),
            Ok(Some(Vec::new())),
            "an empty list says that the language has no comments"
        );
    }
}
