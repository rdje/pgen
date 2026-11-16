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
    macro_text_for_edition, normalize_macro_body_for_directives, parse_define_directive,
    arg_list_end_with_strings_crossing_lines, parse_directive_line, parse_macro_invocation_arg_ranges,
    strip_line_comments_from_macro_text,
};
use super::conditions::{Pieces, read_items_once, readings};
use super::fragments::{as_array, as_str, field, render_fragments, render_value};
use super::tree::{Item, Lines, join_physical_lines, parse_items, svpp_profile};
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
                    let joined = join_physical_lines(raw.trim_start_matches([' ', '\t']), lrm_2023);
                    let line_no = lines.line_of(item.range.start);
                    let Some((_, rest)) = parse_directive_line(&joined) else {
                        f_refused += 1;
                        continue;
                    };
                    let scanned = match parse_define_directive(rest, lrm_2023, version) {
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
                    let rendered = normalize_macro_body_for_directives(&strip_line_comments_from_macro_text(
                        &macro_text_for_edition(rendered_text.trim_start(), lrm_2023),
                    ));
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

/// `SV-CORPUS-GRAD.13c.2v.51` (release 1.0.21; ledger `SVPP-0042`) — the service returns. Every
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
