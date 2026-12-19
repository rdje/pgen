//! `ENGINE-UNIVERSAL-SERVICES.121` L5 — what a failed rule method leaves in the parser, and the
//! speculative entry that leaves nothing.
//!
//! A consumer that drives a generated parser's rule methods one at a time has no caller above it. Inside
//! a grammar every alternative, option and repetition runs under `try_parse`, which puts the parser back
//! when the attempt fails; a rule method called from outside fails with the parser wherever the attempt
//! stopped. `speculate` gives that consumer the same rollback.
//!
//! Each case drives the real generated parser of a small grammar three ways, each on a fresh parser:
//!
//! - **direct**: the failing rule's method, then a rule that matches at the start of the input. This
//!   reading is the control. It shows that the instrument sees a residue where there is one, and it is
//!   what every rule method did before `speculate` existed, since no rule method changed.
//! - **speculative**: the failing rule through `speculate`, twice (the second failure is the memo's),
//!   then the matching rule through `speculate`.
//! - **reference**: the matching rule alone.
//!
//! The speculative reading must leave nothing after a failure (the cursor, the semantic store's facts and
//! the coverage's rules as they were before the call), return the direct call's own error, and after a
//! success stand exactly where the reference stands.
//!
//! The same grammars hold a second property (`ENGINE-UNIVERSAL-SERVICES.126`): one parser runs one whole
//! parse. A second `parse_full()` or `parse_full_from(…)` on a parser that has run one is refused by
//! name, and the refusal changes nothing in the parser. Before the guard the second parse entered the
//! entry rule at the byte the first one stopped at, and refused a text the first had accepted.
//!
//! The grammars are shaped after two languages other than the one whose consumer met the problem (a
//! line-oriented preprocessor): a regex group and a VHDL entity header, and a third emits a semantic
//! fact before it fails. The neutrality ladder's test,
//! `docs/decisions/a-capability-a-grammar-cannot-express-climbs-the-neutrality-ladder-before-it-becomes-a-family-component.md`.

use std::path::{Path, PathBuf};

use crate::parse_harness::{
    CompileAndParseOptions, DriveScript, DrivenEntry, DrivenEntryOutcome, compile_and_drive,
};
use crate::parse_harness_combinator_suite::default_ast_pipeline_bin;

struct Case {
    name: &'static str,
    grammar: &'static str,
    /// The grammar's entry rule.
    entry: &'static str,
    /// A text the grammar accepts whole.
    accepted: &'static str,
    /// A text on which `failing` fails after reading part of it.
    input: &'static str,
    /// A rule that reads part of the input and then fails.
    failing: &'static str,
    /// A rule that matches at the start of the input.
    matching: &'static str,
    /// What the direct call of `failing` leaves, measured and held: the cursor, and the facts in the
    /// store. The control: a reading that showed no residue could not show its removal.
    direct_residue: Residue,
}

#[derive(Debug, PartialEq, Eq)]
struct Residue {
    cursor: usize,
    facts: usize,
}

const CASES: &[Case] = &[
    // A regex-shaped language: a group that is opened and never closed.
    Case {
        name: "driven_regex_group",
        grammar: "@entry: true\n\
                  pattern := item+\n\
                  item := group | literal\n\
                  group := \"(\" /[a-z]+/ \")\"\n\
                  literal := /[a-z]/\n\
                  open := \"(\"\n",
        entry: "pattern",
        accepted: "(ab)c",
        input: "(ab",
        failing: "group",
        matching: "open",
        direct_residue: Residue { cursor: 3, facts: 0 },
    },
    // A VHDL-shaped language: an entity header whose `end` is missing.
    Case {
        name: "driven_vhdl_entity",
        grammar: "@entry: true\n\
                  design := entity+\n\
                  entity := \"entity\" name \"is\" \"end\" \";\"\n\
                  name := /[a-z]+/\n\
                  entity_keyword := \"entity\"\n",
        entry: "design",
        accepted: "entity a is end ;",
        input: "entity a is ;",
        failing: "entity",
        matching: "entity_keyword",
        direct_residue: Residue { cursor: 12, facts: 0 },
    },
    // A declaration that emits a fact, inside a rule that then fails.
    Case {
        name: "driven_fact_then_failure",
        grammar: "@entry: true\n\
                  @fact_kind: { name: name_decl, attributes: [family], description: \"A declared name.\" }\n\
                  program := pair+\n\
                  pair := decl \"!\"\n\
                  @emit_fact: { kind: name_decl, name: $body, family: var }\n\
                  decl := \"decl \" word \";\" -> { body: $2.body }\n\
                  word := /[a-z]+/ -> { body: $1 }\n",
        entry: "program",
        accepted: "decl a;!",
        input: "decl a;?",
        failing: "pair",
        matching: "decl",
        direct_residue: Residue { cursor: 7, facts: 1 },
    },
];

/// How the parser is set up before the calls: as built, under the fused twin, with coverage on.
const MODES: &[(&str, bool, bool)] = &[("plain", false, false), ("bare", true, false), ("coverage", false, true)];

/// The codegen binary. `PGEN_AST_PIPELINE_BIN` names a scratch build, so a run does not have to rebuild
/// the pinned `target/debug/ast_pipeline` to test an engine change.
fn ast_pipeline_bin() -> PathBuf {
    std::env::var_os("PGEN_AST_PIPELINE_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(default_ast_pipeline_bin)
}

/// A work directory under the crate's target directory: project data stays on the repository's volume.
fn workdir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/driven_entry_suite")
        .join(format!("{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the suite's work directory");
    dir
}

fn drive_text(
    grammar: &Path,
    case: &Case,
    text: &str,
    work: &Path,
    mode: (&str, bool, bool),
    entries: Vec<DrivenEntry>,
) -> Vec<DrivenEntryOutcome> {
    let opts = CompileAndParseOptions {
        ast_pipeline_bin: Some(ast_pipeline_bin()),
        workdir: Some(work.to_path_buf()),
        keep_workdir: true,
        ..Default::default()
    };
    let script = DriveScript { entries, bare: mode.1, coverage: mode.2 };
    compile_and_drive(grammar, text, &script, &opts)
        .unwrap_or_else(|err| panic!("{} [{}]: the driven parser: {err:?}", case.name, mode.0))
}

fn drive(grammar: &Path, case: &Case, work: &Path, mode: (&str, bool, bool), entries: Vec<DrivenEntry>) -> Vec<DrivenEntryOutcome> {
    drive_text(grammar, case, case.input, work, mode, entries)
}

fn write_grammar(case: &Case, work: &Path) -> PathBuf {
    let grammars = work.join("grammars");
    std::fs::create_dir_all(&grammars).expect("create the grammar directory");
    let grammar = grammars.join(format!("{}.ebnf", case.name));
    std::fs::write(&grammar, case.grammar).expect("write the case's grammar");
    grammar
}

fn run_case(case: &Case, work: &Path) -> Vec<String> {
    let grammar = write_grammar(case, work);

    let mut failures = Vec::new();
    for &mode in MODES {
        let label = format!("{} [{}]", case.name, mode.0);
        let direct = drive(
            &grammar,
            case,
            work,
            mode,
            vec![DrivenEntry::direct(case.failing), DrivenEntry::direct(case.matching)],
        );
        let speculative = drive(
            &grammar,
            case,
            work,
            mode,
            vec![
                DrivenEntry::speculative(case.failing),
                DrivenEntry::speculative(case.failing),
                DrivenEntry::speculative(case.matching),
            ],
        );
        let reference = drive(&grammar, case, work, mode, vec![DrivenEntry::direct(case.matching)]);
        let (failed_direct, after_failed_direct) = (&direct[0], &direct[1]);
        let (failed, failed_again, matched) = (&speculative[0], &speculative[1], &speculative[2]);
        let reference = &reference[0];
        println!(
            "DRIVEN-ENTRY: {label} direct failure left cursor={} facts={} covered={:?}, the next rule read {:?}; \
             speculative failure left cursor={} facts={} covered={:?}, the next rule read {:?}",
            failed_direct.cursor_after,
            failed_direct.facts,
            failed_direct.covered,
            after_failed_direct.span,
            failed.cursor_after,
            failed.facts,
            failed.covered,
            matched.span
        );

        // the control: the direct call fails and leaves what was measured
        if failed_direct.span.is_some() {
            failures.push(format!("{label}: `{}` was expected to fail and matched {:?}", case.failing, failed_direct.span));
        }
        let residue = Residue { cursor: failed_direct.cursor_after, facts: failed_direct.facts };
        if residue != case.direct_residue {
            failures.push(format!(
                "{label}: the direct call's residue moved: {residue:?}, held {:?} (the control of this suite)",
                case.direct_residue
            ));
        }

        // a speculative failure leaves nothing, the first time and from the memo
        for (which, outcome) in [("first", failed), ("memoized", failed_again)] {
            if outcome.span.is_some() {
                failures.push(format!("{label}: the {which} speculative `{}` matched {:?}", case.failing, outcome.span));
            }
            if (outcome.cursor_after, outcome.facts) != (0, 0) || !outcome.covered.is_empty() {
                failures.push(format!(
                    "{label}: the {which} speculative failure left cursor={} facts={} covered={:?}",
                    outcome.cursor_after, outcome.facts, outcome.covered
                ));
            }
        }
        // it is the direct call's failure: the same error, the same furthest byte
        if (&failed.error, failed.furthest_position) != (&failed_direct.error, failed_direct.furthest_position) {
            failures.push(format!(
                "{label}: the speculative failure is not the direct one: {:?} at furthest {}, against {:?} at {}",
                failed.error, failed.furthest_position, failed_direct.error, failed_direct.furthest_position
            ));
        }
        // and the next rule reads what it reads on a fresh parser
        if reference.span.is_none() {
            failures.push(format!("{label}: `{}` was expected to match and failed: {:?}", case.matching, reference.error));
        }
        if (matched.span, matched.cursor_after, matched.facts, &matched.covered)
            != (reference.span, reference.cursor_after, reference.facts, &reference.covered)
        {
            failures.push(format!(
                "{label}: after a speculative failure `{}` read {:?} (cursor {}, facts {}, covered {:?}); alone it reads \
                 {:?} (cursor {}, facts {}, covered {:?})",
                case.matching,
                matched.span,
                matched.cursor_after,
                matched.facts,
                matched.covered,
                reference.span,
                reference.cursor_after,
                reference.facts,
                reference.covered
            ));
        }
    }
    failures
}

#[test]
fn a_speculative_entry_leaves_nothing_when_it_fails() {
    let work = workdir("cases");
    let failures: Vec<String> = CASES.iter().flat_map(|case| run_case(case, &work)).collect();
    let _ = std::fs::remove_dir_all(&work);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What the parser holds that a refused call must leave alone.
fn held(outcome: &DrivenEntryOutcome) -> (usize, usize, &[String], usize) {
    (outcome.cursor_after, outcome.facts, &outcome.covered, outcome.furthest_position)
}

/// `ENGINE-UNIVERSAL-SERVICES.126`: the second whole parse of each pair must be refused by name, with
/// the cursor of the first in its message, and leave the parser as the first left it.
fn run_reuse_case(case: &Case, work: &Path) -> Vec<String> {
    let grammar = write_grammar(case, work);
    let pairs: [(&str, DrivenEntry, DrivenEntry); 3] = [
        ("parse_full, parse_full", DrivenEntry::whole_parse(), DrivenEntry::whole_parse()),
        ("parse_full_from, parse_full", DrivenEntry::whole_parse_from(case.entry), DrivenEntry::whole_parse()),
        ("parse_full, parse_full_from", DrivenEntry::whole_parse(), DrivenEntry::whole_parse_from(case.entry)),
    ];
    let mut failures = Vec::new();
    for &mode in MODES {
        for (text, first_matches) in [(case.accepted, true), (case.input, false)] {
            for (pair, first, second) in &pairs {
                let label = format!("{} [{}] {text:?} ({pair})", case.name, mode.0);
                let outcomes = drive_text(&grammar, case, text, work, mode, vec![first.clone(), second.clone()]);
                let (first, second) = (&outcomes[0], &outcomes[1]);
                println!(
                    "PARSER-REUSE: {label} first={:?} cursor={} second={:?}",
                    first.span.ok_or(first.error.as_deref().unwrap_or("")),
                    first.cursor_after,
                    second.span.ok_or(second.error.as_deref().unwrap_or(""))
                );
                if first.span.is_some() != first_matches {
                    failures.push(format!("{label}: the first whole parse read {:?} / {:?}", first.span, first.error));
                }
                if first_matches && first.span != Some((0, text.len())) {
                    failures.push(format!("{label}: the first whole parse did not span the text: {:?}", first.span));
                }
                let refusal = format!(
                    "a second whole parse on one parser is refused, build a new parser to parse again: the cursor of \
                     the first parse stands at position {}",
                    first.cursor_after
                );
                if second.span.is_some() || second.error.as_deref() != Some(refusal.as_str()) {
                    failures.push(format!(
                        "{label}: the second whole parse was not refused by name: {:?} / {:?}",
                        second.span, second.error
                    ));
                }
                if held(second) != held(first) {
                    failures.push(format!(
                        "{label}: the refusal changed the parser: {:?} after the first parse, {:?} after the second",
                        held(first),
                        held(second)
                    ));
                }
            }
        }
    }
    failures
}

#[test]
fn a_second_whole_parse_on_one_parser_is_refused_by_name() {
    let work = workdir("reuse");
    let failures: Vec<String> = CASES.iter().flat_map(|case| run_reuse_case(case, &work)).collect();
    let _ = std::fs::remove_dir_all(&work);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A text of balanced brackets is refused by `!nest`, however deep it is; `(()` is none and is accepted.
const BALANCED_BRACKETS: Case = Case {
    name: "driven_balanced_brackets",
    grammar: "@entry: true\n\
              start := !nest rest\n\
              nest := open nest close | open close\n\
              open := \"(\"\n\
              close := \")\"\n\
              rest := /[()]+/\n",
    entry: "start",
    accepted: "(()",
    input: "(())",
    failing: "start",
    matching: "nest",
    direct_residue: Residue { cursor: 0, facts: 0 },
};

/// `ENGINE-UNIVERSAL-SERVICES.180`: what a positive lookahead reads is no part of the accepted parse. `typed` is read only
/// inside `&( … )`, so with coverage on it is not among the rules the parse committed; `name`, which the parse reads, is.
/// A lookahead that held kept its rules counted until the engine of SystemVerilog `1.0.256`.
#[test]
fn a_lookahead_that_holds_commits_nothing() {
    let case = Case {
        name: "lookahead_commits_nothing",
        grammar: "@entry: true\n\
                  decl := &( typed ) name \":\" name\n\
                  typed := name \":\"\n\
                  name := /[a-z]+/\n",
        entry: "decl",
        accepted: "a:b",
        input: "a:",
        failing: "decl",
        matching: "name",
        direct_residue: Residue { cursor: 0, facts: 0 },
    };
    let work = workdir("lookahead_commits_nothing");
    let grammar = write_grammar(&case, &work);
    let read = drive_text(&grammar, &case, case.accepted, &work, ("coverage", false, true), vec![DrivenEntry::whole_parse()]).remove(0);
    let _ = std::fs::remove_dir_all(&work);
    println!("LOOKAHEAD-COVERAGE: span={:?} covered={:?}", read.span, read.covered);
    assert_eq!(read.span, Some((0, 3)), "{read:?}");
    assert!(read.covered.iter().any(|rule| rule == "name"), "the parse reads `name`: {read:?}");
    assert!(!read.covered.iter().any(|rule| rule == "typed"), "only the lookahead reads `typed`: {read:?}");
}

/// `ENGINE-UNIVERSAL-SERVICES.164`: a rule refused for lack of stack is no rule that does not match. Deeper than the stack goes,
/// `nest` cannot be read to its end; a parser that took that for a mismatch let `!nest` hold and accepted the text.
#[test]
fn a_spent_stack_is_not_a_mismatch() {
    let case = &BALANCED_BRACKETS;
    let work = workdir("spent_stack");
    let grammar = write_grammar(case, &work);
    let balanced = |levels: usize| format!("{}{}", "(".repeat(levels), ")".repeat(levels));
    let mut failures = Vec::new();
    for &mode in MODES {
        for (text, levels, spent) in [
            (case.accepted.to_string(), 0, None),
            (balanced(20), 20, Some(false)),
            (balanced(200_000), 200_000, Some(true)),
        ] {
            let read = drive_text(&grammar, case, &text, &work, mode, vec![DrivenEntry::whole_parse()]).remove(0);
            let named = read.error.as_ref().map(|error| error.contains("parse stack ran out"));
            println!("SPENT-STACK: [{}] levels={levels} span={:?} names_the_stack={named:?}", mode.0, read.span);
            if named != spent {
                failures.push(format!("[{}] {levels} levels: {:?} / {:?}", mode.0, read.span, read.error));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
