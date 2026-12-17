//! `ENGINE-UNIVERSAL-SERVICES.139`: a node chosen by a fact written anywhere in the text.
//!
//! In some languages what a piece of text IS depends on a definition that may come later. PCRE2 reads `(?(R)…)` as a
//! test for recursion unless a group of the pattern is named `R`, wherever that group stands; ECMAScript (Annex B)
//! reads `\1` as a back reference where the pattern has a group 1 and as an octal escape where it has none. The text
//! is the same and so is its span: only the node differs.
//!
//! Such a rule returns both nodes, `{if_so: …, if_not: …}`, and asks its question with
//! `@predicate: { …, phase: choose }`. The question is kept as those of `phase: final` are, so a reading that is given up
//! takes its question with it. Until the end of the parse the node is undecided: it carries its question beside the
//! two nodes. The key of an answer is the question itself, with the captured text in it, so a node that the memo
//! replays, or that stands in the tree twice, finds the right one. At the end of the parse every undecided node is
//! replaced by the node its answer names; the tree a caller gets holds none.

use super::{NodeArena, ParseContent, ParseNode, PgenValue};
use std::collections::HashMap;

/// The two fields that the return annotation of a rule with a `phase: choose` question has, and no other.
pub const CHOICE_FIELDS: [&str; 2] = ["if_not", "if_so"];

/// The field of an undecided node that holds its question. A grammar cannot write it.
const QUESTION: &str = "\0question";

/// Each question that an undecided node may carry, and whether it holds.
pub type LateAnswers = HashMap<String, bool>;

/// The undecided node: what the rule returned, with its question.
pub fn undecided<'input>(
    returned: &ParseContent<'input>,
    question: String,
    arena: &'input NodeArena<'input>,
) -> ParseContent<'input> {
    match returned.to_shaped_value(arena) {
        PgenValue::Object(fields) => {
            let question = (QUESTION, PgenValue::Str(arena.alloc_rendered_string(question)));
            let fields: Vec<_> = std::iter::once(question).chain(fields.iter().copied()).collect();
            ParseContent::Shaped(PgenValue::Object(arena.alloc_shaped_pairs(fields)))
        }
        // The annotations are refused where a rule with such a question returns anything else.
        _ => returned.clone(),
    }
}

/// The finished tree, every undecided node replaced by the one its answer names. What holds none is shared with the
/// tree that was given.
pub fn settled<'input>(
    root: ParseNode<'input>,
    answers: &LateAnswers,
    arena: &'input NodeArena<'input>,
) -> ParseNode<'input> {
    if answers.is_empty() {
        return root;
    }
    match settled_content(&root.content, answers, arena) {
        Some(content) => ParseNode { content, ..root },
        None => root,
    }
}

/// `None`: nothing in it was undecided.
fn settled_content<'input>(
    content: &ParseContent<'input>,
    answers: &LateAnswers,
    arena: &'input NodeArena<'input>,
) -> Option<ParseContent<'input>> {
    let node = |node: &&'input ParseNode<'input>| -> Option<&'input ParseNode<'input>> {
        let content = settled_content(&node.content, answers, arena)?;
        Some(arena.alloc(ParseNode { rule_name: node.rule_name, content, span: node.span }))
    };
    match content {
        ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_) => None,
        ParseContent::Shaped(value) => settled_value(value, answers, arena).map(ParseContent::Shaped),
        ParseContent::Alternative(inner) => node(inner).map(ParseContent::Alternative),
        ParseContent::Sequence(list) => settled_list(list, node).map(ParseContent::Sequence),
        ParseContent::Quantified(list, kind) => settled_list(list, node).map(|list| ParseContent::Quantified(list, *kind)),
    }
}

fn settled_value<'input>(
    value: &PgenValue<'input>,
    answers: &LateAnswers,
    arena: &'input NodeArena<'input>,
) -> Option<PgenValue<'input>> {
    match value {
        PgenValue::Array(items) => {
            let items = settled_list(items, |item| settled_value(item, answers, arena))?;
            Some(PgenValue::Array(arena.alloc_shaped_values(items)))
        }
        PgenValue::Object([(QUESTION, PgenValue::Str(question)), choice @ ..]) => {
            let holds = answers.get(*question).copied().unwrap_or(false);
            let field = CHOICE_FIELDS[usize::from(holds)];
            let chosen = choice.iter().find(|(name, _)| *name == field).map_or(PgenValue::Null, |(_, node)| *node);
            Some(settled_value(&chosen, answers, arena).unwrap_or(chosen))
        }
        PgenValue::Object(fields) => {
            let fields = settled_list(fields, |(name, field)| Some((*name, settled_value(field, answers, arena)?)))?;
            Some(PgenValue::Object(arena.alloc_shaped_pairs(fields)))
        }
        _ => None,
    }
}

/// The list with the items that changed, or `None` where none did.
fn settled_list<T: Copy>(items: &[T], settle: impl Fn(&T) -> Option<T>) -> Option<Vec<T>> {
    let mut changed: Option<Vec<T>> = None;
    for (index, item) in items.iter().enumerate() {
        if let Some(new) = settle(item) {
            changed.get_or_insert_with(|| items.to_vec())[index] = new;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast_pipeline::Span;

    fn shaped<'i>(json: serde_json::Value, arena: &'i NodeArena<'i>) -> ParseContent<'i> {
        ParseContent::Shaped(PgenValue::from_serde(&json, arena))
    }

    fn node<'i>(content: ParseContent<'i>) -> ParseNode<'i> {
        ParseNode { rule_name: &"rule", content, span: Span { start: 0, end: 1 } }
    }

    #[test]
    fn an_undecided_node_becomes_the_one_its_answer_names_wherever_it_stands() {
        let arena = NodeArena::new();
        let choice = |question: &str| {
            let both = shaped(serde_json::json!({ "if_so": {"kind": "name"}, "if_not": {"kind": "word"} }), &arena);
            undecided(&both, question.to_string(), &arena)
        };
        let kept = arena.alloc(node(shaped(serde_json::json!({ "kind": "kept" }), &arena)));
        let inside = PgenValue::Array(arena.alloc_shaped_values([choice("q").to_shaped_value(&arena), PgenValue::Int(1)]));
        let root = node(ParseContent::Sequence(vec![
            kept,
            arena.alloc(node(choice("p"))),
            arena.alloc(node(ParseContent::Alternative(arena.alloc(node(ParseContent::Shaped(inside)))))),
            arena.alloc(node(ParseContent::Quantified(vec![arena.alloc(node(choice("unasked")))], &"*"))),
        ]));
        let answers = LateAnswers::from([("p".to_string(), true), ("q".to_string(), false)]);
        let root = settled(root, &answers, &arena);
        assert_eq!(
            root.content.to_shaped_value(&arena).to_serde_value(),
            serde_json::json!([{"kind": "kept"}, {"kind": "name"}, [{"kind": "word"}, 1], [{"kind": "word"}]])
        );
        let ParseContent::Sequence(list) = &root.content else { panic!("the root keeps its form") };
        assert!(std::ptr::eq(list[0], kept), "what holds no choice is shared");
    }

    #[test]
    fn a_choice_inside_a_choice_is_settled_too() {
        let arena = NodeArena::new();
        let inner = undecided(&shaped(serde_json::json!({ "if_so": 1, "if_not": 2 }), &arena), "inner".to_string(), &arena);
        let fields = [("if_not", PgenValue::Null), ("if_so", inner.to_shaped_value(&arena))];
        let outer = ParseContent::Shaped(PgenValue::Object(arena.alloc_shaped_pairs(fields)));
        let root = node(undecided(&outer, "outer".to_string(), &arena));
        let read = |answers: &[(&str, bool)]| {
            let answers = answers.iter().map(|(question, holds)| (question.to_string(), *holds)).collect();
            settled(root.clone(), &answers, &arena).content.to_shaped_value(&arena).to_serde_value()
        };
        assert_eq!(read(&[("outer", true), ("inner", true)]), 1);
        assert_eq!(read(&[("outer", true), ("inner", false)]), 2);
        assert_eq!(read(&[("outer", false), ("inner", true)]), serde_json::Value::Null);
    }
}
