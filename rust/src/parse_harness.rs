//! PARSE-HARNESS.3 — the compile-and-run harness (approach 2), authoritative BY CONSTRUCTION.
//!
//! # What this is
//!
//! [`compile_and_parse`] takes an **arbitrary** grammar (`grammars/foo.ebnf`) and an input string,
//! runs the **real PGEN codegen**, compiles the emitted parser as a **throwaway external crate**, runs
//! it on the input, and returns the [`ParseOutcome`] — the accept/reject verdict, the
//! `furthest_position` on reject, and the **typed AST** on accept. It needs **no registry wiring and no
//! `pgen` rebuild**: the probe grammar never becomes a compiled-in parser, so this is the self-contained
//! path that approach 3 (the [`crate::parser_registry`] `scratch` slot) is not.
//!
//! # Why it is trustworthy ("authoritative by construction")
//!
//! The harness does **not** re-implement parsing. It invokes the shipped `ast_pipeline` codegen and the
//! shipped `pgen` runtime, exactly as `make focus_<grammar>` does — the *only* new (trusted) surface is
//! this plumbing (codegen invocation + throwaway-crate synthesis + I/O marshalling). That surface is
//! covered by an integration test that reproduces a *registered* grammar's known verdict + typed AST
//! through the harness (see `tests` at the bottom of this file). Because it runs the real generated
//! parser + real runtime, its verdict/AST are byte-for-byte what the shipped parser produces.
//!
//! # The load-bearing feasibility fact (spike-verified, PARSE-HARNESS.3)
//!
//! A generated parser's source hard-codes `use crate::ast_pipeline::{…}`. Inside `pgen` that resolves
//! against the whole crate (including `pub(crate)` items); an **external** crate sees only `pub` items.
//! A static audit of every `generated/*_parser.rs` shows they reach **only** `crate::ast_pipeline::*`
//! (22 distinct symbols, all `pub`) plus the externs `regex` / `rustc_hash` / `smallvec` /
//! `serde_json` (`smallvec` since RGX-0078.5.i.14/C3's inline-small thin-memo segments). So a
//! throwaway crate that (a) path-depends on `pgen`, (b) adds the single shim `use pgen::ast_pipeline;`
//! at its crate root — which makes the generated file's `crate::ast_pipeline::…` paths resolve to
//! `pgen`'s — and (c) `include!`s the generated parser, **compiles and runs**. [`ParseNode`] derives
//! `serde::Serialize`, so the throwaway emits the *same* typed-AST JSON the registry's
//! `parse_node_to_json` (`serde_json::to_value(node)`) does.
//!
//! [`ParseNode`]: crate::ast_pipeline::ParseNode
//!
//! # A consumer that drives rule methods ([`compile_and_drive`], `ENGINE-UNIVERSAL-SERVICES.121` L5)
//!
//! [`compile_and_parse`] runs one parse from an entry rule. [`compile_and_drive`] runs a
//! [`DriveScript`] instead: calls made in order on ONE parser — a rule method directly or through the
//! parser's `speculate`, or a whole parse — and after each call what the parser holds: its cursor, the
//! semantic facts in its store, the rules its coverage counts. It is how a failed rule method's
//! residue, and a second whole parse on one parser, are measured on a grammar that is not a shipped
//! family's.
//!
//! # Cost & reuse
//!
//! The dominant cost is the throwaway crate's **first** `cargo build`, which compiles the `pgen` lib as
//! a dependency (seconds→a couple of minutes cold). Subsequent probes that reuse the same
//! [`CompileAndParseOptions::workdir`] recompile only the tiny probe bin (`pgen` stays cached in the
//! isolated target dir), so a batch driver — e.g. the PARSE-HARNESS.5 differential-equivalence gate,
//! for which this harness is the CI oracle — pays the `pgen` compile once. The isolated
//! `CARGO_TARGET_DIR` also means a nested `cargo build` here never contends on an outer `cargo test`'s
//! `pgen` target lock.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ast_pipeline::TraceLevel;
pub use crate::parse_harness_interpreter::ResourceKind;

/// The verdict + typed AST produced by running an arbitrary grammar's REAL generated parser on an input.
///
/// `accepted == true` iff the parser fully consumed the input. On accept, [`ast_json`](Self::ast_json)
/// is `Some(<typed AST>)` and [`error`](Self::error) is `None`; on reject the two swap.
/// [`furthest_position`](Self::furthest_position) is always the deepest input byte any branch reached
/// (the A2.2/A2.3-grade reject locus — see [`crate::parser_registry`]).
#[derive(Debug, Clone, PartialEq)]
pub struct ParseOutcome {
    /// `true` iff the parser consumed the entire input (a full parse).
    pub accepted: bool,
    /// The deepest input byte any branch reached (even if it later backtracked). On reject this is the
    /// real defect locus; on accept it is typically the input length.
    pub furthest_position: usize,
    /// The reject message on `!accepted`; `None` on accept.
    pub error: Option<String>,
    /// The typed AST (`serde_json::to_value(&ParseNode)`) on accept; `None` on reject. This is
    /// byte-for-byte the shape [`crate::parser_registry::parse_sample_ast_json`] returns for a
    /// registered grammar.
    pub ast_json: Option<serde_json::Value>,
    /// `ENGINE-UNIVERSAL-SERVICES.123`: the clause a second pass named. Only a caller that asked
    /// (`CompileAndParseOptions::read_refusal`, the interpreter's `interpret_read_refusal`) gets one.
    pub refusal: Option<crate::ast_pipeline::semantic_runtime::GrammarRefusal>,
}

/// `ENGINE-UNIVERSAL-SERVICES.186`: an outcome frees its tree without recursion, so a caller may drop the outcome of a
/// deep text on any stack. A field cannot be moved out of an outcome: take the tree with `outcome.ast_json.take()`.
impl Drop for ParseOutcome {
    fn drop(&mut self) {
        if let Some(tree) = self.ast_json.take() {
            free_tree(tree);
        }
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.186`: frees a JSON tree of any depth without recursion.
///
/// `serde_json::Value` frees itself recursively, one call per nesting level, so a deep tree can end a thread whose
/// stack is smaller than the tree (measured on a debug build: 2 MiB frees 509 levels of `nested := "(" nested ")" |
/// "x"`, 8 MiB 2033). A caller that takes a tree out of an outcome (`outcome.ast_json.take()`) and may hold a deep
/// one frees it here.
pub fn free_tree(tree: serde_json::Value) {
    let mut pending = vec![tree];
    while let Some(mut value) = pending.pop() {
        match &mut value {
            serde_json::Value::Array(items) => pending.append(items),
            serde_json::Value::Object(members) => {
                pending.extend(std::mem::take(members).into_iter().map(|(_, member)| member));
            }
            _ => {}
        }
        // `value` holds no child now, so its drop goes no deeper.
    }
}

/// Knobs for [`compile_and_parse`]. All optional; [`Default`] mirrors the standard PGEN working tree.
#[derive(Debug, Clone)]
pub struct CompileAndParseOptions {
    /// Parse from an alternate start symbol (`parse_full_from(entry)`); `None` = the grammar's canonical
    /// entry (`parse_full()`). The harness is entry-rule-agnostic, exactly like the scratch slot.
    pub entry_rule: Option<String>,
    /// The `ast_pipeline` binary used for codegen. It MUST be built with `--features ebnf_dual_run` so it
    /// can read a `.ebnf` directly. Default: `<pgen>/target/debug/ast_pipeline` (the standard tree's
    /// build carries `ebnf_dual_run`).
    pub ast_pipeline_bin: Option<PathBuf>,
    /// The `pgen` crate directory the throwaway crate path-depends on. Default: this crate's
    /// `CARGO_MANIFEST_DIR` (i.e. the `pgen` crate being compiled).
    pub pgen_manifest_dir: Option<PathBuf>,
    /// Working directory for the probe artifacts + isolated cargo target dir. Default: a fresh temp dir
    /// under the system temp root. Reuse one dir across probes to keep the `pgen` build cached.
    pub workdir: Option<PathBuf>,
    /// Keep the working directory after the call (for debugging). Default `false` → removed on success.
    /// A FAILED call always keeps the workdir so it can be inspected, regardless of this flag.
    pub keep_workdir: bool,
    /// Pass `--eliminate-left-recursion` to codegen (default `true` — mirrors the shipped `RUST_GENERATOR`
    /// recipe). Only set `false` for a deliberate no-LR-elimination experiment.
    pub eliminate_left_recursion: bool,
    /// `PROFILE-ALIAS.2`: request a dialect profile SPELLING before parsing — the probe calls
    /// `set_grammar_profile(Some(<spelling>))` on the compiled parser, so the artifact's own
    /// resolution (declared `@profile_alias` spellings, unknown-value pass-through) is what gates
    /// `@profiles` rules. `None` (default) = the artifact's constructor posture (the declared
    /// `@default_profile` if any, else unset/permissive).
    pub requested_profile: Option<String>,
    /// `ENGINE-UNIVERSAL-SERVICES.123`: after the parse, build a second parser over the input and call
    /// its `read_refusal`. Only for a grammar that declares `@refusal`: no other parser has the method.
    pub read_refusal: bool,
}

impl Default for CompileAndParseOptions {
    fn default() -> Self {
        Self {
            entry_rule: None,
            ast_pipeline_bin: None,
            pgen_manifest_dir: None,
            workdir: None,
            keep_workdir: false,
            eliminate_left_recursion: true,
            requested_profile: None,
            read_refusal: false,
        }
    }
}

/// How one [`DrivenEntry`] calls the generated parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrivenCall {
    /// `parse_<rule>()`: the rule's method, called directly.
    Direct,
    /// `speculate(|parser| parser.parse_<rule>())`: the rule's method under the parser's rollback.
    Speculative,
    /// `parse_full()`: a whole parse from the grammar's entry rule (`ENGINE-UNIVERSAL-SERVICES.126`).
    WholeParse,
    /// `parse_full_from("<rule>")`: a whole parse from the named rule as its entry.
    WholeParseFrom,
}

/// One call of a [`DriveScript`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrivenEntry {
    /// The grammar rule the call names; empty for [`DrivenCall::WholeParse`].
    pub rule: String,
    /// The call.
    pub call: DrivenCall,
}

impl DrivenEntry {
    /// `parse_<rule>()`, called directly.
    pub fn direct(rule: &str) -> Self {
        Self { rule: rule.to_string(), call: DrivenCall::Direct }
    }

    /// `speculate(|parser| parser.parse_<rule>())`.
    pub fn speculative(rule: &str) -> Self {
        Self { rule: rule.to_string(), call: DrivenCall::Speculative }
    }

    /// `parse_full()`.
    pub fn whole_parse() -> Self {
        Self { rule: String::new(), call: DrivenCall::WholeParse }
    }

    /// `parse_full_from("<rule>")`.
    pub fn whole_parse_from(rule: &str) -> Self {
        Self { rule: rule.to_string(), call: DrivenCall::WholeParseFrom }
    }
}

/// What a consumer does to one parser, call by call ([`compile_and_drive`]).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DriveScript {
    /// The calls, in order, on one parser over the whole input.
    pub entries: Vec<DrivenEntry>,
    /// Call `enable_coverage()` first. An instrument is then on, so the rule methods run the protocol
    /// graph whatever [`bare`](Self::bare) asks.
    pub coverage: bool,
    /// Call `enter_bare_parse()` first: the rule methods run the fused twin where the parser has one.
    pub bare: bool,
}

/// What one [`DrivenEntry`] left behind, read off the parser right after the call. For a whole parse
/// that matched, `span` is the entry node's.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct DrivenEntryOutcome {
    /// The matched node's span; `None` when the rule method failed.
    pub span: Option<(usize, usize)>,
    /// The failure's message; `None` when the rule method matched.
    pub error: Option<String>,
    /// The parser's cursor before the call.
    pub cursor_before: usize,
    /// The parser's cursor after it.
    pub cursor_after: usize,
    /// The facts in the parser's semantic store after the call.
    pub facts: usize,
    /// The rules the parser's coverage counts after the call, sorted (empty with coverage off).
    pub covered: Vec<String>,
    /// `furthest_position` after the call.
    pub furthest_position: usize,
}

/// A structured failure of the compile-and-run plumbing. Every variant carries enough context to act on
/// it (the failing step + captured tool output + the fix hint where applicable). A *parse rejection* is
/// NOT an error — it is a successful [`ParseOutcome`] with `accepted == false`.
#[derive(Debug)]
pub enum HarnessError {
    /// A filesystem/process I/O failure while driving the harness.
    Io(std::io::Error),
    /// The grammar file does not exist / is not readable.
    GrammarNotFound(PathBuf),
    /// The `ast_pipeline` codegen binary was not found at the resolved path.
    ToolNotFound { path: PathBuf, hint: String },
    /// The `ast_pipeline` binary at the resolved path is STALE for harness use (PARSE-HARNESS.10):
    /// its compile-time feature surface lacks `ebnf_dual_run`, or it predates the
    /// `--report-feature-surface` probe entirely. The classic cause is a
    /// `--features generated_parsers`-only build (a `make focus_*` / census-CLI build) silently
    /// overwriting the dual-feature binary at `target/debug/ast_pipeline`.
    StaleTool { path: PathBuf, detail: String },
    /// Codegen (`ast_pipeline <grammar>.ebnf --generate-parser …`) exited non-zero or produced no parser.
    Codegen { status: Option<i32>, stderr: String },
    /// The emitted parser source did not contain the expected single `pub struct <Name>Parser<'input>`.
    StructNameNotFound { parser_src: PathBuf },
    /// The throwaway crate failed to compile (captured `cargo build` stderr).
    Compile { status: Option<i32>, stderr: String },
    /// The compiled probe binary crashed / exited non-zero at run time.
    Run { status: Option<i32>, stderr: String },
    /// The probe binary's sentinel-wrapped JSON was missing or unparseable.
    OutputParse { detail: String, stdout: String },
    /// `ENGINE-UNIVERSAL-SERVICES.176`: the requested profile is not one the generated parser declares
    /// (`GRAMMAR_PROFILES`, after the parser's `@profile_alias` map), so the probe made no reading. The
    /// interpreter answers the same request with `InterpretError::UnknownProfile`, so the two backends agree.
    UnknownProfile { requested: String, declared: Vec<String> },
    /// `ENGINE-UNIVERSAL-SERVICES.177`: the generated parser met a resource bound and reached NO verdict on the text,
    /// neither an acceptance nor a rejection. Depth: the text nests deeper than the parse stack can follow
    /// (`ParseError::RecursionCeilingContacted`, `.164`); a larger stack (`PGEN_PARSE_STACK_BYTES`) may read it.
    /// `position` is the byte offset where the stack was spent; `limit` is the parser frames live then (the generated
    /// parser has no configured depth, only its stack); `stack_bytes` is the stack the probe parsed on. The interpreter
    /// answers a text past its own bound with `InterpretError::Resource`, with the same `kind`, `position` and `limit`.
    Resource { kind: ResourceKind, position: usize, limit: usize, stack_bytes: Option<usize> },
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HarnessError::Io(e) => write!(f, "parse-harness I/O error: {e}"),
            HarnessError::GrammarNotFound(p) => {
                write!(f, "parse-harness: grammar file not found: {}", p.display())
            }
            HarnessError::ToolNotFound { path, hint } => write!(
                f,
                "parse-harness: ast_pipeline codegen binary not found at {} — {hint}",
                path.display()
            ),
            HarnessError::StaleTool { path, detail } => write!(
                f,
                "parse-harness: stale single-feature ast_pipeline binary at {} — {detail} Rebuild it \
                 with BOTH features: `cd rust && cargo build --features \"generated_parsers \
                 ebnf_dual_run\" --bin ast_pipeline`. (A `--features generated_parsers`-only build — \
                 e.g. `make focus_*` or an ad-hoc census-CLI build — silently overwrites the \
                 dual-feature binary the parse-harness gates shell out to.)",
                path.display()
            ),
            HarnessError::Codegen { status, stderr } => write!(
                f,
                "parse-harness: codegen failed (exit {}). Ensure the ast_pipeline binary was built with \
                 --features ebnf_dual_run so it can read a .ebnf directly.\n{stderr}",
                fmt_status(status)
            ),
            HarnessError::StructNameNotFound { parser_src } => write!(
                f,
                "parse-harness: could not find a unique `pub struct <Name>Parser<'input>` in the emitted \
                 parser {}",
                parser_src.display()
            ),
            HarnessError::Compile { status, stderr } => write!(
                f,
                "parse-harness: throwaway crate failed to compile (exit {}).\n{stderr}",
                fmt_status(status)
            ),
            HarnessError::Run { status, stderr } => write!(
                f,
                "parse-harness: probe binary failed at run time (exit {}).\n{stderr}",
                fmt_status(status)
            ),
            HarnessError::OutputParse { detail, stdout } => write!(
                f,
                "parse-harness: could not parse the probe's outcome JSON ({detail}).\n--- stdout ---\n{stdout}"
            ),
            HarnessError::UnknownProfile { requested, declared } => write!(
                f,
                "parse-harness: profile '{requested}' is not declared by this grammar, which declares {}",
                declared.join(", ")
            ),
            HarnessError::Resource { kind: ResourceKind::Depth, position, limit, stack_bytes } => {
                let stack = stack_bytes.map(|bytes| format!(" of {bytes} bytes")).unwrap_or_default();
                write!(
                    f,
                    "parse-harness: depth limit met at byte {position}: the parse stack{stack} ran out {limit} parser \
                     frames deep: no verdict on the text"
                )
            }
        }
    }
}

impl std::error::Error for HarnessError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HarnessError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for HarnessError {
    fn from(e: std::io::Error) -> Self {
        HarnessError::Io(e)
    }
}

fn fmt_status(status: &Option<i32>) -> String {
    match status {
        Some(c) => c.to_string(),
        None => "signal".to_string(),
    }
}

/// The sentinel lines that fence the probe binary's outcome JSON on stdout, so codegen/tooling noise can
/// never be confused for the result. Kept in lockstep with the emitted `main.rs` template below.
const JSON_BEGIN: &str = "<<<PGEN_PARSE_HARNESS_JSON";
const JSON_END: &str = "PGEN_PARSE_HARNESS_JSON>>>";

/// Compile an arbitrary grammar's REAL parser and run it on `input`, returning the [`ParseOutcome`].
///
/// This is approach 2 of the PARSE-HARNESS tree — authoritative **by construction** (it runs the shipped
/// codegen + runtime). See the module docs for the trust argument and cost/reuse notes.
///
/// # Errors
/// Returns [`HarnessError`] for *plumbing* failures (missing tool, codegen/compile/run failure,
/// unparseable output). A grammar that simply *rejects* the input is a successful `Ok(ParseOutcome)`
/// with `accepted == false` — not an error.
pub fn compile_and_parse(
    grammar_ebnf: &Path,
    input: &str,
    opts: &CompileAndParseOptions,
) -> Result<ParseOutcome, HarnessError> {
    crate::pgen_trace_low!(
        "parse-harness: compile_and_parse grammar={} entry={:?} input_len={}",
        grammar_ebnf.display(),
        opts.entry_rule,
        input.len()
    );
    compile_and_run(grammar_ebnf, input, opts, &ProbeProgram::Parse, parse_probe_stdout)
}

/// Drive `script` on the REAL generated parser for `grammar_ebnf` over `input`: one parser, the
/// script's calls in order, and after each call what the parser holds.
///
/// The plumbing, the options and the errors are [`compile_and_parse`]'s; `opts.entry_rule` and
/// `opts.read_refusal` are not read. A call that fails is not an error: its [`DrivenEntryOutcome`]
/// carries the failure and the state the parser was left in, which is what this entry point exists to
/// read. A rule the grammar does not have is a [`HarnessError::Compile`].
///
/// # Errors
/// [`HarnessError`], for the plumbing failures [`compile_and_parse`] reports.
pub fn compile_and_drive(
    grammar_ebnf: &Path,
    input: &str,
    script: &DriveScript,
    opts: &CompileAndParseOptions,
) -> Result<Vec<DrivenEntryOutcome>, HarnessError> {
    crate::pgen_trace_low!(
        "parse-harness: compile_and_drive grammar={} entries={} input_len={}",
        grammar_ebnf.display(),
        script.entries.len(),
        input.len()
    );
    compile_and_run(grammar_ebnf, input, opts, &ProbeProgram::Drive(script), parse_drive_stdout)
}

/// What the throwaway crate's `main` does with the generated parser.
enum ProbeProgram<'a> {
    /// One parse from the entry rule ([`compile_and_parse`]).
    Parse,
    /// A consumer's rule-method calls on one parser ([`compile_and_drive`]).
    Drive(&'a DriveScript),
}

/// The plumbing both entry points share: resolve the tool and the working directory, run `program`
/// in the throwaway crate, and hand its standard output to `read`.
fn compile_and_run<T>(
    grammar_ebnf: &Path,
    input: &str,
    opts: &CompileAndParseOptions,
    program: &ProbeProgram<'_>,
    read: fn(&str) -> Result<T, HarnessError>,
) -> Result<T, HarnessError> {
    if !grammar_ebnf.is_file() {
        return Err(HarnessError::GrammarNotFound(grammar_ebnf.to_path_buf()));
    }
    let grammar_ebnf = std::fs::canonicalize(grammar_ebnf)?;

    let manifest_dir = opts
        .pgen_manifest_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    let ast_pipeline_bin = opts
        .ast_pipeline_bin
        .clone()
        .unwrap_or_else(|| manifest_dir.join("target/debug/ast_pipeline"));
    if !ast_pipeline_bin.is_file() {
        return Err(HarnessError::ToolNotFound {
            path: ast_pipeline_bin,
            hint: "build it with `cd rust && cargo build --features \"generated_parsers ebnf_dual_run\" \
                   --bin ast_pipeline`, or set CompileAndParseOptions::ast_pipeline_bin"
                .to_string(),
        });
    }
    // PARSE-HARNESS.10 feature-surface tripwire: refuse a stale single-feature binary BEFORE any
    // codegen/workdir work, with the actionable rebuild message. Probed on EVERY call (no caching) so
    // a mid-run binary overwrite — the exact trap scenario — is caught on the next probe; the spawn is
    // noise next to the per-call codegen + rustc compile.
    assert_tool_feature_surface(&ast_pipeline_bin)?;

    // Working dir: caller-provided (reused → warm cache) or a fresh, unique temp dir.
    let (workdir, owns_workdir) = match &opts.workdir {
        Some(dir) => (dir.clone(), false),
        None => (fresh_temp_dir()?, true),
    };
    std::fs::create_dir_all(&workdir)?;

    let result =
        run_in_workdir(&workdir, &grammar_ebnf, &ast_pipeline_bin, &manifest_dir, input, opts, program)
            .and_then(|stdout| read(&stdout));

    // Cleanup policy: remove a harness-owned workdir on SUCCESS unless keep_workdir; always keep it on
    // failure (for debugging) and never remove a caller-provided dir.
    match &result {
        Ok(_) if owns_workdir && !opts.keep_workdir => {
            let _ = std::fs::remove_dir_all(&workdir);
        }
        _ => {
            crate::pgen_trace_low!("parse-harness: workdir retained at {}", workdir.display());
        }
    }
    result
}

fn run_in_workdir(
    workdir: &Path,
    grammar_ebnf: &Path,
    ast_pipeline_bin: &Path,
    manifest_dir: &Path,
    input: &str,
    opts: &CompileAndParseOptions,
    program: &ProbeProgram<'_>,
) -> Result<String, HarnessError> {
    let crate_dir = workdir.join("probe_crate");
    let src_dir = crate_dir.join("src");
    std::fs::create_dir_all(&src_dir)?;
    let parser_src = crate_dir.join("probe_parser.rs");
    let target_dir = crate_dir.join("target");

    // ── Step 1: codegen — the REAL ast_pipeline, one-step .ebnf → parser.rs (mode 3), exactly the shipped
    //    recipe. The only difference from `make focus_<grammar>` is the embedded diagnostic output-path
    //    label, which is inert (never appears in the typed AST).
    //    ⭐ Until CI-PARITY-GATE-ROT.31 the shipped `RUST_GENERATOR` additionally carried
    //    `--debug --trace`, and this call omitted them as logging flags verified not to move a byte;
    //    the recipe has since dropped them as well, so this is now the identical command line.
    let mut codegen = Command::new(ast_pipeline_bin);
    codegen
        .arg(grammar_ebnf)
        .arg("--generate-parser")
        .arg("-o")
        .arg(&parser_src);
    if opts.eliminate_left_recursion {
        codegen.arg("--eliminate-left-recursion");
    }
    crate::pgen_trace!(TraceLevel::Medium, "parse-harness: codegen -> {}", parser_src.display());
    let codegen_out = codegen.output()?;
    if !codegen_out.status.success() || !parser_src.is_file() {
        return Err(HarnessError::Codegen {
            status: codegen_out.status.code(),
            stderr: String::from_utf8_lossy(&codegen_out.stderr).into_owned(),
        });
    }

    // ── Step 2: discover the parser struct name from the emitted source (exactly one per file — verified
    //    across every shipped grammar). Robust against however codegen derives the grammar name.
    let parser_source = std::fs::read_to_string(&parser_src)?;
    let struct_name = discover_parser_struct_name(&parser_source)
        .ok_or_else(|| HarnessError::StructNameNotFound { parser_src: parser_src.clone() })?;
    crate::pgen_trace!(TraceLevel::Medium, "parse-harness: parser struct = {struct_name}");

    // ── Step 3: synthesize the throwaway external crate (Cargo.toml + main.rs) and the input file.
    let input_file = crate_dir.join("input.txt");
    std::fs::write(&input_file, input.as_bytes())?;
    std::fs::write(
        crate_dir.join("Cargo.toml"),
        render_cargo_toml(manifest_dir),
    )?;
    let main_source = match program {
        ProbeProgram::Parse => render_probe_main(&parser_src, &struct_name, opts.read_refusal),
        ProbeProgram::Drive(script) => render_drive_main(&parser_src, &struct_name, script),
    };
    std::fs::write(src_dir.join("main.rs"), main_source)?;

    // ── Step 4: compile the throwaway (isolated CARGO_TARGET_DIR → no lock contention with an outer build).
    crate::pgen_trace!(TraceLevel::Medium, "parse-harness: cargo build (isolated target {})", target_dir.display());
    let build_out = Command::new("cargo")
        .arg("build")
        .arg("--quiet")
        .arg("--manifest-path")
        .arg(crate_dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()?;
    if !build_out.status.success() {
        return Err(HarnessError::Compile {
            status: build_out.status.code(),
            stderr: String::from_utf8_lossy(&build_out.stderr).into_owned(),
        });
    }

    // ── Step 5: run the probe binary on the input file (+ optional alternate entry) and marshal its
    //    sentinel-wrapped outcome JSON back into a ParseOutcome.
    let bin = target_dir.join("debug").join(PROBE_BIN_NAME);
    let mut run = Command::new(&bin);
    run.arg(&input_file);
    // Positional args: [entry_rule] [requested_profile] — an empty entry slot is passed as ""
    // (the probe main filters empties) so a profile-only request keeps its position.
    if opts.entry_rule.is_some() || opts.requested_profile.is_some() {
        run.arg(opts.entry_rule.as_deref().unwrap_or(""));
    }
    if let Some(profile) = &opts.requested_profile {
        run.arg(profile);
    }
    crate::pgen_trace!(TraceLevel::Medium, "parse-harness: run {}", bin.display());
    let run_out = run.output()?;
    if !run_out.status.success() {
        let stderr = String::from_utf8_lossy(&run_out.stderr).into_owned();
        if run_out.status.code() == Some(UNDECLARED_PROFILE_EXIT)
            && let Some(refusal) = undeclared_profile_refusal(&stderr)
        {
            return Err(refusal);
        }
        return Err(HarnessError::Run { status: run_out.status.code(), stderr });
    }
    Ok(String::from_utf8_lossy(&run_out.stdout).into_owned())
}

/// `ENGINE-UNIVERSAL-SERVICES.176`: the line a probe prints on its standard error, and the code it exits with,
/// when it is asked for a profile its parser does not declare.
const UNDECLARED_PROFILE_MARKER: &str = "PGEN-PROBE-UNDECLARED-PROFILE";
const UNDECLARED_PROFILE_EXIT: i32 = 3;

/// The probe's refusal of an undeclared profile, read back from its standard error.
fn undeclared_profile_refusal(stderr: &str) -> Option<HarnessError> {
    let fields = stderr
        .lines()
        .find_map(|line| line.strip_prefix(UNDECLARED_PROFILE_MARKER)?.strip_prefix('\t'))?;
    let (requested, declared) = fields.split_once('\t')?;
    Some(HarnessError::UnknownProfile {
        requested: requested.to_string(),
        declared: declared.split(',').filter(|profile| !profile.is_empty()).map(str::to_string).collect(),
    })
}

/// The probes' check of the requested profile, written into both probe programs: the name resolved through the
/// parser's own `@profile_alias` map and lowercased, as `check_requested_profile` resolves it, then looked up in
/// the parser's `GRAMMAR_PROFILES`; an empty list (an unprofiled grammar) takes any name.
fn undeclared_profile_guard(struct_name: &str) -> String {
    format!(
        r#"    // `ENGINE-UNIVERSAL-SERVICES.176`: a profile this parser does not declare is refused before any reading,
    // as the interpreter refuses it.
    if let Some(requested) = profile.as_deref() {{
        let requested = requested.trim();
        // The generated parser's own alias table, the one `set_grammar_profile` reads (its compiled annotations
        // carry no alias map).
        let resolved = generated::{struct_name}::resolve_grammar_profile_alias(requested).to_ascii_lowercase();
        let declared = generated::{struct_name}::GRAMMAR_PROFILES;
        if !declared.is_empty() && !declared.contains(&resolved.as_str()) {{
            eprintln!("{marker}\t{{}}\t{{}}", requested, declared.join(","));
            std::process::exit({code});
        }}
    }}
"#,
        marker = UNDECLARED_PROFILE_MARKER,
        code = UNDECLARED_PROFILE_EXIT,
    )
}

/// The throwaway crate + its bin are named this so the harness knows the built binary path.
const PROBE_BIN_NAME: &str = "pgen_parse_harness_probe";

/// Find the single `pub struct <Name>Parser<'input> {` a generated parser declares. Returns `None` if
/// there is not exactly one (which would mean the codegen shape changed — a real signal, not silent).
fn discover_parser_struct_name(parser_source: &str) -> Option<String> {
    let mut found: Option<String> = None;
    for line in parser_source.lines() {
        let line = line.trim_start();
        // Match `pub struct XxxParser<'input> {` (the codegen's canonical top-level parser struct).
        if let Some(rest) = line.strip_prefix("pub struct ")
            && let Some(name_end) = rest.find("Parser<'input>")
        {
            let name = &rest[..name_end + "Parser".len()];
            if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                if found.is_some() {
                    return None; // more than one → ambiguous; refuse rather than guess
                }
                found = Some(name.to_string());
            }
        }
    }
    found
}

fn render_cargo_toml(pgen_manifest_dir: &Path) -> String {
    // `[workspace]` detaches the throwaway from `pgen`'s workspace; default features on `pgen` are enough
    // for `ast_pipeline` + `NoOpLogger` (the generated_parsers feature is deliberately NOT enabled).
    format!(
        r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"

[[bin]]
name = "{name}"
path = "src/main.rs"

[dependencies]
pgen = {{ path = {pgen:?} }}
rustc-hash = "2.1"
smallvec = "1"
regex = "1.7"
serde_json = "1.0"

[workspace]
"#,
        name = PROBE_BIN_NAME,
        pgen = pgen_manifest_dir,
    )
}

fn render_probe_main(parser_src: &Path, struct_name: &str, read_refusal: bool) -> String {
    let guard = undeclared_profile_guard(struct_name);
    let refusal_expr = if read_refusal {
        format!(
            r#"{{
        let refusal_arena = pgen::NodeArena::new();
        let mut reader = generated::{struct_name}::new(&input, &refusal_arena, Box::new(pgen::NoOpLogger));
        if let Some(requested) = profile {{
            reader.set_grammar_profile(Some(requested));
        }}
        serde_json::to_value(reader.read_refusal()).expect("serialize refusal")
    }}"#
        )
    } else {
        "serde_json::Value::Null".to_string()
    };
    // The shim `use pgen::ast_pipeline;` makes the generated file's `crate::ast_pipeline::…` paths resolve
    // to `pgen`'s module — the load-bearing trick that lets the parser compile OUTSIDE `pgen`.
    format!(
        r#"// GENERATED by pgen::parse_harness (PARSE-HARNESS.3) — throwaway probe, do not edit.
#[allow(unused_imports)]
use pgen::ast_pipeline;

#[allow(warnings)]
mod generated {{
    include!({parser_src:?});
}}

fn main() {{
    let args: Vec<String> = std::env::args().collect();
    let input_path = args
        .get(1)
        .expect("usage: probe <input_file> [entry_rule] [requested_profile]")
        .clone();
    let entry: Option<String> = args.get(2).filter(|s| !s.is_empty()).cloned();
    let profile: Option<String> = args.get(3).filter(|s| !s.is_empty()).cloned();
    // `ENGINE-UNIVERSAL-SERVICES.185`: the harness wrote this file from the string it was given, so it is read back
    // exactly, a leading U+FEFF included, as the interpreter reads the same string. Decoding a user's file (one leading
    // mark stripped, UTF-16 and ISO-8859-1 read, `@source_encoding`: `pgen::source_text`) is the file readers' work.
{guard}    let input = std::fs::read_to_string(&input_path).expect("read input file");

    // `ENGINE-UNIVERSAL-SERVICES.177`: on the parse stack every host gives its parser, as the drive probe (`.164`), so
    // a deep text meets the parser's own stop, reported below as no verdict, and not the end of `main`'s stack.
    let outcome = pgen::dedicated_parse_stack::run_cli_main_on_dedicated_parse_stack("pgen-parse-probe", move || {{
    let entry = entry.as_deref();
    let profile = profile.as_deref();
    // ENGINE-UNIVERSAL-SERVICES.149: one reading per parser; a second one, by a new parser, when the
    // grammar states that the profile includes another. The function every host calls.
    let read = pgen::ast_pipeline::read_with_profile_inclusion(profile, |profile: Option<&str>| {{
        let node_arena = pgen::NodeArena::new();
        let mut parser = generated::{struct_name}::new(&input, &node_arena, Box::new(pgen::NoOpLogger));
        if let Some(requested) = profile {{
            parser.set_grammar_profile(Some(requested));
        }}
        let included = pgen::ast_pipeline::profile_included_for(
            parser.grammar_profile(),
            parser.semantic_runtime_annotations(),
        );
        let result = match entry {{
            Some(e) => parser.parse_full_from(e),
            None => parser.parse_full(),
        }};
        let furthest = parser.furthest_position();
        let refusal = {refusal_expr};
        let reading = match result {{
            Ok(node) => Ok(serde_json::json!({{
                "accepted": true,
                "furthest_position": furthest,
                "error": serde_json::Value::Null,
                "ast": serde_json::to_value(&node).expect("serialize typed AST"),
                "refusal": refusal,
            }})),
            Err(err) => Err(serde_json::json!({{
                "accepted": false,
                "furthest_position": furthest,
                "error": err.to_string(),
                "ast": serde_json::Value::Null,
                "refusal": refusal,
                // `ENGINE-UNIVERSAL-SERVICES.177`: a spent stack is no verdict on the text.
                "resource": match &err {{
                    pgen::ast_pipeline::ParseError::RecursionCeilingContacted {{ position, ceiling, .. }} => serde_json::json!({{
                        "kind": "depth",
                        "position": position,
                        "limit": ceiling,
                        "stack_bytes": pgen::dedicated_parse_stack::current_parse_stack_extent().map(|(_, reservation)| reservation),
                    }}),
                    _ => serde_json::Value::Null,
                }},
            }})),
        }};
        (reading, included)
    }});
    // `ENGINE-UNIVERSAL-SERVICES.186`: written out here, on the parse stack: the text of a deep tree, and its drop, recurse
    // as deep as the tree, which `main`'s stack cannot follow (2200 levels ended the probe).
    match read {{
        Ok(outcome) | Err(outcome) => serde_json::to_string(&outcome).expect("serialize outcome"),
    }}
    }});

    println!("{begin}");
    println!("{{}}", outcome);
    println!("{end}");
}}
"#,
        parser_src = parser_src,
        struct_name = struct_name,
        begin = JSON_BEGIN,
        end = JSON_END,
    )
}

/// The throwaway `main` of [`compile_and_drive`]: the script's calls written out as the method calls
/// they are, each followed by a reading of the parser.
fn render_drive_main(parser_src: &Path, struct_name: &str, script: &DriveScript) -> String {
    let guard = undeclared_profile_guard(struct_name);
    let mut setup = String::new();
    if script.coverage {
        setup.push_str("    parser.enable_coverage();\n");
    }
    if script.bare {
        setup.push_str("    parser.enter_bare_parse();\n");
    }
    let mut calls = String::new();
    for entry in &script.entries {
        let rule = &entry.rule;
        let call = match entry.call {
            DrivenCall::Direct => format!("parser.parse_{rule}()"),
            DrivenCall::Speculative => format!("parser.speculate(|parser| parser.parse_{rule}())"),
            DrivenCall::WholeParse => "parser.parse_full()".to_string(),
            DrivenCall::WholeParseFrom => format!("parser.parse_full_from({rule:?})"),
        };
        calls.push_str(&format!(
            r#"    {{
        let cursor_before = parser.position();
        let result = {call};
        let mut covered: Vec<String> = parser.exercised_rule_names().into_iter().collect();
        covered.sort_unstable();
        driven.push(serde_json::json!({{
            "span": result.as_ref().ok().map(|node| (node.span.start as usize, node.span.end as usize)),
            "error": result.as_ref().err().map(|err| err.to_string()),
            "cursor_before": cursor_before,
            "cursor_after": parser.position(),
            "facts": parser.semantic_runtime_state().facts().len(),
            "covered": covered,
            "furthest_position": parser.furthest_position(),
        }}));
    }}
"#
        ));
    }
    format!(
        r#"// GENERATED by pgen::parse_harness (compile_and_drive) — throwaway probe, do not edit.
#[allow(unused_imports)]
use pgen::ast_pipeline;

#[allow(warnings)]
mod generated {{
    include!({parser_src:?});
}}

fn main() {{
    let args: Vec<String> = std::env::args().collect();
    let input_path = args
        .get(1)
        .expect("usage: probe <input_file> [unused] [requested_profile]");
    let profile: Option<String> = args.get(3).filter(|s| !s.is_empty()).cloned();
    // `ENGINE-UNIVERSAL-SERVICES.185`: the harness wrote this file from the string it was given, so it is read back
    // exactly, a leading U+FEFF included, as the interpreter reads the same string. Decoding a user's file (one leading
    // mark stripped, UTF-16 and ISO-8859-1 read, `@source_encoding`: `pgen::source_text`) is the file readers' work.
{guard}    let input = std::fs::read_to_string(input_path).expect("read input file");

    // `ENGINE-UNIVERSAL-SERVICES.164`: on the parse stack every host gives its parser, so a deep text meets the
    // recursion guard and not the end of `main`'s stack.
    let driven = pgen::dedicated_parse_stack::run_cli_main_on_dedicated_parse_stack("pgen-driven-probe", move || {{
    let node_arena = pgen::NodeArena::new();
    let mut parser = generated::{struct_name}::new(&input, &node_arena, Box::new(pgen::NoOpLogger));
    if let Some(requested) = profile.as_deref() {{
        parser.set_grammar_profile(Some(requested));
    }}
{setup}    let mut driven: Vec<serde_json::Value> = Vec::new();
{calls}
    driven
    }});
    println!("{begin}");
    println!("{{}}", serde_json::to_string(&driven).expect("serialize the driven entries"));
    println!("{end}");
}}
"#,
        begin = JSON_BEGIN,
        end = JSON_END,
    )
}

/// The JSON a probe printed between its two sentinel lines.
fn sentinel_wrapped_json(stdout: &str) -> Result<serde_json::Value, HarnessError> {
    let begin = stdout.find(JSON_BEGIN).ok_or_else(|| HarnessError::OutputParse {
        detail: "missing begin sentinel".to_string(),
        stdout: stdout.to_string(),
    })?;
    let after_begin = begin + JSON_BEGIN.len();
    let end_rel = stdout[after_begin..]
        .find(JSON_END)
        .ok_or_else(|| HarnessError::OutputParse {
            detail: "missing end sentinel".to_string(),
            stdout: stdout.to_string(),
        })?;
    let json_str = stdout[after_begin..after_begin + end_rel].trim().to_string();
    // `ENGINE-UNIVERSAL-SERVICES.186`: a generated tree nests five JSON levels for each level of a nested text, and
    // `serde_json` stops at 128 by default, so a text of 25 levels came back as `OutputParse`. Read with no limit, on the
    // stack every host gives its parser, whose depth the reading's own recursion then cannot outrun.
    let read = crate::dedicated_parse_stack::run_on_dedicated_parse_stack("pgen-harness-read", move || {
        let mut reader = serde_json::Deserializer::from_str(&json_str);
        reader.disable_recursion_limit();
        let value = <serde_json::Value as serde::Deserialize>::deserialize(&mut reader)?;
        reader.end().map(|()| value)
    });
    match read {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(HarnessError::OutputParse {
            detail: format!("invalid JSON: {e}"),
            stdout: stdout.to_string(),
        }),
        Err(stopped) => Err(HarnessError::OutputParse {
            detail: match stopped {
                crate::dedicated_parse_stack::DedicatedParseStackError::Spawn(err) => {
                    format!("the reading of the probe's JSON could not start: {err}")
                }
                crate::dedicated_parse_stack::DedicatedParseStackError::Panic(_) => {
                    "the reading of the probe's JSON panicked".to_string()
                }
            },
            stdout: stdout.to_string(),
        }),
    }
}

fn parse_drive_stdout(stdout: &str) -> Result<Vec<DrivenEntryOutcome>, HarnessError> {
    serde_json::from_value(sentinel_wrapped_json(stdout)?).map_err(|err| HarnessError::OutputParse {
        detail: format!("malformed driven entries: {err}"),
        stdout: stdout.to_string(),
    })
}

fn parse_probe_stdout(stdout: &str) -> Result<ParseOutcome, HarnessError> {
    let mut value = sentinel_wrapped_json(stdout)?;

    // `ENGINE-UNIVERSAL-SERVICES.177`: a reading that met a resource bound has no outcome.
    if let Some(resource) = value.get("resource").filter(|v| !v.is_null()) {
        let field = |name: &str| resource.get(name).and_then(|v| v.as_u64()).map(|n| n as usize);
        return match (resource.get("kind").and_then(|v| v.as_str()), field("position"), field("limit")) {
            (Some("depth"), Some(position), Some(limit)) => Err(HarnessError::Resource {
                kind: ResourceKind::Depth,
                position,
                limit,
                stack_bytes: field("stack_bytes"),
            }),
            _ => Err(HarnessError::OutputParse {
                detail: format!("malformed `resource`: {resource}"),
                stdout: stdout.to_string(),
            }),
        };
    }

    let accepted = value.get("accepted").and_then(|v| v.as_bool()).ok_or_else(|| {
        HarnessError::OutputParse {
            detail: "missing `accepted`".to_string(),
            stdout: stdout.to_string(),
        }
    })?;
    let furthest_position = value
        .get("furthest_position")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| HarnessError::OutputParse {
            detail: "missing `furthest_position`".to_string(),
            stdout: stdout.to_string(),
        })? as usize;
    let error = value
        .get("error")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    // Moved out, not cloned: a clone of a deep tree recurses as deep as the tree (`.186`).
    let ast_json = value.get_mut("ast").map(serde_json::Value::take).filter(|v| !v.is_null());
    let refusal = value
        .get("refusal")
        .filter(|v| !v.is_null())
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .map_err(|err| HarnessError::OutputParse {
            detail: format!("malformed `refusal`: {err}"),
            stdout: stdout.to_string(),
        })?;

    Ok(ParseOutcome {
        accepted,
        furthest_position,
        error,
        ast_json,
        refusal,
    })
}

/// The marker line `ast_pipeline --report-feature-surface` prints. Kept in lockstep with the
/// pre-clap probe in `main.rs`.
const FEATURE_SURFACE_MARKER: &str = "AST-PIPELINE-FEATURE-SURFACE:";

/// PARSE-HARNESS.10 — the feature-surface tripwire. Probe the resolved `ast_pipeline` binary's
/// compile-time feature surface and refuse a binary the harness cannot use: one whose surface lacks
/// `ebnf_dual_run` (the #140-class trap — a `--features generated_parsers`-only build overwrote the
/// dual-feature binary), or one that predates the probe entirely (a stale vintage). Requiring exactly
/// `ebnf_dual_run` matches what the harness's codegen step needs — the canonical `focus_*` regen path
/// is itself an `ebnf_dual_run`-only build — while the error hint recommends the repo-standard
/// dual-feature rebuild.
fn assert_tool_feature_surface(bin: &Path) -> Result<(), HarnessError> {
    let out = Command::new(bin).arg("--report-feature-surface").output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let Some(line) = stdout
        .lines()
        .find(|l| l.trim_start().starts_with(FEATURE_SURFACE_MARKER))
    else {
        return Err(HarnessError::StaleTool {
            path: bin.to_path_buf(),
            detail: "it does not answer `--report-feature-surface`, so it predates the \
                     feature-surface tripwire (a stale vintage)."
                .to_string(),
        });
    };
    if !surface_reports_feature_enabled(line, "ebnf_dual_run") {
        return Err(HarnessError::StaleTool {
            path: bin.to_path_buf(),
            detail: format!(
                "its feature surface lacks `ebnf_dual_run`, so it cannot read a .ebnf directly \
                 (reported: `{}`).",
                line.trim()
            ),
        });
    }
    Ok(())
}

/// `true` iff the probe's marker line reports `<feature>=true` as a whitespace-delimited token.
fn surface_reports_feature_enabled(line: &str, feature: &str) -> bool {
    let want = format!("{feature}=true");
    line.split_whitespace().any(|tok| tok == want)
}

fn fresh_temp_dir() -> Result<PathBuf, HarnessError> {
    // `DATA-LOCALITY.2`: a unique, harness-owned dir INSIDE THE REPOSITORY. It used to sit under the
    // system temp root, which on the director's host is a different volume — and what this directory
    // holds is not incidental scratch: it is the generated parser, the scratch crate and the compiled
    // binary the harness builds for a grammar, i.e. project-owned build output by any reading of the
    // policy. Uniqueness is unchanged (process id + a monotonic per-process counter; no clock, no
    // randomness — neither is deterministic here); only the root moved.
    Ok(crate::repo_scratch::repo_scratch_dir("pgen_parse_harness")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discover_parser_struct_name_picks_the_single_top_level_struct() {
        let src = "use crate::ast_pipeline::ParseNode;\npub struct JsonParser<'input> {\n    input: &'input str,\n}\n";
        assert_eq!(discover_parser_struct_name(src).as_deref(), Some("JsonParser"));
    }

    #[test]
    fn discover_parser_struct_name_refuses_when_ambiguous() {
        let src = "pub struct AParser<'input> {}\npub struct BParser<'input> {}\n";
        assert_eq!(discover_parser_struct_name(src), None);
    }

    #[test]
    fn parse_probe_stdout_reads_the_sentinel_wrapped_json() {
        let stdout = format!(
            "cargo noise line\n{JSON_BEGIN}\n{{\"accepted\":true,\"furthest_position\":13,\"error\":null,\"ast\":{{\"rule_name\":\"scratch\"}}}}\n{JSON_END}\ntrailing\n"
        );
        let outcome = parse_probe_stdout(&stdout).expect("parse");
        assert!(outcome.accepted);
        assert_eq!(outcome.furthest_position, 13);
        assert_eq!(outcome.error, None);
        assert_eq!(
            outcome.ast_json,
            Some(serde_json::json!({"rule_name": "scratch"}))
        );
    }

    #[test]
    fn parse_probe_stdout_reads_a_reject() {
        let stdout = format!(
            "{JSON_BEGIN}\n{{\"accepted\":false,\"furthest_position\":7,\"error\":\"Backtrack at position 7\",\"ast\":null}}\n{JSON_END}\n"
        );
        let outcome = parse_probe_stdout(&stdout).expect("parse");
        assert!(!outcome.accepted);
        assert_eq!(outcome.furthest_position, 7);
        assert_eq!(outcome.error.as_deref(), Some("Backtrack at position 7"));
        assert_eq!(outcome.ast_json, None);
    }

    #[test]
    fn parse_probe_stdout_errors_without_sentinels() {
        assert!(parse_probe_stdout("no sentinels here").is_err());
    }

    /// `ENGINE-UNIVERSAL-SERVICES.186`: the harness reads back a tree of any depth. A generated tree nests five JSON
    /// levels for each level of `nested := "(" nested ")" | "x"`, and `serde_json` stops at 128 by default, so before
    /// the repair an accepted text of 25 levels came back as `OutputParse`. On a large stack: the test drops the tree.
    #[test]
    fn parse_probe_stdout_reads_a_tree_of_any_depth() {
        let read = std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(|| {
                let depth = 5_000;
                let ast = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
                let stdout = format!(
                    "{JSON_BEGIN}\n{{\"accepted\":true,\"furthest_position\":1,\"error\":null,\"ast\":{ast}}}\n{JSON_END}\n"
                );
                parse_probe_stdout(&stdout).map(|outcome| {
                    let (mut levels, mut node) = (0, outcome.ast_json.as_ref());
                    while let Some(serde_json::Value::Array(items)) = node {
                        levels += 1;
                        node = items.first();
                    }
                    levels
                })
                .map_err(|err| err.to_string())
            })
            .expect("spawn")
            .join()
            .expect("the read ran to its end");
        assert_eq!(read, Ok(5_000));
    }

    /// `ENGINE-UNIVERSAL-SERVICES.186`: an outcome holding a deep tree is freed on a small stack, and so is a tree taken
    /// out of one with [`free_tree`]. A test thread's default stack is 2 MiB; the tree is 100,000 nested arrays.
    #[test]
    fn a_deep_outcome_is_freed_on_a_small_stack() {
        let depth = 100_000;
        let ast = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        let stdout = format!(
            "{JSON_BEGIN}\n{{\"accepted\":true,\"furthest_position\":1,\"error\":null,\"ast\":{ast}}}\n{JSON_END}\n"
        );
        let on_a_small_stack = |job: Box<dyn FnOnce() + Send>| {
            std::thread::Builder::new().stack_size(2 * 1024 * 1024).spawn(job).expect("spawn").join().is_ok()
        };
        let outcome = parse_probe_stdout(&stdout).expect("read");
        assert!(on_a_small_stack(Box::new(move || drop(outcome))), "the outcome was freed");
        let mut outcome = parse_probe_stdout(&stdout).expect("read");
        let tree = outcome.ast_json.take().expect("an accepted outcome has a tree");
        assert!(on_a_small_stack(Box::new(move || free_tree(tree))), "the tree was freed");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.177`: the probe's report of a spent stack is no verdict, with the byte, the frames
    /// and the stack; a report whose fields are missing is a malformed reading, never a rejection.
    #[test]
    fn parse_probe_stdout_reads_a_spent_stack_as_no_verdict() {
        let stdout = format!(
            "{JSON_BEGIN}\n{{\"accepted\":false,\"furthest_position\":7001,\"error\":\"nests deeper\",\"ast\":null,\
             \"resource\":{{\"kind\":\"depth\",\"position\":7000,\"limit\":7001,\"stack_bytes\":402653184}}}}\n{JSON_END}\n"
        );
        match parse_probe_stdout(&stdout) {
            Err(HarnessError::Resource { kind: ResourceKind::Depth, position: 7000, limit: 7001, stack_bytes: Some(402653184) }) => {}
            other => panic!("a spent stack is no verdict: {other:?}"),
        }
        let malformed = format!(
            "{JSON_BEGIN}\n{{\"accepted\":false,\"furthest_position\":3,\"error\":null,\"ast\":null,\
             \"resource\":{{\"kind\":\"depth\"}}}}\n{JSON_END}\n"
        );
        assert!(matches!(parse_probe_stdout(&malformed), Err(HarnessError::OutputParse { .. })));
        let no_resource = format!(
            "{JSON_BEGIN}\n{{\"accepted\":false,\"furthest_position\":3,\"error\":null,\"ast\":null,\"resource\":null}}\n{JSON_END}\n"
        );
        assert!(!parse_probe_stdout(&no_resource).expect("a rejection").accepted);
    }

    // ── PARSE-HARNESS.10 — the feature-surface tripwire ──────────────────────────────────────────────

    #[test]
    fn surface_marker_line_parsing_is_exact() {
        let line = "AST-PIPELINE-FEATURE-SURFACE: ebnf_dual_run=true generated_parsers=false";
        assert!(surface_reports_feature_enabled(line, "ebnf_dual_run"));
        assert!(!surface_reports_feature_enabled(line, "generated_parsers"));
        // `=false` and prefix/superstring tokens must NOT count as enabled.
        assert!(!surface_reports_feature_enabled(
            "AST-PIPELINE-FEATURE-SURFACE: ebnf_dual_run=false",
            "ebnf_dual_run"
        ));
        assert!(!surface_reports_feature_enabled(
            "AST-PIPELINE-FEATURE-SURFACE: xebnf_dual_run=true",
            "ebnf_dual_run"
        ));
    }

    /// Write an executable fake `ast_pipeline` script and a trivial grammar file into a fresh temp
    /// dir, returning `(fake_bin, grammar)`. Unix-only (the tests spawn the script directly).
    #[cfg(unix)]
    fn fake_tool_fixture(script_body: &str) -> (PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = fresh_temp_dir().expect("temp dir");
        let bin = dir.join("fake_ast_pipeline.sh");
        std::fs::write(&bin, script_body).expect("write fake tool");
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        let grammar = dir.join("tiny.ebnf");
        std::fs::write(&grammar, "tiny := \"a\"\n").expect("write grammar");
        (bin, grammar)
    }

    /// The #140-class trap made actionable: a binary whose surface lacks `ebnf_dual_run` (the
    /// `--features generated_parsers`-only overwrite) is refused UP FRONT with the rebuild message,
    /// instead of failing deep inside codegen with a generic error.
    #[cfg(unix)]
    #[test]
    fn a_single_feature_binary_is_refused_with_the_actionable_message() {
        let (bin, grammar) = fake_tool_fixture(
            "#!/bin/sh\n\
             if [ \"$1\" = \"--report-feature-surface\" ]; then\n\
               echo \"AST-PIPELINE-FEATURE-SURFACE: ebnf_dual_run=false generated_parsers=true\"\n\
               exit 0\n\
             fi\n\
             exit 2\n",
        );
        let opts = CompileAndParseOptions {
            ast_pipeline_bin: Some(bin),
            ..Default::default()
        };
        let err = compile_and_parse(&grammar, "a", &opts).expect_err("must refuse");
        assert!(matches!(err, HarnessError::StaleTool { .. }), "got: {err:?}");
        let msg = err.to_string();
        assert!(msg.contains("ebnf_dual_run"), "message must name the missing feature: {msg}");
        assert!(
            msg.contains("cargo build --features \"generated_parsers ebnf_dual_run\""),
            "message must carry the exact rebuild command: {msg}"
        );
    }

    /// A binary that cannot answer the probe at all (the pre-tripwire clap surface errors on the
    /// unknown flag) is refused as a stale vintage — with the same actionable rebuild message.
    #[cfg(unix)]
    #[test]
    fn a_pre_tripwire_vintage_binary_is_refused() {
        let (bin, grammar) = fake_tool_fixture(
            "#!/bin/sh\n\
             echo \"error: unexpected argument '--report-feature-surface' found\" >&2\n\
             exit 2\n",
        );
        let opts = CompileAndParseOptions {
            ast_pipeline_bin: Some(bin),
            ..Default::default()
        };
        let err = compile_and_parse(&grammar, "a", &opts).expect_err("must refuse");
        assert!(matches!(err, HarnessError::StaleTool { .. }), "got: {err:?}");
        let msg = err.to_string();
        assert!(msg.contains("predates"), "message must name the vintage cause: {msg}");
        assert!(
            msg.contains("cargo build --features \"generated_parsers ebnf_dual_run\""),
            "message must carry the exact rebuild command: {msg}"
        );
    }

    // ── Authoritative-by-construction integration test (PARSE-HARNESS.3 acceptance) ──────────────────
    //
    // Reproduce a REGISTERED grammar's known verdict + byte-identical typed AST through the compile-and-run
    // harness, proving the plumbing is faithful to the shipped registry path. Gated on the `json` artifact
    // being present (built via `make -C rust focus_json`) so the registry comparison side exists. Uses a
    // persistent workdir under the crate's target dir so the `pgen` dependency compiles once and stays warm.
    #[cfg(all(feature = "generated_parsers", has_generated_json_parser))]
    #[test]
    fn compile_and_run_harness_reproduces_json_registry_verdict_and_ast() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let grammar = manifest_dir.join("../grammars/json.ebnf");
        assert!(
            grammar.is_file(),
            "json grammar must exist at {}",
            grammar.display()
        );

        let opts = CompileAndParseOptions {
            // Persistent, gitignored workdir → the pgen dependency stays compiled across reruns.
            workdir: Some(manifest_dir.join("target/parse_harness_it/json")),
            keep_workdir: true,
            ..Default::default()
        };

        // ACCEPT: verdict + typed AST must match the registry byte-for-byte.
        let accept_input = r#"{"a": 1, "b": [true, null, "x"]}"#;
        let outcome = compile_and_parse(&grammar, accept_input, &opts)
            .expect("harness ACCEPT parse should succeed as plumbing");
        assert!(outcome.accepted, "harness must accept valid json: {outcome:?}");
        assert_eq!(
            crate::parser_registry::parse_sample("json", accept_input),
            Some(true),
            "registry must agree the input is accepted"
        );
        let registry_ast = crate::parser_registry::parse_sample_ast_json("json", accept_input)
            .expect("json registered")
            .expect("registry AST on accept");
        assert_eq!(
            outcome.ast_json.as_ref(),
            Some(&registry_ast),
            "compile-and-run typed AST must be byte-identical to the registry's"
        );

        // REJECT: verdict must match the registry (no AST).
        let reject_input = r#"{"a": }"#;
        let rejected = compile_and_parse(&grammar, reject_input, &opts)
            .expect("harness REJECT parse should still succeed as plumbing");
        assert!(!rejected.accepted, "harness must reject invalid json: {rejected:?}");
        assert_eq!(rejected.ast_json, None);
        assert_eq!(
            crate::parser_registry::parse_sample("json", reject_input),
            Some(false),
            "registry must agree the input is rejected"
        );
    }
}
