//! `ENGINE-UNIVERSAL-SERVICES.123` — the `@refusal` directive, differentially: a rule that derives
//! nothing in the language and names the clause of a refusal, live only in the second pass a consumer
//! asks for after a parse failed.
//!
//! Each case carries a grammar twice: as it would be written with `@refusal` rules, and without them.
//! A rule that references a `@refusal` rule gains a child in its raw tree, so these grammars shape the
//! value they return, as the shipped grammars do. For every input it asserts:
//!
//! - **The first pass cannot tell.** The generated parser and the interpreter over the grammar WITH the
//!   rules give the verdict, `furthest_position` and typed AST of the generated parser over the grammar
//!   WITHOUT them. This is the property that makes the directive safe: a refusal reading can label a
//!   verdict, never move one.
//! - **The second pass names the clause.** A generated parser's `read_refusal` and the interpreter's
//!   `interpret_read_refusal` return the same refusal, with the expected code at the expected byte.
//!
//! The grammars are shaped after two languages other than the one that asked for the directive: a
//! regex character class and a VHDL entity's closing keyword, so the design is not fitted to a
//! line-oriented preprocessor (the neutrality ladder's test,
//! `docs/decisions/a-capability-a-grammar-cannot-express-climbs-the-neutrality-ladder-before-it-becomes-a-family-component.md`).

use std::path::{Path, PathBuf};

use crate::parse_harness::{CompileAndParseOptions, ParseOutcome, compile_and_parse};
use crate::parse_harness_combinator_suite::{default_ast_pipeline_bin, run_on_large_stack};
use crate::parse_harness_interpreter::{InterpretOptions, interpret_parse, interpret_read_refusal};

struct Input {
    text: &'static str,
    accepted: bool,
    /// The refusal the second pass names for a refused input: its code and the byte the rule entered at
    /// (before any layout it skips).
    refusal: Option<(&'static str, usize)>,
}

struct Case {
    name: &'static str,
    with_refusal: &'static str,
    without_refusal: &'static str,
    profile: Option<&'static str>,
    inputs: &'static [Input],
}

const CASES: &[Case] = &[
    // A regex-shaped language: the refusal sits at the position a repetition stopped.
    Case {
        name: "refusal_regex_shape",
        with_refusal: "@entry: true\n\
                       pattern := item+ unterminated_class? -> {items: $1}\n\
                       item := class | literal\n\
                       class := \"[\" /[a-z]+/ \"]\"\n\
                       literal := /[a-z]/\n\
                       @refusal: { code: \"class_unterminated\", clause: \"a character class is closed by ]\" }\n\
                       unterminated_class := \"[\" /[a-z]*/\n",
        without_refusal: "@entry: true\n\
                          pattern := item+ -> {items: $1}\n\
                          item := class | literal\n\
                          class := \"[\" /[a-z]+/ \"]\"\n\
                          literal := /[a-z]/\n",
        profile: None,
        inputs: &[
            Input { text: "ab[cd]e", accepted: true, refusal: None },
            Input { text: "ab[cd", accepted: false, refusal: Some(("class_unterminated", 2)) },
            Input { text: "a[", accepted: false, refusal: Some(("class_unterminated", 1)) },
            Input { text: "ab!", accepted: false, refusal: None },
        ],
    },
    // A VHDL-shaped language: the refusal sits in context, inside a rule, as an alternative.
    Case {
        name: "refusal_vhdl_shape",
        with_refusal: "@entry: true\n\
                       design := entity+\n\
                       entity := \"entity\" id \"is\" \"end\" end_tail \";\"\n\
                       @branch_policy: ordered\n\
                       end_tail := \"entity\" id? | id | end_wrong_keyword\n\
                       id := !keyword /[a-z][a-z0-9_]*/\n\
                       keyword := \"entity\" | \"architecture\" | \"is\" | \"end\"\n\
                       @refusal: { code: \"end_keyword_mismatch\", clause: \"IEEE 1076-2019 3.2.1: an entity declaration ends with end entity\" }\n\
                       end_wrong_keyword := \"architecture\" /[a-z]+/?\n",
        without_refusal: "@entry: true\n\
                          design := entity+\n\
                          entity := \"entity\" id \"is\" \"end\" end_tail \";\"\n\
                          @branch_policy: ordered\n\
                          end_tail := \"entity\" id? | id\n\
                          id := !keyword /[a-z][a-z0-9_]*/\n\
                          keyword := \"entity\" | \"architecture\" | \"is\" | \"end\"\n",
        profile: None,
        inputs: &[
            Input { text: "entity a is end entity b;", accepted: true, refusal: None },
            Input { text: "entity a is end a;", accepted: true, refusal: None },
            Input {
                text: "entity a is end architecture b;",
                accepted: false,
                refusal: Some(("end_keyword_mismatch", 15)),
            },
            Input { text: "entity a is end;", accepted: false, refusal: None },
        ],
    },
    // A refusal an edition owns: `@profiles` and `@refusal` on one rule, the selected profile outside it.
    Case {
        name: "refusal_profile_outside",
        with_refusal: "@profiles_declared: true\n@default_profile: old\n@entry: true\n\
                       top := item+ refused_new? -> {items: $1}\n\
                       item := /[a-z]+;/\n\
                       @profiles: [\"new\"]\n\
                       @refusal: { code: \"new_only\", clause: \"this edition's clause\" }\n\
                       refused_new := /[0-9]+/\n\
                       @profiles: [\"old\"]\n\
                       old_marker := \"old\"\n",
        without_refusal: "@profiles_declared: true\n@default_profile: old\n@entry: true\n\
                          top := item+ -> {items: $1}\n\
                          item := /[a-z]+;/\n\
                          @profiles: [\"new\"]\n\
                          new_marker := \"new\"\n\
                          @profiles: [\"old\"]\n\
                          old_marker := \"old\"\n",
        profile: Some("old"),
        inputs: &[
            Input { text: "a;", accepted: true, refusal: None },
            Input { text: "a;42", accepted: false, refusal: None },
        ],
    },
    // The same grammar with the owning profile selected: now the second pass names it.
    Case {
        name: "refusal_profile_inside",
        with_refusal: "@profiles_declared: true\n@default_profile: old\n@entry: true\n\
                       top := item+ refused_new? -> {items: $1}\n\
                       item := /[a-z]+;/\n\
                       @profiles: [\"new\"]\n\
                       @refusal: { code: \"new_only\", clause: \"this edition's clause\" }\n\
                       refused_new := /[0-9]+/\n\
                       @profiles: [\"old\"]\n\
                       old_marker := \"old\"\n",
        without_refusal: "@profiles_declared: true\n@default_profile: old\n@entry: true\n\
                          top := item+ -> {items: $1}\n\
                          item := /[a-z]+;/\n\
                          @profiles: [\"new\"]\n\
                          new_marker := \"new\"\n\
                          @profiles: [\"old\"]\n\
                          old_marker := \"old\"\n",
        profile: Some("new"),
        inputs: &[
            Input { text: "a;", accepted: true, refusal: None },
            Input { text: "a;42", accepted: false, refusal: Some(("new_only", 2)) },
        ],
    },
    // The gate stays closed inside a negative lookahead, where a `@profiles` gate opens (`.46`): the
    // first pass reads `!guarded` as nothing at all.
    Case {
        name: "refusal_negative_lookahead",
        with_refusal: "@profiles_declared: true\n@default_profile: old\n@entry: true\n\
                       top := !guarded /[a-z]+/ -> {word: $2}\n\
                       @profiles: [\"new\"]\n\
                       @refusal: { code: \"guarded_word\", clause: \"not this word\" }\n\
                       guarded := \"bad\"\n\
                       @profiles: [\"old\"]\n\
                       old_marker := \"old\"\n",
        without_refusal: "@profiles_declared: true\n@default_profile: old\n@entry: true\n\
                          top := /[a-z]+/ -> {word: $1}\n\
                          @profiles: [\"new\"]\n\
                          new_marker := \"new\"\n\
                          @profiles: [\"old\"]\n\
                          old_marker := \"old\"\n",
        profile: Some("old"),
        inputs: &[
            Input { text: "bad", accepted: true, refusal: None },
            Input { text: "good", accepted: true, refusal: None },
        ],
    },
];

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
        .join("target/refusal_suite")
        .join(format!("{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the suite's work directory");
    dir
}

fn write_grammar(dir: &Path, stem: &str, body: &str) -> PathBuf {
    let path = dir.join(format!("{stem}.ebnf"));
    std::fs::write(&path, body).expect("write the case's grammar");
    path
}

fn verdict_furthest_ast(outcome: &ParseOutcome) -> (bool, usize, Option<serde_json::Value>) {
    (outcome.accepted, outcome.furthest_position, outcome.ast_json.clone())
}

fn run_case(case: &Case, work: &Path) -> Vec<String> {
    let grammars = work.join("grammars");
    std::fs::create_dir_all(&grammars).expect("create the grammar directory");
    let with = write_grammar(&grammars, case.name, case.with_refusal);
    let without = write_grammar(&grammars, &format!("{}_without", case.name), case.without_refusal);
    let oracle_opts = CompileAndParseOptions {
        ast_pipeline_bin: Some(ast_pipeline_bin()),
        workdir: Some(work.to_path_buf()),
        keep_workdir: true,
        requested_profile: case.profile.map(str::to_string),
        ..Default::default()
    };
    let refusal_opts = CompileAndParseOptions { read_refusal: true, ..oracle_opts.clone() };
    let interp_opts = InterpretOptions {
        profile: case.profile.map(str::to_string),
        ..Default::default()
    };
    let (tree, order, annotations, grammar_name) =
        crate::parse_harness_interpreter::load_normalized_gen_ast_for_interpret(&with)
            .expect("load the grammar for the interpreter");

    let mut failures = Vec::new();
    for input in case.inputs {
        let label = format!("{} {:?}", case.name, input.text);
        let plain = compile_and_parse(&without, input.text, &oracle_opts)
            .unwrap_or_else(|err| panic!("{label}: the grammar without the rules: {err:?}"));
        let generated = compile_and_parse(&with, input.text, &refusal_opts)
            .unwrap_or_else(|err| panic!("{label}: the generated parser: {err:?}"));
        let interpreted = interpret_parse(&with, input.text, &interp_opts)
            .unwrap_or_else(|err| panic!("{label}: the interpreter: {err:?}"));

        if plain.accepted != input.accepted {
            failures.push(format!("{label}: expected accepted={}, read {}", input.accepted, plain.accepted));
        }
        if verdict_furthest_ast(&generated) != verdict_furthest_ast(&plain) {
            failures.push(format!(
                "{label}: the first pass moved on the generated parser: {:?} against {:?}",
                (generated.accepted, generated.furthest_position),
                (plain.accepted, plain.furthest_position)
            ));
        }
        if verdict_furthest_ast(&interpreted) != verdict_furthest_ast(&plain) {
            failures.push(format!(
                "{label}: the first pass moved on the interpreter: {:?} against {:?}",
                (interpreted.accepted, interpreted.furthest_position),
                (plain.accepted, plain.furthest_position)
            ));
        }

        let read = interpret_read_refusal(
            &grammar_name,
            case.profile,
            &tree,
            &order,
            annotations.as_ref(),
            None,
            input.text,
        )
        .unwrap_or_else(|err| panic!("{label}: the interpreter's second pass: {err:?}"));
        if read != generated.refusal {
            failures.push(format!(
                "{label}: the two second passes disagree: interpreter {read:?}, generated {:?}",
                generated.refusal
            ));
        }
        // the second pass is read for a refused input; on an accepted one only the agreement above binds
        let named = generated.refusal.as_ref().map(|hit| (hit.code.as_str(), hit.start));
        if !input.accepted && named != input.refusal {
            failures.push(format!("{label}: expected {:?}, the second pass named {named:?}", input.refusal));
        }
    }
    failures
}

#[test]
fn the_first_pass_cannot_tell_and_the_second_pass_names_the_clause() {
    let work = workdir("cases");
    let run_dir = work.clone();
    let failures = run_on_large_stack(move || {
        CASES.iter().flat_map(|case| run_case(case, &run_dir)).collect::<Vec<_>>()
    });
    let _ = std::fs::remove_dir_all(&work);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What cannot do the directive's job is refused at codegen, by rule name.
#[test]
fn codegen_refuses_a_refusal_rule_that_cannot_do_its_job() {
    let bad: &[(&str, &str, &str)] = &[
        (
            "refusal_on_the_entry",
            "@refusal: { code: \"x\", clause: \"c\" }\n@entry: true\ntop := \"a\"\n",
            "@refusal on the entry rule",
        ),
        (
            "refusal_unreferenced",
            "@entry: true\ntop := \"a\"\n@refusal: { code: \"x\", clause: \"c\" }\nlost := \"b\"\n",
            "nothing references",
        ),
        (
            "refusal_nullable",
            "@entry: true\ntop := \"a\" empty?\n@refusal: { code: \"x\", clause: \"c\" }\nempty := \"b\"?\n",
            "can match nothing",
        ),
        (
            "refusal_longest_match_choice",
            "@entry: true\ntop := \"a\" | named\n@refusal: { code: \"x\", clause: \"c\" }\nnamed := \"b\"\n",
            "without @branch_policy: ordered",
        ),
        (
            "refusal_bad_code",
            "@entry: true\ntop := \"a\" named?\n@refusal: { code: \"Not-Snake\", clause: \"c\" }\nnamed := \"b\"\n",
            "not snake_case",
        ),
        (
            "refusal_no_clause",
            "@entry: true\ntop := \"a\" named?\n@refusal: { code: \"x\" }\nnamed := \"b\"\n",
            "clause is missing",
        ),
    ];
    let work = workdir("refused");
    let grammars = work.join("grammars");
    std::fs::create_dir_all(&grammars).expect("create the grammar directory");
    let opts = CompileAndParseOptions {
        ast_pipeline_bin: Some(ast_pipeline_bin()),
        workdir: Some(work.clone()),
        keep_workdir: true,
        ..Default::default()
    };
    for (stem, body, expected) in bad {
        let path = write_grammar(&grammars, stem, body);
        let err = compile_and_parse(&path, "a", &opts)
            .err()
            .unwrap_or_else(|| panic!("{stem}: codegen accepted it"));
        let text = format!("{err:?}");
        assert!(text.contains(expected), "{stem}: expected {expected:?} in {text}");
    }
    let _ = std::fs::remove_dir_all(&work);
}

/// The rules generation and the certificate leave out: every `@refusal` rule and what only they reach.
#[test]
fn the_refusal_surface_is_what_only_refusal_rules_reach() {
    let work = workdir("surface");
    let path = write_grammar(
        &work,
        "refusal_surface",
        "@entry: true\n\
         top := shared+ refused?\n\
         shared := /[a-z]+/\n\
         @refusal: { code: \"x\", clause: \"c\" }\n\
         refused := \"[\" only_for_refused shared\n\
         only_for_refused := \"!\" deeper\n\
         deeper := /[0-9]/\n",
    );
    let (tree, order, annotations, _) =
        crate::parse_harness_interpreter::load_normalized_gen_ast_for_interpret(&path)
            .expect("load the grammar");
    let surface = crate::ast_pipeline::grammar_wellformedness::refusal_surface_rules(
        &tree,
        &order,
        annotations.as_ref(),
    );
    let mut names: Vec<&str> = surface.iter().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names, ["deeper", "only_for_refused", "refused"]);
    let _ = std::fs::remove_dir_all(&work);
}
