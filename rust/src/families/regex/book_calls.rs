//! The Rust that the regex book shows, compiled and run (`REGEX-PCRE2-FIDELITY` `ROUTED-IN-7` part 3, ledger `REGEX-0168`).
//!
//! Every region between `// BOOK-SNIPPET-BEGIN <name>` and `// BOOK-SNIPPET-END <name>` is shown on one page of
//! `docs/regex_parser_book/src/` or more, as it stands here: the book build writes it there (`scripts/book_snippets.py`), and the book
//! gate refuses a Rust block typed by hand. `pgen` is this crate under the name a consumer links it by.
//!
//! Until 2026-12-16 the book and the contract showed code typed by hand: the fields that embedding API `2.0.0` had moved stood there,
//! and the contract's one example did not compile.

use crate as pgen;

// BOOK-SNIPPET-BEGIN identity-and-parse
use pgen::embedding_api::parser_embedding_api_contract;
use pgen::families::regex::embed::parse_regex_default_result;

/// Once, at startup or in a build check: is the regex parser in this binary, and which release is it?
fn regex_parser_identity() -> Result<(String, String), String> {
    let contract = parser_embedding_api_contract();
    // a family that is not compiled in has no entry in either map
    if contract.generated_backends.get("regex") != Some(&true) {
        return Err("PGEN was built without the generated regex parser".to_string());
    }
    let regex = contract
        .family_contracts
        .get("regex")
        .ok_or("the regex family publishes no contract")?;
    Ok((
        regex.parser_release_version.clone(),
        regex.integration_contract_version.clone(),
    ))
}

/// A refusal carries a stable `code` and, where the parser knows it, the place in the pattern.
fn accepts(pattern: &str) -> bool {
    match parse_regex_default_result(pattern) {
        Ok(()) => true,
        Err(diagnostic) => {
            eprintln!(
                "{} at {:?}: {}",
                diagnostic.code, diagnostic.location, diagnostic.message
            );
            false
        }
    }
}
// BOOK-SNIPPET-END identity-and-parse

// BOOK-SNIPPET-BEGIN tree-of
use pgen::embedding_api::{AstDumpOptions, ParseStatus};
use pgen::families::regex::embed::parse_regex_default_ast_dump;
use serde_json::Value;

/// The tree of a pattern, or what the parser said of it.
fn tree_of(pattern: &str) -> Result<Value, String> {
    let outcome = parse_regex_default_ast_dump(pattern, &AstDumpOptions::default());
    if outcome.status != ParseStatus::Success {
        return Err(outcome
            .diagnostic
            .map_or_else(|| "refused".to_string(), |diagnostic| diagnostic.message));
    }
    let dump = outcome.ast_dump.ok_or("an accepted pattern has a dump")?;
    let node: Value = serde_json::from_str(&dump.dump_json).map_err(|error| error.to_string())?;
    // the node of the entry rule: { content: { Json: <the tree> }, rule_name, span }
    Ok(node["content"]["Json"].clone())
}
// BOOK-SNIPPET-END tree-of

// BOOK-SNIPPET-BEGIN direct
use pgen::ast_pipeline::{ParseContent, ParseNode, ParseResult};
use pgen::generated_parsers::regex::RegexParser;
use pgen::{NoOpLogger, NodeArena};

/// The parser itself, without the embedding API: it runs on the thread that calls it, so the caller sees to the stack. The tree
/// borrows from the pattern and from the arena, so both outlive it.
fn parse_into<'input>(
    pattern: &'input str,
    arena: &'input NodeArena<'input>,
) -> ParseResult<ParseNode<'input>> {
    let mut parser = RegexParser::new(pattern, arena, Box::new(NoOpLogger));
    // `None` is the grammar's default profile, `pcre2`; `Some("relaxed")` is the wider one
    parser.set_grammar_profile(None);
    parser.parse_full_regex()
}

/// The text that a node covers, and the nodes under it. One arm for each variant of the content.
fn outline<'input>(
    pattern: &'input str,
    node: &ParseNode<'input>,
    depth: usize,
    lines: &mut Vec<String>,
) {
    lines.push(format!(
        "{}{} {:?}",
        "  ".repeat(depth),
        node.rule_name,
        &pattern[node.span.range()]
    ));
    match &node.content {
        // the typed shape of an annotated rule; `to_serde_value()` gives the same tree as the dump
        ParseContent::Shaped(shape) => lines.push(format!(
            "{}{}",
            "  ".repeat(depth + 1),
            shape.to_serde_value()
        )),
        ParseContent::Sequence(nodes) | ParseContent::Quantified(nodes, _) => {
            nodes
                .iter()
                .for_each(|child| outline(pattern, child, depth + 1, lines));
        }
        ParseContent::Alternative(child) => outline(pattern, child, depth + 1, lines),
        ParseContent::Terminal(_) | ParseContent::TransformedTerminal(_) => {}
    }
}
// BOOK-SNIPPET-END direct

// BOOK-SNIPPET-BEGIN alternatives
/// The alternatives of a tree, or of the `body` of a group: `[first, [["|", second], ["|", third]]]`.
fn alternatives(pattern: &Value) -> Vec<&Value> {
    let rest = pattern[1].as_array().into_iter().flatten();
    std::iter::once(&pattern[0])
        .chain(rest.map(|pair| &pair[1]))
        .collect()
}

/// The pieces of one alternative, in the order of the text. An empty alternative has none.
fn pieces(alternative: &Value) -> Vec<&Value> {
    alternative[0].as_array().into_iter().flatten().collect()
}
// BOOK-SNIPPET-END alternatives

// BOOK-SNIPPET-BEGIN quantifier
#[derive(Debug, PartialEq)]
struct Quantifier {
    min: u64,
    /// `None`: no upper bound
    max: Option<u64>,
    /// `greedy`, `lazy` or `possessive`
    greediness: String,
}

/// The quantifier of a piece; `None` when it has none, which the tree writes as `[]`.
fn quantifier(piece: &Value) -> Option<Quantifier> {
    let node = piece["quantifier"].as_object()?;
    Some(Quantifier {
        min: node["min"].as_u64()?,
        max: node["max"].as_u64(),
        // no `?` or `+` after the quantifier: the field is `[]`
        greediness: node["greediness"].as_str().unwrap_or("greedy").to_string(),
    })
}
// BOOK-SNIPPET-END quantifier

// BOOK-SNIPPET-BEGIN atom-kind
/// What a piece's `atom` is: its `type` and its `kind`, or `literal` and `dot` for a bare string.
fn atom_kind(atom: &Value) -> (&str, &str) {
    match atom {
        Value::String(text) if text == "." => ("dot", ""),
        Value::String(_) => ("literal", ""),
        node => (
            node["type"].as_str().unwrap_or(""),
            node["kind"].as_str().unwrap_or(""),
        ),
    }
}
// BOOK-SNIPPET-END atom-kind

// BOOK-SNIPPET-BEGIN anchor
/// The kind of an anchor: `start_of_line` for `^`, `word_boundary` for `\b`, and so on. `None` for any other atom.
fn anchor_kind(atom: &Value) -> Option<&str> {
    (atom["type"] == "anchor")
        .then(|| atom["kind"].as_str())
        .flatten()
}
// BOOK-SNIPPET-END anchor

// BOOK-SNIPPET-BEGIN escape
/// The code point that a hexadecimal escape names: `\x41`, `\x{41}`.
fn hex_code_point(atom: &Value) -> Option<u32> {
    if atom["type"] != "escape" || atom["kind"] != "hex" {
        return None;
    }
    u32::from_str_radix(atom["digits"].as_str()?, 16).ok()
}

/// The letter of a shorthand escape: `d` for `\d`.
fn shorthand_letter(atom: &Value) -> Option<&str> {
    if atom["type"] != "escape" || atom["kind"] != "shorthand" {
        return None;
    }
    atom["char"].as_str()
}
// BOOK-SNIPPET-END escape

// BOOK-SNIPPET-BEGIN class-items
/// The members of a bracketed class, in the order of the text.
fn class_items(class: &Value) -> Vec<&Value> {
    class["body"].as_array().into_iter().flatten().collect()
}

/// What one member is: a character, or a node with a `type` (`class_range`, `posix_class`, `class_quoted_literal`, `escape`).
fn class_item_type(item: &Value) -> &str {
    if item.is_string() {
        "character"
    } else {
        item["type"].as_str().unwrap_or("")
    }
}
// BOOK-SNIPPET-END class-items

// BOOK-SNIPPET-BEGIN named-group
/// The name and the body of a named group: `(?<n>…)`, `(?'n'…)`, `(?P<n>…)`.
fn named_group(atom: &Value) -> Option<(&str, &Value)> {
    match atom["kind"].as_str()? {
        "named_group" | "python_named_group" => Some((atom["name"].as_str()?, &atom["body"])),
        _ => None,
    }
}
// BOOK-SNIPPET-END named-group

// BOOK-SNIPPET-BEGIN modifiers
/// The letters that `(?i-m)`, `(?i-m:…)` or `(?^x)` sets and unsets, and whether it starts from none (`^`).
fn modifiers(atom: &Value) -> Option<(bool, Vec<&str>, Vec<&str>)> {
    if !matches!(
        atom["kind"].as_str()?,
        "inline_modifiers" | "scoped_inline_modifiers"
    ) {
        return None;
    }
    let letters = |list: &'static str| {
        atom["spec"]["seq"][list]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    };
    Some((
        atom["spec"]["reset"] == true,
        letters("set"),
        letters("unset"),
    ))
}
// BOOK-SNIPPET-END modifiers

// BOOK-SNIPPET-BEGIN backreference
#[derive(Debug, PartialEq)]
enum Reference<'tree> {
    /// `\1`, and `\g{1}` when it has no sign
    Number(u64),
    /// `\g{-1}`, `\g{+1}`: counted from here
    Relative(i64),
    /// `\k<n>`, `\k{n}`, `\g{n}`
    Name(&'tree str),
    /// `\g<n>`, `\g'n'`: the group runs again
    CallName(&'tree str),
    /// `\g<1>`, `\g<-1>`: the group runs again; the sign as it is written, or none
    CallNumber(&'tree str, u64),
}

fn reference(atom: &Value) -> Option<Reference<'_>> {
    if atom["type"] != "backreference" {
        return None;
    }
    let target = &atom["ref"];
    let (sign, value) = (
        target["sign"].as_str().unwrap_or(""),
        target["value"].as_u64(),
    );
    Some(match atom["kind"].as_str()? {
        "numeric" => Reference::Number(atom["index"].as_u64()?),
        "named" | "named_braced" => Reference::Name(target.as_str()?),
        "subroutine_named" => Reference::CallName(target.as_str()?),
        "subroutine_numeric" => Reference::CallNumber(sign, value?),
        "numeric_backreference" => match sign {
            "" => Reference::Number(value?),
            "-" => Reference::Relative(-i64::try_from(value?).ok()?),
            _ => Reference::Relative(i64::try_from(value?).ok()?),
        },
        _ => return None,
    })
}
// BOOK-SNIPPET-END backreference

// BOOK-SNIPPET-BEGIN code-block
/// The language and the text of a code block: `(?{…})` and `(?lang{…})`.
fn code_block(atom: &Value) -> Option<(Option<&str>, String)> {
    if atom["kind"] != "code_block" {
        return None;
    }
    // one string for each character of the code
    let text = atom["content"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    Some((atom["lang"].as_str(), text))
}
// BOOK-SNIPPET-END code-block

// BOOK-SNIPPET-BEGIN walk
/// Calls `visit` on every node of a tree that has a `type`, outermost first.
fn walk<'tree>(node: &'tree Value, visit: &mut impl FnMut(&'tree str, &'tree Value)) {
    match node {
        Value::Object(fields) => {
            if let Some(kind) = fields.get("type").and_then(Value::as_str) {
                visit(kind, node);
            }
            fields.values().for_each(|field| walk(field, visit));
        }
        Value::Array(items) => items.iter().for_each(|item| walk(item, visit)),
        // text, numbers, true and false, and `null`, an upper bound that is not there
        _ => {}
    }
}
// BOOK-SNIPPET-END walk

// BOOK-SNIPPET-BEGIN lower
/// A consumer's own tree: what it keeps of a pattern. Here the literal text, the groups and the choices between them.
#[derive(Debug, PartialEq)]
enum Node {
    Text(String),
    Group(Vec<Node>),
    Choice(Vec<Node>),
    Other(String),
}

fn lower(pattern: &Value) -> Node {
    let mut choices: Vec<Node> = alternatives(pattern)
        .into_iter()
        .map(|one| Node::Group(pieces(one).into_iter().map(lower_piece).collect()))
        .collect();
    if choices.len() == 1 {
        choices.remove(0)
    } else {
        Node::Choice(choices)
    }
}

fn lower_piece(piece: &Value) -> Node {
    let atom = &piece["atom"];
    match atom_kind(atom) {
        ("literal", _) => Node::Text(atom.as_str().unwrap_or("").to_string()),
        ("atom", "capturing_group" | "noncapturing_group") => lower(&atom["body"]),
        // a construct this consumer does not keep: name it, never drop it without a word
        (kind, detail) => Node::Other(format!("{kind} {detail}").trim().to_string()),
    }
}
// BOOK-SNIPPET-END lower

// BOOK-SNIPPET-BEGIN snapshot
/// A consumer's own lock on the shapes it reads: one file holds the trees of its patterns, and a change of PGEN that moves one of
/// them shows here first.
fn assert_tree(pattern: &str, expected: Value) {
    assert_eq!(
        tree_of(pattern),
        Ok(expected),
        "the tree of {pattern} has changed"
    );
}
// BOOK-SNIPPET-END snapshot

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn atoms(pattern: &str) -> Vec<Value> {
        let tree = tree_of(pattern).expect(pattern);
        alternatives(&tree["pattern"])
            .into_iter()
            .flat_map(pieces)
            .map(|piece| piece["atom"].clone())
            .collect()
    }

    #[test]
    fn a_pattern_has_a_tree_and_a_refused_one_a_reason() {
        assert_tree(
            "a",
            json!({"type": "regex", "pattern": [[[{"type": "piece", "atom": "a", "quantifier": []}]], []]}),
        );
        assert!(!tree_of("(a").expect_err("refused").is_empty());
    }

    #[test]
    fn the_parser_alone_gives_the_same_tree() {
        let arena = NodeArena::new();
        let node = parse_into("a+", &arena).expect("accepted");
        let mut lines = Vec::new();
        outline("a+", &node, 0, &mut lines);
        assert_eq!(
            lines,
            [
                "regex \"a+\"".to_string(),
                format!("  {}", tree_of("a+").expect("accepted"))
            ]
        );
        assert!(parse_into("(a", &arena).is_err());
    }

    #[test]
    fn alternatives_and_pieces_come_in_order() {
        let tree = tree_of("ab|c||d").expect("accepted");
        let texts: Vec<Vec<&str>> = alternatives(&tree["pattern"])
            .into_iter()
            .map(|one| {
                pieces(one)
                    .into_iter()
                    .filter_map(|piece| piece["atom"].as_str())
                    .collect()
            })
            .collect();
        assert_eq!(texts, [vec!["a", "b"], vec!["c"], vec![], vec!["d"]]);
    }

    #[test]
    fn a_quantifier_is_read_whole() {
        let read = |pattern: &str| {
            quantifier(pieces(alternatives(&tree_of(pattern).expect(pattern)["pattern"])[0])[0])
        };
        let is = |min, max, greediness: &str| {
            Some(Quantifier {
                min,
                max,
                greediness: greediness.to_string(),
            })
        };
        assert_eq!(read("a"), None);
        assert_eq!(read("a*"), is(0, None, "greedy"));
        assert_eq!(read("a+?"), is(1, None, "lazy"));
        assert_eq!(read("a?"), is(0, Some(1), "greedy"));
        assert_eq!(read("a{2,3}+"), is(2, Some(3), "possessive"));
        assert_eq!(read("a{2}"), is(2, Some(2), "greedy"));
        assert_eq!(read("a{2,}"), is(2, None, "greedy"));
    }

    #[test]
    fn an_atom_says_what_it_is() {
        let found = atoms(r"a.^\x{41}\d[b](c)(?<n>d)(?=e)\1");
        let kinds: Vec<(&str, &str)> = found.iter().map(atom_kind).collect();
        assert_eq!(
            kinds,
            [
                ("literal", ""),
                ("dot", ""),
                ("anchor", "start_of_line"),
                ("escape", "hex"),
                ("escape", "shorthand"),
                ("atom", "char_class"),
                ("atom", "capturing_group"),
                ("atom", "named_group"),
                ("atom", "lookahead"),
                ("backreference", "numeric"),
            ]
        );
        assert_eq!(anchor_kind(&found[2]), Some("start_of_line"));
        assert_eq!(anchor_kind(&found[0]), None);
        assert_eq!(
            (hex_code_point(&found[3]), hex_code_point(&found[4])),
            (Some(0x41), None)
        );
        assert_eq!(
            (shorthand_letter(&found[4]), shorthand_letter(&found[3])),
            (Some("d"), None)
        );
    }

    #[test]
    fn a_class_gives_its_members() {
        let class = &atoms(r"[a-z\d_[:alpha:]\Qb\E]")[0];
        let types: Vec<&str> = class_items(class)
            .into_iter()
            .map(class_item_type)
            .collect();
        assert_eq!(
            types,
            [
                "class_range",
                "escape",
                "character",
                "posix_class",
                "class_quoted_literal"
            ]
        );
    }

    #[test]
    fn groups_modifiers_and_code_blocks() {
        for pattern in ["(?<n>a)", "(?'n'a)", "(?P<n>a)"] {
            let atom = &atoms(pattern)[0];
            let (name, body) = named_group(atom).expect(pattern);
            assert_eq!(
                (name, pieces(alternatives(body)[0]).len()),
                ("n", 1),
                "{pattern}"
            );
        }
        assert_eq!(
            modifiers(&atoms("(?i-m:a)")[0]),
            Some((false, vec!["i"], vec!["m"]))
        );
        assert_eq!(
            modifiers(&atoms("(?^x)")[0]),
            Some((true, vec!["x"], vec![]))
        );
        assert_eq!(modifiers(&atoms("(a)")[0]), None);
        assert_eq!(
            code_block(&atoms("(?{code})")[0]),
            Some((None, "code".to_string()))
        );
    }

    #[test]
    fn a_reference_says_where_it_points() {
        let found = atoms(r"(?<n>a)\1\k<n>\k{n}\g{n}\g{1}\g{-1}\g<n>\g<1>\g<-1>");
        let read: Vec<Reference> = found
            .iter()
            .skip(1)
            .map(|atom| reference(atom).expect("a reference"))
            .collect();
        use Reference::*;
        assert_eq!(
            read,
            [
                Number(1),
                Name("n"),
                Name("n"),
                Name("n"),
                Number(1),
                Relative(-1),
                CallName("n"),
                CallNumber("", 1),
                CallNumber("-", 1)
            ]
        );
    }

    #[test]
    fn a_walk_meets_every_typed_node_and_a_consumer_lowers_what_it_keeps() {
        let tree = tree_of("(a|b+)c").expect("accepted");
        let mut seen = Vec::new();
        walk(&tree, &mut |kind, _| seen.push(kind));
        seen.sort_unstable();
        assert_eq!(
            seen,
            [
                "atom",
                "piece",
                "piece",
                "piece",
                "piece",
                "quantifier",
                "regex"
            ]
        );
        let text = |text: &str| Node::Text(text.to_string());
        let kept = Node::Choice(vec![
            Node::Group(vec![text("a")]),
            Node::Group(vec![text("b")]),
        ]);
        assert_eq!(lower(&tree["pattern"]), Node::Group(vec![kept, text("c")]));
        assert_eq!(
            lower(&tree_of(r"\bx").expect("accepted")["pattern"]),
            Node::Group(vec![
                Node::Other("anchor word_boundary".to_string()),
                text("x")
            ])
        );
    }

    #[test]
    fn the_published_example_runs() {
        let (release, contract) = regex_parser_identity().expect("the regex parser is compiled in");
        assert_eq!(
            (release.as_str(), contract.as_str()),
            (
                super::super::PARSER_RELEASE_VERSION,
                super::super::INTEGRATION_CONTRACT_VERSION
            )
        );
        assert!(accepts(r"https?://[^\s]+"));
        assert!(!accepts("(a"));
    }

    fn document(path: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(path);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    /// The contract is read as a file, not as a built book, so its copy of the example is text: the text of the region.
    #[test]
    fn the_contract_shows_the_example_that_runs() {
        let source = include_str!("book_calls.rs");
        let (_, rest) = source
            .split_once("// BOOK-SNIPPET-BEGIN identity-and-parse\n")
            .expect("the region begins");
        let (region, _) = rest
            .split_once("// BOOK-SNIPPET-END identity-and-parse\n")
            .expect("the region ends");
        let path = "docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md";
        assert!(
            document(path).contains(&format!("```rust\n{region}```\n")),
            "{path} does not show the example this file runs"
        );
    }

    /// No document a consumer reads names a field that embedding API `2.0.0` removed. The API's own contract holds the
    /// table from the old names to the new ones and is not asked.
    #[test]
    fn no_published_document_names_a_removed_field() {
        let removed = [
            "supports_regex_generated_backend",
            "regex_parser_release_version",
            "regex_integration_contract_version",
            "regex_ast_dump_schema_version",
        ];
        for path in [
            "PGEN_USER_GUIDE.md",
            "docs/contracts/PGEN_PARSER_ISSUE_REPORTING_PROTOCOL.md",
            "docs/contracts/PGEN_REGEX_PARSER_INTEGRATION_CONTRACT.md",
            "docs/contracts/PGEN_VHDL_PARSER_INTEGRATION_CONTRACT.md",
            "docs/regex_parser_book/src/build-recipe.md",
            "docs/regex_parser_book/src/changelog-index.md",
            "docs/regex_parser_book/src/glossary.md",
            "docs/regex_parser_book/src/public-api.md",
            "docs/regex_parser_book/src/schema-versioning.md",
        ] {
            let text = document(path);
            for name in removed {
                assert!(
                    !text.contains(name),
                    "{path} names `{name}`, which embedding API 2.0.0 removed"
                );
            }
        }
    }
}
