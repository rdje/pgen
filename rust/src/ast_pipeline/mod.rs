use anyhow::{Result, anyhow};
use serde;

pub use self::arena_chunk_model::ArenaChunkModel;
pub use self::pgen_value::PgenValue;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum TraceVerbosity {
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Debug = 4,
}

impl TraceVerbosity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Debug => "debug",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "none" | "off" | "0" => Some(Self::None),
            "low" | "1" => Some(Self::Low),
            "medium" | "med" | "2" => Some(Self::Medium),
            "high" | "3" => Some(Self::High),
            "debug" | "trace" | "4" => Some(Self::Debug),
            _ => None,
        }
    }

    pub fn from_flags(debug: bool, trace: bool) -> Self {
        if trace {
            Self::Debug
        } else if debug {
            Self::High
        } else {
            Self::None
        }
    }

    pub fn allows(self, level: TraceLevel) -> bool {
        self as u8 >= level.min_verbosity() as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TraceLevel {
    Low = 1,
    Medium = 2,
    High = 3,
    Debug = 4,
}

impl TraceLevel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MED",
            Self::High => "HIGH",
            Self::Debug => "DBG",
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Low => "🧭",
            Self::Medium => "🧩",
            Self::High => "🔎",
            Self::Debug => "🧠",
        }
    }

    fn min_verbosity(self) -> TraceVerbosity {
        match self {
            Self::Low => TraceVerbosity::Low,
            Self::Medium => TraceVerbosity::Medium,
            Self::High => TraceVerbosity::High,
            Self::Debug => TraceVerbosity::Debug,
        }
    }
}

/// DIAG-SEVERITY.2 (PGEN-DIAG-SEVERITY-0002): a SEVERITY dimension ORTHOGONAL to the
/// `TraceLevel` verbosity scale. A diagnostic of severity ≥ Warning is emitted
/// UNCONDITIONALLY — it is NEVER suppressed by `trace_verbosity`, because masking a
/// warning/error/fatal behind a verbosity level is a silent failure (this is exactly
/// what hid the SV depth-exceeded error for the whole `.7.2` campaign). Trace verbosity
/// (`TraceLevel`) governs INFORMATIONAL output only. See docs/tasks/DIAG-SEVERITY.md and
/// the standing principle [[feedback_severity_never_gated_by_verbosity]].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Severity {
    Warning = 1,
    Error = 2,
    Fatal = 3,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "WARN",
            Self::Error => "ERROR",
            Self::Fatal => "FATAL",
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Warning => "⚠️",
            Self::Error => "⛔",
            Self::Fatal => "💀",
        }
    }
}

static GLOBAL_TRACE_VERBOSITY: AtomicU8 = AtomicU8::new(TraceVerbosity::None as u8);
static TRACE_OUTPUT_SINK: OnceLock<Mutex<Option<File>>> = OnceLock::new();
static TRACE_FUNCTION_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

pub fn parse_trace_verbosity(raw: &str) -> Option<TraceVerbosity> {
    TraceVerbosity::parse(raw)
}

pub fn trace_verbosity_from_env() -> Option<TraceVerbosity> {
    std::env::var("PGEN_TRACE_VERBOSITY")
        .ok()
        .or_else(|| std::env::var("PGEN_VERBOSITY").ok())
        .as_deref()
        .and_then(TraceVerbosity::parse)
}

/// Process-once cache of the `PGEN_REPORT_MEMO_STATS` diagnostic switch.
///
/// RGX-0078.5.i.7 `P-env`: every generated `parse()` consulted this flag via
/// `std::env::var("PGEN_REPORT_MEMO_STATS")` on the hot path — twice per parse
/// (the `bare_parse` observability-twin routing compute + the post-parse memo
/// report gate) — each call a `getenv`/`__findenv_locked` locked linear
/// `environ` scan. RE-PROFILE #12 (`-0098`) priced it at ≈3% of the regex
/// parse, and because it is codegen-emitted every generated parser paid it
/// every parse. The flag is a process-launch diagnostic switch (no code path
/// sets it via `set_var` — verified by grep), so reading it ONCE per process is
/// behavior-identical and removes the per-parse syscall. Correctness-neutral:
/// the fused-vs-protocol routing decision is a process-level constant, so no
/// parse output changes (like `trace_verbosity`, already atomic-hoisted).
static REPORT_MEMO_STATS_ENABLED: OnceLock<bool> = OnceLock::new();

pub fn report_memo_stats_enabled() -> bool {
    *REPORT_MEMO_STATS_ENABLED.get_or_init(|| std::env::var("PGEN_REPORT_MEMO_STATS").is_ok())
}

/// Process-once cache of the `PGEN_REPORT_PARSE_FOOTPRINT` diagnostic switch
/// (`ENGINE-UNIVERSAL-SERVICES.67`(b)). Same launch-switch argument as
/// [`report_memo_stats_enabled`]: no code path sets it via `set_var`, so one
/// read per process is behaviour-identical and keeps the hot path free of a
/// locked `environ` scan.
///
/// ⛔ **THIS FLAG DELIBERATELY DOES NOT ROUTE THE PARSE.** `PGEN_REPORT_MEMO_STATS`
/// clears `bare_parse`, so switching it on moves the parse onto the PROTOCOL graph
/// and measures a *different, larger* parse — measured on
/// `iverilog/ivtest/ivltests/br_gh330.v`, 299.9 MB fused against 345.2 MB with memo
/// stats on, a **15.1 % confound**. The footprint report is read-only over the
/// arena, so it observes the graph the process was already going to run.
static REPORT_PARSE_FOOTPRINT_ENABLED: OnceLock<bool> = OnceLock::new();

pub fn report_parse_footprint_enabled() -> bool {
    *REPORT_PARSE_FOOTPRINT_ENABLED
        .get_or_init(|| std::env::var("PGEN_REPORT_PARSE_FOOTPRINT").is_ok())
}

fn trace_sink() -> &'static Mutex<Option<File>> {
    TRACE_OUTPUT_SINK.get_or_init(|| Mutex::new(None))
}

fn trace_function_cache() -> &'static Mutex<HashMap<String, String>> {
    TRACE_FUNCTION_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn is_internal_trace_symbol(symbol: &str) -> bool {
    // SV-EXH-PROOF.3.3.4.b.6.2.20: also match the angle-bracketed
    // fully-qualified form `<std::backtrace::Backtrace>::create` that the
    // backtrace formatter emits — the prior plain-prefix arms below missed
    // it, so the resolver would stop at Backtrace::create and attribute
    // every trace line to it instead of the real generated-parser frame.
    let strip_angle = |s: &str| -> String { s.replace('<', "").replace('>', "") };
    let bare = strip_angle(symbol);
    symbol.contains("ast_pipeline::trace_log")
        || symbol.contains("ast_pipeline::resolve_trace_function_name")
        || symbol.contains("ast_pipeline::trace_function_name_from_backtrace")
        || symbol.contains("ast_pipeline::is_internal_trace_symbol")
        || symbol.contains("pgen_trace")
        || symbol.contains("VerbosityLogger::emit")
        || symbol.contains("Logger::log_")
        || bare.contains("std::backtrace_rs::backtrace")
        || bare.contains("std::backtrace::Backtrace")
        || bare.starts_with("std::")
        || bare.starts_with("core::")
        || bare.starts_with("alloc::")
}

fn normalize_trace_symbol(symbol: &str) -> String {
    if let Some((base, hash)) = symbol.rsplit_once("::h") {
        if hash.len() >= 8 && hash.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return base.to_string();
        }
    }
    symbol.to_string()
}

fn trace_function_name_from_backtrace(module_path: &str) -> String {
    let backtrace = format!("{:?}", std::backtrace::Backtrace::force_capture());
    let marker = "fn: \"";
    let mut cursor = backtrace.as_str();

    while let Some(start_idx) = cursor.find(marker) {
        let remaining = &cursor[start_idx + marker.len()..];
        let Some(end_idx) = remaining.find('"') else {
            break;
        };
        let symbol = &remaining[..end_idx];
        if !is_internal_trace_symbol(symbol) {
            return normalize_trace_symbol(symbol);
        }
        cursor = &remaining[end_idx + 1..];
    }

    module_path.to_string()
}

fn resolve_trace_function_name(file: &str, line: u32, module_path: &str) -> String {
    let key = format!("{}:{}:{}", file, line, module_path);

    if let Ok(cache) = trace_function_cache().lock() {
        if let Some(cached) = cache.get(&key) {
            return cached.clone();
        }
    }

    let resolved = trace_function_name_from_backtrace(module_path);
    if let Ok(mut cache) = trace_function_cache().lock() {
        cache.insert(key, resolved.clone());
    }
    resolved
}

pub fn configure_trace_output(path: Option<&str>) -> Result<()> {
    let mut guard = trace_sink()
        .lock()
        .map_err(|_| anyhow!("trace output sink lock poisoned"))?;

    if let Some(path) = path.map(str::trim).filter(|path| !path.is_empty()) {
        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(path)
            .map_err(|err| anyhow!("failed to open trace output file '{}': {}", path, err))?;
        *guard = Some(file);
    } else {
        *guard = None;
    }

    Ok(())
}

pub fn resolve_trace_verbosity(
    cli_value: Option<&str>,
    debug_flag: bool,
    trace_flag: bool,
) -> Result<TraceVerbosity> {
    if let Some(raw) = cli_value {
        return TraceVerbosity::parse(raw).ok_or_else(|| {
            anyhow!(
                "Invalid trace verbosity '{}'. Expected one of: none, low, medium, high, debug",
                raw
            )
        });
    }
    if let Some(from_env) = trace_verbosity_from_env() {
        return Ok(from_env);
    }
    Ok(TraceVerbosity::from_flags(debug_flag, trace_flag))
}

pub fn set_global_trace_verbosity(verbosity: TraceVerbosity) {
    GLOBAL_TRACE_VERBOSITY.store(verbosity as u8, Ordering::Relaxed);
}

pub fn global_trace_verbosity() -> TraceVerbosity {
    match GLOBAL_TRACE_VERBOSITY.load(Ordering::Relaxed) {
        0 => TraceVerbosity::None,
        1 => TraceVerbosity::Low,
        2 => TraceVerbosity::Medium,
        3 => TraceVerbosity::High,
        _ => TraceVerbosity::Debug,
    }
}

pub fn trace_enabled(level: TraceLevel) -> bool {
    global_trace_verbosity().allows(level)
}

pub fn trace_log(
    level: TraceLevel,
    file: &str,
    line: u32,
    module_path: &str,
    args: fmt::Arguments<'_>,
) {
    if !trace_enabled(level) {
        return;
    }

    let function_name = resolve_trace_function_name(file, line, module_path);
    let rendered = format!("{}", args);
    let output = if rendered.is_empty() {
        format!(
            "[PGEN][{}] {} [{}:{}] [{}]",
            level.as_str(),
            level.emoji(),
            file,
            line,
            function_name
        )
    } else {
        format!(
            "[PGEN][{}] {} [{}:{}] [{}] {}",
            level.as_str(),
            level.emoji(),
            file,
            line,
            function_name,
            rendered
        )
    };

    if let Ok(mut guard) = trace_sink().lock() {
        if let Some(file) = guard.as_mut() {
            let _ = writeln!(file, "{}", output);
            let _ = file.flush();
            return;
        }
    }
    println!("{}", output);
}

/// DIAG-SEVERITY.2: format a severity-tagged diagnostic line. Pure (no I/O, no gate)
/// so it is unit-testable. Mirrors `trace_log`'s layout but tagged with the SEVERITY,
/// not a verbosity level.
fn format_diagnostic(
    severity: Severity,
    file: &str,
    line: u32,
    function_name: &str,
    rendered: &str,
) -> String {
    if rendered.is_empty() {
        format!(
            "[PGEN][{}] {} [{}:{}] [{}]",
            severity.as_str(),
            severity.emoji(),
            file,
            line,
            function_name
        )
    } else {
        format!(
            "[PGEN][{}] {} [{}:{}] [{}] {}",
            severity.as_str(),
            severity.emoji(),
            file,
            line,
            function_name,
            rendered
        )
    }
}

/// DIAG-SEVERITY.2: testable core — write a severity diagnostic to `w` with NO
/// verbosity gate (severity ≥ Warning always writes). `emit_diagnostic` is the
/// production wrapper; tests drive this with an in-memory buffer.
pub fn write_diagnostic<W: Write>(
    w: &mut W,
    severity: Severity,
    file: &str,
    line: u32,
    function_name: &str,
    args: fmt::Arguments<'_>,
) -> std::io::Result<()> {
    let rendered = format!("{}", args);
    writeln!(w, "{}", format_diagnostic(severity, file, line, function_name, &rendered))
}

/// DIAG-SEVERITY.2: emit a severity-bearing diagnostic. **NEVER gated by trace
/// verbosity** — there is deliberately NO `trace_enabled` check here. Always written to
/// **stderr** (the conventional diagnostic channel, unaffected by stdout redirection or
/// the verbosity setting) and mirrored to the trace file if one is configured, so a
/// warning/error/fatal can never be silently masked.
#[track_caller]
pub fn emit_diagnostic(
    severity: Severity,
    file: &str,
    line: u32,
    module_path: &str,
    args: fmt::Arguments<'_>,
) {
    let function_name = resolve_trace_function_name(file, line, module_path);
    let rendered = format!("{}", args);
    let output = format_diagnostic(severity, file, line, &function_name, &rendered);
    // Always-on channel: stderr, unconditionally (the whole point of this mechanism).
    eprintln!("{}", output);
    // Also mirror into the trace file if configured, so trace captures include severities.
    if let Ok(mut guard) = trace_sink().lock() {
        if let Some(file) = guard.as_mut() {
            let _ = writeln!(file, "{}", output);
            let _ = file.flush();
        }
    }
}

#[macro_export]
macro_rules! pgen_trace {
    ($level:expr) => {
        $crate::ast_pipeline::trace_log(
            $level,
            file!(),
            line!(),
            module_path!(),
            format_args!(""),
        )
    };
    ($level:expr, $($arg:tt)*) => {
        $crate::ast_pipeline::trace_log(
            $level,
            file!(),
            line!(),
            module_path!(),
            format_args!($($arg)*),
        )
    };
}

/// DIAG-SEVERITY.2: emit a severity-bearing diagnostic that is NEVER gated by trace
/// verbosity. Use `pgen_warn!` / `pgen_error!` / `pgen_fatal!` for the common cases.
#[macro_export]
macro_rules! pgen_diag {
    ($severity:expr, $($arg:tt)*) => {
        $crate::ast_pipeline::emit_diagnostic(
            $severity,
            file!(),
            line!(),
            module_path!(),
            format_args!($($arg)*),
        )
    };
}

#[macro_export]
macro_rules! pgen_warn {
    ($($arg:tt)*) => {
        $crate::pgen_diag!($crate::ast_pipeline::Severity::Warning, $($arg)*)
    };
}

#[macro_export]
macro_rules! pgen_error {
    ($($arg:tt)*) => {
        $crate::pgen_diag!($crate::ast_pipeline::Severity::Error, $($arg)*)
    };
}

#[macro_export]
macro_rules! pgen_fatal {
    ($($arg:tt)*) => {
        $crate::pgen_diag!($crate::ast_pipeline::Severity::Fatal, $($arg)*)
    };
}

#[macro_export]
macro_rules! pgen_trace_low {
    () => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::Low)
    };
    ($($arg:tt)*) => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::Low, $($arg)*)
    };
}

#[macro_export]
macro_rules! pgen_trace_medium {
    () => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::Medium)
    };
    ($($arg:tt)*) => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::Medium, $($arg)*)
    };
}

#[macro_export]
macro_rules! pgen_trace_high {
    () => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::High)
    };
    ($($arg:tt)*) => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::High, $($arg)*)
    };
}

#[macro_export]
macro_rules! pgen_trace_debug {
    () => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::Debug)
    };
    ($($arg:tt)*) => {
        $crate::pgen_trace!($crate::ast_pipeline::TraceLevel::Debug, $($arg)*)
    };
}


// Shared Logger trait that both binaries can access
pub trait Logger: std::fmt::Debug {
    fn is_enabled(&self) -> bool;
    fn log_info(&self, file: &str, line: u32, message: &str);
    fn log_debug(&self, file: &str, line: u32, message: &str);
    fn log_success(&self, file: &str, line: u32, message: &str);
    fn log_warning(&self, file: &str, line: u32, message: &str);
    fn log_error(&self, file: &str, line: u32, message: &str);

    // Clone method for logger instances
    fn clone_box(&self) -> Box<dyn Logger>;
}

#[derive(Debug, Clone)]
pub struct VerbosityLogger {
    component: String,
    verbosity: TraceVerbosity,
}

impl VerbosityLogger {
    pub fn new(component: impl Into<String>, verbosity: TraceVerbosity) -> Self {
        Self {
            component: component.into(),
            verbosity,
        }
    }

    fn emit(&self, level: TraceLevel, file: &str, line: u32, message: &str) {
        if !self.verbosity.allows(level) {
            return;
        }

        let title = format!(
            "[TRACE][{}][{}] {}",
            self.component,
            level.as_str(),
            level.emoji()
        );
        trace_log(
            level,
            file,
            line,
            self.component.as_str(),
            format_args!("{}", title),
        );
        trace_log(
            level,
            file,
            line,
            self.component.as_str(),
            format_args!("  📍 {}:{}", file, line),
        );
        trace_log(
            level,
            file,
            line,
            self.component.as_str(),
            format_args!("  {}", message),
        );
        trace_log(level, file, line, self.component.as_str(), format_args!(""));
    }
}

impl Logger for VerbosityLogger {
    fn is_enabled(&self) -> bool {
        self.verbosity != TraceVerbosity::None
    }

    fn log_info(&self, file: &str, line: u32, message: &str) {
        self.emit(TraceLevel::High, file, line, message);
    }

    fn log_debug(&self, file: &str, line: u32, message: &str) {
        self.emit(TraceLevel::Debug, file, line, message);
    }

    fn log_success(&self, file: &str, line: u32, message: &str) {
        self.emit(TraceLevel::Medium, file, line, message);
    }

    fn log_warning(&self, file: &str, line: u32, message: &str) {
        self.emit(TraceLevel::Low, file, line, message);
    }

    fn log_error(&self, file: &str, line: u32, message: &str) {
        self.emit(TraceLevel::Low, file, line, message);
    }

    fn clone_box(&self) -> Box<dyn Logger> {
        Box::new(self.clone())
    }
}

pub fn runtime_logger(component: impl Into<String>) -> VerbosityLogger {
    VerbosityLogger::new(component, global_trace_verbosity())
}

pub fn runtime_logger_box(component: impl Into<String>) -> Box<dyn Logger> {
    let verbosity = global_trace_verbosity();
    if verbosity == TraceVerbosity::None {
        Box::new(NoOpLogger)
    } else {
        Box::new(VerbosityLogger::new(component, verbosity))
    }
}

// No-op logger implementation
#[derive(Debug, Clone)]
pub struct NoOpLogger;

impl Logger for NoOpLogger {
    fn is_enabled(&self) -> bool {
        false
    }
    fn log_info(&self, _file: &str, _line: u32, _message: &str) {}
    fn log_debug(&self, _file: &str, _line: u32, _message: &str) {}
    fn log_success(&self, _file: &str, _line: u32, _message: &str) {}
    fn log_warning(&self, _file: &str, _line: u32, _message: &str) {}
    fn log_error(&self, _file: &str, _line: u32, _message: &str) {}

    fn clone_box(&self) -> Box<dyn Logger> {
        Box::new(self.clone())
    }
}

#[cfg(feature = "generated_parsers")]
use crate::generated_parsers::return_annotation::Return_annotationParser;
#[cfg(feature = "generated_parsers")]
use crate::generated_parsers::semantic_annotation::Semantic_annotationParser;

// Shared parser types used by generated parsers
/// Parse result type
pub type ParseResult<T> = Result<T, ParseError>;

/// RGX-0078.5.j.4 (`PGEN-RGX-0078-0202`) — the drop-free INTERNAL error
/// carrier for the fused cascade graph. `ParseError` is 80 bytes with drop
/// glue (its cold `ContextualError` variant owns heap payloads), so every
/// `Result<_, ParseError>` discarded by fused speculation pays a
/// `drop_in_place` call. This enum mirrors exactly the variants fused bodies
/// construct, is `Copy` (`needs_drop = false` — pinned by test), and is
/// converted to the rich public `ParseError` only at the region boundary
/// (the sub-root orchestrators), so public error payloads are byte-identical
/// by bijection and the public `ParseError` ABI is untouched.
///
/// Totality contract: any public error variant WITHOUT a mirror here
/// (`ContextualError`, plus the legacy `UnexpectedEof`/`UnexpectedToken`,
/// constructed by zero AST-based-generator artifacts) crosses the boundary by
/// being PARKED in the generated parser's `cascade_parked_error` slot and
/// carried as [`CascadeControlError::Parked`]. A live `Parked` marker always
/// corresponds to the latest park (error propagation is synchronous and
/// single-threaded; a marker discarded by speculation leaves only a stale,
/// unread slot value that the next park overwrites), so the boundary
/// `take()` always observes its own park.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascadeControlError {
    /// Mirror of [`ParseError::InvalidSyntax`].
    InvalidSyntax {
        message: &'static str,
        position: usize,
    },
    /// Mirror of [`ParseError::Backtrack`].
    Backtrack { position: usize },
    /// Mirror of [`ParseError::RecursionDepthExceeded`].
    RecursionDepthExceeded { position: usize, depth: usize },
    /// A rich/legacy boundary error parked in the generated parser's
    /// `cascade_parked_error` slot (see the totality contract above).
    Parked,
}

/// Result alias for the fused cascade graph's internal error channel
/// (RGX-0078.5.j.4 `-0202`). `CascadeResult<()>` is `Copy`, so a discarded
/// fused speculation result compiles to no drop code at all.
pub type CascadeResult<T> = Result<T, CascadeControlError>;

/// Parse errors
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    UnexpectedEof {
        position: usize,
    },
    UnexpectedToken {
        expected: &'static str,
        found: char,
        position: usize,
    },
    InvalidSyntax {
        message: &'static str,
        position: usize,
    },
    Backtrack {
        position: usize,
    },
    RecursionDepthExceeded {
        position: usize,
        depth: usize,
    },
    ContextualError {
        message: String,
        position: usize,
        rule_stack: Vec<&'static str>,
        input_context: String,
    },
    /// `ENGINE-UNIVERSAL-SERVICES.61`(a), `.164` — the text nests deeper than this host's parse stack can follow, and the
    /// parse ended there. It is no statement about the text: neither the grammar nor the standard behind it was asked to
    /// the end.
    ///
    /// `surface` is the sentence in front of the label, `position` the byte at which the stack was spent, `ceiling` the
    /// parser frames that were live then, and `events` the rule entries refused, the first one and those of the way back.
    RecursionCeilingContacted {
        surface: String,
        position: usize,
        ceiling: usize,
        events: u64,
    },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ParseError::UnexpectedEof { position } => {
                write!(f, "Unexpected EOF at position {}", position)
            }
            ParseError::UnexpectedToken {
                expected,
                found,
                position,
            } => {
                write!(
                    f,
                    "Expected '{}', found '{}' at position {}",
                    expected, found, position
                )
            }
            ParseError::InvalidSyntax { message, position } => {
                write!(f, "{} at position {}", message, position)
            }
            ParseError::Backtrack { position } => {
                write!(f, "Backtrack at position {}", position)
            }
            ParseError::RecursionDepthExceeded { position, depth } => {
                write!(
                    f,
                    "Recursion depth exceeded ({} levels) at position {}",
                    depth, position
                )
            }
            ParseError::ContextualError {
                message,
                position,
                rule_stack,
                input_context,
            } => {
                writeln!(f, "Parse Error: {}\n", message)?;
                writeln!(f, "Position: {}\n", position)?;
                writeln!(f, "Context: {}\n", input_context)?;
                writeln!(f, "Rule Stack:")?;
                for (i, rule) in rule_stack.iter().enumerate() {
                    writeln!(f, "  {}: {}", i, rule)?;
                }
                Ok(())
            }
            // `ENGINE-UNIVERSAL-SERVICES.61`(a). The surface diagnostic is rendered
            // FIRST and unchanged, so `... at position N` still terminates the string
            // exactly as it did before the label existed — `parser_registry`'s
            // `extract_position_from_message` reads the LAST such segment, and both
            // occurrences below carry the same `position`. The label is additive.
            //
            // ⭐ The WORDING is measured, not styled. `.61`'s census of the old message
            // grepped it for the five terms a consumer would search — `depth`,
            // `ceiling`, `limit`, `nest`, `recursion` — and found **0 of 5** on both
            // released families. This text carries all five deliberately: "depth guard"
            // (depth), "recursion ceiling" (ceiling + recursion), "{}-frame limit"
            // (limit) and "nesting levels" (nest). A first draft scored 4 of 5 by
            // saying "capacity" where a reader would look for "limit".
            //
            // ⛔ The frames-vs-levels sentence is not padding: the number is a PARSER
            // FRAME count, and a reader who takes it for that many levels of source
            // nesting concludes their file is nowhere near the limit when it is over
            // it. A nested-parenthesis level costs SystemVerilog ~12.7 frames, and a
            // sign-coerced mux level costs ~67.
            //
            // `ENGINE-UNIVERSAL-SERVICES.65` — the number is no longer a constant, so
            // the sentence naming it changed too. It is the depth at which THIS host's
            // stack ran out, read from the guard that stopped there, and the last
            // sentence names the knob that buys more of it — an embedder who is told a
            // limit exists and not how to move it will file a bug instead of setting an
            // environment variable.
            ParseError::RecursionCeilingContacted {
                surface,
                position,
                ceiling,
                events,
            } => {
                write!(
                    f,
                    "{} [recursion ceiling CONTACTED: this host's parse stack ran out \
                     at {} parser frames, refusing {} rule entries during this parse. \
                     The limit counts PARSER FRAMES, not source nesting levels — one \
                     level of a nested construct costs several frames — and it is \
                     derived from the parse thread's stack rather than compiled in, so \
                     raising PGEN_PARSE_STACK_BYTES buys proportionally more depth on a \
                     host that can afford it. The input exceeds this parser's nesting \
                     capacity ON THIS HOST — not a syntax error at position {}]",
                    surface, ceiling, events, position
                )
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// The per-parse node arena (RGX-0078.5.d.4.i, candidate B).
///
/// Every `ParseNode` a parse produces lives in one of these; children are held
/// as `&'input` borrows INTO the arena rather than as owned `Box`/`Vec`. The
/// arena is created at the boundary, passed into the parser by reference, and
/// dropped once the boundary has walked the tree to owned output — a single
/// mass free that ALSO runs each leaf's `String`/`serde_json::Value` destructor
/// (`typed_arena::Arena` is drop-correct, unlike a bump allocator). The lifetime
/// `'input` is unified to the ARENA's scope: input terminals are reborrowed from
/// the true input (which outlives the arena) down to `'input`, so a SINGLE
/// lifetime parameter expresses both "borrows input" and "borrows arena" — no
/// viral second lifetime. `#[derive(Serialize)]`/`PartialEq` stay byte-identical
/// because serde/Eq see through the `&'input` borrow exactly as through the old
/// `Box`/`Vec`.
/// RGX-0078.5.i.7 REPRESENTATION (`PGEN-RGX-0078-0104`): `NodeArena` grew from
/// a bare `typed_arena::Arena<ParseNode>` alias into a struct that ALSO owns
/// the arenas backing [`PgenValue`]'s composite slices and rendered strings.
/// The swap is source-compatible by the `-0103` verified fact that every
/// consumer (lib + all generated artifacts, 22,029 sites) touches the arena
/// ONLY through `NodeArena::new()` and `.alloc(node)` — both preserved with
/// identical signatures — so on-disk artifacts keep compiling unchanged.
pub struct NodeArena<'input> {
    nodes: typed_arena::Arena<ParseNode<'input>>,
    shaped_values: typed_arena::Arena<PgenValue<'input>>,
    shaped_pairs: typed_arena::Arena<(&'input str, PgenValue<'input>)>,
    /// Owned rendered strings (transform outputs and other non-input-slice
    /// text) interned for the parse's lifetime; `typed_arena` is drop-correct,
    /// so they are freed with the arena exactly like node payloads.
    rendered_strings: typed_arena::Arena<String>,
    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) — the AST-owned heap that lives
    /// OUTSIDE all four arenas, accumulated at ALLOCATION time.
    ///
    /// ⛔ **AT ALLOCATION TIME BECAUSE THE ARENA CANNOT BE WALKED AFTERWARDS,
    /// AND THAT IS A PROPERTY OF THIS TYPE'S OWN LIFETIME DESIGN — MEASURED,
    /// NOT ASSUMED.** A post-parse walk needs `typed_arena::Arena::iter_mut`,
    /// i.e. `&mut self`; but `'input` is unified to the arena's scope (see
    /// [`NodeArena`]), so a consumer holds `&'input NodeArena<'input>` and the
    /// shared borrow is forced to live as long as the arena itself. All three
    /// escapes were compiled and all three are refused — dropping the parser
    /// first: `E0502`; confining the parser to an inner scope: `E0502`;
    /// consuming the arena by value (`into_vec`): `E0505`. Same root cause as
    /// the `E0597` that already refused a `Drop` impl.
    owned_child_slots: std::cell::Cell<usize>,
    owned_child_vecs: std::cell::Cell<usize>,
    owned_transformed_bytes: std::cell::Cell<usize>,
    owned_transformed_strings: std::cell::Cell<usize>,
    owned_rendered_bytes: std::cell::Cell<usize>,
    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — the CHUNK CAPACITY each of the
    /// four arenas has actually taken from the allocator, which
    /// [`census`](Self::census) cannot see: `typed_arena` exposes `len()` (items)
    /// and nothing about the chunks holding them.
    ///
    /// ⛔ **A LIVE MODEL AND NOT A CLOSED FORM, BECAUSE `-0125` REFUTED THE
    /// CLOSED FORM.** `nodes` and `rendered_strings` are fed only by `alloc` and
    /// their capacity IS a function of the item count; `shaped_values` and
    /// `shaped_pairs` are fed by `alloc_extend`, whose chunk arithmetic depends
    /// on the SEQUENCE of extend sizes. All four are therefore driven by the
    /// real call sequence — see [`arena_chunk_model`].
    chunk_nodes: std::cell::Cell<ArenaChunkModel>,
    chunk_shaped_values: std::cell::Cell<ArenaChunkModel>,
    chunk_shaped_pairs: std::cell::Cell<ArenaChunkModel>,
    chunk_rendered_strings: std::cell::Cell<ArenaChunkModel>,
    /// Read ONCE per parse (one arena per parse, 121 construction sites) from
    /// `PGEN_REPORT_PARSE_FOOTPRINT`, so [`alloc`](NodeArena::alloc) pays a
    /// field load and a predictable branch rather than a `OnceLock` acquire on
    /// every one of the ~1.4 M allocations a 36 KB file makes.
    ///
    /// ⛔ When this is false the accumulators are never touched and
    /// [`NodeArenaFootprint::owned`] reports `None` — **not zero**. A counter
    /// that cannot be non-zero is not a measurement, and reporting one as if it
    /// were is how this leaf published a wrong attribution once already.
    count_owned_heap: bool,
}

impl<'input> NodeArena<'input> {
    pub fn new() -> Self {
        Self::with_owned_heap_census(report_parse_footprint_enabled())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) — [`new`](Self::new) with the
    /// out-of-arena owned-heap census armed EXPLICITLY rather than from the
    /// environment.
    ///
    /// Two reasons it is public rather than test-only. (1) The env gate is a
    /// process-wide `OnceLock`, so a test cannot arm or disarm it
    /// deterministically — and a census test that can pass vacuously is the
    /// same defect as a counter that cannot be non-zero. (2) An embedder
    /// budgeting its own parse wants the numbers without having to set a
    /// variable before the first arena is built.
    pub fn with_owned_heap_census(count_owned_heap: bool) -> Self {
        NodeArena {
            nodes: typed_arena::Arena::new(),
            shaped_values: typed_arena::Arena::new(),
            shaped_pairs: typed_arena::Arena::new(),
            rendered_strings: typed_arena::Arena::new(),
            owned_child_slots: std::cell::Cell::new(0),
            owned_child_vecs: std::cell::Cell::new(0),
            owned_transformed_bytes: std::cell::Cell::new(0),
            owned_transformed_strings: std::cell::Cell::new(0),
            owned_rendered_bytes: std::cell::Cell::new(0),
            chunk_nodes: std::cell::Cell::new(ArenaChunkModel::new(std::mem::size_of::<
                ParseNode<'input>,
            >())),
            chunk_shaped_values: std::cell::Cell::new(ArenaChunkModel::new(std::mem::size_of::<
                PgenValue<'input>,
            >())),
            chunk_shaped_pairs: std::cell::Cell::new(ArenaChunkModel::new(std::mem::size_of::<
                (&'input str, PgenValue<'input>),
            >())),
            chunk_rendered_strings: std::cell::Cell::new(ArenaChunkModel::new(
                std::mem::size_of::<String>(),
            )),
            count_owned_heap,
        }
    }

    /// The historical node allocation — signature identical to the
    /// `typed_arena::Arena::alloc` every generated artifact already calls.
    #[inline]
    pub fn alloc(&self, node: ParseNode<'input>) -> &mut ParseNode<'input> {
        if self.count_owned_heap {
            self.record_owned_heap(&node.content);
            self.record_chunk_alloc(&self.chunk_nodes);
        }
        self.nodes.alloc(node)
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — mirror one `Arena::alloc` into
    /// the chunk-capacity model for that arena.
    ///
    /// `#[cold]` + `#[inline(never)]` for the same reason
    /// [`record_owned_heap`](Self::record_owned_heap) is: when the census is off
    /// the call site pays one field load and one perfectly predicted branch, and
    /// [`alloc`](Self::alloc) keeps the small body every generated artifact
    /// inlines.
    #[cold]
    #[inline(never)]
    fn record_chunk_alloc(&self, cell: &std::cell::Cell<ArenaChunkModel>) {
        let mut model = cell.get();
        model.alloc();
        cell.set(model);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — mirror one
    /// `Arena::alloc_extend` into the chunk-capacity model.
    ///
    /// ⛔ **BOTH arguments are load-bearing and neither can be derived from the
    /// other.** `min_hint` is `size_hint().0`, which is what `alloc_extend`
    /// BRANCHES on, and `actual` is what the iterator really yielded. When they
    /// agree the crate takes the reserve path; when the hint understates, it
    /// takes the item-by-item path and drains items forward into the new chunk.
    /// The two paths leave DIFFERENT resident capacities, so a model given only
    /// one of the numbers is modelling a call that did not happen.
    #[cold]
    #[inline(never)]
    fn record_chunk_extend(
        &self,
        cell: &std::cell::Cell<ArenaChunkModel>,
        min_hint: usize,
        actual: usize,
    ) {
        let mut model = cell.get();
        model.alloc_extend(min_hint, actual);
        cell.set(model);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) — accumulate the heap this node owns
    /// OUTSIDE the arena, so [`footprint`](NodeArena::footprint) can report the
    /// AST rather than only its node headers.
    ///
    /// `#[cold]` + `#[inline(never)]` deliberately: when the instrument is off,
    /// the entire cost at the call site is one field load and one branch the
    /// predictor gets right every time, and `alloc` keeps the small body every
    /// generated artifact inlines.
    ///
    /// ⭐ **THE MATCH IS EXHAUSTIVE BY HAND, WITH NO `_` ARM, AND THAT IS THE
    /// POINT.** A new `ParseContent` variant that owns heap must then fail the
    /// BUILD instead of silently reading as zero here — which is exactly the
    /// failure mode that put this instrument's first cut through a withdrawal.
    #[cold]
    #[inline(never)]
    fn record_owned_heap(&self, content: &ParseContent<'input>) {
        match content {
            // `Vec<&'input ParseNode>`: one heap allocation per node, holding
            // `capacity()` pointer slots. `capacity()`, not `len()` — the
            // resident bytes are what the allocator handed out.
            ParseContent::Sequence(children) | ParseContent::Quantified(children, _) => {
                self.owned_child_vecs.set(self.owned_child_vecs.get() + 1);
                self.owned_child_slots
                    .set(self.owned_child_slots.get() + children.capacity());
            }
            // `String`: header is inside the node (already counted by
            // `node_bytes`); the text is a separate allocation.
            ParseContent::TransformedTerminal(text) => {
                self.owned_transformed_strings
                    .set(self.owned_transformed_strings.get() + 1);
                self.owned_transformed_bytes
                    .set(self.owned_transformed_bytes.get() + text.capacity());
            }
            // Own nothing outside the node: `Terminal` is an input slice,
            // `Alternative` is one arena reference, and every `PgenValue`
            // composite is an arena BORROW (`Array`/`Object` are `&'input [..]`),
            // so `Shaped` carries no heap of its own either.
            ParseContent::Terminal(_)
            | ParseContent::Shaped(_)
            | ParseContent::Alternative(_) => {}
        }
    }

    /// Allocate a contiguous shaped-value slice (a `PgenValue::Array` body).
    #[inline]
    pub fn alloc_shaped_values<I>(&self, values: I) -> &mut [PgenValue<'input>]
    where
        I: IntoIterator<Item = PgenValue<'input>>,
    {
        #[cfg(debug_assertions)]
        shaped_conversion_census::record(|c| c.arena_value_slices += 1);
        // `into_iter()` here rather than inside `alloc_extend` so the hint can be
        // read BEFORE the iterator is consumed; it is the identity for anything
        // already an `Iterator`, so the call is free.
        let values = values.into_iter();
        let min_hint = if self.count_owned_heap {
            values.size_hint().0
        } else {
            0
        };
        let slice = self.shaped_values.alloc_extend(values);
        if self.count_owned_heap {
            self.record_chunk_extend(&self.chunk_shaped_values, min_hint, slice.len());
        }
        slice
    }

    /// Allocate a contiguous, ALREADY key-sorted/deduped pair slice (a
    /// `PgenValue::Object` body — build it with
    /// [`pgen_value::insert_object_pair`]).
    #[inline]
    pub fn alloc_shaped_pairs<I>(
        &self,
        pairs: I,
    ) -> &mut [(&'input str, PgenValue<'input>)]
    where
        I: IntoIterator<Item = (&'input str, PgenValue<'input>)>,
    {
        #[cfg(debug_assertions)]
        shaped_conversion_census::record(|c| c.arena_pair_slices += 1);
        let pairs = pairs.into_iter();
        let min_hint = if self.count_owned_heap {
            pairs.size_hint().0
        } else {
            0
        };
        let slice = self.shaped_pairs.alloc_extend(pairs);
        if self.count_owned_heap {
            self.record_chunk_extend(&self.chunk_shaped_pairs, min_hint, slice.len());
        }
        slice
    }

    /// Intern an owned rendered string for the parse's lifetime and hand back
    /// the borrow `PgenValue::Str` needs.
    #[inline]
    pub fn alloc_rendered_string(&self, text: String) -> &str {
        #[cfg(debug_assertions)]
        shaped_conversion_census::record(|c| c.arena_rendered_strings += 1);
        // ENGINE-UNIVERSAL-SERVICES.67(b): the payload the `String` header
        // points at — the second of the two omissions the first cut declared.
        if self.count_owned_heap {
            self.owned_rendered_bytes
                .set(self.owned_rendered_bytes.get() + text.capacity());
            self.record_chunk_alloc(&self.chunk_rendered_strings);
        }
        self.rendered_strings.alloc(text).as_str()
    }

    /// RGX-0078.5.j.1 REPRESENTATION-ROAD STEP-0 — the read-only arena
    /// population census for the construction/allocation scout: how many
    /// items each of the four arenas allocated over the parse's lifetime.
    /// Purely an accessor over `typed_arena::Arena::len()` (which counts
    /// ITEMS, so an `alloc_extend` slice of N values contributes N) — no
    /// hot-path change, no behavior change.
    pub fn census(&self) -> NodeArenaCensus {
        NodeArenaCensus {
            nodes: self.nodes.len(),
            shaped_values: self.shaped_values.len(),
            shaped_pairs: self.shaped_pairs.len(),
            rendered_strings: self.rendered_strings.len(),
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) — the arena leg of the parse footprint
    /// in BYTES, derived from [`census`](Self::census) and the `size_of` of the
    /// four item types.
    ///
    /// ⚠️ **THE ITEM BYTES ARE A LOWER BOUND ON RESIDENT ARENA BYTES, AND THE
    /// GAP IS NOT SMALL.** `typed_arena` allocates in chunks that grow and
    /// frees none of them until the arena drops, so resident chunk bytes can
    /// exceed live item bytes by up to ~2× at the moment a chunk has just
    /// grown. The four `*_bytes` fields count ITEMS × their `size_of`.
    ///
    /// ✅ **THE CHUNKS THEMSELVES ARE NOW MEASURED — the
    /// [`chunks`](NodeArenaFootprint::chunks) field, and the BAND
    /// [`touched_bytes`](NodeArenaFootprint::touched_bytes) ..
    /// [`allocated_bytes`](NodeArenaFootprint::allocated_bytes)**
    /// (`ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3). The crate's public surface
    /// still exposes no capacity accessor, so it is a MODEL of its chunk
    /// arithmetic driven by the real call sequence ([`arena_chunk_model`]),
    /// checked byte for byte against a counting `GlobalAlloc` by
    /// `rust/src/bin/arena_chunk_oracle_probe.rs`. ⛔ It is a BAND and not a
    /// point because the allocated figure includes chunk slack the process may
    /// never have written — quote both ends, never `allocated_bytes()` alone.
    /// `total_with_owned_bytes()` remains the item-only lower bound and is kept
    /// because a lower bound with a named exclusion is still a usable fact.
    ///
    /// ⚠️ **AND THE STRING PAYLOAD IS EXCLUDED BY NAME RATHER THAN BY
    /// SILENCE.** `rendered_strings` contributes `size_of::<String>()` per item
    /// — the header only; the heap text each one owns is a separate allocation
    /// no `&self` accessor can reach. The COUNT is reported beside the bytes so
    /// a reader can see whether the omission could matter for their grammar.
    ///
    /// ✅ **THE THIRD OMISSION — THE ONE THAT CHANGED A CONCLUSION — IS NOW
    /// MEASURED, AND IT IS THE [`owned`](NodeArenaFootprint::owned) FIELD**
    /// (`ENGINE-UNIVERSAL-SERVICES.67`(b)). A `ParseNode` is 48 bytes, but
    /// [`ParseContent::Sequence`] is `Vec<&ParseNode>` and
    /// [`ParseContent::Quantified`] is `(Vec<&ParseNode>, _)` — **each such node
    /// owns a SEPARATE heap allocation holding 8 bytes per child**, and
    /// `TransformedTerminal(String)` owns another. Those bytes are AST-owned and
    /// live OUTSIDE the arena, so the four `*_bytes` fields below count NODE
    /// HEADERS, not the AST. ⇒ **`node_bytes` alone must never be subtracted
    /// from peak RSS and the remainder called "not the AST"** — that inference
    /// was published once and withdrawn. Use
    /// [`total_with_owned_bytes`](NodeArenaFootprint::total_with_owned_bytes),
    /// which is `None` exactly when the owned legs were not measured.
    ///
    /// ⚠️ **ONE OMISSION REMAINS — the first of the two this comment used to
    /// carry is closed by the chunk model above — AND IT IS NAMED HERE RATHER
    /// THAN LEFT TO BE DISCOVERED, which is the whole lesson of the withdrawal.**
    ///
    /// 1. **`ParseNode`s THE MEMO OWNS.** [`MemoEntry::result`] is an
    ///    `Option<ParseNode<'input>>` and [`MemoEntry::raw_semantic_content`] an
    ///    `Option<ParseContent<'input>>` — **owned clones that never pass through
    ///    [`alloc`](NodeArena::alloc)**, so neither their 48-byte headers nor
    ///    their child `Vec`s appear in any field of this type. Those are MEMO-leg
    ///    bytes by construction (the children stay arena borrows, so the clone is
    ///    shallow), and the memo leg is a separate, still-unmeasured leg of
    ///    `ENGINE-UNIVERSAL-SERVICES.67`(b).
    ///
    /// ⇒ the scope of this census is precisely **the heap owned by nodes that
    /// were allocated INTO the arena, plus the chunks they live in**, and the
    /// bound stays one-sided in the same direction: chunk bytes + owned heap ≤
    /// resident parse bytes.
    pub fn footprint(&self) -> NodeArenaFootprint {
        let c = self.census();
        NodeArenaFootprint {
            census: c,
            node_bytes: c.nodes * std::mem::size_of::<ParseNode<'_>>(),
            shaped_value_bytes: c.shaped_values * std::mem::size_of::<PgenValue<'_>>(),
            shaped_pair_bytes: c.shaped_pairs * std::mem::size_of::<(&str, PgenValue<'_>)>(),
            rendered_string_header_bytes: c.rendered_strings * std::mem::size_of::<String>(),
            chunks: self.count_owned_heap.then(|| ArenaChunkFootprint {
                nodes: ChunkStat::of(&self.chunk_nodes.get(), c.nodes),
                shaped_values: ChunkStat::of(&self.chunk_shaped_values.get(), c.shaped_values),
                shaped_pairs: ChunkStat::of(&self.chunk_shaped_pairs.get(), c.shaped_pairs),
                rendered_strings: ChunkStat::of(
                    &self.chunk_rendered_strings.get(),
                    c.rendered_strings,
                ),
            }),
            owned: self.count_owned_heap.then(|| OwnedHeapFootprint {
                child_vecs: self.owned_child_vecs.get(),
                child_slots: self.owned_child_slots.get(),
                child_slot_bytes: self.owned_child_slots.get()
                    * std::mem::size_of::<&ParseNode<'_>>(),
                transformed_strings: self.owned_transformed_strings.get(),
                transformed_payload_bytes: self.owned_transformed_bytes.get(),
                rendered_payload_bytes: self.owned_rendered_bytes.get(),
            }),
        }
    }
}

/// Arena population counts reported by [`NodeArena::census`] (RGX-0078.5.j.1
/// construction/allocation census instrument).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeArenaCensus {
    /// `ParseNode` allocations (committed AST nodes + build scaffolding +
    /// doomed speculative boundary builds).
    pub nodes: usize,
    /// `PgenValue` array-slice ITEMS allocated via `alloc_shaped_values`.
    pub shaped_values: usize,
    /// `(&str, PgenValue)` object-pair ITEMS allocated via `alloc_shaped_pairs`.
    pub shaped_pairs: usize,
    /// Owned rendered strings interned via `alloc_rendered_string`.
    pub rendered_strings: usize,
}

/// The arena leg of the parse footprint, in bytes (`ENGINE-UNIVERSAL-SERVICES.67`(b)).
/// Every field is a LOWER bound — see [`NodeArena::footprint`] for the two named
/// exclusions (chunk capacity, string payloads).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeArenaFootprint {
    pub census: NodeArenaCensus,
    pub node_bytes: usize,
    pub shaped_value_bytes: usize,
    pub shaped_pair_bytes: usize,
    pub rendered_string_header_bytes: usize,
    /// The AST-owned heap OUTSIDE the arenas, or `None` when it was not
    /// measured (`PGEN_REPORT_PARSE_FOOTPRINT` unset at
    /// [`NodeArena::new`]). ⛔ `None` and `Some(0)` are different facts and the
    /// type keeps them apart on purpose.
    pub owned: Option<OwnedHeapFootprint>,
    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — the CHUNK bytes the four arenas
    /// actually took from the allocator, or `None` when the census was not
    /// armed. Same `Option` discipline as [`owned`](Self::owned), for the same
    /// reason: an unarmed counter reads zero and zero looks like an answer.
    pub chunks: Option<ArenaChunkFootprint>,
}

/// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — one arena's chunk-capacity census.
///
/// ⭐ `items` and `model_items` are BOTH reported and they are derived
/// independently: `items` is `typed_arena::Arena::len()`, walked from the real
/// chunk list, and `model_items` is what [`ArenaChunkModel`] believes it put
/// there. They must be equal on every parse, and printing both means a reader
/// checks that rather than trusting it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkStat {
    /// `Arena::len()` — the arena's own item count.
    pub items: usize,
    /// The model's item count. Equal to `items` or the model is wrong.
    pub model_items: usize,
    /// Item SLOTS allocated across every chunk, live and retired.
    pub capacity_items: usize,
    /// Item slots actually WRITTEN. ⛔ Between `items` and `capacity_items` and
    /// equal to neither: a chunk retired full is written in full, and
    /// `alloc_extend`'s drain lowers a retired chunk's item count without
    /// un-writing its pages. This is the RSS-relevant figure.
    pub touched_items: usize,
    /// Chunks allocated (`rest.len() + 1`).
    pub chunks: usize,
    /// `capacity_items × size_of::<T>()` — bytes the ALLOCATOR handed out.
    /// ⛔ An upper bound on residency, not a measurement of it: fresh chunk
    /// pages enter RSS only when written.
    pub chunk_bytes: usize,
    /// `touched_items × size_of::<T>()` — the bytes this arena can be holding in
    /// RSS. ⚠️ Rounds DOWN by at most one page per chunk (the OS commits whole
    /// pages), and chunk counts are logarithmic, so that residual is kilobytes.
    pub touched_bytes: usize,
    /// The `ChunkList::rest` spine — modelled against `std`'s `Vec` growth
    /// rather than anything `typed_arena` promises, so it is kept separate.
    pub spine_bytes: usize,
    /// See [`ArenaChunkModel::extend_regrow_events`] — expected 0.
    pub extend_regrow_events: usize,
}

impl ChunkStat {
    fn of(model: &ArenaChunkModel, arena_items: usize) -> Self {
        ChunkStat {
            items: arena_items,
            model_items: model.len_items(),
            capacity_items: model.capacity_items(),
            touched_items: model.touched_items(),
            chunks: model.chunks(),
            chunk_bytes: model.chunk_bytes(),
            touched_bytes: model.touched_bytes(),
            spine_bytes: model.spine_bytes(),
            extend_regrow_events: model.extend_regrow_events(),
        }
    }

    /// Every byte this arena took from the allocator.
    pub fn total_bytes(&self) -> usize {
        self.chunk_bytes + self.spine_bytes
    }

    /// The RSS-relevant twin: written chunk bytes plus the spine.
    pub fn touched_total_bytes(&self) -> usize {
        self.touched_bytes + self.spine_bytes
    }

    /// Whether the arena's own `len()` and the model's item count agree. ⛔ A
    /// `false` here invalidates that arena's byte figure — it is not a warning.
    pub fn items_agree(&self) -> bool {
        self.items == self.model_items
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — the chunk-capacity census for all
/// four arenas of one [`NodeArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArenaChunkFootprint {
    pub nodes: ChunkStat,
    pub shaped_values: ChunkStat,
    pub shaped_pairs: ChunkStat,
    pub rendered_strings: ChunkStat,
}

impl ArenaChunkFootprint {
    fn all(&self) -> [&ChunkStat; 4] {
        [
            &self.nodes,
            &self.shaped_values,
            &self.shaped_pairs,
            &self.rendered_strings,
        ]
    }

    /// Resident bytes across all four arenas — chunks plus spines.
    pub fn total_bytes(&self) -> usize {
        self.all().iter().map(|s| s.total_bytes()).sum()
    }

    /// Chunk bytes only, excluding the four spines.
    pub fn chunk_bytes(&self) -> usize {
        self.all().iter().map(|s| s.chunk_bytes).sum()
    }

    /// Written bytes across all four arenas — chunks plus spines.
    pub fn touched_total_bytes(&self) -> usize {
        self.all().iter().map(|s| s.touched_total_bytes()).sum()
    }

    /// Written chunk bytes only, excluding the four spines.
    pub fn touched_bytes(&self) -> usize {
        self.all().iter().map(|s| s.touched_bytes).sum()
    }

    /// ⛔ `false` when ANY arena's model disagrees with its arena's own
    /// `len()`, which makes the whole census unusable rather than partly usable.
    pub fn items_agree(&self) -> bool {
        self.all().iter().all(|s| s.items_agree())
    }

    /// Total `alloc_extend` calls that outran their own `size_hint`. Expected
    /// 0 for PGEN's two call sites, both of which pass exact-size iterators.
    pub fn extend_regrow_events(&self) -> usize {
        self.all().iter().map(|s| s.extend_regrow_events).sum()
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.67`(b) — the AST-owned heap that lives OUTSIDE the
/// four arenas, accumulated at allocation time by
/// [`NodeArena::record_owned_heap`].
///
/// These are the bytes whose omission forced the withdrawal of *"a substantial
/// majority is provably NOT the AST"*: a `Sequence`/`Quantified` node is 48
/// resident bytes in the arena PLUS a separate `Vec` allocation of 8 bytes per
/// child slot, and a `TransformedTerminal` is 48 bytes plus its text.
///
/// ⭐ Unlike the arena legs these are EXACT, not a lower bound: `Vec::capacity`
/// and `String::capacity` are the allocation the allocator actually handed out,
/// not the live prefix of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnedHeapFootprint {
    /// Nodes carrying a child `Vec` (`Sequence` + `Quantified`).
    pub child_vecs: usize,
    /// Summed `Vec::capacity()` over those nodes — pointer SLOTS, not bytes.
    pub child_slots: usize,
    /// `child_slots × size_of::<&ParseNode>()`.
    pub child_slot_bytes: usize,
    /// `TransformedTerminal` nodes.
    pub transformed_strings: usize,
    /// Summed `String::capacity()` over those nodes (the text, not the header —
    /// the header is already inside `node_bytes`).
    pub transformed_payload_bytes: usize,
    /// Summed `String::capacity()` over the `rendered_strings` arena — the
    /// payload behind the headers `rendered_string_header_bytes` counts.
    pub rendered_payload_bytes: usize,
}

impl OwnedHeapFootprint {
    pub fn total_bytes(&self) -> usize {
        self.child_slot_bytes + self.transformed_payload_bytes + self.rendered_payload_bytes
    }
}

impl NodeArenaFootprint {
    /// Arena ITEM bytes only — node headers and the three side arenas.
    /// ⛔ This is NOT "the AST": see [`NodeArena::footprint`]. For the AST use
    /// [`total_with_owned_bytes`](Self::total_with_owned_bytes).
    pub fn total_bytes(&self) -> usize {
        self.node_bytes
            + self.shaped_value_bytes
            + self.shaped_pair_bytes
            + self.rendered_string_header_bytes
    }

    /// Arena item bytes PLUS the measured out-of-arena AST-owned heap, or
    /// `None` when the owned legs were not measured. Still a lower bound on
    /// resident bytes — `typed_arena` chunk capacity remains unreadable through
    /// the crate's public surface.
    pub fn total_with_owned_bytes(&self) -> Option<usize> {
        self.owned.map(|owned| self.total_bytes() + owned.total_bytes())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — **the bytes the four arenas and
    /// the AST they hold took from the allocator**, or `None` when either census
    /// was unarmed.
    ///
    /// This is the figure [`total_with_owned_bytes`](Self::total_with_owned_bytes)
    /// is a lower bound of: it replaces `items × size_of` with the CHUNK CAPACITY
    /// those items live in.
    ///
    /// ⛔⛔ **IT IS AN UPPER BOUND ON RESIDENCY, NOT A RESIDENT FIGURE — pair it
    /// with [`touched_bytes`](Self::touched_bytes) and quote the BAND.** A fresh
    /// chunk is untouched anonymous memory and its pages enter RSS only when
    /// written, so subtracting this from peak RSS attributes the arena's unused
    /// slack to the arena. On this repository's own ladder that slack reaches
    /// **45 %** of allocated arena bytes.
    pub fn allocated_bytes(&self) -> Option<usize> {
        match (self.chunks, self.owned) {
            (Some(chunks), Some(owned)) => Some(chunks.total_bytes() + owned.total_bytes()),
            _ => None,
        }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — the RSS-relevant twin of
    /// [`allocated_bytes`](Self::allocated_bytes): arena bytes that were actually
    /// WRITTEN, plus the out-of-arena AST heap (which is written by definition —
    /// a `Vec` of children exists because children were pushed into it).
    ///
    /// ⇒ **the honest attribution is the band `touched_bytes ..= allocated_bytes`.**
    /// ⛔ Two named exclusions survive both ends, and both are MEMO-leg bytes
    /// rather than arena bytes — `ParseNode`s the memo owns (which never pass
    /// through [`NodeArena::alloc`]) and transient collection `Vec`s freed once
    /// their contents reach the shaped arenas. See [`NodeArena::footprint`].
    pub fn touched_bytes(&self) -> Option<usize> {
        match (self.chunks, self.owned) {
            (Some(chunks), Some(owned)) => {
                Some(chunks.touched_total_bytes() + owned.total_bytes())
            }
            _ => None,
        }
    }
}

impl NodeArenaFootprint {
    /// Print the arena leg AND the out-of-arena AST-owned heap on stderr when
    /// `PGEN_REPORT_PARSE_FOOTPRINT` is set,
    /// and do nothing at all otherwise (one cached bool read per parse — not per
    /// rule). `label` names the parse so a batch run stays attributable.
    ///
    /// ⛔ It reports NO ratio: the arena cannot see the input, and inventing a
    /// denominator it does not have is how an instrument starts disagreeing with
    /// the run it describes. The caller knows the input size.
    pub fn report(&self, label: &str) {
        if !report_parse_footprint_enabled() {
            return;
        }
        let mb = |b: usize| b as f64 / (1024.0 * 1024.0);
        // ⛔ `std::eprintln!` here is deliberate: this instrument's report must reach
        // stderr unconditionally. HISTORY (`ENGINE-UNIVERSAL-SERVICES.67`(b) → `.72`):
        // until 2026-09-29 this module SHADOWED the std macro (`macro_rules! eprintln`
        // -> `pgen_trace_debug!`), so a bare `eprintln!` was a trace record that only
        // materialised at `PGEN_TRACE_VERBOSITY=debug` and was DROPPED silently
        // otherwise — the first cut of this instrument printed nothing on any family
        // while `enabled=true raw=Ok("1")`. `.72` removed the shadow: every former call
        // site now spells `pgen_trace_debug!` and the severity-bearing ones use
        // `pgen_warn!` / `pgen_error!`, so a bare `eprintln!` is stderr again. The
        // qualified spelling stays as the record of why.
        // ⛔ The owned leg is printed as "NOT MEASURED", never as 0, when the
        // accumulators were never armed — `None` and `Some(0)` are different
        // facts (`ENGINE-UNIVERSAL-SERVICES.67`(b)).
        let owned = match self.owned {
            Some(owned) => format!(
                "child_vecs={} ({} slots, {:.2} MB) · transformed_strings={} ({:.2} MB) · \
                 rendered_payload {:.2} MB · AST-owned heap total {:.2} MB · \
                 arena+owned total {:.2} MB",
                owned.child_vecs,
                owned.child_slots,
                mb(owned.child_slot_bytes),
                owned.transformed_strings,
                mb(owned.transformed_payload_bytes),
                mb(owned.rendered_payload_bytes),
                mb(owned.total_bytes()),
                mb(self.total_bytes() + owned.total_bytes()),
            ),
            None => "AST-owned heap NOT MEASURED (arena built before the flag was read)".to_string(),
        };
        std::eprintln!(
            "=== PARSE FOOTPRINT (arena + AST-owned heap) [{label}]: nodes={} ({:.2} MB @ {} B) · \
             shaped_values={} ({:.2} MB) · shaped_pairs={} ({:.2} MB) · \
             rendered_strings={} ({:.2} MB, header only) · arena item total {:.2} MB · {} \
             [ITEM BYTES — the CHUNK CAPACITY holding them is on the next line] ===",
            self.census.nodes,
            mb(self.node_bytes),
            std::mem::size_of::<ParseNode<'_>>(),
            self.census.shaped_values,
            mb(self.shaped_value_bytes),
            self.census.shaped_pairs,
            mb(self.shaped_pair_bytes),
            self.census.rendered_strings,
            mb(self.rendered_string_header_bytes),
            mb(self.total_bytes()),
            owned,
        );
        // ⛔ SECOND LINE, not more fields on the first. `.67`(b)'s tracked
        // producer extracts the first line with greedy `.*nodes=` patterns, so a
        // new token ending in `nodes=` would silently re-target them at the new
        // value. A separate line with its own anchor cannot do that, and the
        // re-run reproducing the old columns byte for byte is the check.
        match self.chunks {
            Some(chunks) => std::eprintln!(
                "=== PARSE FOOTPRINT (typed_arena chunk capacity) [{label}]: \
                 nodes cap={} items={} touched={} chunks={} ({:.2} MB) · \
                 shaped_values cap={} items={} touched={} chunks={} ({:.2} MB) · \
                 shaped_pairs cap={} items={} touched={} chunks={} ({:.2} MB) · \
                 rendered_strings cap={} items={} touched={} chunks={} ({:.2} MB) · \
                 spines {} B · allocated total {:.2} MB · touched total {:.2} MB · \
                 arena+AST touched {} .. allocated {} · \
                 items_agree={} · extend_regrow={} ===",
                chunks.nodes.capacity_items,
                chunks.nodes.items,
                chunks.nodes.touched_items,
                chunks.nodes.chunks,
                mb(chunks.nodes.chunk_bytes),
                chunks.shaped_values.capacity_items,
                chunks.shaped_values.items,
                chunks.shaped_values.touched_items,
                chunks.shaped_values.chunks,
                mb(chunks.shaped_values.chunk_bytes),
                chunks.shaped_pairs.capacity_items,
                chunks.shaped_pairs.items,
                chunks.shaped_pairs.touched_items,
                chunks.shaped_pairs.chunks,
                mb(chunks.shaped_pairs.chunk_bytes),
                chunks.rendered_strings.capacity_items,
                chunks.rendered_strings.items,
                chunks.rendered_strings.touched_items,
                chunks.rendered_strings.chunks,
                mb(chunks.rendered_strings.chunk_bytes),
                chunks.total_bytes() - chunks.chunk_bytes(),
                mb(chunks.chunk_bytes()),
                mb(chunks.touched_bytes()),
                match self.touched_bytes() {
                    Some(b) => format!("{:.2} MB", mb(b)),
                    None => "NOT MEASURED".to_string(),
                },
                match self.allocated_bytes() {
                    Some(b) => format!("{:.2} MB", mb(b)),
                    None => "NOT MEASURED".to_string(),
                },
                chunks.items_agree(),
                chunks.extend_regrow_events(),
            ),
            None => std::eprintln!(
                "=== PARSE FOOTPRINT (typed_arena chunk capacity) [{label}]: \
                 NOT MEASURED (arena built before the flag was read) ==="
            ),
        }
    }
}

/// ⛔⛔ **`Drop` WAS THE RIGHT SHAPE AND IT IS STRUCTURALLY UNAVAILABLE — recorded
/// here so the next reader does not re-derive it** (`ENGINE-UNIVERSAL-SERVICES.67`(b)).
/// A `Drop` impl would make every family inherit the report by construction, which
/// is what this module already has a scar about: `augment_error_with_furthest_position`
/// was born as an inline block, was hand-copied ONCE, and the other **10** detail
/// paths silently never got it while `TOOLBOX.md` called the diagnostic "always on".
///
/// It does not compile, and the reason is this type's OWN documented lifetime design
/// rather than an accident: `'input` is *unified to the arena's scope* (see
/// [`NodeArena`]), so consumers hold `&'input NodeArena<'input>` — self-referential
/// by construction. `impl Drop` makes dropck require `'input` to STRICTLY outlive the
/// value, which that unification can never satisfy: measured, `cargo check --lib`
/// answers `E0597 'node_arena' does not live long enough … borrow might be used here,
/// when 'node_arena' is dropped and runs the Drop code`. Adding it would mean
/// re-splitting the lifetime across the 22 029 consumer sites the unification exists
/// to avoid.
///
/// ⇒ the report is an EXPLICIT call, and the forgettability that buys is answered by a
/// TEST rather than by care: `parse_paths_all_report_footprint` censuses this crate's
/// own source and fails when a detail path creates an arena without reporting it.
impl Default for NodeArena<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// RGX-0078.5.j.4 V1 STEP-0 — the BUILD-VALUE census counters (debug builds
/// ONLY: `#[cfg(debug_assertions)]` strips every counter from release
/// binaries, so the shipped floor probes and the release hot path are
/// byte-untouched by this instrument). Thread-local exact counts of:
///
/// - every [`ParseContent::to_shaped_value`] conversion by INPUT variant,
///   plus the element population of `Sequence`/`Quantified` conversions
///   (each such conversion materializes a transient `Vec` and an arena
///   `alloc_extend` of that many items — the `-0151` build-value-pass
///   traffic);
/// - every [`ParseContent::clone`] by variant, plus the cloned
///   `Sequence`/`Quantified` element totals (each is a real Vec
///   malloc+memcpy; `Terminal`/`Shaped`/`Alternative` clones are
///   pointer-copies) — the `$N`-property-access clone-artifact population
///   the `-0151` re-steer named;
/// - every arena shaped-slice / rendered-string allocation CALL (the item
///   counts are already visible read-only via [`NodeArena::census`]).
///
/// Read by `regex_construction_census_probe` (`--case-file` corpus-cell
/// mode); reset per censused parse.
#[cfg(debug_assertions)]
pub mod shaped_conversion_census {
    use std::cell::Cell;

    /// One exact-count snapshot of the debug-build conversion/clone/alloc
    /// counters (thread-local; zeroed via [`reset`]).
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct ShapedConversionCensus {
        /// `to_shaped_value` calls whose receiver was `Terminal` (zero-copy `Str`).
        pub to_shaped_terminal: u64,
        /// … `TransformedTerminal` whose text parsed as JSON (`from_serde` build).
        pub to_shaped_transformed_parsed: u64,
        /// … `TransformedTerminal` wrapped as an arena-interned string.
        pub to_shaped_transformed_wrapped: u64,
        /// … `Shaped` (a plain `Copy` — the cheap arm).
        pub to_shaped_shaped: u64,
        /// … `Alternative` (a recursion hop into the child's content).
        pub to_shaped_alternative: u64,
        /// … `Sequence` (transient `Vec` collect + `alloc_extend`).
        pub to_shaped_sequence: u64,
        /// … `Quantified` (same mechanics as `Sequence`).
        pub to_shaped_quantified: u64,
        /// Total elements converted inside `Sequence`/`Quantified` arms.
        pub to_shaped_sequence_items: u64,
        /// `ParseContent::clone` calls by receiver variant. `Sequence`/
        /// `Quantified` clones are real Vec malloc+memcpy; the others are
        /// pointer/`Copy`-cheap (`TransformedTerminal` clones its `String`).
        pub clone_terminal: u64,
        pub clone_transformed: u64,
        pub clone_shaped: u64,
        pub clone_sequence: u64,
        pub clone_alternative: u64,
        pub clone_quantified: u64,
        /// Total elements across cloned `Sequence`/`Quantified` Vecs.
        pub clone_sequence_items: u64,
        /// `alloc_shaped_values` / `alloc_shaped_pairs` / `alloc_rendered_string`
        /// CALLS (slice granularity; items are in `NodeArena::census`).
        pub arena_value_slices: u64,
        pub arena_pair_slices: u64,
        pub arena_rendered_strings: u64,
    }

    thread_local! {
        static CENSUS: Cell<ShapedConversionCensus> =
            const { Cell::new(ShapedConversionCensus::new()) };
    }

    impl ShapedConversionCensus {
        const fn new() -> Self {
            // `const` twin of `Default::default()` for the const thread_local.
            ShapedConversionCensus {
                to_shaped_terminal: 0,
                to_shaped_transformed_parsed: 0,
                to_shaped_transformed_wrapped: 0,
                to_shaped_shaped: 0,
                to_shaped_alternative: 0,
                to_shaped_sequence: 0,
                to_shaped_quantified: 0,
                to_shaped_sequence_items: 0,
                clone_terminal: 0,
                clone_transformed: 0,
                clone_shaped: 0,
                clone_sequence: 0,
                clone_alternative: 0,
                clone_quantified: 0,
                clone_sequence_items: 0,
                arena_value_slices: 0,
                arena_pair_slices: 0,
                arena_rendered_strings: 0,
            }
        }
    }

    /// Zero every counter on this thread.
    pub fn reset() {
        CENSUS.with(|c| c.set(ShapedConversionCensus::new()));
    }

    /// Read the current counters on this thread.
    pub fn snapshot() -> ShapedConversionCensus {
        CENSUS.with(|c| c.get())
    }

    pub(super) fn record(update: impl FnOnce(&mut ShapedConversionCensus)) {
        CENSUS.with(|c| {
            let mut census = c.get();
            update(&mut census);
            c.set(census);
        });
    }
}

/// Parse content types
///
/// `Clone` is hand-written (below) IDENTICALLY to the former
/// `#[derive(Clone)]` expansion so debug builds can count the clone
/// population per variant (RGX-0078.5.j.4 V1 STEP-0 census); release builds
/// compile to the exact derived body with the counter stripped.
#[derive(Debug, PartialEq, serde::Serialize)]
pub enum ParseContent<'input> {
    Terminal(&'input str),
    TransformedTerminal(String),
    /// The typed structured carrier for return-annotation object/array
    /// literals and property/array access results (RGX-0078.5.i.7
    /// REPRESENTATION, `PGEN-RGX-0078-0104/-0105/-0106`) — an arena-`Copy`
    /// shaped value built directly inside the parse, with no runtime
    /// serialise/parse/serialise roundtrip and no owned `serde_json::Value`
    /// construction. Serializes as `"Json"`, the wire tag of the retired
    /// owned-`Value` variant it replaced, keeping the released typed-AST JSON
    /// carrier byte-identical: same variant tag, same value bytes (the
    /// [`PgenValue`] `Serialize` mirror), no schema bump.
    #[serde(rename = "Json")]
    Shaped(PgenValue<'input>),
    Sequence(Vec<&'input ParseNode<'input>>),
    Alternative(&'input ParseNode<'input>),
    /// The quantifier-kind label is a THIN `&'static &'static str`
    /// (RGX-0078.5.j.4 `-0212` RESULT-CARRIER SLIMMING): the double reference
    /// halves the variant's label footprint (16 → 8 B), which is what shrinks
    /// `ParseContent` 40 → 32 B (this variant is the size-dominant one). A
    /// `u8`/enum kind was refuted — the kind set is OPEN (bounded forms such
    /// as `"0,127"` are emitted as grammar-static literals). serde's blanket
    /// `&T` impl delegates, so the serialized wire bytes are unchanged; the
    /// emitted spelling is the static-promoted literal `&"*"`.
    Quantified(Vec<&'input ParseNode<'input>>, &'static &'static str),
}

impl<'input> Clone for ParseContent<'input> {
    /// Byte-for-byte the `#[derive(Clone)]` semantics: reference variants
    /// copy the reference, `TransformedTerminal` clones its `String`,
    /// `Sequence`/`Quantified` clone their `Vec` of arena references. The
    /// only addition is the debug-build census counter (stripped in release).
    fn clone(&self) -> Self {
        #[cfg(debug_assertions)]
        shaped_conversion_census::record(|c| match self {
            ParseContent::Terminal(_) => c.clone_terminal += 1,
            ParseContent::TransformedTerminal(_) => c.clone_transformed += 1,
            ParseContent::Shaped(_) => c.clone_shaped += 1,
            ParseContent::Sequence(nodes) => {
                c.clone_sequence += 1;
                c.clone_sequence_items += nodes.len() as u64;
            }
            ParseContent::Alternative(_) => c.clone_alternative += 1,
            ParseContent::Quantified(nodes, _) => {
                c.clone_quantified += 1;
                c.clone_sequence_items += nodes.len() as u64;
            }
        });
        match self {
            ParseContent::Terminal(text) => ParseContent::Terminal(text),
            ParseContent::TransformedTerminal(text) => {
                ParseContent::TransformedTerminal(text.clone())
            }
            ParseContent::Shaped(value) => ParseContent::Shaped(*value),
            ParseContent::Sequence(nodes) => ParseContent::Sequence(nodes.clone()),
            ParseContent::Alternative(node) => ParseContent::Alternative(node),
            ParseContent::Quantified(nodes, kind) => {
                ParseContent::Quantified(nodes.clone(), kind)
            }
        }
    }
}

impl<'input> ParseContent<'input> {
    /// Convert any `ParseContent` shape to a `serde_json::Value` without going
    /// through string-encoded intermediates. Used by return-annotation object/array
    /// transforms and property/array access at runtime.
    pub fn to_json_value(&self) -> serde_json::Value {
        match self {
            ParseContent::Terminal(s) => serde_json::Value::String((*s).to_string()),
            ParseContent::TransformedTerminal(s) => {
                // Best-effort: parse if it already encodes a JSON value, otherwise
                // wrap the raw string. Existing scalar `@transform` coercion paths
                // produce TransformedTerminal(numeric-or-bool-text) and rely on
                // wrap-as-string when JSON parsing fails.
                serde_json::from_str::<serde_json::Value>(s)
                    .unwrap_or_else(|_| serde_json::Value::String(s.clone()))
            }
            ParseContent::Shaped(value) => value.to_serde_value(),
            ParseContent::Alternative(node) => node.content.to_json_value(),
            ParseContent::Sequence(nodes) | ParseContent::Quantified(nodes, _) => {
                serde_json::Value::Array(
                    nodes.iter().map(|n| n.content.to_json_value()).collect(),
                )
            }
        }
    }

    /// Convert any `ParseContent` shape to the arena-`Copy` [`PgenValue`]
    /// representation — the [`Self::to_json_value`] twin for the committed-value
    /// migration (RGX-0078.5.i.7 REPRESENTATION, `PGEN-RGX-0078-0105`), mirrored
    /// variant-for-variant so the two carriers serialize byte-identically:
    /// `Terminal` → `Str` (zero-copy, where `to_json_value` allocated a `String`),
    /// `TransformedTerminal` best-effort-parses JSON text with the same
    /// `from_str`-or-wrap-as-string rule, `Sequence`/`Quantified` → `Array`,
    /// `Alternative` recurses, `Shaped` is a plain copy.
    pub fn to_shaped_value(&self, arena: &'input NodeArena<'input>) -> PgenValue<'input> {
        match self {
            ParseContent::Terminal(text) => {
                #[cfg(debug_assertions)]
                shaped_conversion_census::record(|c| c.to_shaped_terminal += 1);
                PgenValue::Str(text)
            }
            ParseContent::TransformedTerminal(text) => {
                match serde_json::from_str::<serde_json::Value>(text) {
                    Ok(value) => {
                        #[cfg(debug_assertions)]
                        shaped_conversion_census::record(|c| {
                            c.to_shaped_transformed_parsed += 1;
                        });
                        PgenValue::from_serde(&value, arena)
                    }
                    Err(_) => {
                        #[cfg(debug_assertions)]
                        shaped_conversion_census::record(|c| {
                            c.to_shaped_transformed_wrapped += 1;
                        });
                        PgenValue::Str(arena.alloc_rendered_string(text.clone()))
                    }
                }
            }
            ParseContent::Shaped(value) => {
                #[cfg(debug_assertions)]
                shaped_conversion_census::record(|c| c.to_shaped_shaped += 1);
                *value
            }
            ParseContent::Alternative(node) => {
                #[cfg(debug_assertions)]
                shaped_conversion_census::record(|c| c.to_shaped_alternative += 1);
                node.content.to_shaped_value(arena)
            }
            ParseContent::Sequence(nodes) | ParseContent::Quantified(nodes, _) => {
                #[cfg(debug_assertions)]
                shaped_conversion_census::record(|c| {
                    if matches!(self, ParseContent::Sequence(_)) {
                        c.to_shaped_sequence += 1;
                    } else {
                        c.to_shaped_quantified += 1;
                    }
                    c.to_shaped_sequence_items += nodes.len() as u64;
                });
                // Materialize BEFORE the arena call: `alloc_extend` drains its
                // iterator while holding the arena's internal borrow, and the
                // per-child conversion may itself allocate from this arena.
                let converted: Vec<PgenValue<'input>> = nodes
                    .iter()
                    .map(|node| node.content.to_shaped_value(arena))
                    .collect();
                PgenValue::Array(arena.alloc_shaped_values(converted))
            }
        }
    }
}

/// Which child of a group the return annotation `$N::K` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupChild {
    /// Child `K`, counted from zero here (`$N::2` is `At(1)`).
    At(usize),
    /// `$N::last`.
    Last,
}

impl<'input> ParseContent<'input> {
    /// `$N::K`, for the generated parsers and for the interpreter (`ENGINE-UNIVERSAL-SERVICES.167`).
    ///
    /// On a repeated group, the list of child `K` of every repetition. On an optional group, child `K` itself, and the
    /// empty list where the group is absent, as `$N` alone gives for an absent group. On a group that stands once,
    /// child `K`. Until `.167` the last two put the text `<not_quantified>` into the tree. A base that is no group of several parts is refused by the lint
    /// (`slice_base`), so the last arm has no grammar behind it.
    pub fn group_child(&self, child: GroupChild) -> ParseContent<'input> {
        let pick = |children: &[&'input ParseNode<'input>]| match child {
            GroupChild::At(index) => children.get(index).copied(),
            GroupChild::Last => children.last().copied(),
        };
        match self {
            ParseContent::Quantified(repetitions, _) => ParseContent::Sequence(
                repetitions
                    .iter()
                    .filter_map(|repetition| match &repetition.content {
                        ParseContent::Sequence(children) => pick(children),
                        _ => None,
                    })
                    .collect(),
            ),
            ParseContent::Sequence(children) => match pick(children) {
                Some(node) => node.content.clone(),
                None => ParseContent::Sequence(Vec::new()),
            },
            _ => ParseContent::Sequence(Vec::new()),
        }
    }
}

/// The committed-result span — a `Copy` 8-byte `{start, end}` byte-offset
/// pair (RGX-0078.5.j.4 `-0212` RESULT-CARRIER SLIMMING; was `Range<usize>`,
/// 16 B). Serializes exactly like serde's `Range` impl (a `{"start","end"}`
/// struct — declaration order IS the wire order) and `Debug`-prints as
/// `start..end`, so neither the typed-AST JSON carrier nor trace output can
/// drift. Offsets are `u32`: the generated parse entry refuses inputs longer
/// than `u32::MAX` bytes up front (one branch per PARSE), so every
/// construction-site cast is provably lossless.
#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    #[inline(always)]
    pub fn new(start: usize, end: usize) -> Self {
        debug_assert!(
            start <= u32::MAX as usize && end <= u32::MAX as usize,
            "Span offsets exceed u32 — the parse-entry input-length guard was bypassed"
        );
        Span {
            start: start as u32,
            end: end as u32,
        }
    }

    /// The span as a `Range<usize>` — the slicing/consumer view.
    #[inline(always)]
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start as usize..self.end as usize
    }
}

impl std::fmt::Debug for Span {
    /// `Range`'s `Debug` shape (`start..end`) so trace/debug output is
    /// byte-identical to the pre-`-0212` carrier.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

/// Parse node — the by-value committed-result carrier at every rule boundary.
///
/// RGX-0078.5.j.4 `-0212` RESULT-CARRIER SLIMMING: 72 → 48 B. `rule_name` is a
/// THIN `&'static &'static str` (8 B; the emitted spelling is the
/// static-promoted literal `&"name"`, the interpreter interns). Chosen over a
/// `u16` id + table: both land at exactly 48 B by alignment, and the thin ref
/// needs no table, no id→name resolution in shared serde/consumer code, and no
/// new state — serde's blanket `&T` impl and `&&str`'s `PartialEq`/`Debug`
/// delegation keep every derived behavior observably identical.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ParseNode<'input> {
    pub rule_name: &'static &'static str,
    pub content: ParseContent<'input>,
    pub span: Span,
}

// RGX-0078.5.j.4 `-0212` — the slimmed carrier layout is load-bearing for the
// measured floor; a regression to a fatter layout must fail the BUILD, not a
// bench run. (Sizes are pointer-width-dependent; pinned on 64-bit targets.)
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(std::mem::size_of::<Span>() == 8);
    assert!(std::mem::size_of::<ParseContent<'static>>() == 32);
    assert!(std::mem::size_of::<ParseNode<'static>>() == 48);
};

/// Memoization entry for a SUCCESSFUL parse.
///
/// PARSE-TERMINATION.6 — the packrat memo is SPLIT by outcome. On real grammars
/// ~81% of `(rule, position)` probes are cached FAILURES (uvm: 21 M of 25.9 M),
/// and a failure carries no information beyond "this rule failed here → backtrack
/// to this position" — which IS the key. So failures live in a lean
/// `FxHashSet<(RuleId, usize)>` (one contiguous table, no value, no allocation),
/// and only SUCCESSES carry a `MemoEntry` (kept inline/unboxed — there are few of
/// them, and a prior experiment confirmed that boxing the fields instead just
/// trades the compact table for millions of tiny heap allocations whose allocator
/// overhead on macOS negates the saving). Memoization behaviour is unchanged —
/// pure storage reshape, zero linearity impact.
#[derive(Debug, Clone)]
pub struct MemoEntry<'input> {
    /// RGX-0078.5.d.4.i — the memoized subtree root stays OWNED, but its
    /// `.5.d.3` deep-clone cost is already gone: the node's CHILDREN are now
    /// arena `&'input` borrows, so a cache-HIT `node.clone()` is a cheap shallow
    /// clone (a `Vec` of `Copy` references), not a recursive deep copy. Keeping
    /// the field owned means the generated `memoized_call` (`Some(node.clone())`
    /// on insert, `node.clone()` on hit) is unchanged.
    pub result: Option<ParseNode<'input>>,
    pub raw_semantic_content: Option<ParseContent<'input>>,
    pub end_pos: usize,
    /// SV-EXH-PROOF.3.3.4.b.6.2.36.4 — the semantic-runtime delta the rule's
    /// body produced (relative to the checkpoint captured at memoization-call
    /// entry). When the cache hit reuses the parse result instead of
    /// re-executing the body, this delta is REPLAYED so the rule's
    /// `@emit_fact` / `@open_scope` / `@close_scope` side effects appear in
    /// the current state — closing the memoization × semantic-store
    /// composition gap pinned by `.b.6.2.36.3`.
    ///
    /// `None` when the parse failed (no delta to replay); `Some(delta)` when
    /// the parse succeeded — even if the delta is empty (no side effects),
    /// the field is `Some(empty_delta)` to keep the type uniform.
    pub semantic_delta: Option<SemanticRuntimeDelta>,
    /// MEMO-STORE-SOUNDNESS.2 — `Some(write_epoch_at_insert)` when the rule
    /// body was STORE-TAINTED (it transitively evaluated ≥1 predicate), else
    /// `None` (pure-structural — valid forever). A tainted entry is replayable
    /// only while the store's write epoch is unchanged: predicates are pure
    /// functions of (position-determined args, store), so an unchanged epoch
    /// means every predicate the body evaluated would answer identically
    /// today. A stale tainted entry is evicted on hit and the caller
    /// re-parses fresh (the `sem_memo_success_*` sound pins).
    pub tainted_at_epoch: Option<u64>,
    /// GRAMMAR-WELLFORMED.H.10.2.2 — the transactional parse-COVERAGE entries
    /// the rule's body pushed (relative to the coverage-stack length captured
    /// at memoization-call entry). The same memoization × transactional-record
    /// composition gap `semantic_delta` closes for the semantic store exists
    /// for the coverage record: a memo HIT reuses the cached parse result
    /// without re-entering the rule body, so the per-rule-entry coverage push
    /// never fires — a subtree first parsed inside a rolled-back speculation
    /// (coverage truncated) and then memo-hit on the committed path ends up
    /// absent from `exercised_rule_names()`, breaking the witness record's
    /// completeness. On a cache hit this delta is replayed (extended onto the
    /// live coverage stack, inside the current speculation, so a later
    /// rollback still truncates it — transactionality preserved).
    ///
    /// ⭐⭐ `ENGINE-UNIVERSAL-SERVICES.22` (e) — THIS IS AN INDEX, NOT A COPY, AND
    /// THAT IS THE WHOLE FIX. It used to be `Option<Vec<u32>>`: the body's
    /// coverage entries were COPIED in here and `extend_from_slice`d back onto
    /// the live stack on every hit. A memo hit does not re-enter the subtree —
    /// that is what a memo is for — so replaying its contents materialised the
    /// shared parse DAG as a TREE, and every level multiplied. Measured on an
    /// `else if` ladder: rule entries LINEAR (+19 295 per arm) while the
    /// coverage stack grew **×4.00 per arm**, reaching 353 005 042 slots at 7
    /// arms; a 2 787-byte corpus file with 10 arms peaked at **13.7 GB RSS in
    /// one second** and never produced a dump, while a bare parse of it takes
    /// 0.108 s. `/usr/bin/sample`: `_platform_memmove` 4302 of 4314 samples.
    ///
    /// Now it is an index into the parser's append-only `coverage_deltas` side
    /// table, and a hit pushes ONE tagged slot. The completeness guarantee
    /// above is unchanged — the marker stands for exactly the entries the copy
    /// used to carry, is truncated by the same `try_parse` rollback, and is
    /// expanded with its multiplicity by the read-back fold. The reported
    /// numbers are byte-identical; only the storage stopped being exponential.
    ///
    /// `None` when coverage recording was disabled at memoization time (the
    /// ordinary-parsing default — no allocation, zero cost) or the parse
    /// failed; `Some(delta_id)` when coverage was enabled and the body
    /// succeeded.
    pub coverage_delta: Option<u32>,
}

/// RGX-0078.5.i.7 (MTB-A) — one committed-derivation TAPE event of the fused
/// graph's match-then-build split (`docs/tasks/RGX-0078.md`, the `-0093`
/// design). `cascade_match_*` functions run today's fused control flow minus
/// ALL value construction, appending the decisions a later `cascade_build_*`
/// pass cannot re-derive from cursor replay alone; the build pass walks the
/// committed tape ONCE, constructing the exact `ParseContent`/`ParseNode`
/// values with a replayed position cursor. Events are POD `Copy` so
/// tournament winner-segment compaction is a `copy_within` + `truncate`
/// (zero allocation), and they never encode absolute tape indices (input
/// positions / counts / branch indices only), so compaction moves are safe.
///
/// Statically elided wherever the build cursor can re-derive the fact:
/// - `OrWinner` only at multi-branch non-byte-switch `Or` sites (a degenerate
///   byte-switch site re-dispatches on the input byte at the replayed cursor,
///   deterministic by construction);
/// - `TokStart`/`TokEnd` only where a terminal's span is dynamic (a layout
///   skip may precede it / its length is regex-matched) — a layout-sensitive
///   grammar's static literals need NO terminal events at all;
/// - `OptPresent` is mandatory at `?` fast-path sites (a static-literal inner
///   produces zero events yet advances the cursor);
/// - boundary call-out VALUES ride the unified tape as tag-0 [`TapeWord`]
///   records in append order (RGX-0078.5.j.4 `-0203`; this enum is the
///   DECODE-result vocabulary the build pass matches on — the tape itself
///   stores packed words).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivEvent {
    /// The committed winner's branch index at a multi-branch tournament site
    /// (placeholder pushed before the attempts, patched once the tournament
    /// concludes).
    OrWinner(usize),
    /// The committed iteration count of a quantified site (placeholder pushed
    /// at loop entry, patched at loop exit; enclosing-failure truncation keeps
    /// it consistent).
    QuantCount(usize),
    /// Presence of a `?` fast-path optional element (placeholder `false`
    /// pushed before the attempt, patched to `true` on success).
    OptPresent(bool),
    /// A dynamic terminal's start position (emitted only where a layout skip
    /// can precede the terminal, so the build cursor cannot derive it).
    TokStart(usize),
    /// A dynamic terminal's end position (emitted where the terminal's length
    /// is not a static literal length, or where a layout skip made the start
    /// dynamic — the literal start is then `end − literal_len`).
    TokEnd(usize),
}

/// RGX-0078.5.j.4 (`-0203` carrier core) — one word of the UNIFIED PACKED
/// derivation tape: the single 8-byte tagged-address carrier that replaces
/// the two-lane `Vec<DerivEvent>` (16 B/event) + `Vec<&ParseNode>` tape.
/// The `-0196` feasibility proof established the losslessness license: both
/// lanes are append-only preorder logs produced and consumed at the same AST
/// sites, so their merge preserves patching, speculation/lookahead suffix
/// truncation, tournament winner compaction, thin-memo segments, and nested
/// orchestrator stack discipline — each as ONE word-range operation instead
/// of two.
///
/// Encoding (the three low bits of the word are the tag; `ParseNode`'s
/// alignment is ≥ 8, so a live node pointer always has them zero):
/// - tag `0b000` — a BOUNDARY record: the aligned `&'input ParseNode`
///   pointer stored unchanged (provenance intact; the only word class that
///   is ever dereferenced, exclusively through [`TapeWord::boundary_node`]'s
///   hard tag check).
/// - tags `1..=6` — the [`DerivEvent`] variants: `OrWinner` / `QuantCount` /
///   `TokStart` / `TokEnd` carry their payload as `value << 3 | tag`
///   (narrow limit `usize::MAX >> 3`); `OptPresent` uses two payload-free
///   tags. Event words are built with `ptr::without_provenance` and are
///   never dereferenced.
/// - tag `0b111` — the WIDE escape: the header word's payload names the
///   variant and ONE following raw `usize` word carries the full payload,
///   so arbitrary `usize` values (including `usize::MAX`) round-trip and
///   the carrier imposes no input/count/index cap.
///
/// PATCHED placeholders (`OrWinner`/`QuantCount`/`OptPresent`) are narrow by
/// construction — a branch index is bounded by its site's branch count, an
/// iteration count by the INPUT LENGTH (every counted iteration advances the
/// cursor at least one byte, so a repetition cannot outnumber the input's
/// bytes), and `OptPresent` is payload-free — so in-place patching
/// (`tape[mark] = word`) is total and never needs the wide escape; only
/// appended `TokStart`/`TokEnd` positions can be wide, and an append chooses
/// 1 or 2 words at push time.
///
/// ⭐ `ENGINE-UNIVERSAL-SERVICES.66` — this used to read *"bounded by the
/// emitted `SAFETY_LIMIT` (10,000)"*. That constant was retired because it
/// silently truncated conforming input, and the narrowness invariant did NOT
/// depend on it: `NARROW_LIMIT` is `usize::MAX >> 3` (2^61 - 1 on a 64-bit
/// host), so an input-length-derived count is narrow by an enormous margin.
/// The invariant now rests on a bound the input itself supplies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TapeWord<'input> {
    word: *const ParseNode<'input>,
    _lifetime: std::marker::PhantomData<&'input ParseNode<'input>>,
}

// SAFETY: a `TapeWord` is semantically either an integer event word (built
// without provenance and never dereferenced) or exactly the
// `&'input ParseNode<'input>` the bound names; its thread-safety is
// therefore exactly that reference's, and these conditional impls preserve
// the parser struct's pre-`-0203` auto-trait surface bit for bit.
unsafe impl<'input> Send for TapeWord<'input> where &'input ParseNode<'input>: Send {}
unsafe impl<'input> Sync for TapeWord<'input> where &'input ParseNode<'input>: Sync {}

impl<'input> TapeWord<'input> {
    const TAG_MASK: usize = 0b111;
    const TAG_BOUNDARY: usize = 0b000;
    const TAG_OR_WINNER: usize = 1;
    const TAG_QUANT_COUNT: usize = 2;
    const TAG_TOK_START: usize = 3;
    const TAG_TOK_END: usize = 4;
    const TAG_OPT_ABSENT: usize = 5;
    const TAG_OPT_PRESENT: usize = 6;
    const TAG_WIDE: usize = 0b111;
    /// The largest payload a single narrow word carries.
    pub const NARROW_LIMIT: usize = usize::MAX >> 3;
    const WIDE_OR_WINNER: usize = 0;
    const WIDE_QUANT_COUNT: usize = 1;
    const WIDE_TOK_START: usize = 2;
    const WIDE_TOK_END: usize = 3;
    /// Not an event: the raw word behind the header is the index of the memo entry whose segment stands here.
    const WIDE_SEGMENT: usize = 4;

    #[inline]
    fn from_bits(bits: usize) -> Self {
        TapeWord {
            word: std::ptr::without_provenance(bits),
            _lifetime: std::marker::PhantomData,
        }
    }

    #[inline]
    fn bits(self) -> usize {
        self.word.addr()
    }

    /// A BOUNDARY word: the aligned arena reference stored unchanged.
    #[inline]
    pub fn boundary(node: &'input ParseNode<'input>) -> Self {
        let word: *const ParseNode<'input> = node;
        debug_assert_eq!(
            word.addr() & Self::TAG_MASK,
            Self::TAG_BOUNDARY,
            "ParseNode alignment no longer clears the tape tag bits"
        );
        TapeWord {
            word,
            _lifetime: std::marker::PhantomData,
        }
    }

    /// The boundary accessor — the carrier's SOLE dereference, hard-gated on
    /// the boundary tag so an event word can never be minted into a
    /// reference (an out-of-shape read is codegen drift, never an input
    /// error).
    #[inline]
    pub fn boundary_node(self) -> &'input ParseNode<'input> {
        assert_eq!(
            self.bits() & Self::TAG_MASK,
            Self::TAG_BOUNDARY,
            "derivation-tape drift: event word read as a boundary record"
        );
        // SAFETY: tag-0 words are constructed exclusively by
        // `TapeWord::boundary` from a live `&'input ParseNode<'input>` whose
        // provenance the stored pointer preserves (event words carry no
        // provenance and are excluded by the tag check above), and the node
        // arena outlives `'input`.
        unsafe { &*self.word }
    }

    #[inline]
    fn narrow_payload(tag: usize, value: usize) -> Self {
        debug_assert!(
            value <= Self::NARROW_LIMIT,
            "derivation-tape drift: patched placeholder payload {value} exceeds the narrow limit"
        );
        Self::from_bits((value << 3) | tag)
    }

    /// Encode a STATICALLY-NARROW event as one word — the placeholder
    /// push/patch form (branch indices, iteration counts, and `OptPresent`
    /// are narrow by construction; see the type doc).
    #[inline]
    pub fn narrow_event(event: DerivEvent) -> Self {
        match event {
            DerivEvent::OrWinner(value) => Self::narrow_payload(Self::TAG_OR_WINNER, value),
            DerivEvent::QuantCount(value) => Self::narrow_payload(Self::TAG_QUANT_COUNT, value),
            DerivEvent::TokStart(value) => Self::narrow_payload(Self::TAG_TOK_START, value),
            DerivEvent::TokEnd(value) => Self::narrow_payload(Self::TAG_TOK_END, value),
            DerivEvent::OptPresent(false) => Self::from_bits(Self::TAG_OPT_ABSENT),
            DerivEvent::OptPresent(true) => Self::from_bits(Self::TAG_OPT_PRESENT),
        }
    }

    #[inline]
    fn push_payload(tape: &mut Vec<TapeWord<'input>>, tag: usize, wide_variant: usize, value: usize) {
        if value <= Self::NARROW_LIMIT {
            tape.push(Self::from_bits((value << 3) | tag));
        } else {
            tape.push(Self::from_bits((wide_variant << 3) | Self::TAG_WIDE));
            tape.push(Self::from_bits(value));
        }
    }

    /// Append an event of ARBITRARY payload — one narrow word, or the wide
    /// header + raw payload word (the lossless escape).
    #[inline]
    pub fn push_event(tape: &mut Vec<TapeWord<'input>>, event: DerivEvent) {
        match event {
            DerivEvent::OrWinner(value) => {
                Self::push_payload(tape, Self::TAG_OR_WINNER, Self::WIDE_OR_WINNER, value)
            }
            DerivEvent::QuantCount(value) => {
                Self::push_payload(tape, Self::TAG_QUANT_COUNT, Self::WIDE_QUANT_COUNT, value)
            }
            DerivEvent::TokStart(value) => {
                Self::push_payload(tape, Self::TAG_TOK_START, Self::WIDE_TOK_START, value)
            }
            DerivEvent::TokEnd(value) => {
                Self::push_payload(tape, Self::TAG_TOK_END, Self::WIDE_TOK_END, value)
            }
            DerivEvent::OptPresent(present) => tape.push(Self::from_bits(if present {
                Self::TAG_OPT_PRESENT
            } else {
                Self::TAG_OPT_ABSENT
            })),
        }
    }

    /// Decode the event starting at `tape[index]`, returning it with the
    /// number of words consumed (1, or 2 for a wide escape). Reading a
    /// boundary word here is codegen drift — loud, never silent.
    #[inline]
    pub fn decode_event(tape: &[TapeWord<'input>], index: usize) -> (DerivEvent, usize) {
        let bits = tape[index].bits();
        let payload = bits >> 3;
        match bits & Self::TAG_MASK {
            Self::TAG_OR_WINNER => (DerivEvent::OrWinner(payload), 1),
            Self::TAG_QUANT_COUNT => (DerivEvent::QuantCount(payload), 1),
            Self::TAG_TOK_START => (DerivEvent::TokStart(payload), 1),
            Self::TAG_TOK_END => (DerivEvent::TokEnd(payload), 1),
            Self::TAG_OPT_ABSENT => (DerivEvent::OptPresent(false), 1),
            Self::TAG_OPT_PRESENT => (DerivEvent::OptPresent(true), 1),
            Self::TAG_WIDE => {
                let value = tape[index + 1].bits();
                let event = match payload {
                    Self::WIDE_OR_WINNER => DerivEvent::OrWinner(value),
                    Self::WIDE_QUANT_COUNT => DerivEvent::QuantCount(value),
                    Self::WIDE_TOK_START => DerivEvent::TokStart(value),
                    Self::WIDE_TOK_END => DerivEvent::TokEnd(value),
                    other => unreachable!(
                        "derivation-tape drift: unknown wide event variant {other}"
                    ),
                };
                (event, 2)
            }
            _ => unreachable!("derivation-tape drift: boundary word read as an event"),
        }
    }

    /// Put a reference to the segment of `entries[index]` on the tape, in place of its words.
    /// A memo entry is added behind the others and never written again (a stale one is followed by a new one), so the index
    /// names the same words until the parse ends.
    #[inline]
    pub fn push_segment_reference(tape: &mut Vec<TapeWord<'input>>, index: u32) {
        tape.push(Self::from_bits((Self::WIDE_SEGMENT << 3) | Self::TAG_WIDE));
        tape.push(Self::from_bits(index as usize));
    }

    /// Put every referenced segment back in its place, from `mark` to the end: the build reads the words that the match
    /// committed. Segments nest as deep as the text does, so they are followed with a stack of their own.
    pub fn resolve_segment_references(
        tape: &mut Vec<TapeWord<'input>>,
        mark: usize,
        entries: &[ThinTapeMemoEntry<'input>],
    ) {
        if Self::next_segment_reference(tape, mark).1.is_none() {
            return;
        }
        let matched = tape.split_off(mark);
        let mut open: Vec<(&[TapeWord<'input>], usize)> = vec![(matched.as_slice(), 0)];
        while let Some((words, at)) = open.last_mut() {
            let words = *words;
            let (end, reference) = Self::next_segment_reference(words, *at);
            tape.extend_from_slice(&words[*at..end]);
            let Some(index) = reference else {
                open.pop();
                continue;
            };
            *at = end + 2;
            match &entries[index].outcome {
                Some((_, segment)) => open.push((segment.as_slice(), 0)),
                None => unreachable!("derivation-tape drift: a reference to a memoized failure"),
            }
        }
    }

    /// The first reference at or behind `from`: its place and the entry it names, or the end of the words and `None`.
    fn next_segment_reference(words: &[TapeWord<'input>], from: usize) -> (usize, Option<usize>) {
        let mut at = from;
        while let Some(word) = words.get(at) {
            if word.bits() & Self::TAG_MASK != Self::TAG_WIDE {
                at += 1;
            } else if word.bits() >> 3 == Self::WIDE_SEGMENT {
                return (at, Some(words[at + 1].bits()));
            } else {
                at += 2;
            }
        }
        (at, None)
    }
}

/// A memoized segment of at least this many words is not copied for the rule above it: it stays in its memo entry, and the
/// tape holds a reference of two words. Every level of nesting copied the whole of what it held before, so the memory of a
/// parse grew with the square of the depth. Below this length the copy is the cheaper of the two.
pub const SEGMENT_BY_REFERENCE_WORDS: usize = 64;

/// RGX-0078.5.i.7 (D2-B + MTB-B) / RGX-0078.5.i.14 (C3) / RGX-0078.5.j.4
/// (`-0203` carrier core) — one entry of the fused cascade graph's THIN memo:
/// the ⛔ session-#49 bound's carrier for CYCLE-PARTICIPATING fused rules
/// (`CascadeEmissionPlan::thin_memo`), which must never lose memo protection.
/// The payload is a committed derivation SEGMENT over the UNIFIED packed tape
/// — ONE contiguous [`TapeWord`] slice (events and boundary records
/// interleaved in append order). Lineage (each step an additive transient
/// migration completed once no regenerated artifact referenced the old type):
/// the eager value-carrying `ThinMemoEntry` → the `Vec`-backed
/// `ThinDerivMemoEntry` (retired by C3) → the two-segment inline-small
/// `ThinDerivSegMemoEntry` (retired by `-0203` when the two tape lanes merged).
///
/// A valid HIT splices the cached `(end, tape-segment)` onto the live tape
/// with one `extend_from_slice`, or a reference to it when it is long
/// ([`SEGMENT_BY_REFERENCE_WORDS`]), and jumps the position; the build pass
/// constructs the value ONCE from the spliced words — so a memoized
/// sub-derivation on a DOOMED path is truncated un-built. Tape records are
/// tape-index-free (input positions / counts / branch indices / arena
/// pointers only), so a segment is position-independent within the tape; the
/// memo key pins the input position, so the absolute input positions inside
/// the segment replay exactly. Boundary words carry arena refs (`Copy`),
/// alive for the whole parse — the eager entry's shallow-replay economics.
///
/// Unlike [`MemoEntry`], a thin entry carries NO semantic/coverage delta —
/// replay is `position = end` plus the tape splice (or the cached failure)
/// and nothing else, so an entry is cached ONLY when splice-replay is
/// provably equivalent to re-execution. The entry's `stamp` carries the
/// protocol memo's own taint classes, measured across the body with three
/// engine counters (the store write epoch — monotone, bumped by EVERY
/// delta-visible mutation — the deferred-obligation count — the one
/// deliberately epoch-blind mutation — and the predicate-evaluation counter,
/// the store's only read path into parsing):
///
/// - **PURE** (`stamp: None`) — the body neither read a predicate nor mutated
///   the store: its outcome is a function of (input, position) alone, and a
///   replay skips nothing, so it is valid at ANY later store state — exactly
///   the protocol's untainted-entry license. (The first thin-memo emission
///   validated every entry against the global "store unchanged since insert"
///   pair instead; measured on the 8-pattern bench that evicted the whole
///   spine's entries on every capture fact write and REGRESSED the two
///   fact-writing patterns +3.4/+15.4% — the per-entry class is the fix.)
/// - **STORE-READ** (`stamp: Some((write_epoch, deferred_len))`) — the body
///   evaluated ≥1 predicate but mutated nothing: replayable only while both
///   stamps are unchanged (predicates are pure functions of position + store,
///   the MEMO-STORE-SOUNDNESS.2 license); evicted and re-executed otherwise.
/// - **STORE-MUTATING** — the body changed the epoch or enqueued an
///   obligation: NOT cached at all. A splice-only replay would skip the
///   mutation the protocol memo re-applies from its stored delta, so every
///   re-probe honestly re-executes (deterministic ⇒ same outcome + same
///   effects).
///
/// INLINE-SMALL SEGMENT (the C3 economics carried over): the inline capacity
/// of 6 words (48 B) covers the census common segment (one placeholder +
/// 0–2 events + 0–1 boundary); a longer segment spills to the heap exactly
/// as before — same worst case, cheaper common case — and the per-success
/// copy is ONE `SmallVec::from_slice` memcpy instead of the two-lane form's
/// two ([`TapeWord`] is `Copy` POD, so the copy is a plain memcpy and a hit
/// still splices via `extend_from_slice`).
#[derive(Debug, Clone)]
pub struct ThinTapeMemoEntry<'input> {
    /// `None` = PURE (valid forever); `Some((write_epoch, deferred_len))` =
    /// STORE-READ, both captured at body entry and validated at replay.
    pub stamp: Option<(u64, usize)>,
    /// `Some((end_pos, tape_segment))` for a successful match; `None` for a
    /// cached failure, replayed as a backtrack at the probe key's position.
    pub outcome: Option<(usize, smallvec::SmallVec<[TapeWord<'input>; 6]>)>,
}

/// (`-0205` direct-index carrier) — the thin memo's ROW TABLE: a
/// generation-stamped `(thin_rule_row × position)` slot array replacing the
/// `FxHashMap<(RuleId, usize), ThinTapeMemoEntry>` CONTAINER (the entry type
/// and its stamp/taint doctrine are untouched; entries live in a per-parser
/// dense `Vec` and a slot holds the entry's index).
///
/// Slot word encoding: `(gen as u64) << 32 | (idx + 1)` — `0` = never
/// written. A slot is live only when its high word equals the CURRENT
/// generation, so [`Self::begin`] invalidates every previous parse's slots
/// with ONE counter bump instead of an `O(rules × positions)` clear — the
/// design fork's naive per-parse zeroed array was refused precisely because
/// its alloc+memset is an ADDED fixed cost on the sub-1 µs corpus band.
/// On u32 generation wrap (once per 2³² parses per thread) the table is
/// hard-cleared and the generation restarts at 1.
///
/// The table itself is POSITION-KEYED PER PARSE but its STORAGE is recycled
/// across parses through a thread-local (see [`ThinMemoScratchLease`]);
/// `begin` grows it to the current parse's `rows × (input_len + 1)` need
/// (`resize` zeroes only the new tail — old slots die by generation
/// mismatch).
#[derive(Debug, Default)]
pub struct ThinMemoScratch {
    slots: Vec<u64>,
    generation: u32,
    /// `ENGINE-UNIVERSAL-SERVICES.67`(c)(i) — the OCCUPANCY census, armed once
    /// per parse from `PGEN_REPORT_PARSE_FOOTPRINT` and off otherwise.
    ///
    /// ⛔ **WHY IT EXISTS.** `.67`(b) leg 4 measured this table at
    /// `THIN_RULE_COUNT × (len + 1)` slots — **872 bytes per input byte** on
    /// SystemVerilog, 10.4 %–44.6 % of near-peak live bytes, and still resident
    /// after the parse returns because [`ThinMemoScratchLease`] recycles it. That
    /// is a COST, and it is not yet a defect: a dense direct-address memo is what
    /// makes the fused-cascade path fast, and replacing it with a sparse
    /// structure only pays if most of those slots are never written. **How many
    /// are written was not instrumented, so the question could not be answered.**
    /// These four counters answer exactly it and nothing else.
    ///
    /// ⛔ **AND THE NORTH STAR FORBIDS PAYING FOR THEM.** Peak speed is
    /// non-negotiable and a cost is REJECTED rather than traded, so the census is
    /// ARMED, not always-on: disarmed, [`store`](Self::store) and
    /// [`clear`](Self::clear) gain one load of a `bool` field that is constant
    /// for the whole parse and one perfectly-predicted branch, and
    /// [`lookup`](Self::lookup) — the hotter of the three — is **not touched at
    /// all**.
    census_armed: bool,
    /// Slots this parse ASKED for (`thin_rule_count × (input_len + 1)`), which is
    /// the occupancy DENOMINATOR. It is not the same as `slots.len()`: the table
    /// is recycled across parses and never shrinks, so a small file after a large
    /// one sees a capacity far larger than its own need. Reporting the wrong one
    /// would understate occupancy by an arbitrary factor.
    need_slots: usize,
    /// Slots whose stored generation did not already match the current one when
    /// [`store`](Self::store) wrote them. ⚠️ **Exact only when
    /// `clear_calls == 0`, and an UPPER BOUND otherwise** — [`clear`](Self::clear)
    /// zeroes a slot, so a cleared-then-restored slot is counted twice. Both
    /// numbers are reported so the reader can tell which case they are in rather
    /// than being told to assume the flattering one.
    distinct_slots: usize,
    store_calls: u64,
    clear_calls: u64,
}

/// The occupancy census [`ThinMemoScratch`] collects (`ENGINE-UNIVERSAL-SERVICES.67`(c)(i)).
/// `armed == false` means NOT MEASURED — never zero occupancy.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ThinMemoScratchStats {
    pub armed: bool,
    /// `slots.len()` — the RECYCLED table's capacity, which may exceed `need_slots`.
    pub capacity_slots: usize,
    /// This parse's own `thin_rule_count × (input_len + 1)` — the occupancy denominator.
    pub need_slots: usize,
    /// See [`ThinMemoScratch::distinct_slots`]: exact iff `clear_calls == 0`.
    pub distinct_slots_written: usize,
    pub store_calls: u64,
    pub clear_calls: u64,
}

impl ThinMemoScratchStats {
    /// Written slots over the slots this parse asked for, or `None` when the
    /// census was not armed or the parse asked for nothing.
    pub fn occupancy(&self) -> Option<f64> {
        if !self.armed || self.need_slots == 0 {
            return None;
        }
        Some(self.distinct_slots_written as f64 / self.need_slots as f64)
    }
}

/// Read the thread's recycled scratch census **after a parse has returned**.
///
/// ⛔ **AFTER, and that is not a convenience — it is the only moment it works.**
/// A live parser holds the scratch through a [`ThinMemoScratchLease`], so while
/// the parse is running the thread-local is EMPTY and this returns `None`. The
/// lease's `Drop` puts the table back, counters and all, which is the same
/// recycling `.67`(b) leg 4 measured as ~872 bytes per input byte still resident
/// after the call returns. ⇒ a caller reads this immediately after the parse
/// function returns, on the SAME thread it ran on.
pub fn thin_memo_scratch_stats() -> Option<ThinMemoScratchStats> {
    THIN_MEMO_SCRATCH.with(|cell| {
        let held = cell.take();
        let out = held.as_ref().map(ThinMemoScratch::stats);
        cell.set(held);
        out
    })
}

impl ThinMemoScratch {
    /// Open a new parse: invalidate every prior slot (generation bump) and
    /// ensure capacity for `need = thin_rule_count * (input_len + 1)` slots.
    pub fn begin(&mut self, need: usize) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            // u32 generation wrap: hard-clear once, restart at 1 so the
            // never-written encoding (0) stays unambiguous.
            self.slots.iter_mut().for_each(|slot| *slot = 0);
            self.generation = 1;
        }
        if self.slots.len() < need {
            self.slots.resize(need, 0);
        }
        // `ENGINE-UNIVERSAL-SERVICES.67`(c)(i): once per parse, not per slot. The
        // counters reset here rather than in `Drop` so a recycled table reports
        // THIS parse and not the sum of every parse the thread has run.
        self.census_armed = report_parse_footprint_enabled();
        self.need_slots = need;
        self.distinct_slots = 0;
        self.store_calls = 0;
        self.clear_calls = 0;
    }

    /// The occupancy census for the parse that just ran
    /// (`ENGINE-UNIVERSAL-SERVICES.67`(c)(i)).
    pub fn stats(&self) -> ThinMemoScratchStats {
        ThinMemoScratchStats {
            armed: self.census_armed,
            capacity_slots: self.slots.len(),
            need_slots: self.need_slots,
            distinct_slots_written: self.distinct_slots,
            store_calls: self.store_calls,
            clear_calls: self.clear_calls,
        }
    }

    /// Current-generation entry index at `slot`, if one was stored this parse.
    #[inline]
    pub fn lookup(&self, slot: usize) -> Option<u32> {
        let word = self.slots[slot];
        if (word >> 32) as u32 == self.generation {
            Some((word as u32) - 1)
        } else {
            None
        }
    }

    /// Store `idx` at `slot` for the current generation.
    #[inline]
    pub fn store(&mut self, slot: usize, idx: u32) {
        // `ENGINE-UNIVERSAL-SERVICES.67`(c)(i) — occupancy. Disarmed this is one
        // load of a parse-constant `bool` and one predicted branch; the slot read
        // inside is the same cache line the store below writes, so armed it costs
        // no extra miss either.
        if self.census_armed {
            self.store_calls += 1;
            if (self.slots[slot] >> 32) as u32 != self.generation {
                self.distinct_slots += 1;
            }
        }
        self.slots[slot] = (u64::from(self.generation) << 32) | u64::from(idx + 1);
    }

    /// Evict a stale entry's slot (the `remove` analogue; the dense entry
    /// itself stays as bounded garbage, superseded on re-insert).
    #[inline]
    pub fn clear(&mut self, slot: usize) {
        // Counted because it is what makes `distinct_slots` an upper bound rather
        // than an exact count — a cleared slot re-stored is counted twice.
        if self.census_armed {
            self.clear_calls += 1;
        }
        self.slots[slot] = 0;
    }
}

#[cfg(test)]
mod thin_memo_scratch_census_tests {
    use super::*;

    /// Arm the census directly instead of through the environment: the env read
    /// is `OnceLock`-cached process-wide, so a test that set the variable would
    /// leak into every other test in the binary and would be order-dependent.
    fn armed(need: usize) -> ThinMemoScratch {
        let mut scratch = ThinMemoScratch::default();
        scratch.begin(need);
        scratch.census_armed = true;
        scratch
    }

    /// ⛔ `None`, never `Some(0.0)`. A disarmed census and a table nothing wrote
    /// are different facts, and reporting the second for the first is exactly the
    /// confusion `NodeArenaFootprint::owned` is an `Option` to prevent.
    #[test]
    fn disarmed_reports_not_measured_rather_than_zero() {
        let mut scratch = ThinMemoScratch::default();
        scratch.begin(64);
        scratch.census_armed = false;
        scratch.store(3, 7);
        let stats = scratch.stats();
        assert!(!stats.armed);
        assert_eq!(stats.occupancy(), None, "disarmed must be NOT MEASURED, not 0 %");
    }

    #[test]
    fn distinct_counts_a_slot_once_however_often_it_is_restored() {
        let mut scratch = armed(1000);
        scratch.store(0, 1);
        scratch.store(0, 2);
        scratch.store(0, 3);
        scratch.store(5, 1);
        let stats = scratch.stats();
        assert_eq!(stats.store_calls, 4);
        assert_eq!(stats.distinct_slots_written, 2, "two slots touched, not four stores");
        assert_eq!(stats.need_slots, 1000);
        assert_eq!(stats.occupancy(), Some(2.0 / 1000.0));
    }

    /// The one case where the number is an UPPER bound, pinned so the caveat in
    /// the doc comment cannot quietly stop being true.
    #[test]
    fn a_cleared_slot_restored_is_double_counted_and_clear_calls_says_so() {
        let mut scratch = armed(100);
        scratch.store(9, 1);
        scratch.clear(9);
        scratch.store(9, 2);
        let stats = scratch.stats();
        assert_eq!(stats.clear_calls, 1, "the reader's signal that distinct is a bound");
        assert_eq!(stats.distinct_slots_written, 2, "the same slot, counted twice");
    }

    /// The table is RECYCLED across parses and never shrinks, so a census that did
    /// not reset would report the sum of every parse the thread ever ran, and a
    /// denominator taken from `slots.len()` would understate occupancy by however
    /// much larger the previous file was.
    #[test]
    fn begin_reports_this_parse_not_the_thread_s_history() {
        let mut scratch = armed(4096);
        for slot in 0..100 {
            scratch.store(slot, 1);
        }
        assert_eq!(scratch.stats().distinct_slots_written, 100);

        scratch.begin(16);
        scratch.census_armed = true;
        scratch.store(1, 1);
        let stats = scratch.stats();
        assert_eq!(stats.distinct_slots_written, 1, "counters reset per parse");
        assert_eq!(stats.store_calls, 1);
        assert_eq!(stats.need_slots, 16, "the DENOMINATOR is this parse's need");
        assert_eq!(stats.capacity_slots, 4096, "... while the recycled table stays large");
        assert_eq!(stats.occupancy(), Some(1.0 / 16.0));
    }

    /// A generation bump must not make previously-written slots look fresh in the
    /// SLOT SENSE while also not making them look occupied in the CENSUS sense.
    #[test]
    fn a_second_parse_rewriting_the_same_slots_counts_them_again() {
        let mut scratch = armed(32);
        scratch.store(7, 1);
        assert_eq!(scratch.stats().distinct_slots_written, 1);
        scratch.begin(32);
        scratch.census_armed = true;
        scratch.store(7, 1);
        assert_eq!(
            scratch.stats().distinct_slots_written,
            1,
            "the slot is stale by generation, so this parse wrote it for the first time"
        );
    }

    /// The accessor works only AFTER the lease is dropped, which is the whole
    /// contract of `thin_memo_scratch_stats`. Pinned because a caller reading it
    /// while a parser is alive gets `None` and could read that as "no census".
    #[test]
    fn stats_are_unreadable_while_a_lease_holds_the_scratch() {
        let lease = ThinMemoScratchLease::take();
        assert!(
            thin_memo_scratch_stats().is_none(),
            "a live lease holds the table, so the thread-local is empty"
        );
        drop(lease);
        assert!(
            thin_memo_scratch_stats().is_some(),
            "the lease's Drop puts it back — which is also why it stays resident"
        );
    }
}

std::thread_local! {
    /// The per-thread recycled thin-memo row table (see
    /// [`ThinMemoScratchLease`]). `Cell<Option<…>>` so take/put are plain
    /// moves with no borrow-state.
    static THIN_MEMO_SCRATCH: std::cell::Cell<Option<ThinMemoScratch>> =
        const { std::cell::Cell::new(None) };
}

/// RAII lease on the thread's recycled [`ThinMemoScratch`]. Generated
/// parsers hold one as a FIELD: taking the lease at construction and
/// returning the scratch when the parser drops (any exit path — success,
/// error, unwind) without an `impl Drop` on the parser struct itself. If two
/// parsers are alive on one thread the second simply takes a fresh scratch
/// (correct, merely unshared); on return, last-drop wins the thread slot —
/// the steady state is one warm table per thread either way.
#[derive(Debug, Default)]
pub struct ThinMemoScratchLease {
    inner: ThinMemoScratch,
}

impl ThinMemoScratchLease {
    /// Take the thread's scratch (or a fresh default on the cold path).
    pub fn take() -> Self {
        Self {
            inner: THIN_MEMO_SCRATCH.with(|cell| cell.take()).unwrap_or_default(),
        }
    }
}

impl Drop for ThinMemoScratchLease {
    fn drop(&mut self) {
        THIN_MEMO_SCRATCH.with(|cell| {
            cell.set(Some(std::mem::take(&mut self.inner)));
        });
    }
}

impl std::ops::Deref for ThinMemoScratchLease {
    type Target = ThinMemoScratch;
    fn deref(&self) -> &ThinMemoScratch {
        &self.inner
    }
}

impl std::ops::DerefMut for ThinMemoScratchLease {
    fn deref_mut(&mut self) -> &mut ThinMemoScratch {
        &mut self.inner
    }
}

/// Rule ID type for memoization
pub type RuleId = u16;

/// Recursion cycle types
#[derive(Debug, Clone, PartialEq)]
pub enum CycleType {
    None,
    Infinite,
    LeftRecursive,
    MutualRecursive { depth: usize, rules: Vec<&'static str> },
}

/// Recursion guard
#[derive(Debug, Clone)]
pub struct RecursionGuard {
    /// The active parse stack, oldest frame first: `(rule_name, position)`.
    /// The legacy name-scan cycle check keys on this, and the emitted
    /// protocol call sites that read a frame's rule name (the protocol
    /// `try_parse` rollback label and the debug stack-path log) read
    /// `entry.0` here — so its 2-tuple shape is kept byte-compatible with
    /// every on-disk artifact (RGX-0078.5.i.14/C1: the id lives in the
    /// parallel stack below, not by widening this frame). RGX-0078.5.j.4
    /// (`-0200`): generated BARE fused frames no longer push here — their
    /// name readers (`create_contextual_error`, the bare rollback label)
    /// reconstruct names from `rule_id_stack` through the parser's own
    /// `RULE_NAMES` bijection instead.
    pub parse_stack: Vec<(&'static str, usize)>,
    /// RGX-0078.5.i.14 (C1) — a dense parallel `(RuleId, position)` stack.
    /// [`Self::check_cycle_id`] scans THIS instead of the name stack,
    /// replacing the per-frame `&'static str` content (length + `memcmp`)
    /// compare with a single `RuleId` integer compare, and it is
    /// self-contained (position travels with the id) so the hot scan never
    /// touches the wider name frames. A legacy name-scan parser fills the id
    /// slot with a `RuleId::MAX` placeholder it never reads.
    ///
    /// RGX-0078.5.j.4 (`-0200`) — this is the COMPLETE representation for a
    /// generated BARE fused frame: [`Self::enter_id_bare`]/[`Self::exit_bare`]
    /// maintain ONLY this stack (the parser reconstructs a name through its
    /// own `RULE_NAMES` bijection when an error/diagnostic path needs one),
    /// so during a bare parse this stack can be DEEPER than `parse_stack`.
    /// The paired methods (`enter`, `enter_id`, `exit`, `truncate_stack`)
    /// keep the two stacks in lockstep wherever bare frames are not used —
    /// i.e., in every protocol/legacy parse the lockstep invariant holds
    /// unchanged.
    pub rule_id_stack: Vec<(RuleId, usize)>,
    /// Every frame pushed so far began where the frame below it did or later. A rule enters its children at or after its
    /// own start, so this holds in every parse seen; it is checked at each push, not assumed, because
    /// [`Self::check_cycle_id`] stops early by it and reads the whole stack without it.
    starts_in_order: bool,
    pub max_depth: usize,
    pub cycle_cache: HashMap<(String, usize), CycleType>,
    /// SV-CORPUS-GRAD.3.12 — the STACK INDEX of the frame that caused the most recent blocking
    /// cycle verdict (`Infinite` / `LeftRecursive`); `usize::MAX` when the last check did not
    /// block. Written only on the already-failing paths of [`Self::check_cycle`] /
    /// [`Self::check_cycle_id`], so the hot `CycleType::None` return is untouched.
    ///
    /// Why an index rather than a flag: a guard rejection is a fact about the live parse stack, so
    /// an outcome computed under one is not a function of the memo key `(rule, position)`. But it
    /// is only the frames OUTSIDE the memoized rule's own subtree that make it so — a block whose
    /// blocking frame is the memoized rule itself, or one of its own descendants, is re-created
    /// identically by every replay of that body and is therefore harmless. Both scans return on
    /// the FIRST (oldest, shallowest) match, so this index is exactly the floor a caller needs to
    /// compare against its own frame depth. See `memoized_call`'s taint gate.
    pub last_block_frame: usize,
    /// `ENGINE-UNIVERSAL-SERVICES.85` — the stack ADDRESS below which this
    /// thread's spendable budget is gone, or `0` before the first probe has
    /// learned this thread's extent.
    ///
    /// ⛔⛔ **WHY AN ADDRESS AND NOT A DEPTH — THE DEFECT THIS REPLACES.** The
    /// ceiling used to be reached by PREDICTION: the probe priced a stride of
    /// `affordable / STACK_HEADROOM_STRIDE_DIVISOR` frames from the RUNNING
    /// AVERAGE `used / depth`, and nothing re-checked the real stack until that
    /// many frames later. A prediction can be wrong in the fatal direction, and
    /// it is: crossing the whole remaining budget inside ONE stride needs only
    /// that the frames actually pushed cost `STACK_HEADROOM_STRIDE_DIVISOR`
    /// times the average that priced them. Measured (`.85`, untraced builds):
    /// nested assignment patterns travel **244.8 frames** past the budget before
    /// the guard is consulted again where nested parens travel **0.6**, on
    /// averages 1.05x apart — and 244.8 frames is 90.6 % of the entire headroom
    /// reserve, with deeper inputs running off the end of the reservation into
    /// the guard page (`rc 134`; a 2 344-byte file at the shipped default in a
    /// debug build, 15 400 bytes in release).
    ///
    /// ⭐ Testing the stack POINTER instead makes the bound an OBSERVATION. The
    /// overshoot past the budget is then at most ONE frame rather than one
    /// stride, and the per-frame cost — average, marginal or otherwise — leaves
    /// the safety argument entirely. `approximate_stack_pointer` is the address
    /// of a local, so this costs a compare on a path that already walks the whole
    /// live stack on every entry (`.68`).
    stack_floor: usize,
    /// `ENGINE-UNIVERSAL-SERVICES.65` — the frame depth at which the recursion
    /// ceiling most recently FIRED, i.e. the depth the host stack could not
    /// carry past. `0` until it fires.
    ///
    /// The ceiling is no longer a compiled-in number, so a rejection cannot
    /// report one. `.61`(a)'s requirement — that the number a rejection reports
    /// and the number that produced it cannot drift apart — is met more
    /// strictly than before: the diagnostic reads the depth the guard actually
    /// stopped at, from the guard that stopped it.
    pub last_ceiling_depth: usize,
    /// `ENGINE-UNIVERSAL-SERVICES.164` — where in the text the host's stack was spent, `None` until it is. From then on
    /// this parse has no answer of its own. A rule refused for lack of stack is no rule that does not match: a negative
    /// lookahead over it would hold, and another alternative would win. So every later entry is refused at once, and the
    /// parse ends with this place as its diagnostic.
    pub ceiling_position: Option<usize>,
    /// `ENGINE-UNIVERSAL-SERVICES.178` — the deepest frame depth at which the match sampled the stack. A build that runs out
    /// reports it: a build has no frames of the guard's own, and it descends as deep as the match that recorded it.
    deepest_sampled_depth: usize,
}

/// `ENGINE-UNIVERSAL-SERVICES.65` — the share of a dedicated parse thread's
/// reservation the depth probe refuses to spend, as a divisor of the whole.
///
/// This is an implementation margin, NOT an acceptance bound: it exists because
/// the probe samples the stack at intervals rather than at every frame, so the
/// reserve has to absorb the frames between the last sample and the true edge,
/// plus the unwind that carries the rejection back out. Sizing it as a fraction
/// of the reservation rather than as a byte count keeps it correct when the
/// reservation changes.
///
/// ⭐ `ENGINE-UNIVERSAL-SERVICES.79` — `pub(crate)` so the first-sample law can be
/// checked against the REAL divisor. `.78` established that a test asserting
/// `budget == reservation - reservation / 16` puts a second copy of this constant
/// in the tests; reading the constant itself is how that is avoided without
/// leaving the property unchecked.
pub(crate) const STACK_HEADROOM_RESERVE_DIVISOR: usize = 16;

/// `ENGINE-UNIVERSAL-SERVICES.65` — the probe advances by at most this fraction
/// of the frames the measured headroom can still afford.
///
/// Advancing by the whole affordable count would leave the next sample AT the
/// edge; advancing by a quarter tolerates the per-frame cost quadrupling
/// between samples and still costs only a logarithmic number of samples
/// (each advance spends a quarter of the remaining headroom, so the sample
/// count is `log(capacity)` base 4/3 — tens of samples for a 256 MiB stack, on
/// a `#[cold]` path).
const STACK_HEADROOM_STRIDE_DIVISOR: usize = 4;

impl RecursionGuard {
    /// `ENGINE-UNIVERSAL-SERVICES.79` — `max_depth` is the depth the CALLER asks
    /// to be sampled at; the depth this guard really samples at is that request
    /// scaled to the reservation the process resolved
    /// ([`crate::dedicated_parse_stack::first_stack_sample_depth`]).
    ///
    /// ⛔ **WHY THE SCALING HAPPENS HERE AND NOT IN THE GENERATOR.** The request
    /// is a compiled-in `4096usize` inside all eleven generated artifacts, so
    /// making the generator emit a reservation-aware number would mean
    /// regenerating every parser — CODEGEN churn, a digest-keyed
    /// `SV-CONTRACT-CURRENCY` move and eleven changed artifacts, for a value that
    /// is not knowable until the process starts anyway. The engine owns the guard;
    /// the guard can honour the law with **zero generated bytes**, which is the
    /// same reasoning `.69`(d) used to land its instrument.
    ///
    /// At the default reservation the scale factor is exactly 1, so every parse on
    /// the shipped default path samples at precisely the depth it did before.
    pub fn new(max_depth: usize) -> Self {
        Self {
            parse_stack: Vec::new(),
            rule_id_stack: Vec::new(),
            starts_in_order: true,
            max_depth: crate::dedicated_parse_stack::first_stack_sample_depth(max_depth),
            cycle_cache: HashMap::new(),
            last_block_frame: usize::MAX,
            last_ceiling_depth: 0,
            ceiling_position: None,
            deepest_sampled_depth: 0,
            stack_floor: 0,
        }
    }

    /// The depth test of a rule entry has struck: either the sample point moves out, or the stack is spent, once and for
    /// the whole parse (`ceiling_position`). The sample depth becomes 0 then, so every later entry comes here, at any
    /// depth, and the way back costs one refusal for each alternative left and no second descent.
    #[cold]
    #[inline(never)]
    fn at_the_sample_depth(&mut self, depth: usize, position: usize) -> CycleType {
        if self.ceiling_position.is_none() {
            if self.extend_depth_probe(depth) {
                return CycleType::None;
            }
            self.last_ceiling_depth = depth;
            self.ceiling_position = Some(position);
            self.max_depth = 0;
            let rules = self.parse_stack.iter().map(|(rule, _)| *rule).collect();
            return CycleType::MutualRecursive { depth, rules };
        }
        CycleType::MutualRecursive { depth: self.last_ceiling_depth, rules: Vec::new() }
    }

    /// `ENGINE-UNIVERSAL-SERVICES.178` — the build that follows a match spends the stack the match was allowed, and no
    /// more. Called at the entry of every `cascade_build_*`: below the floor the build unwinds to its orchestrator
    /// ([`build_within_the_stack`]), which ends the parse with the diagnostic of `.164`. One compare. The floor is `0`
    /// (unknown) until the match has sampled the stack, and a match that never came near the first sample leaves a build
    /// far from the end of the stack.
    ///
    /// ⛔ Why the build needs it: it recurses once per level of the derivation, after the match, on the same thread. For
    /// VHDL a level of the build costs a little more stack than a level of the match, so a text the match just accepted
    /// (151,599 nested parentheses on a 384 MiB stack) ended the process in the build (`.178`).
    /// `ENGINE-UNIVERSAL-SERVICES.178` — can a build of this parse reach the floor? Not before the match has sampled the stack:
    /// until then the floor is unknown (`0`) and no build is deeper than the match that recorded it.
    #[inline(always)]
    pub fn build_may_run_out(&self) -> bool {
        self.stack_floor != 0
    }

    #[inline(always)]
    pub fn build_may_descend(&self) {
        if self.stack_floor_breached() {
            self.build_stops_here();
        }
    }

    #[cold]
    #[inline(never)]
    fn build_stops_here(&self) -> ! {
        use crate::dedicated_parse_stack::{record_stack_probe_refusal, StackProbeObservation, StackProbeRefusal};
        if let Some((base, reservation)) = crate::dedicated_parse_stack::current_parse_stack_extent() {
            let used = base.saturating_sub(crate::dedicated_parse_stack::approximate_stack_pointer());
            record_stack_probe_refusal(StackProbeObservation {
                cause: StackProbeRefusal::BudgetExhausted,
                depth: self.deepest_sampled_depth.max(self.rule_id_stack.len()),
                used_bytes: used,
                reservation_bytes: reservation,
                budget_bytes: reservation - reservation / STACK_HEADROOM_RESERVE_DIVISOR,
                // A build frame is no parser frame: the build's cost per frame is not measured.
                bytes_per_frame: 0,
            });
        }
        std::panic::resume_unwind(Box::new(BuildStackSpent))
    }

    /// `ENGINE-UNIVERSAL-SERVICES.178` — a build ran out of stack at `position`: the stack is spent for the whole parse, as
    /// when a rule entry finds it spent ([`Self::at_the_sample_depth`]). Returns the depth the diagnostic names.
    #[cold]
    #[inline(never)]
    pub fn spent_in_a_build(&mut self, position: usize) -> usize {
        if self.ceiling_position.is_none() {
            self.last_ceiling_depth = self.deepest_sampled_depth.max(self.rule_id_stack.len());
            self.ceiling_position = Some(position);
            self.max_depth = 0;
        }
        self.last_ceiling_depth
    }

    /// `ENGINE-UNIVERSAL-SERVICES.85` — has this parse spent its stack budget?
    ///
    /// ⛔ `0` means NOT YET KNOWN, never "the floor is address zero": the extent
    /// is learned on the parse thread by the first probe, and before that the
    /// depth trigger alone governs — which is safe, because the first sample is
    /// reached long before any budget is at risk.
    #[inline]
    fn stack_floor_breached(&self) -> bool {
        self.stack_floor != 0
            && crate::dedicated_parse_stack::approximate_stack_pointer() <= self.stack_floor
    }

    /// `ENGINE-UNIVERSAL-SERVICES.65` — RE-ANCHOR THE CEILING ON REAL STACK
    /// HEADROOM. Returns `true` when the depth probe was pushed further out,
    /// `false` when the guard must fire.
    ///
    /// ⛔ **WHY THIS EXISTS.** `max_depth` used to be a compiled-in `4096`
    /// frames, which `.63`(b) measured at **61 source levels** for the worst
    /// emitter-plausible shape against a corpus that already nests **256** — a
    /// fixed ACCEPTANCE ceiling, which the director's capability mandate
    /// forbids outright (*"the only obvious limit shall be the host RAM and
    /// disk allowance"*). The guard survives; its threshold stops being a
    /// literal. `4096` is now only the depth of the FIRST sample, so the
    /// overwhelming majority of parses never reach the probe at all and pay
    /// exactly what they paid before.
    ///
    /// **HOW.** When the probe threshold is reached, ask the thread what it has
    /// actually spent (`current_parse_stack_extent` names the base and the
    /// reservation; `approximate_stack_pointer` names where we are now). The
    /// per-frame cost is then MEASURED for this parse — not read from a table,
    /// not assumed per build mode — and the threshold moves out by a share of
    /// what the remaining headroom can still carry. Release and debug builds,
    /// and any future reservation, size themselves.
    ///
    /// **WHAT MAKES IT SAFE.** Every unknown is answered conservatively, i.e.
    /// by keeping the old behaviour: no extent (any thread this process did not
    /// create for parsing) → `false`; a stack that did not grow downward →
    /// `false`; a usage too small to divide honestly → `false`; no headroom
    /// left → `false`. A stack overflow ABORTS the embedder and is strictly
    /// worse than a diagnosed rejection, so the probe never trades a clean
    /// refusal for a guess.
    ///
    /// ⭐ `ENGINE-UNIVERSAL-SERVICES.69`(d) — EVERY refusal is now RECORDED, not
    /// just returned. The `bool` this function returns is the same `bool` it
    /// always returned; what changes is that the reading behind it survives the
    /// call, because five very different situations collapse into that one
    /// `false` and the frame count a rejection carries is identical in all
    /// five. Recording happens only on the refusal paths of a `#[cold]`
    /// function, so the accept path is untouched — the instrument costs a parse
    /// that never contacts the ceiling exactly nothing.
    #[cold]
    #[inline(never)]
    fn extend_depth_probe(&mut self, depth: usize) -> bool {
        self.deepest_sampled_depth = self.deepest_sampled_depth.max(depth);
        use crate::dedicated_parse_stack::{
            record_stack_probe_refusal, StackProbeObservation, StackProbeRefusal,
        };
        // `ENGINE-UNIVERSAL-SERVICES.69`(d) — one place that both records and
        // refuses, so a future refusal arm cannot be added without a reading.
        let refuse = |cause, used_bytes, reservation_bytes, budget_bytes, bytes_per_frame| {
            record_stack_probe_refusal(StackProbeObservation {
                cause,
                depth,
                used_bytes,
                reservation_bytes,
                budget_bytes,
                bytes_per_frame,
            });
            false
        };
        let Some((base, reservation)) = crate::dedicated_parse_stack::current_parse_stack_extent()
        else {
            // Not a thread whose stack size this process knows. The compiled
            // floor stands — see the doc comment: an unknown is never a licence.
            return refuse(StackProbeRefusal::ExtentUnknown, 0, 0, 0, 0);
        };
        let here = crate::dedicated_parse_stack::approximate_stack_pointer();
        let Some(used) = base.checked_sub(here) else {
            // The stack did not grow down (or this guard was built on another
            // thread). Refuse to derive anything from an address we cannot read.
            return refuse(StackProbeRefusal::DirectionUnknown, 0, reservation, 0, 0);
        };
        if depth == 0 || used < depth {
            // Under one byte per frame is not physically measurable; treating it
            // as "frames are free" would extend the ceiling off a rounding error.
            return refuse(StackProbeRefusal::FrameCostUnmeasurable, used, reservation, 0, 0);
        }
        let budget = reservation - reservation / STACK_HEADROOM_RESERVE_DIVISOR;
        // `ENGINE-UNIVERSAL-SERVICES.85` — learn the address the budget runs out at,
        // ON THE PARSE THREAD, the first time this thread's extent is known. The guard
        // may be constructed on another thread (`-0144`), so this cannot be done in
        // `new()`; the probe is the first place both facts are in hand.
        self.stack_floor = base.saturating_sub(budget);
        // `.69`(d) — hoisted above the budget arm so the ONE refusal that is a
        // fact about the stack carries a complete reading. `depth > 0` and
        // `used >= depth` are both established above, so this is the same
        // quotient the accept path computes, one arm earlier.
        let bytes_per_frame = used / depth;
        if used >= budget {
            return refuse(
                StackProbeRefusal::BudgetExhausted,
                used,
                reservation,
                budget,
                bytes_per_frame,
            );
        }
        let affordable = (budget - used) / bytes_per_frame;
        if affordable == 0 {
            return refuse(
                StackProbeRefusal::NoFrameAffordable,
                used,
                reservation,
                budget,
                bytes_per_frame,
            );
        }
        self.max_depth =
            depth.saturating_add((affordable / STACK_HEADROOM_STRIDE_DIVISOR).max(1));
        true
    }

    /// Legacy NAME-scan cycle check — byte-for-byte the pre-C1 behavior, used
    /// by the bootstrap (`ast_code_generator`) emitter and any caller without a
    /// `RuleId`.
    pub fn check_cycle(&mut self, rule_name: &'static str, position: usize) -> CycleType {
        for (index, (r, p)) in self.parse_stack.iter().enumerate() {
            if *r == rule_name && *p == position {
                self.last_block_frame = index;
                return CycleType::Infinite;
            }
            if *r == rule_name && *p > position {
                self.last_block_frame = index;
                return CycleType::LeftRecursive;
            }
        }
        if self.parse_stack.len() >= self.max_depth || self.stack_floor_breached() {
            // The threshold is where the guard SAMPLES the host's stack (`.65`); the floor is what it OBSERVES (`.85`).
            return self.at_the_sample_depth(self.parse_stack.len(), position);
        }
        CycleType::None
    }

    /// RGX-0078.5.i.14 (C1) — id-aware cycle check. Scans the dense
    /// `rule_id_stack` (`RuleId` integer compare) instead of the name stack.
    /// Because a parser's `RuleId`↔rule-name mapping is a bijection,
    /// `*rid == rule_id` holds for exactly the frames `*r == rule_name`
    /// would — so the Infinite/LeftRecursive/MutualRecursive verdict, its
    /// `rules` payload (still read from `parse_stack`), and the oldest-first
    /// total-depth walk (including the `max_depth` ceiling) are
    /// byte-identical to [`Self::check_cycle`] whenever the stacks are in
    /// lockstep (every protocol/legacy parse).
    ///
    /// RGX-0078.5.j.4 (`-0200`) — the maximum-depth arm counts
    /// `rule_id_stack.len()`: the ID stack holds EVERY live frame (paired
    /// pushes fill both stacks; bare pushes fill only this one), so the
    /// recursion ceiling keeps firing at the true total depth even while
    /// generated bare frames leave `parse_stack` shallow. Byte-identical to
    /// the previous `parse_stack.len()` count wherever bare frames do not
    /// exist. During a bare parse the `rules` payload may name only the
    /// paired (protocol) frames — the generated recursion-error arms bind
    /// `depth` alone, and generated bare paths reconstruct complete names
    /// from `rule_id_stack` through their own `RULE_NAMES` table instead.
    pub fn check_cycle_id(&mut self, rule_id: RuleId, position: usize) -> CycleType {
        // `ENGINE-UNIVERSAL-SERVICES.68` — newest frame first. A frame can block only if it began at `position` or
        // later, and the starts are in order, so the first frame that began before `position` ends the search: what
        // is read is the chain of rules entered here, which cannot be longer than the grammar has rules, and not the
        // whole stack, which made a parse of depth D cost D squared. The verdict is the OLDEST blocking frame's, as before.
        let mut blocking: Option<(usize, usize)> = None;
        for (index, (rid, p)) in self.rule_id_stack.iter().enumerate().rev() {
            if *p < position {
                if self.starts_in_order {
                    break;
                }
            } else if *rid == rule_id {
                blocking = Some((index, *p));
            }
        }
        if let Some((index, start)) = blocking {
            // SV-CORPUS-GRAD.3.12 — record the BLOCKING FRAME's index (see the field). One
            // store on a path that is already returning an error; the `None` fall-through
            // below — the hot case — writes nothing.
            self.last_block_frame = index;
            return if start == position { CycleType::Infinite } else { CycleType::LeftRecursive };
        }
        if self.rule_id_stack.len() >= self.max_depth || self.stack_floor_breached() {
            // The threshold is where the guard SAMPLES the host's stack (`.65`); the floor is what it OBSERVES (`.85`).
            return self.at_the_sample_depth(self.rule_id_stack.len(), position);
        }
        CycleType::None
    }

    /// Legacy name-only push. Mirrors the frame into `rule_id_stack` with a
    /// `RuleId::MAX` placeholder so the two stacks stay length-synced even for a
    /// bootstrap parser (which only ever reads the name via
    /// [`Self::check_cycle`]).
    pub fn enter(&mut self, rule_name: &'static str, position: usize) {
        self.parse_stack.push((rule_name, position));
        self.push_id(RuleId::MAX, position);
    }

    /// RGX-0078.5.i.14 (C1) — id-carrying push used by the protocol + cascade
    /// emitters so [`Self::check_cycle_id`] can scan by integer. The name is
    /// still pushed to `parse_stack` for the `MutualRecursive` payload, the
    /// error/trace text, and the three name-reading call sites.
    pub fn enter_id(&mut self, rule_id: RuleId, rule_name: &'static str, position: usize) {
        self.parse_stack.push((rule_name, position));
        self.push_id(rule_id, position);
    }

    #[inline]
    fn push_id(&mut self, rule_id: RuleId, position: usize) {
        if self.rule_id_stack.last().is_some_and(|(_, start)| *start > position) {
            self.starts_in_order = false;
        }
        self.rule_id_stack.push((rule_id, position));
    }

    pub fn exit(&mut self) {
        self.parse_stack.pop();
        self.rule_id_stack.pop();
    }

    /// RGX-0078.5.j.4 (`-0200`) — BARE id-only push for a generated fused
    /// frame: maintains ONLY `rule_id_stack`, the complete modern recursion
    /// representation ([`Self::check_cycle_id`] scans it and counts its
    /// depth). The 24-byte name frame is not written; a generated error/
    /// diagnostic path that needs a name maps the retained `RuleId` through
    /// that parser's static `RULE_NAMES` table (rule id = table index, a
    /// total bijection for a modern generated parser). Pair with
    /// [`Self::exit_bare`]; protocol/legacy callers keep the paired
    /// [`Self::enter_id`]/[`Self::exit`] path unchanged.
    #[inline]
    pub fn enter_id_bare(&mut self, rule_id: RuleId, position: usize) {
        self.push_id(rule_id, position);
    }

    /// RGX-0078.5.j.4 (`-0200`) — BARE id-only pop, the [`Self::enter_id_bare`]
    /// counterpart.
    #[inline]
    pub fn exit_bare(&mut self) {
        self.rule_id_stack.pop();
    }

    /// RGX-0078.5.i.14 (C1) — truncate BOTH stacks to `len`, the legacy
    /// `try_parse` rollback restore for an all-paired parse, where a prior
    /// `parse_stack.len()` equals `rule_id_stack.len()` by the lockstep
    /// invariant. A caller whose speculation may span BARE id-only frames
    /// (RGX-0078.5.j.4) must use [`Self::truncate_stacks`] instead — this
    /// single-length form would cut live deeper ID frames down to the name
    /// depth.
    pub fn truncate_stack(&mut self, len: usize) {
        self.parse_stack.truncate(len);
        self.rule_id_stack.truncate(len);
    }

    /// RGX-0078.5.j.4 (`-0200`) — per-stack rollback restore: each stack is
    /// truncated to its OWN saved length, which is correct both for an
    /// all-paired parse (the two saved lengths are equal, degenerating to
    /// [`Self::truncate_stack`]) and for a mixed-depth parse where bare
    /// id-only frames made `rule_id_stack` deeper than `parse_stack`.
    #[inline]
    pub fn truncate_stacks(&mut self, name_len: usize, id_len: usize) {
        self.parse_stack.truncate(name_len);
        self.rule_id_stack.truncate(id_len);
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum ASTValue {
    Token(Vec<TokenValue>),
    Node(Box<ASTNode>),
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum TokenValue {
    String(String),
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum ASTNode {
    Or {
        alternatives: Vec<ASTNode>,
    },
    Sequence {
        elements: Vec<ASTNode>,
    },
    Atom {
        value: ASTValue,
    },
    Quantified {
        element: Box<ASTNode>,
        quantifier: String,
    },
    Lookahead {
        element: Box<ASTNode>,
        positive: bool,
    },
}

/// SV-EXH-PROOF.3.3.4.b.3 (Layer 0, PGEN-SV-EXH-PROOF-0029, 2026-05-21):
/// Map a quantifier string carried in `ASTNode::Quantified::quantifier` to
/// its `(min, max)` bounds:
///
/// * `"?"`        → `(0, Some(1))`
/// * `"*"`        → `(0, None)`
/// * `"+"`        → `(1, None)`
/// * `"{N}"`      → `(N, Some(N))`         (exact count)
/// * `"{N,M}"`    → `(N, Some(M))`         (range, requires `M >= N`)
/// * `"{N,}"`     → `(N, None)`            (at least N)
/// * `"{,M}"`     → `(0, Some(M))`         (at most M)
///
/// The bounded forms are also accepted in their brace-STRIPPED spelling
/// (`"N"` / `"N,M"` / `"N,"` / `",M"`): the Rust EBNF frontend's
/// `parse_braced_quantifier` normalizes `item{2,3}` to the raw-AST token
/// `["quantifier","2,3"]` (braces removed), and that is the string
/// `ASTNode::Quantified::quantifier` actually carries at codegen /
/// interpret / lint time. Decoding both spellings here closed the
/// bounded-quantifier half-wire in which stimuli generation accepted a
/// grammar whose parser could not be compiled (`Unknown quantifier: 2,3`)
/// — BOUNDED-QUANT.1.
///
/// Returns `None` for any other input (invalid quantifier string).
///
/// This is the canonical surface-form → bounds mapping used by the
/// `ast_based_generator` / `ast_code_generator` quantifier codegen, the
/// parse-harness interpreter, the grammar-wellformedness linter, and (by
/// delegation) the stimuli generator, so a single helper carries every
/// repetition operator the engine supports.
pub fn parse_quantifier_bounds(quantifier: &str) -> Option<(usize, Option<usize>)> {
    let q = quantifier.trim();
    match q {
        "?" => return Some((0, Some(1))),
        "*" => return Some((0, None)),
        "+" => return Some((1, None)),
        _ => {}
    }
    // Bounded forms: strip the braces when present so the documented braced
    // spelling and the frontend's brace-stripped raw-AST spelling decode
    // through the same inner parser.
    let inner = if q.starts_with('{') && q.ends_with('}') && q.len() >= 3 {
        &q[1..q.len() - 1]
    } else {
        q
    };
    if inner.trim().is_empty() {
        return None;
    }
    if let Some(comma_pos) = inner.find(',') {
        let min_str = inner[..comma_pos].trim();
        let max_str = inner[comma_pos + 1..].trim();
        let min: usize = if min_str.is_empty() {
            0
        } else {
            min_str.parse().ok()?
        };
        let max: Option<usize> = if max_str.is_empty() {
            None
        } else {
            Some(max_str.parse().ok()?)
        };
        if let Some(m) = max {
            if m < min {
                return None;
            }
        }
        Some((min, max))
    } else {
        // "{N}" / "N" — exact count
        let n: usize = inner.trim().parse().ok()?;
        Some((n, Some(n)))
    }
}

#[cfg(test)]
mod diag_severity_tests {
    use super::*;

    // DIAG-SEVERITY.2: the core invariant — a severity-bearing diagnostic must emit
    // even at the very verbosity setting (`None`) that masks every trace level. This
    // is the regression test for the defect that hid the SV depth-exceeded error.
    #[test]
    fn severity_diagnostics_emit_regardless_of_verbosity() {
        // The exact masking setting the closed-loop gate runs at:
        set_global_trace_verbosity(TraceVerbosity::None);

        // CONTRAST (the bug): a verbosity-gated trace is suppressed at None — even High.
        assert!(
            !trace_enabled(TraceLevel::High),
            "a High *trace* (verbosity) must be suppressed at verbosity None"
        );

        // THE FIX: the severity path still writes, with NO verbosity gate. Drive the
        // testable core into an in-memory buffer (no stderr capture needed).
        let mut buf: Vec<u8> = Vec::new();
        write_diagnostic(
            &mut buf,
            Severity::Error,
            "stimuli_generator.rs",
            4377,
            "generate_rule",
            format_args!("Stimuli generation depth exceeded max_depth={}", 24),
        )
        .expect("write_diagnostic must not fail on an in-memory buffer");
        let rendered = String::from_utf8(buf).expect("utf8");
        assert!(
            rendered.contains("ERROR"),
            "diagnostic must carry the ERROR severity tag, got: {rendered}"
        );
        assert!(
            rendered.contains("Stimuli generation depth exceeded max_depth=24"),
            "diagnostic must carry the message verbatim, got: {rendered}"
        );
    }

    // Severity is an orderable scale so callers can threshold (e.g. error-and-above).
    #[test]
    fn severity_is_ordered_warning_lt_error_lt_fatal() {
        assert!(Severity::Warning < Severity::Error);
        assert!(Severity::Error < Severity::Fatal);
        assert_eq!(Severity::Warning.as_str(), "WARN");
        assert_eq!(Severity::Error.as_str(), "ERROR");
        assert_eq!(Severity::Fatal.as_str(), "FATAL");
    }
}

#[cfg(test)]
mod cascade_control_error_tests {
    use super::{CascadeControlError, CascadeResult, ParseResult};

    // RGX-0078.5.j.4 (-0202): the in-tree layout pin the -0173 design record
    // owed — the internal carrier must be Copy and drop-free (the whole point
    // of the lever: `drop_in_place::<Result<(), ParseError>>` measured 4.422 ns
    // on the fused-path profiles), and strictly narrower than the 80-byte
    // public carrier.
    #[test]
    fn cascade_control_error_is_copy_dropfree_and_narrower_than_parse_error() {
        fn assert_copy<T: Copy>() {}
        assert_copy::<CascadeControlError>();
        assert_copy::<CascadeResult<()>>();
        assert!(
            !std::mem::needs_drop::<CascadeControlError>(),
            "the internal cascade carrier must be drop-free"
        );
        assert!(
            !std::mem::needs_drop::<CascadeResult<()>>(),
            "a discarded fused speculation result must compile to no drop code"
        );
        assert!(
            std::mem::size_of::<CascadeControlError>() <= 32,
            "the internal carrier must stay at/below the 32-byte -0173 shape-C width, got {}",
            std::mem::size_of::<CascadeControlError>()
        );
        assert!(
            std::mem::size_of::<CascadeResult<()>>() < std::mem::size_of::<ParseResult<()>>(),
            "the internal result must be narrower than the public one ({} vs {})",
            std::mem::size_of::<CascadeResult<()>>(),
            std::mem::size_of::<ParseResult<()>>()
        );
    }
}

/// `ENGINE-UNIVERSAL-SERVICES.178` — what a build unwinds with when the stack the match was allowed is spent. It carries
/// nothing, and `resume_unwind` prints nothing: the parse answers with the diagnostic of `.164`.
pub struct BuildStackSpent;

/// `ENGINE-UNIVERSAL-SERVICES.178` — run a build; `None` when it ran out of stack ([`RecursionGuard::build_may_descend`]).
/// Any other unwind goes on as it came.
#[inline]
pub fn build_within_the_stack<T>(build: impl FnOnce() -> T) -> Option<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)) {
        Ok(value) => Some(value),
        Err(payload) if payload.is::<BuildStackSpent>() => None,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

#[cfg(test)]
mod build_stack_tests {
    use super::{build_within_the_stack, RecursionGuard};

    /// `ENGINE-UNIVERSAL-SERVICES.178`: below the floor a build stops, and its orchestrator learns it; with no floor
    /// known, or above it, the build runs; an unwind that is not a build's goes on.
    #[test]
    fn a_build_below_the_floor_stops_and_says_so() {
        let mut guard = RecursionGuard::new(4096);
        assert!(!guard.build_may_run_out());
        assert_eq!(build_within_the_stack(|| { guard.build_may_descend(); 7 }), Some(7), "no floor known yet");
        guard.stack_floor = 1;
        assert!(guard.build_may_run_out());
        assert_eq!(build_within_the_stack(|| { guard.build_may_descend(); 7 }), Some(7), "far above the floor");
        guard.stack_floor = crate::dedicated_parse_stack::approximate_stack_pointer() + (1 << 20);
        assert_eq!(build_within_the_stack(|| { guard.build_may_descend(); 7 }), None, "below the floor");
        assert_eq!(guard.ceiling_position, None, "the guard is told by the orchestrator, not by the build");
        guard.deepest_sampled_depth = 5000;
        assert_eq!(guard.spent_in_a_build(41), 5000, "the depth the match had reached");
        assert_eq!(guard.ceiling_position, Some(41));
        assert_eq!(guard.spent_in_a_build(99), 5000);
        assert_eq!(guard.ceiling_position, Some(41), "the first place stays");
        let other = std::panic::catch_unwind(|| build_within_the_stack(|| -> u8 { std::panic::resume_unwind(Box::new(5u8)) }));
        assert_eq!(other.err().and_then(|p| p.downcast::<u8>().ok()).map(|b| *b), Some(5), "another unwind passes through");
    }
}

#[cfg(test)]
mod tape_word_tests {
    use super::{DerivEvent, NodeArena, ParseContent, ParseNode, TapeWord};

    // RGX-0078.5.j.4 (-0203): the carrier-core layout pin — the unified tape
    // word must be exactly one 8-byte Copy drop-free word (the whole point of
    // the representation: halve the 16-byte event element and let boundary
    // records share the lane), and every event payload must round-trip
    // losslessly through the narrow form and the wide escape.
    #[test]
    fn tape_word_is_one_copy_dropfree_word() {
        fn assert_copy<T: Copy>() {}
        assert_copy::<TapeWord<'static>>();
        assert_eq!(
            std::mem::size_of::<TapeWord<'static>>(),
            8,
            "the unified tape word must be exactly one 8-byte word"
        );
        assert!(
            !std::mem::needs_drop::<TapeWord<'static>>(),
            "the unified tape word must be drop-free"
        );
        assert!(
            std::mem::size_of::<TapeWord<'static>>() < std::mem::size_of::<DerivEvent>(),
            "the packed word must be narrower than the two-lane DerivEvent element ({} vs {})",
            std::mem::size_of::<TapeWord<'static>>(),
            std::mem::size_of::<DerivEvent>()
        );
    }

    #[test]
    fn every_event_payload_round_trips_narrow_and_wide() {
        let payload_events: &[fn(usize) -> DerivEvent] = &[
            DerivEvent::OrWinner,
            DerivEvent::QuantCount,
            DerivEvent::TokStart,
            DerivEvent::TokEnd,
        ];
        let boundary_payloads = [
            0usize,
            1,
            4096,
            TapeWord::NARROW_LIMIT,
            TapeWord::NARROW_LIMIT + 1,
            usize::MAX,
        ];
        for make in payload_events {
            for &value in &boundary_payloads {
                let mut tape: Vec<TapeWord<'static>> = Vec::new();
                TapeWord::push_event(&mut tape, make(value));
                let expected_words = if value <= TapeWord::NARROW_LIMIT { 1 } else { 2 };
                assert_eq!(tape.len(), expected_words, "wrong word count for {value}");
                let (event, consumed) = TapeWord::decode_event(&tape, 0);
                assert_eq!(event, make(value));
                assert_eq!(consumed, expected_words);
            }
        }
        for present in [false, true] {
            let mut tape: Vec<TapeWord<'static>> = Vec::new();
            TapeWord::push_event(&mut tape, DerivEvent::OptPresent(present));
            assert_eq!(tape.len(), 1);
            assert_eq!(
                TapeWord::decode_event(&tape, 0),
                (DerivEvent::OptPresent(present), 1)
            );
        }
    }

    #[test]
    fn narrow_event_patch_form_round_trips_placeholder_values() {
        // The patch population: branch indices (bounded by branch counts),
        // iteration counts (bounded by the INPUT LENGTH since
        // ENGINE-UNIVERSAL-SERVICES.66 retired the 10 000 cap), OptPresent.
        for event in [
            DerivEvent::OrWinner(0),
            DerivEvent::OrWinner(23),
            DerivEvent::QuantCount(0),
            DerivEvent::QuantCount(10_000),
            DerivEvent::OptPresent(false),
            DerivEvent::OptPresent(true),
        ] {
            let tape = [TapeWord::narrow_event(event)];
            assert_eq!(TapeWord::decode_event(&tape, 0), (event, 1));
        }
    }

    #[test]
    fn boundary_pointer_round_trips_through_the_tagged_word() {
        let arena = NodeArena::new();
        let node: &ParseNode<'_> = arena.alloc(ParseNode {
            rule_name: &"tape_word_pin",
            content: ParseContent::Terminal("x"),
            span: crate::ast_pipeline::Span::new(0, 1),
        });
        let word = TapeWord::boundary(node);
        let restored = word.boundary_node();
        assert!(std::ptr::eq(node, restored), "boundary identity must survive the tag");
        assert_eq!(*restored.rule_name, "tape_word_pin");
        assert_eq!(restored.span, crate::ast_pipeline::Span::new(0, 1));
    }

    /// Segments that hold references to segments, as a nested text leaves them, with a wide event beside each so that a
    /// payload is never taken for a header. The nesting is deeper than a recursion could follow.
    #[test]
    fn referenced_segments_come_back_in_their_places() {
        const DEPTH: usize = 200_000;
        let header = (TapeWord::WIDE_SEGMENT << 3) | TapeWord::TAG_WIDE;
        let mut entries = Vec::new();
        let mut expected_tail: Vec<TapeWord<'static>> = Vec::new();
        for level in 0..DEPTH {
            let mut words: Vec<TapeWord<'static>> = vec![TapeWord::narrow_event(DerivEvent::OrWinner(level))];
            if level > 0 {
                TapeWord::push_segment_reference(&mut words, level as u32 - 1);
            }
            TapeWord::push_event(&mut words, DerivEvent::TokEnd(usize::MAX - level));
            entries.push(super::ThinTapeMemoEntry { stamp: None, outcome: Some((level, smallvec::SmallVec::from_slice(&words))) });
        }
        for level in (0..DEPTH).rev() {
            expected_tail.push(TapeWord::narrow_event(DerivEvent::OrWinner(level)));
        }
        for level in 0..DEPTH {
            TapeWord::push_event(&mut expected_tail, DerivEvent::TokEnd(usize::MAX - level));
        }
        // What stands before the mark is not read: a raw word there looks like a header.
        let mut tape = vec![TapeWord::from_bits(header)];
        TapeWord::push_segment_reference(&mut tape, DEPTH as u32 - 1);
        TapeWord::resolve_segment_references(&mut tape, 1, &entries);
        assert_eq!(tape[0].bits(), header);
        assert!(tape[1..] == expected_tail[..], "{} words, expected {}", tape.len() - 1, expected_tail.len());
    }

    #[test]
    fn a_tape_without_a_reference_is_left_as_it_is() {
        let mut tape: Vec<TapeWord<'static>> = Vec::new();
        TapeWord::push_event(&mut tape, DerivEvent::TokStart((TapeWord::WIDE_SEGMENT << 3) | TapeWord::TAG_WIDE));
        TapeWord::push_event(&mut tape, DerivEvent::TokEnd(usize::MAX));
        let before = tape.clone();
        TapeWord::resolve_segment_references(&mut tape, 0, &[]);
        assert!(tape == before);
    }

    #[test]
    #[should_panic(expected = "derivation-tape drift")]
    fn an_event_word_can_never_be_minted_into_a_reference() {
        let word = TapeWord::narrow_event(DerivEvent::OrWinner(3));
        let _ = word.boundary_node();
    }
}

#[cfg(test)]
mod parse_quantifier_bounds_tests {
    use super::parse_quantifier_bounds;

    #[test]
    fn simple_quantifiers() {
        assert_eq!(parse_quantifier_bounds("?"), Some((0, Some(1))));
        assert_eq!(parse_quantifier_bounds("*"), Some((0, None)));
        assert_eq!(parse_quantifier_bounds("+"), Some((1, None)));
    }

    #[test]
    fn bounded_quantifiers() {
        assert_eq!(parse_quantifier_bounds("{3}"), Some((3, Some(3))));
        assert_eq!(parse_quantifier_bounds("{2,5}"), Some((2, Some(5))));
        assert_eq!(parse_quantifier_bounds("{2,}"), Some((2, None)));
        assert_eq!(parse_quantifier_bounds("{,5}"), Some((0, Some(5))));
        assert_eq!(parse_quantifier_bounds("{0,0}"), Some((0, Some(0))));
    }

    #[test]
    fn whitespace_tolerated() {
        assert_eq!(parse_quantifier_bounds(" * "), Some((0, None)));
        assert_eq!(parse_quantifier_bounds("{ 2 , 5 }"), Some((2, Some(5))));
    }

    // BOUNDED-QUANT.1: the brace-STRIPPED spelling the Rust EBNF frontend
    // actually emits into the raw AST (`["quantifier","2,3"]`) must decode
    // identically to the braced source spelling.
    #[test]
    fn brace_stripped_bounded_quantifiers() {
        assert_eq!(parse_quantifier_bounds("3"), Some((3, Some(3))));
        assert_eq!(parse_quantifier_bounds("2,5"), Some((2, Some(5))));
        assert_eq!(parse_quantifier_bounds("2,"), Some((2, None)));
        assert_eq!(parse_quantifier_bounds(",5"), Some((0, Some(5))));
        assert_eq!(parse_quantifier_bounds("0,0"), Some((0, Some(0))));
        // inner whitespace tolerated, same as the braced spelling
        assert_eq!(parse_quantifier_bounds(" 2 , 5 "), Some((2, Some(5))));
    }

    #[test]
    fn invalid_quantifiers_return_none() {
        assert_eq!(parse_quantifier_bounds(""), None);
        assert_eq!(parse_quantifier_bounds("foo"), None);
        assert_eq!(parse_quantifier_bounds("{}"), None);
        assert_eq!(parse_quantifier_bounds("{a}"), None);
        // M < N is invalid — both spellings
        assert_eq!(parse_quantifier_bounds("{5,2}"), None);
        assert_eq!(parse_quantifier_bounds("5,2"), None);
        // Negative numbers reject via usize parse — both spellings
        assert_eq!(parse_quantifier_bounds("{-1}"), None);
        assert_eq!(parse_quantifier_bounds("-1"), None);
        // A second comma is not a valid bounds shape
        assert_eq!(parse_quantifier_bounds("1,2,3"), None);
        // A lone comma decodes as the degenerate open range `(0, None)` in
        // BOTH spellings (`{,}` always did; the stripped form must match).
        assert_eq!(parse_quantifier_bounds(","), Some((0, None)));
        assert_eq!(parse_quantifier_bounds("{,}"), Some((0, None)));
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct BranchAnnotation {
    pub annotation_type: String,
    pub annotation_content: String,
    pub parsed_ast: Option<UnifiedReturnAST>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, PartialEq)]
#[serde(untagged)]
pub enum SemanticAnnotation {
    Legacy(UnifiedSemanticAST),
    Named {
        name: String,
        ast: UnifiedSemanticAST,
    },
}

impl SemanticAnnotation {
    pub fn ast(&self) -> &UnifiedSemanticAST {
        match self {
            SemanticAnnotation::Legacy(ast) => ast,
            SemanticAnnotation::Named { ast, .. } => ast,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            SemanticAnnotation::Legacy(_) => None,
            SemanticAnnotation::Named { name, .. } => Some(name.as_str()),
        }
    }
}

impl From<UnifiedSemanticAST> for SemanticAnnotation {
    fn from(value: UnifiedSemanticAST) -> Self {
        SemanticAnnotation::Legacy(value)
    }
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct MidSequenceSemanticAnnotation {
    pub syntax_position: usize,
    #[serde(default)]
    pub group_depth: usize,
    pub annotation: SemanticAnnotation,
}

/// LEXICAL-ANNOTATIONS.3c — one item in a follow-restriction list. The list is a
/// union: a `Regex` item matches if its pattern matches the follow text; a
/// `Literal` item matches the exact string. Items are derived from the EBNF
/// `[> /regex/ "string" … ]` / `[>! … ]` before-rule directive.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum FollowItem {
    Regex(String),
    Literal(String),
}

/// LEXICAL-ANNOTATIONS.3c — a per-rule lexical follow-restriction (the declarative
/// "Obligation C" of the faithful-rendering invariant). A rule annotated with
/// `[>! LIST ]` must NOT be immediately followed by any item in `LIST`
/// (`forbid == true`); `[> LIST ]` must be followed by one of them
/// (`forbid == false`). FORBID is consumed by the stimuli generator as a minimal
/// self-terminating separator; REQUIRE is carried for parse-side disambiguation
/// (the bidirectional pillar) and is a documented generation no-op today.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct FollowRestriction {
    pub forbid: bool,
    pub items: Vec<FollowItem>,
}

impl FollowRestriction {
    /// Parse the structured token payload emitted by the EBNF frontend
    /// (`{ "polarity": "forbid"|"require", "items": [{ "kind": …, "value": … }] }`).
    /// Returns `None` for any malformed payload so the caller can fail loudly
    /// (mirrors the frontend's strict parse — never silently accept a half-token).
    pub fn from_token_payload(payload: &serde_json::Value) -> Option<Self> {
        let forbid = match payload.get("polarity").and_then(|v| v.as_str())? {
            "forbid" => true,
            "require" => false,
            _ => return None,
        };
        let raw_items = payload.get("items").and_then(|v| v.as_array())?;
        let mut items = Vec::with_capacity(raw_items.len());
        for raw in raw_items {
            let value = raw.get("value").and_then(|v| v.as_str())?.to_string();
            match raw.get("kind").and_then(|v| v.as_str())? {
                "regex" => items.push(FollowItem::Regex(value)),
                "literal" => items.push(FollowItem::Literal(value)),
                _ => return None,
            }
        }
        if items.is_empty() {
            return None;
        }
        Some(FollowRestriction { forbid, items })
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Default)]
pub struct Annotations {
    #[serde(default)]
    pub branch_return_annotations: std::collections::HashMap<String, Vec<Option<BranchAnnotation>>>,
    #[serde(default)]
    pub branch_semantic_annotations:
        std::collections::HashMap<String, Vec<Vec<SemanticAnnotation>>>,
    #[serde(default)]
    pub branch_mid_sequence_semantic_annotations:
        std::collections::HashMap<String, Vec<Vec<MidSequenceSemanticAnnotation>>>,
    #[serde(default)]
    pub semantic_annotations: std::collections::HashMap<String, Vec<SemanticAnnotation>>,
    /// LEXICAL-ANNOTATIONS.3c — per-rule lexical follow-restrictions declared via
    /// the before-rule `[> … ]` / `[>! … ]` directive. Keyed by rule name. Additive
    /// and `#[serde(default)]` so deserialization of pre-existing artifacts (which
    /// lack this key) stays backward-compatible.
    #[serde(default)]
    pub lexical_follow_restrictions: std::collections::HashMap<String, FollowRestriction>,
    /// Pre-LR-elim snapshot of `branch_return_annotations`. Populated by
    /// the LR-elim pass before it rewrites annotations into the
    /// `_pgen_lr_chain` shape (Strategy 3a). The inventory builder uses
    /// this snapshot when present so the emitted artifact reflects the
    /// grammar-author-written annotations rather than the post-LR-elim
    /// migration. `None` when no LR-elim transformation has run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_lr_elim_branch_return_annotations:
        Option<std::collections::HashMap<String, Vec<Option<BranchAnnotation>>>>,
}

/// Normalize a return-annotation payload string for stable comparison. Trim
/// outer whitespace; collapse runs of whitespace inside the payload to a
/// single space; preserve characters inside string literals (quoted with
/// `"` or `'`) verbatim. Same algorithm used by the AST-shape contract gate
/// so the emitted inventory artifact and the gate's tracked manifest agree
/// byte-for-byte after normalization.
pub fn normalize_return_annotation_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    let mut in_str = false;
    let mut quote: Option<char> = None;
    for ch in s.trim().chars() {
        if in_str {
            out.push(ch);
            if Some(ch) == quote {
                in_str = false;
                quote = None;
            }
            prev_ws = false;
        } else if ch == '"' || ch == '\'' {
            in_str = true;
            quote = Some(ch);
            out.push(ch);
            prev_ws = false;
        } else if ch.is_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out.trim_end().to_string()
}

/// One entry in the emitted return-annotation inventory artifact.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmittedReturnAnnotationEntry {
    pub rule: String,
    pub branch_index: usize,
    pub annotation_type: String,
    pub raw_text: String,
    pub normalized_text: String,
}

/// Top-level shape of `<grammar>_return_annotations.json`. This is the
/// pipeline-emitted inventory the AST-shape contract gate compares against.
/// Single source of truth: the pipeline's own annotation extraction step
/// produces this artifact, the gate reads it directly, no re-derivation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmittedReturnAnnotationInventory {
    pub version: u32,
    pub grammar: String,
    pub annotation_count: usize,
    pub annotations: Vec<EmittedReturnAnnotationEntry>,
}

impl EmittedReturnAnnotationInventory {
    /// Build the inventory from the in-memory `Annotations` struct that the
    /// pipeline carries. Annotations are emitted sorted by (rule,
    /// branch_index) for stable diffing across regenerations.
    pub fn from_annotations(grammar: &str, annotations: Option<&Annotations>) -> Self {
        let mut entries: Vec<EmittedReturnAnnotationEntry> = Vec::new();
        if let Some(annotations) = annotations {
            // Prefer the pre-LR-elim snapshot when present so the emitted
            // inventory artifact reflects the grammar-author-written
            // annotations rather than any pipeline-internal migrations
            // (Strategy 3a moves per-branch annotations from base rules to
            // their `*_lr_base` helpers). When no snapshot exists (e.g. no
            // LR-elim ran), the live `branch_return_annotations` is the
            // authoritative source.
            let source = annotations
                .pre_lr_elim_branch_return_annotations
                .as_ref()
                .unwrap_or(&annotations.branch_return_annotations);
            for (rule, branches) in source {
                for (branch_index, opt_annotation) in branches.iter().enumerate() {
                    if let Some(annotation) = opt_annotation {
                        // LR-elim's Strategy 3a synthetic entries are book-keeping
                        // for the runtime fold; they are not grammar-author-
                        // written and must not surface in the public inventory
                        // contract. Skip them so the inventory continues to
                        // reflect only declared annotations. (The pre-LR-elim
                        // snapshot won't contain these by construction, but
                        // the fallback path may.)
                        if annotation.annotation_type == "_pgen_lr_chain_synthetic" {
                            continue;
                        }
                        entries.push(EmittedReturnAnnotationEntry {
                            rule: rule.clone(),
                            branch_index,
                            annotation_type: annotation.annotation_type.clone(),
                            raw_text: annotation.annotation_content.clone(),
                            normalized_text: normalize_return_annotation_text(
                                &annotation.annotation_content,
                            ),
                        });
                    }
                }
            }
        }
        entries.sort_by(|a, b| {
            a.rule
                .cmp(&b.rule)
                .then_with(|| a.branch_index.cmp(&b.branch_index))
        });
        Self {
            version: 1,
            grammar: grammar.to_string(),
            annotation_count: entries.len(),
            annotations: entries,
        }
    }

    /// Write the inventory artifact to `path`. Creates the parent directory
    /// if needed. Returns the same path so callers can log/print it.
    pub fn write_to_file<P: AsRef<std::path::Path>>(
        &self,
        path: P,
    ) -> std::io::Result<std::path::PathBuf> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let pretty = serde_json::to_string_pretty(self).map_err(|err| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("inventory serialise failed: {}", err),
            )
        })?;
        std::fs::write(&path, pretty + "\n")?;
        Ok(path.as_ref().to_path_buf())
    }
}

/// Default sibling path for the emitted inventory: same directory as the
/// parser output, with `<grammar>_return_annotations.json` filename.
pub fn default_return_annotation_inventory_path<P: AsRef<std::path::Path>>(
    grammar: &str,
    parser_output_path: P,
) -> std::path::PathBuf {
    let parser_path = parser_output_path.as_ref();
    let parent = parser_path.parent().unwrap_or_else(|| std::path::Path::new("."));
    parent.join(format!("{}_return_annotations.json", grammar))
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct TransformMetadata {
    pub format: String,
    pub source_format: String,
    pub transformed_at: String,
    pub transformer: String,
    pub pipeline_stage: String,
    pub annotations: Option<Annotations>,
    #[serde(default)]
    pub stats: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct TransformedASTJson {
    pub grammar_name: String,
    pub grammar_tree: std::collections::HashMap<String, ASTNode>,
    pub rule_order: Vec<String>,
    pub metadata: TransformMetadata,
}

// Type aliases for compatibility
// pub type ParseNode<'input> = ASTNode;  // Removed - now using full ParseNode struct

pub struct PipelineConfig {
    pub debug: bool,
    pub trace: bool,
    pub trace_verbosity: TraceVerbosity,
    pub bootstrap_mode: bool,
    pub preserve_annotations: bool,
    pub validate_input: bool,
    pub validate_output: bool,
    pub max_recursion_depth: usize,
    pub eliminate_left_recursion: bool,
    /// `ENGINE-UNIVERSAL-SERVICES.13` — run the INDIRECT (multi-hop route) elimination pass.
    /// Separate from [`Self::eliminate_left_recursion`] so a caller can hold the grammar at the
    /// direct-only shape the survey instrument reports against, without also disabling the
    /// one-hop planner every shipped grammar depends on.
    pub eliminate_indirect_left_recursion: bool,
    /// `ENGINE-UNIVERSAL-SERVICES.17` slice 9 — NARROW this generation run back to the
    /// starvation-safe candidate population, i.e. the admission every parser shipped under up to
    /// `PGEN-ENGINE-UNIVERSAL-SERVICES-0030`.
    ///
    /// ⛔⛔ **`false` is the shipped value and nothing in `rust/Makefile` sets it.** The only way to
    /// turn it on is the `--indirect-lr-admit-starvation-safe-only` flag on the `ast_pipeline`
    /// binary, and the pass narrates a warning banner when it is on.
    ///
    /// ⛔ **This field inverted at slice 9.** It was `indirect_lr_admit_guard_feasible` — an opt-in
    /// WIDENER, because the shipped admission was the narrow one. The flip made the guarded
    /// admission shipped, so what remains worth switching is the OLD policy, and it is kept for
    /// exactly one reason: a before→after must be measurable **on one binary**. A parser built with
    /// this set REJECTS LRM-legal SystemVerilog and is never a deliverable.
    pub indirect_lr_admit_starvation_safe_only: bool,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        PipelineConfig {
            debug: false,
            trace: false,
            trace_verbosity: trace_verbosity_from_env().unwrap_or(TraceVerbosity::None),
            bootstrap_mode: false,
            preserve_annotations: true,
            validate_input: true,
            validate_output: true,
            max_recursion_depth: 100,
            eliminate_left_recursion: true,
            eliminate_indirect_left_recursion: true,
            indirect_lr_admit_starvation_safe_only: false,
        }
    }
}

pub struct RustASTPipeline {
    config: PipelineConfig,
    /// GRAMMAR-WELLFORMED.A2.6 — what the left-recursion elimination pass ACTUALLY did on the last
    /// `transform_from_raw_ast`. Interior mutability because the transform takes `&self` and 33 call
    /// sites depend on that signature. `RefCell` makes the pipeline non-`Sync`, so "not shared
    /// across threads" is compiler-enforced here rather than assumed — the workspace (including the
    /// large-stack worker threads in the harness suites) builds under exactly that constraint.
    left_recursion_elimination: std::cell::RefCell<LeftRecursionEliminationOutcome>,
}

/// The first rule a raw AST declares, in the order the author wrote them (`ENGINE-UNIVERSAL-SERVICES.174`): a rule is an
/// array whose first element is `["rule", <name>]`. The left-recursion pass puts its helpers in front of the author's rules
/// in `rule_order`, so a message that suggests a rule takes this one.
pub fn first_rule_written(raw_ast: &[serde_json::Value]) -> Option<String> {
    raw_ast.iter().find_map(|rule| {
        let declaration = rule.as_array()?.first()?.as_array()?;
        match (declaration.first()?.as_str()?, declaration.get(1)?.as_str()?) {
            ("rule", name) => Some(name.to_string()),
            _ => None,
        }
    })
}

/// GRAMMAR-WELLFORMED.A2.6 — the OUTCOME of the left-recursion elimination pass, as opposed to a
/// belief about it.
///
/// ⛔ WHY THIS EXISTS. The linter used to tell every left-recursive rule it found that the cycle was
/// *"handled by PGEN's LR elimination + runtime cycle-breaking"* — a hard-coded sentence about the
/// engine that nothing verified. Measured on the shipped SystemVerilog grammar: the pass rewrote
/// **2** rules and the linter printed that sentence about the **30** cycles the pass had just
/// declined, in an `[info]` that tells the grammar author there is nothing to look at.
///
/// The lint runs on the POST-elimination grammar, so survival IS the verdict — but only a caller
/// that knows the pass actually ran may say so, which is precisely what this record carries. A
/// consumer holding `ran: false` (a pre-transformed grammar JSON, or a pipeline configured with
/// `eliminate_left_recursion: false`) must not claim either way.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftRecursionEliminationOutcome {
    /// Did the elimination pass run at all on the grammar this outcome describes?
    pub ran: bool,
    /// Base rules the planner actually rewrote (`apply_left_recursive_chain_plan`), in pass order.
    /// A rule named here is no longer left-recursive in the emitted grammar.
    pub eliminated_base_rules: Vec<String>,
    /// Synthetic `<rule>_lr_altN` rules the direct-LR normalization created (`A2.5`), in creation
    /// order. Reported for observability; the planner consumes them and they are retracted after.
    pub normalized_direct_alternatives: Vec<String>,
    /// `ENGINE-UNIVERSAL-SERVICES.13` — base rules the INDIRECT pass absorbed a chain at, in
    /// application order. Disjoint from [`Self::eliminated_base_rules`] by construction: the direct
    /// planner matches a one-hop wrapper and this one matches a multi-hop route, and the indirect
    /// pass runs on what the direct pass left behind.
    pub indirect_eliminated_base_rules: Vec<String>,
    /// Sheared CLONE rules the indirect pass synthesized, in creation order — the blow-up term
    /// ANTLR4's objection names, reported as a measurement rather than left to a grammar diff.
    pub indirect_clone_rules: Vec<String>,
    /// Starvation-safe candidates the indirect pass REFUSED, with the reason. A cycle that
    /// survives has a named cause here, never silence.
    pub indirect_refusals: Vec<indirect_lr_elimination::PlanRefusal>,
    /// `ENGINE-UNIVERSAL-SERVICES.17` slice 7 — CALL-SITE GUARD chains the indirect pass
    /// synthesized, in creation order.
    ///
    /// ⛔⛔ **Expected EMPTY on every shipped grammar, and reported precisely so that expectation is
    /// checkable rather than assumed.** The shipped admission is "starvation-safe", i.e. *no
    /// surviving starvation site*, and a guard chain is emitted only FOR such a site — so a
    /// non-empty vector here means the admission criterion changed, which is a parser-behaviour
    /// change owed a two-sided repro ratchet. Reading it costs one line; assuming it costs a silent
    /// regression.
    pub indirect_guard_chains: Vec<indirect_lr_elimination::SynthesizedGuard>,
}

#[derive(Debug, Clone)]
struct LeftRecursiveChainPlan {
    base_rule: String,
    helper_base_rule: String,
    /// Synthetic helper rule that owns the suffix Or, allocated on demand
    /// when the LR-elim pass also rewrites annotations into a
    /// `_pgen_lr_chain` shape (Strategy 3a). Empty when annotations are
    /// not in scope (e.g. tools that disable annotation preservation).
    helper_suffix_rule: String,
    /// Surviving (non-LR) alternatives from the base rule's original Or.
    /// Each entry is `(original_or_branch_index, alternative_node)` so
    /// that per-branch annotations attached to the original base rule's
    /// Or can migrate to `helper_base_rule` in their proper positions.
    base_alternatives: Vec<(usize, ASTNode)>,
    /// LR alternatives from the base rule's original Or. Each entry is
    /// `(original_or_branch_index, wrapper_rule_name, wrapper_suffix_node)`.
    /// The `wrapper_suffix_node` is the wrapper rule's body with the
    /// leading LR self-reference stripped.
    wrapper_rules: Vec<(usize, String, ASTNode)>,
    suffix_alternative: ASTNode,
}

#[derive(Debug, Clone)]
enum RawRuleElement {
    Atom(ASTNode),
    OrOperator,
    GroupOpen,
    GroupClose,
    Quantifier(String),
    Lookahead(bool),
}

#[derive(Debug, Clone)]
struct ParsedRuleContent {
    ast_node: ASTNode,
    branch_return_annotations: Vec<Option<BranchAnnotation>>,
    branch_semantic_annotations: Vec<Vec<SemanticAnnotation>>,
    branch_mid_sequence_semantic_annotations: Vec<Vec<MidSequenceSemanticAnnotation>>,
    semantic_annotations: Vec<SemanticAnnotation>,
    /// LEXICAL-ANNOTATIONS.3c — the rule's before-rule follow-restriction, if any.
    lexical_follow_restriction: Option<FollowRestriction>,
}

#[derive(Debug, Clone)]
struct ExtractedRuleAnnotations {
    syntax_elements: Vec<serde_json::Value>,
    branch_return_annotations: Vec<Option<BranchAnnotation>>,
    branch_semantic_annotations: Vec<Vec<SemanticAnnotation>>,
    branch_mid_sequence_semantic_annotations: Vec<Vec<MidSequenceSemanticAnnotation>>,
    semantic_annotations: Vec<SemanticAnnotation>,
    /// LEXICAL-ANNOTATIONS.3c — the rule's before-rule follow-restriction, if any.
    lexical_follow_restriction: Option<FollowRestriction>,
}

impl RustASTPipeline {
    pub fn new(config: PipelineConfig) -> Self {
        set_global_trace_verbosity(config.trace_verbosity);
        RustASTPipeline {
            config,
            left_recursion_elimination: std::cell::RefCell::new(
                LeftRecursionEliminationOutcome::default(),
            ),
        }
    }

    /// GRAMMAR-WELLFORMED.A2.6 — what the LR-elimination pass did on the most recent
    /// [`Self::transform_from_raw_ast`]. Defaults to `ran: false` before any transform, so a caller
    /// that never ran one cannot mistake silence for "nothing to eliminate".
    pub fn left_recursion_elimination_outcome(&self) -> LeftRecursionEliminationOutcome {
        self.left_recursion_elimination.borrow().clone()
    }

    /// Transform raw AST JSON into processed AST format
    pub fn transform_from_raw_ast(
        &self,
        raw_ast_data: &[serde_json::Value],
    ) -> Result<(HashMap<String, ASTNode>, Vec<String>, Option<Annotations>)> {
        crate::pgen_trace_debug!("\n{}", "=".repeat(80));
        crate::pgen_trace_debug!("🔄  AST PIPELINE TRANSFORMATION STARTED");
        crate::pgen_trace_debug!("{}", "=".repeat(80));
        crate::pgen_trace_debug!(
            "📊  Processing {} raw AST elements into structured grammar",
            raw_ast_data.len()
        );
        crate::pgen_trace_debug!("📂  File: {}:{}", file!(), line!());
        crate::pgen_trace_debug!();

        let mut grammar_tree = HashMap::new();
        let mut rule_order = Vec::new();
        let mut annotations = Annotations::default();

        for (rule_idx, rule_data) in raw_ast_data.iter().enumerate() {
            crate::pgen_trace_debug!("   📋  Rule {}/{}", rule_idx + 1, raw_ast_data.len());
            // `ENGINE-UNIVERSAL-SERVICES.136`: the arguments of a trace line are evaluated whether or not the line is
            // rendered; this one serialised each rule twice at every grammar load. Once, and only when it is asked.
            if crate::ast_pipeline::trace_enabled(crate::ast_pipeline::TraceLevel::Debug) {
                let raw_json = rule_data.to_string();
                crate::pgen_trace_debug!(
                    "       Raw JSON: {}{}",
                    raw_json.chars().take(80).collect::<String>(),
                    if raw_json.len() > 80 { "..." } else { "" }
                );
            }
            crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());

            if let Some(rule_array) = rule_data.as_array() {
                if rule_array.is_empty() {
                    crate::pgen_warn!("Skipping empty rule array");
                    crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());
                    crate::pgen_trace_debug!();
                    continue;
                }

                // First element should be ["rule", "rule_name"]
                if let Some(first_elem) = rule_array.first() {
                    if let Some(rule_name) = self.extract_rule_name(first_elem) {
                        crate::pgen_trace_debug!("       ✅  Rule declaration found: '{}' ", rule_name);
                        crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());
                        if !rule_order.contains(&rule_name) {
                            rule_order.push(rule_name.clone());
                        }

                        // Parse the rule content (everything after the rule declaration)
                        let rule_content = &rule_array[1..];
                        crate::pgen_trace_debug!(
                            "       🔍  Parsing {} content elements for rule '{}'",
                            rule_content.len(),
                            rule_name
                        );
                        crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());

                        let parsed_rule = self.parse_rule_content(rule_content)?;

                        crate::pgen_trace_debug!(
                            "       🎯  Rule '{}' successfully transformed to AST",
                            rule_name
                        );
                        crate::pgen_trace_debug!("       Result: {:?}", parsed_rule.ast_node);
                        crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());
                        if self.config.preserve_annotations {
                            if parsed_rule
                                .branch_return_annotations
                                .iter()
                                .any(|entry| entry.is_some())
                            {
                                annotations
                                    .branch_return_annotations
                                    .entry(rule_name.clone())
                                    .or_default()
                                    .extend(parsed_rule.branch_return_annotations.clone());
                            }
                            if parsed_rule.branch_semantic_annotations.len() > 1
                                || parsed_rule
                                    .branch_semantic_annotations
                                    .iter()
                                    .any(|entry| !entry.is_empty())
                            {
                                annotations
                                    .branch_semantic_annotations
                                    .entry(rule_name.clone())
                                    .or_default()
                                    .extend(parsed_rule.branch_semantic_annotations.clone());
                            }
                            if parsed_rule
                                .branch_mid_sequence_semantic_annotations
                                .iter()
                                .any(|entry| !entry.is_empty())
                            {
                                annotations
                                    .branch_mid_sequence_semantic_annotations
                                    .entry(rule_name.clone())
                                    .or_default()
                                    .extend(
                                        parsed_rule
                                            .branch_mid_sequence_semantic_annotations
                                            .clone(),
                                    );
                            }
                            if !parsed_rule.semantic_annotations.is_empty() {
                                annotations
                                    .semantic_annotations
                                    .entry(rule_name.clone())
                                    .or_default()
                                    .extend(parsed_rule.semantic_annotations.clone());
                            }
                            // LEXICAL-ANNOTATIONS.3c — record the rule's before-rule
                            // follow-restriction. A rule may be split across multiple raw
                            // arrays (merged into one OR node above); the directive is
                            // declared once, so first-writer-wins keeps it stable.
                            if let Some(restriction) = &parsed_rule.lexical_follow_restriction {
                                annotations
                                    .lexical_follow_restrictions
                                    .entry(rule_name.clone())
                                    .or_insert_with(|| restriction.clone());
                            }
                        }
                        if let Some(existing_rule) = grammar_tree.get(&rule_name).cloned() {
                            let mut merged_alternatives = Self::as_alternatives(&existing_rule);
                            merged_alternatives
                                .extend(Self::as_alternatives(&parsed_rule.ast_node));
                            grammar_tree
                                .insert(rule_name, Self::build_or_node(merged_alternatives));
                        } else {
                            grammar_tree.insert(rule_name, parsed_rule.ast_node);
                        }
                        crate::pgen_trace_debug!();
                    } else {
                        crate::pgen_error!("Failed to extract rule name from element");
                        crate::pgen_trace_debug!("       Element: {:?}", first_elem);
                        crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());
                        crate::pgen_trace_debug!();
                    }
                } else {
                    crate::pgen_error!("Rule array has no first element");
                    crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());
                    crate::pgen_trace_debug!();
                }
            } else {
                crate::pgen_error!("Rule data is not an array");
                crate::pgen_trace_debug!(
                    "       Data type: {}",
                    std::any::type_name::<serde_json::Value>()
                );
                crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());
                crate::pgen_trace_debug!();
            }
        }

        // GRAMMAR-WELLFORMED.A2.6 — record what the pass DID (or that it never ran), so the linter
        // can derive its verdict from the engine's outcome instead of asserting one.
        let elimination_outcome = if self.config.eliminate_left_recursion {
            self.eliminate_left_recursive_patterns(
                &mut grammar_tree,
                &mut rule_order,
                Some(&mut annotations),
            )
            .map_err(|refusal| anyhow!(refusal))?
        } else {
            crate::pgen_trace_debug!(
                "[mod.rs][transform_from_raw_ast()] ⏭️  Left-recursion elimination disabled by configuration"
            );
            LeftRecursionEliminationOutcome::default()
        };
        *self.left_recursion_elimination.borrow_mut() = elimination_outcome;

        // `ANNOTATION-CONTRACT.15`, slice 2: a template that names a part its alternative does not have is refused
        // here, the one load both backends share, so the interpreter and the generator refuse it alike.
        let overreach =
            grammar_wellformedness::template_slot_overreach(&grammar_tree, &rule_order, &annotations);
        if !overreach.is_empty() {
            return Err(anyhow!("{}", overreach.join("\n")));
        }

        crate::pgen_trace_debug!("🎉  TRANSFORMATION COMPLETE");
        crate::pgen_trace_debug!("📊  Generated grammar with {} rules", grammar_tree.len());
        crate::pgen_trace_debug!("📋  Rule execution order: {:?}", rule_order);
        crate::pgen_trace_debug!("📂  File: {}:{}", file!(), line!());
        crate::pgen_trace_debug!("{}", "=".repeat(80));
        crate::pgen_trace_debug!();

        let annotations = if self.config.preserve_annotations
            && (!annotations.branch_return_annotations.is_empty()
                || !annotations.branch_semantic_annotations.is_empty()
                || !annotations
                    .branch_mid_sequence_semantic_annotations
                    .is_empty()
                || !annotations.semantic_annotations.is_empty()
                // LEXICAL-ANNOTATIONS.3c — a grammar that declares only lexical
                // follow-restrictions (no other annotations) must still surface its
                // `Annotations` so the generator can consume the restriction.
                || !annotations.lexical_follow_restrictions.is_empty())
        {
            Some(annotations)
        } else {
            None
        };

        Ok((grammar_tree, rule_order, annotations))
    }

    /// Returns the pass's own [`LeftRecursionEliminationOutcome`] (GRAMMAR-WELLFORMED.A2.6) — which
    /// base rules it rewrote and which direct alternatives it normalized. That record is the only
    /// sound basis for a downstream claim about whether a given cycle is handled.
    fn eliminate_left_recursive_patterns(
        &self,
        grammar_tree: &mut HashMap<String, ASTNode>,
        rule_order: &mut Vec<String>,
        mut annotations: Option<&mut Annotations>,
    ) -> std::result::Result<LeftRecursionEliminationOutcome, String> {
        crate::pgen_trace_debug!(
            "[mod.rs][eliminate_left_recursive_patterns()] 🔧 Starting left-recursion elimination pass"
        );
        // Take a snapshot of the user's grammar-author-written branch return
        // annotations BEFORE any LR-elim migration. Strategy 3a's annotation
        // rewrite migrates per-branch annotations from base rules to
        // `*_lr_base` helpers; the inventory contract should still surface
        // the original layout so grammar authors recognise their own
        // annotations and the pre-LR-elim crosscheck against the frontend
        // raw_ast JSON stays valid.
        if let Some(annotations_ref) = annotations.as_deref_mut() {
            if annotations_ref
                .pre_lr_elim_branch_return_annotations
                .is_none()
            {
                annotations_ref.pre_lr_elim_branch_return_annotations =
                    Some(annotations_ref.branch_return_annotations.clone());
            }
        }
        // GRAMMAR-WELLFORMED.A2.5 / SV-CORPUS-GRAD.13c.2a.2 — normalize DIRECT left recursion
        // into the INDIRECT wrapper shape BEFORE planning. Runs after the pre-LR-elim snapshot
        // above so the inventory still reports the grammar author's own annotation layout.
        let normalized_direct = self.normalize_direct_left_recursive_alternatives(
            grammar_tree,
            rule_order,
            annotations.as_deref_mut(),
        );
        if !normalized_direct.is_empty() {
            crate::pgen_trace_debug!(
                "[mod.rs][eliminate_left_recursive_patterns()] 🔁 Normalized {} DIRECTLY left-recursive alternative(s) into the wrapper shape",
                normalized_direct.len()
            );
        }

        let original_order = rule_order.clone();
        let mut transformed_rules = HashSet::new();
        let mut transformation_count = 0usize;
        // A2.6 — the base rules this pass actually rewrites, in pass order (`original_order`, never
        // the HashMap, so the record is as deterministic as the codegen it describes).
        let mut eliminated_base_rules: Vec<String> = Vec::new();

        for rule_name in original_order {
            if transformed_rules.contains(&rule_name) {
                continue;
            }

            let Some(plan) = self.detect_left_recursive_chain_plan(&rule_name, grammar_tree) else {
                continue;
            };

            crate::pgen_trace_debug!(
                "[mod.rs][eliminate_left_recursive_patterns()] ✅ Rewriting left-recursive chain for rule '{}' via helper '{}' ({} wrapper rules)",
                plan.base_rule,
                plan.helper_base_rule,
                plan.wrapper_rules.len()
            );

            self.apply_left_recursive_chain_plan(
                &plan,
                grammar_tree,
                rule_order,
                annotations.as_deref_mut(),
            )?;
            transformation_count += 1;
            eliminated_base_rules.push(plan.base_rule.clone());
            transformed_rules.insert(plan.base_rule.clone());
            for (_orig_idx, wrapper_rule, _suffix) in &plan.wrapper_rules {
                transformed_rules.insert(wrapper_rule.clone());
            }
            transformed_rules.insert(plan.helper_base_rule.clone());
        }

        // ENGINE-UNIVERSAL-SERVICES.13 — INDIRECT left recursion, on what the one-hop planner above
        // left behind. It runs AFTER that planner (and before the retraction below) for two
        // reasons: the direct normalization can turn an inline self-reference into the wrapper
        // shape this pass would otherwise see as a route, and its survey reads the POST-elimination
        // grammar, which is the same view `--lint-grammar` reports.
        let indirect = if self.config.eliminate_indirect_left_recursion {
            // ⛔ `.17` slice 8 — TWO doors, and the shipped one is the `else` branch of a flag no
            // `make` target sets. Keeping them as separate entry points (rather than one function
            // taking the admission) is deliberate: the shipped call site names the shipped policy,
            // so changing what ships is an edit to `indirect_lr_elimination`'s own criterion and
            // cannot happen by a caller passing a different argument.
            // ⛔⛔ `.17` slice 9 — the DIRECTION inverted and the structure did not. The `if` branch
            // held the opt-in WIDENER while the narrow admission shipped; it now holds the opt-in
            // NARROWER while the guarded admission ships. Whichever way the policy points, the
            // deliverable path is the branch that names no flag.
            if self.config.indirect_lr_admit_starvation_safe_only {
                indirect_lr_elimination::eliminate_indirect_left_recursion_admitting_starvation_safe_only(
                    grammar_tree,
                    rule_order,
                    annotations.as_deref_mut(),
                )
            } else {
                indirect_lr_elimination::eliminate_indirect_left_recursion(
                    grammar_tree,
                    rule_order,
                    annotations.as_deref_mut(),
                )
            }
        } else {
            crate::pgen_trace_debug!(
                "[mod.rs][eliminate_left_recursive_patterns()] ⏭️  INDIRECT left-recursion elimination disabled by configuration"
            );
            indirect_lr_elimination::IndirectEliminationOutcome::default()
        };

        let retracted = Self::retract_consumed_normalization_rules(
            &normalized_direct,
            grammar_tree,
            rule_order,
            annotations.as_deref_mut(),
        );
        if retracted > 0 {
            crate::pgen_trace_debug!(
                "[mod.rs][eliminate_left_recursive_patterns()] 🧹 Retracted {} consumed normalization rule(s) — the planner inlined them, so leaving them defined would publish useless symbols",
                retracted
            );
        }

        crate::pgen_trace_debug!(
            "[mod.rs][eliminate_left_recursive_patterns()] 🏁 Completed left-recursion elimination pass ({} transformations)",
            transformation_count
        );

        Ok(LeftRecursionEliminationOutcome {
            ran: true,
            eliminated_base_rules,
            normalized_direct_alternatives: normalized_direct,
            indirect_eliminated_base_rules: indirect.eliminated_base_rules,
            indirect_clone_rules: indirect.synthesized_clone_rules,
            indirect_refusals: indirect.refusals,
            indirect_guard_chains: indirect.synthesized_guards,
        })
    }

    /// GRAMMAR-WELLFORMED.A2.5 — delete the synthetic `<rule>_lr_altN` rules the normalization
    /// created **once the planner has consumed them**. Returns how many were retracted.
    ///
    /// ⛔ WHY THIS IS NOT OPTIONAL. `apply_left_recursive_chain_plan` *rewrites* the wrapper rules it
    /// eliminates rather than deleting them: the base rule becomes `base ( suffix )*` and stops
    /// referencing its wrappers, which leaves each wrapper defined but reachable from nothing. For an
    /// author-written wrapper that is merely untidy — the name is the author's and something may still
    /// name it. For a rule the ENGINE invented one pass earlier it is a defect: nothing outside this
    /// module knows the name exists, so a leftover is a **useless symbol** in the Hopcroft-Ullman
    /// sense, emitted as dead parser code and counted against the syntax-closure contract's
    /// `max_unreachable_rules`. Measured on SystemVerilog before this retraction: 4 normalized
    /// alternatives ⇒ `unreachable_rules=4`, failing `sv_syntax_closure_gate` against a hard-won
    /// `max_unreachable_rules=0`. ⭐ Raising that cap to admit engine litter is precisely the move
    /// the project forbids — a cap is never raised to land content.
    ///
    /// The retraction is safe because it runs **after** planning: `apply_left_recursive_chain_plan`
    /// has already baked each alternative's annotation into the base rule's `_pgen_lr_chain`
    /// templates, so the fold no longer needs the rule these templates came from.
    ///
    /// ⭐ The condition is *unreferenced*, never *unreachable-from-entry*. A synthetic rule that some
    /// surviving body still names is kept, so a plan that did not apply — or applied partially —
    /// leaves a working grammar rather than a dangling reference. The fixed point matters for the
    /// same reason: retracting one rule can orphan another that only it named.
    ///
    /// ⭐ `ANNOTATION-CONTRACT.17`: a retracted rule's annotations go with it. Until 2026-12-22 its templates stayed in
    /// `branch_return_annotations`, and the validator reported each as the template of a missing rule
    /// (`W_RET_RULE_NOT_FOUND`, 19 on SystemVerilog, each naming a `<rule>_lr_alt<N>` no author wrote). The snapshot
    /// `pre_lr_elim_branch_return_annotations` is the inventory's and is left as it is.
    fn retract_consumed_normalization_rules(
        synthesized: &[String],
        grammar_tree: &mut HashMap<String, ASTNode>,
        rule_order: &mut Vec<String>,
        annotations: Option<&mut Annotations>,
    ) -> usize {
        if synthesized.is_empty() {
            return 0;
        }
        let mut retracted: HashSet<String> = HashSet::new();
        loop {
            let mut referenced: HashSet<String> = HashSet::new();
            // Iterate `rule_order`, never the HashMap — the codegen byte-determinism discipline.
            for rule_name in rule_order.iter() {
                if retracted.contains(rule_name) {
                    continue;
                }
                if let Some(body) = grammar_tree.get(rule_name) {
                    grammar_wellformedness::collect_node_rule_refs(body, &mut referenced);
                }
            }
            let newly: Vec<String> = synthesized
                .iter()
                .filter(|name| !retracted.contains(*name) && !referenced.contains(*name))
                .cloned()
                .collect();
            if newly.is_empty() {
                break;
            }
            retracted.extend(newly);
        }
        for rule_name in &retracted {
            grammar_tree.remove(rule_name);
        }
        rule_order.retain(|rule_name| !retracted.contains(rule_name));
        if let Some(annotations) = annotations {
            for rule_name in &retracted {
                annotations.branch_return_annotations.remove(rule_name);
                annotations.branch_semantic_annotations.remove(rule_name);
                annotations.branch_mid_sequence_semantic_annotations.remove(rule_name);
                annotations.semantic_annotations.remove(rule_name);
                annotations.lexical_follow_restrictions.remove(rule_name);
            }
        }
        retracted.len()
    }

    /// GRAMMAR-WELLFORMED.A2.5 — rewrite every **directly** left-recursive alternative into the
    /// **indirect wrapper** shape, which is the only shape `detect_left_recursive_chain_plan`
    /// recognizes. Returns how many alternatives were normalized.
    ///
    /// ⛔ WHY THIS EXISTS. The planner matches an alternative that is a *bare rule reference* to a
    /// rule which itself begins with the base rule. A self-reference written **inline in the
    /// choice** — the way every language standard's Annex A writes `expr ::= expr op expr | …` —
    /// matches none of that, so the alternative reached codegen intact and the runtime cycle guard
    /// met it at the seed position and **rejected** it. It did not "handle" the recursion; the
    /// alternative was simply DEAD CODE that still parsed its operands, so the construct looked
    /// supported until something had to follow the first operand. Measured on the raw IEEE
    /// 1800-2017 Annex A transcription: **9 dead alternatives across 3 rules**
    /// (`select_expression` 3 of 8, `sequence_expr` 5 of 12, `block_event_expression` 1 of 3).
    ///
    /// ⭐ The rewrite is a NORMALIZATION, not a second elimination path. A direct alternative is
    /// mechanically the wrapper shape with the wrapper inlined, so hoisting the alternative's body
    /// into a synthetic rule and leaving a bare reference behind lets the existing, tested planner
    /// and its `_pgen_lr_chain` annotation machinery do all the work — which is also what keeps the
    /// resulting AST *left-nested* and faithful to the standard's binary production, rather than
    /// the flat chain a hand-written `seed ( continuation )*` grammar rewrite would produce.
    ///
    /// The hoisted body is moved **verbatim**, so the author's `$N` indices still address their
    /// original positions (`$1` = the self-reference, `$2…` = the suffix), which is the same
    /// invariant `apply_left_recursive_chain_plan`'s flatten path preserves for real wrapper rules.
    ///
    /// Returns the synthetic rule names it created, in creation order, so
    /// [`Self::retract_consumed_normalization_rules`] can delete the ones the planner inlines.
    fn normalize_direct_left_recursive_alternatives(
        &self,
        grammar_tree: &mut HashMap<String, ASTNode>,
        rule_order: &mut Vec<String>,
        mut annotations: Option<&mut Annotations>,
    ) -> Vec<String> {
        let mut normalized: Vec<String> = Vec::new();
        // Iterate `rule_order`, never the HashMap: codegen must be byte-deterministic.
        for rule_name in rule_order.clone() {
            let Some(ASTNode::Or { alternatives }) = grammar_tree.get(&rule_name) else {
                continue;
            };
            if alternatives.len() < 2 {
                continue;
            }
            // Own the alternatives before consulting `grammar_tree` again below: the seed count
            // has to ask the PLANNER's question, which reads other rules' bodies.
            let alternatives = alternatives.clone();

            let mut direct_indices: Vec<usize> = Vec::new();
            let mut seed_alternatives = 0usize;
            for (index, alternative) in alternatives.iter().enumerate() {
                let is_direct = match alternative {
                    ASTNode::Sequence { elements } => {
                        Self::sequence_suffix_if_prefixed_with_rule(elements, &rule_name).is_some()
                    }
                    _ => false,
                };
                if is_direct {
                    direct_indices.push(index);
                    continue;
                }
                // ⛔⛔ AN ALTERNATIVE THE PLANNER WILL TREAT AS A WRAPPER IS LEFT-RECURSIVE TOO, AND
                // COUNTING IT AS A SEED IS WHAT BROKE THE GUARD BELOW (`ENGINE-UNIVERSAL-SERVICES.23`).
                // A bare reference to a rule whose body starts with `rule_name` recurses through one
                // hop; it derives nothing on its own.
                if !Self::alternative_is_left_recursive(&rule_name, alternative, grammar_tree) {
                    seed_alternatives += 1;
                }
            }
            // ⛔ A rule whose alternatives are ALL left-recursive derives nothing, and hoisting its
            // alternatives would only move the non-termination behind a helper rule. That belongs
            // to the linter's `non_terminating` error, so leave it visible where it is.
            //
            // ⭐ THE MIXED CASE USED TO ESCAPE THIS GUARD, and the cost was a diagnostic naming a
            // rule the author cannot edit. For `expr := expr "+" term | mulwrap` with
            // `mulwrap := expr "*" term`, the bare `mulwrap` reference counted as a seed, so the
            // guard did not fire and `expr_lr_alt1` was hoisted. The planner then classified BOTH
            // alternatives as wrappers, left `base_alternatives` empty, returned `None`, and never
            // consumed the hoist — so the well-formedness error listed the synthetic name alongside
            // the author's own non-terminating rules. The hoist was dead work whose only observable
            // effect was that noise.
            if direct_indices.is_empty() || seed_alternatives == 0 {
                continue;
            }

            let mut rewritten = alternatives.clone();
            for index in direct_indices {
                let wrapper_rule = Self::allocate_synthetic_rule_name(
                    format!("{}_lr_alt{}", rule_name, index + 1),
                    grammar_tree,
                );
                grammar_tree.insert(wrapper_rule.clone(), rewritten[index].clone());
                rewritten[index] = Self::make_rule_reference_node(&wrapper_rule);
                if let Some(annotations) = annotations.as_deref_mut() {
                    Self::hoist_branch_annotations(annotations, &rule_name, index, &wrapper_rule);
                }
                match rule_order.iter().position(|name| name == &rule_name) {
                    Some(position) => rule_order.insert(position, wrapper_rule.clone()),
                    None => rule_order.push(wrapper_rule.clone()),
                }
                normalized.push(wrapper_rule);
            }
            grammar_tree.insert(rule_name.clone(), Self::build_or_node(rewritten));
        }
        normalized
    }

    /// Move `base_rule`'s branch-`index` annotations onto `wrapper_rule` as its only branch.
    ///
    /// The alternative left behind is a bare rule reference, which is AST-transparent — it adds no
    /// wrapper node — so clearing the base entry keeps the emitted shape identical to what the
    /// author wrote, and the annotation rides the hoisted body where its `$N` indices still resolve.
    fn hoist_branch_annotations(
        annotations: &mut Annotations,
        base_rule: &str,
        index: usize,
        wrapper_rule: &str,
    ) {
        if let Some(branches) = annotations.branch_return_annotations.get_mut(base_rule) {
            if let Some(entry) = branches.get_mut(index) {
                let hoisted = entry.take();
                if hoisted.is_some() {
                    annotations
                        .branch_return_annotations
                        .insert(wrapper_rule.to_string(), vec![hoisted]);
                }
            }
        }
        if let Some(branches) = annotations.branch_semantic_annotations.get_mut(base_rule) {
            if let Some(entry) = branches.get_mut(index) {
                let hoisted = std::mem::take(entry);
                if !hoisted.is_empty() {
                    annotations
                        .branch_semantic_annotations
                        .insert(wrapper_rule.to_string(), vec![hoisted]);
                }
            }
        }
        if let Some(branches) = annotations
            .branch_mid_sequence_semantic_annotations
            .get_mut(base_rule)
        {
            if let Some(entry) = branches.get_mut(index) {
                let hoisted = std::mem::take(entry);
                if !hoisted.is_empty() {
                    annotations
                        .branch_mid_sequence_semantic_annotations
                        .insert(wrapper_rule.to_string(), vec![hoisted]);
                }
            }
        }
    }

    fn detect_left_recursive_chain_plan(
        &self,
        rule_name: &str,
        grammar_tree: &HashMap<String, ASTNode>,
    ) -> Option<LeftRecursiveChainPlan> {
        let rule_node = grammar_tree.get(rule_name)?;
        let rule_alternatives = Self::as_alternatives(rule_node);
        if rule_alternatives.is_empty() {
            return None;
        }

        let mut base_alternatives: Vec<(usize, ASTNode)> = Vec::new();
        let mut wrapper_rules: Vec<(usize, String, ASTNode)> = Vec::new();

        for (orig_idx, alternative) in rule_alternatives.iter().enumerate() {
            if let Some(wrapper_rule) = Self::extract_rule_reference_name(alternative) {
                if let Some(wrapper_suffix) =
                    Self::extract_wrapper_suffix(rule_name, &wrapper_rule, grammar_tree)
                {
                    wrapper_rules.push((orig_idx, wrapper_rule, wrapper_suffix));
                    continue;
                }
            }
            base_alternatives.push((orig_idx, alternative.clone()));
        }

        if wrapper_rules.is_empty() || base_alternatives.is_empty() {
            return None;
        }
        // ⛔⛔ A "BASE" ALTERNATIVE THAT IS ITSELF LEFT-RECURSIVE IS NOT A SEED, AND BUILDING A PLAN
        // ON ONE INVENTS A RULE NAME THE AUTHOR CANNOT EDIT (`ENGINE-UNIVERSAL-SERVICES.23`).
        // Normally the normalizer has already hoisted every inline direct alternative into a wrapper
        // before this runs, so nothing here can be left-recursive — except in the one case where its
        // guard deliberately declined to hoist: a rule with NO genuine seed. Then the inline
        // alternative lands in `base_alternatives`, the plan moves it into `<rule>_lr_base`, and the
        // well-formedness error that must follow names that synthetic rule instead of the author's.
        // ⇒ refuse, and let the non-termination be reported where the author wrote it.
        if base_alternatives
            .iter()
            .all(|(_, alternative)| Self::alternative_is_left_recursive(rule_name, alternative, grammar_tree))
        {
            return None;
        }

        let suffix_alternative = Self::build_or_node(
            wrapper_rules
                .iter()
                .map(|(_, _, suffix)| suffix.clone())
                .collect(),
        );

        let helper_base_rule =
            Self::allocate_synthetic_rule_name(format!("{}_lr_base", rule_name), grammar_tree);
        let helper_suffix_rule =
            Self::allocate_synthetic_rule_name(format!("{}_lr_suffix", rule_name), grammar_tree);

        Some(LeftRecursiveChainPlan {
            base_rule: rule_name.to_string(),
            helper_base_rule,
            helper_suffix_rule,
            base_alternatives,
            wrapper_rules,
            suffix_alternative,
        })
    }

    fn apply_left_recursive_chain_plan(
        &self,
        plan: &LeftRecursiveChainPlan,
        grammar_tree: &mut HashMap<String, ASTNode>,
        rule_order: &mut Vec<String>,
        annotations: Option<&mut Annotations>,
    ) -> std::result::Result<(), String> {
        // `ENGINE-UNIVERSAL-SERVICES.168`: with `@operator_levels`, an alternative that ends in the rule ends in its
        // operand rule instead, so the steps stay one flat list for the fold to group.
        let levels: Option<Vec<unified_return_ast::ChainLevelEntry>> = match annotations
            .as_deref()
            .and_then(|annotations| lr_chain_fold::declared_operator_levels(annotations, &plan.base_rule))
        {
            Some(Ok(table)) => Some(table),
            Some(Err(refusal)) => return Err(refusal),
            None => None,
        };
        let flat_plan;
        let plan = if levels.is_some() {
            flat_plan = Self::with_operand_ends(plan);
            &flat_plan
        } else {
            plan
        };
        let helper_base_ref = Self::make_rule_reference_node(&plan.helper_base_rule);

        // Strategy 3a only kicks in when annotations are in scope. When they
        // are, the suffix Or is hoisted into a `<base>_lr_suffix` helper rule
        // so per-branch annotations carrying `alt_index`/`captures` can ride
        // each suffix iteration. When annotations are not preserved, keep the
        // legacy inline Quantified(suffix_alternative) shape.
        let want_chain_annotations = annotations.is_some();
        let suffix_element_node = if want_chain_annotations {
            Self::make_rule_reference_node(&plan.helper_suffix_rule)
        } else {
            plan.suffix_alternative.clone()
        };
        let suffix_repetition = ASTNode::Quantified {
            element: Box::new(suffix_element_node),
            quantifier: "*".to_string(),
        };

        let rewritten_base_rule =
            Self::build_sequence_node(vec![helper_base_ref.clone(), suffix_repetition.clone()]);
        grammar_tree.insert(plan.base_rule.clone(), rewritten_base_rule);

        // Track each wrapper rule's ORIGINAL body length so we can compute
        // where the appended `suffix_repetition` lives ($N where N is one
        // past the original body length) — this becomes the `suffixes:` $-ref
        // in the wrapper rule's synthetic `_pgen_lr_chain` annotation.
        let mut wrapper_original_body_lengths: Vec<usize> =
            Vec::with_capacity(plan.wrapper_rules.len());
        for (_orig_idx, wrapper_rule, wrapper_suffix) in &plan.wrapper_rules {
            // Flatten wrapper_suffix's elements into the outer Sequence rather
            // than nesting it. This preserves the original 1-based `$N`
            // element-index convention in any inline return annotation
            // attached to this wrapper rule. Without flattening, the rewritten
            // rule body becomes `Sequence([helper_base_ref, wrapper_suffix,
            // suffix_repetition])` — three top-level elements regardless of
            // the original body length — and the grammar author's `$3`
            // reference (intended for, say, `identifier` in
            // `accessor_base '.' identifier`) ends up pointing at the
            // synthetic `suffix_repetition` instead. Flattening preserves the
            // original element positions; the only NEW element is the
            // tail-position `suffix_repetition` whose index is past the
            // original body's range.
            let mut flat_elements: Vec<ASTNode> = Vec::new();
            flat_elements.push(helper_base_ref.clone());
            let suffix_element_count = match wrapper_suffix {
                ASTNode::Sequence { elements } => {
                    flat_elements.extend(elements.iter().cloned());
                    elements.len()
                }
                other => {
                    flat_elements.push(other.clone());
                    1
                }
            };
            // Original body length = LR-self-ref (1) + suffix elements.
            wrapper_original_body_lengths.push(1 + suffix_element_count);
            flat_elements.push(suffix_repetition.clone());
            let rewritten_wrapper = Self::build_sequence_node(flat_elements);
            grammar_tree.insert(wrapper_rule.clone(), rewritten_wrapper);
        }

        let helper_base_ast = Self::build_or_node(
            plan.base_alternatives
                .iter()
                .map(|(_, alt)| alt.clone())
                .collect(),
        );
        grammar_tree.insert(plan.helper_base_rule.clone(), helper_base_ast);

        if !rule_order.contains(&plan.helper_base_rule) {
            if let Some(base_pos) = rule_order.iter().position(|name| name == &plan.base_rule) {
                rule_order.insert(base_pos, plan.helper_base_rule.clone());
            } else {
                rule_order.push(plan.helper_base_rule.clone());
            }
        }

        if want_chain_annotations {
            grammar_tree
                .insert(plan.helper_suffix_rule.clone(), plan.suffix_alternative.clone());
            if !rule_order.contains(&plan.helper_suffix_rule) {
                if let Some(base_pos) = rule_order.iter().position(|name| name == &plan.base_rule)
                {
                    rule_order.insert(base_pos, plan.helper_suffix_rule.clone());
                } else {
                    rule_order.push(plan.helper_suffix_rule.clone());
                }
            }
        }

        if let Some(annotations) = annotations {
            // `ENGINE-UNIVERSAL-SERVICES.170`: the rules written here exist where the rule exists.
            let made: Vec<&str> = [plan.helper_base_rule.as_str(), plan.helper_suffix_rule.as_str()]
                .into_iter()
                .chain(plan.wrapper_rules.iter().map(|(_, name, _)| name.as_str()))
                .filter(|name| !name.is_empty())
                .collect();
            Self::copy_rule_profiles(annotations, &plan.base_rule, &made);
            self.rewrite_lr_chain_annotations(
                plan,
                &wrapper_original_body_lengths,
                annotations,
                levels.as_deref(),
            )?;
        }
        Ok(())
    }

    /// Strategy 3a annotation rewrite. Mutates `annotations` to:
    ///
    /// - Migrate per-branch annotations from `plan.base_rule` (whose original
    ///   Or has been replaced by a Sequence) onto `helper_base_rule` at the
    ///   surviving alternatives' new branch indices.
    /// - Replace `plan.base_rule`'s branch annotations with a single synthetic
    ///   `_pgen_lr_chain` entry whose `initial: $1`, `suffixes: $2`, and
    ///   `wrapper_specs` carry the chain-fold metadata.
    /// - Replace each wrapper rule's branch[0] annotation with a synthetic
    ///   `_pgen_lr_chain` entry whose `initial` embeds the wrapper's original
    ///   parsed AST verbatim (with `$1..$N` still meaning the wrapper's
    ///   original body positions — the flatten path preserved them) and
    ///   whose `suffixes` reads from the trailing `suffix_repetition`.
    /// - Add per-branch `_pgen_lr_chain_alt` annotations to `helper_suffix_rule`,
    ///   one per branch, that emit `{alt_index, captures: [$1, .., $M]}`.
    ///
    /// Synthetic entries (those with `annotation_type == "_pgen_lr_chain_synthetic"`)
    /// are skipped by the inventory builder so the grammar's tracked
    /// declared-annotation contract stays stable across this rewrite.
    fn rewrite_lr_chain_annotations(
        &self,
        plan: &LeftRecursiveChainPlan,
        wrapper_original_body_lengths: &[usize],
        annotations: &mut Annotations,
        levels: Option<&[unified_return_ast::ChainLevelEntry]>,
    ) -> std::result::Result<(), String> {
        // `ENGINE-UNIVERSAL-SERVICES.193`: a refusal of the grammar is returned, never panicked, so a caller gets an
        // error (the command line exits non-zero with the message; `interpret_parse` returns it).
        // ---- 1. Migrate base_rule's per-branch annotations to helper_base_rule.
        // The base rule's branch_return_annotations Vec was indexed against
        // the original Or's branch positions. After LR-elim, helper_base_rule
        // owns the surviving non-LR alternatives; its branch indices are the
        // positions in plan.base_alternatives, in order.
        let original_base_branches = annotations
            .branch_return_annotations
            .remove(&plan.base_rule)
            .unwrap_or_default();
        let migrated_helper_base_branches: Vec<Option<BranchAnnotation>> = plan
            .base_alternatives
            .iter()
            .map(|(orig_idx, _)| {
                original_base_branches
                    .get(*orig_idx)
                    .cloned()
                    .unwrap_or(None)
            })
            .collect();
        if migrated_helper_base_branches.iter().any(|e| e.is_some()) {
            annotations
                .branch_return_annotations
                .insert(plan.helper_base_rule.clone(), migrated_helper_base_branches);
        }

        // ---- 2. Compute wrapper_specs (one entry per branch of the suffix Or).
        // For each wrapper rule, its wrapper_suffix may be a Sequence (single
        // suffix branch) or another shape; we expand each into one or more
        // alts in suffix order. alt_index runs sequentially across wrappers.
        let mut wrapper_specs: Vec<unified_return_ast::LrChainWrapperSpec> = Vec::new();
        let mut alt_index_cursor = 0usize;
        // Track per-helper-suffix-branch the matching wrapper's original body
        // length and elements count for capture annotation generation.
        let mut suffix_branch_metadata: Vec<usize> = Vec::new(); // captures count per branch
        for ((_orig_idx, wrapper_rule, wrapper_suffix), wrapper_body_len) in plan
            .wrapper_rules
            .iter()
            .zip(wrapper_original_body_lengths.iter())
        {
            let wrapper_branch_annotation: UnifiedReturnAST = annotations
                .branch_return_annotations
                .get(wrapper_rule)
                .and_then(|branches| branches.get(0).cloned().flatten())
                .and_then(|ann| ann.parsed_ast)
                .unwrap_or(UnifiedReturnAST::PositionalRef { index: 1 });

            let branch_element_counts: Vec<usize> = match wrapper_suffix {
                ASTNode::Or { alternatives } => alternatives
                    .iter()
                    .map(|alt| match alt {
                        ASTNode::Sequence { elements } => elements.len(),
                        _ => 1,
                    })
                    .collect(),
                ASTNode::Sequence { elements } => vec![elements.len()],
                _ => vec![1],
            };
            let branch_bodies: Vec<&ASTNode> = match wrapper_suffix {
                ASTNode::Or { alternatives } => alternatives.iter().collect(),
                other => vec![other],
            };
            for (elem_count, branch_body) in branch_element_counts.iter().zip(branch_bodies) {
                let operator = match levels {
                    None => None,
                    Some(table) => {
                        let elements: &[ASTNode] = match branch_body {
                            ASTNode::Sequence { elements } => elements,
                            other => std::slice::from_ref(other),
                        };
                        let binary = elements
                            .last()
                            .and_then(Self::extract_rule_reference_name)
                            .is_some_and(|name| name == plan.helper_base_rule);
                        let own_kind = match &wrapper_branch_annotation {
                            UnifiedReturnAST::Object { properties } => match properties.get("kind").map(|value| value.as_ref()) {
                                Some(UnifiedReturnAST::StringLiteral { value }) => Some(value.as_str()),
                                _ => None,
                            },
                            _ => None,
                        };
                        let operator_at = elements
                            .iter()
                            .position(|element| !matches!(element, ASTNode::Lookahead { .. }))
                            .unwrap_or(0);
                        let operator_kinds: Option<Vec<String>> = elements
                            .get(operator_at)
                            .and_then(Self::extract_rule_reference_name)
                            .and_then(|name| annotations.branch_return_annotations.get(&name))
                            .and_then(|branches| {
                                branches
                                    .iter()
                                    .map(|branch| match branch.as_ref().and_then(|branch| branch.parsed_ast.as_ref()) {
                                        Some(UnifiedReturnAST::Object { properties }) => {
                                            match properties.get("kind").map(|value| value.as_ref()) {
                                                Some(UnifiedReturnAST::StringLiteral { value }) => Some(value.clone()),
                                                _ => None,
                                            }
                                        }
                                        _ => None,
                                    })
                                    .collect()
                            });
                        match lr_chain_fold::chain_operator(
                            &plan.base_rule,
                            alt_index_cursor,
                            binary,
                            operator_at,
                            own_kind,
                            operator_kinds.as_deref(),
                            table,
                        ) {
                            Ok(operator) => Some(operator),
                            Err(refusal) => return Err(refusal),
                        }
                    }
                };
                wrapper_specs.push(unified_return_ast::LrChainWrapperSpec {
                    alt_index: alt_index_cursor,
                    original_body_length: *wrapper_body_len,
                    annotation_template: wrapper_branch_annotation.clone(),
                    operator,
                });
                suffix_branch_metadata.push(*elem_count);
                alt_index_cursor += 1;
            }
        }

        // ---- 2b. ENGINE-UNIVERSAL-SERVICES.8 — refuse, at GENERATION time, any
        // wrapper template the chain fold cannot express. Before `.8` an
        // unfoldable template silently produced a wrong AST; now it names the
        // rule and the construct and stops the build.
        if let Err(refusal) =
            lr_chain_fold::validate_chain_templates(&plan.base_rule, &wrapper_specs)
        {
            return Err(refusal);
        }

        // ---- 3. Build the synthetic chain-fold annotation that's attached as
        // the rewritten annotation. `wrapper_specs` is shared across base_rule
        // and all wrapper rules.
        let make_chain_annotation = |initial: UnifiedReturnAST, suffix_position: usize| {
            UnifiedReturnAST::LrChainFold {
                initial: Box::new(initial),
                suffixes: Box::new(UnifiedReturnAST::PositionalRef {
                    index: suffix_position,
                }),
                specs: wrapper_specs.clone(),
            }
        };

        // ---- 4. Replace base_rule's annotation with a single synthetic
        // _pgen_lr_chain entry. The base rule's rewritten body is
        // `[helper_base_ref, suffix_repetition]`, so initial = $1 and
        // suffixes = $2.
        let base_chain_ast =
            make_chain_annotation(UnifiedReturnAST::PositionalRef { index: 1 }, 2);
        annotations.branch_return_annotations.insert(
            plan.base_rule.clone(),
            vec![Some(BranchAnnotation {
                annotation_type: "_pgen_lr_chain_synthetic".to_string(),
                annotation_content: String::new(),
                parsed_ast: Some(base_chain_ast),
            })],
        );

        // ---- 5. Replace each wrapper rule's branch[0] annotation with a
        // synthetic _pgen_lr_chain entry that wraps the original. We KEEP
        // the original `annotation_content` and `annotation_type` so the
        // emitted return-annotation inventory continues to surface the
        // grammar-author-written text and its declared type — the rewrite
        // is invisible to the contract gate. Only `parsed_ast` flips to the
        // chain shape (which is what codegen consumes).
        for ((_orig_idx, wrapper_rule, _suffix), wrapper_body_len) in plan
            .wrapper_rules
            .iter()
            .zip(wrapper_original_body_lengths.iter())
        {
            let suffix_position = wrapper_body_len + 1;
            let wrapper_branches = annotations
                .branch_return_annotations
                .entry(wrapper_rule.clone())
                .or_insert_with(|| vec![None]);
            if wrapper_branches.is_empty() {
                wrapper_branches.push(None);
            }
            let original_initial = wrapper_branches[0]
                .as_ref()
                .and_then(|ann| ann.parsed_ast.clone())
                .unwrap_or(UnifiedReturnAST::PositionalRef { index: 1 });
            let chain_ast = make_chain_annotation(original_initial, suffix_position);
            let (preserved_type, preserved_content) = match &wrapper_branches[0] {
                Some(existing) => (
                    existing.annotation_type.clone(),
                    existing.annotation_content.clone(),
                ),
                None => (
                    "_pgen_lr_chain_synthetic".to_string(),
                    String::new(),
                ),
            };
            wrapper_branches[0] = Some(BranchAnnotation {
                annotation_type: preserved_type,
                annotation_content: preserved_content,
                parsed_ast: Some(chain_ast),
            });
        }

        // ---- 6. Add per-branch annotations to helper_suffix_rule so each
        // suffix iteration emits `{type: "_pgen_lr_chain_alt", alt_index,
        // captures: [$1, .., $M]}` at runtime — the shape the walker's
        // chain fold step consumes.
        let suffix_branch_annotations: Vec<Option<BranchAnnotation>> = suffix_branch_metadata
            .iter()
            .enumerate()
            .map(|(alt_index, captures_count)| {
                let mut props: std::collections::HashMap<String, Box<UnifiedReturnAST>> =
                    std::collections::HashMap::new();
                props.insert(
                    "type".to_string(),
                    Box::new(UnifiedReturnAST::StringLiteral {
                        value: lr_chain_fold::CHAIN_ALT_TYPE_MARKER.to_string(),
                    }),
                );
                props.insert(
                    "alt_index".to_string(),
                    Box::new(UnifiedReturnAST::NumberLiteral {
                        value: unified_return_ast::NumberValue::Int(alt_index as i64),
                    }),
                );
                let captures_array_elements: Vec<UnifiedReturnAST> = (1..=*captures_count)
                    .map(|i| UnifiedReturnAST::PositionalRef { index: i })
                    .collect();
                props.insert(
                    "captures".to_string(),
                    Box::new(UnifiedReturnAST::Array {
                        elements: captures_array_elements,
                    }),
                );
                Some(BranchAnnotation {
                    annotation_type: "_pgen_lr_chain_synthetic".to_string(),
                    annotation_content: String::new(),
                    parsed_ast: Some(UnifiedReturnAST::Object { properties: props }),
                })
            })
            .collect();
        if !suffix_branch_annotations.is_empty() {
            annotations
                .branch_return_annotations
                .insert(plan.helper_suffix_rule.clone(), suffix_branch_annotations);
        }
        Ok(())
    }

    /// `ENGINE-UNIVERSAL-SERVICES.168`: the plan with each step's last part, where it is the rule itself, read as the operand
    /// rule (`<rule>_lr_base`). The steps then stay one flat list, and the fold groups them by the declared levels.
    fn with_operand_ends(plan: &LeftRecursiveChainPlan) -> LeftRecursiveChainPlan {
        let operand = Self::make_rule_reference_node(&plan.helper_base_rule);
        let end = |node: &ASTNode| -> ASTNode {
            let swap = |elements: &[ASTNode]| -> Vec<ASTNode> {
                let mut elements = elements.to_vec();
                if let Some(last) = elements.last_mut()
                    && Self::extract_rule_reference_name(last).is_some_and(|name| name == plan.base_rule)
                {
                    *last = operand.clone();
                }
                elements
            };
            // a step is a sequence, or one part alone (`e := e e` leaves the bare `e`)
            let step = |node: &ASTNode| -> ASTNode {
                match node {
                    ASTNode::Sequence { elements } => ASTNode::Sequence { elements: swap(elements) },
                    other => swap(std::slice::from_ref(other)).remove(0),
                }
            };
            match node {
                ASTNode::Or { alternatives } => ASTNode::Or { alternatives: alternatives.iter().map(step).collect() },
                other => step(other),
            }
        };
        let mut flat = plan.clone();
        for (_, _, suffix) in flat.wrapper_rules.iter_mut() {
            *suffix = end(suffix);
        }
        flat.suffix_alternative = Self::build_or_node(flat.wrapper_rules.iter().map(|(_, _, suffix)| suffix.clone()).collect());
        flat
    }

    /// `ENGINE-UNIVERSAL-SERVICES.170`: the `@profiles` of `from`, copied as written onto each rule of `to` that declares none.
    fn copy_rule_profiles(annotations: &mut Annotations, from: &str, to: &[&str]) {
        let gates: Vec<SemanticAnnotation> = annotations
            .semantic_annotations
            .get(from)
            .into_iter()
            .flatten()
            .filter(|entry| indirect_lr_elimination::is_profiles_annotation(entry))
            .cloned()
            .collect();
        if gates.is_empty() {
            return;
        }
        for rule in to {
            let entries = annotations.semantic_annotations.entry((*rule).to_string()).or_default();
            if !entries.iter().any(indirect_lr_elimination::is_profiles_annotation) {
                entries.extend(gates.iter().cloned());
            }
        }
    }

    fn as_alternatives(node: &ASTNode) -> Vec<ASTNode> {
        match node {
            ASTNode::Or { alternatives } => alternatives.clone(),
            _ => vec![node.clone()],
        }
    }

    fn build_or_node(mut alternatives: Vec<ASTNode>) -> ASTNode {
        if alternatives.len() == 1 {
            alternatives.remove(0)
        } else {
            ASTNode::Or { alternatives }
        }
    }

    fn build_sequence_node(mut elements: Vec<ASTNode>) -> ASTNode {
        if elements.len() == 1 {
            elements.remove(0)
        } else {
            ASTNode::Sequence { elements }
        }
    }

    fn make_rule_reference_node(rule_name: &str) -> ASTNode {
        ASTNode::Atom {
            value: ASTValue::Token(vec![
                TokenValue::String("rule_reference".to_string()),
                TokenValue::String(rule_name.to_string()),
            ]),
        }
    }

    fn allocate_synthetic_rule_name(
        base_name: String,
        grammar_tree: &HashMap<String, ASTNode>,
    ) -> String {
        if !grammar_tree.contains_key(&base_name) {
            return base_name;
        }

        let mut index = 1usize;
        loop {
            let candidate = format!("{}_{}", base_name, index);
            if !grammar_tree.contains_key(&candidate) {
                return candidate;
            }
            index += 1;
        }
    }

    fn extract_rule_reference_name(node: &ASTNode) -> Option<String> {
        match node {
            ASTNode::Atom {
                value: ASTValue::Token(parts),
            } => {
                if parts.len() < 2 {
                    return None;
                }
                let TokenValue::String(token_type) = &parts[0] else {
                    return None;
                };
                let TokenValue::String(token_value) = &parts[1] else {
                    return None;
                };
                if token_type == "rule_reference" {
                    Some(token_value.clone())
                } else {
                    None
                }
            }
            ASTNode::Sequence { elements } if elements.len() == 1 => {
                Self::extract_rule_reference_name(&elements[0])
            }
            _ => None,
        }
    }

    /// Is `alternative` of `rule_name` **left-recursive** — either written inline in the choice, or
    /// reached through one hop by a bare reference to a wrapper rule that begins with `rule_name`?
    ///
    /// ⛔ ONE NOTION, TWO CONSUMERS, AND THAT IS THE WHOLE POINT (`ENGINE-UNIVERSAL-SERVICES.23`).
    /// `normalize_direct_left_recursive_alternatives` needs it to decide whether a rule has any
    /// genuine SEED left; `detect_left_recursive_chain_plan` needs it to refuse a rule whose "base"
    /// alternatives are all left-recursive. Both used to answer the question themselves, with
    /// *different* answers: the normalizer recognised only the inline shape, the planner only the
    /// one-hop shape, and a rule mixing the two satisfied neither guard. A single predicate is what
    /// makes the two sites agree by construction rather than by review.
    ///
    /// ⚠️ Deliberately ONE hop, because that is exactly what `extract_wrapper_suffix` — and therefore
    /// the elimination the planner can actually perform — recognises. A longer cycle is the *indirect*
    /// eliminator's subject and is reported by `--lint-grammar`'s `left_recursion_unhandled`; claiming
    /// it here would make this predicate disagree with the transformation it is guarding.
    fn alternative_is_left_recursive(
        rule_name: &str,
        alternative: &ASTNode,
        grammar_tree: &HashMap<String, ASTNode>,
    ) -> bool {
        if let ASTNode::Sequence { elements } = alternative {
            if Self::sequence_suffix_if_prefixed_with_rule(elements, rule_name).is_some() {
                return true;
            }
        }
        Self::extract_rule_reference_name(alternative)
            .and_then(|wrapper| Self::extract_wrapper_suffix(rule_name, &wrapper, grammar_tree))
            .is_some()
    }

    fn sequence_suffix_if_prefixed_with_rule(
        elements: &[ASTNode],
        base_rule: &str,
    ) -> Option<ASTNode> {
        if elements.is_empty() {
            return None;
        }
        if Self::extract_rule_reference_name(&elements[0]).as_deref() != Some(base_rule) {
            return None;
        }
        if elements.len() < 2 {
            return None;
        }
        Some(Self::build_sequence_node(elements[1..].to_vec()))
    }

    fn extract_wrapper_suffix(
        base_rule: &str,
        wrapper_rule: &str,
        grammar_tree: &HashMap<String, ASTNode>,
    ) -> Option<ASTNode> {
        let wrapper_node = grammar_tree.get(wrapper_rule)?;
        match wrapper_node {
            ASTNode::Sequence { elements } => {
                Self::sequence_suffix_if_prefixed_with_rule(elements, base_rule)
            }
            ASTNode::Or { alternatives } => {
                let mut suffixes = Vec::new();
                for alternative in alternatives {
                    let ASTNode::Sequence { elements } = alternative else {
                        return None;
                    };
                    let Some(suffix) =
                        Self::sequence_suffix_if_prefixed_with_rule(elements, base_rule)
                    else {
                        return None;
                    };
                    suffixes.push(suffix);
                }
                if suffixes.is_empty() {
                    None
                } else {
                    Some(Self::build_or_node(suffixes))
                }
            }
            ASTNode::Lookahead { .. } => None,
            _ => None,
        }
    }

    fn extract_rule_name(&self, rule_decl: &serde_json::Value) -> Option<String> {
        if let Some(arr) = rule_decl.as_array() {
            if arr.len() >= 2 {
                if let (Some(type_str), Some(name_str)) = (arr[0].as_str(), arr[1].as_str()) {
                    if type_str == "rule" {
                        return Some(name_str.to_string());
                    }
                }
            }
        }
        None
    }

    fn parse_rule_content(&self, content: &[serde_json::Value]) -> Result<ParsedRuleContent> {
        if content.is_empty() {
            crate::pgen_trace_debug!(
                "[mod.rs][parse_rule_content()] 📝 Rule content is empty - creating empty sequence node"
            );
            crate::pgen_trace_debug!("   File: {}:{}", file!(), line!());
            return Ok(ParsedRuleContent {
                ast_node: ASTNode::Sequence { elements: vec![] },
                branch_return_annotations: vec![None],
                branch_semantic_annotations: vec![Vec::new()],
                branch_mid_sequence_semantic_annotations: vec![Vec::new()],
                semantic_annotations: Vec::new(),
                lexical_follow_restriction: None,
            });
        }

        crate::pgen_trace_debug!("   🏗️   RULE CONTENT PARSING (STAGED PIPELINE)");
        crate::pgen_trace_debug!("        Elements to process: {}", content.len());
        crate::pgen_trace_debug!("        File: {}:{}", file!(), line!());

        let extracted = self.extract_rule_annotations(content)?;
        crate::pgen_trace_debug!(
            "        Annotation extraction: {} branch return slot(s), {} branch semantic slot(s), {} branch mid-sequence slot(s), {} rule semantic annotation(s)",
            extracted.branch_return_annotations.len(),
            extracted.branch_semantic_annotations.len(),
            extracted.branch_mid_sequence_semantic_annotations.len(),
            extracted.semantic_annotations.len()
        );

        if extracted.syntax_elements.is_empty() {
            let mut branch_return_annotations = extracted.branch_return_annotations;
            let mut branch_semantic_annotations = extracted.branch_semantic_annotations;
            let mut branch_mid_sequence_semantic_annotations =
                extracted.branch_mid_sequence_semantic_annotations;
            if branch_return_annotations.is_empty() {
                branch_return_annotations.push(None);
            }
            if branch_semantic_annotations.is_empty() {
                branch_semantic_annotations.push(Vec::new());
            }
            if branch_mid_sequence_semantic_annotations.is_empty() {
                branch_mid_sequence_semantic_annotations.push(Vec::new());
            }
            return Ok(ParsedRuleContent {
                ast_node: ASTNode::Sequence { elements: vec![] },
                branch_return_annotations,
                branch_semantic_annotations,
                branch_mid_sequence_semantic_annotations,
                semantic_annotations: extracted.semantic_annotations,
                lexical_follow_restriction: extracted.lexical_follow_restriction,
            });
        }

        crate::pgen_trace_debug!("        Stage-1: normalize raw elements");
        let normalized = self.step1_normalize_raw_elements(&extracted.syntax_elements)?;
        crate::pgen_trace_debug!(
            "        Stage-1 result: {} normalized elements",
            normalized.len()
        );
        crate::pgen_trace_debug!("        Stage-2: group top-level alternatives (|)");
        let branches = self.step2_group_by_or(&normalized);
        crate::pgen_trace_debug!(
            "        Stage-2 result: {} top-level branches",
            branches.len()
        );
        crate::pgen_trace_debug!("        Stage-2.5: handle parentheses/groups per branch");
        let mut branch_asts = Vec::with_capacity(branches.len());
        for (branch_idx, branch) in branches.iter().enumerate() {
            crate::pgen_trace_debug!(
                "          🔀 Branch {}/{} has {} elements",
                branch_idx + 1,
                branches.len(),
                branch.len()
            );
            let branch_elements = self.step2_5_handle_parentheses(branch)?;
            crate::pgen_trace_debug!(
                "          ✅ Branch {} grouped into {} sequence elements",
                branch_idx + 1,
                branch_elements.len()
            );
            crate::pgen_trace_debug!("          Stage-3: build sequence nodes");
            let branch_ast = self.step3_parse_sequences(branch_elements);
            branch_asts.push(branch_ast);
        }
        crate::pgen_trace_debug!("        Stage-5: build final tree structure");
        let result = self.step5_build_tree_structure(branch_asts);

        crate::pgen_trace_debug!("   🏆  Rule content parsing complete (staged pipeline)");
        crate::pgen_trace_debug!("       Final AST: {:?}", result);
        crate::pgen_trace_debug!("       File: {}:{}", file!(), line!());

        let mut branch_return_annotations = extracted.branch_return_annotations;
        let mut branch_semantic_annotations = extracted.branch_semantic_annotations;
        let mut branch_mid_sequence_semantic_annotations =
            extracted.branch_mid_sequence_semantic_annotations;
        let branch_count = match &result {
            ASTNode::Or { alternatives } => alternatives.len(),
            _ => 1,
        };
        if branch_return_annotations.len() < branch_count {
            branch_return_annotations.resize(branch_count, None);
        } else if branch_return_annotations.len() > branch_count {
            branch_return_annotations.truncate(branch_count);
        }
        if branch_semantic_annotations.len() < branch_count {
            branch_semantic_annotations.resize_with(branch_count, Vec::new);
        } else if branch_semantic_annotations.len() > branch_count {
            branch_semantic_annotations.truncate(branch_count);
        }
        if branch_mid_sequence_semantic_annotations.len() < branch_count {
            branch_mid_sequence_semantic_annotations.resize_with(branch_count, Vec::new);
        } else if branch_mid_sequence_semantic_annotations.len() > branch_count {
            branch_mid_sequence_semantic_annotations.truncate(branch_count);
        }

        Ok(ParsedRuleContent {
            ast_node: result,
            branch_return_annotations,
            branch_semantic_annotations,
            branch_mid_sequence_semantic_annotations,
            semantic_annotations: extracted.semantic_annotations,
            lexical_follow_restriction: extracted.lexical_follow_restriction,
        })
    }

    fn extract_rule_annotations(
        &self,
        content: &[serde_json::Value],
    ) -> Result<ExtractedRuleAnnotations> {
        let mut syntax_elements = Vec::with_capacity(content.len());
        let mut branch_return_annotations: Vec<Option<BranchAnnotation>> = vec![None];
        let mut branch_semantic_annotations: Vec<Vec<SemanticAnnotation>> = vec![Vec::new()];
        let mut branch_mid_sequence_semantic_annotations: Vec<Vec<MidSequenceSemanticAnnotation>> =
            vec![Vec::new()];
        let mut semantic_annotations = Vec::new();
        // LEXICAL-ANNOTATIONS.3c — the rule's before-rule follow-restriction (per-rule,
        // so the stimuli generator can consume it; see the annotation consumption matrix).
        let mut lexical_follow_restriction: Option<FollowRestriction> = None;
        let mut branch_syntax_positions: Vec<usize> = vec![0];

        let mut group_depth = 0usize;
        let mut branch_idx = 0usize;

        // Track the branch_idx active at each `group_open`. When the
        // matching `group_close` is encountered, pop and remember the
        // (open_branch_idx ..= close_branch_idx) range so a return
        // annotation IMMEDIATELY following the close can be broadcast
        // to every branch that was inside the just-closed group.
        // This fixes task #38 — `RULE = (A | B | C) -> ann` previously
        // landed the annotation on branch 0 only, leaving branches 1+
        // with raw passthrough.
        let mut group_open_branch_stack: Vec<usize> = Vec::new();
        let mut last_closed_group_range: Option<(usize, usize)> = None;

        // Map inner branch_idx → outer (top-level) branch_idx. Inner branches
        // are created by `|` at any group_depth (needed for broadcast); outer
        // branches are created only by `|` at group_depth == 0. The AST after
        // step2_group_by_or only carries outer branches, so `branch_return_annotations`
        // must be remapped from inner to outer indices before the truncation
        // at parse_rule_content (line ~1922) would lop off inner-indexed
        // entries. See codegen-drop fix for patterns:
        //   (A) `id ( a | b )* -> ann` (binary_value/hex_value/etc.)
        //   (B) `( a | b | c )? id -> ann` (ps_type_identifier_sv_2017/2023)
        //   (C) `RULE = X | Y | ( a )? token id lparen ( e )? rparen -> ann`
        //                                                              (^ ansi_port_declaration branch 3)
        //   (D) per-branch annotation on `( a | b )? id` in multi-branch rule
        //                                              (method_call_receiver_*)
        let mut outer_branch_idx = 0usize;
        let mut branch_to_outer: Vec<usize> = vec![0];

        // BRANCH-BROADCAST-FIX.2 — second mapping for the WHOLE-BODY-GROUP
        // case. When the rule body is exactly one top-level parens group
        // (`RULE = ( A | B ) -> ann`), step2_group_by_or sees no top-level
        // `|`, the group's Or node is unwrapped to the rule root, and the
        // group's alternatives ARE the runtime branches. The runtime branch
        // index is then created by `|` at group_depth == 1 (inside the body
        // group), not at depth 0 — collapsing such rules to `branch_to_outer`
        // (which is constant 0 for them) is the regression that re-broke
        // task #38's parens-group trailing-annotation broadcast. Track the
        // depth<=1 mapping alongside and select per rule after the walk via
        // `syntax_is_single_whole_body_group`.
        let mut body_branch_idx = 0usize;
        let mut branch_to_body: Vec<usize> = vec![0];

        for item in content {
            let Some(arr) = item.as_array() else {
                syntax_elements.push(item.clone());
                last_closed_group_range = None;
                continue;
            };
            let Some(elem_type) = arr.first().and_then(|v| v.as_str()) else {
                syntax_elements.push(item.clone());
                last_closed_group_range = None;
                continue;
            };

            match elem_type {
                "group_open" => {
                    group_open_branch_stack.push(branch_idx);
                    group_depth = group_depth.saturating_add(1);
                    syntax_elements.push(item.clone());
                    last_closed_group_range = None;
                }
                "group_close" => {
                    group_depth = group_depth.saturating_sub(1);
                    if let Some(open_branch_idx) = group_open_branch_stack.pop() {
                        last_closed_group_range = Some((open_branch_idx, branch_idx));
                    } else {
                        last_closed_group_range = None;
                    }
                    syntax_elements.push(item.clone());
                }
                "operator" => {
                    let is_pipe = arr.get(1).and_then(|v| v.as_str()) == Some("|");
                    if is_pipe {
                        // Increment branch_idx for EVERY `|`, regardless of
                        // group depth. The `last_closed_group_range` mechanism
                        // (above) handles broadcasting trailing annotations
                        // back across grouped branches; tracking inner
                        // branches here is what makes that broadcast possible.
                        branch_idx = branch_idx.saturating_add(1);
                        if group_depth == 0 {
                            outer_branch_idx = outer_branch_idx.saturating_add(1);
                        }
                        if group_depth <= 1 {
                            body_branch_idx = body_branch_idx.saturating_add(1);
                        }
                        if branch_to_outer.len() <= branch_idx {
                            branch_to_outer.push(outer_branch_idx);
                        }
                        if branch_to_body.len() <= branch_idx {
                            branch_to_body.push(body_branch_idx);
                        }
                        if branch_return_annotations.len() <= branch_idx {
                            branch_return_annotations.push(None);
                        }
                        if branch_semantic_annotations.len() <= branch_idx {
                            branch_semantic_annotations.push(Vec::new());
                        }
                        if branch_mid_sequence_semantic_annotations.len() <= branch_idx {
                            branch_mid_sequence_semantic_annotations.push(Vec::new());
                        }
                        if branch_syntax_positions.len() <= branch_idx {
                            branch_syntax_positions.push(0);
                        }
                        last_closed_group_range = None;
                    }
                    syntax_elements.push(item.clone());
                    if !is_pipe {
                        if branch_syntax_positions.len() <= branch_idx {
                            branch_syntax_positions.resize(branch_idx + 1, 0);
                        }
                        branch_syntax_positions[branch_idx] =
                            branch_syntax_positions[branch_idx].saturating_add(1);
                        last_closed_group_range = None;
                    }
                }
                "return_scalar" | "return_array" | "return_object" => {
                    let Some(annotation_content) = arr.get(1).and_then(|v| v.as_str()) else {
                        crate::pgen_warn!("malformed return annotation payload: {:?}",
                            item
                        );
                        continue;
                    };
                    let parsed_ast = self.parse_return_annotation_ast(annotation_content)?;

                    // Determine target branch range. If the annotation
                    // immediately follows a group_close at the rule top
                    // level, broadcast to every branch that was inside
                    // the just-closed group. Otherwise, the annotation
                    // lands on the current branch (the existing per-branch
                    // semantics). See task #38.
                    let (range_start, range_end) = match last_closed_group_range {
                        Some((s, e)) => (s, e),
                        None => (branch_idx, branch_idx),
                    };
                    if branch_return_annotations.len() <= range_end {
                        branch_return_annotations.resize(range_end + 1, None);
                    }
                    for tgt_idx in range_start..=range_end {
                        if branch_return_annotations[tgt_idx].is_some() {
                            crate::pgen_warn!("multiple return annotations in branch {} - keeping last",
                                tgt_idx + 1
                            );
                        }
                        branch_return_annotations[tgt_idx] = Some(BranchAnnotation {
                            annotation_type: elem_type.to_string(),
                            annotation_content: annotation_content.to_string(),
                            parsed_ast: parsed_ast.clone(),
                        });
                    }
                    last_closed_group_range = None;
                }
                "semantic_annotation" => {
                    if let Some(payload) = arr.get(1) {
                        if let Some(annotation) =
                            self.parse_semantic_annotation_entry(payload, item)?
                        {
                            semantic_annotations.push(annotation);
                        }
                    } else {
                        crate::pgen_warn!("semantic annotation missing payload: {:?}",
                            item
                        );
                    }
                }
                // LEXICAL-ANNOTATIONS.3c — the before-rule follow-restriction directive
                // (`[> … ]` / `[>! … ]`). It MUST have an explicit arm here: the catch-all
                // `_ =>` below would otherwise push the token into `syntax_elements` and
                // corrupt the IR (the exact defect that got the `-0011` tokenizer-only
                // attempt reverted). The directive is per-rule, so it never participates in
                // branch/position bookkeeping.
                "lexical_annotation" => {
                    let payload = arr.get(1).and_then(FollowRestriction::from_token_payload);
                    match payload {
                        Some(restriction) => lexical_follow_restriction = Some(restriction),
                        None => {
                            return Err(anyhow::anyhow!(
                                "malformed lexical follow-restriction token in grammar IR: {:?}",
                                item
                            ));
                        }
                    }
                }
                "semantic_annotation_inline" => {
                    if let Some(payload) = arr.get(1) {
                        if let Some(annotation) =
                            self.parse_semantic_annotation_entry(payload, item)?
                        {
                            if branch_semantic_annotations.len() <= branch_idx {
                                branch_semantic_annotations.resize_with(branch_idx + 1, Vec::new);
                            }
                            branch_semantic_annotations[branch_idx].push(annotation);
                        }
                    } else {
                        crate::pgen_warn!("inline semantic annotation missing payload: {:?}",
                            item
                        );
                    }
                }
                "semantic_annotation_mid_sequence" => {
                    if let Some(payload) = arr.get(1) {
                        if let Some(annotation) =
                            self.parse_semantic_annotation_entry(payload, item)?
                        {
                            if branch_mid_sequence_semantic_annotations.len() <= branch_idx {
                                branch_mid_sequence_semantic_annotations
                                    .resize_with(branch_idx + 1, Vec::new);
                            }
                            if branch_syntax_positions.len() <= branch_idx {
                                branch_syntax_positions.resize(branch_idx + 1, 0);
                            }
                            branch_mid_sequence_semantic_annotations[branch_idx].push(
                                MidSequenceSemanticAnnotation {
                                    syntax_position: branch_syntax_positions[branch_idx],
                                    group_depth,
                                    annotation,
                                },
                            );
                        }
                    } else {
                        crate::pgen_warn!("mid-sequence semantic annotation missing payload: {:?}",
                            item
                        );
                    }
                }
                _ => {
                    syntax_elements.push(item.clone());
                    if branch_syntax_positions.len() <= branch_idx {
                        branch_syntax_positions.resize(branch_idx + 1, 0);
                    }
                    branch_syntax_positions[branch_idx] =
                        branch_syntax_positions[branch_idx].saturating_add(1);
                    last_closed_group_range = None;
                }
            }
        }

        // Remap inner-indexed annotations to runtime branch indices.
        // parse_rule_content truncates these vectors to the AST's top-level
        // branch count; without this remap, inner-counted entries get lopped
        // off. The last annotation per mapped branch wins (matches existing
        // "multiple return annotations in branch — keeping last" warning
        // semantics).
        //
        // BRANCH-BROADCAST-FIX.2 — the runtime branch structure differs by
        // rule shape: for a whole-body group the runtime branches are the
        // group's alternatives (`|` at depth 1 — `branch_to_body`); for every
        // other shape they are the top-level alternatives (`|` at depth 0 —
        // `branch_to_outer`, the 2026-05-14 codegen-drop fix for patterns
        // (A)–(D) above).
        let whole_body_group = syntax_is_single_whole_body_group(&syntax_elements);
        let (branch_map, mapped_count) = if whole_body_group {
            (&branch_to_body, body_branch_idx + 1)
        } else {
            (&branch_to_outer, outer_branch_idx + 1)
        };
        let remap_returns = |inner: Vec<Option<BranchAnnotation>>| -> Vec<Option<BranchAnnotation>> {
            let mut out: Vec<Option<BranchAnnotation>> = vec![None; mapped_count];
            for (i, slot) in inner.into_iter().enumerate() {
                if let Some(ann) = slot {
                    let mapped_idx = branch_map.get(i).copied().unwrap_or(0);
                    if mapped_idx < out.len() {
                        out[mapped_idx] = Some(ann);
                    }
                }
            }
            out
        };
        let remap_vec_vec = |inner: Vec<Vec<SemanticAnnotation>>| -> Vec<Vec<SemanticAnnotation>> {
            let mut out: Vec<Vec<SemanticAnnotation>> = vec![Vec::new(); mapped_count];
            for (i, vec_anns) in inner.into_iter().enumerate() {
                if !vec_anns.is_empty() {
                    let mapped_idx = branch_map.get(i).copied().unwrap_or(0);
                    if mapped_idx < out.len() {
                        out[mapped_idx].extend(vec_anns);
                    }
                }
            }
            out
        };
        let remap_mid_seq = |inner: Vec<Vec<MidSequenceSemanticAnnotation>>| -> Vec<Vec<MidSequenceSemanticAnnotation>> {
            let mut out: Vec<Vec<MidSequenceSemanticAnnotation>> = vec![Vec::new(); mapped_count];
            for (i, vec_anns) in inner.into_iter().enumerate() {
                if !vec_anns.is_empty() {
                    let mapped_idx = branch_map.get(i).copied().unwrap_or(0);
                    if mapped_idx < out.len() {
                        out[mapped_idx].extend(vec_anns);
                    }
                }
            }
            out
        };
        let branch_return_annotations = remap_returns(branch_return_annotations);
        let branch_semantic_annotations = remap_vec_vec(branch_semantic_annotations);
        let branch_mid_sequence_semantic_annotations =
            remap_mid_seq(branch_mid_sequence_semantic_annotations);

        Ok(ExtractedRuleAnnotations {
            syntax_elements,
            branch_return_annotations,
            branch_semantic_annotations,
            branch_mid_sequence_semantic_annotations,
            semantic_annotations,
            lexical_follow_restriction,
        })
    }

    /// RGX-0078.5.i.1.t2 loud-refusal enforcement — the pure opt-in decision.
    /// A non-bootstrap pipeline built WITHOUT `--features generated_parsers` may
    /// route annotation parsing through the hand-rolled bootstrap surface ONLY
    /// under the explicit `PGEN_ALLOW_BOOTSTRAP_ANNOTATION_FALLBACK=1` opt-in
    /// (the legitimate chicken-and-egg recovery flow). Anything else refuses:
    /// the bootstrap surface silently re-interprets constructs beyond its
    /// subset (the `.5.i.1.t1` `null` → `"null"` regen-drift incident).
    /// (Compiled only where used: feature-absent builds + the unit test.)
    #[cfg(any(not(feature = "generated_parsers"), test))]
    pub(crate) fn bootstrap_annotation_fallback_allowed(opt_in: Option<&str>) -> bool {
        matches!(opt_in.map(str::trim), Some("1"))
    }

    /// RGX-0078.5.i.1.t2 — refuse the silent non-bootstrap → bootstrap
    /// annotation fallback, or (under the explicit opt-in) license it while
    /// stamping the run NON-CANONICAL with a once-per-process banner.
    #[cfg(not(feature = "generated_parsers"))]
    fn require_bootstrap_annotation_fallback_license(
        annotation_kind: &str,
        payload: &str,
    ) -> Result<()> {
        static NON_CANONICAL_BANNER: std::sync::Once = std::sync::Once::new();
        let opted_in = Self::bootstrap_annotation_fallback_allowed(
            std::env::var("PGEN_ALLOW_BOOTSTRAP_ANNOTATION_FALLBACK")
                .ok()
                .as_deref(),
        );
        if !opted_in {
            return Err(anyhow!(
                "REFUSED: {} annotation '{}' needs the generated annotation backend, but this \
                 binary was built WITHOUT `--features generated_parsers` and is not running in \
                 --bootstrap-mode. Parsing it through the hand-rolled bootstrap surface can \
                 silently re-interpret constructs beyond its subset (the RGX-0078.5.i.1.t1 \
                 `null` -> \"null\" drift incident). Either regenerate through the canonical \
                 path (`make -C rust focus_<grammar>`, whose ast_pipeline is built with \
                 `--features generated_parsers`), or set \
                 PGEN_ALLOW_BOOTSTRAP_ANNOTATION_FALLBACK=1 to accept NON-CANONICAL artifacts \
                 that MUST be re-derived canonically and pass \
                 `make -C rust parse_harness_equivalence_gate` before being trusted.",
                annotation_kind,
                payload
            ));
        }
        NON_CANONICAL_BANNER.call_once(|| {
            // Deliberately `std::eprintln!`: the module-local `eprintln!` shadow
            // routes to debug-gated tracing, and this banner must be
            // unconditional (severity is never gated by verbosity).
            std::eprintln!(
                "⚠️ PGEN NON-CANONICAL REGEN: bootstrap annotation fallback ACTIVE \
                 (PGEN_ALLOW_BOOTSTRAP_ANNOTATION_FALLBACK=1; no generated_parsers backend in \
                 this binary). Emitted artifacts are NOT canonical until re-derived via \
                 `make -C rust focus_<grammar>` and verified by \
                 `make -C rust parse_harness_equivalence_gate`."
            );
        });
        Ok(())
    }

    /// Reads the template of a return annotation with the parser of `grammars/return_annotation.ebnf`, which defines that
    /// language. A template it refuses is an error: until 2026-12-17 it was dropped with a warning, and the rule of the
    /// generated parser returned its raw match (`LANG-CAPABILITY-AUDIT.10.22`).
    fn parse_return_annotation_ast(
        &self,
        annotation_content: &str,
    ) -> Result<Option<UnifiedReturnAST>> {
        let content = annotation_content.trim();
        if content.is_empty() {
            return Ok(None);
        }

        let logger = runtime_logger("pipeline.return_annotation.bootstrap");
        if !self.config.bootstrap_mode {
            #[cfg(feature = "generated_parsers")]
            {
                let node_arena = NodeArena::new();
                let mut parser = Return_annotationParser::new(
                    content,
                    &node_arena,
                    runtime_logger_box("pipeline.return_annotation.generated"),
                );
                return parser
                    .parse_full_return_annotation()
                    .map_err(|err| anyhow!("the return template `{}` is refused by grammars/return_annotation.ebnf: {}", content, err))
                    .and_then(|parse_tree| {
                        UnifiedReturnAST::parse_generated_return_annotation(content, &parse_tree, &logger)
                            .map_err(|err| anyhow!("the return template `{}` could not be read: {}", content, err))
                    })
                    .map(Some);
            }

            // Reached ONLY when the generated backend is not compiled in.
            #[cfg(not(feature = "generated_parsers"))]
            Self::require_bootstrap_annotation_fallback_license("return", content)?;
        }

        UnifiedReturnAST::parse_bootstrap(content, &logger)
            .map(Some)
            .map_err(|err| anyhow!("the return template `{}` could not be read: {}", content, err))
    }

    fn parse_semantic_annotation_entry(
        &self,
        payload: &serde_json::Value,
        original_element: &serde_json::Value,
    ) -> Result<Option<SemanticAnnotation>> {
        match payload {
            serde_json::Value::Array(parts) if parts.len() >= 2 => {
                let name = self.semantic_value_to_string(&parts[0]);
                let annotation_name = name.trim().to_ascii_lowercase();
                if annotation_name.is_empty() {
                    crate::pgen_warn!("empty semantic annotation name in {:?}",
                        original_element
                    );
                    return Ok(None);
                }

                let payload_text = self.semantic_value_to_string(&parts[1]);
                let canonical = format!("@{}: {}", annotation_name, payload_text);
                let backend_valid = self.validate_semantic_annotation_backend(&canonical);
                if !backend_valid {
                    // `.72` adjudication: TRACE, not a warning. The generated semantic-annotation backend does not model
                    // free-form payload directives (`@transform:` / `@generate:` carry expression text), so this fires on
                    // the shipped regex (8×) and return_annotation (3×) grammars for annotations the engine keeps and
                    // uses; an always-on line about a designed gap on every run teaches readers to ignore warnings.
                    crate::pgen_trace_debug!("selected backend could not validate semantic annotation '{}'",
                        canonical
                    );
                }

                Ok(Some(SemanticAnnotation::Named {
                    name: annotation_name.clone(),
                    ast: self.parse_semantic_annotation_ast(
                        &annotation_name,
                        &payload_text,
                        backend_valid,
                    )?,
                }))
            }
            serde_json::Value::String(text) => {
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    return Ok(None);
                }

                if let Some((name, payload)) =
                    self::semantic_directive_registry::extract_semantic_directive(trimmed)
                {
                    let backend_valid = self.validate_semantic_annotation_backend(trimmed);
                    if !backend_valid {
                        // `.72` adjudication: TRACE, not a warning. The generated semantic-annotation backend does not model
                        // free-form payload directives (`@transform:` / `@generate:` carry expression text), so this fires on
                        // the shipped regex (8×) and return_annotation (3×) grammars for annotations the engine keeps and
                        // uses; an always-on line about a designed gap on every run teaches readers to ignore warnings.
                        crate::pgen_trace_debug!("selected backend could not validate semantic annotation '{}'",
                            trimmed
                        );
                    }
                    return Ok(Some(SemanticAnnotation::Named {
                        name: name.clone(),
                        ast: self.parse_semantic_annotation_ast(&name, &payload, backend_valid)?,
                    }));
                }

                let ast = if self.config.bootstrap_mode {
                    let logger = runtime_logger("pipeline.semantic_annotation.bootstrap");
                    UnifiedSemanticAST::parse_bootstrap(trimmed, &logger).unwrap_or_else(|_| {
                        UnifiedSemanticAST::Raw {
                            content: trimmed.to_string(),
                        }
                    })
                } else {
                    // Only directive-shaped strings should go through generated semantic
                    // full-parse conversion in non-bootstrap mode.
                    if trimmed.starts_with('@') {
                        if let Some((name, ast)) =
                            self.parse_semantic_annotation_with_generated_parser(trimmed)?
                        {
                            return Ok(Some(SemanticAnnotation::Named { name, ast }));
                        }
                    }
                    // In non-bootstrap mode, do not apply bootstrap marker heuristics.
                    // Non-directive payload is intentionally preserved as raw content.
                    UnifiedSemanticAST::Raw {
                        content: trimmed.to_string(),
                    }
                };
                Ok(Some(SemanticAnnotation::Legacy(ast)))
            }
            _ => {
                let raw = self.semantic_value_to_string(payload);
                if raw.trim().is_empty() {
                    return Ok(None);
                }
                Ok(Some(SemanticAnnotation::Legacy(UnifiedSemanticAST::Raw {
                    content: raw,
                })))
            }
        }
    }

    fn parse_semantic_annotation_ast(
        &self,
        annotation_name: &str,
        payload: &str,
        backend_valid: bool,
    ) -> Result<UnifiedSemanticAST> {
        let normalized_name = annotation_name.trim().to_ascii_lowercase();
        let canonical = format!("@{}: {}", normalized_name, payload.trim());

        if backend_valid {
            if let Some((parsed_name, ast)) =
                self.parse_semantic_annotation_with_generated_parser(&canonical)?
            {
                if parsed_name != normalized_name {
                    return Err(anyhow::anyhow!(
                        "named semantic annotation parse produced mismatched name '{}' (expected '{}') for canonical '{}'",
                        parsed_name,
                        normalized_name,
                        canonical
                    ));
                }
                return Ok(ast);
            }
        }

        Ok(self.semantic_named_ast(&normalized_name, payload))
    }

    fn parse_semantic_annotation_with_generated_parser(
        &self,
        annotation_text: &str,
    ) -> Result<Option<(String, UnifiedSemanticAST)>> {
        if self.config.bootstrap_mode {
            return Ok(None);
        }

        #[cfg(feature = "generated_parsers")]
        {
            let logger = runtime_logger("pipeline.semantic_annotation.generated");
            let node_arena = NodeArena::new();
            let mut parser = Semantic_annotationParser::new(
                annotation_text,
                &node_arena,
                runtime_logger_box("pipeline.semantic_annotation.generated"),
            );
            let parse_tree = parser.parse_full_semantic_annotation().map_err(|err| {
                anyhow::anyhow!(
                    "generated semantic parser failed for '{}': {}",
                    annotation_text,
                    err
                )
            })?;
            let entry = UnifiedSemanticAST::parse_generated_semantic_annotation_entry(
                annotation_text,
                &parse_tree,
                &logger,
            )
            .map_err(|err| {
                anyhow::anyhow!(
                    "generated semantic tree -> typed AST failed for '{}': {}",
                    annotation_text,
                    err
                )
            })?;
            return Ok(Some(entry));
        }

        #[cfg(not(feature = "generated_parsers"))]
        {
            // RGX-0078.5.i.1.t2: same silent-fallback class as the return lane —
            // without the generated backend a named semantic annotation would
            // silently degrade to the hand-rolled `semantic_named_ast` path.
            Self::require_bootstrap_annotation_fallback_license("semantic", annotation_text)?;
            Ok(None)
        }
    }

    fn semantic_named_ast(&self, name: &str, payload: &str) -> UnifiedSemanticAST {
        UnifiedSemanticAST::from_named_payload(name, payload)
    }

    fn semantic_value_to_string(&self, value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::String(text) => text.clone(),
            _ => value.to_string(),
        }
    }

    fn validate_semantic_annotation_backend(&self, annotation_text: &str) -> bool {
        if self.config.bootstrap_mode {
            return true;
        }

        #[cfg(feature = "generated_parsers")]
        {
            let node_arena = NodeArena::new();
            let mut parser = Semantic_annotationParser::new(
                annotation_text,
                &node_arena,
                runtime_logger_box("pipeline.semantic_annotation.backend_validate"),
            );
            return parser.parse_full_semantic_annotation().is_ok();
        }

        #[cfg(not(feature = "generated_parsers"))]
        {
            let _ = annotation_text;
            { static ONCE: std::sync::Once = std::sync::Once::new(); ONCE.call_once(|| crate::pgen_warn!("generated parser backend unavailable (build with --features generated_parsers)"
            )); };
            true
        }
    }

    fn step1_normalize_raw_elements(
        &self,
        content: &[serde_json::Value],
    ) -> Result<Vec<RawRuleElement>> {
        crate::pgen_trace_debug!("[mod.rs][step1_normalize_raw_elements()] 🔎 Start normalization");
        let mut normalized = Vec::new();

        for (elem_idx, item) in content.iter().enumerate() {
            crate::pgen_trace_debug!("        🔧  Element {}/{}", elem_idx + 1, content.len());
            crate::pgen_trace_debug!("            Raw data: {:?}", item);
            crate::pgen_trace_debug!("            File: {}:{}", file!(), line!());
            if let Some(parsed) = self.parse_raw_element(item)? {
                crate::pgen_trace_debug!(
                    "            ✅  Normalized element kind: {}",
                    self.raw_element_kind(&parsed)
                );
                normalized.push(parsed);
            } else {
                crate::pgen_trace_debug!("            ⚠️   Element skipped (return annotation or unknown type)");
            }
            crate::pgen_trace_debug!();
        }

        Ok(normalized)
    }

    fn parse_raw_element(&self, element: &serde_json::Value) -> Result<Option<RawRuleElement>> {
        let Some(arr) = element.as_array() else {
            crate::pgen_error!("Element is not array");
            return Ok(None);
        };

        if arr.len() < 2 {
            crate::pgen_error!("Element array too short: {}",
                arr.len()
            );
            return Ok(None);
        }

        let (Some(elem_type), Some(elem_value)) = (arr[0].as_str(), arr[1].as_str()) else {
            crate::pgen_error!("Invalid element structure: {:?}",
                arr
            );
            return Ok(None);
        };

        crate::pgen_trace_debug!("            🔍  \x1b[34mELEMENT ANALYSIS\x1b[0m");
        crate::pgen_trace_debug!(
            "                Type: '{}' | Value: '{}'",
            elem_type, elem_value
        );
        crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());

        let atom_from = |token_type: &str, token_value: &str| -> RawRuleElement {
            RawRuleElement::Atom(ASTNode::Atom {
                value: ASTValue::Token(vec![
                    TokenValue::String(token_type.to_string()),
                    TokenValue::String(token_value.to_string()),
                ]),
            })
        };

        let parsed = match elem_type {
            "rule_reference" => {
                crate::pgen_trace_debug!(
                    "                📋  RULE REFERENCE - Creating call to rule '{}'",
                    elem_value
                );
                Some(atom_from("rule_reference", elem_value))
            }
            "quoted_string" => {
                crate::pgen_trace_debug!(
                    "                💬  \x1b[32mSTRING TERMINAL\x1b[0m - Creating matcher for '{}'",
                    elem_value
                );
                Some(atom_from("quoted_string", elem_value))
            }
            "regex" => {
                crate::pgen_trace_debug!(
                    "                🔤  \x1b[32mREGEX PATTERN\x1b[0m - Creating regex matcher for '{}'",
                    elem_value
                );
                Some(atom_from("regex", elem_value))
            }
            "group_open" => {
                crate::pgen_trace_debug!(
                    "                🔓  \x1b[32mGROUP OPEN\x1b[0m - Start grouped expression"
                );
                Some(RawRuleElement::GroupOpen)
            }
            "group_close" => {
                crate::pgen_trace_debug!(
                    "                🔒  \x1b[32mGROUP CLOSE\x1b[0m - End grouped expression"
                );
                Some(RawRuleElement::GroupClose)
            }
            "quantifier" => {
                crate::pgen_trace_debug!(
                    "                🔢  \x1b[32mQUANTIFIER\x1b[0m - Binding quantifier '{}'",
                    elem_value
                );
                Some(RawRuleElement::Quantifier(elem_value.to_string()))
            }
            "operator" => match elem_value {
                "|" => {
                    crate::pgen_trace_debug!(
                        "                🔀  \x1b[32mALTERNATIVE OPERATOR\x1b[0m (|) - Split branches"
                    );
                    Some(RawRuleElement::OrOperator)
                }
                "?" | "*" | "+" => {
                    crate::pgen_trace_debug!(
                        "                🔁  \x1b[32mQUANTIFIER OPERATOR\x1b[0m '{}' - Bind to previous primary",
                        elem_value
                    );
                    Some(RawRuleElement::Quantifier(elem_value.to_string()))
                }
                "&" => {
                    crate::pgen_trace_debug!(
                        "                👀  \x1b[32mPOSITIVE LOOKAHEAD\x1b[0m (&) - Assert next primary without consuming"
                    );
                    Some(RawRuleElement::Lookahead(true))
                }
                "!" => {
                    crate::pgen_trace_debug!(
                        "                🚫  \x1b[32mNEGATIVE LOOKAHEAD\x1b[0m (!) - Reject matching next primary without consuming"
                    );
                    Some(RawRuleElement::Lookahead(false))
                }
                _ => {
                    crate::pgen_trace_debug!(
                        "                ⚙️   \x1b[33mNON-STRUCTURAL OPERATOR\x1b[0m '{}' - treat as terminal",
                        elem_value
                    );
                    Some(atom_from("quoted_string", elem_value))
                }
            },
            "number" => {
                crate::pgen_trace_debug!(
                    "                🔢  \x1b[32mNUMBER\x1b[0m - treat as terminal '{}'",
                    elem_value
                );
                Some(atom_from("number", elem_value))
            }
            "probability" => {
                crate::pgen_trace_debug!(
                    "                🎲  \x1b[32mPROBABILITY\x1b[0m - treat as terminal '{}'",
                    elem_value
                );
                Some(atom_from("probability", elem_value))
            }
            "include_dir" => {
                crate::pgen_trace_debug!(
                    "                📁  \x1b[32mINCLUDE DIR\x1b[0m - preserve '{}' token",
                    elem_value
                );
                Some(atom_from("include_dir", elem_value))
            }
            "include_file" => {
                crate::pgen_trace_debug!(
                    "                📄  \x1b[32mINCLUDE FILE\x1b[0m - preserve '{}' token",
                    elem_value
                );
                Some(atom_from("include_file", elem_value))
            }
            "rule" => {
                crate::pgen_trace_debug!(
                    "                📝  \x1b[33mRULE TOKEN\x1b[0m - preserve '{}' token",
                    elem_value
                );
                Some(atom_from("rule", elem_value))
            }
            "return_scalar" | "return_array" | "return_object" => {
                crate::pgen_trace_debug!(
                    "                🔙  \x1b[33mRETURN ANNOTATION\x1b[0m '{}' - skipped in syntax tree stage",
                    elem_type
                );
                None
            }
            _ => {
                crate::pgen_trace_debug!(
                    "                ❓  \x1b[33mUNKNOWN ELEMENT TYPE\x1b[0m '{}' - skipping",
                    elem_type
                );
                None
            }
        };

        Ok(parsed)
    }

    fn step2_group_by_or(&self, elements: &[RawRuleElement]) -> Vec<Vec<RawRuleElement>> {
        crate::pgen_trace_debug!("[mod.rs][step2_group_by_or()] 🔀 Splitting top-level alternatives");
        let mut branches: Vec<Vec<RawRuleElement>> = Vec::new();
        let mut current: Vec<RawRuleElement> = Vec::new();
        let mut group_depth = 0usize;

        for elem in elements {
            match elem {
                RawRuleElement::GroupOpen => {
                    group_depth += 1;
                    current.push(elem.clone());
                }
                RawRuleElement::GroupClose => {
                    if group_depth > 0 {
                        group_depth -= 1;
                    } else {
                        crate::pgen_warn!("unmatched group_close at top-level"
                        );
                    }
                    current.push(elem.clone());
                }
                RawRuleElement::OrOperator if group_depth == 0 => {
                    branches.push(current);
                    current = Vec::new();
                }
                _ => current.push(elem.clone()),
            }
        }

        branches.push(current);

        if group_depth != 0 {
            crate::pgen_warn!("unbalanced parentheses depth={}",
                group_depth
            );
        }

        branches
    }

    fn step2_5_handle_parentheses(&self, branch: &[RawRuleElement]) -> Result<Vec<ASTNode>> {
        crate::pgen_trace_debug!(
            "[mod.rs][step2_5_handle_parentheses()] 🧩 Parsing grouped branch of {} elements",
            branch.len()
        );
        let mut result = Vec::new();
        let mut idx = 0usize;

        while idx < branch.len() {
            if let Some(primary) = self.parse_branch_primary(branch, &mut idx)? {
                result.push(primary);
            }
        }

        Ok(result)
    }

    fn parse_branch_primary(
        &self,
        branch: &[RawRuleElement],
        idx: &mut usize,
    ) -> Result<Option<ASTNode>> {
        if *idx >= branch.len() {
            return Ok(None);
        }

        let mut lookahead_polarity = Vec::new();
        while *idx < branch.len() {
            match &branch[*idx] {
                RawRuleElement::Lookahead(positive) => {
                    lookahead_polarity.push(*positive);
                    *idx += 1;
                }
                _ => break,
            }
        }

        if *idx >= branch.len() {
            return Ok(None);
        }

        let mut primary = match &branch[*idx] {
            RawRuleElement::Atom(node) => {
                *idx += 1;
                node.clone()
            }
            RawRuleElement::GroupOpen => {
                let (inner, next_idx) = self.extract_group_contents(branch, *idx)?;
                *idx = next_idx;
                self.build_ast_from_elements(&inner)?
            }
            RawRuleElement::GroupClose => {
                crate::pgen_warn!("unexpected group_close at idx={}",
                    *idx
                );
                *idx += 1;
                return Ok(None);
            }
            RawRuleElement::OrOperator => {
                crate::pgen_warn!("unexpected top-level OR token inside branch at idx={}",
                    *idx
                );
                *idx += 1;
                return Ok(None);
            }
            RawRuleElement::Quantifier(q) => {
                crate::pgen_warn!("dangling quantifier '{}' at idx={} (ignored)",
                    q, *idx
                );
                *idx += 1;
                return Ok(None);
            }
            RawRuleElement::Lookahead(_) => unreachable!("lookahead prefixes already consumed"),
        };

        primary = self.step4_handle_quantifiers(primary, branch, idx);
        for positive in lookahead_polarity.into_iter().rev() {
            primary = ASTNode::Lookahead {
                element: Box::new(primary),
                positive,
            };
        }

        Ok(Some(primary))
    }

    fn extract_group_contents(
        &self,
        branch: &[RawRuleElement],
        open_idx: usize,
    ) -> Result<(Vec<RawRuleElement>, usize)> {
        let mut depth = 1usize;
        let mut idx = open_idx + 1;
        let mut inner = Vec::new();

        while idx < branch.len() {
            match &branch[idx] {
                RawRuleElement::GroupOpen => {
                    depth += 1;
                    inner.push(branch[idx].clone());
                }
                RawRuleElement::GroupClose => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok((inner, idx + 1));
                    }
                    inner.push(branch[idx].clone());
                }
                _ => inner.push(branch[idx].clone()),
            }
            idx += 1;
        }

        Err(anyhow::anyhow!(
            "[mod.rs][extract_group_contents()] Unclosed group starting at index {}",
            open_idx
        ))
    }

    fn step3_parse_sequences(&self, elements: Vec<ASTNode>) -> ASTNode {
        crate::pgen_trace_debug!(
            "[mod.rs][step3_parse_sequences()] 🧱 Building sequence from {} elements",
            elements.len()
        );
        match elements.len() {
            0 => ASTNode::Sequence { elements: vec![] },
            1 => elements.into_iter().next().unwrap(),
            _ => ASTNode::Sequence { elements },
        }
    }

    fn step4_handle_quantifiers(
        &self,
        mut node: ASTNode,
        branch: &[RawRuleElement],
        idx: &mut usize,
    ) -> ASTNode {
        while *idx < branch.len() {
            match &branch[*idx] {
                RawRuleElement::Quantifier(q) => {
                    crate::pgen_trace_debug!(
                        "[mod.rs][step4_handle_quantifiers()] 🔁 Apply quantifier '{}' at idx={}",
                        q, *idx
                    );
                    node = ASTNode::Quantified {
                        element: Box::new(node),
                        quantifier: q.clone(),
                    };
                    *idx += 1;
                }
                _ => break,
            }
        }

        node
    }

    fn step5_build_tree_structure(&self, branches: Vec<ASTNode>) -> ASTNode {
        crate::pgen_trace_debug!(
            "[mod.rs][step5_build_tree_structure()] 🌳 Final tree from {} branches",
            branches.len()
        );
        if branches.len() <= 1 {
            branches
                .into_iter()
                .next()
                .unwrap_or(ASTNode::Sequence { elements: vec![] })
        } else {
            ASTNode::Or {
                alternatives: branches,
            }
        }
    }

    fn build_ast_from_elements(&self, elements: &[RawRuleElement]) -> Result<ASTNode> {
        let branches = self.step2_group_by_or(elements);
        let mut branch_asts = Vec::with_capacity(branches.len());
        for branch in branches {
            let seq_elements = self.step2_5_handle_parentheses(&branch)?;
            branch_asts.push(self.step3_parse_sequences(seq_elements));
        }
        Ok(self.step5_build_tree_structure(branch_asts))
    }

    fn raw_element_kind(&self, elem: &RawRuleElement) -> &'static str {
        match elem {
            RawRuleElement::Atom(_) => "atom",
            RawRuleElement::OrOperator => "or_operator",
            RawRuleElement::GroupOpen => "group_open",
            RawRuleElement::GroupClose => "group_close",
            RawRuleElement::Quantifier(_) => "quantifier",
            RawRuleElement::Lookahead(true) => "positive_lookahead",
            RawRuleElement::Lookahead(false) => "negative_lookahead",
        }
    }

    fn parse_single_element(&self, element: &serde_json::Value) -> Result<Option<ASTNode>> {
        if let Some(arr) = element.as_array() {
            if arr.len() >= 2 {
                if let (Some(elem_type), Some(elem_value)) = (arr[0].as_str(), arr[1].as_str()) {
                    crate::pgen_trace_debug!("            🔍  \x1b[34mELEMENT ANALYSIS\x1b[0m");
                    crate::pgen_trace_debug!(
                        "                Type: '{}' | Value: '{}'",
                        elem_type, elem_value
                    );
                    crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());

                    match elem_type {
                        "rule" => {
                            crate::pgen_trace_debug!(
                                "                📝  \x1b[32mRULE DECLARATION\x1b[0m - Defining rule '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("rule".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "rule_reference" => {
                            crate::pgen_trace_debug!(
                                "                📋  RULE REFERENCE - Creating call to rule '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("rule_reference".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "quoted_string" => {
                            crate::pgen_trace_debug!(
                                "                💬  \x1b[32mSTRING TERMINAL\x1b[0m - Creating matcher for '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("quoted_string".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "regex" => {
                            crate::pgen_trace_debug!(
                                "                🔤  \x1b[32mREGEX PATTERN\x1b[0m - Creating regex matcher for '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("regex".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "group_open" => {
                            crate::pgen_trace_debug!(
                                "                🔓  \x1b[32mGROUP OPEN\x1b[0m - Starting group '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("group_open".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "group_close" => {
                            crate::pgen_trace_debug!(
                                "                🔒  \x1b[32mGROUP CLOSE\x1b[0m - Ending group '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("group_close".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "quantifier" => {
                            crate::pgen_trace_debug!(
                                "                🔢  \x1b[32mEXPLICIT QUANTIFIER\x1b[0m - Processing '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Quantified {
                                element: Box::new(ASTNode::Sequence { elements: vec![] }), // Placeholder
                                quantifier: elem_value.to_string(),
                            }))
                        }
                        "number" => {
                            crate::pgen_trace_debug!(
                                "                🔢  \x1b[32mNUMERIC LITERAL\x1b[0m - Processing '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("number".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "probability" => {
                            crate::pgen_trace_debug!(
                                "                🎲  \x1b[32mPROBABILITY\x1b[0m - Processing '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("probability".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "include_dir" => {
                            crate::pgen_trace_debug!(
                                "                📁  \x1b[32mINCLUDE DIRECTORY\x1b[0m - Processing '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("include_dir".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "include_file" => {
                            crate::pgen_trace_debug!(
                                "                📄  \x1b[32mINCLUDE FILE\x1b[0m - Processing '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(Some(ASTNode::Atom {
                                value: ASTValue::Token(vec![
                                    TokenValue::String("include_file".to_string()),
                                    TokenValue::String(elem_value.to_string()),
                                ]),
                            }))
                        }
                        "operator" => {
                            crate::pgen_trace_debug!(
                                "                🔄  \x1b[33mQUANTIFIER OPERATOR\x1b[0m - Processing '{}'",
                                elem_value
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            // Handle quantifiers
                            match elem_value {
                                "?" => {
                                    crate::pgen_trace_debug!(
                                        "                    ❓  \x1b[32mOPTIONAL QUANTIFIER\x1b[0m (?) - Zero or one occurrence"
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(Some(ASTNode::Quantified {
                                        element: Box::new(ASTNode::Sequence { elements: vec![] }), // Placeholder
                                        quantifier: "?".to_string(),
                                    }))
                                }
                                "*" => {
                                    crate::pgen_trace_debug!(
                                        "                    🔁  \x1b[32mZERO-OR-MORE QUANTIFIER\x1b[0m (*) - Zero or more occurrences"
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(Some(ASTNode::Quantified {
                                        element: Box::new(ASTNode::Sequence { elements: vec![] }), // Placeholder
                                        quantifier: "*".to_string(),
                                    }))
                                }
                                "+" => {
                                    crate::pgen_trace_debug!(
                                        "                    ➕  \x1b[32mONE-OR-MORE QUANTIFIER\x1b[0m (+) - One or more occurrences"
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(Some(ASTNode::Quantified {
                                        element: Box::new(ASTNode::Sequence { elements: vec![] }), // Placeholder
                                        quantifier: "+".to_string(),
                                    }))
                                }
                                "&" => {
                                    crate::pgen_trace_debug!(
                                        "                    👀  \x1b[32mPOSITIVE LOOKAHEAD\x1b[0m (&) - Placeholder lookahead node"
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(Some(ASTNode::Lookahead {
                                        element: Box::new(ASTNode::Sequence { elements: vec![] }),
                                        positive: true,
                                    }))
                                }
                                "!" => {
                                    crate::pgen_trace_debug!(
                                        "                    🚫  \x1b[32mNEGATIVE LOOKAHEAD\x1b[0m (!) - Placeholder lookahead node"
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(Some(ASTNode::Lookahead {
                                        element: Box::new(ASTNode::Sequence { elements: vec![] }),
                                        positive: false,
                                    }))
                                }
                                "|" => {
                                    crate::pgen_trace_debug!(
                                        "                    🔀  \x1b[32mALTERNATIVE OPERATOR\x1b[0m (|) - Creating choice between alternatives"
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(Some(ASTNode::Atom {
                                        value: ASTValue::Token(vec![
                                            TokenValue::String("operator".to_string()),
                                            TokenValue::String("|".to_string()),
                                        ]),
                                    }))
                                }
                                _ => {
                                    crate::pgen_warn!("UNKNOWN OPERATOR '{}' - Skipping",
                                        elem_value
                                    );
                                    crate::pgen_trace_debug!("                    File: {}:{}", file!(), line!());
                                    Ok(None) // Skip unknown operators
                                }
                            }
                        }
                        "return_scalar" | "return_array" | "return_object" => {
                            crate::pgen_trace_debug!(
                                "                🔙  \x1b[33mRETURN ANNOTATION\x1b[0m '{}' - Skipping (semantic annotation)",
                                elem_type
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            // Skip return annotations for now
                            Ok(None)
                        }
                        _ => {
                            crate::pgen_trace_debug!(
                                "                ❓  \x1b[33mUNKNOWN ELEMENT TYPE\x1b[0m '{}' - Skipping",
                                elem_type
                            );
                            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                            Ok(None) // Skip unknown element types
                        }
                    }
                } else {
                    crate::pgen_error!("Invalid element structure");
                    crate::pgen_trace_debug!(
                        "                Expected [string, string] but got: [{:?}, {:?}]",
                        arr[0], arr[1]
                    );
                    crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                    Ok(None)
                }
            } else {
                crate::pgen_error!("Element array too short");
                crate::pgen_trace_debug!(
                    "                Need at least 2 elements, got {}",
                    arr.len()
                );
                crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
                Ok(None)
            }
        } else {
            crate::pgen_error!("Element is not an array");
            crate::pgen_trace_debug!(
                "                Type: {} | Value: {:?}",
                std::any::type_name::<serde_json::Value>(),
                element
            );
            crate::pgen_trace_debug!("                File: {}:{}", file!(), line!());
            Ok(None)
        }
    }
}

/// BRANCH-BROADCAST-FIX.2 — true when a rule's syntax elements form exactly
/// one top-level parens group: the first syntax element is a `group_open`
/// whose matching `group_close` is the last syntax element. In that shape
/// `step2_group_by_or` sees no top-level `|`, the group's `Or` node is
/// unwrapped to the rule root, and the group's alternatives become the rule's
/// own runtime branches — so annotation branch indices must stay group-local
/// (`|` at depth 1) instead of collapsing to the single outer branch.
///
/// The input is the annotation-free `syntax_elements` token list (raw-IR
/// items like `["group_open"]`, `["operator", "|"]`, `["rule_reference", …]`)
/// that `extract_rule_annotations` accumulates; `ast_shape_contract`'s
/// cross-extractor builds the same list to share this discriminator.
pub(crate) fn syntax_is_single_whole_body_group(syntax_elements: &[serde_json::Value]) -> bool {
    fn kind_of(v: &serde_json::Value) -> Option<&str> {
        v.as_array()?.first()?.as_str()
    }
    if syntax_elements.len() < 2 {
        return false;
    }
    if kind_of(&syntax_elements[0]) != Some("group_open") {
        return false;
    }
    let mut depth = 0usize;
    for (idx, elem) in syntax_elements.iter().enumerate() {
        match kind_of(elem) {
            Some("group_open") => depth = depth.saturating_add(1),
            Some("group_close") => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    // This close matches the leading `group_open`; the body
                    // is a single whole group iff nothing follows it.
                    return idx == syntax_elements.len() - 1;
                }
            }
            _ => {
                // Any syntax at depth 0 outside the leading group (a
                // quantifier on the group, a token before/after it, a
                // top-level `|`) disqualifies the whole-body shape.
                if depth == 0 {
                    return false;
                }
            }
        }
    }
    // Unbalanced groups: stay conservative (outer mapping, the status quo).
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) — the out-of-arena owned-heap census
    /// counts what it says it counts, on EXACT numbers rather than on a shape.
    ///
    /// ⭐ Both arms are asserted, and the disarmed arm is the load-bearing one:
    /// it pins `None` rather than `Some(0)`. A disarmed census that reported
    /// zero would read as "this parse owns no heap outside the arena" — a
    /// measurement the run never made, which is the precise error class that
    /// forced `-0122`'s withdrawal.
    #[test]
    fn owned_heap_census_counts_child_vecs_and_string_payloads() {
        const NAME: &&str = &"probe_rule";
        let arena = NodeArena::with_owned_heap_census(true);

        // One `Terminal` — owns nothing outside the node.
        let leaf: &ParseNode<'_> = arena.alloc(ParseNode {
            rule_name: NAME,
            content: ParseContent::Terminal("t"),
            span: Span::new(0, 1),
        });
        // `vec![..]` allocates EXACTLY its length, so the slot counts below are
        // exact and independent of `RawVec`'s growth policy.
        arena.alloc(ParseNode {
            rule_name: NAME,
            content: ParseContent::Sequence(vec![leaf, leaf, leaf]),
            span: Span::new(0, 1),
        });
        arena.alloc(ParseNode {
            rule_name: NAME,
            content: ParseContent::Quantified(vec![leaf, leaf], &"*"),
            span: Span::new(0, 1),
        });
        arena.alloc(ParseNode {
            rule_name: NAME,
            content: ParseContent::TransformedTerminal(String::with_capacity(64)),
            span: Span::new(0, 1),
        });
        arena.alloc_rendered_string(String::with_capacity(16));

        let owned = arena
            .footprint()
            .owned
            .expect("census armed explicitly, so the legs are measured");
        assert_eq!(owned.child_vecs, 2, "Sequence + Quantified, not Terminal");
        assert_eq!(owned.child_slots, 5, "3 + 2 pointer slots");
        assert_eq!(
            owned.child_slot_bytes,
            5 * std::mem::size_of::<&ParseNode<'_>>()
        );
        assert_eq!(owned.transformed_strings, 1);
        assert_eq!(owned.transformed_payload_bytes, 64);
        assert_eq!(owned.rendered_payload_bytes, 16);
        assert_eq!(owned.total_bytes(), 5 * 8 + 64 + 16);

        // The arena legs are unchanged by the new counters: 4 nodes, and the
        // rendered string still contributes its HEADER to the arena side.
        let footprint = arena.footprint();
        assert_eq!(footprint.census.nodes, 4);
        assert_eq!(footprint.census.rendered_strings, 1);
        assert_eq!(
            footprint.total_with_owned_bytes(),
            Some(footprint.total_bytes() + owned.total_bytes())
        );

        // ⛔ THE CONTROL: disarmed reports `None`, never `Some(0)`.
        let disarmed = NodeArena::with_owned_heap_census(false);
        disarmed.alloc(ParseNode {
            rule_name: NAME,
            content: ParseContent::Sequence(vec![]),
            span: Span::new(0, 1),
        });
        let disarmed_footprint = disarmed.footprint();
        assert_eq!(disarmed_footprint.census.nodes, 1, "the node still lands");
        assert!(
            disarmed_footprint.owned.is_none(),
            "a census that was never armed must report NOT MEASURED, not zero"
        );
        assert_eq!(disarmed_footprint.total_with_owned_bytes(), None);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.67`(b) leg 3 — the chunk-capacity census is wired
    /// to all four arenas, reports the SLOTS rather than the items, and keeps the
    /// same `None`-is-not-zero discipline the owned-heap census established.
    ///
    /// ⭐ The arena's OWN `len()` is asserted against the model's item count on
    /// every arm. That is the cheap continuous oracle: the byte figure is a model,
    /// but the item count is checkable against `typed_arena` itself, and a model
    /// that has lost track of the items has certainly lost track of the chunks.
    /// The BYTES are proved separately, against a counting `GlobalAlloc`, by
    /// `rust/src/bin/arena_chunk_oracle_probe.rs`.
    #[test]
    fn chunk_capacity_census_reports_slots_not_items_on_all_four_arenas() {
        const NAME: &&str = &"probe_rule";
        let arena = NodeArena::with_owned_heap_census(true);

        // 22 nodes: one past the 21-item initial chunk for a 48-byte `ParseNode`,
        // so the `nodes` arena has retired exactly one chunk and opened a 42-slot
        // one. Capacity 63 against 22 live items is the waste this leg measures.
        for _ in 0..22 {
            arena.alloc(ParseNode {
                rule_name: NAME,
                content: ParseContent::Terminal("t"),
                span: Span::new(0, 1),
            });
        }
        arena.alloc_shaped_values(vec![PgenValue::Null, PgenValue::Null]);
        arena.alloc_shaped_pairs(vec![("k", PgenValue::Null)]);
        arena.alloc_rendered_string(String::from("x"));

        let footprint = arena.footprint();
        let chunks = footprint
            .chunks
            .expect("census armed explicitly, so the chunk legs are measured");

        assert_eq!(chunks.nodes.items, 22);
        assert_eq!(chunks.nodes.capacity_items, 63, "21 retired + 42 live slots");
        assert_eq!(chunks.nodes.chunks, 2);
        assert_eq!(
            chunks.nodes.chunk_bytes,
            63 * std::mem::size_of::<ParseNode<'_>>()
        );
        // ⛔ The whole point of the leg: chunk bytes EXCEED item bytes, and by how
        // much is now a measurement rather than the `[items, ~2 x items]` band.
        assert!(
            chunks.nodes.chunk_bytes > footprint.node_bytes,
            "chunk bytes {} must exceed item bytes {}",
            chunks.nodes.chunk_bytes,
            footprint.node_bytes
        );

        // The three side arenas are wired too — the failure mode of the first
        // owned-heap cut was a leg that silently read zero.
        assert_eq!(chunks.shaped_values.items, 2);
        assert_eq!(chunks.shaped_pairs.items, 1);
        assert_eq!(chunks.rendered_strings.items, 1);
        for stat in [
            chunks.nodes,
            chunks.shaped_values,
            chunks.shaped_pairs,
            chunks.rendered_strings,
        ] {
            assert!(stat.capacity_items >= stat.items);
            assert!(stat.chunk_bytes > 0, "every touched arena has a live chunk");
        }
        assert!(chunks.items_agree(), "the model must agree with Arena::len()");
        assert_eq!(
            chunks.extend_regrow_events(),
            0,
            "both extend call sites pass exact-size iterators"
        );
        assert_eq!(
            footprint.allocated_bytes(),
            Some(chunks.total_bytes() + footprint.owned.unwrap().total_bytes())
        );
        assert_eq!(
            footprint.touched_bytes(),
            Some(chunks.touched_total_bytes() + footprint.owned.unwrap().total_bytes())
        );
        // ⛔ THE BAND IS ORDERED AND BOTH ENDS ARE STRICT HERE: the item-only
        // lower bound is below the written bytes, which are below the allocated
        // bytes. A collapse at either end would mean a leg is not wired.
        assert!(
            footprint.total_with_owned_bytes().unwrap() < footprint.touched_bytes().unwrap(),
            "written chunk bytes must exceed the item bytes they hold"
        );
        assert!(
            footprint.touched_bytes().unwrap() < footprint.allocated_bytes().unwrap(),
            "allocated chunk bytes must exceed the written ones while a chunk has a tail"
        );

        // ⛔ THE CONTROL: disarmed reports `None`, never `Some(0)` — a chunk census
        // that was never armed would otherwise read as "this parse allocated no
        // chunks", which is the precise confusion `-0122` was withdrawn for.
        let disarmed = NodeArena::with_owned_heap_census(false);
        disarmed.alloc(ParseNode {
            rule_name: NAME,
            content: ParseContent::Terminal("t"),
            span: Span::new(0, 1),
        });
        let disarmed_footprint = disarmed.footprint();
        assert_eq!(disarmed_footprint.census.nodes, 1, "the node still lands");
        assert!(
            disarmed_footprint.chunks.is_none(),
            "a chunk census that was never armed must report NOT MEASURED, not zero"
        );
        assert_eq!(disarmed_footprint.allocated_bytes(), None);
        assert_eq!(disarmed_footprint.touched_bytes(), None);
    }

    /// RGX-0078.5.j.4 (`-0200`) — the BARE id-only guard path: bare frames
    /// maintain only `rule_id_stack`; the cycle scan sees them, the depth
    /// ceiling counts them, per-stack truncation restores each stack to its
    /// own snapshot, and with zero bare frames every surface degenerates to
    /// the paired lockstep behavior.
    #[test]
    fn recursion_guard_bare_id_only_path_semantics() {
        // 1. Paired degeneracy: no bare frames ⇒ lockstep intact and the
        //    id-aware check matches the legacy name-scan verdicts.
        let mut paired = RecursionGuard::new(4);
        paired.enter_id(1, "alpha", 0);
        paired.enter_id(2, "beta", 3);
        assert_eq!(paired.parse_stack.len(), paired.rule_id_stack.len());
        assert_eq!(paired.check_cycle_id(2, 3), CycleType::Infinite);
        assert_eq!(paired.check_cycle_id(2, 1), CycleType::LeftRecursive);
        assert_eq!(paired.check_cycle_id(3, 5), CycleType::None);

        // 2. Bare frames participate in the cycle scan exactly like paired
        //    frames (same-id same-position ⇒ Infinite; regressing ⇒ Left).
        let mut guard = RecursionGuard::new(4);
        guard.enter_id(1, "alpha", 0);
        guard.enter_id_bare(7, 2);
        assert_eq!(guard.parse_stack.len(), 1);
        assert_eq!(guard.rule_id_stack.len(), 2);
        assert_eq!(guard.check_cycle_id(7, 2), CycleType::Infinite);
        assert_eq!(guard.check_cycle_id(7, 1), CycleType::LeftRecursive);

        // 3. The depth ceiling counts the TOTAL live-frame depth (the ID
        //    stack), not the shallow name stack.
        guard.enter_id_bare(8, 4);
        guard.enter_id_bare(9, 6);
        match guard.check_cycle_id(10, 8) {
            CycleType::MutualRecursive { depth, .. } => assert_eq!(depth, 4),
            other => panic!("expected the depth ceiling at 4 total frames, got {other:?}"),
        }

        // 4. Per-stack truncation restores each stack to its OWN snapshot.
        let (name_len, id_len) = (guard.parse_stack.len(), guard.rule_id_stack.len());
        guard.enter_id(12, "extra", 9);
        guard.enter_id_bare(11, 10);
        guard.truncate_stacks(name_len, id_len);
        assert_eq!(guard.parse_stack.len(), name_len);
        assert_eq!(guard.rule_id_stack.len(), id_len);

        // 5. exit_bare pops only the ID stack, restoring the pre-bare state.
        guard.exit_bare();
        guard.exit_bare();
        guard.exit_bare();
        assert_eq!(guard.parse_stack.len(), 1);
        assert_eq!(guard.rule_id_stack.len(), 1);
        assert_eq!(guard.check_cycle_id(1, 0), CycleType::Infinite);
    }

    /// `ENGINE-UNIVERSAL-SERVICES.68` — the cycle check stops at the first frame that began before the asked position. It
    /// answers as a reading of the whole stack does, oldest frame first, on 20,000 stacks: the verdict and the blocking
    /// frame. Half of the stacks hold starts out of order, which no parse was seen to push, and still get the same answer.
    #[test]
    fn the_cycle_check_answers_as_a_reading_of_the_whole_stack() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut draw = move |below: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % below) as usize
        };
        let (mut blocked, mut free) = (0, 0);
        for stack in 0..20_000 {
            let ordered = stack % 2 == 0;
            let mut guard = RecursionGuard::new(usize::MAX);
            let mut start = 0usize;
            for _ in 0..draw(12) {
                start = if ordered { start + draw(3) } else { draw(9) };
                let rule = draw(6) as RuleId;
                if draw(2) == 0 { guard.enter_id_bare(rule, start) } else { guard.enter_id(rule, "rule", start) }
                if draw(5) == 0 {
                    let kept = draw(guard.rule_id_stack.len() as u64 + 1);
                    guard.truncate_stacks(0, kept);
                    start = guard.rule_id_stack.last().map_or(0, |(_, start)| *start);
                }
            }
            let (rule, position) = (draw(6) as RuleId, if ordered { start + draw(2) } else { draw(9) });
            let oldest = guard.rule_id_stack.iter().position(|(id, start)| *id == rule && *start >= position);
            let wanted = match oldest {
                None => CycleType::None,
                Some(index) if guard.rule_id_stack[index].1 == position => CycleType::Infinite,
                Some(_) => CycleType::LeftRecursive,
            };
            guard.last_block_frame = usize::MAX;
            assert_eq!(guard.check_cycle_id(rule, position), wanted, "{:?} {rule} {position}", guard.rule_id_stack);
            assert_eq!(guard.last_block_frame, oldest.unwrap_or(usize::MAX));
            if oldest.is_some() { blocked += 1 } else { free += 1 }
        }
        assert!(blocked > 2_000 && free > 2_000, "both answers are drawn often: {blocked} and {free}");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.65` — THE CEILING IS THE HOST'S STACK, AND AN
    /// UNKNOWN HOST IS ANSWERED CONSERVATIVELY.
    ///
    /// Two arms, and the first one is the one that must never regress: off a
    /// dedicated parse thread the process cannot know how much stack it owns, so
    /// the compiled sample depth stays a hard ceiling and the guard behaves
    /// exactly as it did before this leaf. On a dedicated parse thread the same
    /// threshold is only a place to MEASURE, and the measurement moves it out.
    #[test]
    fn recursion_ceiling_is_derived_from_real_stack_headroom() {
        // ARM 1 (the fallback, and the pre-`.65` behaviour): a libtest worker has
        // no recorded extent, so reaching the threshold rejects.
        assert_eq!(
            crate::dedicated_parse_stack::current_parse_stack_extent(),
            None
        );
        let mut unknown_host = RecursionGuard::new(4);
        for id in 0..4u16 {
            unknown_host.enter_id(id, "frame", id as usize);
        }
        match unknown_host.check_cycle_id(9, 99) {
            CycleType::MutualRecursive { depth, .. } => assert_eq!(depth, 4),
            other => panic!("an unknown host stack must keep the compiled floor, got {other:?}"),
        }
        assert_eq!((unknown_host.last_ceiling_depth, unknown_host.ceiling_position), (4, Some(99)));
        // `.164`: the stack is spent once, for the whole parse. An entry at any depth is refused, and the place stays.
        while !unknown_host.rule_id_stack.is_empty() {
            unknown_host.exit();
            let verdict = unknown_host.check_cycle_id(9, 7);
            assert_eq!(verdict, CycleType::MutualRecursive { depth: 4, rules: Vec::new() });
        }
        assert_eq!(unknown_host.ceiling_position, Some(99));

        // ARM 2 (the derived path): on a dedicated parse thread the same guard
        // measures headroom instead, extends the sample point, and does not
        // reject.
        let measured =
            crate::dedicated_parse_stack::run_on_dedicated_parse_stack("pgen-test-ceiling", || {
                let mut known_host = RecursionGuard::new(4);
                for id in 0..4u16 {
                    known_host.enter_id(id, "frame", id as usize);
                }
                let verdict = known_host.check_cycle_id(9, 99);
                (known_host.max_depth, verdict, known_host.last_ceiling_depth)
            });
        // `DedicatedParseStackError` carries a panic payload and is not `Debug`.
        let Ok((extended_to, verdict, fired_at)) = measured else {
            panic!("dedicated parse-stack spawn failed");
        };
        assert_eq!(
            verdict,
            CycleType::None,
            "a stack with headroom left must not be refused"
        );
        assert!(
            extended_to > 4,
            "the sample point must move out when the host can carry more frames, got {extended_to}"
        );
        assert_eq!(fired_at, 0, "nothing fired, so nothing may be reported");
    }

    /// `ENGINE-UNIVERSAL-SERVICES.69`(d) — EVERY REFUSAL NAMES ITS CAUSE AND
    /// CARRIES A BYTE QUANTITY, AND A NOT-MEASURED FIELD IS DISTINGUISHABLE
    /// FROM A MEASURED ZERO.
    ///
    /// Before this, five situations returned the same `false` and a rejection
    /// reported the same frame count in all five, so an operator could not tell
    /// *"this input is too deep for this host"* from *"this parse ran on a
    /// thread whose stack size we never knew"*. Each arm below is that
    /// distinction, and the last assertion is the one that keeps the instrument
    /// free: the ACCEPT path must record nothing at all.
    #[test]
    fn stack_probe_records_a_cause_and_a_spend_at_every_refusal() {
        use crate::dedicated_parse_stack as dps;

        // ARM 1 — off a dedicated parse thread NOTHING about bytes is knowable,
        // and the observation must say so rather than publish zeros that read
        // as measurements.
        dps::clear_last_stack_probe_refusal();
        let mut unknown_host = RecursionGuard::new(4);
        assert!(
            !unknown_host.extend_depth_probe(4),
            "an unknown extent is never a licence to extend"
        );
        let observed = dps::last_stack_probe_refusal().expect("the refusal must be recorded");
        assert_eq!(observed.cause, dps::StackProbeRefusal::ExtentUnknown);
        assert_eq!(observed.depth, 4, "the reading must name the depth it was asked about");
        assert!(!observed.spend_is_measured());
        assert_eq!(
            (
                observed.used_bytes,
                observed.reservation_bytes,
                observed.budget_bytes,
                observed.bytes_per_frame,
            ),
            (0, 0, 0, 0),
            "an unknown extent must not invent a byte quantity"
        );

        // ARM 2 — on a dedicated parse thread the extent IS known, so a refusal
        // that still fires names a different cause and carries the reservation.
        // An absurd depth makes the per-frame quotient un-dividable without
        // having to spend the stack to get there.
        let measured =
            dps::run_on_dedicated_parse_stack("pgen-test-probe-cause", || {
                let mut guard = RecursionGuard::new(4);
                dps::clear_last_stack_probe_refusal();
                let refused = guard.extend_depth_probe(usize::MAX);
                let undividable = dps::last_stack_probe_refusal();
                // A shallow, honest depth is affordable, so the probe EXTENDS.
                dps::clear_last_stack_probe_refusal();
                let extended = guard.extend_depth_probe(4);
                (refused, undividable, extended, dps::last_stack_probe_refusal())
            });
        let Ok((refused, undividable, extended, after_extend)) = measured else {
            panic!("dedicated parse-stack spawn failed");
        };
        assert!(!refused, "an un-dividable per-frame cost must still refuse");
        let undividable = undividable.expect("the refusal must be recorded");
        assert_eq!(
            undividable.cause,
            dps::StackProbeRefusal::FrameCostUnmeasurable,
            "a known extent must not report ExtentUnknown"
        );
        assert!(
            undividable.spend_is_measured(),
            "the SPEND is real here; it is the per-frame quotient that is not"
        );
        assert!(
            undividable.reservation_bytes >= dps::MIN_DEDICATED_PARSE_STACK_BYTES,
            "a dedicated thread must report its real reservation, got {}",
            undividable.reservation_bytes
        );

        // RED CONTROL — the instrument must cost the accept path nothing, and
        // "nothing" includes not leaving a reading behind. If the probe recorded
        // on success, every deep-but-fine parse would report a refusal.
        assert!(extended, "a shallow depth on a real reservation must extend");
        assert_eq!(
            after_extend, None,
            "the accept path must record no refusal"
        );
    }

    /// `ENGINE-UNIVERSAL-SERVICES.69`(d) — THE TERMINAL REFUSAL ARM, REACHED BY
    /// REALLY SPENDING THE STACK RATHER THAN BY ASSERTING IT.
    ///
    /// `NoFrameAffordable` is the arm a genuinely too-deep input lands on: the
    /// probe stops because one more frame at the MEASURED per-frame cost no
    /// longer fits in what is left of the budget. Reaching it needs the spend to
    /// pass half the budget (`affordable = (budget − used) / (used / depth)`
    /// reaches `0` at `used > budget/2` when `depth == 1`), so this test burns
    /// real stack — the same technique `dedicated_thread_has_the_big_stack`
    /// already uses, at a larger size.
    ///
    /// ⛔ `BudgetExhausted` is deliberately NOT asserted here: it needs a spend
    /// past the whole budget (240 MiB of the 256 MiB default), which would put
    /// the test within 16 MiB of the guard page it exists to keep parses away
    /// from. It is covered by the real-input measurement in the leaf instead,
    /// and this comment is the record that the gap is known rather than missed.
    #[test]
    fn stack_probe_names_the_terminal_refusal_after_a_real_spend() {
        use crate::dedicated_parse_stack as dps;

        const BALLAST: usize = 64 * 1024;

        // ⛔⛔ `ENGINE-UNIVERSAL-SERVICES.87`(c) — THIS TEST USED TO READ THE PROCESS
        // RESERVATION AND SKIP ITSELF WHEN IT WAS LARGE, WHICH MADE ITS COVERAGE A
        // FUNCTION OF THE HOST. It burned `budget/2 + budget/8` of
        // `dedicated_parse_stack_bytes()` and returned early past a 200 MiB safe-burn
        // cap — reached at any reservation above ≈341 MiB. That was already true for an
        // operator setting `PGEN_PARSE_STACK_BYTES`, and `.69`(a) would have made it
        // true BY DEFAULT on every host above 16 GiB had the derivation not been capped:
        // this host's uncapped share is 384 MiB, whose 225 MiB burn clears the cap and
        // SKIPS, silently, with the test still reporting GREEN.
        //
        // ⭐ Pinning removes the host from the denominator AND makes the test cheaper:
        // the spend needed to reach `NoFrameAffordable` is a fixed fraction of the
        // reservation, so naming the floor burns **56 MiB** where the 256 MiB reference
        // burned 150 MiB. There is no skip branch left to be vacuous.
        const PINNED_RESERVATION: usize = dps::MIN_DEDICATED_PARSE_STACK_BYTES;
        let budget = PINNED_RESERVATION - PINNED_RESERVATION / STACK_HEADROOM_RESERVE_DIVISOR;
        // Clear the half-budget threshold with a margin, then round to frames.
        let target = budget / 2 + budget / 8;
        let frames = target / BALLAST + 1;

        #[inline(never)]
        fn burn(remaining: usize, guard: &mut RecursionGuard) -> bool {
            let mut ballast = [0u8; BALLAST];
            ballast[remaining % ballast.len()] = remaining as u8;
            std::hint::black_box(&ballast);
            if remaining == 0 {
                // `depth == 1` makes the measured per-frame cost the WHOLE
                // spend, which is what drives `affordable` to zero.
                guard.extend_depth_probe(1)
            } else {
                burn(remaining - 1, guard)
            }
        }

        let measured = dps::run_on_dedicated_parse_stack_with_reservation(
            "pgen-test-probe-terminal",
            PINNED_RESERVATION,
            move || {
                let mut guard = RecursionGuard::new(4);
                dps::clear_last_stack_probe_refusal();
                let extended = burn(frames, &mut guard);
                (extended, dps::last_stack_probe_refusal())
            },
        );
        let Ok((extended, observed)) = measured else {
            panic!("dedicated parse-stack spawn failed");
        };
        // ⭐ `.87`(c) — the thread really was created at the PINNED size, so this test
        // measures what it names. Without this the pin could silently not apply and the
        // assertions below would still pass at the process reservation.
        assert_eq!(
            observed
                .as_ref()
                .map(|o| o.reservation_bytes)
                .unwrap_or_default(),
            PINNED_RESERVATION,
            "the burn must run on the reservation this test PINNED, not the process one"
        );
        assert!(!extended, "a spend past half the budget must not extend");
        let observed = observed.expect("the refusal must be recorded");
        assert_eq!(
            observed.cause,
            dps::StackProbeRefusal::NoFrameAffordable,
            "a real spend inside the budget is NOT BudgetExhausted: used={} budget={}",
            observed.used_bytes,
            observed.budget_bytes
        );
        assert!(
            observed.spend_is_measured() && observed.used_bytes >= target,
            "the reading must be the real spend, got {} for a {}-byte burn",
            observed.used_bytes,
            target
        );
        assert!(
            observed.used_bytes < observed.budget_bytes,
            "this arm is reached with budget LEFT — that is what distinguishes it"
        );
        assert_eq!(
            observed.bytes_per_frame, observed.used_bytes,
            "at depth 1 the per-frame cost IS the whole spend"
        );
    }

    /// RGX-0078.5.i.1.t2 — the loud-refusal opt-in accepts EXACTLY "1"
    /// (whitespace-trimmed); everything else refuses the silent
    /// non-bootstrap → bootstrap annotation fallback.
    #[test]
    fn bootstrap_annotation_fallback_opt_in_accepts_exactly_one() {
        for allowed in [Some("1"), Some(" 1 "), Some("1\n")] {
            assert!(
                RustASTPipeline::bootstrap_annotation_fallback_allowed(allowed),
                "{allowed:?} should license the fallback"
            );
        }
        for refused in [
            None,
            Some(""),
            Some("0"),
            Some("true"),
            Some("yes"),
            Some("11"),
        ] {
            assert!(
                !RustASTPipeline::bootstrap_annotation_fallback_allowed(refused),
                "{refused:?} must refuse the fallback"
            );
        }
    }

    /// GRAMMAR-WELLFORMED.A2.6 — the elimination pass must REPORT what it did, because that record
    /// is the only sound basis for the linter's "handled" verdict. A silently-empty outcome would
    /// make every cycle read as unhandled; a fabricated one would restore the defect this leaf fixed.
    #[test]
    fn transform_from_raw_ast_reports_what_the_lr_pass_actually_eliminated() {
        // expr := expr "+" term | term ; term := "n"   — the inline DIRECT shape A2.5 normalizes,
        // after which the existing planner eliminates it.
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        assert!(
            !pipeline.left_recursion_elimination_outcome().ran,
            "before any transform the outcome must not claim a pass ran"
        );
        let raw_ast_data = vec![
            json!([
                ["rule", "expr"],
                ["rule_reference", "expr"],
                ["quoted_string", "+"],
                ["rule_reference", "term"],
                ["operator", "|"],
                ["rule_reference", "term"]
            ]),
            json!([["rule", "term"], ["quoted_string", "n"]]),
        ];
        pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");

        let outcome = pipeline.left_recursion_elimination_outcome();
        assert!(outcome.ran, "the pass runs by default");
        assert!(
            outcome.eliminated_base_rules.contains(&"expr".to_string()),
            "the pass rewrote `expr`, so its record must name it: {outcome:?}"
        );
        assert!(
            !outcome.normalized_direct_alternatives.is_empty(),
            "the direct-LR alternative was normalized first, so it must be recorded: {outcome:?}"
        );

        // A grammar with NO left recursion leaves an empty — but still `ran: true` — record, so
        // "nothing eliminated" is distinguishable from "no pass ran".
        let clean_pipeline = RustASTPipeline::new(PipelineConfig::default());
        clean_pipeline
            .transform_from_raw_ast(&[json!([["rule", "only"], ["quoted_string", "n"]])])
            .expect("raw_ast transformation should succeed");
        let clean = clean_pipeline.left_recursion_elimination_outcome();
        assert!(clean.ran);
        assert!(clean.eliminated_base_rules.is_empty(), "{clean:?}");

        // Disabling the pass must NOT be reported as "ran and eliminated nothing".
        let disabled_pipeline = RustASTPipeline::new(PipelineConfig {
            eliminate_left_recursion: false,
            ..PipelineConfig::default()
        });
        disabled_pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        assert!(
            !disabled_pipeline.left_recursion_elimination_outcome().ran,
            "a disabled pass must report `ran: false`, never a silent empty success"
        );
    }

    #[test]
    fn transform_from_raw_ast_preserves_return_and_semantic_annotations() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "expr"],
            ["semantic_annotation", ["priority", "[9, 1]"]],
            ["rule_reference", "lhs"],
            ["operator", "|"],
            ["rule_reference", "rhs"],
            ["return_scalar", "$1"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        let branch_annotations = annotations
            .branch_return_annotations
            .get("expr")
            .expect("rule return annotations should exist");
        assert_eq!(branch_annotations.len(), 2);
        assert!(branch_annotations[0].is_none());
        let return_annotation = branch_annotations[1]
            .as_ref()
            .expect("second branch should carry return annotation");
        assert_eq!(return_annotation.annotation_type, "return_scalar");
        assert_eq!(return_annotation.annotation_content, "$1");
        assert!(return_annotation.parsed_ast.is_some());

        let semantic_annotations = annotations
            .semantic_annotations
            .get("expr")
            .expect("rule semantic annotations should exist");
        assert_eq!(semantic_annotations.len(), 1);
        match &semantic_annotations[0] {
            SemanticAnnotation::Named { name, ast } => {
                assert_eq!(name, "priority");
                assert!(matches!(
                    ast,
                    UnifiedSemanticAST::Structured { canonical, .. } if canonical == "[9, 1]"
                ));
            }
            _ => panic!("semantic annotation should be captured as named directive"),
        }

        let branch_semantic_annotations = annotations
            .branch_semantic_annotations
            .get("expr")
            .expect("rule branch semantic annotations should exist");
        assert_eq!(branch_semantic_annotations.len(), 2);
        assert!(branch_semantic_annotations[0].is_empty());
        assert!(branch_semantic_annotations[1].is_empty());
    }

    // LEXICAL-ANNOTATIONS.3c — a `lexical_annotation` token in the raw_ast is parsed
    // into a per-rule `FollowRestriction`, carried into `Annotations`, and NEVER leaks
    // into `syntax_elements` (which would corrupt the IR — the `-0011` revert cause).
    #[test]
    fn transform_from_raw_ast_carries_lexical_follow_restriction() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "lt"],
            [
                "lexical_annotation",
                {
                    "polarity": "forbid",
                    "items": [
                        { "kind": "regex", "value": "\\w" },
                        { "kind": "literal", "value": "<" }
                    ]
                }
            ],
            ["quoted_string", "<"]
        ])];

        let (grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        let restriction = annotations
            .lexical_follow_restrictions
            .get("lt")
            .expect("rule `lt` should carry a follow-restriction");
        assert!(restriction.forbid, "[>! …] is a FORBID restriction");
        assert_eq!(restriction.items.len(), 2);
        assert_eq!(restriction.items[0], FollowItem::Regex("\\w".to_string()));
        assert_eq!(restriction.items[1], FollowItem::Literal("<".to_string()));

        // The directive token must NOT have leaked into the rule's syntax: `lt`'s body
        // is exactly the single `"<"` terminal (an Atom), not a sequence padded with the
        // annotation token.
        let lt_node = grammar_tree.get("lt").expect("rule `lt` should exist");
        assert!(
            matches!(lt_node, ASTNode::Atom { .. }),
            "lt body must be a single terminal Atom, got {:?}",
            lt_node
        );
    }

    #[test]
    fn transform_from_raw_ast_preserves_branch_semantic_annotations() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "expr"],
            ["rule_reference", "lhs"],
            ["operator", "|"],
            [
                "semantic_annotation_inline",
                [
                    "predicate",
                    "{ name: has_fact, args: [type_name, $rhs], phase: branch, view: raw }"
                ]
            ],
            ["rule_reference", "rhs"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        let branch_semantic_annotations = annotations
            .branch_semantic_annotations
            .get("expr")
            .expect("branch semantic annotations should exist");
        assert_eq!(branch_semantic_annotations.len(), 2);
        assert!(branch_semantic_annotations[0].is_empty());
        assert_eq!(branch_semantic_annotations[1].len(), 1);
        match &branch_semantic_annotations[1][0] {
            SemanticAnnotation::Named { name, ast } => {
                assert_eq!(name, "predicate");
                assert!(matches!(
                    ast,
                    UnifiedSemanticAST::Structured { canonical, .. }
                        if canonical
                            == "{ name: has_fact, args: [type_name, $rhs], phase: branch, view: raw }"
                ));
            }
            other => panic!(
                "branch semantic annotation should be captured as named directive, got {:?}",
                other
            ),
        }
    }

    #[test]
    fn transform_from_raw_ast_preserves_mid_sequence_semantic_annotations() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "expr"],
            ["rule_reference", "alpha"],
            [
                "semantic_annotation_mid_sequence",
                [
                    "predicate",
                    "{ name: has_fact, args: [type_name, $beta], phase: branch, view: raw }"
                ]
            ],
            ["rule_reference", "beta"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        assert!(
            annotations
                .branch_semantic_annotations
                .get("expr")
                .is_none(),
            "mid-sequence-only annotations should not create a separate branch-local annotation entry"
        );

        let mid_sequence_annotations = annotations
            .branch_mid_sequence_semantic_annotations
            .get("expr")
            .expect("mid-sequence semantic annotations should exist");
        assert_eq!(mid_sequence_annotations.len(), 1);
        assert_eq!(mid_sequence_annotations[0].len(), 1);
        let entry = &mid_sequence_annotations[0][0];
        assert_eq!(entry.syntax_position, 1);
        assert_eq!(entry.group_depth, 0);
        match &entry.annotation {
            SemanticAnnotation::Named { name, ast } => {
                assert_eq!(name, "predicate");
                assert!(matches!(
                    ast,
                    UnifiedSemanticAST::Structured { canonical, .. }
                        if canonical
                            == "{ name: has_fact, args: [type_name, $beta], phase: branch, view: raw }"
                ));
            }
            other => panic!(
                "mid-sequence semantic annotation should be captured as named directive, got {:?}",
                other
            ),
        }
    }

    #[test]
    fn transform_from_raw_ast_promotes_transform_semantic_payload() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "int_rule"],
            [
                "semantic_annotation",
                ["transform", "str::parse::<i64>().unwrap_or(0)"]
            ],
            ["regex", "[-+]?[0-9]+"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        let semantic_annotations = annotations
            .semantic_annotations
            .get("int_rule")
            .expect("semantic annotation should be present for int_rule");
        assert_eq!(semantic_annotations.len(), 1);
        match &semantic_annotations[0] {
            SemanticAnnotation::Named { name, ast } => {
                assert_eq!(name, "transform");
                assert!(matches!(
                    ast,
                    UnifiedSemanticAST::TransformExpr { expression }
                        if expression == "str::parse::<i64>().unwrap_or(0)"
                ));
            }
            _ => panic!("transform semantic annotation should be named"),
        }
    }

    #[test]
    fn transform_from_raw_ast_nonbootstrap_legacy_semantic_does_not_use_marker_transform_fallback()
    {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "legacy_sem_rule"],
            ["semantic_annotation", "str::parse::<i64>().unwrap_or(0)"],
            ["regex", "[-+]?[0-9]+"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        let semantic_annotations = annotations
            .semantic_annotations
            .get("legacy_sem_rule")
            .expect("legacy semantic annotation should be present");
        assert_eq!(semantic_annotations.len(), 1);
        match &semantic_annotations[0] {
            SemanticAnnotation::Legacy(UnifiedSemanticAST::Raw { content }) => {
                assert_eq!(content, "str::parse::<i64>().unwrap_or(0)")
            }
            other => panic!(
                "non-bootstrap legacy semantic should stay raw and not transform fallback: {:?}",
                other
            ),
        }
    }

    #[cfg(feature = "generated_parsers")]
    #[test]
    fn transform_from_raw_ast_nonbootstrap_named_semantic_preserves_payload_when_backend_rejects() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "bad_sem_rule"],
            ["semantic_annotation", ["priority", "\"unterminated"]],
            ["regex", "[0-9]+"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("invalid named semantic payload should remain preserved when backend rejects");
        let annotations = annotations.expect("annotations should be preserved");
        let semantic_annotations = annotations
            .semantic_annotations
            .get("bad_sem_rule")
            .expect("semantic annotation should be present");
        assert_eq!(semantic_annotations.len(), 1);
        match &semantic_annotations[0] {
            SemanticAnnotation::Named { name, ast } => {
                assert_eq!(name, "priority");
                assert!(matches!(
                    ast,
                    UnifiedSemanticAST::Raw { content } if content == "\"unterminated"
                ));
            }
            other => panic!(
                "expected named semantic annotation with preserved raw payload, got {:?}",
                other
            ),
        }
    }

    // BRANCH-BROADCAST-FIX.2 — whole-body parens group with a trailing
    // annotation: `item = ( "D" | "S" ) -> $text`. step2_group_by_or unwraps
    // the group's alternatives into the rule's own runtime branches, so the
    // broadcast annotation must land on EVERY runtime branch (the 2026-05-14
    // outer remap collapsed it to branch 0 only — the regression that re-broke
    // task #38's `string_literal` exemplar).
    #[test]
    fn whole_body_group_trailing_annotation_broadcasts_to_every_runtime_branch() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![
            json!([
                ["rule", "item"],
                ["group_open", "("],
                ["quoted_string", "D"],
                ["operator", "|"],
                ["quoted_string", "S"],
                ["group_close", ")"],
                ["return_scalar", "$text"]
            ]),
            // The defect is shape-level, not `$text`-specific: lock the
            // object form too.
            json!([
                ["rule", "other"],
                ["group_open", "("],
                ["quoted_string", "X"],
                ["operator", "|"],
                ["quoted_string", "Y"],
                ["group_close", ")"],
                ["return_object", "{kind: $1}"]
            ]),
        ];

        let (grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        for (rule, expected_type, expected_content) in [
            ("item", "return_scalar", "$text"),
            ("other", "return_object", "{kind: $1}"),
        ] {
            // The runtime branch structure: the group's Or is the rule root.
            let node = grammar_tree.get(rule).expect("rule should exist");
            match node {
                ASTNode::Or { alternatives } => assert_eq!(
                    alternatives.len(),
                    2,
                    "{} should unwrap to a 2-branch Or root",
                    rule
                ),
                other => panic!("{} root should be Or, got {:?}", rule, other),
            }
            let branches = annotations
                .branch_return_annotations
                .get(rule)
                .unwrap_or_else(|| panic!("{} return annotations should exist", rule));
            assert_eq!(
                branches.len(),
                2,
                "{} should carry one annotation slot per runtime branch",
                rule
            );
            for (idx, slot) in branches.iter().enumerate() {
                let ann = slot.as_ref().unwrap_or_else(|| {
                    panic!("{} branch {} should carry the broadcast annotation", rule, idx)
                });
                assert_eq!(ann.annotation_type, expected_type);
                assert_eq!(ann.annotation_content, expected_content);
            }
        }
    }

    // BRANCH-BROADCAST-FIX.2 — whole-body group with PER-BRANCH annotations
    // keeps each annotation on its own runtime branch (previously both
    // collapsed into branch 0, last one winning).
    #[test]
    fn whole_body_group_per_branch_annotations_keep_their_branches() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "lit"],
            ["group_open", "("],
            ["quoted_string", "a"],
            ["return_scalar", "$1"],
            ["operator", "|"],
            ["quoted_string", "b"],
            // `$0`, the whole match: a label the first branch's does not share. It read `$2` until
            // `ANNOTATION-CONTRACT.15` slice 2, past this one-part alternative, which the load now refuses.
            ["return_scalar", "$0"],
            ["group_close", ")"]
        ])];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        let branches = annotations
            .branch_return_annotations
            .get("lit")
            .expect("lit return annotations should exist");
        assert_eq!(branches.len(), 2);
        assert_eq!(
            branches[0].as_ref().map(|a| a.annotation_content.as_str()),
            Some("$1")
        );
        assert_eq!(
            branches[1].as_ref().map(|a| a.annotation_content.as_str()),
            Some("$0")
        );
    }

    // BRANCH-BROADCAST-FIX.2 — the documented disambiguations stay intact:
    // `(A|B) | C -> ann` binds ann to C only (the annotation does not follow
    // a group_close), and `A | (B|C) -> ann` binds ann to the outer branch
    // holding the group (broadcast within that branch's nested Or).
    #[test]
    fn mixed_and_trailing_group_annotation_disambiguation_is_unchanged() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![
            // mixed = ( a | b ) | c -> ann
            json!([
                ["rule", "mixed"],
                ["group_open", "("],
                ["rule_reference", "a"],
                ["operator", "|"],
                ["rule_reference", "b"],
                ["group_close", ")"],
                ["operator", "|"],
                ["rule_reference", "c"],
                ["return_scalar", "$1"]
            ]),
            // trailing = a | ( b | c ) -> ann
            json!([
                ["rule", "trailing"],
                ["rule_reference", "a"],
                ["operator", "|"],
                ["group_open", "("],
                ["rule_reference", "b"],
                ["operator", "|"],
                ["rule_reference", "c"],
                ["group_close", ")"],
                ["return_scalar", "$1"]
            ]),
        ];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        for rule in ["mixed", "trailing"] {
            let branches = annotations
                .branch_return_annotations
                .get(rule)
                .unwrap_or_else(|| panic!("{} return annotations should exist", rule));
            assert_eq!(branches.len(), 2, "{} has 2 top-level branches", rule);
            assert!(
                branches[0].is_none(),
                "{} branch 0 must not carry the annotation",
                rule
            );
            assert_eq!(
                branches[1].as_ref().map(|a| a.annotation_content.as_str()),
                Some("$1"),
                "{} branch 1 must carry the annotation",
                rule
            );
        }
    }

    // BRANCH-BROADCAST-FIX.2 — the 2026-05-14 codegen-drop patterns (A)–(D)
    // stay green: groups that are SUB-PARTS of a sequence (not the whole
    // body) keep the outer remap so inner-indexed annotations are not lopped
    // off by the runtime-branch truncation.
    #[test]
    fn inner_group_remap_patterns_a_through_d_stay_green() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![
            // (A) id ( a | b )* -> ann   — single-branch rule, trailing group
            //     quantifier; annotation is rule-level (outer branch 0).
            json!([
                ["rule", "pat_a"],
                ["rule_reference", "id"],
                ["group_open", "("],
                ["rule_reference", "a"],
                ["operator", "|"],
                ["rule_reference", "b"],
                ["group_close", ")"],
                ["operator", "*"],
                ["return_object", "{kind: $1}"]
            ]),
            // (B) ( a | b | c )? id -> ann — leading optional group.
            json!([
                ["rule", "pat_b"],
                ["group_open", "("],
                ["rule_reference", "a"],
                ["operator", "|"],
                ["rule_reference", "b"],
                ["operator", "|"],
                ["rule_reference", "c"],
                ["group_close", ")"],
                ["operator", "?"],
                ["rule_reference", "id"],
                ["return_object", "{kind: $2}"]
            ]),
            // (C) x | y | ( a )? id -> ann — annotation on the LAST top-level
            //     branch, which contains an inner optional group.
            json!([
                ["rule", "pat_c"],
                ["rule_reference", "x"],
                ["operator", "|"],
                ["rule_reference", "y"],
                ["operator", "|"],
                ["group_open", "("],
                ["rule_reference", "a"],
                ["group_close", ")"],
                ["operator", "?"],
                ["rule_reference", "id"],
                ["return_object", "{kind: $2}"]
            ]),
            // (D) ( a | b )? id -> ann0 | z -> ann1 — per-branch annotations
            //     in a multi-branch rule whose first branch holds a group.
            json!([
                ["rule", "pat_d"],
                ["group_open", "("],
                ["rule_reference", "a"],
                ["operator", "|"],
                ["rule_reference", "b"],
                ["group_close", ")"],
                ["operator", "?"],
                ["rule_reference", "id"],
                ["return_object", "{kind: $2}"],
                ["operator", "|"],
                ["rule_reference", "z"],
                ["return_object", "{kind: $1}"]
            ]),
        ];

        let (_grammar_tree, _rule_order, annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");
        let annotations = annotations.expect("annotations should be preserved");

        // (A): one runtime branch, annotation present at branch 0.
        let pat_a = annotations
            .branch_return_annotations
            .get("pat_a")
            .expect("pat_a annotations");
        assert_eq!(pat_a.len(), 1);
        assert_eq!(
            pat_a[0].as_ref().map(|a| a.annotation_content.as_str()),
            Some("{kind: $1}")
        );

        // (B): one runtime branch, annotation present at branch 0.
        let pat_b = annotations
            .branch_return_annotations
            .get("pat_b")
            .expect("pat_b annotations");
        assert_eq!(pat_b.len(), 1);
        assert_eq!(
            pat_b[0].as_ref().map(|a| a.annotation_content.as_str()),
            Some("{kind: $2}")
        );

        // (C): three top-level branches, annotation on the last only.
        let pat_c = annotations
            .branch_return_annotations
            .get("pat_c")
            .expect("pat_c annotations");
        assert_eq!(pat_c.len(), 3);
        assert!(pat_c[0].is_none());
        assert!(pat_c[1].is_none());
        assert_eq!(
            pat_c[2].as_ref().map(|a| a.annotation_content.as_str()),
            Some("{kind: $2}")
        );

        // (D): two top-level branches, each keeping its own annotation.
        let pat_d = annotations
            .branch_return_annotations
            .get("pat_d")
            .expect("pat_d annotations");
        assert_eq!(pat_d.len(), 2);
        assert_eq!(
            pat_d[0].as_ref().map(|a| a.annotation_content.as_str()),
            Some("{kind: $2}")
        );
        assert_eq!(
            pat_d[1].as_ref().map(|a| a.annotation_content.as_str()),
            Some("{kind: $1}")
        );
    }

    // BRANCH-BROADCAST-FIX.2 — the whole-body-group discriminator itself.
    #[test]
    fn whole_body_group_discriminator_classifies_token_shapes() {
        let tok = |kind: &str| json!([kind]);
        let tok1 = |kind: &str, val: &str| json!([kind, val]);

        // ( A | B )  → whole body.
        assert!(syntax_is_single_whole_body_group(&[
            tok("group_open"),
            tok1("rule_reference", "a"),
            tok1("operator", "|"),
            tok1("rule_reference", "b"),
            tok("group_close"),
        ]));
        // ( A | B ) ? → quantified group, NOT whole body.
        assert!(!syntax_is_single_whole_body_group(&[
            tok("group_open"),
            tok1("rule_reference", "a"),
            tok1("operator", "|"),
            tok1("rule_reference", "b"),
            tok("group_close"),
            tok1("operator", "?"),
        ]));
        // ( A | B ) | C → top-level alternation, NOT whole body.
        assert!(!syntax_is_single_whole_body_group(&[
            tok("group_open"),
            tok1("rule_reference", "a"),
            tok1("operator", "|"),
            tok1("rule_reference", "b"),
            tok("group_close"),
            tok1("operator", "|"),
            tok1("rule_reference", "c"),
        ]));
        // id ( A | B ) → leading token, NOT whole body.
        assert!(!syntax_is_single_whole_body_group(&[
            tok1("rule_reference", "id"),
            tok("group_open"),
            tok1("rule_reference", "a"),
            tok1("operator", "|"),
            tok1("rule_reference", "b"),
            tok("group_close"),
        ]));
        // ( ( A | B ) | C ) → nested groups, whole body (outermost spans all).
        assert!(syntax_is_single_whole_body_group(&[
            tok("group_open"),
            tok("group_open"),
            tok1("rule_reference", "a"),
            tok1("operator", "|"),
            tok1("rule_reference", "b"),
            tok("group_close"),
            tok1("operator", "|"),
            tok1("rule_reference", "c"),
            tok("group_close"),
        ]));
        // ( A | B )( C | D ) → two adjacent groups, NOT whole body.
        assert!(!syntax_is_single_whole_body_group(&[
            tok("group_open"),
            tok1("rule_reference", "a"),
            tok1("operator", "|"),
            tok1("rule_reference", "b"),
            tok("group_close"),
            tok("group_open"),
            tok1("rule_reference", "c"),
            tok1("operator", "|"),
            tok1("rule_reference", "d"),
            tok("group_close"),
        ]));
    }

    #[test]
    fn transform_from_raw_ast_merges_duplicate_rule_heads_into_one_rule() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![
            json!([["rule", "value"], ["quoted_string", "a"]]),
            json!([["rule", "value"], ["quoted_string", "b"]]),
        ];

        let (grammar_tree, rule_order, _annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");

        assert_eq!(rule_order, vec!["value".to_string()]);
        let value_rule = grammar_tree.get("value").expect("merged value rule");
        match value_rule {
            ASTNode::Or { alternatives } => assert_eq!(alternatives.len(), 2),
            other => panic!("expected merged alternation, got {:?}", other),
        }
    }

    #[test]
    fn transform_from_raw_ast_preserves_lookahead_prefixes() {
        let pipeline = RustASTPipeline::new(PipelineConfig::default());
        let raw_ast_data = vec![json!([
            ["rule", "ident_like"],
            ["operator", "!"],
            ["rule_reference", "kw_parameter"],
            ["rule_reference", "identifier"]
        ])];

        let (grammar_tree, _rule_order, _annotations) = pipeline
            .transform_from_raw_ast(&raw_ast_data)
            .expect("raw_ast transformation should succeed");

        let ident_like = grammar_tree.get("ident_like").expect("ident_like rule");
        match ident_like {
            ASTNode::Sequence { elements } => {
                assert_eq!(elements.len(), 2);
                assert!(matches!(
                    &elements[0],
                    ASTNode::Lookahead {
                        positive: false,
                        ..
                    }
                ));
                assert!(matches!(&elements[1], ASTNode::Atom { .. }));
            }
            other => panic!("expected lookahead sequence, got {:?}", other),
        }
    }

    /// `ANNOTATION-CONTRACT.15`, slice 2: the grammar text through the frontend and the load both backends share.
    /// The frontend is compiled with `ebnf_dual_run` only, so this helper and its two tests are too.
    #[cfg(feature = "ebnf_dual_run")]
    fn load_grammar_text(text: &str) -> Result<()> {
        let envelope = crate::ebnf_frontend::parse_ebnf_text_to_raw_ast_envelope(text, "slots", None)
            .expect("the frontend reads the grammar text");
        let raw_ast = envelope["raw_ast"].as_array().expect("envelope.raw_ast").clone();
        RustASTPipeline::new(PipelineConfig::default())
            .transform_from_raw_ast(&raw_ast)
            .map(|_| ())
    }

    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn a_template_that_names_a_part_its_alternative_lacks_is_refused_at_load() {
        let refused = |text: &str, wanted: &str| {
            let err = load_grammar_text(text).expect_err(text).to_string();
            assert!(err.contains(wanted), "{text}: {err}");
        };
        let words = "q := /\"[^\"]*\"/\nid := /[a-z]+/\n";
        // The committed `import_statement` of `grammars/ebnf.ebnf` until this slice.
        refused(
            &format!("imp := \"import\" q (\"as\" id)? -> {{path: $2, alias: $4}}\n{words}"),
            "of rule 'imp', alternative 1, reads $4, and that alternative has 3 parts, `$1` to `$3`",
        );
        refused("r := \"a\" -> $2\n", "reads $2, and that alternative has one part, which `$1` names");
        refused(
            &format!("r := \"a\" id -> {{v: $3.name}}\n{words}"),
            "reads $3, and that alternative has 2 parts",
        );
        refused(
            &format!("l := id (\",\" id)* -> [$1, $2::3*]\n{words}"),
            "reads `$2::3*`, part 3 of the repeated group at $2, and that group has 2 part(s)",
        );
        refused(
            &format!("l := id \"x\" | id (\",\" id)* -> [$1, $2::3*]\n{words}"),
            "of rule 'l', alternative 2, reads `$2::3*`",
        );
    }

    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn a_template_within_its_alternative_still_loads() {
        let words = "q := /\"[^\"]*\"/\nid := /[a-z]+/\n";
        for text in [
            format!("imp := \"import\" q (\"as\" id)? -> {{path: $2, alias: $3::2*}}\n{words}"),
            "r := \"a\" -> $1\n".to_string(),
            "r := \"a\" -> $0\n".to_string(),
            format!("l := id (\",\" id)* -> [$1, $2::2*]\n{words}"),
            format!("l := (\",\" id)* -> $1::2*\n{words}"),
            format!("l := id (\",\" id)* -> [$1, $2::last]\n{words}"),
            // Left recursion: the engine's own record of each step is skipped, the author's templates read.
            format!("e := e \"+\" id -> {{l: $1, r: $3}} | id -> $1\n{words}"),
        ] {
            load_grammar_text(&text).unwrap_or_else(|err| panic!("{text}: {err}"));
        }
    }
    /// `ANNOTATION-CONTRACT.16`: the bootstrap reader keeps a copy of the template grammar's comment forms, since it
    /// cannot read the grammar it bootstraps; the copy is the grammar's `@comments` directive, in the same order.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn the_bootstrap_comment_forms_are_the_template_grammars() {
        use crate::ast_pipeline::layout_comments::CommentForm;
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../grammars/return_annotation.ebnf");
        let envelope = crate::ebnf_frontend::parse_ebnf_file_to_raw_ast_envelope(path)
            .expect("the frontend reads the template grammar");
        let raw_ast = envelope["raw_ast"].as_array().expect("envelope.raw_ast").clone();
        let (_, _, annotations) = RustASTPipeline::new(PipelineConfig::default())
            .transform_from_raw_ast(&raw_ast)
            .expect("the template grammar loads");
        let declared = crate::ast_pipeline::layout_comments::comment_forms_of(annotations.as_ref());
        let copied: Vec<CommentForm<String>> = crate::ast_pipeline::unified_return_ast::TEMPLATE_COMMENT_FORMS
            .iter()
            .map(|form| CommentForm { open: form.open.to_string(), close: form.close.map(str::to_string) })
            .collect();
        assert!(!declared.is_empty(), "the template grammar declares its comments");
        assert_eq!(declared, copied);
    }
    /// `ANNOTATION-CONTRACT.16`: `grammars/builtin_return_annotation.ebnf` names the bootstrap reader's language, which
    /// is the template grammar's, so it holds the template grammar's productions and none of its templates. Their two
    /// raw trees are equal once every template (`return_object`, `return_array`, `return_scalar`) is taken out. Until
    /// 2026-12-22 the file was a sketch that refused every object and every string the reader accepted.
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn the_bootstrap_grammar_is_the_template_grammar_without_its_templates() {
        fn without_templates(value: &serde_json::Value) -> serde_json::Value {
            match value {
                serde_json::Value::Array(items) => serde_json::Value::Array(
                    items
                        .iter()
                        .filter(|item| {
                            !matches!(item.as_array().map(Vec::as_slice),
                                Some([serde_json::Value::String(tag), _]) if tag.starts_with("return"))
                        })
                        .map(without_templates)
                        .collect(),
                ),
                other => other.clone(),
            }
        }
        let raw = |file: &str| {
            let path = format!("{}/../grammars/{file}", env!("CARGO_MANIFEST_DIR"));
            let envelope = crate::ebnf_frontend::parse_ebnf_file_to_raw_ast_envelope(&path)
                .unwrap_or_else(|err| panic!("the frontend reads {file}: {err}"));
            without_templates(&envelope["raw_ast"])
        };
        let bootstrap = raw("builtin_return_annotation.ebnf");
        let template = raw("return_annotation.ebnf");
        assert!(bootstrap.as_array().is_some_and(|rules| rules.len() >= 30), "{bootstrap}");
        assert_eq!(bootstrap, template);
    }

    /// `ANNOTATION-CONTRACT.17`: the left-recursion pass deletes the `<rule>_lr_alt<N>` rules it creates once the plan
    /// has baked their templates into the base rule, and their annotations go with them. Until 2026-12-22 the templates
    /// stayed, and the validator reported each as the template of a missing rule (`W_RET_RULE_NOT_FOUND`, 19 on
    /// SystemVerilog, each naming a rule no author wrote).
    #[cfg(feature = "ebnf_dual_run")]
    #[test]
    fn the_left_recursion_pass_retracts_the_annotations_of_the_rules_it_deletes() {
        let text = "e := e \"+\" id -> {l: $1, r: $3} | e \"*\" id -> {m: $1, r: $3} | id -> $1\nid := /[a-z]+/\n";
        let envelope = crate::ebnf_frontend::parse_ebnf_text_to_raw_ast_envelope(text, "lr", None)
            .expect("the frontend reads the grammar text");
        let raw_ast = envelope["raw_ast"].as_array().expect("envelope.raw_ast").clone();
        let (grammar, rule_order, annotations) = RustASTPipeline::new(PipelineConfig::default())
            .transform_from_raw_ast(&raw_ast)
            .expect("the grammar loads");
        let annotations = annotations.expect("the grammar has templates");
        assert!(
            rule_order.iter().all(|rule| !rule.contains("_lr_alt")),
            "the pass retracts the rules it normalized: {rule_order:?}"
        );
        let mut orphans: Vec<&String> = annotations
            .branch_return_annotations
            .keys()
            .chain(annotations.branch_semantic_annotations.keys())
            .chain(annotations.branch_mid_sequence_semantic_annotations.keys())
            .chain(annotations.semantic_annotations.keys())
            .chain(annotations.lexical_follow_restrictions.keys())
            .filter(|rule| !grammar.contains_key(*rule))
            .collect();
        orphans.sort();
        assert!(orphans.is_empty(), "annotations of rules the grammar lacks: {orphans:?}");
        let report = AnnotationValidator::default().validate_annotations_with_grammar(&annotations, &grammar);
        let missing: Vec<&String> = report
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "W_RET_RULE_NOT_FOUND")
            .map(|diagnostic| &diagnostic.rule_name)
            .collect();
        assert!(missing.is_empty(), "W_RET_RULE_NOT_FOUND on {missing:?}");
    }
}

pub mod annotation_validator;
pub mod arena_chunk_model;
pub mod ast_based_generator;
pub mod unicode_category;
pub mod pgen_value;
// SV-EXH-PROOF.3.3.4.b.6.2.22 — live per-rule call-counter dashboard.
pub mod call_count_dashboard;
pub mod ast_code_generator;
pub mod ast_generator_direct;
pub mod ast_return_transform;
pub mod first_set;
// RGX-0078.5.h.1 — STEP-0 fusibility census (read-only capability-gate classifier).
pub mod fusibility_census;
pub mod grammar_wellformedness;
pub mod grouped_quantifier_parser;
// ENGINE-UNIVERSAL-SERVICES.13 slice 4 — the INDIRECT left-recursion survey (pure analysis).
pub mod indirect_lr_elimination;
pub mod indirect_lr_plan;
pub mod library;
pub mod lr_chain_fold;
pub mod mutual_recursion_handler;
pub mod predicate_expr;
pub use predicate_expr::{
    CompareOp, PredicateDef, PredicateExpr, PredicateValue, PrimitiveCall,
    parse_predicate_expression,
};
pub mod return_annotation_handler;
pub mod semantic_directive_registry;
pub mod semantic_runtime;
pub mod semantic_transform;
pub mod stimuli_generator;
pub mod late_choice;
pub mod character_spellings;
pub mod layout_comments;
pub mod source_encoding;
pub mod tree_measure;
pub mod unified_return_ast;
pub mod unified_semantic_ast;

// Re-export key types
pub use annotation_validator::{
    AnnotationDiagnostic, AnnotationKind, AnnotationSeverity, AnnotationValidationReport,
    AnnotationValidator, AnnotationValidatorConfig,
};
pub use semantic_directive_registry::{
    SemanticAssociativity, SemanticBranchPolicy, SemanticDeterministicGroupHint,
    SemanticDirectiveCapability, SemanticDirectiveSpec, SemanticTokenClass,
    SemanticValueConstraints, UnknownSemanticDirectivePolicy, extract_semantic_directive,
    extract_semantic_directive_name, normalize_semantic_scalar, parse_semantic_bool,
    parse_semantic_branch_priorities, parse_semantic_charset, parse_semantic_constraint_expression,
    parse_semantic_coverage_target_weight, parse_semantic_deterministic_group,
    parse_semantic_float_list, parse_semantic_group_label, parse_semantic_implication,
    parse_semantic_len_bounds, parse_semantic_nonnegative_usize, parse_semantic_numeric_bounds,
    parse_semantic_numeric_list, parse_semantic_pattern, parse_semantic_reference_list,
    parse_semantic_string_list, parse_semantic_token_class, semantic_directive_spec,
};
pub use semantic_runtime::{
    CompiledSemanticRuntimeAnnotations, FactFilter, FactKindDecl, FactVisibility, LayoutSensitivity, LayoutWhitespace,
    NestingLimitMet, QueryExplain,
    ResolveResult, RollbackLabel, ScopeId, ScopeNode, SemanticCloseScopeSpec, SemanticFactRecord,
    SemanticFactSpec, SemanticLibraryExportSpec, SemanticLibraryImportSpec,
    SemanticPredicateContentView, SemanticPredicatePhase, SemanticPredicateSpec,
    SemanticRuntimeCheckpoint, SemanticRuntimeDelta, SemanticRuntimeDirective,
    SemanticRuntimeState, SemanticRuntimeTransaction, SemanticRuntimeValue, SemanticScopeFrame,
    SemanticScopeKind, SemanticScopeSpec, SemanticStoreCounters, check_requested_profile, resolve_requested_profile, compile_default_profile, compile_profile_universe,
    compile_layout_sensitivity, compile_layout_whitespace, compile_profile_aliases,
    TREE_MEASURE_DIRECTIVE_NAME, compile_profile_includes, profile_included_for, read_with_profile_inclusion,
    compile_rule_semantic_runtime_directives, compile_semantic_runtime_annotations,
    parse_semantic_runtime_directive, parse_semantic_runtime_directives,
};
pub use semantic_transform::{
    CanonicalSemanticTransform, parse_canonical_transform_expression, stimuli_hint_for_target_type,
};
pub use unified_return_ast::{ExtractionTarget, UnifiedReturnAST};
pub use unified_semantic_ast::{UnifiedSemanticAST, UnifiedSemanticProperty, UnifiedSemanticValue};
