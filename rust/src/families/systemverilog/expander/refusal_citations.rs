//! What a `@refusal` clause of the preprocessor grammar says about a standard, checked against the standard's text in
//! this repository (`SV-CORPUS-GRAD.13c.2v.25`).
//!
//! A clause is a citation a downstream tool prints to its user, and until `1.0.13` nothing checked one: under
//! `verilog_2005` 23 clauses named only IEEE 1800, `undef_malformed` named the wrong syntax box in both 1800 editions,
//! `string_unterminated` quoted a sentence that neither edition holds, and a clause named the wrong box in 1364-2005.
//! Each of those was written by reading one standard and inferring the rest.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use regex::Regex;

/// The three standards the grammar's profiles read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Standard {
    V2005,
    Sv2017,
    Sv2023,
}

const EVERY_STANDARD: [Standard; 3] = [Standard::V2005, Standard::Sv2017, Standard::Sv2023];

impl Standard {
    fn text_dir(self) -> PathBuf {
        let tail = match self {
            Standard::V2005 => "docs/verilog/2005/txt",
            Standard::Sv2017 => "docs/systemverilog/2017/txt",
            Standard::Sv2023 => "docs/systemverilog/2023/txt",
        };
        repo_root().join(tail)
    }
}

/// A syntax box: its number, the clause it belongs to, and a phrase of its caption. The text extraction of 1364-2005 sets
/// some captions after the next heading, so the clause cannot be derived from the caption's position; the phrase is what
/// holds this table to the standard (`syntax_table_matches_the_captions`).
const SYNTAX_BOXES: [(Standard, &str, &str, &str); 31] = [
    (Standard::V2005, "19-1", "19.2", "default_nettype"),
    (Standard::V2005, "19-2", "19.3.1", "text macro definition"),
    (Standard::V2005, "19-3", "19.3.1", "text macro usage"),
    (Standard::V2005, "19-4", "19.3.2", "undef"),
    (Standard::V2005, "19-5", "19.4", "conditional compilation"),
    (Standard::V2005, "19-6", "19.5", "include"),
    (Standard::V2005, "19-7", "19.7", "line"),
    (Standard::V2005, "19-8", "19.8", "timescale"),
    (Standard::V2005, "19-9", "19.10", "pragma"),
    (Standard::V2005, "19-10", "19.11", "begin keywords"),
    (Standard::Sv2017, "22-1", "22.4", "include"),
    (Standard::Sv2017, "22-2", "22.5.1", "text macro definition"),
    (Standard::Sv2017, "22-3", "22.5.1", "text macro usage"),
    (Standard::Sv2017, "22-4", "22.5.2", "undef"),
    (Standard::Sv2017, "22-5", "22.6", "conditional compilation"),
    (Standard::Sv2017, "22-6", "22.7", "timescale"),
    (Standard::Sv2017, "22-7", "22.8", "default_nettype"),
    (Standard::Sv2017, "22-8", "22.11", "pragma"),
    (Standard::Sv2017, "22-9", "22.12", "line"),
    (Standard::Sv2017, "22-10", "22.14", "begin_keywords"),
    (Standard::Sv2023, "22-1", "22.4", "include"),
    (Standard::Sv2023, "22-2", "22.5.1", "text macro definition"),
    (Standard::Sv2023, "22-3", "22.5.1", "text macro usage"),
    (Standard::Sv2023, "22-4", "22.5.2", "undef"),
    (Standard::Sv2023, "22-5", "22.6", "conditional compilation"),
    (Standard::Sv2023, "22-6", "22.7", "timescale"),
    (Standard::Sv2023, "22-7", "22.8", "default_nettype"),
    (Standard::Sv2023, "22-8", "22.11", "pragma"),
    (Standard::Sv2023, "22-9", "22.12", "line"),
    (Standard::Sv2023, "22-10", "22.14", "begin_keywords"),
    (Standard::Sv2023, "5-3", "5.9", "string literals"),
];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

struct RefusalRule {
    code: String,
    clause: String,
    /// The profile gate on the rule, when it has one.
    profiles: Option<Vec<String>>,
}

impl RefusalRule {
    fn live_under(&self, profile: &str) -> bool {
        self.profiles.as_ref().map_or(true, |gate| gate.iter().any(|p| p == profile))
    }
}

/// The grammar's `@refusal` lines, each with the `@profiles` line directly above it.
fn refusal_rules() -> Vec<RefusalRule> {
    let path = repo_root().join("grammars/systemverilog_preprocessor.ebnf");
    let grammar = std::fs::read_to_string(&path).expect("the preprocessor grammar");
    let line_shape = Regex::new(r#"^@refusal: \{ code: "([a-z0-9_]+)", clause: "(.*)" \}$"#).expect("regex");
    let gate_shape = Regex::new(r#""([a-z0-9_]+)""#).expect("regex");
    let mut rules = Vec::new();
    let mut gate: Option<Vec<String>> = None;
    for line in grammar.lines() {
        if line.starts_with("@profiles:") {
            gate = Some(gate_shape.captures_iter(line).map(|c| c[1].to_string()).collect());
            continue;
        }
        if let Some(found) = line_shape.captures(line) {
            let clause = found[2].replace("\\\"", "\"").replace("\\\\", "\\");
            rules.push(RefusalRule { code: found[1].to_string(), clause, profiles: gate.take() });
        } else {
            gate = None;
        }
    }
    assert!(rules.len() >= 29, "the grammar's @refusal lines were not read: {}", rules.len());
    rules
}

/// One standard's text, read once: its heading numbers, its syntax captions and its prose with white space collapsed.
struct StandardText {
    headings: BTreeSet<String>,
    captions: BTreeMap<String, String>,
    prose: String,
}

fn read_standard(standard: Standard) -> StandardText {
    let heading = Regex::new(r"^(\d+(?:\.\d+)*)\.? +\S").expect("regex");
    let caption = Regex::new(r"^Syntax (\d+-\d+)—(.*)$").expect("regex");
    let mut files: Vec<PathBuf> = std::fs::read_dir(standard.text_dir())
        .expect("the standard's text directory")
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
        .collect();
    files.sort();
    let mut text = StandardText { headings: BTreeSet::new(), captions: BTreeMap::new(), prose: String::new() };
    for file in files {
        // A few pages of the standards' text hold bytes that are not UTF-8.
        let bytes = std::fs::read(&file).expect("a standard's text file");
        for line in String::from_utf8_lossy(&bytes).lines() {
            if let Some(found) = heading.captures(line) {
                text.headings.insert(found[1].to_string());
            }
            // A caption's line in the table of contents runs out in dots and a page number.
            if let Some(found) = caption.captures(line).filter(|_| !line.contains("....")) {
                text.captions.insert(found[1].to_string(), found[2].to_string());
            }
            text.prose.push_str(line.trim());
            text.prose.push(' ');
        }
    }
    text.prose = collapse(&text.prose);
    text
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A citation found in a clause: the standards it names, and the clause and syntax box it names in them.
#[derive(Debug)]
struct Citation {
    standards: Vec<Standard>,
    section: String,
    syntax: Option<String>,
}

/// The chapter a section number or box belongs to tells 1364-2005 from IEEE 1800 in a bare `§` or `Syntax`: 3 and 19 are
/// 1364-2005's lexical conventions and compiler directives, 5 and 22 are 1800's.
fn is_v2005_chapter(number: &str) -> bool {
    let chapter = number.split(['.', '-']).next().unwrap_or("");
    chapter == "3" || chapter == "19"
}

fn standards_of_tag(tag: &str) -> Vec<Standard> {
    match tag {
        "1800-2017 / 1800-2023" | "1800" => vec![Standard::Sv2017, Standard::Sv2023],
        "1800-2017" => vec![Standard::Sv2017],
        "1800-2023" => vec![Standard::Sv2023],
        "1364-2005" => vec![Standard::V2005],
        other => panic!("no standard is spelled {other:?}"),
    }
}

/// The citations of one stretch of a clause. A bare `§` belongs to the last IEEE 1800 tag read before it, or to 1364-2005
/// by its chapter. `last_sv` carries that tag across stretches.
fn citations_in(fragment: &str, last_sv: &mut Vec<Standard>) -> Vec<Citation> {
    let token = Regex::new(
        r"(?:IEEE (1800-2017 / 1800-2023|1800-2017|1800-2023|1364-2005|1800)(?: and \S+ have no such sentence)?)|§(\d+(?:\.\d+)*)|clause (\d+)|Syntax (\d+-\d+)",
    )
    .expect("regex");
    let mut pending: Vec<Standard> = Vec::new();
    let mut found: Vec<Citation> = Vec::new();
    for hit in token.captures_iter(fragment) {
        if let Some(tag) = hit.get(1) {
            if hit[0].contains("have no such sentence") {
                continue;
            }
            pending = standards_of_tag(tag.as_str());
            if pending != vec![Standard::V2005] {
                *last_sv = pending.clone();
            }
            continue;
        }
        if let Some(number) = hit.get(2).or_else(|| hit.get(3)) {
            let number = number.as_str().to_string();
            let standards = if !pending.is_empty() {
                std::mem::take(&mut pending)
            } else if is_v2005_chapter(&number) {
                vec![Standard::V2005]
            } else {
                last_sv.clone()
            };
            found.push(Citation { standards, section: number, syntax: None });
            continue;
        }
        let number = hit[4].to_string();
        if let Some(last) = found.last_mut().filter(|last| last.syntax.is_none() && is_v2005_chapter(&last.section) == is_v2005_chapter(&number)) {
            last.syntax = Some(number);
        } else {
            let standards = if is_v2005_chapter(&number) { vec![Standard::V2005] } else { last_sv.clone() };
            found.push(Citation { standards, section: String::new(), syntax: Some(number) });
        }
    }
    found
}

/// Sentences a clause quotes: a pair of double quotes around four words or more. A filename and a production are not
/// sentences of the standard.
fn quotations(clause: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut parts = clause.match_indices('"');
    while let (Some((open, _)), Some((close, _))) = (parts.next(), parts.next()) {
        let body = &clause[open + 1..close];
        if body.split_whitespace().count() >= 4 && !body.contains(['{', '|']) {
            out.push((open, body.to_string()));
        }
    }
    out
}

fn audit_citations() -> Vec<String> {
    let texts: BTreeMap<Standard, StandardText> = EVERY_STANDARD.iter().map(|s| (*s, read_standard(*s))).collect();
    let mut breaches = Vec::new();
    for rule in refusal_rules() {
        let mut last_sv = Vec::new();
        for citation in citations_in(&rule.clause, &mut last_sv) {
            if citation.standards.is_empty() {
                breaches.push(format!("{}: {:?} is cited with no standard", rule.code, (&citation.section, &citation.syntax)));
            }
            for standard in &citation.standards {
                let text = &texts[standard];
                if !citation.section.is_empty() && !text.headings.contains(&citation.section) {
                    breaches.push(format!("{}: {:?} has no heading {}", rule.code, standard, citation.section));
                }
                if let Some(number) = &citation.syntax {
                    match SYNTAX_BOXES.iter().find(|(s, n, _, _)| s == standard && n == number) {
                        None => breaches.push(format!("{}: {:?} has no syntax box {number} in this table", rule.code, standard)),
                        Some((_, _, section, _)) if !citation.section.is_empty() && section != &citation.section => breaches
                            .push(format!("{}: {:?} sets syntax box {number} in {section}, and the clause cites {}", rule.code, standard, citation.section)),
                        Some(_) => {}
                    }
                }
            }
        }
        let mut last_sv = Vec::new();
        let mut read_to = 0;
        for (at, sentence) in quotations(&rule.clause) {
            // The sentence's standards are those cited in its own stretch, after the last `;` before it.
            let before = &rule.clause[read_to..at];
            let mut stretches: Vec<&str> = before.split(';').collect();
            let own = stretches.pop().unwrap_or("");
            for earlier in stretches {
                citations_in(earlier, &mut last_sv);
            }
            let cited: BTreeSet<Standard> = citations_in(own, &mut last_sv).iter().flat_map(|c| c.standards.clone()).collect();
            if cited.is_empty() {
                breaches.push(format!("{}: the sentence {sentence:?} names no standard", rule.code));
            }
            for standard in cited {
                if !texts[&standard].prose.contains(&collapse(&sentence)) {
                    breaches.push(format!("{}: {:?} does not hold the sentence {sentence:?}", rule.code, standard));
                }
            }
            read_to = at + sentence.len() + 2;
        }
    }
    breaches
}

#[test]
fn syntax_table_matches_the_captions() {
    for standard in EVERY_STANDARD {
        let text = read_standard(standard);
        for (owner, number, section, phrase) in SYNTAX_BOXES {
            if owner != standard {
                continue;
            }
            let caption = text.captions.get(number).unwrap_or_else(|| panic!("{standard:?}: no caption for Syntax {number}"));
            assert!(caption.contains(phrase), "{standard:?}: Syntax {number} reads {caption:?}, the table says {phrase:?}");
            assert!(text.headings.contains(section), "{standard:?}: no heading {section}");
        }
    }
}

#[test]
fn a_refusal_clause_cites_what_the_standards_say() {
    let breaches = audit_citations();
    assert!(breaches.is_empty(), "{} citation breaches:\n{}", breaches.len(), breaches.join("\n"));
}

/// A rule live under `verilog_2005` that cites IEEE 1800 cites 1364-2005 too: IEEE 1800 is not the standard that profile
/// reads.
#[test]
fn a_clause_live_under_verilog_2005_cites_1364_2005() {
    let mut missing = Vec::new();
    for rule in refusal_rules() {
        let mut last_sv = Vec::new();
        let citations = citations_in(&rule.clause, &mut last_sv);
        let cites = |wanted: Standard| citations.iter().any(|c| c.standards.contains(&wanted));
        let cites_1800 = cites(Standard::Sv2017) || cites(Standard::Sv2023);
        if rule.live_under("verilog_2005") && cites_1800 && !cites(Standard::V2005) {
            missing.push(rule.code);
        }
    }
    assert!(missing.is_empty(), "these clauses name only IEEE 1800 under verilog_2005: {missing:?}");
}

/// The answer a consumer reads under `verilog_2005`, one row per clause.
#[test]
fn verilog_2005_reads_its_own_section_in_each_refusal() {
    let rows: [(&str, &str, &str); 23] = [
        ("`ifdef (A)\n`endif\n", "parenthesized_condition", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`ifdef 9\n`endif\n", "condition_malformed", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`define 9\n", "define_malformed", "IEEE 1364-2005 §19.3.1"),
        ("`undef 9\n", "undef_malformed", "IEEE 1364-2005 §19.3.2 Syntax 19-4"),
        ("`include \"a.v\" x\n", "include_trailing_text", "IEEE 1364-2005 §19.5"),
        ("`include a.v\n", "include_malformed", "IEEE 1364-2005 §19.5 Syntax 19-6"),
        ("x `include \"a.v\"\n", "include_mid_line", "IEEE 1364-2005 §19.5"),
        ("`timescale frump\n", "timescale_malformed", "IEEE 1364-2005 §19.8 Syntax 19-8"),
        ("`default_nettype invalid\n", "default_nettype_malformed", "IEEE 1364-2005 §19.2 Syntax 19-1"),
        ("`unconnected_drive pull2\n", "unconnected_drive_malformed", "IEEE 1364-2005 §19.9"),
        ("`pragma\n", "pragma_malformed", "IEEE 1364-2005 §19.10 Syntax 19-9"),
        ("`line 1 \"f\" 3\n", "line_malformed", "IEEE 1364-2005 §19.7 Syntax 19-7"),
        ("x `line 1 \"f\" 0\n", "line_mid_line", "IEEE 1364-2005 §19.7"),
        ("`begin_keywords \"VAMS-2.3\"\n", "begin_keywords_unknown_specifier", "IEEE 1364-2005 §19.11"),
        ("`begin_keywords \"1800-2017\"\n", "begin_keywords_edition", "IEEE 1364-2005 §19.11 Syntax 19-10"),
        ("`begin_keywords 1800\n", "begin_keywords_malformed", "IEEE 1364-2005 §19.11 Syntax 19-10"),
        ("logic a;\n/* b\nlogic c;\n", "block_comment_unterminated", "IEEE 1364-2005 §3.3"),
        ("logic s = \"abc;\n", "string_unterminated", "IEEE 1364-2005 §3.6"),
        ("x ` y\n", "backtick_outside_macro", "IEEE 1364-2005 clause 19"),
        ("`ifdef A\n`else\n`else\n`endif\n", "conditional_second_else", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`ifdef A\n`elsif 9\n`endif\n", "elsif_malformed", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`ifdef A\n` \n`endif\n", "conditional_end_expected", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        // A string that continues past a backslash and never closes: the corpus's one reading of the catch-all
        // (`t_display_qqq.v`). `.13c.2v.27` owns naming it `string_unterminated`; this row moves with that fix.
        ("x \"a\\\nb\n", "line_not_derived", "IEEE 1364-2005 clause 19"),
    ];
    for (text, code, citation) in rows {
        let verdict = crate::parser_registry::parse_sample_with_profile("systemverilog_preprocessor", text, Some("verilog_2005"));
        assert_eq!(verdict, Some(false), "{text:?}: this row tests a refusal");
        let answer = crate::parser_registry::read_grammar_refusal("systemverilog_preprocessor", Some("verilog_2005"), text)
            .unwrap_or_else(|| panic!("{text:?}: no clause"));
        assert_eq!(answer.code, code, "{text:?}");
        assert!(answer.clause.contains(citation), "{code}: {:?} does not name {citation:?}", answer.clause);
    }
}
