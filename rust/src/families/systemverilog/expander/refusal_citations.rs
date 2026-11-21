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

use super::super::preprocessing_service::{preprocess_str, Engine, MemoryFileProvider, PreprocessContext};
use super::super::standard_citations::{Rule, Standard};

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
    let texts: BTreeMap<Standard, StandardText> = Standard::ALL.iter().map(|s| (*s, read_standard(*s))).collect();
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
    for standard in Standard::ALL {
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
    let rows: [(&str, &str, &str); 28] = [
        ("`ifdef (A)\n`endif\n", "parenthesized_condition", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`ifdef 9\n`endif\n", "condition_malformed", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`define 9\n", "define_malformed", "IEEE 1364-2005 §19.3.1"),
        // the standard's own example of a macro text split across a string (`.13c.2v.65`, release 1.0.25)
        ("`define first_half \"start of string\n", "macro_text_split_across_string", "IEEE 1364-2005 §19.3.1"),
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
        // a group line that no rule reads (a carriage return alone ends no line), and, since `.13c.2v.68`, a grave accent
        // and a split define in a group, named by a clause that holds whether the group is compiled or ignored
        ("`ifdef A\nx\ry\n`endif\n", "conditional_end_expected", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`ifdef A\n` \n`endif\n", "backtick_outside_macro_in_a_conditional", "IEEE 1364-2005 §19.4"),
        ("`ifdef A\n`define first_half \"start of string\n`endif\n", "macro_text_split_across_string_in_a_conditional", "IEEE 1364-2005 §3.6 with §19.4"),
        // A string that continues past a backslash and never closes (`t_display_qqq.v`, `.13c.2v.27`).
        ("x \"a\\\nb\n", "string_unterminated", "IEEE 1364-2005 §3.6"),
        ("`endif\n", "conditional_orphan", "IEEE 1364-2005 §19.4 Syntax 19-5"),
        ("`ifdef A\nlogic a;\n", "conditional_unterminated", "IEEE 1364-2005 §19.4 Syntax 19-5"),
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

/// `.13c.2v.65` (release 1.0.25; ledger `SVPP-0063`, `SVPP-0064`): the parser ALONE refuses a define whose text opens a
/// string literal that nothing closes on its logical line, at the define, and names the clause. IEEE 1364-2005 §19.3.1 and
/// 1800-2017 / 1800-2023 §22.5.1: "The text specified for macro text shall not be split across the following lexical
/// tokens: ... String literals". Through 1.0.24 the grammar read a quotation mark that no string took, and a `" or a
/// `""" that nothing closed, as a character or one token of the macro's text, and left the clause to the service. The
/// texts are those of `docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/` and their controls.
#[test]
fn the_parser_alone_refuses_a_define_split_across_a_string_literal_at_the_define() {
    const SPLIT: &str = "macro_text_split_across_string";
    const EVERY: &[&str] = &["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"];
    const SV: &[&str] = &["sv_2017", "sv_2023", "sv_2023_tolerant"];
    const SV2023: &[&str] = &["sv_2023", "sv_2023_tolerant"];
    // (text, profiles, the clause and the byte it names; `None`: the text is accepted)
    let rows: [(&str, &[&str], Option<(&str, usize)>); 19] = [
        // a quotation mark: the standard's own example of illegal syntax, used and not used, and a literal that a
        // backslash-newline continues and nothing closes
        ("`define first_half \"start of string\n$display(`first_half end of string\");\n", EVERY, Some((SPLIT, 0))),
        ("`define first_half \"start of string\nx y\n", EVERY, Some((SPLIT, 0))),
        ("`define S \"a \\\nb\nx `S y\n", EVERY, Some((SPLIT, 0))),
        // a `" that nothing closes, with a formal, a word, alone, the example's form, never used
        ("`define F(p) `\"p\nx `F(q) y\n", SV, Some((SPLIT, 0))),
        ("`define F(p) `\"p x\nx `F(q) y\n", SV, Some((SPLIT, 0))),
        ("`define Q `\"\nx `Q hello `Q y\n", SV, Some((SPLIT, 0))),
        ("`define first_half `\"start of string\n$display(`first_half end of string\");\n", SV, Some((SPLIT, 0))),
        ("`define U `\"never used\nx y\n", SV, Some((SPLIT, 0))),
        // a literal inside a macro string that the closing token's quotation mark ends ("if \" is followed by `\", the \"
        // starts a string literal whose last character is ` and is terminated by the \" of `\"", 1800-2023)
        ("`define S `\"a \"b`\"\nx `S y\n", SV, Some((SPLIT, 0))),
        // between two `""" (1800-2023; under 1800-2017 the same characters leave a `" open)
        ("`define T `\"\"\"5\" disk`\"\"\"\nx `T y\n", SV, Some((SPLIT, 0))),
        ("`define T `\"\"\"a \"\"\"b`\"\"\"\nx `T y\n", SV, Some((SPLIT, 0))),
        // inside a conditional's block the define is named at its own line, by a clause that names both readings: the parser
        // cannot know whether the group is compiled (`.13c.2v.68`)
        ("`ifdef X\n`define first_half \"start of string\n`endif\n", EVERY, Some(("macro_text_split_across_string_in_a_conditional", 9))),
        // a triple-quoted literal in macro text that reaches the end of the file: the literal's own clause (1800-2023
        // §5.9); under 1800-2017 the three marks are an empty literal and a quotation mark that opens one
        ("`define T \"\"\"abc\nx y\n", SV2023, Some(("triple_string_unterminated", 10))),
        ("`define T \"\"\"abc\nx y\n", &["sv_2017"], Some((SPLIT, 0))),
        // controls. A grave accent that begins no token inside a macro string is another clause; under 1364-2005 a `"
        // is no token at all; balanced literals, and a triple-quoted literal that a later line closes, are accepted
        ("`define S `\"a ` b`\"\nx `S y\n", SV, Some(("define_malformed", 0))),
        ("`define F(p) `\"p\nx `F(q) y\n", &["verilog_2005"], Some(("define_malformed", 0))),
        ("`define T `\"\"\"say \"hi\" now`\"\"\"\nx `T y\n", SV, None),
        ("`define S `\"a \"b\" c`\"\nx `S y\n", SV, None),
        ("`define T \"\"\"abc\ndef\"\"\" z\nx `T y\n", SV2023, None),
    ];
    let mut breaches = Vec::new();
    for (text, profiles, wanted) in rows {
        for &profile in profiles {
            let verdict = crate::parser_registry::parse_sample_with_profile("systemverilog_preprocessor", text, Some(profile));
            let named = crate::parser_registry::read_grammar_refusal("systemverilog_preprocessor", Some(profile), text)
                .map(|answer| (answer.code, answer.start));
            match wanted {
                None if verdict != Some(true) => breaches.push(format!("{profile} {text:?}: refused, wanted accepted ({named:?})")),
                Some(_) if verdict != Some(false) => breaches.push(format!("{profile} {text:?}: accepted, wanted refused")),
                Some((code, start)) if named.as_ref().map(|(c, s)| (c.as_str(), *s)) != Some((code, start)) => {
                    breaches.push(format!("{profile} {text:?}: names {named:?}, wanted {code}@{start}"))
                }
                _ => {}
            }
        }
    }
    assert!(breaches.is_empty(), "{} breaches:\n{}", breaches.len(), breaches.join("\n"));
}

// ── The preprocessor's own messages (`.13c.2v.26`): the table in `standard_citations` ───────────────────────────────

/// A sentence a cell quotes, with the standard that governs it: the last `IEEE` tag before it. A one-word quotation is a
/// filename or a production's terminal, not a sentence.
fn quoted_stretches(cell: &str) -> Vec<(Standard, String)> {
    let mut out = Vec::new();
    let mut quotes = cell.match_indices('"');
    while let (Some((open, _)), Some((close, _))) = (quotes.next(), quotes.next()) {
        let body = &cell[open + 1..close];
        if body.split_whitespace().count() < 2 || body.contains(['{', '|']) || body.contains("::=") {
            continue;
        }
        let before = &cell[..open];
        let governing = [("IEEE 1364-2005", Standard::V2005), ("IEEE 1800-2017", Standard::Sv2017), ("IEEE 1800-2023", Standard::Sv2023)]
            .iter()
            .filter_map(|(tag, standard)| before.rfind(tag).map(|at| (at, *standard)))
            .max_by_key(|(at, _)| *at)
            .map(|(_, standard)| standard)
            .unwrap_or_else(|| panic!("{cell:?}: the quotation {body:?} follows no standard"));
        for stretch in body.split('…') {
            if !stretch.trim().is_empty() {
                out.push((governing, collapse(stretch)));
            }
        }
    }
    out
}

/// Where a cell names a standard other than the one it is read under, and why it may.
const NAMES_ANOTHER_STANDARD: [(Rule, Standard, Standard); 3] = [
    // 1800 says only "the matching `end_keywords"; the rule that a pair must match is 1364-2005's sentence.
    (Rule::EndKeywordsUnpaired, Standard::Sv2017, Standard::V2005),
    (Rule::EndKeywordsUnpaired, Standard::Sv2023, Standard::V2005),
    // The reading a reader under sv_2017 can ask for instead.
    (Rule::BlockCommentInMacroText, Standard::Sv2017, Standard::Sv2023),
];

#[test]
fn each_cell_of_the_table_says_what_its_standard_says() {
    let texts: BTreeMap<Standard, StandardText> = Standard::ALL.iter().map(|s| (*s, read_standard(*s))).collect();
    let mut breaches = Vec::new();
    for rule in Rule::ALL {
        for standard in Standard::ALL {
            let cell = rule.cite(standard);
            let mut last_sv = Vec::new();
            for citation in citations_in(cell, &mut last_sv) {
                if citation.standards.is_empty() {
                    breaches.push(format!("{rule:?}/{standard:?}: {:?} is cited with no standard", (&citation.section, &citation.syntax)));
                }
                for cited in &citation.standards {
                    let text = &texts[cited];
                    if !citation.section.is_empty() && !text.headings.contains(&citation.section) {
                        breaches.push(format!("{rule:?}/{standard:?}: {cited:?} has no heading {}", citation.section));
                    }
                    if let Some(number) = &citation.syntax {
                        match SYNTAX_BOXES.iter().find(|(s, n, _, _)| s == cited && n == number) {
                            None => breaches.push(format!("{rule:?}/{standard:?}: {cited:?} has no syntax box {number} in this table")),
                            Some((_, _, section, _)) if !citation.section.is_empty() && section != &citation.section => breaches
                                .push(format!("{rule:?}/{standard:?}: {cited:?} sets syntax box {number} in {section}, the cell cites {}", citation.section)),
                            Some(_) => {}
                        }
                    }
                }
            }
            for (governing, sentence) in quoted_stretches(cell) {
                if !texts[&governing].prose.contains(&sentence) {
                    breaches.push(format!("{rule:?}/{standard:?}: {governing:?} does not hold the sentence {sentence:?}"));
                }
            }
        }
    }
    assert!(breaches.is_empty(), "{} table breaches:\n{}", breaches.len(), breaches.join("\n"));
}

#[test]
fn a_cell_names_its_own_standard_and_another_only_to_say_how_they_differ() {
    let mut breaches = Vec::new();
    for rule in Rule::ALL {
        for standard in Standard::ALL {
            let mut last_sv = Vec::new();
            let named: BTreeSet<Standard> =
                citations_in(rule.cite(standard), &mut last_sv).iter().flat_map(|c| c.standards.clone()).collect();
            if !named.contains(&standard) {
                breaches.push(format!("{rule:?}: the {standard:?} cell does not name {standard:?}"));
            }
            for other in named {
                if other != standard && !NAMES_ANOTHER_STANDARD.contains(&(rule, standard, other)) {
                    breaches.push(format!("{rule:?}: the {standard:?} cell names {other:?}"));
                }
            }
        }
    }
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
}

/// A Rust source's string literals outside comments, by line, stopping at its test module.
fn production_literals(source: &str) -> Vec<(usize, String)> {
    let end = source.find("#[cfg(test)]\nmod ").unwrap_or(source.len());
    let bytes = source[..end].as_bytes();
    let (mut at, mut line, mut out) = (0usize, 1usize, Vec::new());
    while at < bytes.len() {
        match bytes[at] {
            b'\n' => {
                line += 1;
                at += 1;
            }
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                while at < bytes.len() && bytes[at] != b'\n' {
                    at += 1;
                }
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                let mut depth = 1;
                at += 2;
                while at < bytes.len() && depth > 0 {
                    if bytes[at..].starts_with(b"/*") {
                        depth += 1;
                        at += 2;
                    } else if bytes[at..].starts_with(b"*/") {
                        depth -= 1;
                        at += 2;
                    } else {
                        line += usize::from(bytes[at] == b'\n');
                        at += 1;
                    }
                }
            }
            b'r' if at == 0 || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_') => {
                let hashes = bytes[at + 1..].iter().take_while(|b| **b == b'#').count();
                if bytes.get(at + 1 + hashes) == Some(&b'"') {
                    let close = format!("\"{}", "#".repeat(hashes));
                    let start = at + 2 + hashes;
                    let stop = source[start..end].find(&close).map_or(end, |found| start + found);
                    out.push((line, source[start..stop].to_string()));
                    line += source[start..stop].matches('\n').count();
                    at = stop + close.len();
                } else {
                    at += 1;
                }
            }
            b'"' => {
                let start = at + 1;
                let mut stop = start;
                while stop < bytes.len() && bytes[stop] != b'"' {
                    stop += if bytes[stop] == b'\\' { 2 } else { 1 };
                }
                out.push((line, source[start..stop].to_string()));
                line += source[start..stop].matches('\n').count();
                at = stop + 1;
            }
            // A character literal, which may be `'"'`. A lifetime has no closing quote and falls through.
            b'\'' if bytes.get(at + 1) == Some(&b'\\') => at += 4,
            b'\'' if bytes.get(at + 2) == Some(&b'\'') => at += 3,
            _ => at += 1,
        }
    }
    out
}

/// A reader's message cites through the table, so a citation written anywhere else is a breach. The list is what remains and
/// why; the reader switch deletes its one row.
#[test]
fn no_production_message_cites_a_standard_from_outside_the_table() {
    const STATES_A_FACT: [&str; 1] = ["expander=stage reads an unknown profile as IEEE 1800-2017"];
    let citing = Regex::new(r"IEEE 1[38]|§\d|Syntax \d+-\d+|clause \d+").expect("regex");
    let family = repo_root().join("rust/src/families/systemverilog");
    let mut breaches = Vec::new();
    for file in ["preprocessor.rs", "preprocessing_service.rs", "mod.rs", "expander/mod.rs", "expander/tree.rs", "expander/conditions.rs", "expander/fragments.rs", "expander/harness.rs"] {
        let source = std::fs::read_to_string(family.join(file)).expect("a source of the family");
        for (line, literal) in production_literals(&source) {
            if citing.is_match(&literal) && !STATES_A_FACT.iter().any(|fact| literal.contains(fact)) {
                breaches.push(format!("{file}:{line}: {}", literal.chars().take(120).collect::<String>()));
            }
        }
    }
    assert!(breaches.is_empty(), "{} citations outside standard_citations:\n{}", breaches.len(), breaches.join("\n"));
}

#[test]
fn the_literal_reader_finds_a_citation_and_skips_a_comment_and_a_test_module() {
    let source = "// \"IEEE 1800-2017\" in a comment\nfn f<'a>(c: char) -> &'a str { if c == '\"' { \"IEEE 1364-2005 §19\" } else { r#\"§22\"# } }\n#[cfg(test)]\nmod tests { const X: &str = \"§5\"; }\n";
    let found = production_literals(source);
    assert_eq!(found, vec![(2, "IEEE 1364-2005 §19".to_string()), (2, "§22".to_string())]);
}

fn context(engine: Engine, profile: &str) -> PreprocessContext {
    PreprocessContext { profile: Some(profile.to_string()), engine, ..PreprocessContext::default() }
        .with_file_provider(std::sync::Arc::new(MemoryFileProvider::new()))
}

const PROFILES: [(&str, Standard); 4] = [
    ("verilog_2005", Standard::V2005),
    ("sv_2017", Standard::Sv2017),
    ("sv_2023", Standard::Sv2023),
    ("sv_2023_tolerant", Standard::Sv2023),
];

/// The answer a consumer reads, one row per rule a refusal can be reached by: the input, the rule, whether the tree reader
/// answers through the same rule (where the grammar refuses the line first, the answer is the grammar's clause), and the
/// standards it is live under.
#[test]
fn a_refusal_reads_the_standard_it_was_asked_for() {
    const EVERY: &[Standard] = &Standard::ALL;
    const NOT_2023: &[Standard] = &[Standard::V2005, Standard::Sv2017];
    let rows: [(&str, Rule, bool, &[Standard]); 17] = [
        ("`end_keywords\n", Rule::EndKeywordsUnpaired, true, EVERY),
        ("`define A(x) x\nlogic a = `A;\n", Rule::MacroCallParentheses, true, EVERY),
        ("`not_defined\nlogic a;\n", Rule::UndefinedMacro, true, EVERY),
        ("x `\" y\n", Rule::MacroTokenOutsideMacroText, false, EVERY),
        ("x ` y\n", Rule::BacktickWithoutName, false, EVERY),
        // a string open where the input ends, and one that meets its line's end (`SV-CORPUS-GRAD.13c.2v.48`)
        ("`define A(x) x\nlogic a = `A(\"open", Rule::StringInActuals, false, EVERY),
        ("`define A(x) x\nlogic a = `A(\"open\n", Rule::StringOnOneLine, false, EVERY),
        ("`define A(x) x\nlogic a = `A((1\n", Rule::PairInActuals, false, EVERY),
        ("`define include 1\n", Rule::DirectiveAsMacroName, false, EVERY),
        // since svpp 1.0.25 the grammar refuses this define too, and the tree reader reads its line with the stage's
        // define reader, so both readers give the stage's sentence (`.13c.2v.65`)
        ("`define A \"open\n", Rule::MacroTextSplitAcrossString, true, EVERY),
        ("`define A() x\n", Rule::EmptyFormalList, true, EVERY),
        ("`define A(x /*c*/) x\n", Rule::CommentInFormalList, true, EVERY),
        ("`include frump\n", Rule::IncludeOperand, true, EVERY),
        ("`define A `A\nlogic a = `A;\n", Rule::RecursiveMacro, true, EVERY),
        ("`define A(x) x\nlogic a = `A(1, 2);\n", Rule::TooManyActuals, true, EVERY),
        ("`define A(x, y) x\nlogic a = `A(1);\n", Rule::TooFewActuals, true, EVERY),
        ("`define A /* open\nlogic a;\n", Rule::BlockCommentInMacroText, true, NOT_2023),
    ];
    let mut breaches = Vec::new();
    for (text, rule, tree_too, live) in rows {
        for (profile, standard) in PROFILES {
            if !live.contains(&standard) {
                continue;
            }
            let engines: &[Engine] = if tree_too { &[Engine::Stage, Engine::Tree] } else { &[Engine::Stage] };
            for engine in engines {
                let expected = rule.cite(standard);
                match preprocess_str("t.sv", text, &context(*engine, profile)) {
                    Ok(_) => breaches.push(format!("{rule:?} {profile} {engine:?}: {text:?} was not refused")),
                    Err(refused) => {
                        if !refused.message.contains(expected) {
                            breaches.push(format!("{rule:?} {profile} {engine:?}: {:?} does not read {expected:?}", refused.message));
                        }
                        if standard == Standard::V2005 && refused.message.contains("1800") {
                            breaches.push(format!("{rule:?} {profile} {engine:?}: {:?} names IEEE 1800", refused.message));
                        }
                    }
                }
            }
        }
    }
    assert!(breaches.is_empty(), "{} breaches:\n{}", breaches.len(), breaches.join("\n"));
}

/// `` `pragma protect `` has no `verilog_2005` difference to speak of but its section: §28.1, not §34.2.
#[test]
fn an_unclosed_protected_envelope_reads_its_own_section() {
    for (profile, standard) in PROFILES {
        for engine in [Engine::Stage, Engine::Tree] {
            let refused = preprocess_str("t.sv", "`pragma protect begin_protected\nlogic a;\n", &context(engine, profile))
                .expect_err("an envelope left open is refused");
            assert!(refused.message.contains(Rule::ProtectedEnvelopeUnclosed.cite(standard)), "{profile} {engine:?}: {}", refused.message);
        }
    }
}

/// A warning is read the same way, and the specifiers it lists are that standard's.
#[test]
fn an_unknown_keywords_specifier_lists_the_specifiers_of_the_standard_asked_for() {
    for (profile, standard) in PROFILES {
        let output = preprocess_str("t.sv", "`begin_keywords \"1364-2010\"\nlogic a;\n`end_keywords\n", &context(Engine::Stage, profile))
            .expect("a warning, not a refusal");
        let found = output.diagnostics.iter().find(|d| d.code == "W_SVPP_UNKNOWN_KEYWORDS_VERSION").expect("the specifier is reported");
        assert!(found.detail.contains(Rule::BeginKeywordsUnknownSpecifier.cite(standard)), "{profile}: {}", found.detail);
        assert_eq!(found.detail.contains("1800-2017"), standard != Standard::V2005, "{profile}: {}", found.detail);
        assert_eq!(found.detail.contains("1800-2023"), standard == Standard::Sv2023, "{profile}: {}", found.detail);
    }
}
