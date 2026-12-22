# Developer Architecture

> **Part II · Inside PGEN.** From here on, the book is for contributors who modify
> PGEN's internals. It explains *how the engine works* in depth (in prose, not pasted
> Rust — the [Source Map](source-map.md) points to the code for the last 100%). If you
> only *use* PGEN, you do not need Part II — Part I has everything you need.

Once you move past user-facing commands, the next step is understanding how the Rust-first platform is organized.

## Parsing Model — where PGEN stands (PEG, Packrat, data-dependent)

PGEN is a **packrat-memoized, data-dependent (stateful) Parsing Expression Grammar (PEG)
parser-generator** — in the same family as SPEG / Nez / data-dependent grammars, with
automatic left-recursion elimination, synthesized-attribute return annotations, and a
semantic store. The three terms:

- **PEG** (Ford, POPL 2004): a *recognition-based* grammar. Alternatives use **ordered
  choice** — the first matching alternative commits, so a PEG is **never ambiguous** (unlike
  a CFG used by yacc/bison/ANTLR). It has greedy/possessive repetition and **syntactic
  predicates** `&e` / `!e` (unlimited lookahead that consumes nothing). PGEN takes the PEG
  *determinism* property — every choice has exactly one winner, so a grammar is never
  ambiguous — but **selects that winner by a branch tournament, not by first-match commit**.
  ⚠️ **Do not read `|` as "first alternative wins":** the default `@branch_policy` is
  `longest_match` (every alternative is tried and the one consuming the most input wins;
  ties go to the earlier alternative). Classical PEG first-success commit is available, but
  only when a rule asks for it with `@branch_policy: ordered`. Measured, on the discriminating
  input `start := "a" | "a" "b"` against `"ab"`: the default **accepts** (the longer
  alternative wins), `ordered` **rejects** (it commits to `"a"` and strands the `b`). The
  `&`/`!` predicates and the greedy/possessive repetition are faithful PEG.
  - This distinction is load-bearing, not pedantic: two `--lint-grammar` deadness verdicts
    were unsound until they were made policy-conditional, precisely because they reasoned
    "PEG commits to the first success". See *Grammar Well-Formedness* (the A2.2/A2.3/A2.4
    corrections), the per-policy row table in *The Parse Harness*, and the grammar-author's
    treatment in the `ebnf` parser book's *Rules and Expressions* chapter.
- **Packrat** (Ford, ICFP 2002): the **linear-time *implementation* of a PEG** via
  memoizing every `(rule, position)` result, which eliminates PEG's worst-case exponential
  backtracking. PGEN does this (its `MemoEntry` cache). Packrat assumes a **pure** parse
  function.
- **Data-dependent / stateful PEG** (SPEG, Nez, Yakker): a PEG extended with parse-time
  **state** — a symbol table the grammar consults to decide rules, enabling
  context-sensitivity (e.g. SystemVerilog *type-vs-expression* disambiguation). PGEN's
  **semantic store** (`@emit_fact` + `@predicate`-gated rules + scope tree) is exactly this.
  Because the store makes the parse function *impure*, PGEN attaches a **semantic *delta*** to
  each memo entry and replays it on cache hits (the published-correct fix, Laurent & Mens,
  SLE 2016).

**Left recursion is eliminated for you — direct, wrapper-chained and indirect alike.** The **AST
pipeline's `eliminate_left_recursive_patterns` pass** (always on: the `--eliminate-left-recursion` flag
changes nothing, and no switch turns it off; `ANNOTATION-CONTRACT.10`) runs three stages, each feeding the next:

1. **Direct inline recursion is normalized into the wrapper shape.** A flat
   `expr := expr "+" term | term` — the way every language standard's Annex A writes it — has its
   left-recursive alternatives hoisted into synthetic rules so the wrapper planner can see them
   (`normalize_direct_left_recursive_alternatives`, `GRAMMAR-WELLFORMED.A2.5`). Before that, such an
   alternative reached codegen intact and was *dead code* the runtime guard rejected.
   ⭐ Both this stage and stage 2 ask **one** question — *is this alternative left-recursive, inline
   or through a single wrapper hop?* (`alternative_is_left_recursive`) — and they used to answer it
   differently: stage 1 saw only the inline shape, stage 2 only the one-hop shape. A rule mixing the
   two, `expr := expr "+" term | mulwrap` with `mulwrap := expr "*" term`, therefore escaped **both**
   guards: it derives nothing, so it must be reported as non-terminating where the author wrote it,
   and instead the pipeline hoisted a synthetic rule and reported the error against *that* name
   (`ENGINE-UNIVERSAL-SERVICES.23`). Sharing the predicate is what makes the two stages agree by
   construction. The predicate is deliberately **one hop**, matching what stage 2 can actually
   eliminate — a longer cycle is stage 3's subject and `--lint-grammar`'s `left_recursion_unhandled`.
2. **Wrapper chains are eliminated** — `X := seed | W`, `W := X suffix` becomes
   `X := X_lr_base ( X_lr_suffix )*` (`detect_left_recursive_chain_plan`).
3. **Indirect routes are eliminated** — `X := … A …`, `A := … B …`, `B := … X …`, where the cycle
   spans many hops, becomes the same `X_lr_base ( X_lr_suffix )*` plus one sheared **clone** per
   intermediate on the route (`ast_pipeline::indirect_lr_elimination`,
   `ENGINE-UNIVERSAL-SERVICES.13`). The pass applies each plan to a copy and re-runs the
   left-recursion lint before committing, so a plan that would only half-shear a cycle is refused
   with the surviving path named rather than shipped.

Every stage's rewrite is **folded back through the author's return annotations** at AST
construction, so an eliminated rule returns the declared left-nested AST and is indistinguishable
from a hand-written one — one shared implementation (`ast_pipeline::lr_chain_fold`) called by both
codegen graphs and the interpreter (`ENGINE-UNIVERSAL-SERVICES.8`; see *The Annotation System*).
For an indirect route the hops' annotations are *composed* into a single per-iteration template, so
that one fold covers a whole route without changing.

⛔ **Three bounds worth knowing.** A hop with a residual and no return annotation is **refused** (its
undeclared value is the engine's default shaping of the whole alternative, which no template can
reproduce — annotate it). A cycle whose closing path re-enters a rule already on the route, or runs
through a nullable prefix, a quantifier or a group, is outside the route walk and is refused loudly.
And — the one that decides the most in practice — a rule can absorb a chain only if **nothing that
outlives the rewrite can be starved by its new greed**, transitively: an alternative that is a bare
reference forwards consumption as well as shape, so a holder that never names the base rule can
still lose. See [Grammar Wellformedness](grammar-wellformedness.md).

For operator grammars a **precedence cascade** — loosest→tightest `head tail tail*` levels with
named tail rules and `-> $1` passthroughs — remains the idiom that keeps the AST faithful to
operator precedence, and it is what PGEN's expression grammars use (e.g. `constant_expression`).
⚠️ It is no longer a *workaround* for a missing capability, and it is not free: a cascade puts a
residual after the rule it recurses on, which is exactly the shape that starves chain absorption.
That is why SystemVerilog's SVA property knot is still uneliminated
(`ENGINE-UNIVERSAL-SERVICES.15`) — though the same starvation also arises from the LRM's own
`casting_type := … | constant_primary` / `cast := casting_type ' ( expression )` factoring
(`.17`), so it is a property of the SHAPE, not of hand-writing. Write the cascade when you want the
precedence; write the flat rule when you want the engine to do the work.

Two consequences worth remembering:

- Because it's a **PEG**, *alternative order is meaningful* — an earlier alternative can
  shadow a later one (`a | ab` makes `ab` unreachable). PGEN ships a shadowing lint for this.
- Because the store makes packrat **stateful**, the textbook linear-time guarantee is *not*
  automatic — verifying and preserving near-linear time under state is an explicit,
  tracked correctness concern (see the parser termination work).

## Repository Layout

The canonical path inventory. This chapter is its **only** home: per the
[PGEN README Stability Policy](../../reference/PGEN_README_STABILITY_POLICY.md), the
README carries architecture *at a glance*, and the exhaustive inventory lives here.

All paths are **relative to the repository root** — the root may be moved or relocated
to another filesystem without affecting the project.

### Grammars and generated output

| Path | What it holds |
|---|---|
| `grammars/` | EBNF sources (`*.ebnf`) — the single source of truth for every deliverable parser |
| `grammars/builtin_return_annotation.ebnf`, `grammars/builtin_semantic_annotation.ebnf` | bootstrap-safe annotation grammar contracts that break the annotation-parser chicken-and-egg cycle |
| `grammars/scratch/scratch.ebnf` | the **parse-harness scratch slot** — a blessed throwaway probe grammar whose body you overwrite freely to run an arbitrary grammar's input through the whole `parseability_probe` toolbox. See [The Parse Harness](parse-harness.md) |
| `generated/` | pipeline-output artifacts (parser sources, AST JSON dumps, return-annotation inventories) consumed by compile-time includes. ⛔ **Not tracked in git** — regenerate with `make -C rust SHELL=/bin/bash regenerate_generated_parsers` (see [The Gate Flow](gate-flow.md)) |
| `rust/target/generated_logs/` | scratch generation/debug logs, kept out of `generated/` |

### Rust surfaces

| Path | What it holds |
|---|---|
| `rust/src/` | the Rust AST pipeline, generators, parser registry, embedding API |
| `rust/build.rs` | compile-time generated-parser include-path resolver; emits *relative* `include!(env!(...))` paths so clean checkouts and relocated worktrees never depend on absolute filesystem paths |
| `rust/scripts/` | executable quality gates and policy runners |
| `rust/config/branch_protection_policy.json` | the tracked minimum branch-protection required-check contract |
| `rust/test_data/grammar_quality/` | gate contracts, corpora, deterministic case manifests |
| `rust/docs/` | Rust-specific architecture/API/test docs |

### Phase S bootstrap crates

| Path | What it holds |
|---|---|
| `rtl_const_expr/` | standalone constant-expression parser/evaluator baseline crate, including dotted and package-qualified (`pkg::NAME`) identifier lookup. Paired with `grammars/rtl_const_expr.ebnf` |
| `rtl_frontend/` | synthesizable-RTL frontend baseline crate wired to `rtl_const_expr`. Paired with `grammars/rtl_frontend.ebnf` and a curated generated-contract gate |

⭐ The **capability detail** for these two crates — which SystemVerilog constructs are
covered, which contract version is released, what the curated manifest proves — is
deliberately not duplicated here. It moves with the code, so it lives with the code's
own contract: `docs/contracts/` and `docs/rtl_frontend_parser_book/`, with live status
in `docs/book/src/roadmap-and-live-status.md`.

### External corpora and stimulus sources

| Path | What it holds |
|---|---|
| `regex_corpus_bundle/` | PCRE2-first regex corpus acquisition/inventory; immutable upstream snapshots kept separate from normalized corpus/oracle outputs |
| `json_corpus_bundle/` | the external test-corpus surface for the `json` parser — a vendored JSONTestSuite snapshot plus a reproducible runner and a measured characterization |
| `stimuli/generators/anvil/` | **ANVIL** (submodule) — a random by-construction generator of synthesizable SystemVerilog, the independent stimulus source for the `rtl_frontend` / `rtl_const_expr` families. Its validity model is architecturally independent of any grammar, and it is byte-reproducible per `(seed, knobs)`. ⛔ Deliberately **not** under `stimuli/*/subs/`: everything there is a vendored *corpus*, and ANVIL is a *generator* |

### Language-reference workspaces

| Path | What it holds |
|---|---|
| `docs/systemverilog/2017`, `docs/systemverilog/2023` | SV LRM conversion workspaces |
| `docs/vhdl/2019` | VHDL LRM conversion workspace |
| `docs/verilog/2005` | Verilog LRM conversion workspace |
| `docs/tcl/md/tcl.md` | local Tcl syntax note for the pending SDC/Tcl-shaped PNR lane — reference input only, not a shipped grammar |

The extracted and profiled grammar snapshots those workspaces produce
(`grammars/systemverilog_2017_lrm_extracted.ebnf`,
`grammars/systemverilog_2023_lrm_extracted.ebnf`,
`grammars/verilog_2005_lrm_extracted.ebnf`, and the profiled synthesis artifacts) are
retained in `grammars/` for regeneration traceability.

### Documentation and tooling

| Path | What it holds |
|---|---|
| `docs/book/` | this book — the curated live mastery surface |
| `docs/contracts/` | downstream parser integration contracts, the issue-reporting protocol, the released-parser bug ledger |
| `docs/reference/` | normative specs, matrices, closure roadmaps, release and README policy |
| `docs/tasks/`, `docs/decisions/` | task trees (layer B) and durable decision records (layer C) |
| `tools/`, `perl/` | conversion/extraction workflows and the legacy EBNF-to-JSON path still used in the hybrid flow |
| `tests/` | test how-to and test guides |

## Core Areas

### Rust AST pipeline

This is where grammar AST transformation, parser generation, stimuli generation, and CLI flows come together.

### Generated artifact policy

⚠️ **Corrected 2026-07-30 (`README-POLICY.1`).** This section previously read
*"Generated artifacts are tracked on purpose"*. That is false and was measured so:
`git ls-files generated/` returns **0 files**. `generated/` is **untracked**, and a
clean checkout must run `make -C rust SHELL=/bin/bash regenerate_generated_parsers`
before the crate will build with `--features generated_parsers` — `rust/src/lib.rs:72,78`
include the two annotation parsers by literal path with no `has_generated_*` cfg, so
their absence is a hard rustc error rather than a disabled feature.

What *is* true, and what the stale sentence was reaching for, is the property below:
reproducibility does not come from tracking the artifacts, it comes from the generator
being deterministic.

For that reproducibility to hold, **code generation is deterministic**: regenerating a parser
from the same grammar source (to the same output path) produces byte-identical output, so the
"regenerate twice, compare SHAs" check is meaningful. This
requires the generator to emit every *derived* collection in a **canonical order** rather than in
`HashMap` iteration order, which is randomized per process. The per-rule semantic-directive
registries the generated parser builds (`directives_by_rule`, `branch_directives_by_rule`,
`fact_kinds`) are therefore emitted **key-sorted**. Without that, a grammar carrying many semantic
annotations — SystemVerilog (dozens of store-gated rules) or regex — would regenerate to different
bytes on every run *even though the parser's behaviour is identical*, defeating byte-identity as a
no-regression signal. The order is purely a source-reproducibility property: the runtime is
order-insensitive (the generated parser re-inserts these into its own map), so the canonical emission
changes nothing about how the parser parses.

#### What Git holds, and what it never holds (the rule of 2026-11-18)

The director's rule for every project he directs: *"Generated artifacts must never be Git tracked, committed, or otherwise
stored in version control"*, and *"previous tracking does not exempt an artifact"*. Git holds what a person wrote and the
inputs nothing here can write again; everything else is regenerated. The record of the rule and of each decision taken
under it is `docs/decisions/project_generated_artifacts_stay_out_of_git.md`.

**The test, applied to every tracked file: does a tracked command write its bytes?** The evidence is the line of the
script that opens the file for writing. Four answers:

| class | what it means | examples | what happens to it |
|---|---|---|---|
| **generated** | a command writes the whole file | a generated parser; a built book under `docs/*-html/`; a census page; `stimuli/sv/characterization/adjudication_manifest.tsv`, which the adjudicator writes on every run; the five `stimuli/sv/pipeline_context*.tsv` tables | never staged; where it is still tracked, its tracking is removed and it is ignored |
| **mixed** | a person wrote the file, and a command writes a block inside it | a book page with a `<!-- BEGIN DERIVED` block (the table of doctrines, a family's status block, a grammar reference); a contract whose `identity` block a gate stamps | committed with its block current for now; the block is generated content and is to leave the file |
| **authored** | a person wrote it | source code, a grammar, a script, a book chapter, a contract with its budgets and expected totals, a table of decisions kept by hand | kept |
| **input** | nothing here can write it again | a test text, a list of test cases with the expectation written for each, a vendored corpus, a standard's text | kept |

Two cases need a sentence each. *A value copied by hand is authored*, even when a tool printed it first: the person who
pasted it owns the claim, and no command writes it again. And *a command a person runs only to adopt a value acts as that
person's hand*: lowering a ceiling with `scripts/check_engine_neutrality.sh --rebaseline`, or refreshing the allow-list of
`make differential_refresh_baseline`, records a decision. A command that a gate or a release chain runs by itself is
different: what it writes is an output, whatever reads it afterwards. A baseline a gate stamps and then reads back is
an output.

**Two tools.**

```bash
python3 scripts/check_generated_artifacts.py                # the commit hook: refuses a generated file in the staged set
python3 scripts/check_generated_artifacts.py --all-tracked  # counts the generated files Git still tracks
python3 scripts/tracked_inventory.py                        # every tracked file in one class, with the rule that put it there
python3 scripts/tracked_inventory.py --list mixed           # the files of one class, or of one rule
```

The hook reads the staged blobs, so a file added by force past an ignore rule is seen. The inventory's first rule is
the hook's own list: the two cannot disagree about a generated file, and their two counts are one number. Each of its
other rules states its evidence, and a class it has not read file by file is called `unread`, by name, never guessed.

**Where the adoption stands (2026-11-19, `REPO-HYGIENE.3`).** The inventory reads 6,109 tracked files and leaves none
unclassified and none set aside as "still to be read". Seven generated files are still tracked: a compressed measurement that is read with its evidence bundle;
the four files of an audit made on 2026-08-10 that two instruments still read and no release step writes again (its
owner is the task `SV-CORPUS-GRAD.61`); and the two result files of a stack-cost measurement of 2026-08-30 and
2026-08-31, from which a check derives figures this book publishes (they leave with the record that names them). 6
files are mixed (1 page, 5 records): a block a script writes still sits inside a file a hand wrote. Five writers have
moved out: the doctrine roster's block, the svpp book's durations table, the ten Grammar Reference chapters, the svpp
contract reference's 67 blocks and the eleven family status blocks are empty in their pages and are rendered when the
book is built
([Derived blocks](documentation-model.md#derived-blocks-rendered-when-the-book-is-built)). Out of Git already: the ten built books, the Knowledge
Map, the bundles' readings, the 15 pages and records a release chain writes again, the output directory of an old
test (15 files), the grammar extracts and one report that tools derive from the standards' text (10 files; the text
itself stays, it cannot be written again without the IEEE documents), the regex corpus's 7 derived files (rebuilt
from the vendored test data in under a second), six census pages that scripts write, the three tables and one page that count how much of the corpus has a
verdict (the check that reads them rebuilds them on every run, and writes one that is missing), the five files of the
parse-cost baseline (below), the two tables and the page that compare the two editions of the standard on the corpus (each
is written again by its own tool when it is missing), the same comparison's two tables under the preprocessor, the five
files of the audit of the rows nothing can yet judge (two steps of a release write them), and the 20 tables and pages of the SystemVerilog and VHDL corpus
lanes (the corpus answer key among them: the adjudicator writes it on every run, and
the decisions it applies live in its source and in three tables kept by hand). Nothing is pushed until the adoption
is complete. What happens to the history that still holds the old copies is decided, below.

**What stands in for a table that left Git.** A release must still prove that the corpus results it compares with are
the previous release's. Git holds one line per release for that
(`docs/tasks/artifacts/sv_corpus_grad/svpp_release_readings.tsv`): the checksum of each of the 20 result files that
release left. The comparison refuses a copy that does not match all 20.

**The parse-cost baseline: Git holds the adoption, not the measurement.** The parse-cost check (a *ratchet*: a
measured cost may fall and may never rise unnoticed) compares a new measurement with a *baseline*, the measurement
that was last accepted as the reference. The baseline is two tables, a page and a timing file that the measuring
script writes, so they are local files. What Git holds is one line per *adoption*
(`docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/adopted_baselines.tsv`): the day, the checksums
of the four inputs the cost is an exact function of (grammar, generated parser, measuring script, sampled files), the
three totals that may not rise, and the checksums of the baseline's files. Three things follow. The check can say
whether the baseline still describes the tree on a checkout that has none of the files. A local file that is not the
one the line names is refused: it is not the baseline, whatever it contains. And a new measurement of an unchanged
tree writes the missing files back, because it reproduces them byte for byte (measured before they left Git). An
adoption is a deliberate command; it writes the files and appends the line together, and the commit of an adoption
is that one line.

**The evidence folders keep what a person wrote.** Each task keeps a folder of evidence under
`docs/tasks/artifacts/`. Git holds its scripts, its hand-written pages, its inputs and its hand-kept lists. What a run
of those scripts wrote (a benchmark's output, a sweep over the test corpus, a profiler's capture, a log) stays on the
machine that ran it. These saved outputs are declared, one line per file, in a single ignore file in that folder,
which Git, the commit check and the inventory all read; no file is declared by its extension. 1,348 are out so far
(115 MB): each was read, the largest folder file by file and the rest by rules that need a writer in evidence (the
first line is one only a tool writes and the file holds no sentence, or every sentence in it is printed by a tracked
script, or a script of its own folder writes it), and the last 225 line by line. Thirteen files that looked like
outputs were found to be a person's work and stay: six notes, some with pasted output, and seven inputs. And
the question is now asked when a file arrives: the commit check refuses a new data file in an evidence folder until
its author has said which of the two it is. A page in the folder
(`docs/tasks/artifacts/README.md`) says where a saved output that a task cites can still be found, and that one that
is gone is not made again to look like the old one.

**What a person keeps is declared too, one row per file.** A note, an input or a hand-kept list often has a data
file's name, and a note with pasted output opens with a tool's own line: nothing in the file's name or first line says
that a person keeps it. So each such file has one row in `docs/tasks/artifacts/HAND_KEPT.tsv`, written by a person who
read the file: its path, its kind, and what it is in a few words. Three of its rows:

```text
path                                                        kind      what
carrier_core/battery_summary.txt                            note      a test battery's results summed up in six lines by the person who ran it
engine_universal_services/es96_inline_alt_template/in.txt   input     a one-line text the experiment parses
sv_corpus_grad/store_gate/before_census.json                register  the store-gate counts of two profiles frozen before a change, with the command that counted them
```

There are five kinds. A *register* is a table or a count a person keeps, one row per decision, that a check reads. A
*note* is a person's words: a summary, an analysis, a line saying which two programs were compared. An *input* is a
text or a list a tool reads. A *patch* is a person's code change kept in the form of a diff. A *record* has one line
per event (a release, an adoption, a re-derivation), added by the command that makes the event and never edited:
it is what Git holds instead of the files the event writes. Two tools read the rows.
The commit check refuses a data file that has no row (a new one, and since the last data file was read also any
tracked one: a row cannot be removed while its file stays), a row whose file is no longer in Git, and a row for a file
it calls an output itself; a row it cannot read (a missing cell, an unknown kind, rows out of order) stops the commit.
The inventory gives each file the class of its kind and quotes the row as its evidence. The list has 163 rows today:
113 notes, 17 patches, 16 registers, 13 inputs and 4 records.

Until 2026-11-19 these files were twenty paths written inside the inventory's source code, with one sentence for
all of them. Giving each file its own few words found a mistake: a file that had been kept as a note is printed, line
for line, by a script in its own folder (run again, the script gave the same bytes). It was a saved output, so it left
Git, and nineteen rows remained.

**A patch is asked the same question.** The folders held 18 patch files: a code change written as the lines removed
and the lines added. Each was read (every line classed, and Git asked to parse the file as a patch). 17 are a
person's code: a change that was measured and refused, a change that was reverted, a trial grammar that was never
applied, an arm that a script applies for one measurement and takes back. They are kept, one row each. The eighteenth
was a comparison of two generated parsers, written by the `diff` program: a tool's output under a patch's name. It
left Git, with three empty files that a comparison writes when it finds nothing. So the commit check now asks a new
`.patch` or `.diff` file for its row, as it asks any other data file.

**How the remaining data files are read.** 258 data files were left after the patches. They are read folder by folder
with one small tool that prints, for each file: which scripts and pages name it, what kind of line every line is (a
table row, a sentence, numbers), and every sentence in it, marked with the script that prints that sentence or with
"no script prints it". Four tests decide. A script prints the file's lines or names it as its output: a saved output.
Every line is a tool's and no person's sentence is in it (a log, lines cut from a log): a saved output. A person's
sentences that no script prints: a note, kept, whatever output is pasted under them. A value a person froze and a
script reads: a register, kept. All 258 have now been read. 116 were saved outputs and left Git (each is declared
under a line that names the script that writes it, or says what was read when no script was found): among them four
tables that steps of a release write, which the next release would have left changed. 104 are notes, 6 are inputs
and 5 are registers; one became a record (below). 26 were held back, in three groups, because a check or a release
step reads them and must first be shown to work without them.

Two of the three groups are settled. A release measures the preprocessor parser on every file of the test corpus
and writes nine tables (what it refused, what changed since the release before, which error tests it accepted). Those
nine left Git: a release rewrote them each time. Beside them are four tables a person keeps, which say for each
refused file which sentence of the standard makes the refusal right; those stay, each with its row. The check that
joins the two had a flaw that only shows once the tables are local files: with one of the two written tables missing
it still printed that everything had been judged. It now says *not evaluated* and names the missing table. The other
group was one table that listed, before a past change, which results the change was allowed to move; a script writes
it, so it left Git too.

The third group is settled as well. The check that keeps parsing cost from rising accepts a rise only with a
measurement that explains it, and for three past acceptances that measurement (twelve files) was kept in Git. The
check opens such a measurement only while the accepted rise is the next step from the current reference; the
reference has moved on since (seven later rises were accepted), so nothing can open these again. Nine of the twelve are tables the
measuring script wrote, and left Git. The other three are short notes saying how each measurement was made (the day,
the command, which two programs were compared); those stay. With this, every data file of the evidence folders has
been read and settled: of 280, 140 were script outputs, 139 are kept with a row, and one became a record.

**The 200 pages were read last.** A page can be a script's output too: a summary or a census page that a script
writes whole. Two tests were made independently and agreed on every page. The first asks whether a script names the
page where it writes, or whether the page itself says, in its first lines, that a command writes it. The second asks
who prints the page's sentences: if a script prints at least half of them, or the page is mostly table rows, a
script wrote it. 21 pages met both and left Git (copies of corpus summary pages kept before and after two past
fixes, pages that list groups of refused files, one page about where the test corpus's expected answers come from).
The other 179 are a person's pages. The commit check now also refuses a page whose own first lines say a command
writes it.

The reading of the pages corrected one of this clean-up's own mistakes. One of the script-written pages named its
script, and that script also writes the table next to the page, which had been kept a few hours earlier as "a table
a person wrote". The cause was a tool of the reading that showed only the first three places naming a file; for a
common file name those were other folders' files. The table left Git, every other kept file was checked again by a
stricter search (one more was looked at and was right), and the tool now shows twelve places.

**The test texts, and the last four files.** The evidence folders also hold 655 small texts that parsers are run on
(SystemVerilog fragments, grammars, regular expressions). They were searched for a script that writes them. One
script does: it writes eight pattern files from patterns held in its own source, beside the results it computes from
them. Those eight left Git; the other 647 are inputs a person wrote or copied. Four files elsewhere had been set
aside as "to be read". Two hold the names of three classes the SystemVerilog standard library defines, written by
hand and built into the parser: inputs. One was the per-file results table of the JSON test corpus, which the
inventory had recorded as having no script; the folder's own README names the script. It left Git, and the JSON
parser's book now gives the command that writes it. The last was an empty marker file left by a build step that no
longer exists; it was deleted.

**The dependency lock files are in Git, since 2026-11-19.** The build depends on about 140 libraries. The project
declares, for each, a *range* of acceptable versions; the exact version actually used is written by the build tool
into a *lock file*. That file had been excluded from Git by a rule copied from a common template, so no commit said
which versions it was built with. Measured that day: a fresh copy of the repository would have chosen a newer
version for 81 of those libraries, three of which take part in writing the generated parsers' text. The five lock
files are now tracked. A lock file is written by a tool and is still not a generated artifact in the rule's sense:
no command writes the same file again, because tomorrow's choice of versions is a different one. It is a pinned
input, like a vendored test suite. The commit check now refuses a commit in which a component declares its
dependencies and has no lock file in Git.

**What "read" means, and a correction.** For a moment this page said that every file was in a class "by a rule that
says what was read". That went too far. Two of the inventory's rules class a file by its name alone: a text with a
grammar's or a test input's extension is an *input*, and a file with a programming language's extension is *code*.
Such a rule is right only if no command writes the file. The 1,719 test texts outside the evidence folders have
since been searched for a writer, the same way as the 655 inside. The code files have been read for one thing only:
whether their first lines say that a generator wrote them.

**What that reading found: the first implementation's generated parsers.** The project began as a Perl program, and
its test folder is still in the repository. 48 files in it were parsers that the Perl generators had written, kept
in Git since 2025 and counted as code a person wrote. Each says what it is in its first lines; the generators
themselves are no longer in the repository, so those parsers cannot be produced again. They left Git, with seven
test inputs the Perl input generators had written and two empty files. All of it remains in the history, and the
folder's README now says what the folder is. Nothing in the current build reads that folder. The commit check now
recognises such a parser by its first lines, under any name.

One group was read and kept. Twenty files in the SystemVerilog reproducer bank (small texts that must keep being
accepted or rejected at every release) were written once by a script, in August 2026, to pin seventeen defects
before they were fixed. The script writes such a file only for a defect it can still confirm. The defects are
fixed, so it cannot write them again: they are inputs now.

**A check can read a file from Git's staging area, not from the folder.** One file was found this way.
A check that runs at every commit (it keeps a published table of the book current) reads a small record of
checksums. It does not open the file in the folder: it asks Git for the copy that is about to be committed. An
earlier measurement of "which checks need which files" had moved files out of their folders and run every check; this
check passed that test, because Git still had its copy. So the list of checks that depend on these folders was one
short. The record was also rewritten whole by the last step of every release, which means the next release would
have left a tracked file changed.

It was settled the same day, and not by taking the file out of Git. Without it, the check falls back on counting
commits, so it would have given one verdict on the machine that ran the release (which still has the file) and
another everywhere else. What every copy of the repository needs is one line: the checksums the table was last
derived from. So the file became a *record*: one line per re-derivation, added only when something moved, never
edited; the check holds the tree to the last line and refuses a commit that changes an earlier one. Its page is
*Grammar Certification Status*. The check's own test turned out to be run by nothing and to have one failing case
out of thirteen (it expected a failure that depends on the order of past commits); it is repaired, has 18 cases,
and now runs at every commit.

**History is never rewritten, and every push is read first** (decided 2026-11-19 by the director's delegation;
`docs/decisions/project_unpublished_history_is_published_as_it_is.md`). The files that left Git are still in its
*history*, the record of every earlier commit: removing a file in a new commit does not remove its old copies. This
project does not edit that record, for the commits that are not published yet either. People must be able to see the
whole history, and a commit id that a ledger, a contract or a report has quoted must go on meaning what it meant
(the tracked files cite 639 commits, 2,533 times). So the unpublished commits are published as they are. The
numbers behind that: they would add 23 MB of generated files to the 141 MB the published history already holds, which
is 76 % of everything stored there; taking them out of the unpublished part would change little and cost 154 commit
ids, eight releases among them. Three things make this safe and cheap:

- **A push is read before it goes out.** One tool lists every file content the push would publish for the first
  time and reads each of them. It stops the push when it finds something shaped like a key or a password, or a
  generated file in a commit made after the rule. Git runs it by itself at every push (a *pre-push hook*).
- **A secret is the one thing that is not history.** If one is ever found, the push stops, the secret is revoked,
  and what is done with its commit is the director's decision at that moment.
- **Nobody has to download the past.** `git clone --filter=blob:none <url>` (a *blobless clone*) fetches all commits
  and only the file contents the current tree needs: 37 MB where the complete history is 288 MiB, measured. An old
  file is fetched when someone asks for it.

**A release does not go on over a check that read nothing.** A check that finds a local file missing says `NOT
EVALUATED`, or writes the file, and still ends without error: on a fresh checkout there is nothing to hold it to. In
a release every check must have read its subject. The release driver therefore reads each step's output for such a
line and stops the release there, naming the line; the person running it puts the file back or runs the step that
writes it, and resumes.

**What a reader of a missing file does.** A fresh checkout has none of these outputs. A check that reads one follows
one rule: where the output is a function of tracked inputs and takes seconds, the check writes it and compares; where
it needs a corpus run or a built probe, the check prints `NOT EVALUATED`, names the file and the command that writes
it, and does not block; where the file exists, it is checked as before and a wrong one fails. No check prints a pass
about a file it did not read.

**The corpus conformance check on a fresh checkout.** One check re-measures the whole SystemVerilog test corpus
(16,336 files) and compares the result with the *answer key of the last release*: a table saying, file by file,
whether the parser's verdict agrees with what the corpus expects. That table is a file a release writes, so only
the machine that made the release has it. On 2026-11-19 the check was run for real in a copy of the repository
holding nothing but what Git holds. Three things followed.

- With no answer key the check now measures the corpus and reports the result on its own. Its summary says
  `comparison: NOT EVALUATED`, gives no "no regression" verdict, and exits without error. On the release machine
  nothing changed: the comparison is made, and a regression fails.
- The check used to let the measuring script pick its own settings, which that script copies from the previous
  report. With no previous report it would have used a shorter time limit and a different build of the parser. The
  check now states the settings itself, the same ones a release uses.
- The second of its two measurements reads a list of files that only the first one can produce. The check now
  always produces that list itself, in its own scratch folder, and hands it to the measuring script. It writes
  nothing among the release's files (it used to rewrite one of them on every run, with the same content).

The copy and the release machine then produced the same two result tables, byte for byte. A clone measures what the
release machine measures; what it cannot do is compare with a release it does not have, and it says so.

One of this check's own tests went wrong while it was being written, and the event is recorded here because it
touched a release's files. The check's test is itself tested by planting faults and seeing the test fail. One
planted fault removed a refusal from the measuring script, and the test then ran that script for real: it
overwrote four files of the last release on this machine with a one-line measurement. Three were restored exactly
from copies whose fingerprints the release had recorded; the fourth, a table of timings that no check reads, was
replaced by the same day's timings. The test now asks for something the script cannot do even when its refusal is
broken, and the fault-planting run counts the release files it touched: none.

### Bootstrap and architecture evolution

PGEN still carries history from earlier bootstrap phases, but the active direction is explicit: Rust-first, EBNF-backed, proof-first generation.

## The responsibility boundary and its guard

PGEN's engine serves every EBNF identically. The rule that keeps it so has a testable form
(`ENGINE-UNIVERSAL-SERVICES`, the frame): **a concern belongs to the engine iff it is objectively shared by all
EBNFs — a property of parsing, not of the language parsed; it belongs to the grammar iff it is a fact about one
language.** Both directions can be violated silently: a grammar can hand-compile around an engine gap (the
founding case — three SystemVerilog rules hand-flattened around left recursion while the linter reported the
gap as "handled by PGEN"), and the engine can absorb a language's words (a help string whose example is
`sv_2017`, an API that types a family's profiles by hand). Every gate stays green either way, which is why the
boundary is a doctrine and not a convention.

**`ENGINE-NEUTRALITY`** (`scripts/check_engine_neutrality.sh`, ~1 s on every commit) reads the engine for the
words of the languages it parses:

- **The forbidden vocabulary is derived, never typed.** On every run the grammars under `grammars/` are classed
  by `rust/test_data/grammar_quality/engine_neutrality_register_v0.json` as *language* (a parser built for users:
  SystemVerilog, its preprocessor, the LRM-extracted twins, VHDL, the RTL grammars) or *meta* (the engine's own
  languages: the EBNF meta-grammar, the semantic- and return-annotation languages). A language grammar's name, its
  `@profiles` values, its `kw_*` keyword tokens, its multi-word rule names and the names its directives give to facts,
  attributes and scopes are forbidden in the engine. A meta grammar's rule names are forbidden too, outside the files
  that read that grammar's tree; the node kinds every grammar's tree is made of (`quoted_string`, `rule_reference`)
  are a closed list.
- **Syntax is guarded as well as names.** Comment marks, operators and escapes are facts about one language just as its
  rule names are. Every character literal and every short literal of punctuation in the files that write a parser, run
  in one or stand in for one is listed in the register by function, with the class that says why the engine may know
  it: PGEN's own notation, its quantifiers, the default white space, the end of a line, a path, or the text of a
  message. A literal without a row fails the commit, and so does a row without its literal.
- **The engine is every `rust/src` source the register does not class otherwise**, and it may carry none of the
  vocabulary in production code. Test modules and comments may name families freely: they are fixtures and
  prose, not behaviour. The allow-list is empty by design.
- **The non-engine classes are a closed population under a ratchet.** A *per-family* component may name its
  own family only — its name, its profiles, its rules — and it is classed by WHERE it lives:
  `rust/src/families/<name>.rs` or anything under `rust/src/families/<name>/` is that family's, with no
  register row to type (the SystemVerilog preprocessor and its IEEE 1800-2017 §22.14 keyword tables live at
  `rust/src/families/systemverilog/`, the stack a regex parse needs and the PCRE2 contract at `families/regex.rs`, the
  preprocessor grammar's contract identity at `families/systemverilog_preprocessor.rs`; a component may also
  publish its family's *contract identity* — the release and AST schema number of the parser a build links,
  which the embedding API hands to a consumer; a
  family's own contract probe under `bin/` is the one component classed by an explicit row). The *registry*
  (the build-derived list of generated parsers), the *api* (the embedding surface), the *bin* (operator tools)
  and the *harness* (test suites) files each carry a ceiling of production-code tokens that only falls — a
  rise fails the commit, a fall is promoted deliberately, and every non-zero ceiling names the leaf that owes
  its zero. **Every ceiling is at zero since 2026-09-29**: `.112` derived the API's and the registry's
  enumeration from the artifacts; `.113` moved the preprocessor beside its family and derived the operator
  binaries' and the harness's tables.
- **What the engine owns of preprocessing is the STAGE, not the preprocessor.** `rust/src/preprocessing_stage.rs`
  is the one neutral interface: a family declares a `PreprocessingStage` on its hooks (its option keys, its
  deprecated CLI spellings, its `run`), and the engine hands it a request every front end can express — the
  ordered compilation unit, the include search directories, the predefined macros, the profile the expanded
  text will be parsed under, and the family's own options by key — and gets back expanded text with a source
  map, an event log and diagnostics in the engine's shapes. The CLIs reach a stage only by family name
  (`ast_pipeline INPUT --preprocess <family>`, `parseability_probe --parse <grammar> … --preprocess`), so a
  second language with a preprocessor adds a component directory and nothing to the engine.
- **Twenty-eight self-test arms run before the tree is read**, so a guard that has stopped refusing is caught by its
  own run.

How to read a breach: `ENGINE source <file>:<line> names the <kind> <token> of a language grammar in production
code` means the fact belongs in a grammar or in a per-family component, not in the engine; `<file> ROSE a → b`
means a classed file gained language knowledge it had been shedding. The full census, every hit by class,
position and kind, is `bash scripts/check_engine_neutrality.sh --census`.

**The ladder a new capability climbs** (director, 2026-09-29). When work on one grammar needs something the
EBNF could not express, it is tried in this order, and stepping down needs a measured reason naming the
second language that diverges: (1) a grammar directive the engine serves for every family (`@profiles`,
`@entry`, the annotations), (2) a neutral engine service — a property of parsing, not of the language
parsed, (3) a family component shaped to be lifted later. A "neutral" service witnessed by one language is
a family capability in the engine's clothes; the guard reads names, not concept flavour (`--define` passed
it while carrying one family's word, and became `--symbol`), so the ladder is a line in the task-acceptance
template rather than a gate.

**What the first guard missed** (`ENGINE-UNIVERSAL-SERVICES.161`, 2026-12-16). It read names, and it took the words of the meta grammars and of the
two example grammars for the engine's own. Behind it the engine skipped `#`, `//` and `/* */` in every language, so a JSON parser
accepted comments that no line of `json.ebnf` mentions; every generated parser carried a helper that knew EBNF's rule header; a
table of C and Perl escapes served one regex predicate; a fact kind called `type_name` was exportable by its name; and a regex
pattern was judged a second time, after the parse, by a checker written in Rust. The director's ruling was: *"The sole source of
trust is the EBNF input file that precisely and unambiguously defines, describes the parser to build"*. Each of these is now a line
of a grammar, or gone. On the engine as it stood that morning today's guard reports 83 places.

The grammar-side direction — a grammar carrying what the engine should provide — is held by the earned
left-recursion verdict of `--lint-grammar` and `LR-ELIMINATION-RATCHET`, and owed a census of its own
(`ENGINE-UNIVERSAL-SERVICES.2`).

## Front-End Workbench Direction

One increasingly important architectural direction is that PGEN should become a front-end workbench, not only a parser emitter.

That means the architecture should increasingly support:

- shaped ASTs,
- optional lossless front-end fidelity where needed,
- semantic-bundle export,
- stable node ids,
- generated traversal helpers,
- and explicit handoff seams for downstream compiler, elaborator, and linter passes.

The detailed planning surface for that direction now lives in:

- `docs/reference/PGEN_LINTER_ENABLEMENT_ROADMAP.md`
- `docs/reference/PGEN_COMPILER_ELABORATOR_ENABLEMENT_ROADMAP.md`

## Diagnostics: severity vs verbosity

PGEN keeps two orthogonal axes for messages, and they must never be confused:

- **Verbosity** (`TraceLevel`: `Low`/`Medium`/`High`/`Debug`) governs **informational**
  output only. It is gated by the active trace verbosity (`none` by default), via
  `pgen_trace!` / `pgen_trace_low!` / … and the `trace_log` sink. A breadcrumb suppressed
  at low verbosity is fine — it carries no severity.
- **Severity** (`Severity`: `Warning` < `Error` < `Fatal`) is **always emitted**,
  unconditionally, to stderr — via `pgen_warn!` / `pgen_error!` / `pgen_fatal!` and
  `emit_diagnostic`. **A warning/error/fatal is NEVER gated by a verbosity level**, because
  a severity message hidden behind verbosity is a silent failure.
- ⚠️ **And a bare `eprintln!` means stderr in every engine file** — since
  `ENGINE-UNIVERSAL-SERVICES.72` (2026-09-29). Until then two files (`ast_pipeline/mod.rs`
  and `ast_pipeline/ast_based_generator.rs`) shadowed the std macro with a local
  `macro_rules! eprintln` that routed into the debug-gated trace, so 242 diagnostics in them
  never reached stderr at all (a first census read 247: it had counted five `eprintln!` tokens inside
  the generator's `quote!` templates, which are emitted text of the generated parsers and were never
  shadowed) and 31 of those carried a severity marker: a rule dropped from the
  grammar tree, an annotation silently discarded, a malformed envelope element, an unbalanced
  group, an unknown operator. The shadow is deleted; 28 of the 31 now go through
  `pgen_warn!` / `pgen_error!` (two of them once per process, under a `std::sync::Once`, because
  they would otherwise fire per annotation in a feature-less build), three stay traces on measured
  grounds — one normal-flow line, and two advisory notices that the annotation backend cannot
  validate a free-form `@transform:` / `@generate:` payload, which fire 8 + 3 times on the shipped
  regex and return-annotation grammars for annotations the engine keeps — and every other former
  call site spells `pgen_trace_debug!`: the gating is visible where the call is, not four thousand
  lines away. Measured on the rebuilt generator over all ten shipped grammar envelopes: zero
  always-on lines; a grammar with an unbalanced group prints two `[PGEN][WARN]` lines with no
  trace flag set. The census that sized it
  (`docs/tasks/artifacts/eus72/eprintln_shadow_census.py`) reads `shadowed=0`.

This separation is a hard rule (a masked error once hid the dominant cause of the
SystemVerilog stimuli-coverage residual for an entire campaign). It is enforced by
`scripts/check_diagnostics_and_docpaths.sh` (run in the pre-commit hook and CI), which
fails if the always-on mechanism is removed or if an unambiguous severity is routed
through the verbosity-gated trace.

The same script also enforces a second, unrelated rule: **every repo-internal file path in
a live/maintained documentation surface must be repo-root-relative**, never a
checkout-specific absolute path that captures a local home directory (an absolute path
rooted at `<your-home>/.../pgen/grammars/foo.ebnf` is non-portable and breaks on any other
clone — write `grammars/foo.ebnf` instead). The
guarded surfaces are `docs/book/src`, `docs/contracts`, `PGEN_USER_GUIDE.md`, `README.md`,
`docs/tasks`, `docs/decisions`, `KNOWLEDGE_MAP.md`, `docs/knowledge`, and
the live book. Append-only history (`CHANGES.md`, `DEVELOPMENT_NOTES.md`) and
repo-external references (which point outside the repository and have no repo-relative
form) are deliberately out of scope.

### Error-by-reason classification

Generation failures are classified — never folded into an anonymous count — by the single
canonical `GenerationErrorReason` enum (`classify_generation_error`):

| Reason | Meaning | Class |
|---|---|---|
| `DepthExceeded` | hit `max_depth` (recursion-depth budget) | structural budget |
| `RuleVisitLimit` | hit `max_rule_visits` (per-rule visit budget) | structural budget |
| `TargetTimeout` | primary-entry generation timed out | time budget |
| `HelperTimeout` | helper-probe generation timed out | time budget |
| `Other` | any other failure, incl. expected PEG backtracking | residual |

The two **structural-budget** reasons are surfaced per-run in the target-drive summary and
in a once-per-run always-on warning, so coverage shortfalls caused by the generation
budgets are visible rather than masked. (Note: an expected PEG rule-attempt failure that
the generator handles by backtracking is *control flow*, not a severity error, and stays
informational.)

## Primary Source Docs

- `docs/reference/RUST_CODEBASE_ANALYSIS.md`
- `docs/reference/PGEN_LINTER_ENABLEMENT_ROADMAP.md`
- `docs/reference/PGEN_COMPILER_ELABORATOR_ENABLEMENT_ROADMAP.md`
- `docs/AST_GENERATOR_ARCHITECTURE.md`
- `docs/ast_transformation_pipeline.md`
- `docs/BOOTSTRAP_MODE_SPECIFICATION.md`
- `docs/EBNF_INCLUDE_SYSTEM.md`
- `docs/parser_architecture_evolution.md`
- `docs/TEST_INFRASTRUCTURE.md`

## Contributor Guidance

When changing implementation:

- keep generated and handwritten surfaces in sync,
- update user-facing docs when commands or contracts change,
- update continuity docs before commit,
- prefer executable proof over prose claims.
