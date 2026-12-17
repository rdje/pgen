# docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md

## Purpose
Contract the SystemVerilog **preprocessing service** — the EXPANDER that executes IEEE 1800 clause-22 directives over the
`systemverilog_preprocessor` (svpp) AST and hands a downstream project the preprocessed text, its source map, its event
stream and its diagnostics — as something a project integrates on its own terms: in-process (with an in-memory file
provider), in-memory, or as a tool; and as the same engine PGEN's own SystemVerilog parser front end runs on.

This is the contract the director asked for on 2026-10-19 (*"define the contract the downstream project on how to
integrate svpp efficiently, elegantly to their projects"*; *"another tool which can be use also in-memory or in-process
that will consume the AST from svpp and apply expansion"* — recorded verbatim in
`docs/decisions/project_svpp_expansion_is_a_service_over_the_svpp_ast.md`). It is the first row of the PGEN service
register (`docs/tasks/PGEN-SERVICES.md`, `docs/decisions/project_pgen_is_a_service_provider_shared_contracted_services.md`).

## Status — `1.1` (2026-11-11, `SVPP-EXPANSION.9.3`(d) part 3, the switch; `1.0` on 2026-10-20 by `.9.2`; drafted as `0.1` on 2026-10-19 by `.9.1`)
This document contracts a surface that is being BUILT in measured steps. Every statement below is tagged: **LIVE**
(true of the committed tree, re-verifiable by the command beside it, and — for every vocabulary and version this
document publishes — held equal to the code on every commit by `scripts/check_svpp_expansion_contract_currency.sh`,
the doctrine `SVPP-EXPANSION-CONTRACT-CURRENCY`) or **CONTRACTED FOR `.9.n`** (the step that lands it, after which the
tag is removed and the service version moves). `1.0` means: the typed Rust API, the file provider, the typed refusal,
the probe's emit flags and the currency gate exist (`.9.2`). A downstream project may code against a LIVE statement
today and may PLAN against a CONTRACTED one; it must not assume a contracted surface exists.

## Contract Identity (the service register's five columns)
- Service:
  - the **SystemVerilog preprocessing service** — layer 2 over the `systemverilog_preprocessor` family's AST (layer 1).
    Placement, decided 2026-11-11 by what was built: the service is the SystemVerilog family's own component
    (`pgen::families::systemverilog::preprocessing_service`), behind the engine's neutral stage socket. There is no
    third family name.
- Contract (this document) version:
  - `1.1` (2026-11-11, `SVPP-EXPANSION.9.3`(d) part 3): the reader nobody names is the expander over the svpp AST. `1.0` (2026-10-20, `SVPP-EXPANSION.9.2`). The output schema stays `1`: the five outputs keep their shape; schema `2`, the expansion chain in the source map, is still `.9.3`'s.
- Stability axes (the two lines below are the ones the currency gate reads; each is a constant in the code):
  - Service release version: `1.1.13` — `PREPROCESSING_SERVICE_VERSION` in
    `rust/src/families/systemverilog/preprocessing_service.rs`, declared to the engine as the stage's `service_version`
    (`pgen::preprocessing_stage::PreprocessingStage`) and written into the probe's `--emit-source-map` carrier. The
    runtime module's own line, independent of svpp's parser release and of the SystemVerilog parser's: any
    change a consumer could observe in the five outputs for an unchanged input and context moves it.
    `1.1.13` (`SV-CORPUS-GRAD.13c.2v.72`, `.73`; ledgers `SVPP-0073` to `SVPP-0075`, `SVPP-0077`, `SVPP-0078`; with svpp `1.0.29`): both
    readers read a directive after a block comment on its line and pass the comment on as text; `` `undefineall `` undefines every
    macro that a `` `define `` of the source defined, and leaves one given from outside (a `--symbol`). The older reader reads a
    directive after other text, refuses a condition that is no name and evaluates an expression of 1800-2023 §22.6. `` `include ``
    after other text and `` `line `` after anything are refused in a compiled group (§22.4, §22.12). An escaped name holds
    printable ASCII characters alone (§5.6.1). The outputs' shape is unchanged. Before it,
    `1.1.12` (`SV-CORPUS-GRAD.13c.2v.71`; ledger `SVPP-0072`; with svpp `1.0.28`): both readers read white space as the standard
    lists it ("White space shall contain the characters for spaces, tabs, newlines, and formfeeds", IEEE 1800-2017 §5.3, IEEE 1364-2005 §3.2). A form feed
    separates a directive's word from what follows it, stands before a directive on its line, stands in a formal and an actual
    list and ends an escaped name; the older reader no longer takes a vertical tab, a no-break space or another character of
    Unicode's white space for white space (it trimmed with Rust's `str::trim`). The outputs' shape is unchanged. Three entries
    found by the release's test and two found on 2026-12-16 were closed by `1.1.13`. Before it,
    `1.1.11` (`SV-CORPUS-GRAD.13c.2v.70`, `.13c.2v.69`; ledgers `SVPP-0067` to `SVPP-0071`; with svpp `1.0.27`): both readers
    read a string literal, a macro string and the escaped quote by the edition. Inside a string literal or a macro string a
    backslash takes the character after it, so of a run of backslashes before a define's line end only an odd one continues
    it (1800-2023 §5.9.1: "a line continuation sequence requires a third backslash"); under 1364-2005 no backslash continues a
    string literal, which "is contained on a single line" (§3.6). The scanners of macro text read IEEE 1800's tokens
    `` `" ``, `` `\`" `` and ```` `` ```` under IEEE 1800 only: under 1364-2005 `` `define M `\`"abc" `` defines a usage of an
    escaped name, which both readers refused through `1.1.10` as split across a string literal (`SVPP-0067`). Under IEEE 1800
    the escaped quote is a token wherever it stands in a define's text, in a block the compiler ignores too, where through
    `1.1.10` `` `\`"/* `` was a grave accent and an escaped name (`SVPP-0070`). The older reader refuses a grave accent that
    begins no token at the define, as the default reader does, where through `1.1.10` it refused one only at a usage; and,
    under 1800-2023, a define whose block comment reaches the end of the file, which it took as the define's text
    (`SVPP-0071`).
    `1.1.10` (`SV-CORPUS-GRAD.13c.2v.68`; ledger `SVPP-0066`; with svpp `1.0.26`): a define in a block the compiler ignores
    extends as it would compiled and is read by the lexical conventions and the edition's macro-text tokens, in both
    readers alike: a backslash immediately before its line end continues it and is no character of an escaped name; under
    1800-2023 a block comment carries it only where the comment opens outside an escaped name (`` `\`"/* `` is a grave
    accent and one escaped name); under 1800-2017 and 1364-2005 a block comment its text leaves open is an ordinary comment
    the lines below may close (the older reader refused it); inside a macro string a backslash takes the character after
    it (the older reader read an escaped name there, `SVPP-0066`). In a conditional's group the default reader refuses a
    grave accent that begins nothing as the grave accent, where it named an undefined macro of the same line.
    `1.1.9` (`SV-CORPUS-GRAD.13c.2v.67`; ledger `SVPP-0065`; svpp stays `1.0.25`): the older reader (`stage`) holds a block
    the compiler ignores to the lexical conventions it must still follow (1800 §22.6, 1364-2005 §19.4), as the default
    reader does: an open string, a grave accent that begins no directive and no usage, a macro-string or paste token
    outside macro text, a macro string an ignored define leaves open, a block comment a 1800-2017 or 1364-2005 define
    leaves open; through `1.1.8` it read no token there, and its pass was the verdict. The default reader is unchanged.
    `1.1.8` (`SV-CORPUS-GRAD.13c.2v.65`; ledger `SVPP-0064`, with svpp `1.0.25`): between the two tokens of a
    `` `""" `` macro string a quotation mark opens a string literal, and three a triple-quoted one, as between two `` `" ``
    (1800-2023 §22.5.1: "the use of \" or \"\"\" always starts a string literal and shall have a corresponding terminating
    delimiter"); a define whose `` `""" `` macro string holds one that nothing else closes is refused where it is read.
    `1.1.7` (2026-11-18, `SV-CORPUS-GRAD.13c.2v.64`; ledger `SVPP-0060`, `SVPP-0061`): a string literal inside a macro
    string is a string literal, so a formal named in it is replaced as `plain_string_substitution` reads a plain string
    literal, not at all by default; and a define whose text leaves a macro string open is refused where it is read (the
    entries *CLOSED by service `1.1.7`* below).
    `1.1.6` (2026-11-18, `SV-CORPUS-GRAD.13c.2v.56`, `.13c.2v.62`; ledger `SVPP-0052`, `SVPP-0058`): a macro string
    closes on its logical line, and what each `` `" `` is travels with the text from the define to the expansion;
    under 1364-2005 and 1800-2017 the default reader refuses a define whose line ends inside a block comment, as
    the stage reader does (the entries *CLOSED by service `1.1.6`* below).
    `1.1.5` (2026-11-17, `SV-CORPUS-GRAD.13c.2v.55`, `.13c.2v.60`, `.13c.2v.61`; ledger `SVPP-0051`, `SVPP-0056`,
    `SVPP-0057`): a usage with an escaped name inside a macro string is expanded; the default reader keeps a
    backslash that ends a line inside an open formal list; the rest of a line that the service cuts in two is mapped
    to the columns it stands at. No corpus file's expanded text moves; the source map moves for the corpus files
    that hold text after such a cut (the entries *CLOSED by service `1.1.5`* below).
    `1.1.4` (2026-11-17, `SV-CORPUS-GRAD.13c.2v.54`; ledger `SVPP-0050`, `SVPP-0053`, `SVPP-0054`): an escaped identifier
    is one token to every scanner. In a macro's text a backslash immediately before a line end continues the line
    wherever it stands, and a backslash before anything else begins an escaped name, to white space or to a backtick
    that begins a token: a quotation mark, `//` and `/*` in it open nothing, and a formal named in it is replaced. In a
    source line and in an actual an escaped identifier runs to white space. Texts with such a name that were refused,
    or expanded with the name cut, expand as the standard says. One corpus file's text moves, by three bytes: after a
    `//` comment of a macro that ends in a backslash and white space the service no longer writes that backslash into
    the expansion (Surelog's `tests/TestMacros/macros.v`; the entry *CLOSED by service `1.1.4`* below). No corpus verdict moves.
    `1.1.3` (2026-11-17, `SV-CORPUS-GRAD.13c.2v.50`, `.13c.2v.52`, `.13c.2v.53`; ledger `SVPP-0041`, `SVPP-0043` to
    `SVPP-0048`): macro text and the text around a usage are read by their tokens. Under 1800-2023 a triple-quoted string
    is one literal wherever it stands, and `` `""" `` is a token. A macro string is the string it builds, from its
    `` `" `` to the `` `" `` that closes it, across the continued lines of the macro's text: a comment opener inside it
    is two characters, and a comment after it is cut. A paste is one token. A formal named in a block comment the text keeps is
    not replaced, and one after the string `` "`" `` is. After a usage that runs over several lines both readers ask the
    joined line what it leaves open. Texts that expanded with a comment in them, or were refused, expand as the standard
    says; one corpus file is refused at its define where the parser refused its expansion. Under 1800-2017 the
    expanded text of 214 corpus files differs, inside block comments only; three of them the parser refuses after
    such a comment, at the same source line and column and at another byte of the expanded text.
    `1.1.2` (2026-11-16, `SV-CORPUS-GRAD.13c.2v.51`, ledger `SVPP-0042`): the service returns on every text. Through
    `1.1.1` a character of more than one byte outside a comment and a string ended the process with a panic, under both
    readers; such a text is now passed on or refused like any other. In the stage reader an `` `undef `` whose argument is
    no identifier is refused, and the text after an `` `undef ``'s name on its line is kept. No corpus reading moves.
    `1.1.1` (2026-11-13, `SV-CORPUS-GRAD.13c.2v.48`, ledger `SVPP-0038`): the scanner that finds the end of a usage's
    argument list and of a define's formal list reads a quotation mark by the edition. A string that meets a line end
    with no backslash before it closes no list, and under 1800-2023 three quotation marks open a triple-quoted string.
    A text whose list closed only because a string ran across a line end is refused where the older reader expanded
    it. The default reader already refused it. No corpus reading moves. `1.1.0` (2026-11-11): the default reader moved.
  - Preprocessed-output schema version: `1` — `OUTPUT_SCHEMA_VERSION` in `rust/src/preprocessing_stage.rs`, re-exported
    as `PREPROCESSED_OUTPUT_SCHEMA_VERSION` by the service module. The shape of the five outputs: schema `1` is the
    serde form of `pgen::preprocessing_stage::StageOutput` below (as it has been since `ENGINE-UNIVERSAL-SERVICES.113`),
    carried on the wire by the probe's `--emit-source-map` carrier as `preprocessed_output_schema`; the tool's
    `--source-map-json` / `--event-log-json` / `--diagnostics-json` files are the bare arrays they always were.
    CONTRACTED FOR `.9.3`: schema `2`, the macro-expansion chain on every source-map entry.
- Neutrality tier:
  - the SOCKET is engine-neutral — `rust/src/preprocessing_stage.rs` (`PreprocessingStage`, `StageRequest`,
    `StageOutput`, `SourceMapEntry`, `StageEvent`, `StageDiagnostic`; `ENGINE-UNIVERSAL-SERVICES.113`); the IMPLEMENTATION
    is the SystemVerilog family's component (`rust/src/families/systemverilog/preprocessor.rs`, with its §22.14 keyword
    tables beside it). A second family implementing the socket changes nothing in this document's neutral parts.
- Consumers:
  - PGEN's own SystemVerilog parser front end (`parseability_probe --parse systemverilog … --preprocess`; the pipeline
    corpus lanes, `docs/systemverilog_parser_book/src/preprocess-parse-pipeline.md`); downstream projects through the
    surfaces in §"Surfaces".
- Currency gate:
  - LIVE: `scripts/check_svpp_expansion_contract_currency.sh` (doctrine `SVPP-EXPANSION-CONTRACT-CURRENCY`, run by
    `scripts/check_doctrines.sh` at every commit and by the hosted `memory-architecture-gate`) re-derives from the code
    and compares as SETS in both directions: the two versions above (A), the declared option table (B), the event kinds
    (C), the diagnostic codes (D), the refusal codes (E), the named surfaces (F), and refuses a `CONTRACTED FOR
    `.9.2`` tag that outlives its step (G); `--self-test` drives six RED arms and a GREEN control. The stage's
    legacy-flag rewrites stay held by the SystemVerilog family's gates. Re-verify:
    `bash scripts/check_svpp_expansion_contract_currency.sh && bash scripts/check_svpp_expansion_contract_currency.sh --self-test`.
- Per-family mdBook chapter:
  - `docs/systemverilog_preprocessor_parser_book/src/preprocessing-service.md` (the director's window; definitions of
    every term used here).

## The two layers and the one boundary
1. **Layer 1 — svpp**: text → the directive AST. Contracted by
   `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` (release `1.0.11`, AST-dump schema `8`,
   per-edition profiles). It decides no liveness, substitutes nothing, resolves no include.
2. **Layer 2 — the expander**: the AST + a context → the preprocessed output. LIVE: the expansion stage reads the TEXT
   with its own hand-written directive recognizer (it does not consume svpp's AST); CONTRACTED FOR `.9.3`: it consumes
   svpp's AST — an `` `include `` is parsed by svpp and spliced as a subtree (the file provider supplies the bytes), a
   condition is evaluated on the tree's three shapes (identifier, macro usage, the 1800-2023 expression), macro text is
   the tree's fragments, and edition behaviour comes from the AST's profile.
3. **One engine**: the SystemVerilog parser's front end and this service are the SAME code path. LIVE today (both call
   the expansion stage); kept under `.9.3` / `.9.4` (both call the expander). Consequence: the text and the verdict a
   downstream project receives are the ones PGEN's corpus lanes measure.

## The three consumption modes (each first-class)
| Mode | Input | Output | Status |
|---|---|---|---|
| **AST only** — the project expands itself or never expands (a linter that must see both arms of a conditional; an editor) | source text | svpp's AST | LIVE — the embedding API's generic entry points with grammar `systemverilog_preprocessor` and an edition profile (`parse_grammar_profile`, `ast_dump_grammar_profile`; `rust/docs/EMBEDDING_API_CONTRACT.md` `2.2.0`) |
| **PGEN expands** — the project compiles against the preprocessed output | source text + context | the five outputs | LIVE — in-process through the typed API (`preprocess` over paths, `preprocess_str` over text, both over a `FileProvider`: the disk or the consumer's memory) and through the neutral stage socket; as a tool through `ast_pipeline` (every output as a file) and `parseability_probe … --preprocess --emit-preprocessed OUT.sv [--emit-source-map MAP.json]` (expand, emit, then parse) |
| **Intercept** — the project walks or edits the AST (injects a define, serves an include from its own store, drops a group) and hands it to the expander | svpp's AST + context | the five outputs | CONTRACTED FOR `.9.3` (`expand(ast, ctx)`) |

## Surfaces
### LIVE — in-process, the neutral stage socket
```rust
use pgen::preprocessing_stage::{stage_for, StageRequest, StageOutput};
let stage = stage_for("systemverilog").expect("declared");   // Option<&'static PreprocessingStage>
let outputs: Vec<StageOutput> = stage.execute(&StageRequest {
    unit: Vec<PathBuf>,                  // the compilation unit's files, earlier first — macro tables carry forward (§22.5.1)
    include_dirs: Vec<PathBuf>,          // the include search directories, in order
    symbols: Vec<String>,                // predefined macros, "NAME" or "NAME=VALUE", in order — as `define before line 1
    parse_profile: Option<String>,       // the edition the EXPANDED text will be parsed under: sv_2017 | sv_2023 | verilog_2005
    options: Vec<(String, String)>,      // the declared stage options below; an undeclared key is refused by name
})?;                                     // one StageOutput per unit file, in order; Err = a refusal (the parser never runs)
outputs[i].origin_of_position(byte)      // Option<&SourceLocation>
```
Re-verify: `grep -n 'pub fn stage_for\|pub fn execute\|pub fn origin_of_position' rust/src/preprocessing_stage.rs`.

### LIVE — in-process, the typed API (`.9.2`; `pgen::families::systemverilog::preprocessing_service`)
```rust
use pgen::families::systemverilog::preprocessing_service::{
    preprocess, preprocess_str, PreprocessContext, Engine, PreprocessRefusal, PreprocessedOutput,   // the service
    FileProvider, DiskFileProvider, MemoryFileProvider, ProviderError,                        // the engine's neutral provider, re-exported
    PREPROCESSING_SERVICE_VERSION, PREPROCESSED_OUTPUT_SCHEMA_VERSION, refusal_code,          // the two axes, the code table
};
use pgen::families::systemverilog::preprocessor::RefusalKind;                                 // the refusal's kind (18 variants, `RefusalKind::ALL`)

pub fn preprocess(unit: &[&Path], ctx: &PreprocessContext) -> Result<Vec<PreprocessedOutput>, PreprocessRefusal>;
pub fn preprocess_str(name: &str, text: &str, ctx: &PreprocessContext) -> Result<PreprocessedOutput, PreprocessRefusal>;

pub struct PreprocessContext {              // Default: no profile, no defines, no include dirs, no options, the disk, the default reader
    pub engine: Engine,                     // Tree (the default since 1.1.0, in a build that holds the svpp parser) | Stage — the reader (`.9.3`; = the option `expander`)
    pub profile: Option<String>,            // sv_2017 | sv_2023 | verilog_2005 (and the svpp contract's aliases)
    pub defines: Vec<String>,               // "NAME" or "NAME=VALUE", in order
    pub include_dirs: Vec<PathBuf>,
    pub options: Vec<(String, String)>,     // the declared options below; an undeclared key is refused by name
    pub file_provider: Arc<dyn FileProvider>,
}
pub trait FileProvider: Send + Sync {       // path → bytes for the unit's files and every `include
    fn read(&self, path: &Path) -> Result<Vec<u8>, ProviderError>;
    fn exists(&self, path: &Path) -> bool;                               // default: read succeeds
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, ProviderError>; // default: the path as given — the spelling every output names the file by
}
pub struct PreprocessRefusal { pub kind: RefusalKind, pub code: String, pub file: Option<String>, pub line: Option<usize>, pub message: String }
```
The context is a `PreprocessContext` VALUE (the table in "The context" below; `Default` is the disk and no options).
`preprocess` runs EXACTLY the code path the socket and the SystemVerilog parser's front end run — the same declared
option table, the same configuration derivation, the same per-file / per-unit entry — so its five outputs are
byte-identical to the socket's for the same unit and context (pinned by a test). `preprocess_str` is the in-memory
one-file form: `text` is served under `name` by a `MemoryFileProvider` layered over `ctx.file_provider`, so the
file's `` `include ``s come from the consumer's provider (or the disk by default), searched from `name`'s parent and
then `include_dirs`; every output names the file `name`, exactly as spelled. `Err` is a refusal: the parser never sees
the text; `message` is byte-for-byte what the stage has always printed (the probe's `preprocess_failed …` text, the
socket's `Err` chain), `kind` / `code` / `file` / `line` are attached AT THE REFUSING SITE (never parsed from the
message). Re-verify: `grep -n 'pub fn preprocess\b\|pub fn preprocess_str\|pub struct PreprocessContext\|pub struct PreprocessRefusal' rust/src/families/systemverilog/preprocessing_service.rs; grep -n 'pub trait FileProvider\|pub struct MemoryFileProvider' rust/src/preprocessing_stage.rs`.
The stage's own entries (`preprocess_systemverilog_file[_with]`, `preprocess_systemverilog_unit[_with]`, `pub` under
`preprocessor`) are the implementation the typed API and the socket share; a consumer codes to the typed API.

### LIVE — as a tool
```bash
ast_pipeline INPUT.sv --preprocess systemverilog [--profile P] [--include-dir DIR]... [--symbol NAME[=VALUE]]...
    [--unit-file FILE]... [--stage-opt KEY=VALUE]...
    --output OUT.sv --source-map-json MAP.json --event-log-json EVENTS.json --diagnostics-json DIAG.json
ast_pipeline INPUT.sv --preprocess systemverilog --list-stage-options     # the declared option table, with defaults
parseability_probe --parse systemverilog INPUT.sv --profile P --preprocess [the same context flags] [--expander stage|tree]   # expand THEN parse
```
```bash
parseability_probe --parse systemverilog INPUT.sv --profile P --preprocess [the same context flags] \
    --emit-preprocessed OUT.sv [--emit-source-map MAP.json]     # expand, EMIT, then parse (.9.2)
```
Exit codes of the probe: `0` accepted; `1` the parser rejected the expanded text (`furthest_position=N`,
`[origin=FILE:LINE:COL]` from the source map); `3` the expander refused (`preprocess_failed …`). `--emit-preprocessed`
writes the expanded text of `INPUT.sv` and `--emit-source-map` writes the versioned JSON carrier of the other four
outputs — `{"preprocessed_output_schema": 1, "service": "systemverilog", "service_version": "1.0.0", "source_map": […],
"events": […], "diagnostics": […], "included_files": […]}` — both BEFORE the parser runs, so a parse rejection (exit `1`)
still leaves them; a refusal (exit `3`) writes nothing; either flag without `--preprocess` is refused. The text is
byte-identical to `ast_pipeline --output`'s and the carrier's `source_map` to `--source-map-json`'s (measured 2026-10-20).
`--symbol` has the alias `--define`; the pre-`ENGINE-UNIVERSAL-SERVICES.113` spellings (`--preprocess-systemverilog`,
every `--sv-…` flag) are accepted through SystemVerilog release `1.0.247` with one deprecation line each.
Re-verify: `grep -n '"--emit-preprocessed"\|"--emit-source-map"' rust/src/bin/parseability_probe.rs`.

A by-name / JSON in-process form (`preprocess_by_name("systemverilog", json_request) -> json`) is a director question
(below); the module path of the typed API may gain a second, additive spelling with the placement answer — the names
above are the contract.

### CONTRACTED FOR `.9.3` — the expander over the AST
```rust
pub fn parse(text, profile) -> SvppAst;                              // layer 1 (the generated parser; exists today through the embedding API)
pub fn expand(ast: &SvppAst, ctx: &PreprocessContext) -> Result<PreprocessedOutput, PreprocessRefusal>;   // layer 2
// preprocess(text, ctx) == expand(&parse(text, ctx.profile), ctx)
```
Sub-slices (a) – (d part 2) landed 2026-10-21 (`PGEN-SVPP-EXPANSION-0055` – `-0059`): the expander exists in-process behind
`PreprocessContext::engine = Engine::Tree` / `expander=tree` / `--expander tree` for every item kind the grammar yields
(`rust/src/families/systemverilog/expander/`), a line the grammar rejects is refused with the clause the stage names
(part 2: every directive's production, an open string or comment, in the stage's own spellings), and the first lane
reading under the tree is read (sv_2017: 42 of 16,336 verdicts moved, every one a refusal held to a clause; the per-file
time 11× the stage's on the debug probe the lane pins — `SVPP-EXPANSION.9.3`(d), `ENGINE-UNIVERSAL-SERVICES.121`).
The default moved to `Tree` with service `1.1.0` (2026-11-11, the switch): the cost fell to 2 % to 9 % of a whole unit's
CPU on the release binary (`1.0.15`), the three corpus readings under the tree were read row by row, and the re-key of
that release accepted the declared rows and no other. `parse` / `expand` as PUBLIC names are (e).

## The context — a value, not a filesystem
| Member | LIVE spelling (socket / tool) | Meaning |
|---|---|---|
| edition profile | `parse_profile` / `--profile` | the edition the expanded text is parsed under (`sv_2017`, `sv_2023`, `verilog_2005`, and the aliases the svpp contract's "Editions and Profiles" lists); selects the keywords a `` `begin_keywords `` region is applied against and the three readings where IEEE 1800-2023 says more than 1800-2017 |
| predefined macros | `symbols` / `--symbol NAME[=VALUE]` (alias `--define`) | seeded as `` `define NAME VALUE `` before the first line; the redefinition policy, `` `undef `` and `` `ifdef `` see an ordinary definition |
| include directories | `include_dirs` / `--include-dir DIR` | searched in order for a relative `` `include `` |
| the unit's earlier files | `unit` / `--unit-file FILE` | preprocessed first, in order; their macro tables and open keyword regions carry into the later files; their text is not parsed by the pipeline |
| declared options | `options` / `--stage-opt KEY=VALUE` | the nine keys below; an undeclared key is refused by name |
| the reader | `engine` / `--expander stage\|tree` (the declared option `expander`) | `Tree`, the expander over the svpp AST, **the default since `1.1.0`**: it reads every item kind the grammar yields from the tree, with the stage's macro engine, events, source map and refusals, and a line the grammar rejects is refused with the clause the grammar names. `Stage`, the line-oriented reader, stays selectable. A build without the `systemverilog_preprocessor` parser carries the stage alone and uses it. |
| file provider | `file_provider` / — (every CLI reads the disk) | `path → bytes` for the unit's files and every include, plus `exists` (the include search) and `canonicalize` (the spelling every output names a file by); `DiskFileProvider` is the default, `MemoryFileProvider` serves memory over an optional fallback, a consumer's own implementation serves anything |

The declared options (LIVE; re-verify with `ast_pipeline --preprocess systemverilog --list-stage-options <file>`; the
table below is held equal to the stage's `STAGE_OPTIONS` by the currency gate, key, values and default):

| Key | Values | Default |
|---|---|---|
| `include_max_depth` | `N` | `64` |
| `include_path_policy` | `allow_absolute\|relative_only` | `allow_absolute` |
| `macro_redefine_policy` | `allow\|warn\|error` | `allow` |
| `conditional_symbol_policy` | `assume_false_silent\|assume_false_warn\|error` | `assume_false_silent` |
| `conditional_expr_policy` | `identifier_only\|identifier_or_defined` | `identifier_or_defined` |
| `plain_string_substitution` | `standard\|paste_delimited\|all` | `standard` |
| `strict_warning_codes` | `all\|none\|CODE[,CODE…]` | `none (or PGEN_SVPP_STRICT_WARNING_CODES)` |
| `undefined_macro_policy` | `error\|keep` | `error` |
| `expander` | `stage\|tree` | `tree` |

`plain_string_substitution` is `SVPP-EXPANSION.5`(k), `undefined_macro_policy` is `SVPP-EXPANSION.6f`, `expander` is
`SVPP-EXPANSION.9.3` (the reader; `tree` is the default since service `1.1.0`, the switch). A new key is
ADDITIVE; a default never moves without a service release bump: `expander`'s moved with `1.1.0`.

## The outputs (preprocessed-output schema `1`, LIVE)
The serde form of `StageOutput` — the same bytes the tool's `--output` / `--*-json` files hold:
- `text: String` — the expanded compilation-unit file. Under `undefined_macro_policy=error` no backtick survives
  outside a comment or a string: an undefined macro, a function-like macro without its actuals, a stray macro-string
  token or an unknown directive is a REFUSAL with its clause (the parser never sees the text); under `keep` it is passed
  through for a consumer that resolves the rest itself.
  Since `1.1.0` the grammar's reader is the default, and it does not read a backtick that begins no directive and no
  usage, nor a macro-string token outside macro text; under `keep`, a file it refuses for that reason is read by the
  line-oriented reader, which passes the token through as before. Any other refusal stands under `keep`.
- `source_map: Vec<{output_start, output_end, source: {file, line, column_start, column_end}}>` — sorted by
  `output_start`, byte offsets into `text`; `origin_of_position(byte)` is the binary search. Rule: every expanded byte
  maps to the location it came from; a token a `` `begin_keywords `` region rendered as an ESCAPED identifier maps to
  the unescaped bytes the author wrote. CONTRACTED FOR `.9.3` (schema `2`): `expansion_chain: Vec<{macro, file, line}>`
  on every entry — outermost usage first — so a diagnostic can read *"in the expansion of `M` at f.sv:12"*.
- `events: Vec<{kind, file, line, active, detail}>` — one per directive outcome; `active` says whether the directive
  fired in a live group. A new kind is ADDITIVE; a kind is never renamed within a schema. The kinds (the serde
  spellings of `PreprocessorEventKind`, pinned by a test over every variant and held by the currency gate):
  - **Event kinds** (schema `1`): `define`, `undef`, `include`, `ifdef`, `ifndef`, `elsif`, `else`, `endif`,
    `passthrough_line`, `skipped_line`, `macro_expand`, `line_directive`, `protected_envelope`, `keywords_region`.
- `diagnostics: Vec<{code, severity, file, line, message, detail}>` — `severity` is `warning` or `error`;
  `strict_warning_codes` promotes a warning to an error. A code is never reused with a different meaning; a new code is
  ADDITIVE. The codes (re-verify: `grep -oE '"[EW]_SVPP_[A-Z_0-9]+"' rust/src/families/systemverilog/preprocessor.rs | sort -u`;
  held by the currency gate):
  - **Diagnostic codes**: `E_SVPP_EXTRA_MACRO_ARGUMENT`, `E_SVPP_MACRO_REDEFINED`, `E_SVPP_MISSING_MACRO_ARGUMENT`,
    `E_SVPP_RECURSIVE_MACRO`, `E_SVPP_UNDEFINED_CONDITIONAL_SYMBOL`, `E_SVPP_UNTERMINATED_PROTECTED_ENVELOPE`,
    `W_SVPP_ABSOLUTE_INCLUDE_PATH`, `W_SVPP_INVALID_CONDITIONAL_SYMBOL`, `W_SVPP_KEYWORDS_VERSION_ABOVE_PROFILE`,
    `W_SVPP_KEYWORDS_VERSION_NOT_IN_EDITION`, `W_SVPP_MACRO_REDEFINED`, `W_SVPP_MALFORMED_KEYWORDS_DIRECTIVE`,
    `W_SVPP_NON_UTF8_SOURCE`, `W_SVPP_UNDEFINED_CONDITIONAL_SYMBOL`, `W_SVPP_UNKNOWN_KEYWORDS_VERSION`,
    `W_SVPP_UNSUPPORTED_CONDITIONAL_EXPR`.
- A **refusal** — the expansion did not complete, the parser never sees the text — is the `Err` of the typed API
  (`PreprocessRefusal`), the `Err` of the socket (an `anyhow` chain) and exit `3` of the probe (`preprocess_failed …`),
  with ONE message in all three, naming the clause of the standard the profile reads. A release may reword a message, so match
  its `kind` and `code` and not the text. The typed refusal carries its `kind` (`RefusalKind`, 18 variants,
  `RefusalKind::ALL`), its `code` (`refusal_code(kind)`, the same `E_SVPP_…` vocabulary as the diagnostics — a refusal
  that IS a coded diagnostic reuses that diagnostic's code, and a promoted warning reports its own `W_SVPP_…` code), and
  the `file` and `line` the refusing site knew. A code is never reused with a different meaning; a new code is ADDITIVE;
  `E_SVPP_REFUSED` (`RefusalKind::Other`) is the kind of a refusal no site has classified — meeting one is a defect of
  the classification, to be named (re-verify: `grep -c 'RefusalKind::[A-Za-z]* => "E_SVPP_' rust/src/families/systemverilog/preprocessing_service.rs` → 18;
  held by the currency gate):
  - **Refusal codes** (`refusal_code`, one per `RefusalKind`): `E_SVPP_INCLUDE_NOT_FOUND`, `E_SVPP_INCLUDE_NESTING`,
    `E_SVPP_INCLUDE_MALFORMED`, `E_SVPP_SOURCE_UNREADABLE`, `E_SVPP_UNDEFINED_MACRO`, `E_SVPP_UNRESOLVED_BACKTICK`,
    `E_SVPP_MISSING_MACRO_ARGUMENT`, `E_SVPP_EXTRA_MACRO_ARGUMENT`, `E_SVPP_RECURSIVE_MACRO`, `E_SVPP_MACRO_REDEFINED`,
    `E_SVPP_DEFINE_MALFORMED`, `E_SVPP_UNDEFINED_CONDITIONAL_SYMBOL`, `E_SVPP_UNTERMINATED_CONDITIONAL`,
    `E_SVPP_UNTERMINATED_PROTECTED_ENVELOPE`, `E_SVPP_KEYWORDS_REGION`, `E_SVPP_PROMOTED_WARNING`,
    `E_SVPP_INVALID_CONTEXT`, `E_SVPP_REFUSED`.
- `included_files: Vec<String>` — every file the expansion read, the unit file first, then each include in order of
  first inclusion; each spelled as the file provider canonicalizes it (the disk's canonical path; an in-memory file as
  given).

## Semantics a consumer may rely on (LIVE; each with its clause and a corpus reproducer in `docs/tasks/SVPP-EXPANSION.md`)
Object and function-like macros with actuals and defaults (§22.5.1), a missing or extra actual refused
(`E_SVPP_MISSING_MACRO_ARGUMENT` / `E_SVPP_EXTRA_MACRO_ARGUMENT`), an actual list and a formal list delimited to
§22.5.1's sentence — a `,` or a `)` inside matched `()` `[]` `{}`, a string, a comment or an escaped identifier is the
argument's own byte, one scanner for both and for the continuation question (`.5`(ac)), and a list that never closes refused
WITH its cause — the open string, comment or pair, the escaped identifier that holds the `)`, or the end of the input — under
both readers (`.5`(ad)); recursion refused by provenance; the ```` `` ````
paste with the order §22.5.1 implies (`.5`(i)), the `` `" `` region rendered once in the rescan (`.5`(j)), a plain
`"…"` string in macro text opaque by default (`.5`(k)); `//` comments stripped from macro text, block comments spanning
lines; a well-formed `` `line `` consumed (`line_directive`), a `` `pragma protect `` envelope consumed
(`protected_envelope`); `$ident` never substituted; the fifteen `` `SV_COV_* `` macros predefined (§40.3.1);
`` `begin_keywords `` regions applied as text (§22.14, `.8`) — a token the profile reserves and the region does not is
emitted as an escaped identifier; the unit's macro tables and keyword regions carried across `--unit-file` boundaries.
The SystemVerilog integration contract's *"Front End — the preprocess→parse pipeline"* section is the authoritative
statement of these rules for the PIPELINE and of how the corpus lane derives its context; this document does not
restate them with a different meaning, and a disagreement between the two is a documentation bug.

## Honest boundary (ledgered; each row is a leaf with its clause)
- The two readers of the directive layer — svpp's grammar and the expansion stage's recognizer — disagree in measured
  places, each adjudicated: `SVPP-EXPANSION.5`(w) `` `line 0 `` consumed (§22.12 wants a positive integer); (x) an
  ignored group not held to the lexical conventions (§22.6); (y) a parenthesized conditional passing under `sv_2017` /
  `verilog_2005` (1800-2023-only); (z) a formal default and `` `" `` passing under `verilog_2005` (1364-2005 clause 19
  has neither); (aa) a directive over several lines read inconsistently and edition-blind (under the tree the 2023 line discipline
  is the grammar's and the refusal names §22.2 — `PGEN-SVPP-EXPANSION-0063`; the stage's reading closes at the switch); (ab) an empty formal list
  passing (Syntax 22-2 has at least one formal); (ac) an actual list closed by parenthesis depth alone (§22.5.1) — CLOSED 2026-10-26 (`PGEN-SVPP-EXPANSION-0062`:
  one scanner for actuals, defaults and the continuation question); (ad) a never-closing actual list refused without its cause —
  CLOSED 2026-10-26 (`PGEN-SVPP-EXPANSION-0068`: the scanner returns why, the one shared site says it; verdicts unmoved). Each
  is an EXPECTED MOVER of `.9.3`'s reading — the pipeline re-key on the same corpus must move exactly these rows and
  `AST-IDENTITY-SWEEP ast_moved=0` elsewhere — and none is a documented limit: each is fixed, by `.9.3` or before it.
- **CLOSED by service `1.1.2` (2026-11-16): a character outside ASCII outside a comment and a string panicked the service**
  (`SV-CORPUS-GRAD.13c.2v.51`, ledger `SVPP-0042`). Through `1.1.1`, `module m; wire é; endmodule` and `` `define M é ``
  ended the process (exit code 101) under every profile and both readers: two scanners sliced their text at every byte.
  Held since by a test that gives the service 190,256 short texts with such a character, in every place a text can
  stand, under both readers, and requires each call to return.
- **CLOSED by service `1.1.3` (2026-11-17), with svpp `1.0.21`: macro text and the text around a usage are read by their
  tokens** (`SV-CORPUS-GRAD.13c.2v.50`, `.13c.2v.52`, `.13c.2v.53`; ledger `SVPP-0041`, `SVPP-0043` to `SVPP-0048`).
  - *A triple-quoted string* (1800-2023) is one literal in macro text, in the text around a usage and across the lines
    both readers carry: no formal is replaced and no usage expanded inside it, a comment opener in it is the string's, a
    line of it that begins with a directive is the string's, and a macro whose text holds one over several lines is
    defined. `` `""" `` is a token, and its text is built as a `` `" `` one's is.
  - *A macro string* runs from its `` `" `` to the `` `" `` that closes it, across the lines of the macro's text that a
    backslash continues. A `//` or a `/*` inside it is two characters of the string it builds; a comment after it is
    cut. A `` `" `` that nothing closes opens no macro string. Every scanner of macro text asks one function for these
    regions (`macro_string_regions`), and the grammar's `macro_string_region` reads the same on a line and across
    continued lines.
  - *A macro string holds no line end that no backslash precedes* (1800-2023 §5.9: "A quoted string shall be contained
    in a single line unless the newline character is immediately preceded by a \ (backslash)"; the macro string builds
    a quoted string). The grammar reads it so: under 1800-2023 a triple-quoted string inside a macro string closes on
    its line (`macro_string_triple_string`), and where one would cross a line the `` `" `` before it is one token and
    the string is the macro text's. Both readers take a define's lines from the grammar's tree or, the older one,
    from a line loop that ends the define at the same line. The scanner does not hold this rule yet inside the text of
    one define (ledger `SVPP-0052`, below).
  - *The decision* (`SVPP-0044`): §22.5.1 says a `` `" `` "overrides the usual lexical meaning of" a quotation mark and
    names three effects (the mark is kept, actual arguments are substituted, embedded macros are expanded), so that
    "string literals [can] be constructed from macro arguments". It names no other, so what stands between the two tokens
    is the body of a string literal, where `//` opens no comment. The corpus relies on it (svunit's
    `` `"\"%s\" == \"%s\"`" ``). This service read it so since 2026-09-09; the parser's tree does since `1.0.21`.
  - *A paste* is one token: in ``` a , ``"b" ``` the quotation mark opens the string `"b"`, and a comment after it is cut.
  - *A formal* named in a block comment that the text keeps (1364-2005, 1800-2017) is not replaced. A formal after a
    string literal whose last character is a backtick is replaced (§22.5.1: "the \" starts a string literal whose last
    character is `` ` `` and is terminated by the \" of `` `" ``").
  - *After a usage that runs over several lines* both readers ask the joined line what it leaves open, with a function
    that reads a `//` to its line's end.
  Held by the family's tests of both readers and by the readers' differential (`TOOLBOX.md` §1.5m).
- **CLOSED by service `1.1.4` (2026-11-17), with svpp `1.0.22`: an escaped identifier is one token to every scanner**
  (`SV-CORPUS-GRAD.13c.2v.54`; ledger `SVPP-0050`, `SVPP-0053`, `SVPP-0054`).
  - *A backslash immediately before a line end* continues the line wherever it stands in a macro's text: after another
    backslash, at the end of an escaped name, after a `//` comment's text. 1800-2023 §22.5.1: "the newline character
    shall be immediately preceded by a backslash ( \ ). A newline character that is not contained in a triple-quoted
    string literal or in a block comment and is not preceded by a backslash shall end the macro text." Through `1.1.3`
    the default reader ended the define after `` `define M a \\ `` (the grammar's reading then), and the stage reader,
    after the same line and an empty one, took the line after them into the define.
  - *A backslash before anything else* begins an escaped name (§5.6.1: "Escaped identifiers shall start with the
    backslash character (\) and end with white space", holding "any of the printable ASCII characters"). In a macro's
    text it runs to white space or to a backtick that begins a token (§22.5.1: the paste "delimits lexical tokens"); a
    quotation mark, `//` and `/*` in it open nothing; a formal named in it is replaced ("Macro substitution and
    argument substitution shall not occur within string literals": string literals alone). Through `1.1.3`
    `` `define A(x) \"x\" x `` was refused as split across a string literal, `` `define B a \// c `` lost `// c` as a
    comment, and under 1800-2023 `` `define C(n) \n/**/_x `` lost the comment from inside the name.
  - *In an actual* an escaped identifier runs to white space: `` `M(\p//q ) `` passes `\p//q` (`SVPP-0053`). Through
    `1.1.3` the name was cut at its two slashes, and nothing reported it.
  - *In a source line* the same: ``wire \a"b ; wire c = `M ;`` and the same with `//` are expanded (`SVPP-0054`).
    Through `1.1.3` both readers refused them as "an internal expansion gap", and after `wire \a/* ;` the stage reader
    read the following lines as comment text.
  - *A `//` comment that ends in two backslashes*: the first is the comment's and is cut with it, the second continues
    the line. Through `1.1.3` the first was written back after the cut.
  - *A `//` comment that ends in a backslash followed by white space*: nothing is continued (the backslash does not
    stand "immediately" before the newline), the define ends at that line, and the comment is cut whole. Through
    `1.1.3` the backslash was written back after the cut, by the same branch: `` `define K a // c \ `` expanded to
    `a \`. One corpus define has the shape (Surelog's `tests/TestMacros/macros.v`, the define `ASSERT_EQUALS`), and
    that file's expanded text is the one corpus text this service version changes: three bytes fewer. The
    SystemVerilog parser refuses the file at its line 6, before the usage at line 13, with `1.1.3` and with `1.1.4`.
  - *The decision* (`SVPP-0050`): the two reference tools part on these texts as the two readers did. Verilator 5.050
    reads a backslash with the one character after it; Icarus 13.0 reads it as a character. Neither follows both
    sentences. The corpus builds escaped names from a formal and a paste (six defines), and every reading here expands
    them as before.
  Held by five tests of both readers and by the readers' differential (`TOOLBOX.md` §1.5m).
- **The rest of a cut line is mapped to the columns it stands at** (`SV-CORPUS-GRAD.13c.2v.55`, ledger `SVPP-0051`,
  *CLOSED by service `1.1.5`*; found 2026-11-16 by comparing the outputs for every corpus file before and after
  `1.1.3`). Where a physical line is cut in two (after the `*/` that closes a block comment opened on an earlier line;
  after a directive that shares its line with text; after the three quotation marks that close a triple-quoted string
  opened on an earlier line), the text after the cut is a logical line of its own. Through `1.1.4` its source-map
  entry counted columns from 1: for `module m; /* a` and ` b */ wire w;` on the next line, the text ` wire w;` read
  columns 1 to 9 and stands at 6 to 14. It is mapped to where it stands, under both readers. The line number was
  right before, and no expanded text moves. Held by `the_rest_of_a_cut_line_is_mapped_to_the_columns_it_stands_at`.
- **A usage with an escaped name inside a macro string is expanded** (`SV-CORPUS-GRAD.13c.2v.60`, ledger `SVPP-0056`,
  *CLOSED by service `1.1.5`*; found 2026-11-17 by writing the texts of `SVPP-0055`). §22.5.1: a `` `" `` "indicates
  that the expansion shall include the quotation mark, substitution of actual arguments, and expansions of embedded
  macros". Through `1.1.4` the renderer of a macro string knew a usage with a simple name only. For `` `define \a 1 ``
  and `` `define M(p) `"`\a p`" ``, the usage `` `M(q) `` expanded to `` "`\a q" `` under both readers, where
  `` `"`A p`" `` expanded `A` and the same usage outside a macro string was expanded. It expands to `"1 q"`. An
  escaped name that no macro has is kept as written, as a simple one is. No corpus define has the shape. Held by
  `a_usage_with_an_escaped_name_inside_a_macro_string_is_expanded`.
- **A backslash that ends a line inside a formal list is a character** (`SV-CORPUS-GRAD.13c.2v.61`, ledger
  `SVPP-0057`, *CLOSED by service `1.1.5`*; found 2026-11-17 by the same texts). A formal list is read to its closing
  parenthesis and a line end in it is white space; the backslash-newline rule is the macro text's. The grammar's
  tree and the stage reader read `` `define M(p = \a\ `` and `) p` on the next line with the default `\a\`. The
  default reader's joiner asked for a continuation first and dropped the backslash: its default was `\a`, and a
  default that named a macro named another one. It keeps the backslash. Icarus 13.0 reads the default as the grammar
  does; Verilator 5.050 keeps the backslash and the line end. No corpus define ends a line of an open formal list in
  a backslash (0 of 16,336 files). Held by `a_backslash_before_a_line_end_inside_a_formal_list_is_a_character`.
- **A macro string closes on its logical line** (`SV-CORPUS-GRAD.13c.2v.56`, ledger `SVPP-0052`, *CLOSED by service
  `1.1.6`*; found 2026-11-17 by the differential over a population with line ends). The logical line of a macro's text
  is the physical lines a backslash joined. A line end that a block comment or a triple-quoted string carried
  (1800-2023 §22.5.1) is no part of it, and a `` `" `` that nothing closes on its logical line stands alone. Since
  service `1.1.7` the define that holds it is refused where it is read (`E_SVPP_DEFINE_MALFORMED`; the entry on
  `SVPP-0061` below); through `1.1.6` the expansion refused it where it reached source text
  (`E_SVPP_UNRESOLVED_BACKTICK`). The grammar reads a macro string so. Through `1.1.5` the service
  joined a define's lines into one text, every line end a `\n`, and then looked for macro strings: in the joined text,
  again in what was left once a block comment was dropped, and again in every expansion, after the formals were
  replaced. What it found depended on what an earlier step had done to the text.
  - *What it does.* The joiner of a define's lines hands over, with the joined text, which `\n` it wrote for a line
    end that no backslash preceded, and where it left nothing of a backslash-newline (1800-2023, inside a string
    literal). The macro strings are read once with that (`stringize_marks`), before anything is cut from the text.
    Each `` `" `` and `` `""" `` then carries a mark: it opens a macro string, closes one, or stands alone, and how
    long the token is. The marks follow the text through every cut, into the macro's definition, through the
    substitution of the formals and into an actual. Nothing looks for a macro string in a text that was joined,
    cut or substituted, and the second pass over an expansion's own output pairs nothing.
  - *The readings that move* (eight texts, `docs/tasks/artifacts/sv_corpus_grad/macro_string_on_its_logical_line/`).
    `` `define M `"/* `` and `` `"*/ `` on the next line, and `` `define M `" a """ x `` with `` y """ b `" `` on the
    next line, were expanded as one macro string under the 1800-2023 profiles; `` `define M `"/*"""*///`" `` as the
    macro string `` `" //`" ``, once its comment was dropped. Each holds a `` `" `` that stands alone, and is refused.
    A string literal continued over a line inside a macro string (``` `define M(p) `"p"\ ``` and ``` "p`" ```) is one
    literal of that string: under 1800-2017 `` `M(q) `` expands to `"q" "q"`, where it wrote a quotation mark too
    many and left a `` `" `` in its output; `` `define M `"a"\ `` with `` "b`" `` was refused there.
  - *Two rules that came with it.* Three quotation marks that a continuation stood between, as the text was written,
    open no triple-quoted string: `"`, a backslash-newline and `""` are a string literal continued over the line and a
    quotation mark. And a quotation mark whose literal would cross a line end that no backslash preceded opens no
    literal: it is a character, as the grammar reads it.
  - *A refusal whose code moves.* An escaped quote `` `\`" `` outside a macro string, with a `` `" `` after it, was read
    as a macro string that opened at the escaped quote's last two bytes, and the text was then refused as a usage of
    an undefined macro (`E_SVPP_UNDEFINED_MACRO`). Both tokens stand outside a macro string, and the refusal says so
    (`E_SVPP_UNRESOLVED_BACKTICK`). About 590 texts of 44,444 per edition in the differential's tokens population.
  - *An actual on a source line, a default value.* Their text is read for macro strings as it stands, a line end in
    it a line end: a `` `" `` on one line of an actual and one on the next are two tokens that stand alone.
  Held by `a_macro_string_closes_on_its_logical_line`, by the differential's three classes of this entry (0 where they
  read 40, 8 and 3, and 2 in another population), and by a second reference that reads the text as written.
- **A define whose line ends inside a block comment is refused under the older editions, by both readers**
  (`SV-CORPUS-GRAD.13c.2v.62`, ledger `SVPP-0058`, *CLOSED by service `1.1.6`* with parser release `1.0.24`; found
  2026-11-18 by control texts written for `SVPP-0052`; `verilog_2005` and `sv_2017`). The service's decision of
  2026-10-05 stands: the first line end that no backslash precedes ends the macro text, and the text "shall not be
  split across" a comment. The stage reader refused such a define. The default reader did where text follows the
  comment's close, and did not where the comment closes on a later line with nothing after it: the grammar's tree
  held that comment as the define's end, and the reader asked its question of the whole item, in which the comment
  is closed. It expanded `` `define M 1 /* a comment `` and `that goes on */` to `1 /* a comment`, a line end and
  `that goes on */`. The grammar refuses the text under these editions since `1.0.24`, and the default reader names
  the clause on its refusal path. Four texts, three readings each, before and after:
  `docs/tasks/artifacts/sv_corpus_grad/define_left_inside_a_block_comment/`. One corpus define has the shape, in a
  file both readers refuse at an earlier line. Held by
  `a_define_whose_line_ends_inside_a_block_comment_is_refused_under_the_older_editions`.
- **A formal named in a string literal that stands inside a macro string is not replaced** (`SV-CORPUS-GRAD.13c.2v.64`,
  ledger `SVPP-0060`, *CLOSED by service `1.1.7`*; found 2026-11-18 by the population release `1.0.24` gave the
  differential; every 1800 profile, both readers). §22.5.1: "the use of \" always starts a string literal", and "Macro
  substitution and argument substitution shall not occur within string literals". For `` `define F(p) `"a "p" b`" `` the
  service expands `` `F(1) `` to `"a "p" b"`; through `1.1.6` it wrote `"a "1" b"`. The inner literal is read by the
  service's policy for a plain string literal, `plain_string_substitution`: `standard`, the default, replaces no formal
  in it; `paste_delimited` replaces one that a paste delimits on both sides; `all` replaces every one (Icarus 13.0's
  reading; Verilator 5.054 reads the default). The same holds between two `` `""" `` and for a triple-quoted literal
  (1800-2023). Where the macro strings of a define are read, the literals inside each are marked, and the substitution
  of the formals reads the mark. By text no corpus define names a formal in such a literal (1,247 defines hold a
  macro-string token). Held by
  `a_string_literal_inside_a_macro_string_keeps_its_formals_and_a_define_that_leaves_one_open_is_refused`, by the
  bundle `docs/tasks/artifacts/sv_corpus_grad/what_a_macro_string_means/`, and by the differential's class
  `the_actual_is_substituted_elsewhere`, which read 80 and 79 texts and is closed.
  - *A macro in such a literal: not decided by the standard, and unchanged.* With `` `define G 5 `` and
    `` `define S `"a "`G" b`" `` the service expands `` `S `` to `"a "5" b"`. Read on the macro's text, `` `G `` stands
    inside a string literal and the sentence above forbids substituting it. But §22.5.1 also says: "Such usages shall be
    substituted after the outer macro is substituted", and in the replaced text `` "a "`G" b" `` the usage stands outside any
    string literal. Icarus 13.0 follows the first reading, Verilator 5.054 the second. The service reads replaced text
    again wherever a macro was replaced, here too. That is this project's decision where the standard leaves two
    readings. *Corrected 2026-11-18:* this entry said through `PGEN-SV-CORPUS-GRAD-0522` that "by the sentence the
    inner `` `G `` stays" and counted the expansion as a second half of the defect.
- **A define whose text leaves a macro string open is refused where it is read** (`SV-CORPUS-GRAD.13c.2v.64`, ledger
  `SVPP-0061`, *CLOSED by service `1.1.7`*; found 2026-11-18 by reading `substitute_function_macro_body` against the
  standard; every 1800 profile, both readers). §22.5.1: "The text specified for macro text shall not be split across
  the following lexical tokens: ... String literals", with the standard's example of a string that a macro's text
  opens and the source closes: "illegal syntax because it is split across a string". A `` `" `` (or a `` `""" ``) that
  nothing closes on the define's logical line opens such a string. The define is refused with that sentence
  (`E_SVPP_DEFINE_MALFORMED`), as a define whose text leaves a `"` open already was. Through `1.1.6`:
  - `` `define F(p) `"p `` was accepted and `` `F(q) `` expanded to `"q"`, with a closing quotation mark the macro's
    text does not hold (a branch its comment called the legacy single-identifier form, kept for compatibility);
  - any other such define was accepted; its usage was refused where the token reached source text, with one message
    per reader, and for some texts the token was written into the output unrefused (the define `` `define M "\ `` with
    `` "`" `` on its next line: the usage's line came out with the `` `" `` in it);
  - a define that was never used was accepted.
  Verilator 5.054 refuses such a usage ("Unterminated string"); Icarus 13.0 writes the one quotation mark. By text two
  corpus defines have the first form and three hold another such token; the service's text for every corpus file was
  compared before the release. 1364-2005 has no such token and is read as before. Held by the same test and bundle.
- **Rejected the day it was raised: a `` `" `` that nothing closes is refused, and the standard refuses it too**
  (2026-11-18; `SV-CORPUS-GRAD.13c.2v.64`, ledger `SVPP-0062`, `Rejected`). The clause's sentence on the token ("the
  expansion shall include the quotation mark") asks for no second one, and Icarus 13.0 expands `` `Q hello `Q `` to
  `" hello "` for `` `define Q `" ``. The service refuses such a text. The sentence on macro text split across a string
  literal, quoted in the entry above, makes that the standard's reading: a macro text that holds only the opening of a
  string literal is split across it. Verilator 5.054 refuses the same texts. Icarus also accepts the standard's own
  example of that illegal syntax. Since service `1.1.7` the refusal comes at the define and names the sentence.
- **The stage reader passes on text the lexical conventions refuse** (measured 2026-11-16 by the differential; closes at
  the switch, `SVPP-EXPANSION.9.3`). An unclosed string literal or an unclosed block comment in source text, a paste as an
  actual, a lone backtick in a macro's text that no usage reaches: the default reader refuses each with its clause, and
  the stage reader passes the text on or names another code. Over the differential's two alphabets, strings of up to four
  symbols: 2,032 to 7,976 texts of 29,524 and 44,444 per run. No text the default reader accepts is among them, and the
  counts are pinned in the family's standing test.
- No expansion chain in the source map (`.9.3`, schema `2`); no by-name / JSON in-process form (not offered, see *Decided 2026-11-11*);
  the intercept mode (`expand(ast, ctx)`) is `.9.3` — today a consumer intercepts through the context (its own
  `FileProvider`, its predefines), not through the AST.
- Parse cost: the expander must not cost the parser — the SystemVerilog parse-cost ratchet (`PARSE-COST-RATCHET`) is
  held unmoved across `.9.3` / `.9.4`; a cost is REJECTED, not traded (north star).

## Versioning rules
- The service release version and the output schema version are axes of THIS document, independent of svpp's parser
  release / AST-dump schema and of the SystemVerilog parser's; a change to either of those never moves these.
- Schema: a new field, event kind, diagnostic code or option key is ADDITIVE within a schema; a removal, a rename, a
  changed default or a changed meaning is a new schema version, announced in this document's identity block and in the
  svpp book's `schema-versioning.md` before it ships.
- Service release: any change a consumer could observe in the five outputs for an unchanged input and context is a
  release; the pipeline re-key (`REKEY-MOVERS`) is its measurement, with every mover adjudicated.
- Held, not promised: the two versions, the option table, the event kinds, the diagnostic codes, the refusal codes and
  the named surfaces are re-derived from the code at every commit by `scripts/check_svpp_expansion_contract_currency.sh`;
  an addition that does not land in this document in the same commit is refused there.

## Acceptance harness (what `.9.2` – `.9.4` must show before a tag is removed)
- A RED-first test per consumption mode: AST-only (a both-arms walk), PGEN-expands, intercept (an in-memory include
  served by a provider; a define injected into the tree). `.9.2` (2026-10-20, `rust/src/families/systemverilog/preprocessing_service.rs`
  tests): PGEN-expands through the typed API equals the socket byte-for-byte; the in-memory include is a typed
  `E_SVPP_INCLUDE_NOT_FOUND` refusal without the provider entry and the served text with it (RED first); the typed
  refusal's kind, code, file and line for an undefined macro, a redefinition under `error`, a promoted warning, an
  undeclared option, an absent unit file and an unterminated conditional in the second file of a unit; the probe's two
  emit flags refused without `--preprocess`. The AST-level intercept and the both-arms walk stay `.9.3`.
- Source-map round trip: every expanded byte maps to a location; after `.9.3` a macro-expansion diagnostic names the chain.
- The pipeline re-key on the SAME corpus: `REKEY-MOVERS` identical on the three readings except the adjudicated
  (w) – (ad) rows; the svpp census unchanged (the AST side does not move); the parse-cost ratchet unmoved.

## Decided 2026-11-11 (the two questions this section held open)
- **The name and placement of layer 2.** It is a service of the SystemVerilog family's component, as built since
  `.9.2`; no third family name.
- **A by-name / JSON in-process form.** Not offered. The typed Rust API and the neutral stage socket are the in-process
  surfaces, and the tool's `--emit-preprocessed` / `--emit-source-map` files are the form a consumer in another language
  reads. A by-name form is built when a consumer needs one and says what it must carry.

Both were decided by the engineer under the director's delegation of that day
(`docs/decisions/feedback_answer_your_own_technical_questions.md`).

## Companion documentation and precedence
| Surface | Path | Authoritative for |
|---|---|---|
| **This contract** | `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_EXPANSION_CONTRACT.md` | the service's surfaces, context, outputs, consumption modes and stability axes |
| **The svpp book chapter** | `docs/systemverilog_preprocessor_parser_book/src/preprocessing-service.md` | the teaching text and the definitions (the director's window) |
| **The svpp integration contract** | `docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md` | layer 1 — the directive AST, its profiles, its schema |
| **The SystemVerilog integration contract**, *"Front End — the preprocess→parse pipeline"* | `docs/contracts/PGEN_SYSTEMVERILOG_PARSER_INTEGRATION_CONTRACT.md` | the pipeline command's verdicts and the corpus lane's context derivation |
| **The SystemVerilog book chapter** | `docs/systemverilog_parser_book/src/preprocess-parse-pipeline.md` | the live measurement of the expansion on the corpus |
| **The embedding-API contract** | `rust/docs/EMBEDDING_API_CONTRACT.md` | the host-API truth for layer 1's entry points |
| **The service register** | `docs/tasks/PGEN-SERVICES.md` | the five-column row this document fills |
| **The currency gate** | `scripts/check_svpp_expansion_contract_currency.sh` (`SVPP-EXPANSION-CONTRACT-CURRENCY`) | that this document's vocabularies and versions equal the code's, at every commit |

Precedence when surfaces disagree (highest first): the embedding-API contract for layer 1's host API; this contract
for the service's surfaces and outputs; the SystemVerilog integration contract for the pipeline's verdicts; the books
for teaching text. Report a disagreement as a documentation bug rather than code to the lower-precedence surface.
