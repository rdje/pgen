//! `SVPP-EXPANSION.9.3`(a)'s two instruments, run by hand (`--ignored`), in-process — no probe
//! build, so the pinned debug probe never moves:
//!
//! - [`measure_corpus`] answers the design's three questions over a file list: (1) what the JSON
//!   carrier can re-emit of a text run, item by item; (2) where the fragment renderer's macro text
//!   differs from the scanner's over every `define`; (3) the cost of a svpp parse in front of every
//!   file. `PGEN_SVPP_MEASURE_LIST` (one path per line), `PGEN_SVPP_MEASURE_PROFILE`
//!   (default `sv_2017`), `PGEN_SVPP_MEASURE_OUT` (the TSV; `<OUT>.defines.tsv` holds every
//!   renderer / scanner disagreement).
//! - [`replay_fixtures`] runs the stage and the tree over the same fixtures under the same
//!   context and classifies each: `same`, `differs:<outputs>`, `deferred:<sub-slice>` (a kind this
//!   sub-slice refuses by name), `tree_refused`, `stage_refused`, `same_refusal`.
//!   `PGEN_SVPP_REPLAY_LIST` (repo-relative paths), `PGEN_SVPP_REPLAY_PROFILE`,
//!   `PGEN_SVPP_REPLAY_OUT`. Since `.9.3`(d) part 3 slice B it also runs the tree under its
//!   whole-rule reading (a conditional parsed as one item, then re-read) and holds it equal to the
//!   single reading in every output of every unit file, or in the refusal: the `tree_readings`
//!   column, `same` or `DIFFER`; `reread` counts the conditionals the single reading still re-read. `PGEN_SVPP_REPLAY_CLOCK=once|whole` instead runs the tree alone
//!   under that reading and prints the summed milliseconds — one binary, two readings.
//!   `PGEN_SVPP_REPLAY_PIECES=speculated` runs the single reading in its other form (a
//!   conditional's optional pieces and keywords taken from the grammar's rules through `speculate`).
//! - [`a_failed_rule_method_and_the_speculative_entry`] (a test, not an instrument) holds where a
//!   generated rule method that fails leaves the parser, and that the parser's `speculate` puts it
//!   back. The single reading of `conditions.rs` was written before `speculate` existed and picks
//!   its rules from the text ahead.
//! - [`the_single_readings_copies_answer_as_the_grammar_does`] (a test) and [`copies_census`] (the
//!   same reading over a file list: `PGEN_SVPP_COPIES_LIST`, `PGEN_SVPP_COPIES_PROFILE`) hold the
//!   single reading's copies of the grammar against the grammar: at every decision of the reader,
//!   what the text ahead predicts beside what the grammar's rule answers through `speculate`
//!   (`SVPP-EXPANSION.9.3`(d) part 3, step 1), and the reader's two forms against each other.
//! - [`clock_entry`] reads the same files through the grammar's two entries in one binary: `file`,
//!   the entry rule once per file, and `items`, `pp_item` driven once per item as the expander's
//!   item loop drives it. `PGEN_SVPP_ENTRY_LIST` (one path per line), `PGEN_SVPP_ENTRY_PROFILE`
//!   (default `sv_2017`), `PGEN_SVPP_ENTRY_MODE=file|items|once|once_speculated`,
//!   `PGEN_SVPP_ENTRY_REPEAT` (default 1). `once` and `once_speculated` are the single reading's
//!   two forms (step 2): a conditional's optional pieces and keywords told from the text ahead, or
//!   taken from the grammar's rules through `speculate`.
//!   One mode per process, so the process's own counters (`/usr/bin/time -l`) belong to that mode.
//!   `PGEN_SVPP_ENTRY_DIGEST=1` also prints a digest of every item's kind and body, so two modes or
//!   two parsers are held to the same values and not only to the same counts; it adds work, so a
//!   clocked run leaves it off.

use super::super::keyword_versions::version_for_profile;
use super::super::preprocessing_service::{Engine, MemoryFileProvider, PreprocessContext, preprocess, preprocess_str};
use super::super::standard_citations::Standard;
use super::super::preprocessor::{
    Lex,
    MARK_OPENS, MARK_PLAIN_QUOTE, MARK_SEAM, closing_mark, macro_text_for_edition, macro_text_kept, mark_role, mark_token_len,
    normalize_macro_body_for_directives, parse_define_directive_joined,
    arg_list_end_with_strings_crossing_lines, parse_directive_line, parse_macro_invocation_arg_ranges,
    strip_line_comments_from_macro_text,
};
use super::conditions::{Pieces, read_items_once, readings};
use super::fragments::{as_array, as_str, field, render_fragments, render_value};
use super::tree::{Item, Lines, join_physical_lines_marked, parse_items, svpp_profile};
use crate::ast_pipeline::{NodeArena, ParseContent, ParseNode, PgenValue, runtime_logger_box};
use crate::generated_parsers::systemverilog_preprocessor::SystemverilogPreprocessorParser;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("rust/ sits in the repo").to_path_buf()
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}

#[test]
#[ignore = "an instrument: PGEN_SVPP_MEASURE_LIST / _PROFILE / _OUT, run by hand under the guard"]
fn measure_corpus() {
    let list = env::var("PGEN_SVPP_MEASURE_LIST").expect("PGEN_SVPP_MEASURE_LIST=<one path per line>");
    let profile = env::var("PGEN_SVPP_MEASURE_PROFILE").unwrap_or_else(|_| "sv_2017".to_string());
    let out = env::var("PGEN_SVPP_MEASURE_OUT").expect("PGEN_SVPP_MEASURE_OUT=<tsv path>");
    let svpp = svpp_profile(Some(&profile)).expect("a svpp profile");
    let lrm_2023 = profile.starts_with("sv_2023");
    let version = version_for_profile(Some(&profile));
    let mut tsv = fs::File::create(&out).expect("create the TSV");
    let mut defines_tsv = fs::File::create(format!("{}.defines.tsv", out)).expect("create the defines TSV");
    writeln!(tsv, "file\tsvpp\tms\titems\truns\truns_exact\truns_terminator_only\truns_other\tdefines\tdefines_equal\tdefines_differ\tdefines_scan_refused\tkinds").unwrap();
    writeln!(defines_tsv, "file\tline\tscanner\trendered").unwrap();
    let (mut files, mut parsed, mut failed, mut undecodable) = (0usize, 0usize, 0usize, 0usize);
    let mut total_ms = 0u128;
    let mut items_total = 0usize;
    let (mut runs, mut runs_exact, mut runs_term, mut runs_other) = (0usize, 0usize, 0usize, 0usize);
    let (mut defs, mut defs_eq, mut defs_ne, mut defs_refused) = (0usize, 0usize, 0usize, 0usize);
    let mut kinds_total: BTreeMap<String, usize> = BTreeMap::new();
    let root = repo_root();
    for path in fs::read_to_string(&list).expect("read the list").lines().filter(|line| !line.trim().is_empty()) {
        files += 1;
        // the list is repo-relative (the lane's `find` output); a test's cwd is `rust/`
        let resolved = if Path::new(path).is_absolute() { PathBuf::from(path) } else { root.join(path) };
        let bytes = match fs::read(&resolved) {
            Ok(bytes) => bytes,
            Err(err) => {
                writeln!(tsv, "{}\tunreadable:{}\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t", path, err).unwrap();
                continue;
            }
        };
        let text = match crate::source_text::decode_source_bytes(bytes) {
            Ok(decoded) => decoded.text,
            Err(_) => {
                undecodable += 1;
                writeln!(tsv, "{}\tundecodable\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t", path).unwrap();
                continue;
            }
        };
        let started = Instant::now();
        let arena = NodeArena::new();
        let items = parse_items(&text, &arena, svpp);
        let ms = started.elapsed().as_millis();
        total_ms += ms;
        let items = match items {
            Ok(items) => items,
            Err(failure) => {
                failed += 1;
                let lines = Lines::new(&text);
                writeln!(
                    tsv,
                    "{}\tfail@{}:{}\t{}\t0\t0\t0\t0\t0\t0\t0\t0\t0\t{}",
                    path,
                    lines.line_of(failure.furthest),
                    lines.column_of(failure.furthest),
                    ms,
                    escape(&failure.message)
                )
                .unwrap();
                continue;
            }
        };
        parsed += 1;
        items_total += items.len();
        let lines = Lines::new(&text);
        let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
        let (mut f_runs, mut f_exact, mut f_term, mut f_other) = (0usize, 0usize, 0usize, 0usize);
        let (mut f_defs, mut f_eq, mut f_ne, mut f_refused) = (0usize, 0usize, 0usize, 0usize);
        for item in &items {
            *kinds.entry(item.kind).or_default() += 1;
            let raw = &text[item.range.clone()];
            match item.kind {
                // question 1 — the carrier's re-emission of a text run
                "non_directive_line" | "blank_line" => {
                    f_runs += 1;
                    let mut rendered = String::new();
                    if let Some(body) = &item.body {
                        // schema 8: a run's `text` + its `end`; a blank line's `text` holds its terminator
                        for key in ["text", "end"] {
                            if let Some(part) = field(body, key) {
                                render_value(part, &mut rendered);
                            }
                        }
                    }
                    if rendered == raw {
                        f_exact += 1;
                    } else if raw.strip_suffix("\r\n").or_else(|| raw.strip_suffix('\n')) == Some(rendered.as_str()) {
                        f_term += 1;
                    } else {
                        f_other += 1;
                    }
                }
                // question 2 — the renderer against the scanner, over every define
                "define" => {
                    f_defs += 1;
                    let (joined, joins) =
                        join_physical_lines_marked(raw.trim_start_matches([' ', '\t']), lrm_2023, Standard::of_profile(Some(&profile)));
                    let line_no = lines.line_of(item.range.start);
                    let Some((_, rest)) = parse_directive_line(&joined) else {
                        f_refused += 1;
                        continue;
                    };
                    let rest_joins = joins.shifted(rest.as_ptr() as usize - joined.as_ptr() as usize);
                    let scanned = match parse_define_directive_joined(rest, &rest_joins, lrm_2023, version) {
                        Ok((_, definition)) => definition.body,
                        Err(_) => {
                            f_refused += 1;
                            continue;
                        }
                    };
                    let fragments = item
                        .body
                        .as_ref()
                        .and_then(|body| field(body, "body"))
                        .and_then(|inner| field(inner, "fragments"))
                        .and_then(as_array)
                        .unwrap_or(&[]);
                    let mut rendered_text = render_fragments(fragments, lrm_2023);
                    // schema 8: the layout after the last fragment sits in the define's `end`, before its terminator
                    if let Some(end) = item.body.as_ref().and_then(|body| field(body, "end")).and_then(as_str) {
                        rendered_text.push_str(end.trim_end_matches(['\r', '\n']));
                    }
                    let rendered = normalize_macro_body_for_directives(
                        &strip_line_comments_from_macro_text(
                            &macro_text_for_edition(rendered_text.trim_start(), lrm_2023),
                            Lex::of(lrm_2023, Standard::of_profile(Some(&profile))),
                        ),
                        Lex::of(lrm_2023, Standard::of_profile(Some(&profile))),
                    );
                    if rendered == scanned {
                        f_eq += 1;
                    } else {
                        f_ne += 1;
                        writeln!(defines_tsv, "{}\t{}\t{}\t{}", path, line_no, escape(&scanned), escape(&rendered)).unwrap();
                    }
                }
                _ => {}
            }
        }
        for (kind, count) in &kinds {
            *kinds_total.entry(kind.to_string()).or_default() += count;
        }
        runs += f_runs;
        runs_exact += f_exact;
        runs_term += f_term;
        runs_other += f_other;
        defs += f_defs;
        defs_eq += f_eq;
        defs_ne += f_ne;
        defs_refused += f_refused;
        let kinds_text = kinds.iter().map(|(kind, count)| format!("{}={}", kind, count)).collect::<Vec<_>>().join(",");
        writeln!(
            tsv,
            "{}\tok\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            path, ms, items.len(), f_runs, f_exact, f_term, f_other, f_defs, f_eq, f_ne, f_refused, kinds_text
        )
        .unwrap();
    }
    let kinds_text = kinds_total.iter().map(|(kind, count)| format!("{}={}", kind, count)).collect::<Vec<_>>().join(",");
    println!(
        "SVPP-EXPANDER-MEASURE profile={} files={} parsed={} failed={} undecodable={} items={} svpp_ms_total={} \
         runs={} runs_exact={} runs_terminator_only={} runs_other={} defines={} defines_equal={} defines_differ={} \
         defines_scan_refused={} kinds={}",
        profile, files, parsed, failed, undecodable, items_total, total_ms, runs, runs_exact, runs_term, runs_other,
        defs, defs_eq, defs_ne, defs_refused, kinds_text
    );
}

#[test]
#[ignore = "an instrument: PGEN_SVPP_REPLAY_LIST / _PROFILE / _OUT, run by hand"]
fn replay_fixtures() {
    let list = env::var("PGEN_SVPP_REPLAY_LIST").expect("PGEN_SVPP_REPLAY_LIST=<repo-relative paths>");
    let profile = env::var("PGEN_SVPP_REPLAY_PROFILE").unwrap_or_else(|_| "sv_2017".to_string());
    let out = env::var("PGEN_SVPP_REPLAY_OUT").expect("PGEN_SVPP_REPLAY_OUT=<tsv path>");
    let root = repo_root();
    let mut tsv = fs::File::create(&out).expect("create the TSV");
    writeln!(tsv, "fixture\tverdict\ttree_readings\treread\tdetail").unwrap();
    let mut verdicts: BTreeMap<String, usize> = BTreeMap::new();
    let clock = env::var("PGEN_SVPP_REPLAY_CLOCK").ok();
    if let Some(reading) = clock.as_deref() {
        assert!(matches!(reading, "once" | "whole"), "PGEN_SVPP_REPLAY_CLOCK=once|whole");
    }
    // the single reading's form (`SVPP-EXPANSION.9.3`(d) part 3, step 3): the whole-rule reading it
    // is held to does not depend on it
    let pieces = match env::var("PGEN_SVPP_REPLAY_PIECES").ok().as_deref() {
        None | Some("predicted") => Pieces::Predicted,
        Some("speculated") => Pieces::Speculated,
        Some(other) => panic!("PGEN_SVPP_REPLAY_PIECES=predicted|speculated, not {other}"),
    };
    readings::set_pieces(pieces);
    let (mut clock_micros, mut clock_rows) = (0u128, 0usize);
    let (mut readings_differ, mut read_once, mut reread_under_once, mut abandoned, mut reread_under_whole) = (0usize, 0u64, 0u64, 0u64, 0u64);
    let to_json = |output: &super::super::preprocessor::PreprocessedOutput| {
        serde_json::to_value(crate::preprocessing_stage::StageOutput::from(output.clone())).unwrap()
    };
    // `.9.3`(d) part 2 — the corpus identity sweep: `PGEN_SVPP_REPLAY_CONTEXT=<tsv>` carries the
    // lane's own per-file context (`stimuli/sv/pipeline_context_args.sh context_args` rendered as
    // `<rel>\t<flag>\t<value>` rows: --unit-file, --include-dir, --symbol, in the lane's order), so
    // the two readers run over every corpus file under the context the lane reads it in; without
    // it a fixture is read from its own directory, as before.
    let context: BTreeMap<String, Vec<(String, String)>> = env::var("PGEN_SVPP_REPLAY_CONTEXT")
        .ok()
        .map(|path| {
            let mut rows: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
            for line in fs::read_to_string(&path).expect("read the context TSV").lines() {
                let mut cols = line.splitn(3, '\t');
                if let (Some(rel), Some(flag), Some(value)) = (cols.next(), cols.next(), cols.next()) {
                    rows.entry(rel.to_string()).or_default().push((flag.to_string(), value.to_string()));
                }
            }
            rows
        })
        .unwrap_or_default();
    for rel in fs::read_to_string(&list).expect("read the list").lines().filter(|line| !line.trim().is_empty()) {
        let path = root.join(rel);
        let dir = path.parent().expect("a parent").to_path_buf();
        let (mut unit, mut include_dirs, mut defines): (Vec<PathBuf>, Vec<PathBuf>, Vec<String>) = (Vec::new(), Vec::new(), Vec::new());
        match context.get(rel) {
            Some(rows) => {
                for (flag, value) in rows {
                    match flag.as_str() {
                        "--unit-file" => unit.push(root.join(value)),
                        "--include-dir" => include_dirs.push(root.join(value)),
                        "--symbol" | "--define" => defines.push(value.clone()),
                        _ => {}
                    }
                }
            }
            None => include_dirs.push(dir.clone()),
        }
        unit.push(path.clone());
        let unit_refs: Vec<&Path> = unit.iter().map(|p| p.as_path()).collect();
        let ctx = |engine| PreprocessContext {
            profile: Some(profile.clone()),
            include_dirs: include_dirs.clone(),
            defines: defines.clone(),
            engine,
            ..PreprocessContext::default()
        };
        if let Some(reading) = clock.as_deref() {
            readings::force_whole_rule(reading == "whole");
            let started = Instant::now();
            let _ = preprocess(&unit_refs, &ctx(Engine::Tree));
            clock_micros += started.elapsed().as_micros();
            readings::force_whole_rule(false);
            clock_rows += 1;
            continue;
        }
        let stage = preprocess(&unit_refs, &ctx(Engine::Stage));
        readings::take();
        let tree = preprocess(&unit_refs, &ctx(Engine::Tree));
        let counts = readings::take();
        read_once += counts[readings::ONCE];
        reread_under_once += counts[readings::REREAD];
        abandoned += counts[readings::ABANDONED];
        readings::force_whole_rule(true);
        let tree_whole = preprocess(&unit_refs, &ctx(Engine::Tree));
        readings::force_whole_rule(false);
        reread_under_whole += readings::take()[readings::REREAD];
        let readings_agree = match (&tree, &tree_whole) {
            (Ok(once), Ok(whole)) => {
                once.len() == whole.len() && once.iter().zip(whole.iter()).all(|(a, b)| to_json(a) == to_json(b))
            }
            (Err(once), Err(whole)) => {
                once.kind == whole.kind && once.code == whole.code && once.message == whole.message
            }
            _ => false,
        };
        if !readings_agree {
            readings_differ += 1;
        }
        let (verdict, detail) = match (&stage, &tree) {
            (Ok(stage), Ok(tree)) => {
                // the file's own output is the unit's last; a predecessor's output differing is a
                // difference of this file's reading too
                let last = stage.len() - 1;
                let (stage, tree) = (to_json(&stage[last]), to_json(&tree[last]));
                let differing: Vec<&str> = ["text", "source_map", "events", "diagnostics", "included_files"]
                    .into_iter()
                    .filter(|key| stage[key] != tree[key])
                    .collect();
                if differing.is_empty() {
                    ("same".to_string(), String::new())
                } else {
                    let detail = if differing.contains(&"text") {
                        let (a, b) = (stage["text"].as_str().unwrap_or(""), tree["text"].as_str().unwrap_or(""));
                        let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
                        format!("text differs at byte {} (stage {} B, tree {} B)", at, a.len(), b.len())
                    } else {
                        format!(
                            "stage {} / tree {} entries",
                            stage[differing[0]].as_array().map(|v| v.len()).unwrap_or(0),
                            tree[differing[0]].as_array().map(|v| v.len()).unwrap_or(0)
                        )
                    };
                    (format!("differs:{}", differing.join("+")), detail)
                }
            }
            (_, Err(tree)) if tree.message.contains("before SVPP-EXPANSION.9.3(") => {
                let slice = tree.message.split("before SVPP-EXPANSION.9.3").nth(1).map(|s| s[..3].to_string()).unwrap_or_default();
                (format!("deferred:{}", slice), escape(&tree.message))
            }
            (Err(stage), Err(tree)) => {
                if stage.kind == tree.kind && stage.message == tree.message {
                    ("same_refusal".to_string(), escape(&tree.message))
                } else {
                    ("differs:refusal".to_string(), format!("stage {} | tree {}", escape(&stage.message), escape(&tree.message)))
                }
            }
            (Ok(_), Err(tree)) => ("tree_refused".to_string(), format!("{}: {}", tree.code, escape(&tree.message))),
            (Err(stage), Ok(_)) => ("stage_refused".to_string(), format!("{}: {}", stage.code, escape(&stage.message))),
        };
        *verdicts.entry(verdict.clone()).or_default() += 1;
        // `reread`: the conditionals of this fixture's unit the single reading still re-read (parsed as one item)
        writeln!(tsv, "{}\t{}\t{}\t{}\t{}", rel, verdict, if readings_agree { "same" } else { "DIFFER" }, counts[readings::REREAD], detail).unwrap();
    }
    if let Some(reading) = clock.as_deref() {
        println!("SVPP-EXPANDER-CLOCK profile={} reading={} fixtures={} tree_ms={}", profile, reading, clock_rows, clock_micros / 1000);
        return;
    }
    let summary = verdicts.iter().map(|(verdict, count)| format!("{}={}", verdict, count)).collect::<Vec<_>>().join(" ");
    println!("SVPP-EXPANDER-REPLAY profile={} fixtures={} {}", profile, verdicts.values().sum::<usize>(), summary);
    println!(
        "SVPP-EXPANDER-READINGS profile={} tree_readings_differ={} conditionals_read_once={} reread_under_the_single_reading={} \
         texts_abandoned={} reread_under_the_whole_rule_reading={} pieces={}",
        profile,
        readings_differ,
        read_once,
        reread_under_once,
        abandoned,
        reread_under_whole,
        if pieces == Pieces::Speculated { "speculated" } else { "predicted" }
    );
    readings::set_pieces(Pieces::Predicted);
}

/// What a generated rule method leaves behind when it fails, and what the parser's `speculate`
/// leaves (`ENGINE-UNIVERSAL-SERVICES.121` L5), on this family's own grammar. `conditional_tail :=
/// inline_trivia line_comment` on three spaces and a newline consumes the spaces and then fails.
/// Called directly, it leaves the cursor at byte 3 and the `newline` read next spans 3..4. Called
/// through `speculate`, the cursor is back at byte 0 and the `newline` spans 0..4, on the protocol
/// graph and under the fused twin alike. The engine's own suite is
/// `parse_harness_driven_entry_suite`, on three grammars that are not this one.
#[test]
fn a_failed_rule_method_and_the_speculative_entry() {
    let text = "   \nx\n";
    let span = |node: ParseNode<'_>| (node.span.start as usize, node.span.end as usize);
    for bare in [false, true] {
        let arena = NodeArena::new();
        let fresh = || {
            let mut parser = SystemverilogPreprocessorParser::new(text, &arena, runtime_logger_box("svpp.harness"));
            parser.set_grammar_profile(Some("sv_2017"));
            if bare {
                parser.enter_bare_parse();
            }
            parser
        };

        let mut direct = fresh();
        let direct_error = direct.parse_conditional_tail().expect_err("three spaces are no conditional tail");
        assert_eq!(direct.position(), 3, "bare={bare}: a rule method that fails leaves the cursor where it stopped");
        assert_eq!(direct.parse_newline().map(span), Ok((3, 4)), "bare={bare}: the next rule reads from there");

        let mut speculative = fresh();
        let error = speculative
            .speculate(|parser| parser.parse_conditional_tail())
            .expect_err("three spaces are no conditional tail");
        assert_eq!(error, direct_error, "bare={bare}: the speculative entry returns the rule's own error");
        assert_eq!(speculative.position(), 0, "bare={bare}: a failed speculative entry puts the cursor back");
        assert_eq!(
            speculative.speculate(|parser| parser.parse_newline()).map(span),
            Ok((0, 4)),
            "bare={bare}: the next rule reads the whole line"
        );
        assert_eq!(speculative.position(), 4, "bare={bare}: a speculative entry that matches keeps what it read");
    }
}

/// Which of the grammar's forms of a list a [`pairs_differential`] run drives.
#[derive(Clone, Copy, Debug, PartialEq)]
enum PairsForm {
    /// `macro_usage_arguments`: a usage's list on one line (`` `include ``, `` `line ``, and a
    /// directive's parameter under the 1800-2023 profiles)
    ListOnOneLine,
    /// `macro_usage_arguments_lines`: a directive's parameter under `verilog_2005` and `sv_2017`
    ListAcrossLines,
    /// `formals_open macro_formal_list formal_rparen` on `(a = <string>`: one formal and its default
    Default,
}

/// The counts of one [`pairs_differential`] run.
#[derive(Debug, Default, PartialEq)]
struct PairsCount {
    strings: usize,
    /// a comma outside every pair starts a second formal, whose name is another question (defaults only)
    second_formal_skipped: usize,
    grammar_closes_scanner_does_not: usize,
    scanner_closes_grammar_does_not: usize,
    both_close_elsewhere: usize,
    /// the differing strings by what they hold: a quote, a `/*`, a `//`, a backslash, or none of these
    classes: BTreeMap<&'static str, usize>,
    first: Vec<String>,
}

impl PairsCount {
    fn differ(&self) -> usize {
        self.grammar_closes_scanner_does_not + self.scanner_closes_grammar_does_not + self.both_close_elsewhere
    }
}

/// §22.5.1's matched pairs have two implementations in this family: the service's scanner
/// (`scan_macro_invocation_arg_list`, one stack of openers) and the grammar's list and default
/// rules. This reads every string of up to `max_len` characters of `alphabet` after a list's `(`
/// with both, and counts where they close the list at different bytes or only one closes it. The
/// grammar's rule runs through the parser's `speculate`, on a fresh parser per string.
fn pairs_differential(form: PairsForm, profile: &str, bare: bool, alphabet: &[u8], max_len: usize) -> PairsCount {
    let mut count = PairsCount::default();
    let mut word: Vec<u8> = Vec::new();
    let mut digits = vec![0usize; 1];
    loop {
        word.clear();
        word.extend(digits.iter().map(|&d| alphabet[d]));
        let text = match form {
            PairsForm::Default => format!("(a = {}", std::str::from_utf8(&word).unwrap()),
            _ => format!("({}", std::str::from_utf8(&word).unwrap()),
        };
        match pairs_read(form, profile, bare, &text) {
            None => count.second_formal_skipped += 1,
            Some((grammar, scanner)) => {
                count.strings += 1;
                if grammar != scanner {
                    match (grammar, scanner) {
                        (Some(_), None) => count.grammar_closes_scanner_does_not += 1,
                        (None, Some(_)) => count.scanner_closes_grammar_does_not += 1,
                        _ => count.both_close_elsewhere += 1,
                    }
                    let class = if word.contains(&b'"') {
                        "holds_a_quote"
                    } else if word.windows(2).any(|pair| pair == b"/*") {
                        "holds_a_block_comment_opener"
                    } else if word.windows(2).any(|pair| pair == b"//") {
                        "holds_a_line_comment_opener"
                    } else if word.contains(&b'\\') {
                        "holds_a_backslash"
                    } else {
                        "pairs_only"
                    };
                    let seen = count.classes.entry(class).or_default();
                    *seen += 1;
                    if *seen <= 3 {
                        count.first.push(format!("{class} {text:?}: grammar {grammar:?}, scanner {scanner:?}"));
                    }
                }
            }
        }
        // the next string: count up in base `alphabet.len()`, then one character longer
        let mut i = digits.len();
        loop {
            if i == 0 {
                if digits.len() == max_len {
                    return count;
                }
                digits = vec![0; digits.len() + 1];
                break;
            }
            i -= 1;
            digits[i] += 1;
            if digits[i] < alphabet.len() {
                break;
            }
            digits[i] = 0;
        }
    }
}

/// One text, from its list's `(`: the byte the grammar's rule closes the list at and the byte the
/// scanner does, `None` for a list left open. The whole answer is `None` for a default whose text
/// holds a comma outside every pair: that comma starts a second formal, whose name is another question.
fn pairs_read(form: PairsForm, profile: &str, bare: bool, text: &str) -> Option<(Option<usize>, Option<usize>)> {
    // The one-line form is a directive's parameter, which the service reads on its line (`` `include ``
    // and `` `line `` in every edition, every directive under 1800-2023 §22.2): the scanner gets the
    // text up to its first line end, as it does there. The grammar's rule gets the whole text.
    let scanner_text = match form {
        PairsForm::ListOnOneLine => &text[..text.find(['\n', '\r']).unwrap_or(text.len())],
        _ => text,
    };
    let scanned = parse_macro_invocation_arg_ranges(scanner_text, 0, Standard::of_profile(Some(profile)));
    if form == PairsForm::Default && matches!(&scanned, Some((ranges, _)) if ranges.len() != 1) {
        return None;
    }
    let arena = NodeArena::new();
    let mut parser = SystemverilogPreprocessorParser::new(text, &arena, runtime_logger_box("svpp.harness"));
    parser.set_grammar_profile(Some(profile));
    if bare {
        parser.enter_bare_parse();
    }
    let read = match form {
        PairsForm::ListOnOneLine => parser.speculate(|parser| parser.parse_macro_usage_arguments()).is_ok(),
        PairsForm::ListAcrossLines => parser.speculate(|parser| parser.parse_macro_usage_arguments_lines()).is_ok(),
        PairsForm::Default => parser
            .speculate(|parser| {
                parser.parse_formals_open()?;
                parser.parse_macro_formal_list()?;
                parser.parse_formal_rparen()
            })
            .is_ok(),
    };
    Some((read.then(|| parser.position()), scanned.map(|(_, next)| next)))
}

/// `SV-CORPUS-GRAD.13c.2v.46` and `.13c.2v.47`: the grammar and the scanner close every short list
/// and every short default at the same byte. RED on svpp `1.0.18` in three ways. Its grammar read an
/// opening bracket or brace that nothing closes as a character (3,978 of the 37,448 one-line lists
/// over the pairs alphabet, 318 of the 4,501 defaults). In a default it read a quote that no string
/// closes, and a slash that opens a comment, as characters (528 of 40,829 over the wide alphabet). And
/// where a list may cross lines, its string stopped at a backslash before a line end while the
/// scanner's string continued (the written cases below). The pairs alphabet is the three pairs, a
/// comma and a letter; the wide one adds a quote, a backslash, a slash, a star and a space; the form
/// that may cross lines gets a newline with both. Since release `1.0.20` (`.13c.2v.48`) a quote and
/// a newline stand together: through `1.0.19` the scanner's string crossed a bare line end, which
/// the standard's does not (59 of 1,118,480 strings of up to five characters). The quotes alphabet
/// reaches three quotation marks in a row, which 1800-2023 reads as a triple-quoted string and the
/// older editions as two strings. The one-line form is read with a newline in the alphabet too:
/// the scanner then gets the text up to its first line end, which is what the service gives it for
/// a directive's parameter, so a list that only a later line closes is open for both (the first
/// candidate of `1.0.20` let a triple-quoted string cross a line there, and only the two readers
/// run side by side showed it). Outside this test: a newline in a default, where a define's own
/// line discipline decides and not the pairs.
#[test]
fn the_grammar_and_the_scanner_close_a_list_at_the_same_byte() {
    const PAIRS: &[u8] = b"()[]{},a";
    const PAIRS_AND_NEWLINE: &[u8] = b"()[]{},a\n";
    const WIDE: &[u8] = b"()[]{},a\"\\/* ";
    const WIDE_AND_NEWLINE: &[u8] = b"()[]{},a\"\\/* \n";
    const QUOTES: &[u8] = b"()\",a";
    const QUOTES_AND_NEWLINE: &[u8] = b"()\",a\n";
    // three symbols, so that nine of them are read: a triple-quoted string that holds a line end and
    // is followed by the list's `)` takes eight
    const QUOTE_NEWLINE_CLOSER: &[u8] = b"\"\n)";
    let runs: [(PairsForm, &str, bool, &[u8], usize); 22] = [
        (PairsForm::ListOnOneLine, "sv_2023", false, QUOTE_NEWLINE_CLOSER, 9),
        (PairsForm::ListOnOneLine, "sv_2017", false, QUOTE_NEWLINE_CLOSER, 9),
        (PairsForm::ListOnOneLine, "sv_2023", false, WIDE_AND_NEWLINE, 4),
        (PairsForm::ListOnOneLine, "sv_2017", false, WIDE_AND_NEWLINE, 4),
        (PairsForm::ListOnOneLine, "sv_2023", false, QUOTES_AND_NEWLINE, 6),
        (PairsForm::ListOnOneLine, "sv_2017", false, QUOTES_AND_NEWLINE, 6),
        (PairsForm::ListOnOneLine, "sv_2023", false, PAIRS, 5),
        (PairsForm::ListOnOneLine, "sv_2023", false, WIDE, 4),
        (PairsForm::ListOnOneLine, "sv_2017", false, PAIRS, 4),
        (PairsForm::ListOnOneLine, "sv_2023", true, PAIRS, 4),
        (PairsForm::ListAcrossLines, "sv_2017", false, PAIRS_AND_NEWLINE, 4),
        (PairsForm::ListAcrossLines, "sv_2017", false, WIDE_AND_NEWLINE, 4),
        (PairsForm::ListAcrossLines, "verilog_2005", false, WIDE_AND_NEWLINE, 3),
        (PairsForm::ListOnOneLine, "sv_2023", false, QUOTES, 7),
        (PairsForm::ListOnOneLine, "sv_2017", false, QUOTES, 7),
        (PairsForm::ListAcrossLines, "verilog_2005", false, PAIRS_AND_NEWLINE, 4),
        (PairsForm::Default, "sv_2017", false, PAIRS, 4),
        (PairsForm::Default, "sv_2017", false, WIDE, 4),
        (PairsForm::Default, "sv_2023", false, WIDE, 4),
        (PairsForm::Default, "sv_2017", true, PAIRS, 3),
        (PairsForm::Default, "sv_2023", false, QUOTES, 6),
        (PairsForm::Default, "sv_2017", false, QUOTES, 6),
    ];
    let mut failed = Vec::new();
    for (form, profile, bare, alphabet, max_len) in runs {
        let count = pairs_differential(form, profile, bare, alphabet, max_len);
        println!(
            "SVPP-PAIRS-DIFFERENTIAL: form={form:?} profile={profile} bare={bare} alphabet={:?} strings_up_to={max_len} strings={} \
             second_formal_skipped={} differ={} grammar_closes_scanner_does_not={} scanner_closes_grammar_does_not={} both_close_elsewhere={}",
            std::str::from_utf8(alphabet).unwrap(),
            count.strings,
            count.second_formal_skipped,
            count.differ(),
            count.grammar_closes_scanner_does_not,
            count.scanner_closes_grammar_does_not,
            count.both_close_elsewhere
        );
        if count.differ() != 0 {
            failed.push(format!("{form:?} {profile} bare={bare}: {} differ, {:?}, first {:?}", count.differ(), count.classes, count.first));
        }
    }
    // Written cases, longer than the enumeration reaches: `true` for a list both close at the text's last byte,
    // `false` for one both leave open.
    let written: [(PairsForm, &str, &str, bool); 20] = [
        // a string that continues onto the next line after a backslash (1800-2017 §5.9)
        (PairsForm::ListAcrossLines, "sv_2017", "(\"a\\\n b\")", true),
        (PairsForm::ListAcrossLines, "verilog_2005", "(\"a\\\n b\", [\")\\\n\"])", true),
        // and one that meets a bare line end: no string, and no later quote closes it (`.13c.2v.48`)
        (PairsForm::ListAcrossLines, "sv_2017", "(\"a\n b\")", false),
        (PairsForm::ListAcrossLines, "verilog_2005", "(\"a\r\n b\")", false),
        (PairsForm::ListAcrossLines, "sv_2017", "(\"\"\"a\n b\"\"\")", false),
        // 1800-2023's triple-quoted string: one lexeme, a quote inside it included. A line end inside it
        // leaves a directive's parameter list open: the directive is one line (§22.2)
        (PairsForm::ListOnOneLine, "sv_2023", "(\"\"\"a)\"b\"\"\")", true),
        (PairsForm::ListOnOneLine, "sv_2023", "(\"\"\"a\n)\"\"\", 1)", false),
        (PairsForm::ListOnOneLine, "sv_2023", "(\"\"\"a\")", false),
        // the same characters under 1800-2017: an empty string, then the string "a"
        (PairsForm::ListOnOneLine, "sv_2017", "(\"\"\"a\")", true),
        (PairsForm::ListOnOneLine, "sv_2017", "(\"\"\"a)\"b\"\"\")", false),
        // a delimiter inside a string, a comment or an escaped identifier delimits nothing
        (PairsForm::ListOnOneLine, "sv_2023", "(\")\", [\")\"])", true),
        (PairsForm::ListOnOneLine, "sv_2017", "(/* ) */ a)", true),
        (PairsForm::ListOnOneLine, "sv_2023", "(\\x) )", true),
        (PairsForm::ListAcrossLines, "sv_2017", "(a // )\n)", true),
        // an opener that nothing closes keeps the list open, whatever kind it is
        (PairsForm::ListOnOneLine, "sv_2023", "(x[1,(])", false),
        (PairsForm::Default, "sv_2017", "(a = f(x[1,(]))", false),
        (PairsForm::Default, "sv_2017", "(a = \"x)", false),
        (PairsForm::Default, "sv_2023", "(a = 1 /* c)", false),
        (PairsForm::Default, "sv_2017", "(a = 1 // c)", false),
        // a slash that opens no comment is a character
        (PairsForm::Default, "sv_2017", "(a = 1 / 2)", true),
    ];
    for (form, profile, text, closes) in written {
        let close = closes.then_some(text.len());
        let (grammar, scanner) = pairs_read(form, profile, false, text).expect("one formal");
        if grammar != close || scanner != close {
            failed.push(format!("{form:?} {profile} {text:?}: grammar {grammar:?}, scanner {scanner:?}, expected {close:?}"));
        }
    }
    assert!(failed.is_empty(), "the grammar and the scanner part: {failed:#?}");
}

/// [`pairs_differential`] as an instrument, for an alphabet and a length the standing test does not
/// hold: `PGEN_SVPP_PAIRS_FORM=one_line|lines|default`, `PGEN_SVPP_PAIRS_PROFILE` (default
/// `sv_2017`), `PGEN_SVPP_PAIRS_ALPHABET` (the characters; `\n` is written as the two characters
/// backslash and `n`, a backslash as two backslashes), `PGEN_SVPP_PAIRS_LEN` (default 3),
/// `PGEN_SVPP_PAIRS_BARE=1`. It prints one `SVPP-PAIRS-CENSUS:` line and the first differences.
#[test]
#[ignore = "an instrument: PGEN_SVPP_PAIRS_FORM / _PROFILE / _ALPHABET / _LEN / _BARE, run by hand"]
fn pairs_census() {
    let form = match env::var("PGEN_SVPP_PAIRS_FORM").expect("PGEN_SVPP_PAIRS_FORM=one_line|lines|default").as_str() {
        "one_line" => PairsForm::ListOnOneLine,
        "lines" => PairsForm::ListAcrossLines,
        "default" => PairsForm::Default,
        other => panic!("PGEN_SVPP_PAIRS_FORM={other}: one_line|lines|default"),
    };
    let profile = env::var("PGEN_SVPP_PAIRS_PROFILE").unwrap_or_else(|_| "sv_2017".to_string());
    let written = env::var("PGEN_SVPP_PAIRS_ALPHABET").expect("PGEN_SVPP_PAIRS_ALPHABET=<characters>");
    let alphabet = written.replace("\\n", "\n").replace("\\\\", "\\").into_bytes();
    let max_len: usize = env::var("PGEN_SVPP_PAIRS_LEN").ok().and_then(|n| n.parse().ok()).unwrap_or(3);
    let bare = env::var("PGEN_SVPP_PAIRS_BARE").is_ok();
    let count = pairs_differential(form, &profile, bare, &alphabet, max_len);
    println!(
        "SVPP-PAIRS-CENSUS: form={form:?} profile={profile} bare={bare} alphabet={:?} strings_up_to={max_len} strings={} \
         second_formal_skipped={} differ={} grammar_closes_scanner_does_not={} scanner_closes_grammar_does_not={} both_close_elsewhere={}",
        String::from_utf8_lossy(&alphabet),
        count.strings,
        count.second_formal_skipped,
        count.differ(),
        count.grammar_closes_scanner_does_not,
        count.scanner_closes_grammar_does_not,
        count.both_close_elsewhere
    );
    println!("   classes of the differing strings: {:?}", count.classes);
    for line in &count.first {
        println!("   {line}");
    }
}

/// `SV-CORPUS-GRAD.13c.2v.48`: does any corpus text hold a list the scanner closed only because its
/// quote state crossed a line end? Over a file list (`PGEN_SVPP_PAIRS_LIST`, one path per line) and
/// under a profile (`PGEN_SVPP_PAIRS_PROFILE`, default `sv_2017`): at every `(` that follows a
/// backtick word, or the name of a `` `define ``, the list's end as the scanner read it through
/// service `1.1.0` beside its end now, where a string stays on its line and 1800-2023 has the
/// triple-quoted string. The sites are found in the raw text, so a `(` inside a comment or an
/// inactive branch counts too: the census can read more sites than the service ever scans, never
/// fewer. It prints one `SVPP-STRING-LINE-END-CENSUS:` line and the first sites that moved.
#[test]
#[ignore = "an instrument: PGEN_SVPP_PAIRS_LIST, run by hand"]
fn string_line_end_census() {
    let list = env::var("PGEN_SVPP_PAIRS_LIST").expect("PGEN_SVPP_PAIRS_LIST=<one path per line>");
    let profile = env::var("PGEN_SVPP_PAIRS_PROFILE").unwrap_or_else(|_| "sv_2017".to_string());
    let standard = Standard::of_profile(Some(&profile));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let (mut files, mut unread, mut sites, mut moved) = (0usize, 0usize, 0usize, 0usize);
    let mut first = Vec::new();
    for rel in fs::read_to_string(&list).expect("the list").lines().filter(|line| !line.trim().is_empty()) {
        let Ok(raw) = fs::read(root.join(rel.trim())) else {
            unread += 1;
            continue;
        };
        files += 1;
        let text = String::from_utf8_lossy(&raw);
        let bytes = text.as_bytes();
        for at in 0..bytes.len() {
            if bytes[at] != b'(' {
                continue;
            }
            // the word before the `(`, white space between them allowed for a usage
            let mut end = at;
            while end > 0 && (bytes[end - 1] == b' ' || bytes[end - 1] == b'\t') {
                end -= 1;
            }
            let mut start = end;
            while start > 0 && is_word(bytes[start - 1]) {
                start -= 1;
            }
            if start == end {
                continue;
            }
            let usage = start > 0 && bytes[start - 1] == b'`';
            let define = end == at && text[..start].trim_end_matches([' ', '\t']).ends_with("`define");
            if !usage && !define {
                continue;
            }
            sites += 1;
            let before = arg_list_end_with_strings_crossing_lines(&text, at);
            let now = parse_macro_invocation_arg_ranges(&text, at, standard).map(|(_, next)| next);
            if before != now {
                moved += 1;
                if first.len() < 12 {
                    let line = 1 + bytes[..at].iter().filter(|&&b| b == b'\n').count();
                    first.push(format!("{rel}:{line}: closed at {before:?} through service 1.1.0, {now:?} now"));
                }
            }
        }
    }
    println!("SVPP-STRING-LINE-END-CENSUS: profile={profile} files={files} unread={unread} sites={sites} moved={moved}");
    for line in &first {
        println!("   {line}");
    }
}

/// What it costs a consumer to enter the grammar one item at a time
/// (`ENGINE-UNIVERSAL-SERVICES.121` L5). Both modes read the same bytes under the same profile and
/// the same bare-parse predicate: `file` calls the entry rule once, `items` calls `pp_item` once
/// per item ([`parse_items`], the expander's own loop). A file counts as `tiled` when the reading
/// covers every byte; the item counts of the two modes are printed so a run that tiled the files
/// differently is seen. The time is the parse alone; reading the file and the arena are outside it.
/// With `PGEN_SVPP_ENTRY_DIGEST` set, each item's kind and body are folded into one FNV-1a digest
/// (the body through its `Debug` rendering), the same way in both modes.
#[test]
#[ignore = "an instrument: PGEN_SVPP_ENTRY_LIST / _PROFILE / _MODE / _REPEAT, run by hand"]
fn clock_entry() {
    let list = env::var("PGEN_SVPP_ENTRY_LIST").expect("PGEN_SVPP_ENTRY_LIST=<one path per line>");
    let profile = env::var("PGEN_SVPP_ENTRY_PROFILE").unwrap_or_else(|_| "sv_2017".to_string());
    let mode = env::var("PGEN_SVPP_ENTRY_MODE").expect("PGEN_SVPP_ENTRY_MODE=file|items");
    assert!(
        matches!(mode.as_str(), "file" | "items" | "once" | "once_speculated"),
        "PGEN_SVPP_ENTRY_MODE=file|items|once|once_speculated"
    );
    readings::set_pieces(if mode == "once_speculated" { Pieces::Speculated } else { Pieces::Predicted });
    let mut item_digest = FNV_OFFSET;
    let mut abandoned = 0usize;
    let repeat: usize = env::var("PGEN_SVPP_ENTRY_REPEAT").ok().map(|n| n.parse().expect("a count")).unwrap_or(1);
    let svpp = svpp_profile(Some(&profile)).expect("a svpp profile");
    let root = repo_root();
    let mut texts: Vec<String> = Vec::new();
    let mut unread = 0usize;
    for path in fs::read_to_string(&list).expect("read the list").lines().filter(|line| !line.trim().is_empty()) {
        let resolved = if Path::new(path).is_absolute() { PathBuf::from(path) } else { root.join(path) };
        match fs::read(&resolved).ok().and_then(|bytes| crate::source_text::decode_source_bytes(bytes).ok()) {
            Some(decoded) => texts.push(decoded.text),
            None => unread += 1,
        }
    }
    let digest_on = env::var("PGEN_SVPP_ENTRY_DIGEST").is_ok();
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    let mut fold = |kind: &str, body: Option<&PgenValue>| {
        for byte in format!("{}|{:?}\n", kind, body).bytes() {
            digest = (digest ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    let (mut tiled, mut not_tiled, mut items, mut bytes, mut micros) = (0usize, 0usize, 0usize, 0usize, 0u128);
    for _ in 0..repeat {
        for text in &texts {
            bytes += text.len();
            let arena = NodeArena::new();
            let started = Instant::now();
            let read = if mode == "file" {
                let mut parser = SystemverilogPreprocessorParser::new(text, &arena, runtime_logger_box("svpp.harness"));
                parser.set_grammar_profile(Some(svpp));
                parser.parse().ok().filter(|node| node.span.end as usize == text.len()).and_then(|node| match &node.content {
                    ParseContent::Shaped(value) => field(value, "items").and_then(as_array).map(|items| {
                        if digest_on {
                            for item in items {
                                fold(field(item, "kind").and_then(as_str).unwrap_or(""), field(item, "body"));
                            }
                        }
                        items.len()
                    }),
                    _ => None,
                })
            } else if mode == "items" {
                parse_items(text, &arena, svpp).ok().map(|items| {
                    if digest_on {
                        for item in &items {
                            fold(item.kind, item.body.as_ref());
                        }
                    }
                    items.len()
                })
            } else {
                // the expander's own order: the single reading, then the whole-rule reading of a
                // text the single reading gave up on
                let once = read_items_once(text, &arena, svpp);
                abandoned += usize::from(once.is_none());
                once.or_else(|| parse_items(text, &arena, svpp).ok()).map(|items| {
                    if digest_on {
                        fold_items(&mut item_digest, &items);
                    }
                    items.len()
                })
            };
            micros += started.elapsed().as_micros();
            match read {
                Some(count) => {
                    tiled += 1;
                    items += count;
                }
                None => not_tiled += 1,
            }
        }
    }
    readings::set_pieces(Pieces::Predicted);
    if mode.starts_with("once") {
        digest = item_digest;
    }
    println!(
        "SVPP-ENTRY-CLOCK profile={} mode={} files={} unread={} repeat={} tiled={} not_tiled={} items={} bytes={} parse_ms={} digest={} abandoned={}",
        profile,
        mode,
        texts.len(),
        unread,
        repeat,
        tiled,
        not_tiled,
        items,
        bytes,
        micros / 1000,
        if digest_on { format!("{:016x}", digest) } else { "off".to_string() },
        abandoned
    );
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

fn fold_text(digest: &mut u64, text: &str) {
    for byte in text.bytes() {
        *digest = (*digest ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// Every item's range, kind and body, and a conditional's branches (keyword, directive line,
/// condition, items) and `` `endif `` line, folded into one FNV-1a digest.
fn fold_items(digest: &mut u64, items: &[Item<'_>]) {
    for item in items {
        fold_text(digest, &format!("{:?}|{}|{:?}\n", item.range, item.kind, item.body));
        if let Some(conditional) = &item.conditional {
            for branch in &conditional.branches {
                fold_text(digest, &format!("branch {:?}|{:?}|{}|{:?}\n", branch.keyword, branch.head, branch.kw_end, branch.condition));
                fold_items(digest, &branch.items);
            }
            fold_text(digest, &format!("endif {:?}\n", conditional.endif));
        }
    }
}

/// What one run of the copies' census read over a set of texts.
#[derive(Default)]
struct CopiesRun {
    texts: usize,
    /// texts the single reading tiled, and texts it gave up on (the whole-rule reading takes them)
    read_once: usize,
    abandoned: usize,
    census: readings::CopyCensus,
    /// texts whose items the reader's two forms read differently: only the prediction gave up
    /// (the whole-rule reading takes the text, so nothing is read wrongly), only the speculative
    /// form gave up, or both tiled the text and hold different items (a disagreement that passed
    /// unseen)
    forms_differ: usize,
    only_the_prediction_gave_up: usize,
    only_the_speculative_form_gave_up: usize,
    both_tiled_and_differ: usize,
    first: Vec<String>,
}

impl CopiesRun {
    /// One text under a svpp profile: the prediction with the census on, then the speculative
    /// form, and the two readings' items held equal.
    fn read(&mut self, name: &str, text: &str, svpp: &str) {
        self.texts += 1;
        let digest_of = |items: Option<Vec<Item<'_>>>| {
            items.map(|items| {
                let mut digest = FNV_OFFSET;
                fold_items(&mut digest, &items);
                (items.len(), digest)
            })
        };
        let arena = NodeArena::new();
        readings::set_pieces(Pieces::Predicted);
        readings::census_begin();
        let predicted = digest_of(read_items_once(text, &arena, svpp));
        let census = readings::census_end();
        for which in 0..3 {
            self.census.decisions[which] += census.decisions[which];
            self.census.differ[which] += census.differ[which];
        }
        for line in census.first {
            if self.first.len() < 16 {
                self.first.push(format!("{name}: {line}"));
            }
        }
        let arena = NodeArena::new();
        readings::set_pieces(Pieces::Speculated);
        let speculated = digest_of(read_items_once(text, &arena, svpp));
        readings::set_pieces(Pieces::Predicted);
        match predicted {
            Some(_) => self.read_once += 1,
            None => self.abandoned += 1,
        }
        if predicted != speculated {
            self.forms_differ += 1;
            match (predicted.is_some(), speculated.is_some()) {
                (false, _) => self.only_the_prediction_gave_up += 1,
                (true, false) => self.only_the_speculative_form_gave_up += 1,
                (true, true) => self.both_tiled_and_differ += 1,
            }
            if self.first.len() < 16 {
                self.first.push(format!(
                    "{name}: the forms differ: predicted {:?}, through speculate {:?}",
                    predicted.map(|(items, _)| items),
                    speculated.map(|(items, _)| items)
                ));
            }
        }
    }

    fn line(&self, what: &str, profile: &str) -> String {
        format!(
            "SVPP-COPIES-CENSUS: {what} profile={profile} texts={} read_once={} abandoned={} keyword={} keyword_differ={} \
             tail={} tail_differ={} line_end={} line_end_differ={} forms_differ={} only_the_prediction_gave_up={} \
             only_the_speculative_form_gave_up={} both_tiled_and_differ={}",
            self.texts,
            self.read_once,
            self.abandoned,
            self.census.decisions[readings::KEYWORD],
            self.census.differ[readings::KEYWORD],
            self.census.decisions[readings::TAIL],
            self.census.differ[readings::TAIL],
            self.census.decisions[readings::LINE_END],
            self.census.differ[readings::LINE_END],
            self.forms_differ,
            self.only_the_prediction_gave_up,
            self.only_the_speculative_form_gave_up,
            self.both_tiled_and_differ
        )
    }

    fn clean(&self) -> bool {
        self.census.differ == [0, 0, 0] && self.forms_differ == 0
    }
}

/// Every string over `alphabet` up to `max` symbols, shortest first.
fn strings_over(alphabet: &[&str], max: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = vec![String::new()];
    for _ in 0..max {
        let mut next = Vec::with_capacity(last.len() * alphabet.len());
        for prefix in &last {
            for symbol in alphabet {
                next.push(format!("{prefix}{symbol}"));
            }
        }
        all.extend(next.iter().cloned());
        last = next;
    }
    all
}

/// The written edges of the single reading's four copies: how a keyword token ends (`\b` in the
/// grammar, a character test in the reader), what inline trivia is, what opens a tail, how a line
/// ends.
const COPIES_EDGES: [&str; 24] = [
    "`ifdef A\n`endif\n",
    "`ifdef A // t\n`else // u\n`endif // v\n",
    "`ifdef A\r\n`elsif B\r\n`else\r\n`endif\r\n",
    "`ifdef A\r`endif\n",
    "`ifdef A /* c */ // tail\n /* c */ `endif /* d */ // t\n",
    "`ifdef A //\n`endif //",
    "`ifdef A\n\t `else\n`endif\x0c\n",
    "`ifdef A\n`endif/**/x\n",
    "`ifdef A\n`elsif B/**/\n`endif\n",
    "`ifdef A\n`ifdefx\n`endif\n",
    "`ifdef A\n`endif_\n`endif\n",
    "`ifdef A\n`endif$\n`endif\n",
    "`ifdef A /*/ x\n`endif\n",
    "`ifdef A /*/ */ // t\r\n`endif\r\n",
    "`ifdef A /* open\n`endif\n",
    "`ifdef A/* a */ /* b */\n`endif",
    "`ifdef A // t\u{2028}x\n`endif\n",
    "`ifdef A\n`ifndef B\n`else\n`endif\n`elsif C\n`endif\n",
    // a word character outside ASCII after a keyword
    "`ifdef A\n`endif\u{e9}\n`endif\n",
    "`ifdef A\n`endif\u{301}\n`endif\n",
    "`ifdef A\n`endif\u{b2}\n`endif\n",
    "`ifdef A\n`else\u{200d}\n`endif\n",
    "`ifdef A\n`endif\u{203f}x\n`endif\n",
    "`ifdef A\n`elsif\u{2160} B\n`endif\n",
];

/// The written edges, then every string of up to four symbols placed after a condition, after an
/// `` `endif `` and before one.
fn copies_edge_texts() -> Vec<(String, String)> {
    let mut texts: Vec<(String, String)> =
        COPIES_EDGES.iter().enumerate().map(|(index, text)| (format!("edge {index} {text:?}"), text.to_string())).collect();
    let alphabet = [" ", "\t", "/", "*", "\n", "\r", "x", "`else", "\u{301}", "\u{b2}"];
    for filler in strings_over(&alphabet, 4) {
        for (form, text) in [
            ("after a condition", format!("`ifdef A{filler}\n`endif\n")),
            ("after `endif", format!("`ifdef A\n`endif{filler}\n")),
            ("before `endif", format!("`ifdef A\n{filler}`endif\n")),
        ] {
            texts.push((format!("{form} {filler:?}"), text));
        }
    }
    texts
}

/// `SVPP-EXPANSION.9.3`(d) part 3, step 1 — is the single reading's copy of the grammar right?
/// [`super::conditions::read_items_once`] tells a conditional keyword, a directive's `//` tail and
/// a line end from the text ahead, through its own copies of four of the grammar's facts. Here
/// every such prediction is read beside the answer of the grammar's rule at the same byte, taken
/// through the parser's `speculate`, and the reader's other form — the optional pieces and the
/// keywords taken from the grammar's rules — is held to the same items. Over the written edges and
/// 33,333 enumerated texts under two editions, and over the family's fixtures under four profiles.
#[test]
fn the_single_readings_copies_answer_as_the_grammar_does() {
    let root = repo_root();
    let edges = copies_edge_texts();
    let mut failures = Vec::new();
    for profile in ["sv_2017", "sv_2023"] {
        let svpp = svpp_profile(Some(profile)).expect("a svpp profile");
        let mut run = CopiesRun::default();
        for (name, text) in &edges {
            run.read(name, text, svpp);
        }
        println!("{}", run.line("edges", profile));
        for line in &run.first {
            println!("   {line}");
        }
        assert!(run.census.decisions.iter().all(|&count| count > 0), "{profile}: every decision is read");
        if !run.clean() {
            failures.push(run.line("edges", profile));
        }
    }
    let mut fixtures: Vec<PathBuf> = Vec::new();
    for dir in [
        "rust/test_data/grammar_quality/systemverilog_nexsim_realistic_corpus",
        "rust/test_data/grammar_quality/systemverilog_preprocessor_curated",
        "stimuli/sv/adjudication_repros",
    ] {
        for entry in fs::read_dir(root.join(dir)).unwrap_or_else(|_| panic!("read {dir}")) {
            let path = entry.expect("a directory entry").path();
            if matches!(path.extension().and_then(|ext| ext.to_str()), Some("sv" | "svh")) {
                fixtures.push(path);
            }
        }
    }
    fixtures.sort();
    assert!(fixtures.len() >= 1500, "the three fixture directories hold {} texts", fixtures.len());
    for profile in ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"] {
        let svpp = svpp_profile(Some(profile)).expect("a svpp profile");
        let mut run = CopiesRun::default();
        for path in &fixtures {
            let Some(text) = fs::read(path).ok().and_then(|bytes| crate::source_text::decode_source_bytes(bytes).ok()) else {
                continue;
            };
            run.read(&path.strip_prefix(&root).unwrap_or(path).display().to_string(), &text.text, svpp);
        }
        println!("{}", run.line("fixtures", profile));
        for line in &run.first {
            println!("   {line}");
        }
        if !run.clean() {
            failures.push(run.line("fixtures", profile));
        }
    }
    assert!(failures.is_empty(), "the copy and the grammar disagree:\n{}", failures.join("\n"));
}

/// The texts of [`the_service_returns_on_every_short_text`]: `filler` as source text, as an
/// object-like macro's text, as a function-like macro's text with its usage, and as an actual.
fn service_texts(filler: &str) -> [(&'static str, String); 4] {
    [
        ("source text", format!("x {filler} y\n")),
        ("object-like macro text", format!("`define M {filler}\nz `M z\n")),
        ("function-like macro text", format!("`define F(p) p {filler}\nz `F(1) z\n")),
        ("actual", format!("`define G(p) <p>\nz `G({filler}) z\n")),
    ]
}

/// More places a text can stand, read at a shorter length: a formal's default, a macro string, a
/// conditional's condition, and the argument of each directive that takes one.
fn directive_texts(filler: &str) -> [(&'static str, String); 11] {
    [
        ("default", format!("`define D(p = {filler}) p\nz `D() z\n")),
        ("macro string", format!("`define S(p) `\"{filler} p`\"\nz `S(1) z\n")),
        ("token paste", format!("`define P(p) p``{filler}\nz `P(1) z\n")),
        ("ifdef", format!("`ifdef {filler}\nx\n`else\ny\n`endif\n")),
        ("include", format!("`include {filler}\n")),
        ("undef", format!("`undef {filler}\n")),
        ("timescale", format!("`timescale {filler}\n")),
        ("line", format!("`line {filler}\n")),
        ("pragma", format!("`pragma {filler}\n")),
        ("begin_keywords", format!("`begin_keywords {filler}\n")),
        ("ignored group", format!("`ifdef NOT_DEFINED\n{filler}\n`endif\n")),
    ]
}

/// One text through one reader: `Err` with the panic's message if the call did not return.
fn service_returns(text: &str, engine: Engine, profile: &str) -> Result<(), String> {
    let ctx = PreprocessContext { profile: Some(profile.to_string()), engine, ..PreprocessContext::default() }
        .with_file_provider(std::sync::Arc::new(MemoryFileProvider::new()));
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = preprocess_str("t.sv", text, &ctx);
    }))
    .map_err(|panic| {
        panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

/// `SV-CORPUS-GRAD.13c.2v.51` (preprocessing service 1.1.2; ledger `SVPP-0042`) — the service returns. Every
/// string of up to four symbols over a character of two bytes, a quotation mark, a backtick, a
/// slash, a star, a backslash, a line end, a letter and a parenthesis is placed as source text, as
/// macro text and as an actual, and read by the service under each of its readers and two editions.
/// The property is that the call comes back, accepted or refused: no text ends the process. Through
/// release 1.0.20 two scanners sliced their text at every byte, and `x é y` panicked. No
/// enumeration of the family had given the whole service a character of more than one byte; from
/// here on one does. A second run places every string of up to three symbols as a formal's default,
/// inside a macro string, after a paste, as a condition, as the argument of each directive that
/// takes one, and in an ignored group, under four profiles. It prints one `SVPP-SERVICE-RETURNS:`
/// line per run, reader and profile.
#[test]
fn the_service_returns_on_every_short_text() {
    const ALPHABET: [&str; 9] = ["\u{e9}", "\"", "`", "/", "*", "\\", "\n", "a", "("];
    let fillers = strings_over(&ALPHABET, 4);
    let mut failed = Vec::new();
    for profile in ["sv_2017", "sv_2023"] {
        for engine in [Engine::Stage, Engine::Tree] {
            let (mut texts, mut panics, mut first) = (0usize, 0usize, Vec::new());
            for filler in &fillers {
                for (form, text) in service_texts(filler) {
                    texts += 1;
                    if let Err(message) = service_returns(&text, engine, profile) {
                        panics += 1;
                        if first.len() < 4 {
                            first.push(format!("{form} {text:?}: {}", message.chars().take(110).collect::<String>()));
                        }
                    }
                }
            }
            println!("SVPP-SERVICE-RETURNS: profile={profile} reader={engine:?} strings_up_to=4 texts={texts} panics={panics}");
            for line in &first {
                println!("   {line}");
            }
            if panics != 0 {
                failed.push(format!("{profile} {engine:?}: {panics} of {texts} texts panic, first {first:?}"));
            }
        }
    }
    // the directives' arguments, a default, a macro string, a paste and an ignored group, up to three symbols
    let fillers = strings_over(&ALPHABET, 3);
    for profile in ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"] {
        for engine in [Engine::Stage, Engine::Tree] {
            let (mut texts, mut panics, mut first) = (0usize, 0usize, Vec::new());
            for filler in &fillers {
                for (form, text) in directive_texts(filler) {
                    texts += 1;
                    if let Err(message) = service_returns(&text, engine, profile) {
                        panics += 1;
                        if first.len() < 4 {
                            first.push(format!("{form} {text:?}: {}", message.chars().take(110).collect::<String>()));
                        }
                    }
                }
            }
            println!("SVPP-SERVICE-RETURNS: directives profile={profile} reader={engine:?} strings_up_to=3 texts={texts} panics={panics}");
            for line in &first {
                println!("   {line}");
            }
            if panics != 0 {
                failed.push(format!("directives {profile} {engine:?}: {panics} of {texts} texts panic, first {first:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "the service does not return: {failed:#?}");
}

/// [`the_service_returns_on_every_short_text`] as an instrument, for an alphabet and a length the
/// standing test does not hold: `PGEN_SVPP_RETURNS_ALPHABET` (the symbols separated by spaces; `\n`
/// for a line end, `SP` for a space), `PGEN_SVPP_RETURNS_LEN` (default 3), `PGEN_SVPP_RETURNS_PROFILE`
/// (default `sv_2023`). Both readers, every form of the standing test's two runs. One
/// `SVPP-SERVICE-RETURNS:` line per reader, then one `SVPP-SERVICE-PANIC-SITE:` line per source
/// line a panic was raised at.
#[test]
#[ignore = "an instrument: PGEN_SVPP_RETURNS_ALPHABET / _LEN / _PROFILE, run by hand"]
fn service_returns_census() {
    let written = env::var("PGEN_SVPP_RETURNS_ALPHABET").expect("PGEN_SVPP_RETURNS_ALPHABET=<symbols separated by spaces>");
    let symbols: Vec<String> = written.split(' ').filter(|s| !s.is_empty()).map(|s| s.replace("\\n", "\n").replace("SP", " ")).collect();
    let alphabet: Vec<&str> = symbols.iter().map(String::as_str).collect();
    let max_len: usize = env::var("PGEN_SVPP_RETURNS_LEN").ok().and_then(|n| n.parse().ok()).unwrap_or(3);
    let profile = env::var("PGEN_SVPP_RETURNS_PROFILE").unwrap_or_else(|_| "sv_2023".to_string());
    let fillers = strings_over(&alphabet, max_len);
    // where each panic was raised: the hook is the process's, so this instrument runs alone (`--test-threads 1`)
    static SITES: std::sync::Mutex<BTreeMap<String, usize>> = std::sync::Mutex::new(BTreeMap::new());
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| {
        let site = info.location().map(|at| format!("{}:{}", at.file().rsplit("/rust/").next().unwrap_or(at.file()), at.line())).unwrap_or_default();
        *SITES.lock().unwrap().entry(site).or_default() += 1;
    }));
    for engine in [Engine::Stage, Engine::Tree] {
        let (mut texts, mut panics, mut first) = (0usize, 0usize, Vec::new());
        for filler in &fillers {
            for (form, text) in service_texts(filler).into_iter().chain(directive_texts(filler)) {
                texts += 1;
                if let Err(message) = service_returns(&text, engine, &profile) {
                    panics += 1;
                    if first.len() < 12 {
                        first.push(format!("{form} {text:?}: {}", message.chars().take(140).collect::<String>()));
                    }
                }
            }
        }
        println!("SVPP-SERVICE-RETURNS: profile={profile} reader={engine:?} strings_up_to={max_len} texts={texts} panics={panics}");
        for line in &first {
            println!("   {line}");
        }
    }
    std::panic::set_hook(previous);
    for (site, count) in SITES.lock().unwrap().iter() {
        println!("SVPP-SERVICE-PANIC-SITE: {site} panics={count}");
    }
}

/// The copies' census of [`the_single_readings_copies_answer_as_the_grammar_does`] over a file
/// list (`PGEN_SVPP_COPIES_LIST`, one path per line: repo-relative, or absolute) under a profile
/// (`PGEN_SVPP_COPIES_PROFILE`, default `sv_2017`). Each file's own text is read; a file reached
/// only as an include of another is read when the list names it. Prints one
/// `SVPP-COPIES-CENSUS:` line and the first disagreements.
#[test]
#[ignore = "an instrument: PGEN_SVPP_COPIES_LIST / _PROFILE, run by hand"]
fn copies_census() {
    let list = env::var("PGEN_SVPP_COPIES_LIST").expect("PGEN_SVPP_COPIES_LIST=<one path per line>");
    let profile = env::var("PGEN_SVPP_COPIES_PROFILE").unwrap_or_else(|_| "sv_2017".to_string());
    let svpp = svpp_profile(Some(&profile)).expect("a svpp profile");
    let root = repo_root();
    let mut run = CopiesRun::default();
    let mut unread = 0usize;
    for rel in fs::read_to_string(&list).expect("read the list").lines().filter(|line| !line.trim().is_empty()) {
        let path = if Path::new(rel).is_absolute() { PathBuf::from(rel) } else { root.join(rel) };
        match fs::read(&path).ok().and_then(|bytes| crate::source_text::decode_source_bytes(bytes).ok()) {
            Some(decoded) => run.read(rel, &decoded.text, svpp),
            None => unread += 1,
        }
    }
    println!("{} unread={unread}", run.line("list", &profile));
    for line in &run.first {
        println!("   {line}");
    }
}

/// The places where the standard allows or requires white space in a directive or a usage, each with `{}` where it
/// stands: the population of [`a_form_feed_reads_as_a_space_and_the_readers_agree_on_every_other_character`].
const WHITE_SPACE_PLACES: [(&str, &str); 22] = [
    ("after `define", "`define{}M 1\nx `M\n"),
    ("before a define's text", "`define M{}1\nx `M\n"),
    ("after a define's text", "`define M 1{}\nx `M\n"),
    ("before a directive", "{}`define M 1\nx `M\n"),
    ("after `undef", "`define M 1\n`undef{}M\nx\n"),
    ("after `ifdef", "`define X\n`ifdef{}X\na\n`endif\n"),
    ("after `ifndef", "`ifndef{}X\na\n`endif\n"),
    ("after `elsif", "`define Y\n`ifdef X\n`elsif{}Y\na\n`endif\n"),
    ("after a condition's name", "`ifdef X{}\na\n`endif\n"),
    ("before `endif", "`ifdef X\na\n{}`endif\n"),
    ("after `include", "`include{}\"x.vh\"\n"),
    ("inside `timescale", "`timescale 1ns{}/{}1ps\n"),
    ("after `line", "`line{}3 \"f.v\" 0\n"),
    ("inside `line", "`line 3{}\"f.v\"{}0\n"),
    ("after `default_nettype", "`default_nettype{}wire\n"),
    ("after `begin_keywords", "`begin_keywords{}\"1364-2005\"\n`end_keywords\n"),
    ("after `pragma", "`pragma{}foo\n"),
    ("in a formal list", "`define M(a,{}b) a b\nx `M(1,2)\n"),
    ("in an actual list", "`define M(a,b) a b\nx `M(1,{}2)\n"),
    ("between a usage's name and its list", "`define M(a) a\nx `M{}(1)\n"),
    ("after an escaped name", "`define \\M{}1\nx `\\M \n"),
    ("after `\\ in an ignored block", "`ifdef X\n`\\{}x\n`endif\n"),
];

/// Where the two readers part on a character that is no white space, by place, with why and who owns it. Found by
/// [`a_form_feed_reads_as_a_space_and_the_readers_agree_on_every_other_character`] on its first run; in each the character
/// is ordinary text, and the parting is the readers' on that text. Five of the ten first pinned closed with service 1.1.13
/// (`SV-CORPUS-GRAD.13c.2v.72` and `.73`, ledger `SVPP-0073` to `SVPP-0075`).
const WHITE_SPACE_PARTINGS: [(&str, &str); 5] = [
    // the default reader refuses with the parser; the older reader hands the line to the parser after it, unread
    ("inside `timescale", "the older reader hands the directive's line to the SystemVerilog parser, which refuses it"),
    ("after `line", "as `timescale"),
    ("inside `line", "as `timescale"),
    ("after `default_nettype", "as `timescale"),
    ("after `pragma", "as `timescale"),
];

/// `SV-CORPUS-GRAD.13c.2v.71` (release 1.0.28 with service 1.1.12, ledger `SVPP-0072`) — white space is what the standard
/// lists: "White space shall contain the characters for spaces, tabs, newlines, and formfeeds" (IEEE 1800-2017 §5.3, IEEE
/// 1364-2005 §3.2). Three sentences are held over every place of [`WHITE_SPACE_PLACES`], under three editions:
///
/// - **a form feed reads as a space**, by the parser alone and by each reader: the same verdict, the same refusal code,
///   and the same expansion once the form feed is written as a space. A tab is held to the same sentence, as the
///   control: it has read so in every release.
/// - **the two readers agree on every other character**: a vertical tab, a no-break space, an em space and a next-line
///   character are no white space, and whatever each place makes of one, both readers make the same of it, but where
///   [`WHITE_SPACE_PARTINGS`] names the place: partings this test found, none of them about white space, each pinned
///   by name with its owner. The set is held exactly, so a fix that closes one must take its line out.
/// - **the default reader refuses what the parser refuses.**
///
/// Through service `1.1.11` the parser and the default reader refused a form feed after a directive's word, neither reader
/// read a directive a form feed precedes, and the older reader took every Unicode white-space character for white space
/// (Rust's `str::trim`), so `` `define `` followed by a vertical tab defined a macro there.
#[test]
fn a_form_feed_reads_as_a_space_and_the_readers_agree_on_every_other_character() {
    const FORM_FEED: &str = "\u{000C}";
    const OTHERS: [(&str, &str); 4] =
        [("a vertical tab", "\u{000B}"), ("a no-break space", "\u{00A0}"), ("an em space", "\u{2003}"), ("a next-line character", "\u{0085}")];
    let same = |with_space: &Reading, with_other: &Reading, other: &str| match (with_space, with_other) {
        (Reading::Accepted(a), Reading::Accepted(b)) => *a == b.replace(other, " "),
        (Reading::Refused(a), Reading::Refused(b)) => a == b,
        _ => false,
    };
    let accepted = |reading: &Reading| matches!(reading, Reading::Accepted(_));
    let mut failures: Vec<String> = Vec::new();
    for profile in ["verilog_2005", "sv_2017", "sv_2023"] {
        let (mut as_a_space, mut readers_agree, mut readers_part_as_pinned, mut refused_with_the_parser) = (0usize, 0usize, 0usize, 0usize);
        for (place, template) in WHITE_SPACE_PLACES {
            let parser = |text: &str| {
                crate::parser_registry::parse_sample_with_profile("systemverilog_preprocessor", text, Some(profile))
                    .expect("the preprocessor parser is registered")
            };
            let with_space = template.replace("{}", " ");
            for (name, character) in [("a form feed", FORM_FEED), ("a tab", "\t")] {
                let text = template.replace("{}", character);
                if parser(&with_space) != parser(&text) {
                    failures.push(format!("{profile}: {place}: the parser reads {name} and a space apart"));
                }
                for engine in [Engine::Tree, Engine::Stage] {
                    let (space, other) = (service_reading(&with_space, engine, profile), service_reading(&text, engine, profile));
                    if same(&space, &other, character) {
                        as_a_space += 1;
                    } else {
                        failures.push(format!("{profile}: {place}: {engine:?} reads {name} and a space apart: {space:?} / {other:?}"));
                    }
                }
            }
            for (name, character) in OTHERS {
                let text = template.replace("{}", character);
                let (tree, stage) = (service_reading(&text, Engine::Tree, profile), service_reading(&text, Engine::Stage, profile));
                let panicked = matches!(tree, Reading::Panicked(_)) || matches!(stage, Reading::Panicked(_));
                let known = WHITE_SPACE_PARTINGS.iter().any(|(known_place, _)| *known_place == place);
                if panicked {
                    failures.push(format!("{profile}: {place}: a reader panics on {name}: tree {tree:?} / stage {stage:?}"));
                } else if (accepted(&tree) == accepted(&stage)) == known {
                    // a parting nobody owns, or an owned one that no longer parts: the set is held exactly
                    failures.push(format!(
                        "{profile}: {place}: on {name} the readers {}: tree {tree:?} / stage {stage:?}",
                        if known { "agree where a parting is pinned" } else { "part" }
                    ));
                } else if known {
                    readers_part_as_pinned += 1;
                } else {
                    readers_agree += 1;
                }
                if !parser(&text) {
                    if accepted(&tree) {
                        failures.push(format!("{profile}: {place}: the parser refuses {name} and the default reader accepts it"));
                    } else {
                        refused_with_the_parser += 1;
                    }
                }
            }
        }
        println!(
            "SVPP-WHITE-SPACE: profile={profile} places={} read_as_a_space={as_a_space} readers_agree={readers_agree} readers_part_as_pinned={readers_part_as_pinned} refused_with_the_parser={refused_with_the_parser}",
            WHITE_SPACE_PLACES.len()
        );
    }
    for failure in &failures {
        println!("   {failure}");
    }
    assert!(failures.is_empty(), "{} reading(s) apart, listed above", failures.len());
}

/// `SV-CORPUS-GRAD.13c.2v.72` and `.73` (service 1.1.13; ledger `SVPP-0073` to `SVPP-0075`, `SVPP-0077`, `SVPP-0078`): a directive is read wherever the
/// standard lets it stand, by both readers alike. Each row: the text, the editions, and the expansion (`Ok`) or the refusal's
/// code (`Err`). On service 1.1.12 the default reader fails the rows marked `D`, the older reader those marked `O`.
#[test]
fn a_directive_is_read_wherever_it_stands_and_undefineall_undefines() {
    const ALL: &[&str] = &["verilog_2005", "sv_2017", "sv_2023"];
    const SV: &[&str] = &["sv_2017", "sv_2023"];
    const V23: &[&str] = &["sv_2023"];
    const OLD: &[&str] = &["verilog_2005", "sv_2017"];
    type Row = (&'static str, &'static [&'static str], Result<&'static str, &'static str>);
    let rows: &[Row] = &[
        // a comment before a directive is layout (D O)
        ("/* x */ `define W 7\nw = `W;\n", ALL, Ok("/* x */w = 7;\n")),
        ("/* x */`define W 7\nw = `W;\n", ALL, Ok("/* x */w = 7;\n")),
        ("/* a\n b */ `define W 7\nw = `W;\n", ALL, Ok("/* a\n b */w = 7;\n")),
        ("/* a */ /* b */ `define W 7\nw = `W;\n", ALL, Ok("/* a */ /* b */w = 7;\n")),
        ("`define W 7\n/* x */ `undef W\n`ifndef W\nw;\n`endif\n", ALL, Ok("/* x */w;\n")),
        ("/* x */ `pragma protect begin_protected\nabc\n/* y */ `pragma protect end_protected\nw;\n", ALL, Ok("/* x */w;\n")),
        ("/* x */ `timescale 1ns/1ps\nw;\n", ALL, Ok("/* x */ `timescale 1ns/1ps\nw;\n")),
        // … of a conditional too, each branch's comment with what stands before it (O: both branches passed)
        ("/* a */ `ifdef Q\nq;\n/* b */ `else\nw;\n/* c */ `endif\nv;\n", ALL, Ok("/* a */w;\n/* c */v;\n")),
        ("`define Q\n/* a */ `ifdef Q\nq;\n/* b */ `else\nw;\n/* c */ `endif\nv;\n", ALL, Ok("/* a */q;\n/* b */v;\n")),
        // 22.12: no comment on the line of `line; 22.4: only a comment before `include (O)
        ("/* x */ `line 3 \"f.v\" 0\nw;\n", ALL, Err("E_SVPP_REFUSED")),
        ("w; `line 3 \"f.v\" 0\nw;\n", ALL, Err("E_SVPP_REFUSED")),
        ("w; `include \"f.vh\"\nw;\n", ALL, Err("E_SVPP_INCLUDE_MALFORMED")),
        ("`ifdef Q\n/* c */ `line 3\nw; `include \"none.vh\"\n`endif\nv;\n", ALL, Ok("v;\n")),
        // a directive after other text, or after another directive, on its line (O)
        ("w; `define W 7\nw = `W;\n", ALL, Ok("w; w = 7;\n")),
        ("w; /* x */ `define W 7\nw = `W;\n", ALL, Ok("w; /* x */ w = 7;\n")),
        ("`define W 1\nw; `undef W\n`ifdef W\nq;\n`endif\nv;\n", ALL, Ok("w; v;\n")),
        ("`define A 1\n`undef A `ifdef A\nq;\n`endif\nv;\n", ALL, Ok("v;\n")),
        ("`celldefine `define W 7\nw = `W;\n", ALL, Ok("`celldefine w = 7;\n")),
        // a define that is the rest of a line goes on over its continuations (O)
        ("`ifdef Q\n`endif `define W 7 \\\n - 1\nw = `W;\n", ALL, Ok("w = 7 \n - 1;\n")),
        // 22.5.3 (D O); 1364-2005 has no such directive
        ("`define W 7\n`undefineall\n`ifndef W\nw;\n`endif\n", SV, Ok("`undefineall\nw;\n")),
        ("`define W 7\nw; `undefineall\nw = `W;\n", SV, Err("E_SVPP_UNDEFINED_MACRO")),
        ("`define W 7\n`undefineall `define W 8\nw = `W;\n", SV, Ok("`undefineall w = 8;\n")),
        ("`define W 7\n`ifdef Q\n`undefineall\n`endif\nw = `W;\n", SV, Ok("w = 7;\n")),
        ("`undefineall\nw = `SV_COV_OK;\n", SV, Ok("`undefineall\nw = 1;\n")),
        // a condition is a name, and under 1800-2023 an expression (O)
        ("`ifdef +Q\nq;\n`endif\n", ALL, Err("E_SVPP_REFUSED")),
        ("`define Z\n`ifdef ( Z )\nw;\n`endif\n", OLD, Err("E_SVPP_REFUSED")),
        ("`define Z\n`ifdef ( Z )\nw;\n`endif\n", V23, Ok("w;\n")),
        ("`define Z\n`ifndef (Z && Y)\nw;\n`endif\n", V23, Ok("w;\n")),
        ("`define Z\n`ifdef Q\nq;\n`elsif (Z || Y)\nw;\n`endif\n", V23, Ok("w;\n")),
        // 5.6.1: an escaped name is printable ASCII (D)
        ("`ifdef Q\n`\\\u{000B}x\n`endif\n", ALL, Err("E_SVPP_UNRESOLVED_BACKTICK")),
        ("`ifdef Q\n`\\\u{0001}x\n`endif\n", ALL, Err("E_SVPP_UNRESOLVED_BACKTICK")),
    ];
    let mut failures: Vec<String> = Vec::new();
    for (text, profiles, wanted) in rows {
        for profile in *profiles {
            for engine in [Engine::Stage, Engine::Tree] {
                let reading = service_reading(text, engine, profile);
                let held = match (&reading, wanted) {
                    (Reading::Accepted(a), Ok(b)) => a == b,
                    (Reading::Refused(a), Err(b)) => a == b,
                    _ => false,
                };
                if !held {
                    failures.push(format!("{profile} {engine:?} {text:?}: wanted {wanted:?}, got {reading:?}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} readings:\n{}", failures.len(), failures.join("\n"));
}

/// One reader's answer to a text: the text it expands to, the code of its refusal, or a panic's message.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reading {
    Accepted(String),
    Refused(String),
    Panicked(String),
}

fn service_reading(text: &str, engine: Engine, profile: &str) -> Reading {
    let ctx = PreprocessContext { profile: Some(profile.to_string()), engine, ..PreprocessContext::default() }
        .with_file_provider(std::sync::Arc::new(MemoryFileProvider::new()));
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| preprocess_str("t.sv", text, &ctx))) {
        Ok(Ok(output)) => Reading::Accepted(output.text),
        Ok(Err(refusal)) => Reading::Refused(refusal.code),
        Err(panic) => Reading::Panicked(
            panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(),
        ),
    }
}

/// The texts of the readers' differential: `filler` as source text, as an object-like macro's text, as a
/// function-like macro's text whose formal is `p` (a `p` in the filler is a use of the formal), and as an
/// actual, with a second usage on the line after it.
fn differential_texts(filler: &str) -> [(&'static str, String); 4] {
    [
        ("source text", format!("x {filler} y\n")),
        ("object-like macro text", format!("`define M {filler}\nz `M z\n")),
        ("function-like macro text", format!("`define F(p) p {filler}\nz `F(1) z\n")),
        ("actual", format!("`define G(p) <p>\nz `G({filler}) z\nw `G(2) w\n")),
    ]
}

/// Where the macro string opened before `from` closes: the byte of the next token `close` that stands in no
/// string literal and after no backslash, `None` where the text ends first. Between the two tokens of either kind a
/// quotation mark opens a string literal (§22.5.1: "the use of \" or \"\"\" always starts a string literal and shall
/// have a corresponding terminating delimiter"). Through `SV-CORPUS-GRAD.13c.2v.64` this reference read a quotation
/// mark between two `` `""" `` as a character, as the service and the grammar did (`.13c.2v.65`, ledger `SVPP-0064`,
/// svpp 1.0.25 with service 1.1.8).
fn reference_region_close(body: &str, from: usize, close: &str, triple: bool) -> Option<usize> {
    // read as bytes: every token asked for is ASCII, and a step may land inside a character of more than one byte
    let bytes = body.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        let rest = &bytes[i..];
        if bytes[i] == b'\n' {
            // `SVPP-0052`: a line end that no backslash precedes (a backslash takes the line end after it, below):
            // the macro string's logical line is over, and nothing closed it
            return None;
        }
        if rest.starts_with(b"`\\`\"") {
            i += 4;
        } else if rest.starts_with(b"``") {
            // a paste is one token (§22.5.1: it "delimits lexical tokens"): its second backtick begins none
            i += 2;
        } else if triple && rest.starts_with(b"`\"\"\"") {
            // one token of four bytes: the closing one, or a token of the other kind inside the string
            if close == "`\"\"\"" {
                return Some(i);
            }
            i += 4;
        } else if rest.starts_with(b"`\"") {
            if close == "`\"" {
                return Some(i);
            }
            i += 2;
        } else if bytes[i] == b'\\' {
            i += if rest.starts_with(b"\\\r\n") { 3 } else { 2 };
        } else if bytes[i] == b'"' {
            let end = reference_string_end(body, i, triple);
            // "the use of \" or \"\"\" always starts a string literal": three quotation marks that nothing closes
            // leave the macro string open to the text's end
            if triple && rest.starts_with(b"\"\"\"") && end == i + 3 {
                return None;
            }
            // a literal that holds a line end no backslash precedes stands in no macro string
            if (i..end).any(|k| bytes[k] == b'\n' && !(k > 0 && (bytes[k - 1] == b'\\' || (bytes[k - 1] == b'\r' && k > 1 && bytes[k - 2] == b'\\')))) {
                return None;
            }
            i = end;
        } else {
            i += 1;
        }
    }
    None
}

/// The byte after the string literal that opens at `at`, or after its quotation mark where no literal closes.
fn reference_string_end(body: &str, at: usize, triple: bool) -> usize {
    let bytes = body.as_bytes();
    let (open, mut k) = if triple && bytes[at..].starts_with(b"\"\"\"") { (3, at + 3) } else { (1, at + 1) };
    while k < bytes.len() {
        if bytes[k] == b'\\' {
            k += 2;
        } else if open == 3 && bytes[k..].starts_with(b"\"\"\"") {
            return k + 3;
        } else if open == 1 && bytes[k] == b'"' {
            return k + 1;
        } else {
            k += 1;
        }
    }
    at + open
}

/// The tokens of a macro's text that are not plain text, read from the sentences of IEEE 1800 §22.5.1 and §5
/// and from no scanner of this family: `` `" ``, `` `""" `` (1800-2023), `` `\`" ``, ``` `` ``` and a backtick
/// with the name after it. A string literal is one token and nothing inside it is read ("Any characters embedded
/// inside this string literal, including `, become part of the string"); a comment is no part of the text; an
/// escaped name runs from its backslash to white space (§5.6.1: "any of the printable ASCII characters", so a
/// quotation mark and a comment opener inside it open nothing) or to a backtick, whose token "delimits lexical
/// tokens" (§22.5.1); a formal named inside it is a use of the formal, since §22.5.1 exempts string literals only
/// from substitution (`SV-CORPUS-GRAD.13c.2v.54`, ledger `SVPP-0050`; through release 1.0.21 this reference read the
/// name as closed to substitution, which the corpus's six escaped names built from a formal refute). Between a `` `" `` and the `` `" `` that
/// closes it the text is the body of the string the macro builds (`SV-CORPUS-GRAD.13c.2v.52`, ledger
/// `SVPP-0044`): a comment opener there is two characters and a backslash takes the character after it, while a
/// formal is substituted and a macro expanded ("substitution of actual arguments, and expansions of embedded
/// macros"). `sites` counts the identifiers equal to `formal` that a usage replaces.
///
/// `marks`: the text is one the service kept, and each `` `" `` and `` `""" `` is what the define's reader marked
/// it (`SVPP-0052`). Without marks the text is read as it was WRITTEN: a continuation is its backslash and its line
/// end, and a macro string closes before a line end that no backslash precedes.
fn reference_macro_tokens(body: &str, marks: Option<&[u8]>, triple: bool, formal: &str) -> (Vec<String>, usize) {
    let bytes = body.as_bytes();
    let (mut tokens, mut sites, mut i) = (Vec::new(), 0usize, 0usize);
    // the open macro string: where it closes, and its closing token. A quotation mark opens a literal in it, of either
    // kind (since `.13c.2v.65`; through `.13c.2v.64` between two `""" it was a character)
    let mut region: Option<(usize, &str)> = None;
    // inside an escaped name: from a backslash to white space or a backtick
    let mut name = false;
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    while i < bytes.len() {
        let rest = &body[i..];
        if let Some((close, token)) = region
            && i == close
        {
            tokens.push(if token.len() == 4 { "triple_stringize" } else { "stringize" }.to_string());
            i += token.len();
            region = None;
            continue;
        }
        // the name ends at white space and at a backtick that begins a token; any other backtick is its character
        let token_backtick =
            bytes[i] == b'`' && matches!(bytes.get(i + 1), Some(b'`' | b'"' | b'\\' | b'_' | b'a'..=b'z' | b'A'..=b'Z'));
        if name && (!bytes[i].is_ascii_graphic() || token_backtick) {
            name = false;
        }
        if name && bytes[i] == b'`' {
            i += 1;
            continue;
        }
        let literal_opens = !name;
        // §5.9: "A quoted string shall be contained in a single line unless the newline character is immediately
        // preceded by a \ (backslash)". A quotation mark whose string would cross a line end that no backslash precedes
        // opens none: it is a character. In the kept text the service marked such a quotation mark; in the text as
        // written the line end is there to be read. (A triple-quoted string may hold a line end.)
        let plain_quote = bytes[i] == b'"'
            && match marks {
                Some(marks) => marks.get(i).is_some_and(|mark| mark & MARK_PLAIN_QUOTE != 0),
                None => {
                    let end = reference_string_end(body, i, triple);
                    !(triple && rest.starts_with("\"\"\""))
                        && region.is_none()
                        && (i..end).any(|k| bytes[k] == b'\n' && !(k > 0 && (bytes[k - 1] == b'\\' || (bytes[k - 1] == b'\r' && k > 1 && bytes[k - 2] == b'\\'))))
                }
            };
        // three quotation marks of the kept text that a continuation stood between as the text was written (the
        // service marks the byte after an omitted backslash-newline) open no triple-quoted string
        let seam = |at: usize| marks.is_some_and(|marks| marks.get(at).is_some_and(|mark| mark & MARK_SEAM != 0));
        let triple_here = triple && !(seam(i + 1) || seam(i + 2));
        if plain_quote {
            i += 1;
        } else if literal_opens && bytes[i] == b'"' {
            i = reference_string_end(body, i, triple_here);
        } else if !name && region.is_none() && rest.starts_with("/*") {
            i = rest[2..].find("*/").map_or(bytes.len(), |close| i + 2 + close + 2);
        } else if !name && region.is_none() && rest.starts_with("//") {
            i = rest.find('\n').map_or(bytes.len(), |end| i + end);
        } else if rest.starts_with("`\\`\"") {
            tokens.push("escaped_quote".to_string());
            i += 4;
        } else if let Some(marks) = marks
            && rest.starts_with("`\"")
        {
            let mark = marks.get(i).copied().unwrap_or(0);
            if mark_role(mark) == 0 {
                // the service paired it with nothing. Inside a macro string it is a token of the other kind (a `"
                // between two `""", or the reverse), listed as the grammar's fragments list it; elsewhere the
                // service read no token here
                if region.is_some() {
                    tokens.push(if triple && rest.starts_with("`\"\"\"") { "triple_stringize" } else { "stringize" }.to_string());
                    i += if triple && rest.starts_with("`\"\"\"") { 4 } else { 2 };
                } else {
                    i += 1;
                }
            } else {
                let triple_token = mark_token_len(mark) == 4;
                tokens.push(if triple_token { "triple_stringize" } else { "stringize" }.to_string());
                if region.is_none() && mark_role(mark) == MARK_OPENS {
                    region = closing_mark(marks, i).map(|close| (close, if triple_token { "`\"\"\"" } else { "`\"" }));
                }
                i += mark_token_len(mark);
            }
        } else if triple && rest.starts_with("`\"\"\"") {
            tokens.push("triple_stringize".to_string());
            if region.is_none() {
                region = reference_region_close(body, i + 4, "`\"\"\"", triple).map(|close| (close, "`\"\"\""));
            }
            i += 4;
        } else if rest.starts_with("`\"") {
            tokens.push("stringize".to_string());
            if region.is_none() {
                region = reference_region_close(body, i + 2, "`\"", triple).map(|close| (close, "`\""));
            }
            i += 2;
        } else if rest.starts_with("``") {
            tokens.push("token_paste".to_string());
            i += 2;
        } else if rest.starts_with("`\\") {
            // a macro whose name is an escaped identifier (§22.5.1 with §5.6.1): its printable characters
            let mut end = (i + 2..bytes.len()).find(|&k| !bytes[k].is_ascii_graphic()).unwrap_or(bytes.len());
            // "the newline character shall be immediately preceded by a backslash": that backslash continues the line
            // and is no character of the name (the text as written still holds it; the kept text does not)
            if marks.is_none() && end > i + 2 && bytes[end - 1] == b'\\' && matches!(bytes.get(end), Some(b'\n' | b'\r')) {
                end -= 1;
            }
            tokens.push(body[i..end].to_string());
            // "an escaped identifier \cpu3 is treated the same as a nonescaped identifier cpu3": the formal's name
            // written so is the formal
            if &body[i + 2..end] == formal {
                sites += 1;
            }
            i = end;
        } else if bytes[i] == b'`' {
            let end = (i + 1..bytes.len()).find(|&k| !word(bytes[k])).unwrap_or(bytes.len());
            tokens.push(body[i..end].to_string());
            // a usage whose name is the formal: the formal is replaced there (`` `define F(p) `p ``, the idiom both
            // reference tools expand), so it is a use of the formal
            if &body[(i + 1).min(end)..end] == formal {
                sites += 1;
            }
            i = end.max(i + 1);
        } else if bytes[i] == b'\\' && region.is_some() {
            i += 2;
        } else if bytes[i] == b'\\' {
            // an escaped name begins; before a line end it is empty and ends at once
            name = true;
            i += 1;
        } else if word(bytes[i]) {
            let end = (i..bytes.len()).find(|&k| !word(bytes[k])).unwrap_or(bytes.len());
            if &body[i..end] == formal {
                sites += 1;
            }
            i = end;
        } else {
            i += 1;
        }
        while i < bytes.len() && !body.is_char_boundary(i) {
            i += 1;
        }
    }
    (tokens, sites)
}

/// The same tokens as the grammar's tree holds them: the kinds of a define's `body.fragments` that are not
/// plain text, a macro reference and a directive word by their spelling.
fn fragment_macro_tokens(fragments: &[PgenValue<'_>]) -> Vec<String> {
    let mut tokens = Vec::new();
    for fragment in fragments {
        match field(fragment, "kind").and_then(as_str).unwrap_or("") {
            kind @ ("stringize" | "triple_stringize" | "escaped_quote" | "token_paste") => tokens.push(kind.to_string()),
            "macro_reference" | "directive" => {
                let spelling = field(fragment, "body").and_then(as_array).and_then(|parts| parts.last()).and_then(as_str).unwrap_or("");
                tokens.push(spelling.to_string());
            }
            _ => {}
        }
    }
    tokens
}

/// The counts of one [`readers_differential`] run: per class of difference, how many texts and the first of them.
#[derive(Default)]
struct ReadersCount {
    texts: usize,
    both_accept: usize,
    both_refuse: usize,
    defines_read: usize,
    classes: BTreeMap<&'static str, (usize, Vec<String>)>,
    /// the same classes over the texts that hold a backslash before something other than a line end: an escaped
    /// identifier or an escape, on which the grammar and the two readers part
    /// (`SV-CORPUS-GRAD.13c.2v.54`, ledger `SVPP-0050`)
    after_a_backslash: BTreeMap<&'static str, (usize, Vec<String>)>,
    /// the filler under read holds such a backslash
    backslash: bool,
}

impl ReadersCount {
    fn differs(&mut self, class: &'static str, row: impl FnOnce() -> String) {
        let entry = if self.backslash { self.after_a_backslash.entry(class).or_default() } else { self.classes.entry(class).or_default() };
        entry.0 += 1;
        let rows = env::var("PGEN_SVPP_READERS_ROWS").ok().and_then(|n| n.parse().ok()).unwrap_or(6usize);
        if entry.1.len() < rows {
            entry.1.push(row());
        }
    }

    fn line(&self, profile: &str, max_len: usize) -> String {
        let classes: Vec<String> = self.classes.iter().map(|(class, (count, _))| format!("{class}={count}")).collect();
        let after: Vec<String> = self.after_a_backslash.iter().map(|(class, (count, _))| format!("{class}={count}")).collect();
        format!(
            "SVPP-READERS: profile={profile} strings_up_to={max_len} texts={} both_accept={} both_refuse={} defines_read={} differences={} {} | after_a_backslash={} {}",
            self.texts,
            self.both_accept,
            self.both_refuse,
            self.defines_read,
            self.classes.values().map(|(count, _)| count).sum::<usize>(),
            classes.join(" "),
            self.after_a_backslash.values().map(|(count, _)| count).sum::<usize>(),
            after.join(" ")
        )
    }
}

/// `SV-CORPUS-GRAD.13c.2v.50` item 4, `.13c.2v.52` item 3 and `.13c.2v.53` item 3 — three readers of one text.
/// Every string over `alphabet` up to `max_len` symbols is placed as [`differential_texts`] places it, and:
///
/// - **the two readers**: the stage reader and the tree reader accept the same texts, expand them to the same
///   text and refuse the others with the same code;
/// - **the rendered text**: a define's macro text rendered from the tree's fragments and cut is the text the
///   service's define reader keeps;
/// - **the tokens**: the tree's fragments hold the macro-text tokens the standard's sentences give for the
///   text the service keeps ([`reference_macro_tokens`]): a token the service cut as a comment and the tree
///   holds, or the reverse, is a difference;
/// - **the substitution**: the function-like macro's expansion holds its actual once per use of the formal
///   outside a string literal and a comment, by the same sentences.
///
/// `head` stands before every string: a fixed opening (a `` `" ``, say) lets strings of five symbols reach a text of
/// six, which the class found by release 1.0.21's second chain needs (a macro string, `//`, a triple-quoted string
/// over a line end, the closing token).
fn readers_differential(profile: &str, head: &str, alphabet: &[&str], max_len: usize) -> ReadersCount {
    let mut count = ReadersCount::default();
    let svpp = svpp_profile(Some(profile)).expect("a svpp profile");
    let lrm_2023 = profile.starts_with("sv_2023");
    let version = version_for_profile(Some(profile));
    for filler in strings_over(alphabet, max_len) {
        let filler = format!("{head}{filler}");
        let bytes = filler.as_bytes();
        // a backslash before something other than a line end, the one of the token `\`" apart
        count.backslash = (0..bytes.len())
            .any(|k| bytes[k] == b'\\' && bytes.get(k + 1) != Some(&b'\n') && !(k > 0 && bytes[k - 1] == b'`' && bytes[k + 1..].starts_with(b"`\"")));
        for (form, text) in differential_texts(&filler) {
            count.texts += 1;
            let stage = service_reading(&text, Engine::Stage, profile);
            let tree = service_reading(&text, Engine::Tree, profile);
            match (&stage, &tree) {
                (Reading::Panicked(message), _) | (_, Reading::Panicked(message)) => {
                    count.differs("a_reader_panics", || format!("{form} {text:?}: {}", message.chars().take(100).collect::<String>()))
                }
                (Reading::Accepted(a), Reading::Accepted(b)) if a == b => count.both_accept += 1,
                (Reading::Accepted(a), Reading::Accepted(b)) => {
                    count.differs("the_readers_expand_to_two_texts", || format!("{form} {text:?}: stage {a:?}, tree {b:?}"))
                }
                (Reading::Refused(a), Reading::Refused(b)) if a == b => count.both_refuse += 1,
                (Reading::Refused(a), Reading::Refused(b)) => {
                    count.differs("the_readers_refuse_with_two_codes", || format!("{form} {text:?}: stage {a}, tree {b}"))
                }
                // `.13c.2v.58` (release 1.0.23): the tree reader refuses a usage as one of an undefined macro where the
                // older reader expands the text. That is no leniency of the older reader: the two read another name or
                // another extent for a define. Through 1.0.22 such texts were counted in the class below, pinned as the
                // older reader's own, and 16 per edition of the bytes population were `SVPP-0055`'s.
                (Reading::Accepted(a), Reading::Refused(b)) if b == "E_SVPP_UNDEFINED_MACRO" => {
                    count.differs("the_tree_calls_undefined_a_macro_the_stage_expands", || format!("{form} {text:?}: stage {a:?}, tree {b}"))
                }
                (Reading::Accepted(a), Reading::Refused(b)) => {
                    count.differs("the_stage_accepts_and_the_tree_refuses", || format!("{form} {text:?}: stage {a:?}, tree {b}"))
                }
                (Reading::Refused(a), Reading::Accepted(b)) => {
                    count.differs("the_tree_accepts_and_the_stage_refuses", || format!("{form} {text:?}: stage {a}, tree {b:?}"))
                }
            }
            if !form.ends_with("macro text") {
                continue;
            }
            // the define as the grammar's tree holds it, and as the service's define reader keeps it
            let arena = NodeArena::new();
            let Ok(items) = parse_items(&text, &arena, svpp) else { continue };
            let Some(item) = items.iter().find(|item| item.kind == "define") else { continue };
            let raw = &text[item.range.clone()];
            // the kept text as the service keeps it: its joiner's text, with what that joiner knows of it (`SVPP-0052`)
            let (joined, joins) =
                join_physical_lines_marked(raw.trim_start_matches([' ', '\t']), lrm_2023, Standard::of_profile(Some(profile)));
            let Some((_, rest)) = parse_directive_line(&joined) else { continue };
            let rest_joins = joins.shifted(rest.as_ptr() as usize - joined.as_ptr() as usize);
            let Ok((_, definition)) = parse_define_directive_joined(rest, &rest_joins, lrm_2023, version) else { continue };
            count.defines_read += 1;
            let fragments =
                item.body.as_ref().and_then(|body| field(body, "body")).and_then(|inner| field(inner, "fragments")).and_then(as_array).unwrap_or(&[]);
            // the fragments as they were written (a continuation is its backslash and its line end), then the define
            // reader's own joiner: what a line end becomes is the reader's question, not this renderer's. Through
            // release 1.0.21 the continuation was rendered here and one inside a lexeme was replaced by a line end,
            // which ate a backslash that stood before a continuation (`a \\\\` at a line's end) and knew nothing of
            // 1800-2023's rule for a continuation inside a string literal.
            let mut written = String::new();
            for fragment in fragments {
                if let Some(body) = field(fragment, "body") {
                    render_value(body, &mut written);
                }
            }
            // the define's end with its line end: a continuation before it is one only with a line after it
            if let Some(end) = item.body.as_ref().and_then(|body| field(body, "end")).and_then(as_str) {
                written.push_str(end);
            }
            let (rendered_text, rendered_joins) = join_physical_lines_marked(&written, lrm_2023, Standard::of_profile(Some(profile)));
            // the define reader drops the line ends that close its text (the last of them a continuation's)
            let rendered = macro_text_kept(
                rendered_text.trim_end_matches(['\r', '\n']),
                &rendered_joins,
                Lex::of(lrm_2023, Standard::of_profile(Some(&profile))),
            );
            if rendered != definition.body {
                count.differs("the_rendered_text_is_not_the_kept_text", || format!("{form} {text:?}: kept {:?}, rendered {rendered:?}", definition.body));
            }
            // the service's kept text, its macro strings the ones it marked when it read the define
            let (kept_tokens, sites) = reference_macro_tokens(&definition.body, Some(&definition.marks), lrm_2023, "p");
            let tree_tokens = fragment_macro_tokens(fragments);
            if kept_tokens != tree_tokens {
                count.differs("the_tree_and_the_kept_text_hold_other_tokens", || {
                    format!("{form} {text:?}: kept {:?} reads {kept_tokens:?}, the tree holds {tree_tokens:?}", definition.body)
                });
            }
            // `SV-CORPUS-GRAD.13c.2v.56` (ledger `SVPP-0052`): the sentences read from the text AS WRITTEN, by no
            // scanner and no joiner of this family: a macro string closes on its logical line. Through release
            // 1.0.23 this reference read the kept text alone and shared the service's blind spot for a line end.
            let (written_tokens, _) = reference_macro_tokens(&written, None, lrm_2023, "p");
            if written_tokens != tree_tokens {
                count.differs("the_tree_and_the_text_as_written_hold_other_tokens", || {
                    format!("{form} {text:?}: as written {written:?} reads {written_tokens:?}, the tree holds {tree_tokens:?}")
                });
            }
            // where the define took the next line too, the usage is macro text and nothing is expanded
            if form == "function-like macro text"
                && &text[item.range.end..] == "z `F(1) z\n"
                && let (Reading::Accepted(expanded), Reading::Accepted(_)) = (&stage, &tree)
            {
                let ones = expanded.matches('1').count();
                if ones != sites {
                    count.differs("the_actual_is_substituted_elsewhere", || {
                        format!("{form} {text:?}: kept {:?} holds {sites} use(s) of the formal, the expansion {expanded:?} holds the actual {ones} time(s)", definition.body)
                    });
                }
            }
        }
    }
    count
}

/// What [`a_defines_lines_do_not_depend_on_the_lines_after_it`] counts over one population: the defines read, and
/// the texts where a line put after a define changed the define's own lines, with the first of them.
fn defines_that_read_on(profile: &str, head: &str, alphabet: &[&str], max_len: usize) -> (usize, usize, Vec<String>) {
    // Each line is a define, and each holds what closes something a define above it may have left open under some
    // reading: three quotation marks and then a `"; a `"; a `"""; the end of a block comment inside a string
    // literal. A line is used under the profiles where it is a define alone (1364-2005 has no `").
    // Since release 1.0.25 (`.13c.2v.65`) the first line is a define alone under 1800-2017 only: under 1800-2023 its
    // three quotation marks open a triple-quoted literal that takes its first `", and its last `" closes nothing
    // (`macro_text_split_across_string`). The fifth line holds the same closers and is a define alone under 1800-2023
    // only, where the two last `" are one macro string; under 1800-2017 its last `" closes nothing.
    const AFTER: [&str; 5] = [
        "`define K \"\"\" `\" \"\"\" `\"\n",
        "`define K `\" a `\"\n",
        "`define K `\"\"\" a `\"\"\"\n",
        "`define K \"*/\" \"\"\"\"\"\"\n",
        "`define K \"\"\" `\" \"\"\" `\" `\"\n",
    ];
    let svpp = svpp_profile(Some(profile)).expect("a svpp profile");
    let first_item = |text: &str| -> Option<(String, std::ops::Range<usize>)> {
        let arena = NodeArena::new();
        let items = parse_items(text, &arena, svpp).ok()?;
        items.first().map(|item| (item.kind.to_string(), item.range.clone()))
    };
    let after: Vec<&str> =
        AFTER.into_iter().filter(|line| matches!(first_item(line), Some((kind, range)) if kind == "define" && range.end == line.len())).collect();
    // under 1364-2005 the first line is one too: each of its backticks stands inside a string literal there
    assert_eq!(after.len(), if profile == "verilog_2005" { 2 } else { 4 }, "the lines that are defines alone under {profile}: {after:?}");
    let (mut defines, mut read_on, mut first) = (0usize, 0usize, Vec::new());
    for filler in strings_over(alphabet, max_len) {
        let alone = format!("`define M {head}{filler}\n");
        let Some((kind, own)) = first_item(&alone) else { continue };
        if kind != "define" {
            continue;
        }
        defines += 1;
        for &line in &after {
            let joined = format!("{alone}{line}");
            let after = first_item(&joined);
            if after.as_ref().is_none_or(|(kind, range)| kind != "define" || *range != own) {
                read_on += 1;
                if first.len() < 6 {
                    first.push(format!("{joined:?}: alone the define is {:?}, and here {after:?}", &alone[own.clone()]));
                }
            }
        }
    }
    (defines, read_on, first)
}

/// `SV-CORPUS-GRAD.13c.2v.52` (release 1.0.21) — a define's lines do not depend on the lines after it. A text that
/// parses alone and opens with a define is followed by one more define; the first define keeps its lines, and the
/// two parse. The populations are the tokens of macro text ([`the_two_readers_and_the_tree_read_every_short_text_alike`])
/// and the `lines` one, under the four profiles.
///
/// RED on the release's first two builds, measured on the second chain's release probe: `` `define M `" /*"*/
/// """G""" `` is a define alone, and with `` `define N `""" a `""" `" `` two lines below it the first define took
/// all three (`macro_string_piece_2023` read a triple-quoted string that crossed lines, so the parser tried a macro
/// string as far as the next three quotation marks of the file). The chain's round trip met it in one joined file of
/// generated samples of twelve, 2 h 36 min in. This test meets the shape in every build.
#[test]
fn a_defines_lines_do_not_depend_on_the_lines_after_it() {
    const TOKENS: [&str; 10] = ["`\"", "\"", "//", "/*", "*/", "p", " ", "\\\n", "`\\`\"", "``"];
    const LINES: [&str; 6] = ["//", "\"\"\"", "\n", "`\"", "/*", "*/"];
    const QUOTED: [&str; 7] = ["`\"", "\"", "\"\"\"", "`\"\"\"", "/*", "*/", "G"];
    let mut failed = Vec::new();
    for profile in ["verilog_2005", "sv_2017", "sv_2023", "sv_2023_tolerant"] {
        for (name, head, alphabet, max_len) in [("tokens", "", &TOKENS[..], 3), ("lines", "`\"", &LINES[..], 4), ("quoted", "`\" ", &QUOTED[..], 4)] {
            let (defines, read_on, first) = defines_that_read_on(profile, head, alphabet, max_len);
            println!("SVPP-DEFINE-LINES: profile={profile} alphabet={name} strings_up_to={max_len} defines={defines} read_on={read_on}");
            if read_on != 0 {
                failed.push(format!("{profile} {name}: {read_on} of {defines} defines read on; first {first:?}"));
            }
        }
    }
    assert!(failed.is_empty(), "a define read on into the lines after it\n{}", failed.join("\n"));
}

/// [`readers_differential`] as an instrument: `PGEN_SVPP_READERS_ALPHABET` (the symbols separated by spaces; `\n`
/// for a line end, `SP` for a space), `PGEN_SVPP_READERS_LEN` (default 3), `PGEN_SVPP_READERS_PROFILE` (default
/// `sv_2023`), `PGEN_SVPP_READERS_HEAD` (a text before every string, written like a symbol; default none) and
/// `PGEN_SVPP_READERS_ROWS` (the texts printed per class, default 6). It prints one `SVPP-READERS:` line and the
/// first texts of each class of difference.
/// `SV-CORPUS-GRAD.13c.2v.67` (ledger `SVPP-0065`) — a block the compiler ignores, judged alike by both readers. What
/// the compiler ignores "shall still follow the SystemVerilog lexical conventions" (1800-2017 / 1800-2023 §22.6; the
/// Verilog HDL conventions, 1364-2005 §19.4), and nothing after the preprocessor reads an ignored line: the reader's
/// verdict on it is the verdict. Each short text of two alphabets stands in a block whose condition is false, as a
/// line of text, as a define's text, inside a define's macro string and on the line a define's continuation carries
/// (the last two since `.13c.2v.68`), under the three editions. A text the readers judge apart is counted in a
/// class; a class is open where a row pins it, and a count that moves fails the test until its texts are read.
/// (Where both refuse with two codes, or both accept, the verdict is one and nothing is counted: the codes are the
/// standing differential's business.)
#[test]
fn the_two_readers_judge_an_ignored_block_alike() {
    const BYTES: [&str; 9] = ["\u{e9}", "\"", "`", "/", "*", "\\", "\n", "p", "("];
    const TOKENS: [&str; 10] = ["`\"", "\"", "//", "/*", "*/", "p", " ", "\\\n", "`\\`\"", "``"];
    // (alphabet, profile, class, texts), every count open. Service 1.1.9 (`.13c.2v.67`, ledger `SVPP-0065`) brought the texts
    // the older reader passed and the default reader refused from 6,506 / 6,390 / 6,201 bytes and 1,053 / 918 / 723 tokens
    // (svpp 1.0.25 with service 1.1.8) to 0 / 0 / 0 and 0 / 3 / 2, and left 22 / 21 / 21 bytes and 4 / 0 / 19 tokens the
    // other way. Svpp 1.0.26 with service 1.1.10 (`.13c.2v.68`) reads a define the compiler ignores as it would extend
    // compiled, by the lexical conventions and the edition's macro-text tokens, in both readers: every one of those counts
    // is 0, and the instrument reads two forms more (inside a macro string; on a define's continued line), 29,524 bytes and
    // 4,444 tokens per edition. One class stayed open, under the two 1800 editions only, 11 bytes each: a macro string whose
    // line ends in two backslashes (`` `define M `"\\ `` and `` `" `` on the next line), where the grammar reads an escaped
    // backslash and a bare line end and the older reader continued the define. Svpp 1.0.27 with service 1.1.11
    // (`.13c.2v.70`, ledger `SVPP-0068`) reads the run as the grammar does in both readers: inside a string literal or a
    // macro string only an odd run of backslashes continues the line (1800-2023 §5.9.1), and that class is 0. Every count
    // is 0 under the three editions, and none is open.
    const OPEN: [(&str, &str, &str, usize); 0] = [];
    let forms = |filler: &str| -> [(&'static str, String); 4] {
        [
            ("ignored line of text", format!("`ifdef X\nx {filler} y\n`endif\n")),
            ("ignored macro text", format!("`ifdef X\n`define M {filler}\n`endif\n")),
            // `.13c.2v.68`: inside a macro string, and on the second line of a define a continuation carries
            ("ignored macro string", format!("`ifdef X\n`define M `\"{filler}`\"\n`endif\n")),
            ("ignored continued define", format!("`ifdef X\n`define M a \\\n{filler}\n`endif\n")),
        ]
    };
    let mut wrong = Vec::new();
    for (name, alphabet, max_len) in [("bytes", &BYTES[..], 4), ("tokens", &TOKENS[..], 3)] {
        for profile in ["verilog_2005", "sv_2017", "sv_2023"] {
            let mut classes: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
            let mut by_code: BTreeMap<String, (usize, String)> = BTreeMap::new();
            let mut texts = 0usize;
            for filler in strings_over(alphabet, max_len) {
                for (form, text) in forms(&filler) {
                    texts += 1;
                    let stage = service_reading(&text, Engine::Stage, profile);
                    let tree = service_reading(&text, Engine::Tree, profile);
                    let class = match (&stage, &tree) {
                        (Reading::Panicked(_), _) | (_, Reading::Panicked(_)) => "a_reader_panics",
                        (Reading::Accepted(_), Reading::Accepted(_)) | (Reading::Refused(_), Reading::Refused(_)) => continue,
                        (Reading::Accepted(_), Reading::Refused(_)) => "the_stage_accepts_and_the_tree_refuses",
                        (Reading::Refused(_), Reading::Accepted(_)) => "the_tree_accepts_and_the_stage_refuses",
                    };
                    let entry = classes.entry(class).or_default();
                    entry.0 += 1;
                    if entry.1.len() < 4 {
                        entry.1.push(format!("{form} {text:?}: stage {stage:?}, tree {tree:?}"));
                    }
                    // the refusing reader's code, and the form, per class: what kind of breach each text holds
                    let code = match (&stage, &tree) {
                        (_, Reading::Refused(c)) | (Reading::Refused(c), _) => c.clone(),
                        _ => String::new(),
                    };
                    let kind = by_code.entry(format!("{class} {form} {code}")).or_insert_with(|| (0, format!("{text:?}")));
                    kind.0 += 1;
                }
            }
            let line: Vec<String> = classes.iter().map(|(class, (n, _))| format!("{class}={n}")).collect();
            println!("SVPP-IGNORED-BLOCK: profile={profile} alphabet={name} strings_up_to={max_len} texts={texts} {}", line.join(" "));
            for (key, (n, first)) in std::mem::take(&mut by_code) {
                println!("   by_code {key}: {n}, first {first}");
            }
            for (class, (_, first)) in &classes {
                for row in first {
                    println!("   {class}: {row}");
                }
            }
            for class in ["a_reader_panics", "the_stage_accepts_and_the_tree_refuses", "the_tree_accepts_and_the_stage_refuses"] {
                let read = classes.get(class).map_or(0, |(n, _)| *n);
                let pinned = OPEN.iter().find(|(a, p, c, _)| *a == name && *p == profile && *c == class).map_or(0, |row| row.3);
                if read != pinned {
                    wrong.push(format!("{name}/{profile}/{class}: read {read}, pinned {pinned}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "a count moved; read its texts before a pin moves: {wrong:?}");
}

/// Every text of a population with what each reader makes of it, one `READING` line per text: the instrument for
/// comparing two builds text by text (`SV-CORPUS-GRAD.13c.2v.56`). [`readers_census`] prints the texts on which the
/// readers differ; a text that both accepted and both now refuse is in none of its classes, before or after. The
/// environment is [`readers_census`]'s.
#[test]
#[ignore = "an instrument: PGEN_SVPP_READERS_ALPHABET / _LEN / _PROFILE / _HEAD, run by hand"]
fn readers_dump() {
    let written = env::var("PGEN_SVPP_READERS_ALPHABET").expect("PGEN_SVPP_READERS_ALPHABET=<symbols separated by spaces>");
    let symbols: Vec<String> = written.split(' ').filter(|s| !s.is_empty()).map(|s| s.replace("\\n", "\n").replace("SP", " ")).collect();
    let alphabet: Vec<&str> = symbols.iter().map(String::as_str).collect();
    let max_len: usize = env::var("PGEN_SVPP_READERS_LEN").ok().and_then(|n| n.parse().ok()).unwrap_or(3);
    let profile = env::var("PGEN_SVPP_READERS_PROFILE").unwrap_or_else(|_| "sv_2023".to_string());
    let head = env::var("PGEN_SVPP_READERS_HEAD").unwrap_or_default().replace("\\n", "\n").replace("SP", " ");
    for filler in strings_over(&alphabet, max_len) {
        for (form, text) in differential_texts(&format!("{head}{filler}")) {
            let stage = service_reading(&text, Engine::Stage, &profile);
            let tree = service_reading(&text, Engine::Tree, &profile);
            println!("READING\t{form}\t{text:?}\t{stage:?}\t{tree:?}");
        }
    }
}

#[test]
#[ignore = "an instrument: PGEN_SVPP_READERS_ALPHABET / _LEN / _PROFILE, run by hand"]
fn readers_census() {
    let written = env::var("PGEN_SVPP_READERS_ALPHABET").expect("PGEN_SVPP_READERS_ALPHABET=<symbols separated by spaces>");
    let symbols: Vec<String> = written.split(' ').filter(|s| !s.is_empty()).map(|s| s.replace("\\n", "\n").replace("SP", " ")).collect();
    let alphabet: Vec<&str> = symbols.iter().map(String::as_str).collect();
    let max_len: usize = env::var("PGEN_SVPP_READERS_LEN").ok().and_then(|n| n.parse().ok()).unwrap_or(3);
    let profile = env::var("PGEN_SVPP_READERS_PROFILE").unwrap_or_else(|_| "sv_2023".to_string());
    let head = env::var("PGEN_SVPP_READERS_HEAD").unwrap_or_default().replace("\\n", "\n").replace("SP", " ");
    let count = readers_differential(&profile, &head, &alphabet, max_len);
    println!("{} head={head:?}", count.line(&profile, max_len));
    for (class, (_, first)) in &count.classes {
        for row in first {
            println!("   {class}: {row}");
        }
    }
    for (class, (_, first)) in &count.after_a_backslash {
        for row in first {
            println!("   after_a_backslash {class}: {row}");
        }
    }
}

/// Both readers on written texts, for a question the enumeration raised: `PGEN_SVPP_READ_TEXTS` names a file
/// with one text per line, written with `\n` for a line end and `\\` for a backslash; `PGEN_SVPP_READ_PROFILE`
/// (default `sv_2023`). It prints one `SVPP-READING:` line per text and reader.
#[test]
#[ignore = "an instrument: PGEN_SVPP_READ_TEXTS / _PROFILE, run by hand"]
fn readers_read() {
    let list = env::var("PGEN_SVPP_READ_TEXTS").expect("PGEN_SVPP_READ_TEXTS=<one escaped text per line>");
    let profile = env::var("PGEN_SVPP_READ_PROFILE").unwrap_or_else(|_| "sv_2023".to_string());
    for written in fs::read_to_string(&list).expect("read the texts").lines().filter(|line| !line.trim().is_empty()) {
        let (mut text, mut chars) = (String::new(), written.chars());
        while let Some(c) = chars.next() {
            match (c, c == '\\') {
                (_, true) => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some('\\') => text.push('\\'),
                    Some(other) => {
                        text.push('\\');
                        text.push(other);
                    }
                    None => text.push('\\'),
                },
                _ => text.push(c),
            }
        }
        for engine in [Engine::Stage, Engine::Tree] {
            println!("SVPP-READING: profile={profile} reader={engine:?} text={written} reads={:?}", service_reading(&text, engine, &profile));
        }
    }
}

/// `SV-CORPUS-GRAD.13c.2v.50` item 4, `.13c.2v.52` item 3 and `.13c.2v.53` item 3 (release 1.0.21) — the two readers
/// and the grammar's tree read every short text alike ([`readers_differential`]). Two alphabets, strings of up to
/// four symbols, 1800-2017 and 1800-2023: the bytes a reader stumbles on (a character of two bytes, a quotation
/// mark, a backtick, a slash, a star, a backslash, a line end, the formal's name, a parenthesis), and the tokens
/// of macro text as wholes (`` `" ``, a quotation mark, both comment openers, a comment's close, the formal, a
/// space, a continuation, `` `\`" `` and a paste), which reach a macro string and what stands in it.
///
/// RED on release 1.0.20, measured on its source (2026-11-16). With the tokens alphabet the stage reader refused 27
/// texts the tree reader accepts, under both editions: after a usage whose list crossed a line inside a block
/// comment it took the next lines for comment text (`SVPP-0045`). Under `sv_2023` the two readers expanded 4 texts
/// to two texts: the stage's question "does this define end inside a block comment" knew no macro string
/// (`SVPP-0044`). The actual was substituted where the standard has no use of the formal, or not where it has one,
/// in 56 texts under `sv_2017` and 28 under `sv_2023`: a formal named in a block comment (`SVPP-0047`), a formal
/// after the string `"`"` (`SVPP-0048`), a paste before a quotation mark read as a `` `" `` (`SVPP-0046`). And the
/// tree held other tokens than the kept text in 174 and 212 texts, of which 112 and 114 are left: a comment after a
/// macro string that ran over two lines or that nothing closed (`SVPP-0043`), and `//` between two `` `" ``, which the
/// tree read as a comment (`SVPP-0044`).
///
/// What is still open is counted and owned, and its counts are pinned here: a count that moves, up or down,
/// fails the test until the texts have been read. `the_stage_accepts_and_the_tree_refuses` and
/// `the_readers_refuse_with_two_codes`: the older reader passes on text the lexical conventions refuse, and names
/// another code where both refuse; no text the default reader accepts is among them. On the text it emits, the
/// SystemVerilog parser refuses what the older reader passed, so the verdict of the whole front end is a refusal and
/// these classes are the two readers' business. (Through `PGEN-SV-CORPUS-GRAD-0527` this comment said the older
/// reader "is retired with `SVPP-EXPANSION.9.3`"; the expansion contract keeps it selectable, and a build without the
/// preprocessor parser uses it alone.) In a block the compiler ignores, nothing reads the text after the reader, and
/// the older reader's pass is the verdict: [`the_two_readers_judge_an_ignored_block_alike`], ledger `SVPP-0065`.
///
/// Closed by release 1.0.22 (`SV-CORPUS-GRAD.13c.2v.54`), with their classes at 0 since. A string literal continued
/// over a line in macro text is one literal in the tree (`SVPP-0049`: 112 and 114 texts of the tokens population
/// through 1.0.21). A backslash immediately before a line end continues the line wherever it stands, and a
/// backslash before anything else begins an escaped name, to white space or to a backtick that begins a token: a
/// quotation mark, `//` and `/*` in it open nothing, a formal named in it is replaced (`SVPP-0050`: after a backslash
/// 222 and 234 substitutions the reference denied, 108 and 134 texts the readers expanded two ways, 44 and 44 where
/// the tree held other tokens, 3 and 3 the older reader refused alone). The reference read an escaped name as closed
/// to substitution until then, which the corpus's six escaped names built from a formal refute.
///
/// Closed by release 1.0.23 (`SV-CORPUS-GRAD.13c.2v.58`, ledger `SVPP-0055`): a usage whose escaped name is followed
/// by a backslash at the line's end. The grammar's lexeme of such a name ran to white space and took the backslash,
/// so the default reader ended the define at its line; the older reader continued it. Through 1.0.22 this test pinned
/// three texts per edition after a backslash, the one string `` \`\\ `` whose name is empty once its last backslash
/// continues the line. Sixteen more per edition stood unseen in `the_stage_accepts_and_the_tree_refuses`:
/// `` `define M `\X\ `` at a line's end and a usage of `M` on the next line, for each of the alphabet's eight
/// symbols X that are no line end, as object-like and as function-like text. The default reader named the macro
/// `\X\`, ended the define, and refused the next line's usage of an undefined macro: a legal text refused, counted
/// in a class this comment called the older reader's alone. Both readers continue the define now (those 16 are
/// `both_accept`), and the string with the empty name is refused by the grammar as `` `\ `` before white space is
/// (the older reader passes it: 2 texts of that class). Two texts of the tokens population under 1800-2023 are the
/// joined text's: `` `"" ``, a continuation and a quotation mark are joined to `` `""" ``, one token, where the tree
/// holds a `` `" `` and a string literal (`SVPP-0052`, the next paragraph's family).
///
/// A third population since the release's second chain (`lines`, 1800-2023): a `` `" ``, then up to five of `//`, three
/// quotation marks, a LINE END that no backslash precedes, `` `" `` and the two ends of a block comment. No earlier
/// alphabet held such a line end beside a token, and the chain's stop was there: a macro string that ran over line
/// ends through a triple-quoted string (the grammar's `macro_string_triple_string` closes it on its line now, and
/// `a_triple_quoted_string_that_crosses_a_line_stands_in_no_macro_string` holds the text). What this population
/// still reads is one family, counted and pinned: the service's define reader joins a define's lines and then finds
/// a macro string across a line end that a block comment carried, or in what is left once a block comment is
/// dropped, where the tree holds one `` `" `` and a comment (ledger `SVPP-0052`, leaf `.13c.2v.56`). It is
/// `the_tree_and_the_kept_text_hold_other_tokens`, `the_readers_expand_to_two_texts` and
/// `the_actual_is_substituted_elsewhere` of that population. A class is open where a row pins it, closed elsewhere.
///
/// Closed by release `1.0.24` (`.13c.2v.56`, ledger `SVPP-0052`; preprocessing service `1.1.6`): those three classes
/// read 0 (40, 8 and 3 texts through `1.0.23`), and the tokens population's 2. The macro strings of a define are
/// read once, with what the joiner of its lines knows, and each `` `" `` travels with what it is. Every text of the
/// tokens and the lines populations was read under both readers on the released source and on this one, and the two
/// sets compared text by text ([`readers_dump`]). What moved beside the family, each read:
/// - a refusal's code, for about 590 texts per edition of the tokens population: `` `\`" `` outside a macro string
///   and a `` `" `` after it were read as a macro string from the escaped quote's last two bytes, and the text was
///   then refused as a usage of an undefined macro; both readers refuse the tokens now (`E_SVPP_UNRESOLVED_BACKTICK`).
///   Twelve of them left `the_readers_refuse_with_two_codes`;
/// - the lines population under 1800-2023: 20 texts whose `/*` after a `` `" `` that stands alone is a comment now,
///   as the tree reads it, and is never closed: the older reader passes an unclosed comment (its class, +21), and
///   26 texts where a quotation mark that closes on no line is a character to the default reader, as to the
///   grammar, and the older reader refuses the define (two codes, +6).
///
/// Two populations since that release. `lines` runs under 1800-2017 too: on the released source it read 56 texts
/// in `the_tree_accepts_and_the_stage_refuses`, a define whose line ends inside a block comment (`.13c.2v.62`, ledger
/// `SVPP-0058`), which no profile of this test could see; 0 now. `continued` holds a quotation mark, a continuation,
/// a `` `" `` and a formal, at up to seven symbols: a string literal continued over a line inside a macro string
/// (the texts of `docs/tasks/artifacts/sv_corpus_grad/macro_string_on_its_logical_line/`). It found, on the
/// released source as on this one, a formal that is replaced inside a string literal that stands inside a macro
/// string (ledger `SVPP-0060`, leaf `.13c.2v.64`): 80 and 79 texts, one shape, pinned through service 1.1.6 and 0
/// since 1.1.7, which reads such a literal as a string literal.
///
/// The reference of `the_tree_and_the_kept_text_hold_other_tokens` reads the service's kept text with the marks the
/// service gave it. A second one, `the_tree_and_the_text_as_written_hold_other_tokens`, reads the sentences from
/// the text as written, with no scanner and no joiner of this family, against the grammar's tree: closed.
#[test]
fn the_two_readers_and_the_tree_read_every_short_text_alike() {
    const BYTES: [&str; 9] = ["\u{e9}", "\"", "`", "/", "*", "\\", "\n", "p", "("];
    const TOKENS: [&str; 10] = ["`\"", "\"", "//", "/*", "*/", "p", " ", "\\\n", "`\\`\"", "``"];
    const LINES: [&str; 6] = ["//", "\"\"\"", "\n", "`\"", "/*", "*/"];
    // `.13c.2v.56` (release 1.0.24): a string literal continued over a line beside a `" (six and seven symbols reach
    // `"p"\ + line end + "p`" and its neighbours, which the four symbols of the other populations do not)
    const CONTINUED: [&str; 4] = ["\"", "\\\n", "`\"", "p"];
    const CLOSED: [&str; 8] = [
        "a_reader_panics",
        "the_readers_expand_to_two_texts",
        "the_tree_accepts_and_the_stage_refuses",
        "the_rendered_text_is_not_the_kept_text",
        "the_tree_calls_undefined_a_macro_the_stage_expands",
        // closed by release 1.0.24 (`.13c.2v.56`, ledger `SVPP-0052`): a macro string closes on its logical line, and
        // what each `" is travels with the text. Through 1.0.23 the lines population held 40, 8 and 3 texts in the
        // first of these and in two classes beside it, and the tokens population 2.
        "the_tree_and_the_kept_text_hold_other_tokens",
        "the_actual_is_substituted_elsewhere",
        // the sentences read from the text as written, by no scanner of this family, against the grammar's tree
        "the_tree_and_the_text_as_written_hold_other_tokens",
    ];
    // (alphabet, profile, after a backslash, class, texts)
    // Service 1.1.7 (`.13c.2v.64`) moved 17 of these, each down: a define that leaves a macro string open is refused where it
    // is read, by both readers with one code, where its usage was refused with two or by one reader alone. Every text of
    // the four populations was compared on both builds before a pin was touched.
    // Service 1.1.11 (`.13c.2v.69`, `.13c.2v.70`) moved ten of these, each down, and no reading of the default reader:
    // `readers_dump` on both builds, every text of the four populations under both editions, 10,542 readings apart, each
    // the older reader's moving to the default reader's. A grave accent in a define's text that begins no token is
    // refused at the define as a malformed define, the grammar's code, where the older reader refused it at the usage
    // with another code (1,765 texts per edition, and 19 where it named an undefined macro) or accepted it before a
    // continuation (186 texts under 1800-2017, 528 under 1800-2023); and under 1800-2023 a define whose block comment
    // reaches the end of the text is refused (ledger `SVPP-0071`), which the older reader accepted (4,110 tokens, 2,150
    // lines). The class counts move by the test's own counting of those texts.
    // Service 1.1.13 (`.13c.2v.73`, ledger `SVPP-0074`) moved four of these, 354 to 382 and 452 to 484 in both editions: an
    // escaped name holds printable ASCII alone, so a backslash before `é` is a lone backslash and what follows the `é` (a
    // quotation mark with no pair, a comment opener) is read. 64 texts moved per edition, 62 in and two out; each reads as
    // the same text with a space after the backslash reads, in both readers and both editions, so none is a difference
    // of a new kind.
    const OPEN: [(&str, &str, bool, &str, usize); 20] = [
        ("bytes", "sv_2017", false, "the_readers_refuse_with_two_codes", 1586),
        ("bytes", "sv_2017", false, "the_stage_accepts_and_the_tree_refuses", 2030),
        ("bytes", "sv_2017", true, "the_readers_refuse_with_two_codes", 382),
        ("bytes", "sv_2017", true, "the_stage_accepts_and_the_tree_refuses", 484),
        ("bytes", "sv_2023", false, "the_readers_refuse_with_two_codes", 1588),
        ("bytes", "sv_2023", false, "the_stage_accepts_and_the_tree_refuses", 2031),
        ("bytes", "sv_2023", true, "the_readers_refuse_with_two_codes", 382),
        ("bytes", "sv_2023", true, "the_stage_accepts_and_the_tree_refuses", 484),
        ("tokens", "sv_2017", false, "the_readers_refuse_with_two_codes", 2904),
        ("tokens", "sv_2017", false, "the_stage_accepts_and_the_tree_refuses", 3271),
        ("tokens", "sv_2023", false, "the_readers_refuse_with_two_codes", 2850),
        ("tokens", "sv_2023", false, "the_stage_accepts_and_the_tree_refuses", 3272),
        ("lines", "sv_2017", false, "the_readers_refuse_with_two_codes", 4),
        ("lines", "sv_2017", false, "the_stage_accepts_and_the_tree_refuses", 1254),
        ("lines", "sv_2023", false, "the_readers_refuse_with_two_codes", 1586),
        // 1870 through service 1.1.7: release 1.0.25 with service 1.1.8 (`.13c.2v.65`, ledger `SVPP-0064`) moved 11 texts
        // out, each a quotation mark between two `""" that the stage read as a character and the tree refused; both readers
        // now refuse it with one code. None moved in; every text of the four populations compared on both builds.
        ("lines", "sv_2023", false, "the_stage_accepts_and_the_tree_refuses", 1065),
        // `the_actual_is_substituted_elsewhere` read 80 and 79 here through service 1.1.6, one shape: a formal named in a
        // string literal that stands inside a macro string was replaced (ledger `SVPP-0060`, closed by service 1.1.7)
        ("continued", "sv_2017", false, "the_readers_refuse_with_two_codes", 4295),
        ("continued", "sv_2017", false, "the_stage_accepts_and_the_tree_refuses", 6328),
        ("continued", "sv_2023", false, "the_readers_refuse_with_two_codes", 4355),
        // 6456 through service 1.1.7: one text out by the same reading (`SVPP-0064`)
        ("continued", "sv_2023", false, "the_stage_accepts_and_the_tree_refuses", 6455),
    ];
    let pinned = |name: &str, profile: &str, after: bool, class: &str| -> Option<usize> {
        OPEN.iter().find(|row| row.0 == name && row.1 == profile && row.2 == after && row.3 == class).map(|row| row.4)
    };
    let mut failed = Vec::new();
    // (name, the text before every string, alphabet, strings up to, profiles)
    let populations: [(&str, &str, &[&str], usize, &[&str]); 4] = [
        ("bytes", "", &BYTES[..], 4, &["sv_2017", "sv_2023"]),
        ("tokens", "", &TOKENS[..], 4, &["sv_2017", "sv_2023"]),
        // under 1800-2017 too since release 1.0.24: a line end beside `/*` there is `.13c.2v.62`'s defect, which
        // this population had no profile to see
        ("lines", "`\"", &LINES[..], 5, &["sv_2017", "sv_2023"]),
        ("continued", "", &CONTINUED[..], 7, &["sv_2017", "sv_2023"]),
    ];
    for (name, head, alphabet, max_len, profiles) in populations {
        for &profile in profiles {
            let count = readers_differential(profile, head, alphabet, max_len);
            println!("{} alphabet={name}", count.line(profile, max_len));
            for (after, classes) in [(false, &count.classes), (true, &count.after_a_backslash)] {
                let mut seen: Vec<&str> = classes.keys().copied().collect();
                seen.extend(OPEN.iter().filter(|row| row.0 == name && row.1 == profile && row.2 == after).map(|row| row.3));
                seen.sort_unstable();
                seen.dedup();
                for class in seen {
                    let texts = classes.get(class).map_or(0, |(texts, _)| *texts);
                    let first = classes.get(class).map(|(_, first)| first.as_slice()).unwrap_or(&[]);
                    let pin = pinned(name, profile, after, class);
                    let closed = class == "a_reader_panics" || (pin.is_none() && !after && CLOSED.contains(&class));
                    let want = if closed { 0 } else { pin.unwrap_or(0) };
                    if texts != want {
                        failed.push(format!(
                            "{name} {profile}{}: {class} reads {texts}, {} {want}; first {first:?}",
                            if after { " after a backslash" } else { "" },
                            if closed { "a closed class holds" } else { "pinned at" }
                        ));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "the readers differ where they did not: read the texts, then fix or re-pin\n{}", failed.join("\n"));
}
