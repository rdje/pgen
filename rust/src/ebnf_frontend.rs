use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::ast_pipeline::runtime_logger_box;
use crate::ast_pipeline::unified_semantic_ast::{decode_code_point_escape, decode_one_character_escape};
#[cfg(has_generated_ebnf_parser)]
use crate::ebnf_generated_parser::EbnfParser;

/// Parse an EBNF file with the Rust-generated EBNF parser and emit an
/// in-memory JSON envelope compatible with the existing raw_ast pipeline input.
pub fn parse_ebnf_file_to_raw_ast_envelope(path: &str) -> Result<Value> {
    // EBNF-FRONTEND-SILENT-TRUNCATION.5: a grammar is USER-AUTHORED text, read through the same
    // decoder as every other user source (`pgen::source_text`, SV-CORPUS-GRAD.12c.1): UTF-8 with or
    // without BOM, UTF-16 with BOM, else ISO-8859-1 byte-per-char. Until this change all four grammar
    // readers called `fs::read_to_string`, so a `©` in a Latin-1 header comment refused the whole file
    // ("stream did not contain valid UTF-8", measured). Corruption (a UTF-8 BOM over invalid bytes, an
    // odd-length UTF-16 body) is still refused, with an offset. The decoder's one-line notice goes to
    // stderr, as its contract asks.
    let decoded = crate::source_text::read_source_file(path)
        .with_context(|| format!("failed to read EBNF input file '{}'", path))?;
    if let Some(notice) = decoded.non_utf8_notice(path) {
        eprintln!("{notice}");
    }
    let input = decoded.text;
    let grammar_name = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("unknown")
        .to_string();
    parse_ebnf_text_to_raw_ast_envelope(&input, &grammar_name, Some(path))
}

pub fn parse_ebnf_text_to_raw_ast_envelope(
    input: &str,
    grammar_name: &str,
    source_file: Option<&str>,
) -> Result<Value> {
    // LANG-CAPABILITY-AUDIT.7 — resolve `include(…)` / `include_dir(…)` directives into
    // the rule set before anything downstream sees it. Every EBNF consumer in the
    // repository funnels through this function or its file-reading sibling, so
    // composing here is what makes include support universal rather than per-caller.
    let (scanned_rules, included_files) = scan_rules_with_includes(input, source_file)?;
    let mut raw_ast = Vec::with_capacity(scanned_rules.len());
    for rule in &scanned_rules {
        raw_ast.push(convert_scanned_rule(rule)?);
    }
    // The meta-grammar has the last word, after the reading above, whose refusals name the rule and the remedy.
    verify_with_meta_grammar(input, source_file.unwrap_or("<memory>"))?;
    for file in &included_files {
        verify_with_meta_grammar(&file.text, &file.path.display().to_string())?;
    }

    let source_file_value = source_file.unwrap_or("<memory>");

    Ok(json!({
        "grammar_name": grammar_name,
        "metadata": {
            "format": "raw_ast",
            "source_format": "ebnf_rust_frontend",
            "generator": "ebnf.rs + rust_raw_ast_adapter",
            "generated_at": Utc::now().to_rfc3339(),
            "source_file": source_file_value,
            "description": "Raw AST envelope produced in-memory from Rust EBNF parser output",
            "next_step": "Apply Rust AST pipeline transform_from_raw_ast"
        },
        "raw_ast": raw_ast
    }))
}

/// Ask the parser generated from `grammars/ebnf.ebnf` about one grammar file. `ebnf.ebnf` defines the notation, so a text
/// that its parser refuses is no grammar, whatever the hand-written reading above made of it.
///
/// Until 2026-12-16 the answer was a warning that no gate read, and it was not asked at all for a grammar with an
/// annotation inside a rule or a `[> … ]` line: the meta-grammar did not know them. `PGEN_EBNF_FRONTEND_REQUIRE_GENERATED_VERIFY=0`
/// turns a refusal back into a warning. The one use for it is the build of a new `generated/ebnf.rs`, when `ebnf.ebnf`
/// itself writes a construct that the parser of the version before does not know. A build without `generated/ebnf.rs`
/// (the first step of a fresh clone) cannot ask.
#[cfg(has_generated_ebnf_parser)]
fn verify_with_meta_grammar(input: &str, label: &str) -> Result<()> {
    // The parser recurses with the nesting of the text; the caller may be a test thread with a small stack.
    const STACK_BYTES: usize = 256 * 1024 * 1024;
    let refusal = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("ebnf_meta_grammar".to_string())
            .stack_size(STACK_BYTES)
            .spawn_scoped(scope, || {
                let node_arena = crate::ast_pipeline::NodeArena::new();
                let mut parser =
                    EbnfParser::new(input, &node_arena, runtime_logger_box("generated.ebnf_frontend"));
                let verdict = parser.parse_full_grammar_file().map(|_| ());
                verdict.err().map(|error| error.to_string())
            })
            .map(|handle| handle.join())
    });
    let refusal = match refusal {
        Ok(Ok(refusal)) => refusal,
        Ok(Err(_)) => Some("the parser of the meta-grammar panicked".to_string()),
        Err(error) => Some(format!("no thread for the parser of the meta-grammar: {error}")),
    };
    let Some(refusal) = refusal else {
        return Ok(());
    };
    let message = format!(
        "grammars/ebnf.ebnf, the definition of the notation, does not accept '{label}': {refusal}{}",
        refused_line(input, &refusal)
    );
    if generated_verify_required() {
        return Err(anyhow!(message));
    }
    eprintln!("warning: {message}");
    Ok(())
}

#[cfg(not(has_generated_ebnf_parser))]
fn verify_with_meta_grammar(_input: &str, _label: &str) -> Result<()> {
    Ok(())
}

/// ` (line N: \`text\`)` for a refusal that ends in a byte position.
#[cfg(has_generated_ebnf_parser)]
fn refused_line(input: &str, refusal: &str) -> String {
    let digits = refusal
        .rsplit(|ch: char| !ch.is_ascii_digit())
        .next()
        .unwrap_or_default();
    let Some(before) = digits
        .parse::<usize>()
        .ok()
        .and_then(|position| input.get(..position))
    else {
        return String::new();
    };
    // The position is where the last complete item ended; the refused text is behind the white space that follows it.
    let blank = input[before.len()..].len() - input[before.len()..].trim_start().len();
    let start = before.len() + blank;
    let line = input[..start].matches('\n').count() + 1;
    let text: String = input[start..]
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect();
    format!(" (line {line}: `{text}`)")
}

#[cfg(has_generated_ebnf_parser)]
fn generated_verify_required() -> bool {
    !matches!(
        env::var("PGEN_EBNF_FRONTEND_REQUIRE_GENERATED_VERIFY"),
        Ok(value) if matches!(value.trim().to_ascii_lowercase().as_str(), "0" | "false" | "no" | "off")
    )
}

#[derive(Debug)]
struct ScannedRule {
    name: String,
    annotations: Vec<String>,
    /// LEXICAL-ANNOTATIONS.3c — before-rule lexical follow-restriction directives
    /// (`[> LIST ]` / `[>! LIST ]`) collected at column 0 immediately above this
    /// rule, in source order. Each entry is the raw directive line (outer `[ … ]`
    /// included); it is parsed into a structured token by `convert_scanned_rule`.
    lexical_annotations: Vec<String>,
    expression: String,
    return_annotation: Option<String>,
}

fn scan_top_level_rules(input: &str) -> Result<Vec<ScannedRule>> {
    let lines: Vec<&str> = input.lines().collect();
    let mut rules = Vec::new();
    let mut pending_annotations = Vec::new();
    // LEXICAL-ANNOTATIONS.3c — before-rule follow-restriction directives pending
    // attachment to the next rule header, collected in source order.
    let mut pending_lexical_annotations: Vec<String> = Vec::new();
    let mut idx = 0usize;

    while idx < lines.len() {
        let line = lines[idx];
        let trimmed = line.trim();
        // EBNF-FRONTEND-SILENT-TRUNCATION.6: the meta-grammar (`grammars/ebnf.ebnf:583-586`)
        // defines BOTH `#` and `//` as line comments; the frontend knew only `#`, so a `//`
        // line at top level was dropped as an unrecognised line (silently) and one inside a rule
        // body was swallowed into the preceding return-annotation payload (measured: 77 such
        // lines in the shipped SV grammar, 2 of them inside payloads).
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            idx += 1;
            continue;
        }

        if leading_whitespace_len(line) != 0 {
            return Err(stray_text_error(idx, trimmed));
        }

        if trimmed.starts_with("/*") {
            idx = skip_block_comment(&lines, idx)?;
            continue;
        }

        if is_include_directive(trimmed) {
            idx += 1;
            continue;
        }

        if trimmed.starts_with('@') {
            let (annotation, next_idx) = collect_annotation_block(&lines, idx)?;
            pending_annotations.push(annotation);
            idx = next_idx;
            continue;
        }

        // LEXICAL-ANNOTATIONS.3c — a before-rule lexical follow-restriction
        // directive: `[> LIST ]` ("must be followed by") or `[>! LIST ]`
        // ("must NOT be followed by"). Unambiguous at column 0: no rule header,
        // `@` annotation, or include directive begins with `[>`. It binds the
        // next rule header (collected like a `@` annotation). The body-level
        // `[ … ]` optional-group tokenization in `tokenize_rule_expression` is
        // untouched — these directives are stripped here before the body is seen.
        if trimmed.starts_with("[>") {
            pending_lexical_annotations.push(trimmed.to_string());
            idx += 1;
            continue;
        }

        if let Some((rule_name, first_body)) = parse_rule_header(trimmed) {
            let (body, next_idx) = collect_rule_body(&lines, idx, first_body);
            // The whole body — including any `->` annotations — is handed to
            // `tokenize_rule_expression`, which now emits return-annotation
            // tokens inline at the source position of `->`. This is what lets
            // a per-branch annotation (e.g. `branch_a -> {...} | branch_b`)
            // land at the correct branch index in the token stream instead
            // of being dropped at the end of the rule (where it would attach
            // to the LAST branch).
            rules.push(ScannedRule {
                name: rule_name,
                annotations: std::mem::take(&mut pending_annotations),
                lexical_annotations: std::mem::take(&mut pending_lexical_annotations),
                expression: body.trim().to_string(),
                return_annotation: None,
            });
            idx = next_idx;
            continue;
        }

        return Err(stray_text_error(idx, trimmed));
    }

    if let Some(annotation) = pending_annotations
        .first()
        .or_else(|| pending_lexical_annotations.first())
    {
        return Err(anyhow!(
            "no rule follows the annotation `{}`: an annotation line steers the rule below it",
            annotation.lines().next().unwrap_or_default()
        ));
    }

    Ok(rules)
}

/// A line of the file that starts neither a rule nor an annotation, an include directive or a comment. Such a line was
/// skipped in silence until 2026-12-16 (EBNF-FRONTEND-SILENT-TRUNCATION.8).
fn stray_text_error(line_index: usize, text: &str) -> anyhow::Error {
    anyhow!(
        "line {}: `{}` belongs to no rule: a rule (`name := …`), an annotation (`@name: …`, `[> … ]`), an include \
         directive and a comment start in the first column",
        line_index + 1,
        text
    )
}

/// The index of the line after a block comment that starts in the first column of line `start_idx`. Only white space or a
/// line comment may follow its `*/` on that line: the next item of the file starts in the first column of a line.
fn skip_block_comment(lines: &[&str], start_idx: usize) -> Result<usize> {
    let mut rest = lines[start_idx].get(2..).unwrap_or_default();
    let mut idx = start_idx;
    loop {
        if let Some(end) = rest.find("*/") {
            let after = rest[end + 2..].trim();
            if after.is_empty() || after.starts_with('#') || after.starts_with("//") {
                return Ok(idx + 1);
            }
            return Err(stray_text_error(idx, after));
        }
        idx += 1;
        rest = lines.get(idx).copied().ok_or_else(|| {
            anyhow!("line {}: the block comment `/*` is not closed", start_idx + 1)
        })?;
    }
}

fn convert_scanned_rule(rule: &ScannedRule) -> Result<Value> {
    let mut tokens = Vec::new();
    tokens.push(json!(["rule", rule.name.clone()]));

    for raw_annotation in &rule.annotations {
        if raw_annotation.trim().is_empty() {
            continue;
        }
        let Some((name, payload)) = parse_semantic_annotation_text(raw_annotation) else {
            return Err(anyhow!(
                "rule '{}': `{}` is no annotation: it is written `@name: payload`",
                rule.name,
                raw_annotation.trim()
            ));
        };
        tokens.push(json!(["semantic_annotation", [name, payload]]));
    }

    // LEXICAL-ANNOTATIONS.3c — emit a structured `lexical_annotation` token per
    // before-rule follow-restriction directive. The token payload is a JSON object
    // `{ "polarity": "forbid"|"require", "items": [{ "kind": "regex"|"literal",
    // "value": "…" }, …] }`. `transform_from_raw_ast` consumes it into the rule's
    // `Annotations.lexical_follow_restrictions`. A malformed directive is a hard
    // grammar error (fail loudly — never emit a corrupt half-token).
    for raw_directive in &rule.lexical_annotations {
        let payload = parse_lexical_annotation_line(raw_directive).with_context(|| {
            format!(
                "malformed lexical follow-restriction directive on rule '{}': '{}'",
                rule.name, raw_directive
            )
        })?;
        tokens.push(json!(["lexical_annotation", payload]));
    }

    tokens.extend(
        tokenize_rule_expression(&rule.expression)
            .with_context(|| format!("rule '{}'", rule.name))?,
    );
    // Return annotations are emitted inline by `tokenize_rule_expression`
    // at the source position of `->`. The previous rule-level append at the
    // end of the rule was wrong for inline branch-level annotations: it would
    // place a per-branch annotation at the LAST branch even when it was
    // declared on the FIRST branch.

    Ok(Value::Array(tokens))
}

fn leading_whitespace_len(line: &str) -> usize {
    line.chars().take_while(|ch| ch.is_whitespace()).count()
}

fn is_include_directive(line: &str) -> bool {
    matches!(
        line,
        s if s.starts_with("include(")
            || s.starts_with("include_file(")
            || s.starts_with("include_dir(")
            || s.starts_with("file(")
            || s.starts_with("dir(")
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// LANG-CAPABILITY-AUDIT.7 — the include system.
//
// `scan_top_level_rules` deliberately ignores include directives so that the
// rule scanner stays a single-file concern. Composition happens one level up, in
// `scan_rules_with_includes`: each file is scanned INDEPENDENTLY and the rule
// lists are concatenated. Splicing rules rather than raw text is what keeps a
// `@annotation` or a `[> …]` directive at the end of one file from binding the
// first rule of the next.
//
// Semantics follow `docs/EBNF_INCLUDE_SYSTEM.md` and the once-working Perl
// implementation (`perl/AST/Transform.pm:3234 process_ast_includes`) — a path that
// LANG-CAPABILITY-AUDIT.10.7 DELETED, so the citation now resolves only in git
// history (`git show <pre-.10.7>:perl/AST/Transform.pm`), not in the tree. Two
// deliberate corrections, both recorded in the leaf:
//   * the including file's own directory is ALWAYS on the search path. The Perl
//     entry point never passed a base directory, so the documented "base
//     directory" rule was inert there — measured.
//   * an unresolvable include is a HARD ERROR. The whole defect class this leaf
//     closes is a directive that vanishes without a word; a silent partial
//     resolve would preserve the disease. (Perl returned an empty match list and
//     carried on.)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IncludeKind {
    /// `include(…)`, `include_file(…)`, `file(…)` — named files.
    File,
    /// `include_dir(…)`, `dir(…)` — every `*.ebnf` in the named directories.
    Dir,
}

/// Split a directive line into its kind and its argument specs, in source order.
/// Both spellings that occur in tracked grammars are accepted: quoted
/// (`include("a", "b")`) and bare (`include(a)` — the meta-grammar's own
/// `include_item := quoted_string | rule_name`).
fn parse_include_directive(line: &str) -> Option<(IncludeKind, Vec<String>)> {
    let (kind, rest) = if let Some(rest) = line.strip_prefix("include_file(") {
        (IncludeKind::File, rest)
    } else if let Some(rest) = line.strip_prefix("include_dir(") {
        (IncludeKind::Dir, rest)
    } else if let Some(rest) = line.strip_prefix("include(") {
        (IncludeKind::File, rest)
    } else if let Some(rest) = line.strip_prefix("file(") {
        (IncludeKind::File, rest)
    } else if let Some(rest) = line.strip_prefix("dir(") {
        (IncludeKind::Dir, rest)
    } else {
        return None;
    };

    let inner = rest.strip_suffix(')').unwrap_or_else(|| {
        // Tolerate a trailing comment after the closing paren.
        rest.rsplit_once(')').map(|(head, _)| head).unwrap_or(rest)
    });

    let specs: Vec<String> = inner
        .split(',')
        .map(|spec| spec.trim().trim_matches(['"', '\'']).trim().to_string())
        .filter(|spec| !spec.is_empty())
        .collect();

    if specs.is_empty() { None } else { Some((kind, specs)) }
}

/// The include directives of one file, at column 0, in source order.
fn scan_include_directives(input: &str) -> Vec<String> {
    input
        .lines()
        .filter(|line| leading_whitespace_len(line) == 0)
        .map(str::trim)
        .filter(|trimmed| is_include_directive(trimmed))
        .map(str::to_string)
        .collect()
}

/// Search path for resolving one file's includes: the including file's own
/// directory first, then any inherited directories (the chain of includers),
/// then `$EBNF_INCLUDES` and `$EBNFLIB`, then the current directory. Duplicates
/// are dropped while order is preserved, so the nearest definition wins.
fn build_include_search_path(base_dir: Option<&Path>, inherited: &[PathBuf]) -> Vec<PathBuf> {
    let mut path: Vec<PathBuf> = Vec::new();
    let mut push_unique = |candidate: PathBuf, path: &mut Vec<PathBuf>| {
        if !path.contains(&candidate) {
            path.push(candidate);
        }
    };

    if let Some(dir) = base_dir {
        push_unique(dir.to_path_buf(), &mut path);
    }
    for dir in inherited {
        push_unique(dir.clone(), &mut path);
    }
    for env_var in ["EBNF_INCLUDES", "EBNFLIB"] {
        if let Ok(value) = env::var(env_var) {
            for entry in value.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                push_unique(PathBuf::from(entry), &mut path);
            }
        }
    }
    push_unique(PathBuf::from("."), &mut path);
    path
}

/// Resolve one file spec against the search path. `.ebnf` is appended when the
/// spec does not already carry it; absolute paths bypass the search entirely.
fn resolve_include_file(spec: &str, search_path: &[PathBuf]) -> Option<PathBuf> {
    let filename = if spec.ends_with(".ebnf") {
        spec.to_string()
    } else {
        format!("{}.ebnf", spec)
    };

    let candidate = Path::new(&filename);
    if candidate.is_absolute() {
        return candidate.is_file().then(|| candidate.to_path_buf());
    }

    search_path
        .iter()
        .map(|dir| dir.join(&filename))
        .find(|full| full.is_file())
}

/// Resolve one directory spec to every `*.ebnf` it contains, alphabetically —
/// the order the author book documents, and the only order that keeps a
/// directory include deterministic.
fn resolve_include_dir(spec: &str, search_path: &[PathBuf]) -> Option<Vec<PathBuf>> {
    let candidate = Path::new(spec);
    let dir = if candidate.is_absolute() {
        candidate.is_dir().then(|| candidate.to_path_buf())?
    } else {
        search_path
            .iter()
            .map(|base| base.join(spec))
            .find(|full| full.is_dir())?
    };

    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .ok()?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "ebnf"))
        .collect();
    files.sort();
    Some(files)
}

/// Scan `input`'s own rules, then append the rules contributed by its includes,
/// recursively.
///
/// Order matters and is not cosmetic: the main file's rules come FIRST, because
/// downstream reachability and linting treat `rule_order[0]` as the canonical
/// entry rule. Letting an included file supply rule 0 would silently re-root the
/// grammar.
/// LANG-CAPABILITY-AUDIT.9 — record which file defines each rule name, and reject a
/// name defined by more than one file.
///
/// Director ruling (2026-07-26): *"when loading a given EBNF file, any rule definition
/// shall be unique and any rule reference shall have one and only one rule definition."*
///
/// ⚠️ The unit of uniqueness is the **file**, not the clause, and that distinction is
/// load-bearing. Repeating a header **within one file** is an established PGEN idiom —
/// the clauses merge into alternatives of a single rule, which is how `grammars/json.ebnf`
/// gives each `value` alternative its own return annotation and how
/// `grammars/rtl_const_expr.ebnf` writes its precedence cascade. Those clauses are one
/// definition, written across several lines, so a reference still resolves to exactly one
/// rule.
///
/// Two *different files* defining the same name is the case with no such intent: before
/// this check, the merge happened silently and one file quietly added alternatives to
/// another file's rule. That is what is rejected here.
fn register_rule_definitions(
    rules: &[ScannedRule],
    file_label: &str,
    owners: &mut std::collections::BTreeMap<String, String>,
) -> Result<()> {
    let mut names_in_this_file: BTreeSet<&str> = BTreeSet::new();
    for rule in rules {
        names_in_this_file.insert(rule.name.as_str());
    }

    for name in names_in_this_file {
        if let Some(previous) = owners.get(name) {
            if previous != file_label {
                return Err(anyhow!(
                    "duplicate rule definition: '{}' is defined in BOTH '{}' and '{}'. A rule \
                     reference must resolve to exactly one definition, so the same rule name may \
                     not be defined by two different files. Rename one, or remove the duplicate \
                     include. (Repeating a header WITHIN one file is fine — those clauses merge \
                     into alternatives of a single rule.)",
                    name,
                    previous,
                    file_label
                ));
            }
        } else {
            owners.insert(name.to_string(), file_label.to_string());
        }
    }
    Ok(())
}

/// The files that the include directives of a grammar file bring in, at any depth, in the order in which their rules are
/// composed behind the file's own.
pub fn composing_grammar_files(path: &str) -> Result<Vec<PathBuf>> {
    let input = crate::source_text::read_source_file(path)
        .with_context(|| format!("failed to read EBNF input file '{}'", path))?
        .text;
    let (_, included) = scan_rules_with_includes(&input, Some(path))?;
    Ok(included.into_iter().map(|file| file.path).collect())
}

/// A file that an include directive brought in, as it was read.
struct IncludedFile {
    path: PathBuf,
    text: String,
}

/// The rules of `input` and of its includes, and the included files in composition order.
fn scan_rules_with_includes(
    input: &str,
    source_file: Option<&str>,
) -> Result<(Vec<ScannedRule>, Vec<IncludedFile>)> {
    let base_dir = source_file
        .map(Path::new)
        .and_then(Path::parent)
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf);

    let mut visited: BTreeSet<PathBuf> = BTreeSet::new();
    if let Some(path) = source_file {
        if let Ok(canonical) = fs::canonicalize(path) {
            visited.insert(canonical);
        }
    }

    let origin = source_file.unwrap_or("<memory>");
    let mut rules = scan_top_level_rules(input)?;
    let mut owners: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    register_rule_definitions(&rules, origin, &mut owners)?;

    let mut composed_files = Vec::new();
    let included = collect_included_rules(
        input,
        base_dir.as_deref(),
        &[],
        &mut visited,
        origin,
        &mut owners,
        &mut composed_files,
    )?;
    rules.extend(included);
    Ok((rules, composed_files))
}

/// Resolve every include directive in `input` and return the rules they
/// contribute, in directive order.
///
/// `visited` holds canonical paths already processed, so a diamond include
/// contributes its rules once and a cycle terminates instead of recursing
/// forever. (The author book always promised this; the Perl implementation it
/// documents actually had no such guard — measured, and recorded in the leaf.)
fn collect_included_rules(
    input: &str,
    base_dir: Option<&Path>,
    inherited_dirs: &[PathBuf],
    visited: &mut BTreeSet<PathBuf>,
    origin: &str,
    owners: &mut std::collections::BTreeMap<String, String>,
    composed_files: &mut Vec<IncludedFile>,
) -> Result<Vec<ScannedRule>> {
    let directives = scan_include_directives(input);
    if directives.is_empty() {
        return Ok(Vec::new());
    }

    let search_path = build_include_search_path(base_dir, inherited_dirs);
    let mut collected: Vec<ScannedRule> = Vec::new();

    for directive in directives {
        let Some((kind, specs)) = parse_include_directive(&directive) else {
            return Err(anyhow!(
                "malformed include directive in '{}': {}",
                origin,
                directive
            ));
        };

        for spec in specs {
            let targets: Vec<PathBuf> = match kind {
                IncludeKind::File => vec![
                    resolve_include_file(&spec, &search_path).ok_or_else(|| {
                        anyhow!(
                            "unresolvable include in '{}': '{}' (from `{}`) was not found on the \
                             include search path [{}]. Add the file, fix the name, or extend \
                             $EBNF_INCLUDES.",
                            origin,
                            spec,
                            directive,
                            render_search_path(&search_path)
                        )
                    })?,
                ],
                IncludeKind::Dir => resolve_include_dir(&spec, &search_path).ok_or_else(|| {
                    anyhow!(
                        "unresolvable include directory in '{}': '{}' (from `{}`) was not found on \
                         the include search path [{}].",
                        origin,
                        spec,
                        directive,
                        render_search_path(&search_path)
                    )
                })?,
            };

            for target in targets {
                let canonical = fs::canonicalize(&target).unwrap_or_else(|_| target.clone());
                if !visited.insert(canonical) {
                    // Already composed in through another path — process once.
                    continue;
                }

                let target_display = target.display().to_string();
                // EBNF-FRONTEND-SILENT-TRUNCATION.5: same decoder as the top-level file.
                let decoded = crate::source_text::read_source_file(&target).with_context(|| {
                    format!(
                        "failed to read included EBNF file '{}' (from '{}')",
                        target_display, origin
                    )
                })?;
                if let Some(notice) = decoded.non_utf8_notice(&target_display) {
                    eprintln!("{notice}");
                }
                let contents = decoded.text;

                let nested_base = target.parent().map(Path::to_path_buf);
                let mut nested_inherited: Vec<PathBuf> = Vec::new();
                if let Some(dir) = base_dir {
                    nested_inherited.push(dir.to_path_buf());
                }
                nested_inherited.extend_from_slice(inherited_dirs);

                let file_rules = scan_top_level_rules(&contents).with_context(|| {
                    format!("failed to scan included EBNF file '{}'", target_display)
                })?;
                register_rule_definitions(&file_rules, &target_display, owners)?;
                collected.extend(file_rules);
                composed_files.push(IncludedFile {
                    path: target.clone(),
                    text: contents.clone(),
                });

                collected.extend(collect_included_rules(
                    &contents,
                    nested_base.as_deref(),
                    &nested_inherited,
                    visited,
                    &target_display,
                    owners,
                    composed_files,
                )?);
            }
        }
    }

    Ok(collected)
}

fn render_search_path(search_path: &[PathBuf]) -> String {
    search_path
        .iter()
        .map(|dir| dir.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_rule_header(line: &str) -> Option<(String, String)> {
    let mut name_end = 0usize;
    for (idx, ch) in line.char_indices() {
        if idx == 0 {
            if !(ch == '_' || ch.is_ascii_alphabetic()) {
                return None;
            }
            name_end = ch.len_utf8();
            continue;
        }

        if ch == '_' || ch.is_ascii_alphanumeric() {
            name_end = idx + ch.len_utf8();
        } else {
            break;
        }
    }

    if name_end == 0 {
        return None;
    }

    let rule_name = line.get(..name_end)?.to_string();
    let rest = line.get(name_end..)?.trim_start();
    for operator in ["::=", ":=", ":-", "="] {
        if let Some(body) = rest.strip_prefix(operator) {
            return Some((rule_name, body.trim_start().to_string()));
        }
    }
    None
}

fn collect_annotation_block(lines: &[&str], start_idx: usize) -> Result<(String, usize)> {
    let mut annotation = lines
        .get(start_idx)
        .copied()
        .unwrap_or_default()
        .trim_end()
        .to_string();
    let mut idx = start_idx + 1;

    while annotation_requires_continuation(&annotation)? && idx < lines.len() {
        annotation.push('\n');
        annotation.push_str(lines[idx].trim_end());
        idx += 1;
    }

    Ok((annotation, idx))
}

fn annotation_requires_continuation(annotation: &str) -> Result<bool> {
    let Some((_name, payload)) = parse_semantic_annotation_text(annotation) else {
        return Ok(false);
    };
    let tracker = DelimiterTracker::scan_annotations(&payload)?;
    Ok(tracker.is_open())
}

/// Collect a rule's body: every line after the header up to — not including — the line that
/// starts the NEXT top-level element.
///
/// ⛔ WHAT ENDS A RULE BODY IS DECIDED BY THE META-GRAMMAR, NOT BY THIS FUNCTION
/// (EBNF-FRONTEND-SILENT-TRUNCATION.2, 2026-09-03). `grammars/ebnf.ebnf` reads
/// `grammar_file := (include_directive | semantic_annotation | grammar_rule | comment | whitespace)*`
/// with `alternation := sequence (return_annotation? "|" sequence)*` and a `!rule_start` before each
/// element of a `sequence`: a rule runs until the next rule header, `@` annotation, `[>` directive or include
/// directive; blank lines and comment lines — at ANY column — are trivia inside it. The
/// hand-written frontend used to end the body at a column-0 blank or comment line as well, so
/// `a := b\n# note\n   | c` read ONE alternative (SV-CORPUS-GRAD.3.19 lost two `use_clause`
/// alternatives that way), and doctrine 36 (`EBNF-ALTERNATIVE-PARITY`) measured the two shapes as
/// live `source 2 vs IR 1` disagreements the day it was registered. Measured before the change:
/// exactly ONE tracked site changes its reading (`grammars/return_annotation.ebnf:13-14`, a
/// rule-level `-> $2` after a gap — the author's annotation, dropped as a stray line until now).
fn collect_rule_body(lines: &[&str], start_idx: usize, first_body: String) -> (String, usize) {
    let mut body_lines = vec![first_body.trim_end().to_string()];
    let mut idx = start_idx + 1;

    while idx < lines.len() {
        let line = lines[idx];
        let trimmed = line.trim();
        let is_top_level = leading_whitespace_len(line) == 0;
        if is_top_level
            && (trimmed.starts_with('@')
                // GRAMMAR-WELLFORMED.H.5.1.2: a column-0 before-rule lexical
                // follow-restriction directive (`[> …]` / `[>! …]`) binds the
                // NEXT rule, so it must terminate the PREVIOUS rule's body —
                // exactly like a `@` directive. Without this, a single-line rule
                // greedily absorbs the following rule's `[>` line into its own
                // body, and that directive is silently lost (only the first one
                // in a stacked run binds). Mirrors the `scan_top_level_rules`
                // `[>` handler; keeps stacked per-rule restrictions working.
                || trimmed.starts_with("[>")
                || trimmed.starts_with("/*")
                || is_include_directive(trimmed)
                || parse_rule_header(trimmed).is_some())
        {
            break;
        }

        // Blank lines and comment lines (any column) are trivia inside the body: the tokenizer
        // skips both comment spellings to end of line, and whitespace is whitespace.
        body_lines.push(line.trim_end().to_string());
        idx += 1;
    }

    // Trailing trivia belongs to no rule: drop blank/comment lines at the end so a rule's body
    // stops at its last token (the comments between two rules stay out of both).
    while body_lines.len() > 1 {
        let last = body_lines[body_lines.len() - 1].trim();
        if last.is_empty() || last.starts_with('#') || last.starts_with("//") {
            body_lines.pop();
        } else {
            break;
        }
    }

    (body_lines.join("\n"), idx)
}

/// Extract the payload of an inline return annotation starting at byte
/// `start` in `expression`. The payload spans from the first non-whitespace
/// character after `->` to the next top-level `|` (next branch separator)
/// or to end-of-expression (rule-level annotation at end of body), whichever
/// comes first. Delimiters inside the payload (`{...}`, `[...]`, `(...)`,
/// quotes, regex literals) are tracked so a `|` nested inside an object
/// literal does not terminate the annotation.
///
/// ⛔ Line comments (`#` and `//`, `grammars/ebnf.ebnf:583-586`) are EXCLUDED
/// from the payload text (EBNF-FRONTEND-SILENT-TRUNCATION.6). Before that fix
/// the payload was the raw slice up to the `|`, so an indented comment on the
/// line after `-> {kind: "x"}` rode inside the token: `classify_return_annotation`
/// saw a string starting with `{` and not ending with `}` and filed it as
/// `return_scalar`, and a comment-only edit at that site moved the
/// `ebnf_raw_ast` digest three doctrines key on (measured: 14 tokens in 11
/// rules of the shipped SystemVerilog grammar). The generated parser never
/// saw the difference — the code generator re-reads the balanced payload —
/// which is why the envelope, not the parser, is what this fixes.
///
/// Returns `(payload_text, payload_end_byte)` where `payload_end_byte` is
/// the byte index in `expression` where the caller should resume tokenization
/// (pointing at the `|` if any, or at `expression.len()` otherwise).
fn extract_inline_return_annotation_payload(
    expression: &str,
    start: usize,
) -> Result<(String, usize)> {
    let bytes = expression.as_bytes();
    let mut idx = start;
    while idx < bytes.len() && (bytes[idx] as char).is_whitespace() {
        idx += 1;
    }
    let payload_start = idx;

    let mut tracker = DelimiterTracker::default();
    // The payload text with every line comment cut out; a comment's terminating
    // newline is kept so a multi-line payload keeps its line structure.
    let mut kept = String::new();
    let mut iter = expression[payload_start..].char_indices().peekable();
    while let Some((rel_idx, ch)) = iter.next() {
        let next = iter.peek().map(|(_, n)| *n);
        if tracker.line_comment {
            tracker.consume(ch, next, ScanMode::RuleExpression);
            if !tracker.line_comment {
                kept.push('\n');
            }
            continue;
        }
        if ch == '/' && next == Some('*') && tracker.in_quote.is_none() && !tracker.in_regex {
            return Err(block_comment_in_rule_error(payload_start + rel_idx));
        }
        let consumed = tracker.consume(ch, next, ScanMode::RuleExpression);
        if tracker.line_comment {
            // `ch` opened a comment (`#`, or the first `/` of `//`): not payload.
            continue;
        }
        if consumed {
            kept.push(ch);
            continue;
        }
        if ch == '|' && tracker.is_top_level() {
            let abs_idx = payload_start + rel_idx;
            check_template_extent(&kept)?;
            return Ok((kept.trim().to_string(), abs_idx));
        }
        kept.push(ch);
    }

    if tracker.in_quote.is_some() {
        return Err(anyhow!(
            "unterminated quoted literal inside return annotation payload starting at byte {}",
            payload_start
        ));
    }
    if tracker.in_regex {
        return Err(anyhow!(
            "unterminated regex literal inside return annotation payload starting at byte {}",
            payload_start
        ));
    }

    check_template_extent(&kept)?;
    Ok((kept.trim().to_string(), expression.len()))
}

/// The text of a return template, comments cut, with the kind of token it is. For the reader of the meta-grammar's tree
/// (`ebnf_envelope_differential`), which gets the source text.
pub(crate) fn read_return_template(source: &str) -> Result<(&'static str, String)> {
    let (text, _) = extract_inline_return_annotation_payload(source, 0)?;
    Ok((classify_return_annotation(&text), text))
}

/// A template is there, its brackets close, and an object or array template ends at its closing bracket. Until 2026-12-16
/// an arrow without a template was dropped, and text behind a template, or a bracket left open, made an object a scalar,
/// all in silence (EBNF-FRONTEND-SILENT-TRUNCATION.7).
fn check_template_extent(payload: &str) -> Result<()> {
    let payload = payload.trim();
    let first_line = |text: &str| text.lines().next().unwrap_or_default().to_string();
    if payload.is_empty() {
        return Err(anyhow!("no return template follows `->`"));
    }
    if !payload.starts_with(['{', '[']) {
        return Ok(());
    }
    let Some(end) = parse_balanced_annotation_payload(payload, 0) else {
        return Err(anyhow!(
            "a bracket of the return template `{}` is not closed",
            first_line(payload)
        ));
    };
    let after = payload[end..].trim();
    if after.is_empty() {
        return Ok(());
    }
    Err(anyhow!(
        "`{}` stands behind the return template `{}` and belongs to no alternative",
        first_line(after),
        first_line(payload)
    ))
}

fn block_comment_in_rule_error(byte: usize) -> anyhow::Error {
    anyhow!(
        "`/*` at byte {} of the rule body: a block comment stands between two rules, in the first column; inside a rule a \
         comment is written `#` or `//`",
        byte
    )
}

#[derive(Clone, Copy, Debug)]
enum ScanMode {
    Annotations,
    RuleExpression,
}

#[derive(Default, Debug)]
struct DelimiterTracker {
    in_quote: Option<char>,
    escaped: bool,
    in_regex: bool,
    regex_in_class: bool,
    line_comment: bool,
    paren_depth: usize,
    bracket_depth: usize,
    brace_depth: usize,
}

impl DelimiterTracker {
    fn scan_annotations(input: &str) -> Result<Self> {
        let mut tracker = Self::default();
        let mut chars = input.char_indices().peekable();
        while let Some((_idx, ch)) = chars.next() {
            tracker.consume(
                ch,
                chars.peek().map(|(_, next)| *next),
                ScanMode::Annotations,
            );
        }
        if tracker.in_quote.is_some() {
            return Err(anyhow!("unterminated quote in semantic annotation payload"));
        }
        Ok(tracker)
    }

    fn consume(&mut self, ch: char, next: Option<char>, mode: ScanMode) -> bool {
        if self.line_comment {
            if ch == '\n' {
                self.line_comment = false;
            }
            return true;
        }

        if let Some(quote) = self.in_quote {
            if self.escaped {
                self.escaped = false;
                return true;
            }
            if ch == '\\' {
                self.escaped = true;
                return true;
            }
            if ch == quote {
                self.in_quote = None;
            }
            return true;
        }

        if self.in_regex {
            if self.escaped {
                self.escaped = false;
                return true;
            }
            match ch {
                '\\' => {
                    self.escaped = true;
                    return true;
                }
                '[' => {
                    self.regex_in_class = true;
                    return true;
                }
                ']' if self.regex_in_class => {
                    self.regex_in_class = false;
                    return true;
                }
                '/' if !self.regex_in_class => {
                    self.in_regex = false;
                    return true;
                }
                _ => return true,
            }
        }

        match ch {
            '"' | '\'' => {
                self.in_quote = Some(ch);
                true
            }
            '#' if matches!(mode, ScanMode::RuleExpression) => {
                self.line_comment = true;
                true
            }
            // EBNF-FRONTEND-SILENT-TRUNCATION.6: `//` is the dialect's second line-comment
            // spelling (`grammars/ebnf.ebnf:585`); it must win over the regex-literal arm.
            '/' if matches!(mode, ScanMode::RuleExpression) && next == Some('/') => {
                self.line_comment = true;
                true
            }
            '/' if matches!(mode, ScanMode::RuleExpression)
                && next.is_some()
                && self.is_top_level() =>
            {
                self.in_regex = true;
                true
            }
            '(' => {
                self.paren_depth += 1;
                false
            }
            ')' => {
                self.paren_depth = self.paren_depth.saturating_sub(1);
                false
            }
            '[' => {
                self.bracket_depth += 1;
                false
            }
            ']' => {
                self.bracket_depth = self.bracket_depth.saturating_sub(1);
                false
            }
            '{' => {
                self.brace_depth += 1;
                false
            }
            '}' => {
                self.brace_depth = self.brace_depth.saturating_sub(1);
                false
            }
            _ => false,
        }
    }

    fn is_top_level(&self) -> bool {
        self.paren_depth == 0 && self.bracket_depth == 0 && self.brace_depth == 0
    }

    fn is_open(&self) -> bool {
        self.in_quote.is_some()
            || self.in_regex
            || self.paren_depth > 0
            || self.bracket_depth > 0
            || self.brace_depth > 0
    }
}

fn tokenize_rule_expression(expression: &str) -> Result<Vec<Value>> {
    let mut tokens = Vec::new();
    let bytes = expression.as_bytes();
    let mut idx = 0usize;
    // The brackets that are open, each with whether an alternative starts here: a weight stands at such a place only.
    let mut open_brackets: Vec<char> = Vec::new();
    let mut alternative_starts = true;
    let mut sequence_group_depth = 0usize;
    let mut branch_has_syntax = false;

    while idx < bytes.len() {
        let ch = bytes[idx] as char;

        if ch.is_whitespace() {
            idx += 1;
            continue;
        }

        // `#` and `//` are both line comments in this dialect (`grammars/ebnf.ebnf:583-586`);
        // before EBNF-FRONTEND-SILENT-TRUNCATION.6 a `//` here was read as a regex literal.
        if ch == '#' || (ch == '/' && bytes.get(idx + 1) == Some(&b'/')) {
            while idx < bytes.len() && (bytes[idx] as char) != '\n' {
                idx += 1;
            }
            continue;
        }

        if ch == '/' && bytes.get(idx + 1) == Some(&b'*') {
            return Err(block_comment_in_rule_error(idx));
        }
        let starts_alternative = std::mem::replace(&mut alternative_starts, matches!(ch, '(' | '[' | '|'));

        match ch {
            '(' => {
                open_brackets.push(ch);
                tokens.push(json!(["group_open", "("]));
                sequence_group_depth = sequence_group_depth.saturating_add(1);
                branch_has_syntax = true;
                idx += 1;
            }
            ')' => {
                if open_brackets.pop() != Some('(') {
                    return Err(unread_text_error(expression, idx));
                }
                tokens.push(json!(["group_close", ")"]));
                sequence_group_depth = sequence_group_depth.saturating_sub(1);
                branch_has_syntax = true;
                idx += 1;
            }
            '[' => {
                open_brackets.push(ch);
                tokens.push(json!(["group_open", "("]));
                sequence_group_depth = sequence_group_depth.saturating_add(1);
                branch_has_syntax = true;
                idx += 1;
            }
            ']' => {
                if open_brackets.pop() != Some('[') {
                    return Err(unread_text_error(expression, idx));
                }
                tokens.push(json!(["group_close", ")"]));
                tokens.push(json!(["operator", "?"]));
                sequence_group_depth = sequence_group_depth.saturating_sub(1);
                branch_has_syntax = true;
                idx += 1;
            }
            '|' | '*' | '+' | '?' | '!' | '&' => {
                tokens.push(json!(["operator", ch.to_string()]));
                if ch == '|' && sequence_group_depth == 0 {
                    branch_has_syntax = false;
                } else {
                    branch_has_syntax = true;
                }
                idx += 1;
            }
            '-' => {
                // `->` at top level introduces an inline return annotation.
                // The payload extends to the next top-level `|` or to end of
                // the rule body (rule-level annotation case).
                //
                // Position matters: the resulting `[return_*, ...]` token
                // lands in the token stream at the source position of `->`,
                // which is what makes per-branch annotations attach to the
                // correct branch index in `extract_rule_annotations`.
                //
                // ⛔ A `->` INSIDE a group `(...)` / `[...]` is LEGAL by the meta-grammar
                // (`grammars/ebnf.ebnf`: `grouped_expression := "(" rule_expression ")"`,
                // `rule_expression := alternation`, `alternation := sequence
                // (return_annotation? "|" sequence)*` — a per-branch annotation inside a
                // group) and NOT implemented by this frontend or the generator's IR, which
                // carries annotations per TOP-LEVEL branch only. Until
                // EBNF-FRONTEND-SILENT-TRUNCATION.4 (2026-09-03) the `->` was skipped
                // character by character and the `{…}` payload that followed was read by
                // the `'{'` arm as a BRACED QUANTIFIER — `Quantified{element: b, quantifier:
                // "kind: \"bee\""}` — a misread into a different syntactic category, reported
                // (if at all) as an "Unknown quantifier" with no location. It is now REFUSED
                // here, at the byte, naming the construct and the workaround (lift the group
                // into a named rule and annotate its alternatives there — an AST-transparent
                // lift, SV-CORPUS-GRAD.3.25). Implementing the construct is `.4b`.
                let next_ch = bytes.get(idx + 1).map(|b| *b as char);
                if next_ch == Some('>') && sequence_group_depth > 0 {
                    return Err(anyhow!(
                        "inline `->` return annotation inside a parenthesized/optional group at byte {} \
                         of the rule body (group depth {}): legal by grammars/ebnf.ebnf (a grouped \
                         alternation may carry a per-branch return annotation) but not implemented by \
                         this frontend, which carries annotations per top-level branch only — lift the \
                         group into a named rule and annotate its alternatives there \
                         (EBNF-FRONTEND-SILENT-TRUNCATION.4). Body: {:?}",
                        idx,
                        sequence_group_depth,
                        expression
                    ));
                }
                if next_ch == Some('>') && sequence_group_depth == 0 {
                    let payload_start = idx + 2;
                    let (payload_text, payload_end) =
                        extract_inline_return_annotation_payload(expression, payload_start)?;
                    // The `->` annotation introduces no syntax token of its own; it belongs to the current branch.
                    let token_type = classify_return_annotation(&payload_text);
                    tokens.push(json!([token_type, payload_text]));
                    idx = payload_end;
                } else {
                    return Err(unread_text_error(expression, idx));
                }
            }
            '{' => {
                if let Some((quantifier, next_idx)) = parse_braced_quantifier(expression, idx) {
                    tokens.push(json!(["quantifier", quantifier]));
                    branch_has_syntax = true;
                    idx = next_idx;
                } else {
                    return Err(unread_text_error(expression, idx));
                }
            }
            '@' => {
                if let Some(((name, payload), next_idx)) =
                    parse_inline_semantic_annotation(expression, idx)?
                {
                    let token_type = if sequence_group_depth == 0 && !branch_has_syntax {
                        "semantic_annotation_inline"
                    } else {
                        "semantic_annotation_mid_sequence"
                    };
                    tokens.push(json!([token_type, [name, payload]]));
                    idx = next_idx;
                } else if let Some((probability, next_idx)) =
                    parse_alternative_weight(expression, idx)
                {
                    // The sample generator reads a weight in front of an alternative. Behind an element it had no
                    // effect and no error until 2026-12-16 (LANG-CAPABILITY-AUDIT.10.20).
                    if !starts_alternative {
                        return Err(anyhow!(
                            "the weight `@{}%` at byte {} of the rule body does not stand at the start of an alternative: \
                             `@30% a | @70% b`",
                            probability,
                            idx
                        ));
                    }
                    tokens.push(json!(["probability", probability]));
                    idx = next_idx;
                } else {
                    return Err(unread_text_error(expression, idx));
                }
            }
            '"' | '\'' => {
                if let Some((literal, next_idx)) = parse_quoted_literal(expression, idx) {
                    tokens.push(json!(["quoted_string", literal]));
                    branch_has_syntax = true;
                    idx = next_idx;
                } else {
                    return Err(anyhow!(
                        "unterminated quoted literal in expression '{}'",
                        expression
                    ));
                }
            }
            '/' => {
                if let Some((pattern, next_idx)) = parse_regex_literal(expression, idx) {
                    tokens.push(json!(["regex", pattern]));
                    branch_has_syntax = true;
                    idx = next_idx;
                } else {
                    return Err(anyhow!(
                        "unterminated regex literal in expression '{}'",
                        expression
                    ));
                }
            }
            'r' => {
                if let Some((literal, next_idx)) = parse_raw_string_literal(expression, idx) {
                    tokens.push(json!(["quoted_string", literal]));
                    branch_has_syntax = true;
                    idx = next_idx;
                } else if let Some((identifier, next_idx)) = parse_identifier(expression, idx) {
                    tokens.push(json!(["rule_reference", identifier]));
                    branch_has_syntax = true;
                    idx = next_idx;
                } else {
                    return Err(unread_text_error(expression, idx));
                }
            }
            _ => {
                if let Some((identifier, next_idx)) = parse_identifier(expression, idx) {
                    tokens.push(json!(["rule_reference", identifier]));
                    branch_has_syntax = true;
                    idx = next_idx;
                } else {
                    return Err(unread_text_error(expression, idx));
                }
            }
        }
    }

    if let Some(bracket) = open_brackets.last() {
        return Err(anyhow!(
            "the bracket `{}` is not closed in the rule body {:?}",
            bracket,
            expression
        ));
    }
    Ok(tokens)
}

/// Text in a rule body that is no element of the notation. The reader skipped such a character in silence until
/// 2026-12-16 (EBNF-FRONTEND-SILENT-TRUNCATION.8): `a := b c := "d"` lost its second rule, `[a-z]` became the optional
/// sequence `a z`, and the mark of `@inline` left a reference to a rule `inline`.
fn unread_text_error(expression: &str, byte: usize) -> anyhow::Error {
    let text: String = expression
        .get(byte..)
        .unwrap_or_default()
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(40)
        .collect();
    anyhow!(
        "`{}` at byte {} of the rule body is no element of the notation (a terminal, a rule name, a group, `[ … ]`, a \
         quantifier, `!`, `&`, `|`, `->`, an annotation `@name: …` or a weight `@30%`)",
        text,
        byte
    )
}

fn parse_inline_semantic_annotation(
    input: &str,
    start: usize,
) -> Result<Option<((String, String), usize)>> {
    let bytes = input.as_bytes();
    if bytes.get(start).copied() != Some(b'@') {
        return Ok(None);
    }

    let mut idx = start + 1;
    while idx < bytes.len() && (bytes[idx] as char).is_whitespace() && bytes[idx] != b'\n' {
        idx += 1;
    }

    let Some(first) = bytes.get(idx).copied().map(char::from) else {
        return Ok(None);
    };
    if !(first == '_' || first.is_ascii_alphabetic()) {
        return Ok(None);
    }

    let Some((_, name_end)) = parse_identifier(input, idx) else {
        return Ok(None);
    };
    idx = name_end;
    while idx < bytes.len() && (bytes[idx] as char).is_whitespace() && bytes[idx] != b'\n' {
        idx += 1;
    }
    if bytes.get(idx).copied() != Some(b':') {
        return Ok(None);
    }
    idx += 1;
    while idx < bytes.len() && (bytes[idx] as char).is_whitespace() && bytes[idx] != b'\n' {
        idx += 1;
    }
    if idx >= input.len() {
        return Ok(None);
    }

    let payload_end = parse_inline_semantic_annotation_payload_end(input, idx)
        .ok_or_else(|| anyhow!("unterminated or malformed inline semantic annotation payload"))?;

    let raw_annotation = input
        .get(start..payload_end)
        .map(str::trim_end)
        .unwrap_or_default()
        .to_string();
    if raw_annotation.is_empty() {
        return Ok(None);
    }

    let Some(parsed) = parse_semantic_annotation_text(&raw_annotation) else {
        return Err(anyhow!(
            "unterminated or malformed inline semantic annotation '{}'",
            raw_annotation
        ));
    };

    Ok(Some((parsed, payload_end)))
}

fn parse_inline_semantic_annotation_payload_end(input: &str, start: usize) -> Option<usize> {
    let first = input.get(start..)?.chars().next()?;
    match first {
        '"' | '\'' => parse_quoted_literal(input, start).map(|(_, end)| end),
        '{' | '[' | '(' => parse_balanced_annotation_payload(input, start),
        _ => parse_scalar_annotation_payload(input, start),
    }
}

fn parse_balanced_annotation_payload(input: &str, start: usize) -> Option<usize> {
    let mut idx = start;
    let mut tracker = DelimiterTracker::default();

    while idx < input.len() {
        let ch = input[idx..].chars().next()?;
        let next_idx = idx + ch.len_utf8();
        let next_char = input[next_idx..].chars().next();
        tracker.consume(ch, next_char, ScanMode::Annotations);
        idx = next_idx;

        if tracker.is_top_level() {
            return Some(idx);
        }
    }

    None
}

fn parse_scalar_annotation_payload(input: &str, start: usize) -> Option<usize> {
    let mut idx = start;
    while idx < input.len() {
        let ch = input[idx..].chars().next()?;
        if ch == '\n' || ch.is_whitespace() {
            break;
        }
        idx += ch.len_utf8();
    }

    (idx > start).then_some(idx)
}

fn parse_quoted_literal(input: &str, start: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    let quote = *bytes.get(start)? as char;
    if quote != '"' && quote != '\'' {
        return None;
    }

    let mut idx = start + 1;
    let mut escaped = false;
    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if escaped {
            escaped = false;
            idx += 1;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            idx += 1;
            continue;
        }
        if ch == quote {
            let literal = decode_quoted_literal_body(input.get(start + 1..idx)?);
            return Some((literal, idx + 1));
        }
        idx += 1;
    }
    None
}

/// Decode an EBNF quoted-literal body — the escape rules the `raw_ast` envelope's
/// `quoted_string` payloads are already in.
///
/// `pub(crate)` for LANG-CAPABILITY-AUDIT.10.6 part 2: the envelope differential must normalize
/// arm 2's still-escaped literals into arm 1's decoded form, and it calls THIS decoder rather
/// than carrying a second copy of the rules — two implementations of one rule is exactly how a
/// differential starts reporting its own drift as a finding.
pub(crate) fn decode_quoted_literal_body(body: &str) -> String {
    let mut output = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            // `\u{h…}`: a Unicode scalar value by its number. Read before the other escapes, on the text that
            // follows the backslash; a text that is no such escape falls through to the reading below.
            if let Some((decoded, consumed)) = decode_code_point_escape(chars.as_str()) {
                output.push(decoded);
                chars = chars.as_str()[consumed..].chars();
                continue;
            }
            match chars.next() {
                Some(escaped) => output.push(decode_one_character_escape(escaped)),
                None => output.push('\\'),
            }
        } else {
            output.push(ch);
        }
    }
    output
}

fn parse_raw_string_literal(input: &str, start: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(start).copied() != Some(b'r') || bytes.get(start + 1).copied() != Some(b'"') {
        return None;
    }
    let mut idx = start + 2;
    while idx < bytes.len() {
        if bytes[idx] == b'"' {
            let literal = input.get(start + 2..idx)?.to_string();
            return Some((literal, idx + 1));
        }
        idx += 1;
    }
    None
}

fn parse_regex_literal(input: &str, start: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(start).copied() != Some(b'/') {
        return None;
    }

    let mut idx = start + 1;
    let mut escaped = false;
    let mut in_class = false;
    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if escaped {
            escaped = false;
            idx += 1;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            idx += 1;
            continue;
        }
        if ch == '[' {
            in_class = true;
            idx += 1;
            continue;
        }
        if ch == ']' && in_class {
            in_class = false;
            idx += 1;
            continue;
        }
        if ch == '/' && !in_class {
            let pattern = input.get(start + 1..idx)?.to_string();
            return Some((pattern, idx + 1));
        }
        idx += 1;
    }
    None
}

/// LEXICAL-ANNOTATIONS.3c — parse a before-rule follow-restriction directive line
/// (`[> LIST ]` / `[>! LIST ]`) into the structured token payload consumed by the
/// IR. `LIST` is one or more items, each a `/regex/` or a `"string"`/`'string'`
/// literal, freely mixed and separated by whitespace and/or commas (the list is a
/// union). Returns `None` on any malformed input (unknown polarity, no items,
/// stray token, or unterminated literal) so the caller can fail loudly.
///
/// Polarity: `[> …]` is REQUIRE ("must be followed by one of LIST"); `[>! …]` is
/// FORBID ("must NOT be immediately followed by any of LIST").
fn parse_lexical_annotation_line(line: &str) -> Option<Value> {
    let trimmed = line.trim();
    let bytes = trimmed.as_bytes();
    if bytes.first().copied() != Some(b'[') || bytes.get(1).copied() != Some(b'>') {
        return None;
    }
    let mut idx = 2usize;
    let polarity = if bytes.get(idx).copied() == Some(b'!') {
        idx += 1;
        "forbid"
    } else {
        "require"
    };

    let mut items: Vec<Value> = Vec::new();
    let mut closed = false;
    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if ch.is_whitespace() || ch == ',' {
            idx += 1;
            continue;
        }
        if ch == ']' {
            closed = true;
            idx += 1;
            break;
        }
        if ch == '/' {
            let (pattern, next) = parse_regex_literal(trimmed, idx)?;
            items.push(json!({ "kind": "regex", "value": pattern }));
            idx = next;
            continue;
        }
        if ch == '"' || ch == '\'' {
            let (literal, next) = parse_quoted_literal(trimmed, idx)?;
            items.push(json!({ "kind": "literal", "value": literal }));
            idx = next;
            continue;
        }
        // Any other character inside the directive is malformed.
        return None;
    }

    // The list must be non-empty and the bracket must close, with nothing after it.
    if !closed || items.is_empty() || trimmed.get(idx..).map(str::trim) != Some("") {
        return None;
    }

    Some(json!({ "polarity": polarity, "items": items }))
}

fn parse_identifier(input: &str, start: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    let first = *bytes.get(start)? as char;
    if !(first == '_' || first.is_ascii_alphabetic()) {
        return None;
    }

    let mut idx = start + 1;
    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if ch == '_' || ch.is_ascii_alphanumeric() {
            idx += 1;
        } else {
            break;
        }
    }

    Some((input.get(start..idx)?.to_string(), idx))
}

fn parse_braced_quantifier(input: &str, start: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(start).copied() != Some(b'{') {
        return None;
    }

    let mut idx = start + 1;
    while idx < bytes.len() && bytes[idx] != b'}' {
        idx += 1;
    }
    if idx >= bytes.len() || bytes[idx] != b'}' {
        return None;
    }

    // `{n}`, `{n,}`, `{,m}` or `{n,m}`
    let content = input.get(start + 1..idx)?.trim().to_string();
    let bounds: Vec<&str> = content.split(',').map(str::trim).collect();
    let digits = |bound: &&str| bound.bytes().all(|byte| byte.is_ascii_digit());
    let some_bound = bounds.iter().any(|bound| !bound.is_empty());
    if bounds.len() > 2 || !some_bound || !bounds.iter().all(digits) {
        return None;
    }
    Some((content, idx + 1))
}

/// The weight of an alternative, `@30%`, for the sample generator: the digits and the byte behind it.
fn parse_alternative_weight(input: &str, start: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(start).copied() != Some(b'@') {
        return None;
    }

    let mut idx = start + 1;
    let digits_start = idx;
    while idx < bytes.len() && (bytes[idx] as char).is_ascii_digit() {
        idx += 1;
    }
    if idx == digits_start {
        return None;
    }
    if idx < bytes.len() && bytes[idx] == b'%' {
        idx += 1;
    }

    Some((
        input
            .get(digits_start..idx)?
            .trim_end_matches('%')
            .to_string(),
        idx,
    ))
}

fn parse_semantic_annotation_text(annotation: &str) -> Option<(String, String)> {
    let trimmed = annotation.trim();
    let content = trimmed.strip_prefix('@')?.trim();
    let separator_idx = find_top_level_colon(content)?;
    let name = content.get(..separator_idx)?.trim();
    let payload = content.get(separator_idx + 1..)?.trim();
    if name.is_empty() {
        return None;
    }
    Some((name.to_string(), payload.to_string()))
}

fn find_top_level_colon(content: &str) -> Option<usize> {
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut brace_depth = 0usize;

    for (idx, ch) in content.char_indices() {
        if let Some(quote) = in_quote {
            if escaped {
                escaped = false;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == quote {
                in_quote = None;
            }
            continue;
        }

        match ch {
            '"' | '\'' => in_quote = Some(ch),
            '(' => paren_depth += 1,
            ')' => paren_depth = paren_depth.saturating_sub(1),
            '[' => bracket_depth += 1,
            ']' => bracket_depth = bracket_depth.saturating_sub(1),
            '{' => brace_depth += 1,
            '}' => brace_depth = brace_depth.saturating_sub(1),
            ':' if paren_depth == 0 && bracket_depth == 0 && brace_depth == 0 => {
                return Some(idx);
            }
            _ => {}
        }
    }

    None
}

fn classify_return_annotation(body: &str) -> &'static str {
    let trimmed = body.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        "return_object"
    } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
        "return_array"
    } else {
        "return_scalar"
    }
}

#[cfg(test)]
mod tests {
    use super::{
        classify_return_annotation, parse_ebnf_file_to_raw_ast_envelope,
        parse_ebnf_text_to_raw_ast_envelope, parse_lexical_annotation_line,
        parse_semantic_annotation_text, tokenize_rule_expression,
    };
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn collect_rule_names(envelope: &serde_json::Value) -> BTreeSet<String> {
        envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist")
            .iter()
            .filter_map(|rule| {
                let head = rule.as_array()?.first()?.as_array()?;
                let token_type = head.first()?.as_str()?;
                let rule_name = head.get(1)?.as_str()?;
                (token_type == "rule").then(|| rule_name.to_string())
            })
            .collect()
    }

    #[test]
    fn tokenizes_basic_group_and_quantifier_expression() {
        let tokens =
            tokenize_rule_expression("(a | \"b\")*").expect("expression tokenization should work");
        let rendered = serde_json::to_string(&tokens).expect("json");
        assert!(rendered.contains("[\"group_open\",\"(\"]"));
        assert!(rendered.contains("[\"rule_reference\",\"a\"]"));
        assert!(rendered.contains("[\"operator\",\"|\"]"));
        assert!(rendered.contains("[\"quoted_string\",\"b\"]"));
        assert!(rendered.contains("[\"group_close\",\")\"]"));
        assert!(rendered.contains("[\"operator\",\"*\"]"));
    }

    #[test]
    fn tokenizes_regex_and_bounded_quantifier() {
        let tokens = tokenize_rule_expression("/[A-Z]+/{2,8}")
            .expect("regex and quantifier tokenization should work");
        let rendered = serde_json::to_string(&tokens).expect("json");
        assert!(rendered.contains("[\"regex\",\"[A-Z]+\"]"));
        assert!(rendered.contains("[\"quantifier\",\"2,8\"]"));
    }

    #[test]
    fn tokenizes_quoted_literals_with_decoded_escape_sequences() {
        let tokens = tokenize_rule_expression("\"\\\\d\" \"\\\\b\" \"\\f\" \"\\v\" \"\\\\\"")
            .expect("quoted literal tokenization should decode escapes");
        let rendered = serde_json::to_string(&tokens).expect("json");
        assert!(rendered.contains("[\"quoted_string\",\"\\\\d\"]"));
        assert!(rendered.contains("[\"quoted_string\",\"\\\\b\"]"));
        assert!(rendered.contains("[\"quoted_string\",\"\\f\"]"));
        assert!(rendered.contains("[\"quoted_string\",\"\\u000b\"]"));
        assert!(rendered.contains("[\"quoted_string\",\"\\\\\"]"));
    }

    /// The code-point escape of a quoted literal: `\u{h…}` is the character of that number, in every position of the
    /// literal and beside the other escapes.
    #[test]
    fn a_quoted_literal_names_a_character_by_its_code_point() {
        for (body, decoded) in [
            (r"\u{41}", "A"),
            (r"\u{0041}", "A"),
            (r"\u{0}", "\u{0}"),
            (r"\u{85}", "\u{85}"),
            (r"\u{2028}", "\u{2028}"),
            (r"\u{10FFFF}", "\u{10FFFF}"),
            (r"a\u{2029}b", "a\u{2029}b"),
            (r"\u{41}\u{42}", "AB"),
            (r"\n\u{41}\t", "\nA\t"),
            (r"\u{e9}", "\u{e9}"),
        ] {
            assert_eq!(super::decode_quoted_literal_body(body), decoded, "{body}");
        }
    }

    /// A text that is no code-point escape keeps the reading it had before the escape existed: the letter `u` and
    /// what follows it. A backslash pair is read first, so `\\u{41}` is a backslash and the text `u{41}`.
    #[test]
    fn a_text_that_is_no_code_point_escape_keeps_its_reading() {
        for (body, decoded) in [
            (r"\u", "u"),
            (r"\u{", "u{"),
            (r"\u{}", "u{}"),
            (r"\u{41", "u{41"),
            (r"\u{zz}", "u{zz}"),
            (r"\u{1234567}", "u{1234567}"),
            (r"\u{110000}", "u{110000}"),
            (r"\u{D800}", "u{D800}"),
            (r"\u{ 41}", "u{ 41}"),
            (r"\u0041", "u0041"),
            (r"\U00000041", "U00000041"),
            (r"\\u{41}", "\\u{41}"),
            (r"\U{41}", "U{41}"),
        ] {
            assert_eq!(super::decode_quoted_literal_body(body), decoded, "{body}");
        }
    }

    #[test]
    fn tokenizes_optional_brackets_as_group_plus_optional_operator() {
        let tokens =
            tokenize_rule_expression("[foo]").expect("optional bracket tokenization should work");
        let rendered = serde_json::to_string(&tokens).expect("json");
        assert!(rendered.contains("[\"group_open\",\"(\"]"));
        assert!(rendered.contains("[\"rule_reference\",\"foo\"]"));
        assert!(rendered.contains("[\"group_close\",\")\"]"));
        assert!(rendered.contains("[\"operator\",\"?\"]"));
    }

    #[test]
    fn tokenizes_lookahead_operators() {
        let tokens =
            tokenize_rule_expression("!keyword &identifier").expect("lookahead tokenization");
        let rendered = serde_json::to_string(&tokens).expect("json");
        assert!(rendered.contains("[\"operator\",\"!\"]"));
        assert!(rendered.contains("[\"operator\",\"&\"]"));
        assert!(rendered.contains("[\"rule_reference\",\"keyword\"]"));
        assert!(rendered.contains("[\"rule_reference\",\"identifier\"]"));
    }

    #[test]
    fn parses_semantic_annotation_name_and_payload() {
        let parsed = parse_semantic_annotation_text("@glued: true");
        assert_eq!(
            parsed,
            Some(("glued".to_string(), "true".to_string()))
        );
    }

    #[test]
    fn parses_semantic_annotation_with_nested_colons() {
        let parsed = parse_semantic_annotation_text(
            "@transform: map(field: \"a:b\", nested: [\"x:y\"], limit: 3)",
        );
        assert_eq!(
            parsed,
            Some((
                "transform".to_string(),
                "map(field: \"a:b\", nested: [\"x:y\"], limit: 3)".to_string(),
            ))
        );
    }

    #[test]
    fn classifies_return_annotation_shapes() {
        assert_eq!(classify_return_annotation("{a: 1}"), "return_object");
        assert_eq!(classify_return_annotation("[a, b]"), "return_array");
        assert_eq!(classify_return_annotation("$1"), "return_scalar");
    }

    #[test]
    fn parses_ebnf_text_into_raw_ast_envelope_with_annotations() {
        let input = r#"
@glued: true
entry := "a" -> {type: "node"}
"#;
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None)
            .expect("frontend parse should succeed");
        let grammar_name = envelope
            .get("grammar_name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("<missing>");
        assert_eq!(grammar_name, "mini");

        let raw_ast = envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist");
        assert_eq!(raw_ast.len(), 1, "expected one rule in raw_ast");
        let first_rule =
            serde_json::to_string(raw_ast[0].as_array().expect("rule array")).expect("rule json");
        assert!(
            first_rule.contains("[\"rule\",\"entry\"]"),
            "expected rule token in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"semantic_annotation\",[\"glued\",\"true\"]]"),
            "expected semantic annotation token in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"return_object\",\"{type: \\\"node\\\"}\"]"),
            "expected return annotation token in raw_ast, got: {}",
            first_rule
        );
    }

    /// Regression test for the EBNF frontend's inline-annotation over-grab.
    /// Before the fix, `split_rule_expression_and_return_annotation` returned
    /// everything after the first top-level `->` as the annotation, including
    /// any subsequent `|` branches, and the rule-level append in
    /// `convert_scanned_rule` placed the (mis-extracted) annotation at end of
    /// rule. The fix moves return-annotation tokenization into
    /// `tokenize_rule_expression`, where the `->` payload is bounded by the
    /// next top-level `|` or end-of-input, and the resulting `[return_*, ...]`
    /// token lands inline at its source position.
    #[test]
    fn inline_branch_level_return_annotation_lands_at_correct_branch_index() {
        let input = r#"
property_rule :=
    (key /\s*/ ":" /\s*/ value) -> {type: "kv", k: $1, v: $5} |
    bare_id |
    spread
"#;
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None)
            .expect("frontend parse should succeed");
        let raw_ast = envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist");
        assert_eq!(raw_ast.len(), 1);
        let rule_tokens = raw_ast[0].as_array().expect("rule array").clone();

        // Walk the rule tokens and verify (a) the annotation text is clean
        // (no over-grab of subsequent branches), (b) the annotation is typed
        // `return_object` (not `return_scalar`), and (c) it appears BEFORE
        // any top-level `|` operator so `extract_rule_annotations` will
        // attach it to branch_index 0.
        let mut annotation_position: Option<usize> = None;
        let mut first_pipe_position: Option<usize> = None;
        let mut annotation_type = String::new();
        let mut annotation_text = String::new();
        for (i, tok) in rule_tokens.iter().enumerate() {
            if let Some(arr) = tok.as_array() {
                let tag = arr.first().and_then(|v| v.as_str()).unwrap_or("");
                match tag {
                    "return_object" | "return_array" | "return_scalar" => {
                        if annotation_position.is_none() {
                            annotation_position = Some(i);
                            annotation_type = tag.to_string();
                            annotation_text =
                                arr.get(1).and_then(|v| v.as_str()).unwrap_or("").to_string();
                        }
                    }
                    "operator" => {
                        if arr.get(1).and_then(|v| v.as_str()) == Some("|")
                            && first_pipe_position.is_none()
                        {
                            first_pipe_position = Some(i);
                        }
                    }
                    _ => {}
                }
            }
        }

        let ann = annotation_position.expect("expected an inline return annotation token");
        let pipe = first_pipe_position.expect("expected the | operator after the annotation");
        assert!(
            ann < pipe,
            "annotation token (position {}) must precede the first | operator (position {}) so extract_rule_annotations attaches it to branch_index 0",
            ann,
            pipe
        );
        assert_eq!(
            annotation_type, "return_object",
            "annotation must be classified return_object (the over-grab bug used to misclassify as return_scalar)"
        );
        assert_eq!(
            annotation_text, "{type: \"kv\", k: $1, v: $5}",
            "annotation text must be exactly the inline payload, not over-grabbing subsequent | branches"
        );

        // The subsequent branches (`bare_id`, `spread`) must be present in
        // the token stream as rule_reference tokens. The over-grab bug used
        // to swallow them into the annotation text and drop them from the
        // tokenization.
        let rule_refs: Vec<&str> = rule_tokens
            .iter()
            .filter_map(|tok| {
                let arr = tok.as_array()?;
                if arr.first()?.as_str()? == "rule_reference" {
                    arr.get(1)?.as_str()
                } else {
                    None
                }
            })
            .collect();
        assert!(
            rule_refs.contains(&"bare_id"),
            "second branch's rule_reference 'bare_id' must be present in token stream, got refs: {:?}",
            rule_refs
        );
        assert!(
            rule_refs.contains(&"spread"),
            "third branch's rule_reference 'spread' must be present in token stream, got refs: {:?}",
            rule_refs
        );
    }

    #[test]
    fn parses_ebnf_text_into_raw_ast_with_decoded_terminal_escapes() {
        let input = r#"
entry := "\\d" "\\b" "\f" "\v" "\\"
"#;
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "escaped", None)
            .expect("frontend parse should succeed");
        let raw_ast = envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist");
        let first_rule =
            serde_json::to_string(raw_ast[0].as_array().expect("rule array")).expect("rule json");
        assert!(
            first_rule.contains("[\"quoted_string\",\"\\\\d\"]"),
            "expected decoded \\\\d terminal in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"quoted_string\",\"\\\\b\"]"),
            "expected decoded \\\\b terminal in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"quoted_string\",\"\\f\"]"),
            "expected decoded \\\\f terminal in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"quoted_string\",\"\\u000b\"]"),
            "expected decoded \\\\v terminal in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"quoted_string\",\"\\\\\"]"),
            "expected decoded backslash terminal in raw_ast, got: {}",
            first_rule
        );
    }

    #[test]
    fn preserves_multiline_semantic_annotation_blocks() {
        let input = r#"
@dispatch: {
    "range": make_range($1),
    "literal": make_literal($1)
}
entry = alpha
      | beta
"#;
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "multi", None)
            .expect("frontend parse should succeed");
        let raw_ast = envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist");
        assert_eq!(raw_ast.len(), 1, "expected one rule in raw_ast");
        let first_rule =
            serde_json::to_string(raw_ast[0].as_array().expect("rule array")).expect("rule json");
        assert!(
            first_rule.contains("[\"semantic_annotation\",[\"dispatch\",\"{\\n    \\\"range\\\": make_range($1),\\n    \\\"literal\\\": make_literal($1)\\n}\"]]"),
            "expected multiline dispatch annotation token in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"rule_reference\",\"alpha\"]"),
            "expected first alternative in raw_ast, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"rule_reference\",\"beta\"]"),
            "expected second alternative in raw_ast, got: {}",
            first_rule
        );
    }

    #[test]
    fn tokenizes_inline_semantic_annotations_inside_rule_body() {
        let expression = r#"
  @predicate: { name: has_fact, args: [type_name, $alpha], phase: branch, view: raw }
  alpha
| beta
"#;
        let tokens = tokenize_rule_expression(expression)
            .expect("inline semantic annotation tokenization should succeed");
        let first_rule = serde_json::to_string(&tokens).expect("token json");
        assert!(
            first_rule.contains(
                "[\"semantic_annotation_inline\",[\"predicate\",\"{ name: has_fact, args: [type_name, $alpha], phase: branch, view: raw }\"]]"
            ),
            "expected inline semantic annotation token in token stream, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"rule_reference\",\"alpha\"]"),
            "expected alpha token in token stream, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"rule_reference\",\"beta\"]"),
            "expected beta token in token stream, got: {}",
            first_rule
        );
    }

    #[test]
    fn tokenizes_same_line_inline_semantic_annotations_without_swallowing_branch_syntax() {
        let expression = r#"@sample: "nettype int nt;" alpha | beta"#;
        let tokens = tokenize_rule_expression(expression)
            .expect("same-line inline semantic annotation tokenization should succeed");
        let rendered = serde_json::to_string(&tokens).expect("token json");
        assert!(
            rendered.contains(
                "[\"semantic_annotation_inline\",[\"sample\",\"\\\"nettype int nt;\\\"\"]]"
            ),
            "expected same-line inline semantic annotation token in token stream, got: {}",
            rendered
        );
        assert!(
            rendered.contains("[\"rule_reference\",\"alpha\"]"),
            "expected same-line alpha token in token stream, got: {}",
            rendered
        );
        assert!(
            rendered.contains("[\"rule_reference\",\"beta\"]"),
            "expected same-line beta token in token stream, got: {}",
            rendered
        );
    }

    #[test]
    fn tokenizes_mid_sequence_semantic_annotations_inside_rule_body() {
        let expression = r#"
  alpha
  @predicate: { name: has_fact, args: [type_name, $beta], phase: branch, view: raw }
  beta
"#;
        let tokens = tokenize_rule_expression(expression)
            .expect("mid-sequence semantic annotation tokenization should succeed");
        let first_rule = serde_json::to_string(&tokens).expect("token json");
        assert!(
            first_rule.contains(
                "[\"semantic_annotation_mid_sequence\",[\"predicate\",\"{ name: has_fact, args: [type_name, $beta], phase: branch, view: raw }\"]]"
            ),
            "expected mid-sequence semantic annotation token in token stream, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"rule_reference\",\"alpha\"]"),
            "expected alpha token in token stream, got: {}",
            first_rule
        );
        assert!(
            first_rule.contains("[\"rule_reference\",\"beta\"]"),
            "expected beta token in token stream, got: {}",
            first_rule
        );
    }

    #[test]
    fn regex_frontend_keeps_trailing_helper_rules_present_in_source_grammar() {
        let grammar_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../grammars/regex.ebnf");
        let envelope =
            parse_ebnf_file_to_raw_ast_envelope(grammar_path.to_str().expect("utf8 path"))
                .expect("frontend parse should succeed");
        let rule_names = collect_rule_names(&envelope);

        for expected in [
            "code_not_squote_or_backslash",
            "code_safe_special",
            "letter",
            "digit",
            "hex_digit",
            "octal_digit",
            "whitespace",
            "any_char",
            "special_char",
        ] {
            assert!(
                rule_names.contains(expected),
                "expected regex helper rule '{}' to remain present in Rust raw_ast export",
                expected
            );
        }
    }

    #[test]
    fn ebnf_frontend_can_export_tracked_ebnf_grammar_even_when_generated_verify_is_partial() {
        let grammar_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../grammars/ebnf.ebnf");
        let envelope =
            parse_ebnf_file_to_raw_ast_envelope(grammar_path.to_str().expect("utf8 path"))
                .expect("tracked ebnf grammar should still export through the hybrid frontend");
        let rule_names = collect_rule_names(&envelope);

        for expected in [
            "grammar_file",
            "rule_definition",
            "sequence",
            "inline_semantic_annotation",
        ] {
            assert!(
                rule_names.contains(expected),
                "expected ebnf rule '{}' to remain present in Rust raw_ast export",
                expected
            );
        }
    }

    // LEXICAL-ANNOTATIONS.3c — the before-rule follow-restriction directive parser.
    #[test]
    fn parses_lexical_follow_restriction_directives() {
        // FORBID with a mixed regex + literal union list.
        let forbid = parse_lexical_annotation_line("[>! /\\w/, \"endmodule\"]")
            .expect("forbid directive should parse");
        assert_eq!(forbid["polarity"], "forbid");
        assert_eq!(forbid["items"][0]["kind"], "regex");
        assert_eq!(forbid["items"][0]["value"], "\\w");
        assert_eq!(forbid["items"][1]["kind"], "literal");
        assert_eq!(forbid["items"][1]["value"], "endmodule");

        // REQUIRE with a single literal item.
        let require =
            parse_lexical_annotation_line("[> \"x\"]").expect("require directive should parse");
        assert_eq!(require["polarity"], "require");
        assert_eq!(require["items"].as_array().expect("items array").len(), 1);
        assert_eq!(require["items"][0]["kind"], "literal");

        // Malformed: unknown polarity body, empty list, stray token, trailing junk.
        assert!(parse_lexical_annotation_line("[x]").is_none());
        assert!(parse_lexical_annotation_line("[>!]").is_none());
        assert!(parse_lexical_annotation_line("[>! foo]").is_none());
        assert!(parse_lexical_annotation_line("[>! \"a\"] extra").is_none());
    }

    // LEXICAL-ANNOTATIONS.3c — a before-rule directive binds the next rule header and
    // surfaces as a `lexical_annotation` token in the raw_ast envelope.
    #[test]
    fn before_rule_lexical_annotation_binds_following_rule() {
        let grammar = "[>! \"<\"]\nlt := \"<\"\nother := \"y\"\n";
        let envelope = parse_ebnf_text_to_raw_ast_envelope(grammar, "lex_test", None)
            .expect("envelope should parse");
        let raw_ast = envelope["raw_ast"].as_array().expect("raw_ast array");

        // The directive attaches to `lt` (the following rule), not `other`.
        let lt_rule = raw_ast
            .iter()
            .find(|rule| {
                rule.as_array()
                    .and_then(|tokens| tokens.first())
                    .and_then(|head| head.as_array())
                    .and_then(|head| head.get(1))
                    .and_then(serde_json::Value::as_str)
                    == Some("lt")
            })
            .expect("rule `lt` should be present");
        let lt_tokens = lt_rule.as_array().expect("lt tokens");
        let lexical = lt_tokens
            .iter()
            .find(|token| {
                token
                    .as_array()
                    .and_then(|parts| parts.first())
                    .and_then(serde_json::Value::as_str)
                    == Some("lexical_annotation")
            })
            .expect("lt should carry a lexical_annotation token");
        let payload = &lexical.as_array().expect("token array")[1];
        assert_eq!(payload["polarity"], "forbid");
        assert_eq!(payload["items"][0]["kind"], "literal");
        assert_eq!(payload["items"][0]["value"], "<");

        // `other` must NOT carry the directive.
        let other_rule = raw_ast
            .iter()
            .find(|rule| {
                rule.as_array()
                    .and_then(|tokens| tokens.first())
                    .and_then(|head| head.as_array())
                    .and_then(|head| head.get(1))
                    .and_then(serde_json::Value::as_str)
                    == Some("other")
            })
            .expect("rule `other` should be present");
        assert!(
            !other_rule
                .as_array()
                .expect("other tokens")
                .iter()
                .any(|token| token
                    .as_array()
                    .and_then(|parts| parts.first())
                    .and_then(serde_json::Value::as_str)
                    == Some("lexical_annotation")),
            "follow-restriction must bind only the immediately following rule"
        );
    }

    // GRAMMAR-WELLFORMED.H.5.1.2 — CONSECUTIVE before-rule directives, each above a
    // single-line rule, must EACH bind their own following rule. Regression: previously
    // `collect_rule_body` did not terminate the preceding rule's body on a `[>` line, so a
    // single-line rule (`kw_a`) absorbed the NEXT rule's `[>! …]` directive line into its
    // own body, and only the FIRST directive in a stacked run bound (the svpp directive
    // keywords `` `define ``/`` `undef ``/… all share this layout).
    #[test]
    fn consecutive_before_rule_lexical_annotations_each_bind_their_own_rule() {
        let grammar = "[>! /\\w/]\nkw_a := /a\\b/\n[>! /\\w/]\nkw_b := /b\\b/\n";
        let envelope = parse_ebnf_text_to_raw_ast_envelope(grammar, "lex_stack_test", None)
            .expect("envelope should parse");
        let raw_ast = envelope["raw_ast"].as_array().expect("raw_ast array");

        let rule_has_forbid = |name: &str| -> bool {
            raw_ast
                .iter()
                .find(|rule| {
                    rule.as_array()
                        .and_then(|tokens| tokens.first())
                        .and_then(|head| head.as_array())
                        .and_then(|head| head.get(1))
                        .and_then(serde_json::Value::as_str)
                        == Some(name)
                })
                .and_then(|rule| rule.as_array())
                .map(|tokens| {
                    tokens.iter().any(|token| {
                        token
                            .as_array()
                            .and_then(|parts| parts.first())
                            .and_then(serde_json::Value::as_str)
                            == Some("lexical_annotation")
                    })
                })
                .unwrap_or(false)
        };

        assert!(
            rule_has_forbid("kw_a"),
            "the first stacked directive must bind kw_a"
        );
        assert!(
            rule_has_forbid("kw_b"),
            "the second stacked directive must bind kw_b (regression: it was absorbed into kw_a's body)"
        );
    }

    /// EBNF-FRONTEND-SILENT-TRUNCATION.6 (a)+(b): an indented `#` comment on the line
    /// after an inline return annotation is NOT part of the payload. Before the fix the
    /// token read `["return_scalar", "{kind: \"x\"}\n     # a comment ..."]`.
    #[test]
    fn inline_return_annotation_payload_excludes_following_comment_lines() {
        for (label, input) in [
            (
                "hash comment",
                "a := b -> {kind: \"x\"}\n     # a comment after the annotation\n   | c -> {kind: \"y\"}\nb := \"b\"\nc := \"c\"\n",
            ),
            (
                "slash-slash comment (ebnf.ebnf:585)",
                "a := b -> {kind: \"x\"}\n     // a comment after the annotation\n   | c -> {kind: \"y\"}\nb := \"b\"\nc := \"c\"\n",
            ),
        ] {
            let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None)
                .expect("frontend parse should succeed");
            let raw_ast = envelope
                .get("raw_ast")
                .and_then(serde_json::Value::as_array)
                .expect("raw_ast array should exist");
            assert_eq!(raw_ast.len(), 3, "{label}: three rules");
            let first = serde_json::to_string(raw_ast[0].as_array().expect("rule array"))
                .expect("rule json");
            assert!(
                first.contains("[\"return_object\",\"{kind: \\\"x\\\"}\"]"),
                "{label}: the first annotation must be return_object with payload exactly {{kind: \"x\"}}, got: {first}"
            );
            assert!(
                first.contains("[\"return_object\",\"{kind: \\\"y\\\"}\"]"),
                "{label}: the second branch's annotation must survive intact, got: {first}"
            );
            assert!(
                !first.contains("comment after"),
                "{label}: comment text must not reach the raw_ast, got: {first}"
            );
            assert!(
                !first.contains("return_scalar"),
                "{label}: nothing here is a scalar annotation, got: {first}"
            );
        }
    }

    /// The same for a SCALAR payload: `$1` followed by a comment line stays `$1`.
    #[test]
    fn inline_scalar_return_annotation_payload_excludes_following_comment_line() {
        let input = "a := b -> $1\n     # a comment after the annotation\n   | c -> $1\nb := \"b\"\nc := \"c\"\n";
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None)
            .expect("frontend parse should succeed");
        let raw_ast = envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist");
        let first = serde_json::to_string(raw_ast[0].as_array().expect("rule array"))
            .expect("rule json");
        assert!(
            first.contains("[\"return_scalar\",\"$1\"]"),
            "the scalar payload must be exactly $1, got: {first}"
        );
        assert!(!first.contains("comment after"), "got: {first}");
    }

    /// EBNF-FRONTEND-SILENT-TRUNCATION.6: `//` is a line comment everywhere the meta-grammar
    /// says it is (`grammars/ebnf.ebnf:583-586`) — at top level (skipped like `#`), at column 0
    /// inside a body (trivia, since `.2`: the body continues to the next top-level element), and
    /// mid-line in a body (skipped to end of line, never read as a regex literal). The shipped SV
    /// grammar carries 77 such lines.
    #[test]
    fn slash_slash_is_a_line_comment_in_every_position() {
        let input = "// a top-level comment\na := b // trailing comment, not a regex\n   | c\n// column-0 comment inside the body\n   | d\nb := \"b\"\nc := \"c\"\nd := \"d\"\n";
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None)
            .expect("frontend parse should succeed");
        let raw_ast = envelope
            .get("raw_ast")
            .and_then(serde_json::Value::as_array)
            .expect("raw_ast array should exist");
        assert_eq!(raw_ast.len(), 4, "a, b, c, d — the comment lines define nothing");
        let first = serde_json::to_string(raw_ast[0].as_array().expect("rule array"))
            .expect("rule json");
        assert!(!first.contains("\"regex\""), "`//` must not be read as a regex literal: {first}");
        assert!(
            first.contains("[\"rule_reference\",\"b\"]")
                && first.contains("[\"rule_reference\",\"c\"]")
                && first.contains("[\"rule_reference\",\"d\"]"),
            "b, c AND d are alternatives of a — a column-0 comment line is trivia inside the body (EBNF-FRONTEND-SILENT-TRUNCATION.2): {first}"
        );
        assert!(!first.contains("comment inside"), "comment text must not reach the raw_ast: {first}");
    }

    /// EBNF-FRONTEND-SILENT-TRUNCATION.2: what ends a rule body is what `grammars/ebnf.ebnf` says
    /// ends it — the next rule header, `@` annotation, `[>` directive or include directive. A blank
    /// line or a comment line at column 0 is trivia inside the body. The five cases are the tree's
    /// founding experiment (SV-CORPUS-GRAD.3.19): all declare THREE alternatives.
    #[test]
    fn a_rule_body_ends_at_the_next_top_level_element_not_at_a_blank_or_comment_line() {
        fn alternatives(input: &str, rule: &str) -> usize {
            let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None)
                .expect("frontend parse should succeed");
            let raw_ast = envelope.get("raw_ast").and_then(serde_json::Value::as_array).expect("raw_ast");
            for r in raw_ast {
                let toks = r.as_array().expect("rule array");
                if toks[0].as_array().and_then(|t| t.get(1)).and_then(|v| v.as_str()) != Some(rule) {
                    continue;
                }
                let (mut depth, mut bars) = (0usize, 0usize);
                for t in toks {
                    let a = t.as_array().expect("token");
                    match (a[0].as_str().unwrap_or(""), a.get(1).and_then(|v| v.as_str()).unwrap_or("")) {
                        ("group_open", _) => depth += 1,
                        ("group_close", _) => depth = depth.saturating_sub(1),
                        ("operator", "|") if depth == 0 => bars += 1,
                        _ => {}
                    }
                }
                return bars + 1;
            }
            panic!("rule {rule} not found");
        }
        let tail = "b := \"b\"\nc := \"c\"\nd := \"d\"\n";
        for (label, body, want) in [
            ("C_baseline", "a := b\n   | c\n   | d\n", 3),
            ("D_indented_comment", "a := b\n   # indented\n   | c\n   | d\n", 3),
            ("B_hash_in_string", "@probe_sample: \"x #(y)\"\na := b\n   | c\n   | d\n", 3),
            ("A_col0_comment_after_alt1", "a := b\n# column 0\n   | c\n   | d\n", 3),
            ("E_col0_comment_after_alt2", "a := b\n   | c\n# column 0\n   | d\n", 3),
            ("blank_line_between_alternatives", "a := b\n\n   | c\n   | d\n", 3),
            ("slash_slash_col0_between_alternatives", "a := b\n// column 0\n   | c\n   | d\n", 3),
            ("comment_then_rule_level_annotation", "a := b\n   | c\n   | d\n# column 0\n   -> {kind: \"x\"}\n", 3),
        ] {
            let input = format!("{body}{tail}");
            assert_eq!(alternatives(&input, "a"), want, "{label}: {input}");
        }
        // Terminators still terminate: a rule header, an `@` annotation and a `[>` directive after a
        // blank/comment gap start the NEXT element, and the comment between two rules belongs to neither.
        let input = "a := b\n# between rules\n\nc := \"c\"\n@profiles: [\"x\"]\nd := \"d\"\n[> /x/]\ne := \"e\"\nb := \"b\"\n";
        let envelope = parse_ebnf_text_to_raw_ast_envelope(input, "mini", None).expect("parse");
        let raw_ast = envelope.get("raw_ast").and_then(serde_json::Value::as_array).expect("raw_ast");
        assert_eq!(raw_ast.len(), 5, "a, c, d, e, b — five rules");
        assert_eq!(alternatives(input, "a"), 1);
        let first = serde_json::to_string(raw_ast[0].as_array().expect("rule")).expect("json");
        assert!(!first.contains("between rules"), "a comment between two rules reaches no rule: {first}");
        let third = serde_json::to_string(raw_ast[2].as_array().expect("rule")).expect("json");
        assert!(third.contains("[\"semantic_annotation\",[\"profiles\""), "the @ annotation binds d: {third}");
    }

    /// EBNF-FRONTEND-SILENT-TRUNCATION.4: an inline `->` inside a parenthesized (or optional) group
    /// is legal by the meta-grammar and NOT implemented here; it used to be re-read as a braced
    /// QUANTIFIER of the preceding element. It is now refused at the byte, naming the rule, the
    /// construct and the workaround. Strings and regex literals containing `->` are untouched.
    #[test]
    fn inline_return_annotation_inside_a_group_is_refused_at_the_byte_not_reread_as_a_quantifier() {
        let tail = "a := \"a\"\nb := \"b\"\nc := \"c\"\nd := \"d\"\n";
        for (label, body) in [
            ("parenthesized group (the founding case)", "top := a ( b -> {kind: \"bee\"} | c ) d -> {kind: \"top\"}\n"),
            ("optional group", "top := a [ b -> $1 ] d\n"),
            ("nested group", "top := a ( b ( c -> {k: 1} | d ) ) d\n"),
        ] {
            let input = format!("{body}{tail}");
            let err = parse_ebnf_text_to_raw_ast_envelope(&input, "mini", None)
                .err()
                .unwrap_or_else(|| panic!("{label}: must be refused, not parsed"));
            let text = format!("{err:#}");
            assert!(text.contains("rule 'top'"), "{label}: the refusal names the rule: {text}");
            assert!(text.contains("inside a parenthesized/optional group at byte"), "{label}: located: {text}");
            assert!(text.contains("lift the group into a named rule"), "{label}: the workaround is in the message: {text}");
            assert!(!text.contains("Unknown quantifier"), "{label}: never a quantifier error: {text}");
        }
        // Controls on the same wiring: a group without `->` parses with the rule-level annotation
        // intact, and `->` inside a string or a regex literal inside a group is not an annotation.
        for (label, body, must_contain) in [
            ("group without annotation", "top := a ( b | c ) d -> {kind: \"top\"}\n", "[\"return_object\",\"{kind: \\\"top\\\"}\"]"),
            ("`->` inside a quoted string in a group", "top := a ( \"->\" | c ) d\n", "[\"quoted_string\",\"->\"]"),
            ("`->` inside a regex in a group", "top := a ( /->/ | c ) d\n", "[\"regex\",\"->\"]"),
        ] {
            let input = format!("{body}{tail}");
            let envelope = parse_ebnf_text_to_raw_ast_envelope(&input, "mini", None)
                .unwrap_or_else(|e| panic!("{label}: must parse: {e:#}"));
            let first = serde_json::to_string(envelope["raw_ast"][0].as_array().expect("rule")).expect("json");
            assert!(first.contains(must_contain), "{label}: {first}");
            assert!(!first.contains("\"quantifier\""), "{label}: no quantifier token may appear: {first}");
        }
    }

    /// EBNF-FRONTEND-SILENT-TRUNCATION.5: a grammar file that is valid EBNF but not UTF-8 is READ,
    /// not refused — and reads to the SAME envelope as its UTF-8 twin. Fixtures under
    /// rust/test_data/ebnf_frontend/: the same five lines as UTF-8, ISO-8859-1 (`©` = 0xA9) and
    /// UTF-16LE with BOM; plus a UTF-8 includer of the Latin-1 file.
    #[test]
    fn a_non_utf8_grammar_is_read_to_the_same_envelope_as_its_utf8_twin() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test_data/ebnf_frontend");
        let scrub = |v: serde_json::Value| -> String {
            // the envelope names its source file; compare the raw_ast only
            serde_json::to_string(&v["raw_ast"]).expect("json")
        };
        let utf8 = parse_ebnf_file_to_raw_ast_envelope(root.join("encoding_utf8.ebnf").to_str().unwrap())
            .expect("the UTF-8 twin parses");
        let utf8_ast = scrub(utf8);
        assert!(utf8_ast.contains("[\"rule\",\"top\"]"), "{utf8_ast}");
        for name in ["encoding_latin1.ebnf", "encoding_utf16le.ebnf"] {
            let path = root.join(name);
            let v = parse_ebnf_file_to_raw_ast_envelope(path.to_str().unwrap())
                .unwrap_or_else(|e| panic!("{name} must be READ, not refused: {e:#}"));
            assert_eq!(scrub(v), utf8_ast, "{name}: same grammar text, same envelope");
        }
        let inc = parse_ebnf_file_to_raw_ast_envelope(root.join("encoding_includer_utf8.ebnf").to_str().unwrap())
            .unwrap_or_else(|e| panic!("a UTF-8 grammar including a Latin-1 file must parse: {e:#}"));
        assert!(scrub(inc).contains("[\"rule\",\"top\"]"), "the included Latin-1 rules are present");
    }

    /// What the two readers of a grammar file say: the hand-written one of this module, without its question to the other,
    /// and the parser generated from `grammars/ebnf.ebnf`.
    #[cfg(has_generated_ebnf_parser)]
    fn both_verdicts(text: &str) -> (bool, bool) {
        let by_hand = super::scan_top_level_rules(text)
            .and_then(|rules| {
                rules
                    .iter()
                    .map(super::convert_scanned_rule)
                    .collect::<anyhow::Result<Vec<_>>>()
            })
            .is_ok();
        let by_grammar = std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(256 * 1024 * 1024)
                .spawn_scoped(scope, || {
                    let arena = crate::ast_pipeline::NodeArena::new();
                    let mut parser = super::EbnfParser::new(
                        text,
                        &arena,
                        super::runtime_logger_box("both_verdicts"),
                    );
                    parser.parse_full_grammar_file().is_ok()
                })
                .expect("a thread for the generated parser")
                .join()
                .expect("the generated parser returns")
        });
        (by_hand, by_grammar)
    }

    /// EBNF-FRONTEND-SILENT-TRUNCATION.7 and .8: text that is no element of the notation is refused, by both readers. The
    /// hand-written one skipped each of these in silence until 2026-12-16 and went on with another grammar.
    #[cfg(has_generated_ebnf_parser)]
    #[test]
    fn text_outside_the_notation_is_refused_by_both_readers() {
        for text in [
            // a character that starts no element
            "a := b % c\n",
            "a := [a-z]\n",
            "a := b ; c\n",
            "a := \\n\n",
            "a := b ~ \"x\"\n",
            "a := \u{3b5}\n",
            // two rules on one line, and a rule that does not start in the first column
            "a := b c := \"d\"\n",
            "a := b\n  c := \"d\"\n",
            // brackets
            "a := b )\n",
            "a := b ]\n",
            "a := ( b\n",
            "a := [ b )\n",
            // quantifiers and weights
            "a := b{}\n",
            "a := b{x}\n",
            "a := b{1,2,3}\n",
            "a := b @30%\n",
            "a := b @30% | c\n",
            "a := ( b @30% c )\n",
            // annotations
            "a := @inline b\n",
            "@inline\na := b\n",
            "a := b\n@kept: true\n",
            "a := b\n[> \"x\" ]\n",
            "[> ]\na := b\n",
            "[> b ]\na := b\n",
            // return templates
            "a := b ->\n",
            "a := b -> | c\n",
            "a := b -> {k: $1\n",
            "a := b -> {k: $1}\nstray words\n/ c\n",
            // block comments stand between rules
            "a := b /* c */ d\n",
            "a := b -> $1 /* c */ $2\n",
            "/* not closed\na := b\n",
            "/* c */ ) a := b\n",
            // text outside every rule
            "stray words\na := b\n",
            "(* c *)\na := b\n",
        ] {
            assert_eq!(both_verdicts(text), (false, false), "{text:?}");
        }
    }

    /// Each construct of the notation, read by both readers.
    #[cfg(has_generated_ebnf_parser)]
    #[test]
    fn every_construct_of_the_notation_is_accepted_by_both_readers() {
        for text in [
            "a := b\n",
            "a ::= b\nc = d\ne :- f\n",
            "a := b | c\n",
            "a := b\n\n# comment\n// comment\n   | c\n",
            "a := ( b | c ) [ d ] e? f* g+ h{2} i{2,} j{,3} k{2,3} !l &m\n",
            "a := \"x\" 'y' r\"z\\\" /[a-z]+/ /[^/]/ / / /\\//\n",
            "a := @30% b | @70% c\n",
            "a := ( @30% b | @70% c )\n",
            "@entry: true\na := b\n",
            "@rows: [\n  { open: \"[\", close: ']' },\n  { open: \"}\" }\n]\na := b\n",
            "[> /[^a/]/, \"x\" ]\n[>! /\\w/ ]\n@kept: true\na := b\n",
            "a := @sample: \"b c\" b @sample: {k: 1} c | @note: word d\n",
            "a := b -> $1\n",
            "a := b -> {k: $1[$2], w: word, t: ($1*).x, s: \"|\"} | c -> [$1, # why\n  $2::2*]\n",
            "/* c */\na := b\n/* a commented rule:\nc := d\n*/\ne := f\n",
            "@kept: true\n/* c */\na := b\n",
        ] {
            assert_eq!(both_verdicts(text), (true, true), "{text:?}");
        }
    }

    /// A file that the meta-grammar refuses is refused with the place, and its line, named.
    #[cfg(has_generated_ebnf_parser)]
    #[test]
    fn the_refusal_of_the_meta_grammar_names_the_line() {
        let text = "a := b\n/* c */ d := e\n";
        let refusal = super::verify_with_meta_grammar("a := b\n\n) c\n", "g.ebnf")
            .expect_err("`) c` is no grammar")
            .to_string();
        assert!(refusal.contains("'g.ebnf'"), "{refusal}");
        assert!(refusal.contains("(line 3: `) c`)"), "{refusal}");
        // The meta-grammar lets an item follow a block comment on its line; the hand-written reader, which the pipeline
        // runs first, asks for a new line.
        assert_eq!(both_verdicts(text), (false, true));
    }
}
