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
//! - [`a_failed_rule_method_and_the_speculative_entry`] (a test, not an instrument) holds where a
//!   generated rule method that fails leaves the parser, and that the parser's `speculate` puts it
//!   back. The single reading of `conditions.rs` was written before `speculate` existed and picks
//!   its rules from the text ahead.
//! - [`clock_entry`] reads the same files through the grammar's two entries in one binary: `file`,
//!   the entry rule once per file, and `items`, `pp_item` driven once per item as the expander's
//!   item loop drives it. `PGEN_SVPP_ENTRY_LIST` (one path per line), `PGEN_SVPP_ENTRY_PROFILE`
//!   (default `sv_2017`), `PGEN_SVPP_ENTRY_MODE=file|items`, `PGEN_SVPP_ENTRY_REPEAT` (default 1).
//!   One mode per process, so the process's own counters (`/usr/bin/time -l`) belong to that mode.
//!   `PGEN_SVPP_ENTRY_DIGEST=1` also prints a digest of every item's kind and body, so two modes or
//!   two parsers are held to the same values and not only to the same counts; it adds work, so a
//!   clocked run leaves it off.

use super::super::keyword_versions::version_for_profile;
use super::super::preprocessing_service::{Engine, PreprocessContext, preprocess};
use super::super::preprocessor::{
    macro_text_for_edition, normalize_macro_body_for_directives, parse_define_directive,
    parse_directive_line, strip_line_comments_from_macro_text,
};
use super::conditions::readings;
use super::fragments::{as_array, as_str, field, render_fragments, render_value};
use super::tree::{Lines, join_physical_lines, parse_items, svpp_profile};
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
         texts_abandoned={} reread_under_the_whole_rule_reading={}",
        profile, readings_differ, read_once, reread_under_once, abandoned, reread_under_whole
    );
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
    assert!(matches!(mode.as_str(), "file" | "items"), "PGEN_SVPP_ENTRY_MODE=file|items");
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
            } else {
                parse_items(text, &arena, svpp).ok().map(|items| {
                    if digest_on {
                        for item in &items {
                            fold(item.kind, item.body.as_ref());
                        }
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
    println!(
        "SVPP-ENTRY-CLOCK profile={} mode={} files={} unread={} repeat={} tiled={} not_tiled={} items={} bytes={} parse_ms={} digest={}",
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
        if digest_on { format!("{:016x}", digest) } else { "off".to_string() }
    );
}
