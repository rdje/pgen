# Glossary

Every term this project uses to describe its own work, with the **quantity** behind it — formula,
units, and the question it answers. A metric with no formula is a vibe.

⛔ **Two things may not share a name.** Where the repository currently violates that, the row says so
until one of them is renamed.

## Exit statuses

A parse run is reported by its **`rc`** — *return code*, the process exit status (`$?` in a shell).

| `rc` | meaning | produced by |
|---|---|---|
| `0` | the parse **accepted** | the probe |
| `1` | a **clean rejection** — the parser refused and emitted a diagnostic | the probe |
| `124` | the `timeout` cap expired | `timeout(1)`, **not** the program |
| `134` | killed by **SIGABRT** (`128 + 6`) — the process died with no answer | the OS |
| `143` | killed by **SIGTERM** (`128 + 15`) | whoever sent it |

⚠️ `rc 1` and `rc 134` are not degrees of the same thing. A rejection is the parser doing its job; an
abort takes the embedder's process down with it. ⛔ And `rc 124` is a statement about **your patience**,
never about the program — raising a cap has twice turned an apparent timeout into a measured abort.

## The parse stack

| term | quantity | what it is |
|---|---|---|
| **reservation** | `max(96 MiB, physical_memory / 64)` | the dedicated parse thread's stack size. DERIVED from the host since `ENGINE-UNIVERSAL-SERVICES.69`(a), and UNCAPPED since `.87`(d) — so a bigger host really does accept deeper input; overridden by `PGEN_PARSE_STACK_BYTES`; read it with `parseability_probe --stack-reservation` |
| **budget** | `reservation − reservation/16` (93.75 %) | the share the recursion guard is willing to spend |
| **reserve** | `reservation/16` (6.25 %) | headroom withheld to absorb whatever the parse spends past the budget |
| **reference reservation** | 256 MiB (`DEDICATED_PARSE_STACK_BYTES`) | a FIXED compile-time anchor with two jobs: the reservation every other reservation is expressed as a share OF (which is what makes `.79`'s first-sample margin invariant), and the fallback when the host's memory cannot be read. ⛔ Since `.69`(a) it is NOT the default — letting it track the derived default would restore a measured `rc 134` — and since `.87`(d) it is NOT a cap either. Both surviving roles EXPRESS a reservation or stand in for a missing one; neither LIMITS a host |
| **share divisor** | 64 (`PARSE_STACK_HOST_MEMORY_SHARE_DIVISOR`) | how much of a host's physical memory ONE parse's stack may claim. A POLICY, not a proof — chosen so `256 MiB × 64 = 16 GiB`, i.e. the law returns the historic literal exactly on the host class that literal was written for. ⭐ Since `.87`(d) it is the ONLY thing bounding the reservation above, which is why it has to be a SHARE: a constant there would be a compiled-in ceiling on how much depth any host may buy |
| **plausibility window** | `[512 MiB, 64 TiB)` (`MIN_/MAX_PLAUSIBLE_HOST_MEMORY_BYTES`) | the physical-memory readings the engine will believe. Outside it the reading is UNKNOWN and the reference fallback stands. ⛔ Introduced by `.87`(d) because removing the cap made the derivation unbounded in a host-supplied quantity; the top is set so the largest admitted reading still leaves the measured `2^46` address-space budget room for 64 concurrent maximally-deep parses |
| **provenance** (of a reservation) | `operator_override` · `host_memory_derived` · `reference_fallback` | which of the three ways produced the resolved number. A single integer hid all three before `.69`(a) |
| **used_bytes** | measured | stack bytes spent from the thread's recorded base |
| **overshoot** | `used_bytes − budget` | how far past the spendable budget the parse got before the guard stopped it. **Signed** — a negative value is legitimate (`NoFrameAffordable`: headroom left, but not enough for one more frame) |
| **B/frame** | `used_bytes ÷ depth` | the **average** per-frame stack cost of this parse |
| **stack floor** | `base − budget` | the stack ADDRESS at which the budget is gone; the guard tests the real stack pointer against it |

## Depth

| term | what it is |
|---|---|
| **levels** | nesting levels in the **source text** — what a generator was asked for |
| **depth** / **frames** | live **parser frames**, the guard's own count |

⛔ **These are not the same number.** One source level costs many parser frames — ≈16.7 for nested
assignment patterns, ≈7.5 for nested parens, ≈1.6 for a ternary chain. A reader who takes a frame
count for source nesting concludes their file is nowhere near the limit when it is over it, which is
why the rejection diagnostic says so in its own words.

## Margin — ⚠️ two different quantities share this name

| used in | formula | question it answers |
|---|---|---|
| `ENGINE-UNIVERSAL-SERVICES.69`(a), `.85` | `reserve ÷ overshoot` | how much of the **headroom** did the parse eat? `1.0×` = all of it, one step from an abort |
| `ENGINE-UNIVERSAL-SERVICES.79`(a) | `budget ÷ (4 096 × B/frame)` | can the guard **reach** its 4 096-frame first sample before the budget runs out? |

Same word, same unit, different questions — **they are not comparable**, and prose that puts them
side by side is wrong. Renaming one is owed.

⚠️ **The first sense is censored at 1.0 by construction.** Its reading is printed *after* the refusal,
so a parse that overshoots past the whole reservation never reports a small margin — it hits the guard
page and dies. Sub-1 cases appear as `rc 134`, never as a number, so a measured minimum is the worst
case among the **survivors** and never a bound.

## Measurement vocabulary

| term | what it is |
|---|---|
| **shape** | a deep-nesting construct used as a probe (`paren`, `cast`, `concat`, `ternary`, `pattern`, `if_stmt`, …). Per-frame cost and overshoot are per-SHAPE quantities, not per-family ones |
| **cell** | one (family, profile, build-mode) triple in a census |
| **ladder** / **rung** | a doubling climb over input depth; a rung is one step. ⛔ A ladder that stops at its own last rung reports a **lower bound**, not a boundary |
| **seed** | the first rung, so a cell can start near its answer instead of climbing from the bottom |
| **binding case** | the measurement that constrains the design — the worst margin, the most expensive family, the slower build mode |
| **accept set** | the set of inputs a parser accepts. A fix that removes a crash by **narrowing** it has traded one defect for another |
| **censored** | a metric whose failing values cannot be observed by the instrument that reports it |
| **advisory vs binding** | a gate metric that is machine-dependent and does not block, versus a deterministic one that does |
| **pinned-pair clock** | a speed claim's instrument: the pinned probe as it was before a change (B0) against the pinned probe rebuilt from the change (B1), ONE build profile per row, N interleaved runs of each on a quiet host, `user` seconds from `/usr/bin/time -p`. Two build profiles in one row (a scratch low-memory build against the pinned release) read the build profile, not the change |
| **control row** | a row of a pinned-pair clock whose code path the change cannot touch (for the first-byte guard: the regex grammar's parser, which emits no regex slot). B0 and B1 should read the same; a control that moves means the host or the instrument moved, and no other row of that run is read |
| **instructions retired** (per parse) | the number of machine instructions the processor completed for one process, read from the processor's own counter (`/usr/bin/time -l` prints it on macOS), divided by the number of parses the process made: `total / (lines × (samples + warm-up))`, the lowest of three runs. A machine instruction is one elementary step of the compiled parser: an addition, a comparison, a load from memory, a jump. Instrument: `docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/instructions.py` (a file of 1,500 lines of one pattern, each parsed 300 + 30 times by the release build of `regex_perf_probe`). It answers: *how much work does one parse do?* It repeats to about a tenth of a percent whatever else the host runs, where a time moves by a percent or more, so it can show a change of a few hundred instructions. The probe's own work is in every count: only the difference between two probes on the same file is read. ⛔ It is not a time. Instructions do not cost the same (a load that misses the cache, or a jump the processor guessed wrong, costs as much as many others), so a release is decided on the timed A/B and this count says where a difference comes from. One pair, the regex parser of release `1.1.113`, measured 2026-12-02: `(?>a)` 18,465 instructions and about 670 ns a parse, `(?=a)` 26,428 and about 1,040 ns |
| **timed A/B** (regex) | `docs/tasks/artifacts/regex_pcre2_fidelity/perf_ab/run_ab.sh`: four sweeps of `regex_perf_probe` over the PCRE2 oracle's 2,309 patterns, interleaved base, candidate, base, candidate. A sweep keeps, for each pattern, the lowest time of its samples (`min_ns`). The base is a preserved probe whose file name ends with the first eight digits of its sha256, so that a run names what it was compared with |
| **pooled delta** (`pooled_delta_pct`) | `(G_cand / G_base - 1) × 100`, where `G` is the geometric mean over the patterns of a side's time for the pattern, and a side's time for a pattern is the lower `min_ns` of its two sweeps (`perf_ab/adjudicate.py`). Negative is faster. ⚠ The adjudicator prints `cells=2309`: there a cell is one pattern of the oracle, not the census **cell** above |
| **custody** (of a timed A/B) | the two BASE sweeps of one run agree within 2.5 % on their geometric means (`base1_vs_base2_pct`). A run without custody was taken on a host too loaded to measure: it is refused and none of its numbers is read |
| **timing ceiling** | the most a release may move the pooled delta: +1.0 %, unless its record declares another value with its reason (`--max-delta-pct`). Beside it the adjudicator prints how many patterns are more than 5 % and 10 % slower or faster, so that a cost concentrated in one kind of pattern shows |
| **write epoch** | `SemanticRuntimeState::write_epoch`, a `u64` naming the semantic store's CONTENT: every mutation (fact emission / import, scope open / close, a non-empty delta apply) takes a fresh value from the monotone allocator `next_epoch`; a discarding rollback restores the checkpoint's value, because the store is the checkpoint's content again (`ENGINE-UNIVERSAL-SERVICES.111`, `1.0.246`; through `1.0.245` a discarding rollback bumped it instead). Two contents never share a value. It answers: *is the store exactly what a memo entry saw?* |
| **store-tainted memo entry** | a memoized parse whose body evaluated at least one semantic predicate (`predicate_evaluations` moved across the body), stamped `tainted_at_epoch = Some(write_epoch)` at insert and replayable only while `write_epoch` is unchanged (`MEMO-STORE-SOUNDNESS.2`); a stale one is evicted and re-parsed. A pure body carries no stamp and replays at any store state. It answers: *may this cached result be replayed without re-reading the store?* Open defect since 2026-12-08 (`MEMO-STORE-SOUNDNESS.4`): a body that gets a store-dependent result from a memo hit evaluates no predicate, so its entry carries no stamp although it depends on the store. |
| **regex fail share** | `failed / attempts` over one parse's regex-terminal attempts, per grammar and file, counted from the protocol graph's trace (`docs/tasks/artifacts/engine_universal_services/l4_first_byte_guard/agg_trace.py`; the fused twin has no memo lane and makes at least as many attempts). It answers: *how much of the regex engine's work is spent proving a terminal does NOT match here?* Measured 2026-11-02: 91.5 % (svpp, `uvm_component.svh`), 96.8 % (SystemVerilog, `top_earlgrey.sv`) |
| **first-byte guard** (regex slot) | per regex slot of a generated parser, the set of bytes a NON-EMPTY match can begin with (`PGEN_REGEX_FIRST_BYTES`, 256 bits), derived at codegen from the pattern's syntax tree; a byte outside the set, or the end of input, is a miss decided without the regex engine. A slot that can match the empty string is never guarded. Its quantity is `refused_by_guard / failed` (`guard_share.py`): the share of failing attempts it decides. `ENGINE-UNIVERSAL-SERVICES.121` L4 — in every generated parser's emission since 2026-11-03 (`PGEN-ENGINE-UNIVERSAL-SERVICES-0202`) |

## Refusal causes

`PGEN_REPORT_STACK_PROBE=1` names why the depth probe refused. Only two are facts about the **stack**;
the rest are statements about what the process could not **learn**.

| cause | meaning |
|---|---|
| `BudgetExhausted` | the spendable budget is used up — a real measurement |
| `NoFrameAffordable` | headroom remains but will not pay for one more frame |
| `ExtentUnknown` | a thread this module did not create; its stack size is unknowable here |
| `DirectionUnknown` | the stack did not grow downward as expected |
| `FrameCostUnmeasurable` | under one byte per live frame — the quotient is not honest |

⛔ **A zero byte field means NOT MEASURED, never measured-as-zero.** Which fields carry a real number
is a function of the cause alone: the probe refuses at the first thing it cannot establish, so a later
quantity was never computed rather than computed as zero.

## Reading a stack-probe row

The census tables in the task tree use these columns; see
[Diagnostic & Debug Toolbox](diagnosing-unknowns.md) for a worked example.

| column | what it is |
|---|---|
| `LEVELS` | nesting levels in the source file |
| `RC` | process exit status (above) |
| `DEPTH` | live parser frames when the probe refused |
| `CAUSE` | which refusal fired |
| `USED_BYTES` | stack bytes spent from the thread base |
| `OVERSHOOT` | `USED_BYTES − budget`, signed |
| `B_FRAME` | `USED_BYTES ÷ DEPTH`, an average |
| `MARGIN` | `reserve ÷ OVERSHOOT` |

⛔ **`RC 0` beside a recorded refusal is not a contradiction.** The columns describe the refusal
EVENT; `RC` describes the VERDICT. A parse can contact the ceiling, have the guard refuse, backtrack,
and still find an accepting derivation.

## Driving a parser rule by rule

Terms of `ENGINE-UNIVERSAL-SERVICES.121` L5. The chapter is *Embedding and Downstream Integration § Driving A
Generated Parser Rule By Rule*.

| term | what it is |
|---|---|
| **rule method** | `parse_<rule>()`: the public method a generated parser has for each rule of its grammar. It reads that rule from the parser's cursor and returns its node or an error |
| **cursor** | the byte offset the next rule method reads from. `position()` returns it |
| **driven entry** | a rule method called by a consumer directly, not by another rule of the grammar. |
| **residue** | what a rule method that failed leaves changed in the parser: the cursor past what it read, the facts its sub-rules emitted into the semantic store, their entries on the coverage stack. Measured by the *driven-entry reading*. Inside a grammar there is none, because the caller's `try_parse` undoes it |
| **speculative entry** | a driven entry run through `speculate(…)`: if it fails, the parser is put back as it stood before (cursor, semantic store, coverage stack), and the error returned is the rule's own. It leaves no residue |
| **driven-entry reading** | one line of the instrument `compile_and_drive` (the `DRIVEN-ENTRY:` line): for one grammar and one set-up of the parser, what a failed direct call left and what a failed speculative call left. Units: a byte offset, a count of facts, a list of rule names |
| **control** (of a suite) | a reading the suite takes to prove its instrument can see the thing under test. In the driven-entry suite it is the direct call's residue: a reading that showed none could not show its removal |
| **whole parse** | a call of `parse()`, `parse_from(entry)`, `parse_full()` or `parse_full_from(entry)`: one reading of the parser's text from an entry rule. A parser runs one; a second on the same parser is refused by name (`ENGINE-UNIVERSAL-SERVICES.126`). A rule method called directly is not a whole parse |
| **emission delta** | for one generated artifact, what a generator change did to its text: the lines and blocks that arrived, the lines that were reworded, and whether anything else moved. It answers: *did this generator change touch anything it did not mean to?* Since `-0213` it is checked by rebuilding: the old artifact must equal the new one with the declared additions taken out and the declared rewording put back, byte for byte (`scripts/emission_delta.py`, which takes the change as a *declarations* file) |
| **declarations** (of an emission change) | the file that says what a generator change adds to every generated artifact: blocks, single lines with how often each occurs, and rewordings. The emission delta is checked against it. It answers: *what did this change mean to do to the emitted text?* |
| **identity** (of an emission) | that a directory of generated artifacts is the emission a commit pinned: every parser digest the reproducibility baseline held at that commit is the digest of one of its files. Without it, an emission delta that holds says only what the new text adds to *that* old text, whatever emission the old text is. |
| **re-derivation chain** | the release ceremony's steps run on probes built from a new emission: the builds, the family's gates, the lanes, the AST identity sweeps against the previous probe, the tables. A generator change that moves the generated SystemVerilog parser's text owes it before its commit (4 h 46 min the first time). Launched by `scripts/emission_chain.sh`. |
| **planned stop** | the one place the re-derivation chain stops by design: its parse-cost step, because the parse-cost baseline names the generated SystemVerilog parser. The launcher re-derives the baseline there and resumes; a second stop at that step is a failure. |
| **parse-cost baseline** | the measurement of the pinned 192-file sample that was last accepted as the reference: per-file and per-rule counts of rule entries, committed entries and memo hits. A new measurement is compared with it and its three totals may not rise. Its files are written by the measuring script and are local, not in Git. |
| **adoption** (of a parse-cost baseline) | the deliberate command that makes a measurement the new baseline (`make -C rust sv_parse_cost_rebaseline`). It writes the baseline's local files and appends one line to the *adoption record*; the commit of an adoption is that line. |
| **adoption record** | `adopted_baselines.tsv`, the one thing Git holds of a parse-cost baseline: one line per adoption, with the day, the checksums of the four inputs the cost is an exact function of, the three totals that may not rise, and the checksums of the baseline's files. A local copy of the baseline is *held to* the last line: a file with another checksum is refused. |
| **deferred rise** (of a parse cost) | a rise of the parse-cost ratchet's binding counters that a release does not wait for, by the director's ruling (functionality first, speed second). The ratchet accepts it under `deferred_by_functionality_first` only while the leaf named in its row is open and records the counter and both numbers; it explains nothing about the rise. Example: SystemVerilog `1.0.256`, rule entries 407,894,592 → 417,806,747, owned by `SV-SPEED.5` (*Inside the Parser: Performance*, the sixth habit) |
| **append-only history** | the rule that no commit of this repository is ever amended, reordered or removed, published or not. A mistake is corrected by a new commit, and the old one stays visible. It is why a commit id quoted anywhere keeps its meaning. |
| **push inspection** | the reading of everything a push would publish for the first time, made by `scripts/inspect_unpublished_history.py` at every push (a pre-push hook). It stops the push on a secret-shaped string or on a generated file committed after the rule of 2026-11-18. |
| **fresh-clone replay** (of the doctrines) | the doctrines run again in a new clone of one commit, where nothing is built and nothing is generated, as the hosted doctrine job runs them. `scripts/replay_doctrines_fresh_clone.sh` makes it, and Git runs it at every push for the commit being published (the same pre-push hook). It stops the push when a doctrine fails there. It runs on this machine's system, so a failure that needs the hosted runner's Linux tools is not seen by it. |
| **blobless clone** | a clone made with `git clone --filter=blob:none`: every commit and directory listing, and only the file contents a checkout needs. Old file contents stay on the server until someone asks for one. Here: 37 MB of Git data against 288 MiB. |
| **local output** | a file a command writes again, which Git therefore does not hold (the rule of 2026-11-18). A check that needs one that is absent either writes it, when that costs seconds, or says `NOT EVALUATED` and names the command that writes it; it never passes about a file it did not read. |
| **canonical output** (also *canonical copy*; a tool's *canonical path*) | the local output a tool reads by default: one file at one fixed, repository-relative path, written again by a corpus run or a release chain. Examples: the answer-key manifests `stimuli/sv/characterization/adjudication_manifest*.tsv`, a lane's report, the store-gate memo. A scratch run writes its own copy beside its other outputs and never the canonical one. Until 2026-11-19 these files were in Git and the tools called them *tracked*; since they left Git the options and fields say `canonical` (`--assert-canonical`, `canonical_assertion_command`). Each earlier spelling was read for one release and is refused since. |
| **fact card** | one Markdown file that records one established fact: its front matter lists the questions it answers (`answers:`), what proves it (`evidence:`) and a cheap command that re-checks it (`reverify:`). The cards are the files under `docs/knowledge/` and the decision records under `docs/decisions/` that carry `answers:`. A card is bounded: at most 512 lines, 32,768 bytes, and 819 bytes per line. |
| **Knowledge Map** | the index of the fact cards by the questions they answer. It is derived, never written by hand: a small root page (`KNOWLEDGE_MAP.md`) and one *shard* per topic (`knowledge-map/generated/`), both local outputs. Ask it with `bash knowledge-map/scripts/query_knowledge_map.sh 'question words'`: it prints each matching question with the cards that answer it. The tooling is the policy repository's bundle, copied with one recorded change; a check holds the copy to that. |
| **topic** (of a fact card) | the one subject a card is filed under, declared in its front matter (`topic:`). The topics are a closed list, `knowledge-map/topics.tsv`, each with a line saying what its cards are about; a card whose topic is not on the list is refused. A *tag* is free text; a topic is a decision. |
| **derived block** | a section of a book page that a script writes, between `<!-- BEGIN DERIVED … -->` and `<!-- END DERIVED -->`. The page in Git holds the two marker lines only; the book's preprocessor (`scripts/mdbook_derived_blocks.py`) runs the script between them each time the book is built, from a closed registry of writers. `… expand PAGE` prints a page as built. See [Derived blocks](documentation-model.md#derived-blocks-rendered-when-the-book-is-built). |
| **writer class** (of a derived block) | what a block's writer needs: `tree` (tracked files only; a failure fails the build), `build` (a product of the repository's own build, the debug `ast_pipeline`; a notice where it is absent, a failure on the books site, which requires it) or `host` (a local output only a release host has; a notice where it is absent, always). |
| **books site** | the eleven mdBooks built into one static site: a landing page and one folder per book. `scripts/build_books_site.py` builds it locally (into `rust/target/books_site`, a local output); the hosted workflow `books-site` builds it on every push to `main` and publishes it as the repository's GitHub Pages site. It replaces the renders that were kept in Git until 2026-11-18. |
| **artifact-based Pages deployment** | the way the books site is published: the workflow uploads the built pages as an artifact and GitHub Pages deploys that artifact. The other way, a `gh-pages` branch, would commit the built pages, and a generated file is never kept in Git. |
| **evidence bundle** (also *evidence folder*) | a directory under `docs/tasks/artifacts/` that holds what one task cites for a measurement or a decision. Git holds what a person wrote there: scripts, pages, inputs, hand-kept lists. It does not hold what a run of those scripts wrote |
| **saved output** | a file a run of an evidence bundle's script wrote into the bundle's directory: a benchmark's output, a sweep over the corpus, a log. It is a local output: it stays on the machine that ran it. Each is declared by one line of `docs/tasks/artifacts/.gitignore`, added after the file was read |
| **hand-kept file** | a data file in an evidence bundle that a person keeps, although its name looks like an output's. Five kinds: a *register* (a table or count a person keeps and a check reads), a *note* (a person's words, pasted output allowed), an *input* (a text or list a tool reads), a *patch* (a code change as a diff), a *record* (below) |
| **record** (in an evidence bundle) | a file of one line per event (a release, an adoption of a baseline, a re-derivation of a published table), appended by the command that makes the event and never edited afterwards. It is what Git holds instead of the files the event writes; a check holds the tree to its last line. Four today: the adopted parse-cost baselines, the readings and the durations of each release chain, and the re-derivations of the grammar certification table |
| **hand-kept declaration** | `docs/tasks/artifacts/HAND_KEPT.tsv`: one row per hand-kept file, with its path, its kind and what it is in a few words, written by a person who read the file. The commit check refuses a new data file in a bundle that has no row there; the inventory of tracked files classes each file by its row |

## Verifying a commit

Terms of `CI-PARITY-GATE-ROT.125` and `.126`. The chapter is *Operations and Governance § Workflow Parity*.

| term | what it is |
|---|---|
| **CI mirror** (also *full run*, *push mirror*) | one run of `make -C rust SHELL=/bin/bash ci_workflow_local_gate_guarded`: 33 audits of files, then the command of each of 13 tracked workflows executed in the export directory, under the memory guard. About six hours. It answers: *would the hosted workflows pass on this commit?* Since 2026-12-15 it builds as a runner does: no debug information, no incremental compilation |
| **resident size** (of a process) | the memory of the process that is in RAM at this moment, uncompressed. It is what `ps` prints and what the memory guard adds up over a job's processes (`peak_tree_rss`). Unit: MB of 1,048,576 bytes. On macOS it is smaller than what the process holds as soon as the kernel compresses part of it, by an amount that changes from run to run |
| **footprint** (of a process) | what the process holds in all: resident, compressed and swapped. Read with `footprint -p PID` on macOS. It is the size to plan a host or a runner with. The compile of the crate with every generated parser has a footprint of 14 to 20 GB and a resident peak of 9.7 to 13.5 GB |
| **memory trace** | the lines `rust/scripts/ci_memory_trace.sh` prints around a command, one every 30 seconds: the host's total and available memory, its swap in use, and its largest process. It measures and stops nothing; the memory guard is what stops a job |
| **export directory** | the copy of the tracked files a CI mirror makes when it starts and runs its replays in. It stands in for the directory `actions/checkout` hands a hosted runner. Since 2026-12-08 it is a repository of its own: a shallow clone of the commit the run started on, whose index lists the exported files |
| **audit** (of the mirror) | a check the mirror decides by reading files, before anything is built. 33 of them; six read the working tree and also run at every commit as a doctrine |
| **replay** | one tracked workflow's command, executed in the export directory. A replay is `ok` or stops the run |
| **focused checks** | what a commit runs for itself between two CI mirrors: the doctrines, and the gates that read what the commit changed. A commit that has only these reads "implemented, focused checks passing" |
| **deferred-verification register** | the one leaf (`CI-PARITY-GATE-ROT.125`) that lists which commits still wait for a CI mirror, and records each run with its verdict. Unit: commits since the last green run |
