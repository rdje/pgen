# The Parse Harness — parsing an *arbitrary* grammar

> **Part II · Inside PGEN.** For contributors and advanced users. This chapter documents the
> **parse harness**: the capability to parse an arbitrary input string against an *arbitrary*
> grammar — one you have not registered, codegen'd, and compiled into the platform — using semantics
> identical to the shipped generated parsers. It is a structural component of the AST pipeline, in
> the same family as the [grammar linter](grammar-wellformedness.md), the
> [stimuli generator](stimuli-and-quality.md), and the parser generator
> ([Developer Architecture](developer-architecture.md)).

## The capability gap this closes

PGEN is, by design, a **codegen-to-Rust** platform: a grammar `grammars/foolang.ebnf` is compiled to
a Rust parser `generated/foolang_parser.rs`, wired into the parser registry, and compiled in. That is
exactly what makes the shipped parsers fast and trustworthy — and it means the only inputs the
toolbox can drive are the grammars that are *already* registered and built:

- `parseability_probe --parse <grammar> <file>` is **registry-keyed** — it dispatches on a
  compiled-in `grammar_name`.
- `ast_pipeline foo.ebnf --generate-parser` emits **Rust source** — running it needs a compile.
- The in-memory parsers in the tree are the EBNF *meta-grammar* parser (which parses `.ebnf` files,
  not arbitrary grammars' *inputs*) and the registered embedding-API grammars.

So a throwaway one-rule probe grammar like `r := "a" | "a" "b"` could not be parsed on the input
`"ab"` in one step to see *which alternative wins* — the precise `--parse-dump-ast-pretty` +
`--trace-rules` evidence style that decisively settles grammar-authoring and linter-soundness
questions (for example, "is this ordered-choice shadowing verdict sound under PGEN's *backtracking*
engine?"; see [Grammar Well-Formedness](grammar-wellformedness.md)). Nothing was *broken* — this was
a genuine, nameable **capability gap**. The parse harness closes it.

## What the harness delivers

Given **(a)** an arbitrary grammar (a `.ebnf` file or its normalized generation-input AST) and
**(b)** an input string, the harness produces the **parse verdict** (accept / reject, with
`furthest_position` on reject) and the **typed AST** — using semantics identical to the shipped
generated parsers — *without* the full production ceremony. Crucially, "identical semantics" is not a
hope: PGEN parsing is not purely structural. It runs return-annotation folding, `@predicate` store
gates, `@emit_fact`/the semantic store, the `branch_policy` that decides ordered-choice
(`longest_match` / `ordered` / `priority_first`), and lookahead `&`/`!`. A faithful harness must run
the **same runtime** the generated parser runs — which is the crux of *trust* (below).

## Three approaches, three trust profiles

The capability is delivered through three approaches, each with an explicit, re-checkable trust
basis. Two are **authoritative by construction** (they *are* the real pipeline, so they inherit its
correctness); one is **authoritative by verification** (a second implementation, made trustworthy by
a differential-equivalence oracle).

| Approach | Trust basis | Trusted surface | How it is checked |
|---|---|---|---|
| **Scratch-register slot** *(landed — `PARSE-HARNESS.2`)* | **by construction** — identical to the shipped register→codegen→drive pipeline | the small scratch registry wiring | an integration test: a known scratch grammar → known verdict/AST |
| **Compile-and-run harness** *(landed — `PARSE-HARNESS.3`)* | **by construction** — runs the shipped codegen + runtime on a throwaway *external* compile | the harness plumbing (codegen call, throwaway-crate synthesis, I/O marshalling) | an integration test reproducing a registered grammar's verdict + byte-identical AST |
| **Grammar-AST interpreter** *(landed — `PARSE-HARNESS.4` core + `.5` gate)* | **by verification** — a shared-core dynamic dispatcher over the gen-AST | the thin dynamic-dispatch layer over the shared runtime | the **differential-equivalence gate** vs the generated parser, byte-for-byte over a deterministic corpus (`PARSE-HARNESS.5`, below) |

The design in full — including how the interpreter is made "100 % trustworthy" via the
differential-equivalence oracle and the per-combinator suite — lives in the task tree
`docs/tasks/PARSE-HARNESS.md`. All three approaches are live; this chapter documents each. The
interpreter's `.4` **core** is byte-identical to the generated parser on the structural +
return-annotation surface, and the `.5` **differential-equivalence gate** now certifies **all 11 registered
grammars byte-identical** (including SystemVerilog / VHDL / rtl_frontend, and — since `.5.1`–`.5.5` —
`regex`, `systemverilog_preprocessor`, `ebnf`, `return_annotation`, and `rtl_const_expr`); the DEFERRED
ratchet is now empty (every previously-deferred grammar has been promoted — see *The differential-equivalence
gate* below). The remaining work is the semantic-directive orchestration (`PARSE-HARNESS.6`).

## The scratch-register slot

The scratch slot is a **blessed, throwaway parser** — `grammar_name` `scratch` — whose grammar body
is meant to be **overwritten freely**. Because it goes through the *real* register → codegen → drive
pipeline, whatever it reports is exactly what a first-class shipped parser would report. It is the
most **production-faithful** path and the one that yields the **richest evidence**: the entire
`parseability_probe` toolbox (`--parse`, `--parse-dump-ast-pretty`, `--trace-rules`,
`--report-certificate-coverage`) and `ast_pipeline --lint-grammar` all work on the synthetic grammar,
unchanged.

### The slot

- **`grammars/scratch/scratch.ebnf`** — the active probe grammar *and* the committed
  integration-test fixture. Its entry rule is named `scratch` so the registered slot name is stable;
  helper rules may be named anything.
- The generated artifacts (`generated/scratch_parser.rs`, `generated/scratch.json`) are **git-ignored**
  — they never enter the tracked set. `scratch.ebnf` **is** tracked.

⛔ **Overwrite the BODY, keep the HEADER.** The slot file holds two parts with opposite lifecycles:
a 32-line comment header that is the slot's operating manual — the regeneration command, the
rebuild-`ast_pipeline`-AFTER ordering trap, that the artifacts are git-ignored, how to restore — and
a body that is *meant* to be replaced freely. Replacing the whole file destroys the manual, and the
loss is structurally invisible afterwards: the correct workflow ends in `git checkout`, so the
commit shows no diff on that path, and the integration test over this very file only asserts that
the **body** parses.

⇒ this is mechanically enforced by the doctrine `SCRATCH-SLOT-HEADER`
(`scripts/check_scratch_slot_header.sh`), in two tiers. `make focus_scratch` refuses to regenerate
from a slot whose header no longer matches the committed one — it fires while your probe is still
loaded, which is the only moment the loss is recoverable — and the commit-time tier requires the
header block to still name its four operational anchors. If it refuses, repair it in one command
and keep your probe:

```bash
bash scripts/check_scratch_slot_header.sh --restore-header   # re-attaches the committed header
```

Deliberately improving the header is free at commit time; while probing, declare it with
`PGEN_SCRATCH_HEADER_EDIT=1`.

### Workflow

```bash
# 1. Edit the grammar BODY of grammars/scratch/scratch.ebnf, below its header
#    (keep the entry rule named `scratch`).
#    For example, to probe the fixed-prefix ordered-choice shape on "ab":
#        scratch := "a" | "a" "b"

# 2. Regenerate the scratch parser artifact and rebuild the probe:
make -C rust SHELL=/bin/bash focus_scratch
(cd rust && cargo build --release --features generated_parsers --bin parseability_probe)

# 3. Drive it with the full toolbox:
printf 'ab' > /tmp/in.txt
./rust/target/release/parseability_probe --parse scratch /tmp/in.txt
./rust/target/release/parseability_probe --parse-dump-ast-pretty scratch /tmp/in.txt /tmp/out.json
PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe \
    --parse scratch /tmp/in.txt --trace-rules scratch

# Static analysis + trustworthiness on the synthetic grammar:
./rust/target/debug/ast_pipeline grammars/scratch/scratch.ebnf --lint-grammar
./rust/target/debug/ast_pipeline grammars/scratch/scratch.ebnf \
    --report-certificate-coverage --entry-rule scratch --count 40 --seed 0
```

### ⛔ Why step 2 deletes before it builds — the whole-second trap (`CI-PARITY-GATE-ROT.32`)

This host's only `make` is Apple's **GNU Make 3.81**, which compares file timestamps at
**whole-second** granularity; sub-second comparison arrived in make 4.x. A prerequisite rewritten in
the same wall-clock second as its target is therefore invisible, and the rule is skipped at exit 0.

A person edits a grammar, thinks, and types `make` — always more than a second, so the defect cannot
be seen by hand. A **scripted or agent-driven probe loop** — the exact way this slot is meant to be
driven — hits it constantly, and it fails **silently, in the passing direction**: a green run against
the previous grammar. It was found that way. An adversarial batch of four scratch grammars reported
LR rule names belonging to the *preceding* shape; a deterministic replay with the slot pinned 0.8 s
newer than `generated/scratch.json` inside one second ran the frontend **0** times and left the
regenerated parser declaring `alpha` while the slot said `bravo`.

Two protections are in place, and they are deliberately different shapes:

- **`focus_scratch` deletes both scratch artifacts and re-enters `make`.** Timestamps stop being part
  of the probe path's correctness argument at all. It costs ~2-4 s where an up-to-date tree used to
  cost ~0 s — the right trade for a target whose caller has, by construction, just edited the slot.
- **Every other family carries an exact-window guard** (`scripts/make_freshness_guard.sh`), which
  removes an artifact only when make's own comparison is provably wrong — same whole second *and* the
  prerequisite genuinely newer. An up-to-date tree pays nothing, so `focus_systemverilog` keeps its
  no-op.

⚠️ The measured exposure is not the one intuition predicts. The gap a driver must beat is the build
work that happens *after* the target is written, not the total build time — so on the `parser ← json`
edge, where that gap is the 0.006-0.111 s frontend step, **all ten families are exposed, SystemVerilog
included**. See [The Gate Flow — Reference](gate-flow.md) invariant (11) and the census at
`docs/tasks/artifacts/ci_parity_gate_rot/make_freshness_window_census.txt`.

### The canonical probe: which alternative wins? (TOOLBOX Protocol D)

The slot's signature use is the question that motivated the whole harness: *which alternative does
the engine actually select — is this branch live or dead?* Never answer it from the grammar text
(PGEN's `|` is a branch **tournament**, `longest_match` by default — *not* PEG first-match commit).
Isolate the choice in the slot (carrying the real rule's `@branch_policy`/`@priority` annotations),
then read the winner off codegen's own selection line:

```bash
PGEN_TRACE_VERBOSITY=debug ./rust/target/release/parseability_probe \
    --parse scratch /tmp/in.txt --trace-rules scratch 2>&1 | grep 🏁
# → 🏁 Rule 'scratch' selected branch 2/2 consuming 2 chars (priority=0, associativity=left, branch_policy=longest_match)
```

That one line names the winning branch, the policy that chose it, and the consumed length; the AST
dump confirms the winner's shape. This is exactly how `GRAMMAR-WELLFORMED.A2.3` was decided (the
harness's first real use): the engine selected the very alternative the linter's old unconditional
fixed-terminal-prefix verdict branded unreachable, and the verdict was made branch-policy-aware as a
result. The full step-by-step lives in `TOOLBOX.md` **Protocol D**.

### How it works (the wiring)

The slot mirrors a shipped grammar (`json`) exactly, and adds nothing to the trusted surface beyond a
small, reviewable, one-time registration:

- **Makefile** (`rust/Makefile`) — `SCRATCH_EBNF` / `SCRATCH_JSON` / `SCRATCH_PARSER` variables and a
  `focus_scratch` target: `.ebnf → raw-AST JSON → parser.rs`, identical to `focus_json`.
- **`rust/build.rs`** — DERIVES the registered parsers from `generated/*_parser.rs`
  (`ENGINE-UNIVERSAL-SERVICES.112` slice 2): for every artifact present it emits the
  `has_generated_<name>_parser` cfg, the resolved `include!` path and the fingerprint, and writes the
  module includes and the registry table into `OUT_DIR`. With no built scratch artifact, the slot is
  simply *absent* — additive, never affecting any shipped grammar, and a clean checkout compiles
  unchanged. Nothing is typed per grammar any more: the scratch slot is registered by existing.
- **`rust/src/lib.rs`** — includes the build-written module list (`generated_parsers::scratch` appears
  in it, gated on that cfg).
- **`rust/src/parser_registry.rs`** — ONE template (`generated_parser_row!`) instantiated per artifact
  by the build-written table: parse, certificate-coverage witness and labelled detail come from the
  same code path every shipped grammar uses.

The one design subtlety worth calling out: a *scratch* grammar's entry-rule name changes every time
you overwrite the body. Every generated parser carries its canonical entry as `GRAMMAR_ENTRY_RULE`
(beside `GRAMMAR_NAME` and `GRAMMAR_PROFILES`), and the registry's template dispatches through the
artifact's own `parse_full()` — which begins at that entry and runs the fused bare-parse graph — for
every grammar, so the registration is **stable across arbitrary probe grammars**: the registry never
types the probe grammar's entry-rule name. An explicit `--entry-rule RULE` routes through
`parse_full_from(RULE)`, so you can inspect a non-entry rule (for example a shadowed alternative) in
isolation — on the protocol graph, which the generator pins for every entry-relative parse
(`ENGINE-UNIVERSAL-SERVICES.116` records the two days on which the template used that path for the
canonical entry too).

### Why this is trustworthy — "by construction"

The scratch slot **is** the shipped parser generator plus the shipped runtime, driven exactly the way
every registered grammar is driven. There is no second parsing implementation to keep faithful, so
there is no semantic drift to worry about: return-annotation folding, `@predicate` gates, the semantic
store, `branch_policy`, lookahead, the quantifier engine, memoization, and the `furthest_position`
accounting are all the *real* ones. The only thing that could be wrong is the thin registration
plumbing, and that is pinned by an integration test
(`parser_registry.rs::scratch_slot_parses_the_blessed_fixture_to_the_known_verdict_and_ast`,
gated on `has_generated_scratch_parser`): the committed default fixture must parse its known inputs to
the known verdict and AST. Restore the default fixture (`git checkout grammars/scratch/scratch.ebnf`)
before committing if you edited it for a probe, so that oracle keeps passing.

## The compile-and-run harness

The compile-and-run harness is the second **by-construction** path. Where the scratch slot makes a
probe grammar a *registered, compiled-in* parser (and so needs a `pgen` rebuild and a
`parseability_probe` rebuild to pick up a body change), the compile-and-run harness is
**self-contained**: it takes an arbitrary `.ebnf` and an input, runs the real codegen, compiles the
emitted parser as a **throwaway crate**, runs it, and hands back a structured result — touching neither
the registry nor `pgen`. That self-containedness is exactly why it is the natural **CI oracle** for the
grammar-AST interpreter's differential-equivalence gate (`PARSE-HARNESS.5`): a gate can call it in-process
on any grammar without editing the platform.

It is exposed as a small, parser-agnostic Rust API — `pgen::parse_harness`:

```rust
use pgen::parse_harness::{compile_and_parse, CompileAndParseOptions, ParseOutcome};
use std::path::Path;

let outcome: ParseOutcome = compile_and_parse(
    Path::new("grammars/scratch/scratch.ebnf"),
    "hello, world!",
    &CompileAndParseOptions::default(),
)?;
assert!(outcome.accepted);          // full-parse verdict
// outcome.furthest_position        — deepest byte reached (the reject locus on !accepted)
// outcome.ast_json: Option<Value>  — the typed AST on accept (byte-identical to the registry's)
// outcome.error:    Option<String> — the reject message on !accepted
```

`CompileAndParseOptions` lets you parse from an alternate entry rule (`entry_rule`, routed through
`parse_full_from`), point at a specific `ast_pipeline` codegen binary or `pgen` crate dir, and reuse a
working directory across probes so the `pgen` dependency stays compiled (see *Cost & reuse* below). A
parse **rejection** is a successful `Ok(ParseOutcome { accepted: false, .. })`, not an error; the
`HarnessError` type is reserved for genuine *plumbing* failures (missing codegen binary, a
codegen/compile/run failure, unparseable probe output), each carrying the failing step + captured tool
output so it is actionable.

A request the grammar cannot answer is a setup error too, never a verdict: since 2026-12-21
(`ENGINE-UNIVERSAL-SERVICES.176`), a profile the grammar does not declare, after its `@profile_alias` map,
is refused before any reading. The probe checks the name against the generated parser's own
`GRAMMAR_PROFILES` and the harness returns `HarnessError::UnknownProfile { requested, declared }`; the
interpreter returns `InterpretError::UnknownProfile` with the same two fields, so both backends agree on the
same request. A grammar that declares no profile takes any name.

```rust
let opts = CompileAndParseOptions { requested_profile: Some("unknown".into()), ..Default::default() };
match compile_and_parse(Path::new("profiles.ebnf"), "b", &opts) {
    // profiles.ebnf declares @profiles: ["modern"] and no profile named or aliased "unknown"
    Err(HarnessError::UnknownProfile { requested, declared }) => {
        assert_eq!((requested.as_str(), declared), ("unknown", vec!["modern".to_string()]));
    }
    other => panic!("{other:?}"),
}
```

The input is a string, and both backends read it as given. The harness writes it to a file for its probe
program, and since 2026-12-21 (`ENGINE-UNIVERSAL-SERVICES.185`, reported by GRAMORPH) the probe reads that file
back exactly. Before, it read it through PGEN's source-file reader, which strips one leading byte order mark, so
`"\u{feff}a"` was accepted by `compile_and_parse` and refused by the interpreter for a grammar `document := "a"`.
Decoding a file (the mark, UTF-16, ISO 8859-1, `@source_encoding`) is the work of the programs that read files,
such as `ast_pipeline --interpret-parse` and `parseability_probe`; a caller of the harness passes text it has
decoded.

```rust
let opts = CompileAndParseOptions::default();
// document.ebnf: `@entry: true` then `document := "a"`
assert!(!compile_and_parse(Path::new("document.ebnf"), "\u{feff}a", &opts)?.accepted); // the mark is input
assert!(compile_and_parse(Path::new("document.ebnf"), "a", &opts)?.accepted);
```

A text nested deeper than a backend can follow gets **no verdict**, neither an acceptance nor a rejection: since
2026-12-22 (`ENGINE-UNIVERSAL-SERVICES.177`, asked for by GRAMORPH) each backend says so with an error of its own.

- **The generated parser** stops where its parse stack runs out (`.164`). The harness returns
  `HarnessError::Resource { kind: ResourceKind::Depth, position, limit, stack_bytes }`: `position` is the byte where
  the stack ran out, `limit` the parser frames live then (a generated parser has no depth setting, only its stack),
  `stack_bytes` the stack the probe parsed on. The probe parses on the stack every host gives its parser:
  `PGEN_PARSE_STACK_BYTES`, by default the host's memory divided by 64 and at least 96 MiB. Before `.177` it parsed on
  `main`'s own stack, where a deep text could end the process instead.
- **The interpreter** stops at 2000 nested rule entries (`INTERPRETER_DEPTH_LIMIT`, not configurable) and returns
  `InterpretError::Resource { kind: ResourceKind::Depth, position, limit }`: `position` is the byte where the ceiling
  was first met, `limit` is 2000. A cycle no longer costs depth: a rule entered again at the byte where it is already
  open is refused there, by the check the generated parser makes (`check_cycle_id`), so the ceiling means only that
  the text is too deep. The interpreter recurses on Rust's stack, about 18 KB a rule entry in a debug build, so since
  `.187` its readings run where the stack suffices: on the calling thread when it has `INTERPRETER_STACK_BYTES`
  (128 MiB) left, otherwise on a dedicated parse stack of at least that size. A caller on `main` or in a test thread
  gets the verdict or `Resource`; before, its process ended at 114 levels of the text below on a 2 MiB stack.
- **Nothing is kept after a stop.** If the bound is met anywhere in a reading, the whole reading has no verdict, under
  either kind of choice. Under ordered choice an alternative cut by the bound could have matched, so a later
  alternative's success would give another tree than an unbounded reading.

The two bounds differ, so one text can be no verdict on one backend and a verdict on the other. A comparison of the
two backends counts a resource stop apart, never as a disagreement. On GRAMORPH's grammar:

```rust
// nested.ebnf: `@entry: true` then `nested := "(" nested ")" | "x"`
let deep = format!("{}x{}", "(".repeat(2200), ")".repeat(2200));
match interpret_parse(Path::new("nested.ebnf"), &deep, &InterpretOptions::default()) {
    // the 2001st entry of `nested`, at byte 2000
    Err(InterpretError::Resource { kind: ResourceKind::Depth, position, limit }) => assert_eq!((position, limit), (2000, 2000)),
    other => panic!("{other:?}"),
}
// the generated parser's stack follows 2200 levels
assert!(compile_and_parse(Path::new("nested.ebnf"), &deep, &CompileAndParseOptions::default())?.accepted);
```

A tree comes back whole whatever its depth, and it can be freed on any stack (since 2026-12-22,
`ENGINE-UNIVERSAL-SERVICES.186`). The tree of a nested text is as deep as the text: five JSON levels for each level
of `nested`, so 2200 levels give a tree 11,003 deep. `serde_json` frees a value recursively, and a 2 MiB stack frees
the tree of 509 levels of `nested` and no more (debug build); `ParseOutcome` therefore frees its own tree without
recursion. **A field cannot be moved out of an outcome** (since `.186`, a change that breaks a caller which did):
`outcome.ast_json` by value, or `interpret_parse(…)?.ast_json`, fails with E0509. Take the field with `take()`, on a
local or on the returned value (`interpret_parse(…)?.ast_json.take()`), or borrow it with `as_ref()`; reading
`accepted` and `furthest_position` is unchanged, and `take()` compiles on earlier releases too. Free a deep tree with
`free_tree`; a shallow one may simply be dropped:

```rust
use pgen::parse_harness::free_tree;
let mut outcome = compile_and_parse(Path::new("nested.ebnf"), &deep, &CompileAndParseOptions::default())?;
let tree = outcome.ast_json.take().expect("an accepted text has a tree");
// … read `tree` …
free_tree(tree); // dropping it as a `serde_json::Value` would recurse 11,003 levels
```

### Driving rule methods on one parser: `compile_and_drive`

`compile_and_parse` runs one parse from an entry rule. A second entry point of the same harness,
`compile_and_drive` (`ENGINE-UNIVERSAL-SERVICES.121` L5), runs a *script* instead: calls made in order on **one**
parser, the way a consumer that enters a grammar rule by rule makes them. A call is a rule method called directly
(`DrivenEntry::direct`), a rule method under the parser's rollback (`DrivenEntry::speculative`), or a whole parse
(`DrivenEntry::whole_parse()` for `parse_full()`, `DrivenEntry::whole_parse_from(rule)` for `parse_full_from`). After
each call it reads the parser and returns what the call left:

```rust
use pgen::parse_harness::{compile_and_drive, CompileAndParseOptions, DriveScript, DrivenEntry};

let script = DriveScript {
    entries: vec![
        DrivenEntry::direct("group"),       // parser.parse_group()
        DrivenEntry::speculative("open"),   // parser.speculate(|p| p.parse_open())
    ],
    coverage: false,   // true: call enable_coverage() first
    bare: false,       // true: call enter_bare_parse() first (the fused twin, where the parser has one)
};
let outcomes = compile_and_drive(grammar_path, "(ab", &script, &CompileAndParseOptions::default())?;
```

Each `DrivenEntryOutcome` holds, for one call:

| field | what it is |
|---|---|
| `span` | the matched node's bytes, or `None` when the rule method failed |
| `error` | the failure's message, or `None` |
| `cursor_before`, `cursor_after` | the parser's cursor (`position()`) around the call |
| `facts` | how many facts the parser's semantic store holds after the call |
| `covered` | the rules the parser's coverage counts after the call, sorted (empty with coverage off) |
| `furthest_position` | the deepest byte any attempt has reached so far |

A rule method that fails is not a harness error: its outcome is what the entry point exists to read. This is the
instrument behind the residue table in *Embedding and Downstream Integration § Driving A Generated Parser Rule By
Rule*.

The suite built on it, `parse_harness_driven_entry_suite`, drives three small grammars (one shaped after a regex
group, one after a VHDL entity header, one whose declaration emits a semantic fact) three ways each, under three
set-ups of the parser. For every reading it prints one line:

```text
DRIVEN-ENTRY: driven_fact_then_failure [coverage] direct failure left cursor=7 facts=1 covered=["decl", "pair", "word"], the next rule read None; speculative failure left cursor=0 facts=0 covered=[], the next rule read Some((0, 7))
```

The first half of the line is the suite's *control*: it shows that the instrument sees a residue where there is one.
A reading that could not show a residue could not show its removal either. The second half is the property under
test.

The suite's second test holds *one parser, one whole parse* (`ENGINE-UNIVERSAL-SERVICES.126`) on the same grammars:
two whole parses in a row on one parser, in the three orders of `parse_full` and `parse_full_from`, on a text the
grammar accepts and on one it refuses. It prints one `PARSER-REUSE:` line per pair and fails unless the second parse
is refused by name and leaves the cursor, the facts, the coverage and `furthest_position` as the first left them.

### How it works (the plumbing)

The harness adds nothing to the trusted surface beyond this five-step plumbing:

1. **Codegen — the real thing.** It shells the shipped `ast_pipeline` binary once, reading the `.ebnf`
   directly (`ast_pipeline foo.ebnf --generate-parser --eliminate-left-recursion -o …`). This is
   **exactly** the shipped `RUST_GENERATOR` recipe — the only difference from `make focus_<grammar>`
   is the embedded diagnostic output-path label, which never appears in the typed AST. Until
   `CI-PARITY-GATE-ROT.31` the recipe additionally carried `--debug --trace`, and the harness omitted
   them as *logging* flags verified not to change a byte; the recipe has since dropped them too, so
   the two commands are now the same command. The binary must carry
   `--features ebnf_dual_run` to read a `.ebnf` directly; the standard tree's `target/debug/ast_pipeline`
   does. **Feature-surface tripwire (`PARSE-HARNESS.10`).** Because routine builds (`make focus_*`, an
   ad-hoc census-CLI build) legitimately produce a `--features generated_parsers`-only `ast_pipeline` at
   the *same path* — silently overwriting the dual-feature binary — the harness probes the binary
   *before* any codegen: `ast_pipeline --report-feature-surface` is a feature-independent flag (handled
   before the CLI parser, so it needs no input file) printing
   `AST-PIPELINE-FEATURE-SURFACE: ebnf_dual_run=<bool> generated_parsers=<bool>`. A binary whose surface
   lacks `ebnf_dual_run` — or that cannot answer the probe at all (a pre-tripwire vintage) — is refused
   up front with `HarnessError::StaleTool`, whose message carries the exact dual-feature rebuild
   command. This converts the historical "stale single-feature binary" trap (three recorded battery
   failures with a generic codegen error) into an immediate, actionable refusal. The probe runs on
   every call (no caching), so a *mid-run* overwrite is caught on the next probe.
2. **Discover the struct name.** It greps the emitted source for its single
   `pub struct <Name>Parser<'input>` (exactly one per generated file — verified across every shipped
   grammar), so it never has to re-derive the codegen's grammar-name → struct-name mapping.
3. **Synthesize a throwaway crate.** A tiny `Cargo.toml` (path-dependency on `pgen`; deps `rustc-hash`,
   `regex`, `serde_json`) and a generated `main.rs` that `include!`s the emitted parser, constructs
   `<Name>Parser::new(input, NoOpLogger)`, calls `parse_full()` / `parse_full_from(entry)`, and prints a
   sentinel-fenced JSON result.
4. **Compile it — isolated.** `cargo build` runs with an isolated `CARGO_TARGET_DIR`, so the nested
   build never contends on an outer `cargo test`'s `pgen` target lock.
5. **Marshal the result back.** The harness runs the probe binary on the input (passed via a file, so
   arbitrary bytes survive), reads the JSON between the sentinels, and returns the `ParseOutcome`.

### The load-bearing fact: a generated parser compiles *outside* `pgen`

The design hinges on one non-obvious question. A generated parser's source hard-codes
`use crate::ast_pipeline::{…}`. *Inside* `pgen` that resolves against the whole crate — including
`pub(crate)` items an external crate cannot see — so it was not obvious a generated parser could compile
in a *throwaway external* crate at all. A static audit settles it: every `generated/*_parser.rs` reaches
**only** `crate::ast_pipeline::*` (22 distinct symbols, **all `pub`**) plus the externs `regex`,
`rustc_hash`, `serde_json`. So the throwaway needs just one shim — `use pgen::ast_pipeline;` at its crate
root, which makes the generated file's `crate::ast_pipeline::…` paths resolve to `pgen`'s module — and it
compiles. And because `ParseNode` derives `serde::Serialize`, the throwaway serializes the **same** typed
AST the registry's `parse_node_to_json` (`serde_json::to_value(node)`) does — so the harness's AST is
byte-identical to the shipped parser's, which the integration test asserts directly against the `json`
registry.

### Why this is trustworthy — "by construction"

Like the scratch slot, the compile-and-run harness **is** the shipped parser generator plus the shipped
runtime — it just compiles the result in a throwaway crate instead of the platform. There is no second
parsing implementation, so no semantic drift: the runtime that runs is the *real* one. The only thing
that could be wrong is the plumbing, and that is pinned by an integration test
(`parse_harness.rs::compile_and_run_harness_reproduces_json_registry_verdict_and_ast`, gated on
`has_generated_json_parser`): the harness must reproduce the `json` registry's accept/reject verdict and
its **byte-identical** typed AST on the same inputs.

### Cost & reuse

The dominant cost is the throwaway crate's **first** `cargo build`, which compiles the `pgen` lib as a
dependency (cold: seconds→a couple of minutes). Reuse the same `CompileAndParseOptions::workdir` across
probes and only the tiny probe bin recompiles — `pgen` stays cached in the isolated target dir — so a
batch driver (the `PARSE-HARNESS.5` equivalence gate) pays the `pgen` compile once.

## The grammar-AST interpreter

The interpreter is the third approach — and the only one that is **not** authoritative by construction.
Where the scratch slot and the compile-and-run harness *are* the shipped pipeline (they run the real
codegen + runtime), the interpreter is a genuine **second parsing implementation**: it parses an input
against an arbitrary grammar **in-process, with no codegen and no compile**, by *dynamically
dispatching* over the normalized generation-input AST (the same `ASTNode` IR `--dump-gen-ast` emits and
that codegen consumes) instead of running generated match-arms. It is the fast, in-process capability
the director named — the tool for a daily grammar-authoring probe or a linter-soundness question, once
trusted.

It is exposed alongside the compile-and-run harness, returning the **same** `ParseOutcome` (so the two
are directly diffable — that diff is the equivalence gate):

```rust
use pgen::parse_harness_interpreter::{interpret_parse, InterpretOptions};
use std::path::Path;

let outcome = interpret_parse(
    Path::new("grammars/json.ebnf"),
    r#"{"a": [1, true, null]}"#,
    &InterpretOptions::default(),   // .entry_rule = Some("rule") to start from an alternate symbol
)?;
assert!(outcome.accepted);
// outcome.furthest_position — the deepest byte reached (the reject locus on !accepted)
// outcome.ast_json          — the typed AST on accept, byte-identical to the generated parser's
```

There is also a feature-independent core, `interpret_parse_gen_ast`, that takes an already-normalized
gen-AST (the triple `grammar_tree` / `rule_order` / `annotations` that codegen consumes) — the entry
point the `PARSE-HARNESS.5` differential-equivalence gate drives.

#### From a shell: `ast_pipeline --interpret-parse`

The same interpreter is reachable as a one-command CLI, which is how you ask "does this arbitrary
grammar accept this input?" without writing a Rust test or paying the scratch slot's regeneration:

```bash
printf "t'(n)" > rust/target/in.txt
ast_pipeline my_grammar.ebnf --interpret-parse rust/target/in.txt
# INTERPRET-PARSE: grammar='my_grammar' entry='scratch' profile='<unspecified>' \
#     input_bytes=5 accepted=true furthest_position=5
```

It exits **0 on accept, 1 on reject**, prints the verdict line on stdout in both cases, exits **2** with no
verdict line when the request is refused before any reading (since 2026-12-21, `ENGINE-UNIVERSAL-SERVICES.176`: a
`--grammar-profile` the grammar does not declare, *"Error: Grammar 'profiles': profile 'unknown' is not
declared by this grammar, which declares extended, stable"*), exits **3** with no verdict line when the reading
met the interpreter's depth limit (since 2026-12-22, `ENGINE-UNIVERSAL-SERVICES.177`: the text is neither accepted
nor rejected, see above), and takes
`--interpret-entry-rule <RULE>` to start from a mid-grammar symbol (the fastest way to isolate which
rule in a chain is failing) and `--interpret-parse-ast-json <FILE>` for the typed AST.

⛔ **Its authority is the interpreter's — by verification.** On a grammar whose `--lint-grammar` reports
`left_recursion_unhandled > 0`, the two implementations were measured returning **opposite verdicts**
until 2026-12-22: the generated parsers block on `check_cycle_id`, and the interpreter had no cycle
guard, only a depth ceiling. Since `ENGINE-UNIVERSAL-SERVICES.177` the interpreter makes the same check,
and the two banks that measured the divergence agree on every row on both oracles (20 of 20 and 26 of
26). The sweep of the shipped grammars' surviving cycles (`ENGINE-UNIVERSAL-SERVICES.14`) is still
owed; until it closes, cross-check such a grammar against the compile-and-run harness or the scratch
slot before quoting a verdict.

### Why it is trustworthy — "by verification" (the hard case)

Because the interpreter is a second implementation, its trust must be *earned*, not assumed. Two design
legs make it so:

1. **A minimized trusted surface (the shared core).** A generated parser is ~9 000 lines per grammar,
   but its *combinator control-flow is fully inlined per-rule as codegen templates* — there is no shared
   runtime function for it — while the *semantic + type layer* survives as callable runtime. So the
   interpreter **reuses verbatim** the shipped `ParseNode` / `ParseContent` types (so the AST it
   serializes is byte-identical), the quantifier-bounds decoder, the semantic-runtime checkpoint /
   rollback that speculation needs, and the gen-AST IR + loader; and it **re-expresses** only the small,
   parser-agnostic lexical/speculation primitives (`match_string`, `match_regex`, the layout consumers,
   `try_parse` — mirrored byte-for-byte from a generated parser's emitted code), plus the combinator
   dispatch (the ordered-choice tournament + `branch_policy`, sequence, the quantifier loop, lookahead),
   the return-annotation fold, and the SC-08 **value-constraint atom guards** (`@enum` / `@regex` /
   `@range` / `@len` — enforced right after each guarded atom match with byte-identical check order,
   message strings, and backtrackability, resolved through the *same shared registry function* codegen
   compiles the emitted guards from). The residual divergence surface is therefore just that thin
   dispatch layer.
2. **Differential equivalence (the certifying oracle).** The residual is checked against the
   authoritative generated parser, byte-for-byte. The interpreter's tests assert it is **byte-identical
   to the registered `json` parser** (verdict + typed AST, across accept and reject inputs — exercising
   multi-branch ordered choice, sequence, regex tokens, rule-reference recursion, the object/array/spread
   return-annotation fold, and layout) **and to the compile-and-run harness on synthetic per-combinator
   grammars** (the A2.3 fixed-terminal-prefix shape, `*` / `+` repetition, optional `?`, and `&` / `!`
   lookahead) — verdict, `furthest_position`, and typed AST all identical. That synthetic-grammar diff is
   a *mini* version of the `PARSE-HARNESS.5` gate, whose oracle is the compile-and-run harness above.

### One subtlety worth calling out: interning to `'static`

The shipped `ParseNode.rule_name` (and a quantifier node's label) is a `&'static str` — a compile-time
literal in a generated parser. An interpreter over an *arbitrary* grammar has runtime `String`
rule-names, so to reuse the exact `ParseNode` type (and thus produce a byte-identical serialized AST) it
**interns** the finite set of grammar-derived strings — rule names, the handful of quantifier labels,
the annotation literals — leaking each distinct string to `&'static str` at most once, ever. For a
probe/gate tool that bounded, one-time-per-string leak is deliberate and the price of type-level
byte-identity.

### Honest bounds (the interpreter)

This is the interpreter **core**. It is byte-identical to the generated parser on the **structural +
return-annotation** surface — ordered choice under the default `longest_match` policy, sequence, the
quantifier forms, lookahead, terminals / regex-tokens / layout, rule references, and the full
return-annotation fold — plus the accept/reject **verdict** and `furthest_position`, proven on the smoke
set. Deferred to `PARSE-HARNESS.5`/`.6` (threaded here so they extend without restructuring, but not in
the `.4` smoke set): the **semantic-directive orchestration** that *gates parse outcomes* on the store
(`@predicate` gates, `@emit_fact`/scope effects), the non-default `branch_policy` / per-branch
`@priority` paths, packrat **memoization** (a transparent cache — AST-invariant — added where the full
corpus needs it), and the full-corpus, all-registered-grammars byte-identity. As with every claim on
this platform, the honest statement is *divergence-free over the tested corpus with a shared core* — not
a formal all-inputs proof.

⛔ **The relational directives are not evaluated** (measured 2026-12-22, `ENGINE-UNIVERSAL-SERVICES.192`). The
interpreter reads `@constraint`, `@requires` and `@implies` and applies none of them. Under
`@constraint: "$1 != $3"` above `pair = ident ":" ident`, the interpreter accepts `AA:AA`, and the generated parser
refuses it (both measured 2026-12-22 by `docs/tasks/artifacts/annotation_contract/both_backends.py`; `AA:BB` is
accepted by both). Under `"$1 != $2"` the two agree and accept both texts, because `$2` is the colon. Until `.192`
lands, read a relational constraint's verdict from the generated parser, except for one shape it refuses wrongly: a
path into a sub-rule's template, such as `lhs.id` where `lhs := … -> {id: $2}` (`ENGINE-UNIVERSAL-SERVICES.196`).

⛔ **One shape was a MEASURED exception, and its cause is gone: an un-eliminated left-recursive
cycle.** A generated parser breaks such a cycle with `check_cycle_id`, whose verdict names one
blocking frame; until 2026-12-22 the interpreter had no cycle guard and reached the same situations
through its depth ceiling. On a six-rule indirect-left-recursive synthetic the two returned
**opposite verdicts on two of five inputs, in both directions** (`ENGINE-UNIVERSAL-SERVICES.13`
slice 3, artifacts under `docs/tasks/artifacts/engine_universal_services/indirect_lr/`). Since
`ENGINE-UNIVERSAL-SERVICES.177` the interpreter refuses a rule entered again at a byte where a live
frame of the same rule began at or after it, and keeps out of its memo any failure that refusal
touched, as the generated parser does; on both oracles the synthetic agrees on every row, verdict and
byte, and the `guard_parses` bank on every verdict. A text past the interpreter's 2000 entries is no verdict (see
*No verdict* above), never a rejection. Until `ENGINE-UNIVERSAL-SERVICES.14`'s sweep of the shipped
grammars' surviving cycles closes, cross-check the interpreter's verdict on a grammar whose
`--lint-grammar` reports `left_recursion_unhandled > 0` against the compile-and-run harness or the
scratch slot.

## The differential-equivalence gate

The interpreter is a *second* parsing implementation, so its trust is **earned, not assumed**. The
mechanism that earns it is the **differential-equivalence gate** (`PARSE-HARNESS.5`, module
`rust/src/parse_harness_equivalence.rs`, run via `make -C rust parse_harness_equivalence_gate`): for each
registered grammar it runs **both** the interpreter (approach 1) and the shipped **generated parser** over
one deterministic corpus and asserts they agree **byte for byte** — same accept/reject verdict and, on
accept, the **byte-identical typed AST**. Any divergence names the grammar, the exact input, and where the
two serialized ASTs first differ.

**The corpus is the grammar's own strongest in-tree oracle of valid inputs:** its **stimuli generator**,
seeded at the standard `0` / `7` / `42`, over a bounded depth ladder, plus first-half **truncation probes**
for reject-path parity. Crucially, the interpreter and the stimuli generator consume the *identical*
normalized gen-AST that codegen consumed to build the generated parser — so all three implementations are
driven from one source of truth. Two robustness details make the gate trustworthy and non-flaky:

- **Bounded generation.** Corpus generation uses the same deterministic step budget the certificate-coverage
  pass uses (`generate_many_bounded`), so a super-linear grammar cannot hang the gate — the cutoff is
  machine-independent, so a seeded run yields the same corpus every time.
- **Large-stack workers.** The differential runs on a 512 MiB-stack worker thread, because recursive-descent
  parsing (both implementations) can nest deeply on a pathologically-nested sample and would otherwise
  overflow the small default stack and *abort the process* before the interpreter's logical depth guard
  fires (the "bound the *real* stack, not just the logical depth" discipline).

### The honest three-way classification (no silent caps)

The interpreter is not yet byte-identical on *every* registered grammar, and the gate says so honestly
rather than quietly testing only the easy ones. Every registered grammar is classified **exactly once**
(a completeness test enforces this, so a newly-added grammar cannot be silently unmeasured):

| Class | Grammars | Gate behaviour |
|---|---|---|
| **CERTIFIED** | `json`, `semantic_annotation`, `rtl_frontend`, `vhdl`, `systemverilog` (sv_2017), `scratch`, `regex`, `systemverilog_preprocessor`, `ebnf`, `return_annotation`, `rtl_const_expr` | must stay byte-identical — a regression **fails** the gate |
| **DEFERRED** | *(empty)* | the ratchet stays wired for a future newly-registered divergent grammar; every grammar deferred so far has been **promoted** (`.5.1`–`.5.5`) |
| **EXCLUDED** | `builtin_return_annotation`, `builtin_semantic_annotation` | out of scope *by construction* — their registry oracle is not a codegen parser of their own grammar (one aliases the `return_annotation` parser; the other uses a hand-rolled bootstrap parser), so the differential's premise does not hold |

`regex` and `systemverilog_preprocessor` were **promoted** from DEFERRED to CERTIFIED by `PARSE-HARNESS.5.1`
(session #42) — see *Four fidelity dimensions the interpreter mirrors* below for the four interpreter gaps
that were root-caused and closed. The promotion ratchet did its job: fixing `regex` also made
`systemverilog_preprocessor` byte-identical, the gate **failed** demanding the promotion, and it was
promoted the same commit (progress is never lost silently). `ebnf` was promoted by `PARSE-HARNESS.5.2`
(session #43) — see *Comment layout is grammar-specific* below. `return_annotation` was promoted by
`PARSE-HARNESS.5.3` (session #44) — see *Canonical serialization of the LR-chain blob* below. `rtl_const_expr`
was promoted by `PARSE-HARNESS.5.5` (session #45) — see *A curated corpus for un-generatable grammars* below —
which emptied the DEFERRED list: all 11 differentiable registered grammars are now CERTIFIED byte-identical.

### A curated corpus for un-generatable grammars (`PARSE-HARNESS.5.5`)

The gate's corpus is normally the grammar's own **stimuli generator** at fixed seeds over a bounded depth
ladder (`[6, 12, 18]`). That works for almost every grammar — but `rtl_const_expr` is a pathological case
for *unbiased* generation. Its expression core is a **~16-level precedence cascade**
(`rtl_const_expr → conditional_expr → logical_or_expr → … → multiplicative_expr → unary_expr → primary_expr
→ literal → decimal_integer`), where each level has the shape `X := Y (op Y)*`. Two things follow, both
tool-established via the CLI generation sweep (`ast_pipeline grammars/rtl_const_expr.ebnf --generate-stimuli
--max-depth D`):

- the generator needs `max_depth ≳ 30` **just to reach a leaf** — at depths 6–28 it fails outright
  (`Stimuli generation depth exceeded max_depth=N while expanding 'multiplicative_expr'`), so the gate's
  shallow ladder yields **zero** samples; and
- once it *does* have that depth, the ten `(op Y)*` quantifier levels each re-descend the whole chain, so
  generation is **super-linear**: the only working window is a razor-thin band around depth 32 (which emits
  giant, thousands-of-character expressions), and depths ≥ 40 **hang**.

So the stimuli generator cannot supply this grammar a usable differential corpus. The fix is a general,
parser-agnostic **curated-input corpus** (`CURATED_CORPUS`, keyed by grammar name alongside the
CERTIFIED/DEFERRED/EXCLUDED lists): a small, construct-complete, hand-authored set of *inputs* covering both
literal kinds, plain/dotted/package-qualified identifiers, all four unary ops, every binary op at each of the
ten precedence levels, multi-term chains, mixed precedence, ternaries (flat and nested), parentheses,
whitespace variety, and near-miss rejects. Crucially these are **inputs only** — the differential still
compares the interpreter against the *authoritative generated parser*, which supplies the verdict and typed
AST, so a curated input carries **no expected-output "mirror" risk**; it merely gives the differential
something to compare. Over that corpus the interpreter is byte-identical to the generated parser (151 samples,
zero divergence), confirming the leaf's thesis: `rtl_const_expr` was a **corpus** gap, not an interpreter
divergence. (Note: the same narrow depth-32 window is why `rtl_const_expr`'s certificate-coverage gate is
tuned to `--max-depth 32` with a step budget — where it fully certifies 48/48 rules, `UNKNOWN=0`.)

### Canonical serialization of the LR-chain blob (`PARSE-HARNESS.5.3`)

> ⚠️ **Superseded in one respect by `ENGINE-UNIVERSAL-SERVICES.8`** — read this section as the
> history of a *determinism* fix, which still holds. What changed is where the blob lives: the chain
> record is no longer a value in the emitted AST at all. The engine now **folds** it back through the
> author's annotations at AST construction (`ast_pipeline::lr_chain_fold`, one implementation shared
> by both codegen graphs and the interpreter), so an LR-eliminated rule returns the declared shape and
> the `wrapper_specs` string is a codegen-side table parsed once per process instead of a field of
> every chain value. The canonical key-sorted serialization below is still what makes that table
> byte-deterministic across codegen runs and the interpreter — the two consumers simply changed.
> See *The Annotation System → Left recursion is folded back into your shape*.

When PGEN eliminates left-recursion from a rule (for example `return_annotation`'s
`property_access_expression := accessor_base '.' identifier` and its array-access sibling), it rewrites the
rule into a base + suffix pair and attaches a synthetic `_pgen_lr_chain` value that carries a **`wrapper_specs`**
field — a JSON string holding, per alternative, the original rule's return-annotation *template*. That blob is
purely internal plumbing: it is only ever deserialized back to replay the rule's annotation over the folded
chain. Its **key order is semantically irrelevant**.

The template is a `UnifiedReturnAST::Object` whose properties were stored in a standard hash map, and the blob
is produced by serializing that map. A hash map iterates in a per-instance, non-deterministic order, which
caused two independent serializations to disagree byte-for-byte: the code generator **froze one arbitrary
order** into the generated parser as a string literal, while the interpreter **re-serialized a fresh order**
(itself varying run-to-run, and even sample-to-sample within one run) each time it loaded the grammar. Both
were "correct" — same content, different key order — but the differential-equivalence gate compares the typed
AST *byte-for-byte*, so the interpreter diverged from the generated parser on exactly the dotted/array
LR-eliminated shapes (`$1.S15`, `$1[$1*]`).

The fix canonicalizes the serialization at its single source of truth: the object's properties are now emitted
with **sorted keys** everywhere the type is serialized — the gen-AST blob, the generator's frozen literal, and
the interpreter's in-process re-serialization all agree. This is a shared, parser-agnostic primitive (it lives
on the `UnifiedReturnAST` type, used by every grammar), and it additionally removes a latent
non-determinism in the code generator itself: two `--generate-parser` runs now produce a **byte-identical**
`wrapper_specs` blob, where before they could freeze different (behaviorally-equivalent) orders. The only two
grammars whose LR-eliminated rules carry object-shaped templates — `return_annotation` and `semantic_annotation`
— were regenerated; both are byte-identical in the gate.

### Comment layout is grammar-specific (`PARSE-HARNESS.5.2`)

**Today (`ENGINE-UNIVERSAL-SERVICES.161`, 2026-12-16):** a grammar declares its comments with
[`@comments`](annotation-system.md#grammar-level-comments-comments-engine-universal-services161), the generated parser holds that
table, and the interpreter compiles the same one from the same line. Neither knows a comment mark of its own. A gate test pins
the declared table of every registered grammar.

**Before that**, the engine offered three comment conventions to every language — `#`-to-end-of-line, `//`-to-end-of-line, and
`/* … */` block comments — which the generated parser skipped as **layout** (trivia) between tokens.
But a grammar could also define a *real token* that begins with one of those introducers: SystemVerilog's `#`
(delays / parameter lists), VHDL's `#` (based-literal delimiters), or — the case that motivated this leaf —
the EBNF grammar's own `block_comment := "/*" block_comment_content "*/"`, which makes `"/*"` a genuine
grammar token, not trivia.

When that happens, skipping the introducer as layout would **steal** the token, so codegen **suppresses that
comment arm** for that grammar (a per-introducer static decision, GRAMMAR-WELLFORMED.H.11.5). The result is
grammar-specific: `json` skips all three; `regex`/`vhdl`/`systemverilog`/`rtl_frontend` do **not** skip `#`;
`semantic_annotation` skips only `#`; and **`ebnf` does not skip `/* … */`** — so the generated ebnf parser
*rejects* a comment-only input like `/**/` (it must be matched structurally, and the top-level rule requires
real grammar content).

The interpreter had been skipping **all three** introducers unconditionally, so it *accepted* `/**/` where
the generated ebnf parser rejected it. The fix makes the interpreter consult **codegen's own suppression
predicate** — the exact function the code generator uses to decide which arms to emit — so the interpreter's
two layout skippers gate each comment arm identically to the generated parser, for **every** grammar. Because
the interpreter now computes the same decision from the same source of truth, it can never drift: a change to
codegen's rule is automatically reflected, and a dedicated gate test pinned the per-grammar `(#, //, /*)` matrix
against the shipped parsers. This is the same discipline as the `.5.1` fidelity work — mirror the generator
expression-for-expression, keyed on a grammar *property*, never on a grammar name in the interpreter's logic.

Notably, the CERTIFIED set includes the **store-using** SystemVerilog / VHDL / rtl_frontend — the
interpreter is byte-identical to their generated parsers over this corpus even though it does not yet fully
orchestrate store-gated *parse outcomes*. That is an honest **corpus-scoped** certification (byte-identical
over this deterministic corpus), not an all-inputs proof; the deeper store-gated-outcome constructs and a
combinator-complete corpus are the job of the `.6` combinator+semantic suite and the `.7` fuzz lane.

### Four fidelity dimensions the interpreter mirrors (`PARSE-HARNESS.5.1`)

Certifying `regex` — a whitespace-sensitive, built-in-using, transform-carrying, profile-gated grammar —
forced the interpreter to reproduce four codegen decisions it had previously glossed over. Each is a
**general** primitive (keyed on a grammar capability, never a grammar name in the interpreter's own logic)
that mirrors the shipped code-generator expression-for-expression, so it improves fidelity for *every*
grammar with that shape — not just regex:

- **Whitespace-sensitivity (a per-grammar layout policy).** Most grammars skip inter-token layout; a few
  (`regex`, `systemverilog_preprocessor`) are whitespace-*sensitive* and must not. Codegen encodes this as
  three boolean layout flags; the interpreter now derives the identical `LayoutPolicy` and gates its layout
  consumers on it. Without this, the interpreter skipped a literal space inside `\Q]\E* ?` and bound the
  `?` as a lazy quantifier suffix where the generated parser leaves it empty.
- **Unresolved-reference built-ins.** A grammar may reference a rule that has no definition because it is a
  codegen-native matcher (`builtin_any_char`, `builtin_ascii_char`, `builtin_unicode_<CATEGORY>`; until `.159` also `true`/`false`, a semantic-annotation
  hook). The interpreter now resolves those references to the same native matchers instead of erroring —
  which is what lets `regex`'s `unicode_char = !builtin_ascii_char builtin_any_char` match non-ASCII input.
- **`@transform` span coercion + a post-parse contract.** A `@transform` annotation coerces a matched span
  to a typed value (e.g. `digits` → the integer `12`, rendered as a JSON number, not a digit array). And
  some registered parsers layer a **post-parse semantic contract** on top of the grammar parse — `regex`
  applies PCRE2-fidelity validation (rejecting e.g. `$+`, a quantifier on an anchor, which the grammar
  accepts but PCRE2 does not). The gate applies that same registry contract to the interpreter's verdict, so
  both sides are compared at the identical "grammar-parse + registry contract" layer; the interpreter core
  stays a pure grammar-parse reproduction (parser-agnostic).
- **`@profiles` dialect gating.** A rule tagged `@profiles: [...]` is active only under a matching dialect
  profile (regex's default is the strict `pcre2` profile; SystemVerilog distinguishes `sv_2017` / `sv_2023`).
  The interpreter now threads the active profile and Backtracks a profile-gated rule at entry when the active
  profile is not allowed — mirroring the generated parser's rule-entry profile guard.

## The structural combinator suite (`PARSE-HARNESS.6.1`)

The differential-equivalence gate above proves the interpreter byte-identical to the generated parser —
but only over the constructs the *shipped* grammars happen to use. To trust the interpreter on an
**arbitrary / synthetic** grammar (the whole point of the harness — e.g. the `a | ab` linter-soundness
probe), we need equivalence **per combinator**, in isolation. That is the **structural combinator suite**
(`PARSE-HARNESS.6.1`, module `rust/src/parse_harness_combinator_suite.rs`, run via
`make -C rust parse_harness_combinator_gate`).

It is a table of **small isolating grammars**, one per structural combinator the interpreter dispatches.
For every `(grammar, input)` pair it runs **both** the interpreter and the **compile-and-run oracle**
(approach 2 — the real codegen + runtime, authoritative *by construction*; the registry oracle the `.5`
gate uses does not apply because these grammars are synthetic and never registered) and asserts they agree
**byte for byte**: the accept/reject verdict, `furthest_position` on reject, and the typed AST on accept.
Because the corpus is a *fixed curated input set* (not the seeded stimuli generator), the differential is
`synthetic grammar × curated input` with no randomness — deterministic by construction.

The 40 isolating cases cover the whole structural surface:

| Combinator | Isolating grammar (essence) | What it proves |
|---|---|---|
| ordered choice — **default `longest_match`** | `start := "a" \| "a" "b"` | picks the longer alt on `"ab"` → **accept** |
| ordered choice — **explicit `longest_match`** | `@branch_policy: longest_match` + same | the explicit path matches the default |
| ordered choice — **`ordered`** | `@branch_policy: ordered` + same | picks the *first* alt on `"ab"` → leaves `"b"` → **reject** |
| ordered choice — **`priority_first`** | `@branch_policy: priority_first` + `@priority: [1,2]` | picks the higher-`@priority` alt (reorders vs source) |
| **always-succeeds** (`e? \| keyword`) | `start := opt \| kw`, `opt := "x"?` | the always-matching `opt` does *not* shadow `kw` under `longest_match` |
| **sequence + backtrack** | `start := "a" "b" \| "a" "c"` | backtrack after the shared `"a"` prefix |
| quantifier **`?`** / **`*`** / **`+`** | `item?` / `item*` / `item+` | optional / zero-or-more / one-or-more |
| quantifier **`{n}`** / **`{n,m}`** / **`{n,}`** / **`{,m}`** | `item{2}` / `item{2,3}` / `item{2,}` / `item{,2}` | the four bounded windows enforce exactly their `(min, max)` — first-class since `BOUNDED-QUANT.1` |
| quantifier **`{0,m}` behind a first-byte guard** | `start := "(" body? ")"`, `body := alt ( "\|" alt )*`, `alt := item{0,1}`, whitespace-sensitive | a counted repetition from zero may be absent, so `body` may open with `\|` and may be empty: `(\|x)` and `(\|)` **accept** in the generated parser as they do in the interpreter — since `BOUNDED-QUANT.2`. Before it the first-set analysis read the front end's spelling `0,1` as "at least one", guarded `body?` with the letter `x` alone, and the generated parser refused both |
| quantifier **zero-length guard** | `start := item*`, `item := "x"?` | a `*` over a nullable element must stop at the first empty iteration |
| lookahead **`!`** / **`&`** | `!"x" any` / `&digit rest` | zero-width negative / positive lookahead |
| **atom** — terminal / regex-token | `"hello"` / `/[0-9]+/` | exact literal / anchored pattern match; a leading U+FEFF is input, never stripped (`"\u{feff}hello"` → **reject**, `ENGINE-UNIVERSAL-SERVICES.185`) |
| **rule reference** | `start := a b` | dispatch to referenced rules |
| **left recursion** (LR-eliminated) | `expr := wrapper \| term`, `wrapper := expr "+" term` | the wrapper form is rewritten to `base (suffix)*` |
| **left recursion — folded AST** | the same form with `-> {type: "add", lhs: $1, rhs: $3}` on two distinct operators | the eliminated rule returns the **declared** left-nested AST (`ENGINE-UNIVERSAL-SERVICES.8`). ⛔ The annotation-free row above cannot see this: its AST is structural, which is why the suite was green while every LR-eliminated rule in every grammar published the eliminator's internal record. Byte-identity cannot judge it either — both sides leaked identically — so the gate asserts the **exact** value against the declaration. Measured: `left_recursion_folded_ast CLEAN samples=6 diverge=0` |
| **left recursion — direct** | `expr := expr "+" term \| term` — the self-reference written **inline in the choice**, the way every standard's Annex A writes it | the pre-pass hoists the alternative into a synthetic `expr_lr_alt1` rule and the *existing* planner eliminates it, so this agrees with the wrapper row input-for-input (`GRAMMAR-WELLFORMED.A2.5`). Before it, this shape matched no elimination pattern: the alternative reached codegen intact and the runtime cycle guard **rejected** it at the seed position, so `n` parsed and `n+n` did not — dead code that still parsed its operands |
| **left recursion — direct, multi-alternative** | `expr := expr "+" term \| expr "-" term \| term` | each directly left-recursive alternative gets its **own** wrapper keeping its **own** `$N` positions — a normalizer that hoisted only the first, or cross-wired two wrappers, cannot pass. IEEE 1800-2017 A.2.11's `select_expression` has three such alternatives and A.2.10's `sequence_expr` five |
| **left recursion — direct, folded AST** | the multi-alternative form with `-> {type: "add", lhs: $1, rhs: $3}` on each arm | ⭐ the composition the shipped SystemVerilog grammar actually needs, and the one neither row above covers: annotations written on a **directly** left-recursive alternative are *moved* onto its synthetic rule, and the author's `$1`/`$3` must still address the hoisted body's own positions. Byte-identity is blind here — both sides run the same pre-pass — so the gate asserts the **exact** left-nested value against the declaration, as `ENGINE-UNIVERSAL-SERVICES.8` does. This is the isolating twin of `select_expression`'s `-> {kind: "and", lhs: $1, rhs: $3}` |
| **left recursion — indirect, folded AST** | `prim := lit \| cast_expr`, `cast_expr := ct "'" "(" lit ")"`, `ct := kw \| prim`, each hop annotated, entered from a rule outside the cycle | an INDIRECT cycle is eliminated at generation and returns the left-nested AST its hops declare; `t'(n)'(n)'(n)` needs the cycle twice, so a fold of the first iteration alone cannot pass (`ENGINE-UNIVERSAL-SERVICES.13`) |
| **memo × runtime cycle-breaking** | `start := call \| cast`, `call := recv \| fn`, `recv := cast`, `cast := call "'" …` on `"f(x)'(x)"` | an INDIRECT cycle the LR eliminator does not rewrite, so `cast` is reached at position 0 once from *inside* the cycle (guard-blocked) and once from outside it (legal 8-byte match). A memo that files the blocked attempt under the stack-blind `(rule, position)` key replays it and the tournament never sees the longer alternative — the `SV-CORPUS-GRAD.3.12` defect, pinned |
| **layout — insensitive default** | `start := "a" "b"` (no directive) | layout is auto-skipped: `"a b"`, `" ab"`, `"ab "` all **accept** |
| **layout — `@whitespace_sensitive: true`** | same grammar + the directive | every space is literal: only `"ab"` accepts (the `regex.ebnf` policy) — since `WS-DIRECTIVE.2` |
| **layout — `{ regex_tokens: true }`** | `start := "k" /[a-z]+/` + the granular directive | only regex tokens are sensitive: `"k x"` rejects, `" kx"` / `"kx "` accept (the svpp policy) |
| **profile — unspecified is permissive** | `base \| relaxed_only` with `@profiles: ["relaxed"]` on `relaxed_only` (no directive) | with no profile requested, the gated branch is ACTIVE: `"R"` **accepts** |
| **profile — `@default_profile` gate** | same grammar + `@default_profile: strict` | an unspecified profile resolves to the declared default: `"R"` **rejects** (the `regex.ebnf`→`pcre2` policy) — since `DEFAULT-PROFILE.2` |
| **profile — `@profile_alias` resolves** | `@profile_alias: { "old": modern }` + `@profiles: ["modern"]` on `modern_only`, requesting profile `old` | the declared spelling resolves to the canonical profile: the gated branch is ACTIVE, `"R"` **accepts** (the `systemverilog.ebnf` `2017`→`sv_2017` policy) — since `PROFILE-ALIAS.2` |
| **profile — an unknown spelling is refused** | same grammar, requesting profile `unknown` | an undeclared spelling is **not coerced**: the alias map passes it through, the grammar declares no such profile, and both backends refuse the request before any reading (`UnknownProfile`, naming `unknown` and `modern`); no input is accepted, `"b"` included. Before `ENGINE-UNIVERSAL-SERVICES.176` the gated branch was silently excluded and `"R"` read as rejected. The case keeps its name, `profile_alias_unknown_passthrough` |
| **profile — `@profile_includes` reads again** | `@profile_includes: { wide: strict }` over `wide_only \| strict_only \| both`, requesting profile `wide` | a text only `strict` reads (`"s"`) is refused by the first reading and **accepted** by a second one under the included profile; `"x"`, refused by both, **rejects** — since `ENGINE-UNIVERSAL-SERVICES.149` |
| **profile — the inclusion goes one way** | same grammar, requesting profile `strict` | `strict` includes nothing: `"w"`, a text of `wide` alone, **rejects** |

The gate also asserts a **completeness** invariant (every combinator in the enumerated universe has ≥1
case, and every case name is unique — no silent gap), and folds in the load-bearing **A2.2/A2.3
discrimination proof**: on the *same* `a | ab` grammar, `longest_match` **accepts** `"ab"` while `ordered`
**rejects** it — proven on **both** the interpreter and the real generated parser, in agreement. That is
precisely the fact that makes an *unconditional* `FixedTerminalPrefix` shadowing verdict *unsound* under
PGEN's backtracking engine, and it is why the harness was built. (This evidence was consumed by
`GRAMMAR-WELLFORMED.A2.3`, 2026-07-07 — the harness's first real use: the linter's fixed-prefix verdict is
now **policy-conditional**, firing only under `@branch_policy: ordered`; see the *Grammar
well-formedness* chapter.)

### Two tool-established subtleties this suite surfaced

Building the suite exposed two behaviours worth knowing when authoring grammars — both found by the oracle,
not by guesswork:

- **Bounded quantifiers `{N}` / `{N,M}` / `{N,}` / `{,M}` were half-wired — CLOSED by `BOUNDED-QUANT.1`
  (2026-07-07).** As landed, the suite established that the EBNF *frontend* parses `item{2}` into a
  quantifier node and the shared runtime honours the bounds, but **codegen aborted** with
  `Unknown quantifier: 2` — while the *stimuli generator* happily generated strings for the same grammar
  (a generator⟷parser duality break). The root cause was a dialect split on the quantifier surface
  string: the frontend emits the brace-**stripped** raw-AST token (`["quantifier","2"]`), the canonical
  `parse_quantifier_bounds` decoder spoke only the braced spelling, and the stimuli generator bypassed it
  through a private duplicate parser that spoke brace-less. `BOUNDED-QUANT.1` taught the ONE canonical
  decoder both spellings and delegated the stimuli duplicate to it; the four `quant_bounded_*` cases in
  the table above are the per-combinator differential proof that all four bounded windows now compile,
  parse, and interpret byte-identically.
- **A counted repetition from zero was "at least one" to the first-byte guards: closed by
  `BOUNDED-QUANT.2` (2026-12-15).** The first-set analysis (`rust/src/ast_pipeline/first_set.rs`) held
  three decoders of its own that knew the braced spelling only, and the raw AST carries `0,1`. One is older
  than `.1`, which did not find it; two were written after, on its model. A rule that opens with `item{0,1}` was therefore not nullable, and an optional reference to a
  rule that opens with THAT rule was guarded by the first byte of `item` alone. The interpreter has no
  guards and read the grammar correctly, so this is the kind of defect only a differential case can
  see, and the four `quant_bounded_*` cases could not: each puts its repetition at the head of the
  entry rule, where no guard is emitted. The case `quant_bounded_from_zero_behind_a_guard` puts it
  behind one. Before the repair it read three differences on seven inputs (`()` a tree, `(|x)` and
  `(|)` a verdict). The lesson for a new case: a combinator is tested where the generator OPTIMISES
  around it, not only where it stands alone.
- **LR-elimination shifts the canonical entry.** When PGEN eliminates left recursion it **prepends**
  the synthetic `_lr_base` / `_lr_suffix` helper rules to the rule order — so `rule_order[0]` is no
  longer the semantic entry (`expr`); it becomes the base rule. (The direct form's `_lr_altN` rules
  are prepended too, but only for the duration of the pass: once the planner inlines them they are
  **retracted**, so they never reach codegen and never appear in a rule order the author can
  observe. Since 2026-12-22 their annotations are retracted with them (`ANNOTATION-CONTRACT.17`); until then
  their templates stayed, and the validator reported each as the template of a missing rule,
  `W_RET_RULE_NOT_FOUND`, 19 times on SystemVerilog.) Driving an LR-eliminated grammar therefore requires
  naming the real entry explicitly (the suite does, applying the same entry to both the interpreter and
  the oracle so the differential stays valid). In practice this is invisible: codegen **requires** an
  `@entry: true` declaration, so the positional fallback survives only in the interpreter, where a
  synthetic grammar that declares no entry can silently re-root onto a helper rule.

**Bare *direct* left recursion (`A := A x | y`) is no longer a divergence — it is certified.** It used
to be out of scope: PGEN's structural elimination matched only the wrapper form, so direct recursion fell
through to *runtime cycle-breaking* (`RecursionGuard`), where the interpreter and the generated parser
agreed on the verdict but diverged on `furthest_position`. `GRAMMAR-WELLFORMED.A2.5` removed the cause
rather than the symptom: a pre-pass normalizes the direct shape into the wrapper shape *before* planning,
so both sides now run the same eliminated grammar. The three `direct_left_recursion*` rows above are the
proof, and they run in the **gate** — verdict, `furthest_position` and typed AST byte-identical, plus an
exact-value assertion against the declaration.

## The semantic-directive orchestration suite (`PARSE-HARNESS.6.2`)

The structural suite above proves the interpreter per-combinator — but PGEN parsing is not purely
structural: a grammar can **gate parse outcomes on the semantic store** (`@predicate` in the `pre` /
`branch` / `post` phases), **populate** that store (`@emit_fact`, `@open_scope` / `@close_scope`), resolve
`$references` against the parsed content, gate a matched atom's **value** (the SC-08 constraints
`@enum` / `@regex` / `@range` / `@len`), and interact with memoization and speculative rollback. This was
the interpreter's explicitly-deferred, least-proven surface (its honest bound since `.4`). The
**semantic-directive orchestration suite** (`PARSE-HARNESS.6.2`, module
`rust/src/parse_harness_semantic_suite.rs`, run via `make -C rust parse_harness_semantic_gate`) closes it
the same way `.6.1` closed the structural half: small isolating grammars, one per orchestration construct,
each differentially verified **byte-identical** (verdict + `furthest_position` + typed AST) against the
compile-and-run oracle over fixed curated inputs — deterministic by construction, report-first, with a
completeness invariant so no construct can be silently unmeasured.

Landing the suite also landed the capability it certifies: the interpreter now runs the **full semantic
orchestration mirror**. The queries and the store itself were always the *shared runtime* (reused
verbatim: predicate evaluation, transactions, checkpoints, deltas, the scope tree); what the interpreter
mirrors from the emitted codegen templates is the orchestration *glue* — the rule-level transaction
skeleton (PRE gates → body → effects → library imports → POST gates → library exports → commit, with a
named rollback on failure), the tournament's per-branch C3-B semantic-delta capture/rollback with a
winner-only replay, branch-phase predicates, winning-branch branch-start inline actions, the `$reference`
resolver family (named / dotted / `view: raw` vs `view: shaped` / `.len`), and the **split packrat memo**
with semantic-delta replay (the transaction *wraps* the memo, so a rule's own gates and effects are
re-evaluated fresh on every memo hit; only the body is cached — and since MEMO-STORE-SOUNDNESS.2 the
memo is **taint-gated with write-epoch validation**: a body that transitively consulted the store is
cached *epoch-stamped* and replayable only while the store is unchanged, so a same-position retry
after a store change evicts the stale entry and honestly re-parses).

The 44 isolating cases (one or more per construct) cover the orchestration surface:

| Construct | Isolating grammar (essence) | What it proves |
|---|---|---|
| **post gate** (hit + miss) | `@emit_fact` at `decl`, `has_fact` post gate at `use` | declare-before-use accepts; use-of-undeclared rejects |
| **pre gate** | `has_fact` with `phase: pre` | blocks rule *entry* before the body runs |
| **inline branch gate** | `pick := @predicate{…, phase: branch} alt1 \| alt2` | an inline branch predicate is **branch-local** (gates only its own alternative) — the store flips *which* branch wins |
| **branch-local selection** | helper rules with `phase: post` gates per alternative | the store flips *which* branch wins — same verdict, different AST (the SV idiom) |
| **attribute gate** | `fact_attribute_equals` over two emit families | same-name fact with the wrong attribute still rejects |
| **negative gate** | `lacks_fact` | accept-when-absent, reject-when-present |
| **counting gate** | `fact_count_at_least(item, 2)` | the running per-kind count gates the parse |
| **number gate** | `fact_number_at_least(thing, N, numbering)`, a region whose alternatives number alike (`ENGINE-UNIVERSAL-SERVICES.135`) | `[a\|a]<1` accepts and `[a\|a]<2` rejects: two things, one number; each region is read, abandoned and replayed from its memo entry |
| **number from here** | `fact_number_from_here_at_least(thing, N, numbering)` at `phase: final` | `a>1a` accepts, `a>1` rejects; an item read first with the number 0 and again with the number 1 is not replayed from the first reading |
| **scope visibility** | `@open_scope`/`@close_scope` + `has_fact_in_current_scope` | a fact emitted inside a closed scope is invisible at the outer depth |
| **lexical visibility** | `@fact_kind: { …, visibility: lexical }` + `has_fact` / `has_fact_in_current_scope` (`ENGINE-UNIVERSAL-SERVICES.89`) | the existence family reads only the OPEN scopes for such a kind: `{let a;}use a;` and `{let a;}{use a;}` REJECT (the store-wide default would accept both), a root-level fact is visible from every depth, and the current scope is the innermost open one by identity |
| **scope identity** | `current_scope_is(class, "c")` | the open scope's kind/name is verdict-observable |
| **C3-B rollback** | a *successful but losing* branch emits | only the WINNING branch's emissions survive the tournament |
| **zero-length emit** | `maybe := "x"?` with `@emit_fact`, under `*` | a zero-length success fires its effects even though the iteration is structurally discarded |
| **raw named walk** | `$word` on rules without `->` | the recursive named-descendant walk over the raw tree |
| **positional `$N` resolution** | `name: $2`, `$2.word`, `$2[0][2]` in directive payloads | positional refs **resolve** since POSITIONAL-PAYLOAD-REFS.2 — plain, dotted (self-match on the wrapped rule), and chained-indexed (`[0]` unwrap + 0-based child) all live-covered |
| **positional hard-error parity** | `$3.word` where position 3 is the literal `"]"` | a dotted segment walking into terminal content stays unresolvable → the directive hard-errors and fails the rule, identically on both sides |
| **shaped view** | `$w.body` with `view: shaped` | dotted resolution against the `->`-shaped JSON |
| **`.len`** | `name: $body.len` | the resolved text's character count |
| **branch-start actions** | inline `@emit_fact` at a branch start | fires for the WINNING branch only (INLINE-ACTIONS.2) |
| **emit attributes from refs** | `kindattr: $kind.body` | attributes resolved from the parse + `fact_attribute_equals` over them |
| **library no-op parity** | `@export_to_library`/`@import_from_library`, no dirs configured | both sides skip identically (real I/O is registry-owned) |
| **memo × store (gate retry)** | a gated rule re-tried at the same position after a store change | the memo caches the BODY only; the rule's own gates re-evaluate fresh |
| **memo × store (tainted failure)** | an *unannotated wrapper* over a gated rule | a store-tainted body failure is cached *epoch-stamped* and **evicted** when the zero-width store change bumps the epoch — the retry re-parses fresh and accepts |
| **memo × store (tainted success, verdict)** | an unannotated `pick` over a gated *longer* branch vs a plain shorter one | a store-tainted tournament win is **evicted** once the store moves — the retry re-runs the tournament and the longer gated branch wins (the pre-fix stale replay rejected this input) |
| **memo × store (tainted success, tree)** | the equal-length twin with shaped `kind` markers | the retry re-runs the tie under the NEW store — the byte-identical AST comparison pins the winner on both implementations |
| **quoted name args** | `args: [mode, "special"]` vs a `$2`-emitted fact; `current_scope_is(block, "sc")` vs a `$2`-named scope | quoted String args match Identifier-coerced `$ref` names **textually** since FACT-NAME-MATCHING.2 — the F2 dead-gate class closed on both unified sites |
| **`@enum` value guard** | `@enum: ["aa", "bb"]` on `token := /[a-z]+/` | in-set values accept; any other structurally valid match rejects (the emitted membership guard runs right after `match_regex`) — interpreter-mirrored since STIMULI-SIGNOFF.13.2 |
| **`@regex` value guard** | `@regex: "[A-Z]{2}"` on `token := /[A-Za-z]+/` | the constraint is **full-match**: a prefix-only (`ABC`) or offset (`xAB`) hit of the payload pattern rejects |
| **`@range` value guard** | `@range: [0, 255]` on `token := /[0-9a-z]+/` | inclusive boundaries `0`/`255` accept; `256` rejects; a non-numeric match (`zz`) rejects through the f64-parse arm |
| **`@len` value guard** | `@len: [2, 3]` on `token := /[a-z]+/` | `chars().count()` bounds — one-off lengths on both sides reject |
| **value-guard backtracking** | `program := small "!" \| wide "!"`, `@range: [0, 9]` on `small` only | a guard rejection is an ordinary backtrackable `Err`: `42!` still ACCEPTs via `wide` — and the byte-identical AST comparison pins *which* branch wins (pre-mirror the interpreter accepted via the guard-blind `small`: same verdict, wrong tree) |
| **value comparison (`value_compare`)** | six ops `lt`/`le`/`gt`/`ge`/`eq`/`ne` over two positional captures `[$2, <op>, $4]` (RULE-SPAN-VALUE-CONSTRAINT.2) | a cross-capture value comparison gates the rule; numeric when both operands parse as `i64` (leading-zeros coerced: `05`==`5`, `05`<`4` false), lexical fallback otherwise — the `.4.3` counted-quantifier `{min,max}` order proving shape |
| **value comparison backtracking** | a `value_compare`-gated `ordered` alternative vs an ungated `any_pair` sibling | a `value_compare` post-rejection is BACKTRACKABLE (loses the tournament, verdict still ACCEPT); the byte-identical AST comparison pins which branch wins |
| **positional value_compare under a `->` transform** | `checked_pair := num "," num -> {min:$1,max:$3}` + `@predicate value_compare [$1, le, $3]` (RAWCAP-TRANSFORM-PATH.2) | a POSITIONAL raw-view predicate on a non-`Or` rule that ALSO carries a `->` resolves against the raw body captured *before* the transform shadows it — pre-fix it hard-errored (REJECT); named refs on `->` rules keep resolving against the shaped JSON (SEMREF-SHAPED), so this narrow positional capture cannot regress them |
| **`phase: final` forward-reference gate** | `program := use decl`, `has_fact(name_decl, $body)` with `phase: final` on `use` (FINAL-PHASE-PREDICATE.2) | a whole-input obligation enqueued at the reference's commit and discharged at parse completion: `use a;decl a;` (definition appears LATER) ACCEPTs — a `post` gate could not — while a reference to a never-declared name REJECTs at completion |
| **`phase: final` obligation rollback under speculation** | `choice := shortref \| longref`, `phase: final` on the shorter `shortref` only | a `final` obligation enqueued by a SUCCESSFUL-but-LOSING longest-match branch is discarded with its branch (`use a;more` ACCEPTs — the longer `longref` wins, carries none), while the WINNING branch's obligation discharges (`use a;` → `shortref` wins → REJECT: `a` undefined) — the C3-B rollback discipline extended to deferred obligations |
| **`phase: final` multi-branch shaped-key ref (default view)** | `ref := "k<" word ">" -> {r:$2.body} \| "g<" word ">" -> {r:$2.body}`, `has_fact(name_decl, $r)` with `phase: final` and the DEFAULT `view: raw` (FINAL-PHASE-PREDICATE.3) | on a MULTI-BRANCH rule the winner's raw `Sequence` holds no `r` key, so the shaped-key `$r` resolves only via the **other-view fallback** — `k<a>decl a;` and `g<a>decl a;` (both branches) forward-ACCEPT, `k<a>decl b;` REJECTs; the case the single-branch `.2` cases could not exercise (a single-branch rule resolves the same key by the `semantic_raw_content == None` accident) |
| **`phase: choose` node** | `named := word -> {if_so: {kind: use, …}, if_not: {kind: text, …}}`, `has_fact(def, $if_so.name)` with `phase: choose` (`ENGINE-UNIVERSAL-SERVICES.139`) | the verdict never depends on the answer, so the byte-identical AST comparison is the whole proof: the definition before and after the use, a node the memo replayed, a choice inside a choice, and a reading that asked and lost to a longer one |

### Grammar-author facts this suite established (tools-first)

Each of these was found by the oracle or a scratch-slot trace while building the suite — they are
behaviors of the *shipped engine*, now pinned differentially and worth knowing when writing grammars:

- **Quoted and unquoted name args are equivalent** (since `FACT-NAME-MATCHING.2`, 2026-07-06): fact
  and scope NAME matching is **textual** — `String("x")`, `Identifier("x")`, and a `$ref` resolving
  to `x` all match each other (case-sensitively), the same scalar-friendly semantics attribute
  values always had. *History:* name matching used to be variant-strict (the fact index keyed on
  the raw value enum — an accident of the performance-index commit), so a *quoted* `"x"` in `args:`
  could never match a `$ref`-emitted `Identifier("x")` (`has_fact(kind, name=String(...)) → false`
  with the fact present — a silently dead gate this suite found); SV's grammars use unquoted
  identifiers throughout because of that era. The unification covered both strict sites (the fact
  index and `current_scope_is`) in the shared runtime, so the interpreter inherited it automatically.
- **An inline `phase: branch` predicate is branch-LOCAL** (gates only the alternative it is attached
  to) — matching the semantic-annotation book's published contract. *History:* until
  `BRANCH-PREDICATE-LOCALITY.2` (2026-07-06) the registry accessor flat-mapped every branch bucket, so
  an inline branch predicate was broadcast rule-wide (and double-evaluated on its own branch); the
  suite found the discrepancy, the fix restored the introducing commit's own "candidate branch only"
  semantics, and `sem_branch_gate` was deliberately re-anchored to pin branch-locality. Helper rules
  carrying `phase: post` gates (the SV `net_declaration` pattern) remain an equivalent idiom.
- **Positional `$N` references work in directive payloads** (since `POSITIONAL-PAYLOAD-REFS.2`,
  2026-07-06): `name: $2` resolves position 2's text, `$2.word` walks a dotted segment from a
  position, and `$2[0][2]` chains indexed access. The raw-tree walk facts an author needs: positions
  are 1-indexed and **literals occupy positions**; a position that binds a rule **wraps the rule
  node**, so a dotted segment may self-match its name, and indexing into the rule's children needs
  the `[0]` unwrap first (`$2[0][2]`, not `$2[2]`); an unresolvable segment (e.g. one walking into a
  literal element) is a **hard error** that fails the rule. *History:* the annotation compiler used
  to strip the `$` sigil (`$2` froze as `RuleReference("2")`, which the *named* lexer rejects on the
  digit head) — the deliberately-built positional resolver was unreachable from compiled directives,
  a half-wired surface found by this suite; the fix preserves the sigil for digit-headed refs at the
  single shared payload-capture point, so the interpreter inherits it automatically.
- **The memo is taint-gated with write-epoch validation (stale store-dependent entries can never
  replay).** The memo key is `(rule, position)` — store-blind — so replaying a store-dependent outcome
  after the store changed would resurrect stale verdicts (and stale *trees*). Since
  MEMO-STORE-SOUNDNESS.2 every `memoized_call` snapshots the store's predicate-evaluation counter
  around the rule body: if the body (transitively — nested rules' gates, inline branch predicates,
  composed defs) evaluated ≥1 predicate, the outcome is cached **stamped with the store write epoch**
  (mutations only: emissions, imports, scope opens/closes, discarding rollbacks) and is replayable
  only while that epoch is unchanged — predicates are pure functions of position-determined args plus
  the store, so an unchanged epoch reproduces every verdict; a moved epoch evicts the entry and the
  retry re-parses fresh. Outright *exclusion* of tainted outcomes was measured at **117× slower** on
  SV (predicates fire on virtually every identifier path — exclusion guts packrat protection), which
  is why validation, not exclusion, is the shipped design. HISTORY: the pre-fix cache was store-blind
  on both sides — a stale failure replayed a REJECT of valid input (`sem_memo_wrapper`, session #47)
  and a stale success replayed old tournament content that could flip the verdict *and* the tree
  (`MEMO-STORE-SOUNDNESS.1`, session #49) — both now deliberately re-anchored to the sound behavior.
  A rule's *own* gates still never taint its own entry (they evaluate in the transaction, outside the
  memo, fresh on every hit); predicate evaluation is the store's ONLY read path into parsing, so the
  counter is a complete store-dependence signal.
  ⚠️ **Open defect, found 2026-12-08 (`MEMO-STORE-SOUNDNESS.4`): that last sentence is wrong.** A
  memo hit of a stamped entry is a second read path. A rule whose body gets a store-dependent
  result from such a hit evaluates no predicate, so its own result is cached without a stamp and
  can be returned later under another store. Reproduced on the interpreter in three forms, each
  beside a control: a tree with a value of the alternative that failed, a text outside the language
  accepted, a text of the language refused
  (`docs/tasks/artifacts/memo_store_soundness/hit_taint/`). A generated parser answers those three right,
  because it keeps no memo for a rule that is neither recursive nor carries a directive; with the two
  rules made recursive it accepts and refuses the same texts wrongly (measured 2026-12-16). Whether a
  released parser returns such a result on a real input has not been measured. The grammar shape: a store-dependent rule
  read at a position, a rule that contains it read at the same position while the store has not
  moved, then the store changes and the containing rule is asked again there.
  ⚠️ **Open defect, found 2026-12-16 (`MEMO-STORE-SOUNDNESS.5`): a remembered reading brings back the
  scopes of the place where it was first read.** When a rule is read again at a position, the parser
  replays the facts and scopes of the first reading. If another scope has been opened since, it is
  lost: the facts go to the scope that was open the first time, outlive the scope they belong to, and
  a count of open scopes (`scope_kind_depth_below`) starts again. Example: with

  ```text
  plain = "(" word "."                        # reads `word` with no scope open
  group = "(" g_open word ":" item* g_close ")"   # reads `word` again, inside the scope of g_open
  word  = "n" on                              # `on` records a fact and asks the store nothing
  ```

  the fact of `(n:a)` is still visible after its `)`. Only a rule that writes and asks nothing has the
  defect; where its reading also evaluates a predicate, the stamp above protects it. Until the repair,
  a grammar avoids it by letting each of the two alternatives read a rule of its own, or by giving the
  writing rule a predicate. Reproduced on the interpreter beside a control, and on a generated parser
  (`docs/tasks/artifacts/memo_store_soundness/scope_chain/`); no released parser is known to answer
  wrongly.
  ⚠️ **Open defect, found 2026-12-16 (`MEMO-STORE-SOUNDNESS.6`): the stamp names the wrong store.** The
  stamp described above is taken after the rule was read. A rule that asks the store *and* writes to
  it is therefore stamped with the store it left behind: asked again at once, at the same position, it
  returns its old answer where a fresh reading would see its own fact
  (`docs/tasks/artifacts/memo_store_soundness/entry_stamp/`); and when the parser goes back and asks in
  the state of the first reading, the entry is thrown away and everything below it is read again. A
  grammar whose alternatives begin with the same nested construct, one that asks and writes, then takes
  twice the time for each level of nesting (`lost_answer.ebnf` in the same directory: 13 seconds for 18
  levels). Both were measured on a generated parser as well. All three defects are planned with the code-generator
  change of regex release `1.1.121`.
- **A discarded zero-length iteration's effects persist.** A rule that succeeds matching zero bytes fires
  its `@emit_fact` (effects run on rule success), even when the quantifier's zero-length guard then
  discards the iteration structurally.
- **Unresolved-reference stubs have no rule preamble.** A referenced-but-undefined rule compiles to a bare
  `Err(Backtrack)` stub with no `furthest_position` bump, no memo, no rule context — the interpreter
  dispatches these before its own rule preamble to stay byte-identical.

## The profile-gate monotonicity probe (`ENGINE-UNIVERSAL-SERVICES.46`)

`make -C rust SHELL=/bin/bash profile_gate_monotonicity_gate` (module
`rust/tests/profile_gate_negative_lookahead_generated_parser.rs`, ~9 s warm) is the standing guard on
a repaired engine defect: a `@profiles` gate used to silently invert every negative lookahead on the
gated rule, so the *narrower* profile accepted more. The behaviour is documented for grammar authors
under [Annotation System § a `@profiles` gate and a negative lookahead](annotation-system.md); this
section is about the probe.

**The invariant under test.** ⭐⭐⭐ *Gating may remove a **production** from a dialect; it must
never delete a **constraint**.* A `!X` is a constraint, not a production — it derives nothing — so
removing its subject must not loosen it. Before the repair it did: gate `X` out and `!X` succeeded
vacuously.

⛔⛔ **The blunter form of that sentence is false, and this book published it.** Until
`ENGINE-UNIVERSAL-SERVICES.46` (d) this paragraph read *"gating must only ever REMOVE strings from
the language, never ADD them"*, which is not true of `grammars/systemverilog.ebnf` and was measured
not to be: `module m; reg class; endmodule` is **rejected** with no profile requested — nothing is
gated, so the IEEE 1800 keyword list is live — and **accepted** under `verilog_2005`, where that
list is gated away. Applying the gate *added* the string. That is the **selection** idiom two
paragraphs down, and it is intended: two dialects' languages are incomparable by construction. The
narrow form is the one the engine actually enforces, and the one the repair is aimed at.

**Why it is a harness probe rather than a unit test.** The finding was first measured on the
**interpreter** (`--interpret-parse`), which is authoritative *by verification, not by construction*
— and this book's own *Honest bounds* records a class where that verification does not hold. An
interpreter-only measurement therefore licenses no claim about the shipped engine. The probe drives
[the compile-and-run harness](#the-compile-and-run-harness) instead: real codegen, real runtime,
the profile requested through the artifact's own `set_grammar_profile` resolution.

**The eight cases**, over three synthetic grammars:

| class | what it establishes |
|---|---|
| gate-active control (2) | the `@profiles` gate is actually applied. Without it every verdict below is worthless — and this arm has caught exactly that, when `@profiles` written inline after `:=` turned out to be a *branch*-level gate that does not gate the rule |
| the finding (2) | the same grammar and input go **reject under `loose` → accept under `strict`**. Discriminating by construction: a catch-all *can* consume the guarded token, so a vacuous `!X` and a refusing `!X` predict OPPOSITE verdicts instead of the same reject |
| sanity (2) | the catch-all path is live under both profiles |
| ⭐ red control (2) | the finding shape with the gate REMOVED rejects under both profiles. It kills the rival reading that `strict` is simply not wired into this shape — that reading predicts accept here |

**Every case is measured on both rungs and asserted verdict-identical** (generated vs interpreter,
currently 8/8). The repair must move codegen and the interpreter together, and that column is what
makes a one-sided repair fail loudly instead of silently splitting the two engines.

⭐⭐ **One case WAS a DEFECT PIN, and it did its job.** Until the repair it asserted the *wrong*
verdict on purpose, so the fix could not land silently. It turned this gate RED **on both rungs at
once** the moment the semantics changed, with a message telling the author to flip it; the flip
landed in that same commit, and the case now pins the monotonic verdict forever.

⚠️ **The repair is narrower than "ignore gating inside `!`", and the reason is worth knowing before
you write a profiled grammar.** The bypass applies only under the profiles in which the lookahead
body is *unsatisfiable* — i.e. only where the guard was genuinely deleted. A gate that selects
between sibling per-dialect rules leaves the body satisfiable and is left alone; bypassing there
would union the dialects and reject text the narrow dialect allows. The pin for that decision is
`docs/tasks/artifacts/engine_universal_services/profile_gate_neg_lookahead/selection_vs_narrowing_probe.sh`,
which runs against the real SystemVerilog grammar rather than a synthetic.

## Honest bounds

- The scratch slot and the compile-and-run harness are authoritative *by construction* — they run the
  real pipeline, so their trust burden is only the plumbing. They cost a per-probe codegen + compile
  (seconds; the compile-and-run harness's *first* probe also compiles `pgen` as a dependency), which is
  the price of "use the real thing."
- The compile-and-run harness's by-construction guarantee is proven on `scratch` and `json` (which
  together exercise ordered choice, quantifiers, regex tokens, return-annotation folding, and
  memoization). A very large grammar such as full SystemVerilog could in principle emit a call to a
  `pub(crate)` runtime *method* that an external crate cannot see; if so, exposing that one method is a
  small, bounded follow-up (surfaced by the `PARSE-HARNESS.5` gate), not a redesign.
- The interpreter (`PARSE-HARNESS.4`, core landed — see *The grammar-AST interpreter* above) is a
  genuine second implementation; its trust is *earned* by the differential-equivalence gate (`.5`, see
  *The differential-equivalence gate* above), and the honest claim is "divergence-free over the tested
  corpus with a shared core" — **not** a formal all-inputs proof. The gate now **certifies all 11
  differentiable grammars byte-identical** (including SystemVerilog / VHDL / rtl_frontend, plus `regex` and
  `systemverilog_preprocessor` since `.5.1`, `ebnf` since `.5.2`, `return_annotation` since `.5.3`, and
  `rtl_const_expr` since `.5.5` — via a curated corpus for that un-generatable grammar); the DEFERRED
  ratchet is now empty. The combinator-complete corpus has now also landed in full: the **structural**
  half (`.6.1`, *The structural combinator suite* above — 40 isolating cases: 16 at landing, plus the
  four bounded-quantifier cases added when `BOUNDED-QUANT.1` closed that half-wire, the case of a counted
  repetition from zero behind a first-byte guard added by `BOUNDED-QUANT.2`, the three
  layout-policy cases added when `WS-DIRECTIVE.2` made whitespace-sensitivity a declarable,
  synthetic-grammar-expressible capability, the two default-profile cases added when
  `DEFAULT-PROFILE.2` did the same for the unspecified-profile resolution, and the two
  profile-alias cases added when `PROFILE-ALIAS.2` did the same for request-spelling resolution —
  the pair that also taught the oracle + suite to drive a *requested profile* end-to-end, and the
  memo × runtime-cycle-breaking case added by `SV-CORPUS-GRAD.3.12`, whose defect no shipped-grammar
  corpus had surfaced, the three associativity tie-break cases added by
  `GENERATED-LINT-CORRECTNESS.2`, and the folded-AST left-recursion case added by
  `ENGINE-UNIVERSAL-SERVICES.8` — the one that asserts an eliminated rule returns the AST its
  annotations DECLARED, which the annotation-free left-recursion case structurally cannot see,
  and the three DIRECT left-recursion cases added by `GRAMMAR-WELLFORMED.A2.5`, which turned that
  shape from a documented divergence into a certified combinator, and the INDIRECT left-recursion
  case added by `ENGINE-UNIVERSAL-SERVICES.13`, which this count had left out until `BOUNDED-QUANT.2`
  recounted the suite from its source, and the two profile-inclusion cases added by
  `ENGINE-UNIVERSAL-SERVICES.149`, a text that only the second reading accepts, and the direction: the included profile is read alone,
  and the leading-mark case added by `ENGINE-UNIVERSAL-SERVICES.185`, a string whose first character is U+FEFF)
  and the
  **semantic-directive orchestration** half (`.6.2`, *The semantic-directive orchestration suite* above —
  38 isolating grammars covering the store-gated-outcome surface (20 at landing, since grown by the
  findings-driven re-anchors and the STIMULI-SIGNOFF.13.2 SC-08 value-guard mirror pins), which also
  landed the interpreter's semantic orchestration mirror + split memo, and — with `13.2` — the
  value-constraint atom-guard mirror. A fuzzing lane (`.7`) remains the optional push toward
  exhaustive. Out of harness scope on the semantic side: bootstrap facts (the cross-file `veer` surface)
  and real library I/O (both registry-owned), and coverage recording (a cert surface). See
  `docs/tasks/PARSE-HARNESS.md` §3.3 / §3.4 / §21.3.

## See also

- [Grammar Well-Formedness & Well-Definedness](grammar-wellformedness.md) — the linter-soundness
  questions the harness exists to answer empirically (e.g. ordered-choice shadowing under backtracking).
- [Diagnostic & Debug Toolbox](diagnosing-unknowns.md) and
  [Debugging With `parseability_probe`](parseability-probe-debug.md) — the toolbox the scratch slot
  makes available on synthetic grammars.
- `docs/tasks/PARSE-HARNESS.md` — the full design, trust architecture, and phasing for all three
  approaches.
