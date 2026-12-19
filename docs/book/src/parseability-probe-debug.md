# Debugging With `parseability_probe`

`parseability_probe` is pgen's primary diagnostic CLI for any parser the engine generates. This chapter is the **complete reference** for its debug surfaces — every flag, every environment variable, every output marker.

If a parser of yours rejects valid input, hangs, or behaves unexpectedly, **start here**. The debug features described below are designed to make every parser self-explain its behavior — no source-spelunking required.

---

## Table of Contents

- [Quick Reference Card](#quick-reference-card)
- [Basic Usage](#basic-usage)
- [Trace Verbosity Levels](#trace-verbosity-levels)
- [Rule-Scoped Trace (`--trace-rules`)](#rule-scoped-trace---trace-rules)
- [Trace Output Format](#trace-output-format)
- [Per-Rule Call-Count Dashboard (`--dump-rule-call-counts`)](#per-rule-call-count-dashboard---dump-rule-call-counts)
- [Excluding Noisy Rules from the Dashboard](#excluding-noisy-rules-from-the-dashboard)
- [Machine-Readable Entry Counts (`--dump-rule-entry-counts-json`)](#machine-readable-entry-counts---dump-rule-entry-counts-json)
- [Committed-vs-Discarded Outcome Counts (`--dump-rule-outcome-counts-json`)](#committed-vs-discarded-outcome-counts---dump-rule-outcome-counts-json)
- [Furthest-Position Error Diagnostic](#furthest-position-error-diagnostic)
- [Predicate Self-Explaining Trace](#predicate-self-explaining-trace)
- [Workflow Recipes](#workflow-recipes)
- [Library Plumbing (`--lib-in`, `--lib-out`)](#library-plumbing---lib-in---lib-out)
- [Preprocess→Parse In One Command (`--preprocess`)](#preprocessparse-in-one-command---preprocess)
- [Which Parser Is In This Binary? (`--parser-fingerprint`)](#which-parser-is-in-this-binary---parser-fingerprint)
- [Environment Variables](#environment-variables)
- [Cost / Performance](#cost--performance)

---

## Quick Reference Card

| Flag | Purpose | Section |
|---|---|---|
| `--supports <grammar>` | Check whether a grammar is registered | [Basic](#basic-usage) |
| `--parse <grammar> <file>` | Parse a file, report success/failure | [Basic](#basic-usage) |
| `--parse-dump-ast <grammar> <file>` | Parse + dump AST as JSON | [Basic](#basic-usage) |
| `--parse-dump-ast-pretty <grammar> <file>` | Parse + dump AST as pretty JSON | [Basic](#basic-usage) |
| `--profile <name>` | Select a grammar profile (e.g. SV `2017` vs `2023`) | [Basic](#basic-usage) |
| `--entry-rule <rule>` | Parse **or dump the AST** from an alternate/PEG-shadowed start symbol (e.g. SV `library_text`, `interface_class_type`) | [Basic](#basic-usage) |
| `--trace` | Enable parser trace at maximum verbosity (DBG) | [Trace](#trace-verbosity-levels) |
| `--trace-rules R1,R2,...` | Scope the trace to specific rules' call-trees | [Rule-scoped trace](#rule-scoped-trace---trace-rules) |
| `--trace-log-file [FILE]` | Write trace to a file (defaults to `trace.log`) | [Trace](#trace-output-format) |
| `--dump-rule-call-counts [N]` | Live top-N per-rule call dashboard | [Dashboard](#per-rule-call-count-dashboard---dump-rule-call-counts) |
| `--dump-rule-call-counts-exclude R1,R2,...` | Hide noisy rules from dashboard | [Exclusion](#excluding-noisy-rules-from-the-dashboard) |
| `--dump-rule-entry-counts-json FILE` | Write exact per-rule entry counts as JSON after `--parse` | [Entry-count dump](#machine-readable-entry-counts---dump-rule-entry-counts-json) |
| `--dump-rule-outcome-counts-json FILE` | Write raw + COMMITTED + memo-HIT per-rule counts as JSON (`raw − committed` ≈ failed-speculation work — an approximation that can go **negative**; `raw − memo_hits` = body executions) | [Outcome-count dump](#committed-vs-discarded-outcome-counts---dump-rule-outcome-counts-json) |
| `--dump-ast-with-coverage` | Dump the AST of a parse run with transactional coverage ENABLED (the configuration the coverage dumps measure under), so it can be compared against a bare parse's | [Outcome-count dump](#committed-vs-discarded-outcome-counts---dump-rule-outcome-counts-json) |
| `--parser-fingerprint` | Print, as JSON, the sha256 of every generated parser **this binary was compiled against** | [Parser fingerprint](#which-parser-is-in-this-binary---parser-fingerprint) |
| `--max-bytes N` | Bound AST dump size | [Basic](#basic-usage) |
| `--lib-in DIR` | Read `@import_from_library` artifacts from `DIR` | [Library](#library-plumbing---lib-in---lib-out) |
| `--lib-out DIR` | Write `@export_to_library` artifacts to `DIR` | [Library](#library-plumbing---lib-in---lib-out) |
| `--preprocess` | Run the grammar's family **preprocessing stage** in-process (a family that declares none is refused, naming the families that do) and parse the EXPANDED text; a rejection carries `[origin=FILE:LINE:COL]`; a stage refusal exits `3` | [Pipeline](#preprocessparse-in-one-command---preprocess) |
| `--include-dir DIR` / `--symbol NAME[=VALUE]` (alias `--define`) / `--unit-file F` / `--stage-opt KEY=VALUE` | The stage's compilation context (include path, predefined macros, the unit's earlier files) and the family's own options by key; repeatable, ordered, need `--preprocess` (`ENGINE-UNIVERSAL-SERVICES.113`; the pre-`.113` `--sv-…` spellings are accepted through release `1.0.247`) | [Pipeline](#preprocessparse-in-one-command---preprocess) |

Environment fallbacks:

| Variable | Purpose |
|---|---|
| `PGEN_TRACE_VERBOSITY` | Set trace level (`none`/`low`/`medium`/`high`/`debug`) |
| `PGEN_PARSE_DUMP_AST_MAX_BYTES` | Default for `--max-bytes` |

---

## Basic Usage

### Check grammar support

```bash
parseability_probe --supports systemverilog
```

Exits `0` if the named grammar is registered, non-zero otherwise.

### Parse a file (success/failure only)

```bash
parseability_probe --parse systemverilog path/to/file.sv
```

Exits `0` on a fully-consuming parse, `1` on any parse rejection. The error message (printed to stderr on failure) includes both the **surface position** (where the outermost failing rule started) and the **furthest position** the parser actually reached — see [Furthest-Position Error Diagnostic](#furthest-position-error-diagnostic) for why both matter.

### Source encoding — what the probe does with a non-UTF-8 file

The probe decodes the input before parsing, rather than requiring it to be UTF-8. The ladder is
BOM sniff → UTF-8 / UTF-16LE / UTF-16BE → **ISO-8859-1 fallback**, and anything that is not plain
UTF-8 is announced on stderr:

```bash
$ parseability_probe --parse systemverilog scr1_memif.svh --profile sv_2017
source-encoding: scr1_memif.svh decoded as iso-8859-1 (first non-UTF-8 byte at file offset 31); \
reported byte offsets are into the decoded text, not the file
```

This exists because refusing the **file** is not the same as rejecting a **construct**. Before
`SV-CORPUS-GRAD.12c.1` the probe called `read_to_string`, so thirteen files of the tracked
SystemVerilog corpus — twelve of them carrying a single `0xA9` (`©`) inside a copyright comment —
produced no parse verdict at all. IEEE 1800-2017 §5.4 puts no constraint on comment content, so
those files are valid SystemVerilog, and every other SV tool reads them.

⚠️ **The notice's second clause is the one to read.** Transcoding shifts byte offsets relative to
the file on disk (one byte per non-ASCII byte under Latin-1; wholesale under UTF-16), so
`furthest_position` and the surface position are offsets into the *decoded* text. Plain UTF-8
input — the overwhelmingly common case — prints nothing and keeps on-disk offsets exactly.

A file that **declares** an encoding through a BOM and then contradicts it is refused rather than
guessed at, with the offending byte offset named. Silently re-reading such a file under a
different encoding would replace a stated fact with a guess.

### Parse a file + dump the AST

```bash
parseability_probe --parse-dump-ast systemverilog path/to/file.sv          # JSON
parseability_probe --parse-dump-ast-pretty systemverilog path/to/file.sv   # pretty JSON
```

Default output file is `<grammar>_ast.json` in the current directory. Pass an explicit second positional arg to override.

### Select a grammar profile

```bash
parseability_probe --parse systemverilog file.sv --profile 2017
parseability_probe --parse systemverilog file.sv --profile 2023
```

For SystemVerilog, the canonical profile names are `sv_2017`, `sv_2023`, and — for the strict IEEE 1364-2005 (Verilog) subset dialect profile — `verilog_2005`. The accepted request *spellings* on top of those (`2017`, `ieee1800-2017`, `ieee_1800_2017`, `2023`, `ieee1800-2023`, `ieee_1800_2023`, `1364-2005`, `ieee1364-2005`, `ieee_1364_2005`) are **declared by the grammar itself** via the `@profile_alias` directive in `grammars/systemverilog.ebnf` — the generated parser carries them in its `GRAMMAR_PROFILE_ALIASES` constant and resolves them case-insensitively inside `set_grammar_profile`, so every entry point (CLI, registry, embedding) accepts the same spellings with no engine-side alias table. A spelling that is neither a declared profile nor one of its aliases is refused before any reading, since 2026-12-18 (`ENGINE-UNIVERSAL-SERVICES.171`): `parseability_probe --parse regex a.txt --profile nosuch` exits 2 with `E_UNSUPPORTED_PROFILE: profile 'nosuch' is not supported for grammar 'regex'`, the embedding API's own refusal. Before, the name was taken as given, every rule under a profile was dropped, and the text was refused at position 0 with an ordinary parse error: a wrong verdict that looked right. Other grammars define their own profile names — and, when they want request aliases, their own `@profile_alias` map.

### Parse from an alternate entry rule (`--entry-rule`)

By default `--parse` begins at the grammar's canonical entry (for SystemVerilog, `systemverilog_file`). Some grammars have **more than one start symbol** — for example the IEEE 1800 `library_text` / parseable-fragment start symbols (§33 / Annex A.1.1), which describe library-map files (`include …;`, `library …;`, `config … endconfig`) that are *not* legal at the top of a design file. A construct rooted under such an alternate start symbol cannot be parsed — or traced — from the canonical entry. `--entry-rule <rule>` begins the full-input parse from that rule instead (via the generated parser's `parse_full_from`):

```bash
# A library-map include statement is rejected from the canonical entry...
parseability_probe --parse systemverilog lib.map --profile 2017
#   -> Parser did not consume full input at position 0 [furthest_position=7, ...]

# ...but parses from the library_text start symbol:
parseability_probe --parse systemverilog lib.map --profile 2017 --entry-rule library_text
#   -> parse_full passed for grammar 'systemverilog' on 'lib.map'
```

This is the tool for reproducing and tracing an *entry-relative* rule in isolation (Step 3 of the [`UNKNOWN` protocol](diagnosing-unknowns.md) for a rule that only witnesses under a non-canonical cert entry). Omitting `--entry-rule` is byte-identical to the default-entry behavior; an unknown rule name falls back to the canonical entry. It composes with `--trace` / `--trace-rules` so the alternate-entry parse can be traced like any other.

`--entry-rule` also composes with **`--parse-dump-ast` / `--parse-dump-ast-pretty`** (SystemVerilog), so you can dump the *typed AST shape* of a rule that is **PEG-shadowed** from the canonical entry — i.e. a rule whose language a broader rule always matches first, so a whole-file parse never routes through it. This is the decisive tool for the `<invalid_sequence_access>` return-annotation corruption class: a construct like a package-scoped `interface_class_type` or `class_scoped_call_prefix` can be dumped directly from its own rule and its sub-shapes inspected, even when the general expression grammar shadows it in a full design file.

```bash
# Dump the AST of a package-scoped interface-class type from its own rule,
# bypassing the general expression path that would otherwise shadow it:
parseability_probe --parse-dump-ast-pretty systemverilog scoped.sv out.json --profile sv_2017 \
  --entry-rule interface_class_type
```

Because an alternate-entry parse starts with an **empty semantic store**, only the store-independent scoped branches (`this.` implicit-class-handle, `pkg::` package scope) fire in isolation; store-gated `C::…` class-scope branches need a real declaration context. Omitting `--entry-rule` keeps the byte-identical canonical-entry dump.

---

## Trace Verbosity Levels

The trace system has **five additive levels**. Each level adds STRICTLY NEW content on top of all lower levels — there is no duplication. The audit in `.b.6.2.18` empirically verified strict additivity (every tagged-line count at a lower level is preserved exactly at all higher levels).

| Level | Marker | What it adds | Typical use |
|---|---|---|---|
| `none` | (no output) | Nothing. Default. | Production / no diagnostics |
| `low` | `[PGEN][LOW] 🧭` | Errors + warnings: rule-exit-with-error, regex no-match, backtrack events | "Did anything go wrong?" |
| `medium` | `[PGEN][MED] 🧩` | Successful rule exits: `Exiting rule X successfully - advanced from N to M` | "What did the parser succeed at?" |
| `high` | `[PGEN][HIGH] 🔎` | Branch dispatch + **predicate verdicts**: which alternation branches were tried + which `@predicate` accepted/rejected | "Which alternative won?" / "Why did a predicate reject?" |
| `debug` | `[PGEN][DBG] 🧠` | Speculation boundaries + **predicate mechanism**: resolved arg values, fact-lookup detail | Deepest diagnostic — when HIGH isn't enough |

### How to set the level

Three precedence layers (highest precedence first):

1. **CLI**: `--trace` always implies `debug`. There is no `--trace=LEVEL` form on `parseability_probe` directly — use the env var for finer control.
2. **Env var**: `PGEN_TRACE_VERBOSITY={none|low|medium|high|debug}` (also accepts `off`/`0` for none, `1`/`2`/`3`/`4` for low/medium/high/debug, and `trace` as alias for debug).
3. **Default**: `none` (no trace).

```bash
# Maximum verbosity:
parseability_probe --parse systemverilog f.sv --trace

# Medium verbosity (success exits + errors only):
PGEN_TRACE_VERBOSITY=medium parseability_probe --parse systemverilog f.sv --trace

# Suppress everything except errors:
PGEN_TRACE_VERBOSITY=low parseability_probe --parse systemverilog f.sv --trace
```

> **Volume warning.** Full `--trace` on a non-trivial input produces hundreds of MB of output. Use [`--trace-rules`](#rule-scoped-trace---trace-rules) to scope to specific rules' call-trees instead — 100-1000× volume reduction.

---

## Rule-Scoped Trace (`--trace-rules`)

When you already know (or strongly suspect) which rule is misbehaving, scope the trace to ONLY that rule's call-tree:

```bash
parseability_probe --parse systemverilog file.sv \
  --trace-rules expression,statement
```

**Semantics:** trace activates the moment the parser enters any rule listed in `--trace-rules`, and stays active until that rule returns. Rules called from within (sub-parses, recursion) are also traced. Outside the scope: completely silent.

**Implies `--trace`** (rule-scoped trace would be meaningless without the logger enabled).

**Empirical volume reduction:** small SV probe with full `--trace` produced 145,199 lines; the same probe with `--trace-rules class_scope_type` produced 6,876 lines — **21× reduction** on a tiny input. On uvm_pkg-scale inputs, 100-1000× is realistic.

### ⚠️ Trace the PARENT, not only the suspect — an empty trace is NOT "unreached"

Because the scope is a rule's **call-tree**, a rule's own outcome line is emitted in the frame
that *called* it. Naming a leaf rule on its own can therefore print **nothing at all while that
rule is succeeding**.

Measured (`SV-CORPUS-GRAD.3.11`) on
`module m; logic clk,a,s,b; sequence r; @(posedge clk) a ##1 s ##1 b; endsequence endmodule`:

| invocation | `Rule 'time_literal' successfully parsed` lines |
|---|---|
| `--trace-rules time_literal` (the suspect alone) | **0** |
| `--trace-rules cycle_delay_range` (its caller) | **1** — and that line is the entire root cause |

An investigator who ran only the first command would conclude the rule is never reached and go
looking somewhere else entirely. Two rules follow from this:

1. **Always add the suspected caller(s)** to the rule list, not just the suspect.
2. **To answer "is this rule reached at all?", use
   [`--dump-rule-entry-counts-json`](#machine-readable-entry-counts---dump-rule-entry-counts-json)
   instead** — it counts every rule-method entry regardless of call site, so it cannot be fooled
   this way. In the same investigation it showed `time_literal` entered **28,643** times on a file
   whose scoped trace was silent.

### Picking the rule list

The [call-count dashboard](#per-rule-call-count-dashboard---dump-rule-call-counts) is the natural way to identify which rules to scope on:

```bash
# Step 1: find which rules dominate
parseability_probe --parse systemverilog file.sv --dump-rule-call-counts 20

# Step 2: scope trace to the suspect(s)
parseability_probe --parse systemverilog file.sv \
  --trace-rules <suspect-rule-from-dashboard> \
  --trace-log-file dbg.log
```

---

## Trace Output Format

Every trace line follows this structure:

```
[PGEN][<LEVEL>] <emoji> [<file>:<position>] [<function>] <icon> <message>
```

Field-by-field:

| Field | Meaning |
|---|---|
| `[PGEN][<LEVEL>]` | The verbosity level emitting this line (`LOW`, `MED`, `HIGH`, `DBG`). |
| `<emoji>` | Per-level marker: 🧭 LOW, 🧩 MED, 🔎 HIGH, 🧠 DBG. |
| `[<file>:<position>]` | The generated parser file + **the parser's input byte position at emit time**. NOT a source-file line number. Use this to find where in your input the parser was. |
| `[<function>]` | The actual generated parser function that emitted the trace (a rule's `parse_<rule_name>` or a logger trait impl). |
| `<icon>` | Per-event marker: 🚪 entering branch, ✅ success exit, ❌ failure/backtrack, 🚫 predicate rejection, 💾 memoization, 💥 recursion guard, 🛡️ predicate verdict, 🎯 transform applied. |
| `<message>` | The event-specific payload (rule name, position, branch number, etc.). |

**Important:** the `[<file>:<position>]` value is the **parser's INPUT POSITION**, not a source-file line number. The format reads like `[parser.rs:1247]` but `1247` means "the parser was at input byte 1247 when this fired." This is far more navigationally useful than a generated-source line.

### Writing trace to a file

```bash
parseability_probe --parse systemverilog file.sv --trace --trace-log-file dbg.log
# Or with default filename "trace.log":
parseability_probe --parse systemverilog file.sv --trace --trace-log-file
```

Trace files contain ANSI escape codes. View with `less -R` or strip them with `sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g'`.

---

## Per-Rule Call-Count Dashboard (`--dump-rule-call-counts`)

A live dashboard showing the top-N rules by call count. Refreshes every 250ms in-place using ANSI cursor control — only the count numbers update, line positions stay stable.

```bash
parseability_probe --parse systemverilog file.sv --dump-rule-call-counts        # default: top-20
parseability_probe --parse systemverilog file.sv --dump-rule-call-counts 50     # top-50
parseability_probe --parse systemverilog file.sv --dump-rule-call-counts 10     # top-10
```

Live display example:

```
=== Rule call counts (live, top 10) ===
  expression                              42,891,234
  identifier                              28,567,123
  primary                                 19,234,891
  hierarchical_identifier                 12,456,789
  statement                                8,891,234
  declaration                              7,234,567
  ...
                                              [updates in place every 250ms]
```

### When to use it

- **Stuck parse** — you don't know which rules are dominating; this tells you in real time.
- **Slow parse** — identify the cost centers.
- **Suspect rule** — confirm a hypothesis ("is the recursion in `expression`?").
- **Timeout case** — the dashboard keeps refreshing right up until the parse is killed by SIGTERM, so you see the latest snapshot before the timeout fires.

### Cost

The per-rule counter is **always-on** (incremented on every rule entry, ~1 nanosecond per `fetch_add` — lock-free). Enabling the dashboard only spawns the display thread; the counter cost is the same with or without the flag.

> Counter increment cost is currently in **release builds too**. Deferred per project policy until current parsers are released — see Task `.b.6.2.23`.

---

## Excluding Noisy Rules from the Dashboard

SystemVerilog has ~1500 rules. Many low-level rules (`trivia`, `identifier`, `lparen`, etc.) are called orders of magnitude more than the rules you actually care about. Filter them out:

```bash
parseability_probe --parse systemverilog file.sv \
  --dump-rule-call-counts 20 \
  --dump-rule-call-counts-exclude "trivia,identifier,lparen,rparen,lbrack,rbrack,semicolon,comma,dot"
```

**Semantics:** the exclusion filter applies BEFORE the top-N selection, so the user-visible top-N has N diagnostically-useful rows instead of being dominated by noise.

**Effect:** on a small SV probe, default top-5 shows:
```
trivia                          1,493
non_typedef_package_scope         156
declaration_identifier            126
attribute_instance                125
identifier                        121
```

With `--dump-rule-call-counts-exclude "trivia,lparen,lbrack,dot,at_sign,attribute_instance"`, top-5 becomes:
```
non_typedef_package_scope         156
declaration_identifier            126
identifier                        121
kw_typedef                         72
lbrace                             70
```

— exactly the diagnostically interesting rules.

### Dynamic ranking

Counters are monotone (only grow), but their **rank changes over time**. Early in a parse, structural rules like `white_space`/`identifier` dominate; mid-parse may shift to `expression`/`statement`; late may shift to type-resolution rules. The dashboard re-snapshots and re-sorts every 250ms, so a previously-top rule can drop out of the top-N as the parse moves through different grammar regions. Empty display slots are blanked, not stale.

---

## Machine-Readable Entry Counts (`--dump-rule-entry-counts-json`)

The dashboard above is a live stderr display — great for watching a stuck multi-second parse, useless for a parse that finishes in microseconds. `--dump-rule-entry-counts-json FILE` is its **machine-readable dual**: after a `--parse`, the probe writes the parser's per-rule entry counters as JSON.

```bash
parseability_probe --parse regex /tmp/pattern.txt --dump-rule-entry-counts-json /tmp/counts.json
```

```json
{
  "grammar": "regex",
  "accepted": true,
  "total_entries": 50,
  "rule_entry_counts": { "atom": 10, "letter": 4, "literal": 5, "...": 0 }
}
```

Key properties:

- **Every entry counts** — the counters are the always-on monotone per-rule `fetch_add` on rule-method entry, so backtracked attempts and memo-hit re-entries are included (this is what a cost model like "~262ns per rule entry" needs, not just the accepted tree).
- **Delta past a baseline** — the snapshot subtracts a pre-parse baseline, so construction-time work (e.g. the SystemVerilog stdlib preload) never pollutes the measured parse.
- **Deterministic** — a deterministic parser produces identical counts on every run and in every build mode (a debug-build probe gives the same numbers as release), so a counts file is a re-runnable oracle.
- Wired for every registered grammar's canonical-entry `--parse` path (not `--entry-rule`); zero-count rules are omitted; rules are sorted.
- **Routing under the observability twin (`RGX-0078.5.i.7` D2-A)** — requesting this dump routes the parse to the PROTOCOL graph automatically: taking the counter handle (which the dump does before the parse, for its baseline) marks the parser's counter-consumer flag, so a counted parse never runs the fused `cascade_*` graph (which ticks no per-rule counters). A bare parse — no coverage, no trace, no counter reader, no memo-statistics switch — runs the fused graph instead; its byte-identity is enforced by the interpreter-equivalence and AST oracles rather than by counters. (Lanes that construct a fresh worker parser — the regex deep-recursion lane — need no baseline, but still fire the trigger explicitly before the parse; `RGX-0078.5.i.8.t1` fixed a lane that skipped it and undercounted to protocol-boundary frames only.)

This dump is the dynamic input of the **fusibility census** (`ast_pipeline --report-fusibility-census --fusibility-entry-counts …`, see the diagnosing-UNKNOWNs chapter's tool table) — the derived-scanner capability-gate report introduced by `RGX-0078.5.h.1`.

---

## Committed-vs-Discarded Outcome Counts (`--dump-rule-outcome-counts-json`)

The entry-count dump above answers "how many times was each rule entered". Its `.5.h.1b` sibling additionally answers **how much of that work survived**: `--dump-rule-outcome-counts-json FILE` runs the parse with the transactional coverage stack enabled and writes BOTH histograms.

```bash
parseability_probe --parse regex /tmp/pattern.txt --dump-rule-outcome-counts-json /tmp/outcome.json
```

```json
{
  "grammar": "regex",
  "accepted": true,
  "total_entries": 50,
  "total_committed": 24,
  "total_memo_hits": 5,
  "rule_entry_counts":     { "atom": 10, "quantifier": 4, "...": 0 },
  "rule_committed_counts": { "atom": 5,  "...": 0 },
  "rule_memo_hit_counts":  { "atom": 5,  "...": 0 }
}
```

Key properties:

- **`raw − committed` ≈ failed-speculation work** — every rule entry made inside a speculation that `try_parse` later rolled back (a failing choice branch, optional group, iteration attempt, or a deeper backtrack): the parse's probing waste, per rule. ⛔ **This is an approximation, not an identity, and it can go negative — check the sign before you quote it.** See "Two counters, two populations" immediately below.
- ⛔⛔ **Two counters, two populations — `committed` can EXCEED `raw` for a single rule** (`SV-CORPUS-GRAD.13e.12`, measured 2026-08-25). `rule_entry_counts[R]` counts **invocations of `R`'s rule method** (a memo *hit* still invokes the method, so it counts). `rule_committed_counts[R]` counts **occurrences of `R` in the fully expanded derivation tree** of the accepted parse — it is not a counter at all but a post-parse fold in which a memoized body's recorded slots are replaced by one marker that the fold expands *with its multiplicity*. ⇒ **a memo hit on an *ancestor* of `R` adds an occurrence of `R` without invoking `R` at all**, so entries do not bound commits. Measured on SystemVerilog: `dot_star` **entered 1, committed 3**, because the enclosing `list_of_port_connections` was invoked 3× (1 memo miss + 2 memo hits) and its body delta contains `dot_star` once; two `.*` sites give **6**. The choice-site census already guards this case — it carries a named `committed_overshoot` field, uses `saturating_sub` for per-rule discards, and prints a loud warning. ⭐ **Use `committed` as an occurrence oracle (`≥ 1` ⇔ present in the accepted parse), and pair every such verdict with a matched control in which the construct is absent and the count must read `0`.**
- **`raw − memo_hits` = body executions** — a memo HIT (cached failure, valid tainted failure, or success replay) answers a rule entry from cache without running the body. The per-rule hit counts (`RGX-0078.5.i.4`) are recorded by `memoized_call` under the same coverage opt-in and are the inline census's lost-hit input: a memo-eliding inline emission would re-execute exactly these entries.
- **Committed keeps C3-B semantics** — tournament winners AND successful-but-losing branches both survive (`try_parse` keeps coverage pushes on success), so the successful-loser share is not separable at rule granularity. ⚠️ The same rule has a second consequence: a **positive lookahead that succeeds** keeps its inner pushes too, because only the failure path truncates coverage.
- **Opt-in and behavior-neutral** — without the flag the coverage stack stays disabled; with it, the parse verdict and AST are unchanged (coverage is read-only bookkeeping). Committed counts are meaningful only for an accepted parse.
- Deterministic and build-mode-independent, like the entry-count dump.
- **Routing under the observability twin (`RGX-0078.5.i.7` D2-A)** — enabling coverage routes the parse to the PROTOCOL graph, so the raw/committed/memo-hit pins recorded across the speed campaign stay byte-exact forever regardless of the fused cascade graph that bare parses run.

This dump is the dynamic input of the **choice-site census** (`ast_pipeline --report-fusibility-census --fusibility-outcome-counts …`) — the increment-(ii) merged-choice measurement introduced by `RGX-0078.5.h.1b`: the census classifies every choice site's token-shaped branch subset and joins these files into the measured discarded-work kill surface (`OUTCOME-SHARE`). The same join also feeds the **degeneracy census** (`RGX-0078.5.i.3`): per rule-top-level choice site, whether FIRST-set pairwise-disjointness qualifies it for the P2 degenerate-tournament byte-switch (blockers named per site), and the measured Or-body-execution exposure at qualified sites (`DEGENERACY-EXPOSURE`). And it feeds the **inline census** (`RGX-0078.5.i.4`): which rules are inline-eligible wrapper frames (acyclic + directive-free + non-entry + no `@profiles`/`@transform`, blockers named per rule), their measured frame exposure, and the memo-hit share a memo-eliding inline (P1b) would re-execute (`INLINE-CENSUS` / `INLINE-EXPOSURE`). The census also prints the P1a **emission decision** per grammar (`INLINE-DECISIONS: … decided_under_budget=… over_budget=… (expansion_cap=12 duplication_cap=192)`): the shared `compute_inline_decisions` function — the SAME one codegen consults when it inlines a decided rule's body at its call sites under the emitted `inlined_frame_call` helper — applies the measured code-size budget (capped-transitive body weight ≤ 12 gen-AST nodes, and weight × grammar-wide reference sites ≤ 192) on top of the eligibility gates, so the reported decision and the emitted parser cannot drift; `PGEN_FUSIBILITY_DUMP_ALL=1` marks each eligible rule `INLINED` or `over-budget`. With outcome counts the exposure join also reports the budget-decided subset (`INLINE-EXPOSURE-DECIDED: … decided_entries=… committed=… discarded=… memo_hits_on_decided=…`) — the same raw/committed/discarded/memo-hit sums restricted to rules the emission plan actually inlines: the frames the landed P1a emission collapses, and the lost-hit population the memo-eliding increment (P1b) re-executes at the budget. The join also feeds the **quantified-site census** (`RGX-0078.5.i.7` Q-GUARD STEP-0): every `Quantified` site classified for FIRST-guarded attempt elision (`QUANT-SITE-CENSUS: … quantified_sites=… min_zero=… guardable=…` — gates: min-0 quantifier, terminal whitespace-sensitivity, element first-byte-decided via the shared dispatch predicate, and a predicate/effect-free reachable closure; blockers named per site), and with outcome counts the population-attributed exposure (`QUANT-EXPOSURE: … attributable_rules=… discarded=… | shared_rules=…`) — a rule counts as attributable only when *every* grammar-wide reference occurrence sits under a guardable min-0 site's element subtree (so a rule referenced from two quantified sites, like a class-range's zero-width family, still attributes), with the honest bounds printed alongside: attributable discards over-approximate the guard's kill (byte-1-admitted refutations survive), and terminal-only guardable sites are invisible to per-rule counters. Finally the join feeds the **cascade census** (`RGX-0078.5.i.7` D2 STEP-0): per rule, whether it can live *inside* a fused direct-coded region — the full-cascade-folding gate is EFFECT-freedom + policy-encodability only (`CASCADE-CENSUS: … cascade_eligible=… (roots=… internal=… internal_cyclic=…) residual=… boundary_edges=…`); deliberately unlike the scanner tier gate, cycles, layout skips, lookahead, and every return-annotation value shape are named facts rather than blockers, because a fused *matcher* (specialized recursive Rust) is strictly more expressive than a DFA. Regions root at protocol boundaries, and an eligible rule's references to ineligible rules are reported as per-rule boundary call-outs. With outcome counts the exposure join (`CASCADE-EXPOSURE: … internal=… committed=… | roots=… | residual=… | committed_floor=…`) prices the first-order fold model: internal entries' per-entry protocol is eliminated, each root entry becomes one specialized-function call, and `committed_floor` is the post-fold count of protocol-paying committed entries — the honest denominator for any cascade-folding pricing (internal memo hits re-execute; the emission design owns that boundedness proof). On top of the census, the report prints the **cascade emission plan** (`RGX-0078.5.i.7` D2-A): `CASCADE-PLAN: … increment=A(acyclic-subregions) sub_roots=… internal=… effect_reaching_fused=…` — the shared `compute_cascade_emission_plan` map (the same one codegen consumes, the `compute_inline_decisions` no-drift pattern) for the acyclic-sub-region increment: cyclic eligible rules stay protocol boundaries, sub-roots keep the full protocol frame and gain the observability-twin dispatch, internal rules run as fused `cascade_*` functions on the bare-parse path, and the `effect_reaching` set marks rules whose body can reach an ineligible rule — the conservative obligation set for the fused emission's semantic-snapshot and tournament-island rules (the plan also carries `effect_targets`, the per-site membership test the emitter applies). The report also prints the cyclic-spine increment's plan (`RGX-0078.5.i.7` D2-B): `CASCADE-PLAN-B: … increment=B(cyclic-spine) sub_roots=… internal=… thin_memo=… effect_reaching_fused=…` — the same plan function at the `CyclicSpine` increment, where every cascade-eligible rule fuses (sub-roots = the census's own full-fold roots) and `thin_memo` names the cycle-participating fused rules, which keep memo protection unconditionally through a taint-classed thin memo (`PGEN_FUSIBILITY_DUMP_ALL=1` adds per-rule `[cascade-plan-b]` verdicts). BOTH emitters are LANDED (`PGEN-RGX-0078-0087` for the acyclic increment, `-0090` for the cyclic spine): every generated parser carries the CASCADE-PLAN-B fused graph, entered only on bare parses — the mechanics chapter's "observability twin" section tells the story. On top of the cascade plans, the report prints the **boundary-scanner plan** (`RGX-0078.5.i.9` D3): `BOUNDARY-SCANNER-PLAN: … rules=… (text=… span_transform=… shaped_object=…; sub_roots=… residual=…; post_predicates=…) dropped_candidates=…` — the shared `compute_boundary_scanner_plan` map (the same no-drift pattern), naming the PLAN-B protocol boundaries whose full-frame method call the bare path replaces with a direct-coded frameless `scan_<rule>`: a rule qualifies iff its text surface is scanner-encodable, its directive residue is within {rule-level matched-text `@transform`, read-only post-phase `@predicate`}, it is not the entry, and its committed value is reproducible per class (`text` = the matched span; `span_transform` = the span-fallback `TransformedTerminal`; `shaped_object` = a static-key `-> {…}` template over plan-rule elements); `PGEN_FUSIBILITY_DUMP_ALL=1` adds per-rule `[scanner-plan]` verdicts and every dropped candidate's named reasons. The D3 scan emitter is LANDED (`PGEN-RGX-0078-0110`): fused `cascade_*` bodies call `scan_<rule>` in place of the boundary method, protocol bodies dispatch on `bare_parse`, furthest-position emulation is exact at every rule-frame entry point, and the protocol twin stays verbatim — every diagnostic dump is unaffected by construction.

---

## Is the Memo Actually Serving This Rule? (per-rule insert / evict / replay census)

`rule_memo_hit_counts` above is a **fused** counter: it sums three unrelated memo paths — a replayed
success, a cached clean failure, and a cached tainted failure. For "how memo-hot is this rule" that
fusion is fine. For **"is packrat doing its job here"** it is actively misleading, because only one
of the three — the success replay — is the packrat guarantee. The other two are cheap bookkeeping
about dead ends.

The distinction decided a real investigation. On the `SV-CORPUS-GRAD.11a` `if / else if` chain,
`conditional_statement` reports **208 memo hits at n=6**, which reads as "well served". Split apart,
**all 208 are cached failures and exactly 0 are success replays** — the memo never once replayed the
expensive re-parse of the remaining chain. The first reading of that number concluded the memo
already collapsed the rule and the fix lay elsewhere; the split refuted it.

`docs/tasks/artifacts/sv_corpus_grad/memo_insert_evict_census.py` performs the split. It needs no
engine change: the generated `memoized_call` already logs every memo transition at
`PGEN_TRACE_VERBOSITY=debug`, keyed by numeric rule id, and the script joins those lines against the
parser's own `RULE_NAMES` table.

```bash
PGEN_TRACE_VERBOSITY=debug parseability_probe --parse systemverilog in.sv \
    --profile sv_2017 --trace --trace-log-file t.log
parseability_probe --parse systemverilog in.sv \
    --profile sv_2017 --dump-rule-outcome-counts-json oc.json
python3 docs/tasks/artifacts/sv_corpus_grad/memo_insert_evict_census.py t.log \
    --verify oc.json --rules conditional_statement,statement_or_null --top 20
```

```
rule                                miss ins_success  evict_succ hit_success    hit_fail
conditional_statement                 79          63          57           0         208
statement_or_null                    223         127         114           0           0
```

Read it as: `statement_or_null` inserted 127 successful entries, had **114 of them thrown away** as
stale before they could be reused, and was **never once served from cache**.

Key properties:

- **Success replays are the guarantee; everything else is bookkeeping.** A rule with many hits and
  zero replays is a rule the memo is not helping.
- **A stale-tainted eviction means the entry was epoch-stamped and the store moved underneath it.**
  Under `MEMO-STORE-SOUNDNESS.2` an entry whose body consulted the store may be replayed only while
  the store is unchanged; the eviction path can therefore only run on a tainted entry, which makes
  the eviction count itself proof of taint. Since `1.0.246` (`ENGINE-UNIVERSAL-SERVICES.111`) "moved"
  means a MUTATION: a rollback that puts the store back to its checkpoint restores the checkpoint's
  epoch too, so a branch's own rollback no longer evicts the entries stamped before it.
- **Ground truth — it refuses rather than guesses.** `--verify` cross-checks the trace census against
  the independent atomic counters (`miss + hits` must equal `rule_entry_counts`), and verifies the
  id→name join itself. A mismatch exits non-zero instead of publishing a number.
- ⚠️ **Not every rule is memoized, and the control is partitioned because of it.** A rule reached
  through the generated `inlined_frame_call` helper gets a full observable frame — entry counter,
  coverage push, enter/exit trace — but **no `memoized_call` at all**. On `systemverilog.ebnf` that
  is **663 of 1481 rules across 2871 call sites**. So "rule R's method contains a `memoized_call`"
  does not mean R's executed path was memoized; strictly-memoized rules must balance exactly, while
  inlined-reachable rules may only fall short, and the shortfall is reported rather than dropped.
- **Routing** — both runs take the protocol graph (tracing and counters each clear `bare_parse`),
  which is the correct graph here: it is the one whose `memoized_call` is under study.

---

## Furthest-Position Error Diagnostic

When a parse fails, the standard PEG error message reports the position where the OUTERMOST failing rule started — which is often megabytes shallower than the actual defective construct. pgen's `furthest_position` tracking augments every error message with the deepest byte position any branch reached during the parse (even on backtracked branches).

**Example error message:**
```
Parser did not consume full input at position 113637
  [furthest_position=643297, +529660 bytes deeper than surface position]
```

Field meanings:

| Field | Meaning |
|---|---|
| `position 113637` | Where the outermost failing rule started — often uninformative. |
| `furthest_position=643297` | The deepest byte any branch reached. The actual defective construct lives at or near this position. |
| `+529660 bytes deeper` | How much deeper the real failure is than the surface position. Large delta = "the real bug is far from where the error appears." |

**To find what's at `furthest_position`:**

```bash
# Get the byte offset from the error, then map to a line:
FURTHEST=643297
head -c "$FURTHEST" file.sv | wc -l
# Now sed to that line +/- a few:
sed -n '19880,19895p' file.sv
```

### Every family carries it — and the story of why that sentence had to be earned

The diagnostic is on for **every registered grammar**: SystemVerilog, the SystemVerilog
preprocessor, VHDL, regex, JSON, EBNF, both `rtl_*` subsets, both annotation DSLs, and the
`scratch` slot. One shared helper in `rust/src/parser_registry.rs` decorates the error on all
twelve own-parser detail paths, so a grammar family added tomorrow inherits it without anyone
remembering to wire it.

That was not always true, and the gap is instructive. The augmentation began life as an inline
block inside the SystemVerilog path and was hand-copied once to `scratch`. A copied block cannot
generalize, so ten families kept reporting only the shallow surface position — while the
documentation described the diagnostic as universal.

The damage lands hardest on grammars whose entry rule is a flat item list. `vhdl_file :=
design_unit*` cannot fail "inside" anything: when an item does not parse, the quantifier simply
stops, and the reported position is the byte where that item *began*. Measured on one OSVVM
source file:

| | byte | source | what it tells you |
|---|---|---|---|
| surface position | 1651 | `package Axi4ComponentPkg is` | nothing — just where the item list stopped |
| `furthest_position` | 3852 | `AxiBus : view Axi4ManagerView of Axi4RecType ;` | the VHDL-2019 mode view indication the grammar has no rule for |

2 201 bytes and 58 source lines apart, on a single file. Multiplied across a corpus the difference
is categorical rather than incremental: stuck-point *clustering* of a rejection population keys on
this byte offset, so with only the surface position a 9 689-file VHDL rejection population collapses
into two meaningless buckets (`package … is` and `architecture … of … is`), and with it the same
population sorts into ranked, nameable defect classes.

**One honest exclusion:** `builtin_semantic_annotation` is parsed by the bootstrap
`UnifiedSemanticAST::parse_bootstrap` rather than a generated parser, so it owns no parser object
and has no furthest position to report.

**Rejection signatures ignore the decoration.** The clustering key used by the duality-break hunter
(`normalize_rejection_signature`) strips the ` [furthest_position=…]` bracket before collapsing digit
runs to `#`. A signature is meant to name a failure *class*, and once digits are normalized the
bracket is a constant suffix that discriminates nothing — so stripping it costs no precision and
makes signatures stable whether or not the diagnostic is present.

### When this matters most

For PEG grammars, "did not consume full input at position N" can be deeply misleading. Without furthest-position, finding the real bug typically requires ~10-15 bisection iterations on the failing input. With it, the right line is one diagnostic run away.

**Always on** — no flag required. The cost is one `max` update per rule entry (~1-2 nanoseconds, no atomics, monotone — never restored on speculation).

---

## Predicate Self-Explaining Trace

Semantic-annotation predicates (`@predicate { name: ..., args: [...], phase: ... }`) can reject branches at parse time. When this happens, the trace explains the verdict clearly.

At `--trace high` (or `--trace`), every branch-predicate evaluation emits a one-line verdict:

```
🛡️ predicate 'lacks_fact_attribute_equals' PASSED branch 2/3 of rule 'scoped_or_hierarchical_tf_identifier'
🛡️ predicate 'has_fact' REJECTED branch 1/3 of rule 'method_call_initial'
🛡️ predicate 'X' REJECTED branch K/N — reason: at least one $reference could not be resolved (unresolved args: [...])
🛡️ predicate 'X' INAPPLICABLE (treated as no-op) branch K/N
```

The four possible verdicts:

| Verdict | Meaning |
|---|---|
| `PASSED` | Predicate returned `Some(true)`; branch is committed. |
| `REJECTED` | Predicate returned `Some(false)`; branch is discarded. |
| `INAPPLICABLE (treated as no-op)` | Predicate returned `None`; branch proceeds as if no predicate were attached. |
| `REJECTED ... reason: at least one $reference could not be resolved` | The predicate's arguments couldn't be resolved against the current parse content (typically a `$path.to.field` reference that didn't match the produced shape). Treated as rejection. |

At `--trace debug`, additional context lines show:

```
   ↪ resolved spec: lacks_fact_attribute_equals [String("type_name"), String("uvm_pkg"), String("declaration_family"), String("typedef")] | phase: Branch | view: Shaped
```

### When this matters

If a parser rejects valid input and you suspect a `@predicate` is the cause, run with `--trace high` (rule-scoped via `--trace-rules <suspect>` to keep volume down). The trace will tell you exactly which predicate rejected which branch, with what resolved arguments. No source-spelunking needed.

---

## Workflow Recipes

### Recipe 1: Parser hangs or runs slowly

```bash
# Step 1: identify which rules dominate
timeout 30 parseability_probe --parse <grammar> file.sv \
  --dump-rule-call-counts 30 \
  --dump-rule-call-counts-exclude "trivia,identifier,lparen,rparen,semicolon,comma,dot"

# Step 2: dashboard tells you the top-N rules. Pick suspects, drill in:
timeout 30 parseability_probe --parse <grammar> file.sv \
  --trace-rules <suspect-rule-1>,<suspect-rule-2> \
  --trace --trace-log-file dbg.log

# Step 3: inspect dbg.log for the actual call pattern
sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' dbg.log | grep -E "🚪|❌|✅" | head -100
```

### Recipe 2: Parser rejects valid input ("did not consume full input")

```bash
# Step 1: get both positions from the error message:
parseability_probe --parse <grammar> file.sv 2>&1 | tail -1
# Example output:
#   Parser did not consume full input at position 113637
#     [furthest_position=643297, +529660 bytes deeper than surface position]

# Step 2: map furthest_position to a line:
FURTHEST=643297
LINE=$(head -c "$FURTHEST" file.sv | wc -l)
echo "Defect locus: line $LINE"
sed -n "$((LINE - 3)),$((LINE + 3))p" file.sv

# Step 3: minimal repro the syntax you see and feed it through:
echo "the_minimal_repro" > /tmp/repro.sv
parseability_probe --parse <grammar> /tmp/repro.sv
# If it fails on the minimal repro: bug is localized.
# If it passes: the bug is contextual — bisect what came before.
```

### Recipe 3: Predicate-rejection mystery

```bash
# Step 1: trace high, scoped to the suspect rule:
parseability_probe --parse <grammar> file.sv \
  --trace --trace-rules <suspect-rule> \
  --trace-log-file dbg.log 2>&1 | tail -1

# Step 2: look for the predicate verdict lines:
sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' dbg.log | grep '🛡️'

# Step 3: if the verdict says "could not be resolved", look at the
# unresolved arg's $reference — it tells you which field path the
# predicate expected but couldn't find. Common cause: a sub-rule
# without an explicit `-> {field: ...}` transform whose result
# doesn't have the field the predicate's $path expects.
```

---

## Library Plumbing (`--lib-in`, `--lib-out`)

Two flags (introduced in `SV-EXH-PROOF.3.3.4.a` MVP-0) wire the `@import_from_library` / `@export_to_library` directives to disk:

```bash
# Read imported artifacts from <dir>/<kind>/<name>.facts.json:
parseability_probe --parse <grammar> file.sv --lib-in path/to/artifacts/

# Write exported artifacts to <dir>/<kind>/<name>.facts.json:
parseability_probe --parse <grammar> file.sv --lib-out path/to/artifacts/

# Multi-file parse with prior-file artifacts feeding the next file:
parseability_probe --parse <grammar> file1.sv --lib-out artifacts/
parseability_probe --parse <grammar> file2.sv --lib-in artifacts/
```

Both default to `None` (no library I/O), keeping single-file behaviour byte-identical to runs without these flags.

---

## Preprocess→Parse In One Command (`--preprocess`)

Real SystemVerilog is parsed **after** preprocessing, and a rejection in expanded text names a
position in a file that exists nowhere on disk. `--preprocess` (`SVPP-EXPANSION.3`) runs PGEN's
SystemVerilog preprocessor on the input in-process, parses the expanded text, and maps a
rejection's `furthest_position` back through the preprocessor's source map:

```bash
parseability_probe --parse systemverilog top.sv --profile sv_2017 --preprocess \
    --include-dir path/to/includes --symbol UVM --unit-file defines_first.svh
# parse_full passed for grammar 'systemverilog' on 'top.sv' [preprocessed]

parseability_probe --parse systemverilog top.sv --profile sv_2017 --preprocess
# Error: parse_full rejected sample … at position 12 [furthest_position=42, +30 bytes deeper
#        than surface position] [origin=inc/bad.svh:3:11]        ← the INCLUDED file and its line
# … [origin=top.sv:4:13]                                          ← a MACRO expansion names its USE line
```

- `--include-dir DIR`, `--symbol NAME[=VALUE]` and `--unit-file F` are the compilation context and
  `--stage-opt KEY=VALUE` the family's own options — the same flags `ast_pipeline --preprocess
  systemverilog` takes (`ENGINE-UNIVERSAL-SERVICES.113`; the pre-`.113` `--sv-…` spellings are
  accepted through release `1.0.247` with one deprecation line each); repeatable, ordered, and
  refused without `--preprocess`. A grammar whose family declares no stage refuses `--preprocess`
  naming the families that do. `--lib-in` / `--lib-out` compose unchanged.
- Three exit codes: `0` accepted, `1` rejected by the parser, **`3` the preprocessor refused the
  input** (`preprocess_failed …` on stderr) — the parser never ran, so a corpus lane can keep the
  two populations apart.
- `PGEN_REPORT_PREPROCESS=1` prints one `preprocess: …` summary line (opt-in, because
  `stimuli/run_external_corpus.sh` captures the probe's stderr as a measurement column).
- `--parse-dump-ast[-pretty]` under `--preprocess` dumps the AST of the **expanded** text.

The full account — what the context means, IEEE 1800-2017 §22.5.1 on the compilation unit,
the source-map rule, what the pipeline does on the real corpora today — is the SystemVerilog
parser book's chapter *The Preprocess→Parse Pipeline*
(`docs/systemverilog_parser_book/src/preprocess-parse-pipeline.md`).

---

## Which Parser Is In This Binary? (`--parser-fingerprint`)

The probe is an **untracked build artifact**. Its path says where it is; nothing about the path
says which generated parser is compiled into it. That distinction stops being academic the moment
you build an experimental arm:

```bash
$ parseability_probe --parser-fingerprint
{"pgen_parser_fingerprint_version":1,"parsers":{"json":"23771e6d31c00e…","regex":"493a6634494852…","return_annotation":"2beeb1aba74832…","semantic_annotation":"2eb532e35b3633…","systemverilog":"3d95ef8534e2d5…", …},"absent":[]}
```

Each value is the **sha256 of the generated parser source this binary was compiled against**,
computed by `rust/build.rs` — which already declares `cargo:rerun-if-changed` for every parser it
resolves, so it re-runs exactly when one moves — and published as `PGEN_<FAMILY>_PARSER_SHA256`.
⭐ **The population is DERIVED, not listed** (`ENGINE-UNIVERSAL-SERVICES.112` slice 2 / `.113`;
`.45` closed on it): `build.rs` fingerprints every `generated/*_parser.rs` it resolves in the same
loop that registers it — the two annotation parsers included, which a hand-written list of nine once
missed while reporting `absent: []` — and the `ebnf` seed joins under `ebnf_dual_run`. So a family
with no generated parser on disk is not registered at all and appears in **neither** list; `absent`
names a registered row that is its own artifact and that `build.rs` could not hash — *"not measured"*
and *"wrong parser"* are different answers and must not look alike. The two built-in annotation
rows (`builtin_return_annotation`, an alias of `return_annotation`'s row, and the bootstrap
`builtin_semantic_annotation` surface) are supported by `--supports` and carry no digest of their
own, so they are in neither list by design; the unit test
`parser_fingerprints_cover_every_own_artifact_row_and_nothing_else` holds the report two-sided
against the registry on every run of the library suite.

Compare it against the tree with:

```bash
python3 stimuli/sv/corpus_parse_cost.py --verify-probe-fingerprint
#   exit 0 = the probe embeds the parser on disk
#   exit 1 = it does not          exit 3 = NOT EVALUATED (no probe built)
```

### Why this exists

`PARSE-COST-RATCHET`'s baseline pins four inputs — the grammar, the generated parser, the
instrument, and a digest over the sampled corpus files. All four are **sources**. The numbers are
produced by the probe, which nothing hashed. With a release probe on disk built from an arm that
suppressed left-recursion guard emission, the gate reported a fresh baseline while
`nm … | grep -c _lr_guard` read `0` against a pinned parser declaring `6`.

The gap failed in the **passing** direction, which is why it is now a refusal rather than a note in
a document: measured on four sampled files, that binary reports **762,345** rule entries where the
shipped one reports **11,240,430**. A ratchet breaches on a *rise* — a fall reads as an improvement
worth promoting, so the wrong binary invited a rebaseline that would have lowered the ratchet
permanently to a number no real parser produces.

Every measuring mode of the cost instrument is now gated on this fingerprint. To measure an
experimental arm deliberately, set `PGEN_PARSE_COST_ALLOW_PROBE_MISMATCH=1`: the refusal becomes a
warning and the mismatch is stamped into `advisory.json`, so the result cannot later pass for a
baseline. The gate strips that variable from the environment — the path whose output becomes the
tracked reference does not get an escape hatch.

---

## Environment Variables

| Variable | Purpose | Accepted values |
|---|---|---|
| `PGEN_TRACE_VERBOSITY` | Trace verbosity (overridden by CLI but consulted when CLI doesn't specify) | `none`, `low`, `medium` (or `med`), `high`, `debug` (or `trace`), `off`, `0`-`4` |
| `PGEN_PARSE_DUMP_AST_MAX_BYTES` | Default for `--max-bytes` | Positive integer |

> **For certificate-coverage `UNKNOWN` diagnosis** (why a rule is not witnessed —
> dead rule vs reach gap vs store-gate rejection), the relevant env vars
> (`PGEN_CERT_COVERAGE_DUMP_ALL`, `PGEN_CERT_COVERAGE_DEBUG_PROBES`,
> `PGEN_REACH_PATH_DUMP`, the `PGEN_WITNESS_*` knobs) and the systematic 3-step
> protocol live in the companion chapter
> [Diagnostic & Debug Toolbox](diagnosing-unknowns.md). Use the predicate
> self-explaining trace above as its Step 2.

---

## Cost / Performance

Quick reference for each debug feature's runtime cost when **disabled** (the common case):

| Feature | Cost when off | Cost when on |
|---|---|---|
| `--trace` | Zero (single bool check per log site) | Significant (hundreds of MB of output on real inputs) |
| `--trace-rules` | Zero | Same per-line cost as `--trace`, but volume scoped to listed rules' call-trees (~100-1000× less than full `--trace`) |
| `--dump-rule-call-counts` | Counter increment (~1 ns per rule entry, always-on) | Same counter cost + dashboard thread (~1 wakeup per 250 ms) |
| Furthest-position tracking | One `max` update per rule entry (~1-2 ns, always-on) | Same — no flag |
| Predicate self-explaining trace | Zero (gated by `--trace`) | Bundled with `--trace` verbosity |

**Always-on cost summary:** per rule entry, the parser does (1) a `fetch_add` for the call counter, and (2) a `max` update for furthest_position. Together: ~2-3 nanoseconds per rule entry. For a 22,000-call parse, that's ~50-70 microseconds total — undetectable.

---

## Related Documentation

- The [CLI and Workflows](cli-and-workflows.md) chapter covers the broader pgen tooling landscape.
- The [Annotation System](annotation-system.md) chapter explains `@predicate`, `@emit_fact`, and the other semantic-annotation directives that the trace surfaces.
- The [Semantic Store: Parser Memory](semantic-store.md) chapter explains the facts/scope model the predicates query.
