# Task Tree: REPO-HYGIENE

Repo-hygiene lane — remove vestigial/orphaned tracked artifacts that no build,
gate, or doc depends on, so the repository stays clean and tooling is not
misled. Each removal is evidence-backed (tool-proven orphaned) and lands as its
own leaf under the code-change doctrine.

- **Status:** `active`
- **Roadmap lane:** cross-cutting repo integrity / developer-experience hygiene
- **Owner discipline:** every leaf proves the artifact is unreferenced (no CI /
  script / hook / workspace / doc dependency) BEFORE removal, then verifies the
  real build/gates are unaffected.

## Leaves

### `REPO-HYGIENE.1` — remove the vestigial root `test` package (`Cargo.toml` + empty `src/lib.rs`)

- **Status:** `done` (`PGEN-REPO-HYGIENE-0001`, session #52)
- **Goal:** delete the repo-root `Cargo.toml` (`name = "test"`) and the empty
  `src/lib.rs` — an orphaned scaffold package present since the initial commit,
  built by nothing, whose only live effect is trapping `cargo` invoked from the
  repo root into building the wrong crate.
- **Context / discovery:** surfaced during `GRAMMAR-WELLFORMED.A2.4` (session
  #52) when `cargo test --lib` run from the repo root silently resolved to this
  empty `test` package (`running 0 tests`) instead of the real `pgen` crate
  under `rust/`. Director authorized the cleanup ("you decide … clean the flow
  there").

#### Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — `cargo test --lib` from the repo ROOT resolves to
  the `test` package and reports `running 0 tests` / `0 filtered out` (the empty
  root stub), NOT the `pgen` crate's ~695 lib tests; `cargo metadata --no-deps`
  from root reports `"name":"test"`. The stub misdirects any root-level `cargo`.
- [x] **ROOT CAUSE (WHY + WHERE)** — the repo root carries a tracked standalone
  `Cargo.toml` (`name = "test"`, version `0.1.0`, deps `regex`/`lazy_static`) +
  a **0-byte** `src/lib.rs`, both present since `b579dc8a` (initial commit). It
  is NOT a Cargo workspace root (no `[workspace]` stanza) and `rust/Cargo.toml`
  does not reference it, so the real crates (`rust/`, `rtl_frontend/`,
  `rtl_const_expr/`) are wholly independent of it. It is a dead scaffold.
- [x] **FIX** — `git rm` the two files (`Cargo.toml`, `src/lib.rs`). Fix tier =
  repo hygiene (delete orphaned files; no source/codegen/generated/grammar
  behavior touched).
- [x] **ADDRESSED (verified)** — after removal, `cargo metadata` / `cargo test`
  from the repo root no longer resolve a stray `test` package (root is no longer
  a Cargo package); the real `pgen` lib tests still run via `rust/`
  (`cargo test --lib` from `rust/` → 695/695), and all gates run through
  `make -C rust …` / `--manifest-path` unchanged.
- [x] **NO REGRESSION** — tool-proven the stub is unreferenced BEFORE removal:
  no `.github/` workflow builds from repo root (only `cargo install mdbook`);
  every script/gate/hook cargo call uses `-C rust` or `--manifest-path` to
  `rust/`/`rtl_*/`; not in any `.gitignore`; no root `Cargo.lock` or tracked
  root `target/`; no live doc/config references the `test` package (all
  `src/lib.rs` doc hits are cargo's `Running unittests src/lib.rs` output
  strings or historical `rust/src/lib.rs` debug logs; no `core/` crate exists).
  After removal: `rust/` lib build + `cargo test --lib` GREEN (695/695);
  `check_doctrines.sh` all 6 PASS.
- [x] **LOCKSTEP** — N/A (no user-facing surface, book chapter, contract, or
  release affected — an internal dead-scaffold removal). Tracker + this leaf +
  `docs/TASK_TREE.md` row updated.

### `REPO-HYGIENE.2` — §8 artifact sweep of UNTRACKED stray artifacts (director-ordered, session #203)

- **Status:** `done` (`PGEN-REPO-HYGIENE-0002`, session #203, 2026-07-25)
- **Goal:** execute the standing §8 artifact-cleanup mandate
  (`docs/decisions/feedback_disk_hygiene_proactive.md`) on the director's
  explicit end-of-ramp-up order ("delete all the artifacts"), deleting only
  artifacts proven **untracked/ignored, PGEN-owned, and unreferenced**.
- **Charter note:** leaf `.1` removed *tracked* vestigial files; this leaf
  extends the same evidence-first discipline to *untracked* stray artifacts, so
  a routine sweep is tree-owned rather than ad hoc.

#### Acceptance Checklist (enforced)
- [x] **REPRODUCE / ISSUE** — repo at 3.2 GB; sweep found 12 editor swap files
  (`.swp`/`.swo`) in PGEN-owned dirs (`tools/generators/`, `fx/perl/`,
  `perl/AST/`; largest `fx/perl/.mipicsi2_laned_clog.log.swp` 4.8 MB), 3
  `.DS_Store`, 4 stale `test_logs/**` logs (2025-10-03), and 6 legacy generated
  `stability_test_results/*_parser.pm` outputs (2025-08-30).
- [x] **ROOT CAUSE (WHY + WHERE)** — accumulated editor/session residue and
  legacy pre-Rust-era run outputs; all confirmed **untracked** via
  `git ls-files --error-unmatch` per file (the `stability_test_results/*.ebnf`
  inputs and `stability_test_report.txt` ARE tracked and were left untouched),
  and unreferenced by any gate/script/doc.
- [x] **ADDRESSED (verified)** — `du -sk .` before→after **3,326,404 → 3,321,120
  KB = 5,284 KB (5.28 MB) reclaimed**; post-sweep `find` for `*.swp`/`*.swo`/
  `.DS_Store` outside `.git/` and submodules returns **empty**; `df -h /` 44 %
  used / 259 GB free (no disk pressure — the large reclaim already happened in
  session #194).
- [x] **NO REGRESSION** — `git status --porcelain` = **0 lines before AND after**
  (nothing tracked was touched; the tree stayed handoff-ready throughout);
  `git submodule status` unchanged — the 835 `*.log` + 1 `*.bin` under
  `stimuli/**/subs/**` are **upstream-tracked submodule content** (verified
  `git ls-files --error-unmatch` inside `stimuli/sv/subs/Surelog`) and were
  DELIBERATELY not touched, as were `docs/tasks/artifacts/**/*.log` (task-leaf
  evidence) and `regex_corpus_bundle/.cache/downloads` (24 MB pinned upstream
  snapshots — deletion would force a network re-fetch, failing the "100 % safe"
  criterion).
- [x] **DELIBERATELY RETAINED (with cause)** — `preserved_probes/` (185 MB, 18
  probes) = the PERMANENT perf-guardrail re-proof custody per the standing
  director law; `generated/` (244 MB, 33 artifacts = all 11 parsers at HEAD
  vintage) = active working state whose deletion would force a multi-hour cold
  bootstrap, i.e. NOT "no longer needed"; `conversation.txt` (58 MB,
  user-created Feb 2026 capture) = re-affirms the session-#194 ruling recorded
  in `CHANGES.md`/`DEVELOPMENT_NOTES.md` — user-created content is
  director-owned, surfaced for an explicit call rather than swept.
- [x] **LOCKSTEP** — ⭐ the sweep surfaced a live **continuity drift**:
  `rust/target/` is **entirely absent** (no build tree at all), so `MEMORY.md`'s
  ON-DISK block still claiming a built `target/release/regex_perf_probe`
  `8d392176` + debug `parseability_probe` + dual-feature `ast_pipeline` was
  STALE and would have misled the next session's first toolbox command. Layer A
  corrected same-commit (rebuild-required note + the intact
  `preserved_probes/`/`generated/` facts, so a rebuild is a compile, not a cold
  bootstrap). `CHANGES.md` + `DEVELOPMENT_NOTES.md` + `docs/TASK_TREE.md` row
  updated; no code, book, contract, or release surface touched.

### ⛔ `REPO-HYGIENE.3` `todo`, the NEXT work of the repository (opened 2026-11-18, `PGEN-REPO-HYGIENE-0003`) — generated artifacts leave Git: the director's global rule

- **The rule.** The director's instruction of 2026-11-18 for every project: "Generated artifacts must never be Git tracked, committed, or otherwise stored in version control", and "previous tracking does not exempt an artifact". Verbatim in `docs/decisions/project_generated_artifacts_stay_out_of_git.md`.
- **Where this repository stands** (`git ls-files`, 2026-11-18, 8,160 tracked files).

  | class | tracked files | written by |
  |---|---|---|
  | mdBook renders, `docs/*-html/` | 523, in 10 books | `mdbook build` |
  | the lanes' pages and tables, `stimuli/sv/characterization/` | 21 | a release chain |
  | `docs/tasks/artifacts/`, readings of the evidence bundles (`readings_*`) | 59 | each bundle's `run.sh` on a probe |
  | `docs/tasks/artifacts/`, census pages | 18 | a release chain |
  | `docs/tasks/artifacts/`, other `.tsv` and `.json` | 138 and 130, not yet read one by one | scripts and chains |
  | `rust/test_data/` | 766, not yet read one by one: inputs, baselines a gate stamps, records | by hand and by gates |
  | `KNOWLEDGE_MAP.md` | 1 | `knowledge-map/scripts/gen_knowledge_map.sh` |

- **What the first commit under the rule did** (`PGEN-SV-CORPUS-GRAD-0523`, `83eaec0da`). It holds 25 authored files. The 46 generated files its chain and record re-derived are in the working tree: 41 modified or deleted against `HEAD`, 5 new. `HEAD` holds the previous copies of the 41.
- **Corrected 2026-11-18, one commit later (`PGEN-REPO-HYGIENE-0004`): the commit that opened this leaf holds a generated file.** Its message says `KNOWLEDGE_MAP.md` was not committed. It was: `.githooks/pre-commit` regenerates the map and stages it by itself (`git add` of the map's path, before the doctrines run), so `PGEN-REPO-HYGIENE-0003` has 9 files where I staged 8. I had read the staged set before the commit and not what the hook adds to it. The message cannot be changed (the history is append-only); this bullet is the correction. `PGEN-SV-CORPUS-GRAD-0523` holds no generated file: the map did not change there.
- **Found 2026-11-18, 23:30: the director's canonical policy and its reusable enforcement exist, in his policy repository** (`fsmgen`, read-only for this project; its tree `GENERATED-ARTIFACTS-OUT-OF-GIT`, 46 commits that day from 13:49; the policy page `docs/book/src/91-generated-artifact-policy.md`). I had written `-0003` and `-0004` from the short global rule alone. What the fuller text adds, and what I decided on each:
  - "An output does not become an authored input merely because a later test or replay consumes it." So a baseline that a gate stamps and then reads is an output. I had listed it as a class I kept: it is not kept, it is classed by the inventory and migrated like the others.
  - "Producers and hooks must never automatically stage their generated results." The hook's staging of the Knowledge Map is removed (`-0005`, below).
  - "Legacy tracking is noncompliance, not an exception; an adoption in progress must report that boundary explicitly." Every status report of this repository says how many generated files are still tracked until this leaf is done (611 by `--all-tracked` before `-0005`, 610 after).
  - "Publication remains held until unpublished-history inspection and the required cleanup complete." No push from this repository until the director settles the unpublished history against his earlier direction that history is append-only. The push trigger of 400 commits does not override this.
  - The enforcement script is reusable and is copied, with this repository's own output namespaces (`-0005`). The policy repository's Knowledge Map bundle has moved on (a query script, generated shards): porting it is a later item of this leaf; the bundle here gets the smallest repair that takes its map out of Git.
- **Decided 2026-11-18.**
  - Until this leaf is done, I add or change no generated file in a commit, and I read the staged set before each commit and the commit's file list after it. The working tree stays dirty with the re-derived files.
  - One exception stands until its class is repaired, and it is not mine to switch off by one line: the hook stages the Knowledge Map on any commit that changes what the map is derived from. With the tracking kept and the staging removed, the tracked copy would go stale and the sync check would fail on a fresh checkout and in CI. The Knowledge Map is therefore the FIRST class repaired under item 3 (tracking removed, ignore rule, the hook and CI regenerate it, the bootstrap says to build it after a clone).
  - This leaf comes before the next release (`SV-CORPUS-GRAD.13c.2v.65`): a chain takes its re-key baseline from the tracked tables at a commit.
- **Owed, in this order.**
  1. ✅ *Done 2026-11-18 (`PGEN-REPO-HYGIENE-0005`, checklist below).* The check on the staged set, as doctrine `GENERATED-ARTIFACTS` in the pre-commit hook, forced additions included; and the Knowledge Map out of Git. Still owed under this item: the same check in CI on a pushed range (the hosted run has no staged set, so there it passes on nothing), and `--all-tracked` as a gate once the legacy tracking is gone.
  2. *The inventory*: every tracked file classed as authored, input, or generated, with its producer, by a script that is kept. The two rows "not yet read one by one" are read. ⏳ *First pass done 2026-11-19 (`PGEN-REPO-HYGIENE-0014`): `scripts/tracked_inventory.py`, 0 unclassified. Second pass done 2026-11-19 (`PGEN-REPO-HYGIENE-0015`, the section at the end of this leaf): the 132 baselines read, 0 left; two errors of the first pass corrected; left unread, by rule: 1,498 data files and 207 pages of the evidence bundles, and 4 files.*
  3. *Per class* (✅ the Knowledge Map, `-0005`; ✅ the ten book renders, 523 files, `-0006`; ✅ the bundles' readings, 59 files, `-0007`; ✅ the 15 pages and records a release chain re-derives, `-0008`, on the director's instruction and BEFORE their readers were re-pointed; 13 files left by `--all-tracked`: 10 census pages that other scripts write, 2 compressed payloads, 1 file with a generated header; 42 once `-0015` had declared 29 more; ✅ the lanes' 20 tables and pages, `-0023`, readers first; ✅ the output directory of a legacy test, 15 files, `-0024`; ✅ the standards' grammar extracts and one report, 10 files, and the vendored `.gz` read as the input it is, `-0025`; ✅ the regex corpus's 7 derived files, `-0026`, their reader first; ✅ six census pages a script writes, `-0027` (the four others are written by hand and are not generated); ⏳ 1 left: the compressed measurement of a bundle, read with the bundles): the tracking removed (`git rm --cached`), the ignore rule, the producer writing to ignored storage inside the repository, every gate and doctrine that reads the tracked copy re-pointed, and the regeneration verified from a clean checkout. The classes `-0523` left in the working tree first, so that the tree is clean again. Known readers of a tracked copy: the book lockstep and render checks, the Knowledge Map's sync check, `IDENTITY-CARRIER-CURRENCY`, `GENERATED-REPRODUCIBILITY`, the chain's re-key baseline (`REKEY-SNAPSHOT: … commit=`), the census gates.
  4. ✅ *Done 2026-11-19 (`PGEN-REPO-HYGIENE-0055`).* *The books.* The director reviews the mdBooks. With no render in Git, the README says how to build and open each one. The README's *Documentation* section: built books are not in Git; one command builds and checks all eleven (`make -C rust SHELL=/bin/bash mdbook_docs_gate`; measured, the `index.html` of 11 of 11 books written by that one command, 3 s); where one book's build lands; the list of the eleven is the table of *Parser Families* in the platform book, which the README links (the README policy keeps inventories out of the README). The prerequisites line says a book is read by building it and where CI pins `mdbook`. `README.md`: 185 lines, 9,030 bytes (`wc -l -c`); the README doctrine passed on the staged file. Until item 8 (the site CI publishes) a reader without `mdbook` reads the Markdown source.
  5. ✅ *Done 2026-11-19 but for 29 lines that ride the next release chain.* *First part done 2026-11-19 (`PGEN-REPO-HYGIENE-0057`, checklist near the end of this leaf): the one instruction that said to stage a render, and 29 stale phrases in 15 files (documents, decision records, nine scripts); the second part is measured there (257 script lines in 61 files to read, and the names); its first step, the doctrine registry and table, is `-0060`, which also classifies the rest and decides the word (*canonical*). Its second step, the names (the comparator's four options, the register's field, the gate summary's keys, the published blocks, the adjudicator's memo message), is `-0061`, with each earlier spelling read for one release. Its third step, `-0062`: the 196 remaining lines read, 73 corrected in 23 files, 135 kept as true, 29 left for the release chain in four files whose bytes key a reading (`SV-CORPUS-GRAD.13c.2v.65` item 9).* *Every instruction that says to commit a regenerated output*: `COMMIT.md`, `DOCTRINE_ENFORCEMENT.md`, `README.md`, `MEMORY_ARCHITECTURE.md`, the release scripts' comments, each corrected. *And the names that still say "tracked" for a file that no longer is* (added by `-0023`): the register's `tracked_assertion_command`, the comparator's `--assert-tracked`, the SystemVerilog status block's "the register's tracked assertion", and the scripts' comments that call a lane table tracked. They name the canonical copy on disk; renaming them moves a published block and several scripts at once, so it is one slice of its own.
  6. ✅ **DECIDED 2026-11-19 by the director's delegation (`PGEN-REPO-HYGIENE-0040`, checklist at the end of this leaf): the unpublished commits are published as they are; no commit is rewritten; every push is read first.** Was: *For the director*: whether the unpublished commits, which hold generated files, are published as they are (the history is append-only by his earlier direction). No push until he settles it.
  7. ✅ *Done 2026-11-19 (`PGEN-REPO-HYGIENE-0068`).* *Measured and planned 2026-11-19 (`PGEN-REPO-HYGIENE-0064`, section near the end of this leaf): the newer bundle bounds a card at 819 bytes per line and 121 of the 362 cards here exceed it; three slices decided (the cards fit, the core is copied in, the old generator is retired). ⛔ WAITS FOR THE DIRECTOR since `-0066`: the core also refuses 13 ids and would write 315 topic shards against its limit of 256, because it takes a card's topic from the first two words of its id; the recommendation is in that section. ✅ DECIDED 2026-11-19 by the director's delegation (`-0067`): the canonical core with one declared change (a card states its topic), a closed register of 17 topics, no bound raised; cards step A done there; ✅ step B done, `-0068`: ITEM 7 IS DONE.* *The Knowledge Map bundle of the policy repository*, ported (its query script and generated shards).
  8. ✅ *Done 2026-11-19 as far as a commit can (`PGEN-REPO-HYGIENE-0063`, checklist near the end of this leaf): the builder, the workflow, the doctrine arm and the mirror's replay exist; the Pages setting, the first hosted run and the pages that name the site's address are owed at the first push.* *The built books, published by CI* (decided 2026-11-19, below): a workflow that builds the eleven books from source with the pinned `mdbook` and deploys them as a GitHub Pages site through the artifact-based deployment, so that no built file enters any branch; registered wherever the CI mirror and `FLOW-INTEGRITY` list workflows; the repository's Pages setting (source: GitHub Actions) switched on with the first push that carries it; then the contracts and build-recipe pages name the site.
  9. ⏳ *Design decided and the first writer moved 2026-11-19 (`PGEN-REPO-HYGIENE-0069`, checklist at the end of this leaf): one mdBook preprocessor that every book registers renders a derived block at build time from a closed registry of writers; the doctrine roster is moved (one block, one page), the built book byte-identical before and after. Second slice done (`-0070`): the durations table. Third (`-0071`): the ten grammar references, a new writer class `build`, and the Pages workflow builds the binary they need. Fourth (`-0072`): the svpp contract reference's 67 blocks; the svpp integration contract becomes a chapter of its book. Fifth (`-0073`): the eleven family status blocks, three of them `host`. ⏸ **DEFERRED 2026-11-20 under the director's session directive §24** (product work first; `docs/decisions/feedback_product_work_priority_and_deferral.md`): the rest of this item is governance and blocks no product work (a release commits a page whose unregistered block is current, which `COMMIT.md` allows; the commit hook refuses any new generated file). What reopens it: the director's order to push (the site is published by the first push, and before it the site needs a tracked one-line-per-release record of each corpus tuple for the three `host` status blocks), or a release step that cannot run because of a block. Remaining, in order: the svpp contract reference's 67 blocks, the eleven status blocks, the certification table; then the five stamped records.* *The files a hand wrote that hold a block a command writes* (re-scoped 2026-11-19 by the second pass, `-0015`). The answer keys are NOT such files: I had read them wrongly (the correction is in the second pass's section); they are written whole and leave Git under item 3. What is such a file: 39 pages with a `<!-- BEGIN DERIVED` block and 4 contracts with a stamped `identity` block (class `mixed` in the inventory). Decided: the block is generated content and leaves the tracked file; the design (for a book page, the block injected when the book is built; for a contract, a local record beside it) is this item's own slice, after item 3.
- **Decided 2026-11-19, by the director's delegation** ("Decide for yourself", with the bar: it benefits PGEN and is sota, signoff and production-grade).
  - *Built books: published, by CI, from source.* The repository is public (`gh repo view`: `PUBLIC`), so a site shows nothing the Markdown source does not already show. The books are the teaching surface of the integration contracts: the renders were tracked so that a consumer could read a book without `mdbook`, and taking them out of Git must not take that away. A site built by CI on each push is how a book is published without tracking its output. The deployment is the artifact-based one: a `gh-pages` branch would put generated files back into Git. Until the workflow lands and a push is allowed, a consumer reads the Markdown source or builds the book. Owed as item 8.
  - *The table of chain durations: kept.* `docs/tasks/artifacts/sv_corpus_grad/svpp_ceremony_durations.tsv` is 22 lines: one row per release ceremony, seven durations and a note. No command can write a past row again, and the canonical policy asks for exactly this ("Record concise outcomes and regeneration commands rather than bulk proof outputs"). It stays one line per run: a chain's per-step timings stay in its scratch directory.
  - *The answer keys: not kept as they are; split.* I had kept them whole. The rule I apply instead: the file where a hand-made decision is first written is a source and stays; a value a command derives is an output. `stimuli/sv/characterization/adjudication_manifest.tsv` holds both in one row: `observed` is what the lane measured, `expected`, `adjudication` and `basis` are decisions. Untracked whole, it would lose the decisions; kept whole, it keeps a measured column in Git. So it stays tracked, reported as not yet compliant, until the inventory splits it. The same reading for every file of its kind. Owed as item 9.
- **Tier.** OPS: repository policy, hooks, release scripts. No parser byte.

###### Acceptance Checklist (enforced) — `.3` item 1 and the Knowledge Map class (`PGEN-REPO-HYGIENE-0005`)

- [x] **REPRODUCE / ISSUE** — `git show --stat 31eb84c0d` lists 9 files where 8 were staged: the ninth is `KNOWLEDGE_MAP.md`, 16 lines changed, in a commit whose message says it was left out. `git ls-files KNOWLEDGE_MAP.md` printed the path: the derived index was tracked. No check read the staged set for a generated file: `-0523` was split by hand from a list.
- [x] **ROOT CAUSE (WHY + WHERE)** — `.githooks/pre-commit`, the line `git add "$(… gen_knowledge_map.sh --print-map-path)"`: the hook regenerated the map and staged it before the doctrines ran, by the bundle's design ("regenerate + stage", `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md`). `knowledge-map/scripts/check_knowledge_map.sh` failed on a checkout with no map ("run … and commit it"), so the tracking could not be removed alone. `rust/scripts/ci_workflow_local_gate.sh` holds the root documents as an exact set against `git ls-files`, the map among them. Each read in the file; the hook's effect reproduced by the commit above.
- [x] **FIX** — the hook regenerates the map and stages nothing; the bundle's snippet says the same. The check compares the LOCAL map with a fresh regeneration, writes it where there is none, and fails on a stale one. The map's tracking is removed and `/KNOWLEDGE_MAP.md` is ignored; the mirror's roster drops it in the same commit. `scripts/check_generated_artifacts.py`: the director's mechanism copied (the staged index blobs, `--all-tracked`), with this repository's namespaces and a `--self-test`; registered as doctrine `GENERATED-ARTIFACTS`, mirrored in `DOCTRINE_ENFORCEMENT.md` and the book's derived block. The three agent bootstraps carry the rule and say to build the map after a clone.
- [x] **ADDRESSED (verified)** — `grep -c 'git add' .githooks/pre-commit` prints 0. The check on the map, in three states: fresh `rc=0`; absent `rc=0` with "was absent: the local view is written", and the written file equals the one moved away (`cmp`); stale (one line appended) `rc=1` with "OUT OF SYNC". `check_generated_artifacts.py --self-test`: `36 cases, 0 failed`, among them five additions staged in an alternate index (an ignored file added by force, a generated header under an authored name, a book render, the Knowledge Map, a readings file), each refused with its reason, a removal of tracking accepted, and the real index's digest unchanged. With the map's deletion staged the staged check reads `OK`.
- [x] **NO REGRESSION** — the generated parsers are byte-identical: no file under `rust/src`, `grammars/` or the generator is in the commit (`git diff --cached --name-only`), and `GENERATED-REPRODUCIBILITY` passes in the same run. `scripts/check_doctrines.sh`: 55 of 55 on the staged set (54 before, and the new one; 51 registered doctrines and 4 checks of the registry itself, and the main book's published count moves from 50 to 51). The root-document roster equals `git ls-files` (`diff`, empty). The regenerated map is byte-equal to the one the hook wrote for `-0003` (360 facts, 2,513 question keys). `--all-tracked` counts 610 legacy outputs after this commit (611 before: the map is gone from the index); no other file's tracking changed.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (the new row, the Knowledge Map's row), `docs/book/src/the-enforced-doctrines.md` (its derived block), the bundle's README, FAQ, architecture page and hook snippet, `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.gitignore`, the decision record, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`. Not rebuilt into Git: the main book's render (a generated file; it is rebuilt on disk).
- [x] **NEUTRALITY TIER** — OPS: a hook, two check scripts, the CI mirror's roster, documents. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3`, the class of the book renders (`PGEN-REPO-HYGIENE-0006`)

- **What the class was.** The HTML render of each of the ten per-parser mdBooks, tracked beside its source so that a book could be read on GitHub without `mdbook` (the `.gitignore` said so, as did four integration contracts, eight build-recipe pages, the main book and the roadmap). The main book's render was already ignored.
- **What a consumer loses when this is pushed, and what I decided.** The rendered pages are no longer on GitHub. The Markdown source of every page is, from each book's `src/SUMMARY.md`, and `mdbook build docs/<book>` writes the HTML. I did not add a publication of the built books (a Pages site or a release asset): that is a new outward-facing surface and the director's to order. It is listed for him under item 6.
- [x] **REPRODUCE / ISSUE** — `git ls-files 'docs/*-html/*' | wc -l` printed 523 (ten directories, 44 to 67 files each); `scripts/check_generated_artifacts.py --all-tracked` counted them as `523 generated destination/type: docs/*-html/*` of 610.
- [x] **ROOT CAUSE (WHY + WHERE)** — tracked by decision, not by accident: `.gitignore` ("intentionally TRACKED in git so the rendered regex parser integration book is browsable directly on GitHub"), and `git ls-files` shows the ten directories. No gate needs the tracking: each `rust/scripts/*_parser_book_gate.sh` runs `mdbook build` first and then checks that the landing pages exist on disk (`grep -c 'mdbook build'` prints 1 for each of the ten scripts), and `book.toml` of each book sets `build-dir = "../<book>-html"`.
- [x] **FIX** — the tracking of the 523 files removed (`git rm -r --cached`); `docs/*_parser_book-html/` ignored; the gates' step renamed from `tracked_html_check` to `html_output_check` (27 occurrences in nine scripts) and their comments reworded (five scripts); 27 sentences reworded in five contracts and eight build-recipe pages, and the main book's family page, the roadmap and one page of the SystemVerilog book.
- [x] **ADDRESSED (verified)** — `git ls-files 'docs/*-html/*' | wc -l` prints 0 on the staged index and `--all-tracked` counts 87 (610 before). The renders are on disk and ignored (`git check-ignore`). `make -C rust SHELL=/bin/bash systemverilog_preprocessor_parser_book_gate` and `vhdl_parser_book_gate`: `rc=0`, `pass: html_output_check`. The VHDL gate again with its render directory moved away, as on a fresh checkout: `rc=0`, the directory built and the same line. `git grep -i 'tracked html'` over the live documents and scripts: no line (the history files and task trees keep theirs).
- [x] **NO REGRESSION** — the generated parsers are byte-identical: no file under `rust/src`, `grammars/` or the generator is in the commit, and `GENERATED-REPRODUCIBILITY` passes in the same run. The nine books whose pages changed build (`mdbook build`, `rc=0` each); the svpp render reads `backticks_outside_code=0`; `bash -n` on the ten gate scripts; `scripts/check_doctrines.sh` 55 of 55 on the staged set; the contract reference of the svpp parser `OK`.
- [x] **LOCKSTEP** — the five contracts, the eight build-recipe pages, `docs/book/src/parser-families.md`, the roadmap, `.gitignore`, this leaf, the decision record, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: ignore rules, gate scripts' labels and comments, documents. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3`, the class of the bundles' readings (`PGEN-REPO-HYGIENE-0007`)

- **What the class was.** What an evidence bundle's runner prints on a probe, kept as `readings_*.txt` beside the bundle's texts: 59 files in 13 bundles. A reading on an older release cannot be written again: its probe is not kept. So the record of such a reading is the totals line its README quotes.
- [x] **REPRODUCE / ISSUE** — `git ls-files docs/tasks/artifacts | grep -c '/readings_'` printed 59; `check_generated_artifacts.py --all-tracked` counted `59 generated destination/type: docs/tasks/artifacts/*/readings_*.txt` of 87.
- [x] **ROOT CAUSE (WHY + WHERE)** — each bundle's runner was run with its output redirected into the bundle and the file committed with the release (`git ls-files` shows them under 13 directories; the release scripts' `post_chain` step writes two of them). No script outside the bundles reads one: `git grep -l 'readings_[a-z0-9_]*\.txt' -- scripts rust/scripts` names only the new check.
- [x] **FIX** — before the tracking was removed, a script read each of the 59 readings against its bundle's README. The final totals line of 35 was quoted there word for word. For the others it is now: 19 lines added in eight READMEs, and four sentences for readings no page had named (two bundles' readings on service `1.1.2`, one bundle's on `1.0.21`, one more service reading). The three readings of `triple_quoted_string_outside_lists` have no totals line: their rows were counted and the counts written. The two readings of the engine tree's `parser_reuse` are recorded in their parent's README, the first with its lines, since no binary that writes it is kept. Each of the 13 READMEs now says the readings are local outputs and what stands as the record. Then `git rm --cached` on the 59 files and the ignore rule `docs/tasks/artifacts/**/readings_*.txt`.
- [x] **ADDRESSED (verified)** — `git ls-files docs/tasks/artifacts | grep -c '/readings_'` prints 0 on the staged index; `--all-tracked` counts 28 (87 before). The same script again after the edits: 54 of the 57 readings that sit beside a README have their final line in it word for word, and the other 3 are the ones with no such line. The files are on disk and ignored (`git check-ignore`), the four new ones of service `1.1.7` among them.
- [x] **NO REGRESSION** — the generated parsers are byte-identical: no file under `rust/src`, `grammars/` or the generator is in the commit, and `GENERATED-REPRODUCIBILITY` passes in the same run. `scripts/check_doctrines.sh` 55 of 55 on the staged set; the table check on the staged READMEs.
- [x] **LOCKSTEP** — the 13 READMEs, `.gitignore`, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: an ignore rule and documents. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3`, the pages and records a release chain re-derives (`PGEN-REPO-HYGIENE-0008`)

- **The director, 2026-11-19.** "A handoff-ready checkpoint means the repo is not dirty"; "At a handoff-ready checkpoint, git status shall return nothing"; of the 15 files the working tree held modified: "Shall all these be version controlled? if not then please git ignore them." He offered to ignore whole directories (`docs/tasks/artifacts/`, `rust/test_data/`, `stimuli/sv/characterization`) and left the choice to me.
- **What I had done wrong.** Since `PGEN-SV-CORPUS-GRAD-0523` I left the files its chain re-derived modified in the working tree, and three status reports called that "not clean by design". The handoff rule has no such state. A file that is not to be committed and is still tracked has its tracking removed; it is not left modified.
- **Decided.** No directory is ignored whole: each of the three also holds authored sources (a bundle's texts and runner, hand-made adjudications, test inputs), and an ignored directory would hide a new one of those. The 15 files are ignored by class, with rules that stand at the end of `.gitignore`: a re-inclusion there (`!docs/**/*.md`) decided against a rule placed above it, and the census pages showed as untracked on the first attempt.
- **Tried first, and withdrawn.** Putting `HEAD`'s copies back on disk, with the re-derived ones parked: `PIPELINE-LANE-CURRENCY` and `CORPUS-KEY-INTEGRITY` failed (the pages name release `1.0.24`'s probe `77426d97bbfa`, the binary on disk is `eeebdad524c9`). The re-derived copies went back on disk.
- [x] **REPRODUCE / ISSUE** — `git status --short` listed 15 modified files after four commits of this leaf: eight census pages, five pages under `stimuli/sv/characterization/` and its `store_gate_cache.tsv`, `rust/test_data/grammar_quality/generated_reproducibility_v0.json`; `git ls-files` printed each.
- [x] **ROOT CAUSE (WHY + WHERE)** — the release chain writes these files at tracked paths (`scripts/svpp_release_ceremony.sh` and the lanes' scripts) and `PGEN-SV-CORPUS-GRAD-0523` did not commit them, by the rule; nothing then removed their tracking, so `git status` kept listing them. `git rm --cached` then took each of the 15 paths: each was tracked.
- [x] **FIX** — `git rm --cached` on the 15 files; six ignore rules at the end of `.gitignore`; the three agent bootstraps and the decision record say that a tracked file a run re-derived is untracked and ignored, never left modified.
- [x] **ADDRESSED (verified)** — with the change staged, `git status --short` lists the staged entries alone, no unstaged and no untracked path; `git check-ignore` holds for each of the 15; `check_generated_artifacts.py --all-tracked` counts 13 (28 before). The 15 files on disk are the chain's, byte for byte: a copy made before anything moved is in `rust/target/svpp_1025r/rederived_tracked/` with a manifest of digests, and `cmp` reads equal on each.
- [x] **NO REGRESSION** — the generated parsers are byte-identical: no file under `rust/src`, `grammars/` or the generator is in the commit, and `GENERATED-REPRODUCIBILITY` passes in the same run, reading its record from disk. `scripts/check_doctrines.sh`: 55 of 55 with the 15 files untracked and on disk, `PIPELINE-LANE-CURRENCY`, `CORPUS-KEY-INTEGRITY` and `CORPUS-CENSUS-CURRENCY` among them.
- [x] **LOCKSTEP** — `.gitignore`, `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, the decision record, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: ignore rules and documents. No engine byte, no grammar byte, no parser byte.
- ✅ **Measured 2026-11-19 (`-0009`, the section below): 7 doctrines fail with the 15 absent, none passes on one; the repairs are ordered there.** Was: **NOT measured, and owed before any push**: what each reader of these files does on a checkout that has none of them (hosted CI, the push mirror's export). The readers found so far, by `git grep` on the file names and by the two doctrines that failed when the pages were changed (the census pages' readers are not listed yet): `scripts/check_pipeline_lane_currency.sh`, `check_corpus_census.sh`, `check_baseline_identity.sh`, `check_generated_reproducibility.sh`, `check_corpus_key_integrity.sh`, `report_family_status.sh`, `audit_done_bar.sh`, `emission_delta.py`, `sv_ceremony_binaries.sh`, `sv_rekey_movers.py`, `rust/scripts/sv_external_corpus_conformance_gate.sh`, `json_parser_book_gate.sh`. Each must write the page again where a command can (the lane's pages are renders of its tables) or refuse by name, and none may pass on a missing file. That is this leaf's next step. Pushes are held in any case (item 6).

###### `.3`, the readers of the 15 on a tree that lacks them — measured 2026-11-19 (`PGEN-REPO-HYGIENE-0009`, documents only)

- **How.** A scratch script (`rust/target/hygiene3/measure_missing15.sh`) checked the 15 files against the kept manifest
  (`rust/target/svpp_1025r/rederived_tracked/MANIFEST.sha256`, 15 of 15 equal), moved them aside, ran
  `scripts/check_doctrines.sh` on the tree as it stands otherwise (generated parsers, binaries and corpora present, so the
  one variable is the 15 files), and restored them under a trap: `RESTORED: 15 files, digests equal to the manifest`, no
  check re-wrote any of them, `git status` empty after. Hosted CI runs the same doctrine set on a fresh checkout.
- **Result: 7 doctrines FAIL, 44 pass, and none of the 44 passes on one of these files** (the two others that name them,
  `IDENTITY-CARRIERS` and `GENERATED-ARTIFACTS`, derive their population from the index or name the paths only to classify
  them). So a push now would turn the hosted CI red; pushes are held in any case (item 6).

  | doctrine | what it reads | its line with the files absent |
  |---|---|---|
  | `GENERATED-REPRODUCIBILITY` | `generated_reproducibility_v0.json`, its tier-1 record | "is missing — record it with `--rebaseline`" |
  | `BASELINE-IDENTITY` | its register of `rust/test_data/grammar_quality/` | "register row `generated_reproducibility_v0.json` names nothing" |
  | `FAMILY-STATUS-CURRENCY` | `report_family_status.sh` → `audit_done_bar.sh` → the same record | "`audit_done_bar.sh` exited 3 (MISCALIBRATED)" |
  | `CORPUS-CENSUS-CURRENCY` | the three SV lane pages under `stimuli/sv/characterization/` | "the tracked census report is missing", three breaches |
  | `CORPUS-KEY-INTEGRITY` | arm A6, `sv2023_lane/census.md` | "the raw two-edition census printed no parsable summary" |
  | `PIPELINE-LANE-CURRENCY` | arms 2 to 6: the pipeline pages and three census pages | "does not exist; run without --check to publish it" and four more |
  | `SV-STORE-GATE-BANK` | `store_gate_cache.tsv`, a memo | five arms of 13 fail |

- **Decided: the rule every reader of a local output follows** (the canonical policy: outputs are regenerated, a check
  never depends on a tracked output, and an adoption in progress says where it stands):
  1. Where the output is a function of tracked inputs and costs seconds, the reader WRITES it at its ignored path when it
     is absent and checks against what it wrote (the Knowledge Map's repair, `-0005`).
  2. Where the output needs what a fresh checkout does not have (local dumps, a corpus run, a built probe), the reader says
     `NOT EVALUATED — <path> is a local output this checkout does not have; <the command that writes it>` and does not
     block. Where the output exists, the reader checks it as before and FAILS when it is wrong.
  3. A memo that is absent is a miss: the reader re-measures, it does not fail.
  4. No reader prints a pass about a file it did not read. A register that lists tracked baselines drops a file whose
     tracking was removed.
  - **The cost, stated:** on a fresh checkout (hosted CI) the arms of rule 2 no longer enforce anything; the currency they
    guard is enforced where the outputs exist, the development host's commit hook and the release chain. That is a
    narrower CI tier than before, and the status reports say so until a CI job can produce the outputs itself.
- **Owed, in this order** (each its own slice, each with a RED control: absent → NOT EVALUATED by name, present and wrong →
  FAIL, present and right → OK, written where rule 1 applies):
  (a) ✅ done (`-0010`, checklist below) the record's three readers: `BASELINE-IDENTITY`'s register row, `GENERATED-REPRODUCIBILITY`, `audit_done_bar.sh`;
  (b) ✅ done (`-0011`, checklist below) `CORPUS-CENSUS-CURRENCY` on the three SV lane pages (re-measured after (a): `FAMILY-STATUS-CURRENCY` passes, its only blocker was C8, and it reads the verdict-coverage tables, not these pages);
  (c) ✅ done (`-0012`, checklist below) `CORPUS-KEY-INTEGRITY` A6 and `PIPELINE-LANE-CURRENCY` arms 2 to 6, renders of the
      lane dumps (rule 1 where the dumps exist, rule 2 where they do not);
  (d) ✅ done (`-0013`, checklist below) `SV-STORE-GATE-BANK` on its memo (rule 2 at the gate, as for an absent probe; the
      adjudicator, the memo's reader proper, already re-measures on a miss: rule 3);
  then the measurement again: ✅ **51 of 51 with the 15 absent** (`-0013`). The release tools that read these pages
  (`sv_ceremony_binaries.sh`, `sv_rekey_movers.py`, `emission_delta.py`, the conformance and json book gates) run on the
  host where a chain has just written them; each is read in the slice of the doctrine that reaches it.

###### Acceptance Checklist (enforced) — `.3`, slice (a): the reproducibility record's three readers (`PGEN-REPO-HYGIENE-0010`)

- **What changed.** `GENERATED-REPRODUCIBILITY` reads the record as a local output (rule 2: absent → NOT EVALUATED by name,
  pointing at `--verify`); `BASELINE-IDENTITY` takes its population from the index and the record's register row is
  removed (rule 4); `audit_done_bar.sh`'s control C8 reads the reproducibility gate's tracked roster (`PAIR`, `FAMILIES`,
  `SEED`, which that gate holds equal to the Makefile), the source the record's keys were always written from.
- **Found doing it, each owned.** The baseline-identity probe had six rotted arms and nothing runs it: repaired here
  (`28 arm(s) behaved as specified, 0 did not`), the class owned by `DOCTRINE-GAP-OWNERSHIP.26`. Its arm 16 exposed a
  latent frontend defect: a `/* */` comment or stray text after a return template turns it into a scalar, exit 0
  (`EBNF-FRONTEND-SILENT-TRUNCATION.7`, measured on five edits).
- [x] **REPRODUCE / ISSUE** — with the 15 files moved aside (`-0009`): `generated-reproducibility: … is missing` (exit 2),
  `baseline-identity: register row … names nothing`, `audit_done_bar.sh exited 3 (MISCALIBRATED)`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_generated_reproducibility.sh` `tier1()`: `[ -f "$BASELINE" ] || die` ahead
  of the `generated/` test; `scripts/check_baseline_identity.sh` `population()`: `os.listdir` of the directory, so the
  ignored record counted on the development host and its row named nothing on a fresh checkout;
  `scripts/audit_done_bar.sh` C8: `REPRO_BASELINE`'s `artifacts` keys as the ground truth for which grammars ship a
  parser. Each read in the file and reproduced by the run above.
- [x] **FIX** — the three edits described above, the register row removed, the probe's arms 9, 9b, 12b, 13, 13b, 14, 16, 18.
- [x] **ADDRESSED (verified)** — before → after on the symptom, the `HEAD` script against the edited one with the record moved
  aside and restored (`rust/target/hygiene3/before_after_a.sh`): GENERATED-REPRODUCIBILITY rc 2 → rc 0 with
  `NOT EVALUATED — … is a local output`; `audit_done_bar.sh` rc 3 MISCALIBRATED → rc 0, and its RED control (the roster
  unread) rc 3; BASELINE-IDENTITY with the record on disk, untracked, row removed: rc 1 (`is in the baseline directory
  with NO register row`) → rc 0, and rc 0 with the record absent. `check_generated_reproducibility.sh --self-test`
  `29/29 arms behaved as designed` (the new arm: the record absent, generated/ present → rc 0, named, no OK line), under
  the memory guard, 7 min 32 s. The baseline-identity probe: 28 of 28, no residue.
- [x] **NO REGRESSION** — with the record present every reader reads as before: tier 1 `OK (11 artifacts unmoved, emission
  sources unmoved since 9f8a55f …)`, `audit_done_bar.sh` rc 0, BASELINE-IDENTITY's probe arms 1 to 15 unchanged and
  passing. The record and the register restored byte-identical after every perturbation. No file under `rust/src`,
  `grammars/` or the generator in the commit. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (two rows), the book's derived doctrine block (`report_doctrines.sh --check`
  rc 0), `EBNF-FRONTEND-SILENT-TRUNCATION.md` (`.7`), `DOCTRINE-GAP-OWNERSHIP.md` (`.26`), this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: three checks, one register row, a probe. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3`, slice (b): `CORPUS-CENSUS-CURRENCY` on the three SV lane pages (`PGEN-REPO-HYGIENE-0011`)

- **Re-measured after (a)**, the 15 files moved aside and restored (`measure_missing15.sh`): four doctrines fail
  (`CORPUS-CENSUS-CURRENCY`, `CORPUS-KEY-INTEGRITY`, `PIPELINE-LANE-CURRENCY`, `SV-STORE-GATE-BANK`). `FAMILY-STATUS-CURRENCY`
  passes, honestly: the SystemVerilog family's status block derives from `verdict_coverage/` (`family_status_block_v0.json`,
  `corpus_census.systemverilog.kind = verdict_coverage`), not from the lane pages.
- [x] **REPRODUCE / ISSUE** — `HEAD`'s check with the three pages absent: rc 1, `3 breach(es)`, each `the tracked census report is
  missing: stimuli/sv/characterization/characterization*.md`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_corpus_census.sh` `check_family`: `os.path.isfile(report_path)` false → a
  failure, whatever the index says; the three pages are untracked since `-0008`, and a corpus run writes them
  (`family_status_block_v0.json`, each family's `regenerate`).
- [x] **FIX** — an absent report the index does not track is `NOT EVALUATED` (rule 2) with its `regenerate` command; one it
  tracks stays a failure (`report_is_tracked`, which reads a git it cannot run as "tracked", so the excuse needs a reading).
- [x] **ADDRESSED (verified)** — `rust/target/hygiene3/states_b.sh` and a second read of the lines: the pages absent → rc 0, three
  `NOT EVALUATED — systemverilog…: … is a local output this checkout does not have …; it is written by: …` lines and no OK
  line for them; one page present and damaged (a pass count moved by one) → rc 1, three arithmetic breaches naming it;
  the pages present and right → the same `OK (tuple 16336/10022/6314/0/0 …)` lines as before. The self-test: 41 controls
  (38 before), the three new ones drive the predicate, the untracked branch and the tracked branch, the module's verdict
  lists restored after each. Every page restored byte-identical (`cmp`).
- [x] **NO REGRESSION** — the regex and VHDL censuses read as before (`OK (tuple 2189/1879/262/48 …)`, `OK (tuple 13720/4370/9350/0/0 …)`);
  no file under `rust/src`, `grammars/` or the generator; `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: one check. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3`, slice (c): the lane's pages and A6 on a tree without them (`PGEN-REPO-HYGIENE-0012`)

- **What changed.** One answer to "tracked or a local output?", read from the index: `scripts/local_output.py` `is_tracked`
  (a git that cannot answer counts as tracked). Arm 2 (`stimuli/sv/pipeline_vs_raw.py`) and arm 3
  (`stimuli/sv/pipeline_readjudication.py`): an absent local page is written from the render they just made, said first in
  the line, nothing compared. Arms 5 and 6 (`pipeline_sv2023_lane/census.py`) and A6 (`sv2023_lane/census.py`): an absent
  local `census.md` is written from the derivation and the tracked `.tsv` is still compared. Arm 4
  (`rejects_own_file_census/census.py`): the dump checked first, then an absent local page `NOT EVALUATED` by name (rule
  2: writing it re-expands every mover). Both census tools name every absent input instead of crashing on the lane reports
  they read (the measurement's A6 failure was that traceback: `FileNotFoundError: … characterization.md`), and A6 lists
  the two reports among its inputs.
- [x] **REPRODUCE / ISSUE** — with the 15 moved aside (`-0009`, again after `-0011`): `PIPELINE-LANE-CURRENCY` ✗ arms 2 to 6
  (`does not exist`, `no tracked census.md`, two empty STALE lines), `CORPUS-KEY-INTEGRITY` ✗ A6 (`printed no parsable
  summary … <none>`); run alone with the lane reports aside, `sv2023_lane/census.py --check` ended in that traceback.
- [x] **ROOT CAUSE (WHY + WHERE)** — each tool's `--check` treated an absent page as drift whatever the index said
  (`pipeline_vs_raw.py` "the tracked … does not exist", `pipeline_readjudication.py` the drift loop,
  `rejects_own_file_census/census.py` `check()` before its dump test, the two censuses comparing against `""`), and both
  censuses' absent-input lists named the dumps but not the lane reports `derive()` opens.
- [x] **FIX** — the edits above; the lane doctrine's arms 5 and 6 print `census.md WRITTEN` when the tool wrote one.
- [x] **ADDRESSED (verified)** — the 15 moved aside and restored (`MEASURE_ALLOW_DIRTY=1 measure_missing15.sh`): 50 of 51 pass,
  only `SV-STORE-GATE-BANK` left (slice (d)); four pages written while aside, the two census pages byte-identical to the
  originals and the two lane reports equal but for the `Measured at HEAD` line both checks mask; restored digests equal
  to the manifest. Run with the pages aside, each arm says what it did: (2) `was absent … written from the dumps`, (4)
  `NOT EVALUATED — … is a local output`, (5)/(6) `census.md WRITTEN`, A6 `NOT EVALUATED (A6) — … lane reports are local
  outputs`. The lane self-test `arms=11 failed=0` (8 before): I (report and census page absent → written, equal), J
  (rejects census absent → NOT EVALUATED, nothing written), K (re-adjudication report absent → written, equal); with the
  `HEAD` tools in place I, J and K FAIL (`failed=3`), so they are not vacuous.
- [x] **NO REGRESSION** — with the pages present every tool reads as before (rc 0: `PIPELINE-VS-RAW: OK … equals a fresh render`,
  the two censuses `(current)`, `REJECTS-OWN-FILE-CENSUS: OK — identity holds`, `PIPELINE-READJUDICATION: OK`); the
  self-tests: lane 11 of 11, key integrity 29 passed, `SV2023-LANE-CENSUS-SELFTEST: arms=12 failed=0`,
  `PIPELINE-SV2023-CENSUS-SELFTEST: arms=37 failed=0`. No file under `rust/src`, `grammars/` or the generator.
  `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (two rows), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`,
  `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: five SystemVerilog lane tools, two doctrines, one helper. No engine byte, no grammar byte, no
  parser byte.

###### Acceptance Checklist (enforced) — `.3`, slice (d): `SV-STORE-GATE-BANK` on its memo, and the readers step closed (`PGEN-REPO-HYGIENE-0013`)

- **What changed.** `scripts/check_sv_store_gate_bank.sh`: an absent memo the index does not hold → `NOT EVALUATED` by name,
  judging nothing (its five memo arms cannot run), the path the probe-absent branch already takes; an absent memo the
  index holds → FAIL. The memo path is overridable only under a two-variable self-test pair.
- **Tried and withdrawn, measured.** A NOT EVALUATED branch for the LIVE memo-identity arm of
  `stimuli/sv/store_gate_explanations.py`'s own self-test: any edit of that module moves the instrument digest in the memo's
  key (`SV-CORPUS-GRAD.15`, by design), and A10 read `tracked_stale` above 0 with the memo present (the bank 12 of 13).
  Reverted; the bank is 13 of 13 again. The gate never runs the bank without a memo now, so that branch is owed with the
  next change that re-keys the memo anyway (a release chain re-derives it); it is not needed for any doctrine.
- [x] **REPRODUCE / ISSUE** — the 15 moved aside after `-0012`: `SV-STORE-GATE-BANK` FAIL, five of 13 arms (A1, A7, A9, A10, A11).
- [x] **ROOT CAUSE (WHY + WHERE)** — the bank's arms read `stimuli/sv/characterization/store_gate_cache.tsv` directly
  (`probe.sh` A7, A9, A10, A11, and A1 through the module's LIVE arm), and the gate had a not-evaluated branch for an
  absent probe but none for an absent memo.
- [x] **FIX** — the memo branch and its two self-test arms (an absent local memo → NOT EVALUATED, rc 0, no OK line; a memo held
  by an ALTERNATE index and absent from the tree → FAIL, rc 1).
- [x] **ADDRESSED (verified)** — `check_sv_store_gate_bank.sh --self-test` 10 of 10 (8 before); with the memo present the bank
  reads `13/13 as declared (fail=0)`; and the closing measurement, the 15 moved aside and restored
  (`MEASURE_ALLOW_DIRTY=1 measure_missing15.sh`): `DOCTRINES rc=0`, `ALL 51 enforced doctrines PASS` (44 of 51 at `-0009`),
  the four cheap pages written while aside, every file restored to the manifest's digest.
- [x] **NO REGRESSION** — the bank's 13 arms unchanged and passing with the memo present; no file under `rust/src`, `grammars/` or
  the generator; `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: one gate script. No engine byte, no grammar byte, no parser byte.
- **The readers step is closed**: every doctrine reads a tree without the 15 correctly. Next under this leaf: item 2, the
  inventory (the 13 files `--all-tracked` still counts, and the `.tsv` siblings of the pages, still tracked and written by
  the same tools), then items 4 to 9.

###### `.3` item 2, the inventory: first pass (`PGEN-REPO-HYGIENE-0014`)

- **The tool.** `scripts/tracked_inventory.py`: every index entry in one class by an ordered rule that names its evidence. The
  first rule is `scripts/check_generated_artifacts.py`'s own classifier, imported, so the inventory and the commit hook
  cannot disagree about a file the hook names; a submodule pointer is recognised by its mode (160000), not its name; a
  class not yet read file by file is `unread`, by rule, never guessed; anything no rule matches is `unclassified`. The
  table is a local output (`rust/target/tracked_inventory/inventory.tsv`); Git keeps the script and these counts.
  `--self-test` 22 cases; three mutants RED (the generated rule off: 5 cases; the submodule test off: 1; the path rules
  ahead of the generated classifier: 5).
- **The first pass, on `0e559334c`'s tree (7,567 tracked files): unclassified 0.**

  | class | files | rules |
  |---|---|---|
  | authored | 2,290 | documents 1,211; code 1,077; records 2 (the grammar revision register, a note) |
  | input | 3,621 | test texts 2,387; vendored third party 810; standards' text 399; submodule pointers 24; one upstream lock |
  | generated | 22 | the hook's classifier 13; the derived regex corpus 7; a legacy test's outputs 2 |
  | unread | 1,634 | evidence-bundle data 1,498; baselines and answer keys 132; read-needed 4 |

- **Nine generated files found that the hook's classifier does not name**, each with its producer read in the script:
  the seven `.json` / `.jsonl` files under `regex_corpus_bundle/corpus/` (written by `fetch_regex_corpora.py`, the
  inventories, and `normalize_pcre2_compile_oracle.py`, the compile-oracle cases, skips and summary, from the vendored
  upstream testdata; the regex census and `REGEX-ORACLE-ANCHOR-SYNC` read them, so their tracking is removed the way the
  15 were, readers first), and `stability_test_results/stability_test_report.txt` and `pipeline_input.txt` (written by
  `tests/experimental/run_stability_tests.pl`). They join item 3's classes.
- **Two judgement calls, decided.** The standards' text under `docs/{systemverilog,verilog,vhdl}/` is an INPUT: it was
  converted once from the IEEE documents, which are not in the repository, and no command here writes it again; it is
  the reference the LRM rule reads. `rust/Cargo.lock` is an INPUT: Cargo's resolution of the declared dependencies, the
  pinned build input the offline build reads (the policy keeps dependency declarations).
- **Read-needed (4), recorded.** `parser_libs/sv_{2017,2023}_std/package/std.facts.json`: build inputs embedded with
  `include_str!`, checked in by `SV-EXH-PROOF.3.3.4.b.6.2.37.1`; whether a command derives them is to be read there.
  `json_corpus_bundle/results/json_corpus_results.tsv`: a results table no tracked script writes (last touched
  2026-06-08, `PGEN-EXTERNAL-CORPUS-0006`). `rust/.last_sync_timestamp`: an empty marker nothing writes.
- **Next, in order:** the 132 baselines and answer keys (item 9 decides the split), then the 1,498 bundle data files read
  bundle by bundle (an input a runner reads stays; an output it wrote leaves Git once its README holds the outcome), then
  the four read-needed, then item 3 for every class found.

###### Acceptance Checklist (enforced) — `.3` item 2, first pass (`PGEN-REPO-HYGIENE-0014`)

- [x] **REPRODUCE / ISSUE** — the leaf's table of 2026-11-18 had two rows "not yet read one by one" (138 `.tsv`, 130 `.json`, 766
  under `rust/test_data/`), and no tool classed a tracked file beyond the hook's output patterns.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_generated_artifacts.py --all-tracked` answers one question (does a declared
  output pattern or header match?) and is silent on everything else, so a file outside its patterns was neither known
  authored nor known generated; measured: 676 tracked files carry a "derived / generated" word in their first 4 KB,
  most of them scripts and records that say it in prose, so a word is not a class.
- [x] **FIX** — `scripts/tracked_inventory.py`, ordered rules with evidence, the hook's classifier first, submodules by mode,
  `unread` and `unclassified` explicit; the nine generated files found named with their producers.
- [x] **ADDRESSED (verified)** — `python3 scripts/tracked_inventory.py`: `files=7567 authored=2290 input=3621 generated=22
  unread=1634 unclassified=0`; `--self-test` 22 cases, 0 failed; three mutants RED (5, 1, 5 cases).
- [x] **NO REGRESSION** — a new read-only script; no existing script, gate or document behaviour changed; no file under
  `rust/src`, `grammars/` or the generator. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: a read-only inventory script. No engine byte, no grammar byte, no parser byte.

###### `.3` item 2, the inventory: second pass (`PGEN-REPO-HYGIENE-0015`)

- **The one question, decided.** For each tracked file: *does a tracked command write its bytes?* The evidence is the write
  site, read in the script. The first pass had no stated question, and its rules went by a file's extension and place.
  - A command writes the whole file: **generated**. It is declared in `scripts/check_generated_artifacts.py`, so the commit
    hook refuses to stage it from now on, and it leaves Git under item 3.
  - A hand wrote the file and a command writes a block inside it: **mixed** (a new class). Item 9.
  - No command writes it: **authored** or **input**. Bytes a hand typed or pasted are authored, whichever tool printed them
    first: the hand owns the claim.
  - A command a person runs only to adopt a value into a policy file acts as that person's hand: a ceiling lowered by
    `check_engine_neutrality.sh --rebaseline`, the allow-list written by `make differential_refresh_baseline`, the sample
    drawn once by `corpus_parse_cost.py --select`. No gate and no chain runs one. A command a gate or a chain runs is not a
    hand. The canonical policy keeps such values ("Existing enforcement ceilings are retained", its page on the decision
    records) and asks for "concise outcomes" to be recorded.
- **The 132 baselines, read: none left unread.**

  | what they are | files | class | the evidence |
  |---|---|---|---|
  | the SystemVerilog lanes' tables | 14 | generated | written whole: the three adjudication manifests and the 1364-2005 lane's file list by `adjudicate_external_corpus.py`, the re-adjudication table by `pipeline_readjudication.py`, the clause, rule and rule-fire tables by their three scripts, the five context tables by `pipeline_context.py --write` |
  | contracts a gate stamps | 4 | mixed | expectations written by hand, and an `identity` block `check_baseline_identity.sh --stamp` writes; three gates call it by themselves on a green run, and each of the four blocks reads "auto re-stamped by a GREEN … run" |
  | lists of cases | 64 | input | the annotation suites (41), the regex stress list, the curated preprocessor cases and their nine expected-diagnostics files, six lists of legality cases, four corpus and triage lists, two harness lists; the gates read them and none has a mode that writes one |
  | contracts, registers and policy files | 46 | authored | edited by hand: budgets, ceilings, dispositions, expected totals with a note per change, the eight AST-shape manifests |
  | tables of decisions kept by hand | 3 | authored | the reproducer bank's manifest and its residual rows, and the refuted-rows dispositions; three scripts read them and none opens one for writing |
  | the pinned parse-cost sample | 1 | authored | drawn once and adopted; its header forbids re-derivation per run |

- **Three errors of the first pass (`-0014`), corrected here.**
  1. *Its rule "a Markdown page is authored" was wrong for the pages a script writes.* Six pages of the lanes are written
     whole by lane scripts and were counted as authored: the three adjudication summaries, the clause-coverage and
     rule-coverage pages, and the VHDL lane's report (`stimuli/vhdl/characterization/characterization.md`, written by
     `run_external_corpus.sh vhdl`; the hook named only the SystemVerilog reports). They are generated. And 207 pages under
     `docs/tasks/artifacts/` were counted as authored without being read; 13 of them open with a generator's own
     statement ("Generated by", "Produced by", "DERIVED — do not edit"). They are now `unread` and are read with their bundles.
  2. *My decision of 2026-11-19 on the answer keys rested on a misreading.* I wrote that `expected`, `adjudication` and
     `basis` in `adjudication_manifest.tsv` are decisions first written in that file, to be split from the measured
     `observed`. They are not: `adjudicate_external_corpus.py` writes every column of all three manifests on each run
     (`args.out_manifest.open("w")` and its two siblings) and reads no manifest back. The decisions are first written in its
     source (the pinned per-file rulings), in the suites' own keys, and in the three tables kept by hand. So the manifests
     are generated whole and nothing in them is lost by regenerating; item 9 is re-scoped above.
  3. *"`rust/Cargo.lock` is an INPUT" described a file Git does not hold.* It is ignored (`.gitignore`, the line
     `Cargo.lock`); the rule matched no file and I had not listed its matches. The inventory now prints every rule that
     matches nothing. That the lock is ignored is a finding of its own: leaf `.4`, below.
- **Declared in the hook: 13 → 42.** `check_generated_artifacts.py --all-tracked` now counts the 20 lane tables and pages
  and the 9 files the first pass had found (the regex corpus's seven derived files, two outputs of an old stability
  test). The inventory's `generated` class is that same list, so the two numbers are one: **42 generated files are still
  tracked**. The inventory adds the producer to each (`PRODUCERS`).
- **Found: a block a command writes, inside a file a hand wrote (43 files).** 39 pages hold a block between
  `<!-- BEGIN DERIVED` and `<!-- END DERIVED` that one of six scripts writes (the doctrine table, the family status
  blocks, the certification table, each parser book's grammar reference, the svpp contract's examples, the durations
  table): 91 blocks in all, 67 of them the svpp contract's. Four contracts hold a stamped `identity` block. `COMMIT.md` said such a page "is committed",
  with no reservation. The rule has no such exception ("small size … does not exempt an artifact"), and the canonical
  repository shows the practice: its policy page records "The embedded generated address-member and actual-result tables
  are removed", and a `git grep` there for a generated-block marker in its Markdown pages finds none. **Decided:** a block a
  command writes is generated content; until item 9 moves it out, a mixed file is committed with its block current (the
  doctrines that hold the blocks equal to their derivation stay as they are), and every status report counts the 43 as
  not yet compliant.
- **Checked against a second source: modification times.** A file a run writes again gets a new modification time even
  when its bytes do not change. Of the 20 lane files classed generated, 14 were last written after their last commit
  (by the chain of 2026-11-18 and by other runs). Of the 114 files classed authored or input, 3 were, and each is a
  file a probe perturbs and restores, named in the probe's script: the two subjects of the baseline-identity probe
  (`ADOPTED`, `DEFERRED`, run at 03:25 to 03:30 on 2026-11-19) and the flow-integrity register. The script and its output:
  `rust/target/hygiene3/item2/` (local).
- **Limits, stated.** (1) "No tracked command writes it" was established by reading the scripts that name each file or its
  directory, the two Rust sites that write under `rust/test_data`, and every `--rebaseline`, `--stamp`, `--update` and
  `--write` mode in the scripts; a writer that builds its path from parts and names neither the file nor its directory
  would not have been seen. The modification times are the second net, and they see only this host since each file's
  last commit. (2) The pages outside the lanes and the bundles (959 authored documents) were scanned for a generator's
  statement in their first lines and for a `<!-- BEGIN DERIVED` line; a page a script writes without saying so is not
  seen by either. (3) Of the 13 the hook counted before this pass, three are still not read: a vendored `.gz` test input
  the signature rule flags (a false positive to remove by an authored list of source inputs), a compressed measurement,
  and `docs/verilog/grammar_normalized.ebnf` with a generated-file header.
- **Next, in order:** item 3 for the lane tables and pages (their readers first, as for the 15: the chain's re-key reads
  the manifests at a commit, three censuses and two doctrines read them from disk), then the 1,498 data files and 207
  pages of the bundles, then the four read-needed and the three above, then items 4 to 9.

###### Acceptance Checklist (enforced) — `.3` item 2, second pass (`PGEN-REPO-HYGIENE-0015`)

- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `c000979dc`: `unread=1634`, of which `baseline-unread 132`;
  and three files show the first pass's errors: `stimuli/sv/characterization/rule_coverage_sv_2017.md` opens with
  "Generated by `stimuli/sv/corpus_rule_coverage.py`" and was listed `authored documents`; `adjudication_manifest.tsv` was
  held as a hand-adjudicated table by the hook's own self-test; `git ls-files | grep -i cargo.lock` prints nothing.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/tracked_inventory.py` `RULES`: `("documents", "authored", ("*.md", …))` classed
  every Markdown page by its extension; `baseline-unread` was a holding rule; no rule read a file for a block marker; the
  script printed no rule that matched nothing. `scripts/check_generated_artifacts.py`: `OUTPUT_PATTERNS` named two lane
  pages of `stimuli/sv/characterization/` and none of its tables, and its self-test listed `adjudication_manifest.tsv`
  among the authored examples. Each read in the file; the producers read at their write sites
  (`adjudicate_external_corpus.py` 8358, 8455, 8528, 8583; `pipeline_context.py` 1385 to 1389; `pipeline_readjudication.py`
  726; `rule_fire_partition.py` 268, 278; `corpus_rule_coverage.py` 208, 289; `corpus_clause_coverage.py` 282, 489).
- [x] **FIX** — the hook's declarations gain 17 patterns; the inventory gains the class `mixed`, two content rules
  (`derived-block-page`, `stamped-contract`), the producers table, and five path rules (`test-cases`, `contract`,
  `hand-table`, `pinned-selection`, `bundle-page-unread`, with `baseline-unread` and two rules the hook now covers
  removed); it prints a rule that matches no file.
- [x] **ADDRESSED (verified)** — `python3 scripts/tracked_inventory.py`: `files=7568 authored=2089 input=3685 generated=42
  mixed=43 unread=1709 unclassified=0`, and no `baseline-unread` row; `--self-test` `43 cases, 0 failed`; nine mutants each
  RED and the unmutated control green (`rust/target/hygiene3/item2/mutants.py`: the generated rule off 13 cases, the
  submodule test off 1, no marker read 3, the path rules first 11, the markers before the generated rule 1, the hand
  tables' rule removed 2, the bundle pages' rule removed 2, no producer named 1, a marker anywhere in a line 1).
  `check_generated_artifacts.py --all-tracked`: `42 prohibited or unclassified output path(s)`, each of the 29 new ones
  listed under its pattern; `--self-test` `49 cases, 0 failed` (36 before).
- [x] **NO REGRESSION** — the staged check still passes on this commit's own staged set (no declared output is in it) and still
  refuses the five forced additions of its self-test in an alternate index, the real index unchanged; the 13 files the
  hook counted before are all among the 42; no file's tracking changed; no file under `rust/src`, `grammars/` or the
  generator. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set; `mdbook_docs_gate` for the book page.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (the row), the doctrine registry's sentence and the book's derived doctrine
  block, `docs/book/src/developer-architecture.md` (the policy section: the rule, the one question, the classes, where the
  adoption stands), `docs/book/src/quality-and-closure-model.md` (one stale sentence), `COMMIT.md`, the decision record,
  this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: two repository-hygiene scripts and documents. No engine byte, no grammar byte, no parser byte.

###### `.3` item 3, the lanes' 20 tables and pages: their readers on a tree that lacks them — measured 2026-11-19 (`PGEN-REPO-HYGIENE-0016`, documents only)

- **How.** `rust/target/hygiene3/item3_lane/measure_missing20.sh`: the 20 files' digests taken, their deletions staged
  (`git rm --cached`), the files moved aside, `scripts/check_doctrines.sh` run, then the files moved back, the index reset and
  the digests compared, all under one trap: `RESTORED: 20 files, digests equal to the manifest`, `INDEX: 7568 entries
  (before: 7568); status lines: 0`. No doctrine wrote any of the 20 while they were aside. Everything else stayed in
  place (generated parsers, binaries, corpora, the lane's local dumps), so the one variable is the 20 files.
- **A first run was invalid, and is not counted.** I had run the doctrines with `GIT_INDEX_FILE` exported to a copy of the
  index without the 20, so that the real index would not be written. The variable is inherited by every `git` call,
  including those inside the scratch repositories the doctrines' self-tests create: the copy went from 7,548 entries
  to 1 during the run, and one of that run's eight failures (`CI-MIRROR-DOCS-SURFACES`, "actual root markdown surface:"
  empty) was that damage. Two controls say so: the same check passes with a plain copy of the index exported and
  nothing moved, and fails on the damaged copy with every file present. The real index was never touched. The second
  run stages the deletions in the real index and resets them.
- **Result: 7 doctrines FAIL, 44 pass** (and the four checks of the registry itself). Among the scripts the 44 run, the
  ones that name one of the 20 classify it (`check_generated_artifacts.py`), quote it in the registry's text, or test
  themselves on a throwaway repository (the re-key tools under `SV-CEREMONY-INSTRUMENTS`); I read those three and did not
  trace every tool the 44 call.

  | doctrine | what it reads among the 20 | its line with the files absent |
  |---|---|---|
  | `PIPELINE-LANE-CURRENCY` | the five context tables (arm 1), the manifest and the re-adjudication table (arms 2 to 4) | arm 1 prints the derivation's notes and fails; "REFUSED — tracked input … adjudication_manifest.tsv is absent"; "DRIFT — … pipeline_readjudication.tsv is absent" |
  | `CORPUS-CENSUS-CURRENCY` | the 1364-2005 lane's file list | "the declared lane list … does not exist in this tree, so the denominator … cannot be re-derived at all" |
  | `FAMILY-STATUS-CURRENCY` | the VHDL lane report through the census check; the manifest through the SystemVerilog family's assertion command | "printed no `corpus-census[vhdl]: OK (tuple ` line"; "tracked_assertion_command could not be evaluated" |
  | `CORPUS-KEY-INTEGRITY` | the three manifests (arms A2 to A5) | "the census scanned ZERO keyed rows", then its page reads stale; the provenance census "exited 2"; the parity tables "are NOT a fresh derivation" |
  | `SV-CORPUS-DENOMINATOR` | the manifest | a Python traceback: `FileNotFoundError` in `corpus_verdict_coverage.py` `read_manifest` |
  | `SV-RULE-FIRE-PARTITION` | the rule-coverage table and the partition's two files | "is MISSING — the partition cannot be checked", three times |
  | `SV-STORE-GATE-BANK` | the manifest (arm A7) | a traceback in the arm; `12/13 as declared` |

  Arms 5 and 6 of the lane doctrine and arm A6 of the key doctrine already say `NOT EVALUATED` by name (`-0012`), and the
  census check already says it for the VHDL report.
- **Decided: which of the four rules of `-0009` each file follows.**
  - *The five context tables*: rule 1 where the corpus trees are on disk. `pipeline_context.py` derives them from the
    corpus in seconds, and arm 1 already re-derives them on every commit to compare; an absent local table is written
    from that derivation. Without the corpus trees: rule 2.
  - *The re-adjudication table*: rule 1 where the lane's dumps and the manifest are on disk (its page beside it already
    is, `-0012`); rule 2 otherwise.
  - *The three manifests, their summaries and the lane list; the rule-coverage and rule-fire tables; the VHDL report*:
    rule 2. Each needs a corpus run or the lane's dumps, and a reader that finds one absent says
    `NOT EVALUATED — <path> is a local output this checkout does not have; <the command that writes it>`.
  - *The two clause-coverage files*: no check reads them; `corpus_clause_coverage.py` writes them from the manifest.
- **Owed, in this order** (each its own slice, each with its RED control: absent and untracked → `NOT EVALUATED` by name or
  written; present and wrong → FAIL; present and right → OK; absent and still tracked → FAIL):
  (e) ✅ done (`-0017`, checklist below) `CORPUS-CENSUS-CURRENCY` on the lane list;
  (f) ✅ done (`-0018`, checklist below) `PIPELINE-LANE-CURRENCY` arms 1 to 4;
  (g) ✅ done (`-0019`, checklist below) `CORPUS-KEY-INTEGRITY` arms A2 to A5;
  (h) ✅ done (`-0020`, checklist below) `SV-CORPUS-DENOMINATOR`, `SV-RULE-FIRE-PARTITION`, `SV-STORE-GATE-BANK` arm A7;
      the measurement again after it: ✅ **50 of 51 with the 20 absent**, `FAMILY-STATUS-CURRENCY` left;
  (h2) ✅ done (`-0021`, checklist below; ✅ **51 of 51 with the 20 absent**) `FAMILY-STATUS-CURRENCY`, moved here from (e) on reading it: its producer runs the census check (VHDL), the
      denominator check (SystemVerilog) and the family's leg-3 assertion, which reads the manifests; it is repaired after
      the checks it calls, with the Done-bar audit's leg 3 (`audit_done_bar.sh`) and `corpus_conformance_compare.py
      --assert-tracked`. An assertion whose input is an absent local output is UNPROVEN there, the audit's own word for a
      leg it cannot see, and never UNMET;
  (i) ✅ done (`-0022`, checklist below) the re-key comparator's anchor: a tracked release record, one line per chain,
      in place of the tracked reports; the parity-lag arm's `git show <commit>:…` fixture is recorded under (g);
  (i2) ✅ done (`-0023`, checklist below) the tracking of the 20 removed, their ignore rules, and the measurement again:
       **51 of 51 with the files absent**; `--all-tracked` 42 → 22;
  (j) ✅ done (`-0054`, checklist below; measured in a tracked-files-only copy of the tree, not left to the mirror).
      As opened: **owed before any push**: `rust/scripts/sv_external_corpus_conformance_gate.sh`, which the SystemVerilog
      family-status gate and the `sota-exit-gate` workflow run. It requires the two canonical manifests
      (`require_file`, exit 2) and copies the store-gate memo (`cp`, which has failed on a checkout without it since
      `-0008`). On a checkout without them the comparison with the last release's key is NOT EVALUATED and the gate
      asserts the fresh run alone; its summary must say which, and no reader may take an unevaluated `no_regression`
      for a true one. Measured with the next full mirror, never by a doctrine (it runs both corpus lanes).
  Not readers of a tracked copy, so not in this list: the 25 bundle scripts and the lane's own tools that read the
  tables from disk. The files stay at the same paths on the host where a chain wrote them.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (e): `CORPUS-CENSUS-CURRENCY` on the 1364-2005 lane list (`PGEN-REPO-HYGIENE-0017`)

- [x] **REPRODUCE / ISSUE** — the 20 moved aside and their deletions staged (`-0016`): `corpus-census: 1 breach(es)`, "the declared
  lane list `stimuli/sv/characterization/v2005_lane_files.tsv` does not exist in this tree, so the denominator of
  …characterization_v2005.md cannot be re-derived at all".
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_corpus_census.sh` `lane_list_breaches`: `if not os.path.isfile(lane_path): return
  [breach]`, whatever the index says. The list is written by `adjudicate_external_corpus.py` (`--out-lane-list`,
  `args.out_lane_list.open("w")`) on each run: a local output once its tracking is removed.
- [x] **FIX** — an absent list the index does not hold is `NOT EVALUATED` by name with the lane's producer command, and the
  report's own structure and arithmetic are still checked; an absent list the index holds stays a breach (the same
  `report_is_tracked` the report uses). The message for an absent local report no longer names one commit: it is now
  also true of the VHDL report.
- [x] **ADDRESSED (verified)** — `rust/target/hygiene3/item3_lane/states_e.sh`, the list moved and restored under a trap
  (`RESTORED: equal bytes`): present and right → rc 0, `OK (tuple 2943/2548/395/0/0 …)`; absent and tracked → rc 1, the
  breach above; absent and untracked → rc 0, `NOT EVALUATED — systemverilog_v2005_raw_parse: the lane list … is a local
  output this checkout does not have …; it is written by: …` and the same `OK` line for what was read; present with one
  row removed → rc 1, two breaches (`ispras-sv-tests` 356 published against 355 listed; totals 2943 against 2942). The
  self-test: 42 controls (41 before); the old control "an absent declared list is a BREACH" now drives the tracked
  branch through the seam, and a new one drives the untracked branch.
- [x] **NO REGRESSION** — with every file present the five families read as before (`OK (tuple 2189/1879/262/48 …)`,
  `16336/10022/6314/0/0`, `16336/10048/6288/0/0`, `2943/2548/395/0/0`, `13720/4370/9350/0/0`); no file under `rust/src`,
  `grammars/` or the generator. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: one check. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (f): the lane doctrine's arms 1 to 4 on a tree without the lane's tables (`PGEN-REPO-HYGIENE-0018`)

- **What changed.** `stimuli/sv/pipeline_context.py --check`: each of the five tables is read by itself; one that is absent and
  not in the index is written from the derivation the check has just made (rule 1), one the index tracks and the tree
  lacks is DRIFT, and a DRIFT line now names the table. `stimuli/sv/pipeline_vs_raw.py --check` and
  `stimuli/sv/pipeline_readjudication.py --check`: an absent manifest (and, for the first, an absent context table) the
  index does not hold is `NOT EVALUATED` by name with what writes it; a tracked one missing is REFUSED; a render without
  the manifest is REFUSED with a sentence where the first tool printed a traceback. The rejects-own-file census: an
  absent re-adjudication table the index does not hold is `NOT EVALUATED` by name. The re-adjudication table itself
  was already written when absent and local (`-0012`'s loop covers the page and the table).
- **Found doing it, fixed here.** The doctrine's arm 1 printed, on a failure, the last line of the tool's two streams
  joined. The verdict goes to stderr and 222 lines of per-suite counts and notes go to stdout, so the line shown was a
  note about one include ("fragment …: a tie, not applied") and never DRIFT. This is the line `-0016`'s table quotes for
  arm 1. The arm now prints the tool's DRIFT or REFUSED line.
- [x] **REPRODUCE / ISSUE** — the 20 moved aside and their deletions staged (`-0016`): arms 1 to 4 fail. Each tool alone in that
  state (`rust/target/hygiene3/item3_lane/with_missing.sh`): the context check rc 1; `pipeline_vs_raw.py --check` rc 1 with
  `FileNotFoundError … adjudication_manifest.tsv`; `pipeline_readjudication.py --check` rc 2 "REFUSED — tracked input …
  is absent"; the census rc 1 "DRIFT — … pipeline_readjudication.tsv is absent".
- [x] **ROOT CAUSE (WHY + WHERE)** — `pipeline_context.py` `main`: `current = TSV.read_text() if TSV.exists() else ""`, compared
  whole, so an absent table was a difference whatever the index said. `pipeline_vs_raw.py` `main`: `read_tsv(args.manifest)`
  with no existence test (the check tested the two dumps only). `pipeline_readjudication.py` `main`: the loop over
  `(manifest_path, EXPLAINED_AUDIT, DARK_AUDIT, DARK_ADJUDICATION)` refused before `--check` was read.
  `rejects_own_file_census/census.py` `check`: `if not p.exists(): … DRIFT` for every input but the sv_2023 dump.
- [x] **FIX** — the four edits above, each through `scripts/local_output.py` `is_tracked`; the doctrine's arm-1 line; self-test
  arms L, M, N, O.
- [x] **ADDRESSED (verified)** — the doctrine with the 20 absent and untracked: rc 0, `(1) CONTEXT — PIPELINE-CONTEXT: OK — 5 of 5
  context tables were absent (local outputs): written from this derivation, not compared`, and the five written files
  byte-equal to the originals (`WRITTEN-WHILE-ABSENT … (equal to the original)`, five times); arms 2, 3 and 4
  `NOT EVALUATED — … is a local output this checkout does not have`; arms 5 and 6 as before. The self-test, 15 arms (11
  before), in two states of the index: the tables tracked, `failed=0` (L, M, N, O each read "… the index tracks is
  refused"); their tracking removed with the files on disk, `failed=0` (L "written from the derivation, equal to the
  original", M "NOT EVALUATED by name in arms (2) and (3), and nothing is written", N "written from the dumps, equal to
  the original, and arm (4) reads it", O "arm (4) names the absent local re-adjudication table NOT EVALUATED"). RED
  control: with `HEAD`'s four tools put back and the tracking removed, L, M and O FAIL (`failed=3`); N passes there, as
  it should: it holds what `-0012` already did.
- [x] **NO REGRESSION** — with every file present the six arms read as before (`PIPELINE-LANE-CURRENCY: OK`; arm 1 now says
  "the five context tables equal a fresh derivation"); arms A to K unchanged and passing in both states;
  `PIPELINE-CONTEXT-SELF-TEST: checks=44 failed=0`, `PIPELINE-READJUDICATION-SELF-TEST: checks=12 failed=0`. Every file
  moved by a test restored to its digest (`RESTORED: digests equal; staged entries: 0`). No file under `rust/src`,
  `grammars/` or the generator. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: four SystemVerilog lane tools and one doctrine. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (g): `CORPUS-KEY-INTEGRITY` on a tree without the answer key (`PGEN-REPO-HYGIENE-0019`)

- **What changed.** The three adjudication manifests are the answer key this doctrine checks, and they leave Git. Each of
  A2 to A5 first asks the index about the manifests it reads (`key_inputs`, through `scripts/local_output.py is-tracked`,
  a small command-line form added for the shell doctrines): absent and not tracked → the arm is `NOT EVALUATED` by
  name; absent and tracked → a breach; present → the arm runs as before. The closing line names what judged and what
  did not.
- **Three defects found doing it, fixed here.**
  1. *The closing line claimed arms that had not run.* It read "OK (both censuses self-test alive; key clean; provenance
     residual within ceiling; both published artifacts current; …)" whenever nothing failed, also when A2, A3 or A6 had
     said `NOT EVALUATED`. It now reads `OK for what was evaluated — held: …; NOT EVALUATED: …` in that case.
  2. *A4 did not run on a checkout without the vendored corpora.* The A2/A3 branch for absent corpora ended with
     `return $rc`, before A4. A4 reads the manifests, not the corpora (the header and the registry both say it is
     corpus-independent). It now runs whenever the manifests are here.
  3. *The contradiction census skipped an absent manifest.* `load_rows` has `if not path.is_file(): continue`: with one
     manifest absent it scanned a part of its population, with both absent "keyed rows scanned: 0", and printed a
     verdict. It now refuses by name (exit 2) and writes no page.
- **Left as it is, and why.** `production_parity.py` still ends in a traceback when run alone without the sv_2017
  manifest. Its page (`sv2023_lane/parity.md`, tracked, a generated bundle file) records the tool's own digest, so any
  edit of the tool makes the page stale and would force a regenerated file into this commit. The doctrine no longer
  calls the tool in that state. The edit goes with the bundle's migration.
- **Recorded for item 6 (the unpublished history).** A5's end-to-end control reads two manifests from history
  (`git show b9084e85c:stimuli/sv/characterization/adjudication_manifest.tsv` and its sv_2023 sibling): a fixture that
  lives only in a past commit. It keeps working while that commit is reachable, and it already says `SKIPPED … Not a
  pass` on a shallow clone. A history rewrite that drops generated blobs would remove it.
- [x] **REPRODUCE / ISSUE** — the 20 moved aside and their deletions staged (`-0016`): `(A5) parity.tsv / parity.md are NOT a fresh
  derivation` and no parsable summary; `(A2) the census scanned ZERO keyed rows`; `(A3) … census.md is NOT what the
  census produces today` (a diff against a page of zeros); `(A4) the provenance census exited 2`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_corpus_key_integrity.sh` `run_doctrine` ran each tool with no reading of
  its inputs, and each tool met an absent manifest in its own way: `production_parity.py` `MANIFEST.open` (a
  traceback), `key_contradiction_census.py` `load_rows` (a silent skip), `key_provenance_census.py` (a refusal, exit
  2, which the doctrine read as a breach).
- [x] **FIX** — `key_inputs` and the per-arm branches; `HELD` / `SKIPPED` and the closing line; A4 after the corpora branch;
  the census's refusal; `local_output.py is-tracked`. The seam the self-test uses (`KEY_TRACKED_FORCE`) is assigned
  empty by the script itself, so a value exported by a caller is overwritten (run with it exported as `no` and every
  file present: rc 0, the ordinary closing line).
- [x] **ADDRESSED (verified)** — the doctrine with the 20 absent and untracked: rc 0, three `NOT EVALUATED` lines (A5; A6;
  A2/A3/A4), and `corpus-key-integrity: OK for what was evaluated — held: A1; NOT EVALUATED: A5 A6 A2 A3 A4`. The
  self-test, 34 arms (29 before), in two states of the index: the manifests tracked → `34 passed, 0 failed`, the
  end-to-end arm reading "tracked and absent is refused (rc 1)"; their tracking removed with the files on disk → `34
  passed, 0 failed`, the same arm reading "leaves A2 to A6 NOT EVALUATED by name, A1 held, and the closing line says
  so". The arm for defect 2 runs the real doctrine path on a census that sees no corpora: A2/A3 `NOT EVALUATED`, and
  `(A4) provenance classified over …` printed. The census alone with the manifests absent: `⛔ REFUSING: manifest(s)
  absent: …`, exit 2, no page written.
- [x] **NO REGRESSION** — with every file present the doctrine reads as before, the same four lines and the same closing line
  (`99 IDENTICAL rows`, `key clean over 499 keyed rows`, `provenance classified over 10630 rows (950 clause-cited, 2
  unmatched)`); the 29 earlier arms unchanged and passing in both states; every file a test moved restored to its
  digest. No file under `rust/src`, `grammars/` or the generator. `scripts/check_doctrines.sh` in the pre-commit hook.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, one census tool, one helper. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (h): the denominator, the rule-fire partition and the store-gate bank on a tree without their inputs (`PGEN-REPO-HYGIENE-0020`)

- **What changed.** `scripts/check_sv_corpus_denominator.sh` asks the index about the two manifests before it runs the
  instrument; `scripts/check_sv_rule_fire_partition.sh` asks it about the census table and the partition's two files;
  `scripts/check_sv_store_gate_bank.sh` asks it about the two manifests arm A7 reads. In each: absent and not tracked →
  `NOT EVALUATED` by name, exit 0, no OK line; absent and tracked → a failure; present → as before.
  `corpus_verdict_coverage.py` `read_manifest` refuses an absent manifest in a sentence (it ended in a traceback).
- **Where the controls live.** The first two doctrines had no self-test mode, and a probe nothing runs rots
  (`DOCTRINE-GAP-OWNERSHIP.26`). So each drives its two readings on every run, as two short child runs of itself under a
  pair of variables the script honours only together: one on a path no checkout has, one under an alternate index that
  holds a path the tree lacks (the variable is scoped to that one child; the real index is never written). A control that
  does not behave makes the gate refuse (exit 2). Cost measured: the denominator gate 0.37 s and the rule-fire gate 1.98 s,
  whole. The bank's gate keeps its `--self-test`, two arms more.
- [x] **REPRODUCE / ISSUE** — the 20 moved aside and their deletions staged (`-0016`): `sv-corpus-denominator: FAIL — the census
  instrument refused to run` over a `FileNotFoundError` traceback; `sv-rule-fire-partition: ✗ … is MISSING`, three times;
  `sv-store-gate-bank: FAIL … 12/13 as declared`, arm A7 ending in a traceback.
- [x] **ROOT CAUSE (WHY + WHERE)** — `check_sv_corpus_denominator.sh`: its precondition loop names four files and not the
  manifests the instrument opens (`corpus_verdict_coverage.py` `read_manifest`, `path.open`). `check_sv_rule_fire_partition.sh`:
  `[ -f "$f" ] || breach "… is MISSING"` for each file, whatever the index says. `check_sv_store_gate_bank.sh`: a
  not-evaluated branch for the probe and for the memo, none for the manifests `store_gate/probe.sh` line 74 reads.
- [x] **FIX** — the three branches above through `scripts/local_output.py`; the per-run controls in the first two; two self-test
  arms in the third; the instrument's sentence.
- [x] **ADDRESSED (verified)** — with the 20 absent and untracked: each gate rc 0, its last line `NOT EVALUATED — … is a local
  output this checkout does not have …`, and 0 lines holding `OK (`. With one file absent while tracked: the denominator
  rc 1 "`adjudication_manifest_v2005.tsv` is TRACKED and absent from the tree", the rule-fire gate rc 1 "… is TRACKED and
  absent from the tree", the bank's gate rc 1 likewise. Mutants, each making its gate refuse (rc 2, a `control:` line):
  the denominator's three (an absent local key exits 1; the index is not asked; the key test removed so the gate
  derives and prints a tuple), the rule-fire gate's three (an absent local file is a breach; the index is not asked;
  an OK line printed beside NOT EVALUATED). The bank's gate `--self-test`: `12/12 (fail=0)` (10 before). **And the
  measurement again** (`MEASURE_ALLOW_DIRTY=1 measure_missing20.sh`): `PASS=54 FAIL=1`, only `FAMILY-STATUS-CURRENCY`;
  the five context tables written while aside; every file restored to its digest, the index at 7,568 entries.
- [x] **NO REGRESSION** — with every file present the three read as before: `sv-corpus-denominator: OK (tuple
  7734/2943/5659/3639/0 …; under the pipeline 11586/2943/1807/1098/0 …)`, `sv-rule-fire-partition: OK (coverage_gap=52,
  lr_eliminated_original=2, lr_synthetic=14, unreachable_from_entry=23; 91 never-fired rules …)`, `store_gate bank: 13/13
  as declared (fail=0)`. `stimuli/sv/store_gate_explanations.py` is not touched (an edit there re-keys the memo). No file
  under `rust/src`, `grammars/` or the generator. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (three rows), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: three doctrines and one lane instrument. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (h2): `FAMILY-STATUS-CURRENCY`, the Done-bar audit's leg 3 and the tracked assertion (`PGEN-REPO-HYGIENE-0021`)

- **What this touches, and why with care.** The per-family status blocks in the eleven books are what the director reads
  for "how far is each parser". They were designed as a reading of the *tracked* tree alone (`DONE-BAR.3c`), so that
  any checkout could re-derive them. For SystemVerilog and VHDL that reading rests on a corpus census and on the
  corpus answer key, which a corpus run writes and which leave Git. So on a fresh checkout those two blocks, and the
  cross-family view that holds a row for each, cannot be re-derived. Decided: they are then `NOT EVALUATED` by name;
  nothing is rendered and nothing is compared for them, and no closing line says "all".
- **What changed.**
  - `stimuli/sv/corpus_conformance_compare.py --assert-tracked`: a manifest absent and not in the index → the JSON
    `{"not_evaluated": …}`, exit 3; absent and tracked → `{"refused": …}`, exit 2 (it printed nothing and the caller
    read "Expecting value").
  - `scripts/audit_done_bar.sh`: `not_evaluated` makes leg 3 UNPROVEN with the reason in its line; one more
    ground-truth control (25).
  - `scripts/report_family_status.sh`: exit 4 and `report_family_status: NOT EVALUATED — <family>: …` when the census
    gate says in its own words that its input is a local output this checkout lacks, or the assertion answers
    `not_evaluated`; the cross-family view likewise, naming the families; `--check-all` counts such blocks and closes
    with `OK for what was evaluated (… N NOT EVALUATED …)`; one more leg reason in its closed list.
  - `scripts/check_family_status.sh`: its closing line repeats the producer's verdict.
- **Found doing it, fixed here.** The producer's probe driver
  (`docs/tasks/artifacts/done_bar_visibility/run_family_status_probes.sh`) had a rotted arm: RED-1 replaced the literal
  pass count `5 845` in the SystemVerilog page; the count moved on 2026-09-01 (`a072e23ee`), two days after the driver
  was written, and the arm read `SETUP FAILED` from then on. Nothing runs the driver, so nobody saw it for 79 days
  (the class `DOCTRINE-GAP-OWNERSHIP.26` owns). The mutation now names the row, not its number.
- [x] **REPRODUCE / ISSUE** — the 20 moved aside and their deletions staged (`-0016`): `report_family_status: REFUSED (2) - leg 3 of
  systemverilog carries no reason this reader recognises` over `tracked_assertion_command could not be evaluated
  (Expecting value: line 1 column 1 (char 0))`, and `` `bash scripts/check_corpus_census.sh vhdl` printed no … tuple ``.
- [x] **ROOT CAUSE (WHY + WHERE)** — `corpus_conformance_compare.py` `main`: `read_manifest(a.assert_tracked)` with no existence
  test, so an absent manifest ended in a traceback and an empty stdout. `audit_done_bar.sh` `leg3_pass_from_tracked`:
  `json.loads` of that empty text → "could not be evaluated", a verdict (`False`). `report_family_status.sh` `derive`:
  `if marker not in out: refuse(…)` for any census that printed no tuple, and no reading of the gate's reason.
- [x] **FIX** — the four edits above; four probe arms (NE-1 to NE-4) and RED-1's repair.
- [x] **ADDRESSED (verified)** — the doctrine with the 20 absent and untracked: rc 0, three lines `report_family_status: NOT
  EVALUATED —` (systemverilog; vhdl; the cross-family view, naming both), `OK for what was evaluated (8 published
  blocks equal a fresh derivation; 3 NOT EVALUATED …)`, and `family-status: OK for what was evaluated — 3 block(s) NOT
  EVALUATED`. The comparator alone there: `{"not_evaluated": "… is a local output this checkout does not have …"}`,
  exit 3. The audit's tracked-only reading there: `⚠️ tracked_assertion_command NOT EVALUATED (…) — result UNPROVEN`.
  With one manifest absent while tracked: the comparator `{"refused": "… is tracked and absent from the tree: a broken
  checkout"}`, exit 2, and the doctrine rc 2. The probe driver: `22 passed, 0 failed`; NE-4 is the RED control of the
  excuse (a census that says `NOT EVALUATED` for another reason, with no tuple, is REFUSED). **And the measurement
  again** (`MEASURE_ALLOW_DIRTY=1 measure_missing20.sh`): `PASS=55 FAIL=0`, `ALL 51 enforced doctrines PASS` (44 of 51
  at `-0016`); every file restored to its digest, the index at 7,568 entries.
- [x] **NO REGRESSION** — with every file present: `report_family_status: OK (11 published blocks — the family pages and the
  cross-family view — equal a fresh derivation)` and the doctrine's old closing line; `audit_done_bar.sh` rc 0, 25
  controls reproduced; the driver's 18 earlier arms pass. No published block changed (no book page is in this commit
  but the doctrine table). No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row), the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: the status producer, its doctrine, the Done-bar audit, one lane comparator, a probe driver. No
  engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (i): the re-key comparator's anchor is a release record (`PGEN-REPO-HYGIENE-0022`)

- **A regression of mine, found here.** `scripts/sv_rekey_movers.py` is what proves, in a release chain, that the copy of the
  corpus readings taken before the build is the previous release's and no other. It did so through the tracked
  reports: their identity tables name each reading's sha256, and the tool held every copy to the digests the reports
  named at a revision. On 2026-11-19 (`-0008`) I removed the tracking of those reports, on the director's instruction
  and before any reader was re-pointed, and I did not read this tool. Measured today: at the commit before `-0008`,
  13 tracked reports named 19 of the 20 readings; at `HEAD`, 3 reports name 3. `snapshot` went on printing its line
  (`REKEY-SNAPSHOT: files=20 named_by_a_report=3`), exit 0. The next chain's `compare` would have accepted any copy of
  the other 17. No chain ran in that state.
- **Decided: the anchor is a record of the release, not a page.** `docs/tasks/artifacts/sv_corpus_grad/svpp_release_readings.tsv`:
  one line per release chain, the sha256 of each of the 20 readings that chain left under
  `stimuli/sv/characterization/`. It is the concise outcome the policy asks to record: a reading cannot be written
  again with the same bytes (every run has its own wall-clock columns), so no command can write a past line again.
  It is appended after a chain by the same command that records the chain's durations
  (`svpp_ceremony_durations.py record <scratch> --release X`, readings first: a chain is never half recorded). The
  inventory classes it, with the durations table, as `run-record`.
- **What the tool does now.** `snapshot` holds **all 20** readings on disk to the record's last line at `HEAD` (a reading
  the line does not name, or names with another digest, is REFUSED); `compare` holds every copy to the record's last
  line at the baseline revision; the verdict line names its anchor (`anchor=record:<release>`). A revision that has
  no record is read through the reports it tracked (`anchor=reports`), so a deliberate comparison with an older copy
  works as before. More than before is held: the store-gate memo and one library table were named by no report.
- **The first line.** `1.0.24-service-1.1.7`, the last chain (scratch `rust/target/svpp_1025r`), recorded a day after it.
  What says today's readings are that chain's: the 15 pages it re-derived are on disk byte-equal to the manifest taken
  at its end (15 of 15), and the reports on disk name 18 of the 20 readings, each with the digest the reading has
  today (0 mismatches). The two no report names are the memo (last written 2026-11-18 21:41) and
  `pipeline_library_members.tsv` (21:53), inside that chain's run.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/sv_rekey_movers.py snapshot <dir>` at `d45057b43`: `REKEY-SNAPSHOT: files=20
  named_by_a_report=3 commit=d45057b43a7a`, rc 0; `git grep` of the digest pattern over the report globs: 19 readings
  named at `fa9c55c1b~1`, 3 at `HEAD`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `sv_rekey_movers.py` `named_digests`: `git grep … rev -- stimuli/sv/characterization/*.md
  docs/tasks/artifacts/sv_corpus_grad/*/*.md`, and `snapshot` / `hold_the_baseline`: `if name in named`, so a reading no
  tracked report names was copied and compared with no digest held, and the count of held readings was printed, never
  required.
- [x] **FIX** — the record, its reader (`named_digests` returns the anchor too), its writer (`record --release X`), the
  all-or-refused hold under a record, the durations tool's call, the ceremony's message, the doctrine's floors
  (`SV-REKEY-MOVERS-SELF-TEST` 51, durations 12), the svpp book's sentence.
- [x] **ADDRESSED (verified)** — `sv_rekey_movers.py --self-test`: `pass=51 fail=0` (42 arms before) on a throwaway repository
  that models this one (every reading ignored, the record tracked, one hand-kept table beside them): all 20 held under
  the record; another release's copy REFUSED; a reading the record does not name REFUSED at `snapshot`; a moved memo
  REFUSED (the old anchor never held it); a record line that lacks one reading REFUSED at `snapshot` and at `compare`
  ("names no digest for positions.tsv"), never "held=19"; a release recorded twice, a record with no reading moved
  and a malformed release id each REFUSED; a revision without a record read through its reports. The durations
  tool: `pass=12 fail=0`, the new arm "a chain whose readings cannot be recorded gets no durations row either".
  `scripts/check_sv_ceremony_instruments.sh`: `OK (fifteen self-tests at or over their floors …)`. The real run on this
  repository can only be read after this commit (the tool reads the record at `HEAD`): it is the first line of the
  next slice's checklist.
- [x] **NO REGRESSION** — the 42 earlier arms pass unchanged in meaning (two were re-worded: the anchor they refuse by is
  the record); a legacy revision is read as before; no chain step's verdict pattern changed (`REKEY-MOVERS: …`); the
  ceremony's own self-test passes under the doctrine (17 arms). No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (the row), the book's derived doctrine block,
  `docs/systemverilog_preprocessor_parser_book/src/schema-versioning.md` (what "nothing moved" is compared against),
  `scripts/tracked_inventory.py` (the rule `run-record`), this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: release tooling and a record. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3, slice (i2): the corpus lanes' 20 tables and pages leave Git (`PGEN-REPO-HYGIENE-0023`)

- **What leaves.** The three adjudication manifests and their three summaries, the 1364-2005 lane's file list, the
  re-adjudication table, the clause-coverage table and page, the rule-coverage table and page, the rule-fire partition's
  two files, the five compile-context tables, and the VHDL lane's report. Each is written whole by a lane script
  (`-0015`). They stay on disk where they are, ignored; a chain and their own scripts write them again.
- **What stays, in the same directories.** The tables kept by hand: `stimuli/sv/adjudication_repros/MANIFEST.tsv` and
  `RESIDUAL_ROWS.tsv`, `stimuli/sv/characterization/refuted_dispositions.tsv`, and the pinned
  `stimuli/sv/parse_cost_sample.tsv`. The ignore rules name files and patterns of the 20 only; each of the four was
  checked tracked and not ignored.
- **The comparator on this repository, after `-0022`** (owed from that slice): `sv_rekey_movers.py snapshot` → `REKEY-SNAPSHOT:
  files=20 held=20 anchor=record:1.0.24-service-1.1.7`; `compare <copy> all` → `REKEY-MOVERS: IDENTICAL files=20 rows=147885
  digests_held=20 … anchor=record:1.0.24-service-1.1.7`; RED: one line appended to the memo → `REKEY-MOVERS-REFUSED: the
  reading on disk is not what the release record at HEAD names … store_gate_cache.tsv (1 of 20)`, rc 2; the memo restored.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/check_generated_artifacts.py --all-tracked`: `42 prohibited or unclassified output
  path(s) in complete index`, 20 of them under `stimuli/`; `git ls-files` printed each of the 20.
- [x] **ROOT CAUSE (WHY + WHERE)** — the 20 were committed with each release by the workflow that wrote them (the release chain's
  re-key and the lane scripts write at tracked paths), and seven doctrines and the release comparator read the tracked
  copies; each reader is repaired in slices (e) to (i) above.
- [x] **FIX** — `git rm --cached` on the 20; 13 ignore rules at the end of `.gitignore`, with the four hand-kept tables named as
  not matched.
- [x] **ADDRESSED (verified)** — with the change staged: `git status --short` lists 20 `D` and the staged `.gitignore`, nothing
  unstaged and nothing untracked; `git check-ignore` holds for each of the 20 and each is on disk;
  `check_generated_artifacts.py --all-tracked`: 22; the staged check `OK`; the inventory `files=7549 … generated=22 mixed=43
  unread=1708 unclassified=0`. **The files then moved aside** (`rust/target/hygiene3/item3_lane/measure_absent_untracked.sh`,
  no index operation): `DOCTRINES rc=0`, `PASS=55 FAIL=0`, `ALL 51 enforced doctrines PASS`, 8 `NOT EVALUATED` lines; the five
  context tables written while absent, each `equal to the original`; `RESTORED: 20 files, digests equal`.
- [x] **NO REGRESSION** — with the files on disk and untracked, every doctrine passes in the pre-commit hook on this commit's
  staged set (the state of the development host from now on), the self-tests of slices (f) and (g) taking their
  untracked branch for real. No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `.gitignore`; `docs/book/src/developer-architecture.md` (where the adoption stands; what stands in for a
  table that left Git); `docs/book/src/gate-flow.md` (two sentences that called the lane list tracked);
  `DOCTRINE_ENFORCEMENT.md` (the count in `GENERATED-ARTIFACTS`' row) and the book's derived doctrine block; this leaf,
  `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: ignore rules and documents. No engine byte, no grammar byte, no parser byte.
- **Not covered by a commit check, stated:** what the push mirror and the hosted CI do without these files (slice (j)); and
  the release chain itself, which has not run since the readers and the comparator changed. Its first run is read step
  by step (`.13c.2v.65`, svpp `1.0.25`).

###### Acceptance Checklist (enforced) — `.3` item 3: the output directory of a legacy test leaves Git, and a fourth error of the first pass (`PGEN-REPO-HYGIENE-0024`)

- **The fourth error of the first pass (`-0014`), of the same kind as the first.** It classed 13 of the 15 files of
  `stability_test_results/` as inputs by their extension (12 `.ebnf`, `deep_input.txt`, `invalid_input.txt`) and 2 as
  outputs. All 15 are outputs: `tests/experimental/run_stability_tests.pl` sets `$test_dir = "stability_test_results"`, writes
  each grammar and input there from text held in the script (`open my $fh, '>', "$test_dir/…"`, 13 times), a generated
  sample (`> $test_dir/pipeline_input.txt`) and its report. The source of those texts is the script, which stays.
- **Not read yet, and said so.** The rule that classes a text by its extension still holds 2,374 files: 1,000 under
  `stimuli/sv` (the reproducer bank and the rule-fire probes), 655 inside the evidence bundles, 646 corpus cases under
  `rust/test_data/grammar_quality`, and about 60 files of the legacy `tests/`, `test/` and `test_includes/` directories
  (one is named `tests/generated_input.txt`). Whether a script writes any of them is read with the bundles (the 655)
  and in a slice for the legacy test directories; until then "input" there means "has a text's extension, and no
  writer was looked for".
- [x] **REPRODUCE / ISSUE** — `git ls-files stability_test_results | wc -l`: 15; the inventory listed 13 of them `input test-text`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/tracked_inventory.py` `RULES`, `test-text`: `"*.ebnf"` and
  `"stability_test_results/*_input.txt"`, an extension and a name, with no look at the script that writes the directory;
  `check_generated_artifacts.py` named two of the 15 files.
- [x] **FIX** — the hook declares `stability_test_results/*`; the inventory's producers table says how the script writes the
  directory; `git rm -r --cached stability_test_results`; `/stability_test_results/` ignored.
- [x] **ADDRESSED (verified)** — with the change staged: 15 `D`, the files on disk and ignored; `check_generated_artifacts.py
  --all-tracked`: 20 (22); the inventory `files=7534 … input=3672 generated=20 …` (13 fewer inputs). Nothing else names the
  directory: `git grep` for it finds the script, the hook and the inventory.
- [x] **NO REGRESSION** — `check_generated_artifacts.py --self-test` `50 cases, 0 failed`; `tracked_inventory.py --self-test` `47
  cases, 0 failed` (a grammar in that directory is generated, the same text under `tests/fixtures/` is an input); the
  nine mutants each RED. No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `.gitignore`, `DOCTRINE_ENFORCEMENT.md` (the row's counts) and the book's derived doctrine block,
  `docs/book/src/developer-architecture.md` (where the adoption stands), this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: two hygiene scripts, an ignore rule, documents. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3: the three files the hook flagged and nobody had read, and the standards' directories (`PGEN-REPO-HYGIENE-0025`)

- **The three, read.**
  1. `regex_corpus_bundle/third_party/…/pcre2-10.47/testdata/grepinputC.gz`: a vendored upstream test input. The hook's
     signature rule counted any gzip stream as an output. A vendored tree is now a declared list (`VENDORED_INPUTS`): an
     upstream file there is an input whatever its first line or bytes say; an output namespace still wins.
  2. `docs/verilog/grammar_normalized.ebnf` (a generated-file header): one of four extracts that tracked tools derive from
     the tracked section text. Below.
  3. `docs/tasks/artifacts/engine_universal_services/guard_ab_cross_era/durations_matrix.tsv.gz`: a compressed capture of
     15 past runs that its bundle's analysis reads. No command can write it again. It is read with the bundles, where
     the rule for a capture of a run that cannot be repeated is decided once.
- **The standards' directories, read whole** (the first pass classed all 399 files there as the standard's text).
  - *The section text* (`<edition>/md`, `<edition>/txt`, the manifests): converted by `tools/ieee_lrm_converter.py` from the
    IEEE documents. Those are on disk beside it and are not in Git, so no checkout can write the text again: an INPUT, kept.
  - *The four Verilog extracts* at `docs/verilog/grammar_*`: `tools/extract_grammar.py`, `extract_grammar_v2.py` and
    `create_clean_grammar.py` derive them from `docs/verilog/2005/md`. **Regeneration verified before the tracking was
    removed**: the normalized grammar, the clean grammar and the report are byte-equal to the tracked copies (`cmp`), and
    the catalog is equal apart from trailing spaces on three lines. One line had been added to the two grammars by hand
    (`@entry: true`, mandatory since `QUANT-PLUS-ITER.2`); both tools now write it, which is what makes the regenerated
    files equal and keeps the README's sentence true that the extracts pass the frontend.
  - *Five leftovers of the first conversion run* under top-level `docs/verilog/md` and `txt`: two sections and a manifest.
    That run had not split the document: its "section 2" is 1.2 MB against 4 KB in the versioned text, its manifest
    lists 2 sections against 37. Superseded by `docs/verilog/2005/`. Their tracking is removed **and they are deleted
    from disk**: a second, wrong copy of the standard under a path the LRM rule's searches reach is a hazard, not a
    cache. (All nine were already matched by `docs/verilog/.gitignore`, which says they were never meant to be tracked.)
  - *`docs/systemverilog/profiled_generation_report.json`*: `tools/extract_systemverilog_lrm_profiles.py --output-report`.
    The tracked copy was an older run's (170 lines differ from a fresh one). No script reads it.
- **Read and kept, with what was measured.** The three extracted grammars under `grammars/` are not what the tools write
  today: `verilog_2005_lrm_extracted.ebnf` differs from a fresh clean extract in 6 lines (a file-level entry rule added
  by hand), `systemverilog_2017_lrm_extracted.ebnf` in 1,391 and `systemverilog_2023_lrm_extracted.ebnf` in 1,226. They
  are snapshots maintained by hand, and stay. `systemverilog_lrm_profiled_generated.ebnf` says so in its own header
  ("SEEDED by … then HAND-MAINTAINED"), and its tool refuses to overwrite it.
- **Routed, not worked here.** The READMEs of the three directories and `tools/LRM_CONVERSION_WORKFLOW.md` name the IEEE
  documents by an absolute path in a home directory; the documents are on disk under each `<edition>/` directory,
  ignored. Absolute paths in tracked files are owned by the tree `DOCPATH`.
- [x] **REPRODUCE / ISSUE** — `check_generated_artifacts.py --all-tracked` at `0bb36fc81`: 20, three of them `compressed payload
  requiring source-provenance classification` (2) and `generated-file header` (1), unread since `-0008`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `check_generated_artifacts.py` `classify`: the `BINARY_OUTPUTS` signatures applied to every
  path, a vendored tree included. `tracked_inventory.py` `RULES`, `standard-text`: `docs/systemverilog/*`, `docs/verilog/*`,
  `docs/vhdl/*`, the whole directories, so a tool's derivation of the text was classed with the text.
- [x] **FIX** — `VENDORED_INPUTS`; four output patterns for the standards' directories; the two tools' `@entry: true`; `git rm
  --cached` on 10 files; the SystemVerilog directory's ignore rule for the report; the five leftovers deleted; the two
  READMEs say what is in Git and how the extracts are written.
- [x] **ADDRESSED (verified)** — with the change staged: 10 `D`; `--all-tracked`: 18 (10 census pages, 7 regex corpus files, the
  compressed measurement); the vendored `.gz` is no longer counted; the inventory `files=7524 … input=3664 generated=18 …`,
  `standard-text 390` (9 fewer), `vendored-third-party 811` (one more). The regeneration, into
  `rust/target/hygiene3/verilog_extract/v2005_new/`: `BYTE-EQUAL to the tracked copy` three times, the catalog `0` lines
  differing once trailing white space is ignored.
- [x] **NO REGRESSION** — `check_generated_artifacts.py --self-test` `58 cases, 0 failed` (a vendored gzip and a vendored file
  with a generated header are inputs; a gzip in a bundle is still counted; the section text and its manifest are not);
  `tracked_inventory.py --self-test` `52 cases, 0 failed`; the nine mutants RED. The section text is untouched (390
  files). No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `docs/verilog/README.md`, `docs/systemverilog/README.md`, `docs/systemverilog/.gitignore`,
  `DOCTRINE_ENFORCEMENT.md` (the row) and the book's derived doctrine block, `docs/book/src/developer-architecture.md`,
  this leaf, `TASK_TREE`, `CHANGES`, `MEMORY`.
- [x] **NEUTRALITY TIER** — OPS: two hygiene scripts, two extraction tools (one line each), documents. No engine byte, no
  grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3: the regex corpus's seven derived files leave Git (`PGEN-REPO-HYGIENE-0026`)

- **What they are.** Under `regex_corpus_bundle/corpus/pcre2/`: four inventories that `fetch_regex_corpora.py --inventory-only`
  writes from the vendored trees, and the compile-oracle cases, skips and summary that
  `normalize_pcre2_compile_oracle.py` writes from the vendored PCRE2 test data (`testinput2` / `testoutput2`). No network.
- **Regeneration verified before the tracking was removed.** The normalizer into scratch, 0.07 s: the cases and the skips
  byte-equal to the tracked copies; the summary equal outside its `outputs` block, which names where the run wrote.
  `--inventory-only` in place, 0.08 s: `git status` empty afterwards, so the four inventories are byte-equal.
- **Measured first** (the 7 moved aside, their deletions staged): 2 of 51 doctrines fail, `CORPUS-CENSUS-CURRENCY` ("the
  tracked census artifact `cases_jsonl` is missing") and `FAMILY-STATUS-CURRENCY` through it. Read: the oracle gate
  normalizes into its own work directory and the bundle's contract gate records an absent inventory as absent; neither
  needed a change. `REGEX-ORACLE-ANCHOR-SYNC` reads the anchors and the ratchet's constant, none of the 7.
- [x] **REPRODUCE / ISSUE** — the measurement above: `PASS=53 FAIL=2`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_corpus_census.sh` `check_oracle_expectation`: `if not os.path.isfile(path):
  failures.append("… is missing")` for each artifact, whatever the index says, although the arm re-runs the normalizer
  into scratch on every run.
- [x] **FIX** — rule 1 in that arm: the artifacts that are here are compared with the fresh normalization as before; an
  absent one the index does not hold is then written by the normalizer with its canonical paths, and a NOTE says so; if
  an artifact that is here is stale, nothing is written and the absent one is named `NOT EVALUATED`; an absent one the
  index still tracks is a failure. `git rm --cached` on the 7; two ignore rules; the bundle's README says what is in
  Git and gives the two commands.
- [x] **ADDRESSED (verified)** — the 7 absent and untracked: the census rc 0, `NOTE — regex: … was absent (a local output of …):
  written from the vendored test data, not compared`, `corpus-census[regex]: OK (tuple 2189/1879/262/48 …)`, and the three
  files written `equal to the original`, the summary included. All doctrines there: `PASS=55 FAIL=0` (53 and 2 before).
  The self-test: 45 controls (42 before): three absent artifacts written and equal to the canonical ones; a written
  artifact then edited beside an absent one → STALE, nothing rewritten; absent while tracked → a failure, nothing
  written. Three mutants, each refused by a control with exit 2 (the write removed; the index not asked; a stale
  artifact overwritten).
- [x] **NO REGRESSION** — with the files present the regex census reads as before (the same tuple), the four other families too;
  `check_generated_artifacts.py --all-tracked`: 11 (18); the inventory `files=7517 … generated=11 …`. No file under
  `rust/src`, `grammars/` or the generator. `scripts/check_doctrines.sh` in the pre-commit hook on the staged set.
- [x] **LOCKSTEP** — `.gitignore`, `regex_corpus_bundle/README.md`, `DOCTRINE_ENFORCEMENT.md` (two rows) and the book's derived
  doctrine block, `docs/book/src/developer-architecture.md`, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: one check, ignore rules, documents. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 3: six census pages leave Git; four were never generated; the identity carriers are read again (`PGEN-REPO-HYGIENE-0027`)

- **An error of `-0005`, caught before it cost anything.** The hook's pattern `docs/tasks/artifacts/*/census*.md` called every
  page of that name generated. Of the ten still tracked, four are pages a person wrote, the prose report of a census
  run at a past release: `directive_census`, `dpi_result_census`, `tf_body_census`, `partial_typing_residue`. No script of
  their bundles writes a `census.md` (`classify.py` and `raw_envelope_census.py` write tables to a path they are given).
  Removing the tracking of "the ten census pages" would have taken four authored documents out of Git. A name is not a
  producer: the hook and the ignore file now name, bundle by bundle, the twelve patterns a script writes, and the
  inventory names the script beside each. The four are classed `analysis-page`, authored. The ignore rule had the same
  pattern, which would also have hidden a new hand-written page of that name from `git status`.
- **A second regression of `-0008`, of the same kind as the comparator's (`-0022`).** `IDENTITY-CARRIERS` re-hashes the inputs
  each report names in its identity table. Its population was `git ls-files`: every page that left Git took its table
  out of the gate, and the gate went on printing OK. Measured: 13 carriers in the index at `8b329c22c` and 13 declared
  local outputs on disk unread (the lane reports, seven census pages, the VHDL report); 11 and 15 with this slice's
  six removed. The population is now the index and the declared local outputs that exist on disk: `live=19 frozen=7`,
  `rows_equal=99`, 3 notes. Found only because the classifier's new literal paths made it look like an "owning oracle"
  and a self-test arm of that doctrine went red (`.58c`: a basename alone owns nothing); the classifier is now
  excluded from the owners by name.
- [x] **REPRODUCE / ISSUE** — the 10 moved aside and their deletions staged: `PASS=54 FAIL=1`, `corpus-key-integrity: ✗ (A3) the
  published census artifact is missing: docs/tasks/artifacts/corpus_key_audit/census.md`. And, once the hook named the
  pages by path: `identity-carriers: self-test FAILED — ['owning_oracles defers lrm_keyword_enumeration/census.md …']`.
- [x] **ROOT CAUSE (WHY + WHERE)** — `check_corpus_key_integrity.sh` `run_doctrine`: `if [ ! -f "$ARTIFACT" ]; then say "✗ (A3) …
  is missing"`, whatever the index says, although the arm has just run the census into a scratch file.
  `check_generated_artifacts.py` `OUTPUT_PATTERNS`: a name pattern. `check_identity_carriers.sh` `population`: the index
  alone; `owning_oracles`: any registered script whose text holds the carrier's path.
- [x] **FIX** — A3 and A4 publish an absent local page from the run they have just made and say so (`publish_absent`), a
  third list in the closing line (`WRITTEN, were absent and are not compared`); the hook's twelve census patterns and
  the ignore file's; the inventory's producers and the rule `analysis-page`; the carriers' population
  (`local_carriers`, a pure function) and the classifier's exclusion; `git rm --cached` on the six.
- [x] **ADDRESSED (verified)** — the key-integrity self-test, 35 arms (34), in both states of the index: the page tracked →
  "tracks and the tree lacks is a breach, and nothing is written"; untracked → "written from the run, equal to the
  original, and the closing line says so". `IDENTITY-CARRIERS`: 18 controls (15), and three mutants each refused (no
  local output read; every page on disk read; the classifier an owner). With the six moved aside and the change staged, every
  doctrine: `DOCTRINES rc=0 PASS=55 FAIL=0`, and `corpus_key_audit/census.md` written `equal to the original`.
  `check_generated_artifacts.py --all-tracked`: 1 (11); the four hand-written pages are tracked, not ignored
  (`git check-ignore --no-index` silent for each), and classed `authored analysis-page 4`.
- [x] **NO REGRESSION** — with every file present the key-integrity doctrine prints its ordinary closing line; the hook's
  self-test `60 cases, 0 failed` (a hand-written census page and a new bundle's `census.md` are not outputs); the
  inventory's `55 cases, 0 failed`, nine mutants RED. No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `.gitignore`, `DOCTRINE_ENFORCEMENT.md` (three rows) and the book's derived doctrine block,
  `docs/book/src/developer-architecture.md`, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: two doctrines, two hygiene scripts, ignore rules, documents. No engine byte, no grammar byte,
  no parser byte.

###### `.3`, the evidence bundles: measured before any of them moves, and a sweep owed by two regressions (`PGEN-REPO-HYGIENE-0028`, documents only)

- **The sweep the two regressions owed.** `-0022` and `-0027` each repaired a tool whose subjects were "what the index holds":
  when pages left Git it lost them and went on printing OK. Every other use of `git ls-files` in the doctrines, the gate
  scripts and the lane tools was read for the same shape (`git grep -n ls-files`, 14 sites outside comments):
  `check_baseline_identity.sh` `grammar_byte_keying_offences` (tracked `.json` and `cost.md` that key a grammar by its
  bytes: none of the JSON files that left Git is such a carrier), `check_live_document_currency.sh` (the live documents;
  a page that left Git is not one), `check_gap_claims.sh` (the task trees), `data_locality_census.py` (every tracked
  path), `lrm_clause_citation_census.py` (clause citations in tracked files: the manifests' `basis` text is a copy of
  the adjudicator's source, which is still read), `check_corpus_census.sh` and `local_output.py` (the tracked-or-local
  question itself), `check_generated_artifacts.py` (the classifier). No third loss found. Limit: a population taken
  another way (a `find`, a glob of the working tree) was not looked for; those see local files and cannot lose them.
- **The bundles, counted.** 1,704 unread files under `docs/tasks/artifacts/`, in 240 bundles of about 100 task trees, 118 MB:
  1,060 `.txt`, 207 `.md`, 137 `.tsv`, 130 `.json`, 121 `.jsonl`, 31 `.sha256`, 12 `.patch`, 6 `.diff`. A static scan of
  each bundle's own scripts for the file's name (`rust/target/hygiene3/bundles/scan.py`): 99 files are written by a script
  of their bundle, 133 are named by one with no write seen, 1,297 sit in a bundle whose scripts name none of them, and
  175 in a bundle with no script. The largest trees are benchmark arms saved run by run (`k3_constants`: 40 files named
  `kNx_bench_{base,cand}_rN.txt`), which a script writes under a name it builds, so the scan cannot see the writer.
- **Their readers, measured the reliable way.** The 1,498 data files (not the pages, scripts or texts) moved aside with
  their deletions staged, every doctrine run, everything restored (`RESTORED: 1498 of 1498 digests equal`; status empty):
  **8 of 51 doctrines fail.** A text search for each file's path in code outside its bundle had found 54 files; it
  cannot see a path a script builds, and it missed most of what these eight read.

  | doctrine | the first file it lacks | what that file is |
  |---|---|---|
  | `SV-CORPUS-DENOMINATOR` | `sv_corpus_grad/verdict_coverage/coverage.tsv` | written by `corpus_verdict_coverage.py`, a chain step |
  | `PARSE-COST-RATCHET` | `engine_universal_services/parse_cost_ratchet/entries.tsv` | the ratchet's baseline, re-derived by a chain |
  | `CORPUS-KEY-INTEGRITY` | `sv_corpus_grad/sv2023_lane/parity.tsv`, `census.tsv` | written by the two tools of that bundle |
  | `FAMILY-STATUS-CURRENCY` | `sv_corpus_grad/verdict_coverage/permanent_deferral_ceilings.json` | a register of ceilings, kept by hand |
  | `SV-STORE-GATE-BANK` | `sv_corpus_grad/store_gate/before_census.json` | a census frozen at a past release, read as a fixture |
  | `PIPELINE-LANE-CURRENCY` | `sv_corpus_grad/pipeline_sv2023_lane/census.tsv` and the tolerant lane's | written by the lane's census tool |
  | `PER-FRAME-CENSUS-CURRENCY` | the per-frame census's record | to be read |
  | `SVPP-CONTRACT-REFERENCE` | `sv_corpus_grad/svpp_corpus_census/bank/MANIFEST.tsv` | a bank's list of cases, kept by hand |

  So the class is not one thing. It holds registers and case lists a person keeps (authored, they stay), baselines and
  tables a chain writes (generated), a capture frozen as a fixture, and, by far the largest part, the saved outputs of
  closed experiments, which no doctrine reads.
- **Decided, for the saved outputs of an experiment.** They are what the rule calls benchmark outputs and diagnostic
  captures, and the canonical policy says what replaces them: "replace committed-capture requirements with runnable
  recipes and explicit historical replay gaps", "Disclose unavailable historical replay instead of manufacturing durable
  evidence". Nothing is destroyed by removing their tracking: each stays in the history (the history is append-only)
  and on this host. What must hold before one leaves: no script or doctrine reads it on a fresh checkout (measured, as
  above, never searched for); the page that reports the experiment stays; and one page under `docs/tasks/artifacts/`
  says that a bundle's captures are in the history up to a named commit and how to read one from there.
- **Not decided yet, and why.** Where the local copies live. Ignoring `*.txt` and its like under `docs/tasks/artifacts/`
  would hide a new hand-written input from `git status`, the trap `-0027` just removed for `census.md`; moving the
  captures to an ignored directory outside the tracked tree avoids it and breaks every "beside this file" in the pages.
  It is decided with the first bundle moved, on what that bundle's pages and scripts actually say.
- **Owed, in this order.** (1) The files the eight doctrines read: each classed by its writer (a register or a case list
  stays; a table a script writes follows the four rules, reader first). (2) The 133 files a bundle script names without
  writing: inputs or outputs, read one by one. (3) The saved outputs, tree by tree, largest first, with the page above.
  (4) The 207 pages (13 open with a generator's statement) and the 655 texts of the bundles, for a writer. (5) The 4
  read-needed files and the legacy test directories.

###### `.3`, the bundles, step (1): what each of the eight doctrines needs, measured (`PGEN-REPO-HYGIENE-0029`)

- **How.** `rust/target/hygiene3/bundles/needs.py`: with all 1,498 data files moved aside, one doctrine is run; the absent
  files its output names are put back; it is run again, until it passes or names nothing new. What was put back is a
  sufficient set for that doctrine. 28 runs, 88 s; `RESTORED: 1498 of 1498 digests equal`, status empty.
- **Result: 20 files in 8 bundles**, and two doctrines that stop on something that is not a missing file.

  | doctrine | the bundle data files it needs | who writes them |
  |---|---|---|
  | `SV-CORPUS-DENOMINATOR`, and `FAMILY-STATUS-CURRENCY` through it | `verdict_coverage/`: `coverage.tsv`, `strata.tsv`, `pipeline_coverage.tsv`, and `permanent_deferral_ceilings.json` | the three tables: `corpus_verdict_coverage.py`, a chain step; the ceilings: a register kept by hand |
  | `PARSE-COST-RATCHET` | `parse_cost_ratchet/`: `entries.tsv`, `advisory.json`, `family_share.json` | `corpus_parse_cost.py`; a chain re-derives the baseline |
  | `CORPUS-KEY-INTEGRITY` | `sv2023_lane/`: `census.tsv`, `parity.tsv` | that bundle's `census.py` and `production_parity.py` |
  | `SV-STORE-GATE-BANK` | `store_gate/before_census.json` | nobody: two counts frozen by hand on 2026-09-03, with the command that gave them |
  | `PIPELINE-LANE-CURRENCY` | `explained_svpp_audit/after/audit.tsv`, `dark_chained_only/audit.tsv` and `adjudication.tsv`, `pipeline_sv2023_lane/census.tsv`, `pipeline_sv2023_tolerant_lane/census.tsv` | three audit tools and the lane's census tool, each a chain step |
  | `SVPP-CONTRACT-REFERENCE` | `svpp_corpus_census/bank/MANIFEST.tsv` | nobody: the bank's list of cases, kept by hand |
  | `PER-FRAME-CENSUS-CURRENCY` | none named: it refuses (exit 2) with no file in its message | to be read |

- **Three of the 20 are kept, and are classed now** (`bundle-register`, authored): the ceilings register, the bank's
  manifest and the frozen store-gate counts. Each was read for a writer: no script opens one for writing; the first has
  14 commits of hand edits, the second moves with each svpp release by hand, the third says in its own text how it was
  taken.
- **A silent degradation, found by the measurement.** With its tables back and other inputs still absent,
  `SV-CORPUS-DENOMINATOR` stops on "coverage.md is NOT what the instrument produces today — it is STALE": the instrument
  (`corpus_verdict_coverage.py`) did not refuse, it derived another page. It reads `explained_svpp_audit/after/audit.tsv`
  by default and takes its absence without a word. That is the shape `-0019` removed from the contradiction census (an
  absent input skipped, a verdict printed over the rest); it is repaired in the slice of this doctrine's tables.
- **Owed, each its own slice, readers first as for the lanes:** (1a) ✅ done (`-0030`, checklist below) the verdict-coverage
  tables and page, with that repair; (1b) ✅ done (`-0031`, checklist below) the parse-cost baseline; (1c) ✅ done (`-0032`, checklist below) the two tables of `sv2023_lane` and its parity page, which also frees the
  edit `-0019` left (`production_parity.py`'s traceback); (1d) ✅ done (`-0033`, checklist below) but for the August table, which `SV-CORPUS-GRAD.61` owns: the three audit tables and their pages, and the two lane
  census tables; (1e) ✅ done (`-0034`, checklist below) the per-frame census, after reading why it refuses.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1a): the verdict-coverage tables and page leave Git (`PGEN-REPO-HYGIENE-0030`)

- **What they are.** `docs/tasks/artifacts/sv_corpus_grad/verdict_coverage/`: `coverage.tsv`, `strata.tsv`,
  `pipeline_coverage.tsv` and the page `coverage.md`, all written by `stimuli/sv/corpus_verdict_coverage.py` (a chain step)
  from the manifests, the audit table, the lane's dump and the ceilings register. The register
  (`permanent_deferral_ceilings.json`) is kept by hand and stays.
- [x] **REPRODUCE / ISSUE** — with the bundles' data files moved aside (`-0028`): `sv-corpus-denominator: FAIL — required file
  missing: …/verdict_coverage/coverage.tsv`, and `FAMILY-STATUS-CURRENCY` through it. And with the tables back and the
  audit table still absent (`-0029`): `coverage.md is NOT what the instrument produces today — it is STALE`, on a page
  nobody had touched.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_sv_corpus_denominator.sh`: a precondition loop over three of the files
  (`required file missing`), then `read_bytes` of each published copy with no reading of the index.
  `stimuli/sv/corpus_verdict_coverage.py` `main`: `if args.audit.is_file(): …` with no `else`, so an absent audit table was
  zero corroborated and zero undecidable rows, and the page derived from that differs from the published one.
- [x] **FIX** — the gate: `absent_verdict` (compare / breach / write) and `published`; an absent local file is written from
  the scratch derivation once every copy that is here equals it, the OK line names what was written; with no corpus
  scan the page and the strata table are not written from the partial derivation; the audit table joins the inputs
  the gate asks the index about. The instrument refuses an absent audit table. `git rm --cached` on the four; four
  ignore rules by name; the hook declares the four and not the register.
- [x] **ADDRESSED (verified)** — the four absent and untracked: rc 0, the same tuple (`7734/2943/5659/3639/0`; under the
  pipeline `11586/2943/1807/1098/0`), `artifacts fresh: none compared; WRITTEN, were absent local outputs and are not
  compared: coverage.tsv, pipeline_coverage.tsv, coverage.md, strata.tsv`, and each written file `equal to the original`.
  One absent while tracked: rc 1, "is TRACKED and absent from the tree". A stale table beside an absent, untracked page:
  rc 1, the STALE breach, `NOT EVALUATED — coverage.md … is absent and was not written, because a copy that is here is
  stale`, and no page on disk. The instrument alone without its audit table: `⛔ REFUSING: the audit table … is absent`,
  rc 1; the gate with that table tracked and absent: rc 1. Two mutants of the rule each refused on the per-run check
  (an absent tracked file written over; an absent local file a breach).
- [x] **NO REGRESSION** — with every file present the gate prints its line as before (`artifacts fresh: coverage.tsv,
  pipeline_coverage.tsv, coverage.md, strata.tsv`); the key's two per-run controls still pass; the register is tracked
  and not ignored; `check_generated_artifacts.py --self-test` `62 cases`, `tracked_inventory.py --self-test` `58 cases`. The
  measurement with the four moved aside and the change staged is the line below this checklist. No file under
  `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `.gitignore`, `DOCTRINE_ENFORCEMENT.md` (its row) and the book's derived doctrine block, this leaf,
  `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, one lane instrument, two hygiene scripts, ignore rules. No engine byte, no grammar
  byte, no parser byte.

Measured 2026-11-19 on (1a)'s staged change, the four moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `written while absent
and equal to the original: 4 of 4`. (This line is the one the checklist's NO REGRESSION box points at; `-0030` was committed
without it and `-0031` adds it, from that run's output.)

###### Acceptance Checklist (enforced) — `.3`, the bundles (1b): the parse-cost baseline leaves Git; Git holds the adoption (`PGEN-REPO-HYGIENE-0031`)

- **What they are.** `docs/tasks/artifacts/engine_universal_services/parse_cost_ratchet/`: `entries.tsv`, `rule_costs.tsv`,
  `cost.md` and `advisory.json` are what `stimuli/sv/corpus_parse_cost.py` measures and the rebaseline copies in (a step
  of the emission chain, so no person's hand); `family_share.json` is what `--rederive-family-share` writes. The three
  files beside them were read for a writer and have none: `accepted_rises.tsv` (39 commits by hand), `reach_markers.tsv`,
  `corpus_nodump.tsv`; they are classed `bundle-register` and stay. `reached_subsets/` (12 files, the frozen evidence of
  three acceptances) belongs to step (3).
- **Regeneration, measured before anything moved.** The re-measure the last release chain left
  (`rust/target/parse_cost_ratchet/scratch`, 2026-11-18 20:06) against the tracked files: `entries.tsv`, `rule_costs.tsv`
  and `cost.md` BYTE-EQUAL; `advisory.json` differs (wall clock, by construction).
- **Decided: Git holds the adoption.** A ratchet compares with a baseline. With the baseline a local file it compares
  with whatever is on disk, which is the loss `-0022` repaired for the re-key comparator. So one line per adopted
  baseline is tracked (`adopted_baselines.tsv`: the day, the four identity digests, the three binding totals, the sha256
  of the three files that are exact functions of the tree), appended by the rebaseline and never rewritten: the
  policy's "record concise outcomes". Its first line is the baseline Git held (adopted in `36cd08a1b`, 2026-11-12), read
  from its own files. An ignore rule alone was the alternative and was not taken, for that reason.
- [x] **REPRODUCE / ISSUE** — (i) the five absent and untracked, every doctrine run: `parse-cost-ratchet: REFUSING — required
  file missing: …/cost.md`, and it is the only doctrine of 55 that fails. (ii) `scripts/emission_chain.sh` asked
  `git diff --quiet -- …/entries.tsv` whether the binding table moved: for a path Git does not hold that returns 0, so
  every table would have read "byte-identical to HEAD's, as declared". Its self-test stands a file in for that
  function; no arm ran it. (iii) A re-measure that is asked for and cannot run printed NOT EVALUATED and exited 0;
  `make sv_parse_cost_ratchet` then printed "parse-cost ratchet holds", the line the release chain's step waits for.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_parse_cost_ratchet.sh`: a precondition loop over `cost.md`, `entries.tsv`
  and `advisory.json`; the identity read from `cost.md` (`read_identity`) and the ceiling from `entries.tsv` (`totals_of`),
  both files the instrument writes; `else: fail("… is missing")` for the family share; and a verdict block that prints
  OK whatever tier 2 did. `scripts/emission_chain.sh` `entries_moved`: a question put to Git about a file's bytes.
- [x] **FIX** — `scripts/parse_cost_baseline_record.py` (new): the record's one reader; it refuses a moved header, a short
  line, a digest that is not a sha256, a total that is not a positive integer; `append` writes nothing when the last
  line already names the baseline and never rewrites an earlier byte. The gate: identity and ceiling from the record's
  last line; `local_state` (held / not-adopted / unheld / absent / broken-checkout) per file, its six cases checked on
  every run; a held table must sum to the line's totals or the run is refused; the family share present, absent or
  tracked-and-absent; tier 2 compares with the line's totals when the table is absent and writes an absent file whose
  bytes are the ones the line names; the rebaseline builds and validates the line before writing anything, keeps what
  it replaces under `rust/target/parse_cost_ratchet/previous_baseline/`, writes the files and appends the line; asked
  and not run is exit 2. The emission chain: `entries_against FILE DIGEST` (0 same, 1 moved, 2 no answer) against the
  digest HEAD's record names, and a third verdict that stops the chain. `git rm --cached` on the five, five ignore rules
  by name, the hook declares the five.
- [x] **ADDRESSED (verified)** — every-commit tier, nine states (`rust/target/hygiene3/bundles/pc_states.sh`): all present
  rc 0 `3 of 3 file(s) held`; a row appended to the local rule table rc 1 `is NOT the adopted baseline`; a tracked file
  absent rc 1; the record's ceiling raised by one rc 2 `names entries=408,323,524 and the table it names by sha256 sums
  to entries=408,323,523`; the record's parser digest changed rc 1 `BASELINE IS STALE`; no adoption, no record, a short
  line: rc 2 each; the family share's value edited: rc 1, five breaches. The five absent and untracked: rc 0, identity
  fresh for all four inputs, two NOT EVALUATED lines, `0 of 3 file(s) held … absent here`. Ratchet tier, run for real
  under the memory guard: files present, `OK`, 144 s; the four baseline files absent, `WRITTEN — entries.tsv,
  rule_costs.tsv, cost.md, advisory.json`, the three BYTE-EQUAL to the kept originals, then `3 of 3 held`; the family
  share absent too, through `make`: `REFUSING — a re-measure was asked for and did not run`, `make: *** Error 2`. One
  real adoption, the instrument moved by one comment line (`t4_adopt.sh`, everything restored after): tier 1 stale on
  `instrument`; family share re-derived (2.633 %, 95 s); `REBASELINED … names it in a NEW last line`; record 2 lines,
  earlier bytes untouched, fields that moved `adopted, instrument, cost_md`; the three files held to the new line; the
  four replaced files kept and equal to what was there; the instrument put back, the gate names the stale digest.
  Three mutants of `local_state` each refused on the per-run check.
- [x] **NO REGRESSION** — every doctrine on the staged change with the files present and with the five absent: the two
  lines below this checklist. `emission_chain.sh --self-test` `pass=59 fail=0` (51 before; five arms on `entries_against`
  with files of their own, three on the stop); `parse_cost_baseline_record.py --self-test` `pass=27 fail=0`, run on every
  commit by `SV-CEREMONY-INSTRUMENTS` (sixteen self-tests); `check_generated_artifacts.py --self-test` `66 cases`,
  `tracked_inventory.py --self-test` `62 cases`. The record and the three registers are tracked and not ignored. A
  message edit in `rust/Makefile` was taken back: that file is an input of `GENERATED-REPRODUCIBILITY`, and one echo
  line is not worth a re-derivation of every generated parser. The August probes that rewrite the baseline in place
  (`accepted_rise_gate/probe.sh` and two more) were read, not run: a file that is not the adopted one is one more
  collected breach, so each arm's own exit code and message still decide, and their control arm restores the files
  first. No file under `rust/src`, `grammars/` or the generator; the instrument is unchanged (it is an input of the
  baseline).
- [x] **LOCKSTEP** — `.gitignore`; `DOCTRINE_ENFORCEMENT.md` (two rows) and the book's derived doctrine block; `TOOLBOX.md`
  (the ratchet's output, the chain's verdict line, the floor); the book: `developer-architecture.md` (the adoption, in
  plain words), `diagnosing-unknowns.md`, `glossary.md` (parse-cost baseline, adoption, adoption record, local output);
  this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, one release-chain launcher, one new record reader, two hygiene scripts, ignore
  rules. No engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on (1b)'s staged change. The five present, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The five
absent: `DOCTRINES rc=0 PASS=55 FAIL=0`, with `parse-cost-ratchet: NOT EVALUATED` twice (the baseline's files; the family
share) and its OK line reading `0 of 3 file(s) held … absent here`; `RESTORED: equal`.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1c): the two tables and the page of `sv2023_lane` leave Git (`PGEN-REPO-HYGIENE-0032`)

- **What they are.** `docs/tasks/artifacts/sv_corpus_grad/sv2023_lane/`: `census.tsv` (written with `census.md`, which left
  in `-0027`, by `census.py` from the two raw lanes' dumps and reports) and `parity.tsv`, `parity.md` (written by
  `production_parity.py` from the sv_2017 manifest and the two Annex A texts). `parity.tsv` is also READ by the
  adjudicator, which carries a 2017 ruling over where the cited production reads the same in 1800-2023: a file a later
  step consumes is still an output (the policy's sentence).
- [x] **REPRODUCE / ISSUE** — measured in `-0029`: with the bundles' data files moved aside `CORPUS-KEY-INTEGRITY` needed
  `sv2023_lane/census.tsv` and `parity.tsv` back. Today, the two absent while tracked: `✗ (A5) parity.tsv / parity.md are NOT
  a fresh derivation`, `✗ (A6) sv2023_lane/census.md / .tsv are NOT a fresh derivation`, rc 1. And `production_parity.py`
  with no sv_2017 manifest raised `FileNotFoundError` (the edit `-0019` took back, because the page records the tool's
  digest and was tracked).
- [x] **ROOT CAUSE (WHY + WHERE)** — `census.py --check` wrote an absent `census.md` (since `-0027`) and read an absent
  `census.tsv` as the empty string; `production_parity.py --check` read both of its files that way; neither asked the
  index. `production_parity.py` `main` opened the manifest with no test that it is there.
- [x] **FIX** — both tools: in `--check`, each absent output the index does not hold is written from the derivation the
  check has just made, and a `WRITTEN` line says it was not compared; absent while tracked, it still reads STALE. The
  parity tool does not write under `PGEN_PARITY_MANIFEST` / `PGEN_PARITY_SV2023_MANIFEST` (the gate's self-test replays
  a pair of manifests from history through that path; a table written from those would be read by the adjudicator as
  today's), and refuses an absent manifest in a sentence (exit 2). The gate: A5 and A6 carry the tool's `WRITTEN` line
  and add the arm to the closing line's list. Both pages were re-written once, because they record their tool's
  digest: `census.tsv` and `parity.tsv` unchanged byte for byte, one row of `parity.md` moved (the instrument's sha256).
  `git rm --cached` on the three; three ignore rules by name; the hook declares them.
- [x] **ADDRESSED (verified)** — the gate's self-test before the untracking: `A5 RED` and `A6 RED: its table tracked and
  absent is a breach, and nothing is written (rc 1)`; after it: `A5` and `A6: its absent local table is written by its
  tool, equal to the original, and the closing line says so (rc 0)`; in both: `A5: under an overridden manifest an absent
  table is NOT written, and the check reads STALE (rc 1)`; `self-test 38 passed, 0 failed` (35 before). The whole gate
  with the two tables and the page absent: `(A5) WRITTEN - parity.tsv, parity.md`, `(A6) WRITTEN — …/census.tsv`, `OK for
  what was evaluated — held: A1 A5 A6 A2 A3 A4; WRITTEN, were absent and are not compared: A5 A6; NOT EVALUATED: none`,
  and each of the four files equal to its kept copy. The parity tool alone with no manifest: `production-parity:
  REFUSED - no sv_2017 manifest at …`, rc 2.
- [x] **NO REGRESSION** — with every file present the gate prints its unqualified OK line as before; `PRODUCTION-PARITY-
  SELFTEST: PASS`; `parity.tsv`, the adjudicator's input, is byte-equal before and after, so no reading of the release
  record can have moved; `check_generated_artifacts.py --self-test` `67 cases`, `tracked_inventory.py --self-test` `64
  cases`; every doctrine on the staged change, files present and the three absent: the line below this checklist. No
  file under `rust/src`, `grammars/` or the generator.
- **Routed, not done here.** The adjudicator reads an absent `parity.tsv` as no verdict at all, in silence
  (`parity_verdicts`, "empty when absent"). Its bytes key every row of the store-gate memo, so an edit outside a
  chain throws the memo away; the next release edits it anyway. Item 6 of `SV-CORPUS-GRAD.13c.2v.65`'s owed list, added
  in this commit. Until then the gate's A5 names a lagging manifest (`owed_but_identical`), as it did at `-0439`.
- [x] **LOCKSTEP** — `.gitignore`, `DOCTRINE_ENFORCEMENT.md` (its row) and the book's derived doctrine block, the book's
  adoption paragraph, `SV-CORPUS-GRAD.13c.2v.65` (the routed item), this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, two lane tools, two hygiene scripts, ignore rules. No engine byte, no grammar
  byte, no parser byte.

Measured 2026-11-19 on (1c)'s staged change. The three present, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The three
absent: `DOCTRINES rc=0 PASS=55 FAIL=0`; `written while absent and equal to the original: 3 of 3`.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1d): the two pipeline census tables and the dark audit's five files leave Git; a release stops on a gate that read nothing (`PGEN-REPO-HYGIENE-0033`)

- **What they are.** Under `docs/tasks/artifacts/sv_corpus_grad/`: `pipeline_sv2023_lane/census.tsv` and
  `pipeline_sv2023_tolerant_lane/census.tsv` (written with their pages, which left in `-0027`, by
  `pipeline_sv2023_lane/census.py`); `dark_chained_only/`: `audit.tsv`, `worklist.tsv`, `summary.md`
  (`stimuli/sv/audit_dark_chained_only.py`) and `adjudication.tsv`, `adjudication.md` (`adjudicate_dark_worklist.py`), two
  steps of the release chain. The chain of 2026-11-18 re-wrote all five and left them byte-equal to the committed
  copies (`git diff --quiet`, their mtimes 22:04 and 22:06).
- **Read and kept, with an owner: `explained_svpp_audit/`.** Its `after/audit.tsv` is one commit of 2026-08-10. Two
  instruments read it today, and the live coverage page prints its two counts beside today's: 1,433 rows then, 1,365
  rows of that class now, 87 gone, 19 never audited; the page sends the reader to a leaf closed on 2026-10-09. No chain
  step writes it, so it cannot be written again, and the policy's order is producer first: `SV-CORPUS-GRAD.61`, opened in
  this commit, makes the audit a chain step, corrects the page, and then the bundle leaves.
- [x] **REPRODUCE / ISSUE** — (i) `-0029`: `PIPELINE-LANE-CURRENCY` needed five of these files back. (ii) With the dark
  audit's files absent the gate printed `(3) READJUDICATION — … NOT EVALUATED …` and then `PIPELINE-LANE-CURRENCY: OK`, exit 0;
  `scripts/svpp_release_ceremony.sh:410` waits for exactly that line. The same holds for `corpus-key-integrity: OK for what
  was evaluated` and `IDENTITY-CARRIERS: OK (… not_evaluated=2)`. (iii) `adjudicate_dark_worklist.py` without its worklist and
  `audit_dark_chained_only.py` without the manifest: a traceback each.
- [x] **ROOT CAUSE (WHY + WHERE)** — `pipeline_sv2023_lane/census.py --check` wrote an absent page and read an absent table
  as the empty string. `check_pipeline_lane_currency.sh`: `if run_arms; then echo "$TAG: OK"`, whatever the arms printed.
  `svpp_release_ceremony.sh` `step`: ok when the exit code is 0 and the verdict's pattern is in the log; nothing asked
  whether the gate had read its subject. Until the outputs were local the question did not arise for a file Git held.
- [x] **FIX** — the census tool writes each absent local output and prints `WRITTEN`; the lane gate quotes which file,
  and its closing line lists the arms that read nothing (`HELD for what was evaluated — (3) NOT EVALUATED; (5) WRITTEN; …`,
  never the bare `OK`). The release driver: `UNREAD_VERDICT`, read in every step's log; a step that holds one is stopped
  with the line, and `--accept` passes it with a reason. The dark audit refuses an absent manifest or positions table in a
  sentence that names its writer. `git rm --cached` on the seven; seven ignore rules by name; the hook declares them.
- [x] **ADDRESSED (verified)** — the lane gate's self-test before the untracking: `PASS P a census table the index tracks
  and the tree lacks is refused, and nothing is written`; after it: `PASS P an absent local census table is written from
  the dumps, equal to the original, and arm (5) names it`; `arms=16 failed=0`. Both census tables absent: `(5) … census.tsv
  WRITTEN (absent, a local output; not compared)`, `(6)` the same, both equal to the kept copies. The dark audit's five
  absent: `(3) READJUDICATION — PIPELINE-READJUDICATION: NOT EVALUATED — …/dark_chained_only/audit.tsv is a local output this
  checkout does not have`, `IDENTITY-CARRIERS: OK (live=17 frozen=7 … not_evaluated=2)`, and back at `live=19 …
  not_evaluated=0` with the files. One of each absent: `PIPELINE-LANE-CURRENCY: HELD for what was evaluated — (3) NOT
  EVALUATED; (5) WRITTEN; …`, rc 0. The driver: `SVPP-RELEASE-CEREMONY-SELF-TEST: pass=29 fail=0` (17 before): nine
  phrasings each stop the chain at the step, the step before it ok, the step after it not run; a count of zero and
  the words in a sentence do not; `--accept` passes. Four mutants each fail it (the step ignores what it found; the
  counted form unread; the written form unread; the words alone stop it). The dark audit without its manifest: `⛔ REFUSING: the manifest …
  is absent. It is a local output of the raw lane's run`.
- [x] **NO REGRESSION** — the classifier was run over every stored run before its self-test was trusted: 0 of the 411
  step logs of the three stored chains (`svpp_1023r`, `svpp_1024r`, `svpp_1025r`) hold an unread verdict, so no chain that
  ran would have stopped. With every file present the lane gate prints `PIPELINE-LANE-CURRENCY: OK` as before. Neither
  dark page records its tool's digest, so the audit's edit stales nothing (`IDENTITY-CARRIERS` at `live=19`).
  **One edit was taken back after a doctrine refused it**: the same one-line refusal in `adjudicate_dark_worklist.py`.
  That file's bytes key every row of the store-gate memo, and `SV-STORE-GATE-BANK` arm A10 read `tracked_rows=108
  tracked_stale=108`. The memo is a reading a release holds; the sentence is item 7 of `SV-CORPUS-GRAD.13c.2v.65`, whose
  chain measures every memo row again. `store_gate bank: 13/13 as declared` after the revert.
  `DARK-CHAINED-AUDIT-SELF-TEST: checks=11 failed=0`; `PIPELINE-SV2023-CENSUS-SELFTEST: arms=37 failed=0`;
  `check_generated_artifacts.py --self-test` `69 cases`; `tracked_inventory.py --self-test` `68 cases`. Every doctrine on
  the staged change, the seven present and the seven absent: the line below this checklist. No file under `rust/src`,
  `grammars/` or the generator.
- [x] **LOCKSTEP** — `.gitignore`; `DOCTRINE_ENFORCEMENT.md` (two rows) and the book's derived doctrine block; the book's
  section on what Git holds (the release stops on a check that read nothing); `SV-CORPUS-GRAD.61` (opened); this leaf,
  `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, the release driver, three lane tools, two hygiene scripts, ignore rules. No
  engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on (1d)'s staged change. The seven present, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The seven
absent: `DOCTRINES rc=0 PASS=55 FAIL=0`; `census tables written while absent and equal to the originals: 2 of 2` (the dark
audit's five are a chain's to write). A first run of both read `PASS=54 FAIL=1`: `SV-STORE-GATE-BANK`, the edit taken back above.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1e): the per-frame census refuses in a sentence; its files are classed (`PGEN-REPO-HYGIENE-0034`)

- **What they are.** `docs/tasks/artifacts/engine_universal_services/eus79a_per_frame_census/`: `census_debug_96MiB.txt` and
  `census_release_96MiB.txt`, twelve rows each, what `per_frame_census.sh` measured on 2026-08-30 and 2026-08-31; and
  `census_identity.json`, a record a hand wrote whose `identity` block `check_baseline_identity.sh --stamp` writes
  ("re-stamp with --stamp, never hand-edit") and which names both captures, with their sha256, as inputs.
- **Classed, not moved.** The two captures are generated and still tracked (the hook declares them, so no commit can
  add to them; the inventory counts 7 such files). The record is a mixed file, the fifth stamped contract and the
  only file of the bundles that carries either marker (searched: 1 of 1,677 unread files): 44 mixed files, where item
  9 said 43. They leave together, with item 9: the stamped block that names the captures is the thing item 9 removes
  from every contract, and `BASELINE-IDENTITY` re-hashes the inputs it lists, so a capture untracked before that
  block is gone would be a declared input the generic verifier cannot find. No new leaf: item 9 is this leaf's.
- [x] **REPRODUCE / ISSUE** — `-0029` recorded that `PER-FRAME-CENSUS-CURRENCY` "refuses (exit 2) with no file in its
  message". Read today: `PFC_RECORD=rust/target/no_such_record.json bash scripts/check_per_frame_census_currency.sh` ended
  `rc=2` and printed nothing at all.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/check_per_frame_census_currency.sh` `run`: `if rec is None: return 2`, after
  `load_record` had put "the census identity record is missing: …" in `failures`; the list is printed only at the end
  of a run that got there. Two more exits of the same shape: a census that cannot be derived, and a census file of
  the wrong shape, which returned 1 in silence.
- [x] **FIX** — `refused()` prints `REFUSING —` and the failures it holds, exit 2; `breached()` prints the breach list, exit
  1; the three early exits and the final one use them. Self-test: a fifth arm, the record absent.
- [x] **ADDRESSED (verified)** — the command above: `PER-FRAME-CENSUS: REFUSING — the census identity record is missing:
  rust/target/no_such_record.json`, `rc=2`. `PER-FRAME-CENSUS self-test: 5/5 as declared (… RED 4 an absent record refused
  by name)`.
- [x] **NO REGRESSION** — on the tree the gate prints its OK line and its note as before (`anchor debug 2.12x @
  systemverilog/verilog_2005 · …`); arms RED 1 to RED 3 unchanged; `check_generated_artifacts.py --self-test` `69 cases`;
  `tracked_inventory.py --self-test` `73 cases`; the hook's count and the inventory's are one number (7). Every
  doctrine on the staged change: the line below this checklist. No file under `rust/src`, `grammars/` or the generator.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (its row) and the book's derived doctrine block, the book's adoption
  paragraph (7 generated files still tracked, 44 mixed), this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, two hygiene scripts. No engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on (1e)'s staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`.

**Step (1) of the bundles is done** (`-0029` to `-0034`). Of the 20 files the eight doctrines asked for: 3 are registers
and stay; 14 left Git with their readers repaired first; 3 stay tracked, declared, each with an owner
(`explained_svpp_audit/after/audit.tsv`: `SV-CORPUS-GRAD.61`; the two per-frame captures: item 9). Found on the way and
closed or owned: an instrument that derived another page from an absent input; a release tool that asked Git about a
file Git does not hold; a re-measure that printed "holds" without measuring; a release driver that passed a gate
which had read nothing; a live page that splits today's rows with a table of August; a gate that refused in silence.

###### Acceptance Checklist (enforced) — `.3`, the bundles steps (2) and (3), first slice: one declaration for the saved outputs, and the first 737 leave Git (`PGEN-REPO-HYGIENE-0035`)

- **Step (2) read, and folded into (3).** The scan of `-0028` had found 133 files "a bundle script names without a write
  seen"; 129 today. Read: the scan missed writes made through a function's argument (`run_ab.sh`: `sweep "$BASE"
  "$OUT/corpus_base.jsonl" …`). Fourteen A/B bundles from one template account for most of them (corpus sweeps, their
  stdout, two digest files each); the others are hand-written pages (`step_result.md`, `PREDICTION_*.md`) and patches,
  which stay. They are saved outputs or authored files like every other file of step (3), and are read with it.
- **Decided: the saved outputs stay where they are, ignored, under ONE declaration.** `docs/tasks/artifacts/.gitignore`, one
  line per file (or per directory), kept by hand. Git reads it; `check_generated_artifacts.py` reads the same lines and
  refuses a forced addition; the inventory's first rule is that hook's list. Not a move to another directory: every
  task-tree paragraph that cites a file would then name a path that exists nowhere, on the host included. Not a rule
  by extension: it would hide the next hand-written input with that suffix. `docs/tasks/artifacts/README.md` says what a
  bundle holds and where a cited output is found (the host; history, while the director has not decided on it; else
  nowhere, and it is not made again).
- **The method of the read.** `k3_constants`, the largest tree: file by file. 103 data files, one commit each, 18 kinds
  of first line, all a tool's (the probe's banner, sweep rows, the sampler's "Analysis of sampling", certificate lines,
  A/B summaries); its four analysis pages and its script stay. Then a rule, applied to all 1,369 remaining data
  files (`rust/target/hygiene3/bundles/signatures.py`): the first line matches one of 13 shapes only a tool writes
  (a memory-guard log, a probe's banner, a sweep row, a digest line, a sampler capture, a census headline, …), the
  file holds NO line of prose (five lowercase words in a row, read over the whole file), it has at most two commits,
  and no code outside the bundles names it. 634 files in 46 bundles satisfy all four. A JSON object and a separator
  line were left out of the rule: a hand-kept register opens the same way. Twelve drawn at random were read first and
  last line: all tool output.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `06d28f910`: `unread=1676`, of which 1,471 data files of
  evidence bundles that no class had read; `git ls-files docs/tasks/artifacts/k3_constants | wc -l`: 108, 27.8 MB of
  benchmark output, tracked.
- [x] **ROOT CAUSE (WHY + WHERE)** — a run's outputs were committed beside the scripts that wrote them, bundle after
  bundle, since nothing declared a bundle's directory as a place where a command writes: `check_generated_artifacts.py`
  held `OUTPUT_PATTERNS` only, a tuple of patterns in its source, and the root `.gitignore` had no line for a bundle's
  data.
- [x] **FIX** — `check_generated_artifacts.py`: `bundle_declared` (two shapes of line; anything else `DeclarationError`,
  exit 2) and `classify`'s first test. `docs/tasks/artifacts/.gitignore` (new, 737 lines under 47 bundle headings) and
  `README.md` (new). `git rm --cached` on the 737. The inventory: rule `bundle-declaration` for the two new files.
- [x] **ADDRESSED (verified)** — `ignored: 103 of 103` and `ignored: 634 of 634` (`git check-ignore`, each path); the four
  pages and the script of `k3_constants` still tracked and not ignored. `generated-artifacts: self-test OK: 82 cases`
  (69 before): the reader on both shapes; six lines refused (unanchored, `*`, `!`, `[ab]`, `//`, `/`); under a
  declaration a declared file and a file under a declared directory are outputs, and a page beside them, a longer
  name and a look-alike directory name are not; a declared file added by force in an alternate index is refused
  with "a saved output its bundle declares". `TRACKED-INVENTORY: files=6760 … unread=939` (735 data, 200 pages; 7,495
  and 1,676 before).
- [x] **NO REGRESSION** — every doctrine on the staged change with the 737 on disk and with the 737 moved aside: the
  line below this checklist. `-0028` had measured it for every data file at once (only the eight doctrines of step
  (1) read any). The hook's count of generated files still tracked and the inventory's are one number (7).
  `tracked_inventory.py --self-test` `76 cases`. No file under `rust/src`, `grammars/` or the generator.
- **Owed, in this order.** (a) The 735 data files the rule did not take: 75 with a tool's first line and some prose
  (a report with sentences, or a capture a hand annotated), 156 that open like a register may (a JSON object, a
  separator line), 504 others (328 outputs with a first line seen once or twice, 114 tables, 41 prose notes, 18
  patches, 3 empty), read bundle by bundle, largest first. (b) The 200 pages: which a script writes. (c) A rule for
  the next bundle: the hook refuses a NEW data file under `docs/tasks/artifacts/` that is neither declared a saved
  output nor listed as an input or a register, so that the reading is done when the file is added and not months
  later. (d) Steps (4) and (5) as planned.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (the hook's row) and the book's derived doctrine block; the book's section
  on what Git holds (the evidence folders, in plain words; the counts); `docs/tasks/artifacts/README.md`; this leaf,
  `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, the inventory, one ignore file, one page. No engine byte, no grammar byte,
  no parser byte.

Measured 2026-11-19 on this slice's staged change. The 737 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 737
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED: 737 files, digests equal`.

###### Acceptance Checklist (enforced) — `.3`, the bundles step (3), second slice: 216 more saved outputs, each with a writer in evidence; three hand-written files found among them and kept (`PGEN-REPO-HYGIENE-0036`)

- **What was read, and how.** The 735 data files `-0035`'s rule did not take, in three passes
  (`rust/target/hygiene3/bundles/prose_source.py`, `rest_buckets.py`; the tables they write are local):
  - **(a) 75 files that open with a tool's line and hold prose.** For each prose line, its longest run of letters is
    searched in every tracked script and Rust source: is the sentence PRINTED BY CODE? 63 files: every line found. The
    other 12 were read; 10 more are printed by their bundle's script (found with a shorter phrase: the source splits
    the string, e.g. `classify_recursion_name_growth.py` prints `verdict=HOLD (honest … margin …)`). **Two are a person's
    notes** with output pasted in: `input_view_carrier/input_view_probe.txt` (an annotated disassembly and its
    conclusion) and `engine_universal_services/guard_ab_structural.txt` (the analysis of a three-arm measurement). They
    stay, classed `bundle-note`.
  - **(b) 126 JSON files.** The signature "opens with `{`" proves nothing, so each kind was listed with its top-level keys
    (102 kinds). None has a hand-kept key (`what_this_is`, `register`, `owner`, …); they are probe outcome dumps, census
    dumps, manifests a script writes. **One is a person's input**: `l5_speculative_entry/declarations_0213.json`, the
    declarations `emission_delta.py` was run with; it stays, classed `bundle-input`. Held for a reading of their own:
    the six a bundle script names as an input, `geomean_reprofile/exemplars.json`, and the three `provenance.json`
    of `parse_cost_ratchet/reached_subsets/`, which a branch of the ratchet reads.
  - **(c) 28 files a script of their own bundle writes** (the scan's verdict), with no prose that code does not print.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `500a9a2db`: `unread=939`, 735 of them bundle data.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`: runs' outputs committed beside the scripts that wrote them. The first
  rule could not take a file whose tool prints sentences, nor a JSON dump: both need the writer shown, not a shape.
- [x] **FIX** — 216 lines appended to `docs/tasks/artifacts/.gitignore` under 46 bundle headings, each heading with the
  count per kind (a), (b), (c); `git rm --cached` on the 216. The inventory: rules `bundle-note` (2 files) and
  `bundle-input` (1 file).
- [x] **ADDRESSED (verified)** — `ignored: 216 of 216`; `TRACKED-INVENTORY: files=6544 … unread=720` (516 data, 200 pages, 4
  others; 939 before); the two notes and the input tracked and not ignored.
- [x] **NO REGRESSION** — every doctrine on the staged change with the 216 on disk and with them moved aside: the line
  below this checklist. `tracked_inventory.py --self-test` `79 cases` (a second declarations file beside the classed
  one stays unread: the rule names a path, not a pattern); `check_generated_artifacts.py --self-test` `82 cases`. The
  hook's count and the inventory's are one number (7). No file under `rust/src`, `grammars/` or the generator.
- **What is left of the data, 516 files** (`rest.tsv`, by what a reading can start from): 262 with no prose that code
  does not print and no writer seen (sweeps, censuses, layout probes, before/after captures by their names and first
  lines; among them three inputs of an experiment, `in*.txt`, and lists a tool may read); 169 with prose no tracked
  code prints (a person's notes, or reports of a tool whose source is gone); 29 a bundle script names as an input; 9
  named by code outside the bundles; 16 with three commits or more; 18 patches; 3 empty files; 10 held above.
- [x] **LOCKSTEP** — the book's section on what Git holds (953 out, 101 MB; the three kept files), this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the inventory, one ignore file. No engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on this slice's staged change. The 216 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 216
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED: 216 files, digests equal`.

###### Acceptance Checklist (enforced) — `.3`, the bundles step (3), third slice: 225 saved outputs read line by line; six inputs and five notes found among them and kept (`PGEN-REPO-HYGIENE-0037`)

- **What was read, and how.** The 262 files `-0036` listed as "no prose that code does not print, no writer seen". No
  rule could take them, so each was READ: its first, its middle and its last line, in three listings (0 to 89, 90 to
  179, 180 to 261; `rust/target/hygiene3/bundles/cand262.txt` is the list). 225 are a tool's run: sweeps, censuses, a
  probe's verdicts, layout probes, before/after captures, clock tables.
- **The rule of `-0036` was not enough, and this reading shows where.** "No prose that code does not print" lets a terse
  note through: a person's summary without a five-word run of lowercase words. Found by reading:
  - **five notes, kept** (`bundle-note`): `carrier_core/battery_summary.txt` (a battery's results in a person's words;
    the three files of the same name untracked in `-0035` are the battery's own log, checked again today), three
    one-line `probe_provenance.txt` (which probes were compared), `svpp_expansion/once_reader_pieces/reading.txt`
    (corrected by `PGEN-REPO-HYGIENE-0041`: this last one is NOT a note; its bundle's `read_clock.py` prints it, and it
    left Git there. Four notes, not five);
  - **six inputs, kept** (`bundle-input`): `es96_inline_alt_template/in.txt`, `in_a.txt`, `in_opt.txt` (one line each, the
    texts an experiment parses) and three corpora of annotation lines written to probe a grammar
    (`arrow_disambiguation/corpus_probes.txt`, `arrow_value_reach/arrow_probe_corpus.txt`,
    `delimiter_containment/legitimate_values_corpus.txt`);
  - **26 held, still unread by class**: tables that may be kept by hand or read by a release (`svpp_corpus_census/*.tsv`,
    7; four `rejects_valid_*` tables; three `census.tsv` beside hand-written pages; two adjudication tables), the six
    tables of `parse_cost_ratchet/reached_subsets/`, and four short files whose writer the reading did not settle.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `d77c3e6ed`: `unread=720`, 516 of them bundle data.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`. And for the method: a rule on shapes cannot tell a terse note from a
  tool's summary; `carrier_core/battery_summary.txt` and `bare_diag_observability/battery_summary.txt` carry one name
  and are a person's six lines and a script's log.
- [x] **FIX** — 225 lines appended to `docs/tasks/artifacts/.gitignore` under 52 bundle headings; `git rm --cached` on the
  225; the inventory's `bundle-note` (7 files) and `bundle-input` (7 files) name the eleven kept here by path.
- [x] **ADDRESSED (verified)** — `ignored: 225 of 225`; `TRACKED-INVENTORY: files=6319 … unread=484` (280 data, 200 pages, 4
  others; 720 before); the eleven kept files tracked and not ignored.
- [x] **NO REGRESSION** — every doctrine on the staged change with the 225 on disk and with them moved aside: the line
  below this checklist. `tracked_inventory.py --self-test` `81 cases`; `check_generated_artifacts.py --self-test` `82
  cases`; the hook's count and the inventory's are one number (7). No file under `rust/src`, `grammars/` or the
  generator.
- **What is left of the data, 280 files:** 169 with prose no tracked code prints (a person's notes, or a tool's
  report whose source is gone); 29 a bundle script names as an input; 26 held above and 10 held in `-0036`; 16 with
  three commits or more; 18 patches; 9 named by code outside the bundles; 3 empty files. Each needs a reading of the
  file, not of its first line. Then the 200 pages.
- [x] **LOCKSTEP** — the book's section on what Git holds (1,178 out, 112 MB; fourteen kept), this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the inventory, one ignore file. No engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on this slice's staged change. The 225 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 225
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED: 225 files, digests equal`.

###### Acceptance Checklist (enforced) — `.3`, the bundles step (3), the rule for the next bundle: a new data file is read when it is added (`PGEN-REPO-HYGIENE-0038`)

- [x] **REPRODUCE / ISSUE** — at `355f266f9`, `printf 'rule\tceiling\n' > docs/tasks/artifacts/k3_constants/zz_new_register.tsv;
  git add` it; `python3 -B scripts/check_generated_artifacts.py`: `OK`. A new capture, or a new register, entered a
  bundle with no question asked: the hook refuses declared outputs and generated headers, and a new `.tsv` is neither.
  That is how 1,178 saved outputs came to be tracked.
- [x] **ROOT CAUSE (WHY + WHERE)** — `check_generated_artifacts.py` `check_entries`: each staged path goes through `classify`,
  which knows the declared destinations and a few header shapes. A path that matches none is accepted. Nothing reads
  what KIND of file a new bundle file is.
- [x] **FIX** — `unnamed_new_bundle_data(added, inventory_text)`: the staged additions (`git diff --cached --diff-filter=A`)
  under `docs/tasks/artifacts/` whose name ends with one of eleven data suffixes, minus those whose path the inventory
  names. The inventory is read as text from the index (`git show :scripts/tracked_inventory.py`), so the line added in
  the same commit counts and an unstaged one does not; it is not imported, the inventory imports the hook. `main`
  appends them to the refused list with a sentence that gives both ways out. `docs/tasks/artifacts/README.md` says
  the same to the author of a bundle.
- [x] **ADDRESSED (verified)** — on the real index, restored after (`rust/target/hygiene3/bundles/hook_real.sh`): (1) the
  new table staged, the inventory silent: `FAIL: 1 … zz_new_register.tsv: a new data file in an evidence bundle that the
  inventory does not name`, rc 1; (2) the inventory names it in the working tree only: rc 1; (3) the inventory's line
  staged with it: `OK`, rc 0; `RESTORED: staged entries 0; inventory unchanged`. `generated-artifacts: self-test OK: 85
  cases` (82 before): the function on nine paths (a named register, a new table, a log, a page, a script, a test
  text, the declaration file, a table outside the bundles, a look-alike name), an empty inventory, and an addition in
  the alternate index. Four mutants each fail it (the inventory not asked; any bundle file is data; the rule not
  applied to staged additions; a path outside the bundles asked too).
- [x] **NO REGRESSION** — with nothing of the kind staged the hook prints `OK` as before; a modification of a file already
  tracked is not asked (the 280 data files still unread are debt this leaf owns, not a new arrival); every doctrine
  on the staged change: the line below this checklist. No file under `rust/src`, `grammars/` or the generator.
- **A limit of the rule, stated.** It reads a suffix. A page a script writes (`.md`) and a capture saved under another
  suffix are not asked; the inventory's reading of the 200 pages is step (b) of this leaf's owed list.
- [x] **LOCKSTEP** — `docs/tasks/artifacts/README.md`, `DOCTRINE_ENFORCEMENT.md` (the hook's row) and the book's derived
  doctrine block, the book's section on what Git holds, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, one page. No engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on this slice's staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`.

###### `.3`, where the bundles stand after `-0038`, and the next steps in order (`PGEN-REPO-HYGIENE-0039`, documents)

- **State, by command.** `python3 scripts/tracked_inventory.py`: `files=6319 … generated=7 mixed=44 unread=484` (280 bundle
  data files, 200 bundle pages, 4 others). `python3 -B scripts/check_generated_artifacts.py --all-tracked`: 7 generated
  files still tracked, each with an owner (`durations_matrix.tsv.gz`: step (3); four files of the August audit:
  `SV-CORPUS-GRAD.61`; two per-frame captures: item 9). Out of Git from the bundles: 1,178 saved outputs, 112 MB, under
  one declaration (`docs/tasks/artifacts/.gitignore`), plus the 19 files of step (1) (4, 5, 3 and 7 in `-0030` to `-0033`).
- **Next, in this order.**
  1. **A second declaration, for what a person keeps.** `-0036` and `-0037` name 14 kept files (7 notes, 7 inputs) and
     `-0029`/`-0031` six registers by path inside `scripts/tracked_inventory.py`. The 280 files left hold dozens more
     notes; a rule that lists a hundred paths in a script is not a declaration anyone reads. Decided: one file,
     `docs/tasks/artifacts/HAND_KEPT.tsv` (path, kind: register, note, input, patch; what it is, in a few words), kept
     by hand; the inventory's `bundle-register`, `bundle-note` and `bundle-input` rules read it; the hook's rule of
     `-0038` reads it from the index in place of the inventory's text. The 20 paths move there unchanged.
  2. **The 280 data files, each read whole** (`rust/target/hygiene3/bundles/rest.tsv` and `bulk3_kept.txt` are local;
     `rest_buckets.py` writes the first again): 169 with prose no tracked code prints (expected: a person's notes, kept;
     or a report of a tool whose source is gone, a saved output); 29 a bundle script names as an input; 36 held by
     `-0036` and `-0037`; 16 with three commits or more (register candidates); 18 patches (a person's code in the form
     of a diff: kept); 9 named by code outside the bundles; 3 empty files. The seven tables of
     `sv_corpus_grad/svpp_corpus_census/` and the twelve files of `parse_cost_ratchet/reached_subsets/` are read with
     the release tooling and with the ratchet's branch that reads them, readers first.
  3. **The 200 pages**: which a script writes (13 open with a generator's statement, measured in `-0028`); those leave,
     the others are a person's pages and are classed.
  4. Steps (4) and (5) of `-0028` as planned: the 655 test texts in bundles, the 4 read-needed files, the legacy test
     directories.
  5. Slice (j), before any push: `rust/scripts/sv_external_corpus_conformance_gate.sh` on a checkout without the local
     answer key and memo, with the next full mirror.
  6. Items 4 to 9 of this leaf, and `REPO-HYGIENE.4`.
- **A lesson the method owes to `-0037`.** A file leaves Git with a writer in evidence, or after its lines were read.
  A rule on shapes took 850 files correctly and would have taken 14 files a person wrote; the reading caught them.

###### Acceptance Checklist (enforced) — `.3`, item 6: the unpublished history is published as it is; no commit is rewritten; every push is read first (`PGEN-REPO-HYGIENE-0040`)

- **Delegated 2026-11-19**: "I delegate you this decision … it better be sota, signoff and production-grade and in the
  utmost interest of the PGEN". The decision, its measurements and its reasons are the record
  `docs/decisions/project_unpublished_history_is_published_as_it_is.md`; this checklist is for the code that makes it
  enforceable.
- [x] **REPRODUCE / ISSUE** — (i) Nothing read what a push would publish: `ls .githooks`: `commit-msg`, `pre-commit`. The
  154 unpublished commits hold 2,627 generated blobs and no tool had looked into any blob of them. (ii)
  `git grep 'check_generated_artifacts.py --self-test' -- scripts .githooks rust/Makefile .github`: no line outside the
  script itself; the commit hook's 85 cases were run by hand. (iii) With a copy of the index exported as an absolute
  path, `bash scripts/check_sv_ceremony_instruments.sh` left that copy with 1 entry of 6,319.
- [x] **ROOT CAUSE (WHY + WHERE)** — (i) the adoption wrote a hook for what a commit adds and none for what a push sends.
  (ii) the hook's self-test was registered with no gate when it was written (`-0005`). (iii)
  `check_sv_ceremony_instruments.sh` `run`: `out=$("$@" 2>&1)` hands the caller's `GIT_INDEX_FILE` to self-tests that
  `git add` into scratch repositories (`emission_delta.py`: 1 entry left; `sv_rekey_movers.py`: 4); a relative
  `.git/index`, which a plain commit exports, resolves inside the scratch repository, an absolute one does not.
- [x] **FIX** — `scripts/inspect_unpublished_history.py` (new, read-only): every blob reachable from the head and not from
  the base, classed by the commit hook's classifier and read whole for nine secret shapes; a breach on a secret, or on
  a commit that is not an ancestor of `31eb84c0d` and adds or changes a generated path; `--published`, `--citations`.
  `.githooks/pre-push` (new) runs it for each ref of a push. `check_sv_ceremony_instruments.sh`: the hook's self-test
  (floor 85) and the inspection's (floor 29) join, the pre-push hook must be present, executable and call the
  inspection, and every self-test runs under `env -u GIT_INDEX_FILE -u GIT_DIR -u GIT_WORK_TREE …`.
- [x] **ADDRESSED (verified)** — the inspection of the real range: `UNPUBLISHED-HISTORY: commits=154 new_blobs=4923
  stored_mb=60.4 generated_blobs=2627 generated_stored_mb=23.1 commits_adding_generated=72 of_which_after_enforcement=0
  secret_shaped_blobs=0 home_path_blobs=314 OK`, exit 0, 2 min 20 s. Two reds on real commits, by mutation of the tool:
  a shape that is in the last commit's blobs: exit 1, `✗ MEMORY.md: holds … A secret is not published`; the enforcement
  point moved back: exit 1, `✗ commit 31eb84c0d699 adds or changes 1 generated path(s) … went past the commit hook`.
  Refusals: a reversed range and an unknown revision, exit 2 each. The hook, fed the lines git feeds it: a deleted ref
  rc 0 and nothing read; a new ref with no common commit rc 2; a remote id this clone lacks rc 2; the real range, the
  line above, rc 0. `INSPECT-UNPUBLISHED-HISTORY-SELF-TEST: pass=29 fail=0`: nine secret shapes each read, built at run
  time so the file holds none; seven things that are not secrets, the tool's own source among them; the adders and
  the ones the decision covers; citations. Three mutants each fail it (a removal counts as an adder; every adder is
  covered; an unquoted word is an assigned secret). The gate: `eighteen self-tests at or over their floors; the
  pre-push inspection is wired`; with the hook not executable, `BREACH`, rc 1. The index: the gate and then the whole
  doctrine run under an absolutely exported copy, `exported copy's entries: … (SAME), 6319 files`, `PASS=55 FAIL=0`.
- [x] **NO REGRESSION** — under `GIT_INDEX_FILE=.git/index`, the form a plain commit exports, the real index holds its
  6,319 entries after the gate, as before the change; the commit hook's self-test and the inspection's leave an
  exported index untouched when run alone; every doctrine on the staged change: the line below this checklist. No
  file under `rust/src`, `grammars/` or the generator.
- **Stated, not hidden.** The push inspection reads shapes: a secret of a shape it does not know passes it. It reads
  about 3 GB for the present range and takes two minutes; that is paid once per push.
- [x] **LOCKSTEP** — the decision record and its index row; `project_generated_artifacts_stay_out_of_git.md` (the open
  point closed); `docs/tasks/artifacts/README.md` (the route through history does not close); `DOCTRINE_ENFORCEMENT.md`
  (two rows) and the book's derived doctrine block; `TOOLBOX.md` §1.4d; the book: what Git holds (the decision in
  plain words) and the glossary (append-only history, push inspection, blobless clone); this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one new tool, one new hook, one gate. No engine byte, no grammar byte, no parser byte.

Measured 2026-11-19 on this slice's staged change: `DOCTRINES rc=0 PASS=55 FAIL=0` (a first run read `PASS=54 FAIL=1`,
`KNOWLEDGE-MAP`: the local map had not been regenerated for the new decision record; the commit hook regenerates it).

###### Acceptance Checklist (enforced) — `.3`, the bundles, step 1 of `-0039`: one declaration for what a person keeps, read by the hook and the inventory; one file kept in error leaves Git (`PGEN-REPO-HYGIENE-0041`)

- [x] **REPRODUCE / ISSUE** — at `e833a0f02`: (i) what a person keeps among the bundles' data files is 20 paths inside
  three tuples of `scripts/tracked_inventory.py` (`--list bundle-register`, `bundle-note`, `bundle-input`: 6, 7, 7),
  with one sentence of evidence per rule for all its files. (ii) The hook's rule of `-0038` accepts a new data file
  when the inventory's SOURCE TEXT holds its quoted path anywhere. Measured with that commit's
  `unnamed_new_bundle_data` on that commit's inventory text: `ACCEPTED
  docs/tasks/artifacts/engine_universal_services/l5_speculative_entry/declarations_0214.json`, and three more
  (`x/results.txt`, `x/probe.sha256`, `sv_corpus_grad/some_other_table.tsv`): the four paths the inventory's self-test
  quotes as its examples of files NOBODY HAS READ; a path quoted nowhere: `REFUSED`. (iii) The census for "no gate runs
  the inventory's self-test": `git grep -n 'tracked_inventory.py --self-test' -- scripts .githooks rust/Makefile
  .github` prints one line, the script's own usage text.
- [x] **ROOT CAUSE (WHY + WHERE)** — (i), (ii) `-0036` to `-0038` put the kept paths where the first two were found, in
  the inventory's `RULES`, and `check_generated_artifacts.py` `unnamed_new_bundle_data` tested `'"' + path + '"' not in
  inventory_text`: a search of a program's text, which cannot tell a rule's path from a test's example or a comment.
  A list a person keeps had no file of its own. (iii) the self-test was written with the inventory (`-0014`) and
  registered with no gate, as the hook's had been until `-0040`.
- [x] **FIX** — `docs/tasks/artifacts/HAND_KEPT.tsv` (new): a header row, then `path<TAB>kind<TAB>what`, the path
  relative to the bundles' directory, the rows ascending by path. `check_generated_artifacts.py`: `hand_kept(text)`, a
  strict reader (a row it cannot read raises; exit 2); `staged_hand_kept()` reads the INDEX's copy;
  `hand_kept_breaches` refuses a row whose file the index lacks and a row for a file `classify` calls an output;
  `main` refuses an index without the declaration; `unnamed_new_bundle_data(added, kept)` asks the rows and no longer
  reads the inventory. `tracked_inventory.py`: the three path rules are gone; `KEPT_KINDS` gives each kind its class
  and rule name (`bundle-register`, `bundle-note`, `bundle-input`, `bundle-patch`), asked after the generated rule and
  the block markers and before every path rule; a kept file's evidence is its own row; the self-test prints `pass=N
  fail=N`. `check_sv_ceremony_instruments.sh`: the inventory's self-test joins (floor 90); the hook's floor is 105.
- **Found while writing the rows: one of the 20 was kept in error.** A row needs a few words saying what the file is,
  so each file was read again. `svpp_expansion/once_reader_pieces/reading.txt`, kept by `-0037` as "the reading of a
  prediction", is the output of its bundle's `read_clock.py`: `git grep -F 'the prediction stays'` finds the `print` at
  its line 33, the bundle's `README.md` lists the file as that script's output, and `python3 read_clock.py`, run
  today on the bundle's three clock tables, writes the same 1,463 bytes (`cmp`: equal; sha256 `4107d50ef3b2…`). It is
  declared a saved output (one line of `.gitignore`, with the reason) and its tracking is removed; 19 rows remain.
  `-0037` had read its first, middle and last line and had searched for no writer. For the other 19: a phrase of each
  of the six notes is printed by no tracked code (`git grep -F`, code files only: two phrases occur, in comments), and
  no code opens one of the other 13 for writing (`accepted_rise_gate/probe.sh` copies the register aside and puts it
  back). Two rows say what the old sentence did not. `guard_ab_structural.txt` is a runner's capture with a person's
  analysis of 2026-08-16 under it (two commits). `arrow_probe_corpus.txt` was not typed line by line: its 127 rows are
  the 16 probe texts of `arrow_route_probes.sh` and 111 expansions of the five templates of
  `arrow_position_census.sh` (counted: 16 of 16, 111 of 111, none left), gathered once; no tracked command writes the
  file and `score_corpus.py` reads it, so it stays an input.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6322 authored=2116 input=3671 generated=7 mixed=44 unread=484
  unclassified=0`; the kept set before and after differs by `reading.txt` alone (`diff` of the two sorted lists: one
  line). `GENERATED-ARTIFACTS-SELF-TEST: pass=105 fail=0` (85 before): the reader on a good text and on twelve refused
  ones (no header, two cells, four cells, an unknown kind, no words, an anchored path, a path that climbs, a pattern,
  a directory, rows out of order, a path twice); rows that cannot be true; the rule for a new file with the rows,
  with none, and for the declaration itself; in the alternate index: a new table refused, the path the inventory
  quotes refused (the commit before accepted it), the table accepted with its row staged, a row for a file the index
  lacks refused, a row for a declared saved output refused, an unreadable declaration exit 2, an index without the
  declaration refused. `TRACKED-INVENTORY-SELF-TEST: pass=90 fail=0` (81 cases before): a row gives the class of its
  kind, a file without a row stays unread, the generated rule and a stamped block win over a row, a row wins over a
  page rule and a test-text rule, the evidence quotes the row, the kinds classed are the reader's four. On a COPY of
  the real index (`rust/target/hygiene3/hand_kept/hook_real.sh`; `GIT_INDEX_FILE` set for single commands): (1) a new
  table, no row: rc 1, "… that docs/tasks/artifacts/HAND_KEPT.tsv does not name"; (2) its row written, not staged: rc
  1; (3) the row staged: `OK`, rc 0; (4) the table out of the index, its row left: rc 1, "names it and the index holds
  no such file"; `RESTORED: real index f1c8d32fa2a983d2 -> f1c8d32fa2a983d2`. Before the declaration was staged the
  hook said "… HAND_KEPT.tsv: the declaration of what a person keeps among the bundles' data files is not in the
  index", rc 1. Eighteen mutants, each applied in place, tested and restored (`mutants.py`; the two digests equal
  after): fourteen of the hook, four of the inventory, `MUTANTS: killed=18 of 18`.
- [x] **NO REGRESSION** — `reading.txt` is on disk and ignored (`git check-ignore -v`: the declaration's last line); the
  hook on the staged change: `OK`; `--all-tracked`: 7 generated files still tracked, as before, the inventory's
  number; `sv-ceremony-instruments: OK (nineteen self-tests …)`, 13 s (7 s with fifteen); every doctrine on the staged
  change: the line below this checklist. No file under `rust/src`, `grammars/` or the generator.
- **Stated, not hidden.** The hook checks that a row's file exists and is no declared output, not that the row's words
  are true: the reading is the check, and it found one error in twenty. A patch is not asked when it arrives (`.patch`
  and `.diff` are not among the eleven suffixes): the 18 patches are read in step 2 and the suffixes are decided with
  them. The three `clock_*.tsv` beside `reading.txt` are outputs of `run_clock.sh`, still tracked, among the 280 of
  step 2.
- [x] **LOCKSTEP** — `docs/tasks/artifacts/README.md` (the kinds, the declaration, the two ways to commit a new file);
  `DOCTRINE_ENFORCEMENT.md` (the hook's row, the instruments' row), the registry row of `SV-CEREMONY-INSTRUMENTS` and
  the book's derived doctrine block; the book: what Git holds (the declaration in plain words with three rows; the
  counts: 1,179 out, thirteen kept) and the glossary (evidence bundle, saved output, hand-kept file, hand-kept
  declaration); `-0037`'s line corrected in place; this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, the inventory, one gate, one declaration. No engine byte, no grammar
  byte, no parser byte.
- **Next, step 2 of `-0039`: the 280 data files, each read whole.** The method gains two things from this slice: a kept
  file gets its row at the reading, and before a row is written a phrase of the file is searched for in the tracked
  code. First the 18 patches (and whether `.patch` and `.diff` join the suffixes the hook asks about) and the 3 empty
  files; then the rest by bundle, `once_reader_pieces` with its three clock tables among the first.

Measured 2026-11-19 on this slice's staged change: `DOCTRINES rc=0 PASS=55 FAIL=0` (a first run read `PASS=54 FAIL=1`,
`<meta:book-content>`: the book's doctrine block had been derived before the last two edits of its sources; derived again).

###### Acceptance Checklist (enforced) — `.3`, the bundles, step 2 of `-0039`, first slice: the 18 patch files and the 3 empty files read; 17 patches and one note kept by row, four saved outputs leave Git; a new patch is asked (`PGEN-REPO-HYGIENE-0042`)

- **What was read, and how.** The 18 files of the 280 whose name ends `.patch` or `.diff`, the 3 empty files, and the
  one file beside the empty ones.
  - **Each patch, whole, by a reader** (`rust/target/hygiene3/hand_kept/patch_lines.py`): every line classed (a file
    header, an `index` line, a hunk header, a context, added or removed line, a comment before the first header); no
    line of another kind in any of the 18. And `git apply --numstat` parses each and names the files it changes.
    17 change hand-written sources only: 12 the engine (`rust/src/ast_pipeline/…`), 5 a grammar
    (`grammars/systemverilog_preprocessor.ebnf` four times, `grammars/systemverilog.ebnf` once). The eleven of at
    most 95 lines were read line by line; of the seven longer ones (213 to 2,230 lines) the first added comments were
    read, and what each is was taken from its own comments and from the page or leaf that names it.
  - **Who writes one:** nobody. `git grep` of each name over the tracked code finds comments, and three scripts that
    READ a patch (`es31_label_hoist/probe.sh` and `run_guard_ab_structural.sh`: `git apply "$PATCH"`;
    `l5_consumer_entry/build_candidate.sh`: `patch -p1`).
  - **One is not a person's code.** `engine_universal_services/es19_residual_attribution/e22e_sv_emission.diff`: its two
    headers are `--- rust/target/e22_backup/generated_pre_e/systemverilog_parser.rs` and `+++
    generated/systemverilog_parser.rs`, 9 hunks with no context lines; its leaf says "`diff -u0` over the pre-`.22`(e)
    and current SystemVerilog parsers yields 9 hunks / 60 added / 9 removed lines". A comparison of two generated
    files, written by `diff`: a saved output.
  - **The three empty files** (`sv_corpus_grad/spaced_literal_diag/main_pass_to_fail.txt`, `v2005_pass_to_fail.txt`,
    `rv_new.txt`): the page beside them says what two are, "per-FILE pass-set comm diff: pass->fail = 0
    (main_pass_to_fail.txt empty)": what `comm` wrote when no file moved. Saved outputs. That page, `diff_summary.txt`
    (24 lines, read whole), is a person's summary of the fix of `PGEN-SV-CORPUS-GRAD-0020`; three of its phrases occur
    in no tracked code. Kept, kind `note`.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `8d64f6640`: `unread=484`, 280 of them bundle
  data, 18 patch files among them that no class had read. And with a new `docs/tasks/artifacts/t/x.patch` among the
  staged additions the hook's rule answers nothing: `.patch` and `.diff` are not among its eleven suffixes
  (`BUNDLE_DATA_SUFFIXES`), so the next `diff` output saved under a patch's name would enter as the last one did.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`: a run's outputs were committed beside the scripts and the hand-written
  files of their bundle, and nothing asked which a file was. For the hook: `-0038` listed the suffixes of the outputs
  it had seen leave; a patch was taken to be a person's code by its name.
- [x] **FIX** — `docs/tasks/artifacts/HAND_KEPT.tsv`: 18 rows (17 of kind `patch`, each with what the change is and, where
  one exists, the script that reads it; one `note`). `docs/tasks/artifacts/.gitignore`: 4 lines with their reason;
  `git rm --cached` on the 4. `check_generated_artifacts.py`: `.patch` and `.diff` join `BUNDLE_DATA_SUFFIXES`.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6318 authored=2134 input=3671 generated=7 mixed=44 unread=462
  unclassified=0` (`bundle-patch` 17, `bundle-note` 7, `bundle-input` 7, `bundle-register` 6; 258 data files and 200
  pages unread); `git check-ignore`: the 4 ignored, on disk. `GENERATED-ARTIFACTS-SELF-TEST: pass=105 fail=0`: among
  the staged additions of the rule's case, a `.diff` with no row is unnamed, a `.patch` with its row is not, a
  `.patch` outside the bundles is not asked. A nineteenth mutant (the two suffixes removed) fails the self-test:
  `MUTANTS: killed=19 of 19`.
- [x] **NO REGRESSION** — every doctrine on the staged change, with the 4 files on disk and with them moved aside: the
  lines below this checklist (`-0028` had measured that only the eight doctrines of step (1) read any bundle data
  file; measured again for these 4). The hook on the staged change: `OK`; `--all-tracked`: 7, the inventory's number.
  `TRACKED-INVENTORY-SELF-TEST: pass=90 fail=0`. No file under `rust/src`, `grammars/` or the generator.
- **Stated, not hidden.** Seven patches were read by a reader and by their first comments, not line by line: 5,161
  of the 5,734 patch lines. What that reading proves is that every line is diff syntax over hand-written sources;
  what each change does is taken from its own comments and its leaf. Whether a kept patch still applies to today's
  tree was not asked: a refused or reverted change is a record of what was tried, and the two scripts that apply one
  say so themselves when it no longer applies.
- [x] **LOCKSTEP** — `docs/tasks/artifacts/README.md` (a patch is asked; the kinds), `DOCTRINE_ENFORCEMENT.md` (the
  hook's row) and the book's derived doctrine block, the book's section on what Git holds (the patches in plain
  words; 1,183 out, 37 rows, 462 unread of 6,318), this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, one declaration, one ignore file. No engine byte, no grammar byte, no
  parser byte.
- **Left of the data, 258 files**, each to be read whole, bundle by bundle: `once_reader_pieces` first (its three
  `clock_*.tsv` are `run_clock.sh`'s output and `read_clock.py` reads them), then by the buckets of `-0037`.

Measured 2026-11-19 on this slice's staged change. The 4 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 4
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED, digests equal: 4`.

###### Acceptance Checklist (enforced) — `.3`, the bundles, step 2 of `-0039`, second slice: 70 data files read, bundle by bundle; 35 kept by row, 35 saved outputs leave Git (`PGEN-REPO-HYGIENE-0043`)

- **What was read, and how.** The first 70 of the 258 unread data files in path order (`adaptive_fat_memo` to
  `engine_universal_services/family_share_gate`; 34 and 36), through one reader
  (`rust/target/hygiene3/hand_kept/digest.py`, local). Per file it prints: every tracked script and every page of the
  bundle that names the file, with the line; the shape of EVERY line (tab-separated row, JSON, rule, comment,
  sentence, numbers, short text); every sentence, each marked with the tracked script that prints it or with "no
  tracked code prints it"; the first three and the last two lines. I read each file's reading; for 23 files it did not
  settle the question, and I read more of the file or searched the bundle's scripts for the file's header or for the
  line that opens it. The two decision tables are local
  (`decisions_b1.tsv`, `decisions_b2.tsv`); what Git holds of them is the 35 rows and the 35 declared lines, each
  declared line under a comment that names its writer.
- **The four tests the reading applied.**
  1. *A tracked script prints its lines, or names the file as its output*: a saved output. 33 files: the transcript
     of a probe or census script of its own bundle (`run_*_probes.sh`, `probe.sh`, `verify_fix.sh`, `nodump_probe.py`,
     `site_census.sh`, …); the report of a tracked tool (`scripts/report_family_status.sh` twice,
     `scripts/check_gate_reachability.sh`, `done_bar/audit_done_bar.sh`); a table a tool writes by `--out` or `--dump`
     (`corpus_grad_all/vhdl_fail_clusters.tsv`, 1.26 MB, the largest file of the 258: the usage text of
     `stimuli/sv/cluster_rejects_valid.py` names it); a transcript of `scripts/emission_delta.py` whose first line is
     the command; and a probe's run kept from before a fix (`coverage_stack_blowup/probe_before_fix.txt`: its script
     prints every sentence of it and no script reads it. The rule names diagnostic captures, and asks to disclose an
     unavailable replay, not to keep the capture).
  2. *No writer in evidence, and every line is a tool's*: a saved output. 2 files: a memory guard's log of 366 lines,
     and lines taken from a log (the file's second line says from which).
  3. *A person's sentences that no tracked code prints*: a note, kept, whatever is pasted under them. 31 files: the
     analyses of the parity-gate work written as text files (`cold_clone_bootstrap_break.txt`,
     `audit_phase_blocker_chain.txt`, …), acceptance readings, before-and-after records, annotated disassemblies,
     recorded sweeps with a person's section notes. Two had no writer in evidence and a report's look
     (`done_bar/demotion_impact_probe.txt`, `eus69a_host_derived_reservation/red_controls.txt`): kept, since nothing
     can print them again and their headings are a person's words.
  4. *A value frozen by a person that a script reads*: a register, kept. 4 files:
     `doctrine_gap_ownership/gap_triage_register.tsv` (`gap_ownership_sweep.py --check` reads it),
     `es53_absence_verdict_census/absence_sites_v1.tsv` (`census_absence_sites.sh` holds the source to it), and the two
     frozen pre-fix readings of `ebnf_frontend_silent_truncation` (each bundle's `probe.sh` opens its file).
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `a0074e588`: `unread=462`, 258 of them bundle
  data files that no class had read.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`: a run's outputs were committed beside the scripts and the hand-written
  files of their bundle, and nothing asked which a file was.
- [x] **FIX** — `docs/tasks/artifacts/HAND_KEPT.tsv`: 35 rows (31 `note`, 4 `register`), each with what the file is;
  `docs/tasks/artifacts/.gitignore`: 35 lines, each under the comment that names its writer; `git rm --cached` on the
  35 (1,375,972 bytes).
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6283 authored=2169 input=3671 generated=7 mixed=44 unread=392
  unclassified=0` (`bundle-note` 38, `bundle-patch` 17, `bundle-register` 10, `bundle-input` 7; 188 data files and
  200 pages unread); `git check-ignore`: 35 of 35, all on disk; the 70 decided paths are the 70 read (`diff` of the
  two sorted lists: empty); the hook on the staged change: `OK`.
- [x] **NO REGRESSION** — every doctrine with the 35 on disk and with them moved aside: the lines below this
  checklist. Two of the 35 are named by tracked code outside the bundles: a comment of
  `scripts/check_gate_reachability.sh` and the usage text of `stimuli/sv/cluster_rejects_valid.py`; neither opens the
  file. The run with the files moved aside is the measurement that no doctrine opens one. `--all-tracked`: 7, the inventory's number. No file under `rust/src`, `grammars/`, the
  generator or `scripts/`.
- **Stated, not hidden.** The reading shows up to seven sentences of a file, its first three and its last two lines,
  and the shape of every line; I did not read every line of every file. What that can miss is a tool's
  table inside a file whose sentences are a person's: such a file is kept as a note, which is the safe side. What a
  kept note SAYS was not checked against today's tree: a note is a record of its day. Gates that are not doctrines
  (the `make` targets) were not run with the files moved aside; no tracked script outside the bundles opens one of
  the 35 (the reader lists every tracked line that names a file).
- [x] **LOCKSTEP** — the book's section on what Git holds (1,218 out; 72 rows; 392 unread of 6,283; how the reading is
  done), `DOCTRINE_ENFORCEMENT.md` (a count that would drift taken out of the hook's row) and the book's derived
  doctrine block, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: two declarations. No engine byte, no grammar byte, no parser byte, no script.
- **Left of the data, 188 files**, from `engine_universal_services/g1…` on in path order
  (`python3 scripts/tracked_inventory.py --list bundle-data-unread`), read the same way.

Measured 2026-11-19 on this slice's staged change. The 35 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 35
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED, digests equal: 35 of 35`.

###### Acceptance Checklist (enforced) — `.3`, the bundles, step 2 of `-0039`, third slice: 72 more data files read; 31 saved outputs leave Git, 28 kept by row, 13 held; a doctrine found reading the index (`PGEN-REPO-HYGIENE-0044`)

- **What was read, and how.** The next 72 of the unread data files in path order
  (`engine_universal_services/guard_ab_timed.txt` to `reprofile12/decomposition13.txt`; 35 and 37), with the reader and
  the four tests of `-0043`. For 14 of them the reading did not settle the question and I read more of the file, the
  bundle's README, or searched the scripts for the file's header.
  - **31 saved outputs.** 29 with a writer in evidence: a script of the bundle prints the lines or names the file as
    its output or default `OUT` (`probe.sh`, `measure_*_residency.sh`, `run_*_probes.sh`, `ledger_arms.py`, …); the
    bundle's README lists the file as raw output (the two guard-feasibility reports, 239 KB and 45 KB, and the three
    files of `indirect_lr/survey/`); or the file's first line names the command (the five tables of
    `l5_consumer_entry`; a `diff` of two emissions of `generated/regex_parser.rs`). 2 with no writer in evidence and
    every line a tool's (`generated_lint_correctness/degenerate_emission_sweep_capture*.txt`: a count per generated
    artifact, before and after, under a capture line with its time).
  - **27 notes and 1 input, kept.** The input: `geomean_reprofile/exemplars.json`, the eight exemplar cells whose texts
    are the `exemplar_inputs/*.rgx` beside it; its bundle has no script.
  - **A refinement of the third test, stated.** A comment that only says which command produced the rows is
    provenance, not a note: the five tables of `l5_consumer_entry` open with two or three such lines and are saved
    outputs. A file is a note when a person's sentences say what the rows MEAN (a method, a reading, a correction).
- **13 held, each for a slice of its own, readers first.** The twelve files of `parse_cost_ratchet/reached_subsets/`
  (a branch of the parse-cost ratchet reads them: `-0039`'s step 2), and `grammar_cert_status/derived_inputs.tsv`:
- ⛔ **Found: a reader that the "moved aside" measurement cannot see.** `scripts/check_grammar_certification.sh` (doctrine
  `GRAMMAR-CERT-CURRENCY`, every commit) reads its attestation `grammar_cert_status/derived_inputs.tsv` from the INDEX
  (`cat_idx`: `git show ":$1"`). Measured: with the working-tree file moved aside the doctrine prints the same line,
  `grammar-cert-currency: OK (… 11 input(s) unmoved since the attested derivation)`, rc 0. `-0029` found "the eight
  doctrines that read bundle data" by moving 1,498 tracked files aside and running each doctrine: a reader of the
  index passes that test. The census of such readers: 13 tracked scripts call `git show` or `git cat-file` (`git grep
  -l -E 'git (-C [^ ]+ )?(show|cat-file)' -- scripts rust/scripts stimuli .githooks`); two read staged pages
  (`check_gap_claims.sh`, `check_table_arity.sh`), and this one is the only one that reads a bundle data file. The
  slices since `-0035` ran the doctrines with their outputs already out of the index, so they would have seen such a
  reader; what `-0029`'s list missed is this one file. **And a release chain writes it**: `--restamp` writes the whole
  file, and `scripts/svpp_release_ceremony.sh:433` runs `--restamp` as its last step, so the next release would leave a
  tracked file modified. Owned here, scheduled as the NEXT slice: the doctrine measured on a checkout whose index has
  no attestation (its header says the commit-distance arm then judges alone), then the file leaves Git.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `cf532de41`: `unread=392`, 188 of them bundle data
  files that no class had read.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`: a run's outputs were committed beside the scripts and the hand-written
  files of their bundle, and nothing asked which a file was.
- [x] **FIX** — `docs/tasks/artifacts/HAND_KEPT.tsv`: 28 rows (27 `note`, 1 `input`); `docs/tasks/artifacts/.gitignore`:
  31 lines, each under the comment that names its writer or says what was read; `git rm --cached` on the 31
  (573,808 bytes).
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6252 authored=2196 input=3672 generated=7 mixed=44 unread=333
  unclassified=0` (`bundle-note` 65, `bundle-patch` 17, `bundle-register` 10, `bundle-input` 8; 129 data files and
  200 pages unread); `git check-ignore`: 31 of 31, all on disk; the 59 decided paths and the 13 held are the 72 read
  (`comm` of the sorted lists); the hook on the staged change: `OK`.
- [x] **NO REGRESSION** — every doctrine with the 31 on disk and with them moved aside, both with the 31 out of the
  index: the lines below this checklist. `--all-tracked`: 7, the inventory's number. No file under `rust/src`,
  `grammars/`, the generator or `scripts/`.
- **Stated, not hidden.** As in `-0043`: the reading shows a file's sentences, its ends and the shape of every line;
  I did not read every line of every file, and a doubtful file is kept. Two files left Git with no writer found.
- [x] **LOCKSTEP** — the book's section on what Git holds (1,249 out; 100 rows; 333 unread of 6,252; the reader that
  reads Git's staging area), this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: two declarations. No engine byte, no grammar byte, no parser byte, no script.
- **Next, in this order.** (1f) the certification attestation, above. Then the 116 data files not yet read, from
  `reprofile14` on in path order. Then the held ones: the twelve of `reached_subsets/` and, when the reading reaches
  them, the seven tables of `sv_corpus_grad/svpp_corpus_census/`.

Measured 2026-11-19 on this slice's staged change. The 31 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 31
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED, digests equal: 31 of 31`.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1f): the certification attestation becomes an append-only record; a fifth kind, `record`; the doctrine's self-test repaired and gated (`PGEN-REPO-HYGIENE-0045`)

- [x] **REPRODUCE / ISSUE** — at `ce757e2f7`. (i) `docs/tasks/artifacts/grammar_cert_status/derived_inputs.tsv` (22 commits) is
  written WHOLE by `bash scripts/check_grammar_certification.sh --restamp` (`write_attest`: `{ … } > "$out"`), and
  `scripts/svpp_release_ceremony.sh:433` runs that command as its last step (`step final cert_restamp`): a tracked
  file a chain writes again. (ii) Tier 1 reads it from the index (`cat_idx`), so `-0029`'s measurement did not list
  `GRAMMAR-CERT-CURRENCY` (`-0044`). (iii) Without any attestation (`PGEN_GCC_ATTEST=<no such file>`) tier 1 prints
  `OK (… no input past budget)` and judges by commit distance alone: a checkout without the file and the host that
  holds it can give two verdicts for one commit as soon as an input's commit leads the page's by more than the
  budget. (iv) `git grep -n 'check_grammar_certification.sh --self-test' -- scripts rust/scripts rust/Makefile
  .githooks .github`: one line, the script's own usage text; and run by hand it reads `grammar-cert-currency
  self-test: 12/13 arms as expected`, `✗ an attestation for ANOTHER block is not evidence rc=0 (want 1)`.
- [x] **ROOT CAUSE (WHY + WHERE)** — (i) `GRAMMAR-CERT-STATUS.6` (2026-10-05) stored the digests as a sidecar that each
  `--restamp` replaces, six weeks before the rule of 2026-11-18. (iv) the arm ran tier 1 at a budget of zero with an
  attestation made for another block and wanted rc 1 "because the commit-distance arm alone would refuse whenever
  any input has a newer commit": measured today, the lead of each of the 11 inputs over the page's last commit
  (`52e81dfb8`) is 0, so nothing is counted. The arm asserted a fact of the tree's history. The self-test was never
  registered with a gate, so the day it turned red passed unseen.
- [x] **FIX** — `scripts/check_grammar_certification.sh`: the attestation is `derivations.tsv`, a record (comment lines, one
  header row, then `day<TAB>block<TAB>path=sha256 …` per re-derivation). `write_attest` APPENDS one line, and none
  when the block and every input equal the last line; `--restamp` says which (`restamped …` in both cases, the word
  the ceremony's step looks for). Tier 1 holds the tree to the LAST line; a last line that is not of that form:
  `REFUSED (2)`; a commit whose record does not begin with the lines its parent holds: breach. The self-test: the
  three attestation arms on the record's form, the other-block arm asserting what does not depend on history (the
  same verdict as with no record, the NOTE printed, no input called unmoved), five new arms, and a `pass=N fail=N`
  line. `derivations.tsv` (new): its first line is the last attestation, digest for digest, dated 2026-11-18 (the
  day of that re-derivation's commit); `derived_inputs.tsv` is deleted. `check_generated_artifacts.py`: a fifth
  kind, `record`; `tracked_inventory.py`: `record` gives `run-record`, and that rule's three paths leave its source
  for rows of `HAND_KEPT.tsv` (the two release records, the adopted baselines), with the new record's row.
  `check_sv_ceremony_instruments.sh`: the doctrine's self-test joins (floor 18): twenty.
- [x] **ADDRESSED (verified)** — tier 1 on the staged record: `OK (… 11 input(s) unmoved since the last re-derivation on
  record)`, rc 0, as with the old file; the converted line equals a line written today but for its day (compared
  field for field). The real `--restamp` on the unmoved tree (tier 2, 70 s): `OK (tier 2: the published table equals
  a fresh derivation)`, `restamped: nothing to record — the block and every input equal the last line of …`, the
  record's digest unchanged, `git status` unchanged. `GRAMMAR-CERT-CURRENCY-SELF-TEST: pass=18 fail=0`: unmoved
  holds; a moved input breaches; another block is no evidence; the last line is the one that counts; an unreadable
  last line refuses; nothing moved appends nothing; a record that grew holds; a record that lost a line breaches.
  Six mutants, each applied in place and restored (`rust/target/hygiene3/hand_kept/mutants_gcc.py`): the first line
  read, a lost line taken, an unreadable line taken, always append, another block as evidence, a moved input
  called unmoved: `MUTANTS: killed=6 of 6`. The hook refused the new record until its row was staged (`… a new data
  file in an evidence bundle that docs/tasks/artifacts/HAND_KEPT.tsv does not name`), then `OK`.
  `TRACKED-INVENTORY: files=6252 authored=2197 input=3672 generated=7 mixed=44 unread=332 unclassified=0`
  (`run-record` 4, by their rows). `sv-ceremony-instruments: OK (twenty self-tests …)`.
- [x] **NO REGRESSION** — `GENERATED-ARTIFACTS-SELF-TEST: pass=105 fail=0`, `TRACKED-INVENTORY-SELF-TEST: pass=90 fail=0`; the
  nineteen mutants of `-0042` still each fail (`killed=19 of 19`); every doctrine on the staged change: the line
  below this checklist. The certification table's block and its inputs are untouched (the record's line still
  names their digests). No file under `rust/src`, `grammars/` or the generator.
- **Why a record and not a local file.** The bundles' own page says it: what a check needs on every checkout is never
  a saved output; it is an input, a register, or one line of a record. Out of Git, the digests would be on the host
  that ran the release and nowhere else, and tier 1 would fall back on commit distance elsewhere: the arm
  `GRAMMAR-CERT-STATUS.6` replaced because it refused a table that was provably current.
- **Stated, not hidden.** The record's first line was converted by hand from the old file, not written by a
  `--restamp`; it is held to the same digests. A release whose inputs moved will leave ONE new line in a tracked
  file, to be committed with the release, like the two release records. The ceremony was not run for this slice;
  its step reads the word `restamped`, which both messages begin with.
- [x] **LOCKSTEP** — the book: *Grammar Certification Status* (the record, with a line of it), what Git holds (five
  kinds; how the file was found and settled; 104 rows), the glossary (record); `docs/tasks/artifacts/README.md`;
  `DOCTRINE_ENFORCEMENT.md` (three rows), two registry rows and the book's derived doctrine block;
  `docs/tasks/GRAMMAR-CERT-STATUS.md` (a dated pointer under `.6`); this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one doctrine, the commit hook, the inventory, one gate, one record. No engine byte, no
  grammar byte, no parser byte.

Measured 2026-11-19 on this slice's staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`; `✅ mdBook docs gate passed.`

###### Acceptance Checklist (enforced) — `.3`, the bundles, step 2 of `-0039`, fourth slice: the last 116 unread data files read; 50 saved outputs leave Git, 52 kept by row, 14 held (`PGEN-REPO-HYGIENE-0046`)

- **What was read, and how.** The 116 data files not yet read, in path order (`reprofile14/decomposition14.txt` to
  `v1_build_value/m3_battery_partial_status.txt`; 40, 40 and 36), with the reader and the four tests of `-0043` and the
  refinement of `-0044`. For 28 of them the reading did not settle the question, and I read more of the file, its
  bundle's README, or searched the scripts for the file's header or for the line that opens it.
  - **50 saved outputs** (638,850 bytes). 42 with a writer in evidence: a script of the bundle or of `stimuli/sv/`
    prints the lines or writes the file (`OUT_TSV`, `OUT_JSON`, a redirect in its header, the README's command). 8 with
    no writer in evidence and every line a tool's: a list of seven cell names, a comparison of two lane tables, ten
    verdict rows, lines filtered from a trace under the command that produced them (twice), a gate's summary under
    three lines of provenance, the output of a four-stage run, one line the stimuli generator prints.
  - **Four of them are written by steps of the release ceremony**, and were tracked: `lrm_keyword_enumeration/census.tsv`
    (`svpp_release_ceremony.sh:414`, `--write`), `v2005_keyword_faithfulness/census.tsv` (`:415`),
    `rejects_own_file_census/census.tsv` (`:417`; 14 commits, one per release) and
    `answer_key_intended_invalid/after/census.tsv` (`:419`). The next release would have left each modified. Their
    pages had left Git in `-0027`; the tables beside them had been held since `-0037`.
  - **46 notes, 5 inputs and 1 register, kept** (corrected by `-0051`: one of the 46, `v2005_punctuation_adjudication/adjudication.tsv`, is written by a script and left Git there)**.** The inputs: the three files of examples the standards print under
    their compiler-directive clause, each example with what the standard says of it (`clause22_examples/run.py` reads
    one); the declared movers of svpp release `1.0.21`; the extract `spec_step0/cost_model.py` opens. The register:
    the witness manifest of the 1364-2005 keyword census. Two notes are tables a person wrote, with no check reading
    them (`cert_union_adjudication/probe_matrix.tsv`, `v2005_punctuation_adjudication/adjudication.tsv`).
- **14 held, with the 12 of `-0044`: 26 data files, in three groups, each for a slice of its own, readers first.**
  The thirteen data files of `sv_corpus_grad/svpp_corpus_census/` (`census.py` writes nine and reads four
  dispositions tables a person keeps; `scripts/sv_rekey_movers.py:610` reads `movers.tsv`; the release ceremony runs
  the census); `svpp_expansion/tree_switch_movers.tsv` (`scripts/svpp_tree_switch_movers.py` derives it and reads it
  back); the twelve of `parse_cost_ratchet/reached_subsets/`.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `414d4f5cd`: `unread=332`, 128 of them bundle
  data files, 116 not yet read.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`: a run's outputs were committed beside the scripts and the hand-written
  files of their bundle, and nothing asked which a file was.
- [x] **FIX** — `docs/tasks/artifacts/HAND_KEPT.tsv`: 52 rows (46 `note`, 5 `input`, 1 `register`);
  `docs/tasks/artifacts/.gitignore`: 50 lines, each under the comment that names its writer or says what was read;
  `git rm --cached` on the 50.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6202 authored=2244 input=3677 generated=7 mixed=44 unread=230
  unclassified=0` (`bundle-note` 111, `bundle-patch` 17, `bundle-input` 13, `bundle-register` 11, `run-record` 4; 26
  data files, all held, and 200 pages unread); `git check-ignore`: 50 of 50, all on disk; the 102 decided paths and
  the 14 held are the 116 read (`comm` of the sorted lists); the hook on the staged change: `OK`.
- [x] **NO REGRESSION** — every doctrine with the 50 out of the index, on disk and moved aside: the lines below this
  checklist; no check wrote one of them back while they were aside. `PIPELINE-LANE-CURRENCY`'s arm (4) runs
  `rejects_own_file_census/census.py --check`: with `census.tsv` moved aside it prints the same line,
  `REJECTS-OWN-FILE-CENSUS: OK — identity holds (inputs re-hashed)`: the check re-hashes the inputs the census page
  names and does not open the table. `--all-tracked`: 7, the inventory's number. No file under `rust/src`,
  `grammars/`, the generator or `scripts/`.
- **Stated, not hidden.** As in `-0043`: the reading shows a file's sentences, its ends and the shape of every line; I
  did not read every line of every file, and a doubtful file is kept. Eight files left Git with no writer found.
  The ceremony's census steps were not run for this slice: they write their tables where they wrote them, now
  ignored.
- **Where step 2 stands.** Of the 280 data files of `-0039`: 120 saved outputs out (`-0042` 4, `-0043` 35, `-0044` 31,
  this slice 50), 133 kept by row (18, 35, 28, 52), 1 replaced by a record (`-0045`), 26 held.
- [x] **LOCKSTEP** — the book's section on what Git holds (1,299 out; 156 rows; 230 unread of 6,202), this leaf,
  `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: two declarations. No engine byte, no grammar byte, no parser byte, no script.
- **Next, in this order.** The three held groups, readers first: `svpp_corpus_census` (13), `tree_switch_movers.tsv`
  (1), `reached_subsets` (12). Then step 3 of `-0039`, the 200 pages.

Measured 2026-11-19 on this slice's staged change. The 50 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 50
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED, digests equal: 50 of 50`.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1g): the svpp corpus census's nine written tables and the tree-switch movers table leave Git; four dispositions tables kept; the dispositions check no longer speaks for an absent table (`PGEN-REPO-HYGIENE-0047`)

- **Readers first, measured before anything moved.** The thirteen data files of `sv_corpus_grad/svpp_corpus_census/` and
  `svpp_expansion/tree_switch_movers.tsv`, held by `-0046`.
  - `census.py` WRITES nine: `rejections`, `movers` and `error_tests`, each for the default reading, `sv_2023` and
    `verilog_2005` (`files["rejections"].open("w")`, `files["movers"]`, `files["errors"]`). The release ceremony runs it
    per profile (`svpp_release_ceremony.sh:323`), so each release rewrote tracked files (`movers.tsv`: 7 commits).
  - `census.py --check-dispositions` READS the rejections and error-test tables it wrote, and four tables a person
    keeps: `residual_dispositions.tsv` and its two profile siblings (each rejection with the text of the standard that
    makes it right) and `error_test_dispositions.tsv` (why accepting each accepted suite error test is right). No
    script opens one of the four for writing. The ceremony runs the check after the census (`:324`, expecting
    `SVPP-CORPUS-CENSUS: OK`). No doctrine runs either.
  - `scripts/sv_rekey_movers.py:610` names a `movers.tsv` of its own self-test's scratch directory, not this one.
  - `scripts/svpp_tree_switch_movers.py derive` writes `tree_switch_movers.tsv` whole (its first line says so); `check`
    and `summary` read it back. No ceremony step and no doctrine calls them; the gate runs its `--self-test`, on
    throwaway files.
- [x] **REPRODUCE / ISSUE** — at `d7da1c91b`. (i) ten tables that tracked commands write are tracked. (ii) with
  `error_tests.tsv` moved aside and `rejections.tsv` in place, `python3 …/census.py --check-dispositions` prints
  `SVPP-CORPUS-CENSUS: OK — profile=default 88 rejections, every one adjudicated; every accepted error test
  adjudicated`, rc 0: the second half was not read. (iii) the census for "no gate runs this self-test": `git grep -n
  'svpp_corpus_census/census.py --self-test' -- scripts rust/scripts rust/Makefile .githooks .github` prints nothing;
  its summary counted its arms with a constant (`({15 - failures}/15)`).
- [x] **ROOT CAUSE (WHY + WHERE)** — (i) as `-0035`. (ii) `census.py` `check_dispositions`: `if
  files["errors"].exists():` guarded the reading of the error tests and the closing line was printed either way; the
  absence of `rejections` was reported, the absence of `errors` was not (the shape `-0019` and `-0030` removed
  elsewhere: an absent input skipped, a verdict printed over the rest). (iii) registered with no gate when written.
- [x] **FIX** — `census.py`: `check_dispositions` says `NOT EVALUATED — <table> is absent (a local output: run the census
  first)` for EITHER absent table and prints nothing about a half it did not read; `reading_files` and
  `check_dispositions` take the directory, so the self-test drives the check on a directory of its own; five arms;
  the summary counts its arms and prints `pass=N fail=N`. `svpp_tree_switch_movers.py`: the refusal for an absent
  table names the verb that writes it. `check_sv_ceremony_instruments.sh`: the census's self-test joins (floor 20):
  twenty-one. `docs/tasks/artifacts/.gitignore`: 10 lines, each under its writer; `git rm --cached` on the 10
  (64,716 bytes). `HAND_KEPT.tsv`: 4 rows of kind `register`.
- [x] **ADDRESSED (verified)** — `SVPP-CORPUS-CENSUS-SELF-TEST: pass=20 fail=0` (15 before): no census ran, NOT EVALUATED by
  name; the error-test table absent, NOT EVALUATED and no word about that half; both read and adjudicated, OK; a
  rejection with no disposition, rc 1; an accepted error test with no disposition, rc 1. Three mutants each fail it
  (the error-test table's absence not asked; an unadjudicated rejection passes; an unadjudicated error test passes).
  On the real tables, present: `OK — profile=default 88 rejections …`, `sv_2023 95`, `verilog_2005 56`, as before the
  change; with the ten moved aside: `NOT EVALUATED — …/rejections.tsv is absent (a local output: run the census
  first)`. `svpp_tree_switch_movers.py summary` with its table aside: `TREE-SWITCH-MOVERS-REFUSED: … does not exist`,
  rc 2 (measured before the wording change); `TREE-SWITCH-MOVERS-SELF-TEST: pass=15 fail=0`. `git check-ignore`: 10 of
  10. `TRACKED-INVENTORY: files=6192 authored=2248 input=3677 generated=7 mixed=44 unread=216 unclassified=0`
  (`bundle-register` 15; 12 data files, all held, and 200 pages unread). `sv-ceremony-instruments: OK (twenty-one
  self-tests …)`.
- [x] **NO REGRESSION** — every doctrine with the 10 out of the index, on disk and moved aside: the lines below this
  checklist (a first pair of runs read `PASS=54 FAIL=1`, `TASK-ACCEPTANCE`: this checklist was not written yet); no
  check wrote one of the ten back. `--all-tracked`: 7, the inventory's number. No file under `rust/src`, `grammars/`
  or the generator.
- **Stated, not hidden.** The ceremony was not run for this slice. Its census step writes the nine tables where it
  wrote them, now ignored, and its dispositions step reads them there; on a checkout where no census ran that step
  reads NOT EVALUATED, which the ceremony's driver stops on (`-0033`). The four dispositions tables were read by their
  header and first rows and by who opens them, not row by row.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` (the instruments' row), the registry row and the book's derived doctrine
  block; the book's section on what Git holds (1,309 out; 160 rows; 216 unread of 6,192; the two groups settled); this
  leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one census tool of a bundle, one release instrument's message, one gate, two
  declarations. No engine byte, no grammar byte, no parser byte.
- **Left of the data: the twelve files of `parse_cost_ratchet/reached_subsets/`**, held; then the 200 pages.

Measured 2026-11-19 on this slice's staged change. The 10 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 10
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED, digests equal: 10 of 10`.

###### Acceptance Checklist (enforced) — `.3`, the bundles (1h): the nine tables of three past reached-subset measurements leave Git; their three provenance notes kept; step 2 of `-0039` is done (`PGEN-REPO-HYGIENE-0048`)

- **Readers first, measured before anything moved.** The twelve files of
  `engine_universal_services/parse_cost_ratchet/reached_subsets/` (three leaves, four files each), held since `-0037`.
  - **One reader**: `scripts/check_parse_cost_ratchet.sh`, `_reached_files_and_contained_guards` (`git grep -n
    reached_subsets -- '*.sh' '*.py' '*.rs' rust/Makefile`: that function and the constant it uses). It opens
    `reached_subsets/<leaf>/manifest.tsv` and the two per-rule tables when tier 2 (a re-measure) finds a binding metric
    ROSE from the baseline's total `b` to `n` and `accepted_rises.tsv` holds a row for exactly `(metric, b, n)` under
    this invariant.
  - **That cannot happen again for these three leaves.** Their eight rows name the totals of September's baselines
    (`entries 405,715,674 → 408,966,609` for `.27`, `408,966,609 → 409,991,237` for `.28`, `410,989,639 → 416,213,348`
    for `.31`, and the `committed` and `memo_hits` rows beside them). The baseline adopted on 2026-11-12, the last line
    of `adopted_baselines.tsv`, reads `entries 408,323,523`, `committed 7,129,342`, `memo_hits 175,143,977`: the
    `from` of none of the eight. Seven rows were accepted after them.
  - **What the twelve are.** Per leaf: `base_rule_costs.tsv` and `new_rule_costs.tsv`, written by
    `stimuli/sv/corpus_parse_cost.py --manifest … --probe …` under the baseline probe and the new one; `manifest.tsv`,
    the reached files "derived from the per-file tables (reached_files_of)" (its first line); and `provenance.json`,
    which no script writes: the day, the instrument's command, the two probes by fingerprint, and what binds the
    subset to the run. The binding itself compared the subset with the per-file table of that day's baseline, which
    later baselines replaced.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `3ae75f7c9`: `unread=216`, 12 of them bundle data
  files: nine tables an instrument run wrote, tracked, and three notes with no row.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035`. And for these: `ENGINE-UNIVERSAL-SERVICES.110` asked for "a per-leaf
  subset artifact" beside the accepted-rise row and tracked the measurement with it; what a later reader needs of an
  acceptance is its row (the claim, the scope, the reason) and how the measurement was made.
- [x] **FIX** — `docs/tasks/artifacts/.gitignore`: 9 lines, each under its writer; `git rm --cached` on the 9 (239,050
  bytes). `HAND_KEPT.tsv`: 3 rows of kind `note` for the three `provenance.json`. `TOOLBOX.md` (the arm's entry): the
  subset is a local output, made and read on the host that measures the acceptance; Git holds the accepted-rise row
  and the subset's `provenance.json`.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6183 authored=2251 input=3677 generated=7 mixed=44 unread=204
  unclassified=0`, and `rules matching no tracked file: dependency-lock, bundle-data-unread`: NO data file of an
  evidence bundle is unread any more (200 pages and 4 others are). `git check-ignore`: 9 of 9, all on disk. The hook
  on the staged change: `OK`.
- [x] **NO REGRESSION** — every doctrine with the 9 out of the index, on disk and moved aside: the lines below this
  checklist; none was written back. `bash scripts/check_parse_cost_ratchet.sh` with the nine aside: `parse-cost-ratchet:
  OK (identity fresh for: generated parser, grammar raw ast, instrument, sample inputs; 192 pinned sample files; local
  baseline: 3 of 3 file(s) held to the last line of …)`, rc 0. `python3 scripts/parse_cost_containment.py --self-test`:
  nine suites, each `failed=0`. `--all-tracked`: 7, the inventory's number. No script changed.
- **Stated, not hidden.** A re-verification of the three past acceptances from Git alone is no longer possible; it
  already was not, since their binding needs the per-file baseline of September. On this host the nine tables are
  still in their directories. The NEXT acceptance under this invariant makes its subset on the host that runs it: the
  ratchet refuses with "no reached-subset artifact for `<leaf>`" where there is none, and an acceptance that nothing
  could evaluate is a breach there, never a pass.
- **Step 2 of `-0039` is done.** Of the 280 data files: 139 saved outputs out (`-0042` 4, `-0043` 35, `-0044` 31, `-0046`
  50, `-0047` 10, this slice 9), 140 kept by row (18, 35, 28, 52, 4, 3), 1 replaced by a record (`-0045`).
- [x] **LOCKSTEP** — `TOOLBOX.md`; the book's section on what Git holds (1,318 out; 163 rows; 204 unread of 6,183; the
  third group settled); this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: two declarations, one toolbox entry. No engine byte, no grammar byte, no parser byte,
  no script.
- **Next, in this order.** (a) The rule of `-0038` for the WHOLE index: every tracked data file of a bundle has a row
  or is a declared output, so a row cannot be dropped while its file stays (one file needs a row first:
  `eus79a_per_frame_census/census_identity.json`, the stamped record). (b) Step 3 of `-0039`: the 200 pages.

Measured 2026-11-19 on this slice's staged change. The 9 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 9
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `RESTORED, digests equal: 9 of 9`.

###### `.3`, the bundles: the one tracked data file with neither a row nor a declaration gets its row (`PGEN-REPO-HYGIENE-0049`, a declaration and documents)

- **Measured** with the hook's own functions on the index of `eae9b1271`: 1,630 tracked files under the bundles, 168 with a
  data suffix; 163 have a row; 4 are declared outputs still tracked (the two per-frame captures and the two audit
  tables, counted by `--all-tracked`); ONE has neither: `eus79a_per_frame_census/census_identity.json`.
- **What it is.** The identity record of the per-frame stack-cost census: which tree each census was measured on and
  which inputs the published margins depend on, in a person's words; `scripts/check_baseline_identity.sh --stamp` writes
  its `identity` block, so the inventory classes it `mixed` (the block marker is asked before a row: `stamped-contract`,
  5 files, unchanged). `scripts/check_per_frame_census_currency.sh` reads it. It gets a row of kind `register`.
- **Why now, and alone.** The next slice makes the hook hold EVERY tracked bundle data file to the declaration. Its
  self-test stages cases on an index equal to `HEAD`'s tree and wants that index accepted, so `HEAD` must satisfy the
  rule before the commit that adds it.
- **Verified.** `TRACKED-INVENTORY: files=6183 … mixed=44 unread=204`, as before (the file stays `mixed`); the hook on the
  staged change: `OK`; 164 rows; every doctrine on the staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **Lockstep**: the book's count of rows (164: 16 registers), this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.

###### Acceptance Checklist (enforced) — `.3`, the bundles: the hook holds EVERY tracked bundle data file to the declarations, not only what a commit adds (`PGEN-REPO-HYGIENE-0050`)

- [x] **REPRODUCE / ISSUE** — at `2f9f78d7f`, on a copy of the real index: with the row of
  `carrier_core/battery_summary.txt` removed from the staged declaration and the file still tracked,
  `python3 -B scripts/check_generated_artifacts.py` answered `OK`. The rule of `-0038` asked only the staged ADDITIONS
  (`git diff --cached --diff-filter=A`): a row could be dropped, or a tracked file could have none, and no commit was
  refused. The inventory would show such a file as `bundle-data-unread`, to whoever ran it.
- [x] **ROOT CAUSE (WHY + WHERE)** — `check_generated_artifacts.py` `main`: `unnamed_new_bundle_data(staged_additions(), kept)`.
  The rule could not be stated for the index while 280 tracked data files had no row; `-0038` said so ("a
  modification of a file already tracked is not asked: the 280 data files still unread are debt this leaf owns").
  Since `-0048` none is unread, and since `-0049` every one has a row or a declaration.
- [x] **FIX** — `undeclared_bundle_data(paths, kept)`: under the bundles, a data suffix, not the declaration itself, no
  row, and no output by its path (`classify(path) is None`: a declared output still tracked is the migration's debt
  and is counted by `--all-tracked`; staged, `check_entries` refuses it). `main` applies it to
  `tracked_bundle_paths()` in both modes; `staged_additions` is gone. The summary lines say what is held. The
  inventory's `bundle-data-unread` evidence says the hook refuses one. Floor 106 in `check_sv_ceremony_instruments.sh`.
- [x] **ADDRESSED (verified)** — on a copy of the real index (`rust/target/hygiene3/hand_kept/hook_real_dropped_row.sh`;
  `GIT_INDEX_FILE` set for single commands): (0) the index as it is: `OK`, rc 0; (1) the row dropped and staged, the
  file tracked: `FAIL: 1 … carrier_core/battery_summary.txt: a data file in an evidence bundle that
  docs/tasks/artifacts/HAND_KEPT.tsv does not name`, rc 1; (2) the file out of the index with its row: `OK`, rc 0;
  `RESTORED: real index 3bf21101ee8f18c3 -> 3bf21101ee8f18c3`. `GENERATED-ARTIFACTS-SELF-TEST: pass=106 fail=0` (105
  before): the rule on fourteen paths (a row, a new table, a look-alike name, a diff, a patch with its row, a page, a
  script, a test text, both declarations, paths outside the bundles, and a log and a readings file, which are outputs
  by their path and are not asked here); in the alternate index a new case, a row dropped while its file stays.
  Twenty-one mutants each fail a self-test (`mutants.py`; two new: a declared output still tracked refused as
  undeclared, which the index equal to `HEAD` catches; only additions asked, which the dropped row catches).
- [x] **NO REGRESSION** — `--all-tracked`: 7 generated files still tracked, as before, the inventory's number: the four
  with a data suffix among them are outputs by their path and are not counted twice. The hook on this slice's staged
  change: `OK`. `TRACKED-INVENTORY-SELF-TEST: pass=90 fail=0`; `sv-ceremony-instruments: OK (twenty-one self-tests …)`.
  Every doctrine on the staged change: the line below this checklist. No file under `rust/src`, `grammars/` or the
  generator.
- **A limit of the rule, stated.** It reads a suffix, as `-0038` did: a capture saved under another suffix, and a page
  a script writes, are not asked. The pages are step 3.
- [x] **LOCKSTEP** — `docs/tasks/artifacts/README.md`, `DOCTRINE_ENFORCEMENT.md` (two rows) and the book's derived doctrine
  block, the book's section on what Git holds, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, the inventory's wording, one gate's floor. No engine byte, no grammar
  byte, no parser byte.

Measured 2026-11-19 on this slice's staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`; `✅ mdBook docs gate passed.`

###### Acceptance Checklist (enforced) — `.3`, the bundles, step 3 of `-0039`: the 200 pages read; 21 that a script writes leave Git; a row of `-0046` kept in error corrected; two readers repaired on the way (`PGEN-REPO-HYGIENE-0051`)

- **What was read, and how.** The 200 pages (`.md`) of the evidence bundles, by TWO tests made independently
  (`rust/target/hygiene3/hand_kept/pages_scan.py`, `pages_prose.py`): (a) a tracked script names the page on a line where
  it writes, or the page's own first 14 lines say a command writes it; (b) at least half of the page's sentences are
  printed by tracked code, or the page is mostly table rows. (a) gave 15 candidates: 9 written by a script, and 6 a
  person's pages that use such words in prose or describe produced material. Reading the heads of 12 pages whose names
  look written (`summary.md`, `price.md`, `REPORT.md`, `enumeration.md`, …) showed two forms (a) had missed, 12 pages:
  the adjudicator's summary page under another name, and earlier vintages of the cluster and family pages, which state
  no generator. (b) flagged 21 pages, the same 21. They are: four copies of the corpus characterization page and eight of the adjudicator's summary
  page (`ch22_directive_fix/`, `ch22_directive_split/`, before and after, two lanes); three cluster pages and three
  family pages (`stimuli/sv/cluster_rejects_valid.py --summary`, `classify_rejects_valid_families.py --out-md`), with
  `corpus_grad_all/vhdl_fail_clusters.md` (120 KB); `corpus_key_audit/provenance.md`; and
  `v2005_punctuation_adjudication/adjudication.md`. The other 179 are a person's pages: READMEs (64), step results (34),
  design pre-registrations, source audits, analyses.
- ⛔ **A row of `-0046` was wrong, and step 3 found it.** `v2005_punctuation_adjudication/adjudication.md` opens with
  "DERIVED — do not edit by hand. Regenerate with `python3 stimuli/sv/v2005_punctuation_adjudication.py --write`", and
  that script writes `adjudication.tsv` beside it (`tsv_path.write_text(tsv)`, line 366). `-0046` had kept that table as
  "a table a person wrote". Why: my reader printed the first three lines naming a file, and for the name
  `adjudication.tsv` those were three other bundles' files; I then looked for a script in the bundle's own directory
  only. Corrected: the row is removed and the table declared a saved output. **Every kept row was then re-checked**
  (`recheck_kept.py`: any tracked code that names the file's directory and its name and writes within six lines): 17 of
  164 rows come up, 16 are a reader, a copy under a scratch directory or another file of the same name (each read),
  and one is this table. The reader now prints twelve naming lines. `cert_union_adjudication/probe_matrix.tsv`, the
  other table kept as a person's, has no writer.
- [x] **REPRODUCE / ISSUE** — at `2e2edd538`. (i) `python3 scripts/tracked_inventory.py`: `unread=204`, 200 of them bundle
  pages. (ii) the wrong row, above. (iii) with a line for `adjudication.tsv` in the working tree's
  `docs/tasks/artifacts/.gitignore` and its row removed, `python3 -B scripts/check_generated_artifacts.py --self-test` read
  `pass=110 fail=3`: "an index equal to HEAD is refused …: HAND_KEPT.tsv says a person keeps it, and it is a saved output
  its bundle declares". (iv) with `corpus_key_audit/provenance.md` moved aside and out of the index, every doctrine:
  `PASS=53 FAIL=2`: `SV-CORPUS-DENOMINATOR`, "the bar's trust-bound artifact is missing" (and `TASK-ACCEPTANCE`, this
  checklist not yet written), while a later doctrine wrote the page back, byte-equal.
- [x] **ROOT CAUSE (WHY + WHERE)** — (i) as `-0035`. (iii) `check_generated_artifacts.py` `read_bundle_declaration` read the
  saved outputs' declaration from the WORKING TREE and the rows from the INDEX; the self-test's alternate index is
  `HEAD`'s tree, so a commit that moves a file from kept to saved output met its new line beside `HEAD`'s old row. (iv)
  `check_sv_corpus_denominator.sh` existence-checked the page and breached on its absence, while its four other
  published files follow `absent_verdict` (compare, breach if the index tracks it, write if it does not); and it runs
  before `CORPUS-KEY-INTEGRITY`, whose tier A4 writes an absent page (`publish_absent`). The release ceremony also
  writes that page (`svpp_release_ceremony.sh:407`).
- [x] **FIX** — `docs/tasks/artifacts/.gitignore`: 22 lines (the 21 pages and the table), each under its writer; `git rm
  --cached` on the 22 (230,379 bytes); the wrong row removed. `check_generated_artifacts.py`: `read_bundle_declaration`
  reads the index's copy (the working tree's only where the index has none); `PAGE_STATEMENT`: a Markdown page whose
  first 14 lines say "Generated by `…`", "DERIVED … do not edit" or "DERIVED. Re-run", or "Input: … generator: `…`" is
  refused, anywhere in the repository. `tracked_inventory.py`: the rule `bundle-page-unread` (unread) is `bundle-page`
  (authored), with what was read. `check_sv_corpus_denominator.sh`: the trust-bound page follows `absent_verdict`; an
  absent, untracked one is written by its census tool (0.13 s) and named in the OK line. Floor 115.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6161 authored=2429 input=3677 generated=7 mixed=44 unread=4
  unclassified=0` (`bundle-page` 179; the 4 unread are `read-needed`, step (4)). `GENERATED-ARTIFACTS-SELF-TEST: pass=115
  fail=0` (106 before): three pages that describe produced material are authored; four that state a generator are
  outputs; a file its STAGED ignore line declares, added by force, is refused as "a saved output its bundle declares";
  a kept file becomes a saved output in one commit (its line in, its row and its tracking out): accepted. The
  statement, measured before it was added: 10 of the 21 pages carry one, 0 of the 179 kept pages, 0 of every tracked
  page outside the bundles. Twenty-four mutants each fail a self-test (three new: the declaration read from the working
  tree; a stated generator taken; a page that describes produced material refused). The denominator: page present,
  `OK (… trust bound: …/provenance.md)`; absent and untracked, `OK (… WRITTEN, were absent local outputs and are not
  compared: provenance.md (the trust bound, by its census) …)`, the page back with its digest (`ddeccc6cdeed3208`);
  absent under an index that tracks it (`HEAD`'s tree, `GIT_INDEX_FILE` for that one command): `1 breach(es): ✗ … is
  TRACKED and absent from the tree: a broken checkout, not a local output`, rc 1, nothing written.
  `python3 scripts/inspect_unpublished_history.py` with today's declarations: `commits=165 … of_which_after_enforcement=0
  … OK`.
- [x] **NO REGRESSION** — every doctrine with the 22 out of the index, on disk and moved aside: the lines below this
  checklist. `TRACKED-INVENTORY-SELF-TEST: pass=90 fail=0`; `sv-ceremony-instruments: OK (twenty-one self-tests …)`;
  `--all-tracked`: 7, the inventory's number. No file under `rust/src`, `grammars/` or the generator.
- **Stated, not hidden.** A generator that states nothing in its page and that no script names is seen by neither
  test's first half; the second half (who prints its sentences) covered the 200 pages today, not tomorrow's: the hook
  asks a new page only for a statement. The 179 pages were not read line by line. `v2005_punctuation_adjudication.py`
  itself no longer runs: its default mode and its self-test refuse ("17 witness row(s) name a rule the census no longer
  derives"), since the over-acceptances it adjudicated were fixed; logged with `DOCTRINE-GAP-OWNERSHIP.26`, which owns
  probes nothing runs.
- [x] **LOCKSTEP** — `docs/tasks/artifacts/README.md` (a page can be a saved output; the staged copy is read),
  `DOCTRINE_ENFORCEMENT.md` (two rows) and the book's derived doctrine block, the book's section on what Git holds (the
  pages; 1,340 out; 163 rows; 4 unread of 6,161), `docs/tasks/DOCTRINE-GAP-OWNERSHIP.md` (`.26`), this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, the inventory, one doctrine's arm, one gate's floor, two declarations.
  No engine byte, no grammar byte, no parser byte.
- **Steps 1 to 3 of `-0039` are done.** Next, step 4: steps (4) and (5) of `-0028` (the 655 test texts in bundles, the
  4 `read-needed` files, the legacy test directories); then slice (j) before any push; then items 4 to 9 and
  `REPO-HYGIENE.4`.

Measured 2026-11-19 on this slice's staged change. The 22 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 22
moved aside: `DOCTRINES rc=0 PASS=55 FAIL=0`; `corpus_key_audit/provenance.md` was written back by `SV-CORPUS-DENOMINATOR`
during that run; `RESTORED, digests equal: 22 of 22`.

###### Acceptance Checklist (enforced) — `.3`, step 4 of `-0039` (steps (4) and (5) of `-0028`, but for the legacy test directories): the 655 test texts and the 4 `read-needed` files; the inventory leaves NO file unread (`PGEN-REPO-HYGIENE-0052`)

- **The 655 test texts of the bundles** (`.sv` 549, `.ebnf` 72, `.v` 9, `.pattern` 8, `.rgx` 8, `.rx` 8, `.fragment` 1, in 59
  directories), read for a WRITER, by three scans (`rust/target/hygiene3/hand_kept/texts_scan.py` and two inline ones).
  The first, any writing line that names a text or its directory, flagged 24 directories, every line a READ (a probe
  that parses the text and redirects its own output) or a write into scratch. The second, a write whose TARGET names
  a tracked text outside scratch, found none, and was wrong to: it treated every shell variable as scratch. The third,
  the scripts beside tracked texts with a non-scratch write on a line that names a text suffix (21 scripts, each line
  read), found the one writer: `batch1_preflight/preflight_store_counters.sh:92`, `src="$OUTDIR/$nm.pattern"` then
  `printf '%s' "$pat" > "$src"`, with `OUTDIR` the bundle's own `dumps/` and the eight patterns constants of the
  script. Its eight `.pattern` files are saved outputs, like the eight outcome dumps beside them that `-0036` took.
  The other 647 are inputs: reproducers, probe grammars, the svpp bank's 229 cases, witnesses, bench patterns. Two
  directories hold texts DERIVED once from vendored corpus files, with no tracked writer, and stay inputs:
  `ch22_directive_split/strip_probe/` (ten corpus files with their directive lines blanked) and
  `geomean_reprofile/exemplar_inputs/` (the eight exemplar patterns).
- **The 4 `read-needed` files.**
  - `parser_libs/sv_2017_std/package/std.facts.json` and its `sv_2023` twin (byte-equal, 752 bytes, one commit,
    2026-05-25): the facts of the std package (mailbox, process, semaphore as built-in classes), a data slice a person
    wrote; `rust/src/families/systemverilog/mod.rs` embeds them (`include_str!`). No tracked script writes one. Class
    `input`, rule `build-input`.
  - `json_corpus_bundle/results/json_corpus_results.tsv` (318 rows): the inventory had said "no producer in any tracked
    script". There is one: `json_corpus_bundle/scripts/run_json_corpus.sh --tsv OUT` (`printf '%s' "$rows" > "$TSV"`, line
    70), and the bundle's own README gives the command with this path. Generated: declared in the hook's
    `OUTPUT_PATTERNS` and the root `.gitignore`, tracking removed. No code reads it.
  - `rust/.last_sync_timestamp` (0 bytes, one commit, 2025-09-26): a stamp file whose modification time an old sync
    step compared. `grep -c last_sync rust/Makefile`: 0; no script names it. Deleted from Git and from the tree.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py` at `df02a1c18`: `unread=4` (`read-needed`), and 2,374
  `test-text` inputs classed by suffix, 655 of them in bundles and never read for a writer.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0035` for the eight pattern files; for the JSON table, `EXTERNAL-CORPUS.2`
  (2026-06-08) committed the runner's table beside its dated analysis; the stamp was left by a mechanism the Makefile
  no longer has.
- [x] **FIX** — `docs/tasks/artifacts/.gitignore`: 8 lines under their writer; `check_generated_artifacts.py`
  `OUTPUT_PATTERNS`: the JSON table; root `.gitignore`: the same path; `git rm --cached` on the 9; `git rm` on the stamp.
  `tracked_inventory.py`: `PRODUCERS` names the runner; the rule `read-needed` is gone; `build-input` (input) classes
  `parser_libs/*`; three self-test cases.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6151 authored=2429 input=3671 generated=7 mixed=44 unread=0
  unclassified=0`: **every tracked file is in a class by a rule that states its evidence.** `git check-ignore`: the 9
  ignored, on disk. `TRACKED-INVENTORY-SELF-TEST: pass=93 fail=0` (90 before); `GENERATED-ARTIFACTS-SELF-TEST: pass=115
  fail=0`; the hook on the staged change: `OK`.
- [x] **NO REGRESSION** — every doctrine with the 9 out of the index, on disk and moved aside: the lines below this
  checklist; none was written back. `--all-tracked`: 7, the inventory's number. No file under `rust/src`, `grammars/`
  or the generator; the two facts bundles the build embeds are untouched.
- **Stated, not hidden.** The texts were read for a writer, not for what they say: a text that no script writes is
  kept as an input whatever it holds. A script that writes a text through a path the third scan cannot follow (a
  directory handed in as an argument) is not seen. The legacy test directories of step (5) are not in this slice.
  `rust/docs/TECHNICAL_ARCHITECTURE.md` and `rust/docs/TEST_AUTOMATION.md` still describe the retired stamp and its
  sync step: `REPO-HYGIENE.5`, opened below.
- [x] **LOCKSTEP** — the JSON parser book (the table is a local output; the command), `json_corpus_bundle/README.md`, the
  main book's section on what Git holds (no file unread; the JSON table; the texts; 1,348 out), `DOCTRINE_ENFORCEMENT.md`
  and the book's derived doctrine block, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook's declared outputs, the inventory, two ignore files. No engine byte, no
  grammar byte, no parser byte.
- **Next.** The legacy test directories of step (5); then slice (j) before any push; then items 4 to 9 of this leaf,
  `REPO-HYGIENE.4` and `.5`.

Measured 2026-11-19 on this slice's staged change. The 9 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 9
moved aside (run on the staged code and declarations, before the documents were staged): `DOCTRINES rc=0 PASS=55
FAIL=0`; `RESTORED, digests equal: 9 of 9`.

###### Acceptance Checklist (enforced) — `.3`, step (5) of `-0028`: the legacy test directories and the 1,719 test texts outside the bundles; 48 parsers the retired Perl generators wrote had been classed as authored code (`PGEN-REPO-HYGIENE-0053`)

- **A sentence of `-0052` went further than its reading, corrected here.** `unread=0` counts the files no rule had set
  aside as "to be read". It did not mean each file had been read for a writer: the rule `test-text` classed 2,366
  files by their extension, and `-0052` searched the 655 inside the bundles only; the rule `code` classes by suffix and
  path. The book and `CHANGES` said "by a rule that says what was read". This slice reads the other 1,719 texts, and
  reads the code class for one thing (below); the book now says which.
- **The 1,719 texts outside the bundles**, in 25 directories: the reproducer bank `stimuli/sv/adjudication_repros` 995,
  `rule_fire_probes` 5, four corpus directories under `rust/test_data/grammar_quality` 646, `rust/test_data/ebnf_frontend` 5,
  `rust/perf` 2, `specs` 1, and the Perl prototype's `tests/` 54, `test/` 7, `test_includes/` 4. Read three ways
  (`rust/target/hygiene3/hand_kept/texts_writers.py`): every tracked code file (1,050, the bundles' scripts among them)
  for a line that names a directory, a parent of it or one of its files, and writes; each text's first 14 lines for a
  generator's statement (8 found: 4 are prose in reproducers, 1 a JSON key, 3 real); and every use of a variable that
  holds such a directory.
  - **The reproducer bank has one writer, and it wrote once.** `stimuli/sv/v2005_punctuation_adjudication.py --emit-repros`
    (`emit_repros`, lines 260 to 329) wrote 17 `accepts_invalid_v2005_punct_<rule>.sv` and 3 `control_v2005_punct_*.sv` on
    2026-08-25 (`264927d42`, their only commit). It writes an `accepts_invalid` file for a row it CONFIRMS as an
    over-acceptance; the seventeen were fixed, the manifest reads them `REJECT invalid`, and the script now refuses
    before any row (`DOCTRINE-GAP-OWNERSHIP.26`). Their comments hold a count measured that day
    (`leg3_committed=…`). No command writes them again: they are the bank's inputs, read by
    `run_adjudication_repros.py` at every release. The three controls would be written again by a repaired script;
    `.26` now carries the decision that the mode is retired with the repair. The other 975 have no writer.
  - **The corpus directories, the encoding fixtures, the probes, the bench patterns**: no line of tracked code writes
    into one; `rust/perf/patterns.tsv` is the vendored frozen corpus its `VENDORED.md` names.
- **The Perl prototype's tree** (`tests/`, `test/`, `test_includes/`, `legacy/`, `specs/`: 145 tracked files). No live code
  reads a path of it: `git grep -l -I -E '(bootstrap_tests|tests/(artifacts|experimental|grammars|inputs?|specs|performance)/|test_includes|test/(grammars|inputs)/|legacy/tools|specs/ebnf\.spec|tests/(run_tests|generate_)|ebnf_to_json|ast_transform\.pl)'`
  over every tracked file outside those directories and outside the documents prints 17 files; read, each names
  `ebnf_to_json.pl` (a tool that is not in the tree) in a comment, a usage text or a check that live files do not call
  it, or matches `generate_` by accident; none names a path of the tree.
  - **48 generated parsers, classed `authored code` by their suffix.** 17 under `tests/artifacts/` (12 modules, 5 drivers)
    carry the placeholder comment of the template `legacy/tools/ast_transform.pl` filled, on line 1 or 6; 31 under
    `tests/experimental/` open with `package yapg::GeneratedParser;`. Neither emitter is in the tree (`git grep -l yapg`
    outside the 31: none; the placeholder text outside the 17: none). Over all 6,151 tracked files the two lines match
    exactly these 48.
  - **7 generated texts.** `tests/final_test.txt` opens with the banner five tracked input generators print;
    `tests/generated_input.txt` is the `-o` file of the command `tests/TEST_GUIDE.md` gives, with the generator's `---`
    separator; `tests/complex_test.txt` and `tests/hierarchical_test.txt` hold the generators' identifier list and random
    strings; `tests/inputs/generated_test_inputs.txt` and `final_test_inputs.txt` open with `# Generated with seed:` (no
    tracked tool prints that line); `test/grammars/advanced_return_annotations_test.json` names its generator,
    `ebnf_to_json.pl`, and the time of its run.
  - **2 empty files** under `tests/experimental/` (`bootstrap_return_annotation_parser_new.pl`, `ebnf_parser_fixed.pl`; 0
    bytes, one commit each): deleted.
  - **Kept as inputs or code, with the evidence that is missing.** `tests/quoted_test.txt`, `safe_test.txt` and
    `simple_test.txt` use the generators' words, and "test string" is in none of the generators: no writer shown.
    The grammars, the `.spec` files and the hand-written tests stay.
- **The code class, read for one thing.** The first 12 lines of its 1,081 files for a generator's words: 55 lines.
  48 are the parsers above; 4 are grammars (the three extracts `-0025` read and kept as snapshots maintained by
  hand, and a hand-written wrapper whose comment names a generated grammar); 3 are not statements (two module comments about a gate for auto-generated annotations, one probe's comment). A generated code
  file that does not say so in its first lines is not seen by this reading. `test_parsers/json_test/src/lib.rs` (one
  commit, 2025-08-30) has the shape of an early generator's output and no line that says so: no evidence, kept.
- [x] **REPRODUCE / ISSUE** — at `4ec0a7080`: `git ls-files tests/artifacts tests/experimental` holds the 48, and
  `python3 scripts/tracked_inventory.py --list code` lists each as `authored code`; `--list test-text` lists the 7 texts as
  inputs.
- [x] **ROOT CAUSE (WHY + WHERE)** — `scripts/tracked_inventory.py` `RULES`: `code` matches `*.pl` and `*.pm`, `test-text` matches
  `tests/*.txt` and `test/*.json`; the hook's header rule reads comment lines that say "generated by", and a package
  line or a placeholder comment is neither. The files were committed with the prototype on 2025-08-30.
- [x] **FIX** — `check_generated_artifacts.py`: `LEGACY_PARSER_LINE` (the two generator lines, in a file's first 8 lines,
  under any name) and seven declared paths with their evidence. `tracked_inventory.py`: five producer lines; the
  `test-text` rule states what was searched; five self-test cases. Root `.gitignore`: 55 lines, one per file, under
  their generator. `git rm --cached` on the 55, `git rm` on the 2 empty files.
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6094 authored=2379 input=3664 generated=7 mixed=44 unread=0
  unclassified=0` (`code` 1,031); `--all-tracked`: 7, the inventory's number; `git check-ignore`: 55 of 55 ignored, on disk.
  `GENERATED-ARTIFACTS-SELF-TEST: pass=127 fail=0` (115 before); `TRACKED-INVENTORY-SELF-TEST: pass=98 fail=0` (93); the
  gate's floors raised to both.
- [x] **NO REGRESSION** — the 55 working copies are byte-identical to the blobs of `4ec0a7080` (`git hash-object` against
  `git rev-parse HEAD:<path>`: 55 of 55), so each is also in the history. No staged path under `rust/src`, `grammars`,
  `rust/build.rs` or `rust/generated` (`git diff --cached --name-only`: 0). Every doctrine with the 55 out of the index,
  on disk and moved aside: the lines below this checklist; none was written back.
- **Stated, not hidden.** Three hand-written tests of the prototype load one of the 48 (`tests/artifacts/simple_lr_test.pl`,
  `tests/experimental/final_test.pl`, `ultimate_dot_notation_test.pl`); on a fresh clone they have no parser, and no
  command can write it. They ran from no gate before this slice either: the prototype's library (`perl/`) is not
  tracked, and a fourth test requires a parser that is not tracked. `tests/README.md` now says what the directory is.
  Whether the prototype's tree stays in the repository at all is `REPO-HYGIENE.5`, widened below.
- [x] **LOCKSTEP** — `tests/README.md` (a status note), the book (what Git holds: the correction, the legacy parsers,
  the counts), `DOCTRINE_ENFORCEMENT.md` and the book's derived doctrine block, `DOCTRINE-GAP-OWNERSHIP.26` (the emit
  mode), this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook, the inventory, one ignore file, one README. No engine byte, no
  grammar byte, no parser byte.
- **Next.** Steps (1) to (5) of `-0028` are done. Slice (j) before any push; then items 4 to 9 of this leaf,
  `REPO-HYGIENE.4` and `.5`.

Measured 2026-11-19 on this slice's staged change. The 55 on disk, untracked: `DOCTRINES rc=0 PASS=55 FAIL=0`. The 55
moved aside (run on the staged code and ignore lines, before the documents were staged): `DOCTRINES rc=0 PASS=55
FAIL=0`; `RESTORED, digests equal: 55 of 55`.

###### Acceptance Checklist (enforced) — `.3`, slice (j): the SystemVerilog external-corpus conformance gate on a checkout without the release host's local outputs (`PGEN-REPO-HYGIENE-0054`)

- **What (j) said.** `rust/scripts/sv_external_corpus_conformance_gate.sh`, which the SystemVerilog family-status gate and the
  `sota-exit-gate` workflow run, required the two answer-key manifests (`require_file`, exit 2) and copied the
  store-gate memo (`cp`). Both are local outputs since `-0023`. It was "measured with the next full mirror".
- **It was measured now instead**, in two real runs of the gate, each about two minutes under the memory guard: on
  the live tree, and in a copy of the tree that holds tracked files only (`git checkout-index --prefix`, 6,070 files,
  the corpus submodules copied in, the release probe copied in: what a clone or the push mirror's export holds).
  The copy found two defects the reading of the script had not.
- **Five defects, each fixed.**
  1. *The key.* Absent manifests: exit 2 before any measurement. Now: both there, the comparison is evaluated;
     neither there and neither in the index, it is NOT EVALUATED, the fresh run is asserted alone, `no_regression`
     is null, the regression fields are withheld and the exit code is 0; one of two, an empty one, or an absent one
     the index holds: exit 2.
  2. *The memo.* Absent: an empty memo, said in the summary.
  3. *The lanes' parameters.* The gate ran `run_external_corpus.sh sv` with no argument. The runner adopts an omitted
     parameter from the lane report it replaces; without that report (a local output) it uses its defaults: a 20 s
     timeout and the DEBUG probe, not the release probe the gate had just proved. The gate now passes `60 8 0` and
     its own probe, the values the release ceremony passes; a self-test arm holds the two scripts to one another.
  4. *The verilog_2005 lane's file list* (found by the copy: `lane list not found: … (run the adjudicator first)`,
     exit 4). The runner reads `v2005_lane_files.tsv` from the canonical directory, and the adjudicator derives it
     from the sv lane: a local output. Absent, the gate now adjudicates its sv lane once, places the derived list
     where the runner reads it, and removes it on every way out (one `trap`). There, nothing changes.
  5. *The declared reading's counts* (found by the copy's summary). Without the pipeline's re-adjudication table
     (a local output) the reader of record says the declared reading is not evaluated, and still prints the sv_2017
     lane's permanent and burnable counts as 0: the summary's totals read 33 and 14, the verilog_2005 lane's alone,
     where the live tree reads 717 and 1,137. The summary now withholds every count that reading produces.
- [x] **REPRODUCE / ISSUE** — at `7bc5fcc6e`, the gate in the tracked-files-only copy: defect 1 by the script's own line 42
  (`require_file "$TRACKED_MANIFEST"`); with 1 to 3 fixed, `RUN B … rc=1`, `error: stage 'corpus_sv2005' failed`, `lane list
  not found`; with 4 fixed, `rc=0` and `burnable_no_verdict` 14 against the live tree's 1137.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git ls-files stimuli/sv/characterization` prints one file, `refuted_dispositions.tsv`:
  every other file of that directory (884 on the release host) is a local output, and the gate, the runner
  (`LANE_LIST="$ROOT_EARLY/stimuli/sv/characterization/v2005_lane_files.tsv"`, `DEFAULT_TIMEOUT=20`,
  `DEFAULT_PROBE_REL="rust/target/debug/parseability_probe"`) and the reader of record (`DEFAULT_READJUDICATION`) each read
  one of them as if a checkout always had it. `-0023` untracked them and listed this gate as owed.
- [x] **FIX** — the gate: `key_state`, the memo's two states, `LANE_TIMEOUT_S`/`LANE_JOBS`/`LANE_MAX_FILES` and
  `PGEN_PARSE_PROBE_BIN`, the lane list's bootstrap and its `trap`, the summary's withheld fields (`version` 2, with
  `key_state`, `comparison`, `declared_reading`, `memo`, `verilog_2005_lane_list`, `lane_parameters`), and `--self-test`. No
  byte of the runner, the adjudicator or the reader of record: each keys a reading.
- [x] **ADDRESSED (verified)** — on the final bytes of the gate (`05a474e9d443`), 2026-11-19:
  - the copy: `RUN B (tracked-files-only export): rc=0`, 121 s; `key_state: absent`, `comparison: NOT EVALUATED: …`,
    `no_regression: NOT EVALUATED`, `declared_reading: NOT EVALUATED — no pipeline re-adjudication table`,
    `burnable_no_verdict: NOT EVALUATED`, `verilog_2005_lane_list: derived from this run's sv lane, placed for the runner
    and removed after`; the copy's canonical directory afterwards holds `refuted_dispositions.tsv` alone;
  - the live tree: `RUN A (live tree): rc=0`, 193 s; `key_state: present`, `no_regression: true`, `regressions_total: 0`,
    717 permanent, 1137 burnable, `full_pass: false` as before.
- [x] **NO REGRESSION** — the two runs' fresh manifests are byte-identical, lane by lane (`fresh_manifest_sha256`
  `28e6ea9f…` and `fresh_manifest_v2005_sha256` `e6eef5b4…` in both), and the first equals the last release chain's
  manifest on the live tree (`tracked_manifest_sha256` `28e6ea9f…`): a clone measures what the release host measures,
  with an empty memo and a derived lane list (its digest equals the last chain's list, `397f3048…`). The gate's
  self-test: `SV-EXTERNAL-CORPUS-CONFORMANCE-GATE-SELF-TEST: pass=21 fail=0` under bash 5.3 and under the system's bash
  3.2 (`bash -n` under both); each arm runs the gate's own body as a child process on stubs, and the readers
  (`corpus_conformance_compare.py`, `local_output.py`) are the real ones. Twenty-three mutants of the gate, each
  applied in place and restored: `CONFORMANCE-GATE-MUTANTS: killed=23 of 23`. Every doctrine on the staged change:
  `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **Three faults of my own, each caught by the self-test or a mutant before commit.** (1) Arms called the gate's body
  inside `$( )`: bash clears `set -e` there and hands no EXIT trap, so a failed stage did not stop the gate and the arm
  that needs the stop was red on a gate that was right; arms now run the script as a child. (2) A `case` inside `$( )`
  read wrongly under bash 3.2. (3) A read of an absent summary ended the self-test without its verdict line. A second,
  explicit removal of the placed lane list survived its mutant and was deleted: the trap is the one removal.
- **What changes for a release, stated.** The release ceremony runs this gate on the LIVE tree in its mirror phase
  (`make -C rust sv_parser_family_status_gate`): there the key is present and the comparison is evaluated, as before.
  In the push mirror's export and in the hosted CI the comparison with the last release is not evaluated; before
  `-0023` it was, against the tracked manifests. On the release host a regression is still caught twice (this gate in
  the mirror phase, the re-key comparator after it); in CI it is not judged at all, and the summary says so.
- **Not measured here.** The hosted CI itself and the push mirror's own export (its build of the probe, a 7 GB
  runner): they run with the next push. The gate's summary shape changed (`version` 2); its one reader, the
  register's `pass_query` (`.full_pass == true`), reads a field that is unchanged.
- **Routed, with its reason.** The runner's fixed lane-list path is why the gate places a file in the canonical
  directory at all. The runner's bytes key the lane reports, so the path becomes an argument inside the next release
  chain: item 8 of `SV-CORPUS-GRAD.13c.2v.65`. ⚠️ *Corrected by `-0056`, below: the runner's bytes key no report; the
  claim was not checked. The runner takes the path since `-0056` and the gate places nothing.*
- [x] **LOCKSTEP** — the book (*what a reader of a missing file does*: the conformance gate on a fresh checkout),
  `DOCTRINE_ENFORCEMENT.md` and the book's derived doctrine block (twenty-two instruments), `SV-CORPUS-GRAD.13c.2v.65`
  item 8, this leaf (the (j) line above), `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one family gate script and the per-commit instruments gate. No engine byte, no grammar
  byte, no parser byte; no byte of a lane tool.
- **Next.** Items 4 to 9 of this leaf, `REPO-HYGIENE.4` and `.5`. Nothing is owed before a push but the full mirror
  itself.

###### Acceptance Checklist (enforced) — `.3`, slice (j), second pass: a claim of `-0054` was wrong; the lane runner takes the lane list's path; the gate writes nothing in the canonical directory; a mutation run overwrote four local release outputs, restored (`PGEN-REPO-HYGIENE-0056`)

- **The wrong claim, mine.** `-0054` says, in the gate's header, in its section above and in its commit message, that the
  lane runner cannot be edited outside a release chain "because its bytes key the lane reports". I had not checked.
  A lane report's identity rows name six things: the parse binary, the grammar, the grammar's raw AST, the generated
  parser, and the two dumps (`stimuli/sv/characterization/characterization.md`, lines 25 to 32). The runner is not one.
  What IS keyed on a tool's bytes, read from the code: the store-gate memo on `store_gate_explanations.py` and
  `adjudicate_dark_worklist.py` (`INSTRUMENT_FILES`), and three doctrines on their one instrument each
  (`corpus_parse_cost.py`, `corpus_verdict_coverage.py`, `rule_fire_partition.py`). Neither the runner, nor the
  adjudicator, nor `corpus_conformance_compare.py` is in any of them. The work-around `-0054` built on that claim
  (place the derived lane list in the canonical directory, remove it by a trap) was therefore not needed.
- **The fix it should have been.**
  - `stimuli/run_external_corpus.sh`: `PGEN_CORPUS_LANE_LIST`, the `sv2005` lane's file list read from a path handed in.
    Known to the environment guard. Two refusals (exit 6): for a family that collects its own files, where it would
    be ignored in silence; and without `PGEN_CORPUS_OUT_DIR`, because a canonical report is measured from the
    canonical list. A canonical run is unchanged.
  - The gate, on every run and every checkout: the sv lane, one adjudication to derive the list in the state
    directory, the sv2005 lane handed that path, the adjudication of both. No lane list is read from the canonical
    directory, nothing is placed there, the trap is gone.
- **A second write into the canonical directory, older than this leaf.** The gate left the adjudicator's five sv2023
  arguments to their defaults, which are canonical paths. On the release host each run of the gate adjudicated the
  canonical sv2023 dump against its own scratch sv lane and wrote `adjudication_manifest_sv2023.tsv` and its summary:
  their mtime read 19:11 after the run of 19:09. The bytes stayed the release record's (`b5c6488e…`, the last line of
  `svpp_release_readings.tsv`) because nothing had changed; in a release's mirror phase a candidate would have written
  its own. All seventeen paths the adjudicator takes are now named, in the state directory; an arm holds that.
- ⛔ **An incident of this slice: a mutant overwrote four local outputs of the last release chain.** One arm of the
  self-test called the real runner as a canonical `sv2005` run with a lane list handed in, to see it refuse. The
  mutant that removes that refusal then RAN the lane: at 19:34 it measured the one-row fixture and wrote
  `characterization_v2005.md`, `results_v2005.tsv` (1 line), `positions_v2005.tsv` (0 bytes) and `durations_v2005.tsv`
  under `stimuli/sv/characterization/`. Found by reading the mutant's own description three minutes later.
  - *Restored.* The report from two copies that agree (`rust/target/svpp_1025r/rederived_tracked/…` and a snapshot of
    03:45, digest `16ce5537…`); `results_v2005.tsv` (2,943 rows) and `positions_v2005.tsv` from snapshots whose digests
    equal the two output rows of that report (`0daaed18…`, `4ae6c7bd…`): byte-exact. `durations_v2005.tsv` from the
    gate's own measurement of 19:11 the same day: the timings of 2026-11-18 are lost. No tracked script reads that
    file (`git grep durations_v2005`: the runner alone, which writes it). The four damaged files are kept in
    `rust/target/hygiene3/hand_kept/j/damaged_1934/`.
  - *Made impossible.* The arm now hands a list that does not exist: past a broken refusal the runner stops at
    `lane list not found` (exit 4) before it writes; the other real-runner arm runs redirected and capped at one
    file. The mutant harness stamps the time and counts files under the canonical directory newer than the stamp:
    `0` on the full run of 27.
- [x] **REPRODUCE / ISSUE** — the claim: `grep -c "$(shasum -a 256 stimuli/run_external_corpus.sh | cut -c1-64)"
  stimuli/sv/characterization/characterization.md` prints 0. The sv2023 write: `ls -la` after Run A of 19:09,
  `adjudication_manifest_sv2023.tsv` 19:11. The incident: `results_v2005.tsv` 50 bytes at 19:34.
- [x] **ROOT CAUSE (WHY + WHERE)** — the claim: written from memory of a rule ("a tool's bytes may key a reading: check
  `INSTRUMENT_FILES` and the identity rows") without the check the rule asks for. `git log -S'PGEN_CORPUS_OUT_DIR'
  --format=%h -- rust/scripts/sv_external_corpus_conformance_gate.sh` shows the gate has redirected the runner's outputs
  since it was written, and never the adjudicator's sv2023 ones, which did not exist then. The incident: an arm that
  tests a refusal by attempting the refused act, with nothing behind the refusal.
- [x] **FIX** — the runner (26 lines added, 2 changed); the gate (the uniform flow, the adjudicator's seventeen paths,
  the two real-runner arms rebuilt); `--self-test` 23 arms; the floor in `SV-CEREMONY-INSTRUMENTS`.
- [x] **ADDRESSED (verified)** — on the final bytes (gate `821d1570394c`, runner `9aebb947b687`), 2026-11-19 19:39 to 19:45,
  each under the memory guard:
  - the live tree: `RUN A (live tree): rc=0`, 193 s; `no_regression: true`, 0 regressions; files under
    `stimuli/sv/characterization/` modified by the run: **0** (`find -newer` a stamp);
  - a tracked-files-only copy: `RUN B: rc=0`, 132 s; `comparison: NOT EVALUATED`; stages `corpus_sv`,
    `adjudicate_lane_list`, `corpus_sv2005`, `adjudicate`; the copy's canonical directory afterwards holds
    `refuted_dispositions.tsv` alone;
  - the runner, for real: a lane list with `sv`: exit 6; with `sv2005` and no redirection: exit 6; redirected with an
    absent list: exit 4 naming the handed path; a near-miss of the variable's name: exit 6.
- [x] **NO REGRESSION** — the two runs' fresh manifests are byte-identical lane by lane, and the first equals the
  last release chain's (`28e6ea9f…`, `e6eef5b4…`), as in `-0054`: the uniform flow measures the same thing. The three
  restored files carry the digests their report records. `SV-EXTERNAL-CORPUS-CONFORMANCE-GATE-SELF-TEST: pass=23
  fail=0` under bash 5.3 and 3.2; `CONFORMANCE-GATE-MUTANTS: killed=27 of 27` (24 on the gate, 3 on the runner), with
  0 canonical files touched. Every doctrine, run after the restoration and on the staged change:
  `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **Routed item withdrawn.** `SV-CORPUS-GRAD.13c.2v.65` item 8 (the runner's lane-list path) is done here. Its item 6
  gives the same unchecked reason for the adjudicator (the memo "keyed on the adjudicator's bytes"); the sentence
  is corrected there, with what the code keys.
- [x] **LOCKSTEP** — the book (the conformance check on a fresh checkout: the list is always derived and handed over;
  the incident, in one sentence), `DOCTRINE_ENFORCEMENT.md` and the book's derived doctrine block, the book's *Gate Flow*
  (the runner's third variable), `SV-CORPUS-GRAD.13c.2v.65` items 6 and 8, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one family gate and the corpus lane runner. No engine byte, no grammar byte, no parser
  byte.
- **Next.** Items 5, 7, 8, 9 of this leaf, `REPO-HYGIENE.4` and `.5`.

###### Acceptance Checklist (enforced) — `.3` item 5, first part: the instructions that said to commit a regenerated output, and the sentences that called a local output tracked (`PGEN-REPO-HYGIENE-0057`)

- **Two censuses** (`rust/target/hygiene3/hand_kept/item5_census.py`, `item5_tracked.py`) over the live documents, the
  decision records, the contracts, the books' sources and every live script: a line that pairs committing or staging
  with a regenerated output, and a line that calls tracked or committed one of the files that are local outputs
  today, by name. 13 lines of the first kind in the bootstrap files and `COMMIT.md`: each states the rule. 43 lines of
  the second kind in 23 files, each read; three more of the same sentence were found by reading around them.
- **One instruction that said to commit a render**, corrected: `docs/decisions/feedback_regex_book_live.md`, step 9
  ("Stage both source `.md` AND rendered `.html`"). The decision that the renders are tracked
  (`project_every_parser_per_parser_book.md`, two sentences) and its index line are marked superseded, with what
  replaces them.
- **Stale sentences corrected**, each checked against `git ls-files --error-unmatch <path>` (every file named is a
  local output; `refuted_dispositions.tsv`, which one sentence also calls tracked, IS tracked and stays as written):
  the doctrine registry and `DOCTRINE_ENFORCEMENT.md` (four phrases each: the key's census page, the VHDL report, the
  include context, the pipeline page, "the tracked census": five phrases each), `TOOLBOX.md` (the pipeline report),
  the wellformedness chapter (one dated entry), and comments or messages in eight scripts: the lane runner (3), `check_corpus_census.sh`,
  `check_pipeline_lane_currency.sh`, `check_sv_corpus_denominator.sh` (4 messages), `run_pipeline_lane.sh`,
  `pipeline_vs_raw.py`, `pipeline_readjudication.py`, and the adjudicator's `--store-gate-cache` help text.
- **Read and left**: three contract and ledger paragraphs that quote a past release's "`rule_costs.tsv` HEAD vs fresh"
  (a record of that release); lines where "committed" is the parse-cost metric of that name; variable names.
- [x] **REPRODUCE / ISSUE** — `python3 rust/target/hygiene3/hand_kept/item5_tracked.py --detail …`: `ITEM5-TRACKED: lines=43
  files=23` before the edits.
- [x] **ROOT CAUSE (WHY + WHERE)** — `git ls-files --error-unmatch stimuli/vhdl/characterization/characterization.md` (and
  the nine other paths the sentences name) fails: each file left Git in `-0006` to `-0033`, and those slices
  re-pointed the READERS of a tracked copy, not the sentences about it.
- [x] **FIX** — text only: comments, help text, four message strings, registry strings, documents. No statement of
  any script changed.
- [x] **ADDRESSED (verified)** — the same census after the edits and the re-derived doctrine block: `ITEM5-TRACKED: lines=17 files=11`,
  each remaining line read: variable and option names (the second part), the metric `committed`, three
  release-record paragraphs, the decision record's list of what was tracked on the day of the decision, and one
  true sentence (`refuted_dispositions.tsv` is tracked). 29 phrases corrected in 15 files.
- [x] **NO REGRESSION** — the three doctrines whose scripts were touched, run alone: `SV-CORPUS-DENOMINATOR rc=0`,
  `PIPELINE-LANE-CURRENCY: OK`, `corpus-census[vhdl]: OK`. The lane tools touched (the runner, the adjudicator) through
  the conformance gate on the live tree: `rc=0`, `no_regression: true`, the fresh manifests byte-identical to the last
  chain's (`28e6ea9f…`, `e6eef5b4…`), 0 canonical files modified. None of the nine scripts' digests is recorded in a
  canonical output (searched by digest before the edit); the two files whose bytes key the store-gate memo and the
  parse-cost instrument were not touched. Every doctrine: `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **The second part, measured and owed.** A wider census, any script line that says "tracked" beside an artifact
  word with no qualifier: **257 lines in 61 files**. Many are right (a register, a contract, a grammar is tracked);
  each needs its file named and looked up. With them go the NAMES: the register's `tracked_assertion_command`, the
  comparator's `--tracked` and `--assert-tracked`, the status block's "the register's tracked assertion". Two of the
  61 files key a reading by their bytes (`store_gate_explanations.py`, `corpus_parse_cost.py`): their lines wait for a
  release chain and a re-baseline; the rest do not.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` and the book's derived doctrine block, `TOOLBOX.md`, the wellformedness
  chapter, three decision records, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: comments, messages and documents. No engine byte, no grammar byte, no parser byte.

###### Acceptance Checklist (enforced) — `.3` item 5, second part, first step: the doctrine registry and table no longer call a local output tracked; the rest classified (`PGEN-REPO-HYGIENE-0060`)

- **The page the director reads first.** The book's doctrine chapter is derived from the registry in
  `scripts/check_doctrines.sh`; `DOCTRINE_ENFORCEMENT.md` is its hand-written twin. 30 phrases of the registry say
  "tracked" of something; each was read with the file it names looked up in the index. 13 named a file that is a
  local output today (the verdict-coverage tables, the rule-fire partition, the answer-key manifests, the VHDL lane's
  report and summary, the lane list, an identity carrier, a baseline) and are corrected, with their 13 twins in the
  table. 17 are true and stay (a tracked Makefile, the ratchet bounds, the two per-frame census files, the durations
  table, the inventory).
- **The rest of the second part, classified** (`rust/target/hygiene3/hand_kept/item5b.py`): 284 script lines say
  "tracked" beside an artifact word. By looking up the path on the line: 44 name a tracked file, 10 a local output,
  230 name no path and are read by hand. The 10: four are the registry lines above; four are the adjudicator's
  message "the tracked memo is not written", which its own self-test asserts word for word; one is its help text
  for `--report-sv2023`; one is `pipeline_vs_raw.py`'s first paragraph.
- **Decided: the word.** "Tracked" in these tools means "the copy at the canonical path, which a release chain
  wrote". The word becomes *canonical*. The names move together, in one slice, each with its old spelling accepted
  for one release: the comparator's `--tracked` and `--assert-tracked`, the register's `tracked_assertion_command`
  (a schema field the done-bar audit reads), the status block's "the register's tracked assertion" (a published
  block), the adjudicator's memo message and its test.
- [x] **REPRODUCE / ISSUE** — `python3 rust/target/hygiene3/hand_kept/item5b.py`: `ITEM5B: lines=284 NO-PATH=230 STALE=10
  TRUE=44`; the registry census: 30 phrases.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0057`: `git ls-files docs/tasks/artifacts/sv_corpus_grad/verdict_coverage` prints
  `permanent_deferral_ceilings.json` alone, `git ls-files stimuli/vhdl/characterization` nothing: the tables and
  reports the registry calls tracked left Git in `-0023` to `-0033`.
- [x] **FIX** — 13 phrases in the registry's strings, 13 in the table. No statement of the enforcer changed.
- [x] **ADDRESSED (verified)** — the registry census after the edit: 17 phrases, each true by lookup.
- [x] **NO REGRESSION** — `bash -n scripts/check_doctrines.sh`; the book's doctrine block re-derived from the registry and
  byte-identical to the block the page holds (`report_doctrines.sh --check` inside the doctrines); every doctrine:
  `DOCTRINES rc=0 PASS=55 FAIL=0`.
- [x] **LOCKSTEP** — the book's derived doctrine block, `DOCTRINE_ENFORCEMENT.md`, this leaf, `TASK_TREE`, `CHANGES`.
- [x] **NEUTRALITY TIER** — OPS: strings of the doctrine registry and a document. No engine byte, no grammar byte, no
  parser byte.

###### Acceptance Checklist (enforced) — `.3` item 5, second part, second step: the names say *canonical*; each earlier spelling is read for one release (`PGEN-REPO-HYGIENE-0061`)

- **What moved**, as `-0060` decided, in one slice.
  - *The comparator* (`stimuli/sv/corpus_conformance_compare.py`): the four options that name a manifest are
    `--canonical`, `--canonical-v2005`, `--assert-canonical`, `--assert-canonical-v2005`; its functions are
    `assert_canonical` and `assert_canonical_both`; a regression row holds `canonical` and `fresh`; the equality bit is
    `canonical_equals_fresh`; the assertion's `source` reads `canonical manifest(s)`.
  - *The conformance gate* (`rust/scripts/sv_external_corpus_conformance_gate.sh`): it calls the comparator by the new
    options; its summary holds `canonical_manifest_sha256` and `canonical_manifest_v2005_sha256`, and its `version` is
    3 (2 before: two keys renamed, one per lane renamed).
  - *The register* (`done_bar_family_register_v0.json`): the leg-3 surface's field is `canonical_assertion_command`.
  - *The done-bar audit and the status producer*: both read that field; the audit's sentences say "over the CANONICAL
    manifests" and "(canonical derivation)"; the producer's reason table matches them; the run the book's blocks come
    from is called *artifact-free* (it was *tracked-only*, and no longer is: it reads the canonical census and answer
    key, local outputs).
  - *The published blocks*: the leg table's third column is headed "Why, derived without this machine's gate
    artifacts" (it said "derived from the tracked tree"); SystemVerilog's block says "the register's canonical
    assertion" and prints the command by its new options; the nine blocks with no assertion name the field by its new
    name. Ten pages republished from the producer (2 lines each, SystemVerilog 3); the cross-family view is unchanged.
  - *The adjudicator* (`stimuli/sv/adjudicate_external_corpus.py`): `resolve_store_gate_cache` takes `canonical_cache`
    and `canonical_manifest` and says "the canonical memo is not written"; its test asserts those words and that the
    message does not say "tracked"; four help texts and five comments.
- **The earlier spellings, for one release.** The comparator takes each of the four old options as an alias of the new
  one, names it on stderr, and refuses a line that gives one option in both spellings (exit 2). The audit and the
  producer read `tracked_assertion_command` when `canonical_assertion_command` is absent. Their removal is routed:
  `SV-CORPUS-GRAD.13c.2v.66`, owed item 7 (the release after svpp `1.0.25`).
- **Found doing it, each closed here.**
  1. *An arm of mine that could not fail.* The comparator's parser takes no abbreviation since this slice
     (`allow_abbrev=False`): an abbreviated old option would be an earlier spelling that neither the note nor the
     clash check reads. My first arm probed `--assert-canon`, which is ambiguous between two options and is refused
     with or without the setting. A mutant survived it. The arm now probes `--assert-tracked-v` and `--canonical-v`,
     each the prefix of one option, with the spelled-out line as its control.
  2. *A register with two assertions was refused in the wrong words.* A surface declaring both spellings with
     different commands reached the producer as an audit sentence its reason table did not know ("Add the sentence
     to LEG_REASONS"). The check is now the fourth arm of the audit's register validation: exit 2, "Two assertions
     are not one: remove the earlier spelling", before any leg is read. The producer stops on an audit refusal.
  3. *A miscalibrated audit was reported with no words.* The producer prints the audit's stderr under "Its own
     words", and a MISCALIBRATED audit names its failed controls on stdout: the words were empty. One line added.
  4. *Three book pages said their block is "derived from the tracked tree alone".* The SystemVerilog, VHDL and regex
     status pages: their corpus counts (and SystemVerilog's leg 3) read canonical outputs since `-0023` to `-0026`.
     Each now names the canonical output its block reads and says that a checkout without it gets `NOT EVALUATED`.
     The main book's glossary defines *canonical output*; its closure chapter names the field and options by their
     new spellings, with the earlier ones.
- [x] **REPRODUCE / ISSUE** — `git ls-files --error-unmatch stimuli/sv/characterization/adjudication_manifest.tsv` fails
  (a local output since `-0023`), while `git grep -c 'tracked_assertion_command'` at `fea10c86f` named 17 live files
  and the published SystemVerilog block read "Derived by the register's tracked assertion (`… --assert-tracked …`)".
  `python3 rust/target/hygiene3/hand_kept/item5b.py` before this slice: `ITEM5B: lines=280 NO-PATH=230 STALE=9 TRUE=41`.
- [x] **ROOT CAUSE (WHY + WHERE)** — the names date from `DONE-BAR.3b` and `.3c` (2026-09-03 and 2026-10-08), when the
  manifests were in Git: `git log -S'tracked_assertion_command' --format='%h %ad' --date=short --reverse --
  scripts/audit_done_bar.sh | head -1`. `REPO-HYGIENE.3` removed the files' tracking (`-0023`) and re-pointed their
  readers; a name is not a reader, and no check reads a name against the index.
- [x] **FIX** — the seven files above; the two registers' descriptions; `scripts/check_doctrines.sh` and
  `DOCTRINE_ENFORCEMENT.md` (the status doctrine's "TRACKED-ONLY by construction", one phrase each); the audit's
  probe driver (two arms: `RED-1e` a surface with two assertion commands refuses, `CTRL-5` the earlier spelling alone
  is read and run; both on literal commands and an empty artifact root, so they reproduce on a fresh clone).
- [x] **ADDRESSED (verified)** — on the final bytes, 2026-11-19 20:57 to 21:01.
  - The comparator on the real manifests: `--assert-canonical … --assert-canonical-v2005 …` and the same line in the
    earlier spellings print byte-identical JSON (`cmp`), the second with two notes on stderr; both spellings of one
    option on a line: exit 2. HEAD's comparator prints the same assertion, but for the three `source` lines
    (`full_pass` false, rows 16,336, adjudicated 14,482, permanent 717, burnable 1,137, unexplained 0, bar 0).
  - The audit with the register spelled either way prints the same report (`cmp`), `ground-truth controls
    reproduced: 27` (25 before).
  - `report_family_status: OK (11 published blocks — the family pages and the cross-family view — equal a fresh
    derivation)`.
  - The conformance gate on the live tree, under the memory guard: `RUN A (live tree): rc=0`, 122 s, peak 3,787 MB;
    summary `version` 3, `no_regression` true, 0 regressions, `canonical_equals_fresh` true in both lanes, no key of
    the old names; files under `stimuli/sv/characterization/` modified by the run: 0 (`find -newer` a stamp).
  - `python3 rust/target/hygiene3/hand_kept/item5b.py`: `ITEM5B: lines=238 NO-PATH=196 STALE=5 TRUE=37`.
- [x] **NO REGRESSION** — the gate's fresh manifests are byte-identical to the canonical ones and to the last release
  chain's (`28e6ea9f…`, `e6eef5b4…`), as in `-0054` and `-0056`: the comparison measures the same thing under its new
  names. Self-tests on the final bytes: `corpus_conformance_compare: self-test OK`, 32 arms (26 before);
  `SV-EXTERNAL-CORPUS-CONFORMANCE-GATE-SELF-TEST: pass=23 fail=0` (two arms now also assert the summary's version, both
  lanes' equality bit and the absence of every old key); the adjudicator's `store-gate self-test: PASS (0 failing)`
  and its eleven other self-tests; `done-bar probes: 18/18 passed` (16 before). Twenty-one mutants of the renamed
  surfaces, each applied in place and restored by digest (`rust/target/hygiene3/hand_kept/mutants_names.py`):
  `NAMES-MUTANTS: killed=21 of 21` (eight on the comparator, four on the gate, five on the audit, three on the
  producer, one on the register). None of the seven edited files' digests is named by a canonical output (searched
  by digest before the first edit: 0 files each); the five files whose bytes key a reading were not touched. Every
  doctrine, on the staged change, after the local Knowledge Map was regenerated (two knowledge records changed, and
  the first run failed on the stale map alone): `DOCTRINES rc=0 PASS=55 FAIL=0`. The eleven books build and the docs
  gate passes (`make -C rust SHELL=/bin/bash mdbook_docs_gate`); the edited status pages render with no stray backtick.
- **Not touched, and why: five files whose bytes key a reading.** `store_gate_explanations.py` and
  `adjudicate_dark_worklist.py` (the store-gate memo's `INSTRUMENT_FILES`), `corpus_parse_cost.py` (the parse-cost
  baseline's instrument), `corpus_verdict_coverage.py` (the denominator doctrine re-runs it and compares its output
  with the canonical tables; one of its lines is printed into a page), `rule_fire_partition.py` (the partition
  doctrine's instrument). `-0057` named two of them. The census counts 26 lines in three of them (10, 13 and 3); each
  is read and, where it calls a canonical output tracked, corrected inside the next release chain:
  `SV-CORPUS-GRAD.13c.2v.65`, owed item 9.
- **The audit's probe driver has no runner.** `docs/tasks/artifacts/done_bar/run_done_bar_probes.sh` is run by hand
  (18 of 18 today). `DOCTRINE-GAP-OWNERSHIP.26` owns giving every such driver a runner. The audit's own controls,
  which run on every commit through the status doctrine, hold the reader of the two spellings (control `C8b`).
- [x] **LOCKSTEP** — the ten parser books' status pages (blocks republished; three pages' hand-written sentences), the
  main book (glossary: *canonical output*; the closure chapter; the derived doctrine chapter),
  `DOCTRINE_ENFORCEMENT.md`, two knowledge records (their commands and question keys; one dated paragraph),
  `SV-CORPUS-GRAD.13c.2v.65` item 9 and `.13c.2v.66` item 7, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: one family's corpus comparator, gate and adjudicator; the done-bar audit, register
  and status producer; documents. No engine byte, no grammar byte, no parser byte.
- **Next.** The rest of the second part: 196 script lines that say "tracked" and name no path, read by hand, and 5
  the census flags (3 are the registry's true phrases, 2 are comments); then items 7, 8, 9.

###### Acceptance Checklist (enforced) — `.3` item 5, second part, third step: the 196 lines read; 73 comments, help texts and messages corrected in 23 files (`PGEN-REPO-HYGIENE-0062`)

- **The reading.** Every script line the census of `-0060` counts was read with the file it speaks of looked up in the
  index (`git ls-files --error-unmatch`), twice: once on the list, once more on what was kept. Three classes.
  - *Corrected, 73 edits in 23 files*: the line calls a canonical output tracked. The lane reports, the answer-key
    manifests, the census tables and pages, the pipeline's context and re-adjudication tables, the parse-cost
    baseline and its family share, the rule-fire partition, the tree-switch movers table, the reproducibility
    baseline. Seven checks (`check_corpus_census.sh`, `check_corpus_key_integrity.sh`, `check_pipeline_lane_currency.sh`,
    `check_sv_corpus_denominator.sh`, `check_sv_rule_fire_partition.sh`, `check_identity_carriers.sh`,
    `check_parse_cost_ratchet.sh`), the ceremony's binaries script, the lane runner, four census tools, the three
    pipeline tools, two coverage tools, and five single lines; `TOOLBOX.md` (one phrase). Among them the
    messages a person reads: the runner's parameter-drift line and its banner in a non-canonical report, the
    binaries script's "(3) the canonical report … is ABSENT", the census tools' gate-mode verdicts, the ratchet's
    co-publication refusal. No statement of any script changed.
  - *Kept, 135 lines*: true as written. A file Git holds (a grammar, a script, the standards' text, a register, the
    durations table, a contract manifest); the index itself as the subject (the hook, the inventory, the cleanup,
    the push inspection, the CI mirror); a test of "tracked and absent", where the word is the index's answer; a
    dated account of a file that was tracked on that day.
  - *Left for a chain, 29 lines in four files whose bytes key a reading*: `corpus_parse_cost.py` 13,
    `store_gate_explanations.py` 10, `corpus_verdict_coverage.py` 2, `rust/Makefile` 4 (two of the four name a
    tracked file). `SV-CORPUS-GRAD.13c.2v.65`, owed item 9, which this slice corrects: the ratchet script and
    `TOOLBOX.md` are done here (their bytes key nothing), and `rust/Makefile` joins the list (the reproducibility
    check derives the emission recipe from it).
- [x] **REPRODUCE / ISSUE** — `python3 rust/target/hygiene3/hand_kept/item5b.py` after `-0061`: `ITEM5B: lines=238
  NO-PATH=196 STALE=5 TRUE=37`.
- [x] **ROOT CAUSE (WHY + WHERE)** — as `-0057` and `-0060`: the slices that took a file out of Git re-pointed its
  readers and not the sentences about it. Looked up per file, e.g. `git ls-files --error-unmatch
  rust/test_data/grammar_quality/generated_reproducibility_v0.json` fails (the baseline `emission_delta.py` called
  tracked), and `git ls-files docs/tasks/artifacts/sv_corpus_grad/lrm_keyword_enumeration` prints nothing (the census
  a tool compared "against the tracked copy").
- [x] **FIX** — `rust/target/hygiene3/hand_kept/item5b_lines.py`: 73 exact replacements, each with the number of times
  its old text had to be found, all counted before any file was written: `ITEM5B-LINES: files=23 edits=73`.
- [x] **ADDRESSED (verified)** — the census after: `ITEM5B: lines=167 NO-PATH=129 STALE=3 TRUE=35`. The 3 are the
  registry's true phrases of `-0060` (a path on a neighbouring line); of the other 164, 29 are in the four files
  left for a chain and 135 are kept.
- [x] **NO REGRESSION** — text only, and measured where a message moved. None of the edited scripts' digests is named
  by a canonical output (searched by digest before the edits: 0 files each). Syntax: `bash -n` and `py_compile` over
  the 22 scripts. Self-tests: `SV-CEREMONY-BINARIES-SELF-TEST: pass=9 fail=0`, `PIPELINE-CONTEXT-SELF-TEST: checks=44
  failed=0`, `TREE-SWITCH-MOVERS-SELF-TEST: pass=15 fail=0`, `EMISSION-DELTA-SELF-TEST: pass=34 fail=0`. The lane runner,
  through the conformance gate on the live tree under the memory guard: `RUN A (live tree): rc=0`, 152 s,
  `no_regression` true, 0 regressions, the fresh manifests byte-identical to the canonical ones (`28e6ea9f…`,
  `e6eef5b4…`), 0 canonical files modified; the scratch reports carry the banner's new words. Every doctrine on the
  staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **Found, not caused by this slice, closed in the next commit.** `python3 stimuli/sv/lrm_keyword_enumeration_census.py
  --self-test` prints `LRM-KEYWORD-ENUMERATION: self-test arms=17 failed=1`, and HEAD's copy of the file prints the same
  line. The failing arm is "red: nothing else moved — exactly six rows changed verdict". Measured: the arm removes
  the grammar's `kw_tri0` and `kw_tri1` branches by a pattern that matches four lines today (two in `net_type`, two
  in `default_nettype_value`), so twelve rows move to `MISSING`, six in each production. The instrument reads
  rightly; its control is out of date, and nothing runs this self-test (the release ceremony runs the census with
  `--write`). Owner: `DOCTRINE-GAP-OWNERSHIP.26`, first slice (the control repaired, the self-test given a runner).
- [x] **LOCKSTEP** — `TOOLBOX.md`, `SV-CORPUS-GRAD.13c.2v.65` item 9, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`. No
  book page: no sentence of a book quotes one of the 73.
- [x] **NEUTRALITY TIER** — OPS: comments, help texts and messages of checks and corpus tools. No engine byte, no
  grammar byte, no parser byte.
- **Item 5 is done but for the 29 lines routed to the chain.** Next: items 7, 8, 9.

###### Acceptance Checklist (enforced) — `.3` item 8: the built books are published by CI, as a Pages site, from source (`PGEN-REPO-HYGIENE-0063`)

- **What exists now.**
  - `scripts/build_books_site.py`: every `docs/<name>/book.toml` is a book (a derived roster, the platform book first);
    each is built by `mdbook build <book> --dest-dir <out>/<name>` and must leave an `index.html`; `<out>/index.html`
    lists the books by the title each declares. It writes `<out>` and nothing else, and replaces an existing `<out>`
    only when its own marker is there: a directory it did not write is refused, never removed.
  - `.github/workflows/books-site.yml`: on every push to `main` (and by hand), a `build` job installs the pinned
    `mdbook`, runs the builder and uploads `rust/target/books_site` as the Pages artifact; a `deploy` job publishes
    that artifact (`actions/upload-pages-artifact@v5`, `actions/deploy-pages@v5`: the releases pages of both were
    read on 2026-11-19). No step pushes anything: a `gh-pages` branch would put built files back into Git.
  - `scripts/check_flow_integrity.sh`, arm (13), on every commit: one `mdbook` version across the docs gate and the
    site; the site built by the builder into the directory the artifact uploads; the artifact-based deployment and
    no push; `pages` and `id-token` write permission on the deploy job alone; the builder's self-test.
  - `rust/scripts/ci_workflow_local_gate.sh`: the workflow is in the audited surface, and its build is a replay.
- **Owed at the first push that carries the workflow** (decided 2026-11-19, in this leaf's decisions): the
  repository's Pages source set to *GitHub Actions* (`gh api -X POST repos/{owner}/{repo}/pages -f build_type=workflow`,
  or Settings, Pages). Without it the deploy job fails on that push; the build job still passes. Then: the first
  hosted run is read, and the README, the contracts and the build-recipe pages name the site's address. No address
  is written anywhere before a deployment exists.
- [x] **REPRODUCE / ISSUE** — `git ls-files 'docs/*-html/*' | wc -l` prints 0 since `-0006`: no built book is in Git, and
  `ls .github/workflows` at `ee20a653f` shows no workflow that publishes one. A reader without `mdbook` had the
  Markdown source alone (this leaf's item 8, and the note under item 4).
- [x] **ROOT CAUSE (WHY + WHERE)** — by decision, not by defect: `-0006` removed the tracking of the ten render
  directories (`git rm -r --cached`, 523 files) and deferred their publication to this item. `git ls-files
  .github/workflows | wc -l` printed 16 before this slice, none naming `pages`.
- [x] **FIX** — the four files above, new or changed; the doctrine's description and table row; the book.
- [x] **ADDRESSED (verified)** — on this tree: `BOOKS-SITE: books=11 pages=239 out=rust/target/books_site`; the landing
  page lists 11 books and names the revision. In a tree that holds only what Git holds, through the CI mirror
  (`PGEN_CI_WORKFLOW_LOCAL_FILTER=books-site PGEN_CI_WORKFLOW_LOCAL_PREPARE=0 make -C rust SHELL=/bin/bash
  ci_workflow_local_gate_guarded`): `MIRROR-RC=0`, `all selected local workflow commands passed (1 replayed)`, and
  the replay's own last line is the same `BOOKS-SITE: books=11 pages=239 …` (66 s, the audits included).
  `flow-integrity: OK (… the books site built by scripts/build_books_site.py and deployed as a Pages artifact with
  mdBook 0.5.2 in 2 workflows)`. Not verified, and not verifiable before a push: the hosted run and the deployment.
- [x] **NO REGRESSION** — `BOOKS-SITE-SELF-TEST: pass=13 fail=0` (the build is a stub there: no `mdbook` needed; six
  of its arms are refusals or failures). Thirteen mutants, each applied in place and restored by digest
  (`rust/target/hygiene3/hand_kept/mutants_site.py`): `SITE-MUTANTS: killed=13 of 13`, each by the arm meant for it
  (another pin in either workflow, no pin, another builder, another uploaded directory, a branch push, write
  permission on contents, write permission outside the deploy job, a deploy job without its permission, and four
  faults in the builder). The builder writes into its `--dest-dir` and leaves each book's own render directory as
  it was; no file under `rust/src`, `grammars/` or the generator is in the commit, so every generated parser is
  byte-identical, and the eleven books build as before (`make -C rust SHELL=/bin/bash mdbook_docs_gate`). Every
  doctrine on the staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **Not done here, and why.** No `make` target for the site: `rust/Makefile` is an input of the emission recipe the
  reproducibility check derives, so an edit there rides an emission chain (`SV-CORPUS-GRAD.13c.2v.65`). The
  workflow and the mirror call the script directly, as the doctrine workflow does.
- [x] **LOCKSTEP** — the main book (*Parser Families*: one site for all eleven, with its status; *Operations and
  Governance* and *The Gate Flow*: the sixth automatic lane; the glossary: *books site*, *artifact-based Pages
  deployment*; the derived doctrine chapter), `DOCTRINE_ENFORCEMENT.md`, this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: a hosted workflow, its builder, one doctrine arm, the CI mirror's roster. No engine
  byte, no grammar byte, no parser byte.
- **Next.** Items 7 and 9; `.4` (`--locked`), `.5`.

###### `.3` item 7, first step: the policy repository's Knowledge Map bundle measured against this repository's cards; the port's slices decided (`PGEN-REPO-HYGIENE-0064`, text only)

- **What the bundle is there now** (read on 2026-11-19, read-only; its last commit `5604da958`, its core
  `knowledge-map/scripts/knowledge_map.pl`, 809 lines, sha256 `f87ff6434cb4…`). One Perl core with four commands behind
  three shell wrappers: `generate` writes a bounded root and topic shards instead of one map; `check` validates the
  cards, the root, the shards, their freshness and the parity of a query with and without its cache; `query` answers
  a question from the shards; `format` folds long metadata lines of a card. Its bounds, each an environment default:
  a card at most 512 lines, 32,768 bytes and 819 bytes per line; the root at most 512 lines and 131,072 bytes; at
  most 256 shards.
- **What is here.** `knowledge-map/scripts/gen_knowledge_map.sh` writes one local map: 2,037,862 bytes, 5,749 lines,
  for 362 facts and 2,533 question keys (`wc`, and the generator's own line on 2026-11-19). There is no query
  command: an agent greps a two-megabyte file.
- **The cost of the port, measured on this repository's 362 cards** (a script over `docs/knowledge/*.md` and
  `docs/decisions/*.md`, front matter with an `answers:` list): 0 over 512 lines, 0 over 32,768 bytes, **121 with a
  line over 819 bytes** (90 in `docs/knowledge`, 31 in `docs/decisions`; the longest line is 7,005 bytes, in the
  release history that was demoted word for word from the resume pointer). The bundle's `check` refuses each of them.
- **What its formatter covers.** `format` folds three front-matter keys (`evidence`, `reverify`, `answer`) of the cards
  under `docs/knowledge/` into folded scalars, and proves with its own parser that the three values did not change.
  It does not read `docs/decisions/`, a `title:` line, an item of `answers:`, or a body line. So the 121 are not
  one command away.
- **Decided** (mine to decide; the bar: it benefits PGEN and is signoff grade).
  - The bounds are adopted as they are. A cap is not raised to land content, and the bound is what makes a card
    readable in a query's answer.
  - The port is three slices, in this order, each with its own check.
    1. *The cards fit.* A reflow of the 121: a body paragraph is re-wrapped (in Markdown that changes no
       rendered word); a front-matter scalar is folded. The proof is not the formatter's alone: every field the
       PRESENT generator reads from a card is equal before and after, card by card, and the present map still
       counts 362 facts and 2,533 keys. A line with no fold point (a command, a path) is listed and wrapped by hand.
    2. *The core is copied in* (the four scripts, the bundle's pages, this repository's configuration): the root and
       the shards are local outputs under ignored paths, like the map today; the commit hook, the `KNOWLEDGE-MAP`
       doctrine, the hosted doctrine run and the three agent bootstraps call the new commands; the query cache lives
       under `rust/target/` (this repository keeps disposable data there, not under `.artifacts/`).
    3. *The old generator is retired*, and `TOOLBOX.md`, the bootstraps and the book say how a question is asked
       (`knowledge-map/scripts/query_knowledge_map.sh 'question words'`).
  - Nothing is copied before slice 1 is done: a core whose `check` refuses a third of the cards would turn the
    doctrine red on its first commit.
- **Scratch.** `rust/target/km_port/knowledge_map.pl` is a copy of the core for measurements. The policy repository
  stays read-only.

###### `.3` item 7, slice 1a: the five cards over the bound in their BODY are re-wrapped; a statement of `-0064` corrected (`PGEN-REPO-HYGIENE-0065`, text only)

- **Corrected: the proof `-0064` promised for slice 1 cannot be given for 116 of the 121 cards.** I wrote that after
  the reflow "every field the PRESENT generator reads from a card is equal before and after". I had not read the
  present generator before writing it. It is a line reader (`extract_one` in `knowledge-map/scripts/gen_knowledge_map.sh`:
  one awk pass, `key: value` on one line), so it does not read a folded scalar: a folded `evidence:` would be read
  as the two characters `>-`. Then measured where the long lines are: **116 cards have them in the front matter
  alone** (117 lines: `evidence` 84, `description` 29, `reverify` 4) and **5 in the body alone** (14 lines: 7 list
  items, 7 paragraphs). No card has both.
- **The slices as they stand.**
  - *1a, done here*: the 5 body cards.
  - *1b and 2, one commit*: the 116 front-matter folds land with the core that can read them. The proof takes both
    readers: what the present reader reads from each unfolded card equals what the new core reads from the folded
    one, field by field, over all 362 cards. `description` is a key neither reader reads; it is folded like the
    others, and its text is compared as text.
  - *3*, as written in `-0064`.
- **Done.** `rust/target/km_port/reflow_body.py`: a body line over 819 bytes is wrapped at single spaces to 110
  columns; a list item's continuation is indented under its text; a break is not placed inside an inline code span
  (a span is found as the standard defines it: a run of n backticks closed by the next run of exactly n) unless
  the span is longer than 400 characters; no continuation line begins with a token that starts a block. Front
  matter is not touched. Five cards, 14 lines: `docs/decisions/feedback_standing_evidence_reading_disciplines.md` (7),
  `docs/decisions/project_sv_release_history_demoted_from_layer_a_2026_11.md` (1, of 7,005 bytes),
  `docs/knowledge/a-check-no-gate-runs-is-decoration.md` (3), `…/a-delay-on-a-member-select-needs-parentheses.md` (2),
  `…/a-lexical-fact-lives-in-the-terminals-regex.md` (1).
- **Proved, per card, before the file was written.** The text with every run of white space made one space is
  equal before and after (no word changed, none moved). `pandoc -f gfm -t html` of the body is equal before and
  after, white space normalized (no element changed: the same lists, paragraphs and code spans). After the five
  were written: the present generator's map is byte-identical (`cmp`; 362 facts, 2,533 question keys), and the
  cards with a line over 819 bytes are 116 (121 before).

###### ⛔ `.3` item 7 WAITS FOR THE DIRECTOR: the canonical Knowledge Map core refuses this repository's cards on three counts, and one of them is its design (`PGEN-REPO-HYGIENE-0066`, text only)

- **Measured** by running a scratch copy of the core (`rust/target/km_port/knowledge_map.pl`, the file of `5604da958`) with
  `generate` over this repository's two fact directories, every output redirected under `rust/target/km_port/out/`
  (nothing written elsewhere; `git status` empty after). It refuses, with 129 lines:
  1. **116 cards hold a line over 819 bytes**, all in front matter (`-0065`). Fixable here: fold them, with the core.
  2. **13 decision records have an `id` that is not kebab-case** (`feedback_…`, `project_…`: the names their
     `[[…]]` links use). Fixable here: the `id:` value alone, or the record's name and every link to it.
  3. **The shards.** Not printed yet, because the run stops on 1 and 2; computed from the core's own rule
     (`topic_for`: a card's topic is the first two segments of its id): **315 topics for 362 cards**, against the
     core's limit of 256 shard files. This repository's ids are sentences (`a-control-that-…`, `a-rule-is-…`,
     `an-instrument-…`), so two segments say nothing: the largest "topic" is `a-control`, with 6 cards. The
     policy repository's ids begin with a subject (`axi-…`, `ahb-…`), which is what the rule was written for.
- **Why the third is not mine to settle alone.** Each way out changes something the director owns.
  - Renaming 362 ids so that each begins with a subject: the cards' names are cited by `[[…]]` links across the
    task trees, the decision index and the resume pointer; and a subject taxonomy for this repository is a
    design of its own.
  - Raising the core's shard limit by environment (it reads `KM_SHARD_MAX_FILES`): the root then lists 315
    shards of one card each, and its own bound (512 lines) is reached at about 500 cards. It defers the question
    and makes the shards useless as groups.
  - Changing `topic_for` in this repository's copy (for instance to a card's first tag): the copy is then a fork of
    the canonical bundle, to be re-applied at each of its updates, and the first tags as they are give 109 shards.
- **My recommendation, for the canonical bundle** (drafted here; the policy repository is read-only for this
  project): a card may declare its topic (`topic:` in the front matter), and the core falls back to the id's first
  two segments when it does not. A repository whose ids begin with a subject changes nothing. This one declares a
  topic per card, which is a curation and not a script: measured, 307 of the 362 cards carry `tags:`, their first
  tags are 109 different words (69 of them used once; the largest are `systemverilog` 42, `instruments` 23, `gates`
  13, `stimuli` 13), and 55 cards carry none. With a declared topic, counts 1 and 2 above are mechanical work here
  and the port is a copy, as item 7 meant it.
- **What I decided within my authority.** Nothing is copied while the core refuses the cards: a doctrine that turns
  red on its first commit helps nobody. The present generator and its check stay (green: 362 facts, 2,533 question
  keys, a local map). The 5 body cards re-wrapped by `-0065` stay as they are (a bound any version will keep).
  The 116 folds and the 13 ids wait for the direction, so that no card is rewritten twice.
- **What goes on without it.** Items 9, `.4`, `.5` of this tree, then the release (`SV-CORPUS-GRAD.13c.2v.65`). Item 7
  does not block a push: the Knowledge Map is a local view and no generated file of it is in Git.

###### `.3`: step log demoted from the resume pointer (word for word, 2026-11-19, `PGEN-REPO-HYGIENE-0066`)

The text below stood in `MEMORY.md`'s *in flight* entry until `-0066`. That entry is bounded by a byte cap and was at
32,623 of 32,768 bytes; a cap is not raised to land content. Each step named here has its own section above. The
rules written in capitals are the reason the text is kept as it was.

> ⛔ NEXT, before any release: `REPO-HYGIENE.3` (done `-0005` to `-0013`: the doctrine, the Knowledge Map, renders,
> readings, the chain's 15 and their readers; inventory `-0014`, `-0015`: `scripts/tracked_inventory.py`, the test
> is DOES A TRACKED COMMAND WRITE ITS BYTES; the lanes' 20 tables and pages, a test's directory, the standards'
> extracts, the regex corpus and six census pages OUT, readers first, `-0016` to `-0027`; what is left:
> `check_generated_artifacts.py --all-tracked` and `tracked_inventory.py` print it; the re-key's anchor is
> `svpp_release_readings.tsv`: AFTER A CHAIN `svpp_ceremony_durations.py record` writes its line; NEXT the
> bundles, order (1) to (5) of the leaf's `-0028` section (readers are MEASURED by moving files aside, never
> searched for); step (1) is `-0029`'s table: (1a) verdict coverage `-0030` and (1b) the parse-cost baseline
> `-0031` done (its files are LOCAL; an adoption is one new line of `parse_cost_ratchet/adopted_baselines.tsv`,
> written by the rebaseline: COMMIT THAT LINE after an emission chain), (1c) `sv2023_lane` `-0032`, (1d) the dark
> audit and two lane censuses `-0033` (the release driver now STOPS on a step whose gate said NOT EVALUATED or
> wrote what it was to compare: put the file back, `--resume`; the August `explained_svpp_audit` stays until
> `SV-CORPUS-GRAD.61`); (1e) `-0034`: STEP (1) DONE; steps (2)+(3) `-0035`: the bundles' saved outputs have ONE
> declaration, `docs/tasks/artifacts/.gitignore` (the hook reads it too; a new line per file READ, never by
> extension), 1,178 out (`-0035` to `-0037`); step 1 of the leaf's `-0039` section DONE `-0041`:
> `docs/tasks/artifacts/HAND_KEPT.tsv` declares what a person keeps (path, kind, what; the hook reads it FROM THE
> INDEX and refuses a new bundle data file, a patch included, with no row; the inventory classes by it); step 2:
> `-0042` the 18 patches and 3 empty files, `-0043` and `-0044` the first 142 data files in path order (1,249 out;
> 12 HELD), `-0045` (1f) the certification attestation is an append-only RECORD,
> `grammar_cert_status/derivations.tsv` (`--restamp` appends a line only when something moved: AFTER A RELEASE
> CHAIN COMMIT THAT LINE; tier 1 reads the last line FROM THE INDEX; a fifth kind `record` in `HAND_KEPT.tsv`, 104
> rows; ⛔ A READER OF THE INDEX IS INVISIBLE TO A MEASUREMENT THAT MOVES FILES ASIDE: run the doctrines with the
> files OUT OF THE INDEX); `-0046` the last 116 (1,299 out; 156 rows; ALL 258 READ); `-0047` (1g) the svpp corpus
> census's nine written tables and `tree_switch_movers.tsv` out, four dispositions registers kept (1,309 out; 160
> rows; the census's `--check-dispositions` says NOT EVALUATED for an absent written table); `-0048` (1h) the nine
> tables of `reached_subsets/` out, three provenance notes kept: STEP 2 DONE, no bundle data file is unread (1,318
> out; 163 rows); `-0049`/`-0050` the hook holds EVERY tracked bundle data file to the two declarations (a row, or
> an output by its path; 164 rows): TO UNTRACK A KEPT FILE, REMOVE ITS ROW IN THE SAME COMMIT; A SELF-TEST WHOSE
> ALTERNATE INDEX IS HEAD'S TREE NEEDS HEAD TO SATISFY A NEW RULE BEFORE THE COMMIT THAT ADDS IT (hence `-0049`
> alone); `-0051` step 3: the 200 pages read (21 a script writes are out: 1,340 out, 163 rows, inventory
> `unread=4`); ⛔ MY ROW FOR `adjudication.tsv` IN `-0046` WAS WRONG (a writer OUTSIDE the bundle, hidden by a
> reader that showed 3 naming lines): BEFORE A ROW, SEARCH ALL TRACKED CODE FOR THE FILE'S DIRECTORY + NAME NEAR A
> WRITE (`rust/target/hygiene3/hand_kept/recheck_kept.py`); the hook reads BOTH declarations from the index and
> refuses a page that states its generator; `-0052`/`-0053` steps 4 and (5) DONE: the 655 + 1,719 test texts read
> for a writer, the 4 read-needed files, and 48 parsers of the retired Perl generators (classed code by suffix) +
> 7 texts out of Git: `files=6094 … generated=7 mixed=44 unread=0 unclassified=0` (the `code` class is read ONLY
> for a generator's words in its first lines); `-0054` slice (j) DONE: the SV conformance gate runs on a checkout
> without the key (NOT EVALUATED, exit 0), measured in a tracked-files-only copy (`git checkout-index --prefix`,
> corpus and probe copied in: 2 min, the way to measure any gate before a mirror); `-0056`: the runner takes
> `PGEN_CORPUS_LANE_LIST` and the gate writes NOTHING canonical (my `-0054` claim that the runner's bytes key the
> lane reports was wrong: only `INSTRUMENT_FILES` and three `INSTRUMENT=` scripts are keyed; CHECK, never recall);
> ⛔ a mutant ran a canonical sv2005 lane at 19:34 and overwrote 4 local outputs (3 restored byte-exact,
> `durations_v2005.tsv` from a scratch run): an arm on a real refusal must FAIL SAFE and a mutant run counts
> canonical files touched; items 4 and 5a done (`-0055`, `-0057`); 5b: `-0060` the registry, `-0061` THE NAMES SAY
> `canonical` (`--assert-canonical`, `canonical_assertion_command`; earlier spellings read ONE release, removal
> `.13c.2v.66` item 7); `-0062` the 196 lines read (29 ride the chain: `.13c.2v.65` item 9): ITEM 5 DONE; `-0063`
> ITEM 8: `books-site.yml` + `scripts/build_books_site.py` (AT THE FIRST PUSH: Pages source = GitHub Actions, read
> the hosted run, then name the address); `-0064`/`-0065` item 7: 5 body cards re-wrapped, 116 cards over 819
> bytes in FRONT MATTER left (the present awk reader cannot read a folded scalar); NEXT item 7: copy the core
> (`rust/target/km_port/`) + fold the 116 in ONE commit, both readers compared on all 362; then 9; `.4`: `-0058`
> five Cargo locks tracked, `-0059` the hook refuses a manifest without its lock; owed `--locked` in verdict
> builds (never in `rust/Makefile` outside an emission chain) and `.5` (stale pages under `rust/docs/`, the Perl
> prototype's tree); before a push only the full mirror is owed; owed elsewhere: `DOCTRINE-GAP-OWNERSHIP.26`
> (`v2005_punctuation_adjudication.py` no longer runs); the data reading was done with
> `rust/target/hygiene3/hand_kept/digest.py` (who names the file, every line's shape, every sentence and the
> script that prints it), decisions in a table `path<TAB>OUT|kind<TAB>text`, applied by `apply_decisions.py SLICE
> 'header' TABLE…` (rows, ignore lines with the writer above each, `git rm --cached`), then every doctrine with
> the outputs on disk and moved aside; THE FOUR TESTS are the leaf's `-0043` section; ⛔ BEFORE A ROW IS WRITTEN,
> `git grep -F` A PHRASE OF THE FILE IN THE TRACKED CODE AND READ THE BUNDLE'S README: `-0037` kept a script's
> output as a note; a kept file gets its row at the reading; then the 200 pages, then the hook's rule for a NEW
> bundle file, then (4), (5); then (j) the conformance gate BEFORE ANY PUSH, then `.4`).

###### `.3` item 7 DECIDED, and cards step A done: every card declares a topic of a closed register; 13 ids written with hyphens (`PGEN-REPO-HYGIENE-0067`, cards and one register; no script changed)

- **The director, 2026-11-19, on the finding of `-0066`:** "Finding 1 is for you to decide, but it got to be sota,
  signoff and production-grade."
- **Decided.**
  1. *The canonical core is adopted with one declared change, and it is not allowed to drift.* A card may state its
     topic: the variable `KM_TOPIC_FIELD` names a front-matter key, and a card that has no such key keeps the
     canonical rule (the first two segments of its id). Unset, the core is the canonical core: the two are run on the
     same cards and must write the same bytes. The change lives beside the core as a patch, with the canonical
     file's commit and checksum; a check on every commit takes the patch back out of the local core and compares
     the result with that checksum. So the copy is the canonical file plus a recorded patch and nothing else, the
     patch is ready for the canonical bundle as it is, and an update of the bundle is: copy, re-apply, check.
  2. *This repository's topics are a closed register*, `knowledge-map/topics.tsv`: seventeen rows, a topic and what
     its cards are about. Every card declares one. The check refuses a topic that is not a row, and a row no card
     uses. A tag stays free text; a topic is a decision.
  3. *No bound is raised.* 362 cards in 17 shards, against a limit of 256.
  4. *The 116 over-long front-matter lines are folded* into YAML folded scalars that mean the same string. Where the
     original line is valid YAML (99 are double-quoted scalars a standard parser reads; 17 are plain text, 1 has
     a quotation mark on one side only) the proof is a standard YAML parser's reading of the value before and
     after (Ruby's Psych, on the host); where it is not, the text is kept character for character.
  5. *The 13 ids are written with hyphens.* The record's `name:` and its file name, which every `[[…]]` link uses,
     do not change.
- **Why not the three other ways.** Renaming 362 ids so that each begins with a subject breaks every citation of a
  card for the sake of a file layout. Raising the shard limit keeps 315 one-card shards and meets the root's own
  bound at about 500 cards. Changing the topic rule with no knob, no patch record and no check is a fork that
  nobody can see drifting.
- **How the topics were assigned.** `rust/target/km_port/topics.py`: a card's first tag is its author's own subject;
  a table maps the 109 first tags in use to the 17 topics; the 55 cards with no tag and 26 the table would
  misplace are assigned by name, each read by its title. A card whose first tag is `systemverilog` goes to the
  preprocessor's topic when its tags or its name say so (8 cards), and 19 such cards about the corpus were moved
  by name (a rule on tags had sent 44 there: the tag `sv-corpus-grad` names the task tree, not the subject). The result is
  data, one line per card, and can be changed card by card: instruments 78, sv-language 34, grammar-authoring 33,
  evidence-and-claims 27, gates-and-ci 26, engine 24, sv-corpus 24, doctrine-and-process 21,
  stimuli-and-certificates 21, diagnosis 15, sv-preprocessor 15, release-and-ops 13, codegen-and-build 11,
  direction 8, performance 6, ast-and-contracts 5, other-families 1 (362).
- **Done here (step A).** In each of the 362 cards one line, `topic: <topic>`, after its `id:` line; in 13 decision
  records the `id:` value with hyphens for underscores (`git diff --numstat`: 375 lines added, 13 removed, in 362
  files). `knowledge-map/topics.tsv`.
- **Proved with the present generator**, which ignores a key it does not know: `knowledge-map: wrote KNOWLEDGE_MAP.md
  (362 facts, 2533 question keys)` before and after; the two maps are the same set of 5,750 lines once the 13 ids
  are written with hyphens in the earlier one (they sort to another place, nothing else moves);
  `knowledge-map: OK (facts valid, ids unique, map in sync)`; the inventory reads `unclassified=0`.
- **Not yet held by a check: the register.** The present check does not know topics. Step B brings the check; until
  that commit the register is data that the assignment script alone agrees with (asserted there: the topics in
  use are exactly the seventeen rows).
- **Step B, the next commit.** The patched core, the wrappers and this repository's configuration; the 116 folds
  with their proof; the commit hook, the `KNOWLEDGE-MAP` doctrine and the three agent bootstraps on the new
  commands; the old generator retired; `TOOLBOX.md` and the book say how a question is asked.

###### Acceptance Checklist (enforced) — `.3` item 7 DONE, step B: the canonical Knowledge Map core with one recorded patch; the 116 cards folded; a query command; the old generator retired (`PGEN-REPO-HYGIENE-0068`)

- **What a reader has now.** `bash knowledge-map/scripts/query_knowledge_map.sh 'words of the question'` prints each
  matching question with the cards that answer it. The index is a root of 35 lines (`KNOWLEDGE_MAP.md`, 2,335 bytes)
  and 17 topic shards (`knowledge-map/generated/`, 771,643 bytes, the largest 160,588; no line over 563 bytes),
  where it was one page of 2,037,862 bytes. Both are local views, ignored, never staged.
- **The core and its one change.** `knowledge-map/scripts/knowledge_map.pl` is the policy repository's file (commit
  `5604da958`, sha256 `f87ff6434cb4…`, in `knowledge-map/canonical_core.tsv`) plus `knowledge-map/core_delta.patch`:
  64 lines of patch, 22 lines of the core changed or added. `KM_TOPIC_FIELD` names the front-matter key in which a
  card declares its topic (a card without it keeps the canonical rule); a declared topic is held to the form of an
  id, since it names a file; the root names the query cache where it is configured (the canonical text names
  `.artifacts/` whatever is configured). The patch is ready for the canonical bundle as it is.
- **The folds: every character kept.** `rust/target/km_port/fold_front.py` moved the 117 over-long values (84
  `evidence`, 29 `description`, 4 `reverify`, in 116 cards) under `key: >-`, wrapped at single spaces to 110
  columns. No character of a value is changed, quotation marks and backslashes included: the fold adds line breaks
  and nothing else.
  - ⛔ *Why a standard YAML parser's reading is not the proof, though I first built it that way.* Ruby's Psych
    reads 108 of the 117 lines, and I meant to fold each to the string it read. One card showed what that does:
    its evidence quotes the SystemVerilog escaped identifier `\foo` inside a double-quoted line, and a standard
    parser reads `\f` as a form feed. The cards were written for the bundle's own reader, which takes the text of
    a line as it stands; a standard reading would have rewritten what the author wrote. So the invariant is the
    bundle's reading, and it is exact.
- [x] **REPRODUCE / ISSUE** — at `19ffbb902`, a scratch copy of the canonical core over this repository's cards:
  `generate` exits 1 with 129 lines, 116 of them `card line width N exceeds 819` and 13 `id must be kebab-case`
  (`-0066`; the 13 were settled by `-0067`). `git ls-files knowledge-map/scripts` listed three
  files (an awk generator, its check, a configuration) and no query command; `wc -c KNOWLEDGE_MAP.md` printed
  2037862.
- [x] **ROOT CAUSE (WHY + WHERE)** — two, both measured in `-0064` to `-0066`. The bundle here was the first version of
  the policy repository's: `git -C <policy repository> log -1 --format=%h -- knowledge-map/scripts/knowledge_map.pl`
  prints `5604da958`, a file this repository did not have (`git ls-files knowledge-map/scripts/knowledge_map.pl` empty).
  And the newer core could not be copied as it stood: its topic rule (`topic_for`, the first two segments of an id)
  gives 315 shards for 362 cards against `KM_SHARD_MAX_FILES` 256, and its card bound refuses 116 cards.
- [x] **FIX** — the bundle: the core with its patch and provenance record; three wrappers on one environment file
  (`knowledge_map_env.sh`: the root is found from the script's own path, not asked of Git, so a copy of the tree with
  no `.git` of its own is read as itself); this repository's configuration (the topic key and register, the cache
  under `rust/target/knowledge-map/query`); the bundle's pages from the canonical ones, with what is particular here
  (README, *This repository's copy*). `check_knowledge_map.sh`: three arms (provenance; the views, written where
  there are none and held by the core's own check; the topics against the register, both ways) and a self-test of
  eleven arms on a scratch repository. The 116 cards. The wiring: the ignore rule and the commit hook's pattern for
  `knowledge-map/generated/`, the inventory, the hook's comment, the `KNOWLEDGE-MAP` doctrine's description, the
  self-test among the instruments run on every commit, the three agent bootstraps, `TOOLBOX.md`, the book.
- [x] **ADDRESSED (verified)** — `knowledge-map: OK (362 facts, 2525 unique questions, 2533 answer occurrences, 17
  bounded topic shards; query parity verified)` and `knowledge-map: OK (the core is the canonical file of 5604da958
  plus the recorded patch; 17 topics, each registered and used)`, in 0.5 s. Cards with a line over 819 bytes: 0
  (116 before). A question asked: `query_knowledge_map.sh 'canonical_assertion_command'` prints the card of `-0061`.
  In a copy that holds only what Git holds, placed inside this repository (`git checkout-index --prefix`): the views
  were absent and are written, the same two `OK` lines, and the copy's root and shards equal this tree's (`cmp`,
  `diff -r`); its query cache landed in the copy, not in the repository around it.
- [x] **NO REGRESSION** — four proofs that nothing a card says has changed.
  1. The core's own parser (its `parse_fact`, run by a harness that executes nothing else of it) over all 515
     Markdown files of the two directories, before and after the fold: the 362 readings, every key of every card,
     are byte-identical (`cmp` of the two dumps).
  2. The projection written from the cards before the fold (the line bound lifted for that one scratch run) and
     after it: byte-identical, root and 17 shards (`diff -r`).
  3. The canonical core and the patched core with `KM_TOPIC_FIELD` unset and the default cache path, over the same
     cards: byte-identical projections (309 shards, 861,567 bytes). The patch changes nothing until it is used.
  4. The fold tool's own account: `FOLD-FRONT: cards=116 values=117 … differing=0` (each value, re-joined from its
     wrapped lines, is the original string; the bundle's reading of the block is its reading of the line).
  The check can fail: `KNOWLEDGE-MAP-SELF-TEST: pass=11 fail=0` (a view written where there is none, a stale view, an
  unregistered topic, a card with no topic, an unused row, a core changed outside its patch in two ways, a card
  over its bound), and ten mutants of the check, its environment file and the core's change each fail it
  (`KNOWLEDGE-MAP-MUTANTS: killed=10 of 10`; the first run read 9: no arm made the patch fail to come back out, and
  one was added). `GENERATED-ARTIFACTS-SELF-TEST: pass=135 fail=0` (a staged shard is refused);
  `TRACKED-INVENTORY-SELF-TEST: pass=99 fail=0`; `sv-ceremony-instruments: OK (twenty-four self-tests …)`, 29 s. No
  file under `rust/src`, `grammars/` or the generator is in the commit: every generated parser is byte-identical. Every
  doctrine on the staged change: `DOCTRINES rc=0 PASS=55 FAIL=0`; the eleven books build (`mdbook_docs_gate`).
- **Stated limits.** The query is a search of the question keys by fixed text, case-insensitive: it does not read
  titles or bodies (the canonical behaviour). One card's evidence ends in a quotation mark that belongs to the text
  (`witness-entry-policy-store-gated-targets`); the bundle's reader strips one quotation mark on each side of any
  value, so it reads that value one character short, before the fold and after it alike. A topic is a judgement:
  the check holds that each is registered, not that each is the best one.
- **For the canonical bundle.** `knowledge-map/core_delta.patch` applies to the policy repository's core as it is
  (this project does not write there). With it, a repository whose ids are sentences can adopt the bundle
  without renaming a card.
- [x] **LOCKSTEP** — the bundle's README, FAQ, architecture page, template, installer and snippets; `CLAUDE.md`,
  `AGENTS.md`, `GEMINI.md` (how to ask); `TOOLBOX.md` (the quick chooser's first row); the book (glossary: *fact
  card*, *Knowledge Map*, *topic*; the derived doctrine chapter); `DOCTRINE_ENFORCEMENT.md`; this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the knowledge tooling, 116 fact cards' line breaks, hooks and checks. No engine byte,
  no grammar byte, no parser byte.
- **Next.** Item 9; `.4`, `.5`.

###### Acceptance Checklist (enforced) — `.3` item 9, first slice: a derived block is rendered when its book is built; the doctrine roster moves first (`PGEN-REPO-HYGIENE-0069`)

- **The design, decided.** A derived block's body is generated content (`-0015`), so the tracked page keeps the block's
  two marker lines and nothing between them, and the book renders the body when it is built. One preprocessor does it
  for every book: `scripts/mdbook_derived_blocks.py`, registered in all eleven `book.toml` files
  (`[preprocessor.derived-blocks]`, `command = "python3 -I ../../scripts/mdbook_derived_blocks.py"`). This is the
  canonical repository's practice: its books run native preprocessors that derive their generated views at build time
  (`fsmgen` `docs/book/book.toml`, two `[preprocessor.*]` tables; its policy page: "the native mdBook preprocessor also
  prepares it when local outputs are absent").
  - *A closed registry.* The preprocessor runs only the writers its `WRITERS` table names; a marker line is matched in
    full, so a page cannot make a build run a command the registry does not name. A block whose writer is not
    registered is left exactly as it is: those are the writers this item has not moved yet.
  - *Two classes, measured before choosing.* On this host (warm, debug `ast_pipeline` present): the doctrine roster
    0.04 s, the durations table 0.03 s, a grammar reference 0.13 to 0.16 s, a family status block 2.5 to 3.4 s, the
    certification table about 65 s (`report_grammar_certification.sh`'s own comment). The grammar reference needs the
    debug binary, two family status blocks read a corpus run's local outputs. So a writer is `tree` (tracked inputs
    only: a failure fails the build, a book is never published with a hole) or `host` (a notice naming the command
    where it cannot run, and the build goes on). The slow and host-bound writers are the later slices' design question,
    recorded here so it is not re-derived: whether the Pages workflow builds `ast_pipeline`, and what stands in for a
    corpus run's outputs on the site.
  - *One reading of a block.* `find_blocks` is the only reader: the preprocessor, `expand`, `check`, the commit hook
    (`check_generated_artifacts.py`) and the inventory (`tracked_inventory.py`) all import it. A marker counts at a line
    start outside a fenced code block; an END line may name its writer (the svpp form); a block left open or nested is
    refused, never guessed.
- [x] **REPRODUCE / ISSUE** — `python3 scripts/tracked_inventory.py --list derived-block-page` printed 39 pages at
  `150809b33`, 91 blocks (re-counted by the new reader over all 1,373 tracked Markdown files: 91 blocks in 39 pages,
  0 refused, the same as a bare line-start count, so no marker hides in a fence). `docs/book/src/the-enforced-doctrines.md`
  was 201,665 bytes, 193,398 of them the roster's block, a rendering kept in Git.
- [x] **ROOT CAUSE (WHY + WHERE)** — no book had a way to render a section at build time: `git grep -n '\[preprocessor\.'
  HEAD -- 'docs/*/book.toml'` printed nothing. So each derived section was rendered once by its writer (`report_doctrines.sh
  --markdown`, pasted between the markers at `the-enforced-doctrines.md:120`) and a doctrine held the copy equal to a
  fresh rendering (`check_doctrines.sh` `<meta:book-content>` arm C, a diff). Keeping the copy in Git was the only way
  the book could show it.
- [x] **FIX** — the module (`find_blocks`, the registry with one writer, `report_doctrines`, class `tree`; the mdBook
  protocol, `items` since 0.5 and `sections` before; the verbs `expand`, `strip`, `check [--render]`, `list`; a
  self-test). The page stripped (`strip`): 201,665 to 7,232 bytes with the prose edits below. `report_doctrines.sh
  --check` now holds what can still go wrong: exactly one marker line, the body empty, the book registers the
  preprocessor, the roster renders (it delegates to `check --render`); arm A (a missing page refused, exit 2) is
  unchanged. `<meta:book-content>` arm B reads the page as built (`expand`); arm C calls that `--check`. The commit
  hook reads a staged page WHOLE (it read an 8 KB header) and refuses a registered block's body or a block the build
  cannot read. The inventory's `mixed` rule asks for a block WITH a body, by the same reader. The docs gate gains an arm
  `derived_blocks` (the self-test, then `check --render` over the whole population, every `book.toml` registering the
  preprocessor) before it builds.
- [x] **ADDRESSED (verified)** — `expand` of the stripped page and the page at `HEAD` are byte-identical (`cmp`). The main
  book built at `HEAD` and built with the preprocessor from the stripped page: all 67 files identical (`diff -rq`). The
  ten parser books, which hold no registered block, built with `HEAD`'s `book.toml` and with the new one: 10 of 10
  identical. `make -C rust SHELL=/bin/bash mdbook_docs_gate`: `pass: derived_blocks (DERIVED-BLOCKS: pages=1
  registered_blocks=1 rendered=1 host_not_rendered=0 unregistered_blocks=0 books=11 failures=0)`, the build and
  `rendered_code_spans` pass, 5.2 s; the built page holds the roster. `python3 scripts/build_books_site.py`: `BOOKS-SITE:
  books=11 pages=239`, the roster on the site's page. In a copy holding only the staged index (`git checkout-index -a
  --prefix`, inside `rust/target`): the same three gate lines, the roster rendered from the copy's own files.
  `bash scripts/report_doctrines.sh --check docs/book/src/the-enforced-doctrines.md`: `report_doctrines: OK (the
  chapter's block is empty in the tracked page and the book renders it: 193398 bytes)`, rc 0, by a relative and by an
  absolute path; the page at `HEAD` (its body, outside a book): rc 1 naming both faults; a missing page: rc 2.
  `TRACKED-INVENTORY: … mixed=43` (44 before; `derived-block-page` 39 to 38).
- [x] **NO REGRESSION** — every self-test can fail, shown by mutants. `DERIVED-BLOCKS-SELF-TEST: pass=32 fail=0` and
  `DERIVED-BLOCKS-MUTANTS: killed=12 of 12` (fences ignored, a fence never opened, a body accepted, the writer's output
  not validated, a `tree` failure built, the registration not read, `strip` keeping the body, a loose END pattern, no
  nested walk, a `host` block with no notice, a declared page not held, another writer's END line accepted).
  `generated-artifacts: self-test OK: 138 cases, 0 failed` (135 before: a body 18 KB into a page, a block left open, an
  emptied block accepted); two mutants (the refusal removed; the page read only to its header) each fail it on the
  first arm. `TRACKED-INVENTORY-SELF-TEST: pass=102 fail=0` (99 before: a moved page is authored, a marker in a fence is
  not a block, an open block is mixed); its mutant (any block counts) fails one arm. The whole-tree reader census above
  refused no page. No file under `rust/src`, `grammars/` or the generator is in the commit: every generated parser is
  byte-identical. Every doctrine on the staged change: the line below this checklist.
- **Stated limits.** The preprocessor does not watch a writer's inputs, so `mdbook serve` shows a moved section as of
  the last rebuild that a page edit triggered. A Markdown reader of the source on GitHub sees the empty block: the
  site is where a book is read without `mdbook` (item 8), and the prose around each block says what it holds.
- [x] **LOCKSTEP** — the book: *Documentation Model* gains *Derived blocks: rendered when the book is built*; *The
  Enforced Doctrines* (how the roster is made, the content arm, step 5 of adding a doctrine); *Developer Architecture*
  (the adoption's counts: 6,108 tracked files, 43 mixed). `COMMIT.md` (a registered block is committed empty);
  `TOOLBOX.md` (a quick-chooser row); the decision record (how a block leaves; its count of stamped records, 4, corrected
  to 5); this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the books' build, hooks and checks. No engine byte, no grammar byte, no parser byte.
- **Next.** Item 9, second slice: the durations table (`svpp_ceremony_durations.py`, one block, `tree`).

Measured 2026-11-19 on `-0069`'s staged change: `doctrines: ALL 51 enforced doctrines PASS.`, the four meta-checks
included (`DOCTRINES rc=0`, 55 `✓ PASS` lines); `TABLE-ARITY-RATCHET: OK`.

###### Acceptance Checklist (enforced) — `.3` item 9, second slice: the svpp book's table of release-chain durations is rendered when the book is built (`PGEN-REPO-HYGIENE-0070`)

- **The writer.** `scripts/svpp_ceremony_durations.py markdown` renders `svpp_ceremony_durations.tsv` (the one-line-per-run
  record a person adopts after each chain, kept: `-0015`'s decision) into the svpp book's *Schema Versioning* page. It
  reads that tracked table only: class `tree`. Its END line names the writer (`<!-- END DERIVED
  svpp_ceremony_durations.py -->`), the form `-0069`'s reader accepts. Its bytes key no reading (`git grep` over the
  tracked records and identity rows: only the table's own header and `HAND_KEPT.tsv` name it).
- [x] **REPRODUCE / ISSUE** — at `2c8fa0da0`, `docs/systemverilog_preprocessor_parser_book/src/schema-versioning.md:138-162`
  held the rendering (19 rows), and `--check-book` held it equal to a fresh render: a generated table kept in Git, one of
  the 38 pages `tracked_inventory.py --list derived-block-page` printed.
- [x] **ROOT CAUSE (WHY + WHERE)** — the same as `-0069`'s, for this writer: `cmd_check_book` compared the page's copy
  with `render(read_table())`, and the emission chain's closing hint told the operator to splice the block by hand
  (`scripts/emission_chain.sh:226`, "the book's durations block; the render"), as did step 6 of the knowledge card *an
  emission change owes the re-derivation chain*.
- [x] **FIX** — the writer registered (`svpp_ceremony_durations`, `tree`, the one page). `cmd_check_book` now holds,
  with the books' own reader: exactly one block of this writer, closed by its own END line; its body empty; the page's
  book registering the preprocessor; the table rendering. The self-test's two book arms replaced by four (current; a
  rendering pasted back, RED; a page that lost its block, RED; a book that does not run the preprocessor, RED), so
  `check_sv_ceremony_instruments.sh` holds it at a floor of 14 (12 before). The page stripped. The chain's hint, the
  knowledge card's step 6, the doctrine's two descriptions (registry and §10) say the book renders the table.
- [x] **ADDRESSED (verified)** — `expand` of the stripped page and the page at `2c8fa0da0`: byte-identical (`cmp`). The
  svpp book built at `2c8fa0da0` and after: all 55 files identical (`diff -rq`). `python3 scripts/svpp_ceremony_durations.py
  --check-book`: `svpp-ceremony-durations: OK (the book's block is empty in its page and the book renders it: 19 rows,
  7325 bytes)`. The docs gate: `pass: derived_blocks (DERIVED-BLOCKS: pages=2 registered_blocks=2 rendered=2
  host_not_rendered=0 unregistered_blocks=0 books=11 failures=0)`, rc 0, and the built page holds the table.
  `TRACKED-INVENTORY: … mixed=42` (43 before; `derived-block-page` 38 to 37).
- [x] **NO REGRESSION** — `SVPP-CEREMONY-DURATIONS-SELF-TEST: pass=14 fail=0`; two mutants of the new check (the body
  test removed; the registration test removed) each fail it on one arm (`pass=13 fail=1`). `sv-ceremony-instruments: OK
  (twenty-four self-tests at or over their floors; …)`. `DERIVED-BLOCKS-SELF-TEST: pass=32 fail=0` (its arms over the
  real registry hold the new entry). No file under `rust/src`, `grammars/` or the generator: every generated parser is
  byte-identical. Every doctrine on the staged change: the line below this checklist.
- [x] **LOCKSTEP** — the book (*Documentation Model*: what has moved; *Developer Architecture*: 42 mixed);
  `DOCTRINE_ENFORCEMENT.md` and the registry (`SV-CEREMONY-INSTRUMENTS`); the knowledge card; this leaf, `TASK_TREE`,
  `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: a record's rendering, its check, a chain's hint. No engine byte, no grammar byte, no
  parser byte.
- **Next.** Item 9, third slice: the ten grammar references (`report_grammar_reference.sh`), which need the debug
  `ast_pipeline` and so open the question this item recorded: what the Pages workflow builds.

Measured 2026-11-19 on `-0070`'s staged change: `doctrines: ALL 51 enforced doctrines PASS.` (`DOCTRINES rc=0`);
`TABLE-ARITY-RATCHET: OK`.

###### Acceptance Checklist (enforced) — `.3` item 9, third slice: the ten parser books' Grammar Reference is rendered when each book is built; a writer class `build`; the site requires it (`PGEN-REPO-HYGIENE-0071`)

- **The question `-0069` recorded, decided.** The writer (`report_grammar_reference.sh FAMILY --markdown`) reads the
  grammar's raw AST through the debug `ast_pipeline`, a product of this repository's own build, which a checkout does
  not hold and the docs CI job never builds. Neither existing class fits: `tree` would fail every docs-gate run on CI,
  `host` would let the published site show a notice in place of every grammar reference. So a third class, `build`: a
  notice where the binary is absent (a local build, the docs gate on CI), a failure where the class is required
  (`PGEN_DERIVED_BLOCKS_REQUIRE_BUILD=1`). The site builder sets it, and the Pages workflow runs the regeneration step
  first (the composite action every crate-compiling workflow uses; it ends with `reseed_ebnf`, which runs the very
  binary). `host` keeps its meaning: a release host's local outputs, never required.
- **Two statements of the published page became false, so they change.** The ten pages' hand-written paragraph *How this
  page is kept true* described the two tiers and `--write`; the rendered *At a glance* table labelled the grammar hash
  "tier 1 compares this with the file". The paragraph is rewritten (the same text in each page, its family named); the
  label reads "the grammar this page was built from". Every other byte of each built page is as before (proof below).
- **A latent defect fixed on the way.** The writer and the lockstep enforcer found their root by asking Git
  (`git -C <dir> rev-parse --show-toplevel`). In a copy of the tree with no `.git` of its own (the CI mirror's export, a
  `checkout-index` copy), Git answers for the repository around it, so the preprocessor would have rendered the live
  repository's grammar into the copy's book. Both now take the root from their own path, as `-0068` did for the
  Knowledge Map.
- [x] **REPRODUCE / ISSUE** — at `603238da5`, the ten `docs/*_parser_book/src/grammar-reference.md` held 37,565 lines
  (`wc -l`), almost all the rendered block; `report_grammar_reference.sh FAMILY --check` held the copy to a hash and a
  diff, and the release ceremony's step `grammar_reference` re-wrote it (`--write`).
- [x] **ROOT CAUSE (WHY + WHERE)** — the copy in the page was the only way the book could show the reference
  (`-0069`'s cause), and the class model had no place for a writer that needs a build product
  (`scripts/mdbook_derived_blocks.py` `Writer.needs` accepted `tree` and `host` only).
- [x] **FIX** — the module: class `build`, `Writer.required(environ)` deciding every failure (the preprocessor, `expand`,
  `check`), ten registered writers from `GRAMMAR_REFERENCE_FAMILIES`. The writer: root from its path; `--check` now holds
  one block, empty, the book registering the preprocessor, the render where the binary exists (NOT EVALUATED, said,
  where not); `--write` refuses with the reason; the hash row's label. The ten pages: the paragraph, then `strip`. The
  ten book gates' comments and failure message; `check_parser_book_lockstep.sh` (root from its path, its two verdict
  lines); the ceremony's step `grammar_reference` runs `--check` and reads `grammar-reference: OK`. The site:
  `build_books_site.py` runs `mdbook` with `SITE_ENV`; `books-site.yml` gains the regeneration step and a 60-minute
  budget; `check_flow_integrity.sh` arm (13f) holds the step before the build and the budget at the 30-minute floor,
  and (13e)'s floor is 14. The mirror's comment on the books-site replay corrected.
- [x] **A reader I missed, found by the doctrine run.** `SVPP-CONTRACT-REFERENCE` failed on the staged change: `FAIL A
  the SystemVerilog grammar: the instrument reads 1721 rules and the book's derived Grammar Reference lists 0`. Its
  check A reads the SystemVerilog Grammar Reference from the tracked page (`svpp_contract_reference.py`, `SV_REFERENCE`),
  which now holds the marker lines only. My census of the writer's readers had grepped the name, seen
  `DERIVED_PAGE`'s comment ("not read here") and not read the second constant. Fixed at the reading: `reference_as_built()`
  reads the page through `expand`; where the binary is absent A prints `A for the SystemVerilog grammar NOT EVALUATED`
  with the reason, and a page the build cannot read is a failure. Measured: with the binary, `svpp-contract-reference:
  OK (…)`; with it made absent, the note and OK for the rest. The self-test's arm that lists an extra rule (`` reference +
  "### `c`" ``) still drives A's failure: `self-test OK (43 cases)`.
- [x] **ADDRESSED (verified)** — per page, `expand` of the new page equals the page at `603238da5` with exactly the two
  intended edits applied (the paragraph, the label): 10 of 10 (`cmp`). Per book, the book built with the preprocessor
  equals a build, without it, of the expected pages: 10 of 10 (`diff -rq`; for the svpp book the reference also
  expands the durations page of `-0070`, else every page differs by the shared asset hashes, which is what the first
  comparison showed). `check --render`: `DERIVED-BLOCKS: pages=12 registered_blocks=12 rendered=12 not_rendered=0 …
  failures=0`. The docs gate, all eleven book gates included: rc 0. `parser-book-lockstep: OK — all 10 per-parser books
  carry their Grammar Reference block, empty in the page and rendered by the book from the grammar; REPLAY-EXAMPLES:
  abbreviated=48 matches=4 reproduces=61`, 3.2 s. The site, strict: `BOOKS-SITE: books=11 pages=239`. With the binary
  made absent (`PGEN_GRAMMAR_REFERENCE_AST_PIPELINE` pointed at no file): a default build exits 0 with the notice in the
  page and a warning; the same build with the class required exits 101 with the preprocessor's error; `--check` says
  `the render NOT EVALUATED here`, rc 0; the site builder refuses. In a copy holding only the staged index (no binary):
  the docs gate passes with `rendered=2 not_rendered=10`, and the json book gate passes with NOT EVALUATED, as the CI
  docs job will. `TRACKED-INVENTORY: … mixed=32` (42 before; `derived-block-page` 37 to 27).
- [x] **NO REGRESSION** — `DERIVED-BLOCKS-SELF-TEST: pass=40 fail=0` (32 before: a `build` block's notice by default and
  failure when required, in `expand`, the protocol and `check`; requiring `build` never requires `host`; the registry's
  ten families equal the writer's own `--list`). `grammar-reference-SELF-TEST: pass` with four new arms (an empty block
  passes; a pasted rendering, a book that does not run the preprocessor, each 1; no block, 2). `BOOKS-SITE-SELF-TEST:
  pass=14 fail=0` (the builder passes the requirement to `mdbook`). `flow-integrity: OK`; two mutants of the workflow
  (the step removed; the budget cut to 15) each fire (13f). `sv-ceremony-instruments: OK`. No file under `rust/src`,
  `grammars/` or the generator: every generated parser is byte-identical. Every doctrine on the staged change: the
  line below this checklist.
- **Stated limits.** The hosted site build has not run yet (no push is allowed before the adoption ends); its budget
  is the regeneration floor plus the book build, measured locally only. A local `mdbook serve` of a parser book without
  the binary shows the notice, by design.
- [x] **LOCKSTEP** — the book: *Documentation Model* (three classes; what has moved), *Parser Families* (the lockstep
  paragraph; the site paragraph), *Operations and Governance* and *Gate Flow* (`books-site` regenerates), the glossary
  (*derived block*, *writer class*), *Developer Architecture* (32 mixed); the ten pages' own paragraph;
  `DOCTRINE_ENFORCEMENT.md` and the registry (`PARSER-BOOK-LOCKSTEP`, `FLOW-INTEGRITY`); `svpp_contract_reference.py`'s
  comment on `SV_REFERENCE`; the tree `PARSER-BOOK-LOCKSTEP`
  (a pointer in its changelog); this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the books' build, a workflow, checks. No engine byte, no grammar byte, no parser byte.
- **Next.** Item 9, fourth slice: the svpp contract reference (`svpp_contract_reference.py`, 67 blocks in 15 pages, one of
  them the contract itself, which no book builds). Before it, the readers are found by READING every script that names a
  moved page, not by its comments.

Measured 2026-11-19 on `-0071`'s staged change, after the fix above: `doctrines: ALL 51 enforced doctrines PASS.`
(`DOCTRINES rc=0`); `TABLE-ARITY-RATCHET: OK`.

###### Acceptance Checklist (enforced) — `.3` item 9, fourth slice: the svpp contract reference's 67 blocks are rendered when their book is built; the svpp integration contract becomes a chapter of the svpp book (`PGEN-REPO-HYGIENE-0072`)

- **The writer.** `scripts/svpp_contract_reference.py` writes four kinds of block (`rules` 24, `snippet` 30, `item` 12,
  `totals` 1) into 14 pages of the SystemVerilog and svpp books and into the svpp integration contract. One writer, many
  markers: the registry gains a writer by PATTERN, whose command receives the block's own marker (one argument, no
  shell) and the page it is rendered for, because a block of the SystemVerilog book reads that book's grammar and test
  module and every other block the svpp ones. The writer reads and validates the marker itself (its own `BEGIN`
  pattern). Class `tree`: the grammars, the AST-shape manifest, the Rust sources and the two test modules are tracked.
- **The contract, decided.** It is read by downstream consumers at `docs/contracts/` and no book built it, so its seven
  blocks had nowhere to render. Its blocks stay as marker lines: they carry the `prose-read-at` stamps of check C, which
  record that a person read the prose against the rules (the act of `restamp`, not generated content). The svpp book
  gains a chapter *Integration Contract* (`integration-contract.md`, one line: `{{#include
  ../../contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md}}`), so every build of the book, the
  site included, publishes the whole contract rendered. The preprocessor's registry names that pairing
  (`INCLUDED_DOCUMENTS`), and `check` holds the chapter, its include line and its `SUMMARY.md` entry. The contract's
  identity block gains a bullet *Derived sections* telling a reader of the file where they are rendered; its two
  relative links (to two book pages, which would break when the file is read as a chapter) became repository URLs.
- **Found by measuring, both fixed here.**
  1. *The include was rendered empty.* mdBook runs a custom preprocessor BEFORE its own `links` preprocessor unless told
     otherwise, so the first build of the chapter showed the contract with empty blocks and no notice (`grep -c
     'directive_ahead pp_directive' integration-contract.html` read 0). Every `book.toml` now orders the preprocessor
     `after = ["links"]`, and the registration check requires it (after: 1).
  2. *The contract carried eleven broken code spans.* Rendered for the first time, the svpp book's code-span arm read
     `backticks_outside_code=5 … prose_in_code=5` on the new chapter: regular expressions that exclude a backtick, and
     JSON holding one, inside single-backtick spans (table rows 48 and 49, lines 94, 863 and 989), and two bare `` `" ``
     tokens in a quotation of 1800-2017 §22.5.1 and 1800-2023 (line 1236) that paired with each other. A document
     shipped to downstream consumers had been printing them; no gate read it because no book rendered it. Re-delimited
     (double backticks, the quotation's words unchanged): `backticks_outside_code=0 pages_with_one=0 prose_in_code=0`
     over the whole svpp book.
- [x] **REPRODUCE / ISSUE** — at `0772221de`, `tracked_inventory.py --list derived-block-page` printed 27 pages; the
  writer's 67 blocks held 1,619 body lines in 15 files, and `svpp_contract_reference.py splice` re-wrote them.
- [x] **ROOT CAUSE (WHY + WHERE)** — the same as `-0069`'s for this writer (the copy in the page was the only way to show
  it; check B compared it with `want_body`), plus two gaps the registry had: it matched a writer by one exact marker
  (`writer_for`: `marker == writer.marker`), and it knew no page outside a book's `src/` (`book_of`).
- [x] **FIX** — the module: `Writer(pattern=…)`, `argv_for` (`{marker}`, `{page}`), the protocol naming each chapter by its
  repository-relative page, `INCLUDED_DOCUMENTS` with `included_document_fault`, `PREPROCESSOR_ORDER`, the registered
  writer and its 15 pages. The writer: verb `block PAGE MARKER` (`render_block`); check B holds an empty body and a
  block naming what its source still holds (C, D, E, F, G, I, J unchanged); `restamp_text` stamps marker lines and never
  writes a body; `splice` refuses with the reason; check A's SystemVerilog half reads its Grammar Reference as built
  (`-0071`). Its self-test converted: fixtures stamped with empty bodies, a pasted body is the B case (44 cases, 43
  before). The 15 pages stripped. The chapter and its `SUMMARY.md` entry. The two Rust test modules' doc comments
  (`//!` lines only) and the enforcer's header no longer name `splice`.
- [x] **ADDRESSED (verified)** — `block PAGE MARKER` reproduces each of the 67 blocks as it stood in its tracked page
  before the strip: 67 of 67. Per page, `expand` of the stripped page equals the page before: 15 of 15 (the contract's
  three deliberate edits, the links and the bullet, made before that copy was taken); the contract once more with the
  span corrections applied to the copy, byte-identical, 22 diff lines against `0772221de`, each intended. Per book, built
  with the preprocessor equals a build without it from every page pre-expanded (the contract placed where the include
  finds it): the SystemVerilog book 53 of 53 files, the svpp book 56 of 56. `check --render`: `DERIVED-BLOCKS: pages=27
  registered_blocks=79 rendered=79 not_rendered=0 … failures=0`, 3.4 s. `svpp-contract-reference: OK (release 1.0.24,
  schema 13, 184 annotations; 342 grammar rules read, 67 derived block(s) each naming what its source holds, 24 with their
  prose read against the present rules, …)`. The docs gate, all eleven book gates included: rc 0. `TRACKED-INVENTORY:
  files=6109 … mixed=17` (32 before; `derived-block-page` 27 to 12).
- [x] **NO REGRESSION** — `DERIVED-BLOCKS-SELF-TEST: pass=44 fail=0` (40 before: a pattern writer's blocks each rendered
  for their own marker passed whole, `$HOME` and quotation marks included, and their page; a writer gives exactly one of
  marker and pattern; the protocol names a chapter by its repository page; an included document needs its chapter, its
  include line and its `SUMMARY.md` entry, each refused alone; no fixed marker another writer's pattern matches). The
  arm that runs `report_grammar_reference.sh --list` caught my own syntax slip in that writer's fixture on the way.
  `svpp-contract-reference: self-test OK (44 cases)`; `grammar-reference-SELF-TEST: pass`;
  `SVPP-CEREMONY-DURATIONS-SELF-TEST: pass=14 fail=0`; `TRACKED-INVENTORY-SELF-TEST: pass=102 fail=0`. Under `rust/src`
  only `//!` lines changed (`git diff -U0 rust/src`, non-comment lines: 0): every generated parser and every compiled
  item is byte-identical. Every doctrine on the staged change: the line below this checklist.
- **Stated limits.** The contract read as a file on GitHub shows its derived sections as marker lines, by the rule; its
  new bullet says where they are rendered. Each of the 67 blocks costs one process at build time (the svpp book builds in
  about 1.7 s, `check --render` of all 79 blocks 3.4 s).
- [x] **LOCKSTEP** — the book (*Documentation Model*: what has moved; *Developer Architecture*: 6,109 files, 17 mixed); the
  svpp book's `SUMMARY.md` and its new chapter; the contract's identity block; `DOCTRINE_ENFORCEMENT.md` and the registry
  (`SVPP-CONTRACT-REFERENCE`); the inventory's evidence text; this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the books' build, a writer, a contract document's formatting. No engine byte, no grammar
  byte, no parser byte.
- **Next.** Item 9, fifth slice: the eleven family status blocks (`report_family_status.sh`), the first `host` writer
  (their corpus counts read a corpus run's local outputs), and the release ceremony's four splice steps.

Measured 2026-11-20 on `-0072`'s staged change: `doctrines: ALL 51 enforced doctrines PASS.` (`DOCTRINES rc=0`);
`TABLE-ARITY-RATCHET: OK`.

###### Acceptance Checklist (enforced) — `.3` item 9, fifth slice: the eleven family status blocks are rendered when their books are built; the first `host` writers; the ceremony's three status splices retired (`PGEN-REPO-HYGIENE-0073`)

- **The writer and the classes, measured.** `report_family_status.sh FAMILY --markdown` (ten parser books' *Status and
  Distance*) and `--cross-family --markdown` (the platform book's *Roadmap and Live Status*). On a detached `git
  worktree` of `0772221de`, which has a real `.git` link and none of this host's local outputs (the shape of a CI
  checkout; a `checkout-index` copy is not, since there the writers' Git controls answer for the repository around
  it, measured: three refused), eight families render (exit 0) and `systemverilog`, `vhdl` and the cross-family view say
  NOT EVALUATED (exit 4: their corpus censuses are local outputs). So eight `tree` writers and three `host` writers; the
  registry's self-test holds its families equal to the done-bar register. The worktree was removed after
  (`git worktree list`: one entry).
- **What the site will show for the three, owned.** A `host` block shows a notice where its inputs are absent, so the
  site would show one in place of the SystemVerilog, VHDL and cross-family status. The canonical policy keeps "concise
  outcomes": the fix is a tracked record of one line per release with each corpus tuple, which the writer reads when the
  census is absent, labelled with its release. It is item 9's next slice and is owed before the first push, since the
  site is published by that push (item 8).
- [x] **REPRODUCE / ISSUE** — at `6b4b8ae98`, 11 pages held the rendered status blocks; `--check` and `--check-all` diffed
  them with a fresh derivation, and the release ceremony's final phase spliced three of them
  (`splice_svpp_status`, `splice_sv_status`, `splice_cross`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `-0069`'s, for this writer: `check_page` in `report_family_status.sh` compared the
  page's copy with the derivation, and `svpp_release_ceremony.sh` `phase_final` wrote the copy.
- [x] **FIX** — eleven registered writers (`STATUS_FAMILIES`, `STATUS_HOST_FAMILIES`). `check_page PAGE MARKER [FRESH]`:
  exactly one block for the marker, empty, the page's book registering the preprocessor, the derivation a block for the
  marker; a NOT EVALUATED family's page is still held (it was skipped). The ceremony's three status splices removed
  (`status_check_all`, already the next step, holds the blocks). `check_family_status.sh` tier C's wording. The ten
  pages' note and the roadmap's sentence no longer say "re-run and republish". The probe driver's three arms.
- [x] **ADDRESSED (verified)** — the red control first: with the bodies still in the pages, `--check-all` exited 1 naming
  all 11 ("carries the status block's body"). Then, per page, `expand` of the stripped page equals the page before: 11
  of 11; after the note was rewritten, every line where the expanded page differs from `6b4b8ae98` lies outside the
  block (34 lines, all of the note). Per book, the build with the preprocessor equals a build of every page
  pre-expanded: 11 of 11 books. `family-status: OK (every family status block, and the cross-family view, empty in its
  page and rendered by its book)`, 8.4 s. The probe driver: `family-status gate probes: 12 passed, 0 failed`. The docs
  gate: `DERIVED-BLOCKS: pages=38 registered_blocks=90 rendered=90 not_rendered=0 … failures=0`, rc 0.
  `TRACKED-INVENTORY: … mixed=6` (17 before; `derived-block-page` 12 to 1: the certification page).
- [x] **NO REGRESSION** — `DERIVED-BLOCKS-SELF-TEST: pass=45 fail=0` (the status population held to the register);
  `sv-ceremony-instruments: OK` (the ceremony's own self-test among them); `TRACKED-INVENTORY-SELF-TEST: pass=102
  fail=0`. No file under `rust/src`, `grammars/` or the generator: every generated parser is byte-identical. Every
  doctrine on the staged change: the line below this checklist.
- **Stated limits.** The docs gate took 75 s where it took 5 s at `-0068`: each status block costs about 3 s (the two
  done-bar audit runs, family-independent), paid once by `check --render` and again by each book's build. A shared
  cache of those two runs within one gate run would remove most of it; recorded here, not done. The probe driver is run
  by nothing (`git grep -l 'run_family_status_gate_probes' -- scripts rust .github .githooks | wc -l` → 0; the class
  `DOCTRINE-GAP-OWNERSHIP.26` owns).
- [x] **LOCKSTEP** — the book (*Documentation Model*, *Developer Architecture*: 6 mixed; *Roadmap and Live Status*'s
  sentence; the ten status pages' note); `DOCTRINE_ENFORCEMENT.md` and the registry (`FAMILY-STATUS-CURRENCY`); the tree
  `DONE-BAR-VISIBILITY` (a pointer in its changelog); the inventory's text; this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the books' build, a writer, a release step. No engine byte, no grammar byte, no parser byte.
- **Next.** The site's record for the three `host` status blocks (before any push); then the certification table
  (`report_grammar_certification.sh`, `build`, about 65 s) and the ceremony's last splice; then the five stamped records.

Measured 2026-11-20 on `-0073`'s staged change: `doctrines: ALL 51 enforced doctrines PASS.` (`DOCTRINES rc=0`; the first
run refused my claim that nothing runs the probe driver, written without its census: the census is now beside it);
`TABLE-ARITY-RATCHET: OK`.

###### `.3` item 9 and the rest of this tree DEFERRED under the director's session directive §24 (`PGEN-REPO-HYGIENE-0074`, text only)

- **The directive** (2026-11-20, verbatim in `docs/decisions/feedback_product_work_priority_and_deferral.md`): spend the
  session on the requested product outcome; governance, administration, classification and historical cleanup are
  secondary unless requested or required; deferred work stays deferred until it concretely blocks the product work.
- **What this tree's remaining work is.** Item 9: the books site's record for the three `host` status blocks, the
  certification table (one page), the five stamped records; `.4` (`--locked` rides the next chain), `.5` (two stale
  pages). All governance. None blocks the SystemVerilog release: the release chain's `splice_cert` and the gates that
  re-stamp an identity block leave a mixed file current, which a commit may carry (`COMMIT.md`); the lane tables a chain
  writes are already local outputs; the commit hook refuses every new generated file, so the director's rule keeps its
  enforcement.
- **What reopens it, and how much.** The director's order to push reopens the site's record (the site is published by
  the first push, item 8), and only that. A release step that cannot run because of a derived block reopens that block's
  writer, and only that. Otherwise the order above stands for when the product work is exhausted.
- **Where the work goes now.** `SV-CORPUS-GRAD.13c.2v.65` (svpp `1.0.25`, ledger `SVPP-0063`), the resume pointer's next
  product lane.

### ⏳ `REPO-HYGIENE.4` `in progress` (opened 2026-11-19, `PGEN-REPO-HYGIENE-0015`; `-0058`: the five lock files are tracked; `-0059`: the hook refuses a manifest without its lock; `--locked` owed) — the Cargo lock file was ignored, so no commit pinned the dependency versions

- **Found** reading the inventory's rules against their matches: `git ls-files | grep -i cargo.lock` prints nothing and
  `git check-ignore -v rust/Cargo.lock` answers `.gitignore:36:Cargo.lock`. The file exists on this host (1,206 lines).
- **Why it matters.** `rust/Cargo.toml` declares ranges (`syn = "2.0"`, `quote = "1.0"`, `prettyplease = "0.2.37"`, and others).
  A fresh clone, and the hosted CI, resolve those ranges on the day they build, so two machines can compile different
  dependency versions from one commit. `prettyplease`, `syn` and `quote` take part in writing the generated parsers'
  text, and the reproducibility gate compares that text between runs on one machine. The release ceremony's
  source stamp runs `git diff HEAD -- grammars rust/src rust/Cargo.toml rust/Cargo.lock`
  (`scripts/svpp_release_ceremony.sh`): on an ignored file that arm is always empty, so a dependency that moved under a
  release is not seen by it.
- **Not measured yet:** whether any dependency resolved today differs from the local lock, and whether a newer
  `prettyplease` moves one generated byte. Both are this leaf's first step (a scratch copy under `rust/target/`, no
  network change to the working build).
- **The reading of the rule.** A lock file is written by Cargo, and it is not regenerable: tomorrow's resolution is
  another file. The director's rule keeps "dependency declarations". Decided in principle: it is tracked as a pinned
  input; the leaf measures first, then removes the ignore line, adds the file, and makes the builds use `--locked`
  where the flow allows. The same line ignores the lock files of four smaller crates (`rtl_const_expr/`,
  `rtl_frontend/`, `tools/generators/`, `test_parsers/json_test/`): each is read there.
- **Tier.** OPS: an ignore rule, a build input, build flags. No parser byte expected; the measurement says.

#### Acceptance Checklist (enforced) — `.4`, first slice: measured, and the five lock files are tracked (`PGEN-REPO-HYGIENE-0058`)

- **Measured first, as the leaf said** (2026-11-19, cargo 1.95.0, no change to the working build).
  - The local lock agrees with its manifest: `cargo tree --locked --offline --target aarch64-apple-darwin` in `rust/`,
    rc 0 (137 locked packages; `syn 2.0.106`, `quote 1.0.40`, `proc-macro2 1.0.101`, `prettyplease 0.2.37`).
  - A fresh resolution does not: `cargo update --dry-run` prints `Locking 81 packages to latest Rust 1.95 compatible
    versions` (71 `Updating`, 11 `Adding`, 29 `Removing` lines), among them `proc-macro2 1.0.101 -> 1.0.107`,
    `quote 1.0.40 -> 1.0.47`, `syn 2.0.106` removed for `2.0.119`, `regex 1.11.2 -> 1.13.2`, `serde`, `serde_json`,
    `clap 4.5.47 -> 4.6.8`; `prettyplease 0.2.37` unchanged. Three of the four libraries that write the generated
    parsers' text would move. The lock's digest was the same before and after the dry run. A
    clone that builds today compiles 81 other dependency versions than this host, from the same commit.
  - The four small crates' locks agree with their manifests too (`cargo tree --locked`; `rtl_frontend` needed the
    network: its lock pins a `memchr` this host's cache did not hold).
  - Not measured: whether a newer `quote` or `proc-macro2` moves one byte of a generated parser. With the lock
    tracked the question no longer decides anything: every build uses the pinned versions.
- **Done.** The blanket `.gitignore` line `Cargo.lock` is gone; `rust/Cargo.lock`, `rtl_const_expr/Cargo.lock`,
  `rtl_frontend/Cargo.lock`, `tools/generators/Cargo.lock` and `test_parsers/json_test/Cargo.lock` are tracked; the
  inventory's rule `dependency-lock` names the five and says why a lock is an input although Cargo writes it.
- **Two orphans, not removed.** `Cargo.lock` at the repository root (2025-08-30, 7 packages: the lock of the root
  `test` package `REPO-HYGIENE.1` removed) and `minimal_ast_pipeline/Cargo.lock` (2025-10-03, the only file of that
  directory) have no manifest. The blanket rule had hidden them. Deleting them was refused by this session's
  permission check, rightly: no script deletes a file it did not write. They are ignored by path, with the reason
  in `.gitignore`, until a person removes them.
- [x] **REPRODUCE / ISSUE** — `git ls-files | grep -i cargo.lock` printed nothing; `git check-ignore -v rust/Cargo.lock`
  answered `.gitignore:36:Cargo.lock`; the dry run above.
- [x] **ROOT CAUSE (WHY + WHERE)** — `.gitignore` line 36, in the block copied from a Rust template ("Compiled files:
  target/, Cargo.lock, *.pdb"): right for a library that publishes no binary, wrong for a repository whose build
  writes the parsers it ships. `git log -S'Cargo.lock' --format='%h %ad %s' --date=short -- .gitignore` prints one
  commit, `b579dc8a9 2025-08-30 initial commit`: the line is as old as the repository, and `git ls-files '*Cargo.toml'`
  lists the five manifests whose locks it hid.
- [x] **FIX** — `.gitignore` (the rule removed, the two orphans by path); the five files added; `tracked_inventory.py`
  (`dependency-lock`: five paths, the evidence; one self-test case).
- [x] **ADDRESSED (verified)** — `TRACKED-INVENTORY: files=6099 authored=2379 input=3669 generated=7 mixed=44 unread=0
  unclassified=0`, `dependency-lock 5`; `git status --short` empty with the five staged; the release ceremony's source
  stamp (`git diff HEAD -- grammars rust/src rust/Cargo.toml rust/Cargo.lock`) now reads a file Git holds.
- [x] **NO REGRESSION** — no build input moved: the five files are byte-identical to what every build on this host has
  read (`git add` of the files as they stand). The generated-artifacts hook accepts them (`--all-tracked`: 7, as
  before); `rust/Makefile` and the generator are untouched, so the emission digest is the recorded one.
  `TRACKED-INVENTORY-SELF-TEST: pass=99 fail=0`. Every doctrine: `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **Owed in this leaf, in order.**
  1. The rule that holds it: a tracked `Cargo.toml` with no tracked `Cargo.lock` beside it refuses the commit. It
     cannot be in this commit: the hook's self-test runs on HEAD's tree, which holds five such manifests until this
     commit exists. Next slice.
  2. `--locked` where a build is run for a verdict (the hosted workflows, the release ceremony), so that a manifest
     edit without its lock fails instead of resolving in silence. `rust/Makefile` is inside the emission digest of
     `GENERATED-REPRODUCIBILITY`: a flag added there rides an emission chain, not a slice.
  3. How the lock moves on purpose: `cargo update` as a named step with the reproducibility gate after it.
- [x] **LOCKSTEP** — the book (what Git holds: the lock files, with the measurement), this leaf, `TASK_TREE`, `CHANGES`,
  `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: an ignore rule, five build inputs, the inventory. No engine byte, no grammar byte, no
  parser byte.

#### Acceptance Checklist (enforced) — `.4`, second slice: the commit hook refuses a manifest without its lock (`PGEN-REPO-HYGIENE-0059`)

- **Owed item 1 of `-0058`.** `scripts/check_generated_artifacts.py`: `unpinned_manifests`, over every path of the index:
  a tracked `Cargo.toml` outside the vendored trees whose `Cargo.lock` the index does not hold is refused, by name
  (`UNPINNED_MANIFEST`). It runs with the hook's other index rules on every commit, whatever the commit touches, and in
  CI through the same doctrine.
- [x] **REPRODUCE / ISSUE** — until `-0058` the index held five manifests and no lock, and no check said so:
  `git ls-files '*Cargo.toml' | wc -l` 5, `git ls-files '*Cargo.lock' | wc -l` 0 at `436a684ef`.
- [x] **ROOT CAUSE (WHY + WHERE)** — the hook held the index to one half of the rule (no generated artifact in) and not
  to the other (the dependency declarations kept): `main()` in `check_generated_artifacts.py` read staged outputs and
  the bundles' two declarations. `git log -S'Cargo.lock' --format=%h -- scripts/check_generated_artifacts.py` printed
  one commit before this one, the self-test's example of an authored file.
- [x] **FIX** — `UNPINNED_MANIFEST`, `unpinned_manifests`, `index_paths`, one line in `main()`; seven self-test cases
  (six on lists of paths, one on a copy of HEAD's index with a lock taken out).
- [x] **ADDRESSED (verified)** — the hook on the real index: `OK`. On HEAD's index with `rtl_const_expr/Cargo.lock` taken
  out (the self-test's alternate index): rc 1, `rtl_const_expr/Cargo.toml: a tracked Cargo.toml with no tracked
  Cargo.lock beside it`.
- [x] **NO REGRESSION** — `GENERATED-ARTIFACTS-SELF-TEST: pass=134 fail=0` (127 before; the floor raised). Five mutants of
  the rule, each applied in place and restored (digest equal): the rule not applied, a lock anywhere pinning every
  manifest, a vendored manifest held to it, any name ending in `Cargo.toml` taken for one, none ever unpinned:
  `LOCK-RULE-MUTANTS: killed=5 of 5`. The hook's twenty-four earlier mutants on the revised file: `MUTANTS: killed=24 of
  24`. The files the build reads are byte-identical: no build input is in this commit. Every doctrine:
  `DOCTRINES rc=0 PASS=55 FAIL=0`.
- **A limit of the rule, stated.** A workspace member's manifest has no lock of its own: its root's lock covers it.
  There is no workspace in this repository; the first one will be refused by name, and the rule is taught then.
- **Still owed in this leaf.** `--locked` where a build is run for a verdict; a named update step.
- [x] **LOCKSTEP** — `DOCTRINE_ENFORCEMENT.md` and the book's derived doctrine block, the book (the lock paragraph),
  this leaf, `TASK_TREE`, `CHANGES`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — OPS: the commit hook. No engine byte, no grammar byte, no parser byte.

### `REPO-HYGIENE.5` `todo` (opened 2026-11-19, `PGEN-REPO-HYGIENE-0052`; after `.3`) — two pages under `rust/docs/` describe a sync step and its stamp file that the Makefile no longer has

- **Found** removing the stamp: `rust/.last_sync_timestamp` was tracked, empty, and named by no script; `grep -c last_sync
  rust/Makefile` prints 0. `rust/docs/TECHNICAL_ARCHITECTURE.md` (lines 343, 366, 380) and `rust/docs/TEST_AUTOMATION.md`
  (lines 161, 226) present it as the live change-tracking mechanism, with the Makefile variable `SYNC_TIMESTAMP`.
- **Why it matters.** A reader of those pages is told to rely on a step that does not exist. How much else of the two
  pages describes retired machinery is not measured.
- **Owed.** Read both pages against `rust/Makefile` and the scripts they name; correct or retire each stale section;
  decide whether the pages are live documents (then a currency doctrine covers them) or history (then they say so).
- **Tier.** Documents only.
- ➕ **Widened 2026-11-19 (`PGEN-REPO-HYGIENE-0053`): the Perl prototype's tree.** `tests/`, `test/`, `test_includes/`,
  `legacy/` and `specs/` hold 88 tracked files of the first implementation after `-0053` (grammars, `.spec` files,
  hand-written tests, three guides). No gate runs them, their library (`perl/`) is not tracked, and three of the tests
  load a generated parser that is no longer in Git. `tests/README.md` says so since `-0053`. Owed with the two pages
  above: read the guides (`tests/TEST_GUIDE.md`, `tests/GENERATE_TEST_INPUT.md`, `tests/bootstrap_tests/README.md`)
  against what exists, and either mark the tree as the archive it is in one place a reader lands on, or propose its
  removal to the director with the list of what the Rust tests do not cover. Authored work: nothing is deleted
  without that list.

### ✅ `REPO-HYGIENE.6` DONE 2026-11-21 (`PGEN-REPO-HYGIENE-0075`; opened 2026-11-21, `PGEN-SV-CORPUS-GRAD-0532`; reopens the tree under §24: a release step a block stopped) — the derived-block reader takes a line that opens with a code span of three or more backticks for a fence

- **Found** by `SV-CORPUS-GRAD.13c.2v.68`'s chain (`rust/target/svpp_1026gr`), stopped at its last step on 2026-11-21 06:16
  after 5 h 50 min: `derived-blocks: FAIL: docs/contracts/PGEN_SYSTEMVERILOG_PREPROCESSOR_PARSER_INTEGRATION_CONTRACT.md:
  holds no block of svpp_contract_reference` (`mdbook_docs_gate`, 83 blocks rendered where the pages hold 90). The page
  held its seven blocks. Its line 234 opened, after two spaces, with the code span ```` `define M ```\`"`" ````,
  delimited by four backticks because it holds a run of three.
- **Root cause.** `find_blocks` (`scripts/mdbook_derived_blocks.py`) opens a fence on its pattern
  `` FENCE = ^\s{0,3}(`{3,}|~{3,}) `` alone. CommonMark 0.31.2 §4.5: "If the info string comes after a backtick fence, it may not
  contain any backtick characters." So that line is a paragraph holding a code span, and mdBook (pulldown-cmark) renders
  it that way. The reader took the rest of the page for fenced code: with the line as it was, it finds 0 of the page's 7
  blocks, and 7 with the line reflowed (measured on both texts with `find_blocks`). The svpp book builds through the same
  reader, so its *Integration Contract* chapter rendered without those seven blocks, and the svpp book's own gate passed on
  that render.
- **Why nothing stopped it before the chain.** The 51 doctrines passed on the line at `prep` and again at commit;
  `<meta:book-content>` expands one page, and no pre-chain check reads every page's blocks. The docs gate's
  `check --render` (33 s, measured) runs only as the chain's last step.
- **Interim.** The line was reflowed so no line opens with the span (`PGEN-SV-CORPUS-GRAD-0531`), and the chain resumed
  from `svpp_book_html`.
- **Owed.** (1) The reader follows the CommonMark rule (a backtick fence's info string holds no backtick), with a self-test
  arm built from the contract's line, and a tilde fence unchanged. (2) `svpp_release_ceremony.sh prep` runs
  `mdbook_derived_blocks.py check --render`, so a page edit that hides a block stops before the chain. (3) Any other
  reader of fences in the repository's Markdown is read for the same rule.
- **Tier.** Tooling: the books' build reader and the release ceremony. No parser byte.
- ➕ **Done (`PGEN-REPO-HYGIENE-0075`).** Five readers of Markdown fences were read against CommonMark 0.31.2 §4.5.
  (a) `scripts/mdbook_derived_blocks.py`, the books' build reader that every check of a derived section shares
  (`report_family_status.sh`, `svpp_contract_reference.py`, `check_generated_artifacts.py`, `tracked_inventory.py` and
  `svpp_ceremony_durations.py` import it): a backtick fence opens only when its rest holds no backtick (`FENCE`), and closes
  only on a line of backticks followed by spaces or tabs (`FENCE_CLOSE`). (b) `scripts/check_live_document_currency.sh`
  toggled on any line that starts with three backticks, so a span line hid what came after it from instrument B. Its
  instrument A, the ceiling, counts fenced dates too, so the ceiling was never blind. Instrument B is dormant: no tracked
  file declares `Last updated:`. The same rule now, with a ground-truth control. (c) `scripts/svpp_contract_reference.py`'s
  section scan toggled on a column-0 line that starts with three backticks, so a span line inverted its "inside a fence" flag,
  and a hand-typed `rust` block after it went unflagged (a miss in the passing direction). The same rule now, with a
  self-test arm. Its regex `FENCE`, unused since `-0492` moved the example replay out, is removed. (d)
  `scripts/replay_book_examples.py` already opened a fence by the rule (a language word, then nothing). Its closer took any
  line that starts with three backticks; it now takes a closing line only, with a self-test case. (e)
  `svpp_release_ceremony.sh prep` runs `mdbook_derived_blocks.py check --render` after the doctrines and stops on a failure.

###### Acceptance Checklist (enforced) — `REPO-HYGIENE.6` (`PGEN-REPO-HYGIENE-0075`)

- [x] **REPRODUCE / ISSUE** — the chain's stop line (`rust/target/svpp_1026gr/step_mdbook_docs_gate.log`: `holds no block of svpp_contract_reference`, `rendered=83` where the pages hold 90). On the contract with its line as it was (`rust/target/rh6/contract_old_line.md`), the reader at `7d5d6a1b4` finds 0 of the page's 7 blocks and fences 1,354 lines, where CommonMark fences 79. Over the 1,380 tracked Markdown files today, the old rule fences 14,301 lines that CommonMark does not, in three files that each hold such a span line (`docs/tasks/SV-CORPUS-GRAD.md:14157`, `docs/tasks/SVPP-EXPANSION.md:4267`, a knowledge card's line 18). It leaves out 306 lines of real code blocks that its misread put out of phase (`rust/target/rh6/fence_population.py`).
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `` FENCE = ^\s{0,3}(`{3,}|~{3,}) `` in `scripts/mdbook_derived_blocks.py` (and the bare ```` startswith("```") ```` tests of (b), (c), (d) above) opened a fence on the backticks alone. Located over the tracked population: `git ls-files '*.md'` (1,380 files) read by the old rule and by CommonMark's line by line (`rust/target/rh6/fence_population.py`), and every reader of fences found by `grep` over `scripts/`. WHY: CommonMark 0.31.2 §4.5, which mdBook (pulldown-cmark) follows: "If the info string comes after a backtick fence, it may not contain any backtick characters", and a closing fence "may be followed only by spaces or tabs". The readers had been written to the common case.
- [x] **ADDRESSED (verified)** — each new arm goes red on the old rule and green on the new. The reader's self-test reads `DERIVED-BLOCKS-SELF-TEST: pass=48 fail=0` (45 before): "a line that opens with a code span of three or more backticks is no fence" and "a line of backticks followed by text does not close a fence" are false on the old module, true on the new; the tilde arm holds on both (a control). The currency check with its old pattern refuses: `ground-truth control 'prose-opening-with-a-long-code-span' MISSED` (a copy under `rust/target/rh6/scripts/`, no file written: `find -newer` empty). The contract reference with its old test fails the new arm (`AssertionError: []`), and reads `self-test OK (44 cases)` with the new one. The replayer's new case is false on the old closer, and it reads `self-test OK (24 cases)`. On the contract line as it was, the reader finds 7 of 7 blocks. Prep's fragment on the tree: `DERIVED-BLOCKS: … rendered=90 … failures=0`, rc 0.
- [x] **NO REGRESSION** — `find_blocks` on every tracked Markdown file is byte-identical, old and new (`BLOCKS-POPULATION: files=1380 same=1380 differ=0 files_with_blocks=39`). The replayer's `blocks` on every tracked Markdown file is byte-identical (`REPLAY-BLOCKS: files=1380 differ=0 blocks=6519`). No line of the 208 book pages lies inside a fence and starts with three backticks without closing it. `check --render`: `pages=38 registered_blocks=90 rendered=90 not_rendered=0 failures=0`. `svpp-contract-reference: OK` on the tree; `live-doc-currency: OK`; the ceremony's self-test `pass=29 fail=0`; the 51 doctrines at commit.
- [x] **LOCKSTEP** — the main book's *Documentation model* (how a marker is found, and prep's check), this leaf, `docs/TASK_TREE.md`, `CHANGES.md`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — N/A: tooling for the books and the release ceremony; no engine byte, no grammar byte.

### ✅ `REPO-HYGIENE.7` DONE 2026-11-21 (`PGEN-REPO-HYGIENE-0076`; opened 2026-11-21, `PGEN-SV-CORPUS-GRAD-0532`; after `.6`) — the scope-prefix sweep writes its scratch grammars into a tracked directory

- **Found** on 2026-11-20 while `SV-CORPUS-GRAD.13c.2v.68`'s gates ran:
  `docs/tasks/artifacts/sv_corpus_grad/scope_prefix_rendering_drift/sweep_scope_prefix_renderings.py`, run by
  `sv_syntax_closure_gate.sh`, writes `.probe_input.txt` and its variant grammars `.attr_<member>_*.ebnf` beside itself
  (`HERE`) and unlinks them in `finally`. A gate killed mid-sweep leaves an untracked file of about 671 KB in a tracked
  directory, and `git status` is no longer empty.
- **Owed.** The scratch goes under `rust/target/` (a directory of the sweep's own), and the sweep's output is unchanged:
  its report byte for byte before and after, on the grammar in the tree, and no file written below `docs/` (a stamp and
  `find -newer` around the run).
- **Done.** The four scratch files (`probe_input.txt`, the two forms of `attr_<member>_*.ebnf`, `red_control.ebnf`) are written
  through one helper, `scratch(name)`, into `rust/target/scope_prefix_rendering_drift/<pid>/`: a directory of the process's own,
  made at the first use and removed at exit (`atexit`), so the sweep and the child its red control starts never share a file.
  A killed run cannot clean up; what it leaves is under `rust/target/`, ignored, and the §8 pass removes it when it ages.
- **Tier.** Tooling. No parser byte.

###### Acceptance Checklist (enforced) — `REPO-HYGIENE.7` (`PGEN-REPO-HYGIENE-0076`)

- [x] **REPRODUCE / ISSUE** — found 2026-11-20: a gate killed mid-sweep left a variant grammar of about 671 KB untracked in the sweep's tracked directory. The committed script names its four scratch files beside itself: `git show eb0d9ca39:docs/tasks/artifacts/sv_corpus_grad/scope_prefix_rendering_drift/sweep_scope_prefix_renderings.py | grep -c 'HERE / "\.\|HERE / f"\.'` prints 4 (lines 470, 548, 563, 609). I did not kill the committed script again: a copy of it in a scratch layout stopped at its own control before the sweep, and the write sites are read from the source.
- [x] **ROOT CAUSE (WHY + WHERE)** — WHERE: `HERE = Path(__file__).resolve().parent` and the four paths built on it, each removed in a `finally`, which a `SIGKILL` never runs (`git ls-files docs/tasks/artifacts/sv_corpus_grad/scope_prefix_rendering_drift/sweep_scope_prefix_renderings.py` names the one file). WHY: the sweep was written as a one-off measurement beside its report, then became a step of `sv_syntax_closure_gate.sh`, which a release chain runs under a guard that kills on a budget or a timeout.
- [x] **ADDRESSED (verified)** — after the edit the same `grep -c` prints 0 and the helper is used at its four sites. A run killed with `SIGKILL` once its first variant grammar existed left `attr_class_scope_stripped.ebnf` under `rust/target/scope_prefix_rendering_drift/<pid>/` and nothing below `docs/` (a stamp and `find docs -newer`: 0 files); `git status` of the sweep's directory showed the edit alone.
- [x] **NO REGRESSION** — the sweep's report is byte-identical before and after, in both of the gate's modes, on the grammar in the tree and one `ast_pipeline` (sha256 `27f8a4681274`): the full run (5,106 bytes, `SCOPE-PREFIX-RENDERING-DRIFT: sites=4 drift=0 pinned=2 members=2 attribution_broken=0 attribution_rederived=yes`, exit 0) and `--red-control` (`stripped=class_scope@split_callable_receiver_scope rc=1 drift_reported=yes`, exit 0). No file below `docs/` is newer than the stamp after either run. No identity or instrument list names the script; `rust/scripts/sv_syntax_closure_gate.sh` runs exactly these two commands.
- [x] **LOCKSTEP** — the script's own comment at `SCRATCH_ROOT`, this leaf, `docs/TASK_TREE.md`, `CHANGES.md`, `MEMORY.md`.
- [x] **NEUTRALITY TIER** — N/A: a measurement tool of the SystemVerilog family's gate; no engine byte, no grammar byte.

### `REPO-HYGIENE.8` `todo` (opened 2026-12-29 from RGX's report; after SystemVerilog `1.0.257`'s commit) — the lock file holds versions under published advisories, and no gate reads advisories

- **What (RGX, 2026-12-29).** RGX compared `rust/Cargo.lock` at `69e39420` with the RustSec database of 2026-12-28.
  Seven advisories hold for it:
  - `serde_json` 1.0.143: RUSTSEC-2026-0649, -0650 and -0659, patched in 1.0.157.
  - `anyhow` 1.0.99: RUSTSEC-2026-0190, patched in 1.0.103.
  - `rand` 0.8.5: RUSTSEC-2026-0097, patched in 0.8.6.
  - `rustix` 1.1.2: RUSTSEC-2026-0486, patched in 1.1.6.
  - `chrono` 0.4.41: RUSTSEC-2026-0543, marked unmaintained.
  
  The one to read first is -0650. A crafted JSON text of a few hundred kB passes the depth limit and overflows the stack
  where it is read as a `serde_json::Value`, so it matters wherever PGEN reads JSON that it did not write. RGX did not
  test it against PGEN's code.
- **Verified here, 2026-12-29.** The five versions are the lock file's, unchanged since HEAD. The local advisory
  database (cargo-deny 0.20.2; its copy is of 2026-09-08) holds two of the seven. RUSTSEC-2026-0097 (`rand`): unsound
  with a custom logger that uses `rand::rng()`. RUSTSEC-2026-0190 (`anyhow`): `Error::downcast_mut()` is unsound,
  patched in 1.0.103 and later. The other five IDs are newer than that copy, so they are RGX's reading until the
  database is refreshed.
- **Why not at once.** `Cargo.*` is in the release ceremony's source stamp, so a lock edit beside the running chain of
  `1.0.257` voids it. A lock edit also moves the identity of the instruments that key stored readings, which means the
  reproducibility rebaseline runs before the doctrines.
- **Owed.**
  1. Refresh the advisory database, then run `cargo deny check advisories` on every lock file the repository tracks
     (the five of `.4`).
  2. Update to the patched versions. **A reading from RGX, 2026-12-29 (not run here):** PGEN at `69e39420`, built in
     RGX's workspace with `serde_json` 1.0.157, `anyhow` 1.0.105, `rand` 0.8.8, `quote` 1.0.47 and `libc` 0.2.192
     (its lock file moved `indexmap` and `semver` too), passed RGX's corpus and suite: 2,357 tests, the PCRE2 numbers
     unchanged. It is a sign that the update builds and keeps the regex family's verdicts; PGEN's own gates still decide.
  3. ~~Run -0650's kind of input where PGEN reads JSON a caller supplies.~~ **Not needed (2026-12-29).** RGX read the
     source after its first note: -0650 and -0649 are about the special key of `RawValue`, which serde_json 1.0.143 acts
     on only under its feature `raw_value`. Read here the same day: `cargo tree --offline --locked -e features -i
     serde_json --all-features` in `rust/` gives `default`, `std` and `unbounded_depth`, and no tracked manifest names
     `raw_value`. Re-read this if a manifest turns it on.
  4. Add a gate that reads advisories, in the hook or CI, so that the next one does not wait for a peer's report.
  5. Replace `chrono`, or record why it stays.
- **Tier.** TOOLING. It rides the chain of `1.0.258`.

### `REPO-HYGIENE.9` `todo` (opened 2026-12-29 from SEMULITH's report; after SystemVerilog `1.0.257`'s commit) — the toolchain may compile a subtract-only loop into wrong code

- **Reported 2026-12-29 by SEMULITH, not yet reproduced here.** Rust `1.95.0` and `1.98.0` (LLVM 22) on this Mac
  (`aarch64-apple-darwin`) compile a loop that only subtracts into its sum, such as `bytes.iter().fold(0u8, |s, b|
  s.wrapping_sub(*b))`, into code that gives a wrong value for most inputs of four elements or more at opt-level 1, for
  `u8`, `u32` and `u64`, and for `s.wrapping_sub(table[b])`. At opt-level 3 the result is wrong as soon as the loop is not
  vectorised (`-C no-vectorize-loops -C no-vectorize-slp`). It reads right at opt-level 0 and `s`, with `1.90.0` (LLVM 20)
  and `1.99.1` (LLVM 23.1.1), and on `x86_64-apple-darwin` with `1.95.0`. Its reading of the cause: the unroller keeps four
  partial sums and joins them with `sub` instead of `add`; `-C llvm-args=-unroll-add-parallel-reductions=false` makes it
  right. Its reproducers are in its own repository (read-only for this project; copy before use).
- **What concerns PGEN (read here 2026-12-29, sources only, no build).** The toolchain is `rustc 1.95.0 (59807616e
  2026-04-14)`. `[profile.release]` is `lto = "fat"`, `codegen-units = 1` and the default opt-level 3; the debug profile
  is opt-level 0, which the report reads right; the build scripts are opt-level 2. In `rust/src`, the `saturating_sub` and
  `wrapping_sub` calls that a search finds are depth counters that also add in another branch, not subtract-only
  reductions. The release build also holds the dependencies and the generated parsers, which a source search does not
  cover.
- **Plan.** Build the release library and probes once with `RUSTFLAGS="--emit=llvm-ir"` into their own target directory
  (a heavy compile, announced to the peers) and search every `.ll` file for `bin\.rdx[0-9]* = sub`, SEMULITH's test. On a
  hit, read the function it belongs to, reproduce a wrong value with a test on that path, then choose: the flag above in
  the release profile, or a toolchain where the defect is fixed (a toolchain change owes the reproducibility rebaseline
  and a release chain). With no hit, record the search and its count here, and repeat it at each toolchain change.
- **Tier.** TOOLING.

## Acceptance Criteria (tree)
- Each leaf removes only artifacts proven unreferenced by CI, scripts, hooks,
  workspace config, and live docs; the real build + gates are verified
  unaffected before and after.
